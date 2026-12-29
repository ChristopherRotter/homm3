//! The system options in play (E24 M8 T10, item 19; design-m8 §8.60): each setting's every value
//! against the table read from the executable, a change in the middle of play from its dialog's
//! close on, and what another player's walks show at each speed on a server's view.

use super::*;

use alloc::collections::BTreeMap;

use h3_ui::message::{Key, Style};

use super::computers::computing;
use super::defends::{attacked, attacked_to};
use super::director::{east_in_order, east_walk};
use super::turns::{ended, laid, turn_on};
use crate::live::{Covered, KingdomHero};
use crate::reach::{Closing, Hosted, Reach};
use crate::replay::Replay;
use crate::timeline::{Before, Options, Told};

/// A first run's settings (`settings_first_run` 0x50B4D0).
const FIRST: Options = Options {
    hero_speed: 2,
    computer: Computer {
        speed: 3,
        blackout: false,
    },
    scroll_speed: 1,
    show_route: true,
    move_reminder: true,
    effects: true,
};

/// Walk Speed's frames (`walk_frame_pixels` 0x63D6C8, the second of speed 2 `0x480509`'s; each 50
/// ms, `walk_frame_times` 0x63D6DC): what is left of the tile after each, 32 pixels at its start.
/// Computer Walk Speed's the same by its number, 5 none.
const FRAMES: [(usize, &[i32]); 4] = [
    (1, &[24, 16, 8, 0]),
    (2, &[22, 10, 0]),
    (3, &[16, 0]),
    (4, &[]),
];

fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// Play's start with `options` from 0: the hero at (17, 17), able to move, its reach the path east
/// in every stand asked, `moves` the engine's walks known.
fn playing(options: Options, moves: Vec<Move>) -> Start {
    let mut start = walking_start(1, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(moves);
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        movable: true,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    let reach = Arc::new(Reach {
        paths: vec![east_in_order(), east_in_order()[..2].to_vec()],
        ..Reach::default()
    });
    let stand = |walks| Stand {
        hero: 0,
        walks,
        turns: 0,
        answers: 0,
        battles: 0,
    };
    start.host = Some(Hosted {
        options: vec![(0, options)],
        dialogs: true,
        reaches: (0..3).map(|w| (stand(w), Arc::clone(&reach))).collect(),
        ..Hosted::default()
    });
    start
}

/// The engine's step onto `to`.
fn step(to: Pos) -> Move {
    Move {
        tiles: vec![to],
        points: vec![Some(1460)],
        revealed: vec![Vec::new()],
        ..east_walk()
    }
}

fn looped_from(start: &Start) -> Loop {
    Loop::start(rules(Bugs::Original), start).unwrap()
}

fn run(l: &mut Loop, from: u32, until: u32) {
    for t in from..=until {
        l.run(t, &[]).unwrap();
    }
}

/// Another player's walk's steps from `start` (their millisecond, the view's offsets at it and
/// every 50 ms) until `until`, with `ai-walk`'s input.
fn steps_of(start: &Start, until: u32) -> (Loop, Vec<(u32, i32)>, Vec<State>) {
    let (_, actions, ..) = computing("ai-walk");
    let mut l = looped_from(start);
    let (mut offsets, mut held) = (Vec::new(), Vec::new());
    let mut last = None;
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        held.extend(l.take_held());
        let now = l
            .ai_step
            .map(|_| (l.hero.map(|h| h.at), l.walk.offset[0].abs()));
        if now.is_some() && now != last {
            offsets.push((t, l.walk.offset[0].abs()));
        }
        last = now;
    }
    (l, offsets, held)
}

/// `ai-walk`'s start in play with `options`; on a server's view when `others`, whose turn of
/// another human's when `human`.
fn others_walk(options: Options, others: bool, human: bool) -> Start {
    let (mut start, ..) = computing("ai-walk");
    start.live = true;
    start.host = Some(Hosted {
        options: vec![(0, options)],
        others,
        ..Hosted::default()
    });
    if human && let Status::Turn(status) = &mut start.turns[0].turn.status {
        status.value = 0;
    }
    start
}

fn computer(speed: usize) -> Options {
    Options {
        computer: Computer {
            speed,
            blackout: speed == 5,
        },
        // `ai-walk`'s End Turn asks nothing (the harness's settings).
        move_reminder: false,
        ..FIRST
    }
}

