//! A walk streamed step by step (E24's last task, L7, `docs/epics/E24-design-last.md` §9.70): each
//! step asked of the host as the one before ends, the whole walk as one taken at once draws it; a
//! message ends it after its step as it ends a recording's (`walk-stop-key`, `-press`, `-space`);
//! a server's step on its way, late, or taken before its stop; a flyer over water; Walk Speed 4.

use super::hosted::{east_reach, east_walk, hosted_start, stand};
use super::*;
use crate::live::{Facing, LiveBoat};
use crate::reach::Hosted;
use crate::replay::Replay;
use crate::timeline::{Later, Options, Sighted, StepAsked, Streamed};

const fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// The four steps' points of [`east_walk`], as its host tells them.
const POINTS: [i32; 4] = [1460, 1360, 1260, 1160];

/// [`east_walk`] with `told` of its steps told, still open or not.
fn told(told: usize, open: bool) -> Move {
    let mut walk = Move {
        points: vec![None; 4],
        stream: Some(Streamed {
            open,
            ..Streamed::default()
        }),
        ..east_walk()
    };
    for points in POINTS.into_iter().take(told) {
        walk.step(Some(points), Vec::new(), Later::default());
    }
    walk
}

/// The same, stopped there.
fn halted(steps: usize) -> Move {
    let mut walk = told(steps, false);
    walk.stops = Some(steps);
    walk.stream.as_mut().unwrap().halted = true;
    walk
}

/// The map at hero speed `speed`, its hero's path east shown at 1 and walked from 2 on.
fn walked(speed: usize, walk: Move) -> Replay {
    let mut start = hosted_start(speed);
    let host = start.host.as_mut().unwrap();
    host.reaches.push((stand(0), east_reach()));
    let click = Action::Click(tile(21, 17));
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(1, click);
    r.give(2, click);
    r.at(2).unwrap();
    assert_eq!(r.walk_asked().map(|a| a.tiles.len()), Some(4));
    r.add_walks(2, &[walk], &[]);
    r
}

/// Its walk as `walk` tells it, known from `t` on.
fn tell(r: &mut Replay, t: u32, walk: Move) {
    r.tell_walk(t, &Arc::new(vec![walk]), &[]);
}

/// Each millisecond's draw and cursor to `end`, and the points and the hero there.
fn shown(r: &mut Replay, end: u32) -> (Vec<(Draw, Cursor)>, Option<i32>, Option<Hero>) {
    let drawn = (0..=end).map(|t| {
        let change = r.at(t).unwrap();
        (change.drawn, change.cursor)
    });
    let drawn = drawn.collect();
    let s = r.map().state(end);
    (drawn, s.points, s.hero)
}

fn asked(at: u32, taken: usize, stop: bool) -> Option<StepAsked> {
    Some(StepAsked {
        at,
        walk: 0,
        taken,
        stop,
    })
}

#[test]
fn each_step_is_asked_as_the_one_before_ends_and_the_walk_draws_as_one_taken_whole() {
    let mut r = walked(3, told(1, true));
    assert_eq!(r.step_ms(), 100);
    for (step, end) in [(1, 102), (2, 202), (3, 302)] {
        r.at(end - 1).unwrap();
        assert_eq!(r.step_asked(), None, "{step}");
        // Asked at the step's end, whenever the host looks.
        r.at(end + 7).unwrap();
        assert_eq!(r.step_asked(), asked(end, step, false));
        assert!(!r.stopping());
        tell(&mut r, end, told(step + 1, step < 3));
        assert_eq!(r.step_asked(), None);
    }
    let mut points = east_walk();
    points.points = POINTS.map(Some).to_vec();
    let mut whole = walked(3, points);
    assert_eq!(shown(&mut r, 600), shown(&mut whole, 600));
    // Told whole before it is walked (a record's): the same.
    let mut record = walked(3, told(4, false));
    assert_eq!(shown(&mut record, 600), shown(&mut whole, 600));
    assert_eq!(r.at(600).unwrap().drawn.hero.unwrap().at, at(21, 17));
}

