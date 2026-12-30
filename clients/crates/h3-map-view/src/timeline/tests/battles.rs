//! A battle's switch and its result on the map (E24 M4 T5b2, design §5.21): the map's fade out,
//! the battle's fade in from its first frame, its result's OK, the battle's fade out, the map
//! back and faded in; then a beaten monster taken off the map, a retreated hero gone and the next
//! chosen, or a mine's guards' boxes and its flag (none after a battle the hero did not win: E24
//! M5 T1b).

use super::*;

use h3_ui::message::Style;

use super::turns::{laid, started_by};
use crate::live::{TownName, TownStatus};

/// The recorded sequences (`clients/map/sequences.toml`).
const SEQUENCES: &str = include_str!("../../../../../map/sequences.toml");

/// The sequences' situations, timelines and kept live parts.
const BATTLING: [(&str, &str, &str, &str); 4] = [
    (
        "battle-won",
        include_str!("../../../../../map/situations/seq-battle-won.toml"),
        include_str!("../../../../../map/timelines/battle-won.txt"),
        include_str!("../../../../../map/timelines/battle-won-live.toml"),
    ),
    (
        "battle-retreat",
        include_str!("../../../../../map/situations/seq-battle-retreat.toml"),
        include_str!("../../../../../map/timelines/battle-retreat.txt"),
        include_str!("../../../../../map/timelines/battle-retreat-live.toml"),
    ),
    (
        "battle-mine",
        include_str!("../../../../../map/situations/seq-battle-mine.toml"),
        include_str!("../../../../../map/timelines/battle-mine.txt"),
        include_str!("../../../../../map/timelines/battle-mine-live.toml"),
    ),
    (
        "battle-mine-retreat",
        include_str!("../../../../../map/situations/seq-battle-mine.toml"),
        include_str!("../../../../../map/timelines/battle-mine-retreat.txt"),
        include_str!("../../../../../map/timelines/battle-mine-retreat-live.toml"),
    ),
];

/// The monster's tile and the mine's entrance: above the hero's (5, 5).
pub(super) const AT: Pos = Pos { x: 5, y: 4, z: 0 };

/// The monster or the mine: the map's fifth object (three heroes and a town before it).
pub(super) const OBJECT: usize = 4;

/// The battle's number (the record's `GameEvents`').
pub(super) const BATTLE: u32 = 4;

/// A fight's facts.
pub(super) fn fight(winner: i32, after: AfterBattle) -> Fight {
    Fight {
        attacker: Some(278),
        battle: BATTLE,
        winner,
        after,
        experience: 15,
        object: None,
        army: None,
        mana: None,
        defender: None,
        defender_levels: Vec::new(),
        defender_wait: None,
        hidden: None,
        wake: Default::default(),
    }
}

/// A sequence's find as the binary builds it from a record (the boxes' texts here their own): the
/// Peasants fought at once, beaten or retreated from; the mine's question, its OK the battle, its
/// boxes after it and the flag (retreated from: none of them, the hero gone, E24 M5 T1b).
pub(super) fn battled(id: &str) -> Found {
    let plain = Found {
        marked: None,
        at: AT,
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: Some(OBJECT),
        ask: None,
        flag: None,
        fight: None,
        walk: None,
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    };
    match id {
        "battle-won" => Found {
            fight: Some(fight(0, AfterBattle::Taken)),
            ..plain
        },
        "battle-retreat" => Found {
            fight: Some(fight(1, AfterBattle::Lost)),
            ..plain
        },
        "battle-mine-retreat" => Found {
            blocks: None,
            ask: Some(Question {
                window: false,
                shipyard: None,
                hosted: None,
                asked: laid("Guards?", Style::OkCancel),
                chooses: false,
                yes: Some(Answer {
                    fight: Some(fight(1, AfterBattle::of_guards(1, true))),
                    ..Answer::default()
                }),
                no: None,
                attacker: None,
                second: None,
            }),
            ..plain
        },
        _ => Found {
            blocks: None,
            ask: Some(Question {
                window: false,
                shipyard: None,
                hosted: None,
                asked: laid("Guards?", Style::OkCancel),
                chooses: false,
                yes: Some(Answer {
                    boxes: vec![
                        (laid("Beaten.", Style::Ok), Gain::default()),
                        (laid("Yours now.", Style::Ok), Gain::default()),
                    ],
                    fight: Some(fight(0, AfterBattle::Boxes)),
                    flag: Some((OBJECT, 0)),
                    ..Answer::default()
                }),
                no: None,
                attacker: None,
                second: None,
            }),
            ..plain
        },
    }
}

/// A battle sequence's start, its actions, its end and its timeline.
pub(super) fn battling(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let entry = BATTLING.iter().find(|(b, ..)| *b == id).unwrap();
    let (mut start, actions, ms, timeline) = started_by(sequences.get(id).unwrap(), entry);
    start.finds = vec![battled(id)];
    (start, actions, ms, timeline)
}

