//! The market window's tests (E24 M6 T6d1): its screens' layouts, the picks, the pair's controls,
//! the rates, the bar, Max, Trade, the screens' buttons, the hover, the keys and the samples; since
//! E24 M6 T6d2 screen 4's (the army, the sale's lots and most, the slots' hints, the right press);
//! since E24 M6 T6d3a screen 2's (the stock, its prices and labels, the purchase, the entries'
//! hints, the right press); since E24 M6 T6d3b screen 3's (`sale.rs`).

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
        creatures_background: s("TPMrkCrS.pcx"),
        portraits: s("twcrport.def"),
        slot_frame: s("TPMrkSe4.pcx"),
        artifacts_background: s("TPMrkAbS.pcx"),
        artifacts: s("artifact.def"),
        to_sale: s("TPMrkBu3.def"),
        sale_background: s("TPMrkAsS.pcx"),
        sale_frame: s("TPMrkSe3.pcx"),
        backpack_left: s("hsbtns3.def"),
        backpack_right: s("hsbtns5.def"),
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
        ..Market::default()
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
        ..Texts::default()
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
    // Since T6d3b every screen is built.
    assert_eq!(Screen::of(3), Some(Screen::SellArtifact));
    assert_eq!(Screen::SellArtifact.number(), 3);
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

/// A Freelancer's Guild's (kind 3: no screens' buttons): Harpies (72) × 10, a Beholder (74) and
/// Troglodytes (70) × 20 in slots 0 to 2; the Harpies 3 for a wood or one for 91 gold, the
/// Beholder one for a wood or 175 gold, the Troglodytes 7 for a wood or one for 35 gold.
fn guild() -> Market {
    let stack = |creature: u16, count: u32| Some(Stack { creature, count });
    Market {
        title: s("Trading Post"),
        army: [
            stack(72, 10),
            stack(74, 1),
            stack(70, 20),
            None,
            None,
            None,
            None,
        ],
        sales: BTreeMap::from([
            ((0, 0), Lot { give: 3, take: 1 }),
            ((0, 6), Lot { give: 1, take: 91 }),
            ((1, 0), Lot::ONE),
            ((1, 6), Lot { give: 1, take: 175 }),
            ((2, 0), Lot { give: 7, take: 1 }),
            ((2, 6), Lot { give: 1, take: 35 }),
        ]),
        ..Market::default()
    }
}

fn guild_texts() -> Texts {
    Texts {
        guild: s("Freelancer's Guild"),
        creatures: s("Lorelei's Creatures"),
        available: s("Available"),
        welcome: s("welcome"),
        bargain: s("bargain"),
        names: core::array::from_fn(|r| format!("resource {r}")),
        sales: BTreeMap::from([((0, 6), s("sale 0 6")), ((2, 0), s("sale 2 0"))]),
        plurals: BTreeMap::from([
            (0, s("Harpies")),
            (1, s("Beholders")),
            (2, s("Troglodytes")),
        ]),
        hints: BTreeMap::from([(
            4,
            Hints {
                trade: s("trade 4"),
                max: s("max 4"),
                ok: s("exit 4"),
                to: BTreeMap::from([(0, s("to 0")), (1, s("to 1"))]),
            },
        )]),
        ..Texts::default()
    }
}

fn selling(market: &Market) -> Open {
    Open::new(&look(), (market, &guild_texts()), Screen::Sell, (PLACE, 2))
}

