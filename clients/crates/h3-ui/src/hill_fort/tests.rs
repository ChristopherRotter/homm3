//! The Hill Fort's window's tests (E24 M6 T6e): its items, its rows by state, its hover, presses,
//! clicks and keys.

use alloc::string::String;
use alloc::vec::Vec;

use super::*;
use crate::edit::{ESCAPE, RETURN};
use crate::press::SAMPLE;

fn s(text: &str) -> String {
    String::from(text)
}

fn look() -> HillFortLayout {
    HillFortLayout {
        background: s("APhlftBk.pcx"),
        status: s("APhlftrt.pcx"),
        title_font: s("bigfont.fnt"),
        count_font: s("Verd10B.fnt"),
        font: s("smalfont.fnt"),
        font_palette: s("game.pal"),
        creatures: s("TwCrPort.def"),
        resources: s("smalres.def"),
        ok_box: s("Box64x30.pcx"),
        ok: s("iOkay.def"),
        rows: ["1y.def", "1g.def", "1r.def"].map(s),
        all: ["4y.def", "4g.def", "4r.def"].map(s),
    }
}

fn texts() -> Texts {
    Texts {
        title: s("Hill Fort"),
        free: s("Free"),
        none: s("N/A"),
        hero: s("Mephala the Ranger"),
        all: s("all"),
        row_told: ["row none", "row dear"].map(s),
        all_told: ["all none", "all dear"].map(s),
    }
}

fn row(creature: u16, count: u32, price: Price, standing: Standing) -> Row {
    Row {
        creature,
        count,
        price,
        standing,
        plural: alloc::format!("creatures {creature}"),
        upgrade: alloc::format!("upgrade {creature}"),
    }
}

/// Pikemen (free), an empty slot, Rogues (none), an Angel (gold and gems), Pegasi (too dear), two
/// empty slots; 2 243 gold and 2 gems.
fn fort(standing: Standing) -> HillFort {
    let angel = Price::Costs {
        gold: 2000,
        second: Some((5, 2)),
    };
    let pegasi = Price::Costs {
        gold: 56,
        second: None,
    };
    HillFort {
        portrait: s("HPL017Rn.pcx"),
        rows: [
            Some(row(0, 20, Price::Free, Standing::Affordable)),
            None,
            Some(row(143, 5, Price::None, Standing::NoUpgrade)),
            Some(row(12, 1, angel, Standing::Affordable)),
            Some(row(20, 3000, pegasi, Standing::TooDear)),
            None,
            None,
        ],
        sum: [0, 0, 0, 0, 0, 2, 2243],
        standing,
    }
}

fn open(standing: Standing, bugs: Bugs) -> Open {
    let place = (PLACE, 0);
    Open::new(&look(), (&fort(standing), &texts()), place, (None, bugs))
}

/// The screen's point `(x, y)` from the window's corner.
fn at(x: i32, y: i32) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

/// The centre of item `id` on the screen.
fn centre(open: &Open, id: u16) -> [i32; 2] {
    let ([x, y], [w, h]) = open
        .window
        .dialog
        .item(id)
        .and_then(Item::area)
        .expect("an item with a box");
    at(x + w / 2, y + h / 2)
}

fn text(open: &Open, id: u16) -> &str {
    open.window.shown.texts.get(&id).map_or("", String::as_str)
}

fn hidden(open: &Open, id: u16) -> bool {
    open.window.shown.state(id).hidden
}

#[test]
fn the_items_stand_in_the_executable_s_order() {
    let facts = (fort(Standing::Affordable), texts());
    let laid = |bugs: Bugs| layout(&look(), &facts.0, &facts.1, (PLACE, 3), bugs);
    let fixed = laid(Bugs::Fixed);
    let laid = laid(Bugs::Original);
    let ids: Vec<u16> = laid.dialog.items.iter().map(Item::id).collect();
    let mut wanted = alloc::vec![BACKGROUND, TITLE, PORTRAIT, STATUS, OK_BOX, OK];
    for k in 0..7 {
        wanted.extend([205 + k, 212 + k, 219 + k, 226 + k, 233 + k, 240 + k]);
    }
    for r in 0..7 {
        wanted.extend([247 + r, 254 + r]);
    }
    wanted.extend(261..268);
    wanted.push(ALL);
    assert_eq!(ids, wanted);
    assert_eq!((laid.dialog.place, laid.dialog.shadow), (PLACE, None));
    // Only OK's box in the viewing player's colours (the newer item 200); in the fixed profile the
    // background too, and nothing else differs.
    let players = |laid: &MessageBox| laid.shown.players.clone().into_iter().collect::<Vec<_>>();
    assert_eq!(players(&laid), [(OK_BOX, 3)]);
    assert_eq!(players(&fixed), [(BACKGROUND, 3), (OK_BOX, 3)]);
    assert_eq!(fixed.dialog, laid.dialog);
    let area = |id: u16| laid.dialog.item(id).and_then(Item::area);
    for (id, corner, size) in [
        (PORTRAIT, [30, 60], [58, 64]),
        (CREATURES, [107, 60], [58, 64]),
        (COUNTS + 1, [183, 107], [58, 64]),
        (GOLD + 6, [560, 128], [62, 18]),
        (SECOND + 6, [560, 148], [62, 18]),
        (SUM + 6, [560, 237], [62, 20]),
        (ROWS + 6, [563, 171], [58, 29]),
        (ALL, [30, 232], [58, 29]),
        (STATUS, [7, 322], [637, 19]),
        (OK, [294, 275], [64, 30]),
    ] {
        assert_eq!(area(id), Some((corner, size)), "{id}");
    }
}

