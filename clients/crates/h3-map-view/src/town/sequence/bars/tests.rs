use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use h3_ui::ui::Shown;

use super::super::tests::{
    GARRISON, VISITOR, at, bar, bar_texts, heroes, panel, side, state, timed, town, view, zone,
};
use super::super::{Shows, Town};
use super::*;
use crate::garrison::Hints;
use crate::town::hover::{ClickMap, Side};
use crate::town::panel::id;

/// The upper bar's portrait (and crest), the lower's.
const UPPER: [i32; 2] = [270, 419];
const LOWER: [i32; 2] = [270, 515];

/// The point of slot `n` of `bar`.
const fn slot(bar: Bar, n: i32) -> [i32; 2] {
    let y = match bar {
        Bar::Upper => 419,
        Bar::Lower => 515,
    };
    [334 + 62 * n, y]
}

/// A town's facts after a change: its bars `upper` and `lower`.
fn after<'a>(upper: Side<'a>, lower: Side<'a>) -> Town<'a> {
    let view = view(&[9]);
    let map = ClickMap::build(&view, &zone).unwrap();
    let mut town = town(view, map, &[9]);
    town.facts.garrison = upper;
    town.facts.visitor = lower;
    town
}

/// A bar without a hero holding `army`.
const fn own(army: &[[i32; 2]]) -> Side<'_> {
    Side {
        hero: None,
        army: Some(army),
    }
}

/// No visitor.
const NOBODY: Side<'static> = Side {
    hero: None,
    army: None,
};

/// `input` played at `t`.
fn play(screen: &mut Screen<'_>, t: u32, input: Input) {
    screen.play(&[timed(t, input)], t).unwrap();
}

/// The texts of the heroes' moves too.
fn texts() -> h3_ui::text::Catalogue {
    bar_texts()
}

#[test]
fn the_portraits_items_name_their_bar() {
    assert_eq!(portrait_of(0x64), Some(Bar::Upper));
    assert_eq!(portrait_of(0x7A), Some(Bar::Upper));
    assert_eq!(portrait_of(0x7B), Some(Bar::Upper));
    assert_eq!(portrait_of(0x7C), Some(Bar::Lower));
    assert_eq!(portrait_of(0x7D), Some(Bar::Lower));
    assert_eq!(portrait_of(id::SPLIT), None);
}

#[test]
fn town_hero_hover_names_each_move() {
    let t = texts();
    let hints = Hints::town(&t);
    let both = (Some("Valeska"), Some("Ryland"));
    let heroes = |pair, held| hints.heroes(pair, held, false);
    assert_eq!(
        heroes((Bar::Upper, Bar::Upper), both),
        Some(("View Valeska".to_string(), Mode::Hero))
    );
    assert_eq!(
        heroes((Bar::Lower, Bar::Lower), both),
        Some(("View Ryland".to_string(), Mode::Hero))
    );
    assert_eq!(
        heroes((Bar::Upper, Bar::Lower), both),
        Some(("Exchange Valeska with Ryland".to_string(), Mode::Swap))
    );
    assert_eq!(
        heroes((Bar::Lower, Bar::Upper), both),
        Some(("Exchange Ryland with Valeska".to_string(), Mode::Swap))
    );
    assert_eq!(
        heroes((Bar::Upper, Bar::Lower), (Some("Valeska"), None)),
        Some(("Move Valeska".to_string(), Mode::Out))
    );
    assert_eq!(
        heroes((Bar::Lower, Bar::Upper), (None, Some("Ryland"))),
        Some(("Move Ryland".to_string(), Mode::In))
    );
    // A selected portrait without its hero names nothing.
    assert_eq!(
        heroes((Bar::Upper, Bar::Lower), (None, Some("Ryland"))),
        None
    );
    assert_eq!(
        heroes((Bar::Lower, Bar::Upper), (Some("Valeska"), None)),
        None
    );
}

