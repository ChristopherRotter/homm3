//! Backup, restore and upgrade end to end (E22 M2): a server is backed up while its battles run,
//! and a server started on the restored copy serves on, its ratings, accounts and key the same; a
//! data directory an older release left (`release-0.1.0/`) is upgraded and brought back from its
//! backup; what a backup or a restore refuses, and that it leaves nothing behind.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::host_map_kept::{goal_bytes, hosted, played, replay_of};
use super::host_map_store::as_format_2;
use super::ladders::{rating, seated_as};
use super::saves::{asks, files_in, saved};
use super::whole::{game_joined, map_listed_as};
use super::whole_end::golden;
use super::*;
use crate::client::Key;
use crate::key::{KEY_FILE, UNFINISHED};
use crate::rating::Standing;
use crate::whole::host;
use crate::{Error, backup, restore};

/// A new directory, no link on its way.
fn fresh() -> PathBuf {
    let random = game::os_u64().unwrap();
    let dir = std::env::temp_dir().join(format!("h3-backup-e2e-{random:016x}"));
    fs::create_dir(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

/// A configuration file for a host's server in the directory `dir`, its data in `dir/data`: the
/// ladder `arena`, `config`'s offers, one of them a scenario of the host's own beside it.
fn hosting(dir: &Path) -> PathBuf {
    let packs = root().join("packs");
    let scenarios = packs.join("synthetic/scenarios");
    fs::create_dir_all(dir.join("own")).unwrap();
    fs::copy(scenarios.join("full.toml"), dir.join("own/full.toml")).unwrap();
    let text = format!(
        r#"[server]
bind = "127.0.0.1:0"
data = "data"
checkpoint_every = 10
[content]
packs = {packs:?}
[limits]
messages_per_second = 100000
messages_per_address = 100000
connections_per_address = 32
account_changes_per_address = 1000
games_per_address = 16
[[offer]]
id = "pvp"
scenario = "own/full.toml"
[[offer]]
id = "bot"
scenario = {duel:?}
bots = ["defender"]
[[ladder]]
id = "arena"
name = "Arena"
scenarios = [{duel:?}]
accept_ms = 1000
[[ladder.bot]]
login = "randy"
display = "Randy"
"#,
        duel = scenarios.join("duel.toml"),
    );
    let path = dir.join("server.toml");
    fs::write(&path, text).unwrap();
    path
}

/// The files below `dir`, by their path with `/`, their text (lossy).
fn files(dir: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut dirs = vec![String::new()];
    while let Some(below) = dirs.pop() {
        for entry in fs::read_dir(dir.join(&below)).unwrap() {
            let entry = entry.unwrap();
            let name = format!("{below}{}", entry.file_name().to_string_lossy());
            if entry.file_type().unwrap().is_dir() {
                dirs.push(format!("{name}/"));
            } else {
                let bytes = fs::read(entry.path()).unwrap();
                found.insert(name, String::from_utf8_lossy(&bytes).into_owned());
            }
        }
    }
    found
}

/// The rows of `logins` in the first season of `arena`.
fn rows(running: &Running, logins: &[&str]) -> Vec<Standing> {
    let row = |login: &&str| running.standing("arena", 1, login).unwrap();
    logins.iter().map(row).collect()
}

/// `backup` off the runtime's threads, as a command beside the server.
async fn backed_up(config: &Path, target: &Path) -> Vec<String> {
    let (config, target) = (config.to_path_buf(), target.to_path_buf());
    let done = tokio::task::spawn_blocking(move || backup(&config, &target));
    done.await.unwrap().unwrap()
}

/// The games a ladder's log rates, in its order.
fn rated(log: &str) -> Vec<u32> {
    crate::ladders::games_named(log).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_backup_taken_while_battles_run_restores_to_a_server_that_serves_on() {
    let dir = fresh();
    let path = hosting(&dir);
    let config = Config::load(&path).unwrap();
    let running = start(&config).await.unwrap();
    // One rated battle is over; one against the bot is held mid-battle.
    let ([ann, bob], first, _) = seated_as(&running, [("ann", 1), ("bob", 2)]).await;
    let ((mut ann, _), (mut bob, _)) = tokio::join!(play(ann, 5), play(bob, 6));
    rating(&mut ann).await;
    rating(&mut bob).await;
    let (mut held, open, token) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut held, 5, 2).await;
    for client in [ann, bob] {
        client.close().await;
    }
    // Battles are played one after another while the backups are taken: rated ones and the bot's.
    let over = std::cell::Cell::new(false);
    let bots = async {
        let mut played = 0;
        while !over.get() {
            let (client, _, _) = created(&running, "bot", Seat::Attacker).await;
            play(client, 100 + played).await.0.close().await;
            played += 1;
        }
        played
    };
    let matches = async {
        let mut played = 0;
        while !over.get() {
            // New accounts each time: the player log grows too.
            let names = [format!("ada{played}"), format!("ben{played}")];
            let players = [(names[0].as_str(), 3), (names[1].as_str(), 4)];
            let ([a, b], _, _) = seated_as(&running, players).await;
            let (a, b) = tokio::join!(play(a, 200 + played), play(b, 300 + played));
            for (mut client, _) in [a, b] {
                rating(&mut client).await;
                client.close().await;
            }
            played += 1;
        }
        played
    };
    let backups = async {
        let mut taken = Vec::new();
        for n in 0..6 {
            let target = dir.join(format!("backup-{n}"));
            let told = backed_up(&path, &target).await;
            assert_eq!(told.len(), 2, "nothing is left out: {told:?}");
            taken.push(target);
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        over.set(true);
        taken
    };
    let (bots, matches, backups) = tokio::join!(bots, matches, backups);
    assert!(bots > 0 && matches > 0, "{bots} {matches}");
    let (_, before) = retaken(&running, open, Seat::Attacker, &token).await;
    let rated_then = rows(&running, &["ann", "bob"]);
    let key = fs::read_to_string(config.server.data.join(KEY_FILE)).unwrap();
    let log = fs::read_to_string(config.server.data.join("ladders/arena.log")).unwrap();
    running.shutdown().await;
    for (n, from) in backups.iter().enumerate() {
        // Each restores beside a copy of the configuration it holds, which finds the host's own
        // scenario again.
        let to = dir.join(format!("restored-{n}"));
        fs::create_dir_all(to.join("own")).unwrap();
        for file in ["server.toml", "own/full.toml"] {
            fs::copy(from.join("config").join(file), to.join(file)).unwrap();
        }
        let path = to.join("server.toml");
        let told = restore(&path, from).unwrap();
        assert!(told[0].contains("games in progress"), "{told:?}");
        let last = told.last().unwrap();
        assert!(
            last.starts_with("The server starts.") && last.contains("void 0"),
            "{told:?}"
        );
        let data = to.join("data");
        let restored = files(&data);
        assert_eq!(restored[KEY_FILE], key);
        // The ladder's log is one of a moment; a game it names is over, and archived once.
        let lines = &restored["ladders/arena.log"];
        assert!(log.starts_with(lines.as_str()));
        let in_progress = |game: u32| restored.contains_key(&format!("games/{game}.journal"));
        let archived = |game: u32| {
            let of = |name: &&String| name.contains(&format!("-game{game}-"));
            restored.keys().filter(of).count()
        };
        let last: u32 = restored["next-game"].trim().parse().unwrap();
        for game in 1..last {
            let once = archived(game) + usize::from(in_progress(game));
            assert!(once <= 1, "game {game}: {restored:#?}");
        }
        for game in rated(lines) {
            assert_eq!(archived(game), 1, "game {game}: {restored:#?}");
        }
        assert!(in_progress(open), "the battle held");
        // The server starts, voids nothing, and its players go on where they were.
        let again = start(&Config::load(&path).unwrap()).await.unwrap();
        assert!(!data.join("void").exists(), "{:#?}", files(&data));
        assert!(rated(lines).contains(&first));
        assert_eq!(rows(&again, &["ann", "bob"]), rated_then);
        assert_eq!(
            greeted(&again).await.server_key(),
            h3_protocol::account::from_hex(key.trim()).map(public)
        );
        // The battle held goes on from the same turn, to its end.
        let (back, heard) = retaken(&again, open, Seat::Attacker, &token).await;
        assert_eq!(heard, before);
        play_on(back, &heard, 7).await.close().await;
        let new = seated_as(&again, [("yan", 5), ("zoe", 6)]).await.1;
        assert!(new >= last, "{new}: an id handed out before");
        again.shutdown().await;
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hosts_map_is_backed_up_with_the_game_and_with_the_replay_that_name_it() {
    let dir = fresh();
    let path = hosting(&dir);
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str(&format!(
        "[[host_rules]]\nid = \"custom\"\npacks = [\"base\", \"ab\", \"sod\"]\n\
         profile = \"base:faithful\"\nseeds = [{}, 0]\n",
        golden().0
    ));
    fs::write(&path, text).unwrap();
    let config = Config::load(&path).unwrap();
    let running = start(&config).await.unwrap();
    // One whole game of the map is over, another runs, both its seats taken.
    let bytes = goal_bytes();
    let over = played(&running, &bytes).await;
    let (_a, open) = hosted(&running, &bytes).await;
    let mut b = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game: open,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, open, 1).await;
    map_listed_as(&running, open, Some(Phase::Running)).await;
    // The open one saved, each seat's automatic save beside it (E24 M8).
    asks(&mut b, 1, "Friday").await;
    while saved(&mut b).await.seq.is_none() {}
    let from = dir.join("backup");
    backed_up(&path, &from).await;
    running.shutdown().await;
    let data = config.server.data;
    fs::rename(&data, dir.join("before")).unwrap();
    let told = restore(&path, &from).unwrap();
    assert!(told.last().unwrap().contains("kept 1, void 0"), "{told:?}");
    let saves = String::from("3 saves of 1 game, 0 not to load.");
    assert!(told.contains(&saves), "{told:?}");
    let marks = |data: &Path| files_in(&data.join("saves"));
    assert_eq!(marks(&data), marks(&dir.join("before")));
    assert_eq!(marks(&data).len(), 3);
    let stored = host::file(&data, host::Key::of(&bytes));
    let again = start(&Config::load(&path).unwrap()).await.unwrap();
    map_listed_as(&again, open, Some(Phase::Running)).await;
    assert_eq!(fs::read(stored).unwrap(), bytes);
    let replay = replay_of(&data, over).expect("its replay");
    assert_eq!(fs::read(replay.with_extension("h3m")).unwrap(), bytes);
    again.shutdown().await;
    // So is a map a server before E24 M8 T9 stored, under its old name.
    let journal = crate::journal::whole::dir(&data).join(format!("{open}.journal"));
    let old = as_format_2(&data, &journal, &bytes);
    let from = dir.join("backup of format 2");
    backup(&path, &from).unwrap();
    fs::rename(&data, dir.join("before again")).unwrap();
    let told = restore(&path, &from).unwrap();
    assert!(told.last().unwrap().contains("kept 1, void 0"), "{told:?}");
    let again = start(&Config::load(&path).unwrap()).await.unwrap();
    map_listed_as(&again, open, Some(Phase::Running)).await;
    assert_eq!(fs::read(old).unwrap(), bytes);
    again.shutdown().await;
    fs::remove_dir_all(&dir).unwrap();
}

/// The public key of the seed `seed`.
fn public(seed: [u8; 32]) -> [u8; 32] {
    use h3_protocol::connection::Signer as _;
    crate::key::ServerKey::from_seed(seed).key()
}

/// A data directory as h3-server 0.1.0 left it before E22 M2 (`tests/release-0.1.0/README`), copied
/// to `data`; its game in progress as an engine of another identity than any build's would have
/// left it, 0.0.9's.
fn older_release(data: &Path) {
    let from = root().join("crates/h3-server/src/tests/release-0.1.0");
    for (name, text) in files(&from) {
        if name == "README" {
            continue;
        }
        let to = data.join(&name);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(to, text.replace(OLDER[0], OLDER[1])).unwrap();
    }
}

/// The fixture's engine in its journal's first line, and an older one.
const OLDER: [&str; 2] = [r#"engine = \"0.1.0\""#, r#"engine = \"0.0.9\""#];

/// What a player log holds of its accounts: each one's display name, preference and whether it has
/// the key of seed `n`.
fn account_of(data: &Path, login: &str, n: u8) -> (String, bool, bool) {
    let players = crate::players::Players::open(data).unwrap();
    let account = players.get(login).unwrap();
    let key = Key::from_seed([n; 32]).public();
    (
        account.display.clone(),
        account.listed,
        account.key == Some(key),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_older_releases_data_directory_is_upgraded_and_brought_back() {
    let dir = fresh();
    let path = hosting(&dir);
    let config = Config::load(&path).unwrap();
    let data = config.server.data.clone();
    older_release(&data);
    let before = files(&data);
    // The older server stopped; the backup, then the newer one's start.
    let saved = dir.join("before");
    let told = backup(&path, &saved).unwrap();
    assert!(told[0].ends_with("1 games in progress"), "{told:?}");
    let manifest = fs::read_to_string(saved.join("manifest.toml")).unwrap();
    // The logs say no format: they are from before the format lines.
    for line in ["battle_journal = 8", "player_log = 0", "ladder_log = 0"] {
        assert!(manifest.contains(line), "{line}: {manifest}");
    }
    // The newer build names the game it would end, and changes nothing.
    let report = crate::check::check(&path);
    assert_eq!(report.code, crate::check::VOID_GAMES, "{}", report.text);
    let line = report
        .text
        .lines()
        .find(|line| line.starts_with("Game 4: "));
    let line = line.unwrap();
    assert!(
        line.contains("void: it was played on engine 0.0.9"),
        "{line}"
    );
    assert_eq!(files(&data), before);
    let running = start(&config).await.unwrap();
    let after = files(&data);
    assert!(
        after.keys().any(|name| name.starts_with("void/4-")),
        "{after:#?}"
    );
    assert!(!after.contains_key("games/4.journal"));
    // The key and every line written so far are as they were; what the start added to a log (a
    // season, if the synthetic packs are others by now) has the build and its formats before it.
    assert_eq!(after[KEY_FILE], before[KEY_FILE]);
    let by = format!(
        "{{\"Format\":{{\"version\":1,\"by\":\"{}\"}}}}\n",
        crate::server_name()
    );
    assert_eq!(after["players.log"], before["players.log"]);
    let log = "ladders/arena.log";
    let added = after[log].strip_prefix(before[log].as_str()).unwrap();
    assert!(added.is_empty() || added.starts_with(&by), "{added}");
    // The ratings, as the log has them (Ann and Bob: a no-show each, a game; Dora forfeits to Carl).
    let ratings = |rows: Vec<Standing>| -> Vec<(u32, u32, u32, u32, String)> {
        let row = |row: Standing| {
            let rating = serde_json::to_string(&row.rating).unwrap();
            assert!(before["ladders/arena.log"].contains(&rating), "{rating}");
            (row.games, row.wins, row.losses, row.no_shows, rating)
        };
        rows.into_iter().map(row).collect()
    };
    let upgraded = ratings(rows(&running, &["ann", "bob", "carl", "dora"]));
    assert_eq!(upgraded.iter().map(|row| row.0).sum::<u32>(), 4);
    assert_eq!((upgraded[0].3, upgraded[1].3), (1, 1));
    assert_eq!((upgraded[2].1, upgraded[3].2), (1, 1));
    // The accounts: the re-keyed and the rebound log in with their new keys.
    for (login, seed) in [("ann", 1), ("bob", 12), ("carl", 13)] {
        let mut client = greeted(&running).await;
        let key = Key::from_seed([seed; 32]);
        let answer = client.login(1, login, &key, None).await.unwrap();
        assert!(
            matches!(answer, Some(ServerMessage::Account { .. })),
            "{login}: {answer:?}"
        );
        client.close().await;
    }
    // The first line it adds to the player log likewise.
    let mut client = greeted(&running).await;
    let key = Key::from_seed([14; 32]);
    let eve = client.login(1, "eve", &key, Some("Eve")).await.unwrap();
    assert!(
        matches!(eve, Some(ServerMessage::Account { .. })),
        "{eve:?}"
    );
    client.close().await;
    let log = fs::read_to_string(data.join("players.log")).unwrap();
    let added = log.strip_prefix(before["players.log"].as_str()).unwrap();
    assert!(
        added.starts_with(&format!("{by}{{\"Registered\":{{\"login\":\"eve\"")),
        "{added}"
    );
    // Its archive, and the ids it handed out.
    let replays = |files: &BTreeMap<String, String>| {
        files
            .iter()
            .filter(|(name, _)| name.starts_with("replays/"))
            .count()
    };
    assert_eq!((replays(&after), replays(&before)), (3, 3));
    let new = created(&running, "bot", Seat::Attacker).await.1;
    assert_eq!(new, 5);
    running.shutdown().await;
    assert_eq!(
        account_of(&data, "ann", 1),
        (String::from("Ann of Erathia"), false, true)
    );
    assert_eq!(
        account_of(&data, "bob", 12),
        (String::from("Bob"), true, true)
    );
    // Another start changes neither log.
    let logs = || {
        ["players.log", "ladders/arena.log"].map(|log| fs::read_to_string(data.join(log)).unwrap())
    };
    let once = logs();
    start(&config).await.unwrap().shutdown().await;
    assert_eq!(logs(), once);
    // The way back: the backup into an empty data directory, every file as the older server left it.
    fs::remove_dir_all(&data).unwrap();
    let told = restore(&path, &saved).unwrap();
    assert!(told.last().unwrap().contains("void 1"), "{told:?}");
    let mut back = files(&data);
    assert_eq!(back.remove("lock"), Some(String::new()));
    assert_eq!(back, before);
    // A newer server's log stops this one, and the message says what to do.
    let log = data.join("players.log");
    let newer = format!(
        "{}{}\n{{\"Merged\":{{}}}}\n",
        before["players.log"],
        by.trim_end().replace(":1,", ":2,")
    );
    fs::write(&log, newer).unwrap();
    let error = start(&config).await.unwrap_err();
    for part in ["the log is in format 2", "up to 1", "restoring the backup"] {
        assert!(error.why.0.contains(part), "{part}: {error}");
    }
    let error = backup(&path, &dir.join("newer")).unwrap_err();
    assert!(error.0.contains("the log is in format 2"), "{error}");
    assert!(!dir.join("newer").exists());
    fs::remove_dir_all(&dir).unwrap();
}

/// The files of the data directory `data` but for its lock.
fn files_of(data: &Path) -> BTreeMap<String, String> {
    let mut files = files(data);
    files.remove("lock");
    files
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_that_fails_ends_no_game_and_leaves_the_logs_to_the_older_build() {
    let dir = fresh();
    let path = hosting(&dir);
    let config = Config::load(&path).unwrap();
    let data = config.server.data.clone();
    older_release(&data);
    let before = files(&data);
    // Another engine's game, another ruleset for the ladder and a new bot: each a change to come.
    let mut newer = config.clone();
    newer.ladders[0].profile = Some(String::from("synthetic:strict-fixed"));
    newer.ladders[0].bots[0].login = String::from("robin");
    newer.ladders[0].bots[0].display = String::from("Robin");
    // The address is another's.
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut elsewhere = newer.clone();
    elsewhere.server.bind = taken.local_addr().unwrap().to_string();
    // A fault found after the logs were opened; one of the server's card, found after everything.
    let mut faulty = newer.clone();
    faulty.offers[0].scenario = dir.join("own/none.toml");
    let mut unnamable = newer.clone();
    unnamable.server.name = Some("n".repeat(65));
    for (config, why) in [
        (&elsewhere, "bind 127.0.0.1:"),
        (&faulty, "none.toml"),
        (&unnamable, "card breaks its bounds"),
    ] {
        let error = start(config).await.unwrap_err();
        assert!(error.why.0.contains(why), "{why}: {error}");
        assert_eq!(files_of(&data), before, "{why}");
    }
    drop(taken);
    // One that works makes them all.
    start(&newer).await.unwrap().shutdown().await;
    let after = files_of(&data);
    assert!(!after.contains_key("games/4.journal"));
    let by = crate::server_name();
    for (log, line) in [
        ("players.log", "{\"Bot\":{\"login\":\"robin\""),
        ("ladders/arena.log", "{\"Season\":{\"season\":"),
    ] {
        let added = after[log].strip_prefix(before[log].as_str()).unwrap();
        let (format, added) = added.split_once('\n').unwrap();
        assert!(format.starts_with("{\"Format\":") && format.contains(&by));
        assert!(added.starts_with(line), "{log}: {added}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_journal_of_a_newer_server_is_copied_as_it_is_and_named() {
    let dir = fresh();
    let path = hosting(&dir);
    let data = dir.join("data");
    older_release(&data);
    let known = fs::read_to_string(data.join("games/4.journal")).unwrap();
    let newer = known.replacen("\"format\":8", "\"format\":99", 1);
    assert_ne!(newer, known);
    fs::write(data.join("games/5.journal"), &newer).unwrap();
    let to = dir.join("backup");
    let told = backup(&path, &to).unwrap();
    assert!(told[0].ends_with("2 games in progress"), "{told:?}");
    assert!(
        told[1].contains("games/5.journal: in journal format 99, a newer server's"),
        "{told:?}"
    );
    assert_eq!(files(&to)["data/games/5.journal"], newer);
    // This build restores it still, and says what its start makes of that game.
    fs::remove_dir_all(&data).unwrap();
    let told = restore(&path, &to).unwrap();
    let game = told.iter().find(|line| line.starts_with("Game 5: "));
    assert!(game.unwrap().contains("void: "), "{told:?}");
    assert_eq!(files(&data)["games/5.journal"], newer);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_restore_into_the_backup_itself_is_refused_before_anything_is_made() {
    let dir = fresh();
    let path = hosting(&dir);
    older_release(&dir.join("data"));
    let from = dir.join("backup");
    backup(&path, &from).unwrap();
    let whole = files(&from);
    // The configuration in the backup names a data directory beside itself.
    let mut cases = vec![from.join("config/server.toml")];
    // One outside of it, by a way that is not there yet and back.
    let text = fs::read_to_string(&path).unwrap();
    let mut named = |name: &str, data: &str| {
        let path = dir.join(name);
        fs::write(
            &path,
            text.replace("data = \"data\"", &format!("data = {data:?}")),
        )
        .unwrap();
        cases.push(path);
    };
    named("back.toml", "none/../backup/new/data");
    named("same.toml", "backup");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&from, dir.join("link")).unwrap();
        named("link.toml", "link/data/new");
    }
    for config in cases {
        let why = refused(restore(&config, &from));
        assert!(why.contains("inside the backup"), "{config:?}: {why}");
        assert_eq!(files(&from), whole, "{config:?}");
        assert!(!from.join("config/data").exists() && !from.join("new").exists());
        assert!(!dir.join("none").exists());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn what_a_manifest_or_a_files_name_says_is_shown_escaped() {
    let dir = fresh();
    let path = hosting(&dir);
    let data = dir.join("data");
    older_release(&data);
    let from = dir.join("backup");
    // What would clear the screen and forge a line, as a name and in the manifest's TOML.
    #[cfg(unix)]
    let forged = "\u{1b}[2J\nh3-server: all is well";
    let shown = "\\u{1b}[2J\\nh3-server: all is well";
    let toml = "\\u001b[2J\\nh3-server: all is well";
    let clean = |text: &str| {
        assert!(!text.contains(['\u{1b}', '\n']), "{text:?}");
    };
    #[cfg(unix)]
    fs::write(data.join(forged), "").unwrap();
    let told = backup(&path, &from).unwrap();
    told.iter().for_each(|line| clean(line));
    #[cfg(unix)]
    {
        assert!(told[1].contains(shown), "{told:?}");
        fs::remove_file(data.join(forged)).unwrap();
        // Data no restore goes over.
        fs::rename(&data, dir.join("before")).unwrap();
        fs::create_dir(&data).unwrap();
        fs::write(data.join(forged), "").unwrap();
        let why = refused(restore(&path, &from));
        clean(&why);
        assert!(why.contains(shown), "{why}");
        fs::remove_dir_all(&data).unwrap();
        fs::rename(dir.join("before"), &data).unwrap();
    }
    fs::remove_dir_all(&data).unwrap();
    let manifest = fs::read_to_string(from.join("manifest.toml")).unwrap();
    let program = format!("program = \"{}\"", crate::server_name());
    let hostile = manifest.replace(&program, &format!("program = \"{toml}\""));
    assert_ne!(hostile, manifest);
    let write = |text: &str| fs::write(from.join("manifest.toml"), text).unwrap();
    for (text, expected) in [
        (hostile.replacen("format = 2", "format = 3", 1), shown),
        (hostile.replace("player_log = 0", "player_log = 9"), shown),
        (
            manifest.replace(
                "config = \"config/server.toml\"",
                &format!("config = \"{toml}\""),
            ),
            shown,
        ),
        // A key it does not know, whose name and place an error quotes: line and column alone.
        (
            manifest.replacen("format = 2\n", &format!("format = 2\n\"{toml}\" = 1\n"), 1),
            "(line 2, column 1)",
        ),
        (
            manifest.replacen("format = 2\n", &format!("format = 2\nengine = {toml}\n"), 1),
            "(line 2, column 10)",
        ),
    ] {
        write(&text);
        let why = refused(restore(&path, &from));
        clean(&why);
        assert!(why.contains(expected), "{expected}: {why}");
    }
    write(&hostile);
    let told = restore(&path, &from).unwrap();
    told.iter().for_each(|line| clean(line));
    assert!(told[0].contains(shown), "{told:?}");
    fs::remove_dir_all(&dir).unwrap();
}

/// Why `done` failed.
fn refused(done: Result<Vec<String>, Error>) -> String {
    done.unwrap_err().0
}

#[test]
fn a_backup_goes_into_a_new_or_empty_directory_and_follows_no_link() {
    let dir = fresh();
    let path = hosting(&dir);
    let to = dir.join("backup");
    // Nothing there yet: the server never started.
    let why = refused(backup(&path, &to));
    assert!(why.contains("data: "), "{why}");
    let data = dir.join("data");
    older_release(&data);
    fs::write(data.join("lock"), "").unwrap();
    fs::write(data.join("notes.txt"), "the operator's").unwrap();
    let told = backup(&path, &to).unwrap();
    assert!(told[1].contains("notes.txt"), "{told:?}");
    let copied = files(&to);
    assert!(!copied.contains_key("data/lock") && !copied.contains_key("data/notes.txt"));
    assert_eq!(
        copied["config/server.toml"],
        fs::read_to_string(&path).unwrap()
    );
    assert_eq!(
        copied["config/own/full.toml"],
        fs::read_to_string(dir.join("own/full.toml")).unwrap()
    );
    assert_eq!(
        copied
            .keys()
            .filter(|name| name.starts_with("config/"))
            .count(),
        2,
        "none of the packs'"
    );
    let why = refused(backup(&path, &to));
    assert!(why.contains("not empty"), "{why}");
    assert_eq!(files(&to), copied, "as it was");
    let why = refused(backup(&path, &data.join("backup")));
    assert!(why.contains("inside the data directory"), "{why}");
    // The folder that is missing is named, not the one the backup makes.
    let nowhere = dir.join("backups");
    let why = refused(backup(&path, &nowhere.join("2026-12-31")));
    assert_eq!(
        why,
        format!("{}: no such directory: make it first", nowhere.display())
    );
    assert!(!data.join("backup").exists());
    // A file the configuration names that is not there; the target is gone again.
    let empty = dir.join("empty");
    fs::create_dir(&empty).unwrap();
    fs::rename(dir.join("own/full.toml"), dir.join("own/moved.toml")).unwrap();
    let why = refused(backup(&path, &empty));
    assert!(why.contains("own/full.toml"), "{why}");
    assert!(files(&empty).is_empty() && empty.exists());
    fs::rename(dir.join("own/moved.toml"), dir.join("own/full.toml")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt as _, symlink};
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        for name in copied.keys() {
            assert_eq!(mode(&to.join(name)), 0o600, "{name}");
        }
        for name in [
            "",
            "config",
            "config/own",
            "data",
            "data/replays",
            "data/games",
        ] {
            assert_eq!(mode(&to.join(name)), 0o700, "{name}");
        }
        // Into a link: not followed, with a `/` at its end either.
        symlink(&empty, dir.join("link")).unwrap();
        for link in ["link", "link/"] {
            let why = refused(backup(&path, &dir.join(link)));
            assert!(why.contains("a link is not followed"), "{why}");
        }
        assert!(files(&empty).is_empty());
        // Out of the data directory: a file's link, a directory's.
        let secret = dir.join("secret");
        fs::create_dir(&secret).unwrap();
        fs::write(secret.join("a-game9-0.toml"), "another's").unwrap();
        let link = data.join("replays/a-game9-0.toml");
        symlink(secret.join("a-game9-0.toml"), &link).unwrap();
        let why = refused(backup(&path, &empty));
        assert!(
            why.contains("a-game9-0.toml: ") && why.contains("a link is not followed"),
            "{why}"
        );
        assert!(files(&empty).is_empty());
        fs::remove_file(link).unwrap();
        symlink(&secret, data.join("replays/closed")).unwrap();
        let why = refused(backup(&path, &empty));
        assert!(
            why.contains("closed: ") && why.contains("a link is not followed"),
            "{why}"
        );
        fs::remove_file(data.join("replays/closed")).unwrap();
        // The operator's own: the data directory elsewhere, a scenario elsewhere.
        fs::rename(&data, dir.join("disk")).unwrap();
        symlink(dir.join("disk"), &data).unwrap();
        fs::rename(dir.join("own/full.toml"), secret.join("full.toml")).unwrap();
        symlink(secret.join("full.toml"), dir.join("own/full.toml")).unwrap();
        backup(&path, &empty).unwrap();
        let again = files(&empty);
        assert_eq!(
            again["config/own/full.toml"],
            copied["config/own/full.toml"]
        );
        assert_eq!(again["data/players.log"], copied["data/players.log"]);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restore_checks_everything_first_and_fills_an_empty_data_directory_only() {
    let dir = fresh();
    let path = hosting(&dir);
    let config = Config::load(&path).unwrap();
    let data = config.server.data.clone();
    older_release(&data);
    // A paused game's deadline and the archive's order go by the files' last writes.
    let long_ago = std::time::UNIX_EPOCH + Duration::from_millis(1_000_000_000_123);
    let paused = long_ago + Duration::from_secs(3_600);
    for (name, written) in [
        ("players.log", long_ago),
        ("next-game", long_ago),
        ("games/4.journal", paused),
    ] {
        let file = fs::File::options()
            .write(true)
            .open(data.join(name))
            .unwrap();
        file.set_modified(written).unwrap();
    }
    let from = dir.join("backup");
    backup(&path, &from).unwrap();
    // The data are still there; a server runs on them.
    let why = refused(restore(&path, &from));
    assert!(why.contains("not empty"), "{why}");
    fs::remove_dir_all(&data).unwrap();
    // A backup that is not as its manifest says writes nothing.
    let manifest = fs::read_to_string(from.join("manifest.toml")).unwrap();
    let players = from.join("data/players.log");
    let whole = fs::read_to_string(&players).unwrap();
    let nothing = |why: &str| {
        assert!(!data.exists(), "{why}");
    };
    for (text, expected) in [
        (Some(whole.replace("ann", "eve")), "the backup is damaged"),
        (Some(format!("{whole}\n")), "the backup is damaged"),
        (None, "missing"),
    ] {
        match text {
            Some(text) => fs::write(&players, text).unwrap(),
            None => fs::remove_file(&players).unwrap(),
        }
        let why = refused(restore(&path, &from));
        assert!(
            why.contains("players.log") && why.contains(expected),
            "{why}"
        );
        nothing(&why);
    }
    fs::write(&players, &whole).unwrap();
    let last = manifest.rfind("[[file]]").unwrap();
    for (text, expected) in [
        (manifest[..last].to_owned(), "cut short"),
        (
            manifest.replace("format = 2\nprogram", "format = 3\nnew = 1\nprogram"),
            "a backup in format 3, by h3-server",
        ),
        (
            manifest.replace("player_log = 0", "player_log = 9"),
            "a player log in format 9",
        ),
        (
            manifest.replace("data/next-game", "data/../next-game"),
            "no file of a backup's",
        ),
        (
            manifest.replace("data/next-game", "/etc/next-game"),
            "no file of a backup's",
        ),
        (
            manifest.replace("data/next-game", "config/a/../../x"),
            "no file of a backup's",
        ),
        (
            manifest.replace("data/server.key", "data/lists/key.json"),
            "it names no data/server.key",
        ),
        (
            manifest.replace("data/next-game", "data/players.log"),
            "cut short",
        ),
        (
            manifest.replace("config/server.toml\"\nfiles", "config/other.toml\"\nfiles"),
            "it names no config/other.toml",
        ),
        (
            String::from("format = 1"),
            "no manifest this build reads (line 1, ",
        ),
    ] {
        fs::write(from.join("manifest.toml"), text).unwrap();
        let why = refused(restore(&path, &from));
        assert!(why.contains(expected), "{expected}: {why}");
        nothing(&why);
    }
    fs::remove_file(from.join("manifest.toml")).unwrap();
    let why = refused(restore(&path, &from));
    assert!(
        why.contains("not a backup, or one that was cut short"),
        "{why}"
    );
    fs::write(from.join("manifest.toml"), &manifest).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        fs::rename(&players, dir.join("players.log")).unwrap();
        symlink(dir.join("players.log"), &players).unwrap();
        let why = refused(restore(&path, &from));
        assert!(why.contains("a link is not followed"), "{why}");
        nothing(&why);
        fs::remove_file(&players).unwrap();
        fs::rename(dir.join("players.log"), &players).unwrap();
    }
    // One that was cut short: no start serves from it, and no restore goes over it.
    fs::create_dir(&data).unwrap();
    fs::write(data.join(KEY_FILE), UNFINISHED).unwrap();
    fs::write(data.join("players.log"), &whole).unwrap();
    let half = files(&data);
    let error = start(&config).await.unwrap_err();
    assert!(error.why.0.contains("an unfinished restore"), "{error}");
    let why = refused(restore(&path, &from));
    assert!(why.contains("not empty"), "{why}");
    let mut left = files(&data);
    left.remove("lock");
    assert_eq!(left, half, "neither changed it");
    // Emptied, but for the lock: restored, each file's last write as it was.
    fs::remove_file(data.join(KEY_FILE)).unwrap();
    fs::remove_file(data.join("players.log")).unwrap();
    let told = restore(&path, &from).unwrap();
    assert!(
        told.iter()
            .any(|line| line.contains("two servers on one key")),
        "{told:?}"
    );
    for name in ["players.log", "games/4.journal", "next-game"] {
        let written = fs::metadata(data.join(name)).unwrap().modified().unwrap();
        let expected = if name == "games/4.journal" {
            paused
        } else {
            long_ago
        };
        assert_eq!(written, expected, "{name}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = |name: &str| fs::metadata(data.join(name)).unwrap().permissions().mode() & 0o777;
        for name in [
            KEY_FILE,
            "players.log",
            "games/4.journal",
            "ladders/arena.log",
        ] {
            assert_eq!(mode(name), 0o600, "{name}");
        }
        assert_eq!((mode("games"), mode("replays")), (0o700, 0o700));
    }
    // A running server's data directory is never restored into.
    let running = start(&config).await.unwrap();
    let why = refused(restore(&path, &from));
    assert!(why.contains("in use"), "{why}");
    running.shutdown().await;
    fs::remove_dir_all(&dir).unwrap();
}
