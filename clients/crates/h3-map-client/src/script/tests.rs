use h3_game::GameRuleset;

mod visits;

use super::*;
use crate::hot_seat::tests::hero;
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::tests::{AMBUSH, MapFile, PEASANTS, TWO, peasants};
use crate::play::{Game, begin};

mod windows_game;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The game `game` played by `script` from its start: what it played, or the script's error.
fn run(
    game: &Game,
    rules: &GameRuleset,
    script: &str,
) -> Result<(HotSeat<'static>, Played), String> {
    // The rules outlive the test's host: leaked, a test's own.
    let rules: &'static GameRuleset = Box::leak(Box::new(rules.clone()));
    let mut hot = HotSeat::start(game, rules)?;
    let lines = parse(script)?;
    let played = play(&mut hot, &lines)?;
    Ok((hot, played))
}

/// `hot`'s game as a replay verifies against the map file's import, also once written and read
/// back as `h3 adventure verify` reads it; its commands, day and final state hash.
fn verified(hot: &HotSeat<'_>, game: &Game, rules: &GameRuleset) -> (usize, u32, u64) {
    let replay = hot.replay(game).unwrap();
    let root = game.map.parent().unwrap();
    let name = game.map.file_name().unwrap().to_str().unwrap();
    let (map, setup) = h3_files::adventure::load_map(root, name, rules).unwrap();
    replay.verify(rules, &map, &setup).unwrap();
    let text = h3_files::adventure::replay_to_toml(&replay).unwrap();
    let read = h3_files::adventure::parse_replay(&text).unwrap();
    assert_eq!(read, replay);
    (replay.commands.len(), replay.final_day, replay.final_hash)
}

#[test]
fn a_script_s_lines_read_with_their_numbers() {
    let text = "# Red first\n\n0 to 3 5,3,0 # two tiles east\n1 move 1 30,29,0 30,28,0\n\
                0 end-turn\n  1 auto  \n0 battle defend\n0 answer offer accept\n1  say 1  more\n";
    let lines = parse(text).unwrap();
    let numbers: Vec<usize> = lines.iter().map(|l| l.number).collect();
    assert_eq!(numbers, [3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(
        lines[0].step,
        Step::To {
            player: RED,
            hero: 3,
            tile: Pos {
                x: 5,
                y: 3,
                level: 0
            }
        }
    );
    assert!(matches!(
        &lines[1].step,
        Step::Command(BLUE, EngineCommand::Adventure(_))
    ));
    assert_eq!(lines[2].step, Step::Command(RED, EngineCommand::EndTurn));
    assert_eq!(lines[3].step, Step::Auto(BLUE));
    assert!(matches!(
        lines[4].step,
        Step::Command(RED, EngineCommand::Battle(_))
    ));
    assert_eq!(lines[5].step.player(), RED);
    assert_eq!(lines[6].step, Step::Say(BLUE, "1  more".to_owned()));
    assert_eq!(lines[6].step.player(), BLUE);
}

#[test]
fn a_bad_line_is_named() {
    for (text, why) in [
        ("x auto", "line 1 `x auto`: not a player's index"),
        ("0 to x 1,1,0", "line 1 `0 to x 1,1,0`: not a hero's id"),
        ("\n0 to 1 1,1", "line 2 `0 to 1 1,1`: not a tile `x,y,z`"),
        (
            "0 to 1 1,1,300",
            "line 1 `0 to 1 1,1,300`: not a tile `x,y,z`",
        ),
        (
            "0 to 1 1,1,0,0",
            "line 1 `0 to 1 1,1,0,0`: not a tile `x,y,z`",
        ),
        (
            "system for 1 end-turn",
            "line 1 `system for 1 end-turn`: the system actor's command is the host's to play",
        ),
    ] {
        assert_eq!(parse(text).unwrap_err(), why, "{text}");
    }
    let error = parse("0 fly away").unwrap_err();
    assert!(error.starts_with("line 1 `0 fly away`: "), "{error}");
}

#[test]
fn two_humans_walk_and_end_their_turns_by_script_and_the_game_is_a_replay() {
    // E24 M5 T7a: Red's walk as a click gives it, Blue's as the replay writes it, a refused walk
    // (the engine's judgement, the game going on), each End Turn the human's in turn; the journal
    // the engine's replay of the same game.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("script-two", TWO);
    let game = begin(&file.0, None, (3, UNLIMITED), &rules).unwrap();
    let hot = HotSeat::start(&game, &rules).unwrap();
    let ((red, _), (blue, _)) = (hero(&hot, RED), hero(&hot, BLUE));
    drop(hot);
    let script = format!(
        "0 to {red} 6,3,0\n0 move {red} 20,20,0\n0 end-turn\n\
         1 move {blue} 29,30,0 28,30,0\n1 end-turn\n0 to {red} 6,6,0\n"
    );
    let (hot, played) = run(&game, &rules, &script).unwrap();
    assert_eq!(
        played.lines[..6],
        [
            "start: colour 0's turn, day 1".to_owned(),
            "line 1 (colour 0): accepted".into(),
            "line 2 (colour 0): refused: Adventure { error: NotNeighbour { step: 0 } }".into(),
            "line 3 (colour 0): End Turn; colour 1's turn, day 1".into(),
            "line 4 (colour 1): accepted".into(),
            "line 5 (colour 1): End Turn; colour 0's turn, day 2".into(),
        ]
    );
    assert_eq!(
        played.lines.last().unwrap(),
        "6 lines: 5 commands accepted, 1 refused, 0 battles; day 2"
    );
    assert_eq!((played.accepted, played.refused, played.battles), (5, 1, 0));
    let (_, at) = hero(&hot, RED);
    assert_eq!((at.x, at.y), (6, 6));
    let (commands, day, _) = verified(&hot, &game, &rules);
    assert_eq!((commands, day), (5, 2));
}

#[test]
fn a_line_out_of_turn_or_out_of_reach_stops_the_script() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("script-stops", TWO);
    let game = begin(&file.0, None, (3, UNLIMITED), &rules).unwrap();
    let error = |script: &str| run(&game, &rules, script).err().unwrap();
    assert_eq!(
        error("1 end-turn"),
        "line 1 (colour 1): not its turn (colour 0's runs)"
    );
    assert_eq!(
        error("0 to 0 30,30,0"),
        // E24 M8 T4b: with the nearest tile it reaches, for a script written anew.
        "line 1 (colour 0): hero 0 does not reach 30,30,0 today (its nearest today: 6,6,0)"
    );
    assert_eq!(error("5 end-turn"), "line 1: player 5 is no human");
    assert_eq!(error("0 auto"), "line 1 (colour 0): no battle is held");
    assert_eq!(
        error("0 say hello"),
        "line 1 (colour 0): no chat here: a server's game's alone"
    );
    assert_eq!(
        error("0 battle defend"),
        "line 1 (colour 0): no battle is held"
    );
    // Only the import's humans: Blue is the computer's, its turn ended at once.
    let alone = begin(&file.0, Some(&[0]), (3, UNLIMITED), &rules).unwrap();
    let (_, played) = run(&alone, &rules, "0 end-turn").unwrap();
    assert_eq!(
        played.lines[1],
        "line 1 (colour 0): End Turn; colour 0's turn, day 2"
    );
    assert_eq!(
        run(&alone, &rules, "1 end-turn").err().unwrap(),
        "line 1: player 1 is no human"
    );
}

#[test]
fn a_battle_by_its_commands_then_auto_combat_and_the_game_goes_on() {
    // E24 M5 T7a: Red's walk onto the Peasants begins the battle; Red's first turn its line's
    // command (through the battle client's seat, as the window plays it), the rest by Auto
    // Combat; won, handed back; the next line the adventure's again; the whole game a replay.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("script-battle", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
    let hot = HotSeat::start(&game, &rules).unwrap();
    let (ours, _) = hero(&hot, RED);
    drop(hot);
    let script = format!(
        "0 to {ours} 5,4,0\n0 battle defend\n0 end-turn\n0 auto\n0 to {ours} 6,6,0\n0 end-turn\n"
    );
    let error = run(&game, &rules, &script).err().unwrap();
    assert_eq!(
        error,
        "line 3 (colour 0): a battle is held: only its battle lines play"
    );
    let script =
        format!("0 to {ours} 5,4,0\n0 battle defend\n0 auto\n0 to {ours} 6,6,0\n0 end-turn\n");
    let (hot, played) = run(&game, &rules, &script).unwrap();
    assert_eq!(
        played.lines[1],
        "line 1 (colour 0): accepted; a battle begins"
    );
    assert_eq!(played.lines[2], "line 2 (colour 0): battle: accepted");
    assert!(
        played.lines[3].starts_with("line 3 (colour 0): Auto Combat: "),
        "{:?}",
        played.lines
    );
    assert_eq!(
        played.lines[4],
        "the battle ends: the attacker wins; colour 0's turn, day 1"
    );
    assert_eq!(played.lines[5], "line 4 (colour 0): accepted");
    assert_eq!((played.refused, played.battles), (0, 1));
    assert_eq!(hot.fighting(), None);
    let (commands, day, _) = verified(&hot, &game, &rules);
    assert!(
        commands > played.accepted,
        "the Peasants' turns are the system actor's"
    );
    assert_eq!(day, 2);
}

#[test]
fn a_battle_s_line_of_the_side_that_does_not_act_stops_the_script() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("script-side", &peasants("[[2, 5]]", 15), &[PEASANTS]);
    let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
    let hot = HotSeat::start(&game, &rules).unwrap();
    let (ours, _) = hero(&hot, RED);
    drop(hot);
    let script = format!("0 to {ours} 5,4,0\n1 battle defend\n");
    assert_eq!(
        run(&game, &rules, &script).err().unwrap(),
        "line 2 (colour 1): its side does not act (Attacker acts)"
    );
    let script = format!("0 to {ours} 5,4,0\n1 end-turn\n");
    assert_eq!(
        run(&game, &rules, &script).err().unwrap(),
        "line 2 (colour 1): a battle is held: only its battle lines play"
    );
    let script = format!("0 to {ours} 5,4,0\n1 auto\n");
    assert_eq!(
        run(&game, &rules, &script).err().unwrap(),
        "line 2 (colour 1): Auto Combat is not the player's in this battle"
    );
}

