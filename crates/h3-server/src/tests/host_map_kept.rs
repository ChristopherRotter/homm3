//! What keeps a host's stored map (E24 M8 T2c3a; ADR-0018 point 8 as amended at E24 M8 T2; the
//! retention T2c1 left to T2c3): a custom map's archived replay keeps a copy beside it
//! (`<id>.h3m`) and its stored file goes with the last journal that names it; a game of the same
//! map still running keeps it, its abandon lets it go; a shipped map is never kept beside its
//! replay; the archive drops a map with its replay; and the start removes a stored map no journal
//! names and a replay's map whose replay is gone, keeping the ones a void journal names.

use std::fs;
use std::path::{Path, PathBuf};

use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;

use super::host_map::custom;
use super::whole::{game_joined, goodbye_after, map_listed_as, next};
use super::whole_end::{ends, goal_map, golden};
use super::{config, fast, greeted};
use crate::config::{self, Config, Limits};
use crate::journal::whole as journal;
use crate::whole::host::{self, Key};
use crate::{Running, start};

/// The test servers' configuration with the rules for hosts' maps on the goal map's seed, room for
/// several games from the tests' one address, and `kept` replays at most.
pub(super) fn with_goal_rules(kept: usize) -> Config {
    let (seed, _) = golden();
    let rules = config::HostRules {
        seeds: Some((seed, 0)),
        ..custom()
    };
    Config {
        host_rules: vec![rules],
        ..config(Limits {
            games_per_address: 8,
            replays_kept: kept,
            ..fast()
        })
    }
}

/// The goal map's file.
pub(super) fn goal_bytes() -> Vec<u8> {
    fs::read(goal_map(golden().0).file).unwrap()
}

/// A client that uploaded `bytes` under the rules `custom` and holds the first seat of its game.
pub(super) async fn hosted(running: &Running, bytes: &[u8]) -> (crate::client::Client, u32) {
    let mut a = greeted(running).await;
    assert_eq!(
        a.upload_map(7, ("custom", 0, &[]), bytes).await.unwrap(),
        None
    );
    let Some(ServerMessage::GameCreated { seq: 7, game }) = a.recv().await else {
        panic!("not created")
    };
    game_joined(&mut a, game, 0).await;
    (a, game)
}

