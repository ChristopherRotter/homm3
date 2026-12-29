//! A network game's saves over the wire (E24 M8, the second look; `docs/epics/E24-design-m8.md`
//! §8.63): a seat saves in its turn or another's and it alone hears it; each seat's automatic save
//! at the game's start and at the end of each of its turns; the refusals, the operator's `saves =
//! false` among them; a save dropped by whoever has its key; what a restart keeps; an ended game's
//! journal kept for a save while its replay is held back, and a game its last human left kept for
//! its automatic saves alone.

use std::fs;
use std::path::{Path, PathBuf};

use h3_contracts::PlayerId;
use h3_protocol::wire::game::{GameCommand, GameReject};
use h3_protocol::wire::save::SavedGame;
use h3_protocol::wire::setup::MapSummary;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};

use super::whole::{duel_map, goodbye_after, map_listed_as, next, rejoined, started_with};
use super::whole_end::{ends, with_goal};
use super::{archive_page, config, fast, greeted};
use crate::client::Client;
use crate::config::{self, Config, Limits};
use crate::journal::whole as journal;
use crate::{check, saves, start};

/// The test servers' configuration with the duel map offered, its games saved.
fn with_saves() -> Config {
    Config {
        maps: vec![config::MapOffer {
            saves: true,
            ..duel_map()
        }],
        ..config(fast())
    }
}

/// A save as its seat heard it.
#[derive(Debug, Clone)]
pub(super) struct Told {
    pub seq: Option<u32>,
    pub save: String,
    pub key: String,
    pub summary: MapSummary,
}

impl Told {
    /// What its list shows of the game.
    pub(super) fn game(&self) -> &SavedGame {
        self.summary.save.as_deref().expect("no save's summary")
    }
}

/// The next save `client` hears of, the messages before it skipped.
pub(super) async fn saved(client: &mut Client) -> Told {
    next(client, |m| match m {
        ServerMessage::GameSaved {
            seq,
            save,
            key,
            summary,
        } => Some(Told {
            seq,
            save,
            key,
            summary: *summary,
        }),
        _ => None,
    })
    .await
}

/// `client` asks to save its game as `name`, numbered `seq`.
pub(super) async fn asks(client: &mut Client, seq: u32, name: &str) {
    let name = name.to_owned();
    let save = ClientMessage::SaveGame { seq, name };
    client.send(&save).await.unwrap();
}

/// `client` ends its turn with a command numbered `seq`.
pub(super) async fn ends_turn(client: &mut Client, seq: u32) {
    let command = GameCommand::EndTurn {};
    let end = ClientMessage::GameCommand { seq, command };
    client.send(&end).await.unwrap();
}

/// The files in the directory `dir` below `config`'s data directory, in order.
pub(super) fn files(config: &Config, dir: &str) -> Vec<String> {
    files_in(&config.server.data.join(dir))
}

/// The files in the directory `dir`, in order.
pub(super) fn files_in(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir);
    let paths = entries.into_iter().flatten().map(|e| e.unwrap().path());
    let name = |path: PathBuf| path.file_name().unwrap().to_string_lossy().into_owned();
    let mut names: Vec<String> = paths.filter(|p| p.is_file()).map(name).collect();
    names.sort();
    names
}

/// The save `id`'s file.
pub(super) fn mark(config: &Config, id: &str) -> PathBuf {
    saves::dir(&config.server.data).join(format!("{id}.toml"))
}

/// The bytes of its journal the save `id` holds.
pub(super) fn bytes(config: &Config, id: &str) -> u64 {
    let text = fs::read_to_string(mark(config, id)).unwrap();
    toml::from_str::<saves::Mark>(&text).unwrap().bytes
}