#[test]
fn screen_4_is_laid_out_as_the_executable_builds_it() {
    let open = selling(&guild());
    let dialog = &open.window.dialog;
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0, 1, 2, 11, 10, 4, 12, 14, 15, 5, 16, 17, 7];
    want.extend((35..42).chain(42..49).chain(77..84).chain(63..70));
    want.extend((132..139).chain(139..146));
    want.extend([BAR, STATUS_BAR, STATUS, OK]);
    assert_eq!(ids, want);
    let area = |id: u16| dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(area(PORTRAIT), ([128, 450], [58, 64]));
    assert_eq!(area(GIVEN_AMOUNT), ([124, 518], [66, 20]));
    assert_eq!(area(WANTED), ([429, 457], [32, 32]));
    assert_eq!(area(LEFT_HEADER), ([28, 93], [257, 20]));
    assert_eq!(area(TO_SCREEN), ([515, 451], [64, 32]));
    assert_eq!(area(TO_SCREEN + 1), ([18, 521], [64, 32]));
    assert_eq!(area(COUNTS + 3), ([41, 289], [66, 20]));
    assert_eq!(area(COUNTS + 6), ([124, 387], [66, 20]));
    assert_eq!(area(SLOT_PORTRAITS + 2), ([211, 123], [58, 64]));
    assert_eq!(area(SLOTS), ([38, 120], [72, 90]));
    assert_eq!(area(SLOTS + 6), ([121, 316], [72, 90]));
    assert_eq!(area(TAKE + 6), ([408, 338], [74, 70]));
    // As it opens: the guild's title, the hero's creatures, the army's three stacks.
    assert_eq!(text(&open, TITLE), "Freelancer's Guild");
    assert_eq!(text(&open, LEFT_HEADER), "Lorelei's Creatures");
    assert_eq!(text(&open, RIGHT_HEADER), "Available");
    assert_eq!(text(&open, TRADER), "welcome");
    let frames = &open.window.shown.frames;
    assert_eq!(frames.get(&SLOT_PORTRAITS), Some(&74));
    assert_eq!(frames.get(&(SLOT_PORTRAITS + 1)), Some(&76));
    assert_eq!(text(&open, COUNTS + 1), "1");
    assert_eq!(text(&open, COUNTS + 2), "20");
    for k in 0..7 {
        assert!(state(&open, SLOTS + k).hidden, "{k}");
        assert_eq!(state(&open, SLOT_PORTRAITS + k).hidden, k >= 3, "{k}");
        assert_eq!(state(&open, COUNTS + k).hidden, k >= 3, "{k}");
        assert_eq!(text(&open, RATES + k), "");
    }
    for id in [
        PORTRAIT,
        GIVEN_AMOUNT,
        WANTED,
        WANTED_AMOUNT,
        TO_SCREEN,
        TO_SCREEN + 1,
    ] {
        assert!(state(&open, id).hidden, "{id}");
    }
    assert!(state(&open, TRADE).disabled && state(&open, BAR).disabled);
    // A town's guild (kind 0) keeps its buttons to screens 0 and 1.
    let town = Market {
        buttons: vec![(Screen::Sell, 0), (Screen::Sell, 1)],
        ..guild()
    };
    let open = selling(&town);
    assert!(!state(&open, TO_SCREEN).hidden && !state(&open, TO_SCREEN + 1).hidden);
    assert_eq!(Screen::of(4), Some(Screen::Sell));
    assert_eq!(Screen::Sell.number(), 4);
}