#[test]
fn walk_speed_times_the_own_hero_s_steps() {
    for (speed, left) in FRAMES {
        let options = Options {
            hero_speed: speed,
            ..FIRST
        };
        let mut l = looped_from(&playing(options, vec![step(at(18, 17))]));
        l.run(1, &[Action::Step(Direction::East)]).unwrap();
        // One draw at speed 4, kept for the window; none kept else.
        let held = l.take_held();
        assert_eq!(held.len(), usize::from(speed == 4), "{speed}");
        assert!(held.iter().all(|s| s.view == ViewAt { x: 9, y: 9, z: 0 }));
        let mut t = 1;
        for &offset in left {
            assert_eq!(l.state(t).walk.offset, [offset, 0], "{speed} at {t}");
            assert!(!l.cursor.shown && l.moving.is_some());
            run(&mut l, t + 1, t + 50);
            t += 50;
        }
        let end = 1 + 50 * u32::try_from(left.len()).unwrap();
        assert_eq!((t, l.cursor.shown), (end, true), "{speed}");
        assert!(l.moving.is_none());
    }
    // A recording's frames are its milliseconds' last: nothing kept.
    let mut start = playing(
        Options {
            hero_speed: 4,
            ..FIRST
        },
        vec![step(at(18, 17))],
    );
    start.live = false;
    let mut l = looped_from(&start);
    l.run(1, &[Action::Step(Direction::East)]).unwrap();
    assert!(l.take_held().is_empty());
}

#[test]
fn window_scroll_speed_steps_the_view() {
    // `scroll_steps` 0x63A66C: 1, 2 and 3 tiles; the time between two at the edge the same.
    for (speed, tiles) in [(0, 1), (1, 2), (2, 3), (9, 2)] {
        let options = Options {
            scroll_speed: speed,
            ..FIRST
        };
        let mut l = looped_from(&playing(options, Vec::new()));
        l.run(1, &[Action::Scroll(Direction::East)]).unwrap();
        assert_eq!(l.view.x, 8 + tiles, "{speed}");
        l.run(2, &[Action::Pointer([799, 300])]).unwrap();
        run(&mut l, 3, 200);
        let edge = l.view.x;
        assert_eq!((edge - 8) % tiles, 0, "{speed}");
        run(&mut l, 201, 270);
        assert_eq!(l.view.x, edge + tiles, "{speed}");
    }
}

#[test]
fn move_reminder_asks_only_while_it_is_on() {
    let key = [Action::Key(Hotkey::EndTurn), Action::KeyUp(Hotkey::EndTurn)];
    for asks in [true, false] {
        // The start's own setting the other: the host's holds.
        let mut l = ended(
            !asks,
            vec![turn_on(
                Date {
                    month: 1,
                    week: 1,
                    day: 2,
                },
                Selected::Hero(0),
            )],
            true,
        );
        // Without a host's facts to keep them in, none are taken.
        l.set_options(1, FIRST);
        assert!(l.host.is_none());
        l.host = Some(Arc::default());
        let options = Options {
            move_reminder: asks,
            ..FIRST
        };
        l.set_options(1, options);
        l.run(1, &[]).unwrap();
        l.run(2, &key).unwrap();
        assert_eq!((l.boxed(), l.next_turn), (asks, usize::from(!asks)));
    }
}

#[test]
fn a_click_walks_at_once_with_show_route_off() {
    let off = Options {
        show_route: false,
        ..FIRST
    };
    let click = Action::Click(tile(21, 17));
    // The walk asked at the first click, no path shown before the host gives it.
    let mut l = looped_from(&playing(off, Vec::new()));
    l.run(1, &[click]).unwrap();
    let asked = l.walk_asked().unwrap();
    assert_eq!((asked.at, asked.tiles.len()), (1, 4));
    assert!(l.path.is_empty() && l.state(1).arrows.is_empty());
    // Given: walked to its end, never an arrow, Move Hero off.
    let mut l = looped_from(&playing(off, vec![east_walk()]));
    l.run(1, &[click]).unwrap();
    for t in 2..=700 {
        assert!(l.state(t).arrows.is_empty() && l.drawn.path.is_empty());
        assert!(!l.buttons.move_hero, "{t}");
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.hero.map(|h| h.at), Some(at(21, 17)));
    assert!(l.path.is_empty() && l.route == crate::timeline::options::Route::off());
    // With it on the first click shows the path and the second walks it.
    let mut l = looped_from(&playing(FIRST, vec![east_walk()]));
    l.run(1, &[click]).unwrap();
    assert_eq!((l.state(1).arrows.len(), l.moving.is_none()), (4, true));
    l.run(2, &[click]).unwrap();
    assert_eq!((l.state(2).arrows.len(), l.moving.is_some()), (3, true));
}