/// A game of the host's map `bytes` played to its end by two clients (the golden command ends it),
/// both gone after: its id.
pub(super) async fn played(running: &Running, bytes: &[u8]) -> u32 {
    let (mut a, game) = hosted(running, bytes).await;
    let mut b = greeted(running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, game, 1).await;
    let command = h3_protocol::map::game::command(&golden().1);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [&mut a, &mut b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
    for mut client in [a, b] {
        client.send(&ClientMessage::Leave {}).await.unwrap();
        assert_eq!(goodbye_after(&mut client).await, GoodbyeReason::Left);
    }
    map_listed_as(running, game, None).await;
    game
}

/// The archived replay of game `game` (closed to spectators: unlisted) in the data directory
/// `data`, if there is one.
pub(super) fn replay_of(data: &Path, game: u32) -> Option<PathBuf> {
    let marker = format!("custom-game{game}-");
    let dir = data.join("replays/closed");
    let paths = fs::read_dir(dir).into_iter().flatten();
    let mut paths = paths.map(|entry| entry.unwrap().path());
    paths.find(|path| {
        path.extension().is_some_and(|e| e == "toml") && path.to_string_lossy().contains(&marker)
    })
}

/// The files of `dir` by name; none if it does not exist.
fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten();
    let mut names: Vec<_> = (entries.map(|e| e.unwrap().file_name()))
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_custom_maps_replay_keeps_it_beside_and_its_stored_file_goes_with_the_last_journal() {
    let config = with_goal_rules(1);
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = goal_bytes();
    let hash = map_content_hash(&bytes);
    // A game of the map waits for its second seat: its journal names the stored file.
    let (mut waiting, second) = hosted(&running, &bytes).await;
    // Another game of the same map ends: its replay has the map beside it, the bytes uploaded,
    // and the stored file stays for the waiting game.
    let first = played(&running, &bytes).await;
    let replay = replay_of(&data, first).expect("no replay archived");
    let beside = replay.with_extension("h3m");
    assert_eq!(fs::read(&beside).unwrap(), bytes);
    assert!(
        host::file(&data, Key::of(&bytes)).exists(),
        "the waiting game's"
    );
    // The waiting game is abandoned: the last journal that named the stored file is gone, and so
    // is the file.
    waiting.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye_after(&mut waiting).await, GoodbyeReason::Left);
    map_listed_as(&running, second, None).await;
    assert!(
        !host::file(&data, Key::of(&bytes)).exists(),
        "{:?}",
        names(&host::dir(&data))
    );
    // The replay, as a client that has its map plays it: the map under the name the replay
    // gives it, `<hash>.h3m`.
    let maps = data.join("fetched");
    fs::create_dir_all(&maps).unwrap();
    fs::copy(&beside, maps.join(format!("{hash:016x}.h3m"))).unwrap();
    let verified = h3_files::adventure::verify_file(&replay, &config.content.packs, &maps);
    assert_eq!(verified.unwrap().commands, 1);
    // A third game: one replay kept, so the first's goes, its map with it.
    let third = played(&running, &bytes).await;
    let kept = replay_of(&data, third).expect("no replay archived");
    assert_eq!(fs::read(kept.with_extension("h3m")).unwrap(), bytes);
    assert!(!replay.exists() && !beside.exists());
    assert!(!host::file(&data, Key::of(&bytes)).exists());
    running.shutdown().await;
    // A restart keeps the archived replay and its map, and removes a map whose replay is gone (a
    // crash between the two writes).
    let closed = data.join("replays/closed");
    let alone = closed.join("custom-game99-00000000000000ff.h3m");
    fs::write(&alone, &bytes).unwrap();
    let again = start(&config).await.unwrap();
    again.shutdown().await;
    let stem = kept.file_stem().unwrap().to_string_lossy().into_owned();
    assert_eq!(
        names(&closed),
        [format!("{stem}.h3m"), format!("{stem}.toml")]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_shipped_maps_replay_has_no_map_beside_it() {
    let bytes = goal_bytes();
    let hash = map_content_hash(&bytes);
    // The goal map counted as shipped.
    let mut config = with_goal_rules(10);
    config.server.test_shipped = vec![hash];
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let game = played(&running, &bytes).await;
    let replay = replay_of(&data, game).expect("no replay archived");
    assert!(!replay.with_extension("h3m").exists());
    assert_eq!(names(&data.join("replays/closed")).len(), 1);
    assert!(!host::file(&data, Key::of(&bytes)).exists());
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stop_and_the_start_remove_the_stored_maps_no_journal_names() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = goal_bytes();
    // A game of the goal map starts: its journal names the stored file.
    let (a, game) = hosted(&running, &bytes).await;
    let mut b = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, game, 1).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    // A game of the duel map waits for its second seat.
    let duel = fs::read(super::root().join("fixtures/maps/e08-duel-36.h3m")).unwrap();
    let (c, waiting) = hosted(&running, &duel).await;
    map_listed_as(&running, waiting, Some(Phase::Waiting)).await;
    assert!(host::file(&data, Key::of(&duel)).exists());
    // The stop removes the journal of the game that never started, and its map with it.
    running.shutdown().await;
    drop((a, b, c));
    assert!(!host::file(&data, Key::of(&duel)).exists());
    assert!(host::file(&data, Key::of(&bytes)).exists());
    // Beside the started game's: a stored map no journal names (a crash between its store and its
    // journal), and one a void journal names (the operator's).
    let orphan = host::file(&data, Key::of(b"orphan"));
    fs::write(&orphan, b"orphan").unwrap();
    let path = journal::dir(&data).join(format!("{game}.journal"));
    let mut start_line = journal::read(&path).unwrap().start;
    start_line.game = 1000;
    start_line.map = Some(format!("{:#018x}", 0xee));
    let void = data.join("void");
    fs::create_dir_all(&void).unwrap();
    let line = serde_json::to_string(&start_line).unwrap();
    fs::write(
        void.join("1000-0000000000000001.journal"),
        format!("{line}\n"),
    )
    .unwrap();
    fs::write(host::file(&data, Key::Hash(0xee)), b"void").unwrap();
    // A file of another name in the store is no stored map: left alone. One a store cut short left
    // goes (E24 M8 T9).
    fs::write(host::dir(&data).join("notes.txt"), b"").unwrap();
    let part = format!("{}.part", Key::of(b"cut").file());
    fs::write(host::dir(&data).join(part), b"cu").unwrap();
    // The start restores the started game from its stored map and removes the orphan.
    let again = start(&config).await.unwrap();
    map_listed_as(&again, game, Some(Phase::Running)).await;
    again.shutdown().await;
    assert!(!orphan.exists());
    let mut left = [
        Key::Hash(0xee).file(),
        Key::of(&bytes).file(),
        String::from("notes.txt"),
    ];
    left.sort();
    assert_eq!(names(&host::dir(&data)), left);
}
