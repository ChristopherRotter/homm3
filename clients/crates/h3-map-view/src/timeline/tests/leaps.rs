//! What a visit changes of the viewer's own heroes on the map (E24 L1, design-last §9.16, §9.17): a
//! prisoner freed (`visit_prison` 0x4A3EB0) and a teleporter's jump (`hero_relocate` 0x41D930).

use super::*;

use crate::reach::TownAfter;
use crate::replay::Replay;
use crate::sound::Cue;

use super::director::at;
use super::hosted::{hero_status, town_start};
use super::visits::told;

/// The tile of the fixture's object 4, the walk's last.
const DOOR: Pos = Pos { x: 6, y: 4, z: 0 };

/// Hero A's walk of two steps from (4, 3) onto [`DOOR`], played in its millisecond, its last node
/// visited from beside where it `stops` short; the object there of `class`, `found` told at it and
/// the visit's own tiles `shown`.
fn visiting(class: u32, found: Found, stops: Option<usize>, shown: &[Pos]) -> Start {
    let mut start = town_start();
    start.live = false;
    start.hero_speed = 4;
    start.paths = vec![vec![
        Arrow {
            at: at(5, 3),
            arrow: 16,
        },
        Arrow { at: DOOR, arrow: 1 },
    ]];
    start.moves = Some(vec![Move {
        tiles: vec![at(5, 3), DOOR],
        points: vec![Some(80), Some(60)],
        revealed: vec![Vec::new(), Vec::new(), shown.to_vec()],
        stops,
        ..Move::default()
    }]);
    start.finds = vec![Found {
        at: DOOR,
        walk: Some(0),
        ..found
    }];
    if let Some(hover) = &mut start.hover {
        Arc::make_mut(hover).became(4, class, 0);
    }
    let tiles = crate::sound::tests::tiles(8, |_, _| 1, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(tiles));
    start
}

/// The loop of `start` with the walk at 1 and `given`, run to `until`.
fn run(start: &Start, given: &[(u32, Action)], until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    for t in 1..=until {
        let mut actions: Vec<Action> = Vec::new();
        actions.extend((t == 1).then_some(Action::Walk(DOOR)));
        actions.extend(given.iter().filter(|(g, _)| *g == t).map(|&(_, a)| a));
        l.run(t, &actions).unwrap();
    }
    l
}

/// The effects `l` played but the steps'.
fn effects(l: &mut Loop) -> Vec<String> {
    (l.take_cues().iter())
        .filter(|(_, c)| matches!(c, Cue::Effect { .. }))
        .map(|(t, c)| crate::sound::line(*t, c))
        .filter(|line| line.contains("telptout") || line.contains("pickup"))
        .collect()
}

