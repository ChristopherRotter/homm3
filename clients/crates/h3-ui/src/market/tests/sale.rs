//! Screen 3's tests (E24 M6 T6d3b, `docs/epics/E24-design-m6.md` §6.40): its layout, the places
//! drawn, the picks and the pair, Trade's sale, the war machines' box, the backpack's scroll and
//! its arrows and keys, T-20's prices in the original's profile, the hover and the right press.

use alloc::vec;
use alloc::vec::Vec;

use super::*;

/// A hero wearing the Helm of the Alabaster Unicorn (19) on the head, the Centaur's Axe (7) in the
/// right hand, the Ballista (4), the Catapult (3) and the Spell Book (0), carrying `backpack`.
fn hero(backpack: &[u16]) -> Market {
    let mut worn = [None; WORN];
    worn[0] = Some(19);
    worn[3] = Some(7);
    worn[13] = Some(4);
    worn[16] = Some(3);
    worn[17] = Some(0);
    let gold = [
        (19, 1_000),
        (7, 500),
        (20, 2_000),
        (8, 800),
        (13, 1_300),
        (45, 4_500),
        (31, 3_100),
        (37, 3_700),
        (43, 4_300),
    ];
    let mut sale_prices: BTreeMap<(u16, usize), u32> =
        gold.iter().map(|&(a, p)| ((a, 6), p)).collect();
    sale_prices.insert((19, 0), 1);
    Market {
        title: s("Marketplace"),
        buttons: vec![
            (Screen::SellArtifact, 0),
            (Screen::SellArtifact, 1),
            (Screen::SellArtifact, 2),
        ],
        worn,
        backpack: backpack.to_vec(),
        sale_prices,
        ..Market::default()
    }
}

/// Seven in the backpack: the Skull Helmet (20), the Blackshard (8), the Shield of the Dwarven
/// Lords (13), the Still Eye (45), three more.
const SEVEN: [u16; 7] = [20, 8, 13, 45, 31, 37, 43];

fn sale_texts() -> Texts {
    let names = [19, 7, 4, 3, 0, 20, 8, 13, 45, 31, 37, 43];
    Texts {
        merchants: s("Artifact Merchants"),
        hero_artifacts: s("Hero's Artifacts"),
        available: s("Available"),
        welcome: s("welcome"),
        bargain: s("bargain"),
        untradable: s("can't"),
        names: core::array::from_fn(|r| format!("resource {r}")),
        artifact_names: names
            .iter()
            .map(|&a| (a, format!("artifact {a}")))
            .collect(),
        sale_offers: BTreeMap::from([
            ((19, 6, 1_000), s("helm for gold")),
            ((19, 0, 1), s("helm for wood")),
            ((8, 6, 800), s("blackshard for gold")),
            ((8, 6, 2_000), s("blackshard at the helmet's")),
            ((45, 6, 4_500), s("eye for gold")),
        ]),
        hints: BTreeMap::from([(
            3,
            Hints {
                trade: s("trade 3"),
                ok: s("exit 3"),
                to: BTreeMap::from([(0, s("to 0")), (1, s("to 1")), (2, s("to 2"))]),
                ..Hints::default()
            },
        )]),
        ..Texts::default()
    }
}

fn selling(market: &Market) -> Open {
    Open::new(
        &look(),
        (market, &sale_texts()),
        Screen::SellArtifact,
        (PLACE, 2),
    )
}

fn original(backpack: &[u16]) -> Open {
    selling(&Market {
        bugs: Bugs::Original,
        ..hero(backpack)
    })
}

fn frame(open: &Open, id: u16) -> Option<u32> {
    open.window.shown.frames.get(&id).copied()
}

/// The artifacts the five backpack places show, none for an empty one.
fn places(open: &Open) -> Vec<Option<u32>> {
    (18..23)
        .map(|p| {
            let id = SALE_PICTURES + p;
            (!state(open, id).hidden).then(|| frame(open, id)).flatten()
        })
        .collect()
}

