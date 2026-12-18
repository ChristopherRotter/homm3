//! The market window's tests (E24 M6 T6d1): its screens' layouts, the picks, the pair's controls,
//! the rates, the bar, Max, Trade, the screens' buttons, the hover, the keys and the samples.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::*;

fn s(text: &str) -> String {
    String::from(text)
}

fn look() -> MarketLayout {
    MarketLayout {
        resources_background: s("TPMrkReS.pcx"),
        transfer_background: s("TPMrkPtS.pcx"),
        title_font: s("bigfont.fnt"),
        font: s("smalfont.fnt"),
        font_palette: s("game.pal"),
        resources: s("resource.def"),
        flags: s("crest58.def"),
        frame: s("TPMrkSe1.pcx"),
        recipient_frame: s("TPMrkSe2.pcx"),
        trade: s("TPMrkB.def"),
        max: s("TPMrkBu6.def"),
        to_resources: s("TPMrkBu5.def"),
        to_transfer: s("TPMrkBu1.def"),
        to_artifacts: s("TPMrkBu2.def"),
        to_creatures: s("TPMrkBu4.def"),
        ok: s("iOk6432.def"),
        status: s("StatBar.pcx"),
        bar: scrollbar::Look {
            id: BAR,
            at: [231, 490],
            size: [137, 16],
            def: s("iGPCrDiv.def"),
            track: s("slider.pcx"),
            button: 16,
            step: 0,
        },
    }
}

/// A Trading Post's: wood for gold one for 75, gold for mercury 1 667 for one, wood for ore 3
/// for one; Blue and Green the recipients.
fn market() -> Market {
    Market {
        title: s("Trading Post"),
        buttons: vec![(Screen::Resources, 1), (Screen::Transfer, 0)],
        treasury: [20, 10, 20, 10, 10, 10, 20_000],
        lots: BTreeMap::from([
            ((0, 6), Lot { give: 1, take: 75 }),
            (
                (6, 1),
                Lot {
                    give: 1667,
                    take: 1,
                },
            ),
            ((0, 2), Lot { give: 3, take: 1 }),
        ]),
        recipients: vec![1, 3],
    }
}

fn texts() -> Texts {
    let hints = |n: u16| Hints {
        trade: format!("trade {n}"),
        max: format!("max {n}"),
        ok: format!("exit {n}"),
        to: BTreeMap::from([(1 - n, format!("to {}", 1 - n))]),
    };
    Texts {
        kingdom: s("Kingdom"),
        available: s("Available"),
        players: s("Players"),
        welcome: s("welcome"),
        bargain: s("bargain"),
        give_away: s("give away"),
        more: s("more"),
        none: s("n/a"),
        names: core::array::from_fn(|r| format!("resource {r}")),
        colours: BTreeMap::from([(1, s("blue")), (3, s("green"))]),
        recipient: BTreeMap::from([(1, s("blue player")), (3, s("green player"))]),
        offers: BTreeMap::from([((0, 6), s("offer 0 6")), ((6, 1), s("offer 6 1"))]),
        gifts: BTreeMap::from([((3, 3), s("gift 3 green"))]),
        hints: BTreeMap::from([(0, hints(0)), (1, hints(1))]),
    }
}

fn opened(screen: Screen) -> Open {
    Open::new(&look(), (&market(), &texts()), screen, (PLACE, 2))
}

/// A point `[x, y]` from the window's corner, on the screen.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

/// The centre of item `id`, on the screen.
fn centre(open: &Open, id: u16) -> [i32; 2] {
    let ([x, y], [w, h]) = open.window.dialog.item(id).unwrap().area().unwrap();
    at([x + w / 2, y + h / 2])
}

fn text(open: &Open, id: u16) -> &str {
    open.window.shown.texts.get(&id).map_or("", String::as_str)
}

fn state(open: &Open, id: u16) -> State {
    open.window.shown.state(id)
}

