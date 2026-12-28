//! The split dialog's tests (E24 M6 T1b2): ten creatures of Castle's split from the hero screen
//! (its bounds none), and the meeting's bounds.

use alloc::string::String;
use alloc::vec::Vec;

use super::*;
use crate::edit::{BACKSPACE, HOME, LEFT, TAB, scan_of};

fn look() -> SplitLayout {
    SplitLayout {
        picture: String::from("GPuCrDiv.pcx"),
        towns: ["CrBkgNeu.pcx", "CrBkgCas.pcx"].map(String::from).to_vec(),
        font: String::from("bigfont.fnt"),
        status_font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        status: String::from("StatBar.pcx"),
        bar: scrollbar::Look {
            id: BAR,
            at: [21, 194],
            size: [257, 16],
            def: String::from("iGPCrDiv.def"),
            track: String::from("slider.pcx"),
            button: 16,
            step: 0,
        },
        ok: String::from("iOk6432.def"),
        cancel: String::from("iCancel.def"),
    }
}

fn split(counts: [u32; 2], keep: [u32; 2]) -> Split {
    Split {
        title: String::from("Split Pikemen"),
        def: String::from("CPKMAN.DEF"),
        town: Some(0),
        counts,
        keep,
    }
}

fn hints() -> Hints {
    Hints {
        ok: String::from("Split Pikemen"),
        cancel: String::from("Cancel"),
    }
}

fn opened(counts: [u32; 2], keep: [u32; 2]) -> Open {
    opened_in(counts, keep, Bugs::Original)
}

fn opened_in(counts: [u32; 2], keep: [u32; 2], bugs: Bugs) -> Open {
    let s = split(counts, keep);
    let layout = look();
    Open::new(layout_of(&s), &s, (layout.bar, bugs), hints())
}

fn layout_of(s: &Split) -> MessageBox {
    layout(&look(), s, (PLACE, 3))
}

/// The screen's point of the dialog's `[x, y]`.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

fn texts(open: &Open) -> [String; 2] {
    [SOURCE, TARGET].map(|id| open.window.message.shown.texts[&id].clone())
}

fn typed(open: &mut Open, keys: &str) {
    for c in keys.bytes() {
        let scan = scan_of(c).unwrap();
        assert_eq!(open.key(scan, "k"), Answer::Changed, "{c}");
    }
}

#[test]
fn the_items_are_the_executables_in_its_order() {
    let window = layout_of(&split([10, 0], [0, 0]));
    let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
    assert_eq!(
        ids,
        [
            BACKGROUND,
            TITLE,
            SOURCE_FRAME,
            TARGET_FRAME,
            SOURCE_CREATURE,
            TARGET_CREATURE,
            SOURCE,
            TARGET,
            BAR,
            STATUS_BACK,
            STATUS,
            OK,
            CANCEL
        ]
    );
    assert_eq!(
        (window.dialog.place, window.dialog.shadow),
        (PLACE, Some(SIZE))
    );
    assert_eq!(window.shown.players[&BACKGROUND], 3);
    assert_eq!(window.shown.texts[&TITLE], "Split Pikemen");
    assert_eq!(window.shown.texts[&STATUS], "");
    // Castle's frame under both, the creature standing on it.
    let Some(Item::Picture(frame)) = window.dialog.item(TARGET_FRAME) else {
        panic!("no frame");
    };
    assert_eq!(
        (frame.picture.as_str(), frame.at),
        ("CrBkgCas.pcx", [177, 54])
    );
    let Some(Item::Def(creature)) = window.dialog.item(SOURCE_CREATURE) else {
        panic!("no creature");
    };
    assert_eq!(
        (
            creature.group,
            creature.frame,
            creature.creature,
            creature.at
        ),
        (2, 0, true, [20, 54])
    );
    // A neutral creature's frame is the first.
    let mut neutral = split([1, 0], [0, 0]);
    neutral.town = None;
    let window = layout_of(&neutral);
    let Some(Item::Picture(frame)) = window.dialog.item(SOURCE_FRAME) else {
        panic!("no frame");
    };
    assert_eq!(frame.picture, "CrBkgNeu.pcx");
    assert_eq!(neutral.total(), 1);
}

