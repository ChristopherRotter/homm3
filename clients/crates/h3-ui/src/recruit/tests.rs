//! The recruit dialog's tests (E24 M6 T2a): a dwelling of one creature, the four golems of a
//! Golem Factory, a creature that costs another resource, a read-only dialog.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::edit::{BACKSPACE, TAB, scan_of};

fn look() -> RecruitLayout {
    RecruitLayout {
        picture: String::from("TPrcrt.pcx"),
        towns: ["CrBkgNeu.pcx", "CrBkgCas.pcx"].map(String::from).to_vec(),
        title_font: String::from("bigfont.fnt"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        resources: String::from("resource.def"),
        status: String::from("StatBar.pcx"),
        button_back: String::from("Box64x32.pcx"),
        bar: scrollbar::Look {
            id: BAR,
            at: [176, 279],
            size: [135, 16],
            def: String::from("iGPCrDiv.def"),
            track: String::from("slider.pcx"),
            button: 16,
            step: 0,
        },
        max: String::from("ircbtns.def"),
        recruit: String::from("iBY6432.def"),
        cancel: String::from("iCN6432.def"),
    }
}

fn card(name: &str, count: u32, cost: [u32; 7]) -> Card {
    Card {
        title: format!("Recruit {name}"),
        def: format!("{name}.def"),
        town: Some(0),
        count,
        cost,
    }
}

fn gold(g: u32) -> [u32; 7] {
    [0, 0, 0, 0, 0, 0, g]
}

fn recruit(cards: Vec<Card>, treasury: u32) -> Recruit {
    Recruit {
        cards,
        resources: [10, 10, 10, 10, 10, 10, treasury],
        read_only: false,
    }
}

fn labels() -> Labels {
    Labels {
        cost: String::from("Cost Per Troop"),
        available: String::from("Available"),
        amount: String::from("Recruit"),
        total: String::from("Total Cost"),
    }
}

fn hints() -> Hints {
    Hints {
        max: String::from("Maximum"),
        recruit: String::from("Recruit"),
        cancel: String::from("Cancel"),
    }
}

fn opened(r: &Recruit) -> Open {
    opened_in(r, Bugs::Original)
}

fn opened_in(r: &Recruit, bugs: Bugs) -> Open {
    let window = layout(&look(), r, &labels(), (PLACE, 2));
    Open::new(window, r, (look().bar, bugs), (hints(), "game.pal"))
}

fn golems() -> Recruit {
    recruit(
        vec![
            card("Stone", 6, gold(150)),
            card("Iron", 5, gold(200)),
            card("Gold", 4, gold(500)),
            card("Diamond", 3, gold(750)),
        ],
        1_000,
    )
}

/// The screen's point of the dialog's `[x, y]`.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + x, PLACE[1] + y]
}

fn text(open: &Open, id: u16) -> String {
    open.window.message.shown.texts[&id].clone()
}

fn disabled(open: &Open, id: u16) -> bool {
    open.window.message.shown.state(id).disabled
}

fn hidden(open: &Open, id: u16) -> bool {
    open.window.message.shown.state(id).hidden
}

fn typed(open: &mut Open, keys: &str) {
    for c in keys.bytes() {
        let scan = scan_of(c).unwrap();
        assert_eq!(open.key(scan, "k"), Answer::Changed, "{c}");
    }
}

fn click(open: &mut Open, point: [i32; 2]) -> Answer {
    assert_eq!(open.press(point), Answer::Changed);
    open.release()
}

#[test]
fn the_items_are_the_executables_in_its_order() {
    let r = recruit(vec![card("Pikemen", 7, gold(60))], 2_000);
    let window = layout(&look(), &r, &labels(), (PLACE, 2));
    let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
    assert_eq!(
        ids,
        [
            BACKGROUND,
            551,
            552,
            553,
            554,
            TITLE,
            COST_LABEL,
            COST_GOLD_ICON,
            COST_OTHER_ICON,
            COST_GOLD,
            COST_OTHER,
            AVAILABLE_LABEL,
            AVAILABLE,
            AMOUNT_LABEL,
            AMOUNT,
            BAR,
            TOTAL_LABEL,
            TOTAL_GOLD_ICON,
            TOTAL_OTHER_ICON,
            TOTAL_GOLD,
            TOTAL_OTHER,
            STATUS_BACK,
            STATUS,
            BUTTON_BACKS[0],
            MAX,
            BUTTON_BACKS[1],
            RECRUIT,
            BUTTON_BACKS[2],
            CANCEL,
            BACKS,
            CREATURES,
            CARDS,
        ]
    );
    assert_eq!(window.dialog.place, PLACE);
    assert_eq!(window.dialog.shadow, Some(SIZE));
    assert_eq!(window.shown.players[&BACKGROUND], 2);
}

