//! A computer's attack on a hot seat's human (E24 M5 T6c, design §5.34): the recorded
//! `seat-defend-*` sequences replayed (their timelines as recorded but the palettes' steps after
//! the battle's return, MCL-Q81, and the walk group, MCL-Q82), then the attack's ways one by one.

use super::seats::seated_by;
use super::turns::laid;
use super::*;

use h3_ui::message::Style;

use crate::live::Turn;

/// The recorded attacks: their situations, timelines, kept live parts and samples.
const DEFENDS: [(&str, &str, &str, &str, &str); 4] = [
    (
        "seat-defend-hero",
        include_str!("../../../../../map/situations/seq-seat-defend-hero.toml"),
        include_str!("../../../../../map/timelines/seat-defend-hero.txt"),
        include_str!("../../../../../map/timelines/seat-defend-hero-live.toml"),
        include_str!("../../../../../map/timelines/seat-defend-hero-sounds.txt"),
    ),
    (
        "seat-defend-level",
        include_str!("../../../../../map/situations/seq-seat-defend-level.toml"),
        include_str!("../../../../../map/timelines/seat-defend-level.txt"),
        include_str!("../../../../../map/timelines/seat-defend-level-live.toml"),
        include_str!("../../../../../map/timelines/seat-defend-level-sounds.txt"),
    ),
    (
        "seat-defend-town",
        include_str!("../../../../../map/situations/seq-seat-defend-town.toml"),
        include_str!("../../../../../map/timelines/seat-defend-town.txt"),
        include_str!("../../../../../map/timelines/seat-defend-town-live.toml"),
        include_str!("../../../../../map/timelines/seat-defend-town-sounds.txt"),
    ),
    (
        "seat-defend-garrison",
        include_str!("../../../../../map/situations/seq-seat-defend-garrison.toml"),
        include_str!("../../../../../map/timelines/seat-defend-garrison.txt"),
        include_str!("../../../../../map/timelines/seat-defend-garrison-live.toml"),
        include_str!("../../../../../map/timelines/seat-defend-garrison-sounds.txt"),
    ),
];

/// The battle's number in the records the binary plays.
const BATTLE: u32 = 8;

/// A recorded attack's start as the binary makes it of a record (`for_sequence` with a hot seat
/// that hands over): the hand-overs' ([`seated_by`]), the computer's turn uncovered with its walk
/// by the recording's `hero` lines (out of the shown human's sight) and the battle at its end:
/// the recording's winner, Red's hero's level-up (`seat-defend-level`), the hero it takes off
/// (Red's, or Tan's walking one) and the town or the garrison it flags Tan's.
fn attacked(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let entry = DEFENDS.iter().find(|d| d.0 == id).unwrap();
    let (mut start, actions, ms, timeline, _) = seated_by(entry);
    let live = entry.3;
    let table: toml::Table = live.parse().unwrap();
    let (heroes, _) = live_heroes(live);
    let types: Vec<u8> = start
        .hover
        .as_ref()
        .unwrap()
        .facts()
        .heroes
        .iter()
        .map(|&(t, _)| t)
        .collect();
    let turns: Vec<Turn> = table["turn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| Turn::read(t).unwrap())
        .collect();
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let lines = sequences.get(id).unwrap().heroes(timeline).unwrap();
    let winner = table["battle"].as_array().unwrap()[0]["winner"]
        .as_integer()
        .unwrap();
    let tile = |x, y| Pos { x, y, z: 0 };
    let (lost, flags, levels) = match id {
        "seat-defend-hero" => (vec![tile(4, 20)], Vec::new(), Vec::new()),
        "seat-defend-level" => (vec![tile(4, 21)], Vec::new(), vec![level_two()]),
        "seat-defend-town" => (Vec::new(), vec![(3, 2)], Vec::new()),
        _ => (Vec::new(), vec![(5, 2)], Vec::new()),
    };
    for (i, next) in start.turns.iter_mut().enumerate() {
        if !matches!(next.turn.status, Status::Turn(_)) {
            continue;
        }
        next.cover = None;
        next.heroes = turn::placed(&heroes, &[], &turns[i]).unwrap();
        next.walks = turn::walks(&turns, i, (&heroes, &types), &lines).unwrap();
        let walk = &mut next.walks[0];
        walk.seen = Some(false);
        walk.unseen = (0..walk.steps.len()).collect();
        walk.defend = Some(Defend {
            battle: BATTLE,
            winner: i32::try_from(winner).unwrap(),
            told: Some(laid("Red's Hero is under attack!", Style::Ok)),
            levels: levels.clone(),
            lost: lost.clone(),
            flags: flags.clone(),
            moves: None,
        });
    }
    (start, actions, ms, timeline)
}

/// Red's hero's level 2 as the record took it: its left offer.
fn level_two() -> LevelBox {
    LevelBox {
        hosted: false,
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: vec![
            crate::levels::Offer {
                skill: 22,
                level: 2,
            },
            crate::levels::Offer { skill: 0, level: 1 },
        ],
        primary: 0,
        chosen: Some(0),
    }
}

/// A timeline's lines but the palettes' steps (MCL-Q81) and the walk group (MCL-Q82).
fn listed(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|l| !l.contains(" cycles ") && !l.contains(" walk "))
        .collect()
}