#[test]
fn it_opens_with_the_bar_at_the_target_and_the_target_focused() {
    let open = opened([7, 3], [0, 0]);
    assert_eq!(open.counts(), [7, 3]);
    assert_eq!((open.bar().ticks(), open.bar().value()), (11, 3));
    assert_eq!(texts(&open), ["7", "3"].map(String::from));
    let [source, target] = open.edits();
    assert!(!source.focused() && target.focused());
    assert_eq!(target.caret(), 1);
    // The meeting's bounds: a tick fewer, the value less m₂.
    let open = opened([7, 3], [1, 1]);
    assert_eq!((open.bar().ticks(), open.bar().value()), (10, 2));
}

#[test]
fn the_bar_shares_the_creatures() {
    let mut open = opened([10, 0], [0, 0]);
    // The right arrow (its left edge at 21 + 257 - 16 = 262): drawn pressed, one at its release.
    assert_eq!(open.press(at([270, 200])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.counts(), [9, 1]);
    assert_eq!(texts(&open), ["9", "1"].map(String::from));
    // The track: the thumb dragged to the mouse, the value its nearest tick (travel 209 over ten
    // steps), then followed.
    assert_eq!(open.press(at([150, 200])), Answer::Changed);
    let dragged = open.counts();
    assert_eq!(
        dragged,
        [10 - open.bar().value() as u32, open.bar().value() as u32]
    );
    assert!(dragged[1] > 1 && dragged[1] < 10);
    // Past the bar's 40 pixels the move is not taken; over the track's end the last tick.
    assert_eq!(open.moved(at([400, 200])), Answer::Changed);
    assert_eq!(open.counts(), dragged);
    assert_eq!(open.moved(at([258, 200])), Answer::Changed);
    assert_eq!(open.counts(), [0, 10]);
    // Held: no hint, no edit's press.
    assert!(!open.hover(at([40, 270])));
    assert_eq!(open.press(at([60, 230])), Answer::Nothing);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(texts(&open), ["0", "10"].map(String::from));
    // The edits' carets at their texts' ends.
    assert_eq!(open.edits()[1].caret(), 2);
}

#[test]
fn a_typed_digit_is_appended_and_held_to_the_total() {
    let mut open = opened([10, 0], [0, 0]);
    typed(&mut open, "7");
    assert_eq!((open.counts(), open.bar().value()), ([3, 7], 7));
    // "75" is past the total.
    typed(&mut open, "5");
    assert_eq!(texts(&open), ["0", "10"].map(String::from));
    // BackSpace: "1".
    assert_eq!(open.key(Scan::plain(BACKSPACE), "b"), Answer::Changed);
    assert_eq!(open.counts(), [9, 1]);
    // A letter is dropped by `atoi`; Home and Left move the caret, which the texts set again put
    // back at the end.
    typed(&mut open, "a");
    assert_eq!(texts(&open), ["9", "1"].map(String::from));
    assert_eq!(open.key(Scan::plain(HOME), "h"), Answer::Changed);
    assert_eq!(open.key(Scan::plain(LEFT), "l"), Answer::Changed);
    assert_eq!(open.edits()[1].caret(), 1);
    // BackSpace on the last digit: "" is 0.
    assert_eq!(open.key(Scan::plain(BACKSPACE), "b"), Answer::Changed);
    assert_eq!(open.counts(), [10, 0]);
}

#[test]
fn a_press_on_an_edit_moves_the_focus() {
    let mut open = opened([6, 4], [0, 0]);
    assert_eq!(open.press(at([60, 230])), Answer::Changed);
    let [source, target] = open.edits();
    assert!(source.focused() && !target.focused());
    typed(&mut open, "2");
    // "62" past the total: the source takes all.
    assert_eq!(open.counts(), [10, 0]);
    assert_eq!(open.bar().value(), 0);
    // The client's profile: its own keys and typed characters.
    assert_eq!(open.caret_key(Caret::BackSpace), Answer::Changed);
    assert_eq!(open.counts(), [1, 9]);
    assert_eq!(open.typed('0'), Answer::Changed);
    assert_eq!(open.counts(), [10, 0]);
    // A key the edit does not take (Tab), and none without the focus.
    assert_eq!(open.key(Scan::plain(TAB), "t"), Answer::Nothing);
    open.edits[0].set_focus(false);
    assert_eq!(open.key(scan_of(b'1').unwrap(), "1"), Answer::Nothing);
    assert_eq!(open.caret_key(Caret::End), Answer::Nothing);
    assert_eq!(open.typed('1'), Answer::Nothing);
}

#[test]
fn the_status_line_names_the_ok_and_the_cancel() {
    let mut open = opened([10, 0], [0, 0]);
    let status = |open: &Open| open.window.message.shown.texts[&STATUS].clone();
    assert!(open.hover(at([40, 270])));
    assert_eq!(status(&open), "Split Pikemen");
    // The same item again: nothing.
    assert!(!open.hover(at([41, 271])));
    assert!(open.hover(at([240, 270])));
    assert_eq!(status(&open), "Cancel");
    assert!(open.hover(at([150, 100])));
    assert_eq!(status(&open), "");
    assert!(open.hover([0, 0]));
    assert_eq!(status(&open), "");
}

#[test]
fn the_ok_holds_the_target_to_the_bounds() {
    let mut open = opened([10, 0], [0, 0]);
    typed(&mut open, "4");
    assert_eq!(open.press(at([40, 270])), Answer::Changed);
    assert_eq!(open.release(), Answer::Ok([6, 4]));
    // The meeting's: the source keeps one, the target takes one.
    let mut open = opened([10, 0], [1, 1]);
    assert_eq!(open.counts(), [10, 0]);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Ok([9, 1]));
    let mut open = opened([1, 9], [1, 1]);
    typed(&mut open, "0");
    assert_eq!(open.counts(), [0, 10]);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Ok([1, 9]));
    // The Cancel, by Escape.
    assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Changed);
    assert_eq!(open.key_up("e"), Answer::Cancel);
}

