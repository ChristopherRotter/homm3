//! The others' walks as they happen, aside in the view a waiting viewer keeps (E24 M8, the third look,
//! design-m8 §8.69): what takes time and what none, the viewer's own input meanwhile, what opens on
//! its screen, and all of it shown again at its own turn's start.

use super::*;

use h3_ui::message::Style;

use super::battles::as_headless;
use super::defends::{attacked_to, network, played_live};
use super::missed::{WALKER, ok, on, replay, seat, steps, to};
use super::turns::laid;
use super::waiting::item;
use crate::popup::{Popup, PopupOf};
use crate::replay::{Change, Replay};
use crate::sound::Cue;
use crate::sound::tests::{sound, tiles};

type Actions = BTreeMap<u32, Vec<Action>>;

/// `ai-walk` in play over a server ([`missed::server`]), the viewer's view over the computer's hero's
/// walk.
fn server() -> (Start, Actions) {
    let (mut start, actions) = missed::server();
    start.view = OVER;
    (start, actions)
}

/// The view over `ai-walk`'s computer's hero's walk, from (6, 26) to (20, 24).
const OVER: ViewAt = ViewAt { x: 3, y: 17, z: 0 };

/// The viewer's hero on `at` in `start`, through its turns.
fn stand(start: &mut Start, at: Pos) {
    let index = start.index.unwrap();
    start.heroes[index].at = at;
    start.hero = start.hero.map(|h| Hero { at, ..h });
    for turn in &mut start.turns {
        turn.heroes.retain(|&(i, _)| i != index);
    }
}

/// `ai-walk`'s computer's hero attacking the waiting viewer's (told at End Turn, 160) after the first
/// of its walk's two moves, five steps of 100 ms each and ten, the viewer's hero near its way; the
/// sounds of a map of one terrain; and the end of its battle, nothing lost or won.
fn attacked() -> (Start, Actions, Defend) {
    let (mut start, actions, end) = network(Some(1));
    start.live = true;
    start.view = OVER;
    stand(&mut start, Pos { x: 12, y: 22, z: 0 });
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    let viewer = start.heroes[start.index.unwrap()].at;
    let walk = &mut start.turns[0].walks[0];
    walk.ends = vec![moved(5), moved(15)];
    walk.defends[0].at = Some(Attacked {
        at: viewer,
        hero: true,
    });
    let lost = Vec::new();
    (start, actions, Defend { lost, ..end })
}

/// `attacked`'s walk with no attack in it, and what an ally's hero comes to.
fn met() -> (Start, Actions, Attacked) {
    let (mut start, actions, _) = attacked();
    let walk = &mut start.turns[0].walks[0];
    let on = walk.defends[0].at.unwrap();
    walk.defends.clear();
    (start, actions, on)
}

/// A move's end after `after` steps.
fn moved(after: usize) -> End {
    End {
        after,
        ..End::default()
    }
}

/// `start` with its first turn alone, still open, its walks as they are.
fn open(start: &Start) -> Start {
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    open
}

/// `start`'s first turn alone, open, its walk told to its first move's end (five steps).
fn half(start: &Start) -> Start {
    let mut half = open(start);
    let walk = &mut half.turns[0].walks[0];
    walk.steps.truncate(5);
    walk.ends.truncate(1);
    walk.defends.truncate(1);
    half
}

/// The tile `ai-walk`'s computer's hero stands on after `n` steps.
fn after(start: &Start, n: usize) -> Pos {
    steps(start)[n - 1].at
}

/// The spans of `shown`, a change a millisecond, that `shows` picks: each its first and last.
fn spans(shown: &[Change], shows: impl Fn(&Draw) -> bool) -> Vec<[usize; 2]> {
    let mut spans: Vec<[usize; 2]> = Vec::new();
    for (t, _) in shown.iter().enumerate().filter(|(_, c)| shows(&c.drawn)) {
        match spans.last_mut().filter(|ms| ms[1] + 1 == t) {
            Some(ms) => ms[1] = t,
            None => spans.push([t, t]),
        }
    }
    spans
}

/// `l` run on from the millisecond after its last to `until`.
fn on_to(l: &mut Loop, actions: &Actions, until: u32) {
    on(l, actions, l.now + 1, until);
}

/// What the view of `l` draws of a walk, wherever.
fn walker(l: &Loop) -> ([i32; 2], Option<Hero>, Option<[u32; 2]>) {
    let d = l.drawn();
    (d.offset, d.hero, d.lifted)
}

#[test]
fn a_walk_in_the_view_shows_as_it_happens_and_the_view_stands() {
    let (whole, actions) = server();
    // Its own machine's, from where the hero stood: the same steps, turns and frames.
    let mut alone = whole.clone();
    alone.host = Some(Hosted::default());
    let mut theirs = to(&alone, &actions, 159);
    let mut l = to(&open(&whole), &actions, 159);
    let view = l.view;
    for t in 160..1660 {
        on(&mut theirs, &actions, t, t);
        on(&mut l, &actions, t, t);
        assert_eq!(walker(&l), walker(&theirs), "{t} ms");
        let d = l.drawn();
        assert!(d.aside && !d.replaying && d.waiting && l.cursor().shown);
        assert_eq!((d.view, l.view), (view, view));
        assert!(!l.idle() && !l.settled(t));
    }
    // In its stride where its next step may come yet, then on its tile, the map settled; no step's
    // sound.
    on_to(&mut l, &actions, 1859);
    assert!(l.drawn().aside && l.drawn().offset == [0, 0] && !l.settled(1859));
    assert_ne!(l.drawn().lifted.unwrap()[0], l.group(1));
    on_to(&mut l, &actions, 1860);
    let d = l.drawn();
    assert!(!d.aside && d.lifted.is_none() && d.offset == [0, 0]);
    assert_eq!(d.heroes[WALKER].at, after(&whole, 15));
    assert!(l.idle() && l.settled(1860));
    let step = |c: &Cue| matches!(c, Cue::Effect { name, .. } if name.starts_with("horse"));
    assert!(!l.take_cues().iter().any(|(_, c)| step(c)));
    // The viewer's own turn told at 700, in the walk's sixth step: the step to its end, the rest at
    // once, then all of it again from where the hero stood; live as its headless check.
    let grafts = [(700, whole.turns.clone())];
    let (shown, given, given_actions) =
        played_live(open(&whole), actions.clone(), (&[], &grafts), 4000);
    assert!(as_headless(&shown, &given, &given_actions));
    assert_eq!(spans(&shown, |d| d.aside), [[160, 759]]);
    assert_eq!(spans(&shown, |d| d.replaying), [[760, 2259]]);
    assert_eq!(
        shown[760].drawn.heroes[WALKER].at,
        to(&whole, &actions, 159).heroes[WALKER].at
    );
}