#[test]
fn the_rows_show_their_prices_and_states() {
    let open = open(Standing::TooDear, Bugs::Original);
    let shown = &open.window.shown;
    assert_eq!(text(&open, COUNTS), "20");
    assert_eq!(text(&open, GOLD), "Free");
    assert_eq!(text(&open, GOLD + 2), "N/A");
    assert_eq!(text(&open, GOLD + 3), "2000");
    assert_eq!(text(&open, SECOND + 3), "2");
    assert_eq!(text(&open, GOLD + 4), "56");
    // An empty slot: nothing but its button, disabled, of the constructor's DEF.
    assert!(
        [CREATURES, COUNTS, GOLD_ICONS, SECOND_ICONS]
            .iter()
            .all(|id| hidden(&open, id + 1))
    );
    assert!(shown.state(ROWS + 1).disabled && !shown.defs.contains_key(&(ROWS + 1)));
    // A stack's gold's picture shown whatever its price, a second one only with its amount.
    assert!(
        (0..5)
            .filter(|k| *k != 1)
            .all(|k| !hidden(&open, GOLD_ICONS + k))
    );
    assert!(!hidden(&open, SECOND_ICONS + 3) && hidden(&open, SECOND_ICONS + 4));
    assert_eq!(shown.frames.get(&(SECOND_ICONS + 3)), Some(&5));
    assert_eq!(shown.frames.get(&(CREATURES + 3)), Some(&14));
    // The buttons' DEFs by state.
    let def = |id: u16| shown.defs.get(&id).map(String::as_str);
    assert_eq!(def(ROWS), Some("1g.def"));
    assert_eq!(def(ROWS + 2), Some("1y.def"));
    assert_eq!(def(ROWS + 4), Some("1r.def"));
    assert_eq!(def(ALL), Some("4r.def"));
    // The sum: only the resources it has.
    assert!((0..5).all(|r| hidden(&open, SUM_ICONS + r) && text(&open, SUM + r).is_empty()));
    assert_eq!((text(&open, SUM + 5), text(&open, SUM + 6)), ("2", "2243"));
    assert_eq!(open.fort().standing, Standing::TooDear);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
}

#[test]
fn an_upgraded_stack_leaves_its_second_amount_in_the_original_s_profile() {
    let mut after = fort(Standing::NoUpgrade);
    after.rows[3] = Some(row(13, 1, Price::None, Standing::NoUpgrade));
    after.sum = [0; RESOURCES];
    for (bugs, left) in [(Bugs::Original, "2"), (Bugs::Fixed, "")] {
        let mut open = open(Standing::Affordable, bugs);
        open.again(&after);
        assert_eq!(text(&open, GOLD + 3), "N/A");
        assert_eq!(text(&open, SECOND + 3), left);
        assert!(hidden(&open, SECOND_ICONS + 3));
        assert!(hidden(&open, SUM_ICONS + 6) && text(&open, SUM + 6).is_empty());
        assert_eq!(
            open.window.shown.defs.get(&ALL).map(String::as_str),
            Some("4y.def")
        );
    }
}

#[test]
fn the_status_line_names_the_item_entered() {
    let mut open = open(Standing::Affordable, Bugs::Original);
    assert_eq!((open.status(), open.cursor()), ("", None));
    for (point, line, cursor) in [
        (centre(&open, PORTRAIT), "Mephala the Ranger", 1),
        (centre(&open, ALL), "all", 1),
        // A creature's portrait but its foot, which the count's box covers.
        (at(110, 70), "creatures 0", 1),
        (at(110, 110), "", 0),
        (centre(&open, ROWS + 3), "upgrade 12", 1),
        // An empty slot's button takes no hover: the title under it.
        (centre(&open, ROWS + 1), "", 0),
        (centre(&open, OK), "", 0),
    ] {
        assert!(open.hover(point), "{line}");
        assert!(!open.hover(point), "{line}: entered already");
        assert_eq!((open.status(), open.cursor()), (line, Some(cursor)));
    }
    assert_eq!(open.hovered(), Some(OK));
    open.hover(centre(&open, ALL));
    // Off the window the line empties.
    assert!(open.hover([0, 0]));
    assert_eq!((open.status(), open.hovered()), ("", None));
}

