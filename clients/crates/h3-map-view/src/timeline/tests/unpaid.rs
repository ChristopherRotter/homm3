//! The step a walk tries though its hero's points left do not pay it (E24 M8, MCL-Q189 (a);
//! design-m8 §8.62, `super::super::unpaid`): the points gone in the last paid step's millisecond,
//! the path past it red, a first step not paid and a direction key's, what is not tried, and the
//! walk without the step the engine refused with it.

use super::goals::{
    CLICK, FAR, at, day_s_walk, given, looped, reach, routed, run, shown, stand, tell, way, west,
};
use super::*;

use crate::reach::{Reach, WalkAsked};
use crate::sound::Cue;
use crate::sound::tests::{sound, tiles};

/// Hero A's record's index in the fixture.
const A: u8 = 16;

/// The points hero A's row of the drawn hero list shows.
fn bar(l: &Loop) -> i32 {
    l.drawn.kingdom.heroes[0].points
}

/// Play's start with A's points `points` at (4, 3), today's reach its tiles `today`, the walk
/// `walk` its host gives.
fn start(points: i32, today: Reach, walk: Option<Move>) -> Start {
    let mut start = routed();
    start.kingdom.heroes[0].points = points;
    start.host.as_mut().unwrap().reaches[0].1 = Arc::new(today);
    start.moves = Some(walk.into_iter().collect());
    start
}

/// The engine's walk whose one step onto (3, 3) is not paid.
fn no_step() -> Move {
    Move {
        tiles: vec![at(3, 3)],
        points: vec![Some(0)],
        revealed: vec![Vec::new()],
        stops: Some(0),
        halt: Some(Halt::Unpaid),
        ..Move::default()
    }
}

