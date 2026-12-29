use super::*;

use alloc::vec;

use crate::live::Facing;
use crate::timeline::Asked;

const SEQUENCES: &str = include_str!("../../../../map/sequences.toml");

fn one(rest: &str) -> Sequence {
    let text = format!(
        "[[sequence]]\nid = \"s\"\nsituation = \"seq-scroll\"\nms = 100\nwhy = \"a test\"\n{rest}"
    );
    Sequences::parse(&text).unwrap().sequence.remove(0)
}

#[test]
fn reads_a_hot_seat() {
    // E24 M5 T5: the recorded hand-overs, their names, clocks, the game's start and sound.
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let late = sequences.get("seat-hand-over-late").unwrap();
    let names = ["Red".to_string(), "Blue".to_string()];
    assert_eq!(late.names(), Ok(Some(&names[..])));
    assert!(late.timed() && late.sound && !late.start);
    let over = sequences.get("seat-hand-over").unwrap();
    assert!(!over.timed() && over.sound);
    assert!(sequences.get("seat-start").unwrap().start);
    let single = sequences.get("scroll-0").unwrap();
    assert_eq!(single.names(), Ok(None));
    assert!(!single.timed() && !single.sound);
    // A clock or a start without a hot seat, too few or too many names or not letters and
    // digits, a duration past unlimited: refused as the harness refuses them.
    for (rest, why) in [
        ("duration = 0", "without a `hot_seat`"),
        ("start = true", "without a `hot_seat`"),
        ("hot_seat = [\"Red\"]", "two to eight names"),
        (
            "hot_seat = [\"A\", \"B\", \"C\", \"D\", \"E\", \"F\", \"G\", \"H\", \"I\"]",
            "two to eight",
        ),
        ("hot_seat = [\"Red\", \"Bl ue\"]", "letters and digits"),
        ("hot_seat = [\"Red\", \"\"]", "letters and digits"),
        ("hot_seat = [\"Red\", \"Blue\"]\nduration = 11", "0 to 10"),
    ] {
        let s = one(rest);
        assert!(s.names().unwrap_err().contains(why), "{rest}");
    }
    let unlimited = one("hot_seat = [\"Red\", \"Blue\"]\nduration = 10");
    assert!(!unlimited.timed());
    assert!(one("hot_seat = [\"Red\", \"Blue\"]\nduration = 3").timed());
}

