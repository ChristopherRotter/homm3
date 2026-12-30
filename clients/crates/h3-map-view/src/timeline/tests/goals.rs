//! The heroes' destinations and the host's ways past today's reach (E24 M8, MCL-Q88 (a), MCL-Q37
//! (a)'s days, MCL-Q92 (a); design-m8 §8.62): the red arrows of the days to come, walked today as far
//! as the points go and shown again the next day and at each choice of the hero, the cursor's days,
//! a server's answer that comes later (§8.70: nothing of the wait shows), and what a visit changes
//! shown once its box closed.

use super::*;

use h3_protocol::wire::game::{DIRECTIONS, Pos as WirePos, WaysWriter};
use h3_ui::message::Key;

use super::hosted::town_start;
use super::turns::turn_on;
use super::visits::told;
use crate::hover::frame;
use crate::live::KingdomHero;
use crate::reach::{Field, Hosted, Looks, Reach, Stand, WaysAsked, WaysGiven};
use crate::replay::Replay;
use crate::timeline::{Date, Options};

/// Hero A's record's index in the fixture, and B's.
const A: u8 = 16;
const B: u8 = 20;

pub(super) fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// The far tile: four steps west of A's (4, 3), a day's points paying the first alone.
pub(super) const FAR: Pos = Pos { x: 0, y: 3, z: 0 };

pub(super) fn stand(walks: usize) -> Stand {
    Stand {
        hero: 0,
        walks,
        turns: 0,
        answers: 0,
        battles: 0,
    }
}

/// The straight arrows west along row 3 to [`FAR`] from the column `from`, the first `green` of them
/// today's.
pub(super) fn west(from: u8, green: usize) -> Vec<Arrow> {
    (0..from)
        .rev()
        .enumerate()
        .map(|(k, x)| {
            let frame = if x == 0 { 1 } else { 14 };
            arrow(x, 3, frame + if k < green { 0 } else { GREEN })
        })
        .collect()
}

/// A way from (`from`, 3), its first `green` steps today's, the last `days` later.
pub(super) type Told = (u8, usize, u32);

pub(super) fn way(from: u8, green: usize, days: u32) -> Option<Told> {
    Some((from, green, days))
}

/// The host's ways that lead to `ends` alone, each a line of steps and its [`Told`]: every straight
/// step's arrow frame 14.
fn field(ends: &[(Pos, Told)]) -> Arc<Field> {
    let origin = ends
        .first()
        .map_or(at(4, 3), |&(_, (from, ..))| at(from, 3));
    field_from(origin, ends)
}

/// [`field`] of the ways from `origin`.
pub(super) fn field_from(origin: Pos, ends: &[(Pos, Told)]) -> Arc<Field> {
    let toward = |from: u8, to: u8| i16::from(to > from) - i16::from(to < from);
    // Each way's last tile, its place among the steps and its day so far.
    let mut heads: Vec<(Pos, usize, u32)> = ends.iter().map(|_| (origin, 0, 0)).collect();
    let mut writer = WaysWriter::new();
    let mut written = 0;
    for step in 0.. {
        let mut done = true;
        for (&(to, (_, green, days)), (from, place, day)) in ends.iter().zip(&mut heads) {
            let (dx, dy) = (toward(from.x, to.x), toward(from.y, to.y));
            if (dx, dy) == (0, 0) {
                continue;
            }
            let by = |&(x, y): &(i8, i8)| (i16::from(x), i16::from(y)) == (dx, dy);
            let direction = u8::try_from(DIRECTIONS.iter().position(by).unwrap()).unwrap();
            let next = |v: u8, d: i16| u8::try_from(i16::from(v) + d).unwrap();
            *from = at(next(from.x, dx), next(from.y, dy));
            let last = *from == to;
            let falls = if last {
                days
            } else {
                days.min(u32::from(step >= green))
            };
            writer.step(*place, (direction, falls - *day, last));
            written += 1;
            (*place, *day, done) = (written, falls, false);
        }
        if done {
            break;
        }
    }
    let ways = writer.done(WirePos {
        x: origin.x.into(),
        y: origin.y.into(),
        level: 0,
    });
    Arc::new(Field::of(&ways, &[12; 64]).unwrap())
}

/// A reach of `tiles`, each a step from (`from`, 3) or a path along the row.
pub(super) fn reach(from: u8, tiles: &[u8]) -> Arc<Reach> {
    let path = |to: u8| {
        (to..from)
            .rev()
            .map(|x| arrow(x, 3, if x == to { 1 } else { 14 }))
            .collect()
    };
    Arc::new(Reach {
        paths: tiles.iter().map(|&x| path(x)).collect(),
        costs: (tiles.iter())
            .map(|&x| ((i32::from(x), 3), 100 * u32::from(from - x)))
            .collect(),
        ..Reach::default()
    })
}