#[test]
fn screen_3_is_laid_out_as_the_executable_builds_it() {
    let open = selling(&hero(&SEVEN));
    let dialog = &open.window.dialog;
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0, 1, 2, 11, 9, 4, 12, 14, 15, 5, 16, 17, 18];
    want.extend((42..49).chain(77..84).chain(63..70));
    want.extend(84..107);
    want.extend([130, 131]);
    want.extend(107..130);
    want.extend([STATUS_BAR, STATUS, OK]);
    assert_eq!(ids, want);
    let place = |id: u16| dialog.item(id).unwrap().area().unwrap();
    assert_eq!(place(TRADER), ([319, 50], [250, 77]));
    assert_eq!(place(WANTED), ([429, 480], [32, 32]));
    assert_eq!(place(SOLD), ([135, 469], [44, 44]));
    assert_eq!(place(GIVEN_AMOUNT), ([124, 519], [66, 20]));
    assert_eq!(place(WANTED_AMOUNT), ([411, 520], [66, 20]));
    assert_eq!(place(LEFT_HEADER), ([28, 48], [257, 20]));
    assert_eq!(place(RIGHT_HEADER), ([317, 139], [257, 20]));
    assert_eq!(place(TRADE), ([268, 520], [64, 32]));
    assert_eq!(place(TO_SCREEN), ([515, 471], [64, 32]));
    assert_eq!(place(TO_SCREEN + 1), ([18, 521], [64, 32]));
    assert_eq!(place(TO_SCREEN + 2), ([18, 471], [64, 32]));
    assert_eq!(place(OFFERED), ([346, 190], [32, 32]));
    assert_eq!(place(TAKE + 6), ([408, 338], [74, 70]));
    assert_eq!(place(SALE_PICTURES), ([148, 76], [44, 44]));
    assert_eq!(place(SALE_PICTURES + 17), ([249, 357], [44, 44]));
    assert_eq!(place(SALE_PICTURES + 22), ([226, 411], [44, 44]));
    assert_eq!(place(SALE_FRAMES + 1), ([205, 286], [48, 48]));
    assert_eq!(place(SALE_FRAMES + 18), ([40, 409], [48, 48]));
    assert_eq!(place(BACKPACK_LEFT), ([18, 410], [22, 46]));
    assert_eq!(place(BACKPACK_RIGHT), ([271, 410], [22, 46]));
    assert!(matches!(dialog.items[0], Item::Picture(ref p) if p.picture == "TPMrkAsS.pcx"));
    assert!(
        matches!(dialog.item(SALE_FRAMES), Some(Item::Picture(p)) if p.picture == "TPMrkSe3.pcx")
    );
    assert!(matches!(dialog.item(BACKPACK_RIGHT), Some(Item::Button(b)) if b.def == "hsbtns5.def"));
    assert!(matches!(dialog.item(TO_SCREEN + 2), Some(Item::Button(b)) if b.def == "TPMrkBu2.def"));
    // As it opens: the welcome, the merchants' title, the hero's header, Trade disabled, the
    // pair's items hidden, the screens' buttons shown, the worn ones and the backpack's first
    // five drawn, an empty position neither shown nor taking the mouse, no label.
    assert_eq!(text(&open, TITLE), "Artifact Merchants");
    assert_eq!(text(&open, TRADER), "welcome");
    assert_eq!(text(&open, LEFT_HEADER), "Hero's Artifacts");
    assert_eq!(text(&open, RIGHT_HEADER), "Available");
    assert!(state(&open, TRADE).disabled && !state(&open, TRADE).hidden);
    for id in [SOLD, GIVEN_AMOUNT, WANTED, WANTED_AMOUNT] {
        assert!(state(&open, id).hidden, "{id}");
    }
    for to in 0..3 {
        assert!(!state(&open, TO_SCREEN + to).hidden, "{to}");
    }
    assert_eq!(frame(&open, SALE_PICTURES), Some(19));
    assert_eq!(frame(&open, SALE_PICTURES + 13), Some(4));
    assert!(state(&open, SALE_PICTURES + 1).hidden);
    assert_eq!(
        places(&open),
        vec![Some(20), Some(8), Some(13), Some(45), Some(31)]
    );
    assert!(state(&open, SALE_FRAMES).hidden);
    assert!(!state(&open, OFFERED).hidden && text(&open, RATES).is_empty());
    assert!(!state(&open, BACKPACK_LEFT).disabled && !state(&open, BACKPACK_RIGHT).disabled);
    // No bar drawn: the window's items alone.
    let items = open.window.dialog.draws(&open.window.shown, "p");
    assert_eq!(open.draws("p"), items);
    // Fewer than six: the arrows disabled, the places from the backpack's first, one empty.
    let few = selling(&hero(&SEVEN[..4]));
    assert!(state(&few, BACKPACK_LEFT).disabled && state(&few, BACKPACK_RIGHT).disabled);
    assert_eq!(
        places(&few),
        vec![Some(20), Some(8), Some(13), Some(45), None]
    );
}

