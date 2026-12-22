use alloc::sync::Arc;
use alloc::vec;

use h3_render::Bugs;

use h3_map::model::Pos;

use super::*;
use crate::scene::ViewAt;
use crate::timeline::tests::{recorded, rules};
use crate::timeline::{Boats, ChatStart, Computer, Direction, play};

/// The changes of what the screen shows in a headless play's states: each state whose draw or
/// cursor differs from the one before (the first always).
fn headless(id: &str) -> Vec<Change> {
    let (start, actions, ms) = recorded(id);
    let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
    let mut changes: Vec<Change> = Vec::new();
    for s in states {
        if changes
            .last()
            .is_none_or(|c| c.drawn != s.drawn || c.cursor != s.cursor || c.buttons != s.buttons)
        {
            changes.push(Change {
                t: s.t,
                drawn: s.drawn,
                cursor: s.cursor,
                buttons: s.buttons,
                held: Vec::new(),
            });
        }
    }
    changes
}

/// The changes a replay gives up to `until`, each asked for after the one before.
fn replayed(replay: &mut Replay, until: u32) -> Vec<Change> {
    let mut changes = vec![replay.at(0).unwrap()];
    while let Some(next) = replay.after(changes.last().unwrap().t, 1_000).unwrap() {
        if next.t > until {
            break;
        }
        changes.push(next);
    }
    changes
}

#[test]
fn its_changes_are_the_headless_plays() {
    for id in ["scroll-limits", "walk-1", "walk-sail"] {
        let (start, actions, ms) = recorded(id);
        let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
        let want = headless(id);
        assert!(want.len() >= 20, "{id}");
        assert_eq!(replayed(&mut replay, ms), want, "{id}");
        // Again from the start.
        replay.restart();
        assert_eq!(replay.ran(), 0);
        assert_eq!(replayed(&mut replay, ms), want, "{id}");
    }
}

/// A 36-tile map standing still, the pointer parked.
fn idle() -> Replay {
    let start = Start {
        view: ViewAt { x: 9, y: 10, z: 0 },
        size: 36,
        scroll_speed: 1,
        hero_speed: 2,
        pointer: [700, 300],
        hero: None,
        paths: Vec::new(),
        path: Vec::new(),
        live: false,
        sound: None,
        kingdom: crate::live::Kingdom::default(),
        points: Vec::new(),
        reached: Vec::new(),
        buttons: None,
        asked: None,
        hover: None,
        levels: 1,
        heroes: Vec::new(),
        index: None,
        chosen: crate::live::Chosen::default(),
        player: 0,
        move_reminder: false,
        question: None,
        turns: Vec::new(),
        computer: Computer::default(),
        finds: Vec::new(),
        town: None,
        experience: None,
        level_ups: Vec::new(),
        casts: Vec::new(),
        cast_boxes: Vec::new(),
        cast_gates: Vec::new(),
        opening: Vec::new(),
        boats: Boats::default(),
        water: Arc::default(),
        moves: None,
        host: None,
        seat: None,
        clock: None,
        chat: ChatStart::default(),
    };
    let actions = BTreeMap::from([
        (0, vec![Action::Scroll(Direction::East)]),
        (500, vec![Action::Scroll(Direction::East)]),
    ]);
    Replay::new(rules(Bugs::Fixed), &start, actions).unwrap()
}

/// E24 M3 T7's review, F2-1: a frame shows another change only with the same draw, buttons and
/// cursor drawn, whatever their milliseconds.
#[test]
fn a_change_shows_another_with_its_draw_buttons_and_cursor() {
    let change = headless("walk-1").remove(0);
    let later = Change {
        t: change.t + 5,
        ..change.clone()
    };
    assert!(change.shows(change.cursor, &later, later.cursor));
    let mut buttons = later.clone();
    buttons.buttons.move_hero = !buttons.buttons.move_hero;
    assert!(!change.shows(change.cursor, &buttons, buttons.cursor));
    let mut drawn = later.clone();
    drawn.drawn.frames += 1;
    assert!(!change.shows(change.cursor, &drawn, drawn.cursor));
    let moved = Cursor {
        at: [1, 2],
        ..change.cursor
    };
    assert!(!change.shows(change.cursor, &later, moved));
}

