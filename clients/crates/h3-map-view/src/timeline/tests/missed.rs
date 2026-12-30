//! The others' turns a viewer waits through (E24 M8 T11, MCL-Q336, design-m8 §8.64): on the map at
//! once while they play, their walks shown again as the viewer's own turn comes; a hot seat's from
//! its box's OK on.

use super::*;

use h3_ui::message::Style;

use super::battles::as_headless;
use super::computers::computing;
use super::defends::played_live;
use super::played::closing;
use super::turns::laid;
use super::waiting::item;
use crate::adventure_options::{Choice, Enabled};
use crate::replay::Replay;
use crate::sound::Cue;
use crate::sound::tests::{sound, tiles};
use crate::timeline::screens::{Screen, ScreensHost, Shut};

/// `ai-walk`'s computer's hero, its walk's 15 steps from 160 to 1660 on its own machine, 100 ms
/// each.
pub(super) const WALKER: usize = 1;
const WALK_MS: u32 = 1500;

/// `ai-walk` in play over a server: End Turn at 160, the computer's turn told whole then, the
/// viewer's next day after it; the sounds of a map of one terrain.
pub(super) fn server() -> (Start, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions, ..) = computing("ai-walk");
    start.live = true;
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    start.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    (start, actions)
}

/// `start`'s loop run to `until`, `actions` at their milliseconds.
pub(super) fn to(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    on(&mut l, actions, 1, until);
    l
}

/// `l` run from `from` to `until`, `actions` at their milliseconds.
pub(super) fn on(l: &mut Loop, actions: &BTreeMap<u32, Vec<Action>>, from: u32, until: u32) {
    for t in from..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
}

/// The steps of `start`'s first turn's walk.
pub(super) fn steps(start: &Start) -> Vec<Hero> {
    start.turns[0].walks[0].steps.clone()
}

/// What the view of `l` draws of a walk.
pub(super) fn walk_drawn(l: &Loop) -> (ViewAt, [i32; 2], Option<Hero>, Option<[u32; 2]>) {
    let d = l.drawn();
    (d.view, d.offset, d.hero, d.lifted)
}

#[test]
fn the_walks_waited_through_show_again_as_the_turn_comes() {
    let (whole, actions) = server();
    let mut open = whole.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let end = steps(&whole).last().unwrap().at;
    // The computer's turn closed and the viewer's day told at 1000.
    let (shown, given, given_actions) = played_live(
        open.clone(),
        actions.clone(),
        (&[], &[(1000, whole.turns.clone())]),
        4000,
    );
    let view = shown[0].drawn.view;
    for c in &shown[160..1000] {
        assert_eq!(
            (c.drawn.view, c.drawn.heroes[WALKER].at),
            (view, end),
            "{}",
            c.t
        );
        assert!(c.drawn.waiting && !c.drawn.replaying && c.drawn.lifted.is_none());
    }
    // From there the walk as its own machine drew it, from where the hero stood.
    let mut alone = whole.clone();
    alone.host = Some(Hosted::default());
    let mut theirs = to(&alone, &actions, 159);
    let mut ours = to(&given, &given_actions, 999);
    for t in 0..WALK_MS {
        on(&mut theirs, &actions, 160 + t, 160 + t);
        on(&mut ours, &given_actions, 1000 + t, 1000 + t);
        assert_eq!(walk_drawn(&ours), walk_drawn(&theirs), "{t} ms");
        let drawn = ours.drawn();
        assert!(drawn.replaying && drawn.waiting && drawn.computer && ours.cursor.shown);
        assert_eq!(ours.state(t).other.map(|o| o[0]), Some(1));
        assert_eq!(ours.turned(), Some((1000, true)));
        assert!(!ours.idle());
    }
    // Then the turn, every hero where it stood.
    on(&mut ours, &given_actions, 2500, 2500);
    assert!(ours.ai.is_none() && ours.missed.is_none() && ours.next_turn == 2);
    let drawn = ours.drawn();
    assert!(!drawn.replaying && !drawn.waiting && !drawn.computer);
    assert_eq!((ours.player, ours.heroes[WALKER].at), (0, end));
    assert_eq!(ours.selected_hero(), Some(0));
    // The tone before the walk, no step's sound in it, the terrain's track: the original's replay
    // walks by the animation alone.
    let cues = ours.take_cues();
    let since: Vec<&Cue> = cues
        .iter()
        .filter(|(t, _)| *t >= 1000)
        .map(|(_, c)| c)
        .collect();
    assert_eq!(since[0], &Cue::effect("sysmsg.wav"));
    assert!(matches!(since[1], Cue::Music(m) if !m.starts_with("AITheme")));
    let steps = |c: &&&Cue| matches!(c, Cue::Effect { name, .. } if name.starts_with("horse"));
    assert_eq!(since.iter().filter(steps).count(), 0);
    // Live as the start with the host's facts gives it again (the window's check).
    assert!(as_headless(&shown, &given, &given_actions));
}