#[test]
fn a_place_and_a_resource_sell_one_artifact() {
    let mut open = selling(&hero(&SEVEN));
    // The place first: every label its price ("%d"), none without one.
    assert_eq!(click(&mut open, SALE_FRAMES), Answer::Changed);
    assert_eq!(open.given(), Some(0));
    assert!(!state(&open, SALE_FRAMES).hidden);
    assert_eq!(text(&open, RATES + 6), "1000");
    assert_eq!(text(&open, RATES), "1");
    assert_eq!(text(&open, RATES + 1), "");
    assert_eq!(text(&open, TRADER), "welcome");
    assert_eq!(click(&mut open, SALE_FRAMES), Answer::Nothing);
    // An empty position takes no press: the background's.
    assert_eq!(click(&mut open, SALE_FRAMES + 1), Answer::Nothing);
    // A war machine and the book: the box, nothing picked.
    assert_eq!(click(&mut open, SALE_FRAMES + 13), Answer::Untradable);
    assert_eq!(click(&mut open, SALE_FRAMES + 17), Answer::Untradable);
    assert_eq!(open.given(), Some(0));
    // The pair: Trade enabled, the artifact, "1", gold and the price.
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!((open.amount(), open.most()), (1, 1));
    assert_eq!(text(&open, TRADER), "helm for gold");
    assert!(!state(&open, TRADE).disabled);
    for id in [SOLD, GIVEN_AMOUNT, WANTED, WANTED_AMOUNT] {
        assert!(!state(&open, id).hidden, "{id}");
    }
    assert_eq!(frame(&open, SOLD), Some(19));
    assert_eq!(frame(&open, WANTED), Some(6));
    assert_eq!(
        (text(&open, GIVEN_AMOUNT), text(&open, WANTED_AMOUNT)),
        ("1", "1000")
    );
    assert!(!state(&open, TAKE + 6).hidden && state(&open, TAKE).hidden);
    assert_eq!(click(&mut open, TAKE + 6), Answer::Nothing);
    // Another resource: its price and offer.
    assert_eq!(click(&mut open, TAKE), Answer::Changed);
    assert_eq!(text(&open, TRADER), "helm for wood");
    assert_eq!(text(&open, WANTED_AMOUNT), "1");
    // Without an offer's text: none; Trade sells all the same.
    assert_eq!(click(&mut open, SALE_FRAMES + 3), Answer::Changed);
    assert_eq!(text(&open, TRADER), "");
    assert_eq!(text(&open, WANTED_AMOUNT), "0");
    assert_eq!(
        click(&mut open, TRADE),
        Answer::SellArtifact {
            place: Place::Worn(3),
            take: 0,
        }
    );
    // The host's artifacts and treasury after it: the picks cleared, the bargain, the axe gone.
    let mut worn = hero(&SEVEN).worn;
    worn[3] = None;
    open.artifacts(worn, SEVEN.to_vec());
    open.traded([0; RESOURCES]);
    assert_eq!((open.given(), open.wanted()), (None, None));
    assert_eq!(text(&open, TRADER), "bargain");
    assert!(state(&open, TRADE).disabled && state(&open, SOLD).hidden);
    assert!(state(&open, SALE_PICTURES + 3).hidden);
    // The resource first, then a backpack's place: sold from the backpack.
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!(text(&open, RATES + 6), "");
    assert_eq!(click(&mut open, SALE_FRAMES + 19), Answer::Changed);
    assert_eq!(text(&open, TRADER), "blackshard for gold");
    assert_eq!(
        click(&mut open, TRADE),
        Answer::SellArtifact {
            place: Place::Backpack(1),
            take: 6,
        }
    );
    // A pair whose place the host's artifacts no longer hold: Trade sells nothing.
    open.artifacts([None; WORN], Vec::new());
    open.treasury([0; RESOURCES]);
    assert_eq!(click(&mut open, TRADE), Answer::Changed);
    assert_eq!(text(&open, TRADER), "bargain");
}

