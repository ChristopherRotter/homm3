//! A game in setup begun over the wire (E24 M8 T7b2b; `docs/epics/E24-design-m8.md` §8.44): the
//! host's request refused until the original's conditions hold, its map's file uploaded while the
//! setup holds still and takes no joiner, a file refused with the setup going on, then the setup
//! the whole game under its id with each coloured slot seated on its connection, the others gone;
//! the game journaled with the setup's choices and played, a seat re-taken with its token or by its
//! account; an upload that ends with its time, its host or a slot's leaving; the request outside a
//! setup.

use std::time::Duration;

use h3_protocol::upload;
use h3_protocol::wire::game::GameCommand;
use h3_protocol::wire::setup::{
    MapSummary, SetupBonus, SetupCause, SetupChoice, SetupHeroes, SetupView,
};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, Seat, ServerMessage};

use super::accounts::key;
use super::begin::{choices, description, fixture};
use super::host_map::custom;
use super::setup::setups_until;
use super::whole::{game_joined, map_listed, map_listed_as, next, rejoined};
use super::{config, fast, goodbye, greeted, listed_as};
use crate::client::Client;
use crate::config::{Config, Limits};
use crate::journal::whole as journal;
use crate::start;
use crate::whole::host;

/// The test servers' configuration with [`custom`]'s rules and `limits`.
fn hosting(limits: Limits) -> Config {
    Config {
        host_rules: vec![custom()],
        ..config(limits)
    }
}

/// The start map's file (red and blue a human's, tan the computer's alone) and its summary.
fn map() -> (Vec<u8>, MapSummary) {
    let bytes = fixture("e10-start-36.h3m");
    let summary = choices(&bytes, ("Start", &description(&bytes)), &[]).summary;
    (bytes, summary)
}

/// The next message of `client`, a state: its cause and the state.
async fn state(client: &mut Client) -> (SetupCause, SetupView) {
    match client.setup_state().await.unwrap() {
        Ok(told) => told,
        Err(other) => panic!("no state: {other:?}"),
    }
}

/// The next message of each of `clients`, a state for `cause`: whether it begins.
async fn told(clients: &mut [&mut Client], cause: SetupCause) -> bool {
    let mut beginning = None;
    for client in clients {
        let (told, view) = state(client).await;
        assert_eq!(told, cause);
        assert_eq!(*beginning.get_or_insert(view.beginning), view.beginning);
    }
    beginning.expect("no client")
}

/// The next message of `client`: a refusal for `reason`.
async fn refused(client: &mut Client, reason: Refusal) {
    assert_eq!(client.recv().await, Some(ServerMessage::Refused { reason }));
}

/// `SetupBegin` numbered `seq` of a file of `size` bytes.
async fn asks(client: &mut Client, seq: u32, size: usize) {
    let size = u32::try_from(size).unwrap();
    let begin = ClientMessage::SetupBegin { seq, size };
    client.send(&begin).await.unwrap();
}

/// `client`'s Begin of a file of `size` bytes is taken: the server is ready for its pieces.
async fn ready(client: &mut Client, seq: u32, size: usize) {
    asks(client, seq, size).await;
    let answer = client.recv().await;
    assert!(
        matches!(answer, Some(ServerMessage::UploadReady { seq: s, .. }) if s == seq),
        "{answer:?}"
    );
}

/// A guest named `name` in the game in setup `game`, its join's state and list read; `others`
/// hear it.
async fn joins(client: &mut Client, (game, name): (u32, &str), others: &mut [&mut Client]) {
    client.join_setup(game, name).await.unwrap();
    let (cause, _) = state(client).await;
    assert!(matches!(cause, SetupCause::Joined { .. }), "{cause:?}");
    let list = client.recv().await;
    assert!(
        matches!(list, Some(ServerMessage::SetupList { .. })),
        "{list:?}"
    );
    told(others, cause).await;
}

/// `host` opened a game in setup as Ann with the start map selected: its id.
async fn opened(host: &mut Client) -> u32 {
    host.open_setup(1, ("custom", "Duel night", "Ann"))
        .await
        .unwrap();
    let Some(ServerMessage::SetupOpened { game, .. }) = host.recv().await else {
        panic!("not opened")
    };
    state(host).await;
    host.setup_maps(0, vec![map().1]).await.unwrap();
    host.setup_select(0, SetupHeroes::default()).await.unwrap();
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    game
}

/// The host gives `slot` the colour `colour`; every one of the clients hears it.
async fn coloured(host: &mut Client, (slot, colour): (u8, u8), guests: &mut [&mut Client]) {
    host.setup_colour(slot, Some(colour)).await.unwrap();
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    told(guests, SetupCause::Changed {}).await;
}