/// Play's start with the ways asked of its host: A at (4, 3) able to move, its reach the tile
/// west of it, then nothing where it stands after a walk.
pub(super) fn routed() -> Start {
    let mut start = town_start();
    for chosen in start.chosen.heroes.iter_mut().flatten() {
        chosen.path.clear();
    }
    start.path = Vec::new();
    start.moves = Some(Vec::new());
    for hero in &mut start.kingdom.heroes {
        *hero = KingdomHero {
            points: 100,
            movable: true,
            ..*hero
        };
    }
    start.host = Some(Hosted {
        routes: true,
        reaches: vec![(stand(0), reach(4, &[3])), (stand(1), reach(3, &[]))],
        ..Hosted::default()
    });
    start
}

pub(super) fn looped(start: &Start) -> Loop {
    Loop::start(rules(Bugs::Fixed), start).unwrap()
}

/// The ways from the stand after `walks` walks, known from `t` on: to `to` the one `told`, to every
/// other tile none.
pub(super) fn given(t: u32, walks: usize, to: Pos, told: Option<Told>) -> WaysGiven {
    let ends: Vec<_> = told.map(|told| (to, told)).into_iter().collect();
    given_all(t, walks, &ends)
}

fn given_all(t: u32, walks: usize, ends: &[(Pos, Told)]) -> WaysGiven {
    WaysGiven {
        asked: asked(t, walks),
        ways: Some(field(ends)),
    }
}

fn asked(at: u32, walks: usize) -> WaysAsked {
    let stand = stand(walks);
    WaysAsked { at, stand }
}

pub(super) fn tell(l: &mut Loop, given: WaysGiven) {
    let mut ways = Arc::clone(l.ways());
    // (Every tile looked at, as if by a replay: no trace misses one.)
    let mut looks = Looks::default();
    for (x, y) in (0..=8).flat_map(|x| (0..=8).map(move |y| (x, y))) {
        (0..4).for_each(|walks| looks.add(stand(walks), (x, y)));
    }
    Arc::make_mut(&mut ways).give(given, &mut looks);
    l.set_ways(&ways);
}

pub(super) fn run(l: &mut Loop, from: u32, until: u32) {
    for t in from..=until {
        l.run(t, &[]).unwrap();
    }
}

pub(super) fn shown(l: &Loop) -> Vec<Arrow> {
    l.path.iter().map(|&(_, a)| a).collect()
}

pub(super) const CLICK: Action = Action::Click([16, 112]);

/// The engine's walk onto (3, 3), nothing left.
fn first_step() -> Move {
    Move {
        tiles: vec![at(3, 3)],
        points: vec![Some(0)],
        revealed: vec![Vec::new()],
        ..Move::default()
    }
}

/// The engine's walk toward [`FAR`]: onto (3, 3) with `left` points, the step after it tried and
/// not paid (MCL-Q189 (a), `super::unpaid`).
pub(super) fn day_s_walk(left: i32) -> Move {
    Move {
        tiles: vec![at(3, 3), at(2, 3)],
        points: vec![Some(left), Some(0)],
        revealed: vec![Vec::new(); 2],
        stops: Some(1),
        halt: Some(Halt::Unpaid),
        ..Move::default()
    }
}

#[test]
fn a_click_past_today_s_reach_shows_the_days_to_come_in_red() {
    let mut l = looped(&routed());
    let before = l.clone();
    l.run(1, &[CLICK]).unwrap();
    assert_eq!(l.ways_asked(), Some(asked(1, 0)));
    assert!(l.path.is_empty() && l.goals().is_empty());
    // The hot seat's answer, in the question's millisecond: the click played again with it.
    let mut l = before;
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    assert_eq!((l.ways_asked(), shown(&l)), (None, west(4, 1)));
    assert!(l.buttons.move_hero);
    assert_eq!(l.goals(), [(A, FAR)]);
    // The cross red, the first arrow alone green.
    let frames: Vec<u16> = l.state(1).arrows.iter().map(|a| a.arrow).collect();
    assert_eq!(frames, [26, 39, 39, 14]);
}

