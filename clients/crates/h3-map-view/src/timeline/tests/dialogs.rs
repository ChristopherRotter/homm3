//! The host's dialogs in play (E27 M5 T1b, decision 79): the System Options button and its hotkey
//! ask the host for its dialog where the host takes it ([`Hosted::dialogs`]); the host closes it
//! and none asked at that millisecond is asked again; a host without it, a live view without a
//! host and a recording keep the button unbuilt, as before.

use super::*;

use crate::reach::{Closing, Hosted};
use crate::replay::Replay;
use h3_ui::message::Style;

/// `choose-lists`' start, live with `host`.
fn play(host: Option<Hosted>) -> Start {
    let (start, _, _, _) = choosing("choose-lists");
    let mut play = start;
    play.live = true;
    play.host = host;
    play
}

/// A host that takes the system options.
fn dialogs() -> Hosted {
    Hosted {
        dialogs: true,
        ..Hosted::default()
    }
}

/// A dialog's close at `at` with the mouse at `point`, no box after it.
fn closing(at: u32, point: [i32; 2]) -> Closing {
    Closing {
        at,
        point,
        told: None,
        select: None,
        after: None,
        music: None,
    }
}

#[test]
fn the_system_options_ask_the_host_for_its_dialog_in_play() {
    let r = rules(Bugs::Original);
    let mut l = Loop::start(r.clone(), &play(Some(dialogs()))).unwrap();
    assert_eq!(l.dialog_asked(), None);
    // Its hotkey: the button pressed at the key's down, the dialog asked at its up.
    l.run(1, &[Action::Key(Hotkey::System)]).unwrap();
    assert_eq!(l.state(1).drawn.pressed, [panels::id::SYSTEM]);
    assert_eq!(l.dialog_asked(), None);
    l.run(2, &[Action::KeyUp(Hotkey::System)]).unwrap();
    assert!(l.state(2).drawn.pressed.is_empty());
    assert_eq!(l.dialog_asked(), Some(2));
    // Asked again before the host closed it: the first stays asked.
    l.command(3, panels::id::SYSTEM).unwrap();
    assert_eq!(l.dialog_asked(), Some(2));
    // Closed by the host: listed, the question cleared; another millisecond's close leaves it.
    l.close_dialog(5, None);
    assert_eq!(l.dialog_asked(), Some(2));
    l.close_dialog(2, Some(closing(4, [700, 300])));
    assert_eq!(l.dialog_asked(), None);
    let host = l.host.as_ref().unwrap();
    assert_eq!(
        (&host.closed[..], &host.closes[..]),
        (&[5, 2][..], &[(2, closing(4, [700, 300]))][..])
    );
    // The command at a millisecond closed already (a run from before it) asks nothing; a later
    // one asks again.
    l.command(2, panels::id::SYSTEM).unwrap();
    assert_eq!(l.dialog_asked(), None);
    l.command(6, panels::id::SYSTEM).unwrap();
    assert_eq!(l.dialog_asked(), Some(6));
}