#[test]
fn a_walk_told_step_by_step_shows_again_as_one() {
    // A server's streamed walk (E24's last task, L7): each of its steps a command's of its own.
    let (whole, actions) = server();
    let mut told = whole.clone();
    let walk = &mut told.turns[0].walks[0];
    let ends = (1..walk.steps.len()).map(|after| End {
        after,
        seen: true,
        ..End::default()
    });
    walk.ends = ends.chain(walk.ends.pop()).collect();
    // Seen as it was told, then waited through, the viewer's day told at 1000.
    let again = |start: &Start| {
        let mut open = start.clone();
        open.turns.truncate(1);
        open.turns[0].open = true;
        let turns = [(1000, start.turns.clone())];
        let (_, given, actions) = played_live(open, actions.clone(), (&[], &turns), 4000);
        (to(&given, &actions, 999), actions)
    };
    let ((mut ours, given), (mut theirs, _)) = (again(&told), again(&whole));
    for t in 1000..1000 + WALK_MS {
        on(&mut ours, &given, t, t);
        on(&mut theirs, &given, t, t);
        assert_eq!(walk_drawn(&ours), walk_drawn(&theirs), "at {t}");
        assert!(ours.drawn().replaying);
    }
    on(&mut ours, &given, 2500, 2500);
    assert!(!ours.drawn().replaying);
}

#[test]
fn a_key_or_a_button_down_ends_the_walks_at_the_map_as_it_stands() {
    let (start, actions) = server();
    let end = steps(&start).last().unwrap().at;
    let point = [300, 300];
    for given in [
        Action::Press(point),
        Action::Click(point),
        Action::PathPress(point),
        Action::RightPress,
        Action::Key(Hotkey::EndTurn),
        Action::BoxKey(Key::Cancel),
        Action::Step(Direction::East),
        Action::Visit,
        Action::Tab,
        Action::Down,
    ] {
        let mut l = to(&start, &actions, 700);
        // What is no key's or button's down leaves them on, the mouse's point read.
        for none in [
            Action::Pointer(point),
            Action::Release(point),
            Action::KeyUp(Hotkey::EndTurn),
            Action::Up,
        ] {
            l.run(701, &[none]).unwrap();
            assert!(l.drawn().replaying, "{none:?}");
        }
        assert_eq!(l.pointer, point);
        l.run(702, &[given, Action::Key(Hotkey::Sleep)]).unwrap();
        assert!(!l.drawn().replaying && l.ai.is_none() && l.ai_step.is_none());
        assert!(l.missed.is_none() && l.next_turn == 2, "{given:?}");
        assert_eq!((l.player, l.heroes[WALKER].at), (0, end));
        // It does nothing more: no path, no dialog, the hero of the turn's start on its tile.
        assert!(l.moving.is_none() && !l.boxed() && l.edit.is_none() && l.turns_asked().is_none());
        assert!(l.drawn().pressed.is_empty() && l.drawn().path.is_empty());
    }
}

#[test]
fn a_line_being_typed_takes_its_keys_from_the_walks() {
    let (mut start, actions) = server();
    let turns = start.turns.clone();
    start.turns.truncate(1);
    start.turns[0].open = true;
    let mut l = to(&start, &actions, 400);
    l.run(401, &[Action::Tab, Action::Text('g')]).unwrap();
    l.grow_turns(500, &turns);
    on(&mut l, &actions, 402, 700);
    assert!(l.drawn().replaying && l.chatting());
    l.run(701, &[Action::Text('g'), Action::Key(Hotkey::Sleep)])
        .unwrap();
    assert!(l.drawn().replaying && l.chatting());
    l.run(702, &[Action::BoxKey(Key::Cancel)]).unwrap();
    assert!(l.drawn().replaying && !l.chatting());
    // A click ends the walks, a line open or not.
    l.run(703, &[Action::Click([300, 300])]).unwrap();
    assert!(!l.drawn().replaying);
}

#[test]
fn no_walk_seen_shows_nothing_again() {
    // Under Blackout Computer ("don't show"), of steps out of the viewer's sight, of a turn that
    // walked nowhere (its hero where the next turn finds it): the viewer's turn at once, its tone with
    // it.
    let (seen, actions) = server();
    let mut dark = seen.clone();
    dark.computer.blackout = true;
    let mut unseen = seen.clone();
    let walk = &mut unseen.turns[0].walks[0];
    walk.unseen = (0..walk.steps.len()).collect();
    let mut still = seen;
    let end = steps(&still).last().unwrap().at;
    still.turns[0].walks.clear();
    for start in [dark, unseen, still] {
        let mut l = to(&start, &actions, 160);
        assert!(l.ai.is_none() && l.missed.is_none() && l.next_turn == 2);
        assert!(!l.drawn().replaying && !l.drawn().waiting);
        assert_eq!(l.turned(), Some((160, true)));
        assert_eq!(l.heroes[WALKER].at, end);
        let tone = Cue::effect("sysmsg.wav");
        assert_eq!(l.take_cues().iter().filter(|(_, c)| *c == tone).count(), 1);
    }
}