#[test]
fn the_cards_stand_where_their_count_puts_them() {
    assert_eq!(card_corners(0), Vec::<[i32; 2]>::new());
    assert_eq!(card_corners(1), [[193, 65]]);
    assert_eq!(card_corners(2), [[133, 65], [253, 65]]);
    assert_eq!(card_corners(3), [[30, 65], [193, 65], [356, 65]]);
    assert_eq!(card_corners(4).len(), 4);
    assert_eq!(card_corners(5), Vec::<[i32; 2]>::new());
    // More than four: the first four shown.
    let mut r = golems();
    r.cards.push(card("Extra", 1, gold(1)));
    let window = layout(&look(), &r, &labels(), (PLACE, 0));
    let creatures = window
        .dialog
        .items
        .iter()
        .filter(|i| matches!(i, Item::Def(d) if d.creature))
        .count();
    assert_eq!(creatures, 4);
    assert_eq!(opened(&r).cards.len(), 4);
}

#[test]
fn gold_alone_moves_its_icon_and_hides_the_other_resource() {
    let r = recruit(vec![card("Pikemen", 7, gold(60))], 2_000);
    let open = opened(&r);
    let item = |id| {
        open.window
            .message
            .dialog
            .item(id)
            .unwrap()
            .area()
            .unwrap()
            .0
    };
    assert_eq!(item(COST_GOLD_ICON), [98, 243]);
    assert_eq!(item(TOTAL_GOLD), [348, 279]);
    for id in [COST_OTHER_ICON, TOTAL_OTHER_ICON, COST_OTHER, TOTAL_OTHER] {
        assert!(hidden(&open, id), "{id}");
    }
    // A creature that costs gems shows them, the icons' frame the resource.
    let r = recruit(vec![card("Angels", 1, [0, 0, 0, 0, 0, 1, 3_000])], 5_000);
    let open = opened(&r);
    let item = |id| {
        open.window
            .message
            .dialog
            .item(id)
            .unwrap()
            .area()
            .unwrap()
            .0
    };
    assert_eq!(item(COST_GOLD_ICON), [74, 243]);
    assert!(!hidden(&open, COST_OTHER_ICON));
    assert_eq!(open.window.message.shown.frames[&TOTAL_OTHER_ICON], 5);
    assert_eq!(text(&open, COST_OTHER), "1");
}

#[test]
fn it_opens_on_the_first_card_with_nothing_bought() {
    let open = opened(&golems());
    assert_eq!(open.selected(), 0);
    assert_eq!(open.amount(), 0);
    assert_eq!(open.most(), 6);
    assert_eq!(text(&open, TITLE), "Recruit Stone");
    assert_eq!(text(&open, AVAILABLE), "6");
    assert_eq!(text(&open, AMOUNT), "0");
    assert_eq!(text(&open, COST_GOLD), "150");
    assert_eq!(text(&open, TOTAL_GOLD), "0");
    assert_eq!(text(&open, STATUS), "");
    assert_eq!(text(&open, COST_LABEL), "Cost Per Troop");
    assert!(disabled(&open, RECRUIT));
    assert!(!disabled(&open, MAX));
    assert!(!disabled(&open, BAR));
    assert_eq!(open.bar().ticks(), 7);
    assert!(!open.edit().focused());
}