#[test]
fn reads_the_recorded_sequences() {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    assert_eq!(sequences.sequence.len(), 341);
    // A sequence the viewer does not draw (E24 M7 T6c2): `drawn = false`, read; those play shows
    // and the viewer cannot (E24 M6 T9, M8: `h3play.py against` compares them; E24 L4, L11).
    let undrawn = |s: &&Sequence| s.drawn.is_some();
    let ids = sequences
        .sequence
        .iter()
        .filter(undrawn)
        .map(|s| s.id.as_str());
    let known = [
        "game-path",
        "battle-garrison-exchange",
        "after-join",
        "after-hidden-whole",
        "dismiss",
        "gate-arrows",
        "key-enter-hero",
        "tavern-hire",
    ];
    assert_eq!(ids.collect::<Vec<_>>(), known);
    assert_eq!(one("drawn = false").drawn, Some(false));
    // A scripted game's engine commands (E24 M4 T4a2): read, the viewer plays its record; since
    // E24 M4 T4b1 its engine's seed, accepted.
    let walk = sequences.get("game-walk").unwrap();
    assert_eq!(walk.script.len(), 3);
    assert_eq!(walk.script[2], "0 move 0 21,15,0");
    assert!(sequences.get("scroll-0").unwrap().script.is_empty());
    assert_eq!(walk.engine_seed, None);
    assert_eq!(sequences.get("game-level").unwrap().engine_seed, Some(74));
    assert_eq!(sequences.get("after-order").unwrap().battle_seed, Some(7));
    // The battle step's plan (E24 M4 T5b2): accepted, one or one per battle.
    let won = sequences.get("battle-won").unwrap();
    assert_eq!(won.battle, Some(BattlePlan::One(Plan::Word("auto".into()))));
    assert_eq!(walk.battle, None);
    let each = one("battle = [\"auto\", \"retreat\"]");
    assert_eq!(
        each.battle,
        Some(BattlePlan::Each(vec![
            Plan::Word("auto".into()),
            Plan::Word("retreat".into())
        ]))
    );
    // A table (E24 M5 T6c: a battle of two humans), its values words or lists of words.
    let table = one("battle = [{ attack = [\"Skeleton\"], by = \"attacker\" }, \"auto\"]");
    let Some(BattlePlan::Each(plans)) = table.battle else {
        panic!("{:?}", table.battle);
    };
    let Plan::Table(first) = &plans[0] else {
        panic!("{plans:?}");
    };
    assert_eq!(first["attack"], PlanValue::Words(vec!["Skeleton".into()]));
    assert_eq!(first["by"], PlanValue::Word("attacker".into()));
    assert_eq!(sequences.get("seat-human-hero").unwrap().script.len(), 6);
    // The status window's kind asked at 0 (E24 M3 T5b2).
    let date = sequences.get("status-date-end").unwrap();
    assert_eq!(date.asked(), Ok(Some(Asked { kind: 1, end: 3000 })));
    assert!(!date.walks());
    assert_eq!(sequences.get("walk-1").unwrap().asked(), Ok(None));
    for wrong in ["[3, 100]", "[1, 0]", "[2, 600001]", "[300, 1]"] {
        let s = one(&format!("status = {wrong}"));
        assert!(s.asked().unwrap_err().contains("is not [1 or 2"), "{wrong}");
    }
    let scroll = sequences.get("scroll-2").unwrap();
    assert_eq!((scroll.situation.as_str(), scroll.ms), ("seq-scroll", 3100));
    assert_eq!(scroll.scroll_speed(), Ok(2));
    let actions = scroll.actions().unwrap();
    assert_eq!(actions[&100], [Action::Scroll(Direction::North)]);
    assert_eq!(actions[&300], [Action::Scroll(Direction::NorthEast)]);
    assert_eq!(actions[&1500], [Action::Scroll(Direction::NorthWest)]);
    // A key's release is a message that does nothing (E24 M3 T6b3: it counts in the ring).
    assert_eq!(actions[&160], [Action::Up]);
    assert_eq!(actions[&2300], [Action::Pointer([2, 300])]);
    assert!(sequences.get("idle").is_none());
    assert_eq!(sequences.get("idle-cycles").unwrap().scroll_speed(), Ok(1));
}