/// The journal of the running game `game`.
fn running_journal(data: &Path, game: u32) -> PathBuf {
    journal::dir(data).join(format!("{game}.journal"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_saves_in_anyones_turn_and_the_others_hear_that_it_did() {
    let config = with_saves();
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    // The game's start: each seat its own automatic save, whose key is its token.
    for (client, player, token) in [(&mut a, 0, &t0), (&mut b, 1, &t1)] {
        let told = saved(client).await;
        assert_eq!((told.seq, &told.key), (None, token));
        assert_eq!(told.save, format!("{game}-{player}"));
        let save = told.game();
        assert_eq!(
            (save.name.as_str(), save.game, save.began),
            ("AUTOSAVE", game, 2)
        );
    }
    // Player 1 saves in player 0's turn.
    asks(&mut b, 5, "Friday").await;
    let friday = saved(&mut b).await;
    assert_eq!(
        (friday.seq, friday.game().name.as_str()),
        (Some(5), "Friday")
    );
    assert_eq!(friday.save, format!("{game}-1-1"));
    assert_eq!(friday.key.len(), 32);
    assert!(friday.key != t1 && friday.key != t0);
    // What a list shows: the map, the players as they stand, no name known here.
    let save = friday.game();
    assert_eq!((save.humans(), save.difficulty, save.duration), (2, 1, 10));
    assert!(save.seats.iter().all(|seat| seat.name.is_empty()));
    assert_eq!((friday.summary.size, friday.summary.levels), (36, 2));
    assert!(!friday.summary.name.is_empty());
    // Its file has neither the key nor a token.
    let text = fs::read_to_string(mark(&config, &friday.save)).unwrap();
    assert!(
        [&friday.key, &t0, &t1]
            .iter()
            .all(|secret| !text.contains(*secret))
    );
    // The journal up to there reads, whole lines, and grows on.
    let path = running_journal(&config.server.data, game);
    let at = bytes(&config, &friday.save);
    assert!(journal::read_to(&path, Some(at)).is_ok());
    assert!(journal::read_to(&path, Some(at - 1)).is_err());
    // Both hear that it was made and by whom, nothing else of it (v171); player 0's next save is its
    // own automatic one, at its turn's end, which nobody hears of.
    let by = |m: ServerMessage| match m {
        ServerMessage::GameSavedBy { player } => Some(player),
        ServerMessage::GameSaved { seq: Some(_), .. } => panic!("told the save"),
        _ => None,
    };
    for client in [&mut a, &mut b] {
        assert_eq!(next(client, by).await, 1);
    }
    ends_turn(&mut a, 0).await;
    let told = saved(&mut a).await;
    assert_eq!((told.seq, told.save.clone()), (None, format!("{game}-0")));
    assert!(bytes(&config, &told.save) > at);
    assert_eq!(bytes(&config, &friday.save), at, "a named one stays");
    // Player 1's goes with its own turn's end alone.
    let first = bytes(&config, &format!("{game}-1"));
    assert!(first <= at);
    ends_turn(&mut b, 0).await;
    let told = saved(&mut b).await;
    assert_eq!((told.seq, told.save.clone()), (None, format!("{game}-1")));
    assert!(bytes(&config, &told.save) > first);
    // Neither enters a record.
    a.send(&ClientMessage::FetchRecord { seq: 1 })
        .await
        .unwrap();
    let record = next(&mut a, |m| match m {
        ServerMessage::Record { record, .. } => Some(record),
        _ => None,
    });
    let record = record.await;
    assert!(!record.contains("GameSaved"), "{record}");
    // The same name again: the old one goes.
    asks(&mut b, 6, "Friday").await;
    let again = saved(&mut b).await;
    assert_eq!(again.save, format!("{game}-1-2"));
    assert!(!mark(&config, &friday.save).exists() && mark(&config, &again.save).exists());
    // Whoever has the key drops it, from any connection; a wrong key or id is answered alike.
    let mut other = greeted(&running).await;
    for (seq, save, key) in [
        (1, &again.save, &t1),
        (2, &friday.save, &friday.key),
        (3, &again.save, &again.key),
    ] {
        let (save, key) = (save.clone(), key.clone());
        let there = mark(&config, &again.save).exists();
        assert!(there);
        let drop = ClientMessage::DropSave { seq, save, key };
        other.send(&drop).await.unwrap();
        assert_eq!(other.recv().await, Some(ServerMessage::SaveDropped { seq }));
    }
    assert!(!mark(&config, &again.save).exists());
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_save_is_refused_with_the_game_going_on() {
    let config = Config {
        maps: vec![
            with_saves().maps.remove(0),
            config::MapOffer {
                id: String::from("no-way-back"),
                ..duel_map()
            },
        ],
        ..config(Limits {
            saves_per_seat: 1,
            ..fast()
        })
    };
    let running = start(&config).await.unwrap();
    let (mut a, _b, game, _) = started_with(&running, "duel-map", None).await;
    let refused = |m| match m {
        ServerMessage::Refused { reason } => Some(reason),
        ServerMessage::GameSaved { seq: Some(_), .. } => panic!("saved"),
        _ => None,
    };
    for name in ["", "two\nlines", &"x".repeat(61)] {
        asks(&mut a, 1, name).await;
        assert_eq!(next(&mut a, refused).await, Refusal::BadName);
    }
    asks(&mut a, 2, "a").await;
    assert_eq!(saved(&mut a).await.seq, Some(2));
    asks(&mut a, 3, "b").await;
    assert_eq!(next(&mut a, refused).await, Refusal::TooManySaves);
    // The disk refuses: a directory in the place of the file it would write.
    fs::create_dir_all(mark(&config, &format!("{game}-0-2")).join("x")).unwrap();
    asks(&mut a, 4, "a").await;
    assert_eq!(next(&mut a, refused).await, Refusal::SaveFailed);
    assert!(mark(&config, &format!("{game}-0-1")).exists());
    // The game goes on, no seat needed told.
    ends_turn(&mut a, 0).await;
    assert_eq!(saved(&mut a).await.seq, None);
    // A connection in no game.
    let mut other = greeted(&running).await;
    asks(&mut other, 9, "a").await;
    let answer = other.recv().await;
    let code = GameReject::NotSeated {};
    let (n, seq) = (0, 9);
    let unseated = ServerMessage::GameRejected { n, seq, code };
    assert_eq!(answer, Some(unseated));
    // A game under `saves = false`: told so in the lobby and at the join, no automatic save.
    let (mut c, mut d, game, [t0, _]) = started_with(&running, "no-way-back", None).await;
    asks(&mut c, 1, "a").await;
    let first = next(&mut c, |m| match m {
        ServerMessage::Refused { .. } | ServerMessage::GameSaved { .. } => Some(m),
        _ => None,
    });
    let reason = Refusal::SavesOff;
    assert_eq!(first.await, ServerMessage::Refused { reason });
    assert!(
        files(&config, "saves")
            .iter()
            .all(|f| !f.starts_with(&format!("{game}-")))
    );
    let saves = |maps: Vec<h3_protocol::wire::game::MapOffer>| {
        maps.iter().map(|map| map.saves).collect::<Vec<_>>()
    };
    let listed = super::whole::map_listed(&running).await.0;
    assert_eq!(saves(listed), [true, false]);
    c.close().await;
    let mut c = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 0,
        token: Some(t0),
    };
    c.send(&join).await.unwrap();
    let joined = c.recv().await;
    let Some(ServerMessage::GameJoined { saves, names, .. }) = joined else {
        panic!("{joined:?}")
    };
    assert_eq!((saves, names), (false, vec![String::new(), String::new()]));
    d.send(&ClientMessage::Leave {}).await.unwrap();
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decided_games_save_keeps_its_journal_and_holds_its_replay_back() {
    let (mut config, command) = with_goal();
    config.maps[0].saves = true;
    let running = start(&config).await.unwrap();
    // Open to spectators: its replay would be listed.
    let (mut a, mut b, game, _) = started_with(&running, "goal-map", Some(true)).await;
    asks(&mut b, 1, "Before").await;
    assert_eq!(saved(&mut b).await.seq, None);
    let before = saved(&mut b).await;
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    // Its automatic saves went, the named one's journal is kept; its replay is archived for the
    // operator alone, and a seat is told why it gets none.
    let own = format!("{}.toml", before.save);
    assert_eq!(files(&config, "saves"), std::slice::from_ref(&own));
    assert!(!running_journal(&config.server.data, game).exists());
    assert_eq!(files(&config, "saves/games"), [format!("{game}.journal")]);
    let closed = files(&config, "replays/closed");
    assert!(
        closed.len() == 1 && closed[0].starts_with("goal-map-game"),
        "{closed:?}"
    );
    assert_eq!(archive_page(&running, 0).await.0, 0);
    for seq in [3, 4] {
        let fetch = if seq == 3 {
            ClientMessage::FetchReplay { seq }
        } else {
            ClientMessage::FetchMap { seq }
        };
        a.send(&fetch).await.unwrap();
        let code = next(&mut a, |m| match m {
            ServerMessage::GameRejected { seq: s, code, .. } if s == seq => Some(code),
            _ => None,
        });
        assert_eq!(code.await, GameReject::SaveKept {});
    }
    // An ended game is not saved.
    asks(&mut b, 5, "After").await;
    let code = next(&mut b, |m| match m {
        ServerMessage::GameRejected { seq: 5, code, .. } => Some(code),
        _ => None,
    });
    assert_eq!(code.await, GameReject::GameOver {});
    running.shutdown().await;
    // A restart keeps it; the last key's drop takes the journal with it.
    let running = start(&config).await.unwrap();
    assert_eq!(files(&config, "saves/games").len(), 1);
    let mut other = greeted(&running).await;
    let (save, key) = (before.save, before.key);
    let drop = ClientMessage::DropSave { seq: 1, save, key };
    other.send(&drop).await.unwrap();
    other.recv().await.unwrap();
    assert!(files(&config, "saves").is_empty() && files(&config, "saves/games").is_empty());
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_its_last_human_left_is_kept_for_its_automatic_saves() {
    let config = with_saves();
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, [t0, _]) = started_with(&running, "duel-map", None).await;
    b.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    assert_eq!(goodbye_after(&mut b).await, GoodbyeReason::HandedOver);
    a.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::HandedOver);
    map_listed_as(&running, game, None).await;
    // No replay: the game may go on.
    assert!(files(&config, "replays/closed").is_empty());
    assert_eq!(files(&config, "saves/games"), [format!("{game}.journal")]);
    let own = [0, 1].map(|player| format!("{game}-{player}.toml"));
    assert_eq!(files(&config, "saves"), own);
    // From before either left.
    let path = journal::kept_dir(&config.server.data).join(format!("{game}.journal"));
    let at = bytes(&config, &format!("{game}-0"));
    let entries = journal::read_to(&path, Some(at)).unwrap().entries;
    let whole = journal::read(&path).unwrap().entries;
    let handed = |entries: &[h3_protocol::session::game::GameEntry]| {
        let system = |player| {
            let command = h3_game::SystemCommand::HandOver {
                player: PlayerId::new(player),
            };
            h3_protocol::session::game::GameEntry::Command(
                h3_game::Actor::System,
                h3_game::GameCommand::System(command),
            )
        };
        [0, 1].map(|player| entries.contains(&system(player)))
    };
    assert_eq!((handed(&entries), handed(&whole)), ([false; 2], [true; 2]));
    // Its seats' tokens open nothing but their saves.
    let mut back = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 0,
        token: Some(t0),
    };
    back.send(&join).await.unwrap();
    let answer = back.recv().await;
    let refused = |reason| Some(ServerMessage::Refused { reason });
    assert_eq!(answer, refused(Refusal::GameStopped));
    running.shutdown().await;
    // `check` counts them, by whether a Load takes them; a start works either way.
    let report = check::checked(Ok(config.clone()));
    let all = "2 saves of 1 game, 0 not to load.";
    assert!(report.text.lines().any(|l| l == all), "{}", report.text);
    let mut off = config.clone();
    off.maps[0].saves = false;
    let report = check::checked(Ok(off));
    let why = format!("Game {game}: 2 saves not to load: `duel-map` keeps no saves now");
    for line in [&why, "2 saves of 1 game, 2 not to load."] {
        assert!(report.text.lines().any(|l| l == line), "{}", report.text);
    }
    assert_eq!(report.code, 0, "{}", report.text);
    assert_eq!(files(&config, "saves"), own);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_keeps_the_saves_and_a_running_game_saves_on() {
    let config = with_saves();
    let running = start(&config).await.unwrap();
    let (mut a, _b, game, [t0, _]) = started_with(&running, "duel-map", None).await;
    asks(&mut a, 1, "Friday").await;
    saved(&mut a).await;
    let friday = saved(&mut a).await;
    running.shutdown().await;
    let before = files(&config, "saves");
    assert_eq!(before.len(), 3);
    let running = start(&config).await.unwrap();
    assert_eq!(files(&config, "saves"), before);
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    // No save for the restart: the next is its turn's end's.
    ends_turn(&mut a, 0).await;
    let told = saved(&mut a).await;
    assert_eq!((told.seq, told.save), (None, format!("{game}-0")));
    asks(&mut a, 2, "Friday").await;
    assert_eq!(saved(&mut a).await.save, format!("{game}-0-2"));
    assert!(!mark(&config, &friday.save).exists());
    map_listed_as(&running, game, Some(Phase::Running)).await;
    running.shutdown().await;
}