#[test]
fn the_backpack_scrolls_by_its_arrows_and_keys() {
    let mut open = selling(&hero(&SEVEN));
    assert_eq!(click(&mut open, BACKPACK_RIGHT), Answer::Changed);
    assert_eq!(open.offset(), 1);
    assert_eq!(
        places(&open),
        vec![Some(8), Some(13), Some(45), Some(31), Some(37)]
    );
    assert_eq!(click(&mut open, BACKPACK_LEFT), Answer::Changed);
    assert_eq!(click(&mut open, BACKPACK_LEFT), Answer::Changed);
    assert_eq!(open.offset(), 6);
    assert_eq!(
        places(&open),
        vec![Some(43), Some(20), Some(8), Some(13), Some(45)]
    );
    // The keys: Right's release clicks the right arrow, Left's the left.
    assert_eq!(open.arrow_key(true, "right"), Answer::Changed);
    assert_eq!(open.key_up("right"), Answer::Changed);
    assert_eq!(open.offset(), 0);
    assert_eq!(open.arrow_key(false, "left"), Answer::Changed);
    assert_eq!(open.arrow_key(true, "right"), Answer::Nothing);
    assert_eq!(open.key_up("left"), Answer::Changed);
    assert_eq!(open.offset(), 6);
    assert_eq!(open.sounds().len(), 5);
    // Fixed (the client's profile): a scroll with a pair prices, names and sells the place shown.
    assert_eq!(click(&mut open, SALE_FRAMES + 19), Answer::Changed);
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!(text(&open, WANTED_AMOUNT), "2000");
    assert_eq!(click(&mut open, BACKPACK_RIGHT), Answer::Changed);
    assert_eq!(frame(&open, SOLD), Some(8));
    assert_eq!(text(&open, WANTED_AMOUNT), "800");
    assert_eq!(text(&open, RATES + 6), "800");
    assert_eq!(text(&open, TRADER), "blackshard for gold");
    assert_eq!(
        click(&mut open, TRADE),
        Answer::SellArtifact {
            place: Place::Backpack(1),
            take: 6,
        }
    );
    // Fewer than six: the arrows and their keys do nothing; another screen has no arrows.
    let mut few = selling(&hero(&SEVEN[..5]));
    assert_eq!(few.arrow_key(true, "right"), Answer::Nothing);
    assert_eq!(click(&mut few, BACKPACK_RIGHT), Answer::Nothing);
    assert_eq!(few.offset(), 0);
    let mut other = opened(Screen::Resources);
    assert_eq!(other.arrow_key(false, "left"), Answer::Nothing);
    // A key held: the other arrow's key nothing.
    assert_eq!(open.arrow_key(false, "left"), Answer::Changed);
    assert_eq!(open.arrow_key(false, "l2"), Answer::Nothing);
}

