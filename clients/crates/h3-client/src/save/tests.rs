//! The saved game's tests (E27 M4 T3b): over a committed map of the repository's
//! (`fixtures/maps`) copied into an installation's `Maps` of the test's own, so CI runs them.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_map::writer as w;
use h3_sim::adventure::replay::{RecordOptions, Replay};
use h3_view::shell::scenario::{Begun, Bonus, Record};

use super::*;
use crate::begin;

/// The committed map the saves are made on.
const DUEL: &str = "e08-duel-36.h3m";

const NONE: Record = Record {
    colour: None,
    town: None,
    hero: None,
    bonus: Bonus::Random,
    handicap: 0,
};

/// An installation of the test's own (`tag` names it): its `Maps` holding the committed map
/// [`DUEL`].
fn install(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-client-save-{tag}-{}", std::process::id()));
    let maps = dir.join(h3_battle_client::maps::MAPS);
    fs::create_dir_all(&maps).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps");
    fs::copy(fixture.join(DUEL), maps.join(DUEL)).unwrap();
    dir
}

/// The game begun on [`DUEL`]: the import's first human-playable colour a human's (its name with
/// a quote, a backslash and a control character, gold, a mild handicap), the other colour the
/// computer's (the import's human flag cleared: a choice the import alone does not make), at
/// Hard, the duration's record 4.
fn begun(install: &Path, rules: &GameRuleset) -> Game {
    let map = begin::read(&begin::map_path(install, DUEL)).unwrap();
    let import = h3_map::import(&map, rules).unwrap();
    let first = import.players.iter().find(|p| p.human).unwrap().colour;
    assert!(
        import.players.iter().any(|p| p.colour != first && p.human),
        "the duel's two colours may both be human"
    );
    let mut records = [NONE; 8];
    records[usize::from(first)] = Record {
        colour: Some(first),
        bonus: Bonus::Gold,
        handicap: 1,
        ..NONE
    };
    let mut names: [Option<String>; 8] = Default::default();
    names[usize::from(first)] = Some(String::from("Ann \"the\" \\ \u{1} Bold"));
    let begun = Begun {
        file: String::from(DUEL),
        difficulty: 3,
        records,
        names,
        duration: 4,
    };
    let setup = begin::setup(&map, &begun, rules).unwrap();
    begin::validated(&setup, rules).unwrap();
    assert_ne!(setup.players, import.players);
    begin::game(setup, &begun)
}

/// The engine's record of `game` on the installation's map: the random agent's 60 commands for
/// every seat, a checkpoint every 10.
fn record(install: &Path, game: &Game, rules: &GameRuleset) -> Replay {
    let options = RecordOptions {
        seed: 7,
        agent_seed: 3,
        max_days: 0,
        max_steps: 60,
        checkpoint_every: 10,
        // The duel map's players hold no town: the env's games endless as before E10 T6 gave it
        // the terminal (E10 decision 26), so the 60 commands are played whatever the days.
        endless: true,
    };
    let map = map(install, &game.file).unwrap();
    Replay::record_random(rules, Arc::new(game.setup.clone()), map, options).unwrap()
}

/// A save of [`begun`]'s game, its rules and installation.
fn made(tag: &str) -> (Save, GameRuleset, PathBuf, Game) {
    let rules = h3_battle_client::maps::rules().unwrap();
    let install = install(tag);
    let game = begun(&install, &rules);
    let replay = record(&install, &game, &rules);
    (Save::of("Week one", &game, replay), rules, install, game)
}