#[test]
fn the_most_is_what_the_treasury_and_the_count_allow() {
    // 1 000 gold buys five of six at 150... six at 150 is 900.
    assert_eq!(opened(&golems()).most(), 6);
    let r = recruit(vec![card("Pikemen", 20, gold(60))], 300);
    assert_eq!(opened(&r).most(), 5);
    // The other resource bounds it too.
    let mut r = recruit(vec![card("Angels", 4, [0, 0, 0, 0, 0, 1, 3_000])], 20_000);
    r.resources[5] = 2;
    assert_eq!(opened(&r).most(), 2);
    // A gold cost of 0 bounds nothing (the original divides by it).
    let r = recruit(vec![card("Free", 3, [0; 7])], 0);
    assert_eq!(opened(&r).most(), 3);
}

#[test]
fn too_poor_disables_max_recruit_and_the_bar() {
    let r = recruit(vec![card("Pikemen", 7, gold(60))], 59);
    let mut open = opened(&r);
    assert_eq!(open.most(), 0);
    for id in [MAX, RECRUIT, BAR] {
        assert!(disabled(&open, id), "{id}");
    }
    assert_eq!(open.bar().ticks(), 1);
    let bar = [PLACE[0] + 176, PLACE[1] + 279, 135, 16];
    assert!(matches!(open.draws("P").last(), Some(Draw::Darken { rect }) if *rect == bar));
    // A press on the disabled bar does nothing.
    assert_eq!(open.press(at([240, 286])), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(MAX_KEY), "m"), Answer::Nothing);
}

#[test]
fn read_only_disables_the_three_whatever_the_treasury() {
    let mut r = golems();
    r.read_only = true;
    let open = opened(&r);
    assert_eq!(open.most(), 6);
    for id in [MAX, RECRUIT, BAR] {
        assert!(disabled(&open, id), "{id}");
    }
    assert!(!disabled(&open, CANCEL));
}

#[test]
fn max_sets_the_most_and_enables_recruit() {
    let mut open = opened(&golems());
    assert_eq!(click(&mut open, at([166, 329])), Answer::Changed);
    assert_eq!(open.amount(), 6);
    assert_eq!(text(&open, AMOUNT), "6");
    assert_eq!(text(&open, AVAILABLE), "0");
    assert_eq!(text(&open, TOTAL_GOLD), "900");
    assert_eq!(open.bar().value(), 6);
    assert!(!disabled(&open, RECRUIT));
    // By its hotkey too, the edit unfocused.
    let mut open = opened(&golems());
    assert_eq!(open.key(Scan::plain(MAX_KEY), "m"), Answer::Changed);
    assert_eq!(open.key_up("m"), Answer::Changed);
    assert_eq!(open.amount(), 6);
    // Another key does nothing then.
    assert_eq!(open.key(Scan::plain(0x30), "b"), Answer::Nothing);
}

