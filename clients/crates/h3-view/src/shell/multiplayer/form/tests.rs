use super::*;

use crate::shell::menu::tests::font;
use crate::shell::multiplayer::tests::multiplayer;
use h3_ui::edit::Caret;

/// The dialog `which` as it opens over a dialog named Anna.
fn form(which: Which, bugs: Bugs) -> Form {
    let m = multiplayer(bugs);
    let dialog = match which {
        Which::HotSeat => m.dialogs.hot_seat.clone(),
        Which::Host | Which::Search => m.dialogs.host.clone(),
    };
    Form::new(which, dialog, "Anna", &m.texts, bugs)
}

fn typed(f: &mut Form, text: &str) {
    for c in text.chars() {
        assert!(f.typed(c, &font(8, 10)), "{c}");
    }
}

/// The labels drawn with a text, by item.
fn labels(f: &Form) -> Vec<(u16, String)> {
    f.draws("")
        .into_iter()
        .filter_map(|d| match d {
            Draw::Label { item, text, .. } if !text.is_empty() => Some((item.id, text)),
            _ => None,
        })
        .collect()
}

/// The edits drawn: their items, texts and carets.
fn edits(f: &Form) -> Vec<(u16, String, Option<u32>)> {
    f.draws("")
        .into_iter()
        .filter_map(|d| match d {
            Draw::Edit {
                item, text, caret, ..
            } => Some((item.id, text, caret)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_host_dialog_opens_with_its_session_s_name() {
    let mut f = form(Which::Host, Bugs::Fixed);
    assert_eq!((f.which(), f.context()), (Which::Host, Context::HostDialog));
    assert_eq!((f.first(), f.focus(), f.ok_enabled()), ("My Game", 0, true));
    assert_eq!(
        labels(&f),
        [
            (HOST_LABELS[0], String::from("Its name")),
            (HOST_LABELS[1], String::from("Secret")),
        ]
    );
    assert_eq!(
        edits(&f),
        [
            (SESSION, String::from("My Game"), Some(7)),
            (PASSWORD, String::new(), None),
        ]
    );
    // OK only while the name holds text, whatever the password does.
    for _ in 0..7 {
        assert!(f.edit_command(Some(Command::Edit(Caret::BackSpace))));
    }
    assert!(!f.ok_enabled());
    f.ring(true);
    typed(&mut f, "pw");
    assert!(!f.ok_enabled());
    f.ring(true);
    typed(&mut f, "x");
    assert!(f.ok_enabled());
    assert_eq!(f.names(), ["x", "pw"]);
}

#[test]
fn search_opens_empty_with_its_own_address_edit() {
    let f = form(Which::Search, Bugs::Fixed);
    assert_eq!((f.context(), f.first()), (Context::HostDialog, ""));
    assert!(!f.ok_enabled());
    assert_eq!(edits(&f)[0].0, ADDRESS);
    assert_eq!(edits(&f)[1].0, PASSWORD);
    assert_eq!(labels(&f)[0], (HOST_LABELS[0], String::from("Where")));
    assert_eq!(labels(&f)[1], (HOST_LABELS[1], String::from("Secret?")));
}

#[test]
fn the_edits_hold_the_originals_room_and_one_character_more_than_their_box() {
    // The original's room: 19 characters, the hot seat's 20.
    let mut f = form(Which::Search, Bugs::Original);
    for _ in 0..30 {
        f.edit_key(Scan::plain(0x1E), &font(8, 10));
    }
    assert_eq!(f.first().len(), 19);
    // E24 M8 T10 (`edit_key` 0x5BB05D, its off-by-one): 15 wide letters of 13 fill the box of 198.
    // The original's count loses the letter that breaks a word (`text_line_count`'s own bug, not in
    // the client's profile), so the 17th wraps the text; the next is taken and changes nothing, the
    // caret keys and BackSpace work on.
    let mut f = form(Which::Search, Bugs::Original);
    for _ in 0..30 {
        assert!(f.edit_key(Scan::plain(0x1E), &font(13, 10)));
    }
    assert_eq!((f.first().len(), edits(&f)[0].2), (17, Some(17)));
    assert!(f.edit_key(Scan::plain(edit::BACKSPACE), &font(13, 10)));
    assert_eq!(f.first().len(), 16);
    let mut f = form(Which::HotSeat, Bugs::Fixed);
    f.ring(true);
    for _ in 0..30 {
        f.typed('a', &font(100, 10));
    }
    assert_eq!(f.names()[1].len(), 20);
    // The client's address takes what its box of 198 holds and one more: 24 letters of 8 and one.
    let mut f = form(Which::Search, Bugs::Fixed);
    for _ in 0..30 {
        f.typed('a', &font(8, 10));
    }
    assert_eq!(f.first().len(), 25);
    assert!(!f.typed('a', &font(8, 10)));
    assert!(f.ok_enabled());
    // Words are broken as the text's drawer breaks them: a line of 13 letters and a word past it.
    let mut f = form(Which::Host, Bugs::Fixed);
    f.ring(true);
    for c in "one two three four five".chars() {
        f.typed(c, &font(13, 10));
    }
    assert_eq!(f.names()[1], "one two three fo");
    // A name of wide letters stops at the box before its room.
    let mut f = form(Which::Host, Bugs::Fixed);
    f.ring(true);
    for _ in 0..30 {
        f.typed('M', &font(13, 10));
    }
    assert_eq!(f.names()[1].len(), 16);
    // An edit its dialog does not place has no box to wrap in.
    f.part.dialog.items.clear();
    assert!(!f.wrapped(&font(1000, 10)));
}

#[test]
fn the_ring_and_the_buttons_are_the_dialogs_own() {
    let mut f = form(Which::Host, Bugs::Fixed);
    assert!(f.takes_key(None, Some(Command::Ring(true)), &font(8, 10)));
    assert_eq!(f.focus(), 1);
    assert!(f.takes_key(None, Some(Command::Ring(true)), &font(8, 10)));
    assert_eq!(f.focus(), 0);
    assert!(f.takes_key(None, Some(Command::Ring(false)), &font(8, 10)));
    assert_eq!(f.focus(), 1);
    // Enter with OK enabled is OK's hotkey (CLT-Q107's rule), disabled it moves on.
    let enter = Some(Command::Dialog(HOST_OK));
    assert!(!f.takes_key(None, enter, &font(8, 10)));
    assert_eq!(f.button_of(enter), Some(HOST_OK));
    let mut f = form(Which::Search, Bugs::Fixed);
    assert!(f.takes_key(None, enter, &font(8, 10)));
    assert_eq!(f.focus(), 1);
    assert_eq!(
        f.button_of(Some(Command::Dialog(HOST_CANCEL))),
        Some(HOST_CANCEL)
    );
    assert_eq!(f.button_of(Some(Command::Dialog(OK))), None);
    assert_eq!(f.button_of(None), None);
    // The original's Enter, Tab, Up and Down by scan code; Escape is the dialog's.
    let mut f = form(Which::Host, Bugs::Original);
    for (scan, focus) in [
        (Scan::plain(edit::RETURN), 1),
        (Scan::plain(edit::TAB), 0),
        (Scan::plain(edit::DOWN), 1),
        (Scan::plain(edit::UP), 0),
        (
            Scan {
                code: edit::TAB,
                shift: true,
            },
            1,
        ),
    ] {
        assert!(f.takes_key(Some(scan), None, &font(8, 10)));
        assert_eq!(f.focus(), focus);
    }
    assert!(!f.takes_key(Some(Scan::plain(edit::ESCAPE)), None, &font(8, 10)));
    assert!(!f.takes_key(None, None, &font(8, 10)));
}