#[test]
fn a_portraits_select_and_its_hovers() {
    let (p, b, t) = (panel(), bar(), texts());
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    // Nothing selected: the panel's select, its click selects (no ask).
    play(&mut screen, 300, Input::Pointer(UPPER));
    assert_eq!(screen.status, "Select Valeska (in garrison)");
    assert_eq!(screen.ask(Input::Click(UPPER)), None);
    play(&mut screen, 400, Input::Click(LOWER));
    assert_eq!((screen.portrait, screen.selected), (Some(Bar::Lower), None));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(state(&shown, 0x7D));
    assert!(!state(&shown, 0x7B));
    assert!(!shown.states.contains_key(&id::SPLIT));
    // The hovers with it selected: its own the hero screen, the other the swap.
    assert_eq!(screen.status, "View Ryland");
    assert_eq!(screen.ask(Input::Click(LOWER)), Some(Ask::Hero(Bar::Lower)));
    play(&mut screen, 420, Input::Pointer(UPPER));
    assert_eq!(screen.status, "Exchange Ryland with Valeska");
    assert_eq!(
        screen.ask(Input::Click(UPPER)),
        Some(Ask::Heroes(Heroes::Swap))
    );
    // A slot's hover as with nothing selected; its click selects the stack, the portrait not.
    play(&mut screen, 440, Input::Pointer(slot(Bar::Upper, 0)));
    assert_eq!(screen.status, "Select Griffins (in garrison)");
    play(&mut screen, 460, Input::Click(slot(Bar::Upper, 0)));
    assert_eq!(
        (screen.portrait, screen.selected),
        (None, Some((Bar::Upper, 0)))
    );
    // The portrait's select again; its click once more the hero screen (E24 M7 T6d3).
    play(&mut screen, 480, Input::Click(UPPER));
    assert_eq!((screen.portrait, screen.selected), (Some(Bar::Upper), None));
    assert_eq!(screen.ask(Input::Click(UPPER)), Some(Ask::Hero(Bar::Upper)));
    play(&mut screen, 500, Input::Click(UPPER));
    assert_eq!(screen.window(), Some(Window::Hero));
    // A selected portrait whose hero is gone names nothing; a click there does nothing.
    let bars = (own(&GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    screen.portrait = Some(Bar::Upper);
    play(&mut screen, 300, Input::Pointer(LOWER));
    assert_eq!(screen.status, "Select Ryland (visiting)");
    assert_eq!(screen.ask(Input::Click(LOWER)), None);
    play(&mut screen, 400, Input::Click(LOWER));
    assert_eq!(screen.portrait, Some(Bar::Upper));
    // No hero on a bar: "Empty", no mode.
    let mut screen = heroes((own(&GARRISON), NOBODY), Vec::new(), (&p, &b, &t));
    play(&mut screen, 300, Input::Pointer(UPPER));
    assert_eq!(screen.status, "Empty");
    assert_eq!(screen.ask(Input::Click(UPPER)), None);
    assert_eq!(screen.ask(Input::Click(LOWER)), None);
}

#[test]
fn enter_and_leave_take_the_facts_after_them() {
    let (p, b, t) = (panel(), bar(), texts());
    let merged = [[4, 3], [0, 10], [-1, 0], [6, 2], [-1, 0], [-1, 0], [-1, 0]];
    let facts = vec![
        after(side("Ryland", &merged), NOBODY),
        after(own(&[]), side("Ryland", &merged)),
    ];
    let mut screen = heroes(
        (own(&GARRISON), side("Ryland", &VISITOR)),
        facts,
        (&p, &b, &t),
    );
    play(&mut screen, 300, Input::Click(LOWER));
    play(&mut screen, 320, Input::Pointer(UPPER));
    assert_eq!(screen.status, "Move Ryland");
    assert_eq!(
        screen.ask(Input::Click(UPPER)),
        Some(Ask::Heroes(Heroes::Enter))
    );
    // The move: the facts after it, the click's end, the hover again there.
    play(&mut screen, 400, Input::Click(UPPER));
    assert_eq!(screen.taken(), 1);
    assert_eq!(screen.portrait, None);
    assert_eq!(screen.status, "Select Ryland (in garrison)");
    assert_eq!(screen.changes().last(), Some(&400));
    play(&mut screen, 500, Input::Click(UPPER));
    play(&mut screen, 520, Input::Pointer(LOWER));
    assert_eq!(screen.status, "Move Ryland");
    assert_eq!(
        screen.ask(Input::Click(LOWER)),
        Some(Ask::Heroes(Heroes::Leave))
    );
    play(&mut screen, 600, Input::Click(LOWER));
    assert_eq!(screen.taken(), 2);
    // Without the facts after it a move is refused.
    let mut screen = heroes(
        (own(&GARRISON), side("Ryland", &VISITOR)),
        Vec::new(),
        (&p, &b, &t),
    );
    play(&mut screen, 300, Input::Click(LOWER));
    let err = screen
        .play(&[timed(400, Input::Click(UPPER))], 400)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 400 ms: a bar's move without the facts after it is not modelled yet"
    );
}

#[test]
fn a_refused_move_shows_its_box_and_ends_the_click_at_its_close() {
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = heroes(
        (own(&GARRISON), side("Ryland", &VISITOR)),
        Vec::new(),
        (&p, &b, &t),
    );
    play(&mut screen, 300, Input::Click(LOWER));
    screen.refuse("No room".to_string());
    play(&mut screen, 400, Input::Click(UPPER));
    assert_eq!(screen.taken(), 0);
    assert!(at(&screen, 400).contains(&"top message".to_string()));
    let shows = screen.popup.as_ref().map(|p| p.shows.clone());
    assert!(matches!(shows, Some(Shows::Message { text, .. }) if text == "No room"));
    assert_eq!(screen.portrait, Some(Bar::Lower));
    // Its OK: the click's end, the hover at its point.
    play(&mut screen, 500, Input::KeyDown(Key::Return));
    play(&mut screen, 550, Input::KeyUp(Key::Return));
    assert_eq!(screen.popup, None);
    assert_eq!(screen.portrait, None);
    assert_eq!(screen.status, "Empty");
}

#[test]
fn the_stacks_moves_ask_the_engine_and_the_windows() {
    let (p, b, t) = (panel(), bar(), texts());
    let moved = [[-1, 0], [4, 3], [-1, 0], [6, 2], [-1, 0], [-1, 0], [-1, 0]];
    let swapped = [[-1, 0], [6, 2], [-1, 0], [4, 3], [-1, 0], [-1, 0], [-1, 0]];
    let facts = vec![
        after(side("Valeska", &moved), side("Ryland", &VISITOR)),
        after(side("Valeska", &swapped), side("Ryland", &VISITOR)),
    ];
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, facts, (&p, &b, &t));
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 0)));
    let griffins = (Bar::Upper, 0);
    // An empty slot: the move; the selected stack: its creature dialog, its Dismiss offered (the
    // hero's army holds two stacks); a stack of the other bar: the swap; Split's mode: the split.
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Upper, 1))),
        Some(Ask::Move {
            from: griffins,
            to: (Bar::Upper, 1)
        })
    );
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Upper, 0))),
        Some(Ask::View {
            at: griffins,
            dismiss: true
        })
    );
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Lower, 0))),
        Some(Ask::Move {
            from: griffins,
            to: (Bar::Lower, 0)
        })
    );
    assert_eq!(screen.ask(Input::Click(id_point())), None);
    assert_eq!(screen.ask(Input::Click([768, 397])), None);
    assert_eq!(screen.ask(Input::Pointer(slot(Bar::Upper, 1))), None);
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 1)));
    assert_eq!(screen.taken(), 1);
    assert_eq!(screen.selected, None);
    assert_eq!(screen.status, "Select Griffins (in garrison)");
    // The split's ask in its mode; a refused move asks nothing and does nothing.
    play(&mut screen, 500, Input::Click(slot(Bar::Upper, 1)));
    play(&mut screen, 520, Input::Click([768, 397]));
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Upper, 0))),
        Some(Ask::Split {
            from: (Bar::Upper, 1),
            to: (Bar::Upper, 0)
        })
    );
    // Another creature in Split's mode: the swap, the mode off at the click's end.
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Upper, 3))),
        Some(Ask::Move {
            from: (Bar::Upper, 1),
            to: (Bar::Upper, 3)
        })
    );
    play(&mut screen, 600, Input::Click(slot(Bar::Upper, 3)));
    assert_eq!(screen.taken(), 2);
    assert!(at(&screen, 600).contains(&"split 0".to_string()));
    let alone = [[0, 1]];
    let bars = (side("Valeska", &GARRISON), side("Ryland", &alone));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    play(&mut screen, 300, Input::Click(slot(Bar::Lower, 0)));
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Lower, 0))),
        Some(Ask::View {
            at: (Bar::Lower, 0),
            dismiss: false
        })
    );
    assert_eq!(screen.ask(Input::Click(slot(Bar::Upper, 1))), None);
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 1)));
    assert_eq!(screen.selected, Some((Bar::Lower, 0)));
    // Nothing selected: a slot's click asks nothing.
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    assert_eq!(screen.ask(Input::Click(slot(Bar::Upper, 0))), None);
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 1)));
    assert_eq!(screen.selected, None);
    // A move without the facts after it: not modelled.
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 0)));
    let moved = screen.play(&[timed(500, Input::Click(slot(Bar::Upper, 1)))], 500);
    assert!(moved.is_err());
}