#[test]
fn the_keys_and_the_clicks() {
    let s = one(
        "inputs = [{ at = 1, keydown = \"Home\" }, { at = 1, keyup = \"Home\" }, \
         { at = 2, keydown = \"ctrl+End\" }, { at = 3, click = [300, 200] }, \
         { at = 3, pointer = [700, 300] }]",
    );
    assert_eq!(
        s.actions().unwrap(),
        BTreeMap::from([
            (1, vec![Action::Step(Direction::NorthWest), Action::Up]),
            (2, vec![Action::Scroll(Direction::SouthWest)]),
            (
                3,
                vec![Action::Click([300, 200]), Action::Pointer([700, 300])]
            ),
        ])
    );
    assert!(s.walks());
    assert!(!one("inputs = [{ at = 2, keydown = \"ctrl+Up\" }]").walks());
    assert!(one("hero_speed = 2").walks());
    assert!(one("points = 0").walks());
    assert!(one("inputs = [{ at = 2, click = [1, 1] }]").walks());
    assert!(one("inputs = [{ at = 2, press = [1, 1] }]").walks());
    // The left button apart and the panels' hotkeys (E24 M3 T6b1): a hotkey's release clicks.
    let s = one(
        "inputs = [{ at = 1, press = [641, 380] }, { at = 2, release = [641, 380] }, \
         { at = 3, keydown = \"h\" }, { at = 4, keyup = \"h\" }]",
    );
    assert_eq!(
        s.actions().unwrap(),
        BTreeMap::from([
            (1, vec![Action::Press([641, 380])]),
            (2, vec![Action::Release([641, 380])]),
            (3, vec![Action::Key(Hotkey::NextHero)]),
            (4, vec![Action::KeyUp(Hotkey::NextHero)]),
        ])
    );
    assert!(!one("inputs = [{ at = 2, keydown = \"k\" }]").walks());
    // A message box's Enter and Escape (E24 M4 T1a): its OK's and its Cancel's key, down and up.
    let s = one(
        "inputs = [{ at = 1, keydown = \"Return\" }, { at = 2, keyup = \"Return\" }, \
         { at = 3, keydown = \"Escape\" }, { at = 4, keyup = \"Escape\" }]",
    );
    assert_eq!(
        s.actions().unwrap(),
        BTreeMap::from([
            (1, vec![Action::BoxKey(Key::Ok)]),
            (2, vec![Action::BoxKeyUp(Key::Ok)]),
            (3, vec![Action::BoxKey(Key::Cancel)]),
            (4, vec![Action::BoxKeyUp(Key::Cancel)]),
        ])
    );
    assert!(!s.walks());
    // The chat's keys (E24 M8 T5b2c4b): Tab, BackSpace, Delete, F1 to F8, a letter or digit no
    // other key takes typed; their releases messages that do nothing.
    let s = one(
        "inputs = [{ at = 1, keydown = \"Tab\" }, { at = 1, keyup = \"Tab\" }, \
         { at = 2, keydown = \"b\" }, { at = 2, keydown = \"7\" }, \
         { at = 3, keydown = \"BackSpace\" }, { at = 3, keydown = \"Delete\" }, \
         { at = 4, keydown = \"F1\" }, { at = 4, keydown = \"F8\" }]",
    );
    assert_eq!(
        s.actions().unwrap(),
        BTreeMap::from([
            (1, vec![Action::Tab, Action::Up]),
            (2, vec![Action::Text('b'), Action::Text('7')]),
            (
                3,
                vec![
                    Action::Caret(Caret::BackSpace),
                    Action::Caret(Caret::Delete)
                ]
            ),
            (4, vec![Action::Whisper(0), Action::Whisper(7)]),
        ])
    );
}

#[test]
fn move_reminder_and_the_rolls() {
    // E24 M4 T1a: Move Reminder 0 or 1 (none 0, the harness's settings); the rolls accepted.
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let question = sequences.get("turn-question").unwrap();
    assert_eq!(question.move_reminder(), Ok(true));
    assert_eq!(
        sequences.get("turn-day").unwrap().move_reminder(),
        Ok(false)
    );
    assert_eq!(one("move_reminder = 0").move_reminder(), Ok(false));
    assert_eq!(
        one("move_reminder = 2").move_reminder(),
        Err("s: `move_reminder` 2 is not 0 or 1".into())
    );
    let week = sequences.get("turn-week").unwrap();
    let rolls = week.rolls.as_ref().unwrap();
    assert_eq!((rolls["week_chance"], rolls["week_name"]), (2, 4));
}

