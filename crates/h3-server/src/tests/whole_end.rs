//! A hosted whole game's end (E16 M7 T2; GAM-END-007): two clients play a golden game that ends
//! (`goal-pickup-s1`: the first player picks up the map's goal); the server verifies it against its
//! journal and archives its replay as the CLI's file before the end is told, the lobby lists it
//! over, each seat downloads the replay (`FetchReplay`) and anyone the archived one
//! (`FetchArchived`), which verifies against the map alone; the journal is gone, every command is
//! refused, and the game leaves the lobby once its seats left. A stop between the ending command
//! and the archive (the journal holds the command, nothing was archived): the start re-runs the
//! journal and finishes the game at once, archived, not listed again. A journal changed on disk
//! while the game ran: the ended game is void, its journal and the replay as played in the void
//! directory, its replay withheld (`Unverified`).

use std::fs;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_game::Actor;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{GameCommand, GameEvent, GameReject};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};

use super::whole::{duel_map, goodbye_after, map_listed_as, next, rewrite, started_with};
use super::{archive_page, config, fast, fetched_archived, greeted, root};
use crate::client::Client;
use crate::config::{self, Config};
use crate::journal::whole as journal;
use crate::start;

/// The golden replay whose only command (the first player's move) picks up its map's goal and
/// ends the game.
const GOAL_REPLAY: &str = "fixtures/replays/adventure/goal-pickup-s1.toml";

/// Its map as the fixtures have it: the second player's colour is the computer's alone.
pub(super) const GOAL_MAP: &str = "e10-goal-pickup-36.h3m";

/// The directory of [`GOAL_MAP`] with its second player's colour a human's too (E24 M8 T10: a
/// server seats no human on a colour that is the computer's alone), else the same file, so that the
/// golden replay's command plays on it; written once.
pub(super) fn goal_maps() -> PathBuf {
    static MAPS: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let write = || {
        let limits = h3_map::Limits::default();
        let file = fs::read(root().join("fixtures/maps").join(GOAL_MAP)).unwrap();
        let mut map = h3_map::gunzip(&file, limits.max_map_bytes).unwrap();
        let humans = |map: &[u8]| {
            let raw = h3_map::read(&h3_map::writer::gzip(map), &limits).ok()?;
            Some(raw.players.map(|player| player.human))
        };
        let before = humans(&map).unwrap();
        // The byte that says a human may play the second player's.
        let flag = |at: &usize| {
            let mut changed = map.clone();
            changed[*at] ^= 1;
            let mut both = before;
            both[1] = true;
            before != both && humans(&changed) == Some(both)
        };
        let at = (0..256).find(flag).expect("the second player's flag");
        map[at] ^= 1;
        let maps = std::env::temp_dir().join(format!("h3-server-goal-{}", std::process::id()));
        fs::create_dir_all(&maps).unwrap();
        fs::write(maps.join(GOAL_MAP), h3_map::writer::gzip(&map)).unwrap();
        maps
    };
    MAPS.get_or_init(write).clone()
}

/// Its map ([`goal_maps`]'), offered as `goal-map` with the replay's seed, pinned by its hash.
pub(super) fn goal_map(seed: u64) -> config::MapOffer {
    let (_, map) = h3_files::adventure::read_map(&goal_maps(), GOAL_MAP).unwrap();
    config::MapOffer {
        id: String::from("goal-map"),
        file: goal_maps().join(GOAL_MAP),
        hash: format!("{:#018x}", map.content_hash),
        seeds: Some((seed, 0)),
        ..duel_map()
    }
}

/// The golden replay's seed and its only command, as the first player's.
pub(super) fn golden() -> (u64, h3_game::GameCommand) {
    let text = fs::read_to_string(root().join(GOAL_REPLAY)).unwrap();
    let replay = h3_files::adventure::parse_replay(&text).unwrap();
    let [(Actor::Player(player), command)] = &replay.commands[..] else {
        panic!("not one command of a player's: {:?}", replay.commands);
    };
    assert_eq!(*player, PlayerId::new(0));
    (replay.seed, command.clone())
}

/// The test servers' configuration with the goal map offered.
pub(super) fn with_goal() -> (Config, h3_game::GameCommand) {
    let (seed, command) = golden();
    let config = Config {
        maps: vec![goal_map(seed)],
        ..config(fast())
    };
    (config, command)
}

/// Whether `message` holds the game's `GameOver`.
pub(super) fn ends(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.iter().any(|e| matches!(e, GameEvent::GameOver { .. })))
}