#[test]
fn a_slot_and_a_resource_sell_lots_up_to_the_most() {
    let mut open = selling(&guild());
    // The slot first: its rates, no "n/a"; the frame drawn around it.
    assert_eq!(click(&mut open, SLOTS), Answer::Changed);
    assert_eq!(open.given(), Some(0));
    assert!(!state(&open, SLOTS).hidden && state(&open, SLOTS + 1).hidden);
    assert_eq!(text(&open, RATES), "1/3");
    assert_eq!(text(&open, RATES + 6), "91");
    assert_eq!(text(&open, RATES + 1), "");
    // Gold: one Harpy a lot, ten of them (the army keeps others).
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!(open.most(), 10);
    assert_eq!(text(&open, TRADER), "sale 0 6");
    assert_eq!(open.window.shown.frames.get(&PORTRAIT), Some(&74));
    assert_eq!(open.window.shown.frames.get(&WANTED), Some(&6));
    assert!(!state(&open, PORTRAIT).hidden && !state(&open, TRADE).disabled);
    // Trade at 0 nothing; Max the most.
    assert_eq!(click(&mut open, TRADE), Answer::Changed);
    assert_eq!(click(&mut open, MAX), Answer::Changed);
    assert_eq!(
        (text(&open, GIVEN_AMOUNT), text(&open, WANTED_AMOUNT)),
        ("10", "910")
    );
    // Wood: three Harpies a lot, three lots; the bar counts units.
    assert_eq!(click(&mut open, TAKE), Answer::Changed);
    assert_eq!((open.most(), open.amount()), (3, 0));
    click(&mut open, MAX);
    assert_eq!(
        (text(&open, GIVEN_AMOUNT), text(&open, WANTED_AMOUNT)),
        ("9", "3")
    );
    assert_eq!(
        click(&mut open, TRADE),
        Answer::Sell {
            slot: 0,
            take: 0,
            lots: 3
        }
    );
    // The Beholder's lone creature sells whole while the army keeps others.
    click(&mut open, SLOTS + 1);
    assert_eq!(open.most(), 1);
    // A pair without a lot: no most.
    click(&mut open, TAKE + 3);
    assert_eq!(open.most(), 0);
    // The sale made: the Beholder's slot emptied, neither shown nor taking the mouse.
    let mut army = guild().army;
    army[1] = None;
    open.army(army);
    open.traded([0; RESOURCES]);
    assert_eq!((open.given(), open.wanted()), (None, None));
    assert_eq!(text(&open, TRADER), "bargain");
    assert!(state(&open, SLOT_PORTRAITS + 1).hidden && state(&open, COUNTS + 1).hidden);
    assert_eq!(open.press(centre(&open, SLOTS + 1)), Answer::Nothing);
    assert!(open.hover(centre(&open, SLOTS + 1)));
    assert_eq!(open.status(), "");
}

#[test]
fn the_army_s_lone_stack_keeps_a_creature() {
    let mut market = guild();
    market.army = [
        None,
        None,
        Some(Stack {
            creature: 70,
            count: 20,
        }),
        None,
        None,
        None,
        None,
    ];
    let mut open = selling(&market);
    click(&mut open, SLOTS + 2);
    click(&mut open, TAKE + 6);
    assert_eq!(open.most(), 19);
    click(&mut open, TAKE);
    assert_eq!(open.most(), 2);
    assert_eq!(text(&open, TRADER), "sale 2 0");
}

#[test]
fn screen_4_s_hover_names_slots_and_a_right_press_holds_a_slot() {
    let mut open = selling(&guild());
    open.hover(centre(&open, SLOTS + 1));
    assert_eq!(open.status(), "Beholders");
    open.hover(centre(&open, TAKE + 2));
    assert_eq!(open.status(), "resource 2");
    open.hover(centre(&open, TRADE));
    assert_eq!(open.status(), "trade 4");
    open.hover(centre(&open, OK));
    assert_eq!(open.status(), "exit 4");
    // An empty slot's place: the background's, none.
    open.hover(centre(&open, SLOTS + 5));
    assert_eq!(open.status(), "");
    assert_eq!(open.right_press(centre(&open, SLOTS + 2)), Some(2));
    assert_eq!(open.right_press(centre(&open, SLOTS + 5)), None);
    assert_eq!(open.right_press(centre(&open, TAKE)), None);
    assert_eq!(open.right_press(at([-50, 300])), None);
    assert_eq!(
        opened(Screen::Resources).right_press(centre(&open, SLOTS)),
        None
    );
    // A town's guild: its buttons' hints, screen 0's button there and back.
    let town = Market {
        buttons: vec![(Screen::Sell, 0), (Screen::Sell, 1), (Screen::Resources, 4)],
        ..guild()
    };
    let mut open = selling(&town);
    open.hover(centre(&open, TO_SCREEN + 1));
    assert_eq!(open.status(), "to 1");
    assert_eq!(click(&mut open, TO_SCREEN), Answer::Changed);
    assert_eq!(open.screen(), Screen::Resources);
    assert_eq!(click(&mut open, TO_SCREEN + 4), Answer::Changed);
    assert_eq!(open.screen(), Screen::Sell);
}

