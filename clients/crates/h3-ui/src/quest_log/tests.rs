//! The quest log's tests (E24 L9): its items, its rows and its bar, the OK.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn look() -> QuestLogLayout {
    QuestLogLayout {
        picture: String::from("QuestLog.pcx"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        bar: scrollbar::Look {
            id: BAR,
            at: [335, 112],
            size: [16, 343],
            def: String::from("OvButn2.def"),
            track: String::from("sliderV.pcx"),
            button: 16,
            step: 16,
        },
        ok: String::from("QLexit.def"),
    }
}

fn open(count: usize) -> Open {
    let quests = (0..count).map(|i| format!("Quest {i}")).collect();
    Open::new(&look(), quests, Bugs::Original)
}

/// A point of the dialog on the screen.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

/// The rows' texts, none for a row nothing was written into.
fn texts(open: &Open) -> Vec<Option<&str>> {
    let texts = &open.window.message.shown.texts;
    (0..ROWS)
        .map(|row| texts.get(&row_id(row)).map(String::as_str))
        .collect()
}

const DOWN: [i32; 2] = [343, 450];
const UP: [i32; 2] = [343, 115];
const BUTTON: [i32; 2] = [340, 486];

#[test]
fn laid_out_in_the_executables_order() {
    let message = layout(&look());
    let ids: Vec<u16> = message.dialog.items.iter().map(Item::id).collect();
    let mut expected = alloc::vec![BACKGROUND];
    expected.extend(1..=16);
    expected.extend([BAR, OK]);
    assert_eq!(ids, expected);
    assert_eq!((message.dialog.place, message.dialog.shadow), (PLACE, None));
    let areas: Vec<_> = message.dialog.items.iter().map(Item::area).collect();
    assert_eq!(areas[0], Some(([0, 0], [389, 535])));
    assert_eq!(areas[1], Some(([45, 122], [285, 20])));
    assert_eq!(areas[16], Some(([45, 422], [285, 20])));
    assert_eq!(areas[17], Some(([335, 112], [16, 343])));
    assert_eq!(areas[18], Some(([324, 470], [32, 32])));
    assert_eq!(row_id(usize::MAX), u16::MAX);
}

#[test]
fn few_quests_fill_the_first_rows_and_the_bar_never_moves() {
    let mut none = open(0);
    assert_eq!(texts(&none), [None; 16]);
    assert_eq!((none.bar().ticks(), none.quests().len()), (1, 0));
    assert_eq!(none.press(at(DOWN)), Answer::Changed);
    assert_eq!(none.release(), Answer::Changed);
    assert_eq!(none.first(), 0);

    let few = open(3);
    let shown = texts(&few);
    assert_eq!(
        shown[..3],
        [Some("Quest 0"), Some("Quest 1"), Some("Quest 2")]
    );
    assert_eq!(shown[3..], [None; 13]);
    assert_eq!(open(16).bar().ticks(), 1);
}

#[test]
fn the_bar_scrolls_the_rows_by_its_arrows_its_track_and_its_thumb() {
    let mut open = open(40);
    assert_eq!(open.bar().ticks(), 25);
    // The arrow steps at its release alone.
    assert_eq!(open.press(at(DOWN)), Answer::Changed);
    assert!(open.holds_mouse());
    assert_eq!(open.first(), 0);
    // Held, another press does nothing.
    assert_eq!(open.press(at(BUTTON)), Answer::Nothing);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!((open.first(), texts(&open)[0]), (1, Some("Quest 1")));
    assert_eq!(texts(&open)[15], Some("Quest 16"));
    // The track a page, to the last tick at most.
    for first in [17, 24] {
        open.press(at([343, 430]));
        open.release();
        assert_eq!(open.first(), first);
    }
    assert_eq!(texts(&open)[15], Some("Quest 39"));
    // The thumb dragged to the top.
    assert_eq!(open.press(at([343, 430])), Answer::Changed);
    assert_eq!(open.moved(at([343, 130])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!((open.first(), texts(&open)[0]), (0, Some("Quest 0")));
    open.press(at(UP));
    open.release();
    assert_eq!(open.first(), 0);
}

#[test]
fn the_ok_closes_it_by_the_mouse_and_by_enter_alone() {
    let mut open = open(2);
    // A row, the background and Escape do nothing.
    for point in [[60, 130], [10, 10]] {
        assert_eq!(open.press(at(point)), Answer::Nothing);
        assert_eq!(open.release(), Answer::Nothing);
    }
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Nothing);
    assert_eq!(open.key_up("Escape"), Answer::Nothing);
    assert!(open.sounds().is_empty());
    // Off the button the click is not given.
    assert_eq!(open.press(at(BUTTON)), Answer::Changed);
    assert!(open.holds_mouse());
    assert_eq!(open.moved(at([10, 10])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    open.press(at(BUTTON));
    assert_eq!(open.release(), Answer::Closed);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Closed);
    // Its three presses' samples (the ledger's `button_press`).
    assert!(!open.sounds().is_empty());
}

#[test]
fn drawn_its_items_then_its_bar() {
    let open = open(1);
    let draws = open.draws("");
    assert!(
        matches!(&draws[0], Draw::Picture { picture, x: 205, y: 32, player: None, .. }
        if picture == "QuestLog.pcx")
    );
    let bar = open.bar().draws(PLACE);
    assert_eq!(draws[draws.len() - bar.len()..], bar[..]);
}