#[test]
fn replays_the_recorded_battles() {
    for (id, ..) in BATTLING {
        let (start, actions, ms, timeline) = battling(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
    }
}

/// The loop of a battle sequence run to `until` with its actions.
fn run_to(id: &str, until: u32) -> Loop {
    let (start, actions, _, _) = battling(id);
    run_start(&start, &actions, until)
}

/// The loop of `start` run to `until` with `actions`.
pub(super) fn run_start(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The switch a draw shows.
const fn switch(battle: Option<u32>, shift: u8, ended: bool) -> Option<Switch> {
    Some(Switch {
        battle,
        shift,
        ended,
    })
}

#[test]
fn the_switch_fades_the_map_out_the_battle_in_and_back() {
    // `battle-won`: the attack at 100 (the busy cursor), the map's shifts 1 and 2 at 150 and 200
    // of the screen as it showed; at 250 the combat cursor and the battle's first frame at its
    // shift 2, 1 at 300, whole at 350 (its line, the battle handed over then); Enter's release at
    // 560 its fade out, the battle's last frame (not kept); at 710 the map back at its shift 2
    // with the adventure cursor, whole at 810.
    let shown = |until| {
        let l = run_to("battle-won", until);
        (l.drawn().switch, l.cursor().kind)
    };
    assert_eq!(shown(100), (None, DEFAULT_CURSOR));
    assert_eq!(shown(149), (None, DEFAULT_CURSOR));
    assert_eq!(shown(150), (switch(None, 1, false), DEFAULT_CURSOR));
    assert_eq!(shown(200), (switch(None, 2, false), DEFAULT_CURSOR));
    assert_eq!(shown(250), (switch(Some(BATTLE), 2, false), BATTLE_CURSOR));
    assert_eq!(shown(300), (switch(Some(BATTLE), 1, false), BATTLE_CURSOR));
    let l = run_to("battle-won", 350);
    assert_eq!(l.drawn().switch, switch(Some(BATTLE), 0, false));
    assert_eq!(l.state(350).battle, Some(0));
    assert_eq!(l.state(351).battle, None);
    assert_eq!(l.battles(), [(350, BATTLE)]);
    assert_eq!(shown(559), (switch(Some(BATTLE), 0, false), BATTLE_CURSOR));
    assert_eq!(shown(560), (switch(Some(BATTLE), 0, true), BATTLE_CURSOR));
    assert_eq!(shown(660), (switch(Some(BATTLE), 2, true), BATTLE_CURSOR));
    assert_eq!(shown(710), (switch(None, 2, false), CURSOR_TYPE));
    assert_eq!(shown(760), (switch(None, 1, false), CURSOR_TYPE));
    let l = run_to("battle-won", 810);
    assert_eq!(l.drawn().switch, None);
    assert!(l.switching.is_none() && l.dissolving.is_some());
    // The walk's end lists the switched battle no more.
    let l = run_to("battle-won", 1600);
    assert_eq!(l.battles(), [(350, BATTLE)]);
    assert!(l.drawn().gone.contains(&OBJECT));
}

#[test]
fn a_battle_puts_the_hero_on_its_tile_until_the_map_is_back() {
    // E24 M5 T1a (design §5.22): `adventure_hero_stop` at the battle's start draws the hero on its
    // tile (no pass 9 blend) in the screen the map's fade out starts from; the map comes back
    // with it there and the mouse hidden, and the fade in's end lifts it again, the mouse shown.
    let l = run_to("battle-won", 99);
    assert!(l.drawn().lifted.is_none());
    let l = run_to("battle-won", 100);
    assert!(l.drawn().hero.is_some() && l.drawn().lifted.is_none());
    let before = l.switching.as_ref().map(|s| s.before.lifted);
    assert_eq!(before, Some(None));
    for t in [710, 760] {
        let l = run_to("battle-won", t);
        assert!(l.drawn().lifted.is_none() && !l.cursor().shown, "{t}");
    }
    // At 810 the monster's dissolve starts from the view with the hero lifted again.
    let l = run_to("battle-won", 810);
    let before = l.dissolving.as_ref().map(|d| d.before.lifted.is_some());
    assert_eq!(before, Some(true));
    // A mine's guards: the view drawn at the question's close, then the objects stepped (the
    // drawn steps as before, memory's one more).
    let l = run_to("battle-mine", 1060);
    let early = run_to("battle-mine", 1059);
    assert!(l.drawn().lifted.is_none());
    assert_eq!(l.drawn().frames, early.drawn().frames);
    assert_eq!((early.state(1059).objects, l.state(1060).objects), (0, 1));
    let l = run_to("battle-mine", 1810);
    assert!(l.drawn().lifted.is_some() && l.cursor().shown);
}

/// The cues a battle sequence gives up to `until`, with a loop on the mine's tile (6, 4).
fn sounded_cues(id: &str, until: u32) -> Vec<(u32, Cue)> {
    let tiles = crate::sound::tests::tiles(36, |_, _| 2, |x, y| (x == 6 && y == 4).then_some(3));
    let (mut start, actions, _, _) = battling(id);
    start.sound = Some(crate::sound::tests::sound(tiles));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut cues = l.take_cues();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        cues.extend(l.take_cues());
    }
    cues
}

#[test]
fn a_won_battle_s_lift_restarts_the_ambient_loops() {
    // E24 M5 T1c (MCL-Q52 (a), design §5.24): `battle-mine` with a loop on the mine's tile, found
    // by the step's end at 100 (the view centred on the hero): at the map's fade in's end, 1810,
    // `hero_select`'s scan with its stop flag, the slot stopped and its loop started again (the
    // hand-over's `effects_stop_all` ended it), no music (the same terrain); nothing of the slots
    // between the hand-over and then.
    let cues = sounded_cues("battle-mine", 1810);
    let at = |t: u32| -> Vec<&Cue> {
        cues.iter()
            .filter(|(c, _)| *c == t)
            .map(|(_, c)| c)
            .collect()
    };
    let loop_3 = |c: &&Cue| matches!(c, Cue::Loop { slot: 0, volume, .. } if *volume > 0);
    assert!(at(100).iter().any(loop_3));
    let back = at(1810);
    assert_eq!(back.first(), Some(&&Cue::LoopStop { slot: 0 }));
    assert!(back.iter().any(loop_3));
    assert!(!back.iter().any(|c| matches!(c, Cue::Music(_))));
    assert!(
        cues.iter()
            .filter(|(t, _)| (1061..1810).contains(t))
            .all(|(_, c)| !matches!(c, Cue::Loop { .. } | Cue::LoopStop { .. }))
    );
}

#[test]
fn a_retreat_s_loops_restart_at_the_next_choice() {
    // E24 M5 T1c (design §5.24): a hero that leaves restarts nothing at the fade in's end (810);
    // the next hero's choice at its dissolve's end (1330) scans around it, far from the loop: the
    // slot stopped.
    let cues = sounded_cues("battle-retreat", 1330);
    let slots = |t: u32| -> Vec<&Cue> {
        cues.iter()
            .filter(|(c, k)| *c == t && matches!(k, Cue::Loop { .. } | Cue::LoopStop { .. }))
            .map(|(_, c)| c)
            .collect()
    };
    assert!(slots(810).is_empty());
    assert_eq!(slots(1330), [&Cue::LoopStop { slot: 0 }]);
}

#[test]
fn a_retreat_keeps_sleep_and_cast_until_the_next_choice() {
    // E24 M5 T1a (design §5.22): `battle-retreat` at 810 the view drawn with the hero lifted, then
    // it leaves; sleep and cast a spell drawn as its selection left them until the town is
    // chosen at 1330.
    let l = run_to("battle-retreat", 810);
    let before = l.dissolving.as_ref().map(|d| d.before.lifted.is_some());
    assert_eq!(before, Some(true));
    assert!(l.buttons().left);
    let off = |l: &Loop| panels::disabled(&l.kingdom, l.buttons(), 1);
    assert!(off(&l).contains(&(panels::id::SLEEP, false)));
    assert!(off(&l).contains(&(panels::id::CAST, false)));
    // The next hero chosen at the dissolve's end: the buttons as its selection's.
    let l = run_to("battle-retreat", 1330);
    assert!(!l.buttons().left && matches!(l.kingdom.selected, Selected::Hero(_)));
}

#[test]
fn the_host_closes_the_battle_and_nothing_else_counts_meanwhile() {
    // The host's close as Enter's release does; a step during the fade and a pointer during the
    // battle do nothing but move the mouse; the close outside a battle nothing.
    let (start, mut actions, _, _) = battling("battle-won");
    actions.retain(|&t, _| t < 500);
    actions.insert(200, vec![Action::Step(Direction::North)]);
    actions.insert(400, vec![Action::Pointer([600, 300])]);
    actions.insert(420, vec![Action::BattleClosed]);
    let l = run_start(&start, &actions, 470);
    assert_eq!(l.drawn().switch, switch(Some(BATTLE), 1, true));
    assert_eq!(l.pointer, [600, 300]);
    let mut l = run_start(&start, &BTreeMap::new(), 50);
    l.run(51, &[Action::BattleClosed]).unwrap();
    assert!(l.switching.is_none());
}

#[test]
fn a_battle_whose_monster_stands_opens_its_level_ups_then_ends_the_visit() {
    // E24 M4 T6 (the reviewer's R2-3): a fight whose record leaves the monster standing
    // (`AfterBattle::Stays`): the experience shown at the map's fade in's end, the visit's own
    // level-ups then (before, none: the next find's), the visit's end after their last.
    let (mut start, mut actions, _, _) = battling("battle-won");
    actions.retain(|&t, _| t < 810);
    start.finds[0].fight = Some(fight(0, AfterBattle::Stays));
    start.finds[0].levels = vec![LevelBox {
        hosted: false,
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 1,
        chosen: None,
    }];
    let l = run_start(&start, &actions, 810);
    assert!(l.boxed() && l.asks());
    actions.insert(900, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(960, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = run_start(&start, &actions, 1000);
    assert!(!l.boxed() && l.dissolving.is_none());
    assert!(!l.drawn().gone.contains(&OBJECT));
    // A recording's hero whose experience reaches a level with no dialog: refused there.
    start.finds[0].levels.clear();
    start.experience = Some(990);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = (1..=810).find_map(|t| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .err()
            .map(|why| (t, why))
    });
    assert_eq!(refused, Some((810, Unplayable::LevelUp(2))));
}

/// The two humans' battles (E24 M5 T6c, design §5.34): their situations, timelines and kept
/// live parts.
const HUMANS: [(&str, &str, &str, &str); 2] = [
    (
        "seat-human-hero",
        include_str!("../../../../../map/situations/seq-seat-human-hero.toml"),
        include_str!("../../../../../map/timelines/seat-human-hero.txt"),
        include_str!("../../../../../map/timelines/seat-human-hero-live.toml"),
    ),
    (
        "seat-human-town",
        include_str!("../../../../../map/situations/seq-seat-human-town.toml"),
        include_str!("../../../../../map/timelines/seat-human-town.txt"),
        include_str!("../../../../../map/timelines/seat-human-town-live.toml"),
    ),
];

/// Blue's town in `seat-human-town`: the map's fourth object.
const BLUE_TOWN: usize = 3;

/// A two humans' sequence's find as the binary builds it from a record: Blue's hero on (11, 12)
/// beaten (on no object), or Blue's town (its entrance (12, 12)) taken by Red.
pub(super) fn defended(id: &str) -> Found {
    let (at, blocks, defender, after) = if id == "seat-human-hero" {
        (
            Pos { x: 11, y: 12, z: 0 },
            crate::engine::visits::NO_OBJECT,
            Defender::Hero,
            AfterBattle::Beaten,
        )
    } else {
        let town = KingdomTown {
            faction: 0,
            fort: true,
            built: false,
        };
        (
            Pos { x: 12, y: 12, z: 0 },
            BLUE_TOWN,
            Defender::Town(town, 0),
            AfterBattle::Captured,
        )
    };
    Found {
        marked: None,
        at,
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: Some(blocks),
        ask: None,
        flag: None,
        fight: Some(Fight {
            defender: Some(defender),
            ..fight(0, after)
        }),
        walk: None,
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }
}

/// A two humans' sequence's start, its actions, its end and its timeline.
pub(super) fn humans(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let entry = HUMANS.iter().find(|(h, ..)| *h == id).unwrap();
    let (mut start, actions, ms, timeline) = started_by(sequences.get(id).unwrap(), entry);
    start.finds = vec![defended(id)];
    (start, actions, ms, timeline)
}

/// A timeline's lines but the screen's and the palettes' steps (MCL-Q81: their phase after the
/// battle's return the harness's).
fn uncycled(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|l| !l.contains(" cycles "))
        .collect()
}

#[test]
fn replays_the_two_humans_battles() {
    // E24 M5 T6c (design §5.34): a walk's battle against another human's hero or town from
    // beside, with the map's fades as a monster's; won, the hero dissolved off the map, or the
    // town Red's at the fade in's end.
    for (id, ..) in HUMANS {
        let (start, actions, ms, timeline) = humans(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = uncycled(lines(&states, &BTreeMap::new()));
        assert_eq!(got, uncycled(without_screens(timeline)), "{id}");
    }
}

#[test]
fn a_beaten_defender_leaves_after_the_fade_in() {
    // `seat-human-hero`: the walk's last node at 500 its visit from beside, move hero off (the
    // click's path made again before it), nothing drawn attacking; at the map's return (1 210)
    // every item drawn, the click's hint gone; at the fade in's end (1 310) Blue's hero (the
    // map's second) off the map, its dissolve under way with the palettes cycling on; at its end
    // (1 830) the minimap drawn without it.
    let (start, actions, ..) = humans("seat-human-hero");
    let l = run_start(&start, &actions, 500);
    assert!(!l.buttons().move_hero && l.switching.is_some());
    assert_eq!(l.drawn().attacking, None);
    let l = run_start(&start, &actions, 1210);
    assert_eq!(l.drawn().hint, Hint::Empty);
    let l = run_start(&start, &actions, 1310);
    assert_eq!(l.drawn().left, [1]);
    assert!(l.dissolving.as_ref().is_some_and(|d| !d.holds));
    let l = run_start(&start, &actions, 1830);
    assert!(l.dissolving.is_none() && l.cursor().shown);
    // Its level-ups first: the dissolve after their last's OK.
    let (mut start, mut actions, ..) = humans("seat-human-hero");
    actions.retain(|&t, _| t < 1310);
    start.finds[0].levels = vec![LevelBox {
        hosted: false,
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 1,
        chosen: None,
    }];
    let l = run_start(&start, &actions, 1310);
    assert!(l.boxed() && l.drawn().left.is_empty());
    actions.insert(1400, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(1460, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = run_start(&start, &actions, 1460);
    assert!(!l.boxed() && l.dissolving.is_some());
    assert_eq!(l.drawn().left, [1]);
    // A recording's hero whose experience reaches a level with no dialog: refused there.
    let (mut start, actions, ..) = humans("seat-human-hero");
    start.experience = Some(990);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = (1..=1310).find_map(|t| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .err()
            .map(|why| (t, why))
    });
    assert_eq!(refused, Some((1310, Unplayable::LevelUp(2))));
}

#[test]
fn a_town_taken_is_the_viewer_s_at_the_fade_in_s_end() {
    // `seat-human-town`: at 1 310 the town's flag Red's, the town at the end of Red's list (no
    // choice of its own), both lists and the minimap drawn; no town screen.
    let (start, actions, ..) = humans("seat-human-town");
    let l = run_start(&start, &actions, 1309);
    assert_eq!(l.kingdom.towns.len(), 1);
    let l = run_start(&start, &actions, 1310);
    assert!(l.owners.contains(&(BLUE_TOWN, Some(0))));
    assert_eq!(l.drawn().minimap.owners, l.owners);
    assert_eq!(l.kingdom.towns.len(), 2);
    assert_eq!(l.drawn().kingdom.towns.len(), 2);
    assert_eq!(l.chosen.towns.last(), Some(&None));
    assert!(!l.boxed());
    // Lost, the town stays Blue's and the hero leaves.
    let (mut start, actions, ..) = humans("seat-human-town");
    if let Some(fight) = &mut start.finds[0].fight {
        fight.winner = 1;
        fight.after = AfterBattle::Lost;
    }
    let l = run_start(&start, &actions, 1310);
    assert!(!l.owners.contains(&(BLUE_TOWN, Some(0))));
    assert_eq!(l.state(1310).hero, None);
}

#[test]
fn the_side_a_fight_is_against_is_the_battle_s() {
    // E24 M5 T8, F5, R5-1: a town taken is the town's; a hero the battle names (on whatever
    // object it stands) or a town not taken (its visitor fought alone) the hero's; else none.
    let town = KingdomTown {
        faction: 0,
        fort: true,
        built: false,
    };
    assert_eq!(
        Defender::of(true, false, Some(town), 0),
        Some(Defender::Town(town, 0))
    );
    assert_eq!(Defender::of(true, false, None, 0), Some(Defender::Hero));
    assert_eq!(
        Defender::of(false, true, Some(town), 0),
        Some(Defender::Hero)
    );
    assert_eq!(Defender::of(false, false, Some(town), 0), None);
    // Taken; beaten; a draw takes both (E24 L4); lost; nothing.
    assert_eq!(
        Defender::Town(town, 0).after(true, true, false),
        AfterBattle::Captured
    );
    let hero = |beaten, lost: bool| Defender::Hero.after(!lost, beaten, lost);
    assert_eq!(hero(true, false), AfterBattle::Beaten);
    assert_eq!(hero(true, true), AfterBattle::Draw);
    assert_eq!(hero(false, true), AfterBattle::Lost);
    assert_eq!(hero(false, false), AfterBattle::Stays);
    // A map garrison (E24 M7's review, item 3): the viewer's once won, else as a hero's defence.
    let garrison = |won, lost| Defender::Garrison(3, 0).after(won, false, lost);
    assert_eq!(garrison(true, false), AfterBattle::Captured);
    assert_eq!(garrison(false, true), AfterBattle::Lost);
    assert_eq!(garrison(false, false), AfterBattle::Stays);
}

#[test]
fn a_garrison_won_is_the_viewer_s_after_the_winner_s_level_ups() {
    // E24 M7's review, item 3 (`visit_object`'s case 33, 0x4A9061: the battle, the winner's levels
    // in it, `garrison_set_owner`): `seat-human-town`'s battle against a map garrison, on its
    // entrance or from beside it. At the fade in's end (1 310) nothing drawn attacking, its flag
    // the viewer's, no town listed; with a level-up the flag after its close, none of its battle's
    // left.
    let (mut start, actions, ..) = humans("seat-human-town");
    if let Some(fight) = &mut start.finds[0].fight {
        fight.defender = Some(Defender::Garrison(BLUE_TOWN, 0));
        fight.experience = 1;
    }
    let flagged = |l: &Loop| l.owners.contains(&(BLUE_TOWN, Some(0)));
    let l = run_start(&start, &actions, 1309);
    assert!(!flagged(&l) && l.drawn().attacking.is_none());
    let l = run_start(&start, &actions, 1310);
    assert!(flagged(&l) && l.boxed.is_none());
    assert_eq!(l.kingdom.towns.len(), 1);
    // Its level-up first, as the map's return's.
    start.finds[0].levels = vec![LevelBox {
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 0,
        chosen: None,
        hosted: false,
    }];
    let l = run_start(&start, &actions, 1310);
    assert!(!flagged(&l) && l.boxed.is_some());
    let mut later = actions.clone();
    later.insert(1400, vec![Action::BoxKey(Key::Ok)]);
    later.insert(1410, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = run_start(&start, &later, 1410);
    assert!(flagged(&l) && l.boxed.is_none());
    assert!(l.drawn().minimap.owners.contains(&(BLUE_TOWN, Some(0))));
    // Its exchange as the host told it (recorded, `battle-garrison-exchange` at 1 660): in that
    // millisecond, the flag in memory alone until it closes.
    let mut l = run_start(&start, &later, 1399);
    l.open_find(1310, &opened::asking(Vec::new()), 0);
    for t in 1400..=1410 {
        l.run(t, later.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(flagged(&l) && l.boxed.is_some());
    assert!(!l.drawn().minimap.owners.contains(&(BLUE_TOWN, Some(0))));
}

#[test]
fn a_beaten_defender_on_an_object_s_entrance_leaves_and_the_object_stays() {
    // E24 M5 T8, F5, R5-1: `seat-human-hero` with Blue's hero on an object's entrance (a mine's:
    // the find blocks on that object, its index one the situation does not draw): dissolved as
    // on bare grass, the object neither taken nor flagged.
    const MINE: usize = 9;
    let (mut start, actions, ..) = humans("seat-human-hero");
    start.finds[0].blocks = Some(MINE);
    let l = run_start(&start, &actions, 500);
    assert_eq!(l.drawn().attacking, None);
    let l = run_start(&start, &actions, 1310);
    assert_eq!(l.drawn().left, [1]);
    let l = run_start(&start, &actions, 1830);
    assert!(l.dissolving.is_none() && l.cursor().shown);
    assert!(!l.drawn().gone.contains(&MINE));
    assert!(l.owners.iter().all(|&(o, _)| o != MINE));
}

#[test]
fn a_hero_beaten_on_a_teleporter_s_exit_leaves_and_the_hero_comes_out_there() {
    // E24 L1 (`visit_hero` 0x4A2800 from the entrance, then `hero_relocate`): `seat-human-hero` as a
    // fight on a teleporter's exit, told where the walk stopped: Blue's hero dissolved off the exit,
    // then the jump onto it, its own dissolve and the visit's end.
    let exit = Pos { x: 11, y: 12, z: 0 };
    let (mut start, actions, ..) = humans("seat-human-hero");
    let leap = Leap {
        to: exit,
        revealed: Vec::new(),
        sighted: Sighted::default(),
        army: [None; 7],
    };
    start.took = Arc::new(Took {
        leaps: vec![(usize::MAX, leap)],
        ..Took::default()
    });
    let l = run_start(&start, &actions, 1829);
    assert_eq!(l.drawn().left, [1]);
    assert_ne!(l.hero.map(|h| h.at), Some(exit));
    let l = run_start(&start, &actions, 1830);
    assert_eq!(l.hero.map(|h| h.at), Some(exit));
    assert!(l.dissolving.is_some());
    let end = 1830 + l.rules.cast.dissolve_ms * DISSOLVE_STEPS;
    let l = run_start(&start, &actions, end + 1);
    assert!(l.dissolving.is_none() && l.cursor().shown && l.idle());
    // What is given while the beaten hero dissolves waits for the jump's end too (R-l1-1).
    let mut early = actions.clone();
    let key = Action::Key(Hotkey::EndTurn);
    early.entry(1500).or_default().push(key);
    let l = run_start(&start, &early, 1830);
    assert_eq!(
        l.dissolving.as_ref().map(|d| d.queued.clone()),
        Some(vec![key])
    );
}

#[test]
fn a_town_s_beaten_visitor_leaves_before_the_town_is_taken() {
    // E24 M5 T8, F5, R5-1 (*provisional*: read, `adventure_battle` 0x4AE80F before `town_visit`'s
    // change of owner): `seat-human-town` with Blue's hero in the town's gate. At the fade in's end
    // (1 310) the visitor dissolves, the town still Blue's; at the dissolve's end (1 830) the town
    // Red's, at the end of its list.
    let gate = Pos { x: 12, y: 12, z: 0 };
    let (mut start, actions, ..) = humans("seat-human-town");
    start.heroes[1].at = gate;
    let l = run_start(&start, &actions, 1310);
    assert_eq!(l.drawn().left, [1]);
    assert!(l.dissolving.is_some());
    assert!(!l.owners.contains(&(BLUE_TOWN, Some(0))));
    assert_eq!(l.kingdom.towns.len(), 1);
    let l = run_start(&start, &actions, 1830);
    assert!(l.dissolving.is_none());
    assert!(l.owners.contains(&(BLUE_TOWN, Some(0))));
    assert_eq!(l.kingdom.towns.len(), 2);
    assert_eq!(l.drawn().minimap.owners, l.owners);
    assert_eq!(l.chosen.towns.last(), Some(&None));
    // Its choice as the record told it (E24 M8 T10): its find's walk's.
    let chosen = ChosenTown {
        at: gate,
        status: TownStatus {
            name: TownName::Record(3),
            buildings: 1 << 10,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 500,
        },
    };
    let took = TownListed {
        row: KingdomTown::default(),
        chosen: chosen.clone(),
    };
    let mut told = start.clone();
    told.finds[0].walk = Some(0);
    told.took = Arc::new(Took {
        towns: vec![(1, took.clone()), (0, took)],
        ..Took::default()
    });
    let l = run_start(&told, &actions, 1830);
    assert_eq!(l.kingdom.towns.len(), 2);
    assert_eq!(l.chosen.towns.last(), Some(&Some(chosen)));
    // Not taken (a garrison hero behind it): the visitor alone leaves (the hero's defence).
    if let Some(fight) = &mut start.finds[0].fight {
        fight.defender = Some(Defender::Hero);
        fight.after = AfterBattle::Beaten;
    }
    let l = run_start(&start, &actions, 1830);
    assert_eq!(l.drawn().left, [1]);
    assert!(!l.owners.contains(&(BLUE_TOWN, Some(0))));
    assert_eq!(l.kingdom.towns.len(), 1);
}

/// A town of the viewer's as its choice shows it.
pub(super) fn first_town() -> ChosenTown {
    ChosenTown {
        at: Pos { x: 16, y: 12, z: 0 },
        status: TownStatus {
            name: TownName::Record(0),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    }
}

#[test]
fn a_retreat_s_hero_leaves_and_the_next_is_chosen() {
    // `battle-retreat`: at 810 the hero deselected, drawn nowhere from its dissolve's first step,
    // its slot gone at once, the second hero chosen at the dissolve's end.
    let l = run_to("battle-retreat", 810);
    assert_eq!(l.state(810).hero, None);
    assert_eq!(l.drawn().left, [0]);
    assert_eq!(l.kingdom.heroes.len(), 1);
    let l = run_to("battle-retreat", 1330);
    assert_eq!(
        l.state(1330).hero.map(|h| h.at),
        Some(Pos { x: 30, y: 5, z: 0 })
    );
    // With no hero left the first town is chosen; with none either, nothing.
    let (mut start, actions, _, _) = battling("battle-retreat");
    start.kingdom.heroes.truncate(1);
    start.chosen.heroes.truncate(1);
    start.chosen.towns = vec![Some(first_town())];
    let l = run_start(&start, &actions, 1330);
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // A town chosen disables sleep and cast a spell again (E24 M5 T1a); the visit's end lights
    // sleep's button by the hero gone (E24 L4; 0x4AAB3F).
    let off = panels::disabled(&l.kingdom, l.buttons(), 1);
    assert!(off.contains(&(panels::id::SLEEP, false)) && off.contains(&(panels::id::CAST, true)));
    // A monster's battle chooses twice (0x4AC917): of two towns the second.
    let mut two = start.clone();
    two.kingdom.towns.push(KingdomTown::default());
    two.chosen.towns.push(Some(first_town()));
    if let Some(fight) = &mut two.finds[0].fight {
        fight.wake.again = true;
    }
    let l = run_start(&two, &actions, 1330);
    assert_eq!(l.kingdom.selected, Selected::Town(1));
    start.chosen.towns.clear();
    let l = run_start(&start, &actions, 1330);
    assert_eq!(l.kingdom.selected, Selected::None);
    start.kingdom.towns.clear();
    let l = run_start(&start, &actions, 1330);
    assert_eq!(l.kingdom.selected, Selected::None);
}

#[test]
fn a_mine_s_guards_boxes_and_flag_after_the_battle() {
    // `battle-mine`: the question's OK at 1060 the switch (the objects stepped once), the battle
    // whole at 1310; at the map's fade in's end, 1810, the guards' box, then the flag's; the flag
    // raised as the last closes, at 2960.
    let l = run_to("battle-mine", 1060);
    assert_eq!(l.state(1060).objects, 1);
    assert!(l.switching.is_some());
    let l = run_to("battle-mine", 1810);
    assert!(l.drawn().message.is_some() && l.owners.is_empty());
    let l = run_to("battle-mine", 2959);
    assert!(l.owners.is_empty());
    let l = run_to("battle-mine", 2960);
    assert_eq!(l.owners.to_vec(), [(OBJECT, Some(0))]);
}

#[test]
fn what_a_battle_s_end_leaves() {
    // A monster that stands, a taken one without an object, a guards' battle without its answer:
    // the visit ended, the experience shown.
    let mut l = run_to("battle-won", 1);
    for after in [AfterBattle::Stays, AfterBattle::Taken, AfterBattle::Boxes] {
        let switching = Switching {
            phase: Phase::Map,
            start: 1,
            before: Arc::new(l.drawn().clone()),
            find: 1,
            fight: fight(0, after),
            rest: None,
            hidden: Hidden::default(),
            answered: 0,
        };
        l.after_battle(2, switching).unwrap();
        assert!(l.dissolving.is_none() && l.boxed.is_none(), "{after:?}");
    }
    // Nothing under way: no step, no phase, no back.
    l.switch_step(3).unwrap();
    l.rephase(3, Phase::Battle);
    l.switch_back(3);
    assert!(l.switching.is_none());
}

#[test]
fn a_find_s_battles() {
    // Its own fight's and its question's answers', in order.
    let won = battled("battle-won");
    assert_eq!(won.battles(), [BATTLE]);
    let mut mine = battled("battle-mine");
    assert_eq!(mine.battles(), [BATTLE]);
    if let Some(question) = &mut mine.ask {
        question.no = Some(Answer {
            fight: Some(Fight {
                battle: 9,
                ..fight(1, AfterBattle::Stays)
            }),
            ..Answer::default()
        });
    }
    assert_eq!(mine.battles(), [BATTLE, 9]);
    assert!(battled("battle-won").ask.is_none());
    let plain = Found { fight: None, ..won };
    assert!(plain.battles().is_empty());
}

#[test]
fn a_battle_s_line() {
    // The battle shown whole: its winner, before the screen's line.
    let (start, actions, ms, _) = battling("battle-retreat");
    let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
    let screens = BTreeMap::from([(350, [0, 0, 800, 600])]);
    let got = lines(&states, &screens);
    let at = got.iter().position(|l| l == "350 battle 1").unwrap();
    assert_eq!(got[at + 1], "350 screen 0,0,800,600");
}

#[test]
fn what_a_battle_s_result_refuses() {
    // A guards' answer with no box whose experience reaches a level the loop has no dialog for:
    // refused where the map comes back (1810).
    let (mut start, actions, _, _) = battling("battle-mine");
    start.experience = Some(0);
    if let Some(Answer { boxes, fight, .. }) =
        start.finds[0].ask.as_mut().and_then(|q| q.yes.as_mut())
    {
        boxes.clear();
        if let Some(fight) = fight {
            fight.experience = 5000;
        }
    }
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = (1..=1810).find_map(|t| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .err()
            .map(|why| (t, why))
    });
    assert_eq!(refused, Some((1810, Unplayable::LevelUp(2))));
    // A retreated hero's next one without its facts: refused at the dissolve's end (1330).
    let (mut start, actions, _, _) = battling("battle-retreat");
    start.chosen.heroes.truncate(1);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = (1..=1330).find_map(|t| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .err()
            .map(|why| (t, why))
    });
    assert_eq!(refused.map(|(t, _)| t), Some(1330));
}

/// A one-tile walk onto `to` as a record gives it, with its battle if any.
pub(super) fn record_walk(to: Pos, battle: Option<u32>) -> Move {
    Move {
        tiles: vec![to],
        points: vec![Some(1460)],
        can_move: None,
        revealed: vec![Vec::new()],
        sea: None,
        battle,
        boats: Vec::new(),
        stops: None,
        halt: None,
        sighted: Sighted::default(),
        flying: false,
        stream: None,
    }
}

/// A battle sequence's start as a record's (E24 M4 T6, the reviewer's R5-11): the engine's walks
/// `moves` with their paths (each one arrow, the destination), no recorded input.
pub(super) fn as_record(id: &str, moves: Vec<Move>) -> Start {
    let (mut start, ..) = battling(id);
    start.paths = moves
        .iter()
        .map(|m| {
            m.tiles
                .iter()
                .map(|&at| Arrow {
                    at,
                    arrow: DESTINATION,
                })
                .collect()
        })
        .collect();
    start.moves = Some(moves);
    start
}

/// The record player's input for `commands` from `start` (the heroes 1 and 2 in slots 0 and 1),
/// and the loop run with it to the record's end.
fn directed(start: &Start, commands: &[Command]) -> (crate::director::Directed, Loop) {
    let d = crate::director::direct(
        rules(Bugs::Original),
        start,
        commands,
        &[(1, 0), (2, 1)],
        crate::director::Pace::default(),
        20_000,
    )
    .unwrap();
    let l = run_start(start, &d.actions, d.end);
    (d, l)
}

use crate::engine::Command;

#[test]
fn a_record_s_walk_onto_a_monster_fights_it_from_beside() {
    // E24 M4 T6 (the reviewer's R5-1, R5-3, R5-7): the record's walk onto the monster's tile is
    // its visit from beside (the hero stays on (5, 5), turned north), the switch as a key's
    // step's; the record player waits through it and closes the battle where it shows whole, that
    // millisecond's change the battle's fade out's first; the monster taken off, the record at its
    // end with the map idle; the battle the map's own, listed once.
    let start = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
    let walk = Command::Walk { hero: 1, to: AT };
    let (d, l) = directed(&start, &[walk]);
    let [(whole, n)] = l.battles() else {
        panic!("one battle handed over: {:?}", l.battles());
    };
    assert_eq!(*n, BATTLE);
    assert!(d.battles.is_empty());
    assert!(d.actions[whole].contains(&Action::BattleClosed));
    let at_whole = run_start(&start, &d.actions, *whole);
    assert_eq!(at_whole.drawn().switch, switch(Some(BATTLE), 0, true));
    assert_eq!(at_whole.state(*whole).battle, Some(0));
    assert_eq!(
        l.hero.map(|h| (h.at, h.facing)),
        Some((Pos { x: 5, y: 5, z: 0 }, Direction::North))
    );
    assert!(l.drawn().gone.contains(&OBJECT));
    assert!(l.idle() && l.walks_left() == 0);
}

#[test]
fn a_record_s_mine_guards_battle_is_handed_over_once_and_its_boxes_answered() {
    // E24 M4 T6 (R5-2, R5-3): the mine's question answered, its battle handed over by the switch
    // alone (none of the record player's own), the switch waited through and closed, the boxes
    // after it given their OK, the flag raised at the record's end.
    let start = as_record("battle-mine", vec![record_walk(AT, None)]);
    let accept = Command::Answer(h3_protocol::wire::game::Answer::Offer {
        consent: h3_protocol::wire::game::Consent::Accept,
    });
    let commands = [
        Command::Walk { hero: 1, to: AT },
        accept,
        Command::Battle(BATTLE),
    ];
    let (d, l) = directed(&start, &commands);
    assert!(d.battles.is_empty());
    assert_eq!(l.battles().len(), 1);
    assert!(l.switching.is_none() && l.boxed.is_none());
    assert_eq!(l.owners.to_vec(), [(OBJECT, Some(0))]);
}

#[test]
fn a_record_s_hero_gone_after_a_battle_moves_the_later_heroes_up() {
    // E24 M4 T6 (R5-6's note): the first hero retreats from the monster; the second, chosen
    // then, is the list's first: its walk's choice is its slot now, nothing chosen again.
    let east = Pos { x: 31, y: 5, z: 0 };
    let start = as_record(
        "battle-retreat",
        vec![record_walk(AT, Some(BATTLE)), record_walk(east, None)],
    );
    let commands = [
        Command::Walk { hero: 1, to: AT },
        Command::Walk { hero: 2, to: east },
    ];
    let (d, l) = directed(&start, &commands);
    assert_eq!(l.slots_left(), [0]);
    let chosen: Vec<_> = d
        .actions
        .values()
        .flatten()
        .filter(|a| matches!(a, Action::Choose(_)))
        .collect();
    assert_eq!(chosen, [&Action::Choose(0), &Action::Choose(0)]);
    assert_eq!(l.hero.map(|h| h.at), Some(east));
}

#[test]
fn what_a_record_s_battle_leaves() {
    // E24 M4 T6 (R5-4, R3-2): a monster's by what its end took off the map; a mine's guards'
    // boxes only after the hero's win, the hero gone where the record takes it.
    assert_eq!(AfterBattle::of_fight(true, false), AfterBattle::Taken);
    assert_eq!(AfterBattle::of_fight(false, true), AfterBattle::Lost);
    assert_eq!(AfterBattle::of_fight(true, true), AfterBattle::Both);
    assert_eq!(AfterBattle::of_fight(false, false), AfterBattle::Stays);
    assert_eq!(AfterBattle::of_guards(0, false), AfterBattle::Boxes);
    assert_eq!(AfterBattle::of_guards(1, true), AfterBattle::Lost);
    assert_eq!(AfterBattle::of_guards(-1, true), AfterBattle::Lost);
    assert_eq!(AfterBattle::of_guards(1, false), AfterBattle::Stays);
}

#[test]
fn a_mine_s_guards_not_beaten_show_no_box_and_raise_no_flag() {
    // E24 M5 T1b (MCL-Q51, design §5.23; since E24 M4 T6, R5-4 and R3-2, as built): the
    // question's OK, the hero retreating (`battle-mine-retreat`, as recorded): no guards' box, no
    // mine's box, no flag; the hero gone at the map's fade in's end, 1810, as a retreat's, the
    // next one chosen at its dissolve's end, 2330, the mine still neutral.
    let l = run_to("battle-mine-retreat", 1810);
    assert_eq!(l.state(1810).hero, None);
    assert_eq!(l.drawn().left, [0]);
    assert!(l.boxed.is_none() && l.owners.is_empty());
    let l = run_to("battle-mine-retreat", 2330);
    assert_eq!(
        l.state(2330).hero.map(|h| h.at),
        Some(Pos { x: 30, y: 5, z: 0 })
    );
    assert!(l.owners.is_empty() && l.boxed.is_none());
}

#[test]
fn a_draw_takes_the_hero_then_the_monster() {
    // E24 M4 T6 (R5-4): the hero's dissolve first (gone at 810, the next chosen at its end), then
    // the monster's (`killfade.82M`, 8 steps of 65 ms), the mouse shown at its end.
    let (mut start, actions, _, _) = battling("battle-retreat");
    start.finds[0].fight = Some(fight(-1, AfterBattle::of_fight(true, true)));
    let l = run_start(&start, &actions, 810);
    assert_eq!(l.state(810).hero, None);
    assert!(!l.drawn().gone.contains(&OBJECT));
    let l = run_start(&start, &actions, 1330);
    assert!(l.hero.is_some() && l.dissolving.is_some());
    assert!(l.drawn().gone.contains(&OBJECT));
    let l = run_start(&start, &actions, 1900);
    assert!(l.dissolving.is_none() && l.cursor().shown);
    // An action given during the monster's dissolve waits for its end, which refuses it.
    let mut l = run_start(&start, &actions, 1400);
    l.run(1401, &[Action::Walk(Pos { x: 1, y: 1, z: 0 })])
        .unwrap();
    let refused = (1402..=1900).find_map(|t| l.run(t, &[]).err());
    assert_eq!(refused, Some(Unplayable::NoPath([1, 1, 0])));
}

use crate::reach::{BattleAsked, Fought, Hosted, LevelAsked};

use super::hosted::hosted_level;
use crate::replay::{Change, Replay};

/// A battle sequence's start live in play (E24 M5 T6a, design §5.33): the engine's walk `walk`
/// known, a host that gave nothing yet, the finds `finds` (their fights' results not given).
fn live(id: &str, walk: Move, finds: Vec<Found>) -> Start {
    let mut start = as_record(id, vec![walk]);
    start.host = Some(Hosted::default());
    start.finds = finds;
    start
}

/// The key's step `direction` at 100, its release at 160, and `more` after them.
fn stepped(direction: Direction, more: &[(u32, Action)]) -> BTreeMap<u32, Vec<Action>> {
    let mut actions = BTreeMap::from([
        (100, vec![Action::Step(direction)]),
        (160, vec![Action::Up]),
    ]);
    for &(t, action) in more {
        actions.entry(t).or_default().push(action);
    }
    actions
}

/// The fight's result the host gives.
fn given(winner: i32, after: AfterBattle, answer: Option<Answer>) -> Fought {
    Fought {
        fight: fight(winner, after),
        answer,
        levels: Vec::new(),
    }
}

/// `start` with `actions` played as the window plays it in play to `until`: each battle asked
/// answered before a change at or after its hand-over shows, with `fought` (kept in the start
/// too, as the window keeps it for its headless check), a switch's closed at its hand-over; the
/// changes shown, the battles asked, and the start and the actions as they ended.
fn replayed(
    start: Start,
    actions: BTreeMap<u32, Vec<Action>>,
    fought: Option<&Fought>,
    until: u32,
) -> (
    Vec<Change>,
    Vec<BattleAsked>,
    Start,
    BTreeMap<u32, Vec<Action>>,
) {
    replayed_with(start, actions, (fought, None), until)
}

/// [`replayed`] with the walked hero's army the host gives with each battle (E24 M5 T8, F5,
/// R5-2).
fn replayed_with(
    mut start: Start,
    actions: BTreeMap<u32, Vec<Action>>,
    (fought, army): (Option<&Fought>, Option<[Option<Stack>; 7]>),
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
            start.add_battle(a.battle, fought, army);
            replay.add_battle(a, fought, army);
            if a.switch {
                replay.give(a.at, Action::BattleClosed);
            }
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

/// Whether every change of `shown` is what a headless play of `start` with `actions` shows at
/// its millisecond (the window's check).
pub(super) fn as_headless(
    shown: &[Change],
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
) -> bool {
    let until = shown.last().map_or(0, |c| c.t);
    let states = play(rules(Bugs::Original), start, actions, until).unwrap();
    shown.iter().all(|c| {
        let s = &states[usize::try_from(c.t).unwrap()];
        s.drawn == c.drawn && s.cursor == c.cursor
    })
}

#[test]
fn a_live_fight_from_beside_asks_the_host_where_it_shows_whole() {
    // E24 M5 T6a (design §5.33): live, the key's step onto the Peasants their fight from beside,
    // its switch as a record's; at the battle whole (350) the battle is asked of the host, the
    // map waiting; given, the host's close at that millisecond, the result as the record's (the
    // Peasants taken off), every change as the headless loop's of the start with the result.
    let found = Found {
        fight: Some(fight(-1, AfterBattle::Stays)),
        ..battled("battle-won")
    };
    let start = live("battle-won", record_walk(AT, Some(BATTLE)), vec![found]);
    let actions = stepped(Direction::North, &[]);
    let l = run_start(&start, &actions, 1_000);
    let ask = BattleAsked {
        at: 350,
        battle: BATTLE,
        switch: true,
        hidden: false,
    };
    assert_eq!(l.battle_asked(), Some(ask));
    assert_eq!(l.drawn().switch, switch(Some(BATTLE), 0, false));
    // Won with a loss: the army as the engine projects it.
    let mut army = [None; 7];
    army[0] = Some(Stack {
        creature: 2,
        count: 4,
    });
    let won = Fought {
        fight: Fight {
            army: Some(army),
            ..fight(0, AfterBattle::Taken)
        },
        ..given(0, AfterBattle::Taken, None)
    };
    let (shown, asked, start, actions) = replayed(start, actions, Some(&won), 1_600);
    assert_eq!(asked, [ask]);
    assert!(actions[&350].contains(&Action::BattleClosed));
    assert!(as_headless(&shown, &start, &actions));
    let mut l = run_start(&start, &actions, 1_600);
    let Some(Status::Hero(hero)) = &l.kingdom.status else {
        panic!("the hero's window: {:?}", l.kingdom.status);
    };
    assert_eq!(hero.army, army);
    assert!(l.drawn().gone.contains(&OBJECT));
    assert_eq!(l.battles(), [(350, BATTLE)]);
    assert_eq!(l.battle_asked(), None);
    // The turn goes on: a key's step asks the host its walk.
    l.run(1_601, &[Action::Step(Direction::South)]).unwrap();
    assert!(l.walk_asked().is_some(), "{:?}", l.state(1_601));
    assert_eq!(start.finds[0].fight, Some(won.fight));
    assert!(start.host.as_ref().is_some_and(|h| h.fought(BATTLE)));
}

#[test]
fn a_live_fight_where_the_walk_stopped_switches_there() {
    // E24 M5 T6a: a savage monster's zone entered (the key's step east onto (6, 5), beside the
    // Peasants): its fight told where the walk stopped, the Peasants drawn attacking (their own
    // frame), no plain cut at the walk's end but the switch; won, the Peasants taken off and the
    // visit ended with the hero where it stood.
    let east = Pos { x: 6, y: 5, z: 0 };
    let found = Found {
        at: east,
        blocks: None,
        fight: Some(Fight {
            object: Some(OBJECT),
            ..fight(-1, AfterBattle::Stays)
        }),
        ..battled("battle-won")
    };
    let start = live("battle-won", record_walk(east, Some(BATTLE)), vec![found]);
    let actions = stepped(Direction::East, &[]);
    let (shown, asked, start, actions) = replayed(
        start,
        actions,
        Some(&Fought {
            fight: Fight {
                object: Some(OBJECT),
                ..fight(0, AfterBattle::Taken)
            },
            answer: None,
            levels: Vec::new(),
        }),
        2_000,
    );
    let [ask] = asked[..] else {
        panic!("one battle asked: {asked:?}");
    };
    assert!(ask.switch);
    assert!(as_headless(&shown, &start, &actions));
    let attacking = run_start(&start, &actions, ask.at - 250);
    assert_eq!(
        attacking.drawn().attacking,
        Some(Attacking {
            object: OBJECT,
            frame: 278,
        })
    );
    let l = run_start(&start, &actions, 2_000);
    assert_eq!(l.battles(), [(ask.at, BATTLE)]);
    assert!(l.drawn().gone.contains(&OBJECT));
    assert_eq!(l.hero.map(|h| h.at), Some(east));
    assert!(l.idle());
    // E24 M5 T13 (the fifth hand test, design §5.54): the mouse hidden by the Peasants' dissolve
    // is shown again at its end, the walk having ended at the battle (it stayed hidden).
    let dissolving = run_start(&start, &actions, ask.at + 500);
    assert!(dissolving.dissolving.is_some() && !dissolving.cursor().shown);
    assert!(l.cursor().shown);
    // Its experience reaching a level: the level's dialog at the map's return, the monster still
    // there and the hero not lifted again (`hero_level_up` 0x4AE324 in `adventure_battle`, before
    // `monster_fight`'s removal; the order recorded in `battle-garrison-exchange`); at its close
    // the lift and the dissolve, then the visit's end.
    let mut leveled = start.clone();
    leveled.finds[0].levels = vec![LevelBox {
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 0,
        chosen: None,
        hosted: false,
    }];
    let l = run_start(&leveled, &actions, 2_000);
    assert!(l.drawn().gone.is_empty() && l.drawn().message.is_some());
    assert!(l.chosen_again.is_some() && l.drawn().lifted.is_none() && l.cursor().shown);
    let mut closed = actions.clone();
    closed.insert(2_100, vec![Action::BoxKey(Key::Ok)]);
    closed.insert(2_110, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = run_start(&leveled, &closed, 2_110);
    assert!(l.chosen_again.is_none() && l.dissolving.is_some() && l.drawn().message.is_none());
    let l = run_start(&leveled, &closed, 3_000);
    assert!(l.drawn().gone.contains(&OBJECT) && l.drawn().lifted.is_some());
    assert!(l.idle());
    // The same from beside its tile, as a key's step onto it.
    leveled.finds[0].blocks = Some(OBJECT);
    let l = run_start(&leveled, &closed, 3_000);
    assert!(l.drawn().gone.contains(&OBJECT) && l.drawn().message.is_none());
    // E24 L1 (design-last §9.17): the zone on a teleporter's entrance: the jump at the visit's end.
    let exit = Pos { x: 11, y: 12, z: 0 };
    let leap = Leap {
        to: exit,
        revealed: Vec::new(),
        sighted: Sighted::default(),
        army: [None; 7],
    };
    let mut guarded = start.clone();
    guarded.took = Arc::new(Took {
        leaps: vec![(start.finds[0].walk.unwrap_or(usize::MAX), leap)],
        ..Took::default()
    });
    let l = run_start(&guarded, &actions, 2_000);
    assert!(l.drawn().gone.contains(&OBJECT));
    assert_eq!(l.hero.map(|h| h.at), Some(exit));
    assert!(l.idle() && l.cursor().shown);
    // A step given while the guard dissolves waits for the jump's end too (R-l1-1), the mouse read
    // at once; before the fix it was taken as the jump began.
    let mut early = actions.clone();
    early
        .entry(ask.at + 400)
        .or_default()
        .extend([Action::Step(Direction::East), Action::Pointer([700, 310])]);
    let landed = |t: &u32| run_start(&guarded, &early, *t).hero.map(|h| h.at) == Some(exit);
    let jump = (ask.at + 750..2_000).find(landed).unwrap();
    let l = run_start(&guarded, &early, jump);
    assert!(l.dissolving.is_some() && l.pointer == [700, 310]);
    assert_eq!(l.walk_asked(), None);
    let end = jump + l.rules.cast.dissolve_ms * DISSOLVE_STEPS;
    let l = run_start(&guarded, &early, end - 1);
    assert!(l.walk_asked().is_none() && l.dissolving.is_some());
    let l = run_start(&guarded, &early, end);
    assert_eq!(l.walk_asked().map(|asked| asked.at), Some(end));
}

#[test]
fn a_live_walk_s_battle_with_no_find_is_asked_at_its_end() {
    // E24 M5 T6a: a battle no find of the map's tells (none laid out: a plain cut) asked at the
    // walk's end; given with no find, nothing more (a battle no find tells), the map going on.
    let east = Pos { x: 6, y: 5, z: 0 };
    let start = live("battle-won", record_walk(east, Some(BATTLE)), Vec::new());
    let (shown, asked, start, actions) =
        replayed(start, stepped(Direction::East, &[]), None, 1_000);
    let [ask] = asked[..] else {
        panic!("one battle asked: {asked:?}");
    };
    assert!(!ask.switch && ask.battle == BATTLE);
    assert!(
        !actions
            .values()
            .flatten()
            .any(|a| *a == Action::BattleClosed)
    );
    assert!(as_headless(&shown, &start, &actions));
    let l = run_start(&start, &actions, 1_000);
    assert_eq!(l.battles(), [(ask.at, BATTLE)]);
    assert!(l.idle() && l.drawn().gone.is_empty());
    // Given with the hero's army as the engine projects it (E24 M5 T8, F5, R5-2): the cut's
    // return shows it, in the status window and the drawn one alike.
    let mut army = [None; 7];
    army[1] = Some(Stack {
        creature: 2,
        count: 3,
    });
    let given = live("battle-won", record_walk(east, Some(BATTLE)), Vec::new());
    let (shown, _, given, given_actions) = replayed_with(
        given,
        stepped(Direction::East, &[]),
        (None, Some(army)),
        1_000,
    );
    assert!(as_headless(&shown, &given, &given_actions));
    let l = run_start(&given, &given_actions, 1_000);
    let Some(Status::Hero(hero)) = &l.drawn().kingdom.status else {
        panic!("the hero's window: {:?}", l.drawn().kingdom.status);
    };
    assert_eq!(hero.army, army);
    let before = run_start(&given, &given_actions, ask.at - 1);
    assert!(matches!(&before.kingdom.status, Some(Status::Hero(h)) if h.army != army));
    // A record's walk asks nothing.
    let mut record = start;
    record.host = None;
    let l = run_start(&record, &actions, 1_000);
    assert_eq!((l.battles().len(), l.battle_asked()), (1, None));
}

#[test]
fn a_battle_s_time_on_the_host_s_clock_moves_the_turn_s_timer_on() {
    // E24 M8 T6a (design-m8 §8.35): a server's turn's timer runs on through the viewer's battle,
    // which takes none of the map's time. Given with the battle's result, as the window gives it,
    // the host's 40 s move the timer running at the walk's end on from its hand-over alone (its
    // start and last warning as long before), its first warning, half a minute on, due at once;
    // every change as the headless loop's of the start with the time told. Told for another
    // battle, or with no timer running, nothing moves.
    let east = Pos { x: 6, y: 5, z: 0 };
    let mut start = live("battle-won", record_walk(east, Some(BATTLE)), Vec::new());
    start.clock = Some(TurnClock {
        limit: 60_000,
        running: true,
        tick: 0,
        left: None,
        sample: None,
        expired: Vec::new(),
        hosted: true,
        expiries: Vec::new(),
        lefts: Vec::new(),
        ran: Vec::new(),
        holds: Vec::new(),
    });
    let mut replay =
        Replay::new(rules(Bugs::Original), &start, stepped(Direction::East, &[])).unwrap();
    let mut shown = vec![replay.at(0).unwrap()];
    let mut given = start;
    while let Some(c) = replay.after(shown.last().unwrap().t, 1_000).unwrap() {
        if let Some(a) = replay.battle_asked().filter(|a| c.t >= a.at) {
            // Told anew, the last kept.
            replay.timer_ran(a.battle, 30_000);
            replay.timer_ran(a.battle, 40_000);
            replay.add_battle(a, None, None);
            given.add_battle(a.battle, None, None);
            given.clock.as_mut().unwrap().ran.push((a.battle, 40_000));
            continue;
        }
        if c.t > 1_000 {
            break;
        }
        shown.push(c);
    }
    let actions = replay.actions().clone();
    assert!(as_headless(&shown, &given, &actions));
    let l = run_start(&given, &actions, 1_000);
    let [(at, BATTLE)] = l.battles()[..] else {
        panic!("one battle: {:?}", l.battles());
    };
    assert_eq!(l.turn_timer.unwrap().start, -40_000);
    assert!(l.warned.is_some() && !l.chat().is_empty());
    let before = run_start(&given, &actions, at - 1);
    assert_eq!(before.turn_timer.unwrap().start, 0);
    let mut plain = given.clone();
    plain.clock.as_mut().unwrap().ran = vec![(BATTLE + 1, 40_000)];
    let l = run_start(&plain, &actions, 1_000);
    assert_eq!(l.turn_timer.unwrap().start, 0);
    assert!(l.warned.is_none() && l.chat().is_empty());
    let mut idle = given;
    idle.clock.as_mut().unwrap().running = false;
    assert_eq!(run_start(&idle, &actions, 1_000).turn_timer, None);
}

#[test]
fn a_live_answer_s_battle_asks_the_host_and_shows_the_answer_given() {
    // E24 M5 T6a: the mine's question hosted, its OK's answer the host's (a fight with no result
    // yet); at the battle whole (1310) the battle asked; given, the answer's boxes after it and
    // the flag past them, the host's answer brought up to the result.
    let mut start = live(
        "battle-mine",
        record_walk(AT, None),
        vec![battled("battle-mine")],
    );
    let question = start.finds[0].ask.as_mut().unwrap();
    question.hosted = Some(0);
    let rest = question.yes.take().unwrap();
    let key = AnswerKey {
        find: 0,
        nth: 0,
        pick: Pick::Yes,
    };
    let open = Answer {
        fight: Some(fight(-1, AfterBattle::Stays)),
        ..Answer::default()
    };
    start.host = Some(Hosted {
        answers: vec![(key, open)],
        ..Hosted::default()
    });
    let mut answer = rest.clone();
    let result = answer.fight.take().unwrap();
    let won = Fought {
        fight: result.clone(),
        answer: Some(answer),
        levels: Vec::new(),
    };
    let (_, actions, ..) = battling("battle-mine");
    let actions = actions
        .into_iter()
        .filter(|(t, _)| !(1_500..=1_560).contains(t))
        .collect();
    let (shown, asked, start, actions) = replayed(start, actions, Some(&won), 3_600);
    assert_eq!(
        asked,
        [BattleAsked {
            at: 1310,
            battle: BATTLE,
            switch: true,
            hidden: false,
        }]
    );
    assert!(as_headless(&shown, &start, &actions));
    let host = start.host.as_ref().unwrap();
    assert_eq!(host.answer(key), Some(&rest));
    let l = run_start(&start, &actions, 3_600);
    assert_eq!(l.owners.to_vec(), [(OBJECT, Some(0))]);
    assert_eq!(l.switching, None);
}

#[test]
fn a_battle_given_brings_its_finds_and_answers_up_to_it() {
    // E24 M5 T6a: the fight given to the finds and answers whose fight it is (their visit's
    // level-ups too), none other; given with no result, only listed.
    let level = LevelBox {
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 0,
        chosen: None,
        hosted: true,
    };
    let other = Found {
        fight: Some(Fight {
            battle: 9,
            ..fight(-1, AfterBattle::Stays)
        }),
        ..battled("battle-won")
    };
    let mine = battled("battle-mine");
    let key = |find| AnswerKey {
        find,
        nth: 0,
        pick: Pick::Yes,
    };
    let unfought = Answer::default();
    let mut start = live(
        "battle-won",
        record_walk(AT, Some(BATTLE)),
        vec![battled("battle-won"), other.clone(), mine],
    );
    start.host = Some(Hosted {
        answers: vec![(key(2), mine_answer()), (key(1), unfought.clone())],
        ..Hosted::default()
    });
    let fought = Fought {
        fight: fight(0, AfterBattle::Taken),
        answer: None,
        levels: vec![level.clone()],
    };
    start.add_battle(BATTLE, Some(&fought), None);
    assert_eq!(start.finds[0].levels, core::slice::from_ref(&level));
    assert_eq!(start.finds[1], other);
    assert_eq!(start.finds[2].levels, [level]);
    let host = start.host.as_ref().unwrap();
    assert_eq!(
        host.answer(key(2)),
        Some(&Answer {
            fight: Some(fight(0, AfterBattle::Taken)),
            ..Answer::default()
        })
    );
    assert_eq!(host.answer(key(1)), Some(&unfought));
    // A loop with no host (a record's) brings its finds up all the same.
    let mut record = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
    record.finds = vec![battled("battle-won")];
    let mut l = Loop::start(rules(Bugs::Original), &record).unwrap();
    l.add_battle(BATTLE, Some(&fought), None);
    assert_eq!(l.finds[0].fight, Some(fought.fight.clone()));
    assert_eq!(l.host, None);
    let mut bare = live("battle-won", record_walk(AT, None), Vec::new());
    bare.host = None;
    bare.add_battle(9, None, None);
    assert!(
        bare.host
            .is_some_and(|h| h.fought(9) && h.answers.is_empty())
    );
}

/// The mine's OK's answer as the host gave it before its battle (its fight with no result).
fn mine_answer() -> Answer {
    Answer {
        fight: Some(fight(-1, AfterBattle::Stays)),
        ..Answer::default()
    }
}

/// The grass map's tiles of the battle sequences with a loop on the mine's tile (6, 4), dirt from
/// column `dirt` on.
fn grass_to(dirt: i32) -> TileSounds {
    crate::sound::tests::tiles(
        36,
        |x, _| if x >= dirt { 0 } else { 2 },
        |x, y| (x == 6 && y == 4).then_some(3),
    )
}

/// The cues of `start` played by the record player's input for `commands` to the record's end,
/// with sound over `tiles`; and the input.
fn directed_cues(
    mut start: Start,
    commands: &[Command],
    tiles: TileSounds,
) -> (Vec<String>, BTreeMap<u32, Vec<Action>>) {
    start.sound = Some(crate::sound::tests::sound(tiles));
    let (d, mut l) = directed(&start, commands);
    let lines = l
        .take_cues()
        .iter()
        .filter(|(_, c)| !matches!(c, Cue::Step(_) | Cue::StepStop))
        .map(|(t, c)| crate::sound::line(*t, c))
        .collect();
    (lines, d.actions)
}

/// The music's lines of `lines`.
fn music(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter(|l| l.contains(" music"))
        .map(String::as_str)
        .collect()
}

#[test]
fn a_click_s_walk_s_battle_asks_the_terrain_s_music_again_after_the_visit() {
    // E24 M5 T6a (design §5.33, MCL-Q47): the record player's walk (a click's) onto the Peasants:
    // the map back at 1302 (the lift's scan, the dissolve's start), the Peasants dissolved, and
    // at the walk's end after it (1822, 8 steps of 65 ms on) the terrain's track asked again,
    // nothing before; the key's step of the scripted sequence asks none (its visit after the
    // step's request: the tune plays out).
    let start = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
    let (lines, actions) = directed_cues(start, &[Command::Walk { hero: 1, to: AT }], grass_to(36));
    assert!(actions[&1052].contains(&Action::BattleClosed));
    assert!(lines.iter().any(|l| l == "1302 effect killfade.wav"));
    assert_eq!(music(&lines), ["0 music Grass", "1822 music-again Grass"]);
    let keyed = sounded_cues("battle-won", 3_000);
    assert!(!keyed.iter().any(|(_, c)| matches!(c, Cue::Again(_))));
}

#[test]
fn a_mine_s_guards_ask_the_music_again_once_their_boxes_closed() {
    // E24 M5 T6a: the record's walk onto the mine's entrance, its question accepted, the battle,
    // the guards' and the mine's boxes: the terrain's track again where the last closes (2687),
    // after the lift's loop at the fade in's end (1764); the key's step's visit asks none.
    let start = as_record("battle-mine", vec![record_walk(AT, None)]);
    let accept = Command::Answer(h3_protocol::wire::game::Answer::Offer {
        consent: h3_protocol::wire::game::Consent::Accept,
    });
    let commands = [
        Command::Walk { hero: 1, to: AT },
        accept,
        Command::Battle(BATTLE),
    ];
    let (lines, actions) = directed_cues(start, &commands, grass_to(36));
    assert!(actions[&2687].contains(&Action::BoxKeyUp(Key::Ok)));
    assert!(lines.iter().any(|l| l == "1764 loop 0 LoopBehe.wav 28"));
    assert_eq!(music(&lines), ["0 music Grass", "2687 music-again Grass"]);
    let keyed = sounded_cues("battle-mine", 3_000);
    assert!(!keyed.iter().any(|(_, c)| matches!(c, Cue::Again(_))));
}

#[test]
fn a_lost_hero_s_next_choice_asks_its_terrain_then_the_walk_again() {
    // E24 M5 T6a (design §5.33): the first hero retreats; its dissolve's end (1822) chooses the
    // next, on (30, 5): on the same grass the walk's request restarts the track; on dirt the
    // choice asks for Dirt first, the walk's request then a repeat.
    let east = Pos { x: 31, y: 5, z: 0 };
    let walks = || vec![record_walk(AT, Some(BATTLE)), record_walk(east, None)];
    let commands = [
        Command::Walk { hero: 1, to: AT },
        Command::Walk { hero: 2, to: east },
    ];
    let (lines, _) = directed_cues(
        as_record("battle-retreat", walks()),
        &commands,
        grass_to(36),
    );
    assert_eq!(music(&lines), ["0 music Grass", "1822 music-again Grass"]);
    let (lines, _) = directed_cues(
        as_record("battle-retreat", walks()),
        &commands,
        grass_to(20),
    );
    assert_eq!(
        music(&lines),
        ["0 music Grass", "1822 music Dirt", "1822 music-again Dirt"]
    );
    // A draw: the hero, then the Peasants dissolved; the request after the second.
    let mut drawn = as_record("battle-retreat", walks());
    drawn.finds[0].fight = Some(fight(-1, AfterBattle::Both));
    let (lines, _) = directed_cues(drawn, &commands, grass_to(36));
    assert_eq!(music(&lines), ["0 music Grass", "2342 music-again Grass"]);
}

#[test]
fn a_key_s_step_asks_the_music_again_after_a_zone_s_battle_not_a_visit_s() {
    // E24 M5 T6a (design §5.33): live, the key's step into the Peasants' zone (their fight told
    // where the walk stopped, inside the step in the original) asks for the terrain's track at
    // the visit's end after their dissolve; the key's step onto them (a visit from beside) none.
    let east = Pos { x: 6, y: 5, z: 0 };
    let zone = Found {
        at: east,
        blocks: None,
        fight: Some(Fight {
            object: Some(OBJECT),
            ..fight(-1, AfterBattle::Stays)
        }),
        ..battled("battle-won")
    };
    let won = Fought {
        fight: Fight {
            object: Some(OBJECT),
            ..fight(0, AfterBattle::Taken)
        },
        answer: None,
        levels: Vec::new(),
    };
    let mut start = live("battle-won", record_walk(east, Some(BATTLE)), vec![zone]);
    start.sound = Some(crate::sound::tests::sound(grass_to(36)));
    let (_, asked, start, actions) =
        replayed(start, stepped(Direction::East, &[]), Some(&won), 3_000);
    let mut l = run_start(&start, &actions, 3_000);
    let again: Vec<u32> = l
        .take_cues()
        .iter()
        .filter(|(_, c)| matches!(c, Cue::Again(_)))
        .map(|(t, _)| *t)
        .collect();
    // Closed where it shows whole: the map whole 250 ms on, the dissolve's 520 after it.
    assert_eq!(again, [asked[0].at + 250 + 520]);
    let found = Found {
        fight: Some(fight(-1, AfterBattle::Stays)),
        ..battled("battle-won")
    };
    let mut start = live("battle-won", record_walk(AT, Some(BATTLE)), vec![found]);
    start.sound = Some(crate::sound::tests::sound(grass_to(36)));
    let won = given(0, AfterBattle::Taken, None);
    let (_, _, start, actions) = replayed(start, stepped(Direction::North, &[]), Some(&won), 3_000);
    let mut l = run_start(&start, &actions, 3_000);
    assert!(l.drawn().gone.contains(&OBJECT));
    assert!(
        !l.take_cues()
            .iter()
            .any(|(_, c)| matches!(c, Cue::Again(_)))
    );
}

#[test]
fn how_a_move_began_says_whether_its_battle_asks_the_music_again() {
    // E24 M5 T6a (design §5.33, MCL-Q47): a click's walk always; a key's step for a find on no
    // tile of its own that is a monster's (its fight, its question: a zone's offer declined),
    // not a visit's (a monster from beside, a mine's guards); Space's visit never.
    let mut l = run_to("battle-mine", 0);
    let offer = Found {
        ask: Some(Question {
            window: false,
            shipyard: None,
            attacker: Some(278),
            ..battled("battle-mine").ask.unwrap()
        }),
        ..battled("battle-mine")
    };
    Arc::make_mut(&mut l.finds).extend([battled("battle-won"), offer]);
    let asks = |l: &Loop| [0, 1, 2].map(|i| l.asks_again(i));
    let (none, battle) = (Due::None, Due::Battle);
    assert_eq!(asks(&l), [battle; 3]);
    l.by = By::Key;
    assert_eq!(asks(&l), [none, none, battle]);
    l.by = By::Space;
    assert_eq!(asks(&l), [none; 3]);
}

#[test]
fn a_battle_handed_over_by_a_switch_is_told_so() {
    // E24 M5 T6a: the window's plain cut and switch told apart (the cut's return its own).
    let l = run_to("battle-won", 400);
    assert!(l.switched(BATTLE) && !l.switched(BATTLE + 1));
    let (start, actions, ..) = battling("battle-won");
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    assert!(!replay.switched(BATTLE));
    replay.at(400).unwrap();
    assert!(replay.switched(BATTLE));
}

#[test]
fn a_guards_battle_s_rest_waits_for_the_winner_s_level_ups() {
    // E24 M5 T6e2 (design §5.37): after the battle the winner's level-ups first (`adventure_battle`
    // 0x4AE324), then the answer's boxes and flag; the rest laid out again meanwhile (live, the
    // engine's reward after the levels: `add_rest`) is the one shown, in the switch under way or
    // waiting for the levels, another battle's left alone; the host's answer takes it, its fight
    // kept. A pile's kind 6 asked at the answer's end. With no rest, the visit's end.
    let level = LevelBox {
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 0,
        chosen: None,
        hosted: false,
    };
    let stale = Answer {
        boxes: vec![(laid("Beaten.", Style::Ok), Gain::default())],
        ..Answer::default()
    };
    let renewed = Answer {
        flag: Some((OBJECT, 0)),
        found: Some(FoundStatus {
            resource: 6,
            amount: 500,
            text: "Gold.".into(),
        }),
        ..stale.clone()
    };
    let mut l = run_to("battle-mine", 1);
    l.switching = Some(Switching {
        phase: Phase::Map,
        start: 1,
        before: Arc::new(l.drawn().clone()),
        find: 0,
        fight: fight(0, AfterBattle::Boxes),
        rest: Some(Box::new(stale.clone())),
        hidden: Hidden::default(),
        answered: 0,
    });
    l.add_rest(9, &renewed);
    assert_eq!(
        l.switching.as_ref().and_then(|s| s.rest.as_deref()),
        Some(&stale)
    );
    l.add_rest(BATTLE, &stale);
    let switching = l.switching.take().unwrap();
    l.due_levels.push_back(level);
    l.after_battle(2, switching).unwrap();
    // The level's dialog open, the rest waiting.
    assert!(matches!(
        l.boxed.as_ref().map(|b| &b.told),
        Some(Told::Level(_))
    ));
    assert_eq!(l.rest, Some((BATTLE, Box::new(stale.clone()))));
    l.add_rest(9, &Answer::default());
    l.add_rest(BATTLE, &renewed);
    assert_eq!(l.rest, Some((BATTLE, Box::new(renewed.clone()))));
    let Some(Told::Level(leveling)) = l.boxed.take().map(|b| b.told) else {
        panic!("the level's dialog");
    };
    l.leveled(3, *leveling, None).unwrap();
    // Its box next, then (closed) the flag and kind 6.
    assert!(matches!(
        l.boxed.as_ref().map(|b| &b.told),
        Some(Told::Answer(0, 0, _))
    ));
    let Some(Told::Answer(i, k, answer)) = l.boxed.take().map(|b| b.told) else {
        panic!("the rest's box");
    };
    l.answered(4, i, k + 1, *answer).unwrap();
    assert_eq!(l.owners.to_vec(), [(OBJECT, Some(0))]);
    assert_eq!(l.asked, KIND_FOUND);
    assert_eq!(l.rest, None);
    // No rest: the visit ends.
    l.rest_after(5, 0).unwrap();
    // The host's answer whose fight is the battle takes the rest, its fight kept.
    let key = AnswerKey {
        find: 0,
        nth: 0,
        pick: Pick::Yes,
    };
    let other = AnswerKey { find: 1, ..key };
    let mut start = live("battle-mine", record_walk(AT, None), Vec::new());
    start.host = Some(Hosted {
        answers: vec![(key, mine_answer()), (other, Answer::default())],
        ..Hosted::default()
    });
    start.add_rest(BATTLE, &renewed);
    assert_eq!(
        start.host.as_ref().and_then(|h| h.answer(other)),
        Some(&Answer::default())
    );
    assert_eq!(
        start.host.as_ref().and_then(|h| h.answer(key)),
        Some(&Answer {
            fight: mine_answer().fight,
            ..renewed.clone()
        })
    );
    let mut replay = Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    replay.add_rest(BATTLE, &stale);
    // The finds of what goes on after a guard's visit (E24 L4).
    replay.add_finds(&start.finds);
}

#[test]
fn a_defending_human_s_level_ups_come_before_the_loser_leaves() {
    // E24 M5 T9b (design §5.42, `MCL-STUB-19` lifted; `adventure_battle` 0x4AE42C before the
    // outcomes): `seat-human-hero` lost by Red, Blue's defending hero levelling up. At the fade
    // in's end (1 310) its level-up over the map, Red's hero still on it and in its list; at its
    // OK Red's hero (the map's first) leaves as a lost one, its dissolve under way.
    let lost = |levels: Vec<LevelBox>| Fight {
        defender: Some(Defender::Hero),
        defender_levels: levels,
        defender_wait: None,
        ..fight(1, AfterBattle::Lost)
    };
    let (mut start, mut actions, ..) = humans("seat-human-hero");
    actions.retain(|&t, _| t < 1310);
    let level = LevelBox {
        hosted: false,
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: Vec::new(),
        primary: 1,
        chosen: None,
    };
    start.finds[0].fight = Some(lost(vec![level]));
    let l = run_start(&start, &actions, 1310);
    assert!(l.boxed() && l.drawn().left.is_empty());
    assert_eq!(l.kingdom.heroes.len(), start.kingdom.heroes.len());
    actions.insert(1400, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(1460, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = run_start(&start, &actions, 1460);
    assert!(!l.boxed() && l.dissolving.is_some());
    assert_eq!(l.drawn().left, [0]);
    assert_eq!(l.kingdom.heroes.len(), start.kingdom.heroes.len() - 1);
    // None: the hero leaves at once, as before.
    start.finds[0].fight = Some(lost(Vec::new()));
    let l = run_start(&start, &actions, 1310);
    assert!(!l.boxed() && l.drawn().left == [0]);
    // Live, the host's (its host set once the battle is back, as a live view's): its OK asks the
    // level-up of the hero on the find's tile (Blue's, the map's second), the click changing
    // nothing; given no level after it, the hero leaves at the OK's release.
    start.finds[0].fight = Some(lost(vec![hosted_level()]));
    let hosted = |levels: Vec<((usize, u8), Vec<LevelBox>)>| {
        let mut l = run_start(&start, &actions, 1309);
        l.host = Some(Arc::new(Hosted {
            levels,
            ..Hosted::default()
        }));
        for t in 1310..=1460 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        l
    };
    let l = hosted(Vec::new());
    let asked = LevelAsked {
        at: 1460,
        hero: 1,
        level: 2,
        offer: 0,
    };
    assert_eq!(l.level_asked(), Some(asked));
    assert!(l.drawn().left.is_empty());
    let l = hosted(vec![((1, 2), Vec::new())]);
    assert_eq!(l.level_asked(), None);
    assert!(!l.boxed() && l.drawn().left == [0]);
}

#[test]
fn a_network_game_s_wait_for_the_defender_s_level_up_holds_the_loser_s_leave() {
    // E24 M8 T6b3 (design-m8 §8.38; `adventure_battle` 0x4AE3DA before the outcomes): `seat-human-
    // hero` lost by Red, the defender's level-up at its own machine. At the fade in's end (1 310)
    // the wait's box over the map, Red's hero still on it, its creature's first step as it opens
    // and one every 200 ms, round its frames; the host's end of the wait at 1 900 closes it, Red's
    // hero leaving then. An end told before it opens closes it at once; with no host nothing ends
    // it.
    let wait = WaitBox {
        dialog: laid("Waiting.", Style::Ok),
        creature: 7,
        frames: 3,
    };
    let (mut start, mut actions, ..) = humans("seat-human-hero");
    actions.retain(|&t, _| t < 1310);
    start.finds[0].fight = Some(Fight {
        defender: Some(Defender::Hero),
        defender_wait: Some(wait),
        ..fight(1, AfterBattle::Lost)
    });
    let frame = |l: &Loop| {
        let message = l.drawn().message.as_ref();
        message.and_then(|m| m.shown.frames.get(&7).copied())
    };
    let mut l = run_start(&start, &actions, 1310);
    assert_eq!((l.wait_open(), frame(&l)), (Some(BATTLE), Some(1)));
    assert!(l.drawn().left.is_empty());
    let mut steps = Vec::new();
    for t in 1311..=1710 {
        l.run(t, &[]).unwrap();
        steps.push(frame(&l));
    }
    assert_eq!(
        (steps[198], steps[199], steps[398], steps[399]),
        (Some(1), Some(2), Some(2), Some(0))
    );
    // No host: its end kept nowhere, the box stays.
    let mut alone = l.clone();
    alone.wait_end(BATTLE, 1_800);
    alone.level_out(1_800, (1, 2), 0);
    for t in 1711..=1900 {
        alone.run(t, &[]).unwrap();
    }
    assert_eq!(alone.wait_open(), Some(BATTLE));
    // The host's end at 1 900: closed then, the loser's leave.
    l.host = Some(Arc::new(Hosted::default()));
    l.wait_end(BATTLE + 1, 1_850);
    l.wait_end(BATTLE, 1_900);
    for t in 1711..=1899 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.wait_open(), Some(BATTLE));
    l.run(1900, &[]).unwrap();
    assert_eq!((l.wait_open(), l.boxed()), (None, false));
    assert_eq!(l.drawn().left, [0]);
    // Told before it opens (a host from 1 309): closed at the next millisecond.
    let mut l = run_start(&start, &actions, 1309);
    let host = Hosted {
        waited: vec![(BATTLE, 1_000)],
        ..Hosted::default()
    };
    l.host = Some(Arc::new(host));
    l.run(1310, &[]).unwrap();
    l.run(1311, &[]).unwrap();
    assert_eq!((l.wait_open(), l.drawn().left.as_slice()), (None, &[0][..]));
}

#[test]
fn a_hosted_level_up_run_out_closes_with_the_server_s_offer() {
    // E24 M8 T6b3 (design-m8 §8.38; `level_up_dialog_proc` 0x4F9780's 9999, the computer's
    // choice): `seat-human-hero`'s defending hero's hosted level-up open at 1 310, the host's to
    // answer; the server's default took it at 1 400 (its offer, no level after it): the dialog
    // closes then with no click, the loser's leave after it. One of another level, or told later,
    // leaves it open; a record's (not hosted), one asked or one whose next is given is not the
    // host's to answer.
    let (mut start, mut actions, ..) = humans("seat-human-hero");
    actions.retain(|&t, _| t < 1310);
    let lost = |level: LevelBox| Fight {
        defender: Some(Defender::Hero),
        defender_levels: vec![level],
        ..fight(1, AfterBattle::Lost)
    };
    start.finds[0].fight = Some(lost(hosted_level()));
    let hosted = |host: Hosted, until: u32| {
        let mut l = run_start(&start, &actions, 1309);
        l.host = Some(Arc::new(host));
        for t in 1310..=until {
            l.run(t, &[]).unwrap();
        }
        l
    };
    let l = hosted(Hosted::default(), 1310);
    assert_eq!(l.level_open(), Some((1, 2)));
    let out = |outs: Vec<((usize, u8), u32, usize)>| {
        let mut l = hosted(Hosted::default(), 1399);
        for (key, at, offer) in outs {
            l.level_out(at, key, offer);
        }
        let asked = LevelAsked {
            at: 1400,
            hero: 1,
            level: 2,
            offer: 0,
        };
        l.add_level(&asked, &[], None);
        assert_eq!(l.level_open(), None);
        l.run(1400, &[]).unwrap();
        l
    };
    let l = out(vec![((1, 2), 1400, 0)]);
    assert!(!l.boxed() && l.drawn().left == [0]);
    let l = out(vec![((1, 3), 1400, 0), ((1, 2), 1500, 0)]);
    assert!(l.boxed() && l.drawn().left.is_empty());
    // Its next given: not the host's to answer any more.
    let given = Hosted {
        levels: vec![((1, 2), Vec::new())],
        ..Hosted::default()
    };
    assert_eq!(hosted(given, 1310).level_open(), None);
    // Asked: neither.
    let mut asking = actions.clone();
    asking.insert(1400, vec![Action::BoxKey(Key::Ok)]);
    asking.insert(1460, vec![Action::BoxKeyUp(Key::Ok)]);
    let mut l = run_start(&start, &asking, 1309);
    l.host = Some(Arc::new(Hosted::default()));
    for t in 1310..=1460 {
        l.run(t, asking.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(l.level_asked().is_some() && l.level_open().is_none());
    // A record's: not hosted.
    let mut record = start.clone();
    record.finds[0].fight = Some(lost(LevelBox {
        hosted: false,
        ..hosted_level()
    }));
    let mut l = run_start(&record, &actions, 1309);
    l.host = Some(Arc::new(Hosted::default()));
    l.run(1310, &[]).unwrap();
    assert!(l.boxed() && l.level_open().is_none());
}

use crate::reach::HiddenAsked;
use h3_ui::message::Key;

/// A hidden battle's boxes (E24 M8 T6c): a retreat's question and an offer, answered `answers`,
/// at `asked`, then the result window at `ended` with the win's tune.
pub(super) fn hidden(asked: u32, answers: [Option<bool>; 2], ended: Option<u32>) -> Hidden {
    let ask = |text: &str, answer| HiddenAsk {
        at: asked,
        dialog: laid(text, Style::OkCancel),
        answer,
    };
    Hidden {
        asks: vec![
            ask("Retreat?", answers[0]),
            ask("Save the army?", answers[1]),
        ],
        result: ended.map(|at| HiddenResult {
            at,
            dialog: laid("Victory.", Style::Ok),
            track: "win battle".into(),
            clip: None,
        }),
        after: Vec::new(),
        over: None,
    }
}

#[test]
fn a_record_s_hidden_battle_shows_its_boxes_over_the_map_then_its_result() {
    // E24 M8 T6c (design-m8 §8.39): the record's walk onto the Peasants begins a hidden battle (the
    // viewer's Quick Combat): no switch and no battle handed over; at the walk's end its boxes over
    // the map as the walk left it, one after another, each answered by the record player with the
    // record's key (the retreat's OK, the offer's Cancel), the result window last with its tune;
    // its OK the map's return as after a shown battle's fade in, the Peasants taken off.
    let mut start = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let boxes = hidden(0, [Some(true), Some(false)], Some(0));
    start.finds[0].fight = Some(Fight {
        hidden: Some(boxes.clone()),
        ..fight(0, AfterBattle::Taken)
    });
    let walk = Command::Walk { hero: 1, to: AT };
    let (d, l) = directed(&start, &[walk]);
    assert!(l.battles().is_empty() && d.battles.is_empty());
    let keys: Vec<Key> = (d.actions.values().flatten())
        .filter_map(|a| match a {
            Action::BoxKey(key) => Some(*key),
            Action::BattleClosed => panic!("a hidden battle closed: {:?}", d.actions),
            _ => None,
        })
        .collect();
    assert_eq!(keys, [Key::Ok, Key::Cancel, Key::Ok]);
    assert!(l.switching.is_none() && l.boxed.is_none() && l.idle());
    assert!(l.drawn().gone.contains(&OBJECT));
    // Step by step: each box over the map, never a switch; the tune at the result's opening.
    let pressed: Vec<u32> = (d.actions.iter())
        .filter(|(_, a)| a.iter().any(|a| matches!(a, Action::BoxKey(_))))
        .map(|(&t, _)| t)
        .collect();
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut cues = Vec::new();
    let mut seen = Vec::new();
    for t in 1..=d.end {
        l.run(t, d.actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        cues.extend(l.take_cues());
        assert_eq!(l.drawn().switch, None, "{t}");
        if pressed.contains(&(t + 1)) {
            seen.push((l.drawn().message.clone(), l.hidden_key()));
        }
    }
    let dialogs = [&boxes.asks[0].dialog, &boxes.asks[1].dialog];
    let result = &boxes.result.as_ref().unwrap().dialog;
    assert_eq!(
        seen,
        [
            (Some(dialogs[0].clone()), Some(Key::Ok)),
            (Some(dialogs[1].clone()), Some(Key::Cancel)),
            (Some(result.clone()), None),
        ]
    );
    assert!(
        cues.iter()
            .any(|(_, c)| *c == Cue::Music("win battle".into())),
        "{cues:?}"
    );
    // No host: nothing asked of one, nothing kept.
    assert_eq!((l.battle_asked(), l.hidden_asked()), (None, None));
    let asked = HiddenAsked {
        at: 1,
        battle: BATTLE,
        k: 0,
        ok: true,
    };
    l.hidden_ask(BATTLE, &boxes.asks[0]);
    l.add_hidden_answer(&asked);
    assert!(l.host.is_none() && l.hidden_key().is_none());
}

#[test]
fn a_picture_over_a_hidden_battle_s_box_tells_what_it_is() {
    // R-join-4: the box of what the hero won after the result window (E24 L4), its picture held by
    // the right button: the loop's own turn does not run under it.
    let won = |after| {
        let mut start = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
        let boxes = Hidden {
            asks: Vec::new(),
            after: vec![after],
            ..hidden(0, [None, None], Some(0))
        };
        start.finds[0].fight = Some(Fight {
            hidden: Some(boxes),
            ..fight(0, AfterBattle::Taken)
        });
        start
    };
    // The record player's times: the result window's OK, then the box's.
    let walk = Command::Walk { hero: 1, to: AT };
    let (d, _) = directed(&won(laid("Taken.", Style::Ok)), &[walk]);
    let pressed: Vec<u32> = (d.actions.iter())
        .filter(|(_, a)| a.iter().any(|a| matches!(a, Action::BoxKey(_))))
        .map(|(&t, _)| t)
        .collect();
    let [_, open] = pressed[..] else {
        panic!("{pressed:?}");
    };
    let start = won(super::choices::chosen(Style::Choose, None));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..open {
        l.run(t, d.actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    super::popups::held_late(&mut l, open, [462, 380]);
    assert!(l.switching.is_some());
}

#[test]
fn a_live_hidden_battle_shows_the_host_s_question_and_result_over_the_map() {
    // E24 M8 T6c (design-m8 §8.39): live, the key's step onto the Peasants a hidden battle's: at
    // its visit (100) no switch, the battle asked of the host at once (hidden), the map standing
    // still. The host's question told at 200 opens over the map then; its OK at 300 is the answer
    // the host plays (asked once: the loop run again asks it no more). The result given with its
    // window at 500 opens then; its OK the Peasants taken off. Every change as the headless
    // loop's of the start with the host's facts (the window's check).
    let found = Found {
        fight: Some(Fight {
            hidden: Some(Hidden::default()),
            ..fight(-1, AfterBattle::Stays)
        }),
        ..battled("battle-won")
    };
    let mut start = live("battle-won", record_walk(AT, Some(BATTLE)), vec![found]);
    let actions = stepped(Direction::North, &[]);
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let mut shown = vec![replay.at(150).unwrap()];
    let asked = replay.battle_asked().unwrap();
    assert_eq!(
        asked,
        BattleAsked {
            at: 100,
            battle: BATTLE,
            switch: true,
            hidden: true,
        }
    );
    assert_eq!(
        (shown[0].drawn.switch, shown[0].drawn.message.clone()),
        (None, None)
    );
    let boxes = hidden(200, [None, None], Some(500));
    let ask = boxes.asks[0].clone();
    replay.hidden_ask(BATTLE, &ask);
    start.add_hidden_ask(BATTLE, &ask);
    shown.push(replay.at(199).unwrap());
    assert_eq!(shown[1].drawn.message, None);
    assert!(replay.fights() && !replay.hidden_open());
    shown.push(replay.at(250).unwrap());
    assert_eq!(shown[2].drawn.message, Some(ask.dialog.clone()));
    assert!(replay.fights() && replay.hidden_open());
    replay.give(300, Action::BoxKey(Key::Ok));
    replay.give(360, Action::BoxKeyUp(Key::Ok));
    shown.push(replay.at(400).unwrap());
    let answered = replay.hidden_asked().unwrap();
    assert_eq!(
        (answered.battle, answered.k, answered.ok),
        (BATTLE, 0, true)
    );
    assert_eq!(shown[3].drawn.message, None);
    replay.add_hidden_answer(&answered);
    start.add_hidden_answer(&answered);
    assert_eq!(replay.hidden_asked(), None);
    // The result given: the battle over, its window over the map at 500.
    let won = Fought {
        fight: Fight {
            hidden: Some(Hidden {
                asks: Vec::new(),
                result: boxes.result.clone(),
                after: Vec::new(),
                over: None,
            }),
            ..fight(0, AfterBattle::Taken)
        },
        ..given(0, AfterBattle::Taken, None)
    };
    start.add_battle(BATTLE, Some(&won), None);
    replay.add_battle(asked, Some(&won), None);
    assert_eq!(replay.battle_asked(), None);
    assert_eq!(replay.hidden_asked(), None);
    shown.push(replay.at(499).unwrap());
    assert_eq!(shown[4].drawn.message, None);
    shown.push(replay.at(550).unwrap());
    let result = boxes.result.as_ref().unwrap().dialog.clone();
    assert_eq!(shown[5].drawn.message, Some(result));
    assert!(replay.fights() && !replay.hidden_open());
    replay.give(600, Action::BoxKey(Key::Ok));
    replay.give(660, Action::BoxKeyUp(Key::Ok));
    shown.push(replay.at(1_600).unwrap());
    assert!(!replay.fights());
    let actions = replay.actions().clone();
    assert!(as_headless(&shown, &start, &actions));
    let l = run_start(&start, &actions, 1_600);
    assert!(l.drawn().gone.contains(&OBJECT));
    assert!(l.switching.is_none() && l.battles().is_empty());
}