/// A Black Market's (kind 2: no screens' buttons): a Ring of Vitality (the artifact 39) for 2 250
/// gold or 18 wood, a Shield of the Dwarven Lords (17) for 5 000 gold, an entry sold, a Sword of
/// Hellfire (8) for 25 000 gold; the treasury 20 wood, 20 000 gold.
fn black() -> Market {
    let mut stock = [None; ROWS];
    stock[0] = Some(39);
    stock[1] = Some(17);
    stock[3] = Some(8);
    Market {
        title: s("Trading Post"),
        treasury: [20, 10, 20, 10, 10, 10, 20_000],
        stock,
        prices: BTreeMap::from([
            ((0, 0), 18),
            ((0, 6), 2_250),
            ((1, 6), 5_000),
            ((3, 6), 25_000),
        ]),
        ..Market::default()
    }
}

fn black_texts() -> Texts {
    Texts {
        stock_title: s("Black Market"),
        kingdom: s("Kingdom"),
        available: s("Available"),
        welcome: s("welcome"),
        bargain: s("bargain"),
        names: core::array::from_fn(|r| format!("resource {r}")),
        purchases: BTreeMap::from([((0, 6), s("ring for gold")), ((3, 6), s("sword"))]),
        artifacts: BTreeMap::from([(0, s("Ring")), (1, s("Shield")), (3, s("Sword"))]),
        hints: BTreeMap::from([(
            2,
            Hints {
                trade: s("trade 2"),
                ok: s("exit 2"),
                to: BTreeMap::from([(0, s("to 0")), (1, s("to 1")), (3, s("to 3"))]),
                ..Hints::default()
            },
        )]),
        ..Texts::default()
    }
}

fn buying(market: &Market) -> Open {
    Open::new(&look(), (market, &black_texts()), Screen::Buy, (PLACE, 2))
}

#[test]
fn screen_2_is_laid_out_as_the_executable_builds_it() {
    let open = buying(&black());
    let dialog = &open.window.dialog;
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0, 1, 2, 3, 8, 4, 12, 14, 15, 5, 16, 17, 19];
    want.extend((21..28).chain(35..42).chain(28..35));
    want.extend((56..63).chain(77..84).chain(63..70));
    want.extend([STATUS_BAR, STATUS, OK]);
    assert_eq!(ids, want);
    let place = |id: u16| dialog.item(id).unwrap().area().unwrap();
    assert_eq!(place(TRADER), ([319, 50], [250, 77]));
    assert_eq!(place(ARTIFACT), ([424, 448], [44, 44]));
    assert_eq!(place(TRADE), ([268, 520], [64, 32]));
    assert_eq!(place(TO_SCREEN + 3), ([18, 451], [64, 32]));
    assert_eq!(place(ARTIFACTS), ([341, 182], [44, 44]));
    assert_eq!(place(ARTIFACTS + 6), ([424, 340], [44, 44]));
    assert_eq!(place(RATES + 5), ([494, 309], [66, 20]));
    assert_eq!(place(TAKE + 6), ([408, 338], [74, 70]));
    assert!(matches!(dialog.items[0], Item::Picture(ref p) if p.picture == "TPMrkAbS.pcx"));
    assert!(matches!(dialog.item(TO_SCREEN + 3), Some(Item::Button(b)) if b.def == "TPMrkBu3.def"));
    // As it opens: the welcome, the title the kind's, Trade disabled, the pair's items hidden,
    // the screens' buttons hidden (kind 2), the stock shown but its sold entry, no label.
    assert_eq!(text(&open, TITLE), "Black Market");
    assert_eq!(text(&open, TRADER), "welcome");
    assert_eq!(text(&open, LEFT_HEADER), "Kingdom");
    assert_eq!(text(&open, RIGHT_HEADER), "Available");
    assert!(state(&open, TRADE).disabled && !state(&open, TRADE).hidden);
    for id in [
        GIVEN,
        ARTIFACT,
        GIVEN_AMOUNT,
        WANTED_AMOUNT,
        TO_SCREEN,
        TO_SCREEN + 3,
    ] {
        assert!(state(&open, id).hidden, "{id}");
    }
    assert_eq!(open.window.shown.frames.get(&(ARTIFACTS + 3)), Some(&8));
    assert!(state(&open, ARTIFACTS + 2).hidden && state(&open, RATES + 2).hidden);
    assert!(!state(&open, ARTIFACTS).hidden && text(&open, RATES).is_empty());
    assert!(state(&open, TAKE).hidden);
    // No bar drawn: the window's items alone.
    let items = open.window.dialog.draws(&open.window.shown, "p");
    assert_eq!(open.draws("p"), items);
}