#[test]
fn the_key_s_asks_for_save_s_screen_on_any_turn() {
    // E24 M8, design-m8 §8.63 (`adventure_key_down` 0x4094A3): at the key's down, no button
    // pressed, no test of the turn.
    let r = rules(Bugs::Fixed);
    let mut l = Loop::start(r.clone(), &play(Some(dialogs()))).unwrap();
    l.run(1, &[Action::Save, Action::Up]).unwrap();
    assert_eq!((l.dialog_asked(), l.save_asked()), (Some(1), true));
    assert!(l.state(1).drawn.pressed.is_empty());
    l.close_dialog(1, None);
    assert_eq!((l.dialog_asked(), l.save_asked()), (None, false));
    // Under the system options asked first: they stay what they were.
    l.command(2, panels::id::SYSTEM).unwrap();
    l.save(3).unwrap();
    assert_eq!((l.dialog_asked(), l.save_asked()), (Some(2), false));
    l.close_dialog(2, None);
    // It ends a walk, as every key down.
    assert!(Action::Save.ends_walk());
    // Nothing without its host; a recording's refused.
    let mut l = Loop::start(r.clone(), &play(None)).unwrap();
    l.run(1, &[Action::Save]).unwrap();
    assert!(l.dialog_asked().is_none() && !l.save_asked());
    let (start, _, _, _) = choosing("choose-lists");
    let mut l = Loop::start(r, &start).unwrap();
    let refused = Err(Unplayable::Command(panels::id::SYSTEM));
    assert_eq!(l.run(1, &[Action::Save]), refused);
    // On another player's turn over a server.
    let mut start = waiting::waiting_start();
    if let Some(host) = &mut start.host {
        host.dialogs = true;
    }
    let mut l = waiting::waiting(&start);
    l.run(3, &[Action::Save]).unwrap();
    assert_eq!((l.dialog_asked(), l.save_asked()), (Some(3), true));
    // Through the replay.
    let mut r = Replay::new(rules(Bugs::Fixed), &play(Some(dialogs())), BTreeMap::new()).unwrap();
    r.give(100, Action::Save);
    r.at(200).unwrap();
    assert_eq!((r.dialog_asked(), r.save_asked()), (Some(100), true));
    r.close_dialog(100, None);
    assert!(!r.save_asked());
}

#[test]
fn without_a_host_that_takes_them_the_system_options_stay_unbuilt() {
    let r = rules(Bugs::Original);
    // A host without the dialogs (the map client's own `play`), a live view without a host:
    // nothing.
    for host in [Some(Hosted::default()), None] {
        let mut l = Loop::start(r.clone(), &play(host)).unwrap();
        l.command(1, panels::id::SYSTEM).unwrap();
        assert_eq!(l.dialog_asked(), None);
    }
    // A recording's: refused, as before.
    let (start, _, _, _) = choosing("choose-lists");
    let mut l = Loop::start(r, &start).unwrap();
    assert_eq!(
        l.command(1, panels::id::SYSTEM),
        Err(Unplayable::Command(panels::id::SYSTEM))
    );
    // A close with no host: nothing listed.
    l.close_dialog(1, Some(closing(1, [0, 0])));
    assert!(l.host.is_none());
}

#[test]
fn the_replay_tells_the_dialog_asked_and_keeps_its_close_from_the_start() {
    let mut r = Replay::new(
        rules(Bugs::Original),
        &play(Some(dialogs())),
        BTreeMap::new(),
    )
    .unwrap();
    r.give(100, Action::Key(Hotkey::System));
    r.give(200, Action::KeyUp(Hotkey::System));
    r.at(300).unwrap();
    assert_eq!(r.dialog_asked(), Some(200));
    r.close_dialog(200, None);
    assert_eq!(r.dialog_asked(), None);
    // Run again from before the command (a later action given earlier): not asked again.
    r.give(150, Action::Pointer([400, 300]));
    r.at(400).unwrap();
    assert_eq!(r.dialog_asked(), None);
}

#[test]
fn a_dialog_s_close_draws_the_screen_whole_with_the_arrow_at_the_mouse() {
    // E27 M5 T2b1 (CLT-Q182 (b), `opt-rows`' `returned`): at the close's millisecond the status
    // bar's hint hidden (the original's profile; the client's draws the mouse's item's again off
    // the view, MCL-Q22) and the adventure cursor's arrow at the mouse's point, no mouse-over;
    // known from the start, a run again from before it draws it again.
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut r = Replay::new(rules(bugs), &play(Some(dialogs())), BTreeMap::new()).unwrap();
        r.give(100, Action::Pointer([700, 300]));
        r.give(150, Action::Key(Hotkey::System));
        r.give(200, Action::KeyUp(Hotkey::System));
        let before = r.at(300).unwrap();
        assert_eq!(r.dialog_asked(), Some(200));
        assert_ne!(before.drawn.hint, Hint::Empty);
        r.close_dialog(200, Some(closing(400, [566, 495])));
        let closed = r.at(400).unwrap();
        assert_eq!(closed.t, 400);
        assert_eq!(
            (closed.cursor.kind, closed.cursor.frame, closed.cursor.shown),
            (CURSOR_TYPE, 0, true)
        );
        assert_eq!(closed.cursor.at, rules(bugs).drawn_at([566, 495]));
        if bugs == Bugs::Original {
            assert_eq!(closed.drawn.hint, Hint::Empty);
        }
        // The screen before the close as it was.
        assert_eq!(r.at(399).unwrap().drawn.hint, before.drawn.hint);
        // Another millisecond's run passes no close.
        r.give(500, Action::Pointer([566, 495]));
        assert_eq!(r.at(500).unwrap().cursor.at, closed.cursor.at);
    }
}