#[test]
fn the_change_shown_at_a_time_and_the_next() {
    let mut r = idle();
    let first = r.at(0).unwrap();
    // The action at 0 is not played.
    assert_eq!((first.t, first.drawn.view.x, first.drawn.frames), (0, 9, 0));
    // The redraws every 180 ms; the scroll at 500 drawn at once, in the redraw's place.
    assert_eq!(r.at(100).unwrap(), first);
    assert_eq!(r.ran(), 100);
    assert_eq!(r.after(0, 10).unwrap(), None);
    assert_eq!(r.ran(), 100);
    let at_180 = r.after(0, 1_000).unwrap().unwrap();
    assert_eq!((at_180.t, at_180.drawn.frames), (180, 1));
    assert_eq!(r.ran(), 180);
    let scrolled = r.at(500).unwrap();
    assert_eq!((scrolled.t, scrolled.drawn.view.x), (500, 11));
    // Run ahead, an earlier time is still kept.
    assert_eq!(r.at(400).unwrap().t, 360);
    assert_eq!(r.at(200).unwrap(), at_180);
    // What comes after one shown forgets the ones before it.
    assert_eq!(r.after(400, 1_000).unwrap().unwrap().t, 500);
    assert_eq!(r.at(200).unwrap().t, 360);
    assert_eq!(r.after(500, 1_000).unwrap().unwrap().t, 720);
    assert_eq!(r.at(0).unwrap().t, 500);
    r.restart();
    assert_eq!(r.at(0).unwrap(), first);
}

#[test]
fn what_it_cannot_play() {
    let mut start = recorded("scroll-0").0;
    start.pointer = [300, 300];
    assert_eq!(
        Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap_err(),
        Unplayable::OverView([300, 300])
    );
    start.pointer = [700, 300];
    let actions = BTreeMap::from([(5, vec![Action::Pointer([300, 300])])]);
    let mut r = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    assert_eq!(r.at(10), Err((5, Unplayable::OverView([300, 300]))));
    assert_eq!(r.ran(), 4);
    // Running ahead for the next change meets it too.
    r.restart();
    assert_eq!(r.after(0, 100), Err((5, Unplayable::OverView([300, 300]))));
}

/// A sequence's actions given as a window gives the player's (E24 M2 T4b): each at its
/// millisecond once the changes before it are shown, the loop having run ahead past it for the
/// next change; then the rest shown to the end. With the number given behind the loop.
fn given_live(id: &str) -> (Vec<Change>, Replay, usize) {
    let (start, actions, ms) = recorded(id);
    let mut replay = Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    let mut shown = vec![replay.at(0).unwrap()];
    let mut behind = 0;
    for (&at, list) in actions.range(1..) {
        while let Some(next) = replay.after(shown.last().unwrap().t, 1_000).unwrap() {
            if next.t >= at {
                break;
            }
            shown.push(next);
        }
        behind += usize::from(replay.ran() >= at);
        for &action in list {
            replay.give(at, action);
        }
    }
    while let Some(next) = replay.after(shown.last().unwrap().t, 1_000).unwrap() {
        if next.t > ms {
            break;
        }
        shown.push(next);
    }
    (shown, replay, behind)
}

#[test]
fn actions_given_live_are_played_as_known_ahead() {
    for id in ["scroll-0", "scroll-limits", "walk-1", "walk-4", "walk-sail"] {
        let (_, actions, ms) = recorded(id);
        let want = headless(id);
        let (shown, mut replay, behind) = given_live(id);
        assert_eq!(shown, want, "{id}");
        assert!(behind > 0, "{id}");
        let given: BTreeMap<u32, Vec<Action>> =
            actions.into_iter().filter(|&(t, _)| t > 0).collect();
        assert_eq!(*replay.actions(), given, "{id}");
        // The ones given kept for a restart.
        replay.restart();
        assert_eq!(replayed(&mut replay, ms), want, "{id}");
    }
}

#[test]
fn an_action_given_at_a_time_shown_runs_again_from_0() {
    let mut r = idle();
    let at_180 = r.after(0, 1_000).unwrap().unwrap();
    assert_eq!(r.after(at_180.t, 1_000).unwrap().unwrap().t, 360);
    // Before the change shown: none kept before it, the loop from 0 (the action at 0 still not
    // played).
    r.give(100, Action::Scroll(Direction::South));
    assert_eq!(r.ran(), 0);
    let scrolled = r.at(100).unwrap();
    assert_eq!((scrolled.t, scrolled.drawn.view.y), (100, 12));
    // Ahead of the loop: only kept.
    r.give(900, Action::Scroll(Direction::North));
    assert_eq!(r.ran(), 100);
    assert_eq!(r.at(900).unwrap().drawn.view.y, 10);
    // At 0: played at 1.
    r.give(0, Action::Scroll(Direction::West));
    assert_eq!(r.at(1).unwrap().drawn.view.x, 7);
}