#[test]
fn a_click_with_ctrl_shows_the_path_and_never_walks_it() {
    let aim = [
        Action::PathPress(tile(21, 17)),
        Action::Release(tile(21, 17)),
    ];
    for show_route in [true, false] {
        let options = Options {
            show_route,
            ..FIRST
        };
        let mut l = looped_from(&playing(options, vec![east_walk()]));
        l.run(1, &aim).unwrap();
        l.run(2, &aim).unwrap();
        assert_eq!(l.state(2).arrows.len(), 4);
        assert!(l.moving.is_none() && l.buttons.move_hero);
        // Clicked without it the hero walks, its path shown as it was before.
        l.run(3, &[Action::Click(tile(21, 17))]).unwrap();
        assert!(l.moving.is_some());
        assert_eq!(l.state(3).arrows.len(), 3, "{show_route}");
    }
    // Another tile clicked with a path shown and Show Route off: walked at once, its own path
    // shown (0x407E71).
    let options = Options {
        show_route: false,
        ..FIRST
    };
    let near = Move {
        tiles: vec![at(18, 17), at(19, 17)],
        points: vec![None, Some(1360)],
        revealed: vec![Vec::new(); 2],
        ..east_walk()
    };
    let mut l = looped_from(&playing(options, vec![near]));
    l.run(1, &aim).unwrap();
    l.run(2, &[Action::Click(tile(19, 17))]).unwrap();
    assert_eq!((l.moving.is_some(), l.state(2).arrows.len()), (true, 1));
}

#[test]
fn a_press_with_ctrl_is_a_press_to_all_but_the_path() {
    let aim = Action::PathPress(tile(21, 17));
    assert_eq!((aim.point(), aim.ends_walk()), (Some(tile(21, 17)), true));
    // During a walk: the mouse's point at once, the walk ended after its step.
    let mut l = walking(3, vec![east()]);
    for t in [1, 2] {
        l.run(t, &[Action::Click(tile(21, 17))]).unwrap();
    }
    l.run(3, &[Action::PathPress([700, 300])]).unwrap();
    assert_eq!(l.pointer, [700, 300]);
    run(&mut l, 4, 400);
    assert_eq!(l.hero.map(|h| h.at), Some(at(18, 17)));
    // During a computer's turn: the point alone.
    let (mut l, ..) = steps_of(&others_walk(computer(3), false, false), 200);
    l.run(201, &[Action::PathPress([310, 300])]).unwrap();
    assert_eq!((l.pointer, l.player), ([310, 300], 1));
    // On a panel's button: held down as by any press.
    let mut l = looped_from(&playing(FIRST, Vec::new()));
    l.run(1, &[Action::PathPress([695, 212])]).unwrap();
    assert!(l.held.is_some());
}

#[test]
fn a_hero_that_cannot_move_shows_its_path_with_show_route_off() {
    // 0x40A986: `hero_can_move` first, so its click shows the path as with it on.
    let mut start = playing(
        Options {
            show_route: false,
            ..FIRST
        },
        Vec::new(),
    );
    start.kingdom.heroes[0].movable = false;
    let mut l = looped_from(&start);
    l.run(1, &[Action::Click(tile(21, 17))]).unwrap();
    assert_eq!((l.state(1).arrows.len(), l.walk_asked()), (4, None));
}

/// The walk east stopped on its second tile with `points` left.
fn stopped(points: i32) -> Move {
    Move {
        points: vec![None, Some(points), None, None],
        stops: Some(2),
        halt: None,
        ..east_walk()
    }
}