fn click(open: &mut Open, id: u16) -> Answer {
    let point = centre(open, id);
    let pressed = open.press(point);
    if pressed != Answer::Nothing && pressed != Answer::Changed {
        return pressed;
    }
    match open.release() {
        Answer::Nothing => pressed,
        other => other,
    }
}

#[test]
fn screen_0_is_laid_out_as_the_executable_builds_it() {
    let open = opened(Screen::Resources);
    let dialog = &open.window.dialog;
    assert_eq!(dialog.place, PLACE);
    assert_eq!(dialog.shadow, Some(SIZE));
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0, 1, 2, 3, 11, 4, 12, 14, 15, 5, 17, 18, 20, 7];
    want.extend((21..28).chain(35..42).chain(28..35));
    want.extend((42..49).chain(77..84).chain(63..70));
    want.extend([BAR, STATUS_BAR, STATUS, OK]);
    assert_eq!(ids, want);
    let area = |id: u16| dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(area(GIVE + 2), ([203, 180], [74, 70]));
    assert_eq!(area(COUNTS + 6), ([124, 388], [66, 20]));
    assert_eq!(area(OFFERED + 2), ([512, 190], [32, 32]));
    assert_eq!(area(RATES + 3), ([328, 309], [66, 20]));
    assert_eq!(area(TAKE + 6), ([408, 338], [74, 70]));
    assert_eq!(area(MAX), ([228, 520], [64, 32]));
    assert_eq!(open.window.shown.players.get(&BACKGROUND), Some(&2));
    // As it opens: nothing picked.
    assert_eq!(text(&open, TITLE), "Trading Post");
    assert_eq!(text(&open, TRADER), "welcome");
    assert_eq!(text(&open, LEFT_HEADER), "Kingdom");
    assert_eq!(text(&open, RIGHT_HEADER), "Available");
    assert_eq!(text(&open, COUNTS + 6), "20000");
    assert_eq!(text(&open, RATES), "");
    assert!(state(&open, TRADE).disabled && state(&open, MAX).disabled);
    assert!(state(&open, BAR).disabled);
    for id in [
        GIVEN,
        GIVEN_AMOUNT,
        WANTED,
        WANTED_AMOUNT,
        TO_SCREEN + 2,
        TO_SCREEN + 4,
    ] {
        assert!(state(&open, id).hidden, "{id}");
    }
    assert!(!state(&open, TO_SCREEN + 1).hidden);
    assert!(state(&open, GIVE).hidden && state(&open, TAKE + 6).hidden);
    assert_eq!(open.status(), "");
    assert_eq!(open.screen(), Screen::Resources);
    assert_eq!((open.given(), open.wanted()), (None, None));
    assert_eq!(open.market().title, "Trading Post");
}

#[test]
fn screen_1_is_laid_out_as_the_executable_builds_it() {
    let open = opened(Screen::Transfer);
    let dialog = &open.window.dialog;
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0, 1, 2, 3, 13, 4, 12, 14, 15, 5, 16, 18, 7];
    want.extend((21..28).chain(35..42).chain(28..35));
    want.extend((49..56).chain(77..84).chain(70..77));
    want.extend([BAR, STATUS_BAR, STATUS, OK]);
    assert_eq!(ids, want);
    let area = |id: u16| dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(area(TRADER), ([33, 47], [250, 77]));
    assert_eq!(area(RIGHT_HEADER), ([317, 48], [257, 20]));
    assert_eq!(area(WANTED_AMOUNT), ([411, 517], [66, 20]));
    assert_eq!(area(FLAGS + 6), ([416, 320], [58, 64]));
    assert_eq!(area(RATES + 6), ([411, 387], [66, 20]));
    assert_eq!(area(RECIPIENTS + 6), ([409, 317], [72, 91]));
    assert_eq!(text(&open, TRADER), "give away");
    assert_eq!(text(&open, RIGHT_HEADER), "Players");
    // Blue and Green: two rows, their flags in their colours; the rest hidden.
    assert_eq!(text(&open, RATES), "blue");
    assert_eq!(text(&open, RATES + 1), "green");
    assert_eq!(open.window.shown.frames.get(&(FLAGS + 1)), Some(&3));
    assert!(!state(&open, FLAGS + 1).hidden && state(&open, FLAGS + 2).hidden);
    assert!(state(&open, RATES + 2).hidden);
    assert!(state(&open, RECIPIENT).hidden && state(&open, TO_SCREEN + 2).hidden);
    assert!(!state(&open, TO_SCREEN).hidden);
}