/// E24 M5 T8 (F6): Red's hero on (5, 5) with 150 Marksmen, a pile of gold guarded by ten Pikemen a
/// step north (their question held open by the step), Blue's hero far off.
fn guarded_pile() -> MapFile {
    // Objects.txt's line (the identifiers and numbers alone): a pile of gold.
    let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2, map_army = [[3, 50], [3, 50], [3, 50]] }, \
        { at = [30, 5], class = 5 }, { at = [32, 32], owner = 1 }]\n\
        view = [0, 0, 0]\n\
        objects = [{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
        guards = { army = [[0, 10]], text = \"Guards. Fight?\" } }]\n";
    MapFile::with("script-guarded", text, &[gold])
}

#[test]
fn an_end_turn_refused_is_its_line_s_outcome_and_an_answer_begins_a_battle() {
    // E24 M5 T8 (F6, R6-1, R6-8): Red's step onto a guarded pile holds the guards' question open:
    // Red's End Turn is the engine's refusal, the line's outcome counted (no longer the script's
    // error); the question's OK begins the battle, held for the next lines (Auto Combat's); won,
    // handed back, and Red's End Turn then passes the day; the game the engine's replay.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = guarded_pile();
    let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
    let hot = HotSeat::start(&game, &rules).unwrap();
    let (ours, _) = hero(&hot, RED);
    drop(hot);
    let script =
        format!("0 move {ours} 5,4,0\n0 end-turn\n0 answer offer accept\n0 auto\n0 end-turn\n");
    let (hot, played) = run(&game, &rules, &script).unwrap();
    assert_eq!(played.lines[1], "line 1 (colour 0): accepted");
    assert!(
        played.lines[2].starts_with("line 2 (colour 0): End Turn: refused: ")
            && played.lines[2].contains("DecisionOpen"),
        "{:?}",
        played.lines
    );
    assert_eq!(
        played.lines[3],
        "line 3 (colour 0): accepted; a battle begins"
    );
    assert_eq!(played.lines[4], "line 4 (colour 0): Auto Combat: 1 turns");
    assert_eq!(
        played.lines[5..],
        [
            "the battle ends: the attacker wins; colour 0's turn, day 1".to_owned(),
            "line 5 (colour 0): End Turn; colour 0's turn, day 2".into(),
            "5 lines: 4 commands accepted, 1 refused, 1 battles; day 2".into(),
        ][..],
        "{:?}",
        played.lines
    );
    assert_eq!(hot.fighting(), None);
    assert_eq!(verified(&hot, &game, &rules).1, 2);
}

#[test]
fn a_defender_s_level_up_after_two_humans_battle_is_answered_by_its_lines() {
    // E24 M5 T8 (F6, R6-2, R6-8): Red's hero attacking Blue's, both humans' (`AMBUSH`): Blue's
    // wins and levels up in Red's turn, the game held for its answer (GAM-DEC-002). Blue's lines
    // answer it (the human who may act first, F1's `HotSeat::turn`), then Red's turn runs on to
    // its End Turn. The script is the game a first run through the host played (the battle by
    // `strike`, each level-up its first offer), its humans' commands as a replay writes them.
    use crate::hot_seat::tests::{fight, strike, walk};
    use h3_protocol::wire::game::{Answer, SkillOffer};
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("script-ambush", AMBUSH);
    let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let (ours, at) = hero(&hot, RED);
    let east = Pos { x: at.x + 1, ..at };
    assert_eq!(hot.play(RED, walk(ours, vec![east])).unwrap(), None);
    let mut seat = hot.battle().unwrap();
    fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
    hot.returned();
    let mut levels = 0;
    while hot.held() == Some(BLUE) {
        let answer = Answer::LevelUp {
            offer: SkillOffer::First,
        };
        assert_eq!(
            hot.play(BLUE, GameCommand::Answer { answer }).unwrap(),
            None
        );
        levels += 1;
    }
    assert!(levels > 0, "Blue's hero levels up");
    assert_eq!(hot.play(RED, GameCommand::EndTurn {}).unwrap(), None);
    let first = hot.replay(&game).unwrap();
    let script: String = (first.commands.iter())
        .filter(|(actor, _)| *actor != Actor::System)
        .map(|(actor, command)| h3_files::adventure::format_command(*actor, command) + "\n")
        .collect();
    drop(hot);
    let (hot, played) = run(&game, &rules, &script).unwrap();
    let ends = (played.lines.iter())
        .position(|l| l.starts_with("the battle ends"))
        .unwrap();
    assert_eq!(
        played.lines[ends],
        "the battle ends: the defender wins; colour 1's level-up, day 1"
    );
    let answers = &played.lines[ends + 1..ends + 1 + levels];
    assert!(
        answers.iter().all(|l| l.ends_with("(colour 1): accepted")),
        "{answers:?}"
    );
    let last = played.lines.len() - 2;
    assert!(
        played.lines[last].ends_with("(colour 0): End Turn; colour 1's turn, day 1"),
        "{:?}",
        played.lines
    );
    assert_eq!((played.refused, played.battles), (0, 1));
    assert_eq!(hot.replay(&game).unwrap(), first);
}

#[test]
fn judgement_day_s_game_plays_to_day_8_and_is_the_engine_s_replay() {
    // E24 M5 T7a's game (`clients/map/games/judgement-day.txt`, design §5.38; re-made at T7b with
    // every dwelling's offer declined, §5.39: the window plays it by hand) on the shipped map,
    // where the installation's copy is (ADR-0009; skipped without it, as on CI): the script's
    // report, its replay verified, each human's record read by the record player's reader.
    let map = crate::files::default_install().join("Maps/Judgement Day.h3m");
    if !map.exists() {
        return;
    }
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&map, None, (0, UNLIMITED), &rules).unwrap();
    let script = crate::files::default_map().join("games/judgement-day.txt");
    let text = std::fs::read_to_string(script).unwrap();
    let (hot, played) = run(&game, &rules, &text).unwrap();
    assert_eq!(
        played.lines.last().unwrap(),
        "89 lines: 106 commands accepted, 1 refused, 2 battles; day 8"
    );
    // The game itself pinned, not its counts alone (E24 M5 T8, F6, R6-5): the replay's final
    // hash, the window game's (`judgement-day.window.txt`). When it moves (a change of the
    // engine's rules or of play's input), the window file is run again (the map-client TRAPS'
    // "A game by hand"). E24 M8 T3a: moved on `master` since #1532 (the same with T3a's change
    // undone), pinned from the script's replay; E24 M6 T3c2b1: the window file's run repeated,
    // the same hash; E24 M8 T4c: moved on `master` by E12 T14a's state hash v34 (#1575), the window
    // file's run repeated. E09 T88: moved by the game state hash v49 (the towns' names drawn at
    // the build, the setup stream's last draws: the same game) and on `master` since that pin
    // (#1619, #1620 ran without the installation), pinned from the script's replay; E24 M8
    // T5b2c1: the window file's run repeated, the same hash. E12 T28b: moved by the adventure
    // state hash v36 (the Visions and Disguise levels), pinned from the script's replay; E24 M7
    // T8b: the window file's run repeated (an Enter for Red's day-1 box added), the same hash.
    // E24 M8 T6c: moved by the game state hash v50 alone (the players' Quick Combat), the
    // commands and the day the same; the window file's run repeated.
    // E24 M6 T6c1a: moved by the game state hash v51 (the tavern's rumours in the hero pool's
    // block, their own stream: the same game), pinned from the script's replay.
    // The original's obstacles for a tile (2026-12-28, MCL-Q49, GAM-BAT-001): the script's battle
    // of day 8 is another, pinned from the script's replay; the window file's run is not repeated.
    // E24's last task, the join with `master` (2026-12-29): moved by the game state hash v52 (the week's and the
    // month's names) alone, the commands and the day the same; the window file's run is not repeated.
    assert_eq!(
        verified(&hot, &game, &rules),
        (129, 8, 0xee02_5602_cf8b_cbe6)
    );
    let bytes = std::fs::read(&map).unwrap();
    for k in 0..2 {
        let text = hot.record(PlayerId::new(k)).unwrap();
        let loaded = h3_map_view::engine::load(&text, &bytes, &rules).unwrap();
        assert_eq!(loaded.first().unwrap().viewer, k);
    }
    // E24 M8 T2b3a: on day 8 each view's pictures as told, the shipped map's.
    crate::hot_seat::tests::told_as_the_file(&hot, &map);
    // E24 M8 T2b3b2: each human's whole game drawn from its frames as on the map's file.
    told_as_drawn(&hot, &map, &rules);
}

/// The town set's `game-play` situation (E24 M7 T7a, design-m7 §7.57): the map of the whole
/// two-human game through the town screen (`clients/map/games/town-game.txt`).
const GAME_PLAY: &str = include_str!("../../../../map/town/situations/game-play.toml");

/// `game-play`'s objects' templates (`Objects.txt`'s lines, identifiers and numbers: no
/// installation read): the Castle's and the Necropolis' towns (each faction's first of class 98,
/// as the writer picks), the Den of Thieves (97), the Pikemen (54, 0).
const GAME_PLAY_TEMPLATES: [&str; 4] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
     001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVCnecx0.def 000001110000011110001111111111111111111111111111 \
     001000000000000000000000000000000000000000000000 011111111 011111111 98 4 1 0",
    "AvXDenT.def 001111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 011111111 97 0 0 0",
    "AvWPike.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000100 54 0 2 0",
];

