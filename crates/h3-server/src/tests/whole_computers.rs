//! A whole game's computer's colours (E24 M8 T4b, protocol v131): the players its creator names
//! (`CreateMapGame`'s and `UploadMap`'s `computers`) are built as computers' (the setup's
//! `human` false), no one's seat (a join `HandedOver`) and not listed open; the game starts once
//! the humans' seats are held and the server's computer player plays them from the start, never
//! handing them over; the journal's first line keeps them, so a restart does too, and the archived
//! replay holds them and verifies against the map alone. A computer that is not another player of
//! the map, named once, is refused (`BadComputers`): an offer's at once, an upload's at its last
//! piece, nothing stored.

use std::fs;

use h3_contracts::PlayerId;
use h3_game::{Actor, SystemCommand};
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::GameCommand;
use h3_protocol::wire::{ClientMessage, Phase, Refusal, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;

use super::host_map::custom;
use super::whole::{game_joined, listed_until, next, rejoined, rewrite, voided, with_map};
use super::whole_end::{ends, goal_map, golden};
use super::{config, fast, greeted};
use crate::client::Client;
use crate::config::{self, Config};
use crate::journal::whole as journal;
use crate::start;
use crate::whole::host;

/// Player 1, the computer's.
const P1: PlayerId = PlayerId::new(1);

/// The journal of game `game` in `config`'s data directory: its first line and its entries.
fn journal_of(config: &Config, game: u32) -> (journal::GameStart, Vec<GameEntry>) {
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let read = journal::read(&path).unwrap();
    (read.start, read.entries)
}

/// The players' human flags the first line's replay holds, by colour.
fn humans(start: &journal::GameStart) -> Vec<(u8, bool)> {
    let replay = h3_files::adventure::parse_replay(&start.replay).unwrap();
    let players = replay.players.iter();
    players.map(|p| (p.colour, p.human)).collect()
}

/// `client`'s next message is the refusal `reason`.
async fn refused(client: &mut Client, reason: Refusal) {
    assert_eq!(client.recv().await, Some(ServerMessage::Refused { reason }));
}

/// A join of game `game`'s player 1 without a token is refused: its seat is no one's.
async fn no_seat(running: &crate::Running, game: u32) {
    let mut other = greeted(running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    other.send(&join).await.unwrap();
    refused(&mut other, Refusal::HandedOver).await;
    other.close().await;
}

/// `client` ends its turn `turns` times, numbered from `from`: each time its next turn comes
/// back (the computer played the other colour's).
async fn turns_back(client: &mut Client, from: u32, turns: u32) {
    for seq in from..from + turns {
        let end_turn = ClientMessage::GameCommand {
            seq,
            command: GameCommand::EndTurn {},
        };
        client.send(&end_turn).await.unwrap();
        next(client, |m| {
            matches!(m, ServerMessage::GameTurn { .. }).then_some(())
        })
        .await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_colour_its_creator_names_the_computers_is_no_seat_through_a_restart() {
    let config = with_map();
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    // Its own, one the map does not have, one twice: refused, nothing created.
    for computers in [vec![0], vec![2], vec![1, 1]] {
        a.send(&ClientMessage::CreateMapGame {
            seq: 0,
            offer: String::from("duel-map"),
            player: 0,
            spectators: None,
            computers,
        })
        .await
        .unwrap();
        refused(&mut a, Refusal::BadComputers).await;
    }
    // Player 1 the computer's: the creator's seat is the last to hold, the game starts at once.
    a.create_map("duel-map", (0, &[1])).await.unwrap();
    let Some(ServerMessage::GameCreated { game, .. }) = a.recv().await else {
        panic!("not created")
    };
    let t0 = game_joined(&mut a, game, 0).await;
    next(&mut a, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
    let running_open = |games: &[h3_protocol::wire::game::MapGameInfo]| {
        (games.iter()).any(|g| g.game == game && g.phase == Phase::Running && g.open.is_empty())
    };
    listed_until(&running, running_open).await;
    no_seat(&running, game).await;
    // Its turns are the server's computer player's: player 0's come back.
    turns_back(&mut a, 0, 2).await;
    // Journaled from the start: the first line's replay holds player 1 as the computer's; its turns
    // are its own commands, never handed over.
    let (start_line, entries) = journal_of(&config, game);
    assert_eq!(humans(&start_line), [(0, true), (1, false)]);
    let ended = GameEntry::Command(Actor::Player(P1), h3_game::GameCommand::EndTurn);
    let hand_over = h3_game::GameCommand::System(SystemCommand::HandOver { player: P1 });
    assert!(entries.contains(&ended));
    assert!(!entries.contains(&GameEntry::Command(Actor::System, hand_over)));
    a.close().await;
    running.shutdown().await;
    // Restored: still the computer's, its seat no one's; player 0 plays on.
    let running = start(&config).await.unwrap();
    no_seat(&running, game).await;
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    turns_back(&mut a, 2, 1).await;
    listed_until(&running, running_open).await;
    a.close().await;
    running.shutdown().await;
    // A first line whose players name a colour the map does not have: the journal is void.
    let (mut start_line, entries) = journal_of(&config, game);
    let mut replay = h3_files::adventure::parse_replay(&start_line.replay).unwrap();
    replay.players[1].colour = 7;
    start_line.replay = h3_files::adventure::replay_to_toml(&replay).unwrap();
    rewrite(&config.server.data, &start_line, &entries);
    let running = start(&config).await.unwrap();
    let void = voided(&config.server.data);
    assert!(
        void.iter()
            .any(|name| name.starts_with(&format!("{game}-"))),
        "{void:?}"
    );
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_uploaded_maps_computers_colour_is_archived_with_its_replay_which_verifies() {
    let (seed, command) = golden();
    let rules = config::HostRules {
        seeds: Some((seed, 0)),
        ..custom()
    };
    let config = Config {
        host_rules: vec![rules],
        ..config(fast())
    };
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = fs::read(goal_map(seed).file).unwrap();
    let hash = map_content_hash(&bytes);
    // The creator's own colour: refused at the last piece, nothing stored.
    let mut a = greeted(&running).await;
    assert_eq!(
        a.upload_map(6, ("custom", 0, &[0]), &bytes).await.unwrap(),
        None
    );
    refused(&mut a, Refusal::BadComputers).await;
    assert!(!host::file(&data, host::Key::of(&bytes)).exists());
    // Player 1 the computer's: the game starts with the creator's seat.
    let uploaded = a.upload_map(7, ("custom", 0, &[1]), &bytes).await;
    assert_eq!(uploaded.unwrap(), None);
    let Some(ServerMessage::GameCreated { seq: 7, game }) = a.recv().await else {
        panic!("not created")
    };
    game_joined(&mut a, game, 0).await;
    next(&mut a, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
    // The first player's move ends it.
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    // Archived with its players, player 1 the computer's, and verifying against its map alone.
    let marker = format!("custom-game{game}-");
    let archived = fs::read_dir(data.join("replays/closed"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.extension().is_some_and(|e| e == "toml")
                && path.to_string_lossy().contains(&marker)
        })
        .expect("no replay archived");
    let text = fs::read_to_string(&archived).unwrap();
    let replay = h3_files::adventure::parse_replay(&text).unwrap();
    let players: Vec<_> = (replay.players.iter())
        .map(|p| (p.colour, p.human))
        .collect();
    assert_eq!(players, [(0, true), (1, false)]);
    let maps = data.join("fetched");
    fs::create_dir_all(&maps).unwrap();
    fs::copy(
        archived.with_extension("h3m"),
        maps.join(format!("{hash:016x}.h3m")),
    )
    .unwrap();
    let verified = h3_files::adventure::verify_file(&archived, &config.content.packs, &maps);
    assert_eq!(verified.unwrap().commands, 1);
    a.close().await;
    running.shutdown().await;
}