/// The objects' steps, the palettes' and the view's corner of `l`.
fn moving(l: &Loop) -> (u32, u32, [i32; 2]) {
    (l.steps, l.ticks, [l.view.x, l.view.y])
}

#[test]
fn under_a_hosted_dialog_the_map_runs_the_tick_alone_until_its_close() {
    // E27 M5 T7 (decision 116, CLT-Q184): from the ask to the close no objects' step, no idle
    // redraw and no edge scroll (the mouse at the right edge), the palettes stepping; after the
    // close all of it again. With the host's graphics option the objects step and redraw, the
    // view still unscrolled.
    for animated in [false, true] {
        let host = Hosted {
            animated_under_dialogs: animated,
            ..dialogs()
        };
        let mut l = Loop::start(rules(Bugs::Original), &play(Some(host))).unwrap();
        l.run(1, &[Action::Key(Hotkey::System)]).unwrap();
        l.run(2, &[Action::KeyUp(Hotkey::System)]).unwrap();
        assert_eq!(l.dialog_asked(), Some(2));
        l.run(3, &[Action::Pointer([795, 300])]).unwrap();
        let before = moving(&l);
        let drawn = l.drawn().clone();
        for t in 4..=2_000 {
            l.run(t, &[]).unwrap();
        }
        let (steps, ticks, view) = moving(&l);
        assert_eq!(view, before.2, "{animated}");
        assert!(ticks >= before.1 + 9, "{animated}: the palettes step");
        if animated {
            assert!(steps >= before.0 + 10, "the objects step");
        } else {
            assert_eq!((steps, l.drawn()), (before.0, &drawn));
        }
        // Closed at 2 001 with the mouse still at the edge: the view scrolls, the objects step.
        l.close_dialog(2, Some(closing(2_001, [795, 300])));
        for t in 2_001..=2_400 {
            l.run(t, &[]).unwrap();
        }
        let (after, _, view) = moving(&l);
        assert_ne!(
            view, before.2,
            "{animated}: the edge scroll after the close"
        );
        assert!(after > steps, "{animated}");
    }
}

#[test]
fn a_run_again_keeps_the_map_still_from_the_ask_to_the_close() {
    // E27 M5 T7: the host's record pairs the ask with its close, so a run from before the ask (a
    // later action given earlier) stands still in between as the live run did.
    let mut r = Replay::new(
        rules(Bugs::Original),
        &play(Some(dialogs())),
        BTreeMap::new(),
    )
    .unwrap();
    r.give(100, Action::Key(Hotkey::System));
    r.give(200, Action::KeyUp(Hotkey::System));
    let asked = r.at(200).unwrap();
    let live = r.at(1_000).unwrap();
    assert_eq!(live.drawn, asked.drawn);
    r.close_dialog(200, Some(closing(1_000, [400, 300])));
    r.give(50, Action::Pointer([400, 300]));
    assert_eq!(r.at(999).unwrap().drawn.frames, asked.drawn.frames);
    // At and after the close the redraws come again.
    assert_ne!(r.at(1_400).unwrap().drawn.frames, asked.drawn.frames);
}

