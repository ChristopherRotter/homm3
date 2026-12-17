//! The University dialog's tests (E24 M6 T6b): the map's and the town's, its slots' states, its
//! pages, its hover, presses, keys and right presses.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn s(text: &str) -> String {
    String::from(text)
}

fn look() -> UniversityLayout {
    UniversityLayout {
        background: s("univers1.pcx"),
        purchase: s("univers2.pcx"),
        building: s("univbldg.pcx"),
        town_building: s("hallelem.def"),
        title_font: s("medfont.fnt"),
        font: s("smalfont.fnt"),
        font_palette: s("game.pal"),
        skills: s("SecSkill.def"),
        bars: s("Univcolr.def"),
        resources: s("resource.def"),
        ok_box: s("box64x30.pcx"),
        buy_box: s("box64x32.pcx"),
        ok: s("iOkay.def"),
        buy: s("iBuy30.def"),
        cancel: s("iCancel.def"),
        pictures: s("secsk82.def"),
    }
}

fn texts() -> Texts {
    Texts {
        title: s("University"),
        clerk: s("The clerk."),
        known: s("known"),
        barred: s("barred"),
        no_room: s("no room"),
        level: s("Basic"),
        price: s("2000"),
        ok: [s("Leave"), s("Leave the university")],
        cancel: [s("Cancel"), s("Return")],
        gold: [s("Gold"), s("Resources")],
    }
}

fn skill(number: u16, slot: Slot) -> Skill {
    Skill {
        number,
        slot,
        name: format!("skill {number}"),
        description: format!("about {number}"),
        cost: format!("cost {number}"),
        tuition: format!("tuition {number}"),
        purchase: format!("purchase {number}"),
        learn: format!("learn {number}"),
    }
}

fn university(gold: u32, town: bool) -> University {
    University {
        skills: alloc::vec![
            skill(14, Slot::Open),
            skill(7, Slot::Known),
            skill(12, Slot::Barred),
            skill(3, Slot::NoRoom),
        ],
        price: 2000,
        gold,
        town,
    }
}

fn opened(gold: u32) -> Open {
    let u = university(gold, false);
    Open::new(layout(&look(), &u, &texts(), (PLACE, 2)), &u, &texts())
}

/// The screen's point at `at` from the dialog's corner.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

const ICON0: [i32; 2] = [60, 240];
const ICON1: [i32; 2] = [164, 240];
const ICON2: [i32; 2] = [270, 240];
const ICON3: [i32; 2] = [370, 240];
const OK_AT: [i32; 2] = [230, 330];
const BUY_AT: [i32; 2] = [160, 315];
const CANCEL_AT: [i32; 2] = [290, 315];

#[test]
fn the_map_s_dialog_is_laid_out_as_the_executable_builds_it() {
    let u = university(5000, false);
    let window = layout(&look(), &u, &texts(), (PLACE, 2));
    assert_eq!(window.dialog.place, PLACE);
    assert_eq!(window.dialog.shadow, Some(SIZE));
    // 4 + 5 per slot + 2 + 12 items.
    assert_eq!(window.dialog.items.len(), 4 + 20 + 2 + 12);
    let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
    assert_eq!(&ids[..4], &[BACKGROUND, TITLE, BUILDING, CLERK]);
    assert_eq!(&ids[4..9], &[104, 105, 106, NAMES, NAMES + 4]);
    assert_eq!(ids.last(), Some(&STATUS));
    assert!(matches!(&window.dialog.items[2], Item::Picture(p) if p.picture == "univbldg.pcx"));
    // The bars by the slots' states; the icons at Basic.
    let frame = |id: u16| match window.dialog.item(id) {
        Some(Item::Def(d)) => d.frame,
        _ => u32::MAX,
    };
    assert_eq!(
        [frame(104), frame(105), frame(108), frame(111), frame(115)],
        [45, 1, 0, 2, 2]
    );
    assert_eq!(window.shown.players.get(&BACKGROUND), Some(&2));
    assert_eq!(
        window.shown.texts.get(&(NAMES + 1)).map(String::as_str),
        Some("skill 7")
    );
    assert_eq!(
        window.shown.texts.get(&(NAMES + 5)).map(String::as_str),
        Some("Basic")
    );
    // The purchase's page hidden; the skills' shown.
    assert!(
        PURCHASE_PAGE
            .iter()
            .all(|&id| window.shown.state(id).hidden)
    );
    assert!(
        skills_page(4)
            .iter()
            .all(|&id| !window.shown.state(id).hidden)
    );
    assert_eq!(skills_page(9).len(), 4 + 20 + 2);
}