#[test]
fn a_server_s_answer_shows_the_click_s_path_when_it_comes() {
    let mut l = looped(&routed());
    l.run(1, &[CLICK]).unwrap();
    // The mouse goes on over another far tile: the one question is every tile's.
    l.run(2, &[Action::Pointer(on(1, 3))]).unwrap();
    assert_eq!(l.ways_asked(), Some(asked(1, 0)));
    run(&mut l, 3, 39);
    assert!(l.path.is_empty());
    let both = [(FAR, (4, 1, 2)), (at(1, 3), (4, 1, 2))];
    tell(&mut l, given_all(40, 0, &both));
    run(&mut l, 40, 40);
    assert_eq!((shown(&l), l.goals()), (west(4, 1), &[(A, FAR)][..]));
    // The mouse's own tile with it, and nothing asked any more, whatever tile it goes to.
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY * 2);
    l.run(41, &[Action::Pointer(on(0, 3))]).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY * 2);
    assert_eq!(l.ways_asked(), None);
}

/// The user's third look: "the cursor flickers when changing the hovered tile to a new one".
#[test]
fn the_cursor_shows_nothing_of_the_wait_for_a_server() {
    let arrow = rules(Bugs::Fixed).arrow;
    let over = |x, y| [Action::Pointer(on(x, y))];
    // A new hero's stand, a server's answers on their way: from the first tile on each shows its
    // kind in its own millisecond, tomorrow until the days are known.
    let mut start = routed();
    let reaches = core::mem::take(&mut start.host.as_mut().unwrap().reaches);
    let mut l = looped(&start);
    l.run(1, &over(1, 3)).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::MOVE, 1));
    l.run(2, &over(5, 5)).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::ATTACK, 1));
    // Its reach told: past it a day away at least.
    l.add_reach(stand(0), &reaches[0].1);
    l.run(3, &over(0, 3)).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY);
    l.run(4, &over(3, 3)).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE);
    // The ways told: the days; no way there after all, the arrow.
    let ends = [(FAR, (4, 1, 3)), (at(3, 3), (4, 1, 0))];
    tell(&mut l, given_all(6, 0, &ends));
    l.run(5, &over(1, 3)).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY);
    l.run(6, &[]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (arrow, -1));
    l.run(7, &over(0, 3)).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY * 3);
    // The hero walks on: until the ways from there are told, the days known last.
    let mut start = routed();
    start.moves = Some(vec![day_s_walk(0)]);
    let mut l = looped(&start);
    let ends = [(FAR, (4, 1, 3)), (at(3, 3), (4, 1, 0))];
    tell(&mut l, given_all(1, 0, &ends));
    l.run(1, &over(0, 3)).unwrap();
    l.run(2, &[Action::Step(Direction::West)]).unwrap();
    run(&mut l, 3, 300);
    assert_eq!(l.ways_asked().map(|a| a.stand), Some(stand(1)));
    let far = on(1 - l.view.x, 3 - l.view.y);
    l.run(301, &[Action::Pointer(far)]).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY * 3);
    // A question refused (another's turn): the same, never the arrow.
    let refused = WaysGiven {
        asked: asked(302, 1),
        ways: None,
    };
    tell(&mut l, refused);
    l.run(302, &[]).unwrap();
    assert_eq!(l.ways_asked(), None);
    assert_eq!(l.cursor.frame, frame::MOVE + frame::DAY * 3);
}

#[test]
fn the_ways_are_asked_once_where_a_hero_stands_before_the_mouse_needs_them() {
    // With the map waiting, the mouse on the panel: at the end of the first millisecond.
    let mut l = looped(&routed());
    l.run(1, &[Action::Pointer([700, 300])]).unwrap();
    assert_eq!(l.ways_asked(), Some(asked(1, 0)));
    run(&mut l, 2, 30);
    assert_eq!(l.ways_asked(), Some(asked(1, 0)));
    tell(&mut l, given(31, 0, FAR, way(4, 1, 2)));
    run(&mut l, 31, 60);
    assert_eq!(l.ways_asked(), None);
    // Not on another player's turn, nor of a host that tells none.
    let mut l = looped(&routed());
    l.drawn.waiting = true;
    l.ways_due(1);
    assert_eq!(l.ways_asked(), None);
    let mut start = routed();
    start.host.as_mut().unwrap().routes = false;
    let mut l = looped(&start);
    l.run(1, &[]).unwrap();
    assert_eq!(l.ways_asked(), None);
}

#[test]
fn a_click_waiting_for_its_path_is_no_more_after_another() {
    let mut l = looped(&routed());
    l.run(1, &[CLICK]).unwrap();
    // A click on a tile of today's reach, its path there at once.
    l.run(2, &[Action::Click(on(3, 3))]).unwrap();
    assert_eq!(l.goals(), [(A, at(3, 3))]);
    tell(&mut l, given(5, 0, FAR, way(4, 1, 2)));
    run(&mut l, 3, 6);
    assert_eq!(shown(&l), [arrow(3, 3, 1)]);
}