/// E27 M5 T1a (decision 82): a save of a game play hosted (its host's replay) loads, and the
/// loaded game as play takes it ([`Loaded::for_play`]: the save's setup, names, turn's duration,
/// seed and commands) is restored by play's host to the load's state, the same human in turn.
#[test]
fn a_loaded_game_is_play_s_to_restore() {
    use h3_map_client::hot_seat::HotSeat;
    let rules = h3_battle_client::maps::rules().unwrap();
    let install = install("played");
    let mut game = begun(&install, &rules);
    game.computers = Computers::nobody();
    let first = game.for_play(&install, 11);
    let mut hot = HotSeat::start(&first, &rules).unwrap();
    let human = hot.turn();
    for _ in 0..3 {
        assert_eq!(hot.end_turn().unwrap(), human);
    }
    let save = Save::of("Day four", &game, hot.replay(&first).unwrap());
    let loaded = load(&save, &install, &rules).unwrap();
    let played = loaded.for_play(&install);
    assert_eq!(played.played, save.replay.commands);
    assert_eq!(
        played,
        h3_map_client::play::Game {
            played: save.replay.commands.clone(),
            loaded: true,
            ..first
        }
    );
    let again = HotSeat::start(&played, &rules).unwrap();
    assert_eq!(again.turn(), human);
    let restored = again.replay(&played).unwrap();
    assert_eq!(restored.final_hash, loaded.state.state_hash());
    assert_eq!((restored.final_day, restored.commands.len()), (4, 6));
    fs::remove_dir_all(install).unwrap();
}

/// E27 M5 T4b: play's game at Save (`HotSeat::saved`: its commands so far) recorded by the engine
/// and replayed, saved with the begin's table and its draws, written and loaded as it stood; the
/// humans still playing counted (the original's `.GM<n>`).
#[test]
fn play_s_game_at_save_is_recorded_written_and_loads_as_it_stood() {
    use h3_map_client::hot_seat::HotSeat;
    let rules = h3_battle_client::maps::rules().unwrap();
    let install = install("recorded");
    let mut game = begun(&install, &rules);
    game.computers = Computers::nobody();
    let first = game.for_play(&install, 11);
    let mut hot = HotSeat::start(&first, &rules).unwrap();
    for _ in 0..2 {
        hot.end_turn().unwrap();
    }
    // The heroes' destinations as play kept them (E24 M8, MCL-Q88 (a)).
    let goals = vec![Goal {
        colour: 0,
        hero: 17,
        to: [30, 4, 1],
    }];
    let at_save = h3_map_client::play::Game {
        goals: goals.clone(),
        ..hot.saved(&first).unwrap()
    };
    assert_eq!(at_save.played.len(), 4);
    let recorded = recorded(&at_save, &install, &rules).unwrap();
    assert_eq!(recorded.file, DUEL);
    assert_eq!(recorded.replay.commands, at_save.played);
    assert_eq!(recorded.replay.checkpoint_every, CHECKPOINT_EVERY);
    // Play's own record (its journal keeps no checkpoints) to the same end.
    let hosts = hot.replay(&first).unwrap();
    assert_eq!(
        (recorded.replay.final_hash, recorded.replay.final_day),
        (hosts.final_hash, hosts.final_day)
    );
    assert_eq!(recorded.replay.players, hosts.players);
    assert_eq!(recorded.humans_playing(), 1);
    let save = recorded.save("Day three", &at_save, (game.bonuses, game.handicaps));
    assert_eq!(save.drawn, drawn(&at_save.setup, &recorded.state));
    assert_eq!(
        (save.name.as_str(), &save.names, save.duration),
        ("Day three", &game.names, game.duration)
    );
    let path = install.join("Day three.GM1");
    write_save(&path, &save).unwrap();
    let loaded = load(&read_file(&path).unwrap(), &install, &rules).unwrap();
    assert_eq!(loaded.game, game);
    assert_eq!(loaded.state.state_hash(), recorded.state.state_hash());
    assert_eq!((loaded.seed, &loaded.played), (11, &at_save.played));
    assert_eq!(loaded.goals, goals);
    assert_eq!(loaded.for_play(&install).goals, goals);
    // A map out of the installation's `Maps`, a missing one, a command the engine rejects.
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps");
    let outside = h3_map_client::play::Game {
        map: fixture.join(DUEL),
        ..at_save.clone()
    };
    let refused = recorded_err(&outside, &install, &rules);
    assert!(refused.contains("not a map of"), "{refused}");
    let missing = h3_map_client::play::Game {
        map: install.join(h3_battle_client::maps::MAPS).join("gone.h3m"),
        ..at_save.clone()
    };
    assert!(recorded_err(&missing, &install, &rules).contains("gone.h3m"));
    let mut rejected = at_save.clone();
    rejected
        .played
        .push((Actor::Player(PlayerId::new(7)), GameCommand::EndTurn));
    let refused = recorded_err(&rejected, &install, &rules);
    assert!(refused.starts_with(DUEL), "{refused}");
    fs::remove_dir_all(install).unwrap();
}

