//! The town list's tests (E24 M6 T5e part B): Town Portal's list of three towns and of ten.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn look() -> GateLayout {
    GateLayout {
        picture: String::from("TPGate.pcx"),
        selection: String::from("TPGateS.pcx"),
        title_font: String::from("bigfont.fnt"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        spell: String::from("SpellScr.def"),
        building: String::from("hallinfr.def"),
        bar: scrollbar::Look {
            id: BAR,
            at: [277, 120],
            size: [16, 258],
            def: String::from("OvButn2.def"),
            track: String::from("sliderV.pcx"),
            button: 16,
            step: 9,
        },
        ok: String::from("iOkay.def"),
        cancel: String::from("iCancel.def"),
    }
}

fn gate(count: usize, caller: Caller) -> Gate {
    Gate {
        caller,
        title: String::from("Town Portal"),
        subtitle: String::from("Select a destination"),
        towns: (0..count)
            .map(|i| Town {
                name: format!("Town {i}"),
                takes: i != 5,
            })
            .collect(),
    }
}

fn open(count: usize) -> Open {
    let gate = gate(count, Caller::TownPortal);
    let look = look();
    Open::new(
        layout(&look, &gate, (PLACE, 2)),
        &gate,
        (look.bar, Bugs::Original),
    )
}

/// Row `row`'s middle on the screen.
fn row_point(row: usize) -> [i32; 2] {
    let [x, y] = row_at(row);
    [PLACE[0] + x + 100, PLACE[1] + y + 10]
}

fn state(open: &Open, id: u16) -> State {
    open.window.message.shown.state(id)
}

#[test]
fn laid_out_in_the_executables_order() {
    let gate = gate(3, Caller::TownPortal);
    let message = layout(&look(), &gate, (PLACE, 2));
    let ids: Vec<u16> = message.dialog.items.iter().map(Item::id).collect();
    let mut expected = alloc::vec![BACKGROUND, TITLE, SUBTITLE];
    expected.extend((0..ROWS).map(row_id));
    expected.extend([SELECTION, PICTURE, BAR, OK, CANCEL]);
    assert_eq!(ids, expected);
    assert_eq!(message.dialog.shadow, Some(SIZE));
    assert_eq!(message.shown.players.get(&BACKGROUND), Some(&2));
    let def = |message: &MessageBox| {
        message.dialog.items.iter().find_map(|i| match i {
            Item::Def(d) => Some((d.def.clone(), d.frame, d.at)),
            _ => None,
        })
    };
    assert_eq!(
        def(&message),
        Some((Some(String::from("SpellScr.def")), 9, [111, 44]))
    );
    let castle = layout(&look(), &gate_of(Caller::CastleGate), (PLACE, 2));
    assert_eq!(
        def(&castle),
        Some((Some(String::from("hallinfr.def")), 22, [78, 40]))
    );
}

fn gate_of(caller: Caller) -> Gate {
    gate(1, caller)
}

#[test]
fn the_run_shows_the_first_rows_the_ok_disabled() {
    let open = open(3);
    assert!(state(&open, OK).disabled);
    assert!(state(&open, SELECTION).hidden);
    assert_eq!(open.bar().ticks(), 1);
    for row in 0..ROWS {
        assert_eq!(state(&open, row_id(row)).hidden, row >= 3, "row {row}");
    }
    let texts = &open.window.message.shown.texts;
    assert_eq!(texts.get(&row_id(2)).map(String::as_str), Some("Town 2"));
    assert_eq!(open.selected(), None);
}

#[test]
fn a_press_on_a_row_selects_its_town_and_enables_the_ok() {
    let mut open = open(3);
    assert_eq!(open.press(row_point(2)), Answer::Changed);
    assert_eq!(open.selected(), Some(2));
    assert!(!state(&open, OK).disabled);
    assert!(!state(&open, SELECTION).hidden);
    let at = open
        .window
        .message
        .dialog
        .items
        .iter()
        .find_map(|i| match i {
            Item::Picture(p) if p.id == SELECTION => Some(p.at),
            _ => None,
        });
    assert_eq!(at, Some([14, 151 + 50]));
    // The OK clicked answers the town's place.
    let ok = [PLACE[0] + 15 + 30, PLACE[1] + 402 + 15];
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.release(), Answer::Ok(2));
}

#[test]
fn row_0_is_chosen_at_once_and_nothing_between_the_rows() {
    let mut open = open(3);
    assert_eq!(open.press(row_point(0)), Answer::Changed);
    assert_eq!(open.selected(), Some(0));
    assert_eq!(open.press(row_point(1)), Answer::Changed);
    assert_eq!(open.selected(), Some(1));
    // Past the list's end and between the rows nothing.
    assert_eq!(open.press(row_point(4)), Answer::Nothing);
    let gap = [row_point(1)[0], PLACE[1] + 155 + 22];
    assert_eq!(open.press(gap), Answer::Nothing);
    assert_eq!(open.selected(), Some(1));
}