#[test]
fn the_cursor_shows_the_days_to_a_far_tile() {
    // MCL-Q37 (a): kind + 6 for each day, at most 3 (0x40E9AF); a tile the search does not reach
    // the arrow; the monster's tile and the tiles it guards the attack a day away.
    let cursor = |to: Pos, told: Option<Told>| {
        let mut l = looped(&routed());
        tell(&mut l, given(1, 0, to, told));
        let point = on(i32::from(to.x), i32::from(to.y));
        l.run(1, &[Action::Pointer(point)]).unwrap();
        (l.cursor.frame, l.action)
    };
    let days = |days| way(4, 1, days);
    for (told, shown) in [(0, 0), (1, 1), (2, 2), (3, 3), (7, 3)] {
        assert_eq!(
            cursor(FAR, days(told)),
            (frame::MOVE + frame::DAY * shown, 1)
        );
    }
    assert_eq!(cursor(FAR, None), (rules(Bugs::Fixed).arrow, -1));
    for monster in [at(5, 4), at(5, 5)] {
        assert_eq!(cursor(monster, days(1)).0, frame::ATTACK + frame::DAY);
    }
    // Today's tile: the day the original's search first finds (MCL-Q19 (a)), today until told.
    let today = at(3, 3);
    assert_eq!(cursor(today, days(1)).0, frame::MOVE + frame::DAY);
    assert_eq!(cursor(today, None).0, frame::MOVE);
    let mut l = looped(&routed());
    l.run(1, &[Action::Pointer(on(3, 3))]).unwrap();
    assert_eq!(l.cursor.frame, frame::MOVE);
    // No path's cursor there (a tree, a tile not explored, the town's body), told or not.
    for (x, y) in [(2, 5), (0, 6), (2, 2)] {
        let mut l = looped(&routed());
        l.run(2, &[Action::Pointer(on(x, y)), Action::Click(on(x, y))])
            .unwrap();
        assert!(l.action != 1 && l.path.is_empty(), "{x}, {y}");
    }
}

/// A at (4, 3) walked onto (3, 3) toward [`FAR`], its points spent, the way from there told as of
/// the walk's end; the millisecond after.
fn walked(mut start: Start, told: Option<Told>) -> Loop {
    start.moves = Some(vec![day_s_walk(0)]);
    let mut l = looped(&start);
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    tell(&mut l, given(2, 1, FAR, told));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    assert!(l.moving.is_some());
    run(&mut l, 3, 300);
    assert_eq!(l.hero.map(|h| h.at), Some(at(3, 3)));
    l
}

#[test]
fn the_second_click_walks_today_s_part_and_the_rest_stays_in_red() {
    let mut l = looped(&routed());
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    assert_eq!(l.walk_asked().unwrap().tiles, [at(3, 3), at(2, 3)]);
    let l = walked(routed(), way(3, 0, 2));
    assert_eq!((shown(&l), l.goals()), (west(3, 0), &[(A, FAR)][..]));
    assert!(!l.buttons.move_hero && !l.can_move_on());
    // Not told yet: the rest of the arrows it had.
    let mut start = routed();
    start.moves = Some(vec![day_s_walk(0)]);
    let mut l = looped(&start);
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    run(&mut l, 3, 300);
    assert_eq!(shown(&l), west(3, 0));
    assert_eq!(l.ways_asked().map(|a| a.stand), Some(stand(1)));
    // No way there any more: the path and the destination gone (0x418EB7).
    let l = walked(routed(), None);
    assert!(l.path.is_empty() && l.goals().is_empty());
}

#[test]
fn move_hero_walks_the_path_on() {
    // The panel's button and its hotkey (0x409C80: `hero_move_loop`'s mode 7).
    for press in [Action::Click([695, 276]), Action::Key(Hotkey::MoveHero)] {
        let mut l = looped(&routed());
        tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
        l.run(1, &[CLICK, press, Action::KeyUp(Hotkey::MoveHero)])
            .unwrap();
        assert_eq!(
            l.walk_asked().map(|w| w.tiles.clone()),
            Some(vec![at(3, 3), at(2, 3)])
        );
    }
    // With no step paid today it is disabled.
    let mut l = walked(routed(), way(3, 0, 2));
    l.run(
        301,
        &[
            Action::Key(Hotkey::MoveHero),
            Action::KeyUp(Hotkey::MoveHero),
        ],
    )
    .unwrap();
    assert_eq!(l.walk_asked(), None);
}

#[test]
fn a_hero_that_cannot_move_is_shown_its_path_again() {
    // 0x40A986: no walk without a step to pay, the path made again in red.
    let mut l = walked(routed(), way(3, 0, 2));
    l.run(301, &[CLICK]).unwrap();
    assert_eq!((l.walk_asked(), shown(&l)), (None, west(3, 0)));
    assert!(l.moving.is_none());
}

