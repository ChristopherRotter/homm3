//! A host's custom map fetched after its game (E24 M8 T2c3b; ADR-0018 point 8 as amended at E24
//! M8 T2): its seats fetch it once the game is over (`FetchMap`; `NotOver` before, `NotSeated`
//! without a seat), anyone by its listed replay's id (`FetchArchivedMap`; an unlisted or unknown
//! id `NoSuchReplay`), and the replay verifies against it under the name the replay gives it; a
//! shipped map, uploaded by a host or not, is never served (`NoMapFile`), nor a file past the
//! server's bound on a host's map (a lower bound after a restart).

use std::fs;

use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;

use super::host_map_kept::{goal_bytes, hosted, played, replay_of, with_goal_rules};
use super::whole::{game_joined, goodbye_after, map_listed_as, next};
use super::whole_end::{ends, golden};
use super::{archive_page, fetched_archived, greeted};
use crate::client::Client;
use crate::config::{Config, Limits};
use crate::{Running, start};

/// The two seats of a game of the host's map `bytes` open to spectators (its replay listed), the
/// second joined: `(host, other, game)`.
async fn open_game(running: &Running, bytes: &[u8]) -> (Client, Client, u32) {
    let (mut a, game) = hosted(running, bytes).await;
    let open = ClientMessage::SetSpectators { seq: 8, open: true };
    a.send(&open).await.unwrap();
    next(&mut a, |m| {
        matches!(
            m,
            ServerMessage::SpectatorsSet {
                seq: 8,
                open: true,
                ..
            }
        )
        .then_some(())
    })
    .await;
    let mut b = greeted(running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, game, 1).await;
    (a, b, game)
}

/// The golden command ends the game of `a` and `b`: both hear it.
async fn ended(a: &mut Client, b: &mut Client) {
    let command = h3_protocol::map::game::command(&golden().1);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [a, b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
}

/// Both seats leave game `game`, which goes from the lobby.
async fn left(running: &Running, seats: [Client; 2], game: u32) {
    for mut client in seats {
        client.send(&ClientMessage::Leave {}).await.unwrap();
        assert_eq!(goodbye_after(&mut client).await, GoodbyeReason::Left);
    }
    map_listed_as(running, game, None).await;
}

/// The id of game `game`'s listed replay in the archive.
async fn listed_id(running: &Running, game: u32) -> String {
    let (_, replays) = archive_page(running, 0).await;
    let found = replays.into_iter().find(|r| r.game == game);
    found.expect("its replay is not listed").id
}

/// What a client in no game gets for `FetchArchivedMap { replay: id }`.
async fn fetched_by_id(running: &Running, id: &str) -> Result<Vec<u8>, ServerMessage> {
    let mut client = greeted(running).await;
    let fetched = client.fetch_map(9, Some(id)).await.unwrap();
    client.close().await;
    fetched
}

/// `answer` is `GameRejected` with `code`.
fn rejected(answer: Result<Vec<u8>, ServerMessage>, code: GameReject) {
    match answer {
        Err(ServerMessage::GameRejected { code: c, .. }) => assert_eq!(c, code),
        other => panic!("{other:?}"),
    }
}

/// `answer` is `Refused` with `reason`.
fn refused(answer: Result<Vec<u8>, ServerMessage>, reason: Refusal) {
    match answer {
        Err(ServerMessage::Refused { reason: r }) => assert_eq!(r, reason),
        other => panic!("{other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_custom_map_is_fetched_after_its_game_by_its_seats_and_from_the_archive() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = goal_bytes();
    let (mut a, mut b, game) = open_game(&running, &bytes).await;
    // Before the end: `NotOver` (the fog's rule: the file shows the whole map); a connection with
    // no seat: `NotSeated`.
    rejected(a.fetch_map(1, None).await.unwrap(), GameReject::NotOver {});
    let mut lobby = greeted(&running).await;
    rejected(
        lobby.fetch_map(1, None).await.unwrap(),
        GameReject::NotSeated {},
    );
    ended(&mut a, &mut b).await;
    // Over: each seat fetches the file it played, as uploaded.
    assert_eq!(a.fetch_map(2, None).await.unwrap().unwrap(), bytes);
    assert_eq!(b.fetch_map(2, None).await.unwrap().unwrap(), bytes);
    left(&running, [a, b], game).await;
    // Anyone fetches it by its listed replay's id; an id the archive does not list is refused.
    let id = listed_id(&running, game).await;
    let fetched = fetched_by_id(&running, &id).await.unwrap();
    assert_eq!(fetched, bytes);
    refused(
        fetched_by_id(&running, "custom-game99").await,
        Refusal::NoSuchReplay,
    );
    // A client with the fetched map plays the replay: the map under the name the replay gives it,
    // `<hash>.h3m`.
    let Some(ServerMessage::Replay { replay, .. }) = fetched_archived(&running, &id).await else {
        panic!("no archived replay")
    };
    let client = data.join("client");
    fs::create_dir_all(&client).unwrap();
    let hash = map_content_hash(&fetched);
    fs::write(client.join(format!("{hash:016x}.h3m")), &fetched).unwrap();
    fs::write(client.join("replay.toml"), replay).unwrap();
    let verified = h3_files::adventure::verify_file(
        &client.join("replay.toml"),
        &config.content.packs,
        &client,
    );
    assert_eq!(verified.unwrap().commands, 1);
    // A game closed to spectators: its replay is unlisted, its map too.
    let closed = played(&running, &bytes).await;
    let unlisted = replay_of(&data, closed).expect("no replay archived");
    assert!(unlisted.with_extension("h3m").exists());
    let stem = unlisted.file_stem().unwrap().to_string_lossy().into_owned();
    refused(fetched_by_id(&running, &stem).await, Refusal::NoSuchReplay);
    running.shutdown().await;
    // A lower bound on a host's map after a restart: the file past it is no longer served.
    let lower = Config {
        limits: Limits {
            host_map_file_bytes: bytes.len() - 1,
            ..config.limits
        },
        ..config.clone()
    };
    let again = start(&lower).await.unwrap();
    refused(fetched_by_id(&again, &id).await, Refusal::NoMapFile);
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shipped_map_is_never_served_also_when_a_host_uploaded_it() {
    let bytes = goal_bytes();
    // The goal map counted as shipped.
    let mut config = with_goal_rules(10);
    config.server.test_shipped = vec![map_content_hash(&bytes)];
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game) = open_game(&running, &bytes).await;
    ended(&mut a, &mut b).await;
    // Its seats: `NoMapFile` (their installation has it, the replay names it by its hash).
    rejected(
        a.fetch_map(1, None).await.unwrap(),
        GameReject::NoMapFile {},
    );
    left(&running, [a, b], game).await;
    // The archive: none beside its replay, and a file put there is not served either (the table
    // decides by the content hash).
    let id = listed_id(&running, game).await;
    refused(fetched_by_id(&running, &id).await, Refusal::NoMapFile);
    let replay = (config.server.data.join("replays"))
        .join(format!("{id}.toml"))
        .with_extension("h3m");
    assert!(!replay.exists());
    fs::write(&replay, &bytes).unwrap();
    refused(fetched_by_id(&running, &id).await, Refusal::NoMapFile);
    running.shutdown().await;
}