#[test]
fn a_computers_turns_options() {
    // E24 M4 T1b2: Computer Walk Speed 2 to 4 (none the harness's 3), Blackout 0 or 1, the seed
    // accepted.
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let speed = |id: &str| sequences.get(id).unwrap().computer_speed();
    assert_eq!(
        (
            speed("ai-walk"),
            speed("ai-walk-slow"),
            speed("ai-walk-fast")
        ),
        (Ok(3), Ok(2), Ok(4))
    );
    let fog = sequences.get("ai-walk-fog").unwrap();
    assert_eq!((fog.seed, fog.blackout()), (Some(1), Ok(false)));
    let blackout = sequences.get("ai-walk-blackout").unwrap();
    assert_eq!(blackout.blackout(), Ok(true));
    assert_eq!(
        one("computer_speed = 5").computer_speed(),
        Err("s: the computer's speed 5 is not 2 to 4".into())
    );
    assert!(one("computer_speed = 1").computer_speed().is_err());
    assert_eq!(
        one("blackout = 2").blackout(),
        Err("s: `blackout` 2 is not 0 or 1".into())
    );
    assert_eq!(one("blackout = 0").blackout(), Ok(false));
}

#[test]
fn a_sequence_tells_what_the_original_drew() {
    // E24 L9b: the sixth pickup's sound of a guard passed, the second text of an empty hut.
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let drew = |id: &str| sequences.get(id).unwrap().drew;
    let of = |pickup, empty| Drew { pickup, empty };
    assert_eq!(
        ["quest-guard-done", "quest-empty", "quest-guard"].map(drew),
        [of(5, 0), of(0, 1), of(0, 0)]
    );
}

#[test]
fn the_selected_heroes_lines() {
    // E24 M4 T1b2: each `hero` line with its millisecond, in order; one without numbers left out.
    let recorded = "0 view 1 2 0
160 hero 6 26 0 2
160 walk 7 1 16 0
900 hero
                    1460 hero 19 25 0 1
";
    let hero = |x, y, facing| Hero {
        at: Pos { x, y, z: 0 },
        facing,
    };
    assert_eq!(
        one("").heroes(recorded),
        Ok(vec![
            (160, hero(6, 26, Direction::East)),
            (1460, hero(19, 25, Direction::NorthEast))
        ])
    );
    for bad in [
        "x hero 1 2 0 0",
        "5 hero 1 2 0",
        "5 hero 1 2 0 8",
        "5 hero 1 2 0 z",
    ] {
        assert_eq!(
            one("").heroes(bad),
            Err(format!("s: the line `{bad}` does not read")),
            "{bad}"
        );
    }
}

#[test]
fn the_right_button_moves_the_pointer_then_gives_its_message() {
    // E24 M6 T5e (design-m6 §6.27): a cast's target dialog cancelled by the right button.
    let s = one("inputs = [{ at = 5, rpress = [340, 148] }, { at = 6, rrelease = [341, 148] }]");
    let actions = s.actions().unwrap();
    assert_eq!(
        actions[&5],
        [Action::Pointer([340, 148]), Action::RightPress]
    );
    assert_eq!(
        actions[&6],
        [Action::Pointer([341, 148]), Action::RightRelease]
    );
}