#[test]
fn what_the_others_changed_comes_undone_and_again_at_its_place() {
    // A tile hidden again (a Cover of Darkness's), a flag, an object beaten and a boat after the walk's fifth step; an object
    // taken from beside at its end; before the walk an object gone in a part without a hero.
    let (mut start, actions) = server();
    let fog = Pos { x: 1, y: 34, z: 0 };
    let boat = LiveBoat {
        at: Pos { x: 2, y: 30, z: 0 },
        kind: 1,
        facing: Facing::ALL[0],
    };
    let end = |after| End {
        after,
        seen: true,
        ..End::default()
    };
    let bare = Steps {
        hero: usize::MAX,
        steps: Vec::new(),
        ends: vec![End {
            removed: vec![2],
            ..end(0)
        }],
        ..start.turns[0].walks[0].clone()
    };
    assert!(bare.bare());
    let walk = &mut start.turns[0].walks[0];
    walk.seen = Some(true);
    walk.ends = vec![
        End {
            removed: vec![1],
            flags: vec![(3, 1)],
            boats: vec![boat],
            told: Sighted {
                hidden: vec![fog],
                ..Sighted::default()
            },
            ..end(5)
        },
        End {
            taken: vec![(Pos { x: 21, y: 24, z: 0 }, 0, Fade::Pickup)],
            told: Sighted {
                gone: vec![4],
                ..Sighted::default()
            },
            ..end(15)
        },
    ];
    start.turns[0].walks.insert(0, bare);
    let open = {
        let mut open = start.clone();
        open.turns.truncate(1);
        open.turns[0].open = true;
        to(&open, &actions, 170)
    };
    let told = |l: &Loop| {
        let d = l.drawn();
        (
            d.gone.to_vec(),
            d.owners.to_vec(),
            d.boats.empty.contains(&boat),
            !l.open(fog) && d.fogged.contains(&fog),
        )
    };
    let whole = (vec![0, 1, 2, 4], vec![(3, Some(1))], true, true);
    assert_eq!(told(&open), whole);
    // Shown again: the part without a hero at once, each of the rest once its step ended.
    let mut l = to(&start, &actions, 160);
    let mut seen = Vec::new();
    for t in 161..=160 + WALK_MS {
        on(&mut l, &actions, t, t);
        assert!(l.dissolving.is_none());
        let now = told(&l);
        if seen.last().is_none_or(|(_, last)| *last != now) {
            seen.push((t, now));
        }
    }
    let times: Vec<u32> = seen.iter().map(|(t, _)| *t).collect();
    assert_eq!(times, [161, 660, 1660]);
    assert_eq!(seen[0].1, (vec![2], Vec::new(), false, false));
    assert_eq!(seen[1].1, (vec![1, 2], vec![(3, Some(1))], true, true));
    assert_eq!(seen[2].1, whole);
    // No pickup's sound.
    let picked = |c: &Cue| matches!(c, Cue::Effect { name, .. } if name.starts_with("pickup"));
    assert!(!l.take_cues().iter().any(|(_, c)| picked(c)));
    // Ended by a key: all of it at once.
    let mut l = to(&start, &actions, 300);
    l.run(301, &[Action::Down]).unwrap();
    assert_eq!(told(&l), whole);
}

#[test]
fn a_boat_boarded_and_left_in_a_walk_shown_again_dissolves_nothing() {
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
    let sailed = Some(Boat { kind: 1, colour: 1 });
    let mut l = to(&start, &actions, 160);
    let mut seen = Vec::new();
    for t in 161..=160 + WALK_MS - 1 {
        on(&mut l, &actions, t, t);
        assert!(l.dissolving.is_none() && l.lifted && !l.hidden, "{t} ms");
        let empty: Vec<Pos> = l.boats.empty.iter().map(|b| b.at).collect();
        let now = (l.boats.sailed[WALKER], empty);
        if seen.last().is_none_or(|(_, last)| *last != now) {
            seen.push((t, now));
        }
    }
    assert_eq!(
        seen,
        [
            (161, (None, vec![tiles[1].at])),
            (360, (sailed, Vec::new())),
            (460, (None, vec![tiles[2].at])),
        ]
    );
    on(&mut l, &actions, 1660, 1660);
    assert_eq!(l.boats.empty, [boat(tiles[2].at)]);
}

