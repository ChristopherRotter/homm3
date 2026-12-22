//! The engine's identity in the journals and `h3-server check` (E22 M1 T2): what the check says of
//! each open game is what the next start makes of it, for battles and whole games; the check
//! changes nothing, works beside a running server and on a data directory that is not there, names
//! every fault that would stop a start, and tells no secret.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Seat, ServerMessage};

use super::whole::{goodbye_after, map_listed, map_listed_as, next, started_on, voided, with_map};
use super::whole_end::{ends, with_goal};
use super::{
    GAME_TIME, config, created, fast, goodbye, journal_file, listed, listed_as, play, play_turns,
    root,
};
use crate::check::{self, Report, VOID_GAMES};
use crate::config::{BotKind, Config, Ladder, LadderBot, Limits, Offer, Peer, Server};
use crate::{journal, start};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A version of another identity than this build's.
const FOREIGN: &str = "0.0.7";

/// Another version of this build's identity: another `y` of its `0.x`.
fn kin() -> String {
    let (identity, _) = VERSION.rsplit_once('.').unwrap();
    format!("{identity}.99")
}

/// The journal at `path` as an engine of version `version` would have written it.
fn written_by(path: &Path, version: &str) {
    let text = fs::read_to_string(path).unwrap();
    let ours = format!("engine = \\\"{VERSION}\\\"");
    assert_eq!(text.matches(&ours).count(), 1, "the replay's header");
    let theirs = format!("engine = \\\"{version}\\\"");
    fs::write(path, text.replace(&ours, &theirs)).unwrap();
}

/// Everything under `dir`: each file's bytes and last write, each directory.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Option<(Vec<u8>, Duration)>> {
    let mut found = BTreeMap::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path.clone());
                found.insert(path, None);
            } else {
                let written = fs::metadata(&path).unwrap().modified().unwrap();
                let written = written.duration_since(UNIX_EPOCH).unwrap();
                found.insert(path.clone(), Some((fs::read(&path).unwrap(), written)));
            }
        }
    }
    found
}

/// A check of `config`, which must leave its data directory as it is.
pub(super) fn checked(config: &Config) -> Report {
    let data = &config.server.data;
    let before = data.exists().then(|| tree(data));
    let report = check::checked(Ok(config.clone()));
    assert_eq!(data.exists().then(|| tree(data)), before, "{}", report.text);
    report
}

/// `config` with room for every game a test creates from its one address.
pub(super) fn roomy(config: Config) -> Config {
    Config {
        limits: Limits {
            games_per_address: 8,
            ..config.limits
        },
        ..config
    }
}

/// The report's line about game `game`.
pub(super) fn line(report: &Report, game: u32) -> &str {
    let start = format!("Game {game}: ");
    let mut lines = report.text.lines().filter(|l| l.starts_with(&start));
    let line = lines.next().unwrap_or_else(|| panic!("{}", report.text));
    assert!(lines.next().is_none(), "one line a game: {}", report.text);
    line
}