#[test]
fn a_message_ends_it_after_its_step_as_it_ends_a_recording_s() {
    for stop in [
        Action::Click(tile(21, 17)),
        Action::Press([700, 400]),
        Action::RightPress,
        Action::Step(Direction::South),
        Action::Key(Hotkey::NextHero),
        Action::Visit,
    ] {
        let mut r = walked(3, told(1, true));
        r.at(102).unwrap();
        tell(&mut r, 102, told(2, true));
        r.give(150, Action::Pointer(tile(20, 20)));
        r.give(150, stop);
        assert!(r.at(150).is_ok() && r.stopping());
        r.at(202).unwrap();
        assert_eq!(r.step_asked(), asked(202, 2, true), "{stop:?}");
        tell(&mut r, 202, halted(2));
        // The recordings' loop, its paths and messages given.
        let mut l = walking(3, vec![east()]);
        let click = Action::Click(tile(21, 17));
        for t in 1..=400 {
            let given: &[Action] = match t {
                1 | 2 => &[click],
                150 => &[Action::Pointer(tile(20, 20)), stop],
                _ => &[],
            };
            l.run(t, given).unwrap();
            let (s, change) = (l.state(t), r.at(t).unwrap());
            let ours = change.drawn;
            assert_eq!(
                (ours.view, ours.hero, ours.lifted, &ours.path, ours.offset),
                (
                    s.drawn.view,
                    s.drawn.hero,
                    s.drawn.lifted,
                    &s.drawn.path,
                    s.drawn.offset
                ),
                "{stop:?} at {t}"
            );
            assert_eq!(change.cursor.shown, s.cursor.shown, "{stop:?} at {t}");
        }
        let s = r.map().state(400);
        assert_eq!((s.hero.unwrap().at, s.points), (at(19, 17), Some(1360)));
        assert_eq!(s.arrows.len(), 2);
        assert!(s.drawn.pressed.is_empty());
        // Taken and not handled: nothing of it is asked of the host.
        assert_eq!((r.walk_asked(), r.revisit_asked()), (None, None));
    }
}

#[test]
fn it_goes_on_from_where_it_was_stopped() {
    let mut r = walked(3, told(1, true));
    r.give(50, Action::Visit);
    r.at(102).unwrap();
    tell(&mut r, 102, halted(1));
    let rest = Arc::new(Reach {
        paths: vec![vec![arrow(19, 17, 5), arrow(20, 17, 5), arrow(21, 17, 1)]],
        costs: (19..=21)
            .map(|x| ((x, 17), 100 * (x as u32 - 18)))
            .collect(),
        ..Reach::default()
    });
    r.add_reach(103, stand(1), &rest);
    // The path left stands: its destination clicked again walks the rest.
    let click = Action::Click(tile(20, 17));
    assert_eq!(r.at(300).unwrap().drawn.path.len(), 3);
    r.give(301, click);
    r.at(301).unwrap();
    let asked = r.walk_asked().unwrap();
    assert_eq!(asked.tiles, [at(19, 17), at(20, 17), at(21, 17)]);
    assert_eq!(asked.stand, stand(1));
}

#[test]
fn a_step_the_host_took_before_the_stop_is_walked_and_the_message_waits() {
    // A server's: the third step was on its way as the click came in the second.
    let mut r = walked(3, told(2, true));
    r.give(150, Action::Click(tile(20, 20)));
    r.at(150).unwrap();
    assert!(r.stopping());
    tell(&mut r, 160, halted(3));
    r.at(250).unwrap();
    assert_eq!(r.step_asked(), None);
    assert_eq!(r.at(600).unwrap().drawn.hero.unwrap().at, at(20, 17));
    assert_eq!(r.map().state(600).arrows.len(), 1);
    assert_eq!(r.reach_asked(), None);
}

#[test]
fn a_step_told_late_begins_as_it_came() {
    let late = |walk: Move, came| {
        let mut walk = walk;
        walk.stream.as_mut().unwrap().came.push(came);
        walk
    };
    let mut r = walked(3, told(1, true));
    r.at(130).unwrap();
    assert_eq!(r.step_asked(), asked(102, 1, false));
    // Standing in mid-walk: the lifted hero, the mouse hidden.
    let waits = r.at(130).unwrap();
    assert!(waits.drawn.lifted.is_some() && !waits.cursor.shown);
    tell(&mut r, 102, late(told(2, true), (1, 130)));
    assert_eq!(r.at(129).unwrap().drawn, waits.drawn);
    assert_eq!(r.at(129).unwrap().drawn.offset, [0, 0]);
    assert_ne!(r.at(130).unwrap().drawn.offset, [0, 0]);
    // The next one a step's time after it; its end told late too.
    r.at(240).unwrap();
    assert_eq!(r.step_asked(), asked(230, 2, false));
    let mut over = late(halted(2), (1, 130));
    over.stream.as_mut().unwrap().came.push((2, 240));
    tell(&mut r, 230, over);
    assert!(!r.at(239).unwrap().cursor.shown);
    assert!(r.at(240).unwrap().cursor.shown);
}