#[test]
fn at_enemy_speed_four_each_step_s_one_draw_stands() {
    let (mut start, actions) = server();
    start.computer.speed = 4;
    let l = to(&open(&start), &actions, 160 + 15 * 20 - 1);
    assert!(l.drawn().aside && l.ai_step.is_some());
    let mut l = to(&open(&start), &actions, 160 + 15 * 20 + 200);
    assert!(!l.drawn().aside && l.settled(660));
    assert!(l.take_held().is_empty());
}

#[test]
fn the_viewer_s_own_input_goes_on_under_a_walk() {
    let (start, actions) = server();
    let start = open(&start);
    let mut l = to(&start, &actions, 300);
    let frames = l.drawn().frames;
    let view = l.view;
    // The view scrolled by Ctrl and a direction, by the pointer at the edge, on the minimap, below
    // ground and back: the walker walks on where it is, the objects step.
    l.run(301, &[Action::Scroll(Direction::East)]).unwrap();
    assert!(l.view.x > view.x && l.drawn().aside && l.drawn().view == l.view);
    l.run(302, &[Action::Pointer([799, 300])]).unwrap();
    on_to(&mut l, &actions, 700);
    assert!(l.view.x > view.x + 1 && l.drawn().frames > frames);
    let at = item(&l, panels::id::MINIMAP);
    l.run(701, &[Action::Pointer([300, 300]), Action::Press(at)])
        .unwrap();
    assert!(l.dragging.is_some() && l.view != view);
    let step = l.ai_step;
    on_to(&mut l, &actions, 799);
    assert_ne!(l.ai_step, step);
    l.run(800, &[Action::Release(at)]).unwrap();
    assert!(l.dragging.is_none());
    // No key and no click ends it; a line typed takes its keys, a button's press shows.
    let mut l = to(&start, &actions, 300);
    let kingdom = item(&l, panels::id::KINGDOM);
    l.run(
        301,
        &[
            Action::Click([300, 300]),
            Action::Step(Direction::East),
            Action::Tab,
            Action::Text('g'),
            Action::Down,
            Action::Press(kingdom),
        ],
    )
    .unwrap();
    assert!(l.ai_step.is_some() && l.drawn().aside && l.chatting());
    assert_eq!(l.drawn().pressed, [panels::id::KINGDOM]);
    on_to(&mut l, &actions, 1659);
    assert!(l.drawn().aside);
    on_to(&mut l, &actions, 1860);
    assert_eq!(l.drawn().heroes[WALKER].at, after(&start, 15));
}

#[test]
fn a_walk_off_the_view_or_not_seen_takes_no_time() {
    let (seen, actions) = server();
    let seen = open(&seen);
    // Under Blackout Computer ("don't show"); steps out of the viewer's sight; a view elsewhere, above
    // ground and below.
    let mut dark = seen.clone();
    dark.computer.blackout = true;
    let mut unseen = seen.clone();
    let walk = &mut unseen.turns[0].walks[0];
    walk.unseen = (0..walk.steps.len()).collect();
    for start in [&dark, &unseen] {
        let l = to(start, &actions, 160);
        assert!(!l.drawn().aside && l.settled(160));
        assert_eq!(l.drawn().heroes[WALKER].at, after(&seen, 15));
    }
    for z in [0, 1] {
        let mut l = to(&seen, &actions, 159);
        l.view = ViewAt {
            x: l.view.x + 40 * i32::from(z == 0),
            z,
            ..l.view
        };
        on_to(&mut l, &actions, 160);
        assert!(!l.drawn().aside && l.settled(160));
        assert_eq!(l.drawn().heroes[WALKER].at, after(&seen, 15));
    }
    // A view gone from it in the walk: the step to its end, the rest at once.
    let mut l = to(&seen, &actions, 340);
    l.view.x += 40;
    on_to(&mut l, &actions, 359);
    assert!(l.drawn().aside);
    on_to(&mut l, &actions, 360);
    assert!(!l.drawn().aside && l.settled(360));
}