#[test]
fn a_walk_stopped_short_keeps_its_destination_unshown_with_show_route_off() {
    let off = Options {
        show_route: false,
        ..FIRST
    };
    let click = Action::Click(tile(21, 17));
    // With points left: nothing shown, the destination kept (0x4080BD).
    let walked = |options, points| {
        let mut l = looped_from(&playing(options, vec![stopped(points)]));
        l.run(1, &[click]).unwrap();
        l.run(2, &[Action::Up]).unwrap();
        run(&mut l, 3, 600);
        assert_eq!(l.hero.map(|h| h.at), Some(at(19, 17)));
        l
    };
    let mut l = walked(off, 1360);
    assert!(l.state(600).arrows.is_empty() && !l.buttons.move_hero);
    // Space chooses the hero again once it stands: its path made again from the destination.
    let mut again = l.clone();
    again
        .run(601, &[Action::Scroll(Direction::East), Action::Visit])
        .unwrap();
    assert_eq!(again.state(601).arrows.len(), 2);
    assert!(again.buttons.move_hero);
    // Its turn's end and another's choice keep it too.
    assert_eq!(l.turn_end(602).path.len(), 2);
    // Another walk begins: kept no more.
    let mut l = walked(off, 1360);
    l.add_walks(&[step(at(18, 17))], &[]);
    l.run(601, &[Action::Step(Direction::West)]).unwrap();
    run(&mut l, 602, 900);
    assert_eq!(l.turn_end(901).path, Vec::new());
    // No points left: the rest shows whatever Show Route says (0x4081A6).
    let l = walked(off, 0);
    assert_eq!(l.state(600).arrows.len(), 2);
}

#[test]
fn a_message_that_stops_a_walk_clears_the_path_with_show_route_off() {
    // 0x40802E to 0x4080AE: the path and the destination gone, where with it on the rest shows.
    for (off, left) in [(true, 0), (false, 2)] {
        let mut l = walking(2, vec![east()]);
        l.run(1, &[Action::Click(tile(21, 17))]).unwrap();
        if off {
            l.route = crate::timeline::options::Route::off();
        }
        l.run(2, &[Action::Click(tile(21, 17))]).unwrap();
        run(&mut l, 3, 160);
        l.run(161, &[Action::RightPress]).unwrap();
        run(&mut l, 162, 400);
        assert_eq!(l.hero.map(|h| h.at), Some(at(19, 17)));
        assert_eq!(l.state(400).arrows.len(), left, "{off}");
    }
}

#[test]
fn a_dialog_s_close_changes_play_from_there() {
    // The hero's steps at speed 2, the dialog closed at 400 with others: from there the next step
    // at 3, the view's scroll 3 tiles, no path at a click; the steps before as they were, also
    // run again from the start (a restart, the window's check).
    let moves = vec![step(at(18, 17)), step(at(19, 17)), step(at(18, 17))];
    let mut start = playing(FIRST, moves);
    start.hover = None;
    let actions = BTreeMap::from([
        (10, vec![Action::Step(Direction::East)]),
        (300, vec![Action::Key(Hotkey::System)]),
        (310, vec![Action::KeyUp(Hotkey::System)]),
        (500, vec![Action::Step(Direction::East)]),
        (700, vec![Action::Scroll(Direction::West)]),
    ]);
    let mut r = Replay::new(rules(Bugs::Original), &start, actions.clone()).unwrap();
    r.at(450).unwrap();
    assert_eq!(r.dialog_asked(), Some(310));
    let changed = Options {
        hero_speed: 3,
        scroll_speed: 2,
        ..FIRST
    };
    let closing = Closing {
        at: 400,
        point: PARK,
        told: None,
        select: None,
        after: None,
        music: None,
    };
    r.close_dialog(310, Some(closing.clone()));
    r.set_options(400, changed);
    let offset = |r: &mut Replay, t: u32| r.at(t).unwrap().drawn.offset;
    let seen = |r: &mut Replay| {
        (
            [510, 560].map(|t| offset(r, t)),
            r.at(600).unwrap().drawn.view.x,
            r.at(700).unwrap().drawn.view.x,
        )
    };
    let live = seen(&mut r);
    assert_eq!(live, ([[16, 0], [0, 0]], 10, 7));
    // Afresh from the start the window keeps.
    let host = start.host.as_mut().unwrap();
    host.options.push((400, changed));
    host.closed.push(310);
    host.closes.push((310, closing));
    let mut afresh = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    assert_eq!(offset(&mut afresh, 10), [22, 0]);
    assert_eq!(seen(&mut afresh), live);
}