#[test]
fn a_prisoner_freed_stands_on_the_map_in_the_prison_s_dissolve() {
    // Its box's OK at 100: the Prison off, record 42 on its entrance drawn in the dissolve (the
    // view drawn twice: without it, then with it), the kingdom's list drawn at its end alone.
    let came = SeenHero {
        hero: LiveHero {
            at: DOOR,
            class: 7,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id: 42,
        own_name: false,
    };
    let row = |points| KingdomHero {
        points,
        ..KingdomHero::default()
    };
    let after = TownAfter {
        came: vec![came],
        heroes: vec![
            (16, row(80), hero_status(16, false, 10)),
            (20, row(0), hero_status(20, true, 20)),
            (42, row(1500), hero_status(42, false, 40)),
        ],
        ..TownAfter::default()
    };
    let found = Found {
        taken: Some(4),
        blocks: Some(4),
        ..told(0, "Freed.", Gain::default())
    };
    let mut start = visiting(62, found, Some(1), &[]);
    start.took = Arc::new(Took {
        freed: vec![(0, Arc::new(after))],
        ..Took::default()
    });
    let ok = [
        (100, Action::BoxKey(Key::Ok)),
        (100, Action::BoxKeyUp(Key::Ok)),
    ];
    let l = run(&start, &ok, 99);
    assert!(l.boxed() && l.heroes.len() == 3);
    let mut l = run(&start, &ok, 110);
    let shown = l.drawn();
    assert_eq!((shown.heroes.len(), shown.kingdom.heroes.len()), (4, 2));
    assert_eq!((shown.heroes[3].at, &*shown.seen), (DOOR, &vec![came.hero]));
    let before = &shown.dissolve.as_ref().unwrap().before;
    assert_eq!((before.heroes.len(), before.gone.contains(&4)), (3, false));
    assert_eq!(l.kingdom.heroes.len(), 3);
    assert_eq!(effects(&mut l).len(), 1);
    let l = run(&start, &ok, 700);
    assert!(l.dissolving.is_none() && l.idle());
    assert_eq!(l.drawn().kingdom.heroes.len(), 3);
    assert_eq!(l.kingdom.heroes[2].points, 1500);
    // The visitor stands beside it, still selected.
    assert_eq!((l.index, l.hero.map(|h| h.at)), (Some(0), Some(at(5, 3))));
    // A Prison of another walk's: taken alone.
    start.finds[0].walk = Some(0);
    start.took = Arc::new(Took {
        freed: vec![(3, Arc::new(TownAfter::default()))],
        ..Took::default()
    });
    assert_eq!(run(&start, &ok, 700).heroes.len(), 3);
}

#[test]
fn a_monolith_puts_the_hero_on_its_exit_with_its_sound() {
    // At the walk's end, no box: the hero lifted on the exit, the view on it, its tiles explored, the
    // view's rectangle dissolved in; the visit's end after it, the walk's points kept. The input
    // given meanwhile waits.
    let exit = at(1, 6);
    let bare = Found {
        first: Vec::new(),
        ..told(0, "", Gain::default())
    };
    let leaping = |class| {
        let mut start = visiting(class, bare.clone(), None, &[at(0, 6)]);
        start.took = Arc::new(Took {
            leaps: vec![(0, exit)],
            ..Took::default()
        });
        start
    };
    let start = leaping(45);
    let mut l = run(&start, &[], 1);
    assert_eq!(l.hero.map(|h| h.at), Some(exit));
    assert!(l.lifted && l.dissolving.is_some() && l.walked_tiles.contains(&at(0, 6)));
    let dissolve = l.drawn().dissolve.clone().unwrap();
    let [x, y, w, h] = l.rules.cast.relocate.map(i64::from);
    assert_eq!(dissolve.rect, [x, y, x + w, y + h]);
    assert_eq!(dissolve.before.hero.map(|h| h.at), Some(DOOR));
    assert_eq!(l.drawn().hero.map(|h| h.at), Some(exit));
    assert_eq!(effects(&mut l), ["1 effect telptout.wav"]);
    let end = 1 + l.rules.cast.dissolve_ms * DISSOLVE_STEPS;
    let l = run(&start, &[], end + 1);
    assert!(l.dissolving.is_none() && l.sounding.is_none() && l.idle());
    assert_eq!(l.kingdom.heroes[0].points, 60);
    // A gate, a Whirlpool: no sound; a find of another walk: no jump.
    assert_eq!(effects(&mut run(&leaping(103), &[], 1)), [""; 0]);
    let mut other = leaping(45);
    other.finds[0].walk = Some(5);
    other.finds[0].at = at(1, 1);
    assert_eq!(run(&other, &[], 1).hero.map(|h| h.at), Some(DOOR));
}

#[test]
fn a_jump_waits_for_its_sound_as_the_host_tells_it() {
    // `wait_for_sample` at 0x41DC66: the length told last by the jump's millisecond; none told, or
    // none heard, no wait.
    let bare = Found {
        first: Vec::new(),
        ..told(0, "", Gain::default())
    };
    let mut start = visiting(43, bare, None, &[]);
    start.took = Arc::new(Took {
        leaps: vec![(0, at(1, 6))],
        ..Took::default()
    });
    let steps = rules(Bugs::Fixed).cast.dissolve_ms * DISSOLVE_STEPS;
    start.host = Some(Hosted {
        leaps: vec![(0, None), (1, Some(2000)), (50, None)],
        ..Hosted::default()
    });
    let l = run(&start, &[], 1 + steps + 1);
    assert!(l.dissolving.is_none() && l.sounding.is_some());
    let l = run(&start, &[], 2002);
    assert!(l.sounding.is_none() && l.idle());
    // Told through the replay from its millisecond on.
    start.host = Some(Hosted::default());
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.leap_heard(0, Some(2000));
    replay.give(1, Action::Walk(DOOR));
    assert!(replay.at(1 + steps + 1).is_ok());
    assert!(replay.map().sounding.is_some());
}

#[test]
fn a_whirlpool_takes_its_creatures_after_its_box_then_leaps() {
    // ADVEVENT 168 at the walk's end, at its OK the army without the lost, then the jump.
    let mut gain = Gain {
        slotted: true,
        ..Gain::default()
    };
    gain.army[0] = Some(Stack {
        creature: 0,
        count: 5,
    });
    let mut start = visiting(111, told(0, "The whirlpool.", gain), None, &[]);
    start.took = Arc::new(Took {
        leaps: vec![(0, at(1, 6))],
        ..Took::default()
    });
    let ok = [
        (100, Action::BoxKey(Key::Ok)),
        (100, Action::BoxKeyUp(Key::Ok)),
    ];
    let l = run(&start, &ok, 99);
    assert!(l.boxed() && l.hero.map(|h| h.at) == Some(DOOR));
    let l = run(&start, &ok, 110);
    assert!(l.dissolving.is_some() && l.hero.map(|h| h.at) == Some(at(1, 6)));
    let Some(Status::Hero(status)) = &l.kingdom.status else {
        panic!("no hero's window");
    };
    assert_eq!(status.army[0].map(|s| s.count), Some(5));
}