#[test]
fn at_walk_speed_4_each_step_s_one_draw_has_its_time() {
    let mut r = walked(4, told(1, true));
    assert_eq!(r.step_ms(), DRAW_MS);
    r.at(2 + DRAW_MS).unwrap();
    assert_eq!(r.step_asked(), asked(2 + DRAW_MS, 1, false));
    tell(&mut r, 2 + DRAW_MS, told(4, false));
    for step in 0..4 {
        let change = r.at(2 + step * DRAW_MS).unwrap();
        assert_eq!(change.drawn.view.x, 9 + i32::try_from(step).unwrap());
        assert!(change.held.is_empty() && !change.cursor.shown);
    }
    let end = r.at(2 + 4 * DRAW_MS).unwrap();
    assert!(end.cursor.shown && end.drawn.path.is_empty());
}

#[test]
fn what_a_later_step_shows_comes_with_it() {
    let boat = LiveBoat {
        at: at(25, 25),
        kind: 0,
        facing: Facing::Right,
    };
    let mut walk = told(1, true);
    walk.step(
        Some(1360),
        vec![at(24, 17)],
        Later {
            boats: vec![boat],
            sighted: Sighted::default(),
        },
    );
    assert_eq!(walk.stream.as_ref().unwrap().later.len(), 1);
    let mut r = walked(3, walk);
    assert!(r.at(101).unwrap().drawn.boats.empty.is_empty());
    let drawn = r.at(102).unwrap().drawn;
    assert_eq!(drawn.boats.empty, [boat]);
    assert_eq!(*drawn.walked, [at(24, 17)]);
}

#[test]
fn a_streamed_walk_the_engine_ends_on_the_way_ends_there() {
    // An event's step, the second, or the one before the path's last (the soak's find): the last of the
    // walk, the hero standing at its end, the rest of the path left.
    for (stops, halt, x) in [(2, None, 19), (3, Some(Halt::Event), 20)] {
        let mut walk = told(stops, false);
        (walk.stops, walk.halt, walk.battle) = (Some(stops), halt, halt.map(|_| 7));
        assert_eq!((walk.halted(), walk.open()), (None, false));
        let mut r = walked(3, walk);
        assert_eq!(r.at(600).unwrap().drawn.hero.unwrap().at, at(x, 17));
        let left = r.map().state(600).arrows.len();
        assert_eq!((left, r.step_asked()), (4 - stops, None));
        // Its guards' battle handed over.
        assert_eq!(r.battle_asked().map(|b| b.battle), halt.map(|_| 7));
        // The same walk not streamed: drawn alike.
        let mut whole = east_walk();
        whole.points = (0..4)
            .map(|k| POINTS.get(k).copied().filter(|_| k < stops))
            .collect();
        (whole.stops, whole.halt, whole.battle) = (Some(stops), halt, halt.map(|_| 7));
        let mut whole = walked(3, whole);
        assert_eq!(shown(&mut r, 600), shown(&mut whole, 600));
    }
}

#[test]
fn a_message_in_the_last_step_waits_where_it_returned_what_is_visited() {
    // A battle begun at the walk's end: the original leaves the ring unread (0x407EF9).
    for battle in [None, Some(5)] {
        let mut walk = told(4, false);
        walk.battle = battle;
        let mut r = walked(3, walk);
        r.give(350, Action::Click(tile(20, 20)));
        r.at(600).unwrap();
        assert_eq!(r.reach_asked().is_some(), battle.is_some(), "{battle:?}");
    }
}