#[test]
fn no_time_passes_for_a_walk_under_a_box_or_a_screen_of_the_host_s() {
    let (start, actions) = server();
    let start = open(&start);
    let end = after(&start, 15);
    // A box opened in the walk's second step: the walker stands in it; at its close all told so far
    // at once.
    let mut l = to(&start, &actions, 300);
    l.open_box(laid("A box.", Style::Ok), Told::Plain);
    on_to(&mut l, &actions, 2000);
    assert!(l.drawn().aside && l.boxed());
    l.run(2001, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(2002, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    on_to(&mut l, &actions, 2003);
    assert!(!l.boxed() && !l.drawn().aside && l.settled(2003));
    assert_eq!(l.drawn().heroes[WALKER].at, end);
    // The walk's rest told under a screen of the host's (its graft laid at once), and shown without
    // one.
    let whole = [start.turns[0].clone()];
    for under in [true, false] {
        let mut replay =
            Replay::new(rules(Bugs::Original), &half(&start), actions.clone()).unwrap();
        assert!(replay.at(859).unwrap().drawn.aside && !replay.at(860).unwrap().drawn.aside);
        if under {
            assert_eq!(replay.overtake(900), [900]);
        }
        replay.grow_turns(900, &whole);
        let c = replay.at(900).unwrap();
        assert_eq!((c.drawn.aside, replay.settled(900)), (!under, Ok(under)));
        let at = after(&start, if under { 15 } else { 6 });
        assert_eq!(replay.heroes()[WALKER].at, at);
    }
}

#[test]
fn the_walks_never_fall_far_behind() {
    // Moves of a second each, told each 200 ms: those that begin within three seconds of their telling
    // show whole; then everything told so far at once, and the next told shows again.
    let (mut start, actions) = server();
    let walk = start.turns[0].walks[0].clone();
    let there: Vec<Hero> = walk.steps[..10].to_vec();
    let turns = |n: usize| {
        let mut next = start.turns[0].clone();
        next.open = true;
        next.walks = vec![Steps {
            steps: (0..n).flat_map(|_| there.clone()).collect(),
            ends: (1..=n).map(|k| moved(10 * k)).collect(),
            ..walk.clone()
        }];
        vec![next]
    };
    let mut told: Vec<(u32, Vec<NextTurn>)> = (2..=8)
        .map(|n: usize| (200 * u32::try_from(n).unwrap(), turns(n)))
        .collect();
    told.push((6000, turns(9)));
    start.turns = turns(1);
    let (shown, given, actions) = played_live(start, actions, (&[], &told), 8000);
    assert!(as_headless(&shown, &given, &actions));
    // The fifth, told at 1000, begins at 4160, 3160 ms after: it and the three after it at once.
    assert_eq!(spans(&shown, |d| d.aside), [[160, 4159], [6000, 7199]]);
}

#[test]
fn what_the_others_change_comes_at_its_moment() {
    // A flag and a boat after the fifth step; an object taken from beside, where the walk ends: it
    // fades there while the view may move.
    let (mut start, actions) = server();
    let boat = LiveBoat {
        at: Pos { x: 2, y: 30, z: 0 },
        kind: 1,
        facing: Facing::ALL[0],
    };
    let walk = &mut start.turns[0].walks[0];
    walk.ends = vec![
        End {
            flags: vec![(3, 1)],
            boats: vec![boat],
            ..moved(5)
        },
        End {
            taken: vec![(Pos { x: 21, y: 24, z: 0 }, 0, Fade::Pickup)],
            seen: true,
            ..moved(15)
        },
    ];
    let start = open(&start);
    let mut l = to(&start, &actions, 659);
    assert!(l.drawn().owners.is_empty() && !l.drawn().boats.empty.contains(&boat));
    on_to(&mut l, &actions, 660);
    let d = l.drawn();
    assert!(d.aside && d.minimap.owners.contains(&(3, Some(1))));
    assert!(d.owners.contains(&(3, Some(1))) && d.boats.empty.contains(&boat));
    on_to(&mut l, &actions, 1659);
    assert!(l.drawn().gone.is_empty() && l.drawn().fading.is_none());
    on_to(&mut l, &actions, 1660);
    let d = l.drawn().clone();
    let fading = d.fading.clone().unwrap();
    assert_eq!((&fading.objects[..], fading.step), (&[0][..], 0));
    assert!(d.gone.contains(&0) && d.dissolve.is_none() && l.cursor().shown);
    // As a dissolve: the picture before with the object, the draw without.
    let faded = d.faded().unwrap();
    let dissolve = faded.dissolve.clone().unwrap();
    assert!(!dissolve.before.gone.contains(&0) && dissolve.before.fading.is_none());
    assert!(faded.gone.contains(&0) && faded.fading.is_none());
    assert_eq!((dissolve.rect, dissolve.step), (fading.rect, 0));
    assert!(dissolve.before.faded().is_none());
    // Its box goes with the map as the view scrolls; a step each 65 ms, eight of them.
    l.run(1661, &[Action::Scroll(Direction::East)]).unwrap();
    let moved = l.drawn().fading.clone().unwrap();
    assert_eq!(moved.rect[0], fading.rect[0] - 64);
    on_to(&mut l, &actions, 1660 + 65);
    assert_eq!(l.drawn().fading.as_ref().unwrap().step, 1);
    let mut away = l.clone();
    away.view.x += 40;
    away.draw(1725);
    assert!(away.drawn().fading.is_none());
    on_to(&mut away, &actions, 1726);
    assert!(away.fading.is_some());
    on_to(&mut l, &actions, 1660 + 8 * 65 - 1);
    assert_eq!(l.drawn().fading.as_ref().unwrap().step, 7);
    assert!(!l.settled(l.now));
    on_to(&mut l, &actions, 1660 + 8 * 65);
    assert!(l.drawn().fading.is_none() && l.settled(l.now));
    // The viewer's own turn told in the fade: nothing of it left. No pickup's sound.
    let mut l = to(&start, &actions, 1700);
    l.laid_until(1700);
    on_to(&mut l, &actions, 1701);
    assert!(l.drawn().fading.is_none() && l.settled(1701));
    let picked = |c: &Cue| matches!(c, Cue::Effect { name, .. } if name.starts_with("pickup"));
    assert!(!l.take_cues().iter().any(|(_, c)| picked(c)));
    // Out of the view gone at once.
    let mut l = to(&start, &actions, 1659);
    l.view.x += 40;
    on_to(&mut l, &actions, 1660);
    assert!(l.drawn().fading.is_none() && l.drawn().gone.contains(&0));
}

#[test]
fn a_hero_beaten_in_another_s_battle_fades_where_it_stood() {
    // The walker itself, then another player's hero beside its way; both again at the viewer's turn.
    let (mut start, actions) = server();
    stand(&mut start, Pos { x: 12, y: 22, z: 0 });
    let turns = start.turns.clone();
    for lost in [WALKER, 0] {
        start.turns = turns.clone();
        start.turns[0].walks[0].steps.truncate(5);
        start.turns[0].walks[0].ends = vec![End {
            lost: vec![lost],
            ..moved(5)
        }];
        start.turns.iter_mut().for_each(|n| n.heroes.clear());
        let grafts = [(2000, start.turns.clone())];
        let (shown, given, given_actions) =
            played_live(open(&start), actions.clone(), (&[], &grafts), 5000);
        assert!(as_headless(&shown, &given, &given_actions));
        let fades = |d: &Draw| d.fading.as_ref().is_some_and(|f| f.heroes == [lost]);
        assert_eq!(spans(&shown, fades), [[660, 1179], [2500, 3019]], "{lost}");
        assert_eq!(shown[1500].drawn.left, [lost]);
        // (As a dissolve: the picture before with the hero.)
        let faded = shown[700].drawn.faded().unwrap();
        assert_eq!(faded.left, [lost]);
        assert!(faded.dissolve.unwrap().before.left.is_empty());
        assert!(shown[2100].drawn.left.is_empty() && shown[2100].drawn.replaying);
        assert_eq!(shown[4000].drawn.left, [lost]);
    }
}

#[test]
fn the_host_s_replay_fades_a_beaten_hero_in_a_game_of_several_humans_alone() {
    // E24 L8b: the loop of the others' turns alone, over a view that began after them, shows them as
    // the button over a view's own turns does: a server's or a hot seat's as at the turn's start.
    let (mut start, _) = server();
    stand(&mut start, Pos { x: 12, y: 22, z: 0 });
    let walk = &mut start.turns[0].walks[0];
    walk.steps.truncate(5);
    walk.ends = vec![End {
        lost: vec![0],
        ..moved(5)
    }];
    start.turns.iter_mut().for_each(|n| n.heroes.clear());
    for humans in [true, false] {
        start.host = Some(Hosted {
            again: true,
            humans,
            ..Hosted::default()
        });
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        let mut faded = 0;
        while l.drawn().replaying {
            assert!(l.now < 5000, "never over");
            faded += usize::from(l.drawn().fading.is_some());
            let next = l.now + 1;
            on_to(&mut l, &Actions::new(), next);
        }
        assert_eq!(faded, if humans { 8 * 65 } else { 0 });
        assert_eq!(l.drawn().left, [0]);
    }
}

#[test]
fn a_boat_is_boarded_and_left_with_the_step() {
    let (mut start, actions) = server();
    let tiles = steps(&start);
    let boat = |at: Pos| LiveBoat {
        at,
        kind: 1,
        facing: Facing::ALL[0],
    };
    start.boats.sailed = vec![None; start.heroes.len()];
    start.boats.empty.push(boat(tiles[1].at));
    start.turns[0].walks[0].sea = vec![(1, Sea::Board(1)), (3, Sea::Land(boat(tiles[2].at)))];
    let start = open(&start);
    let sailed = Some(Boat { kind: 1, colour: 1 });
    let mut l = to(&start, &actions, 160);
    for (t, boats, empty) in [
        (359, None, tiles[1].at),
        (360, sailed, tiles[1].at),
        (459, sailed, tiles[1].at),
        (460, None, tiles[2].at),
    ] {
        on_to(&mut l, &actions, t);
        assert!(l.dissolving.is_none() && l.drawn().aside && !l.drawn().hidden);
        let here = l.drawn().boats.empty.iter().any(|b| b.at == empty);
        assert_eq!(
            (l.drawn().boats.sailed[WALKER], here),
            (boats, t != 360 && t != 459)
        );
    }
}

#[test]
fn an_attack_on_the_viewer_comes_as_its_walk_ends_and_its_turn_shows_it_whole() {
    // The viewer's hero beaten, or the attacker, whose walk ends there.
    for beaten in [0, WALKER] {
        let (mut start, actions, mut end) = attacked();
        let fought = after(&start, 5);
        end.lost = vec![start.heroes[0].at];
        end.flags = vec![(3, 1)];
        if beaten == WALKER {
            let walk = &mut start.turns[0].walks[0];
            walk.steps.truncate(5);
            walk.ends.truncate(1);
            end.lost = vec![fought];
        }
        let whole = start.turns.clone();
        let grafts = [(4000, whole.clone())];
        let (shown, given, given_actions) =
            played_live(open(&start), actions.clone(), (&[end], &grafts), 9000);
        assert!(as_headless(&shown, &given, &given_actions));
        // The walk aside to the attacker's last step, nothing shown again; then the window called, the
        // viewer's hero selected and in the middle, the battle's switch.
        let aside = spans(&shown, |d| d.aside);
        assert_eq!(aside[0], [160, 659]);
        let mut l = to(&given, &given_actions, 659);
        assert!(l.called().is_none() && l.switching.is_none());
        on_to(&mut l, &given_actions, 660);
        assert!(l.switching.is_some() && l.drawn().waiting);
        assert_eq!(l.called(), Some((660, 9)));
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
        assert_eq!(l.view, l.centred(l.heroes[0].at));
        assert_eq!((l.player, l.heroes[WALKER].at), (1, fought));
        // At the viewer's own turn the map as its End Turn left it, the walk, the flag and the beaten
        // hero's fade at the battle's place, the rest of the walk; no second battle.
        let again = spans(&shown, |d| d.replaying);
        assert_eq!(again.len(), 1, "{again:?}");
        let [from, till] = again[0];
        assert_eq!(from, 4000);
        assert!(shown[from].drawn.left.is_empty() && shown[from].drawn.owners.is_empty());
        let fades = |d: &Draw| d.fading.as_ref().is_some_and(|f| f.heroes == [beaten]);
        assert_eq!(spans(&shown, fades), [[4500, 5019]]);
        assert!(shown[4499].drawn.owners.is_empty());
        assert!(shown[4500].drawn.owners.contains(&(3, Some(1))));
        assert_eq!(shown[4500].drawn.minimap.owners.len(), 1);
        assert_eq!(shown[4500].drawn.left, [beaten]);
        assert_eq!(till, if beaten == WALKER { 5019 } else { 6019 });
        let last = attacked_to(&given, &given_actions, 9000);
        assert_eq!((last.battles().len(), last.next_turn), (1, 2));
        assert_eq!(last.left, [beaten]);
    }
}

#[test]
fn a_battle_s_place_out_of_the_view_shown_again_is_gone_to() {
    // No step of the attacker's in sight: the battle's loss alone shows at the viewer's turn, there;
    // with nothing lost the turn at once.
    let (mut start, actions, end) = attacked();
    let there = start.heroes[0].at;
    start.turns[0].walks[0].unseen = (0..15).collect();
    let lost = Defend {
        lost: vec![there],
        ..end.clone()
    };
    for (end, shows) in [(lost, true), (end, false)] {
        let (shown, given, given_actions) =
            played_live(start.clone(), actions.clone(), (&[end], &[]), 4000);
        assert!(as_headless(&shown, &given, &given_actions));
        let again = spans(&shown, |d| d.replaying);
        assert_eq!(again.len(), usize::from(shows));
        let Some([from, till]) = again.first().copied() else {
            continue;
        };
        assert_eq!(till - from, 8 * 65 - 1);
        assert!(shown[from].drawn.fading.is_some());
    }
    // The view elsewhere as the walks begin again.
    let mut l = to(&start, &actions, 159);
    let defend = Defend {
        lost: vec![there],
        ..start.turns[0].walks[0].defends[0].clone()
    };
    l.view.x += 40;
    l.fought_again(159, &defend);
    assert_eq!(l.view, l.centred(there));
    assert_eq!(l.left, [0]);
}

#[test]
fn a_key_or_a_button_down_lays_what_is_left_of_the_walks_to_an_attack() {
    let (start, actions, _) = attacked();
    let start = open(&start);
    let point = [300, 300];
    for given in [
        Action::Press(point),
        Action::Click(point),
        Action::RightPress,
        Action::Key(Hotkey::EndTurn),
        Action::BoxKey(Key::Cancel),
        Action::Tab,
        Action::Down,
    ] {
        let mut l = to(&start, &actions, 300);
        // Anything else is the viewer's own.
        l.run(301, &[Action::Pointer(point), Action::Up]).unwrap();
        assert!(l.drawn().aside && l.pointer == point);
        l.run(302, &[given, Action::Key(Hotkey::Sleep)]).unwrap();
        on_to(&mut l, &actions, 303);
        assert!(l.switching.is_some() && !l.drawn().aside, "{given:?}");
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
        assert_eq!(l.heroes[WALKER].at, after(&start, 5));
        assert!(!l.boxed() && l.edit.is_none() && l.turns_asked().is_none());
        assert!(l.drawn().pressed.is_empty());
        on_to(&mut l, &actions, 553);
        assert_eq!(l.battles(), [(553, 9)]);
    }
    // The window's keys know of it from its replay.
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions.clone()).unwrap();
    replay.at(300).unwrap();
    assert!(replay.leads());
    // A line being typed, begun before the attack was told, keeps its keys.
    let mut quiet = half(&start);
    quiet.turns[0].walks[0].defends.clear();
    let mut l = to(&quiet, &actions, 200);
    l.run(201, &[Action::Tab, Action::Text('g')]).unwrap();
    l.grow_turns(300, &start.turns);
    on_to(&mut l, &actions, 300);
    l.run(301, &[Action::Text('g'), Action::Key(Hotkey::Sleep)])
        .unwrap();
    on_to(&mut l, &actions, 310);
    assert!(l.drawn().aside && l.chatting());
    l.run(311, &[Action::Click(point)]).unwrap();
    on_to(&mut l, &actions, 312);
    assert!(l.switching.is_some() && l.chatting());
}

#[test]
fn an_attack_told_in_a_later_player_s_turn_is_led_to_by_every_walk_before_it() {
    // The first player's walk with nothing in it, then a second's whose hero attacks; grafted on in one
    // or as they come.
    let (mut start, actions, end) = attacked();
    let mut other = start.turns[0].clone();
    other.turn.player = 2;
    other.heroes.clear();
    other.walks[0].steps.truncate(5);
    other.walks[0].ends.truncate(1);
    start.turns[0].walks[0].defends.clear();
    start.turns[0].walks[0].ends.truncate(1);
    start.turns[0].walks[0].steps.truncate(5);
    start.turns.truncate(1);
    start.turns.push(other);
    start.turns[1].open = true;
    let l = to(&start, &actions, 200);
    assert!(l.opens_next(200));
    let mut grafted = open(&start);
    grafted.turns[0].walks[0].defends.clear();
    let grafts = [(400, start.turns.clone())];
    let (shown, given, given_actions) = played_live(
        grafted,
        actions.clone(),
        (core::slice::from_ref(&end), &grafts),
        3000,
    );
    assert!(as_headless(&shown, &given, &given_actions));
    assert_eq!(spans(&shown, |d| d.aside), [[160, 1159]]);
    // A loop started with all of it knows of the attack once it was told.
    let l = to(&given, &given_actions, 399);
    assert!(l.drawn().aside && !l.opens_next(399));
    let mut l = to(&given, &given_actions, 401);
    assert!(l.opens_next(401));
    l.run(402, &[Action::Down]).unwrap();
    on_to(&mut l, &given_actions, 403);
    assert_eq!(l.called(), Some((403, 9)));
    // Told in a graft on the second's own turn, with its walk or after it: not known before it either.
    for walks in [0, 1] {
        let mut open_second = start.clone();
        open_second.turns[1].walks.truncate(walks);
        let own = open_second.turns[1].walks.iter_mut();
        own.for_each(|w| w.defends.clear());
        let mut l = to(&open_second, &actions, 200);
        l.grow_turns(300, &start.turns[1..]);
        assert!(!l.opens_next(200) && l.opens_next(300));
    }
    // Closed turns with none after them (a recording's): the walk shows, to nothing.
    let mut last = start;
    last.turns.truncate(1);
    last.turns[0].open = false;
    let l = to(&last, &actions, 200);
    assert!(l.drawn().aside && !l.opens_next(200));
}

#[test]
fn a_viewer_attacked_twice_sees_each_walk_once_as_it_happens_and_all_of_them_at_its_turn() {
    // The attacker attacks again at its walk's end.
    let (mut start, actions, end) = attacked();
    let second = Defend {
        battle: 10,
        moves: Some(2),
        ..start.turns[0].walks[0].defends[0].clone()
    };
    start.turns[0].walks[0].defends.push(second);
    let whole = start.turns.clone();
    let lost = Defend {
        battle: 10,
        lost: vec![start.heroes[0].at],
        ..end.clone()
    };
    // What came while the first battle showed is laid at once after it; told after it, it shows.
    for (told, aside) in [(600, 1), (2000, 2)] {
        let grafts = [
            (
                told,
                vec![{
                    let mut open = whole[0].clone();
                    open.open = true;
                    open
                }],
            ),
            (7000, whole.clone()),
        ];
        let ends = [end.clone(), lost.clone()];
        let (shown, given, given_actions) =
            played_live(half(&start), actions.clone(), (&ends, &grafts), 12_000);
        assert!(as_headless(&shown, &given, &given_actions), "{told}");
        assert_eq!(spans(&shown, |d| d.aside).len(), aside, "{told}");
        let l = attacked_to(&given, &given_actions, 12_000);
        let fought: Vec<u32> = l.battles().iter().map(|&(_, n)| n).collect();
        assert_eq!(fought, [9, 10]);
        assert!(l.next_turn == 2 && l.missed.is_none());
        // One replay: fifteen steps and the second battle's fade.
        assert_eq!(
            spans(&shown, |d| d.replaying),
            [[7000, 7000 + 1500 + 520 - 1]]
        );
    }
}

#[test]
fn a_hot_seat_s_attack_comes_at_once_after_its_box() {
    // Red's view set up again from its last turn (its box's OK at 102), `ai-walk`'s computer attacking
    // Red's hero: its box, its OK at 202, the battle at the cover's sound's end (3 s); without a sound
    // at once.
    let mut start = seat();
    let marker = network(Some(1)).0.turns[0].walks[0].defends[0].clone();
    let walk = &mut start.turns[1].walks[0];
    walk.ends = vec![moved(5), moved(15)];
    walk.defends = vec![Defend {
        told: Some(laid("Red's Hero is under attack!", Style::Ok)),
        ..marker
    }];
    let mut actions = ok();
    actions.insert(201, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(202, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = to(&start, &actions, 201);
    assert!(l.boxed() && l.drawn().cover.is_some() && l.missed.is_some());
    let mut l = to(&start, &actions, 202);
    assert!(!l.drawn().replaying && !l.boxed() && l.switching.is_none());
    let sound_s_end = 102 + 3_000;
    on_to(&mut l, &actions, sound_s_end - 1);
    assert!(l.switching.is_none());
    on_to(&mut l, &actions, sound_s_end);
    assert!(l.switching.is_some());
    start.seat.as_mut().unwrap().sample = None;
    let l = to(&start, &actions, 202);
    assert!(l.switching.is_some());
}

/// What a host tells a live view at its milliseconds: turns grafted on, its words before it opens
/// something.
type Words<'a> = (&'a [(u32, Vec<NextTurn>)], &'a [(u32, Option<Attacked>)]);

/// `start`'s view live from 0 to `until`: `turns` grafted on and the host's words at their milliseconds;
/// each millisecond's change and the start with the host's facts.
fn live(
    start: &Start,
    actions: &Actions,
    (grafts, words): Words<'_>,
    until: u32,
) -> (Vec<Change>, Start, Replay) {
    let mut given = start.clone();
    let mut replay = Replay::new(rules(Bugs::Original), start, actions.clone()).unwrap();
    let mut shown = Vec::new();
    for t in 0..=until {
        for (at, turns) in grafts.iter().filter(|(at, _)| *at == t) {
            let known = given.turns.len() - 1;
            replay.grow_turns(*at, &turns[known..]);
            given.turns.truncate(known);
            given.turns.extend_from_slice(&turns[known..]);
            given.host.as_mut().unwrap().grafts = replay.grafts().clone();
        }
        for &(at, on) in words.iter().filter(|(at, _)| *at == t) {
            let walks = replay.show_walks(at, on);
            given.host.as_mut().unwrap().walks.push(walks);
        }
        shown.push(replay.at(t).unwrap());
    }
    (shown, given, replay)
}

#[test]
fn an_ally_s_meeting_waits_for_its_walk_and_what_was_told_after_it_for_the_meeting() {
    // The ally's hero's five steps told at End Turn (160), its meeting at 200; the rest of its walk told
    // while the first shows, or once the exchange is over; the viewer's turn at 3000.
    let (start, actions, on) = met();
    for told in [400, 1200] {
        let grafts = [(told, open(&start).turns), (3000, start.turns.clone())];
        let words = [(200, Some(on))];
        let (shown, given, mut replay) = live(&half(&start), &actions, (&grafts, &words), 5000);
        assert!(as_headless(&shown, &given, &actions), "{told}");
        let on_from = if told == 400 { 662 } else { 1200 };
        assert_eq!(
            spans(&shown, |d| d.aside),
            [[160, 659], [on_from, on_from + 1199]]
        );
        assert_eq!(replay.settled(5000), Ok(true));
        // The walk over, the viewer's hero selected and in the middle; no window called.
        let mut l = to(&given, &actions, 660);
        assert!(!l.drawn().aside && l.drawn().waiting && l.called().is_none());
        assert_eq!(l.kingdom.selected, Selected::None);
        on_to(&mut l, &actions, 661);
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
        assert_eq!(l.view, l.centred(l.heroes[0].at));
        assert_eq!((l.player, l.heroes[WALKER].at), (1, after(&start, 5)));
        // The whole of it at the viewer's own turn.
        assert_eq!(spans(&shown, |d| d.replaying), [[3000, 4499]]);
        let last = to(&given, &actions, 5000);
        assert!(last.next_turn == 2 && last.missed.is_none() && !last.drawn().waiting);
        assert_eq!(last.heroes[WALKER].at, after(&start, 15));
    }
}

#[test]
fn a_key_lays_the_walk_to_the_exchange_and_none_to_show_opens_it_at_once() {
    let (start, actions, on) = met();
    let mut open = half(&start);
    let word = |start: &Start| {
        let mut l = to(start, &actions, 199);
        l.show_walks(HostWalks {
            at: 200,
            after: 2,
            on: Some(on),
        });
        assert!(!l.settled(200));
        l
    };
    let mut l = word(&open);
    on_to(&mut l, &actions, 300);
    assert!(l.drawn().aside && !l.settled(300));
    l.run(301, &[Action::Down, Action::Key(Hotkey::EndTurn)])
        .unwrap();
    on_to(&mut l, &actions, 303);
    assert!(!l.drawn().aside && l.settled(303) && l.turns_asked().is_none());
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    // Under Blackout Computer at once, the hero selected all the same.
    open.computer.blackout = true;
    let mut l = word(&open);
    on_to(&mut l, &actions, 200);
    assert!(l.settled(200));
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
}

#[test]
fn a_battle_told_after_an_exchange_comes_after_it() {
    // The exchange over before its walk is, the other's turn goes on to an attack on the viewer: its
    // walk from the meeting on, then the battle.
    let (start, actions, on) = met();
    let mut attack = start.clone();
    let walk = &mut attack.turns[0].walks[0];
    walk.defends = vec![Defend {
        moves: Some(2),
        ..attacked().0.turns[0].walks[0].defends[0].clone()
    }];
    let grafts = [(400, attack.turns.clone())];
    let words = [(200, Some(on))];
    let (shown, given, replay) = live(&half(&start), &actions, (&grafts, &words), 2200);
    assert!(as_headless(&shown, &given, &actions));
    // (The view on the viewer's hero from 661 on: the rest of the walk where it lies in it.)
    let aside = spans(&shown, |d| d.aside);
    assert_eq!(aside[0], [160, 659]);
    let last = aside.last().map_or(0, |ms| ms[1]);
    let called = replay.called().unwrap();
    assert!(called.0 >= u32::try_from(last).unwrap() && called.1 == 9);
}

#[test]
fn a_box_of_the_host_s_waits_for_the_walk_told_before_it() {
    // The viewer's end by another's move: the walk, the map as it stands where the viewer has it, the
    // box; and a box alone, of which what was told after it waits.
    let (start, actions, _) = met();
    let said = HostBox {
        at: 200,
        after: 2,
        dialog: laid("You are out.", Style::Ok),
        ms: None,
        adds: [0; 7],
        own: false,
    };
    for word in [true, false] {
        let mut l = to(&half(&start), &actions, 199);
        let view = l.view;
        if word {
            l.show_walks(HostWalks {
                at: 200,
                after: 2,
                on: None,
            });
        }
        l.say_box(said.clone());
        l.grow_turns(400, &open(&start).turns);
        on_to(&mut l, &actions, 659);
        assert!(l.drawn().aside && !l.boxed() && l.opens_next(659) == word);
        on_to(&mut l, &actions, 662);
        assert!(l.boxed() && !l.drawn().aside && !l.settled(662));
        assert_eq!((l.view, l.heroes[WALKER].at), (view, after(&start, 5)));
    }
}

#[test]
fn the_map_stands_still_under_the_exchange_screen() {
    // The host's own dialog, which no input asked: the objects and the other's turn wait for its
    // close, live as in the window's check; told before the dialog, nothing is held.
    let (start, actions, on) = met();
    let open = half(&start);
    let mut given = open.clone();
    let mut replay = Replay::new(rules(Bugs::Original), &open, actions.clone()).unwrap();
    let mut shown: Vec<Change> = (0..400).map(|t| replay.at(t).unwrap()).collect();
    let walks = replay.show_walks(400, Some(on));
    given.host.as_mut().unwrap().walks.push(walks);
    shown.extend((400..1000).map(|t| replay.at(t).unwrap()));
    assert_eq!(replay.settled(999), Ok(true));
    replay.open_dialog(1000);
    assert_eq!(
        (replay.settled(999), replay.settled(1000)),
        (Ok(true), Ok(false))
    );
    assert_eq!(replay.dialog_asked(), Some(1000));
    shown.extend((1000..2000).map(|t| replay.at(t).unwrap()));
    let frames = |c: &Change| c.drawn.frames;
    assert_eq!(frames(&shown[1001]), frames(&shown[1999]));
    let closing = Closing {
        at: 2000,
        point: [400, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    let host = given.host.as_mut().unwrap();
    host.closed.push(1000);
    host.closes.push((1000, closing.clone()));
    replay.close_dialog(1000, Some(closing));
    shown.extend((2000..2500).map(|t| replay.at(t).unwrap()));
    assert!(frames(&shown[2499]) > frames(&shown[1999]));
    assert!(replay.dialog_asked().is_none() && replay.settled(2499) == Ok(true));
    assert!(as_headless(&shown, &given, &actions));
}

#[test]
fn a_walk_told_step_by_step_goes_on_in_its_stride() {
    // E24's last task, L7: each step a command of its own, told as its owner takes it: here a little
    // late, a little early, then after a pause. The hero never stands between steps that come within
    // [`aside::STRIDE_MS`]; live as its headless check, which knows every step from its start.
    let (start, actions) = server();
    let whole = start.turns[0].walks[0].clone();
    let told = |n: usize| {
        let mut turn = open(&start).turns;
        turn[0].walks[0] = Steps {
            steps: whole.steps[..n].to_vec(),
            ends: (1..=n).map(moved).collect(),
            ..whole.clone()
        };
        turn
    };
    let mut first = start.clone();
    first.turns = told(1);
    let grafts: Vec<_> = [(300, 2), (380, 3), (900, 4)]
        .map(|(t, n)| (t, told(n)))
        .to_vec();
    let (shown, given, given_actions) = played_live(first, actions, (&[], &grafts), 1500);
    assert!(as_headless(&shown, &given, &given_actions));
    // From 160 to the third step's end (500) and its stride, then the fourth's.
    assert_eq!(spans(&shown, |d| d.aside), [[160, 699], [900, 1199]]);
    let stands = given.turns.len();
    assert_eq!(stands, 1);
    let standing = to(&given, &given_actions, 1).group(whole.steps[0].facing.number());
    let strides = |t: usize| shown[t].drawn.lifted.is_some_and(|l| l[0] != standing);
    assert!((170..=699).all(strides));
    assert_eq!(shown[700].drawn.heroes[WALKER].at, whole.steps[2].at);
}

#[test]
fn a_right_press_shows_the_walker_s_popup_and_holds_its_walk() {
    // E24's last task, L3: the popup of what lies under the mouse, on another's turn too. Over the
    // walker aside its own, on the tile it steps onto; held, no time passes for the walk (as under any
    // box); its rest at the button's release at once, what is told after it as it happens.
    let (mut start, actions) = server();
    start.host.as_mut().unwrap().popups = true;
    let start = open(&start);
    let id = start.hover.as_ref().unwrap().facts().heroes[WALKER].0;
    let point = |l: &Loop, at: Pos| {
        [
            32 * (i32::from(at.x) - l.view.x) + 16,
            32 * (i32::from(at.y) - l.view.y) + 16,
        ]
    };
    let mut l = to(&start, &actions, 385);
    let on = point(&l, after(&start, 3));
    let whose = |l: &Loop, at| l.popup_of(at).map(|(_, of)| of);
    // (The mouse's move tells the mouse-over where the heroes stand.)
    l.run(385 + 1, &[Action::Pointer(on)]).unwrap();
    assert_eq!(whose(&l, on), Some(PopupOf::Hero(id)));
    let left = point(&l, after(&start, 1));
    assert!(!matches!(whose(&l, left), Some(PopupOf::Hero(_))));
    l.run(387, &[Action::RightPress]).unwrap();
    assert_eq!(l.popup_asked().map(|a| a.at), Some(387));
    l.give_popup(Popup {
        asked: 387,
        at: 390,
        laid: Some(laid("The walker.", Style::Popup)),
    });
    on_to(&mut l, &actions, 2000);
    assert!(l.boxed() && l.drawn().aside && l.drawn().message.is_some());
    assert_eq!(l.heroes()[WALKER].at, after(&start, 3));
    l.run(2001, &[Action::RightRelease]).unwrap();
    on_to(&mut l, &actions, 2003);
    assert!(!l.boxed() && !l.drawn().aside && l.settled(2003));
    let end = after(&start, 15);
    assert_eq!(l.heroes()[WALKER].at, end);
    let there = point(&l, end);
    l.run(2004, &[Action::Pointer(there)]).unwrap();
    assert_eq!(whose(&l, there), Some(PopupOf::Hero(id)));
}

#[test]
fn replay_opponent_turn_shows_what_the_turn_s_start_did_a_battle_against_the_viewer_too() {
    // Over a server the button shows again the very walk, flag and fade of the turn's start; in a
    // single game as the original's records do it: the hero off the map at its place, no dissolve.
    let (mut start, actions, end) = attacked();
    start.host.as_mut().unwrap().screens.options = true;
    let lost = Defend {
        lost: vec![start.heroes[0].at],
        flags: vec![(3, 1)],
        ..end
    };
    let (shown, given, actions) = played_live(start, actions, (&[lost], &[]), 6000);
    let [from, till] = spans(&shown, |d| d.replaying)[0];
    let map = |d: &Draw| {
        let fade = d.fading.as_ref().map(|f| (f.heroes.clone(), f.step));
        let walk = (d.view, d.offset, d.hero, d.lifted);
        (walk, d.left.clone(), d.owners.clone(), fade)
    };
    let mut l = to(&given, &actions, 6000);
    let plain = l.clone();
    replay(&mut l, 6100);
    for (now, c) in (6101..).zip(&shown[from..=till]) {
        if now > 6101 {
            l.run(now, &[]).unwrap();
        }
        assert_eq!(map(l.drawn()), map(&c.drawn), "{} ms", c.t);
    }
    l.run(l.now + 1, &[]).unwrap();
    assert!(!l.drawn().replaying && l.left == [0]);
    let mut l = plain;
    Arc::make_mut(l.host.as_mut().unwrap()).others = false;
    replay(&mut l, 6100);
    let mut left = false;
    while l.drawn().replaying {
        assert!(l.drawn().fading.is_none());
        left |= l.drawn().left == [0];
        l.run(l.now + 1, &[]).unwrap();
    }
    assert!(left && l.now == 6101 + 1500);
}