#[test]
fn the_path_stands_again_the_next_day() {
    // `hero_select` from the day's start (0x4CCAB4): the path from the destination, by the new
    // day's points.
    let date = Date {
        month: 1,
        week: 1,
        day: 2,
    };
    let mut next = turn_on(date, Selected::Hero(0));
    next.turn.kingdom.heroes = routed().kingdom.heroes;
    let mut start = routed();
    start.turns = vec![next];
    let tomorrow = Stand {
        turns: 1,
        ..stand(1)
    };
    let host = start.host.as_mut().unwrap();
    host.reaches.push((tomorrow, reach(3, &[2, 1])));
    let mut l = walked(start, way(3, 0, 2));
    let mut told = given(301, 1, FAR, way(3, 2, 1));
    told.asked.stand = tomorrow;
    tell(&mut l, told);
    l.run(
        301,
        &[Action::Key(Hotkey::EndTurn), Action::KeyUp(Hotkey::EndTurn)],
    )
    .unwrap();
    run(&mut l, 302, 303);
    assert_eq!(l.kingdom.date, date);
    assert_eq!((shown(&l), l.goals()), (west(3, 2), &[(A, FAR)][..]));
    assert!(l.buttons.move_hero);
}

#[test]
fn another_hero_s_choice_keeps_each_one_s_destination() {
    let mut l = looped(&routed());
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    l.run(1, &[CLICK]).unwrap();
    l.next_hero(2).unwrap();
    assert_eq!((l.selected_id, shown(&l)), (Some(B), Vec::new()));
    assert!(!l.buttons.move_hero);
    l.next_hero(3).unwrap();
    assert_eq!((l.selected_id, shown(&l)), (Some(A), west(4, 1)));
    // Space chooses it again (`hero_select` 0x408D83).
    l.run(4, &[Action::Scroll(Direction::East), Action::Visit])
        .unwrap();
    assert_eq!(shown(&l), west(4, 1));
}

#[test]
fn a_view_begins_with_the_destinations_kept() {
    // A save's, another human's turn's over: the path made as the map first waits.
    let mut start = routed();
    let host = start.host.as_mut().unwrap();
    host.goals = vec![(A, FAR), (B, at(7, 1))];
    let told = given(1, 0, FAR, way(4, 1, 2));
    host.ways.give(told, &mut Looks::default());
    let mut l = looped(&start);
    assert!(l.path.is_empty());
    l.run(1, &[]).unwrap();
    assert_eq!(shown(&l), west(4, 1));
    assert!(l.buttons.move_hero);
    assert_eq!(l.state(1).arrows.len(), 4);
    assert_eq!(l.goals(), [(A, FAR), (B, at(7, 1))]);
}

#[test]
fn the_destination_goes_with_the_visit_the_guard_the_key_and_the_jump() {
    let aimed = || {
        let mut l = looped(&routed());
        l.aim(Some(FAR));
        l.path = in_order(at(4, 3), &west(4, 1)).unwrap();
        l
    };
    // Short of it, nothing in the way: kept, the path to be made again.
    let mut l = aimed();
    l.hero = l.hero.map(|h| Hero { at: at(3, 3), ..h });
    l.walked_to(false);
    assert_eq!(l.goals(), [(A, FAR)]);
    // Beside the monster at (5, 4): its guard attacked (`guard_attack` 0x481A1D).
    let mut l = aimed();
    l.walked_to(false);
    assert!(l.goals().is_empty());
    l.run(1, &[]).unwrap();
    assert!(l.path.is_empty() && !l.buttons.move_hero);
    // A flyer his player stopped there is not attacked (0x4801D1; L7's review, R-l7-3): kept.
    let mut l = aimed();
    let mut walk = first_step();
    walk.stream = Some(Streamed {
        told: 1,
        halted: true,
        ..Streamed::default()
    });
    (l.moves, l.walking) = (Some(Arc::new(vec![walk])), Some((0, 1)));
    l.walked_to(false);
    assert_eq!(l.goals(), [(A, FAR)]);
    // On it, or a visit from beside (`visit_from_neighbour` 0x48031D).
    let mut l = aimed();
    l.walked_to(true);
    assert!(l.goals().is_empty());
    // A key's step's is its neighbour.
    let mut l = aimed();
    l.add_walks(&[first_step()], &[]);
    l.run(1, &[Action::Step(Direction::West)]).unwrap();
    assert_eq!(l.goals(), [(A, at(3, 3))]);
    run(&mut l, 2, 300);
    assert!(l.goals().is_empty() && l.path.is_empty());
    // The hero off the map.
    let mut l = aimed();
    l.aim_lost(0);
    assert!(l.goals().is_empty());
    l.aim_lost(99);
}