/// A point of the view (no item).
const fn id_point() -> [i32; 2] {
    [400, 100]
}

#[test]
fn space_asks_the_swap_with_both_heroes() {
    let (p, b, t) = (panel(), bar(), texts());
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    assert_eq!(
        screen.ask(Input::KeyUp(Key::Space)),
        Some(Ask::Heroes(Heroes::Swap))
    );
    assert_eq!(screen.ask(Input::KeyDown(Key::Space)), None);
    // Under a box, during a switch: nothing.
    play(&mut screen, 300, Input::RightPress([768, 422]));
    assert_eq!(screen.ask(Input::KeyUp(Key::Space)), None);
    let screen = heroes(
        (own(&GARRISON), side("Ryland", &VISITOR)),
        Vec::new(),
        (&p, &b, &t),
    );
    assert_eq!(screen.ask(Input::KeyUp(Key::Space)), None);
    let mut opening = heroes(bars, Vec::new(), (&p, &b, &t)).opening;
    opening.towns = 3;
    opening.town.place = Some(0);
    let mut listed = Screen::open(opening);
    let mut next = after(side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    next.place = Some(1);
    listed.give(next);
    play(&mut listed, 300, Input::KeyUp(Key::Down));
    assert!(listed.switching());
    assert_eq!(listed.ask(Input::KeyUp(Key::Space)), None);
}

#[test]
fn on_another_players_turn_the_moves_ask_nothing_and_change_nothing() {
    // E24 M8 T5b2c3b (design-m8 §8.25; `town_garrison_click` 0x5D4DBA and its kin): the selects
    // and the creature dialog's view as ever; the stacks' moves, the split and the heroes' moves
    // (Space's too) ask nothing and leave the selection as it was (no click's end).
    let (p, b, t) = (panel(), bar(), texts());
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    screen.wait();
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 0)));
    let griffins = (Bar::Upper, 0);
    assert_eq!(screen.selected, Some(griffins));
    for target in [slot(Bar::Upper, 1), slot(Bar::Lower, 0)] {
        assert_eq!(screen.ask(Input::Click(target)), None);
    }
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 1)));
    play(&mut screen, 410, Input::Click(slot(Bar::Lower, 0)));
    assert_eq!((screen.taken(), screen.selected), (0, Some(griffins)));
    assert_eq!(
        screen.ask(Input::Click(slot(Bar::Upper, 0))),
        Some(Ask::View {
            at: griffins,
            dismiss: true
        })
    );
    // Split's mode on; its split nothing, the mode kept.
    play(&mut screen, 500, Input::Click([768, 397]));
    assert!(screen.split);
    assert_eq!(screen.ask(Input::Click(slot(Bar::Upper, 1))), None);
    play(&mut screen, 510, Input::Click(slot(Bar::Upper, 1)));
    assert!(screen.split && screen.window().is_none());
    // A portrait's select as ever; the heroes' swap nothing, by a click or by Space.
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    screen.wait();
    play(&mut screen, 290, Input::Pointer(LOWER));
    assert_eq!(screen.ask(Input::Click(LOWER)), None);
    play(&mut screen, 300, Input::Click(LOWER));
    assert_eq!(screen.portrait, Some(Bar::Lower));
    play(&mut screen, 320, Input::Pointer(UPPER));
    assert_eq!(screen.ask(Input::Click(UPPER)), None);
    play(&mut screen, 400, Input::Click(UPPER));
    assert_eq!((screen.taken(), screen.portrait), (0, Some(Bar::Lower)));
    assert_eq!(screen.ask(Input::KeyUp(Key::Space)), None);
    play(&mut screen, 500, Input::KeyUp(Key::Space));
    assert_eq!(screen.taken(), 0);
}