#[test]
fn the_town_game_plays_to_day_9_each_view_the_engine_s_and_is_the_engine_s_replay() {
    // E24 M7 T7a (design-m7 §7.57; the user's cut of T7 at its start: the game headless by a
    // script here, in the window by hand T7b): the whole two-human game of
    // `clients/map/games/town-game.txt` on `game-play`'s map, every line the town screen's
    // command, played through the hot seat's session: every line accepted, each seat's view the
    // engine's projection after every line, the replay verified and its final hash pinned (the
    // window game's, T7b), each human's record read by the record player's reader, each view's
    // pictures as told; on the installation's archives each human's game drawn as on the file.
    // Since E24 M7 T7c3 (design-m7 §7.60) Red's day 9 too: the Stables built with the Knight in
    // Ravensford (a build's visit).
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("town-game", GAME_PLAY, &GAME_PLAY_TEMPLATES);
    let game = begin(&file.0, None, (0, UNLIMITED), &rules).unwrap();
    let script = crate::files::default_map().join("games/town-game.txt");
    let lines = parse(&std::fs::read_to_string(script).unwrap()).unwrap();
    let leaked: &'static GameRuleset = Box::leak(Box::new(rules.clone()));
    let mut hot = HotSeat::start(&game, leaked).unwrap();
    let mut run = Run::start(&hot);
    let mut checked = 0;
    for line in &lines {
        run.step(&mut hot, line).unwrap();
        // A battle held is the battle client's seat's (its view the battle's frames): checked
        // once it is handed back.
        if hot.fighting().is_none() {
            crate::hot_seat::tests::views_are_the_engine_s(&hot, &rules);
            checked += 1;
        }
    }
    assert_eq!(checked, lines.len() - 1);
    let played = run.finish(&hot, lines.len());
    assert_eq!(
        played.lines.last().unwrap(),
        "99 lines: 101 commands accepted, 0 refused, 1 battles; day 9"
    );
    let report = &played.lines[..played.lines.len() - 1];
    assert!(report.iter().all(|l| !l.contains("refused")), "{report:?}");
    // The game itself pinned: the replay's final hash, the window game's (T7b). When it moves (a
    // change of the engine's rules or of play's input), the window file is run again. E24 M8 T6c:
    // moved by the game state hash v50 alone, the commands and the day the same.
    // E24 M6 T6c1a: moved by the game state hash v51 (the tavern's rumours: the same game),
    // pinned from the script's replay.
    // 2026-12-28: moved by the adventure state hash v37 (each town's place in its owner's list)
    // alone, the commands and the day the same.
    // E24's last task, the join with `master` (2026-12-29): moved by the game state hash v52 (the week's and the
    // month's names) alone, the commands and the day the same.
    assert_eq!(
        verified(&hot, &game, &rules),
        (103, 9, 0x95aa_d32b_2859_7289)
    );
    let bytes = std::fs::read(&file.0).unwrap();
    for k in 0..2 {
        let text = hot.record(PlayerId::new(k)).unwrap();
        let loaded = h3_map_view::engine::load(&text, &bytes, &rules).unwrap();
        assert_eq!(loaded.first().unwrap().viewer, k);
    }
    crate::hot_seat::tests::told_as_the_file(&hot, &file.0);
    if crate::files::default_install().join("Data").exists() {
        told_as_drawn(&hot, &file.0, &rules);
    }
}