#[test]
fn refuses_what_breaks_a_rule() {
    for (inputs, message) in [
        (
            "{ at = 1, keydown = \"Up\", keyup = \"Up\" }",
            "s: the input at 1: not exactly one of keydown, keyup, pointer, click, press, release, rpress, \
             rrelease",
        ),
        (
            "{ at = 1 }",
            "s: the input at 1: not exactly one of keydown, keyup, pointer, click, press, release, rpress, \
             rrelease",
        ),
        (
            "{ at = 0, pointer = [1, 1] }",
            "s: the input at 0: out of order or outside 1 to 100",
        ),
        (
            "{ at = 101, pointer = [1, 1] }",
            "s: the input at 101: out of order or outside 1 to 100",
        ),
        (
            "{ at = 5, pointer = [1, 1] }, { at = 4, pointer = [1, 1] }",
            "s: the input at 4: out of order or outside 1 to 100",
        ),
        (
            "{ at = 5, keyup = \"Up\" }",
            "s: the input at 5: `Up` released, never pressed",
        ),
        (
            "{ at = 5, keydown = \"ctrl+a\" }",
            "s: the input at 5: `ctrl+a`: no key of the map's",
        ),
        // T7b2 (F5-7): the button paired as the keys.
        (
            "{ at = 5, release = [1, 1] }",
            "s: the input at 5: the button released, never pressed",
        ),
        (
            "{ at = 5, press = [1, 1] }, { at = 6, press = [1, 1] }",
            "s: the input at 6: the button pressed while it is held",
        ),
        (
            "{ at = 5, press = [1, 1] }, { at = 6, click = [1, 1] }",
            "s: the input at 6: the button pressed while it is held",
        ),
        (
            "{ at = 5, press = [1, 1] }, { at = 6, release = [1, 1] }, { at = 7, release = [1, 1] }",
            "s: the input at 7: the button released, never pressed",
        ),
        (
            "{ at = 5, keydown = \"F9\" }",
            "s: the input at 5: `F9`: no key of the map's",
        ),
        (
            "{ at = 5, keydown = \"Fx\" }",
            "s: the input at 5: `Fx`: no key of the map's",
        ),
        (
            "{ at = 5, keydown = \"bb\" }",
            "s: the input at 5: `bb`: no key of the map's",
        ),
        (
            "{ at = 5, keydown = \"K\" }",
            "s: the input at 5: `K`: no key of the map's",
        ),
        // The right button's (E24 M6 T5e) as the left's.
        (
            "{ at = 5, rrelease = [1, 1] }",
            "s: the input at 5: the right button released, never pressed",
        ),
        (
            "{ at = 5, rpress = [1, 1] }, { at = 6, rpress = [1, 1] }",
            "s: the input at 6: the right button pressed while it is held",
        ),
    ] {
        let s = one(&format!("inputs = [{inputs}]"));
        assert_eq!(s.actions(), Err(message.to_string()), "{inputs}");
    }
    assert_eq!(
        one("scroll_speed = 3").scroll_speed(),
        Err("s: the scroll speed 3 is not 0 to 2".to_string())
    );
    assert_eq!(one("").hero_speed(), Ok(2));
    assert_eq!(one("hero_speed = 4").hero_speed(), Ok(4));
    for speed in [0, 5] {
        assert_eq!(
            one(&format!("hero_speed = {speed}")).hero_speed(),
            Err(format!("s: the hero speed {speed} is not 1 to 4"))
        );
    }
    assert!(Sequences::parse("[[sequence]]\nid = 1").is_err());
}

#[test]
fn the_paths_the_clicks_showed() {
    let s = one(
        "inputs = [{ at = 10, click = [1, 1] }, { at = 20, click = [1, 1] }, \
         { at = 30, keydown = \"Up\" }, { at = 40, click = [5, 5] }]",
    );
    let recorded = "0 view 1 2 0\n10 arrows 3,4,0,12 4,4,0,1\n20 arrows 4,4,0,1\n21 arrows\n\
                    45 screen 1,1,2,2\n50 arrows 7,7,1,26\n";
    let path = |list: &[(u8, u8, u8, u16)]| -> Vec<Arrow> {
        list.iter()
            .map(|&(x, y, z, arrow)| Arrow {
                at: Pos { x, y, z },
                arrow,
            })
            .collect()
    };
    // Each click's first arrows after it, once: 10's, 20's (the rest of 10's), 40's (at 50).
    assert_eq!(
        s.paths(recorded),
        Ok(vec![
            path(&[(3, 4, 0, 12), (4, 4, 0, 1)]),
            path(&[(4, 4, 0, 1)]),
            path(&[(7, 7, 1, 26)]),
        ])
    );
    let twice = one("inputs = [{ at = 10, click = [1, 1] }, { at = 10, click = [1, 1] }]");
    assert_eq!(twice.paths(recorded).unwrap().len(), 1);
    assert_eq!(one("").paths(recorded), Ok(Vec::new()));
    for bad in [
        "x arrows 1,1,0,1",
        "5 arrows 1,1,0",
        "5 arrows 1,1,0,z",
        "5 arrows 300,1,0,1",
    ] {
        assert_eq!(
            s.paths(bad),
            Err(format!("s: the line `{bad}` does not read")),
            "{bad}"
        );
    }
}