/// The seats' tokens, the seed and the server's key, none of which a report names.
fn secrets(data: &Path, journals: &[PathBuf]) -> Vec<String> {
    let mut secrets = vec![fs::read_to_string(data.join("server.key")).unwrap()];
    for path in journals {
        let text = fs::read_to_string(path).unwrap();
        let first: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        let tokens = first["tokens"].as_array().unwrap().iter();
        secrets.extend(tokens.filter_map(|t| t.as_str().map(str::to_owned)));
        let replay = first["replay"].as_str().unwrap();
        let seed = replay.lines().find_map(|l| l.strip_prefix("seed = \""));
        secrets.push(seed.unwrap().trim_end_matches('"').to_owned());
    }
    secrets.iter().map(|s| s.trim().to_owned()).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_says_of_each_battle_what_the_next_start_makes_of_it() {
    let mut config = roomy(config(fast()));
    config.server.checkpoint_every = 2;
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    // One goes on though another `y` wrote it, one another `x` wrote, one waits for its second
    // player, one's journal does not re-run to what was played, one is paused.
    let (mut kept, kin_game, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut kept, 1, 2).await;
    let (mut foreign, foreign_game, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut foreign, 2, 1).await;
    let (_waiting, waiting_game, _) = created(&running, "pvp", Seat::Attacker).await;
    let (mut changed, changed_game, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut changed, 3, 3).await;
    let (mut paused, paused_game, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut paused, 4, 1).await;
    paused.send(&ClientMessage::Pause { seq: 9 }).await.unwrap();
    assert_eq!(goodbye(&mut paused).await, GoodbyeReason::Paused);
    // The waiting game's journal as a crash leaves it: a stop would remove it.
    let waiting_text = fs::read_to_string(journal_file(data, waiting_game)).unwrap();
    running.shutdown().await;
    fs::write(journal_file(data, waiting_game), waiting_text).unwrap();
    written_by(&journal_file(data, kin_game), &kin());
    written_by(&journal_file(data, foreign_game), FOREIGN);
    let changed_path = journal_file(data, changed_game);
    let text = fs::read_to_string(&changed_path).unwrap();
    let hash = text.split("{\"Checkpoint\":{\"hash\":\"").nth(1).unwrap();
    let text = text.replacen(&hash[..18], "0x0000000000000001", 1);
    fs::write(&changed_path, text).unwrap();

    let journals: Vec<PathBuf> = [
        kin_game,
        foreign_game,
        waiting_game,
        changed_game,
        paused_game,
    ]
    .map(|game| journal_file(data, game))
    .to_vec();
    let secrets = secrets(data, &journals);
    let report = checked(&config);
    for secret in &secrets {
        assert!(!report.text.contains(secret), "{}", report.text);
    }
    assert_eq!(report.code, VOID_GAMES, "{}", report.text);
    let kept = line(&report, kin_game);
    assert!(
        kept.contains("battle `bot`; seats anonymous, bot; running, ") && kept.ends_with("; kept"),
        "{kept}"
    );
    let void = line(&report, foreign_game);
    let why = format!("; void: it was played on engine {FOREIGN} and this is engine {VERSION}: ");
    assert!(
        void.contains("seats anonymous, bot; running, ") && void.contains(&why),
        "{void}"
    );
    let waiting = line(&report, waiting_game);
    assert!(
        waiting.contains("`pvp`; seats anonymous, free; waiting, 0 commands; not kept: "),
        "{waiting}"
    );
    let diverged = line(&report, changed_game);
    assert!(
        diverged.contains("; void: its journal does not re-run to what was played: line "),
        "{diverged}"
    );
    let paused = line(&report, paused_game);
    assert!(
        paused.contains("; paused, ") && paused.ends_with("; kept"),
        "{paused}"
    );
    assert!(
        report
            .text
            .ends_with("The server starts. Open games: 5; kept 2, void 2, never started 1.\n"),
        "{}",
        report.text
    );

    // So does the start.
    let again = start(&config).await.unwrap();
    let games: Vec<(u32, Phase)> = (listed(&again).await.iter())
        .map(|g| (g.game, g.phase))
        .collect();
    assert_eq!(
        games,
        [(kin_game, Phase::Running), (paused_game, Phase::Paused)]
    );
    let mut void: Vec<String> = voided(data);
    void.sort();
    assert_eq!(void.len(), 2, "{void:?}");
    for (name, game) in void.iter().zip([foreign_game, changed_game]) {
        assert!(name.starts_with(&format!("{game}-")), "{void:?}");
    }
    assert!(!journal_file(data, waiting_game).exists());
    again.shutdown().await;
    // And the next check finds the two that went on, nothing to warn of.
    let report = checked(&config);
    assert_eq!(report.code, 0, "{}", report.text);
    assert_eq!(report.text.lines().count(), 3, "{}", report.text);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_says_of_each_whole_game_what_the_next_start_makes_of_it() {
    let config = roomy(with_map());
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (_a, _b, kin_game, _) = started_on(&running, "duel-map").await;
    let (_c, _d, foreign_game, _) = started_on(&running, "duel-map").await;
    let (mut e, _f, paused_game, _) = started_on(&running, "duel-map").await;
    e.send(&ClientMessage::Pause { seq: 1 }).await.unwrap();
    assert_eq!(goodbye_after(&mut e).await, GoodbyeReason::Paused);
    running.shutdown().await;
    let path = |game: u32| journal::whole::dir(data).join(format!("{game}.journal"));
    written_by(&path(kin_game), &kin());
    written_by(&path(foreign_game), FOREIGN);
    let secrets = secrets(
        data,
        &[path(kin_game), path(foreign_game), path(paused_game)],
    );

    let report = checked(&config);
    for secret in &secrets {
        assert!(!report.text.contains(secret), "{}", report.text);
    }
    assert_eq!(report.code, VOID_GAMES, "{}", report.text);
    let kept = line(&report, kin_game);
    assert!(
        kept.contains("whole game `duel-map`; seats anonymous, anonymous; running, ")
            && kept.ends_with("; kept"),
        "{kept}"
    );
    let why = format!("; void: it was played on engine {FOREIGN} and this is engine {VERSION}: ");
    assert!(
        line(&report, foreign_game).contains(&why),
        "{}",
        report.text
    );
    assert!(line(&report, paused_game).contains("; paused, 0 commands; kept"));

    let again = start(&config).await.unwrap();
    let games: Vec<(u32, Phase)> = (map_listed(&again).await.1.iter())
        .map(|g| (g.game, g.phase))
        .collect();
    assert_eq!(
        games,
        [(kin_game, Phase::Running), (paused_game, Phase::Paused)]
    );
    let void = voided(data);
    assert!(
        matches!(&void[..], [one] if one.starts_with(&format!("{foreign_game}-"))),
        "{void:?}"
    );
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_paused_game_past_its_deadline_is_void_to_a_check_and_the_next_sweep() {
    let base = with_map();
    let config = Config {
        limits: Limits {
            // The sweep runs at a quarter of it.
            paused_game_ms: 400,
            ..base.limits
        },
        ..base
    };
    let data = &config.server.data;
    let long = Config {
        limits: Limits {
            paused_game_ms: 0,
            ..config.limits
        },
        ..config.clone()
    };
    let running = start(&long).await.unwrap();
    let (mut battle, first, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut battle, 1, 1).await;
    battle.send(&ClientMessage::Pause { seq: 9 }).await.unwrap();
    assert_eq!(goodbye(&mut battle).await, GoodbyeReason::Paused);
    let (mut a, _b, second, _) = started_on(&running, "duel-map").await;
    a.send(&ClientMessage::Pause { seq: 1 }).await.unwrap();
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::Paused);
    running.shutdown().await;
    let report = checked(&long);
    assert_eq!(report.code, 0, "no deadline: {}", report.text);
    let paused_at = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    for path in [
        journal_file(data, first),
        journal::whole::dir(data).join(format!("{second}.journal")),
    ] {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(paused_at).unwrap();
    }
    let report = checked(&config);
    assert_eq!(report.code, VOID_GAMES, "{}", report.text);
    for game in [first, second] {
        let line = line(&report, game);
        assert!(
            line.contains("; paused, ") && line.contains("; void: abandoned: paused for 400 ms"),
            "{line}"
        );
    }
    let again = start(&config).await.unwrap();
    listed_as(&again, first, None).await;
    map_listed_as(&again, second, None).await;
    assert_eq!(voided(data).len(), 2);
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_past_a_lowered_limit_is_void_running_or_paused() {
    let config = roomy(config(fast()));
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (mut a, first, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut a, 5, 3).await;
    let (mut b, second, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut b, 5, 3).await;
    b.send(&ClientMessage::Pause { seq: 9 }).await.unwrap();
    assert_eq!(goodbye(&mut b).await, GoodbyeReason::Paused);
    running.shutdown().await;
    let lowered = Config {
        limits: Limits {
            commands_per_game: 2,
            ..config.limits
        },
        ..config.clone()
    };
    let report = checked(&lowered);
    assert_eq!(report.code, VOID_GAMES, "{}", report.text);
    for game in [first, second] {
        let line = line(&report, game);
        assert!(
            line.contains("; void: it reached the server's limit"),
            "{line}"
        );
    }
    let again = start(&lowered).await.unwrap();
    listed_as(&again, first, None).await;
    listed_as(&again, second, None).await;
    assert_eq!(voided(data).len(), 2);
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_that_ended_unarchived_is_kept_unless_it_does_not_verify() {
    let (config, command) = with_goal();
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    // No replay writes: the ended games' journals stay (E16 M2 T2, M7 T2).
    fs::write(data.join("replays"), "no directory").unwrap();
    let (battle, first, _) = created(&running, "bot", Seat::Attacker).await;
    let (_, seen) = tokio::time::timeout(GAME_TIME, play(battle, 5))
        .await
        .unwrap();
    assert!(matches!(seen.last(), Some(ServerMessage::GameEnded { .. })));
    let (mut a, _b, second, _) = started_on(&running, "goal-map").await;
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    running.shutdown().await;
    fs::remove_file(data.join("replays")).unwrap();
    let paths = [
        journal_file(data, first),
        journal::whole::dir(data).join(format!("{second}.journal")),
    ];
    assert!(paths.iter().all(|path| path.exists()));

    let report = checked(&config);
    assert_eq!(report.code, 0, "{}", report.text);
    for game in [first, second] {
        let line = line(&report, game);
        assert!(
            line.contains("; over, ") && line.contains("; kept: "),
            "{line}"
        );
    }
    let again = start(&config).await.unwrap();
    assert!(paths.iter().all(|path| !path.exists()), "archived");
    assert!(voided(data).is_empty());
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_beside_a_running_server_leaves_it_and_its_games_alone() {
    let config = config(fast());
    let running = start(&config).await.unwrap();
    let (mut a, game, _) = created(&running, "bot", Seat::Attacker).await;
    // The game waits for its player's command: nothing is written meanwhile.
    play_turns(&mut a, 5, 1).await;
    let report = checked(&config);
    assert_eq!(report.code, 0, "{}", report.text);
    assert!(line(&report, game).ends_with("; kept"), "{}", report.text);
    // The server has the directory's lock still, and the game goes on to its end.
    assert!(start(&config).await.is_err());
    assert_eq!(listed(&running).await[0].phase, Phase::Running);
    a.close().await;
    running.shutdown().await;
}

/// Beside a running server an account may register and play a rated game between the check's look
/// at the player log and at its ladder's: no fault. The player log is a pipe here, whose reader
/// waits for the test: it writes the game's line the moment the check looks for the accounts, and
/// gives it those from before.
#[cfg(unix)]
#[test]
fn an_account_registered_and_rated_during_a_check_is_no_fault() {
    let base = config(fast());
    let config = Config {
        ladders: vec![Ladder {
            id: String::from("arena"),
            name: String::from("Arena"),
            scenarios: vec![root().join("packs/synthetic/scenarios/duel.toml")],
            ..Ladder::default()
        }],
        ..base
    };
    let data = config.server.data.clone();
    let log = data.join("ladders/arena.log");
    let report = check::checked(Ok(config.clone()));
    assert_eq!(report.code, 0, "{}", report.text);
    fs::create_dir_all(data.join("ladders")).unwrap();
    fs::write(data.join("server.key"), "0f".repeat(32)).unwrap();
    fs::write(&log, "").unwrap();
    let players = data.join("players.log");
    let made = std::process::Command::new("mkfifo").arg(&players).status();
    assert!(made.unwrap().success());
    let server = {
        let (log, players) = (log.clone(), players.clone());
        std::thread::Builder::new().spawn(move || {
            // Opens once the check reads.
            let mut pipe = fs::File::options().write(true).open(players).unwrap();
            let season = "{\"Season\":{\"season\":1,\"ruleset\":\"0x0000000000000001\"}}\n";
            let game =
                "{\"NoShow\":{\"game\":1,\"replay\":\"r\",\"accounts\":[\"ann\",\"bob\"]}}\n";
            fs::write(log, format!("{season}{game}")).unwrap();
            let ann = "{\"Bot\":{\"login\":\"ann\",\"display\":\"Ann\"}}\n";
            std::io::Write::write_all(&mut pipe, ann.as_bytes()).unwrap();
        })
    };
    let report = check::checked(Ok(config));
    server.unwrap().join().unwrap();
    assert_eq!(report.code, 0, "{}", report.text);
    assert!(fs::read_to_string(&log).unwrap().contains("bob"));
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_check_makes_no_data_directory_and_says_what_a_start_would() {
    let bots = vec![LadderBot {
        login: String::from("rook"),
        display: String::from("Rook"),
        kind: BotKind::default(),
    }];
    let base = config(fast());
    let config = Config {
        ladders: vec![Ladder {
            id: String::from("arena"),
            name: String::from("Arena"),
            scenarios: vec![root().join("packs/synthetic/scenarios/duel.toml")],
            bots,
            ..Ladder::default()
        }],
        server: Server {
            bind: String::from("0.0.0.0:7777"),
            ..base.server.clone()
        },
        ..base
    };
    let report = checked(&config);
    assert_eq!(report.code, 0, "{}", report.text);
    for said in [
        "a new data directory",
        "a new key in",
        "ladder `arena`: season 1 starts",
        "no [server] public_url",
    ] {
        assert!(
            report
                .text
                .contains(&format!("The start would say: {said}")),
            "{said}"
        );
    }
    assert!(
        report
            .text
            .ends_with("The server starts. Open games: 0; kept 0, void 0, never started 0.\n")
    );
    assert!(!config.server.data.exists());
    // One that was in use has lost its key: a new identity.
    fs::create_dir_all(config.server.data.join("ladders")).unwrap();
    let report = checked(&config);
    let said = "The start would say: WARNING: no key in ";
    assert!(report.text.contains(said), "{}", report.text);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_names_every_fault_that_stops_a_start() {
    let base = with_map();
    let data = base.server.data.clone();
    fs::create_dir_all(data.join("games")).unwrap();
    fs::write(data.join("server.key"), "no key\n").unwrap();
    fs::write(data.join("players.log"), "{\"Nothing\":{}}\n").unwrap();
    fs::write(data.join("next-game"), "seven\n").unwrap();
    fs::write(data.join("games/1.journal"), "no journal\n").unwrap();
    let missing = Offer {
        id: String::from("missing"),
        scenario: root().join("packs/synthetic/scenarios/none.toml"),
        ..base.offers[0].clone()
    };
    let mut other = base.maps[0].clone();
    other.hash = String::from("0x0000000000000001");
    let config = Config {
        server: Server {
            bind: String::from("127.0.0.1"),
            ..base.server.clone()
        },
        offers: vec![missing],
        maps: vec![other],
        ladders: vec![Ladder {
            id: String::from("arena"),
            name: String::from("Arena"),
            scenarios: vec![root().join("packs/synthetic/scenarios/gone.toml")],
            ..Ladder::default()
        }],
        peers: vec![Peer {
            key: String::from("12"),
            address: String::from("ws://127.0.0.1:1"),
        }],
        ..base
    };
    let report = checked(&config);
    assert_eq!(report.code, 1, "{}", report.text);
    for fault in [
        "bind 127.0.0.1: ",
        "server.key: not a key",
        "peer 0: not a key",
        "players.log line 1: ",
        "gone.toml",
        "none.toml",
        "map `duel-map`: ",
        "next-game: not a game id",
    ] {
        let named = (report.text.lines()).any(|l| l.starts_with("Fault: ") && l.contains(fault));
        assert!(named, "{fault}: {}", report.text);
    }
    assert!(
        report
            .text
            .ends_with("The server does not start: 8 faults. No game was looked at.\n"),
        "{}",
        report.text
    );
    // The start stops at the first, the games' journals untouched.
    let first = start(&config).await.unwrap_err();
    assert!(first.why.0.contains("bind 127.0.0.1: "), "{first}");
    let mut bound = config.clone();
    bound.server.bind = String::from("127.0.0.1:0");
    let first = start(&bound).await.unwrap_err();
    assert!(first.why.0.contains("server.key: not a key"), "{first}");
    assert!(data.join("games/1.journal").exists());
    // A configuration that does not load is a fault alike.
    let unloaded = check::check(&data.join("none.toml"));
    assert_eq!(unloaded.code, 1);
    assert!(unloaded.text.contains("Fault: ") && unloaded.text.contains("none.toml"));
}

/// A configuration that starts but may not do what was meant (E22 M1 T6): the check says it, and
/// the start works.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_doubts_an_address_players_would_not_type_and_a_proxy_nobody_named() {
    let mut config = config(fast());
    let noted = |config: &Config| {
        let report = checked(config);
        assert_eq!(report.code, 0, "{}", report.text);
        let notes = (report.text.lines()).filter(|line| line.contains("[server] "));
        notes.map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(
        noted(&config),
        Vec::<String>::new(),
        "on this machine alone"
    );
    // At home: nobody reaches an address that the server does not listen on, whether the shipped
    // `trusted_proxies` is there or not.
    let near = vec![std::net::IpAddr::from([127, 0, 0, 1]).into()];
    for proxies in [Vec::new(), near.clone()] {
        config.server.trusted_proxies = proxies;
        config.server.bind = String::from("127.0.0.1:7878");
        config.server.public_url = Some(String::from("ws://192.168.1.5"));
        let notes = noted(&config);
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(
            notes[0].contains("this machine alone")
                && notes[0].ends_with("bind = \"0.0.0.0:7878\""),
            "{notes:?}"
        );
        assert!(
            notes[1].contains("write \"ws://192.168.1.5:7878\""),
            "{notes:?}"
        );
        config.server.bind = String::from("0.0.0.0:7878");
        let notes = noted(&config);
        assert!(
            notes.len() == 1 && notes[0].contains("names no port"),
            "{notes:?}"
        );
        config.server.public_url = Some(String::from("ws://192.168.1.5:7878"));
        assert_eq!(noted(&config), Vec::<String>::new(), "right");
        config.server.bind = String::from("[::1]:7878");
        assert!(noted(&config)[0].ends_with("bind = \"[::]:7878\""));
        for here in [
            "ws://localhost:7878",
            "ws://127.0.0.1:7878",
            "ws://[::1]:7878",
        ] {
            config.server.public_url = Some(String::from(here));
            assert_eq!(noted(&config), Vec::<String>::new(), "{here}");
        }
    }
    // A proxy at another address may pass it on, on a port of its own.
    config.server.trusted_proxies = vec![std::net::IpAddr::from([172, 31, 78, 2]).into()];
    config.server.public_url = Some(String::from("ws://h3.example.org"));
    assert_eq!(noted(&config), Vec::<String>::new(), "behind its proxy");
    config.server.trusted_proxies.clear();
    config.server.bind = String::from("127.0.0.1:0");

    config.server.public_url = Some(String::from("wss://H3.example.org/"));
    config.server.addresses = vec![String::from("wss://h3.example.org:443")];
    let notes = noted(&config);
    assert_eq!(notes.len(), 3, "{notes:?}");
    for (note, said) in notes.iter().zip([
        "public_url = \"wss://H3.example.org/\": only players who type it exactly so",
        "addresses = \"wss://h3.example.org:443\": only players who type it exactly so",
        "trusted_proxies names none: all players count as one address and share its 8 connections",
    ]) {
        assert!(note.contains(said), "{note}");
    }
    assert!(
        notes[..2]
            .iter()
            .all(|note| note.ends_with("people write \"wss://h3.example.org\""))
    );
    start(&config).await.unwrap().shutdown().await;

    config.server.public_url = Some(String::from("wss://h3.example.org"));
    config.server.addresses.clear();
    config.server.trusted_proxies = near;
    assert_eq!(noted(&config), Vec::<String>::new(), "behind its proxy");
    config.server.public_url = None;
    let notes = noted(&config);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("no [server] public_url"), "{notes:?}");
}