/// Each human's whole record of `hot`'s game on the map file `map` drawn from its frames alone
/// (E24 M8 T2b3b2: play's, `h3_map_view::engine::Art::Told`) as on the file (the test tooling's):
/// each told object the file's (in the map's order, by anchor and template), its start's picture,
/// class, owner, mouse-over facts and whether it stands the file's object's, every object the view
/// shows told, the rest of the start's table the file's; each walk's and answer's reveal showing
/// the file's objects' gone, pictures and words, its owners the file's or the map's own.
fn told_as_drawn(hot: &HotSeat<'_>, map: &std::path::Path, rules: &GameRuleset) {
    use h3_map_view::art::MapArt;
    use h3_map_view::art::told::ToldArt;
    use h3_map_view::engine::{self, Art};
    use h3_map_view::timeline::Sighted;
    use toml::Value;
    let tables = crate::files::load_tables(&crate::files::default_map()).unwrap();
    let archived = crate::files::read_archives(&crate::files::default_install()).unwrap();
    let archives = crate::files::parse_archives(&archived).unwrap();
    let templates = crate::files::templates(&archives).unwrap();
    let bytes = std::fs::read(map).unwrap();
    let start = |loaded: &engine::Loaded, art: Art<'_>| {
        let towns = &tables.map.towns;
        engine::start(loaded, art, &templates, towns, &tables.records, rules).unwrap()
    };
    for k in 0..2 {
        let text = hot.record(PlayerId::new(k)).unwrap();
        let file = engine::load(&text, &bytes, rules).unwrap();
        let raw = &file.file.as_ref().unwrap().raw;
        let file_art = MapArt::from_raw(raw).unwrap();
        let live = engine::live(
            engine::parse(&text).unwrap(),
            rules,
            engine::Live::default(),
        );
        let live = live.unwrap();
        let told = ToldArt::of(&live.first().unwrap().adventure).unwrap();
        let (ours, theirs) = (
            start(&live, Art::Told(&told)),
            start(&file, Art::File(&file_art)),
        );
        let played = engine::played(&live, Art::Told(&told), rules, &templates).unwrap();
        let on_file = engine::played(&file, Art::File(&file_art), rules, &templates).unwrap();
        let grown = played.told.as_ref().unwrap();
        // Each told object's place among the file's: the next of its anchor and template.
        let mut index = vec![usize::MAX; grown.art.objects.len()];
        let mut next = 0;
        for i in grown.art.in_order() {
            let object = &grown.art.objects[i];
            let template = &grown.art.templates[object.template];
            let found = (file_art.objects.iter().enumerate().skip(next)).find(|(_, f)| {
                f.anchor == object.anchor && file_art.templates[f.template] == *template
            });
            let (j, _) = found.unwrap_or_else(|| panic!("colour {k}: told object {i}"));
            (index[i], next) = (j, j + 1);
        }
        assert!(
            grown.art.objects.len() > told.art.objects.len(),
            "colour {k}: none told later"
        );
        // The start: the told objects' per-object keys the file's objects', the rest the file's.
        let held = told.art.objects.len();
        let per = |t: &toml::Table, key: &str| -> Vec<Value> {
            t.get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        for key in ["defs", "classes", "owners"] {
            let (o, t) = (per(&ours.table, key), per(&theirs.table, key));
            for i in 0..held {
                assert_eq!(o[i], t[index[i]], "colour {k}: {key} of told object {i}");
            }
        }
        let hover = |t: &toml::Table| t.get("hover").and_then(Value::as_table).cloned().unwrap();
        let (our_hover, their_hover) = (hover(&ours.table), hover(&theirs.table));
        for key in ["words", "armed", "visits", "scopes"] {
            let (o, t) = (per(&our_hover, key), per(&their_hover, key));
            for i in 0..held {
                assert_eq!(
                    o[i], t[index[i]],
                    "colour {k}: hover {key} of told object {i}"
                );
            }
        }
        let gone = |t: &toml::Table| -> Vec<usize> {
            let mut gone: Vec<usize> = per(t, "gone")
                .iter()
                .filter_map(|v| usize::try_from(v.as_integer()?).ok())
                .collect();
            gone.sort_unstable();
            gone
        };
        let ours_gone: Vec<usize> = gone(&ours.table).iter().map(|&i| index[i]).collect();
        let told_gone: Vec<usize> = (gone(&theirs.table).into_iter())
            .filter(|j| index[..held].contains(j))
            .collect();
        assert_eq!(ours_gone, told_gone, "colour {k}: the start's gone");
        for (j, &seen) in theirs.seen.iter().enumerate() {
            let i = index[..held].iter().position(|&f| f == j);
            assert_eq!(
                i.is_some_and(|i| ours.seen[i]),
                seen,
                "colour {k}: file object {j} shown"
            );
        }
        let rest = |t: &toml::Table| {
            let mut t = t.clone();
            for key in ["defs", "classes", "owners", "gone", "hover"] {
                t.remove(key);
            }
            t
        };
        assert_eq!(
            rest(&ours.table),
            rest(&theirs.table),
            "colour {k}: the start's table"
        );
        let without_hover = |mut t: toml::Table| {
            for key in ["words", "armed", "visits", "scopes"] {
                t.remove(key);
            }
            t
        };
        // The contents' hints by object (a mine's, a bank's, ...): each its file object's.
        let mut our_hover = without_hover(our_hover);
        for key in ["mines", "banks", "shrines", "trees", "witch_huts"] {
            let Some(Value::Array(rows)) = our_hover.get_mut(key) else {
                continue;
            };
            for row in rows {
                if let Some(o) = row.as_array_mut().and_then(|r| r.first_mut()) {
                    let i = usize::try_from(o.as_integer().unwrap()).unwrap();
                    *o = Value::Integer(i64::try_from(index[i]).unwrap());
                }
            }
        }
        assert_eq!(our_hover, without_hover(their_hover), "colour {k}: hover");
        // The reveals: what each shows of the objects, as the file's.
        // The file's owner of an object the start did not show: its start's (the map's own).
        let file_owners = per(&theirs.table, "owners");
        let owner_of = |j: usize| {
            file_owners[j]
                .as_integer()
                .and_then(|c| u8::try_from(c).ok())
        };
        let same = |what: &str, ours: &Sighted, theirs: &Sighted| {
            let mut gone: Vec<usize> = ours.gone.iter().map(|&i| index[i]).collect();
            let mut file_gone = theirs.gone.clone();
            gone.sort_unstable();
            file_gone.sort_unstable();
            file_gone.retain(|j| index.contains(j));
            assert_eq!(gone, file_gone, "colour {k}: {what}'s gone");
            let pictures: Vec<_> = (ours.pictures.iter())
                .map(|(i, d)| (index[*i], d.clone()))
                .collect();
            assert_eq!(pictures, theirs.pictures, "colour {k}: {what}'s pictures");
            let words: Vec<_> = ours.words.iter().map(|&(i, w)| (index[i], w)).collect();
            assert_eq!(words, theirs.words, "colour {k}: {what}'s words");
            let owners: Vec<_> = (ours.owners.iter())
                .map(|&(i, c)| (index[i], c))
                .filter(|&(j, c)| owner_of(j) != c)
                .collect();
            assert_eq!(owners, theirs.owners, "colour {k}: {what}'s owners");
        };
        assert_eq!(played.moves.len(), on_file.moves.len(), "colour {k}: walks");
        for (w, (ours, theirs)) in played.moves.iter().zip(&on_file.moves).enumerate() {
            same(&format!("walk {w}"), &ours.sighted, &theirs.sighted);
        }
        assert_eq!(
            played.visits.len(),
            on_file.visits.len(),
            "colour {k}: visits"
        );
        for (v, (ours, theirs)) in played.visits.iter().zip(&on_file.visits).enumerate() {
            assert_eq!(
                ours.revealed.len(),
                theirs.revealed.len(),
                "colour {k}: visit {v}"
            );
            for ((_, ours), (_, theirs)) in ours.revealed.iter().zip(&theirs.revealed) {
                same(&format!("visit {v}"), ours, theirs);
            }
        }
        assert_eq!(played.turns, on_file.turns, "colour {k}: the turns' tables");
    }
}