#[test]
fn a_pick_on_screen_0_shows_the_rates_and_a_pair_its_controls() {
    let mut open = opened(Screen::Resources);
    assert_eq!(click(&mut open, GIVE), Answer::Changed);
    assert_eq!(open.given(), Some(0));
    assert!(!state(&open, GIVE).hidden);
    assert_eq!(text(&open, RATES), "n/a");
    assert_eq!(text(&open, RATES + 6), "75");
    assert_eq!(text(&open, RATES + 2), "1/3");
    assert_eq!(text(&open, RATES + 1), "");
    assert!(state(&open, TRADE).disabled);
    // The same pick again does nothing.
    assert_eq!(open.press(centre(&open, GIVE)), Answer::Nothing);
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!(open.wanted(), Some(6));
    assert_eq!(text(&open, TRADER), "offer 0 6");
    assert!(!state(&open, TRADE).disabled && !state(&open, MAX).disabled);
    assert!(!state(&open, BAR).disabled && !state(&open, WANTED).hidden);
    assert_eq!(open.window.shown.frames.get(&WANTED), Some(&6));
    assert_eq!((open.amount(), open.most()), (0, 20));
    assert_eq!(open.bar().ticks(), 21);
    assert_eq!(text(&open, GIVEN_AMOUNT), "0");
    // Max: the whole wood for 1 500 gold.
    assert_eq!(click(&mut open, MAX), Answer::Changed);
    assert_eq!(open.amount(), 20);
    assert_eq!(open.bar().value(), 20);
    assert_eq!(text(&open, GIVEN_AMOUNT), "20");
    assert_eq!(text(&open, WANTED_AMOUNT), "1500");
    // Another given: a new pair, the bar reset.
    assert_eq!(click(&mut open, GIVE + 2), Answer::Changed);
    assert_eq!((open.amount(), open.most(), open.bar().value()), (0, 20, 0));
    // A pair the view has no lot of: one for one; the same resource twice: no pair.
    assert_eq!(click(&mut open, TAKE + 2), Answer::Changed);
    assert!(state(&open, TRADE).disabled);
    assert_eq!(text(&open, TRADER), "welcome");
    assert_eq!(text(&open, RATES + 2), "n/a");
}

#[test]
fn the_bar_counts_lots_and_trade_answers_them() {
    let mut open = opened(Screen::Resources);
    click(&mut open, GIVE + 6);
    click(&mut open, TAKE + 1);
    assert_eq!(open.most(), 11);
    // A press on the bar's right arrow and its release: one lot.
    let right = at([231 + 137 - 8, 498]);
    assert_eq!(open.press(right), Answer::Changed);
    assert!(open.holds_mouse());
    assert!(!open.hover(at([10, 10])));
    assert_eq!(open.moved(right), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.amount(), 1);
    assert_eq!(text(&open, GIVEN_AMOUNT), "1667");
    assert_eq!(text(&open, WANTED_AMOUNT), "1");
    assert_eq!(
        click(&mut open, TRADE),
        Answer::Trade {
            give: 6,
            take: 1,
            lots: 1
        }
    );
    open.traded([20, 11, 20, 10, 10, 10, 18_333]);
    assert_eq!((open.given(), open.wanted()), (None, None));
    assert_eq!(text(&open, TRADER), "bargain");
    assert_eq!(text(&open, COUNTS + 6), "18333");
    assert!(state(&open, TRADE).disabled);
    // The treasury shown again (a view without a trade).
    open.treasury([0; RESOURCES]);
    assert_eq!(text(&open, COUNTS + 6), "0");
    // Trade at an amount of 0: its button up again, no trade, the picks kept.
    click(&mut open, GIVE);
    click(&mut open, TAKE + 6);
    assert_eq!(click(&mut open, TRADE), Answer::Changed);
    assert_eq!(open.given(), Some(0));
    // The disabled bar takes no press.
    let mut fresh = opened(Screen::Resources);
    assert_eq!(fresh.press(right), Answer::Nothing);
}