#[test]
fn a_window_holds_the_screen_until_its_host_closes_it() {
    let (p, b, t) = (panel(), bar(), texts());
    let moved = [[-1, 0], [-1, 0], [-1, 0], [6, 2], [-1, 0], [-1, 0], [-1, 0]];
    let facts = vec![after(side("Valeska", &moved), side("Ryland", &VISITOR))];
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, facts, (&p, &b, &t));
    // The selected stack clicked again: the creature dialog, the procedure held.
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 0)));
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 0)));
    assert_eq!(screen.window(), Some(Window::Creature));
    assert!(at(&screen, 400).contains(&"top creature".to_string()));
    // Its idle tick takes the frames' deadline, 100 ms on (castle-dismiss's `600 due 700`).
    assert!(at(&screen, 400).contains(&"due 500".to_string()));
    let counters = screen.counters();
    // Its host's inputs ask nothing and do nothing but the mouse's point; no frame step, its
    // ticks moving the deadline on.
    assert_eq!(screen.ask(Input::Click(slot(Bar::Upper, 0))), None);
    play(&mut screen, 600, Input::Click([162, 273]));
    play(&mut screen, 602, Input::Press([100, 100]));
    play(&mut screen, 604, Input::Release([110, 100]));
    play(&mut screen, 606, Input::RightPress([120, 100]));
    play(&mut screen, 608, Input::RightRelease([130, 100]));
    play(&mut screen, 609, Input::KeyDown(Key::Return));
    assert_eq!(screen.pointer, [130, 100]);
    play(&mut screen, 610, Input::Pointer([162, 273]));
    assert_eq!(screen.pointer, [162, 273]);
    assert_eq!(screen.counters(), counters);
    assert!(at(&screen, 500).contains(&"due 600".to_string()));
    assert_eq!(screen.deadline, 700);
    // Its question, the cursor it sets, its change, its close with its command's facts.
    screen.window_cursor(610, 1);
    // The frame alone: the cursor where the poll drew it.
    let framed = |t: u32| at(&screen, t).iter().any(|l| l.starts_with("cursor 0 1 "));
    assert!(framed(610));
    let lines = screen.lines().len();
    screen.window_cursor(610, 1);
    assert_eq!(screen.lines().len(), lines);
    play(&mut screen, 640, Input::Pointer([162, 273]));
    screen.window_asks(640, true);
    assert!(at(&screen, 640).contains(&"top message".to_string()));
    assert!(at(&screen, 640).contains(&"cursor 0 0 162 273".to_string()));
    // The dialog's tick waits under its question (E24 M7 T6d3: `castle-upgrade`'s No at 810, the
    // tick due at 800 run then) and runs at its close.
    play(&mut screen, 720, Input::Pointer([162, 273]));
    assert!(at(&screen, 700).is_empty());
    assert_eq!(screen.deadline, 700);
    screen.window_asks(720, false);
    assert!(at(&screen, 720).contains(&"top creature".to_string()));
    assert!(at(&screen, 720).contains(&"due 800".to_string()));
    // The cursor before the question back (its frame 1).
    assert!(
        at(&screen, 720)
            .iter()
            .any(|l| l.starts_with("cursor 0 1 "))
    );
    screen.window_changed(720);
    assert_eq!(screen.changes().last(), Some(&720));
    // Asked again, its Yes closing the dialog: the cursor before it back too.
    play(&mut screen, 760, Input::Pointer([162, 273]));
    screen.window_asks(760, true);
    play(&mut screen, 790, Input::Pointer([162, 273]));
    screen.window_closed(790, true).unwrap();
    assert!(
        at(&screen, 790)
            .iter()
            .any(|l| l.starts_with("cursor 0 1 "))
    );
    assert_eq!(screen.window(), None);
    assert_eq!(screen.taken(), 1);
    assert!(at(&screen, 790).contains(&"top town".to_string()));
    assert_eq!(screen.selected, None);
    assert_eq!(screen.status, "Empty");
    // The town's procedure again: its step at the deadline the tick left (castle-dismiss's 700).
    screen.play(&[], 800).unwrap();
    assert_eq!(screen.deadline, 950);
    assert_ne!(screen.counters(), counters);
    // No window: its close does nothing.
    screen.window_closed(800, false).unwrap();
    // The split dialog in Split's mode, the mode off at its opening; its command without facts
    // refused, its close without one taken.
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 0)));
    play(&mut screen, 320, Input::Click([768, 397]));
    play(&mut screen, 400, Input::Click(slot(Bar::Upper, 1)));
    assert_eq!(screen.window(), Some(Window::Split));
    assert!(at(&screen, 400).contains(&"split 0".to_string()));
    assert!(at(&screen, 400).contains(&"top split".to_string()));
    // Its frames the split mode's still (castle-split-bars at 800), no tick of its own.
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(state(&shown, 0x74));
    let deadline = screen.deadline;
    play(&mut screen, 900, Input::Pointer([447, 222]));
    assert_eq!(screen.deadline, deadline);
    let err = screen.window_closed(900, true).unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 900 ms: a window's command without the facts after it is not modelled yet"
    );
    // Its close without a command: the hover at no item, the status emptied, the frames gone.
    screen.window_closed(900, false).unwrap();
    assert_eq!(screen.window(), None);
    assert_eq!(screen.status, "");
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!state(&shown, 0x74));
}