#[test]
fn the_bar_sets_the_amount() {
    let mut open = opened(&golems());
    // The right arrow pressed and released: one more.
    assert_eq!(open.press(at([303, 287])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.amount(), 1);
    assert_eq!(text(&open, TOTAL_GOLD), "150");
    assert!(!disabled(&open, RECRUIT));
    // The thumb dragged to the track's right end: the most.
    assert_eq!(open.press(at([250, 287])), Answer::Changed);
    assert_eq!(open.moved(at([290, 287])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.amount(), 6);
    // The left arrow: one less.
    assert_eq!(open.press(at([180, 287])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.amount(), 5);
    // Dragged to the track's left end: 0, Recruit disabled again.
    assert_eq!(open.press(at([250, 287])), Answer::Changed);
    assert_eq!(open.moved(at([195, 287])), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.amount(), 0);
    assert!(disabled(&open, RECRUIT));
}

#[test]
fn the_edit_takes_digits_held_to_the_most() {
    let mut open = opened(&golems());
    // Unfocused: a digit is nobody's.
    assert_eq!(open.key(scan_of(b'3').unwrap(), "3"), Answer::Nothing);
    assert_eq!(open.typed('3'), Answer::Nothing);
    assert_eq!(open.caret_key(Caret::End), Answer::Nothing);
    assert_eq!(open.press(at([270, 250])), Answer::Changed);
    assert!(open.edit().focused());
    typed(&mut open, "4");
    assert_eq!(open.amount(), 4);
    assert_eq!(text(&open, AMOUNT), "4");
    assert_eq!(open.bar().value(), 4);
    typed(&mut open, "0");
    assert_eq!(open.amount(), 6);
    assert_eq!(open.key(Scan::plain(BACKSPACE), "b"), Answer::Changed);
    assert_eq!(open.amount(), 0);
    assert!(disabled(&open, RECRUIT));
    assert_eq!(open.typed('2'), Answer::Changed);
    assert_eq!(open.amount(), 2);
    assert_eq!(open.caret_key(Caret::Home), Answer::Changed);
    // M goes to the edit while it has the focus (a letter, dropped).
    assert_eq!(open.key(Scan::plain(MAX_KEY), "m"), Answer::Changed);
    assert_eq!(open.amount(), 2);
    // Tab is not the edit's.
    assert_eq!(open.key(Scan::plain(TAB), "t"), Answer::Nothing);
    // A character it cannot show is dropped.
    assert_eq!(open.typed('\u{e9}'), Answer::Changed);
    assert_eq!(open.amount(), 2);
}

#[test]
fn another_card_is_selected_with_the_amount_back_to_0() {
    let mut open = opened(&golems());
    open.max();
    assert_eq!(open.amount(), 6);
    let corners = card_corners(4);
    let middle = |c: [i32; 2]| at([c[0] + 50, c[1] + 65]);
    assert_eq!(open.press(middle(corners[2])), Answer::Changed);
    assert_eq!(open.selected(), 2);
    assert_eq!(open.amount(), 0);
    assert_eq!(open.most(), 2);
    assert_eq!(open.bar().ticks(), 3);
    assert_eq!(text(&open, TITLE), "Recruit Gold");
    assert_eq!(text(&open, AVAILABLE), "4");
    assert_eq!(text(&open, COST_GOLD), "500");
    assert!(disabled(&open, RECRUIT));
    // The selected card's press asks its creature's dialog; any card's right press holds it.
    assert_eq!(
        open.press(middle(corners[2])),
        Answer::Creature {
            card: 2,
            held: false
        }
    );
    assert_eq!(
        open.right_press(middle(corners[0])),
        Answer::Creature {
            card: 0,
            held: true
        }
    );
    assert_eq!(open.right_press(at([5, 5])), Answer::Nothing);
    assert_eq!(open.selected(), 2);
}

#[test]
fn the_frames_are_outlined_the_selected_card_brighter() {
    let open = opened(&golems());
    let draws = open.draws("PLAYERS.PAL");
    let fills: Vec<(u32, [i32; 4])> = draws
        .iter()
        .filter_map(|d| match d {
            Draw::Fill { rect, entry, .. } => Some((*entry, *rect)),
            _ => None,
        })
        .collect();
    // Four boxes and four cards, four sides each.
    assert_eq!(fills.len(), 32);
    let first = card_corners(4)[0];
    let top = [PLACE[0] + first[0] - 1, PLACE[1] + first[1] - 1, 102, 1];
    assert!(fills.contains(&(SELECTED_ENTRY, top)));
    assert_eq!(
        fills.iter().filter(|(e, _)| *e == SELECTED_ENTRY).count(),
        4
    );
    // The edit's draw replaces its label's; the bar's come last.
    assert!(draws.iter().any(|d| matches!(d, Draw::Edit { .. })));
    assert!(matches!(draws.last(), Some(Draw::Button { .. })));
}

#[test]
fn a_card_shows_the_frame_its_host_gives() {
    let mut open = opened(&golems());
    open.show(1, [0, 3]);
    let creature = open
        .draws("PLAYERS.PAL")
        .into_iter()
        .filter_map(|d| match d {
            Draw::Creature {
                def, group, frame, ..
            } if def == "Iron.def" => Some((group, frame)),
            _ => None,
        })
        .next();
    assert_eq!(creature, Some((0, 3)));
    // A card that is not there: nothing.
    open.show(9, [0, 1]);
    open.show(usize::MAX, [0, 1]);
}

#[test]
fn the_status_line_names_the_button_under_the_mouse() {
    let mut open = opened(&golems());
    assert!(open.hover(at([166, 329])));
    assert_eq!(text(&open, STATUS), "Maximum");
    assert!(!open.hover(at([167, 329])));
    // The disabled Recruit takes no mouse: no hint.
    assert!(open.hover(at([244, 329])));
    assert_eq!(text(&open, STATUS), "");
    open.max();
    assert!(open.hover(at([5, 5])));
    assert!(open.hover(at([244, 329])));
    assert_eq!(text(&open, STATUS), "Recruit");
    assert!(open.hover(at([322, 329])));
    assert_eq!(text(&open, STATUS), "Cancel");
    assert!(open.hover(at([5, 5])));
    assert_eq!(text(&open, STATUS), "");
    // Held: nothing.
    assert_eq!(open.press(at([322, 329])), Answer::Changed);
    assert!(!open.hover(at([166, 329])));
    assert_eq!(open.press(at([166, 329])), Answer::Nothing);
    assert_eq!(open.right_press(at([200, 100])), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(MAX_KEY), "m"), Answer::Nothing);
    assert_eq!(open.release(), Answer::Cancel);
}

#[test]
fn recruit_and_cancel_answer_their_host() {
    let mut open = opened(&golems());
    open.max();
    assert_eq!(open.press(at([244, 329])), Answer::Changed);
    assert_eq!(open.moved(at([244, 330])), Answer::Nothing);
    assert_eq!(open.release(), Answer::Recruit { card: 0, amount: 6 });
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Recruit { card: 0, amount: 6 });
    assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Changed);
    assert_eq!(open.key_up("e"), Answer::Cancel);
    // A press on nothing.
    assert_eq!(open.press(at([5, 5])), Answer::Nothing);
    // The bar held takes no other press.
    assert_eq!(open.press(at([200, 287])), Answer::Changed);
    assert_eq!(open.press(at([244, 329])), Answer::Nothing);
    assert_eq!(open.right_press(at([200, 100])), Answer::Nothing);
    assert!(!open.hover(at([244, 329])));
    assert_eq!(open.release(), Answer::Changed);
}