#[test]
fn a_walk_of_the_hero_shown_last_goes_on_and_another_s_is_chosen() {
    // The walk in two of the same hero, then one of another in a second player's turn after a third
    // with nothing to show; the crest of whose walk shows.
    let (mut start, actions) = server();
    let turns = start.turns.clone();
    let walk = turns[0].walks[0].clone();
    let halves = [(0, 5), (5, 15)].map(|(from, to)| Steps {
        steps: walk.steps[from..to].to_vec(),
        ..walk.clone()
    });
    start.turns[0].walks = halves.to_vec();
    let player = |player, walks| {
        let mut next = turns[0].clone();
        next.turn.player = player;
        next.heroes.clear();
        next.walks = walks;
        next
    };
    let back = Steps {
        hero: 0,
        steps: vec![Hero {
            at: Pos {
                x: start.heroes[0].at.x + 1,
                ..start.heroes[0].at
            },
            facing: Direction::East,
        }],
        ..walk
    };
    start.turns.insert(1, player(3, Vec::new()));
    start.turns.insert(2, player(2, vec![back]));
    let mut l = to(&start, &actions, 160);
    let mut crests = Vec::new();
    while l.drawn().replaying {
        let t = l.now + 1;
        let crest = l.state(t).other.map(|o| o[0]);
        if crests.last().is_none_or(|(_, last)| *last != crest) {
            crests.push((l.now, crest));
        }
        on(&mut l, &actions, t, t);
    }
    assert_eq!(crests, [(160, Some(1)), (1660, Some(2))]);
    assert_eq!((l.now, l.next_turn), (1760, 4));
}

#[test]
fn the_viewer_s_own_hero_stands_where_its_turn_left_it_as_the_walks_show_again() {
    // The hero chosen at the view's start walked two tiles in its own turn.
    let (mut start, actions) = server();
    // (A record's turns place no hero; the recording's do.)
    start.turns.iter_mut().for_each(|n| n.heroes.clear());
    let mut l = to(&start, &actions, 159);
    let from = start.heroes[0].at;
    let there = Pos {
        x: from.x + 2,
        ..from
    };
    l.hero = l.hero.map(|h| Hero { at: there, ..h });
    assert_eq!(l.heroes[0].at, from);
    on(&mut l, &actions, 160, 300);
    assert!(l.drawn().replaying);
    assert_eq!(l.drawn().heroes[0].at, there);
}

#[test]
fn a_hero_told_elsewhere_in_its_walk_stands_there() {
    // A teleport after the fifth step (its record's no step), nothing told after it, or a walk on
    // from there: on its tile at once while the viewer waits (the step on in its view, aside, 100 ms and its stride),
    // and again at its place in the walks.
    let (start, actions) = server();
    let there = Pos { x: 12, y: 12, z: 0 };
    let id = start.hover.as_ref().unwrap().facts().heroes[WALKER].0;
    let jump = SeenHero {
        hero: LiveHero {
            at: there,
            class: 3,
            owner: 1,
            facing: Facing::Right,
            boat: None,
        },
        id,
        own_name: false,
    };
    for on_from in [false, true] {
        let mut start = start.clone();
        start.turns.iter_mut().for_each(|n| n.heroes.clear());
        let walk = &mut start.turns[0].walks[0];
        walk.steps.truncate(5);
        walk.ends = vec![End {
            after: 5,
            told: Sighted {
                heroes: vec![jump],
                ..Sighted::default()
            },
            ..End::default()
        }];
        let mut end = there;
        if on_from {
            end.x += 1;
            let next = Steps {
                steps: vec![Hero {
                    at: end,
                    facing: Direction::East,
                }],
                ends: Vec::new(),
                ..walk.clone()
            };
            start.turns[0].walks.push(next);
        }
        let mut open = start.clone();
        open.turns.truncate(1);
        open.turns[0].open = true;
        let l = to(&open, &actions, 460);
        assert_eq!(
            (l.drawn().heroes[WALKER].at, l.drawn().hero.unwrap().at),
            (end, end)
        );
        let mut l = to(&start, &actions, 659);
        assert_ne!(l.hero.unwrap().at, there);
        on(&mut l, &actions, 660, 660);
        if on_from {
            assert!(l.drawn().replaying && l.view == l.centred(end));
            on(&mut l, &actions, 661, 760);
        }
        assert!(!l.drawn().replaying && l.next_turn == 2);
        assert_eq!(l.drawn().heroes[WALKER].at, end, "{on_from}");
    }
}