#[test]
fn with_show_route_off_a_stop_forgets_the_way() {
    let mut start = hosted_start(3);
    // (One that cannot move shows its path.)
    start.kingdom.heroes[0].movable = true;
    let host: &mut Hosted = start.host.as_mut().unwrap();
    host.reaches.push((stand(0), east_reach()));
    host.options.push((
        0,
        Options {
            hero_speed: 3,
            computer: Computer::default(),
            scroll_speed: 1,
            show_route: false,
            move_reminder: true,
            effects: true,
        },
    ));
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    // One click walks.
    r.give(2, Action::Click(tile(21, 17)));
    r.at(2).unwrap();
    assert_eq!(r.walk_asked().map(|a| a.tiles.len()), Some(4));
    r.add_walks(2, &[told(1, true)], &[]);
    r.give(40, Action::RightPress);
    r.at(110).unwrap();
    assert_eq!(r.step_asked(), asked(102, 1, true));
    tell(&mut r, 102, halted(1));
    r.at(300).unwrap();
    let s = r.map().state(300);
    assert_eq!((s.hero.unwrap().at, s.arrows.len()), (at(18, 17), 0));
    assert!(r.goals().is_empty());
}

#[test]
fn a_step_past_a_walk_s_tiles_or_of_a_whole_one_changes_nothing() {
    let mut whole = east_walk();
    whole.step(Some(1), Vec::new(), Later::default());
    assert_eq!(whole, east_walk());
    let mut walk = told(4, true);
    walk.step(Some(1), vec![at(1, 1)], Later::default());
    assert_eq!(walk, told(4, true));
    assert!(Later::default().is_empty());
}

#[test]
fn a_hero_walks_from_the_click_to_his_walk_s_end() {
    // Every key is a message to him then (the window's, R-l7-1).
    let mut start = hosted_start(3);
    let host = start.host.as_mut().unwrap();
    host.reaches.push((stand(0), east_reach()));
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(1, Action::Click(tile(21, 17)));
    r.at(1).unwrap();
    assert!(!r.map().walks());
    r.give(2, Action::Click(tile(21, 17)));
    r.at(2).unwrap();
    assert!(r.walk_asked().is_some() && r.map().walks());
    r.add_walks(2, &[told(1, true)], &[]);
    r.give(40, Action::Down);
    r.at(50).unwrap();
    assert!(r.map().walks());
    r.at(110).unwrap();
    assert_eq!(r.step_asked(), asked(102, 1, true));
    tell(&mut r, 102, halted(1));
    r.at(300).unwrap();
    assert!(!r.map().walks());
}

#[test]
fn a_streamed_walk_s_end_tells_what_it_found() {
    // The sign on its last tile, told as the walk ends: its box as a walk taken whole shows it.
    let (find, ..) = finds::finding("find-sign");
    let found = Found {
        at: at(21, 17),
        ..find.finds[0].clone()
    };
    let mut r = walked(3, told(3, true));
    r.at(302).unwrap();
    assert_eq!(r.step_asked(), asked(302, 3, false));
    r.tell_walk(302, &Arc::new(vec![told(4, false)]), &[found]);
    let boxed = |r: &mut Replay| {
        let shown = (302..=500).map(|t| r.at(t).unwrap().drawn.message.is_some());
        shown.collect::<Vec<bool>>()
    };
    let shown = boxed(&mut r);
    assert!(!shown[0] && shown[198]);
}

#[test]
fn a_walk_whose_answer_was_long_on_its_way_sets_out_as_it_comes() {
    // Asked at 2, answered at 60: the same walk 58 ms later, the hero standing meanwhile.
    let mut late = told(4, false);
    late.stream.as_mut().unwrap().came.push((0, 60));
    let (mut r, mut whole) = (walked(3, late.clone()), walked(3, told(4, false)));
    let ways = |r: &mut Replay, t: u32| {
        let change = r.at(t).unwrap();
        (change.drawn.hero, change.drawn.offset, change.cursor.shown)
    };
    for t in 2..60 {
        assert_eq!(ways(&mut r, t).0.unwrap().at, at(17, 17), "{t}");
        assert!(!ways(&mut r, t).2);
    }
    for t in 2..500 {
        assert_eq!(ways(&mut r, t + 58), ways(&mut whole, t), "{t}");
    }
    // A button's press meanwhile stops it after its first step, as one in that step does.
    let mut open = late;
    let stream = open.stream.as_mut().unwrap();
    (stream.told, stream.open) = (1, true);
    let mut r = walked(3, open);
    r.give(30, Action::RightPress);
    r.at(159).unwrap();
    assert_eq!(r.step_asked(), None);
    r.at(160).unwrap();
    assert_eq!(r.step_asked(), asked(160, 1, true));
}
