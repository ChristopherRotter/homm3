use super::*;
use alloc::vec;

use h3_ui::text::pack::Pack;

use crate::town::panel::TownLayout;

fn dialog() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .quick_view
}

fn texts() -> Catalogue {
    let json = r#"{ "object": { "33": "Garrison" },
        "map": { "popup": { "word": { "0": "Few", "8": "Legion" } } } }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// An army of three stacks.
fn three() -> [Option<Stack>; 7] {
    let mut army = [None; 7];
    for (place, (creature, count)) in army.iter_mut().zip([(4, 3), (7, 2000), (9, 25)]) {
        *place = Some(Stack { creature, count });
    }
    army
}

fn facts(level: u8) -> TownFacts {
    TownFacts {
        quick: QuickView {
            status: TownStatus {
                name: TownName::Own("Shoreham".into()),
                buildings: 1 << 11 | 1 << 8,
                garrison: true,
                army: three(),
                silo: vec![0, 2],
                income: 1000,
            },
            picture: 5,
            owner: 2,
        },
        level,
    }
}

/// The popup of the town at `level` beside the row at the line 228.
fn shown(level: u8) -> MessageBox {
    let art = status::tests::art();
    town((&dialog(), &art), &texts(), &facts(level), Stand::Row(228))
}

/// Which of the army's first pictures and counts show, and the town's own items.
fn seen(popup: &MessageBox) -> [Vec<bool>; 3] {
    let shows = |id: u16| !popup.shown.state(id).hidden;
    let own = [id::HALL, id::GARRISON, id::SILO, id::INCOME];
    [
        (id::STACKS..id::STACKS + 4).map(shows).collect(),
        (id::COUNTS..id::COUNTS + 4).map(shows).collect(),
        own.into_iter().map(shows).collect(),
    ]
}

#[test]
fn a_towns_popup_shows_its_army_by_the_level() {
    let (three, none) = (vec![true, true, true, false], vec![false; 4]);
    let whole = shown(3);
    assert_eq!(seen(&whole), [three.clone(), three.clone(), vec![true; 4]]);
    assert_eq!(whole.shown.texts[&id::NAME], "Shoreham");
    assert_eq!(whole.shown.frames[&id::PORTRAIT], 5);
    assert_eq!(whole.shown.players[&id::PICTURE], 2);
    let words = shown(2);
    assert_eq!(seen(&words), [three.clone(), three.clone(), none.clone()]);
    assert_eq!(words.shown.texts[&id::COUNTS], "Few");
    assert_eq!(words.shown.texts[&(id::COUNTS + 1)], "Legion");
    assert!(!words.shown.texts.contains_key(&id::INCOME));
    assert_eq!(seen(&shown(1)), [three, none.clone(), none.clone()]);
    assert_eq!(seen(&shown(0)), [none.clone(), none.clone(), none]);
    // The fort, the picture and the name at every level.
    assert!(!shown(0).shown.state(id::FORT).hidden);
}

#[test]
fn a_rows_popup_stands_beside_it_without_a_shadow() {
    let row = shown(0).dialog;
    assert_eq!((row.place, row.shadow), ([508 - 97, 228 - 93], None));
    let art = status::tests::art();
    let on_map = town(
        (&dialog(), &art),
        &texts(),
        &facts(3),
        Stand::Cell([18, 16]),
    );
    assert_eq!(on_map.dialog.place, [479, 413]);
    assert_eq!(on_map.dialog.shadow, Some([194, 186]));
}

#[test]
fn a_garrisons_popup_is_the_class_s_name_and_its_army() {
    let art = status::tests::art();
    let of = |level, colours| {
        let facts = GarrisonFacts {
            army: three(),
            level,
            colours,
        };
        garrison((&dialog(), &art), &texts(), &facts, Stand::Cell([9, 8]))
    };
    let popup = of(2, None);
    assert_eq!(popup.shown.texts[&id::NAME], "Garrison");
    assert_eq!(popup.shown.texts[&(id::COUNTS + 1)], "Legion");
    // Its own size, its background and its name's box of its own, no other item.
    assert_eq!(popup.dialog.shadow, Some([188, 182]));
    assert_eq!(popup.dialog.place, [288 - 94, 256 - 91]);
    assert!(popup.shown.players.is_empty());
    // In the last town's quick view's colours after one (MCL-Q518).
    assert_eq!(of(2, Some(3)).shown.players[&id::PICTURE], 3);
    let ids: Vec<u16> = popup.dialog.items.iter().map(Item::id).collect();
    let army = (id::STACKS..id::STACKS + 7).chain(id::COUNTS..id::COUNTS + 7);
    let all: Vec<u16> = [id::PICTURE, id::NAME].into_iter().chain(army).collect();
    assert_eq!(ids, all);
    let name = popup.dialog.items.iter().find_map(|i| match i {
        Item::Label(l) if l.id == id::NAME => Some((l.at, l.size)),
        _ => None,
    });
    assert_eq!(name, Some(([77, 13], [110, 24])));
    let [stacks, counts, _] = seen(&of(3, None));
    assert_eq!(stacks, counts);
    assert_eq!(seen(&of(0, None))[0], vec![false; 4]);
}