#[test]
fn what_the_mouse_and_a_hotkey_hold_is_let_go_as_the_walks_begin() {
    let (whole, actions) = server();
    let mut open = whole.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let kingdom = |l: &Loop| item(l, panels::id::KINGDOM);
    let minimap = |l: &Loop| item(l, panels::id::MINIMAP);
    for button in [true, false] {
        let mut l = to(&open, &actions, 400);
        let at = if button { kingdom(&l) } else { minimap(&l) };
        l.run(401, &[Action::Press(at), Action::Key(Hotkey::Kingdom)])
            .unwrap();
        assert_eq!((l.held.is_some(), l.dragging.is_some()), (button, !button));
        l.grow_turns(500, &whole.turns);
        on(&mut l, &actions, 402, 520);
        assert!(l.drawn().replaying && l.drawn().pressed.is_empty());
        assert!(l.held.is_none() && l.dragging.is_none() && l.keyed.is_empty());
        l.run(521, &[Action::Release(at)]).unwrap();
        assert!(l.drawn().replaying && !l.boxed());
    }
}

#[test]
fn what_the_host_tells_meanwhile_is_grafted_on_the_map_before_and_after() {
    let (start, actions) = server();
    let grown = Grown {
        hover: start.hover.clone(),
        tiles: None,
        water: Arc::clone(&start.water),
        took: Arc::clone(&start.took),
    };
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let mut l = to(&open, &actions, 300);
    let plain = l.clone();
    l.tell(&grown);
    assert!(l.missed.is_some() && l.missed == plain.missed);
    l.grow_turns(400, &start.turns);
    on(&mut l, &actions, 301, 700);
    assert!(l.drawn().replaying);
    let plain = l.clone();
    l.tell(&grown);
    assert_eq!(l.missed, plain.missed);
}

/// `ai-walk`'s Blue as another human of a hot seat whose walk Red's view missed: the view set up
/// from before it (MCL-Q97 (b)), Red's cover and box first, its cover's sound of 3 s; the turns
/// timed.
pub(super) fn seat() -> Start {
    let (mut start, ..) = computing("ai-walk");
    start.live = true;
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    start.seat = Some(HandOver {
        boxes: vec![(0, laid("Red's turn.", Style::Ok))],
        sample: Some(3_000),
        timed: true,
        framed: None,
    });
    let status = Status::Date(DateStatus { frame: 0 });
    let mut replay = start.turns[1].clone();
    replay.turn.kingdom = start.kingdom.clone();
    replay.turn.status = status;
    replay.heroes.clear();
    replay.first = true;
    replay.cover = Some(Cover {
        replay: true,
        ..Cover::default()
    });
    start.turns.insert(0, replay);
    start
}

/// The box's OK at 102.
pub(super) fn ok() -> BTreeMap<u32, Vec<Action>> {
    BTreeMap::from([
        (101, vec![Action::BoxKey(Key::Ok)]),
        (102, vec![Action::BoxKeyUp(Key::Ok)]),
    ])
}

#[test]
fn a_hot_seat_s_walks_show_from_the_box_s_ok_under_the_cover_s_sound() {
    let start = seat();
    let end = start.turns[1].walks[0].steps.last().unwrap().at;
    let l = to(&start, &ok(), 101);
    assert!(l.drawn().cover.is_some() && l.boxed() && l.missed.is_none());
    let mut l = to(&start, &ok(), 102);
    // At once: uncovered, the first step under way, Blue's crest; no tone, no turn told.
    let drawn = l.drawn();
    assert!(drawn.replaying && drawn.cover.is_none() && drawn.message.is_none());
    assert_eq!(l.state(102).other.map(|o| o[0]), Some(1));
    assert_eq!((l.turned(), l.timer), (None, false));
    on(&mut l, &ok(), 103, 102 + WALK_MS - 1);
    assert!(l.drawn().replaying);
    // The walk over, the sound not: the map as it stands until its end, nothing taken.
    on(&mut l, &ok(), 102 + WALK_MS, 102 + WALK_MS);
    assert!(l.ai.is_none() && l.missed.is_some() && !l.drawn().replaying && !l.idle());
    assert_eq!((l.player, l.heroes[WALKER].at), (1, end));
    l.run(
        1_603,
        &[Action::Click([300, 300]), Action::Key(Hotkey::EndTurn)],
    )
    .unwrap();
    on(&mut l, &ok(), 1_604, 2_999);
    assert!(l.missed.is_some() && !l.timer && l.next_turn == 2);
    on(&mut l, &ok(), 3_000, 3_000);
    assert!(l.missed.is_none() && l.timer && l.next_turn == 3 && !l.drawn().waiting);
    assert_eq!((l.player, l.selected_hero()), (0, Some(0)));
    assert!(l.moving.is_none() && l.turns_asked().is_none());
    // No tune of another's turn, no tone.
    let cues = l.take_cues();
    let others = |c: &Cue| {
        matches!(c, Cue::Music(m) if m.starts_with("AITheme")) || *c == Cue::effect("sysmsg.wav")
    };
    assert!(!cues.iter().any(|(_, c)| others(c)));
    // A sound no longer heard: the turn right after the walk.
    let mut quiet = seat();
    quiet.seat.as_mut().unwrap().sample = None;
    let l = to(&quiet, &ok(), 102 + WALK_MS);
    assert!(l.missed.is_none() && l.timer && l.player == 0);
    assert_eq!(l.now, 102 + WALK_MS);
}