#[test]
fn the_original_s_price_after_a_scroll_is_the_unscrolled_place_s() {
    // T-20 (`TWN-QUIRK-18`): after the right arrow, the place showing the Blackshard (8) is
    // labelled and priced at the Skull Helmet's (20), named and sold as the Blackshard.
    let mut open = original(&SEVEN);
    assert_eq!(click(&mut open, BACKPACK_RIGHT), Answer::Changed);
    assert_eq!(click(&mut open, SALE_FRAMES + 18), Answer::Changed);
    assert_eq!(text(&open, RATES + 6), "2000");
    assert_eq!(click(&mut open, TAKE + 6), Answer::Changed);
    assert_eq!(frame(&open, SOLD), Some(8));
    assert_eq!(text(&open, WANTED_AMOUNT), "2000");
    assert_eq!(text(&open, TRADER), "blackshard at the helmet's");
    open.hover(centre(&open, SALE_FRAMES + 18));
    assert_eq!(open.status(), "artifact 8");
    assert_eq!(open.place(18), Some(Place::Backpack(1)));
    assert_eq!(
        click(&mut open, TRADE),
        Answer::SellArtifact {
            place: Place::Backpack(1),
            take: 6,
        }
    );
    // Sold down to five with the offset kept: the drawing the backpack's first five, the name,
    // the right press and the sale (offset + p − 18) mod the count, the price p − 18's.
    let after = [20, 13, 45, 31, 37];
    open.artifacts(hero(&SEVEN).worn, after.to_vec());
    open.traded([0; RESOURCES]);
    assert_eq!(open.offset(), 1);
    assert_eq!(
        places(&open),
        vec![Some(20), Some(13), Some(45), Some(31), Some(37)]
    );
    // The line keeps its name until the mouse enters another item.
    open.hover(centre(&open, SALE_FRAMES + 18));
    assert_eq!(open.status(), "artifact 8");
    open.hover(centre(&open, OK));
    open.hover(centre(&open, SALE_FRAMES + 18));
    assert_eq!(open.status(), "artifact 13");
    assert_eq!(open.place(18), Some(Place::Backpack(1)));
    assert_eq!(click(&mut open, SALE_FRAMES + 18), Answer::Changed);
    assert_eq!(text(&open, RATES + 6), "2000");
    // A worn position is its own place in either profile; an empty backpack names none.
    assert_eq!(open.place(3), Some(Place::Worn(3)));
    let empty = original(&[]);
    assert_eq!(empty.place(18), None);
    assert_eq!(empty.place(30), None);
}

#[test]
fn screen_3_s_hover_names_places_and_a_right_press_holds_one() {
    let mut open = selling(&hero(&SEVEN));
    open.hover(centre(&open, SALE_FRAMES));
    assert_eq!(open.status(), "artifact 19");
    open.hover(centre(&open, SALE_FRAMES + 16));
    assert_eq!(open.status(), "artifact 3");
    open.hover(centre(&open, SALE_FRAMES + 22));
    assert_eq!(open.status(), "artifact 31");
    open.hover(centre(&open, TAKE + 6));
    assert_eq!(open.status(), "resource 6");
    open.hover(centre(&open, TRADE));
    assert_eq!(open.status(), "trade 3");
    open.hover(centre(&open, TO_SCREEN + 2));
    assert_eq!(open.status(), "to 2");
    open.hover(centre(&open, OK));
    assert_eq!(open.status(), "exit 3");
    // The arrows and an empty place: none.
    open.hover(centre(&open, BACKPACK_LEFT));
    assert_eq!(open.status(), "");
    open.hover(centre(&open, OK));
    open.hover(centre(&open, SALE_FRAMES + 1));
    assert_eq!(open.status(), "");
    // A right press: a place with an artifact, the war machines' too, not the book's.
    assert_eq!(open.right_press(centre(&open, SALE_FRAMES + 19)), Some(19));
    assert_eq!(open.right_press(centre(&open, SALE_FRAMES + 13)), Some(13));
    assert_eq!(open.right_press(centre(&open, SALE_FRAMES + 17)), None);
    assert_eq!(open.right_press(centre(&open, SALE_FRAMES + 1)), None);
    assert_eq!(open.right_press(centre(&open, TAKE)), None);
    assert_eq!(open.artifact(Place::Worn(13)), Some(4));
    assert_eq!(open.texts().untradable, "can't");
    // An artifact without a name: none.
    let mut more = hero(&SEVEN);
    more.worn[1] = Some(99);
    let mut open = selling(&more);
    open.hover(centre(&open, SALE_FRAMES + 1));
    assert_eq!(open.status(), "");
    // From screen 3 to screen 0 and back by screen 2: the offset 0 again.
    let town = Market {
        buttons: vec![
            (Screen::Resources, 2),
            (Screen::Buy, 3),
            (Screen::SellArtifact, 0),
        ],
        ..hero(&SEVEN)
    };
    let mut open = selling(&town);
    click(&mut open, BACKPACK_RIGHT);
    assert!(state(&open, TO_SCREEN + 1).hidden);
    assert_eq!(click(&mut open, TO_SCREEN), Answer::Changed);
    click(&mut open, TO_SCREEN + 2);
    click(&mut open, TO_SCREEN + 3);
    assert_eq!(open.screen(), Screen::SellArtifact);
    assert_eq!(open.offset(), 0);
}
