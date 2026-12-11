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
    // The portrait's select again; its click once more the hero screen, not modelled.
    play(&mut screen, 480, Input::Click(UPPER));
    assert_eq!((screen.portrait, screen.selected), (Some(Bar::Upper), None));
    let err = screen
        .play(&[timed(500, Input::Click(UPPER))], 500)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 500 ms: the hero screen is not modelled yet"
    );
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
    assert!(at(&screen, 610).contains(&"cursor 0 1 162 273".to_string()));
    let lines = screen.lines().len();
    screen.window_cursor(610, 1);
    assert_eq!(screen.lines().len(), lines);
    play(&mut screen, 640, Input::Pointer([162, 273]));
    screen.window_asks(640, true);
    assert!(at(&screen, 640).contains(&"top message".to_string()));
    assert!(at(&screen, 640).contains(&"cursor 0 0 162 273".to_string()));
    play(&mut screen, 650, Input::Pointer([162, 273]));
    screen.window_asks(650, false);
    assert!(at(&screen, 650).contains(&"top creature".to_string()));
    screen.window_changed(650);
    assert_eq!(screen.changes().last(), Some(&650));
    play(&mut screen, 690, Input::Pointer([162, 273]));
    screen.window_closed(690, true).unwrap();
    assert_eq!(screen.window(), None);
    assert_eq!(screen.taken(), 1);
    assert!(at(&screen, 690).contains(&"top town".to_string()));
    assert_eq!(screen.selected, None);
    assert_eq!(screen.status, "Empty");
    // The town's procedure again: its step at the deadline the tick left (castle-dismiss's 700).
    screen.play(&[], 700).unwrap();
    assert_eq!(screen.deadline, 850);
    assert_ne!(screen.counters(), counters);
    // No window: its close does nothing.
    screen.window_closed(700, false).unwrap();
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
