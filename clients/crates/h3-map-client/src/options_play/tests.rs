//! The adventure options hosted (E24 L8), over the town screen's tests' session
//! (`crate::play::tests`): on the installation's archives (skipped without them).

use h3_map_view::compose::FORMAT;

use super::*;

/// The keys the window takes, by the original's scan codes.
#[test]
fn the_keys_are_the_original_s() {
    let codes = [
        (Key::V, 0x2F),
        (Key::P, 0x19),
        (Key::I, 0x17),
        (Key::D, 0x20),
        (Key::R, 0x13),
        (Key::Return, RETURN),
        (Key::Escape, ESCAPE),
    ];
    for (key, scan) in codes {
        assert_eq!(code(key), Some(scan));
    }
    assert_eq!(code(Key::A), None);
}

/// What the window does with its inputs, `dialog` opened with Dig enabled.
pub(crate) fn played(dialog: &mut dyn Attended) {
    let event = |e| Input::Event(e, None);
    let mut screen = Screen::new(800, 600, FORMAT).unwrap();
    assert!(dialog.changed() && !dialog.hides_cursor());
    dialog.draw(&mut screen).unwrap();
    assert!(!dialog.changed());
    // Another point's hint, then the default cursor outside.
    dialog.input(&event(Event::Pointer(Some((300, 150)))), 0);
    assert!(dialog.changed() && dialog.cursor_frame() == Some(1));
    dialog.input(&event(Event::Pointer(Some((10, 10)))), 0);
    assert_eq!(dialog.cursor_frame(), Some(0));
    // Its help held by the right button.
    dialog.input(&event(Event::Pointer(Some((300, 266)))), 0);
    dialog.input(&event(Event::Key(Key::RightButton)), 0);
    assert!(dialog.hides_cursor());
    dialog.draw(&mut screen).unwrap();
    dialog.input(&event(Event::KeyUp(Key::RightButton)), 0);
    assert!(!dialog.hides_cursor() && dialog.closed().is_none());
    // A press off it, let go; a character, the pointer gone: nothing.
    let click = |down, at| event(Event::Click { down, at });
    dialog.input(&click(true, (300, 150)), 0);
    dialog.input(&event(Event::Pointer(Some((10, 10)))), 0);
    dialog.input(&click(false, (10, 10)), 0);
    dialog.input(&Input::Typed('d'), 0);
    dialog.input(&event(Event::Key(Key::A)), 0);
    assert!(dialog.closed().is_none());
    assert_eq!(dialog.sounds(), ["button.wav"]);
    // D digs at its release; nothing after.
    dialog.input(&event(Event::Key(Key::D)), 0);
    dialog.input(&event(Event::KeyUp(Key::D)), 0);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    assert_eq!(dialog.report(), ["the adventure options: Some(Dig)"]);
    dialog.input(&event(Event::Key(Key::Return)), 0);
    assert_eq!(dialog.sounds(), ["button.wav"]);
}