#[test]
fn a_hot_seat_s_cover_stands_while_the_computer_plays_on_under_it() {
    // E24 L6: the game opens on a computer's turn (`MCL-QUIRK-126`), nothing of it told yet: the first
    // human's cover and box, what the turn told and the human's own after it grafted on under them.
    // Nothing shows before the OK, however late; then the walk, then the own turn with no second cover.
    let whole = seat();
    let mut open = whole.clone();
    open.turns.truncate(2);
    open.turns[1].open = true;
    open.turns[1].walks.clear();
    let mut l = to(&open, &BTreeMap::new(), 200);
    assert!(l.drawn().cover.is_some() && l.boxed());
    l.grow_turns(201, &whole.turns[1..]);
    on(&mut l, &BTreeMap::new(), 201, 5_000);
    assert!(l.drawn().cover.is_some() && l.boxed() && l.next_turn == 1);
    let late = BTreeMap::from([
        (5_001, vec![Action::BoxKey(Key::Ok)]),
        (5_002, vec![Action::BoxKeyUp(Key::Ok)]),
    ]);
    on(&mut l, &late, 5_001, 5_002);
    let drawn = l.drawn();
    assert!(drawn.cover.is_none() && drawn.message.is_none() && drawn.replaying);
    on(&mut l, &late, 5_003, 5_002 + WALK_MS);
    assert!(l.drawn().cover.is_none() && !l.boxed() && l.missed.is_none());
    assert_eq!((l.player, l.next_turn, l.timer), (0, 3, true));
}

#[test]
fn a_click_ends_a_hot_seat_s_walks_and_the_cover_s_sound_is_waited_for() {
    let start = seat();
    let end = start.turns[1].walks[0].steps.last().unwrap().at;
    let mut l = to(&start, &ok(), 500);
    l.run(501, &[Action::Click([300, 300])]).unwrap();
    assert!(!l.drawn().replaying && l.missed.is_some() && l.player == 1);
    assert_eq!(l.drawn().heroes[WALKER].at, end);
    on(&mut l, &ok(), 502, 3_000);
    assert!(l.missed.is_none() && l.timer && l.player == 0);
    // Through the window's replay the same.
    let mut replay = Replay::new(rules(Bugs::Original), &start, ok()).unwrap();
    replay.give(501, Action::Click([300, 300]));
    assert!(replay.at(500).unwrap().drawn.replaying);
    assert!(!replay.at(501).unwrap().drawn.replaying);
    assert_eq!(replay.at(3_000).unwrap().drawn, *l.drawn());
}

#[test]
fn a_turn_a_recording_cannot_start_is_refused_after_the_walks() {
    // Not live: the next day's selected hero no map hero's. Refused as the turn begins: after the
    // walks, at a click that ends them, at the end of the cover's sound's rest; and with no walk to
    // show.
    let refused = Err(Unplayable::Command(panels::id::END_TURN));
    let unknown = |start: &mut Start| {
        start.live = false;
        let last = start.turns.last_mut().unwrap();
        last.turn.kingdom.selected = Selected::Hero(9);
    };
    let (mut start, actions) = server();
    unknown(&mut start);
    let l = to(&start, &actions, 1_659);
    assert_eq!(l.clone().run(1_660, &[]), refused);
    assert_eq!(l.clone().run(1_660 - 1, &[Action::Down]), refused);
    let mut seat = seat();
    unknown(&mut seat);
    let mut l = to(&seat, &ok(), 2_999);
    assert_eq!(l.run(3_000, &[]), refused);
}

#[test]
fn under_blackout_a_hot_seat_s_cover_stands_to_its_sound_s_end() {
    let mut start = seat();
    start.computer.blackout = true;
    let end = start.turns[1].walks[0].steps.last().unwrap().at;
    let mut l = to(&start, &ok(), 2_999);
    assert!(l.drawn().cover.is_some() && l.missed.is_none() && l.handing.is_some());
    on(&mut l, &ok(), 3_000, 3_000);
    assert!(l.drawn().cover.is_none() && l.missed.is_none() && l.timer);
    assert_eq!((l.player, l.heroes[WALKER].at), (0, end));
}