#[test]
fn a_resource_and_an_entry_buy_one_with_the_price_held() {
    let mut open = buying(&black());
    // The resource first: every entry's label its price in it, none for the sold one.
    assert_eq!(click(&mut open, GIVE + 6), Answer::Changed);
    assert_eq!(text(&open, RATES), "1/2250");
    assert_eq!(text(&open, RATES + 3), "1/25000");
    assert_eq!(text(&open, TRADER), "welcome");
    // A sold entry takes no press (its frame inert: the background's).
    assert_eq!(click(&mut open, TAKE + 2), Answer::Nothing);
    assert_eq!(open.wanted(), None);
    // Too little gold: the pair shown, Trade disabled, nothing paid nor bought.
    assert_eq!(click(&mut open, TAKE + 3), Answer::Changed);
    assert_eq!((open.amount(), open.most()), (0, 0));
    assert_eq!(text(&open, TRADER), "sword");
    assert!(state(&open, TRADE).disabled);
    assert!(!state(&open, ARTIFACT).hidden && !state(&open, GIVEN).hidden);
    assert_eq!(open.window.shown.frames.get(&ARTIFACT), Some(&8));
    assert_eq!(open.window.shown.frames.get(&GIVEN), Some(&6));
    assert_eq!(
        (text(&open, GIVEN_AMOUNT), text(&open, WANTED_AMOUNT)),
        ("0", "0")
    );
    assert!(!state(&open, TAKE + 3).hidden);
    assert_eq!(click(&mut open, TRADE), Answer::Nothing);
    // Enough: Trade buys the entry in gold.
    assert_eq!(click(&mut open, TAKE), Answer::Changed);
    assert_eq!((open.amount(), open.most()), (1, 8));
    assert_eq!(text(&open, TRADER), "ring for gold");
    assert!(!state(&open, TRADE).disabled);
    assert_eq!(
        (text(&open, GIVEN_AMOUNT), text(&open, WANTED_AMOUNT)),
        ("2250", "1")
    );
    assert_eq!(click(&mut open, TAKE), Answer::Nothing);
    // Trade held down: a right press holds nothing meanwhile.
    assert_eq!(open.press(centre(&open, TRADE)), Answer::Changed);
    assert_eq!(open.right_press(centre(&open, TAKE + 1)), None);
    assert_eq!(open.release(), Answer::Buy { entry: 0, pay: 6 });
    assert_eq!(click(&mut open, TRADE), Answer::Buy { entry: 0, pay: 6 });
    // The host's stock and treasury after it: the entry sold, the picks cleared, the bargain.
    let mut sold = black().stock;
    sold[0] = None;
    open.stock(sold);
    open.traded([20, 10, 20, 10, 10, 10, 17_750]);
    assert_eq!((open.given(), open.wanted()), (None, None));
    assert_eq!(text(&open, TRADER), "bargain");
    assert!(state(&open, ARTIFACTS).hidden && state(&open, TRADE).disabled);
    assert_eq!(text(&open, COUNTS + 6), "17750");
    // The entry first, then a resource without a price of it (the zero branch: one for nothing).
    assert_eq!(click(&mut open, TAKE + 1), Answer::Changed);
    assert_eq!(text(&open, TRADER), "bargain");
    assert_eq!(click(&mut open, GIVE + 1), Answer::Changed);
    assert_eq!((open.amount(), open.most()), (1, 0));
    assert_eq!(text(&open, RATES + 1), "1/0");
    assert_eq!(text(&open, TRADER), "");
}