#[test]
fn the_town_s_dialog_shows_the_conflux_s_building() {
    let u = university(5000, true);
    let window = layout(&look(), &u, &texts(), (TOWN_PLACE, 0));
    assert_eq!(window.dialog.place, TOWN_PLACE);
    assert!(matches!(
        &window.dialog.items[2],
        Item::Def(d) if d.frame == TOWN_FRAME && d.at == [157, 41]
    ));
}

#[test]
fn the_icons_hints_tell_the_slots_states() {
    let mut open = opened(5000);
    assert!(open.hover(at(ICON0)));
    assert_eq!(open.status(), "cost 14");
    assert!(
        !open.hover(at([ICON0[0] + 1, ICON0[1]])),
        "the same item writes nothing"
    );
    assert!(open.hover(at(ICON1)));
    assert_eq!(open.status(), "known");
    assert!(open.hover(at(ICON2)));
    assert_eq!(open.status(), "barred");
    assert!(open.hover(at(ICON3)));
    assert_eq!(open.status(), "no room");
    assert!(open.hover(at(OK_AT)));
    assert_eq!(open.status(), "Leave");
    // A bar, the background: nothing to say.
    assert!(open.hover(at([30, 215])));
    assert_eq!(open.status(), "");
    // Off every item: the line kept.
    assert!(open.hover(at(ICON1)));
    assert!(!open.hover([5, 5]));
    assert_eq!(open.status(), "known");
    // A window over it forgotten: the same item written again.
    open.forget_hover();
    assert!(open.hover(at(ICON1)));
    assert_eq!(Slot::Open.frame(), 1);
}

#[test]
fn a_refused_slot_s_press_asks_its_box() {
    let mut open = opened(5000);
    assert_eq!(open.press(at(ICON1)), Answer::Refused(s("known")));
    assert_eq!(open.press(at(ICON2)), Answer::Refused(s("barred")));
    assert_eq!(open.press(at(ICON3)), Answer::Refused(s("no room")));
    assert_eq!(open.chosen(), None);
    // A bar, the background: nothing.
    assert_eq!(open.press(at([30, 215])), Answer::Nothing);
    assert_eq!(open.press([5, 5]), Answer::Nothing);
}

#[test]
fn a_learnable_slot_shows_its_purchase_and_buy_learns() {
    let mut open = opened(5000);
    assert!(open.hover(at(ICON0)));
    assert_eq!(open.press(at(ICON0)), Answer::Changed);
    assert_eq!(open.chosen(), Some(0));
    assert!(open.buys());
    // The status line kept, the purchase's texts and icon written.
    assert_eq!(open.status(), "cost 14");
    let shown = &open.window.shown;
    assert_eq!(shown.texts.get(&NAME).map(String::as_str), Some("skill 14"));
    assert_eq!(
        shown.texts.get(&TUITION).map(String::as_str),
        Some("tuition 14")
    );
    assert_eq!(shown.frames.get(&ICON), Some(&45));
    assert!(shown.state(OK).hidden && !shown.state(BUY).hidden);
    // The hover on the purchase's page.
    assert!(open.hover(at(BUY_AT)));
    assert_eq!(open.status(), "purchase 14");
    assert!(open.hover(at([220, 60])));
    assert_eq!(open.status(), "cost 14");
    assert!(open.hover(at([220, 215])));
    assert_eq!(open.status(), "Gold");
    assert!(open.hover(at(CANCEL_AT)));
    assert_eq!(open.status(), "Cancel");
    // The purchase's own icon and the gold take no press; Enter nothing there.
    assert_eq!(open.press(at([220, 60])), Answer::Nothing);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Nothing);
    // Buy clicked.
    assert_eq!(open.press(at(BUY_AT)), Answer::Changed);
    assert!(open.holds_mouse());
    assert!(
        !open.hover(at(CANCEL_AT)),
        "no hover while a button is held"
    );
    assert_eq!(open.right_press(at(CANCEL_AT)), Answer::Nothing);
    assert_eq!(open.press(at(CANCEL_AT)), Answer::Nothing);
    assert_eq!(open.moved(at(CANCEL_AT)), Answer::Changed);
    assert_eq!(open.moved(at(BUY_AT)), Answer::Changed);
    assert_eq!(open.release(), Answer::Learn(0));
    // The host's slots after it: the skills' page.
    open.learnt(
        &[Slot::Known, Slot::Known, Slot::Barred, Slot::NoRoom],
        3000,
    );
    assert_eq!(open.chosen(), None);
    assert_eq!(open.skills()[0].slot, Slot::Known);
    assert_eq!(open.window.shown.frames.get(&105), Some(&0));
    assert!(!open.window.shown.state(OK).hidden && open.window.shown.state(BUY).hidden);
    assert_eq!(open.press(at(ICON0)), Answer::Refused(s("known")));
}