#[test]
fn a_sound_volume_of_0_leaves_the_map_s_surroundings_out() {
    // E24 M8, the second look (design-m8 §8.53): the view started at 0 has no loop; raised in the
    // system options, the hero chosen again at their close finds them.
    use crate::sound::Cue;
    use crate::sound::tests::{sound, tiles};
    let loops = |r: &mut Replay, t: u32| {
        let cues = r.take_cues(t).unwrap().into_iter();
        cues.filter(|(_, c)| matches!(c, Cue::Loop { .. }))
            .map(|(t, _)| t)
            .collect::<Vec<u32>>()
    };
    let off = Options {
        effects: false,
        ..FIRST
    };
    for (options, from_the_start) in [(off, vec![]), (FIRST, vec![0])] {
        let mut start = playing(options, Vec::new());
        start.hover = None;
        start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| Some(1))));
        let actions = BTreeMap::from([
            (300, vec![Action::Key(Hotkey::System)]),
            (310, vec![Action::KeyUp(Hotkey::System)]),
        ]);
        let mut r = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
        assert_eq!(loops(&mut r, 350), from_the_start);
        assert_eq!(r.dialog_asked(), Some(310));
        r.close_dialog(
            310,
            Some(Closing {
                at: 400,
                point: PARK,
                told: None,
                select: None,
                after: None,
                music: None,
            }),
        );
        r.set_options(400, FIRST);
        let found = if options == off { vec![400] } else { vec![] };
        assert_eq!(loops(&mut r, 450), found);
    }
}

#[test]
fn computer_walk_speed_times_the_others_walks() {
    // A computer's turn on this machine, a computer's and another human's in a server's view
    // (`player_is_human_both` 0x480410: +0xE1 clear on every machine that does not play them):
    // all at Computer Walk Speed, whatever Walk Speed says; in a server's view as the walk is shown
    // again at the viewer's own turn's start (E24 M8 T11), a single draw 20 ms of the map's clock.
    for (others, human) in [(false, false), (true, false), (true, true)] {
        for (speed, left) in &FRAMES[1..] {
            let options = Options {
                hero_speed: 1,
                ..computer(*speed)
            };
            let (l, offsets, held) = steps_of(&others_walk(options, others, human), 3000);
            assert_eq!(l.heroes[1].at, at(20, 24), "{speed} {others}");
            if left.is_empty() && others {
                let draws: Vec<(u32, i32)> = (0..15).map(|k| (160 + 20 * k, 0)).collect();
                assert_eq!((offsets, held.len()), (draws, 0));
                continue;
            }
            if left.is_empty() {
                assert_eq!((offsets.len(), held.len()), (0, 15), "{others}");
                continue;
            }
            assert!(held.is_empty());
            // The first step's frames, then the second's right after.
            let first: Vec<(u32, i32)> = (160..)
                .step_by(50)
                .zip(left.iter().chain(*left).copied())
                .collect();
            assert_eq!(offsets[..first.len()], first, "{speed} {others} {human}");
        }
    }
}

#[test]
fn blackout_covers_a_computer_s_turn_here() {
    let (l, offsets, held) = steps_of(&others_walk(computer(5), false, false), 170);
    // The whole turn in End Turn's millisecond, no step seen; the cover its one draw kept: the
    // view unexplored from the map's corner, the lists empty, the viewer's resources, the shield,
    // kind 5 with its sand and glass (`covered_view_redraw` 0x4CA5B0).
    assert!(offsets.is_empty() && l.ai.is_none());
    assert_eq!(l.heroes[1].at, at(20, 24));
    let [cover] = &held[..] else {
        panic!("{} draws", held.len());
    };
    let drawn = &cover.drawn;
    let Some(Covered {
        resources: Some(resources),
        started: false,
        lists: false,
        shown: None,
        ..
    }) = drawn.cover
    else {
        panic!("{:?}", drawn.cover);
    };
    assert_eq!(resources[6], 20_000);
    assert_eq!((drawn.view.x, drawn.view.y), (0, 0));
    assert!(drawn.computer && matches!(drawn.kingdom.status, Some(Status::Turn(_))));
    assert_eq!((cursor_of(cover), cover.cursor.shown), ((0, 2), true));
    // The next day uncovered.
    assert!(l.drawn.cover.is_none() && l.covered.is_none());
    // Another human's turn played again in a hot seat (MCL-Q97): its walk hidden, no cover.
    let (l, offsets, held) = steps_of(&others_walk(computer(5), false, true), 170);
    assert!(offsets.is_empty() && held.is_empty() && l.ai.is_none());
}