#[test]
fn the_points_left_go_with_the_step_not_paid_in_the_last_step_s_millisecond() {
    let mut l = looped(&start(180, (*reach(4, &[3])).clone(), Some(day_s_walk(80))));
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    tell(&mut l, given(2, 1, FAR, way(3, 0, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    let mut t = 2;
    while l.moving.is_some() {
        assert_eq!((bar(&l), l.can_move_on()), (180, true));
        t += 1;
        l.run(t, &[]).unwrap();
    }
    // The hero on the last tile it paid, its slot at 0, the rest of the path red, Move Hero off.
    assert_eq!(l.hero.map(|h| h.at), Some(at(3, 3)));
    assert_eq!((bar(&l), l.can_move_on()), (0, false));
    assert_eq!((shown(&l), l.goals()), (west(3, 0), &[(A, FAR)][..]));
    assert!(!l.buttons.move_hero && l.cursor.shown && l.walking.is_none());
    // Its standing group, the walk's last frame and offset gone.
    assert_eq!((l.walk.frame, l.walk.offset), (0, [0, 0]));
}

#[test]
fn a_streamed_walk_asks_for_the_step_not_paid_and_a_key_before_it_keeps_the_points() {
    // L7: the walk's one paid step told, its end asked as the step's frames are over: the points go
    // with the host's answer, in that millisecond; a key in the step stops it before.
    let paid = |points: i32, stream: Streamed| {
        let mut walk = day_s_walk(points);
        (walk.stops, walk.halt) = (None, None);
        let last = walk.points.len() - 1;
        walk.points[last] = None;
        walk.stream = Some(stream);
        walk
    };
    let open = Streamed {
        told: 1,
        open: true,
        ..Streamed::default()
    };
    for (points, key) in [(80, false), (80, true), (0, false)] {
        let walk = paid(points, open.clone());
        let mut l = looped(&start(180, (*reach(4, &[3])).clone(), Some(walk)));
        tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
        tell(&mut l, given(2, 1, FAR, way(3, 0, 2)));
        l.run(1, &[CLICK]).unwrap();
        l.run(2, &[CLICK]).unwrap();
        let mut t = 3;
        l.run(t, if key { &[Action::Down] } else { &[] }).unwrap();
        while l.step_asked().is_none() {
            t += 1;
            l.run(t, &[]).unwrap();
        }
        let asked = l.step_asked().unwrap();
        assert_eq!((asked.taken, asked.stop, bar(&l)), (1, key, points));
        let mut told = Streamed {
            told: 1,
            ..Streamed::default()
        };
        let mut walk = paid(points, told.clone());
        walk.stops = Some(1);
        if key {
            told.halted = true;
            walk.stream = Some(told);
        } else {
            walk.halt = Some(Halt::Unpaid);
            walk.points[1] = Some(0);
        }
        l.tell_walk(&Arc::new(vec![walk]), &[]);
        run(&mut l, t + 1, t + 2);
        assert_eq!(l.hero.map(|h| h.at), Some(at(3, 3)));
        assert_eq!(
            (bar(&l), l.moving.is_none()),
            (if key { points } else { 0 }, true)
        );
        assert_eq!(l.goals(), [(A, FAR)]);
    }
}

#[test]
fn a_first_step_not_paid_leaves_the_hero_where_it_stands() {
    // 80 points on a road and the path off it: the second click's walk (0x40A986: the hero can
    // move) tries its step.
    let start = start(80, Reach::default(), Some(no_step()));
    let mut l = looped(&start);
    let facing = l.hero.unwrap().facing;
    tell(&mut l, given(1, 0, FAR, way(4, 0, 2)));
    tell(&mut l, given(2, 1, FAR, way(4, 0, 2)));
    l.run(1, &[CLICK]).unwrap();
    assert_eq!((shown(&l), l.buttons.move_hero), (west(4, 0), false));
    let mut asking = l.clone();
    asking.moves = Some(Arc::default());
    asking.run(2, &[CLICK]).unwrap();
    let asked = WalkAsked {
        at: 2,
        stand: stand(0),
        tiles: vec![at(3, 3)],
        tried: true,
    };
    assert_eq!(asking.walk_asked(), Some(&asked));
    l.run(2, &[CLICK]).unwrap();
    assert!(l.moving.is_none() && l.cursor.shown);
    let hero = l.hero.unwrap();
    assert_eq!((hero.at, hero.facing), (at(4, 3), facing));
    assert_eq!((bar(&l), l.can_move_on()), (0, false));
    assert_eq!((shown(&l), l.goals()), (west(4, 0), &[(A, FAR)][..]));
}

#[test]
fn a_key_s_step_not_paid_shows_its_neighbour_red() {
    let start = start(80, Reach::default(), Some(no_step()));
    let mut l = looped(&start);
    l.path = in_order(at(4, 3), &west(4, 0)).unwrap();
    let mut asking = l.clone();
    asking.moves = Some(Arc::default());
    let key = [Action::Step(Direction::West)];
    asking.run(1, &key).unwrap();
    let asked = asking.walk_asked().unwrap();
    assert_eq!((&asked.tiles[..], asked.tried), (&[at(3, 3)][..], true));
    let facing = l.hero.unwrap().facing;
    l.run(1, &key).unwrap();
    let hero = l.hero.unwrap();
    assert_eq!((hero.at, hero.facing), (at(4, 3), facing));
    assert_eq!((bar(&l), l.can_move_on()), (0, false));
    // The path before it gone, the neighbour its destination (0x409029), its cross red.
    let cross = arrow(3, 3, DESTINATION + GREEN);
    assert_eq!((shown(&l), l.goals()), (vec![cross], &[(A, at(3, 3))][..]));
    assert!(!l.buttons.move_hero && l.cursor.shown);
    // Where the host's reach of the stand is not known, or holds the tile, no word of it.
    for known in [None, Some(reach(4, &[3]))] {
        let mut start = self::start(180, Reach::default(), None);
        let host = start.host.as_mut().unwrap();
        host.reaches = known.map(|r| (stand(0), r)).into_iter().collect();
        let mut l = looped(&start);
        l.run(1, &key).unwrap();
        assert!(!l.walk_asked().unwrap().tried);
    }
}

#[test]
fn what_ends_the_day_s_part_otherwise_is_not_tried_past() {
    let asked = |today: Reach| {
        let mut l = looped(&start(180, today, None));
        tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
        l.run(1, &[CLICK]).unwrap();
        l.run(2, &[CLICK]).unwrap();
        l.walk_asked().cloned().unwrap()
    };
    let today = (*reach(4, &[3])).clone();
    let whole = asked(today.clone());
    assert_eq!(
        (&whole.tiles[..], whole.tried),
        (&[at(3, 3), at(2, 3)][..], true)
    );
    // A tile a monster guards, where the walk ends in its attack; a flyer's or a water walker's
    // path, cut to the steps its points pay (0x407D9E).
    let guarded = Reach {
        guarded: [(3, 3)].into_iter().collect(),
        ..today.clone()
    };
    let cut = Reach { cut: true, ..today };
    for reach in [guarded, cut] {
        let part = asked(reach);
        assert_eq!((&part.tiles[..], part.tried), (&[at(3, 3)][..], false));
    }
    // The tile today's part ends on is no stop: nothing past where it is cut either.
    let short = asked_or_none(Reach::default());
    assert_eq!(short, None);
}

/// The walk asked by the second click on [`FAR`]'s path of one green arrow with today's reach
/// `today`.
fn asked_or_none(today: Reach) -> Option<WalkAsked> {
    let mut l = looped(&start(180, today, None));
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    l.walk_asked().cloned()
}

#[test]
fn a_walk_refused_with_the_step_is_asked_without_it() {
    let mut l = looped(&start(180, (*reach(4, &[3])).clone(), None));
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    let before = l.clone();
    l.run(2, &[CLICK]).unwrap();
    let asked = l.walk_asked().cloned().unwrap();
    let mut l = before;
    l.refuse_walk(&asked);
    l.run(2, &[CLICK]).unwrap();
    let part = l.walk_asked().unwrap();
    assert_eq!((&part.tiles[..], part.tried), (&[at(3, 3)][..], false));
}

#[test]
fn a_walk_an_event_ends_keeps_its_points() {
    // On the last tile the day pays, before the step it does not (0x407F15).
    let walk = Move {
        points: vec![Some(80), None],
        halt: Some(Halt::Event),
        ..day_s_walk(80)
    };
    let mut l = looped(&start(180, (*reach(4, &[3])).clone(), Some(walk)));
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    tell(&mut l, given(2, 1, FAR, way(3, 0, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    run(&mut l, 3, 300);
    let hero = l.hero.unwrap();
    assert_eq!((hero.at, hero.facing), (at(3, 3), Direction::West));
    assert_eq!((bar(&l), l.can_move_on()), (80, true));
    assert_eq!(l.goals(), [(A, FAR)]);
}

#[test]
fn a_record_s_walk_shows_the_step_it_tried() {
    // No host: the record's path, its last arrow red.
    let mut start = routed();
    start.host = None;
    start.moves = Some(vec![day_s_walk(80)]);
    let mut path = west(4, 1)[..2].to_vec();
    path[1].arrow = DESTINATION + GREEN;
    start.paths = vec![path.clone()];
    let mut l = looped(&start);
    l.run(1, &[Action::Walk(at(2, 3))]).unwrap();
    run(&mut l, 2, 300);
    assert_eq!(l.hero.map(|h| h.at), Some(at(3, 3)));
    assert_eq!((bar(&l), shown(&l)), (0, path[1..].to_vec()));
}

#[test]
fn the_step_sound_ends_with_the_walk() {
    // Points left: the last paid step is none for its sounds; none left: it is (0x481198).
    for left in [80, 0] {
        let mut start = start(180, (*reach(4, &[3])).clone(), Some(day_s_walk(left)));
        start.sound = Some(sound(tiles(8, |_, _| 2, |_, _| None)));
        let mut l = looped(&start);
        tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
        l.run(1, &[CLICK]).unwrap();
        l.run(2, &[CLICK]).unwrap();
        run(&mut l, 3, 300);
        let cues = l.sound.as_mut().unwrap().take();
        let steps = |c: &&(u32, Cue)| matches!(c.1, Cue::Step(_) | Cue::StepStop);
        let steps: Vec<_> = cues.iter().filter(steps).map(|c| &c.1).collect();
        assert_eq!(steps.last(), Some(&&Cue::StepStop), "{left}: {cues:?}");
    }
}

#[test]
fn the_asker_knows_a_step_not_paid_from_a_visit() {
    let asked = |tried| WalkAsked {
        at: 1,
        stand: stand(0),
        tiles: vec![at(3, 3), at(2, 3)],
        tried,
    };
    // What the record's reader could only take for a visit from beside, the points gone.
    let doubtful = Move {
        halt: None,
        ..day_s_walk(80)
    };
    let mut moved = doubtful.clone();
    assert!(moved.beside() && asked(true).settle(&mut moved));
    assert_eq!(moved, day_s_walk(80));
    // Known already; not tried; a visit that left points; a battle; a path walked whole.
    let points = Move {
        points: vec![Some(80), Some(5)],
        ..doubtful.clone()
    };
    let fought = Move {
        battle: Some(3),
        ..doubtful.clone()
    };
    let paid = Move {
        stops: None,
        ..doubtful.clone()
    };
    for (tried, moved) in [
        (true, day_s_walk(80)),
        (false, doubtful),
        (true, points),
        (true, fought),
        (true, paid),
    ] {
        let mut settled = moved.clone();
        assert!(!asked(tried).settle(&mut settled));
        assert_eq!(settled, moved);
    }
}