#[test]
fn today_s_steps_end_where_the_hero_may_stand() {
    let steps =
        |tiles: &[Pos]| -> VecDeque<_> { tiles.iter().map(|&at| (Direction::West, at)).collect() };
    let ends = |reach: Reach, tiles: &[Pos]| {
        let mut start = routed();
        start.host.as_mut().unwrap().reaches = vec![(stand(0), Arc::new(reach))];
        let l = looped(&start);
        l.todays(steps(tiles))
            .into_iter()
            .map(|s| s.1)
            .collect::<Vec<_>>()
    };
    let costs = |tiles: &[(i32, i32)]| tiles.iter().map(|&t| (t, 100)).collect();
    // A monster's tile past the one it guards (MCL-STUB-55 lifted): the guard attacks there.
    let row = [at(3, 3), at(2, 3), at(1, 3)];
    let guarded = Reach {
        costs: costs(&[(3, 3), (2, 3), (1, 3)]),
        guarded: [(2, 3)].into_iter().collect(),
        ..Reach::default()
    };
    assert_eq!(ends(guarded, &row), row[..2]);
    // A flyer's day that ends over water: the last tile it may stand on.
    let flying = Reach {
        costs: costs(&[(3, 3)]),
        ..Reach::default()
    };
    assert_eq!(ends(flying, &row), row[..1]);
    assert_eq!(ends(Reach::default(), &row), []);
    // Without the host's ways the path's as it is.
    let mut start = routed();
    start.host = Some(Hosted::default());
    assert_eq!(looped(&start).todays(steps(&row)), steps(&row));
}

#[test]
fn show_route_off_walks_at_once_and_keeps_the_rest_for_the_next_choice() {
    let mut start = routed();
    let options = Options {
        hero_speed: 2,
        computer: Computer::default(),
        scroll_speed: 1,
        show_route: false,
        move_reminder: true,
        effects: true,
    };
    start.host.as_mut().unwrap().options = vec![(0, options)];
    // A step that leaves points: the way goes on tomorrow for its dearer next one.
    start.moves = Some(vec![day_s_walk(60)]);
    let mut l = looped(&start);
    tell(&mut l, given(1, 0, FAR, way(4, 1, 2)));
    tell(&mut l, given(2, 1, FAR, way(3, 0, 2)));
    l.run(1, &[CLICK]).unwrap();
    assert!(l.moving.is_some());
    run(&mut l, 2, 300);
    assert_eq!(l.goals(), [(A, FAR)]);
    // No step of the rest is paid: shown in red whatever the setting says (0x4081A6).
    assert_eq!(shown(&l), west(3, 0));
}