fn cursor_of(s: &State) -> (u32, u32) {
    (s.cursor.kind, s.cursor.frame)
}

#[test]
fn blackout_hides_the_others_walks_in_a_server_s_view_and_covers_nothing() {
    // The original's guest: the steps by `network_map_message` 0x481ED0 with `view_shown` 0, no
    // `covered_view_redraw` (message 1016). A record's steps are judged seen by the engine: hidden
    // all the same, the view where the viewer left it.
    for human in [true, false] {
        let mut start = others_walk(computer(5), true, human);
        start.turns.truncate(1);
        start.turns[0].open = true;
        start.turns[0].walks[0].seen = Some(true);
        let before = start.view;
        let (l, offsets, held) = steps_of(&start, 400);
        assert!(offsets.is_empty() && held.is_empty());
        assert!(l.drawn.waiting && l.drawn.cover.is_none() && l.cursor.shown);
        assert_eq!(l.hero.map(|h| h.at), Some(at(20, 24)));
        assert_eq!((l.view, l.drawn.view), (before, before));
    }
}

#[test]
fn a_change_on_another_s_turn_holds_from_its_next_step() {
    // The options changed in the middle of a step (a walk shown again at the viewer's own turn's
    // start, E24 M8 T11): it ends at its speed (read at its start, 0x480421), the next goes at the
    // new one.
    let mut start = others_walk(computer(2), true, true);
    let host = start.host.as_mut().unwrap();
    host.options.push((220, computer(3)));
    let (_, offsets, _) = steps_of(&start, 500);
    assert_eq!(
        offsets[..6],
        [
            (160, 22),
            (210, 10),
            (260, 0),
            (310, 16),
            (360, 0),
            (410, 16)
        ]
    );
    // Blackout from the close on: the steps left take no time.
    let host = start.host.as_mut().unwrap();
    host.options[1] = (220, computer(5));
    let (l, offsets, _) = steps_of(&start, 500);
    assert_eq!(offsets, [(160, 22), (210, 10), (260, 0)]);
    assert_eq!(l.heroes[1].at, at(20, 24));
}

#[test]
fn boxes_before_the_day_open_over_blackout_s_cover() {
    // A map's event at the human's start after a computer's turn: the view still covered under its
    // box, the minimap and the lists drawn.
    let mut start = others_walk(computer(5), false, false);
    let last = start.turns.len() - 1;
    start.turns[last].before = Some(Before {
        events: vec![(laid("Gold.", Style::Ok), [0, 0, 0, 0, 0, 0, 100])],
        ..Before::default()
    });
    let (mut l, ..) = steps_of(&start, 170);
    assert!(matches!(
        l.boxed.as_ref().map(|b| &b.told),
        Some(Told::Before(_))
    ));
    let cover = l.drawn.cover.unwrap();
    assert!(cover.started && cover.lists && cover.resources.is_some());
    l.run(171, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(172, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(l.boxed.is_none() && l.drawn.cover.is_none());
}

#[test]
fn blackout_covers_the_computer_s_turn_again_after_its_attack() {
    // `seat-defend-hero` under Blackout Computer: the battle's return covered (0x40757B), the
    // beaten hero's dissolve on the map, then covered to the turn's end.
    let (mut start, actions, ..) = attacked("seat-defend-hero");
    start.computer = Computer {
        speed: 5,
        blackout: true,
    };
    let l = attacked_to(&start, &actions, 12_510);
    assert!(l.drawn().computer);
    assert!(
        l.drawn()
            .cover
            .is_some_and(|c| !c.lists && c.resources.is_some())
    );
    let l = attacked_to(&start, &actions, 12_610);
    assert!(l.dissolving.is_some() && l.drawn().cover.is_none());
}