/// [`server`]'s viewer in its own next turn at 2600, `others` as a server's, the adventure options
/// the host's.
fn own_turn(others: bool) -> (Start, Loop, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions) = server();
    start.host = Some(Hosted {
        others,
        screens: ScreensHost {
            options: true,
            ..ScreensHost::default()
        },
        ..Hosted::default()
    });
    let l = to(&start, &actions, 2600);
    assert!(l.ai.is_none() && l.missed.is_none() && !l.drawn().waiting);
    (start, l, actions)
}

/// Replay Opponent Turn chosen in the adventure options, asked at `t`, closed at the next.
pub(super) fn replay(l: &mut Loop, t: u32) {
    let keys = [
        Action::Key(Hotkey::Adventure),
        Action::KeyUp(Hotkey::Adventure),
    ];
    l.run(t, &keys).unwrap();
    let enabled = Enabled {
        dig: l.selected_hero().is_some(),
        replay: true,
    };
    let asked = l.screen_asked().map(|a| a.screen);
    assert_eq!(asked, Some(Screen::Options(enabled)));
    let shut = Shut::Options(Some(Choice::Replay));
    l.close_screen(t, shut, Some(closing(t + 1)));
    l.run(t + 1, &[]).unwrap();
}

#[test]
fn the_adventure_options_show_the_others_turns_again() {
    // E24 L8: over a server, and in a single game, whose computers' walks played as they came.
    for others in [true, false] {
        let (start, mut l, actions) = own_turn(others);
        let (first, end) = {
            let steps = steps(&start);
            (steps[0].at, steps.last().unwrap().at)
        };
        assert_eq!(l.heroes[WALKER].at, end);
        let (hero, player, kingdom) = (l.hero, l.player, l.kingdom.clone());
        l.blackout = true;
        replay(&mut l, 2700);
        // The map as the turn found it, the walk under way, Blackout Computer or not.
        assert!(l.drawn().replaying && l.missed.is_some() && !l.idle() && !l.blackout);
        assert_ne!(l.heroes[WALKER].at, end);
        assert_eq!(l.player, 1);
        on(&mut l, &actions, 2702, 2701 + WALK_MS / 2);
        assert!(l.drawn().replaying);
        assert!(first != end);
        on(&mut l, &actions, 2702 + WALK_MS / 2, 2701 + WALK_MS);
        // Then the viewer's turn as it stood, its hero chosen again with the view on it.
        assert!(!l.drawn().replaying && l.missed.is_none() && l.ai.is_none());
        assert_eq!((l.player, l.heroes[WALKER].at), (player, end));
        assert_eq!(l.hero.map(|h| h.at), hero.map(|h| h.at));
        assert_eq!(l.kingdom.resources, kingdom.resources);
        assert!(l.lifted && l.blackout && l.idle());
        assert_eq!(l.view, l.centred(l.hero.unwrap().at));
        assert_eq!((l.next_turn, l.turns_asked()), (2, None));
        // Again, ended by a key: the map as it stands.
        replay(&mut l, 5000);
        assert!(l.drawn().replaying);
        l.run(5100, &[Action::Down]).unwrap();
        assert!(!l.drawn().replaying && l.missed.is_none());
        assert_eq!(l.heroes[WALKER].at, end);
    }
}

#[test]
fn a_host_shows_the_turns_from_before_the_view_s_beginning_again() {
    // E24 L8 (the review's R-l8-1): a view that begins inside its own turn, a loaded game's, has
    // no other's turn of its own; the host that has them takes Replay Opponent Turn.
    let (start, mut l, _) = own_turn(true);
    // A hot seat's view left in the round, a seat taken again in another's turn: the view has some
    // of them, the host all.
    let mut part = l.clone();
    assert!(part.replayable() && !part.replay_hosted());
    part.host_replays(part.next_turn);
    replay(&mut part, 2700);
    assert_eq!(part.screen_asked().map(|a| a.screen), Some(Screen::Replay));
    l.screens.others = None;
    assert!(!l.replayable() && !l.replay_hosted());
    l.host_replays(l.next_turn);
    assert!(l.replay_hosted());
    replay(&mut l, 2700);
    let asked = l.screen_asked().unwrap();
    assert_eq!((asked.at, asked.screen), (2701, Screen::Replay));
    assert!(!l.drawn().replaying && l.missed.is_none());
    let (hero, view) = (l.hero, l.view);
    l.take_cues();
    l.close_screen(2701, Shut::Replay, Some(closing(4000)));
    l.run(4000, &[]).unwrap();
    // What its loop left playing in the map's slots ends (R-l8b-4).
    assert!(l.take_cues().contains(&(4000, Cue::LoopStop { slot: 3 })));
    // The viewer's turn as it stood, its hero lifted again.
    assert!(l.screen_asked().is_none() && l.idle() && l.lifted);
    assert_eq!((l.hero.map(|h| h.at), l.view), (hero.map(|h| h.at), view));
    // The next turn's are the view's own.
    l.next_turn += 1;
    assert!(!l.replay_hosted());
    // A view without a host takes none.
    l.host = None;
    l.host_replays(l.next_turn);
    assert!(!l.replay_hosted());

    // The host's: a loop of the same turns that shows them again from its start on.
    let first = steps(&start)[0].at;
    let end = steps(&start).last().unwrap().at;
    let mut alone = start;
    alone.host = Some(Hosted {
        again: true,
        ..Hosted::default()
    });
    assert!(Loop::told_of_the_map(&alone.turns) && !Loop::told_of_the_map(&[]));
    let mut l = Loop::start(rules(Bugs::Original), &alone).unwrap();
    assert!(l.drawn().replaying && l.player == 1);
    assert!(l.take_cues().contains(&(0, Cue::LoopStop { slot: 3 })));
    assert!(l.heroes[WALKER].at != end && first != end);
    on(&mut l, &BTreeMap::new(), 1, WALK_MS);
    assert!(!l.drawn().replaying && l.idle());
    assert_eq!(l.heroes[WALKER].at, end);
}