/// [`recorded`]'s refusal.
fn recorded_err(game: &h3_map_client::play::Game, install: &Path, rules: &GameRuleset) -> String {
    recorded(game, install, rules).map(|_| ()).unwrap_err()
}

/// E27 M5 T4b: a write that fails tells a drive's want of room apart (Save's GENRLTXT 709).
#[test]
fn a_save_s_write_tells_a_want_of_room_apart() {
    let (save, _, install, _) = made("unwritten");
    let unwritten = write_save(&install.join("no-folder/save.GM1"), &save).unwrap_err();
    assert!(!unwritten.no_room && unwritten.message.contains("no-folder"));
    assert!(no_room(std::io::ErrorKind::StorageFull));
    assert!(no_room(std::io::ErrorKind::QuotaExceeded));
    assert!(!no_room(std::io::ErrorKind::NotFound));
    fs::remove_dir_all(install).unwrap();
}

/// A save is written as the engine's replay file and the client's table, read back the same,
/// and loaded into the game it was made of: the setup rebuilt with its choices, the client's
/// table, the state after its commands; the file written whole and read again.
#[test]
fn a_save_writes_reads_and_loads_its_game() {
    let (save, rules, install, game) = made("round");
    assert_eq!(save.replay.map.path, DUEL);
    assert_eq!(save.replay.commands.len(), 60);
    let text = save.write().unwrap();
    // The engine's file whole, then the table.
    let at = table_start(&text).unwrap();
    let replay = h3_files::adventure::replay_to_toml(&save.replay).unwrap();
    assert_eq!(
        text[..at].trim_end(),
        format!("{HEADER}{replay}").trim_end()
    );
    assert!(
        text[at..].starts_with("[save]\nversion = 2\nname = \"Week one\"\nduration = 4\n"),
        "{}",
        &text[at..]
    );
    assert!(
        text.contains(
            "name = \"Ann \\\"the\\\" \\\\ \\u0001 Bold\"\nbonus = \"gold\"\nhandicap = 1\n"
        ),
        "{}",
        &text[at..]
    );
    let read = Save::read(&text).unwrap();
    assert_eq!(read, save);
    // Line ends of another system read the same.
    assert_eq!(Save::read(&text.replace('\n', "\r\n")).unwrap(), save);
    let loaded = load(&read, &install, &rules).unwrap();
    assert_eq!(loaded.game, game);
    assert_eq!(loaded.state.state_hash(), save.replay.final_hash);
    assert_eq!(loaded.state.day(), save.replay.final_day);
    // The file, written whole (no sibling left) and read again.
    let path = install.join("week-one.toml");
    let there = || fs::read_dir(&install).unwrap().count();
    let before = there();
    write_file(&path, &save).unwrap();
    assert_eq!(there(), before + 1);
    assert_eq!(read_file(&path).unwrap(), save);
    let missing = read_file(&install.join("missing.toml")).unwrap_err();
    assert!(missing.contains("missing.toml"), "{missing}");
    let unwritable = write_file(&install.join("no-folder/save.toml"), &save).unwrap_err();
    assert!(unwritable.contains("no-folder"), "{unwritable}");
    fs::write(&path, "not a save").unwrap();
    let refused = read_file(&path).unwrap_err();
    assert!(
        refused.contains("week-one.toml: no line `[save]`"),
        "{refused}"
    );
    // E27 M4 T6 (the review's item 20, B3): a file past a save's most is refused by its size,
    // not read (a sparse file); one at the most is read (and here not a save).
    let huge = install.join("huge.GM1");
    let file = fs::File::create(&huge).unwrap();
    file.set_len(MOST_BYTES + 1).unwrap();
    let refused = read_file(&huge).unwrap_err();
    assert!(
        refused.contains(&format!("huge.GM1: {} bytes, past", MOST_BYTES + 1)),
        "{refused}"
    );
    file.set_len(MOST_BYTES).unwrap();
    let refused = read_file(&huge).unwrap_err();
    assert!(!refused.contains("bytes, past"), "{refused}");
    fs::remove_dir_all(install).unwrap();
}