#[test]
fn no_turn_expires_under_a_hosted_dialog_until_its_close() {
    // E27 M5 T7 (decision 116): `seat-clock`'s turn ends at 60 001; a dialog asked at 59 000 and
    // closed at 61 000 shows the expiry's box at the close, the turn's warnings ticking meanwhile.
    let (mut start, ..) = seats::seated("seat-clock");
    start.live = true;
    start.host = Some(dialogs());
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=60_999 {
        let given: &[Action] = match t {
            58_999 => &[Action::Key(Hotkey::System)],
            59_000 => &[Action::KeyUp(Hotkey::System)],
            _ => &[],
        };
        l.run(t, given).unwrap();
    }
    assert_eq!(l.dialog_asked(), Some(59_000));
    assert!(l.boxed.is_none());
    l.close_dialog(59_000, Some(closing(61_000, [400, 300])));
    l.run(61_000, &[]).unwrap();
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
}

#[test]
fn a_close_s_box_shows_over_its_redraw_and_its_ok_looks_at_the_mouse_again() {
    // E27 M5 T7 (decision 116, B2): Save's GENRLTXT 351 given with the close opens over the
    // redraw (the status bar emptied, the default cursor's arrow, the map still under it); its OK
    // gives the hint at the mouse with no move (`scn-save`'s `map-2`).
    let laid = turns::laid("Game saved.", Style::Ok);
    let mut start = hovering_start(true);
    start.host = Some(dialogs());
    let mut r = Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    let monster = on(5, 4);
    r.give(100, Action::Pointer(monster));
    r.give(150, Action::Key(Hotkey::System));
    r.give(200, Action::KeyUp(Hotkey::System));
    let before = r.at(300).unwrap();
    assert_ne!(before.drawn.hint, Hint::Empty);
    let told = Closing {
        told: Some(Arc::clone(&laid)),
        select: None,
        ..closing(400, monster)
    };
    r.close_dialog(200, Some(told));
    let boxed = r.at(400).unwrap();
    assert_eq!(boxed.drawn.message.as_ref(), Some(&laid));
    assert_eq!(boxed.cursor.kind, DEFAULT_CURSOR);
    assert_eq!(boxed.drawn.hint, Hint::Empty);
    assert_eq!(r.at(1_000).unwrap().drawn.frames, boxed.drawn.frames);
    // Its OK (Enter): the box gone, the hint at the mouse's tile as before the dialog.
    r.give(1_000, Action::BoxKey(Key::Ok));
    r.give(1_001, Action::BoxKeyUp(Key::Ok));
    let closed = r.at(1_001).unwrap();
    assert_eq!(closed.drawn.message, None);
    assert_eq!(closed.cursor.kind, CURSOR_TYPE);
    assert_eq!(closed.drawn.hint, before.drawn.hint);
}

#[test]
fn a_dialog_asked_by_a_button_held_past_a_redraw_leaves_the_loop_a_run_again_has() {
    // E24 M8, design-m8 §8.63: the redraw the hold kept runs at the button's release, in the
    // millisecond that asks the dialog, live as when the loop runs again with its close known.
    let r = rules(Bugs::Fixed);
    for mut start in [waiting::waiting_start(), play(Some(dialogs()))] {
        start.live = true;
        let mut live = Replay::new(r.clone(), &start, BTreeMap::new()).unwrap();
        if !start.turns.is_empty() {
            live.give(1, Action::Key(Hotkey::EndTurn));
            live.give(2, Action::KeyUp(Hotkey::EndTurn));
        }
        let [left, top, ..] = r.panels.area(panels::id::SYSTEM).unwrap();
        live.give(100, Action::Press([left + 4, top + 4]));
        live.give(900, Action::Release([left + 4, top + 4]));
        let held = live.at(899).unwrap().drawn.frames;
        assert!(live.at(900).unwrap().drawn.frames > held);
        assert_eq!(live.dialog_asked(), Some(900));
        assert_eq!(live.at(3_000).unwrap().t, 900);
        let closing = closing(3_000, [left, top]);
        live.close_dialog(900, Some(closing.clone()));
        let host = start.host.as_mut().unwrap();
        host.closed.push(900);
        host.closes.push((900, closing));
        let mut whole = Replay::new(r.clone(), &start, live.actions().clone()).unwrap();
        for t in [900, 3_000, 3_500] {
            assert_eq!(live.at(t).unwrap(), whole.at(t).unwrap(), "{t}");
        }
    }
}
