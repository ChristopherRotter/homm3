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

/// A jump to `to` as the engine tells it.
fn leap(to: Pos) -> Leap {
    Leap {
        to,
        revealed: Vec::new(),
        sighted: Sighted::default(),
        army: [None; 7],
    }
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
            leaps: vec![(0, leap(exit))],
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
    // With no walk under way (a battle's end's, Space's) its tiles and what they show come with it
    // (R-l1-4), before the dissolve's picture.
    let mut shown = visiting(45, bare.clone(), None, &[]);
    shown.took = Arc::new(Took {
        leaps: vec![(
            0,
            Leap {
                revealed: vec![at(0, 6)],
                sighted: Sighted {
                    gone: vec![2],
                    ..Sighted::default()
                },
                ..leap(exit)
            },
        )],
        ..Took::default()
    });
    let l = run(&shown, &[], 1);
    assert!(l.walked_tiles.contains(&at(0, 6)) && l.drawn().gone.contains(&2));
    assert!(l.dissolving.is_some());
    // A map without sound jumps too.
    let mut silent = start.clone();
    silent.sound = None;
    assert_eq!(run(&silent, &[], 1).hero.map(|h| h.at), Some(exit));
    // A gate, a Whirlpool: no sound; a find of another walk: no jump.
    assert_eq!(effects(&mut run(&leaping(103), &[], 1)), [""; 0]);
    let mut other = leaping(45);
    other.finds[0].walk = Some(5);
    other.finds[0].at = at(1, 1);
    assert_eq!(run(&other, &[], 1).hero.map(|h| h.at), Some(DOOR));
}