#[test]
fn a_visit_s_change_of_the_points_shows_once_its_box_closed() {
    // The Swan Pond (MCL-Q92 (a)), an Oasis', an observatory's tiles (0x4A9AC6): under the box the
    // step's points and the fog; at its close the visit's.
    let boxed = |walk: Move| {
        let mut start = routed();
        start.moves = Some(vec![walk]);
        start.finds = vec![Found {
            at: at(3, 3),
            ..told(0, "A pond.", Gain::default())
        }];
        let mut l = looped(&start);
        l.run(1, &[Action::Click(on(3, 3))]).unwrap();
        l.run(2, &[Action::Click(on(3, 3))]).unwrap();
        run(&mut l, 3, 300);
        assert!(l.boxed.is_some());
        l
    };
    let bar = |l: &Loop| l.drawn.kingdom.heroes[0].points;
    let mut l = boxed(Move {
        points: vec![Some(70), Some(0)],
        ..first_step()
    });
    assert_eq!((bar(&l), l.can_move_on()), (70, true));
    l.run(301, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert_eq!((bar(&l), l.can_move_on()), (0, false));
    // The engine's word whether it can move on is the command's, with the last of them.
    let mut l = boxed(Move {
        points: vec![Some(70), Some(20)],
        can_move: Some(false),
        ..first_step()
    });
    assert_eq!((bar(&l), l.can_move_on()), (70, true));
    l.run(301, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert_eq!((bar(&l), l.can_move_on()), (20, false));
    let mut l = boxed(Move {
        points: vec![Some(70)],
        revealed: vec![Vec::new(), vec![at(0, 6)]],
        ..first_step()
    });
    assert!(!l.open(at(0, 6)));
    l.run(301, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert!(l.open(at(0, 6)));
    assert_eq!(bar(&l), 70);
}

#[test]
fn a_visit_that_shows_nothing_changes_the_points_as_the_map_waits() {
    let mut start = routed();
    start.moves = Some(vec![Move {
        points: vec![Some(70), Some(470)],
        ..first_step()
    }]);
    let mut l = looped(&start);
    l.run(1, &[Action::Click(on(3, 3))]).unwrap();
    l.run(2, &[Action::Click(on(3, 3))]).unwrap();
    run(&mut l, 3, 300);
    assert_eq!(l.drawn.kingdom.heroes[0].points, 470);
    assert!(!l.settle(301));
    // One that takes them all, an event's on the way (0x407F15): Move Hero off, the hero unable.
    let mut start = routed();
    start.moves = Some(vec![Move {
        points: vec![Some(70), None, Some(0)],
        halt: Some(Halt::Event),
        ..day_s_walk(70)
    }]);
    let mut l = looped(&start);
    tell(&mut l, given(1, 0, FAR, way(4, 1, 1)));
    tell(&mut l, given(2, 1, FAR, way(3, 1, 1)));
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[CLICK]).unwrap();
    run(&mut l, 3, 300);
    assert_eq!(l.drawn.kingdom.heroes[0].points, 0);
    assert!(!l.can_move_on());
    assert_eq!(l.goals(), [(A, FAR)]);
}

#[test]
fn a_visit_s_end_shows_what_it_changed() {
    // Each visit's own end (a town's screen, a level-up's window, a battle's) before the idle map.
    let mut start = routed();
    start.moves = Some(vec![Move {
        points: vec![Some(70), Some(20)],
        ..first_step()
    }]);
    let mut l = looped(&start);
    l.walking = Some((0, 1));
    l.owe();
    l.visited(1, 0);
    assert_eq!(l.drawn.kingdom.heroes[0].points, 20);
    // No walk, nothing owed.
    l.walking = None;
    l.owe();
    assert!(!l.settle(2));
}

#[test]
fn a_path_is_made_again_once_the_map_waits() {
    let mut start = routed();
    start.moves = Some(vec![Move {
        points: vec![Some(70)],
        ..first_step()
    }]);
    start.finds = vec![Found {
        at: at(3, 3),
        ..told(0, "A pond.", Gain::default())
    }];
    let mut l = looped(&start);
    tell(&mut l, given(1, 1, FAR, way(3, 1, 1)));
    l.run(1, &[Action::Click(on(3, 3))]).unwrap();
    l.run(2, &[Action::Click(on(3, 3))]).unwrap();
    run(&mut l, 3, 300);
    assert!(l.boxed.is_some());
    // Under the visit's box the engine answers nothing: made at its close.
    l.aim(Some(FAR));
    l.make_path(300);
    assert!(l.path.is_empty());
    l.run(301, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert_eq!(shown(&l), west(3, 1));
    assert!(l.buttons.move_hero);
    // A window closed over the path shown: made again (0x419A48), here a way no longer there.
    let mut l = looped(&routed());
    l.aim(Some(FAR));
    l.path = in_order(at(4, 3), &west(4, 1)).unwrap();
    tell(&mut l, given(1, 0, FAR, None));
    l.run(1, &[]).unwrap();
    assert_eq!(shown(&l), west(4, 1));
    l.path_due();
    l.run(2, &[]).unwrap();
    assert!(l.path.is_empty() && l.goals().is_empty());
    // Without a path shown (Show Route off) there is nothing to make.
    l.aim(Some(FAR));
    l.path_due();
    l.run(3, &[]).unwrap();
    assert_eq!((l.goals(), l.path.len()), (&[(A, FAR)][..], 0));
}

#[test]
fn a_server_s_answer_changes_the_cursor_of_the_mouse_s_own_explored_tile_alone() {
    // The click's way comes with the mouse over a tile not explored.
    let mut l = looped(&routed());
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[Action::Pointer(on(0, 6))]).unwrap();
    tell(&mut l, given(3, 0, FAR, way(4, 1, 2)));
    l.run(3, &[]).unwrap();
    assert_eq!((shown(&l), l.ways_asked()), (west(4, 1), None));
    assert_eq!(l.cursor.frame, l.rules.arrow);
    // With the mouse off the view, on the panel: no cursor of a tile.
    let mut l = looped(&routed());
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[Action::Pointer([700, 300])]).unwrap();
    let cursor = l.cursor.frame;
    tell(&mut l, given(3, 0, FAR, way(4, 1, 2)));
    l.run(3, &[]).unwrap();
    assert_eq!((shown(&l), l.cursor.frame), (west(4, 1), cursor));
    // A server's answer that comes after the hero left the tile it was for: nothing of it shown, the
    // new one's asked in its place.
    let mut start = routed();
    start.host.as_mut().unwrap().reaches.truncate(1);
    start.moves = Some(vec![first_step()]);
    let mut l = looped(&start);
    l.run(1, &[CLICK]).unwrap();
    l.run(2, &[Action::Step(Direction::West)]).unwrap();
    run(&mut l, 3, 300);
    assert_eq!(l.ways_asked().map(|a| a.stand), Some(stand(1)));
    tell(&mut l, given(302, 0, FAR, way(4, 1, 2)));
    run(&mut l, 301, 302);
    assert!(l.path.is_empty() && l.ways_asked().is_some());
}

#[test]
fn a_click_off_the_map_leads_nowhere() {
    let l = looped(&routed());
    assert_eq!(l.walkable([-1, 3, 0]), None);
    assert_eq!(l.walkable([3, 256, 0]), None);
    assert_eq!(l.walkable([0, 3, 0]), Some(FAR));
}

#[test]
fn the_replay_gives_each_loop_the_way_from_its_millisecond_on() {
    let mut start = routed();
    let actions = BTreeMap::from([(5, vec![CLICK])]);
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, actions.clone()).unwrap();
    let arrows = |r: &mut Replay, t| r.at(t).unwrap().drawn.path.len();
    assert_eq!(arrows(&mut replay, 60), 0);
    assert_eq!(replay.ways_asked().map(|a| a.at), Some(1));
    let told = given(40, 0, FAR, way(4, 1, 2));
    replay.add_ways(told.clone());
    // Asked for once: the loop back before the answer asks again, the host is not.
    assert_eq!(replay.ways_asked(), None);
    let ways = replay.ways().clone();
    replay.add_ways(given(41, 0, FAR, None));
    assert_eq!(replay.ways(), &ways);
    assert_eq!((arrows(&mut replay, 39), arrows(&mut replay, 60)), (0, 4));
    assert_eq!(replay.goals(), [(A, FAR)]);
    // The window's headless check plays the same.
    start.host.as_mut().unwrap().ways = replay.ways().clone();
    let mut afresh = Replay::new(rules(Bugs::Fixed), &start, actions).unwrap();
    assert_eq!((arrows(&mut afresh, 39), arrows(&mut afresh, 60)), (0, 4));
}