#[test]
fn the_adventure_cursors_frames() {
    // E24 M4 T2b2 part B: each `cursor` line of the adventure cursor (type 1) with its
    // millisecond, in order; the default cursor's left out.
    let recorded = "0 cursor 1 0 700 300
100 cursor 0 0 700 300
100 points 1600
                    1460 cursor 1 4 462 364
";
    assert_eq!(one("").reached(recorded), Ok(vec![(0, 0), (1460, 4)]));
    assert_eq!(
        one("").reached(
            "0 view 1 2 0
"
        ),
        Ok(Vec::new())
    );
    for bad in [
        "x cursor 1 0 1 1",
        "5 cursor 1 0 1",
        "5 cursor 1 z 1 1",
        "5 cursor",
    ] {
        assert_eq!(
            one("").reached(bad),
            Err(format!("s: the line `{bad}` does not read")),
            "{bad}"
        );
    }
}

#[test]
fn the_points_memory_held() {
    // E24 M3 T4b: each `points` line with its millisecond, in order.
    let recorded = "0 view 1 2 0\n0 points 2000\n300 hero 17 16 0 0\n300 points 1900\n\
                    400 screen 1,1,2,2\n2700 points 0\n";
    assert_eq!(
        one("").points(recorded),
        Ok(vec![(0, 2000), (300, 1900), (2700, 0)])
    );
    assert_eq!(one("").points("0 view 1 2 0\n"), Ok(Vec::new()));
    for bad in ["x points 1", "5 points", "5 points z", "5 points 1 2"] {
        assert_eq!(
            one("").points(bad),
            Err(format!("s: the line `{bad}` does not read")),
            "{bad}"
        );
    }
}

#[test]
fn the_selected_hero() {
    let hero = |x, owner, facing| LiveHero {
        at: Pos { x, y: 3, z: 0 },
        class: 2,
        owner,
        facing,
        boat: None,
    };
    let heroes = [hero(1, 1, Facing::Up), hero(2, 0, Facing::DownLeft)];
    assert_eq!(
        selected(&heroes, 0),
        Ok(Hero {
            at: Pos { x: 2, y: 3, z: 0 },
            facing: Direction::SouthWest
        })
    );
    assert_eq!(
        selected(&heroes, 3),
        Err("0 heroes of the viewer's colour 3: a walk needs one, its selected hero".to_string())
    );
    assert_eq!(selected_index(&heroes, 0), Ok(1));
    let two = [hero(1, 0, Facing::Up), hero(2, 0, Facing::Up)];
    assert!(selected(&two, 0).is_err());
    assert!(selected_index(&two, 0).is_err());
}

#[test]
fn the_selected_hero_by_the_mouse_overs_facts() {
    let (_, mut live, _) = crate::hover::tests::fixture(false);
    // Without the facts, the one hero of the viewer's colour (here two).
    let mut bare = live.clone();
    bare.hover = None;
    assert!(selected_in(&bare).unwrap_err().contains("2 heroes"));
    // With them, the kingdom's selected hero by its record index.
    assert_eq!(selected_in(&live), Err("no hero selected".into()));
    live.kingdom.selected = Selected::Hero(1);
    assert_eq!(selected_in(&live), Ok(1));
    let hero = selected_hero(&live).unwrap();
    assert_eq!((hero.at.x, hero.at.y), (7, 3));
    live.kingdom.selected = Selected::Hero(5);
    assert!(
        selected_in(&live)
            .unwrap_err()
            .contains("past the facts' list")
    );
    live.kingdom.selected = Selected::Hero(0);
    live.hover.as_mut().unwrap().hero_list[0].0 = 99;
    assert!(
        selected_in(&live)
            .unwrap_err()
            .contains("not on the view's level")
    );
    assert!(selected_hero(&live).is_err());
}