/// The seat's replay, asked with `FetchReplay` numbered `seq`.
async fn fetched(client: &mut Client, seq: u32) -> String {
    client
        .send(&ClientMessage::FetchReplay { seq })
        .await
        .unwrap();
    next(client, |m| match m {
        ServerMessage::Replay { seq: s, replay, .. } if s == seq => Some(replay),
        _ => None,
    })
    .await
}

/// The archived replay's file of game `game` in `dir`, and its archive's id.
pub(super) fn archived(dir: &std::path::Path, game: u32) -> (PathBuf, String) {
    let marker = format!("goal-map-game{game}-");
    let mut found = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().contains(&marker));
    let path = found.next().expect("no replay archived");
    assert!(found.next().is_none());
    let id = path.file_stem().unwrap().to_string_lossy().into_owned();
    (path, id)
}

/// The replay at `path` verifies as the CLI verifies it, against its map alone (`config`'s first
/// offer's): its commands.
pub(super) fn verifies(path: &std::path::Path, config: &Config) -> usize {
    let maps = config.maps[0].file.parent().unwrap();
    let verified = h3_files::adventure::verify_file(path, &config.content.packs, maps).unwrap();
    verified.commands
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_whole_game_ends_its_replay_archived_and_downloaded() {
    let (config, command) = with_goal();
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    // Open to spectators: its replay is listed in the archive.
    let (mut a, mut b, game, _) = started_with(&running, "goal-map", Some(true)).await;
    // Before the end: `NotOver`, the map's fetch too (E24 M8 T2c3b).
    b.send(&ClientMessage::FetchReplay { seq: 0 })
        .await
        .unwrap();
    next(&mut b, |m| {
        matches!(
            m,
            ServerMessage::GameRejected {
                seq: 0,
                code: GameReject::NotOver {},
                ..
            }
        )
        .then_some(())
    })
    .await;
    let early = b.fetch_map(0, None).await.unwrap();
    assert!(
        matches!(
            early,
            Err(ServerMessage::GameRejected {
                code: GameReject::NotOver {},
                ..
            })
        ),
        "{early:?}"
    );
    let path = journal::dir(data).join(format!("{game}.journal"));
    assert!(path.exists());
    // The first player's move ends the game: both seats hear it.
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [&mut a, &mut b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
    // Verified and archived before the end was told: its journal is gone, its replay listed.
    assert!(!path.exists(), "the replay is the finished journal");
    let (file, id) = archived(&data.join("replays"), game);
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(verifies(&file, &config), 1);
    let (_, replays) = archive_page(&running, 0).await;
    assert!(
        replays
            .iter()
            .any(|r| r.id == id && r.game == game && r.offer == "goal-map")
    );
    let Some(ServerMessage::Replay { replay, .. }) = fetched_archived(&running, &id).await else {
        panic!("no archived replay")
    };
    assert_eq!(replay, text);
    // Each seat downloads it from the game; the lobby lists the game over.
    assert_eq!(fetched(&mut a, 1).await, text);
    assert_eq!(fetched(&mut b, 1).await, text);
    // An offer's map is no file the server serves (E24 M8 T2c3b): the replay names it, a client
    // has it.
    let map = a.fetch_map(1, None).await.unwrap();
    assert!(
        matches!(
            map,
            Err(ServerMessage::GameRejected {
                code: GameReject::NoMapFile {},
                ..
            })
        ),
        "{map:?}"
    );
    let mut lobby = greeted(&running).await;
    let map = lobby.fetch_map(1, Some(&id)).await.unwrap();
    assert!(
        matches!(
            map,
            Err(ServerMessage::Refused {
                reason: Refusal::NoMapFile
            })
        ),
        "{map:?}"
    );
    map_listed_as(&running, game, Some(Phase::Over)).await;
    // Every command is refused now, a pause too.
    let end_turn = ClientMessage::GameCommand {
        seq: 2,
        command: GameCommand::EndTurn {},
    };
    for message in [end_turn, ClientMessage::Pause { seq: 3 }] {
        let seq = match &message {
            ClientMessage::GameCommand { seq, .. } | ClientMessage::Pause { seq } => *seq,
            _ => unreachable!(),
        };
        a.send(&message).await.unwrap();
        next(&mut a, |m| match m {
            ServerMessage::GameRejected { seq: s, code, .. } if s == seq => {
                assert_eq!(code, GameReject::GameOver {});
                Some(())
            }
            _ => None,
        })
        .await;
    }
    // Once its seats left, the game leaves the lobby.
    for mut client in [a, b] {
        client.send(&ClientMessage::Leave {}).await.unwrap();
        assert_eq!(goodbye_after(&mut client).await, GoodbyeReason::Left);
    }
    map_listed_as(&running, game, None).await;
    running.shutdown().await;
    // Nothing of the game is restored; the archive is read back.
    let again = start(&config).await.unwrap();
    map_listed_as(&again, game, None).await;
    let (_, replays) = archive_page(&again, 0).await;
    assert!(replays.iter().any(|r| r.id == id));
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_whole_game_stopped_between_its_end_and_its_archive_is_finished_at_start() {
    let (config, command) = with_goal();
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    // Closed to spectators: its replay goes to the archive unlisted.
    let (a, b, game, [t0, _]) = started_with(&running, "goal-map", None).await;
    for client in [a, b] {
        client.close().await;
    }
    running.shutdown().await;
    // The journal as a stop leaves it between the ending command, durable, and the archive.
    let path = journal::dir(data).join(format!("{game}.journal"));
    let read = journal::read(&path).unwrap();
    let mut entries = read.entries.clone();
    entries.push(GameEntry::Numbered(PlayerId::new(0), 0, command));
    rewrite(data, &read.start, &entries);
    let running = start(&config).await.unwrap();
    // Finished at the start: archived, the journal gone, not listed again.
    assert!(!path.exists());
    map_listed_as(&running, game, None).await;
    let (file, id) = archived(&data.join("replays").join("closed"), game);
    assert_eq!(verifies(&file, &config), 1);
    let (_, replays) = archive_page(&running, 0).await;
    assert!(replays.iter().all(|r| r.game != game));
    assert_eq!(
        fetched_archived(&running, &id).await,
        Some(ServerMessage::Refused {
            reason: Refusal::NoSuchReplay
        })
    );
    // A seat that comes back finds no game.
    let mut back = greeted(&running).await;
    let rejoin = ClientMessage::GameJoin {
        game,
        player: 0,
        token: Some(t0),
    };
    back.send(&rejoin).await.unwrap();
    assert_eq!(
        back.recv().await,
        Some(ServerMessage::Refused {
            reason: Refusal::NoSuchGame
        })
    );
    back.close().await;
    running.shutdown().await;
}

/// Rewrites the seed in the first line of the journal at `path`, in place and at the same length,
/// as a fault on the disk would while the server appends to it.
fn flip_seed(path: &std::path::Path) {
    use std::io::{Seek, SeekFrom, Write};
    let text = fs::read_to_string(path).unwrap();
    let key = "seed = \\\"";
    let at = text.find(key).expect("no seed") + key.len();
    let digit = if &text[at..=at] == "1" { "2" } else { "1" };
    let mut file = fs::OpenOptions::new().write(true).open(path).unwrap();
    file.seek(SeekFrom::Start(u64::try_from(at).unwrap()))
        .unwrap();
    file.write_all(digit.as_bytes()).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_whole_game_whose_journal_changed_is_void_and_its_replay_withheld() {
    let (config, command) = with_goal();
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, _) = started_with(&running, "goal-map", Some(true)).await;
    let path = journal::dir(data).join(format!("{game}.journal"));
    flip_seed(&path);
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [&mut a, &mut b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
    // Withheld: `Unverified`, its map too (E24 M8 T2c3b); nothing archived.
    a.send(&ClientMessage::FetchReplay { seq: 1 })
        .await
        .unwrap();
    next(&mut a, |m| match m {
        ServerMessage::GameRejected { seq: 1, code, .. } => {
            assert_eq!(code, GameReject::Unverified {});
            Some(())
        }
        _ => None,
    })
    .await;
    let map = a.fetch_map(2, None).await.unwrap();
    assert!(
        matches!(
            map,
            Err(ServerMessage::GameRejected {
                code: GameReject::Unverified {},
                ..
            })
        ),
        "{map:?}"
    );
    let marker = format!("goal-map-game{game}-");
    let named = |dir: PathBuf| -> Vec<PathBuf> {
        fs::read_dir(dir)
            .into_iter()
            .flatten()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy();
                name.contains(&marker) || name.starts_with(&format!("{game}-"))
            })
            .collect()
    };
    assert_eq!(named(data.join("replays")), Vec::<PathBuf>::new());
    // The journal and the replay as played, its diagnosis first, are in the void directory.
    assert!(!path.exists());
    let void = named(data.join("void"));
    assert_eq!(void.len(), 2, "{void:?}");
    let played = void
        .iter()
        .find(|p| p.extension().unwrap() == "toml")
        .unwrap();
    let text = fs::read_to_string(played).unwrap();
    assert!(text.starts_with("# void: "), "{}", &text[..80]);
    // It is still over in the lobby until its seats leave.
    map_listed_as(&running, game, Some(Phase::Over)).await;
    for client in [a, b] {
        client.close().await;
    }
    map_listed_as(&running, game, None).await;
    running.shutdown().await;
}
