//! The host's dialogs in play (E27 M5 T1b, decision 79): the System Options button and its hotkey
//! ask the host for its dialog where the host takes it ([`Hosted::dialogs`]); the host closes it
//! and none asked at that millisecond is asked again; a host without it, a live view without a
//! host and a recording keep the button unbuilt, as before.

use super::*;

use crate::reach::Hosted;
use crate::replay::Replay;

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
    l.close_dialog(2, Some((4, [700, 300])));
    assert_eq!(l.dialog_asked(), None);
    let host = l.host.as_ref().unwrap();
    assert_eq!(
        (&host.closed[..], &host.closes[..]),
        (&[5, 2][..], &[(4, [700, 300])][..])
    );
    // The command at a millisecond closed already (a run from before it) asks nothing; a later
    // one asks again.
    l.command(2, panels::id::SYSTEM).unwrap();
    assert_eq!(l.dialog_asked(), None);
    l.command(6, panels::id::SYSTEM).unwrap();
    assert_eq!(l.dialog_asked(), Some(6));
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
    l.close_dialog(1, Some((1, [0, 0])));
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
        r.close_dialog(200, Some((400, [566, 495])));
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