/// `start`'s loop run with `actions` to `until`.
fn attacked_to(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

#[test]
fn replays_the_computers_attacks() {
    // E24 M5 T6c (design §5.34): at Blue's End Turn (7 500) the computer's walk out of sight,
    // the cover and its box; its OK, the wait, the lists over the cover and the switch (11 760);
    // the battle (12 010); the return under the shield; a beaten hero's dissolve, a level-up, a
    // town or a garrison taken; Red's hand-over after the computer's turn.
    for (id, ..) in DEFENDS {
        let (start, actions, ms, timeline) = attacked(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = listed(lines(&states, &BTreeMap::new()));
        assert_eq!(got, listed(without_screens(timeline)), "{id}");
    }
}

#[test]
fn the_attack_s_cover_box_wait_and_switch() {
    // `seat-defend-hero`: at 7 500 the cover (kind 5 under it, the lists empty) and the box; its
    // OK at 7 760 waits for the cover's sound (at most 4 s: 11 760); then the lists drawn over the
    // cover and the switch from the screen as it shows, no busy cursor; the battle handed over
    // whole at 12 010.
    let (start, actions, ..) = attacked("seat-defend-hero");
    assert_eq!(start.fights(), [BATTLE]);
    // Its battle in the highest human's view (MCL-Q79 (a)); another's, or one with no hot seat,
    // in its own.
    assert_eq!(
        (start.viewing(BATTLE), start.viewing(BATTLE + 1)),
        (Some(1), None)
    );
    let unseated = Start {
        seat: None,
        ..start.clone()
    };
    assert_eq!(unseated.viewing(BATTLE), None);
    let l = attacked_to(&start, &actions, 7500);
    assert!(l.boxed() && l.drawn().cover.is_some_and(|c| !c.lists));
    assert!(matches!(l.drawn().kingdom.status, Some(Status::Turn(_))));
    // Tan's walking hero (selected out of sight, lifted) put back on its tile at the attack's
    // start (`adventure_hero_stop`): drawn nowhere but there.
    let tan = Hero {
        at: Pos { x: 4, y: 21, z: 0 },
        ..l.heroes[2]
    };
    assert_eq!((l.drawn().lifted, l.drawn().hero), (None, Some(tan)));
    assert_eq!(l.heroes[2], tan);
    let l = attacked_to(&start, &actions, 11_759);
    assert!(l.switching.is_none() && !l.boxed());
    let l = attacked_to(&start, &actions, 11_760);
    assert!(l.drawn().cover.is_some_and(|c| c.lists) && l.switching.is_some());
    assert_eq!(l.cursor().kind, DEFAULT_CURSOR);
    let l = attacked_to(&start, &actions, 12_010);
    assert_eq!(l.battles(), [(12_010, BATTLE)]);
    // Its return: the cover gone, the cursor the battle's until the fade in's end.
    let l = attacked_to(&start, &actions, 12_510);
    assert!(l.drawn().cover.is_none() && l.drawn().computer);
    assert_eq!(l.cursor().kind, BATTLE_CURSOR);
    // The computer's screen (Blue's view) without Tan's hero at its middle (E24 M5 T6c's frames).
    assert_eq!((l.drawn().lifted, l.drawn().hero), (None, Some(tan)));
    let l = attacked_to(&start, &actions, 12_610);
    assert_eq!(l.cursor().kind, CURSOR_TYPE);
    // Red's hero (the map's second) off the map, dissolved; Tan's still selected.
    assert_eq!(l.drawn().left, [1]);
    assert!(l.dissolving.is_some() && l.index == Some(2));
    // Without the cover's sound: the switch at the OK.
    let (mut start, actions, ..) = attacked("seat-defend-hero");
    start.seat = start.seat.map(|s| HandOver { sample: None, ..s });
    let l = attacked_to(&start, &actions, 7760);
    assert!(l.switching.is_some());
    // An OK at the sound's end: at once too.
    let (start, mut actions, ..) = attacked("seat-defend-hero");
    for t in [7700, 7760] {
        actions.remove(&t);
    }
    actions.insert(13_300, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(13_360, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = attacked_to(&start, &actions, 13_360);
    assert!(l.switching.is_some());
}

#[test]
fn the_defender_s_level_up_then_the_attacker_leaves() {
    // `seat-defend-level`: at the fade in's end (12 610) Red's hero's level-up over the
    // computer's screen, its keys taken in the computer's turn; at its OK (13 060) Tan's walking
    // hero (the map's third) leaves, no longer selected, its dissolve, then Red's hand-over.
    let (start, actions, ..) = attacked("seat-defend-level");
    let l = attacked_to(&start, &actions, 12_610);
    assert!(l.asks() && l.drawn().left.is_empty());
    let l = attacked_to(&start, &actions, 13_060);
    assert!(!l.boxed() && l.dissolving.is_some());
    assert_eq!((l.drawn().left.as_slice(), l.index), (&[2][..], None));
    let l = attacked_to(&start, &actions, 13_580);
    assert!(l.ai.is_none() && l.boxed() && l.defending.is_none());
}

#[test]
fn a_town_taken_by_the_computer_and_its_turn_s_end() {
    // `seat-defend-town`: no hero off the map, the town Tan's at the fade in's end (12 610), the
    // computer's turn over in that millisecond (no objects' step at its end), Red's hand-over.
    let (start, actions, ..) = attacked("seat-defend-town");
    let l = attacked_to(&start, &actions, 12_609);
    let steps = l.steps;
    let l = attacked_to(&start, &actions, 12_610);
    assert!(l.owners.contains(&(3, 2)));
    assert!(l.ai.is_none() && l.boxed() && l.defending.is_none());
    assert_eq!(l.steps, steps);
}

#[test]
fn an_attack_s_steps_without_an_attack_under_way() {
    // Each of the attack's steps does nothing with none under way.
    let (start, ..) = attacked("seat-defend-hero");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.defend_ok(5);
    assert!(!l.defend_on(5));
    assert_eq!(l.defended_end(5), Ok(()));
    l.defended_after(5).unwrap();
    assert!(l.switching.is_none() && l.cursor().shown);
    l.defended_left(5).unwrap();
    assert!(l.defending.is_none());
    // A level the selected hero's experience reaches with no dialog: refused there.
    l.experience = Some(1500);
    l.experienced = l.index;
    assert_eq!(l.defended_after(5), Err(Unplayable::LevelUp(2)));
}

#[test]
fn an_attack_without_sound_or_a_turn_after_it() {
    // No sound: the cover's box and its wait as with it. The computer's turn with no turn after
    // it: refused at the battle's return, where it ends.
    let (mut start, actions, ..) = attacked("seat-defend-town");
    start.sound = None;
    let l = attacked_to(&start, &actions, 7760);
    assert!(l.switching.is_none() && !l.boxed() && l.defending.is_some());
    // The wait's end switches as with it (no cover's sound to end: E24 M5 T9b).
    let l = attacked_to(&start, &actions, 11_760);
    assert!(l.switching.is_some());
    let (mut start, actions, ..) = attacked("seat-defend-town");
    start.turns.truncate(2);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = (1..=12_610).find_map(|t| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .err()
            .map(|why| (t, why))
    });
    assert_eq!(
        refused,
        Some((12_610, Unplayable::Command(panels::id::END_TURN)))
    );
}