#[test]
fn its_cues_are_handed_out_once() {
    // The timeline's walk east at speed 3 over grass, dirt from x 19, LoopAren a tile west.
    let tiles = crate::sound::tests::tiles(
        36,
        |x, _| if x >= 19 { 0 } else { 2 },
        |x, y| ((x, y) == (16, 17)).then_some(2),
    );
    let arrow = |x, arrow| crate::live::Arrow {
        at: Pos { x, y: 17, z: 0 },
        arrow,
    };
    let dest = [(21 - 8) * 32 + 16, (17 - 9) * 32 + 16];
    let start = Start {
        view: ViewAt { x: 8, y: 9, z: 0 },
        size: 36,
        scroll_speed: 1,
        hero_speed: 3,
        pointer: [700, 300],
        hero: Some(Hero {
            at: Pos { x: 17, y: 17, z: 0 },
            facing: Direction::East,
        }),
        paths: vec![vec![
            arrow(18, 12),
            arrow(19, 12),
            arrow(20, 12),
            arrow(21, 1),
        ]],
        path: Vec::new(),
        live: false,
        sound: Some(crate::sound::tests::sound(tiles)),
        kingdom: crate::live::Kingdom::default(),
        points: Vec::new(),
        reached: Vec::new(),
        buttons: None,
        asked: None,
        hover: None,
        levels: 1,
        heroes: Vec::new(),
        index: None,
        chosen: crate::live::Chosen::default(),
        player: 0,
        move_reminder: false,
        question: None,
        turns: Vec::new(),
        computer: Computer::default(),
        finds: Vec::new(),
        town: None,
        experience: None,
        level_ups: Vec::new(),
        casts: Vec::new(),
        cast_boxes: Vec::new(),
        cast_gates: Vec::new(),
        opening: Vec::new(),
        boats: Boats::default(),
        water: Arc::default(),
        moves: None,
        host: None,
        seat: None,
        clock: None,
        chat: ChatStart::default(),
    };
    let actions = BTreeMap::from([
        (1, vec![Action::Click(dest)]),
        (2, vec![Action::Click(dest)]),
    ]);
    let mut r = Replay::new(rules(Bugs::Fixed), &start, actions).unwrap();
    let lines = |cues: Vec<(u32, Cue)>| -> Vec<alloc::string::String> {
        cues.iter()
            .map(|(t, c)| crate::sound::line(*t, c))
            .collect()
    };
    let at_0 = [
        "0 music Grass",
        "0 loop 0 LoopAren.wav 28",
        "0 loop-volume 0 28",
    ];
    assert_eq!(lines(r.take_cues(0).unwrap()), at_0);
    assert_eq!(
        lines(r.take_cues(102).unwrap()),
        [
            "2 step horse02.wav",
            "2 loop-stop 0",
            "2 loop 0 LoopAren.wav 28",
            "2 loop-volume 0 28",
            "102 loop-volume 0 20",
        ]
    );
    // The loop run ahead, then given an action at 2: run again from 0, the cues taken not given
    // again. Run ahead past 202 (its cues waiting), then a key at 150: run again from the change
    // before it, the cues after it forgotten; the key ends the walk after its second step.
    assert!(r.after(102, 1_000).unwrap().is_some());
    r.give(2, Action::Pointer([700, 300]));
    r.at(250).unwrap();
    r.give(150, Action::Step(Direction::North));
    assert_eq!(
        lines(r.take_cues(300).unwrap()),
        ["202 music Dirt", "202 loop-volume 0 10", "202 step-stop"]
    );
    assert!(r.take_cues(300).unwrap().is_empty());
    assert!(r.take_cues(250).unwrap().is_empty());
    // A restart gives the start's cues again.
    r.restart();
    assert_eq!(lines(r.take_cues(0).unwrap()), at_0);
    assert!(r.take_cues(0).unwrap().is_empty());
    // An action the loop cannot play: no cues, its millisecond.
    let refused = BTreeMap::from([(5, vec![Action::Click([700, 300])])]);
    let mut r = Replay::new(rules(Bugs::Fixed), &start, refused).unwrap();
    assert_eq!(r.take_cues(10).unwrap_err().0, 5);
}