/// `client` hears that it is its turn.
async fn turn(client: &mut Client) {
    next(client, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_in_setup_begins_and_its_slots_play_it() {
    let config = hosting(fast());
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let (bytes, _) = map();
    let [mut ann, mut bob, mut cy] = [
        greeted(&running).await,
        greeted(&running).await,
        greeted(&running).await,
    ];
    // Ann opens it logged in: her seat will be her account's.
    let logged = ann.login(1, "ann", &key(1), Some("Ann")).await.unwrap();
    assert!(
        matches!(logged, Some(ServerMessage::Account { .. })),
        "{logged:?}"
    );
    let game = opened(&mut ann).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    joins(&mut cy, (game, "Cy"), &mut [&mut ann, &mut bob]).await;
    // Refused, nothing told to the others: a guest's, no colour of the host's, one alone; a file
    // of no byte, or past the bound.
    asks(&mut bob, 2, bytes.len()).await;
    refused(&mut bob, Refusal::NotSetupHost).await;
    asks(&mut ann, 3, bytes.len()).await;
    refused(&mut ann, Refusal::NoColour).await;
    coloured(&mut ann, (0, 1), &mut [&mut bob, &mut cy]).await;
    asks(&mut ann, 4, bytes.len()).await;
    refused(&mut ann, Refusal::TooFewPlayers).await;
    coloured(&mut ann, (1, 0), &mut [&mut bob, &mut cy]).await;
    asks(&mut ann, 5, 0).await;
    refused(&mut ann, Refusal::MapUnreadable).await;
    asks(&mut ann, 6, config.limits.host_map_file_bytes + 1).await;
    refused(&mut ann, Refusal::MapTooLarge).await;
    // The choices: Bob's red gets its bonus, Ann's game its difficulty and duration.
    bob.setup_set(0, SetupChoice::Bonus(SetupBonus::Gold))
        .await
        .unwrap();
    ann.setup_options(3, 9).await.unwrap();
    for _ in 0..2 {
        told(&mut [&mut ann, &mut bob, &mut cy], SetupCause::Changed {}).await;
    }
    // Taken: every slot waits, the lobby lists it closed, no joiner and no request but a line.
    ready(&mut ann, 7, bytes.len()).await;
    let beginning = SetupCause::Beginning {};
    assert!(told(&mut [&mut ann, &mut bob, &mut cy], beginning).await);
    let mut late = greeted(&running).await;
    late.join_setup(game, "Di").await.unwrap();
    refused(&mut late, Refusal::SetupBeginning).await;
    late.send(&ClientMessage::ListGames { seq: 9 })
        .await
        .unwrap();
    let setups = next(&mut late, |m| match m {
        ServerMessage::Games { setups, .. } => Some(setups),
        _ => None,
    });
    assert!(setups.await[0].full);
    bob.setup_set(0, SetupChoice::Town(None)).await.unwrap();
    refused(&mut bob, Refusal::SetupBeginning).await;
    asks(&mut ann, 8, bytes.len()).await;
    refused(&mut ann, Refusal::UploadOpen).await;
    // A piece out of order ends it: the setup goes on.
    let data_of = |piece: &[u8]| upload::encode(piece);
    let (index, piece) = (1, data_of(&bytes[..9]));
    let stray = ClientMessage::MapPiece { index, data: piece };
    ann.send(&stray).await.unwrap();
    refused(&mut ann, Refusal::BadPiece).await;
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(!told(all, SetupCause::Changed {}).await);
    // Another map's file, uploaded whole: the host told, the setup goes on, nothing stored.
    let other = fixture("e10-goal-pickup-36.h3m");
    assert_eq!(ann.begin_setup(9, &other).await.unwrap(), None);
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(told(all, beginning).await);
    refused(&mut ann, Refusal::OtherMap).await;
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(!told(all, SetupCause::Changed {}).await);
    assert!(!host::dir(&data).exists());
    assert!(map_listed(&running).await.1.is_empty());
    // The map itself: Ann and Bob seated under the game's id on their connections, Cy told that
    // its slot held no colour.
    assert_eq!(ann.begin_setup(10, &bytes).await.unwrap(), None);
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(told(all, beginning).await);
    assert_eq!(goodbye(&mut cy).await, GoodbyeReason::NoColour);
    let red = game_joined(&mut bob, game, 0).await;
    let blue = ann.recv().await;
    let Some(ServerMessage::GameJoined { player: 1, .. }) = blue else {
        panic!("{blue:?}")
    };
    turn(&mut bob).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    late.join_setup(game, "Di").await.unwrap();
    refused(&mut late, Refusal::NoSuchGame).await;
    // Journaled with the setup's choices, its host's seat the first taken, its account's.
    let path = journal::dir(&data).join(format!("{game}.journal"));
    let line = journal::read(&path).unwrap().start;
    let replay = h3_files::adventure::parse_replay(&line.replay).unwrap();
    let humans: Vec<_> = replay.players.iter().map(|p| p.human).collect();
    assert_eq!((humans, replay.difficulty), (vec![true, true, false], 3));
    let gold = Some(h3_game::BonusChoice::Gold);
    assert_eq!(replay.players[0].bonus, gold);
    assert_eq!(line.clock.turn_ms, Some(1_800_000));
    // Played on the connections the setup had: red ends its turn, blue's comes; a Begin now is no
    // setup's.
    let command = GameCommand::EndTurn {};
    bob.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    turn(&mut ann).await;
    asks(&mut ann, 11, bytes.len()).await;
    refused(&mut ann, Refusal::NoSuchGame).await;
    // Dropped, red comes back with its token, blue as its account.
    bob.close().await;
    let mut bob = greeted(&running).await;
    rejoined(&mut bob, game, (0, &red)).await;
    ann.close().await;
    let mut ann = greeted(&running).await;
    ann.login(1, "ann", &key(1), None).await.unwrap();
    let (player, token) = (1, None);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token,
    };
    ann.send(&join).await.unwrap();
    next(&mut ann, |m| {
        matches!(m, ServerMessage::GameSnapshot { .. }).then_some(())
    })
    .await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_begin_ends_with_its_time_a_slot_or_its_host() {
    let limits = Limits {
        host_map_upload_ms: 1500,
        ..fast()
    };
    let running = start(&hosting(limits)).await.unwrap();
    let (bytes, _) = map();
    // In no setup, or in a battle: no Begin.
    let mut ann = greeted(&running).await;
    asks(&mut ann, 1, bytes.len()).await;
    refused(&mut ann, Refusal::NoSuchGame).await;
    let (mut battle, id, _) = super::created(&running, "pvp", Seat::Attacker).await;
    asks(&mut battle, 1, bytes.len()).await;
    refused(&mut battle, Refusal::NoSuchGame).await;
    battle.close().await;
    // No map selected.
    ann.open_setup(2, ("custom", "None", "Ann")).await.unwrap();
    ann.recv().await.unwrap();
    state(&mut ann).await;
    asks(&mut ann, 3, bytes.len()).await;
    refused(&mut ann, Refusal::NoSelection).await;
    ann.close().await;
    // Both gone from the lobby first: an address has two games at most.
    listed_as(&running, id, None).await;
    setups_until(&running, <[_]>::is_empty).await;
    // Not whole in its time: the host told, the setup goes on.
    let mut ann = greeted(&running).await;
    let game = opened(&mut ann).await;
    let mut bob = greeted(&running).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    coloured(&mut ann, (0, 0), &mut [&mut bob]).await;
    coloured(&mut ann, (1, 1), &mut [&mut bob]).await;
    ready(&mut ann, 4, bytes.len()).await;
    let beginning = SetupCause::Beginning {};
    assert!(told(&mut [&mut ann, &mut bob], beginning).await);
    refused(&mut ann, Refusal::UploadExpired).await;
    let all = &mut [&mut ann, &mut bob];
    assert!(!told(all, SetupCause::Changed {}).await);
    // A guest gone while the file comes: too few once it is there.
    ready(&mut ann, 5, bytes.len()).await;
    assert!(told(&mut [&mut ann, &mut bob], beginning).await);
    bob.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye(&mut bob).await, GoodbyeReason::Left);
    assert!(told(&mut [&mut ann], SetupCause::Left { slot: 1 }).await);
    let piece = upload::piece_bytes(limits.max_frame);
    for (index, chunk) in (0u32..).zip(bytes.chunks(piece)) {
        let data = upload::encode(chunk);
        ann.send(&ClientMessage::MapPiece { index, data })
            .await
            .unwrap();
    }
    refused(&mut ann, Refusal::TooFewPlayers).await;
    assert!(!told(&mut [&mut ann], SetupCause::Changed {}).await);
    // The host gone: its Begin over, the next host's setup goes on, its own Begin taken.
    let mut bob = greeted(&running).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    coloured(&mut ann, (1, 1), &mut [&mut bob]).await;
    ready(&mut ann, 6, bytes.len()).await;
    assert!(told(&mut [&mut ann, &mut bob], beginning).await);
    ann.close().await;
    assert!(!told(&mut [&mut bob], SetupCause::HostLeft { slot: 0 }).await);
    asks(&mut bob, 7, bytes.len()).await;
    refused(&mut bob, Refusal::NoSelection).await;
    // Its place given back with the host: another upload opens at once.
    let opening = ClientMessage::UploadMap {
        seq: 8,
        rules: String::from("custom"),
        size: 9,
        player: 0,
        spectators: None,
        computers: vec![],
    };
    let mut cy = greeted(&running).await;
    cy.send(&opening).await.unwrap();
    let ready = tokio::time::timeout(Duration::from_secs(5), cy.recv());
    let answer = ready.await.unwrap();
    assert!(
        matches!(answer, Some(ServerMessage::UploadReady { seq: 8, .. })),
        "{answer:?}"
    );
    running.shutdown().await;
}