#[test]
fn a_replay_wants_a_turn_that_told_something_of_the_map() {
    let (start, l, _) = own_turn(true);
    assert!(l.replayable());
    let hero = l.hero.unwrap();
    let boat = LiveBoat {
        at: hero.at,
        kind: 0,
        facing: Facing::Up,
    };
    // The others' turns with nothing of the map's told, but for what `change` puts in each.
    let after = |change: &dyn Fn(&mut NextTurn)| {
        let mut l = l.clone();
        for turn in Arc::make_mut(&mut l.turns) {
            turn.walks.clear();
            turn.heroes.clear();
            turn.taken.clear();
            turn.flags.clear();
            turn.lost.clear();
            turn.gone.clear();
            turn.boats.clear();
            turn.told = Sighted::default();
            change(turn);
        }
        l.replayable()
    };
    assert!(!start.turns.is_empty() && !after(&|_| ()));
    assert!(after(&|n| n.heroes = vec![(WALKER, hero)]));
    // Nor what this machine's host alone shows (R-l6-5): the hourglass's level, a hero whose turn came
    // and who stood still; what he took from beside is something.
    let walk = start.turns.iter().find_map(|n| n.walks.first()).unwrap();
    let still = Steps {
        steps: Vec::new(),
        ends: Vec::new(),
        glass: vec![(0, 3)],
        ..walk.clone()
    };
    let level = Steps {
        hero: usize::MAX,
        ..still.clone()
    };
    assert!(level.bare() && !after(&|n| n.walks = vec![level.clone(), still.clone()]));
    let took = Steps {
        ends: vec![End::default()],
        ..still.clone()
    };
    assert!(after(&|n| n.walks = vec![took.clone()]));
    assert!(after(&|n| n.taken = vec![0]) && after(&|n| n.flags = vec![(0, 1)]));
    assert!(after(&|n| n.lost = vec![0]) && after(&|n| n.gone = vec![0]));
    assert!(after(&|n| n.boats = vec![boat]));
    // The fog alone, lifted by an ally or laid by a Cover of Darkness; not a week's growth.
    assert!(after(&|n| n.told.explored = vec![hero.at]));
    assert!(after(&|n| n.told.hidden = vec![hero.at]));
    assert!(!after(&|n| n.told.words = vec![(0, 1)]));
}

#[test]
fn what_was_selected_before_the_replay_is_selected_after_it() {
    // No hero and no town: the whole screen drawn as it stands.
    let (_, mut l, _) = own_turn(true);
    (l.hero, l.index, l.selected_id) = (None, None, None);
    l.kingdom.selected = Selected::None;
    l.lifted = false;
    replay(&mut l, 2700);
    l.run(2800, &[Action::Down]).unwrap();
    assert!(!l.drawn().replaying && !l.lifted);
    assert_eq!(l.kingdom.selected, Selected::None);
    // A town: chosen again, the view on it; one whose facts are not known as none.
    let (towns, ..) = choosing("choose-lists");
    let chosen = towns.chosen.towns[0].clone().unwrap();
    for known in [true, false] {
        let (_, mut l, _) = own_turn(true);
        (l.hero, l.index, l.selected_id) = (None, None, None);
        l.kingdom.towns = towns.kingdom.towns.clone();
        l.kingdom.selected = Selected::Town(0);
        l.chosen.towns = vec![known.then(|| chosen.clone())];
        l.lifted = false;
        l.view.x += 5;
        replay(&mut l, 2700);
        l.run(2800, &[Action::Down]).unwrap();
        assert_eq!(l.kingdom.selected, Selected::Town(0));
        assert_eq!(l.view == l.centred(chosen.at), known);
    }
}