#[test]
fn the_hero_screen_holds_the_screen_and_its_close_takes_its_moves() {
    // E24 M7 T6d3 (design-m7 §7.52; recorded, `hero-screen`): the selected portrait clicked again,
    // the hero screen over the screen, the town's procedure held with its deadline kept; its
    // close the click's end, the facts after its move, the hover at the click's point, the
    // overdue steps at once.
    let (p, b, t) = (panel(), bar(), texts());
    let moved = [[-1, 0], [0, 10], [4, 5], [-1, 0], [-1, 0], [-1, 0], [-1, 0]];
    let facts = vec![after(side("Valeska", &GARRISON), side("Ryland", &moved))];
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, facts, (&p, &b, &t));
    play(&mut screen, 400, Input::Click(LOWER));
    assert_eq!(screen.ask(Input::Click(LOWER)), Some(Ask::Hero(Bar::Lower)));
    play(&mut screen, 600, Input::Click(LOWER));
    assert_eq!(screen.window(), Some(Window::Hero));
    assert!(at(&screen, 600).contains(&"top hero".to_string()));
    assert_eq!(screen.deadline, 750);
    let counters = screen.counters();
    // Its inputs the host's, the screen keeping the mouse's point; no step, no tick.
    assert_eq!(screen.ask(Input::KeyUp(Key::Escape)), None);
    play(&mut screen, 900, Input::Click([108, 524]));
    play(&mut screen, 1200, Input::KeyDown(Key::Escape));
    play(&mut screen, 1210, Input::KeyUp(Key::Escape));
    assert_eq!(screen.pointer, [108, 524]);
    assert_eq!(
        (screen.counters(), screen.deadline),
        (counters.clone(), 750)
    );
    // Escape's release closes it, a move made in it: the facts after it, nothing selected, the
    // hover at the portrait (its select), the steps due (two: 750 late, then 1 210's).
    screen.window_closed(1210, true).unwrap();
    assert_eq!(screen.window(), None);
    assert_eq!(screen.taken(), 1);
    assert!(at(&screen, 1210).contains(&"top town".to_string()));
    assert_eq!((screen.portrait, screen.selected), (None, None));
    assert_eq!(screen.status, "Select Ryland (visiting)");
    assert_eq!(screen.deadline, 1360);
    let steps = at(&screen, 1210);
    assert_eq!(
        steps.iter().filter(|l| l.starts_with("counters")).count(),
        2
    );
    // The garrison hero's closed with no move: no facts taken.
    play(&mut screen, 1500, Input::Click(UPPER));
    play(&mut screen, 1700, Input::Click(UPPER));
    assert_eq!(screen.window(), Some(Window::Hero));
    screen.window_closed(2010, false).unwrap();
    assert_eq!(screen.taken(), 1);
    assert_eq!(screen.status, "Select Valeska (in garrison)");
}