#[test]
fn a_run_again_from_before_a_walk_sees_the_ways_looked_at_then() {
    // The click's path at 5, its second click's walk at 9, the next stand's ways at 60: of the first
    // one's a trace. The whole view played again from 0, live and by the window's check, is the same.
    let mut start = routed();
    start.moves = Some(vec![day_s_walk(0)]);
    let far = Action::Pointer(on(1, 3));
    let actions = BTreeMap::from([(3, vec![far]), (5, vec![CLICK]), (9, vec![CLICK])]);
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, actions.clone()).unwrap();
    let both = [
        (FAR, (4, 1, 2)),
        (at(1, 3), (4, 1, 2)),
        (at(2, 5), (4, 1, 2)),
    ];
    replay.add_ways(given_all(1, 0, &both));
    let seen = |r: &mut Replay| {
        [4, 6, 40, 700].map(|t| {
            let change = r.at(t).unwrap();
            (change.drawn.path.clone(), change.cursor)
        })
    };
    let before = seen(&mut replay);
    assert!(!before[1].0.is_empty());
    replay.add_ways(given(60, 1, FAR, way(3, 0, 2)));
    assert!(replay.ways().traced(stand(0)) && !replay.ways().traced(stand(1)));
    replay.restart();
    let after = seen(&mut replay);
    assert_eq!(after[..2], before[..2]);
    // (Looks of a trace's stand are kept no more.)
    assert_eq!(
        replay
            .ways()
            .known(9, stand(0))
            .unwrap()
            .unwrap()
            .days(at(2, 5)),
        None
    );
    start.host.as_mut().unwrap().ways = replay.ways().clone();
    let mut afresh = Replay::new(rules(Bugs::Fixed), &start, actions).unwrap();
    assert_eq!(seen(&mut afresh), after);
    // A tile not looked at then: its kind, no question of a stand left behind.
    let mut l = looped(&start);
    l.run(1, &[]).unwrap();
    l.run(2, &[Action::Pointer(on(0, 4))]).unwrap();
    assert_eq!(
        (l.cursor.frame, l.ways_asked()),
        (frame::MOVE + frame::DAY, None)
    );
    l.run(3, &[Action::Click(on(0, 4))]).unwrap();
    assert!(l.path.is_empty() && l.ways_asked().is_none());
}