#[test]
fn a_week_s_first_view_keeps_its_cover_s_box_for_the_player() {
    // E24 M5 T8 (design §5.40): T7b's Blue on day 8 (week 2's first day, its last hero beaten in
    // Red's turn) saw its cover with no "Blue's turn." box. A live view was set up with the record
    // player's input, whose Enter at 402 ms for the new week's message closed the cover's box,
    // which opens first in play. Since MCL-Q97 (b) (the user, 2026-12-05; design §5.50) the view
    // starts where Blue left it, Red's day-8 walk in its sight played after the cover's OK, then
    // Blue's day with the week's box. On the shipped map (skipped without the installation).
    let install = crate::files::default_install();
    let map = install.join("Maps/Judgement Day.h3m");
    if !map.exists() {
        return;
    }
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&map, None, (0, UNLIMITED), &rules).unwrap();
    let text = std::fs::read_to_string(crate::files::default_map().join("games/judgement-day.txt"))
        .unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut run = Run::start(&hot);
    let blue = PlayerId::new(1);
    // Blue's view as play leaves it at each End Turn of Blue's: the last at day 7's.
    let mut left = None;
    for line in &parse(&text).unwrap() {
        let before = hot.turn();
        run.step(&mut hot, line).unwrap();
        if before == Some(blue) && hot.turn() != Some(blue) {
            left = hot.leave(blue);
        }
    }
    assert_eq!(hot.turn(), Some(blue));
    let dir = crate::files::default_map();
    let mut tables = crate::files::load_tables(&dir).unwrap();
    let layout = crate::files::load_layout(&dir).unwrap();
    let bytes = crate::files::read_archives(&install).unwrap();
    let archives = crate::files::parse_archives(&bytes).unwrap();
    tables.texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let templates = crate::files::templates(&archives).unwrap();
    let assets = crate::paint::Assets {
        tables: &tables,
        layout: &layout,
        archives: &archives,
        templates: &templates,
        bugs: h3_render::Bugs::default(),
    };
    // As play sets the view up: from where Blue's view was left, Red's day 8 in its record.
    let (record, live) = hot.since(blue, left.as_ref()).unwrap();
    let label = "Blue's day 8".to_owned();
    let (mut setup, _) = crate::paint::for_live(&assets, (record, &rules, live), label).unwrap();
    assert!(setup.actions.is_empty(), "{:?}", setup.actions);
    let seated = crate::paint::Seated {
        names: hot
            .seats()
            .iter()
            .filter(|s| s.human)
            .map(|s| (s.colour, s.name.clone()))
            .collect(),
        timed: false,
        computers: false,
        framed: Some(0),
    };
    setup
        .painter
        .play_seat(&mut setup.start, (&seated, true))
        .unwrap();
    // The view's cover first, made of where Blue left its view (MCL-Q97 (b)), Red's turn (a
    // human's: kind 5's value 0) after it, Blue's day last.
    let turns = &setup.start.turns;
    assert!(turns[0].first && turns[0].cover.as_ref().is_some_and(|c| c.replay));
    let reds = turns
        .iter()
        .filter(|n| n.turn.player == 0)
        .collect::<Vec<_>>();
    assert!(!reds.is_empty() && reds.iter().all(|n| !n.first && n.cover.is_none()));
    let human = |n: &&h3_map_view::timeline::NextTurn| matches!(&n.turn.status, h3_map_view::live::Status::Turn(s) if s.value == 0);
    assert!(reds.iter().all(human));
    let date = turns.last().unwrap().turn.kingdom.date;
    assert_eq!((date.week, date.day), (2, 1), "a week's first day");
    let mut start = setup.start;
    start.live = true;
    let rules = h3_map_view::timeline::Rules::new(&tables, &layout, h3_render::Bugs::default());
    let mut map = h3_map_view::timeline::Loop::start(rules, &start).unwrap();
    // The cover's box waits for the player's OK.
    for t in [0, 402, 462, 2_000] {
        map.run(t, &[]).unwrap();
        assert!(
            map.drawn().message.is_some() && map.drawn().cover.is_some(),
            "{t} ms"
        );
        assert_eq!(map.state(t).other, None, "{t} ms");
    }
    // Its OK: Red's walk in Blue's sight, uncovered (kind 5 with Red's crest, its sand and glass
    // not stepped), then the map's day-8 timed event's box over Red's window (E24 M7 T6c4, design-m7
    // §7.49: before Blue's start's redraw), then Blue's day with the week's box.
    use h3_map_view::timeline::Action;
    use h3_ui::message::Key;
    map.run(2_001, &[Action::BoxKey(Key::Ok)]).unwrap();
    map.run(2_002, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let mut t = 2_002;
    let mut walked = 0;
    while let Some(other) = map.state(t).other {
        assert_eq!(other, [0, 0, 0], "{t} ms");
        assert!(map.drawn().cover.is_none(), "{t} ms");
        if map.drawn().message.is_some() {
            break;
        }
        walked += 1;
        t += 1;
        map.run(t, &[]).unwrap();
        assert!(t < 60_000, "the replay never ends");
    }
    assert!(walked > 100, "{walked} ms of Red's walk");
    assert_eq!(map.state(t).player, 1, "the event's box at Blue's start");
    map.run(t + 1, &[Action::BoxKey(Key::Ok)]).unwrap();
    map.run(t + 2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    t += 2;
    let s = map.state(t);
    assert_eq!((s.player, s.shown), (1, Some(1)));
    assert!(
        s.drawn.cover.is_none() && s.drawn.message.is_some(),
        "the week's box"
    );
}

#[test]
fn a_random_monster_fought_where_the_walk_stopped_attacks_as_what_it_became() {
    // E24 M5 T13 (the fifth hand test, design §5.54): on Judgement Day Blue's day-2 walk to
    // 22,22 enters the zone of the Royal Griffins at 21,21, a random monster in the map file
    // (`AVWmon3.def`, class 74, subclass 0); its fight, told where the walk stopped, drew the
    // attack DEF's frame of creature 0 (the Pikemen), not of what the start made of it (5, the
    // Royal Griffins: frame 10, the hero not left of it). The fifth kit's moves (`m5e-out`), the
    // battle by Auto Combat; on the shipped map (skipped without the installation).
    let install = crate::files::default_install();
    let map = install.join("Maps/Judgement Day.h3m");
    if !map.exists() {
        return;
    }
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&map, None, (0, UNLIMITED), &rules).unwrap();
    let script = "0 end-turn
1 move 1 31,34,0 30,34,0 29,33,0 29,32,0 29,31,0 29,30,0 29,29,0 29,28,0 29,27,0 28,26,0
1 answer close
1 move 1 27,25,0 26,24,0 25,23,0
1 end-turn
0 end-turn
1 move 1 24,23,0 23,23,0 22,22,0
1 auto
";
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut run = Run::start(&hot);
    let mut left = None;
    for line in &parse(script).unwrap() {
        let before = hot.turn();
        run.step(&mut hot, line).unwrap();
        if before == Some(BLUE) && hot.turn() != Some(BLUE) {
            left = hot.leave(BLUE);
        }
    }
    assert_eq!(hot.turn(), Some(BLUE));
    let dir = crate::files::default_map();
    let mut tables = crate::files::load_tables(&dir).unwrap();
    let layout = crate::files::load_layout(&dir).unwrap();
    let bytes = crate::files::read_archives(&install).unwrap();
    let archives = crate::files::parse_archives(&bytes).unwrap();
    tables.texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let templates = crate::files::templates(&archives).unwrap();
    let assets = crate::paint::Assets {
        tables: &tables,
        layout: &layout,
        archives: &archives,
        templates: &templates,
        bugs: h3_render::Bugs::default(),
    };
    let (record, live) = hot.since(BLUE, left.as_ref()).unwrap();
    let (setup, _) =
        crate::paint::for_live(&assets, (record, &rules, live), "Blue's day 2".to_owned()).unwrap();
    let fights: Vec<_> = setup
        .start
        .finds
        .iter()
        .filter_map(|f| {
            let at = (f.at.x, f.at.y, f.at.z);
            f.fight.as_ref().map(|fight| (at, f.blocks, fight.attacker))
        })
        .collect();
    let [(at, blocks, attacker)] = fights[..] else {
        panic!("one fight: {fights:?}");
    };
    // Told where the walk stopped, beside the Griffins: the find on the hero's tile, no block.
    assert_eq!((at, blocks), ((22, 22, 0), None));
    assert_eq!(
        attacker,
        Some(5 * 2),
        "the Royal Griffins' attack, not the Pikemen's"
    );
}