#[test]
fn the_item_the_last_window_left_entered_silences_the_next_one_s_first_hint_in_the_original_s() {
    for (bugs, told, line) in [(Bugs::Original, false, ""), (Bugs::Fixed, true, "all")] {
        let mut last = open(Standing::Affordable, bugs);
        assert!(last.hover(centre(&last, ALL)));
        let facts = (&fort(Standing::Affordable), &texts());
        let mut next = Open::new(&look(), facts, (PLACE, 0), (last.hovered(), bugs));
        assert_eq!(next.hover(centre(&next, ALL)), told);
        assert_eq!(next.status(), line);
    }
}

#[test]
fn a_press_opens_the_hero_s_box_and_the_creatures_dialogs() {
    let mut open = open(Standing::Affordable, Bugs::Original);
    let hero = centre(&open, PORTRAIT);
    assert_eq!(open.press(hero), Answer::Told(s("Mephala the Ranger")));
    assert_eq!(
        open.right_press(hero),
        Answer::Popup(s("Mephala the Ranger"))
    );
    let creature = |slot: usize, held: bool| Answer::Creature { slot, held };
    assert_eq!(open.press(at(110, 70)), creature(0, false));
    // The count's box, down to beside the button.
    assert_eq!(open.right_press(at(110, 147)), creature(0, true));
    // The gold's text, an empty slot, off the window: nothing.
    for point in [centre(&open, GOLD), at(190, 70), [1, 1]] {
        assert_eq!(open.press(point), Answer::Nothing);
        assert_eq!(open.right_press(point), Answer::Nothing);
    }
    assert!(open.sounds().is_empty());
}

#[test]
fn a_click_acts_by_its_row_s_state() {
    for (standing, row_id, wanted) in [
        (Standing::Affordable, ROWS, Answer::Upgrade(0)),
        (Standing::Affordable, ROWS + 2, Answer::Told(s("row none"))),
        (Standing::Affordable, ROWS + 4, Answer::Told(s("row dear"))),
        (Standing::Affordable, ALL, Answer::All),
        (Standing::NoUpgrade, ALL, Answer::Told(s("all none"))),
        (Standing::TooDear, ALL, Answer::Told(s("all dear"))),
        (Standing::Affordable, OK, Answer::Leave),
    ] {
        let mut open = open(standing, Bugs::Original);
        let point = centre(&open, row_id);
        assert_eq!(open.press(point), Answer::Changed);
        // While the mouse holds it: no hover, no other press, no right press.
        assert!(!open.hover(centre(&open, PORTRAIT)));
        assert_eq!(open.press(point), Answer::Nothing);
        assert_eq!(open.right_press(centre(&open, PORTRAIT)), Answer::Nothing);
        assert_eq!(open.key(ALL_KEY, "A"), Answer::Nothing);
        assert_eq!(open.moved([0, 0]), Answer::Changed);
        assert_eq!(open.moved([0, 0]), Answer::Nothing);
        assert_eq!(open.moved(point), Answer::Changed);
        assert_eq!(open.release(), wanted);
        assert_eq!(open.sounds(), [SAMPLE, SAMPLE]);
        assert_eq!(open.release(), Answer::Nothing);
    }
    // The right button's release ends the mouse's hold as the left one's.
    let mut open = open(Standing::Affordable, Bugs::Original);
    open.press(centre(&open, OK));
    assert_eq!(open.right_release(), Answer::Leave);
    // An empty slot's button takes no press.
    assert_eq!(open.press(centre(&open, ROWS + 1)), Answer::Nothing);
}

#[test]
fn the_keys_press_the_buttons() {
    let mut open = open(Standing::Affordable, Bugs::Original);
    for (code, wanted) in [
        (ESCAPE, Answer::Leave),
        (RETURN, Answer::Leave),
        (ALL_KEY, Answer::All),
        (FIRST_KEY, Answer::Upgrade(0)),
        (FIRST_KEY + 3, Answer::Upgrade(3)),
        (FIRST_KEY + 4, Answer::Told(s("row dear"))),
    ] {
        assert_eq!(open.key(code, "k"), Answer::Changed);
        assert_eq!(open.key_up("other"), Answer::Nothing);
        assert_eq!(open.key_up("k"), wanted);
    }
    // An empty slot's, a key past the slots, another key.
    for code in [FIRST_KEY + 1, FIRST_KEY + 7, 0] {
        assert_eq!(open.key(code, "k"), Answer::Nothing);
    }
    // Let go without its click.
    open.key(ALL_KEY, "k");
    assert_eq!(open.let_go(Some("k")), Answer::Changed);
    assert_eq!(open.let_go(None), Answer::Nothing);
    assert_eq!(open.key_up("k"), Answer::Nothing);
}

#[test]
fn a_click_on_a_slot_emptied_meanwhile_changes_only_the_drawing() {
    // The host gives rows without the stack whose button the mouse holds.
    let mut open = open(Standing::Affordable, Bugs::Original);
    open.press(centre(&open, ROWS));
    let mut less = fort(Standing::Affordable);
    less.rows[0] = None;
    open.again(&less);
    assert_eq!(open.release(), Answer::Changed);
}