#[test]
fn the_host_s_answers_play_the_actions_again_from_before_them() {
    use crate::reach::{Hosted, Reach};
    use crate::timeline::tests::{east, tile, walking_start};
    let at = |x, y| Pos { x, y, z: 0 };
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.host = Some(Hosted::default());
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    // Run ahead, then a click at 10: its reach asked.
    assert!(r.after(0, 400).unwrap().is_some());
    let click = Action::Click(tile(21, 17));
    r.give(10, click);
    assert!(r.at(10).unwrap().drawn.path.is_empty());
    let (t, stand) = r.reach_asked().unwrap();
    assert_eq!(t, 10);
    // The engine's path in its order from the hero's tile (`Reach::of`).
    let mut path = east();
    path.sort_by_key(|a| a.at.x);
    r.add_reach(
        t,
        stand,
        &Arc::new(Reach {
            paths: vec![path],
            ..Reach::default()
        }),
    );
    assert_eq!(r.reach_asked(), None);
    assert_eq!(r.at(10).unwrap().drawn.path.len(), 4);
    // Its destination clicked at 20: the walk asked, then refused, then asked at 30 and given.
    r.give(20, click);
    r.at(20).unwrap();
    let asked = r.walk_asked().unwrap().clone();
    let tiles = asked.tiles.clone();
    r.refuse_walk(&asked);
    assert_eq!(r.walk_asked(), None);
    assert_eq!(r.at(25).unwrap().drawn.hero.unwrap().at, at(17, 17));
    // Clicked again at 30 from the same stand: refused at once, nothing asked.
    r.give(30, click);
    r.at(30).unwrap();
    assert_eq!(r.walk_asked(), None);
    // A step taken first (a new stand), then the path clicked: asked.
    r.give(40, Action::Step(Direction::South));
    r.at(40).unwrap();
    let step = r.walk_asked().unwrap().clone();
    assert_eq!(step.tiles, [at(17, 18)]);
    let south = Move {
        tiles: step.tiles.clone(),
        points: vec![None],
        revealed: vec![Vec::new()],
        sea: None,
        battle: None,
        boats: Vec::new(),
        stops: None,
        sighted: Sighted::default(),
    };
    r.add_walks(40, &[south], &[]);
    assert_eq!(r.at(400).unwrap().drawn.hero.unwrap().at, at(17, 18));
    assert_eq!(tiles.len(), 4);
}

#[test]
fn a_reach_asked_as_the_loop_starts_is_shown_from_its_start() {
    // E24 M8 T8a: the mouse over the map as a view opens (a view opened again, the host's window's
    // mouse): the reach is asked at 0, and what its frame shows is the frame a loop started with
    // the answer shows, the window's headless check among them; an answer given to the loop changes
    // nothing before 1. The actions given stay, the cues taken come once.
    use crate::reach::{Hosted, Reach};
    use crate::timeline::tests::{east, tile, walking_start};
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.host = Some(Hosted::default());
    start.pointer = tile(21, 17);
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    let cues = r.take_cues(0).unwrap();
    r.give(5, Action::Click(tile(21, 17)));
    let without = r.at(0).unwrap().cursor;
    let (t, stand) = r.reach_asked().unwrap();
    assert_eq!(t, 0);
    let mut path = east();
    path.sort_by_key(|a| a.at.x);
    let reach = Arc::new(Reach {
        paths: vec![path],
        costs: (18..=21)
            .map(|x| ((x, 17), 100 * u32::try_from(x - 17).unwrap()))
            .collect(),
        ..Reach::default()
    });
    let mut late = r.clone();
    late.add_reach(t, stand, &reach);
    assert_eq!(late.at(0).unwrap().cursor, without);
    let host = start.host.get_or_insert_default();
    host.reaches.push((stand, Arc::clone(&reach)));
    r.start_again(rules(Bugs::Fixed), &start).unwrap();
    assert_eq!(r.reach_asked(), None);
    let headless = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    assert_ne!(headless.cursor(), without);
    let shown = r.at(0).unwrap();
    assert_eq!(
        (shown.cursor, &shown.drawn),
        (headless.cursor(), headless.drawn())
    );
    assert_eq!(r.take_cues(0).unwrap(), []);
    assert!(!cues.is_empty() || start.sound.is_none());
    assert_eq!(r.at(5).unwrap().drawn.path.len(), 4);
}