#[test]
fn screen_1_transfers_to_a_recipient() {
    let mut open = opened(Screen::Transfer);
    assert_eq!(click(&mut open, RECIPIENTS + 1), Answer::Changed);
    assert_eq!(open.wanted(), Some(1));
    assert!(!state(&open, RECIPIENTS + 1).hidden);
    // A row past the recipients takes no press.
    assert_eq!(open.press(centre(&open, RECIPIENTS + 4)), Answer::Nothing);
    assert_eq!(click(&mut open, GIVE + 3), Answer::Changed);
    assert_eq!(text(&open, TRADER), "gift 3 green");
    assert_eq!(text(&open, WANTED_AMOUNT), "green");
    assert_eq!(open.window.shown.frames.get(&RECIPIENT), Some(&3));
    assert_eq!(open.most(), 10);
    click(&mut open, MAX);
    assert_eq!(text(&open, GIVEN_AMOUNT), "10");
    assert_eq!(
        click(&mut open, TRADE),
        Answer::Transfer {
            resource: 3,
            amount: 10,
            to: 1
        }
    );
    open.traded([20, 10, 20, 0, 10, 10, 20_000]);
    assert_eq!(text(&open, TRADER), "more");
    // A gift the texts lack: empty.
    click(&mut open, GIVE);
    click(&mut open, RECIPIENTS);
    assert_eq!(text(&open, TRADER), "");
}

#[test]
fn the_screens_buttons_switch_screens() {
    let mut open = opened(Screen::Resources);
    click(&mut open, GIVE);
    assert_eq!(click(&mut open, TO_SCREEN + 1), Answer::Changed);
    assert_eq!(open.screen(), Screen::Transfer);
    assert_eq!(
        (open.given(), open.wanted(), open.amount()),
        (None, None, 0)
    );
    assert_eq!(open.window.dialog.place, PLACE);
    assert_eq!(click(&mut open, TO_SCREEN), Answer::Changed);
    assert_eq!(open.screen(), Screen::Resources);
    // Without the other screen's button (a window of one screen) it is hidden.
    let mut alone = market();
    alone.buttons.clear();
    let one = Open::new(&look(), (&alone, &texts()), Screen::Resources, (PLACE, 0));
    assert!(state(&one, TO_SCREEN + 1).hidden);
    assert_eq!(Screen::of(2), None);
    // A shown button to a screen not built yet (the artifacts': T6d3) changes nothing but itself.
    let mut more = market();
    more.buttons.push((Screen::Resources, 2));
    let mut town = Open::new(&look(), (&more, &texts()), Screen::Resources, (PLACE, 0));
    assert!(!state(&town, TO_SCREEN + 2).hidden);
    assert_eq!(click(&mut town, TO_SCREEN + 2), Answer::Changed);
    assert_eq!(town.screen(), Screen::Resources);
    assert_eq!(Screen::of(1), Some(Screen::Transfer));
    assert_eq!(Screen::Transfer.number(), 1);
}