#[test]
fn a_message_in_the_last_step_onto_an_entrance_waits_for_the_visit_s_end() {
    // L7's review, R-l7-2 (`hero_move_step` returns the entrance's object, 0x481528, so the loop
    // leaves the input unread, 0x407EF9): the view scrolled by a key given in the walk's last step,
    // onto an entrance that tells nothing and onto a jump's; onto bare ground it is taken by the
    // walk's end.
    let scrolled = |mut start: Start, end: Pos| {
        start.hero_speed = 3;
        let view = |given: &[(u32, Action)]| {
            let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
            for t in 1..=3_000 {
                let walk = (t == 1).then_some(Action::Walk(end));
                let given = given.iter().filter(|(g, _)| *g == t).map(|&(_, a)| a);
                let actions: Vec<Action> = walk.into_iter().chain(given).collect();
                l.run(t, &actions).unwrap();
            }
            assert!(l.idle());
            (l.drawn().view, l.hero.unwrap().at)
        };
        let last = 100 * u32::try_from(start.moves.as_ref().unwrap()[0].tiles.len()).unwrap();
        let given = [(last - 30, Action::Scroll(Direction::West))];
        let (still, moved) = (view(&[]), view(&given));
        assert_eq!(still.1, moved.1);
        still.0 != moved.0
    };
    let mut quiet = visiting(43, told(0, "", Gain::default()), None, &[]);
    quiet.finds.clear();
    assert!(scrolled(quiet.clone(), DOOR));
    let bare = Found {
        first: Vec::new(),
        ..told(0, "", Gain::default())
    };
    let mut jump = visiting(43, bare, None, &[]);
    jump.took = Arc::new(Took {
        leaps: vec![(0, leap(at(1, 6)))],
        ..Took::default()
    });
    assert!(scrolled(jump, DOOR));
    let mut ground = quiet;
    ground.paths = vec![ground.paths[0][..1].to_vec()];
    let walk = &mut ground.moves.as_mut().unwrap()[0];
    walk.tiles.truncate(1);
    walk.points.truncate(1);
    walk.revealed.truncate(1);
    assert!(!scrolled(ground, at(5, 3)));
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
        leaps: vec![(0, leap(at(1, 6)))],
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
        leaps: vec![(0, leap(at(1, 6)))],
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

#[test]
fn a_recording_s_prisoner_and_jump_from_its_live_part() {
    // `Took::read`: `[[freed]]` over the live part's hero list, the selected hero's window the one
    // shown; `[[leap]]` with its tiles and its army, its find (of no walk) told by it; a table that
    // is neither, none.
    let (_, mut live, _) = hover::tests::fixture(false);
    live.kingdom = hover::tests::kingdom();
    live.kingdom.selected = Selected::Hero(1);
    live.kingdom.status = Some(Status::Hero(hero_status(20, true, 20)));
    let kingdom = "kingdom = { heroes = [[0, 1, 16, 100, 10], [0, 1, 20, 90, 11], [0, 1, 42, 1500, 12]], \
                   towns = [], selected = [1, 1], tops = [0, 0], quests = 0, \
                   resources = [0, 0, 0, 0, 0, 0, 0], date = [1, 1, 1] }";
    let freed = |hero: &str, id: i32| {
        alloc::format!("[[freed]]\nat = 9\nhero = {hero}\nid = {id}\nown_name = 1\n{kingdom}\n")
    };
    let read = |text: &str| Took::read(&text.parse().unwrap(), &live);
    assert_eq!(read(""), Some(Took::default()));
    let took = read(&freed("[6, 4, 0, 7, 2, 0, -1, -1]", 42)).unwrap();
    let [(_, after)] = &took.freed[..] else {
        panic!("{:?}", took.freed);
    };
    assert_eq!((after.came[0].hero.at, after.came[0].id), (DOOR, 42));
    assert!(after.came[0].own_name);
    let listed: Vec<(u8, i32)> = after.heroes.iter().map(|h| (h.0, h.1.points)).collect();
    assert_eq!(listed, [(16, 100), (20, 90), (42, 1500)]);
    assert_eq!(after.heroes[1].2, hero_status(20, true, 20));
    assert_eq!(
        (after.heroes[2].2.hero, after.heroes[2].2.army),
        (42, [None; 7])
    );
    let none = [
        freed("[6, 4]", 42),
        freed("[6, 4, 0, 7, 2, 0, -1, -1]", -1),
        "[[freed]]\nat = 9\n".into(),
        "[[leap]]\nto = [1, 6, 0]\nrevealed = []\n".into(),
        "[[leap]]\nto = [1, 6, 0]\nrevealed = []\narmy = 3\n".into(),
        "[[leap]]\nto = [1, 6, 0]\nrevealed = []\narmy = [[0, 1]]\n".into(),
        "[[leap]]\nto = [1, 6]\nrevealed = []\narmy = []\n".into(),
        "[[quest_log]]\nlit = 1\n".into(),
        "[[quest_log]]\nat = 9\n".into(),
        "[[quest_log]]\nat = -1\nlit = 1\n".into(),
    ];
    for text in none {
        assert_eq!(read(&text), None, "{text}");
    }
    // The Quest Log's button (E24 L9b).
    let rows = "[[quest_log]]\nat = 9\nlit = 1\n[[quest_log]]\nat = 12\nlit = 0\n";
    assert_eq!(read(rows).unwrap().lit, [(9, true), (12, false)]);
    let row = "[[leap]]\nto = [1, 6, 0]\nrevealed = [[0, 6, 0]]\n\
               army = [[0, 5], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0], [-1, 0]]\n";
    let took = read(row).unwrap();
    let gain = took.leaps[0].1.left();
    assert!(gain.slotted && gain.emptied == 0b111_1110);
    assert_eq!(gain.army[0].map(|s| s.count), Some(5));
    let mut start = visiting(103, Found::bare(DOOR), None, &[]);
    start.finds = vec![Found::bare(DOOR)];
    start.moves = None;
    start.took = Arc::new(took);
    let l = run(&start, &[], 1);
    assert_eq!(l.hero.map(|h| h.at), Some(at(1, 6)));
    assert!(l.walked_tiles.contains(&at(0, 6)));
}
