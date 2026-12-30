//! `connect --host` and `--join` against the loopback host (E24 M8 T7b3): two headless seats
//! through a setup by flags into the game they play to its day limit, one dropping and re-taking
//! its seat by its token; what ends a way; the flags.

use std::path::Path;
use std::sync::Mutex;

use h3_contracts::PlayerId;
use h3_game::{BonusChoice, FactionChoice};
use h3_view::remote::Content;

use super::super::{Shared, host, lock, options, recorded, repo, scratch, spawned};
use crate::connect::{Game, Options};
use crate::remote::Sent;
use crate::saved::Kept;
use crate::setup::headless::{Entering, Hosting, Way};
use crate::setup::{MapSummary, SetupBonus, SetupChoice, summary};

/// The arguments of `line`, each separated by one space.
fn args(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// The start map's file.
fn start() -> String {
    let map = repo().join("fixtures/maps/e10-start-36.h3m");
    map.display().to_string()
}

/// `connect`'s options by `line` at `address`, the pins and packs of the tests.
fn by(address: &str, line: &str, dir: &Path) -> Options {
    let parsed = Options::parse(&args(&format!("{address} {line}"))).unwrap();
    let common = options(address, Game::Join(0), 0, dir, 2);
    Options {
        pins: common.pins,
        packs: common.packs,
        ..parsed
    }
}

/// Waits until the host lists a game in setup.
fn sets_up(shared: &Mutex<Shared>) {
    let due = Sent::now() + std::time::Duration::from_secs(20);
    while lock(shared).setups.open() == 0 {
        assert!(Sent::now() < due, "no setup");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// `line`'s place in `lines`.
fn at(lines: &[String], line: &str) -> usize {
    let at = lines.iter().position(|l| l == line);
    at.unwrap_or_else(|| panic!("no `{line}` in {lines:#?}"))
}

#[test]
fn two_seats_set_a_game_up_by_flags_and_play_it_a_drop_re_joined() {
    let (address, shared) = host();
    let dir = scratch("by-flags");
    let map = start();
    let hosting = format!(
        "--host Duel --map {map} --name red --colour blue --difficulty hard --duration 8 \
         --begin-when 2 --bonus gold --say hello --days 3"
    );
    let red = spawned(by(&address, &hosting, &dir));
    sets_up(&shared);
    let joining = "--join Duel --name blue --bonus artifact --hero 200 --say hi --days 3 --drop 2";
    let blue = spawned(by(&address, joining, &dir));
    let ((red, red_lines), (blue, blue_lines)) = (red.join().unwrap(), blue.join().unwrap());
    let red = red.unwrap_or_else(|e| panic!("{e}: {red_lines:#?}"));
    let blue = blue.unwrap_or_else(|e| panic!("{e}: {blue_lines:#?}"));
    for (done, player) in [(&red, 1), (&blue, 0)] {
        assert_eq!((done.game, done.player), (1, PlayerId::new(player)));
        assert_eq!((done.content, done.day), (Content::Same, 4));
    }
    // Each report in the order of what happened.
    let told = [
        "opened the setup 1",
        "slot 0 (red) plays blue",
        "blue: town random, hero random, bonus gold, handicap 0",
        "the game begins",
        "the game's turns: 480000 ms each",
        "joined game 1 as player 1",
        "the seat's token: token-1-1",
        "content: Same",
    ];
    let places: Vec<usize> = told.iter().map(|line| at(&red_lines, line)).collect();
    assert!(places.is_sorted(), "{red_lines:#?}");
    at(&red_lines, "the options: hard, turns 8 minutes");
    for line in [
        "slot 1 came: blue",
        "slot 1 (blue) plays red",
        "red: town random, hero random, bonus artifact, handicap 0",
        "said: hello",
    ] {
        assert!(at(&red_lines, line) < at(&red_lines, "the game begins"));
    }
    at(&red_lines, "heard from slot 1 (blue): hi");
    let told = [
        "found the setup 1: Duel",
        "joined the setup 1 in slot 1",
        "slot 1 (blue) plays red",
        "refused Set { colour: 0, choice: Hero(Some(200)) }: BadChoice",
        "the game begins",
        "joined game 1 as player 0",
        "day 2: dropped the connection",
    ];
    let places: Vec<usize> = told.iter().map(|line| at(&blue_lines, line)).collect();
    assert!(places.is_sorted(), "{blue_lines:#?}");
    at(&blue_lines, "heard from slot 0 (red): hello");
    // The game is the setup's, each record the server's, whole.
    let shared = lock(&shared);
    let (_, setup, _) = &shared.played[&1];
    assert_eq!(setup.difficulty, 2);
    let bonuses: Vec<_> = setup.players.iter().map(|p| p.bonus).collect();
    let random = Some(BonusChoice::Random);
    let (gold, artifact) = (Some(BonusChoice::Gold), Some(BonusChoice::Artifact));
    assert_eq!(bonuses, [artifact, gold, random]);
    let server = |player| shared.games[&1].record(PlayerId::new(player));
    assert_eq!(
        (Some(red.record), Some(blue.record)),
        (server(1), server(0))
    );
}

#[test]
fn a_town_goes_into_the_game_where_the_map_lets_it() {
    // The start map's red may take one of several towns if its header says so; else the choice is
    // refused and reported.
    let (address, shared) = host();
    let dir = scratch("town");
    let hosting = format!("--host Duel --map {} --name red --days 1", start());
    let bytes = std::fs::read(repo().join("fixtures/maps/e10-start-36.h3m")).unwrap();
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
    let mask = raw.players[0].details.as_ref().unwrap().allowed_towns;
    let town = u8::try_from(mask.trailing_zeros()).unwrap();
    let red = spawned(by(&address, &format!("{hosting} --town {town}"), &dir));
    sets_up(&shared);
    let blue = spawned(by(&address, "--join 1 --name blue --days 1", &dir));
    let (red, lines) = red.join().unwrap();
    let red = red.unwrap_or_else(|e| panic!("{e}: {lines:#?}"));
    let blue = blue.join().unwrap().0.unwrap();
    // A game without a clock re-run from its journal gives each seat its record.
    assert_eq!([red.record, blue.record], recorded(&shared, 1)[..2]);
    let shared = lock(&shared);
    let choice = &shared.played[&1].1.players[0].start.choice;
    assert!(
        matches!(choice, Some(FactionChoice::Fixed(f)) if f.index() == usize::from(town)),
        "{choice:?}"
    );
}

#[test]
fn a_way_through_a_setup_ends_with_its_reason() {
    let (address, shared) = host();
    let dir = scratch("ends");
    let map = start();
    let ends = |line: &str| {
        let (done, lines) = spawned(by(&address, line, &dir)).join().unwrap();
        (done.unwrap_err(), lines)
    };
    let (why, _) = ends(&format!("--host Duel --map {map} --rules none"));
    assert_eq!(why, "refused Open: NoSuchRules");
    let (why, _) = ends(&format!("--host Duel --map {map} --colour tan"));
    assert!(why.ends_with("no human may play tan"), "{why}");
    let (why, _) = ends("--host Duel --map /nonexistent.h3m");
    assert!(why.starts_with("/nonexistent.h3m: "), "{why}");
    let long = "a-name-of-more-than-nineteen-characters";
    let (why, _) = ends(&format!("--host Duel --map {map} --name {long}"));
    assert_eq!(why, "refused Open: BadName");
    // The host gone while a guest waits.
    let mut other = crate::setup::Link::dial(&address, "ann", &dir.join("ann.txt")).unwrap();
    other.open_setup(super::super::RULES, "Duel", "Ann", false);
    while other.view().is_none() {
        other.wait(std::time::Duration::from_millis(50));
    }
    let blue = spawned(by(&address, "--join Duel", &dir));
    while lock(&shared).setups.listed()[0].slots < 2 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    drop(other);
    let (done, lines) = blue.join().unwrap();
    assert_eq!(
        done.unwrap_err(),
        "the host left, and this client has no map to host"
    );
    at(&lines, "slot 0 left, the host: Ann");
}

#[test]
fn the_setup_s_flags_parse_a_way_and_its_choices() {
    let parsed = Options::parse(&args(
        "ws://h:1 --host Duel --map m.h3m --rules r --colour 3 --difficulty impossible \
         --duration unlimited --begin-when 4 --town castle --hero random --bonus resource \
         --say hi --window --name ann",
    ))
    .unwrap();
    let entering = Entering {
        way: Way::Host(Hosting {
            name: "Duel".to_owned(),
            map: "m.h3m".into(),
            load: false,
            rules: Some("r".to_owned()),
            colour: Some(3),
            difficulty: Some(4),
            duration: Some(10),
            begin_when: 4,
        }),
        choices: vec![
            SetupChoice::Town(Some(0)),
            SetupChoice::Hero(None),
            SetupChoice::Bonus(SetupBonus::Resource),
        ],
        lines: vec!["hi".to_owned()],
    };
    assert_eq!(parsed.game, Game::Setup(Box::new(entering)));
    // The map's file is not the window's folder.
    let folder = parsed.window.unwrap().folders.map;
    assert_eq!(folder, crate::files::default_map());
    let parsed = Options::parse(&args("ws://h:1 --join 12 --town 8 --bonus random")).unwrap();
    let choices = vec![
        SetupChoice::Town(Some(8)),
        SetupChoice::Bonus(SetupBonus::Random),
    ];
    let entering = Entering {
        way: Way::Join("12".to_owned()),
        choices,
        lines: Vec::new(),
    };
    assert_eq!(parsed.game, Game::Setup(Box::new(entering)));
    for bad in [
        "--host Duel",
        "--host Duel --map m --join 1",
        "--join 1 --colour red",
        "--join 1 --rules r",
        "--join 1 --player 0",
        "--join 1 --token t",
        "--join 1 --game 2",
        "--join 1 --map m",
        "--host Duel --map m --computer 1",
        "--game 1 --player 0 --town castle",
        "--game 1 --player 0 --begin-when 2",
        "--join 1 --town atlantis",
        "--join 1 --hero orrin",
        "--join 1 --bonus luck",
        "--host Duel --map m --colour 8",
        "--host Duel --map m --difficulty 5",
        "--host Duel --map m --duration 3",
        "--host Duel --map m --begin-when 1",
        "--join 1 --load Friday.GM2",
        "--join 1 --save 2:Friday",
        "--join 1 --saves games --save Friday",
        "--join 1 --saves games --window",
        "--join",
    ] {
        assert!(
            Options::parse(&args(&format!("ws://h:1 {bad}"))).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_seat_keeps_its_saves_by_flags_and_hosts_one_of_them() {
    // E24 M8, design-m8 §8.63: red saves at its turn of day 2 and keeps the file, the automatic
    // one too; the file loads.
    let (address, shared) = host();
    lock(&shared).saves.on = true;
    lock(&shared).saves.names = ["red", "blue"].map(str::to_owned).into();
    let dir = scratch("saves-by-flags");
    let games = dir.join("games");
    let hosting = format!(
        "--host Duel --map {} --name red --days 2 --saves {} --save 2:Friday",
        start(),
        games.display()
    );
    let red = spawned(by(&address, &hosting, &dir));
    sets_up(&shared);
    let blue = spawned(by(&address, "--join Duel --name blue --days 2", &dir));
    let ((red, lines), (blue, _)) = (red.join().unwrap(), blue.join().unwrap());
    let red = red.unwrap_or_else(|e| panic!("{e}: {lines:#?}"));
    blue.unwrap();
    assert_eq!(red.day, 3);
    assert!(at(&lines, "day 2: saves as Friday") < at(&lines, "saved: Friday.GM2"));
    assert_eq!(lock(&shared).saves.made, [(0, "Friday".to_owned())]);
    let friday = games.join("Friday.GM2");
    let mut kept = Kept::read(&std::fs::read_to_string(&friday).unwrap()).unwrap();
    assert_eq!(
        (kept.address.as_str(), kept.key.as_str()),
        (&*address, "key")
    );
    // The game of the file, as the server lists it, hosted again: the host in another colour.
    let map = std::path::PathBuf::from(start());
    let (_, entry) = super::link::map("e10-start-36.h3m");
    kept.summary = MapSummary {
        save: kept.summary.save.take(),
        ..summary(&entry)
    };
    for (seat, human) in { kept.summary.save.as_mut().unwrap().seats.iter_mut() }.zip([true; 2]) {
        seat.human = human;
    }
    std::fs::write(&friday, kept.write()).unwrap();
    lock(&shared).setups.saves = vec![super::Kept {
        id: kept.save.clone(),
        key: kept.key.clone(),
        summary: kept.summary.clone(),
        file: std::fs::read(map).unwrap(),
        lines: Vec::new(),
    }];
    let load = |line: &str| {
        let line = format!("--load {} --name red {line}", friday.display());
        spawned(by(&address, &line, &dir))
    };
    let (why, _) = load("--host Other --colour tan").join().unwrap();
    assert!(why.unwrap_err().ends_with("no human may play tan"));
    while lock(&shared).setups.open() != 0 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let red = load("--host Again --colour blue --days 1");
    sets_up(&shared);
    let blue = spawned(by(&address, "--join Again --name blue --days 1", &dir));
    let ((red, lines), (blue, _)) = (red.join().unwrap(), blue.join().unwrap());
    let red = red.unwrap_or_else(|e| panic!("{e}: {lines:#?}"));
    let players = [red.player, blue.unwrap().player];
    assert_eq!(players, [1, 0].map(PlayerId::new));
    // A file that is no save, and none.
    let (why, _) = { spawned(by(&address, "--host No --load Cargo.toml", &dir)).join() }.unwrap();
    assert!(why.unwrap_err().starts_with("Cargo.toml: "));
    let (why, _) = { spawned(by(&address, "--host No --load /none.GM2", &dir)).join() }.unwrap();
    assert!(why.unwrap_err().starts_with("/none.GM2: "));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_record_is_not_taken_into_an_installation() {
    // E22 M4: refused at the flags, not after the game was played.
    let dir = scratch("record-guard");
    let game = dir.join("HoMM 3");
    std::fs::create_dir_all(game.join("Data")).unwrap();
    std::fs::write(game.join("Data/H3bitmap.lod"), "x").unwrap();
    let record = |file: &Path| {
        let mut line = args("ws://h:1 --join 1 --record");
        line.push(file.display().to_string());
        Options::parse(&line).map(|o| o.record)
    };
    let why = record(&game.join("red.jsonl")).unwrap_err();
    assert!(why.contains("never writes"), "{why}");
    let own = dir.join("red.jsonl");
    assert_eq!(record(&own), Ok(Some(own)));
    // The seats' tokens neither (E24 M8 T8b).
    let mut line = args("ws://h:1 --join 1 --seats");
    line.push(game.join("seats.toml").display().to_string());
    let why = Options::parse(&line).unwrap_err();
    assert!(why.contains("never writes"), "{why}");
    std::fs::remove_dir_all(&dir).unwrap();
}