#[test]
fn the_right_presses_on_the_bars_hold_the_hosts_windows() {
    // E24 M7 T6d3 (design-m7 §7.50, §7.52; recorded, `hero-right`): `town_screen_bars_right`.
    let (p, b, t) = (panel(), bar(), texts());
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    // A portrait's frame with its hero the quick view, a stack its held creature dialog; an empty
    // slot, the view and another item nothing.
    let right = |screen: &Screen<'_>, point| screen.ask(Input::RightPress(point));
    assert_eq!(right(&screen, UPPER), Some(Ask::Quick(Bar::Upper)));
    assert_eq!(right(&screen, LOWER), Some(Ask::Quick(Bar::Lower)));
    let pikemen = (Bar::Lower, 0);
    assert_eq!(
        right(&screen, slot(Bar::Lower, 0)),
        Some(Ask::Held(pikemen))
    );
    assert_eq!(right(&screen, slot(Bar::Lower, 1)), None);
    assert_eq!(right(&screen, id_point()), None);
    assert_eq!(right(&screen, [768, 397]), None);
    // A selection kept through them.
    play(&mut screen, 300, Input::Click(slot(Bar::Upper, 0)));
    // The quick view: the town's procedure held, its release the host's; at its close the town
    // again, its steps due at once, no hover (the press's ran) and the selection kept.
    play(&mut screen, 400, Input::RightPress(LOWER));
    assert_eq!(screen.window(), Some(Window::Quick));
    assert!(at(&screen, 400).contains(&"top other".to_string()));
    let status = screen.status.clone();
    play(&mut screen, 700, Input::RightRelease(LOWER));
    assert_eq!(screen.window(), Some(Window::Quick));
    assert_eq!(screen.deadline, 450);
    play(&mut screen, 701, Input::Pointer(slot(Bar::Upper, 1)));
    screen.window_closed(701, false).unwrap();
    assert_eq!(screen.window(), None);
    assert!(at(&screen, 701).contains(&"top town".to_string()));
    assert_eq!(screen.deadline, 851);
    assert_eq!(screen.status, status);
    assert_eq!(screen.selected, Some((Bar::Upper, 0)));
    // A stack's: the creature dialog held.
    play(&mut screen, 800, Input::RightPress(slot(Bar::Lower, 2)));
    assert_eq!(screen.window(), Some(Window::Held));
    assert!(at(&screen, 800).contains(&"top creature".to_string()));
    screen.window_closed(900, false).unwrap();
    assert_eq!(screen.window(), None);
    // An empty slot's and a frame's without its hero: nothing.
    play(&mut screen, 1000, Input::RightPress(slot(Bar::Lower, 1)));
    assert_eq!(screen.window(), None);
    play(&mut screen, 1100, Input::RightRelease(slot(Bar::Lower, 1)));
    let mut screen = heroes((own(&GARRISON), NOBODY), Vec::new(), (&p, &b, &t));
    assert_eq!(screen.ask(Input::RightPress(UPPER)), None);
    play(&mut screen, 300, Input::RightPress(UPPER));
    assert_eq!(screen.window(), None);
}