#[test]
fn buy_is_disabled_without_the_price_and_passes_the_hover_on() {
    let mut open = opened(1999);
    assert_eq!(open.press(at(ICON0)), Answer::Changed);
    assert!(!open.buys());
    assert!(open.hover(at(BUY_AT)));
    assert_eq!(open.status(), "", "its box under it");
    assert_eq!(open.press(at(BUY_AT)), Answer::Nothing);
    // Its right press all the same, with the skill's picture.
    assert_eq!(
        open.right_press(at(BUY_AT)),
        Answer::Popup {
            text: s("learn 14"),
            skill: Some(0)
        }
    );
}

#[test]
fn cancel_and_escape_go_back_and_ok_leaves() {
    let mut open = opened(5000);
    assert_eq!(open.press(at(ICON0)), Answer::Changed);
    assert_eq!(open.press(at(CANCEL_AT)), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.chosen(), None);
    // A release with nothing held; off the button.
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.press(at(OK_AT)), Answer::Changed);
    assert_eq!(open.moved([5, 5]), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    // Escape on the purchase's page is Cancel's.
    assert_eq!(open.press(at(ICON0)), Answer::Changed);
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(
        open.key(Key::Cancel, "Escape"),
        Answer::Nothing,
        "held already"
    );
    assert_eq!(open.press(at(CANCEL_AT)), Answer::Nothing, "held already");
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert_eq!(open.chosen(), None);
    // Enter on the skills' page is OK's; let go, nothing; then clicked.
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Changed);
    assert_eq!(open.let_go(Some("Return")), Answer::Changed);
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Leave);
    // The right button's release ends a held button's loop.
    assert_eq!(open.press(at(OK_AT)), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Leave);
}

#[test]
fn the_right_button_holds_each_item_s_popup() {
    let mut open = opened(5000);
    let popup = |text: &str| Answer::Popup {
        text: s(text),
        skill: None,
    };
    assert_eq!(open.right_press(at(ICON1)), popup("about 7"));
    assert_eq!(open.right_press(at(OK_AT)), popup("Leave the university"));
    assert_eq!(open.right_press(at([30, 215])), Answer::Nothing);
    assert_eq!(open.right_press([5, 5]), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.press(at(ICON0)), Answer::Changed);
    assert_eq!(open.right_press(at([220, 60])), popup("about 14"));
    assert_eq!(open.right_press(at([220, 215])), popup("Resources"));
    assert_eq!(open.right_press(at(CANCEL_AT)), popup("Return"));
}

#[test]
fn a_dialog_of_fewer_skills_draws_its_slots_alone() {
    let mut u = university(5000, false);
    u.skills.truncate(2);
    let open = Open::new(layout(&look(), &u, &texts(), (PLACE, 2)), &u, &texts());
    assert_eq!(open.window.dialog.items.len(), 4 + 10 + 2 + 12);
    let draws = open.draws("PLAYERS.PAL");
    // The shadow's four, then the shown items' (the status line's text among them).
    assert!(draws.len() > 4 + 10);
}

#[test]
fn a_button_down_gives_its_press_sample_once_a_disabled_one_and_an_icon_none() {
    // E24 M7 T8b (`crate::press`): OK's press its `button.wav`, taken once, its release none; the
    // mouse off and back over it while held its own again; Enter's down its own; an icon's press
    // (a DEF picture) none; a disabled Buy none, Cancel's Escape its own.
    let sample = || alloc::vec![s(crate::press::SAMPLE)];
    let mut open = opened(5000);
    assert!(open.sounds().is_empty());
    open.press(at(OK_AT));
    assert_eq!(open.sounds(), sample());
    assert!(open.sounds().is_empty());
    open.moved([5, 5]);
    assert!(open.sounds().is_empty());
    open.moved(at(OK_AT));
    assert_eq!(open.sounds(), sample());
    open.moved([5, 5]);
    open.release();
    assert!(open.sounds().is_empty());
    open.key(Key::Ok, "Return");
    assert_eq!(open.sounds(), sample());
    open.let_go(Some("Return"));
    open.press(at(ICON1));
    open.press(at(ICON0));
    assert!(open.sounds().is_empty());
    let mut poor = opened(1999);
    poor.press(at(ICON0));
    poor.press(at(BUY_AT));
    assert!(!poor.buys() && poor.sounds().is_empty());
    poor.key(Key::Cancel, "Escape");
    assert_eq!(poor.sounds(), sample());
}