#[test]
fn no_card_selects_nothing() {
    let r = recruit(Vec::new(), 100);
    let open = opened(&r);
    assert_eq!(open.most(), 0);
}

#[test]
fn a_purchase_shows_the_counts_and_the_treasury_again() {
    // E24 M6 T2b (0x550C70 to 0x550CCD): the amount 0, the bar at 0, Recruit disabled, the card
    // selected kept and selected again with its refresh; the cards' pictures kept.
    let mut open = opened(&golems());
    assert_eq!(open.press(at([139, 66])), Answer::Changed);
    assert_eq!(click(&mut open, at([166, 329])), Answer::Changed);
    assert_eq!(open.amount(), 5);
    open.show(1, [2, 3]);
    let mut after = golems();
    after.cards[1].count = 0;
    after.resources[GOLD] = 0;
    open.again(&after);
    assert_eq!((open.selected(), open.amount(), open.most()), (1, 0, 0));
    assert_eq!(text(&open, AVAILABLE), "0");
    assert_eq!(text(&open, AMOUNT), "0");
    assert_eq!(open.bar().value(), 0);
    assert!(disabled(&open, RECRUIT) && disabled(&open, MAX) && disabled(&open, BAR));
    assert_eq!(open.window.message.shown.frames[&(CREATURES + 1)], 3);
    // Another card than the one selected keeps its count.
    assert_eq!(open.press(at([30, 66])), Answer::Changed);
    assert_eq!(text(&open, AVAILABLE), "6");
}

#[test]
fn a_drag_back_to_nothing_after_max_empties_the_amount_in_the_client_s_profile_alone() {
    // CLT-Q198 (c): the bar at 0, Max, the thumb dragged to the track's left end in one press.
    for (bugs, amount) in [(Bugs::Original, 6), (Bugs::Fixed, 0)] {
        let mut open = opened_in(&golems(), bugs);
        click(&mut open, at([166, 329]));
        assert_eq!(open.press(at([195, 287])), Answer::Changed);
        assert_eq!(open.bar().value(), 0);
        assert_eq!(open.amount(), amount, "{bugs:?}");
    }
}
