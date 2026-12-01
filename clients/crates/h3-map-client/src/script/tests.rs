use h3_game::GameRuleset;

use super::*;
use crate::hot_seat::UNLIMITED;
use crate::hot_seat::tests::hero;
use crate::play::tests::{MapFile, PEASANTS, TWO, peasants};
use crate::play::{Game, begin};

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
/// back as `h3 adventure verify` reads it; its commands and day.
fn verified(hot: &HotSeat<'_>, game: &Game, rules: &GameRuleset) -> (usize, u32) {
    let replay = hot.replay(game).unwrap();
    let root = game.map.parent().unwrap();
    let name = game.map.file_name().unwrap().to_str().unwrap();
    let (map, setup) = h3_files::adventure::load_map(root, name, rules).unwrap();
    replay.verify(rules, &map, &setup).unwrap();
    let text = h3_files::adventure::replay_to_toml(&replay).unwrap();
    let read = h3_files::adventure::parse_replay(&text).unwrap();
    assert_eq!(read, replay);
    (replay.commands.len(), replay.final_day)
}

#[test]
fn a_script_s_lines_read_with_their_numbers() {
    let text = "# Red first\n\n0 to 3 5,3,0 # two tiles east\n1 move 1 30,29,0 30,28,0\n\
                0 end-turn\n  1 auto  \n0 battle defend\n0 answer offer accept\n";
    let lines = parse(text).unwrap();
    let numbers: Vec<usize> = lines.iter().map(|l| l.number).collect();
    assert_eq!(numbers, [3, 4, 5, 6, 7, 8]);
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
    assert_eq!(verified(&hot, &game, &rules), (5, 2));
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
        "line 1 (colour 0): hero 0 does not reach 30,30,0 today"
    );
    assert_eq!(error("5 end-turn"), "line 1: player 5 is no human");
    assert_eq!(error("0 auto"), "line 1 (colour 0): no battle is held");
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
    let (commands, day) = verified(&hot, &game, &rules);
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
        "88 lines: 103 commands accepted, 1 refused, 2 battles; day 8"
    );
    assert_eq!(verified(&hot, &game, &rules), (128, 8));
    let bytes = std::fs::read(&map).unwrap();
    for k in 0..2 {
        let text = hot.record(PlayerId::new(k)).unwrap();
        let loaded = h3_map_view::engine::load(&text, &bytes, &rules).unwrap();
        assert_eq!(loaded.first().unwrap().viewer, k);
    }
}

#[test]
fn a_week_s_first_view_keeps_its_cover_s_box_for_the_player() {
    // E24 M5 T8 (design §5.40): T7b's Blue on day 8 (week 2's first day, its last hero beaten in
    // Red's turn) saw its cover with no "Blue's turn." box. A live view was set up with the record
    // player's input, whose Enter at 402 ms for the new week's message closed the cover's box,
    // which opens first in play. On the shipped map (skipped without the installation).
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
            left = hot.leave(blue, Vec::new());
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
    let (record, live) = hot.since(blue, left.as_ref()).unwrap();
    let label = "Blue's day 8".to_owned();
    let (mut setup, _) =
        crate::paint::for_live(&assets, &map, (record, &rules, live), label, 3_600_000).unwrap();
    assert!(setup.actions.is_empty(), "{:?}", setup.actions);
    let seated = crate::paint::Seated {
        names: hot
            .seats()
            .iter()
            .filter(|s| s.human)
            .map(|s| (s.colour, s.name.clone()))
            .collect(),
        sample: None,
        timed: false,
        computers: false,
        framed: Some(0),
    };
    setup.painter.play_seat(&mut setup.start, &seated).unwrap();
    let date = setup.start.turns[0].turn.kingdom.date;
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
    }
}