#[test]
fn the_draws_hold_the_edits_and_the_bar() {
    let open = opened([10, 0], [0, 0]);
    let draws = open.draws("PLAYERS.PAL");
    let carets: Vec<Option<u32>> = draws
        .iter()
        .filter_map(|d| match d {
            Draw::Edit { caret, .. } => Some(*caret),
            _ => None,
        })
        .collect();
    assert_eq!(carets, [None, Some(1)]);
    let bar: Vec<&Draw> = draws
        .iter()
        .filter(|d| matches!(d, Draw::Button { def, .. } if def == "iGPCrDiv.def"))
        .collect();
    assert_eq!(bar.len(), 3);
}

#[test]
fn atoi_reads_the_leading_number() {
    for (text, n) in [
        ("", 0),
        ("17", 17),
        ("7a", 7),
        ("a7", 0),
        ("  -3", -3),
        ("+12x", 12),
        ("99999999999999999999999", i64::MAX),
    ] {
        assert_eq!(atoi(text), n, "{text}");
    }
}

#[test]
fn a_held_button_takes_the_keys_and_the_background_nothing() {
    let mut open = opened([10, 0], [0, 0]);
    // The background: no item takes the press.
    assert_eq!(open.press(at([150, 30])), Answer::Nothing);
    // The OK held by the mouse: its own loop takes no key.
    assert_eq!(open.press(at([40, 270])), Answer::Changed);
    assert_eq!(open.caret_key(Caret::BackSpace), Answer::Nothing);
    assert_eq!(open.typed('3'), Answer::Nothing);
    assert_eq!(open.key(scan_of(b'3').unwrap(), "3"), Answer::Nothing);
    assert_eq!(open.press(at([150, 200])), Answer::Nothing);
    assert_eq!(open.moved(at([150, 30])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.counts(), [10, 0]);
}

#[test]
fn a_drag_back_to_the_start_shares_again_in_the_client_s_profile_alone() {
    // CLT-Q198 (c): one at the target typed to three, the thumb dragged back to the tick before.
    for (bugs, counts) in [(Bugs::Original, [7, 3]), (Bugs::Fixed, [9, 1])] {
        let mut open = opened_in([9, 1], [0, 0], bugs);
        assert_eq!(open.key(Scan::plain(BACKSPACE), "back"), Answer::Changed);
        typed(&mut open, "3");
        assert_eq!((open.counts(), open.bar().value()), ([7, 3], 3));
        // Backspace set the bar to 0 first: the tick before is 0's.
        open.bar.set_value(1);
        open.bar.set_value(3);
        assert_eq!(open.press(at([21 + 16 + 8 + 21, 200])), Answer::Changed);
        assert_eq!(open.bar().value(), 1);
        assert_eq!(open.counts(), counts, "{bugs:?}");
    }
}