/// The client's table is read strictly: its line, its version, its keys, eight colours, the
/// bonuses' words, the handicaps' and the duration's ranges; the replay's part as the engine's
/// reader takes it.
#[test]
fn a_save_s_table_is_read_strictly() {
    let (save, _, install, _) = made("strict");
    let text = save.write().unwrap();
    let at = table_start(&text).unwrap();
    let refused = |text: &str, part: &str| {
        let e = Save::read(text).unwrap_err();
        assert!(e.contains(part), "{part}: {e}");
    };
    refused(&text[..at], "no line `[save]`");
    // E27 M4 T6: version 1's table (before the draws) is refused as any other.
    refused(
        &text.replace("version = 2\n", "version = 1\n"),
        "version 1: this client reads version 2",
    );
    refused(
        &text.replace("version = 2\n", "version = 3\n"),
        "version 3: this client",
    );
    refused(&text.replace("version = 2\n", ""), "no `version` number");
    refused(
        &text.replace("version = 2\n", "version = \"2\"\n"),
        "no `version`",
    );
    // The draws (E27 M4 T6): a colour's `town` and `hero` read, each a byte.
    let drawn = text.replace("handicap = 1\n", "handicap = 1\ntown = 3\nhero = 50\n");
    let read = Save::read(&drawn).unwrap();
    let first = read.names.iter().position(Option::is_some).unwrap();
    assert_eq!(
        read.drawn[first],
        Drawn {
            town: Some(3),
            hero: Some(50)
        }
    );
    assert_eq!(Save::read(&read.write().unwrap()).unwrap(), read);
    refused(
        &text.replace("handicap = 1\n", "handicap = 1\ntown = 300\n"),
        "[save]",
    );
    // The destinations (E24 M8): each whole, at most one for each hero's number.
    // E24 L2: a save without the computers' keys has the fair player's, no memories.
    let old = text.replace("computer = \"fair\"\n", "");
    assert_ne!(old, text);
    assert_eq!(Save::read(&old).unwrap().computers, Computers::default());
    let odd = text.replace("computer = \"fair\"", "computer = \"clever\"");
    refused(&odd, "no computers `clever`");
    let computer =
        |memory: &str| format!("\n[[save.computers]]\ncolour = 1\nmemory = \"{memory}\"\n");
    let read = Save::read(&format!("{text}{}", computer("00ff1a"))).unwrap();
    assert_eq!(read.computers.memories, [(1, vec![0, 255, 26])]);
    assert_eq!(Save::read(&read.write().unwrap()).unwrap(), read);
    for bad in ["0", "0g", "+1"] {
        refused(&format!("{text}{}", computer(bad)), "colour 1: its memory");
    }
    refused(&format!("{text}{}", computer("").repeat(9)), "9 computers");
    let goal = "\n[[save.goals]]\ncolour = 1\nhero = 2\nto = [3, 4, 0]\n";
    let read = Save::read(&format!("{text}{goal}")).unwrap();
    assert_eq!(read.goals[0].to, [3, 4, 0]);
    assert_eq!(read.write().unwrap(), format!("{text}{goal}"));
    refused(&format!("{text}{}", goal.repeat(257)), "257 goals");
    for (from, to) in [("4, 0]", "4]"), ("4, 0]", "400, 0]"), ("hero = 2\n", "")] {
        refused(&format!("{text}{}", goal.replace(from, to)), "[save]");
    }
    refused(&format!("{text}level = 3\n"), "level");
    refused(&format!("{text}\n[other]\n"), "other");
    refused(&format!("{text}name = \n"), "[save]");
    refused(
        &text.replace("duration = 4\n", "duration = 11\n"),
        "duration 11",
    );
    refused(
        &text.replace("bonus = \"gold\"", "bonus = \"silver\""),
        "bonus `silver`",
    );
    refused(
        &text.replace("handicap = 1\n", "handicap = 3\n"),
        "handicap 3",
    );
    let seven = text.rfind("\n[[save.colours]]").unwrap();
    refused(&text[..seven], "7 colours, not 8");
    // The replay's part is the engine's file: its keys and words as its reader takes them (the
    // format's number the replay's own: the engine's replay format moves with other lanes).
    let format = save.replay.header.format_version;
    let quoted = text.replacen(
        &format!("format = {format}\n"),
        &format!("format = \"{format}\"\n"),
        1,
    );
    assert_ne!(quoted, text);
    refused(&quoted, "replay format");
    refused(
        &text.replacen("[map]", "[save.colours]\n[map]", 1),
        "replay format",
    );
    // A duration at unlimited's reads.
    let unlimited = text.replace("duration = 4\n", "duration = 10\n");
    assert_eq!(Save::read(&unlimited).unwrap().duration, UNLIMITED);
    fs::remove_dir_all(install).unwrap();
}

