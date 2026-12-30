//! A computer's attack on a hot seat's human (E24 M5 T6c, design §5.34): the recorded
//! `seat-defend-*` sequences replayed (their timelines as recorded but the palettes' steps after
//! the battle's return, MCL-Q81, and the walk group, MCL-Q82), then the attack's ways one by one.

use super::battles::as_headless;
use super::computers::computing;
use super::hosted::hosted_level;
use super::seats::seated_by;
use super::turns::laid;
use super::*;

use h3_ui::message::{Key, Style};

use crate::live::{ChosenHero, HeroStatus, Turn};
use crate::reach::{BattleAsked, Hosted};
use crate::replay::{Change, Replay};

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
pub(super) fn attacked(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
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
        walk.defends.push(Defend {
            battle: BATTLE,
            winner: i32::try_from(winner).unwrap(),
            told: Some(laid("Red's Hero is under attack!", Style::Ok)),
            levels: levels.clone(),
            lost: lost.clone(),
            flags: flags.clone(),
            moves: None,
            hidden: None,
            at: None,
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
pub(super) fn attacked_to(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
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
    // (Its loop is the attack's: no message the session kept closes it, R-join-9.)
    assert!(l.box_told());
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
    // Play's host's length in its place, and a program that waits for no sound (E24 M6 T9).
    for (heard, waits) in [(Some(9_000), true), (None, false)] {
        let mut hosted = start.clone();
        hosted.host = Some(Hosted {
            covers: vec![(0, heard)],
            runs_on: !waits,
            ..Hosted::default()
        });
        let mut l = attacked_to(&hosted, &actions, 7760);
        assert_eq!(l.switching.is_none(), waits);
        // (An earlier hand-over's before it.)
        let cut = |(at, cue): &(u32, Cue)| *at >= 7_500 && *cue == Cue::CoverEnd;
        assert!(!l.take_cues().iter().any(cut));
    }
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
    assert!(l.owners.contains(&(3, Some(2))));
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

/// A network game's attack's battle (E24 M8 T6b1).
const NETWORK: u32 = 9;

/// `ai-walk`'s computer turn as a server's waiting view has it (E24 M8 T6b1, design-m8 §8.36):
/// the host taking the input on others' turns, the viewer's hero (the map's first) in its list,
/// the walk ending in a battle against it with no box (a network game's), its end left to the
/// host after `moves` of its moves (none: at its end); and that end given: the attacker's win,
/// the viewer's hero off the map.
pub(super) fn network(moves: Option<usize>) -> (Start, BTreeMap<u32, Vec<Action>>, Defend) {
    let (mut start, actions, ..) = computing("ai-walk");
    start.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    let viewer = start.index.unwrap();
    let status = HeroStatus {
        mana: None,
        hero: 1,
        own_name: false,
        skills: [0; 4],
        morale: 0,
        luck: 0,
        army: [None; 7],
    };
    start.chosen.heroes = vec![Some(ChosenHero {
        hero: viewer,
        status,
        path: Vec::new(),
    })];
    let marker = Defend {
        battle: NETWORK,
        winner: -1,
        told: None,
        levels: Vec::new(),
        lost: Vec::new(),
        flags: Vec::new(),
        moves,
        hidden: None,
        at: None,
    };
    start.turns[0].walks[0].defends = vec![marker.clone()];
    let end = Defend {
        winner: 0,
        lost: vec![start.heroes[viewer].at],
        ..marker
    };
    (start, actions, end)
}

/// `start` replayed as the window plays it to `until`: at each battle asked the host's `end` given
/// (to the start too, as the window keeps the host's facts), then its result and its close there;
/// the changes shown, the battles asked, the start with the host's facts and the actions.
fn hosted_attack(
    mut start: Start,
    actions: BTreeMap<u32, Vec<Action>>,
    end: &Defend,
    until: u32,
) -> (
    Vec<Change>,
    Vec<BattleAsked>,
    Start,
    BTreeMap<u32, Vec<Action>>,
) {
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let mut shown = vec![replay.at(0).unwrap()];
    let mut asked = Vec::new();
    while let Some(c) = replay.after(shown.last().unwrap().t, 1_000).unwrap() {
        if let Some(a) = replay.battle_asked().filter(|a| c.t >= a.at) {
            asked.push(a);
            start.add_defended(end);
            replay.add_defended(end);
            start.add_battle(a.battle, None, None);
            replay.add_battle(a, None, None);
            replay.give(a.at, Action::BattleClosed);
            continue;
        }
        if c.t > until {
            break;
        }
        shown.push(c);
    }
    let actions = replay.actions().clone();
    (shown, asked, start, actions)
}

/// `start` played as the window plays it with `actions` to `until`, one millisecond at a time
/// (E24 M8 T6b1): at each battle asked the host's end of it among `ends` given (to the start
/// too), then its result and its close there; at `grafts`' milliseconds the turns given grown on (the start
/// holding them and the replay's grafts, as the window's); at each level-up asked none after it.
/// The changes shown and the start with the host's facts.
pub(super) fn played_live(
    mut start: Start,
    actions: BTreeMap<u32, Vec<Action>>,
    (ends, grafts): (&[Defend], &[(u32, Vec<NextTurn>)]),
    until: u32,
) -> (Vec<Change>, Start, BTreeMap<u32, Vec<Action>>) {
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let mut shown = Vec::new();
    for t in 0..=until {
        if let Some((g, grown)) = grafts.iter().find(|(g, _)| *g == t) {
            replay.grow_turns(*g, grown);
            start.turns.clone_from(grown);
            start.host.get_or_insert_default().grafts = replay.grafts().clone();
        }
        let mut c = replay.at(t).unwrap();
        if let Some(a) = replay.battle_asked().filter(|a| a.at <= t) {
            let end = ends.iter().find(|e| e.battle == a.battle).unwrap();
            start.add_defended(end);
            replay.add_defended(end);
            start.add_battle(a.battle, None, None);
            replay.add_battle(a, None, None);
            replay.give(a.at, Action::BattleClosed);
            c = replay.at(t).unwrap();
        }
        if let Some(asked) = replay.level_asked() {
            let host = start.host.get_or_insert_default();
            host.levels.push(((asked.hero, asked.level), Vec::new()));
            replay.add_level(&asked, &[], None);
            c = replay.at(t).unwrap();
        }
        shown.push(c);
    }
    (shown, start, replay.actions().clone())
}

#[test]
fn a_network_game_s_attack_switches_at_the_walk_s_end_without_a_box() {
    // E24 M8 T6b1 (design-m8 §8.36): `ai-walk`'s computer walks to the waiting viewer's hero in a
    // server's view and attacks it: as it is told (at End Turn, 160: E24 M8 T11), its walk off the
    // view (design-m8 §8.69), no box and no cover: the switch from the screen as it shows, the
    // battle whole at 410 asked of the host. Its end given
    // after it (the attacker's win), the battle closed there: the map back, the viewer's hero
    // dissolved and out of its list at once (its slot left told), the computer's turn going on to
    // the viewer's next day; every change as the headless loop's of the start with the host's
    // facts (the window's check).
    let (start, actions, end) = network(None);
    let (shown, asked, given, actions) = hosted_attack(start, actions, &end, 8000);
    assert_eq!(
        asked,
        [BattleAsked {
            at: 410,
            battle: NETWORK,
            switch: true,
            hidden: false,
        }]
    );
    assert!(shown.iter().all(|c| c.drawn.cover.is_none()));
    assert!(as_headless(&shown, &given, &actions));
    let l = attacked_to(&given, &actions, 159);
    assert!(l.switching.is_none() && l.defending.is_none());
    let l = attacked_to(&given, &actions, 160);
    assert!(l.switching.is_some() && l.defending.is_some() && !l.boxed());
    assert!(l.covered.is_none() && l.drawn().cover.is_none());
    assert_eq!(l.battles(), []);
    let mut l = attacked_to(&given, &actions, 410);
    assert_eq!(l.battles(), [(410, NETWORK)]);
    let mut t = 410;
    while l.dissolving.is_none() {
        t += 1;
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.drawn().left, [0]);
    assert!(l.kingdom.heroes.is_empty() && l.chosen.heroes.is_empty());
    assert_eq!(l.slots_left(), [0]);
    let l = attacked_to(&given, &actions, 8000);
    assert!(l.ai.is_none() && l.next_turn == 2);
}

#[test]
fn an_attack_on_another_s_turn_is_heard_and_a_computer_s_tune_comes_back_after_it() {
    // E24 M8 (design-m8 §8.53; `adventure_battle` 0x4AE1BB, 0x4AE8BA to 0x4AE8D8): the viewer's hero
    // beaten in the computer's turn leaves with its sound, then the turn's tune again and nothing
    // more until the own start; after another human's attack no tune, the map heard on.
    use crate::sound::{self, Cue};
    let (start, actions, end) = network(None);
    let (_, _, mut given, actions) = hosted_attack(start, actions, &end, 8000);
    let tiles = sound::tests::tiles(36, |_, _| 2, |_, _| None);
    given.sound = Some(sound::tests::sound(tiles));
    let heard = |given: &Start| {
        let (_, cues) = play_heard(rules(Bugs::Original), given, &actions, 8000).unwrap();
        let after: Vec<Cue> = (cues.into_iter())
            .filter(|(t, _)| *t > 410)
            .map(|(_, cue)| cue)
            .collect();
        let own = Cue::effect("sysmsg.wav");
        let own = after.iter().position(|c| *c == own).unwrap();
        after[..own].to_vec()
    };
    let killfade = Cue::effect(rules(Bugs::Original).finds.killfade);
    let cues = heard(&given);
    assert_eq!(cues.first(), Some(&killfade));
    assert!(matches!(&cues[1..], [Cue::Music(m)] if m.starts_with("AITheme")));
    given.chat.humans = vec![given.turns[0].turn.player];
    assert_eq!(heard(&given), [killfade]);
}

#[test]
fn a_network_game_s_attack_mid_walk_its_attacker_walking_on_from_a_later_graft() {
    // E24 M8 T6b1: the attack after the first of the walk's two moves (five steps), told with them
    // while the turn is open; the attacker wins and walks on, its other ten steps grafted on with
    // the turn's close and the next day at 4000, after the battle's return. Live and from the
    // start with the host's facts (the window's check: the grafts holding the walk's rest until
    // 4000, its battle not) the same; the walker ends where the whole walk does.
    let (mut start, actions, end) = network(Some(1));
    let ends = vec![
        End {
            after: 5,
            ..End::default()
        },
        End {
            after: 15,
            ..End::default()
        },
    ];
    start.turns[0].walks[0].ends.clone_from(&ends);
    let whole = start.turns.clone();
    start.turns.truncate(1);
    start.turns[0].open = true;
    start.turns[0].walks[0].steps.truncate(5);
    start.turns[0].walks[0].ends.truncate(1);
    let grafts = [(4000, whole.clone())];
    let (shown, given, actions) = played_live(start, actions, (&[end], &grafts), 8000);
    assert!(as_headless(&shown, &given, &actions));
    let l = attacked_to(&given, &actions, 3999);
    assert!(l.ai.is_some() && l.defending.is_none() && l.battles().len() == 1);
    let walker = l.hero.unwrap().at;
    assert_eq!(walker, whole[0].walks[0].steps[4].at);
    let l = attacked_to(&given, &actions, 8000);
    assert!(l.ai.is_none() && l.next_turn == 2);
    assert_eq!(l.heroes[1].at, whole[0].walks[0].steps[14].at);
}

#[test]
fn a_network_game_s_attacker_attacks_again_in_the_same_walk() {
    // E24 M8 T9 (R6-2): the attacker wins after the first of its walk's two moves, walks on and
    // attacks again at its end, the viewer's hero then beaten. Told in one graft or its second
    // half at 4000: both battles shown in their order, the walk known grown by the second; every
    // change as the headless loop's.
    let (mut start, actions, end) = network(Some(1));
    let moved = |after| End {
        after,
        ..End::default()
    };
    let walk = &mut start.turns[0].walks[0];
    walk.ends = vec![moved(5), moved(15)];
    let again = |d: &Defend| Defend {
        battle: NETWORK + 1,
        moves: Some(2),
        ..d.clone()
    };
    walk.defends.push(again(&walk.defends[0]));
    let ends = [
        Defend {
            lost: Vec::new(),
            ..end.clone()
        },
        again(&end),
    ];
    let whole = start.turns.clone();
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let walk = &mut open.turns[0].walks[0];
    walk.steps.truncate(5);
    walk.ends.truncate(1);
    walk.defends.truncate(1);
    assert!(grows(&open.turns[0], &whole[0]) && !grows(&whole[0], &open.turns[0]));
    // The map is behind by the first attack to come (E24 L3, R-l3-5), then by the next: the walk up to
    // it goes on as it happens, none is shown again before a battle (E24 M8, design-m8 §8.69).
    let mut behind: Vec<_> = (0..=4_000)
        .step_by(200)
        .map(|t| attacked_to(&start, &actions, t).behind())
        .collect();
    behind.dedup();
    assert_eq!(behind, [Some(NETWORK), Some(NETWORK + 1)]);
    for (start, grafts) in [(start, Vec::new()), (open, vec![(4000, whole.clone())])] {
        let (shown, given, actions) = played_live(start, actions.clone(), (&ends, &grafts), 10_000);
        assert!(as_headless(&shown, &given, &actions));
        let l = attacked_to(&given, &actions, 10_000);
        let fought: Vec<u32> = l.battles().iter().map(|&(_, n)| n).collect();
        assert_eq!(fought, [NETWORK, NETWORK + 1]);
        assert_eq!(l.drawn().left, [0]);
        assert_eq!(l.heroes[1].at, whole[0].walks[0].steps[14].at);
        assert!(l.ai.is_none() && l.next_turn == 2);
    }
}

#[test]
fn a_network_game_s_defender_wins_and_levels_up_for_the_host() {
    // E24 M8 T6b1: the viewer's hero beats the attacker; at the map's return its level-up (the
    // host's to answer, untimed: no timer runs on another's turn), asked at its OK; given none
    // after it, the walker leaves, no longer selected, and the computer's turn goes on.
    let (start, actions, mut end) = network(None);
    let walked = start.turns[0].walks[0].steps.last().unwrap().at;
    end.winner = 1;
    end.lost = vec![walked];
    end.levels = vec![hosted_level()];
    let mut actions = actions;
    actions.insert(2700, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(2760, vec![Action::BoxKeyUp(Key::Ok)]);
    let (shown, given, actions) = played_live(start, actions, (&[end], &[]), 8000);
    assert!(as_headless(&shown, &given, &actions));
    // Its answer's key its battle's own (E24 L2, R-l2-3).
    let key = (defend::defended_key(NETWORK), 2);
    assert_eq!(given.host.as_ref().unwrap().levels[0].0, key);
    let mut l = attacked_to(&given, &actions, 2690);
    assert!(l.boxed() && l.drawn().left.is_empty() && l.turn_timer.is_none());
    // Its offer's description held by the right button (R-join-4).
    let dialog = l.drawn().message.clone().unwrap();
    let offer = (205..590).find(|&x| crate::levels::offer_at(&dialog, [x, 413]).is_some());
    popups::held_late(&mut l, 2691, [offer.unwrap(), 413]);
    let l = attacked_to(&given, &actions, 2760);
    assert!(!l.boxed() && l.dissolving.is_some());
    assert_eq!((l.drawn().left.as_slice(), l.index), (&[1][..], None));
    // Its list's hero untouched (another's).
    assert_eq!(l.chosen.heroes.len(), 1);
    let l = attacked_to(&given, &actions, 8000);
    assert!(l.ai.is_none() && l.next_turn == 2);
}

#[test]
fn a_defender_s_level_up_is_asked_whatever_the_view_answered_before() {
    // E24 L2 (the review's R-l2-3): the viewer's own heroes' level-ups to level 2, and an earlier
    // defended battle's, were answered in this view: the defender's to level 2 is asked all the
    // same (the answer found under a hero's own key closed its box and asked nobody, so the engine
    // waited for ever). The attack in sight, and one with no step in sight.
    for bare in [false, true] {
        let (mut start, mut actions, mut end) = network(None);
        end.winner = 1;
        end.levels = vec![hosted_level()];
        let walks = &mut start.turns[0].walks;
        if bare {
            let steps = Steps {
                hero: usize::MAX,
                steps: Vec::new(),
                defends: walks[0].defends.clone(),
                ends: Vec::new(),
                seen: Some(false),
                ..walks[0].clone()
            };
            *walks = vec![steps];
            assert!(walks[0].bare());
        }
        let known = start.host.as_mut().unwrap();
        known.levels = (0..start.heroes.len())
            .chain([defend::defended_key(NETWORK - 1)])
            .map(|hero| ((hero, 2), Vec::new()))
            .collect();
        let answered = known.levels.len();
        actions.insert(2700, vec![Action::BoxKey(Key::Ok)]);
        actions.insert(2760, vec![Action::BoxKeyUp(Key::Ok)]);
        let (shown, given, actions) = played_live(start, actions, (&[end], &[]), 8000);
        assert!(as_headless(&shown, &given, &actions));
        let levels = &given.host.as_ref().unwrap().levels;
        assert_eq!(levels.len(), answered + 1, "asked of the host");
        assert_eq!(levels[answered].0, (defend::defended_key(NETWORK), 2));
        let l = attacked_to(&given, &actions, 8000);
        assert!(l.ai.is_none() && l.next_turn == 2);
    }
}

#[test]
fn a_network_game_s_attack_told_after_its_walk_and_its_end_given_alone() {
    // E24 M8 T6b1: an attack from beside after a walk told earlier (its hero's battle with no
    // step of its own): the turn grown at 1000 with the walk's battle alone, the battle then. The end given with no host keeps nothing; given for another battle
    // it changes neither the attack under way nor its switch.
    let (mut start, actions, end) = network(None);
    let whole = start.turns.clone();
    start.turns.truncate(1);
    start.turns[0].open = true;
    start.turns[0].walks[0].defends.clear();
    assert!(grows(&start.turns[0], &whole[0]));
    let mut taken = whole[0].clone();
    taken.walks[0].defends = vec![Defend {
        battle: NETWORK + 1,
        ..end.clone()
    }];
    let mut known = start.turns[0].clone();
    known.walks[0]
        .defends
        .clone_from(&whole[0].walks[0].defends);
    assert!(!grows(&known, &taken));
    let ends = [end.clone()];
    let (shown, given, actions) = played_live(start, actions, (&ends, &[(1000, whole)]), 8000);
    assert!(as_headless(&shown, &given, &actions));
    assert!(attacked_to(&given, &actions, 999).switching.is_none());
    let l = attacked_to(&given, &actions, 1000);
    assert!(l.switching.is_some() && l.defending.is_some());
    let mut l = attacked_to(&given, &actions, 1040);
    let other = Defend {
        battle: NETWORK + 1,
        winner: 1,
        ..end.clone()
    };
    let before = l.defending.clone();
    l.add_defended(&other);
    assert_eq!(l.defending, before);
    assert_eq!(l.switching.as_ref().unwrap().fight.winner, 0);
    l.host = None;
    l.add_defended(&end);
    l.defending = None;
    l.switching = None;
    l.add_defended(&end);
    assert!(l.host.is_none());
}

#[test]
fn a_network_game_s_attack_without_a_walk_switches_from_the_view() {
    // E24 M8 T8a (design-m8 §8.50 step 5, `MCL-STUB-39` lifted): the computer's attack before any
    // step of its in sight, in a walk of no hero: the view goes to the attacked hero and switches from
    // there, no hero selected; its attacker walks on after it as `ai-walk`'s does. Told whole, or the
    // attack alone at 600 and the walk with the turn's close at 4000: every change as the headless
    // loop's.
    let (mut start, actions, end) = network(None);
    let mut walk = start.turns[0].walks[0].clone();
    let viewer = start.heroes[start.index.unwrap()].at;
    let defend = Defend {
        moves: Some(0),
        at: Some(Attacked {
            at: viewer,
            hero: true,
        }),
        ..walk.defends.remove(0)
    };
    let none = Steps {
        hero: usize::MAX,
        steps: Vec::new(),
        unseen: Vec::new(),
        out: Vec::new(),
        sea: Vec::new(),
        ends: Vec::new(),
        seen: Some(false),
        defends: vec![defend],
        ..walk.clone()
    };
    assert!(none.bare());
    start.turns[0].walks = vec![none, walk];
    let end = Defend {
        moves: Some(0),
        lost: Vec::new(),
        ..end
    };
    let whole = start.turns.clone();
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    open.turns[0].walks.clear();
    let mut told = open.turns.clone();
    told[0].walks = whole[0].walks[..1].to_vec();
    let alone = vec![(600, told), (4000, whole.clone())];
    for (start, grafts) in [(start, Vec::new()), (open, alone)] {
        let ends = [end.clone()];
        let (shown, given, actions) = played_live(start, actions.clone(), (&ends, &grafts), 9000);
        assert!(as_headless(&shown, &given, &actions));
        let at = shown.iter().position(|c| c.drawn.switch.is_some()).unwrap();
        let from = u32::try_from(at).unwrap();
        let l = attacked_to(&given, &actions, from);
        let [mx, my] = l.rules.middle;
        let centred = ViewAt {
            x: i32::from(viewer.x) - mx,
            y: i32::from(viewer.y) - my,
            z: viewer.z,
        };
        assert_eq!((l.view, l.lifted), (centred, false));
        assert!(l.defending.is_some() && l.battles().is_empty());
        let l = attacked_to(&given, &actions, 9000);
        assert_eq!(l.battles().len(), 1);
        assert!(l.ai.is_none() && l.next_turn == 2);
        assert_eq!(l.heroes[1].at, whole[0].walks[1].steps[14].at);
    }
}

#[test]
fn what_an_attack_changes_on_the_map_shows_after_its_battle() {
    // E24 M8 T8a (fm1's finding at T9: a server tells a battle's end with what it changed, an end of
    // the walk's own after its moves; no test held their order): the attack at the walk's last step,
    // its beaten hero off the map in the end behind it. Until the battle was asked of the host the hero
    // stands; it is gone once the turn went on.
    let (mut start, actions, end) = network(Some(1));
    let viewer = start.index.unwrap();
    let last = start.turns[0].walks[0].steps.len();
    let moved = End {
        after: last,
        ..End::default()
    };
    let changed = End {
        lost: vec![viewer],
        ..moved.clone()
    };
    start.turns[0].walks[0].ends = vec![moved, changed];
    let end = Defend {
        lost: Vec::new(),
        ..end
    };
    let (shown, asked, given, actions) = hosted_attack(start, actions, &end, 8000);
    assert!(as_headless(&shown, &given, &actions));
    let handed = asked[0].at;
    let gone = |c: &&Change| c.drawn.left.contains(&viewer);
    let first = shown.iter().find(gone).unwrap();
    assert!(first.t > handed, "{} {handed}", first.t);
    let l = attacked_to(&given, &actions, 8000);
    assert!(l.ai.is_none() && l.next_turn == 2 && l.left.contains(&viewer));
}

#[test]
fn a_beaten_hero_leaves_its_list_its_selections_moved_past_it() {
    // E24 M8 T6b1: the viewer's beaten hero out of the list (the second of three): a selection of
    // it none, one past it one less, one before it kept; the turn's end's the same; a hero the
    // list does not hold changes nothing.
    let (start, actions, _) = network(None);
    let mut l = attacked_to(&start, &actions, 200);
    let chosen = l.chosen.heroes[0].clone();
    l.chosen.heroes = vec![chosen.clone(), chosen.clone(), chosen];
    for (i, c) in l.chosen.heroes.iter_mut().enumerate() {
        c.as_mut().unwrap().hero = i;
    }
    l.kingdom.heroes = vec![KingdomHero::default(); 3];
    let left = |selected, before| {
        let mut l = l.clone();
        l.kingdom.selected = selected;
        if let Some(ai) = &mut l.ai {
            ai.ended.before = before;
        }
        l.leave_list(1);
        assert_eq!((l.chosen.heroes.len(), l.kingdom.heroes.len()), (2, 2));
        (l.kingdom.selected, l.ai.map(|ai| ai.ended.before))
    };
    assert_eq!(
        left(Selected::Hero(1), Selected::Hero(2)),
        (Selected::None, Some(Selected::Hero(1)))
    );
    assert_eq!(
        left(Selected::Hero(0), Selected::Town(0)),
        (Selected::Hero(0), Some(Selected::Town(0)))
    );
    let mut none = l.clone();
    none.ai = None;
    none.kingdom.selected = Selected::Hero(2);
    none.leave_list(2);
    assert_eq!(none.kingdom.selected, Selected::None);
    let before = l.clone();
    l.leave_list(7);
    assert_eq!(l.chosen, before.chosen);
}

#[test]
fn a_network_game_s_hidden_attack_shows_its_result_over_the_waiting_view() {
    // E24 M8 T6c (design-m8 §8.39): the waiting viewer's Quick Combat hides the computer's attack:
    // no box, no cover and no switch, the battle asked of the host (hidden) as it is told (at End
    // Turn, 160), the map standing still. Its end given after it with its result
    // window at 2000, which opens over the waiting view then; its OK the map's side of the battle's end as
    // after a shown one (the viewer's hero gone, the computer's turn on to the viewer's next
    // day). Every change as the headless loop's of the start with the host's facts.
    let (mut start, actions, end) = network(None);
    start.turns[0].walks[0].defends[0].hidden = Some(Hidden::default());
    let window = laid("Defeat.", Style::Ok);
    let end = Defend {
        hidden: Some(Hidden {
            asks: Vec::new(),
            result: Some(HiddenResult {
                at: 2_000,
                dialog: window.clone(),
                track: "losecombat".into(),
                clip: None,
            }),
            after: Vec::new(),
            over: None,
        }),
        ..end
    };
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let mut shown: Vec<Change> = vec![replay.at(1_700).unwrap()];
    let asked = replay.battle_asked().unwrap();
    assert_eq!(
        asked,
        BattleAsked {
            at: 160,
            battle: NETWORK,
            switch: true,
            hidden: true,
        }
    );
    assert_eq!(shown[0].drawn.switch, None);
    assert!(shown[0].drawn.cover.is_none());
    start.add_defended(&end);
    replay.add_defended(&end);
    start.add_battle(NETWORK, None, None);
    replay.add_battle(asked, None, None);
    shown.push(replay.at(1_999).unwrap());
    assert_eq!(shown[1].drawn.message, None);
    shown.push(replay.at(2_050).unwrap());
    assert_eq!(shown[2].drawn.message, Some(window));
    // (The host's own box: the viewer's next turn come under it closes it not.)
    assert!(replay.box_told());
    replay.give(2_100, Action::BoxKey(Key::Ok));
    replay.give(2_160, Action::BoxKeyUp(Key::Ok));
    shown.push(replay.at(8_000).unwrap());
    let actions = replay.actions().clone();
    assert!(as_headless(&shown, &start, &actions));
    let mut l = attacked_to(&start, &actions, 2_160);
    assert!(l.switching.is_none() && l.battles().is_empty());
    let mut t = 2_160;
    while l.dissolving.is_none() {
        t += 1;
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.drawn().left, [0]);
    let l = attacked_to(&start, &actions, 8_000);
    assert!(l.ai.is_none() && l.next_turn == 2);
}

#[test]
fn a_hidden_attack_whose_end_shows_no_window_goes_on_all_the_same() {
    // E24 L2 (the review's R-l2-2): the end of a hidden attack given at 2000 with no result window (a
    // record without the battle's snapshots). A question of its still open there keeps it; its close
    // ends the battle as the window's OK does, the viewer's hero gone, the computer's turn on.
    let (mut start, actions, end) = network(None);
    start.turns[0].walks[0].defends[0].hidden = Some(Hidden::default());
    let end = Defend {
        hidden: Some(Hidden {
            over: Some(2_000),
            ..Hidden::default()
        }),
        ..end
    };
    let ask = HiddenAsk {
        at: 1_800,
        dialog: laid("Retreat?", Style::OkCancel),
        answer: None,
    };
    for asked in [false, true] {
        let mut start = start.clone();
        let mut replay = Replay::new(rules(Bugs::Original), &start, actions.clone()).unwrap();
        let mut shown: Vec<Change> = vec![replay.at(1_700).unwrap()];
        let battle = replay.battle_asked().unwrap();
        assert!(battle.hidden);
        if asked {
            replay.hidden_ask(NETWORK, &ask);
            start.add_hidden_ask(NETWORK, &ask);
        }
        start.add_defended(&end);
        replay.add_defended(&end);
        start.add_battle(NETWORK, None, None);
        replay.add_battle(battle, None, None);
        shown.push(replay.at(1_999).unwrap());
        assert_eq!(shown[1].drawn.message.is_some(), asked);
        if asked {
            replay.give(2_100, Action::BoxKey(Key::Ok));
            replay.give(2_160, Action::BoxKeyUp(Key::Ok));
            shown.push(replay.at(2_160).unwrap());
            let answer = replay.hidden_asked().unwrap();
            assert_eq!((answer.battle, answer.k, answer.ok), (NETWORK, 0, true));
            replay.add_hidden_answer(&answer);
            start.add_hidden_answer(&answer);
        }
        shown.push(replay.at(8_000).unwrap());
        let actions = replay.actions().clone();
        assert!(as_headless(&shown, &start, &actions));
        let over = if asked { 2_160 } else { 2_000 };
        let l = attacked_to(&start, &actions, over - 1);
        assert!(l.switching.is_some());
        let l = attacked_to(&start, &actions, over + 1);
        assert!(l.switching.is_none() && l.battles().is_empty());
        let l = attacked_to(&start, &actions, 8_000);
        assert!(l.ai.is_none() && l.next_turn == 2);
    }
}

#[test]
fn a_network_game_s_attack_selects_what_is_attacked_and_calls_the_window() {
    // E24 M8 T10 (design-m8 §8.57; `network_battle` 0x4ACE76 to 0x4ACF1E): `ai-walk`'s attack as it
    // is told, its walk off the view: the window called to the front there, the viewer's hero selected, the view on it (not on the walker); the battle closed, the minimap drawn.
    let (mut start, actions, end) = network(None);
    let viewer = start.heroes[start.index.unwrap()].at;
    start.turns[0].walks[0].defends[0].at = Some(Attacked {
        at: viewer,
        hero: true,
    });
    let (shown, _, given, actions) = hosted_attack(start, actions, &end, 8000);
    assert!(as_headless(&shown, &given, &actions));
    let l = attacked_to(&given, &actions, 159);
    assert_eq!(l.called(), None);
    let l = attacked_to(&given, &actions, 160);
    assert_eq!(l.called(), Some((160, NETWORK)));
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!(l.view, l.centred(viewer));
    assert_eq!(l.drawn().minimap.hero, Some(viewer));
    // Its town attacked; a hero in the town's garrison, in no list, no slot marked; guards of the
    // viewer's elsewhere, nothing.
    let waits = waiting::waiting_start();
    let door = Pos { x: 3, y: 2, z: 0 };
    let far = Pos { x: 6, y: 6, z: 0 };
    for (at, hero, selected, moved) in [
        (door, false, Selected::Town(0), true),
        (door, true, Selected::None, true),
        (far, false, Selected::Hero(1), false),
    ] {
        let mut l = waiting::waiting(&waits);
        l.wait_choose_hero(3, 1);
        let view = l.view;
        l.attacked_selected(4, Some(Attacked { at, hero }));
        assert_eq!(l.kingdom.selected, selected, "{at:?}");
        assert_eq!(l.view, if moved { l.centred(at) } else { view });
    }
}