#[test]
fn screen_2_s_hover_names_entries_and_a_right_press_holds_an_entry() {
    let mut open = buying(&black());
    open.hover(centre(&open, TAKE + 1));
    assert_eq!(open.status(), "Shield");
    open.hover(centre(&open, GIVE));
    assert_eq!(open.status(), "resource 0");
    open.hover(centre(&open, TRADE));
    assert_eq!(open.status(), "trade 2");
    open.hover(centre(&open, OK));
    assert_eq!(open.status(), "exit 2");
    // A sold entry's place: the background's, none.
    open.hover(centre(&open, TAKE + 2));
    assert_eq!(open.status(), "");
    assert_eq!(open.right_press(centre(&open, TAKE + 3)), Some(3));
    assert_eq!(open.right_press(centre(&open, TAKE + 2)), None);
    assert_eq!(open.right_press(centre(&open, GIVE)), None);
    // An entry's frame named in the stock but not in the texts: none.
    let mut more = black();
    more.stock[5] = Some(1);
    let mut open = buying(&more);
    open.hover(centre(&open, TAKE + 5));
    assert_eq!(open.status(), "");
    // A town's merchants: the buttons shown and hinted; screen 3 by its button and back, screen
    // 0's button there, then screen 0's to screen 2 again.
    let town = Market {
        buttons: vec![
            (Screen::Buy, 0),
            (Screen::Buy, 1),
            (Screen::Buy, 3),
            (Screen::Resources, 2),
            (Screen::SellArtifact, 2),
        ],
        ..black()
    };
    let mut open = buying(&town);
    assert!(!state(&open, TO_SCREEN + 3).hidden);
    open.hover(centre(&open, TO_SCREEN + 3));
    assert_eq!(open.status(), "to 3");
    assert_eq!(click(&mut open, TO_SCREEN + 3), Answer::Changed);
    assert_eq!(open.screen(), Screen::SellArtifact);
    assert_eq!(click(&mut open, TO_SCREEN + 2), Answer::Changed);
    assert_eq!(open.screen(), Screen::Buy);
    assert_eq!(click(&mut open, TO_SCREEN), Answer::Changed);
    assert_eq!(open.screen(), Screen::Resources);
    assert_eq!(click(&mut open, TO_SCREEN + 2), Answer::Changed);
    assert_eq!(open.screen(), Screen::Buy);
    assert_eq!(Screen::of(2), Some(Screen::Buy));
    assert_eq!(Screen::Buy.number(), 2);
    assert_eq!(Screen::of(5), None);
}

mod sale;

#[test]
fn a_waiting_window_s_trade_stays_disabled_on_every_screen() {
    // E24 M7 T6e3 (a town's on another player's turn): the picks, Max and the screens as ever.
    let mut open = opened(Screen::Resources);
    open.wait();
    click(&mut open, GIVE);
    click(&mut open, TAKE + 6);
    click(&mut open, MAX);
    assert!(open.amount() > 0);
    assert!(state(&open, TRADE).disabled);
    assert!(!state(&open, MAX).disabled);
    assert_eq!(click(&mut open, TRADE), Answer::Nothing);
    open.switch(Screen::SellArtifact);
    assert!(state(&open, TRADE).disabled);
}

#[test]
fn a_drag_back_to_nothing_after_max_empties_the_lots_in_the_client_s_profile_alone() {
    // CLT-Q198 (c): the bar at 0, Max, the thumb dragged to the track's left end in one press.
    for (bugs, amount) in [(Bugs::Original, 11), (Bugs::Fixed, 0)] {
        let market = Market { bugs, ..market() };
        let mut open = Open::new(&look(), (&market, &texts()), Screen::Resources, (PLACE, 2));
        click(&mut open, GIVE + 6);
        click(&mut open, TAKE + 1);
        click(&mut open, MAX);
        assert_eq!(open.amount(), 11);
        assert_eq!(open.press(at([231 + 18, 498])), Answer::Changed);
        assert_eq!(open.bar.value(), 0);
        assert_eq!(open.amount(), amount, "{bugs:?}");
    }
}