#[test]
fn the_hover_names_its_item_once() {
    let mut open = opened(Screen::Resources);
    assert!(open.hover(centre(&open, GIVE + 1)));
    assert_eq!(open.status(), "resource 1");
    assert!(!open.hover(centre(&open, GIVE + 1)));
    for (id, hint) in [
        (TRADE, "trade 0"),
        (MAX, "max 0"),
        (OK, "exit 0"),
        (TO_SCREEN + 1, "to 1"),
        (TAKE + 5, "resource 5"),
        (TITLE, ""),
        (BAR, ""),
    ] {
        open.hover(centre(&open, id));
        assert_eq!(open.status(), hint, "{id}");
    }
    open.hover(centre(&open, GIVE));
    assert!(open.hover(at([650, 300])));
    assert_eq!(open.status(), "");
    // The hidden pair's items take no mouse: the background under them.
    open.hover(centre(&open, TRADE));
    assert!(open.hover(at([150, 470])));
    assert_eq!(open.status(), "");
    // Screen 1's recipients and buttons.
    let mut other = opened(Screen::Transfer);
    for (id, hint) in [
        (RECIPIENTS + 1, "green player"),
        (TO_SCREEN, "to 0"),
        (RECIPIENTS + 5, ""),
        (TRADE, "trade 1"),
    ] {
        other.hover(centre(&other, id));
        assert_eq!(other.status(), hint, "{id}");
    }
    // A screen without its hints: none.
    let mut bare = texts();
    bare.hints.clear();
    bare.colours.clear();
    let mut plain = Open::new(&look(), (&market(), &bare), Screen::Transfer, (PLACE, 0));
    plain.hover(centre(&plain, TRADE));
    assert_eq!(plain.status(), "");
    plain.hover(centre(&plain, TO_SCREEN));
    assert_eq!(plain.status(), "");
    assert_eq!(text(&plain, RATES), "");
}

#[test]
fn buttons_press_and_release_and_keys_leave() {
    let mut open = opened(Screen::Resources);
    // A disabled Trade takes no press.
    assert_eq!(open.press(centre(&open, TRADE)), Answer::Nothing);
    assert!(open.sounds().is_empty());
    click(&mut open, GIVE);
    click(&mut open, TAKE + 6);
    assert_eq!(open.press(centre(&open, MAX)), Answer::Changed);
    assert!(state(&open, MAX).pressed);
    assert_eq!(open.sounds(), [s(crate::press::SAMPLE)]);
    assert_eq!(open.press(centre(&open, TRADE)), Answer::Nothing);
    // Off it and back, then the right button's release clicks it.
    assert_eq!(open.moved(at([10, 10])), Answer::Changed);
    assert_eq!(open.moved(centre(&open, MAX)), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.amount(), 20);
    // A press off every item.
    assert_eq!(open.press(at([650, 300])), Answer::Nothing);
    // A release with nothing held.
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key_up("x"), Answer::Nothing);
    // Enter: OK down, then its release leaves; a press meanwhile nothing.
    assert_eq!(open.key(Key::Ok, "enter"), Answer::Changed);
    assert_eq!(open.press(centre(&open, GIVE)), Answer::Nothing);
    assert_eq!(open.key(Key::Cancel, "escape"), Answer::Nothing);
    assert_eq!(open.key_up("enter"), Answer::Leave);
    assert_eq!(click(&mut open, OK), Answer::Leave);
}

#[test]
fn the_bar_draws_darkened_while_disabled() {
    let mut open = opened(Screen::Resources);
    let darkened = |open: &Open| {
        open.draws("players.pal")
            .iter()
            .any(|d| matches!(d, Draw::Darken { rect } if *rect == [331, 493, 137, 16]))
    };
    assert!(darkened(&open));
    click(&mut open, GIVE);
    click(&mut open, TAKE + 6);
    assert!(!darkened(&open));
    // A key held: the bar's press and the keys wait.
    let mut held = opened(Screen::Resources);
    held.key(Key::Ok, "enter");
    assert_eq!(held.key(Key::Ok, "enter"), Answer::Nothing);
    assert_eq!(Lot::ONE.label(), "1");
}