#[test]
fn enter_does_nothing_before_a_choice_and_escape_cancels() {
    let mut open = open(3);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Nothing);
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Cancel);
    let mut open = self::open(3);
    open.press(row_point(1));
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Ok(1));
}

#[test]
fn ten_towns_scroll_by_the_bars_arrow() {
    let mut open = open(10);
    assert_eq!(open.bar().ticks(), 2);
    assert!(!state(&open, row_id(8)).hidden);
    // A town that does not take the hero: colour 2, no press.
    let colour = |open: &Open, id: u16| {
        open.window
            .message
            .dialog
            .items
            .iter()
            .find_map(|i| match i {
                Item::Label(l) if l.id == id => Some(l.colour),
                _ => None,
            })
    };
    assert_eq!(colour(&open, row_id(5)), Some(2));
    assert_eq!(open.press(row_point(5)), Answer::Nothing);
    // The bottom arrow: pressed, then released a tick on.
    let arrow = [PLACE[0] + 277 + 8, PLACE[1] + 120 + 258 - 8];
    assert_eq!(open.press(arrow), Answer::Changed);
    assert_eq!(open.scroll(), 0);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.scroll(), 1);
    let texts = &open.window.message.shown.texts;
    assert_eq!(texts.get(&row_id(8)).map(String::as_str), Some("Town 9"));
    assert_eq!(colour(&open, row_id(4)), Some(2));
    assert_eq!(colour(&open, row_id(5)), Some(1));
    // The last town chosen on the last row.
    assert_eq!(open.press(row_point(8)), Answer::Changed);
    assert_eq!(open.selected(), Some(9));
    assert!(!open.draws("playrs.pal").is_empty());
}

#[test]
fn a_held_button_or_bar_takes_no_other_press_and_the_held_bar_follows_the_mouse() {
    let mut open = open(10);
    // The Cancel held: a press elsewhere nothing, its release cancels.
    let cancel = [PLACE[0] + 228 + 30, PLACE[1] + 402 + 15];
    assert_eq!(open.press(cancel), Answer::Changed);
    assert_eq!(open.press(row_point(1)), Answer::Nothing);
    assert_eq!(open.selected(), None);
    assert_eq!(open.release(), Answer::Cancel);
    // The thumb held and dragged to the track's foot: the last tick, the rows scrolled.
    let mut open = self::open(10);
    let thumb = [PLACE[0] + 277 + 8, PLACE[1] + 120 + 16 + 8];
    assert_eq!(open.press(thumb), Answer::Changed);
    assert_eq!(open.press(row_point(1)), Answer::Nothing);
    let foot = [thumb[0], PLACE[1] + 120 + 258 - 20];
    assert_eq!(open.moved(foot), Answer::Changed);
    assert_eq!(open.scroll(), 1);
    assert_eq!(open.release(), Answer::Changed);
    // A move with nothing held: nothing.
    assert_eq!(open.moved(row_point(2)), Answer::Nothing);
}

/// On another player's turn (E24 M7 T6e4, design-m8 §8.25) a row selects its town and the OK
/// stays disabled: neither its press, Enter nor its click chooses; the Cancel cancels.
#[test]
fn on_another_players_turn_a_row_selects_and_the_ok_is_never_enabled() {
    let mut open = open(3);
    open.wait();
    assert_eq!(open.press(row_point(1)), Answer::Changed);
    assert_eq!(open.selected(), Some(1));
    assert!(!state(&open, SELECTION).hidden);
    assert!(state(&open, OK).disabled);
    let ok = [PLACE[0] + 47, PLACE[1] + 417];
    assert_eq!(open.press(ok), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Cancel);
}

/// What the Castle Gate's OK leaves on the screen (E24 M7 T6e4, recorded, `gate-jump`): the dialog
/// as it opened but for its OK enabled, without its shadow and the selection's frame.
#[test]
fn the_ok_leaves_the_dialog_without_its_shadow_and_the_selections_frame() {
    let mut chosen = open(3);
    chosen.press(row_point(1));
    chosen.key(Key::Ok, "Return");
    let mut bare = open(3);
    bare.window.message.dialog.shadow = None;
    bare.window
        .message
        .shown
        .states
        .entry(OK)
        .or_default()
        .disabled = false;
    assert_eq!(chosen.left("PLAYERS.PAL"), bare.draws("PLAYERS.PAL"));
    assert!(chosen.draws("PLAYERS.PAL").len() > bare.draws("PLAYERS.PAL").len());
}