/// Split's button.
const SPLIT_BUTTON: [i32; 2] = [768, 397];

/// Two towns, the first shown with both heroes, `before` played from 300 on (20 ms apart), then
/// Down's release at 400: a switch to the second, its heroes the other way round.
fn switched<'a>(
    before: &[Input],
    (panel, bar, texts): (
        &'a h3_ui::ui::Dialog,
        &'a h3_ui::ui::Dialog,
        &'a h3_ui::text::Catalogue,
    ),
) -> Screen<'a> {
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut opening = heroes(bars, Vec::new(), (panel, bar, texts)).opening;
    opening.towns = 2;
    opening.town.place = Some(0);
    let mut next = after(side("Ryland", &VISITOR), side("Valeska", &GARRISON));
    next.place = Some(1);
    opening.after = vec![next];
    let mut screen = Screen::open(opening);
    for (n, input) in (0..).zip(before) {
        play(&mut screen, 300 + 20 * n, *input);
    }
    play(&mut screen, 400, Input::KeyUp(Key::Down));
    screen
}

#[test]
fn a_switch_loads_the_new_towns_bars_with_nothing_selected() {
    // E24 M7 T8 (R1-3): `town_screen_load` builds the bars again and clears the selection
    // (0x5C6D17 to 0x5C6D35) and disables Split, at a switch's load as at the opening's; the
    // split mode +0x1C4 it leaves, which ends the original there (MCL-Q321): ours ends the mode
    // with the selection. Town B shows no frame and Split disabled, and its clicks ask no
    // move of a stack or a hero never selected there.
    let (p, b, t) = (panel(), bar(), texts());
    // A stack selected: kept until the load (the old screen fades out with its frame).
    let mut screen = switched(&[Input::Click(slot(Bar::Upper, 0))], (&p, &b, &t));
    assert!(screen.switching());
    screen.play(&[], 549).unwrap();
    assert_eq!(screen.selected, Some((Bar::Upper, 0)));
    screen.play(&[], 550).unwrap();
    assert_eq!((screen.selected, screen.portrait), (None, None));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.states.contains_key(&id::SPLIT));
    assert!((0x73..0x7A).chain(0x8C..0x93).all(|id| !state(&shown, id)));
    screen.play(&[], 700).unwrap();
    assert!(!screen.switching());
    assert_eq!(screen.ask(Input::Click(slot(Bar::Upper, 1))), None);
    play(&mut screen, 720, Input::Pointer(slot(Bar::Upper, 2)));
    assert_eq!(screen.status, "Select Griffins (in garrison)");
    // A portrait selected: none from the load; B's other portrait asks no heroes' move.
    let mut screen = switched(&[Input::Click(LOWER)], (&p, &b, &t));
    assert_eq!(screen.portrait, Some(Bar::Lower));
    screen.play(&[], 700).unwrap();
    assert_eq!(screen.portrait, None);
    assert_eq!(screen.ask(Input::Click(UPPER)), None);
    // Split's mode on: ended at the load, no frame drawn without a selection.
    let before = [
        Input::Click(slot(Bar::Upper, 0)),
        Input::Click(SPLIT_BUTTON),
    ];
    let mut screen = switched(&before, (&p, &b, &t));
    assert!(screen.split);
    screen.play(&[], 700).unwrap();
    assert_eq!((screen.selected, screen.split), (None, false));
    let split = |(at, kind, _): &&(u32, String, String)| *at > 320 && kind == "split";
    let ended: Vec<_> = screen.lines().iter().filter(split).collect();
    assert_eq!(ended.len(), 1);
    assert_eq!((ended[0].0, ended[0].2.as_str()), (550, "0"));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!((0x73..0x7A).chain(0x8C..0x93).all(|id| !state(&shown, id)));
    assert!(!shown.states.contains_key(&id::SPLIT));
}