/// Red's Castle with Red's hero on its entrance, Blue's hero far off; a timed event and the
/// town's event of Red's on day 2 (a gain, losses; six buildings, the Stables and two dwellings
/// among them; creatures of three levels, one lost): `clients/map/situations/seq-turn-town-visit`'s
/// kind (E24 M7 T6c4).
const TOWN_EVENTS: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [6, 3], class = 2 }, { at = [32, 32], owner = 1 }]
towns = [{ at = [8, 3], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor", bits = [3], events = [
    { message = "A town event.", resources = [-30, 0, -5, 0, 0, 0, 1000], players = [0], day = 2, bits = [6, 7, 8, 20, 22, 32], creatures = [5, 0, 3, 2, 0, 0, 0] },
] }]
events = [{ message = "A timed event.", resources = [0, 0, 0, 0, 0, 0, 500], players = [0], day = 2 }]
view = [0, 0, 0]
"#;

/// The Castle's and the hero's templates (`Objects.txt` lines).
const TOWN_EVENTS_TEMPLATES: [&str; 2] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// The installation's assets as play reads them, given to `f`; nothing without the installation.
pub(crate) fn with_assets(f: impl FnOnce(&crate::paint::Assets<'_>)) {
    let install = crate::files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let dir = crate::files::default_map();
    let mut tables = crate::files::load_tables(&dir).unwrap();
    let layout = crate::files::load_layout(&dir).unwrap();
    let bytes = crate::files::read_archives(&install).unwrap();
    let archives = crate::files::parse_archives(&bytes).unwrap();
    tables.texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let templates = crate::files::templates(&archives).unwrap();
    f(&crate::paint::Assets {
        tables: &tables,
        layout: &layout,
        archives: &archives,
        templates: &templates,
        bugs: h3_render::Bugs::default(),
    });
}

/// Each of `events`' boxes' resources, and the sum of them.
fn added(events: &h3_map_view::timeline::Events) -> (Vec<[i32; 7]>, [i32; 7]) {
    let each: Vec<[i32; 7]> = events.iter().map(|(_, r)| *r).collect();
    let mut sum = [0; 7];
    for r in &each {
        for (s, a) in sum.iter_mut().zip(r) {
            *s += a;
        }
    }
    (each, sum)
}

#[test]
fn a_single_game_s_start_opens_its_events_boxes_before_its_redraw() {
    // E24 M7 T6c4 (design-m7 §7.49): Red's day 2 after its End Turn, Blue a computer's. The
    // record's turn start fired the timed event and the town's: its boxes before the start's
    // redraw, the turn's resources less what they add (on the installation; skipped without it).
    with_assets(|assets| {
        let file = MapFile::with("single-town-events", TOWN_EVENTS, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0]), (0, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (record, live) = hot.since(RED, None).unwrap();
        let label = "Red's day 1".to_owned();
        let (mut setup, heroes) =
            crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
        assert!(setup.start.turns.iter().all(|n| n.before.is_none()));
        assert_eq!(hot.end_turn().unwrap(), Some(RED));
        let (record, live) = hot.since(RED, None).unwrap();
        let label = "Red's day 2".to_owned();
        let turns = crate::paint::live_turns(
            &mut setup.painter,
            (record, &rules, live),
            (&heroes, false),
            label,
        )
        .unwrap();
        let next = turns.last().unwrap();
        let before = next.before.as_ref().unwrap();
        assert!(before.status.is_none() && before.facing.is_none());
        // The timed event's, the town event's message, the visitor's Stables, the buildings',
        // the creatures'.
        let (each, sum) = added(&before.events);
        assert_eq!(each.len(), 5, "{each:?}");
        assert_eq!(each[0], [0, 0, 0, 0, 0, 0, 500]);
        assert_eq!(each[1], [-20, 0, -5, 0, 0, 0, 1_000]);
        assert!(each[2..].iter().all(|r| *r == [0; 7]));
        // Red's treasury as the boxes find it: the day's, before them.
        let seat = hot.seat(RED).and_then(|s| s.view.as_ref()).unwrap();
        let after = seat.treasury.clone();
        let start: Vec<i32> = (after.iter().zip(sum))
            .map(|(&a, s)| i32::try_from(a).unwrap() - s)
            .collect();
        assert_eq!(next.turn.kingdom.resources.to_vec(), start);
    });
}

#[test]
fn a_hot_seat_s_cover_takes_its_turn_s_events_boxes() {
    // E24 M7 T6c4 (design-m7 §7.49, `MCL-STUB-8` narrowed): Red and Blue humans; Red's view of
    // day 2 set up from where Red left it, its cover's boxes the start's events (the first
    // day's since T8b: `a_hot_seat_s_first_day_s_boxes_are_its_opening_cover_s`).
    with_assets(|assets| {
        let file = MapFile::with("seat-town-events", TOWN_EVENTS, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0, 1]), (0, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        assert_eq!(hot.end_turn().unwrap(), Some(BLUE));
        let left = hot.leave(RED);
        assert_eq!(hot.end_turn().unwrap(), Some(RED));
        let (record, live) = hot.since(RED, left.as_ref()).unwrap();
        let label = "Red's day 2".to_owned();
        let (mut setup, _) = crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
        let seated = crate::paint::Seated {
            names: vec![(0, None), (1, None)],
            timed: false,
            computers: false,
            framed: Some(1),
        };
        setup
            .painter
            .play_seat(&mut setup.start, (&seated, true))
            .unwrap();
        let first = &setup.start.turns[0];
        let cover = first.cover.as_ref().unwrap();
        assert!(first.before.is_none() && !cover.opening && !cover.replay);
        let (each, _) = added(&cover.events);
        assert_eq!(each.len(), 5, "{each:?}");
        assert_eq!(each[1], [-20, 0, -5, 0, 0, 0, 1_000]);
    });
}

/// [`TOWN_EVENTS`] with its events on day 1: the game's start fires them (E24 M7 T8b).
fn town_events_first() -> String {
    TOWN_EVENTS.replace("day = 2", "day = 1")
}

/// Each of `events`' boxes' texts (the message's and its pictures' captions), in the items' order.
fn texts(events: &h3_map_view::timeline::Events) -> Vec<Vec<String>> {
    (events.iter())
        .map(|(m, _)| m.shown.texts.values().cloned().collect())
        .collect()
}

/// `player`'s treasury as `hot`'s seat holds it (the snapshot's: after the start's events).
fn treasury(hot: &HotSeat<'_>, player: PlayerId) -> Vec<i32> {
    let view = hot.seat(player).and_then(|s| s.view.as_ref()).unwrap();
    (view.treasury.iter())
        .map(|&a| i32::try_from(a).unwrap())
        .collect()
}

/// `resources` with `sum` added.
fn with_added(resources: [i32; 7], sum: [i32; 7]) -> Vec<i32> {
    resources.iter().zip(sum).map(|(r, s)| r + s).collect()
}

#[test]
fn a_hot_seat_s_first_day_s_boxes_are_its_opening_cover_s() {
    // E24 M7 T8b (`MCL-STUB-8` lifted): Red and Blue humans, Red's timed event and town event on
    // day 1 told by the game's start (`GameStartEvents`): Red's first view's opening cover takes
    // their boxes in the order they fired (the timeline opens them after the start's redraw,
    // `Told::Started`: recorded, `seat-town-start`), the start's resources before them and the
    // snapshot's after them (the gains not counted twice).
    with_assets(|assets| {
        let map = town_events_first();
        let file = MapFile::with("seat-town-first", &map, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0, 1]), (0, UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let (record, live) = hot.since(RED, None).unwrap();
        let label = "Red's day 1".to_owned();
        let (mut setup, _) = crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
        assert_eq!(setup.start.opening.len(), 5);
        let seated = crate::paint::Seated {
            names: vec![(0, None), (1, None)],
            timed: false,
            computers: false,
            framed: Some(1),
        };
        setup
            .painter
            .play_seat(&mut setup.start, (&seated, true))
            .unwrap();
        // Moved onto the opening's cover, none left for a single game's start.
        assert!(setup.start.opening.is_empty());
        let first = &setup.start.turns[0];
        let cover = first.cover.as_ref().unwrap();
        assert!(first.first && cover.opening && !cover.replay && first.before.is_none());
        // The timed event's, the town event's message, the visitor's Stables (its week mark told by
        // the start since protocol v158, E24 M7 R6), the buildings', the creatures'.
        let (each, sum) = added(&cover.events);
        assert_eq!(each.len(), 5, "{each:?}");
        assert_eq!(each[0], [0, 0, 0, 0, 0, 0, 500]);
        assert_eq!(each[1], [-20, 0, -5, 0, 0, 0, 1_000]);
        assert!(each[2..].iter().all(|r| *r == [0; 7]));
        let told = texts(&cover.events);
        assert!(told[0].iter().any(|t| t == "A timed event."), "{told:?}");
        assert!(told[1].iter().any(|t| t == "A town event."), "{told:?}");
        // The resources before the boxes, each adding its own: the snapshot's at the last.
        let resources = setup.start.kingdom.resources;
        assert_eq!(first.turn.kingdom.resources, resources);
        assert_eq!(with_added(resources, sum), treasury(&hot, RED));
        // Played: the cover's box at 0; its OK (no wait without a sound, MCL-Q89) uncovers the start's
        // redraw and opens the first box over it, each OK the next, the bar adding each one's.
        use h3_map_view::timeline::{Action, Loop, Rules};
        use h3_ui::message::Key;
        let events = cover.events.clone();
        let mut start = setup.start;
        start.live = true;
        let rules = Rules::new(assets.tables, assets.layout, h3_render::Bugs::default());
        let mut map = Loop::start(rules, &start).unwrap();
        map.run(0, &[]).unwrap();
        assert!(map.drawn().cover.is_some() && map.drawn().message.is_some());
        let mut held = resources;
        for (k, (message, add)) in events.iter().enumerate() {
            let t = 2 * u32::try_from(k).unwrap();
            map.run(t + 1, &[Action::BoxKey(Key::Ok)]).unwrap();
            map.run(t + 2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
            let drawn = map.drawn();
            assert!(drawn.cover.is_none(), "box {k}");
            assert!(
                drawn
                    .message
                    .as_ref()
                    .is_some_and(|m| std::sync::Arc::ptr_eq(m, message)),
                "box {k}"
            );
            held = <[i32; 7]>::try_from(with_added(held, *add)).unwrap();
            assert_eq!(drawn.kingdom.resources, held, "box {k}");
        }
        let t = 2 * u32::try_from(events.len()).unwrap();
        map.run(t + 1, &[Action::BoxKey(Key::Ok)]).unwrap();
        map.run(t + 2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
        assert!(map.drawn().message.is_none());
        assert_eq!(map.drawn().kingdom.resources.to_vec(), treasury(&hot, RED));
    });
}

#[test]
fn a_single_game_s_first_day_s_boxes_open_at_its_start() {
    // E24 M7 T8b (`MCL-STUB-8` lifted, *provisional*: not recorded): Red alone human, its day 1's
    // events' boxes the start's own (`Start::opening`, opened at 0 after the start's redraw), no
    // turn of their own, the start's resources before them.
    with_assets(|assets| {
        let map = town_events_first();
        let file = MapFile::with("single-town-first", &map, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0]), (0, UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let (record, live) = hot.since(RED, None).unwrap();
        let label = "Red's day 1".to_owned();
        let (setup, _) = crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
        assert!(setup.start.turns.is_empty());
        let (each, sum) = added(&setup.start.opening);
        assert_eq!(each.len(), 5, "{each:?}");
        assert_eq!(each[0], [0, 0, 0, 0, 0, 0, 500]);
        assert_eq!(each[1], [-20, 0, -5, 0, 0, 0, 1_000]);
        let start = setup.start.kingdom.resources;
        assert_eq!(with_added(start, sum), treasury(&hot, RED));
    });
}

#[test]
fn a_first_day_s_town_event_s_creatures_alone_are_shown() {
    // E24 M7 T8b: a town event of day 1 that adds creatures and builds nothing, the Guardhouse
    // standing from the start (its 14 Pikemen): its creatures' box shows the 5 Pikemen it added
    // (told so since protocol v158, E24 M7 R6), not the 19 the snapshot holds.
    with_assets(|assets| {
        let map = TOWN_EVENTS.replace("bits = [3]", "bits = [3, 22]").replace(
            r#"{ message = "A town event.", resources = [-30, 0, -5, 0, 0, 0, 1000], players = [0], day = 2, bits = [6, 7, 8, 20, 22, 32], creatures = [5, 0, 3, 2, 0, 0, 0] }"#,
            r#"{ message = "A town event.", resources = [0, 0, 0, 0, 0, 0, 0], players = [0], day = 1, creatures = [5, 0, 0, 0, 0, 0, 0] }"#,
        );
        assert_ne!(map, TOWN_EVENTS);
        let file = MapFile::with("single-town-creatures", &map, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0]), (0, UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let (record, live) = hot.since(RED, None).unwrap();
        let label = "Red's day 1".to_owned();
        let (setup, _) = crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
        // The town event's message, its creatures'.
        let told = texts(&setup.start.opening);
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told[0].iter().any(|t| t == "A town event."), "{told:?}");
        assert!(told[1].iter().any(|t| t == "5 Pikemen"), "{told:?}");
    });
}

#[test]
fn no_first_day_s_boxes_where_the_start_fired_none() {
    // E24 M7 T8b: the events on day 2, none on day 1: a single game's start opens no box, a hot
    // seat's opening cover none.
    with_assets(|assets| {
        let file = MapFile::with("first-none", TOWN_EVENTS, &TOWN_EVENTS_TEMPLATES);
        let rules = h3_battle_client::maps::rules().unwrap();
        for humans in [&[0][..], &[0, 1][..]] {
            let game = begin(&file.0, Some(humans), (0, UNLIMITED), &rules).unwrap();
            let hot = HotSeat::start(&game, &rules).unwrap();
            let (record, live) = hot.since(RED, None).unwrap();
            let label = "Red's day 1".to_owned();
            let (mut setup, _) =
                crate::paint::for_live(assets, (record, &rules, live), label).unwrap();
            assert!(setup.start.opening.is_empty());
            assert_eq!(setup.start.kingdom.resources.to_vec(), treasury(&hot, RED));
            if humans.len() > 1 {
                let seated = crate::paint::Seated {
                    names: vec![(0, None), (1, None)],
                    timed: false,
                    computers: false,
                    framed: Some(1),
                };
                setup
                    .painter
                    .play_seat(&mut setup.start, (&seated, true))
                    .unwrap();
                let cover = setup.start.turns[0].cover.as_ref().unwrap();
                assert!(cover.opening && cover.events.is_empty());
            }
        }
    });
}