/// The load refuses a save whose replay does not fit: other rules, a map missing, outside `Maps`,
/// changed or of another import, a choice the map or the engine refuses, a name for a
/// computer's colour, a command the engine rejects, a hash, the checkpoints or the day.
#[test]
fn a_load_refuses_a_save_that_does_not_fit() {
    let (save, rules, install, _) = made("refused");
    let refused = |edit: &dyn Fn(&mut Save), part: &str| {
        let mut save = save.clone();
        edit(&mut save);
        let e = load(&save, &install, &rules).unwrap_err();
        assert!(e.contains(part), "{part}: {e}");
    };
    refused(&|s| s.replay.header.ruleset_hash ^= 1, "ruleset_hash");
    refused(
        &|s| s.replay.map.path = String::from("missing.h3m"),
        "missing.h3m",
    );
    refused(
        &|s| s.replay.map.path = format!("../{DUEL}"),
        "must be relative",
    );
    refused(&|s| s.replay.map.content_hash ^= 1, "map.hash");
    refused(&|s| s.replay.map.import_version += 1, "map.import_version");
    let other = save
        .replay
        .players
        .iter()
        .find(|p| !p.human)
        .unwrap()
        .colour;
    refused(
        &|s| s.replay.players.push(s.replay.players[0]),
        "mismatch: players",
    );
    refused(
        &|s| s.names[usize::from(other)] = Some(String::from("B")),
        &format!("names colour {other}"),
    );
    refused(&|s| s.replay.difficulty = 9, "setup:");
    refused(
        &|s| {
            let (_, command) = s.replay.commands[0].clone();
            let wrong = save
                .replay
                .commands
                .iter()
                .map(|(actor, _)| *actor)
                .find(|actor| *actor != s.replay.commands[0].0)
                .unwrap();
            s.replay.commands[0] = (wrong, command);
        },
        "command 0 rejected",
    );
    refused(&|s| s.replay.checkpoints[2] ^= 1, "after 30 commands");
    refused(
        &|s| {
            s.replay.checkpoints.pop();
        },
        "checkpoint count",
    );
    refused(&|s| s.replay.final_hash ^= 1, "after 60 commands");
    refused(&|s| s.replay.final_day += 1, "final day");
    // The map's file changed under the save.
    let path = install.join(h3_battle_client::maps::MAPS).join(DUEL);
    fs::write(&path, b"another map").unwrap();
    refused(&|_| {}, "map.hash");
    // A map whose second colour the computer's alone: a save making it human is refused before
    // its commands run (as the begin refuses the record, E27 M3 T7).
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 0x1FF,
    });
    players[1] = Some(w::Player {
        human: false,
        computer: true,
        towns: 0x1FF,
    });
    let alone = w::Map {
        name: String::from("Alone"),
        description: String::new(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects: Vec::new(),
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    let file = "alone.h3m";
    fs::write(
        install.join(h3_battle_client::maps::MAPS).join(file),
        w::gzip(&w::write(&alone).unwrap()),
    )
    .unwrap();
    let map = map(&install, file).unwrap();
    let import = h3_map::import(
        &begin::read(&begin::map_path(&install, file)).unwrap(),
        &rules,
    )
    .unwrap();
    assert!(import.players.iter().any(|p| p.colour == 1 && !p.human));
    refused(
        &|s| {
            s.replay.map = map.clone();
            s.replay.players = vec![h3_sim::adventure::replay::PlayerChoices {
                colour: 1,
                human: true,
                faction: None,
                hero: None,
                bonus: None,
                handicap: Default::default(),
            }];
            s.names = Default::default();
        },
        "makes colour 1 human, which the map gives the computer alone",
    );
    fs::remove_dir_all(install).unwrap();
}

/// E24 L2: a game against computers saved in the human's turn and loaded goes on as the one it was
/// saved from, both variants: the save keeps the variant and each computer's memory; a restart
/// keeps the variant alone.
#[test]
fn a_loaded_game_s_computers_go_on_as_the_saved_one_s() {
    use h3_map_client::computers::{By, Variant};
    use h3_map_client::hot_seat::HotSeat;
    let rules = h3_battle_client::maps::rules().unwrap();
    let install = install("computers");
    for variant in [Variant::Fair, Variant::Faithful] {
        let mut game = begun(&install, &rules);
        game.computers = Computers::of(variant);
        let first = game.for_play(&install, 11);
        let mut hot = HotSeat::start(&first, &rules).unwrap();
        for _ in 0..4 {
            hot.end_turn().unwrap();
        }
        let at_save = hot.saved(&first).unwrap();
        assert!(at_save.played.len() > 12, "the computer plays its turns");
        assert_eq!(at_save.computers.memories.len(), 1);
        let recorded = recorded(&at_save, &install, &rules).unwrap();
        // As play's Save has it (the host's own journal and state, no command run again): the same.
        let held = hot.standing(&at_save).unwrap();
        let held = standing(&at_save, held, &install).unwrap();
        assert_eq!(
            (
                &held.replay.commands,
                held.replay.final_hash,
                &held.replay.map
            ),
            (
                &recorded.replay.commands,
                recorded.replay.final_hash,
                &recorded.replay.map
            )
        );
        assert_eq!((held.file, held.state), (recorded.file, recorded.state));
        let recorded = Recorded {
            replay: held.replay,
            state: hot.standing(&at_save).unwrap().state,
            file: DUEL.to_owned(),
        };
        let save = recorded.save("Day five", &at_save, (game.bonuses, game.handicaps));
        let save = Save::read(&save.write().unwrap()).unwrap();
        assert_eq!(save.computers, at_save.computers);
        let loaded = load(&save, &install, &rules).unwrap();
        assert_eq!(loaded.game.computers, Computers::of(variant));
        let played = loaded.for_play(&install);
        assert_eq!(played.computers.by, By::Computer(variant));
        let mut again = HotSeat::start(&played, &rules).unwrap();
        for _ in 0..3 {
            assert_eq!(hot.end_turn().unwrap(), again.end_turn().unwrap());
        }
        let (whole, restored) = (hot.replay(&first).unwrap(), again.replay(&played).unwrap());
        assert_eq!(whole.commands, restored.commands);
        assert_eq!(whole.final_hash, restored.final_hash);
    }
    fs::remove_dir_all(install).unwrap();
}
