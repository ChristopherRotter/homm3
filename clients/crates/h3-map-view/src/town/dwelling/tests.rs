use super::*;
use alloc::vec;
use h3_ui::text::pack::Pack;

fn art() -> DwellingArt {
    crate::town::panel::TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .dwelling
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.available": "{{word}} {{count}}", "map.town.available-word": "Available:", "#,
        r#""map.town.cost-label": "Cost Per Troop", "map.town.cost": "{{cost}}", "#,
        r#""creature.15_one": "Centaur Captain", "creature.15_other": "Centaur Captains" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The Rampart's Centaur Captain (90 gold) or a creature of `cost` without a town.
fn captain(cost: [u32; 7], town: Option<u8>) -> Creature {
    Creature {
        number: 15,
        def: "CECENT.def".into(),
        town,
        cost,
    }
}

fn place(dialog: &Dialog, id: u16) -> [i32; 2] {
    match dialog.item(id).unwrap() {
        Item::Def(d) => d.at,
        Item::Label(l) => l.at,
        Item::Picture(p) => p.at,
        other => panic!("another item: {other:?}"),
    }
}

#[test]
fn a_creature_of_gold_alone() {
    let creature = captain([0, 0, 0, 0, 0, 0, 90], Some(1));
    let (dialog, shown) = popup(&art(), &creature, 14, 0, &texts());
    assert_eq!((dialog.place, dialog.shadow), ([356, 16], Some([160, 320])));
    assert_eq!(shown.players[&id::BACKGROUND], 0);
    assert_eq!(shown.texts[&id::NAME], "Centaur Captains");
    assert_eq!(shown.texts[&id::AVAILABLE], "Available: 14");
    assert_eq!(shown.texts[&id::COST_LABEL], "Cost Per Troop");
    assert_eq!(shown.texts[&id::GOLD_COST], "90");
    // The gold centred alone, the other resource hidden.
    assert_eq!(place(&dialog, id::GOLD), [64, 238]);
    assert_eq!(place(&dialog, id::GOLD_COST), [64, 273]);
    assert!(shown.state(id::RESOURCE).hidden);
    assert!(shown.state(id::RESOURCE_COST).hidden);
    // The Rampart's background, the creature standing.
    match dialog.item(id::TOWN).unwrap() {
        Item::Picture(p) => assert_eq!(p.picture, "CrBkgRam.pcx"),
        other => panic!("another item: {other:?}"),
    }
    match dialog.item(id::CREATURE).unwrap() {
        Item::Def(d) => {
            assert_eq!(d.def.as_deref(), Some("CECENT.def"));
            assert_eq!((d.group, d.frame, d.creature), (2, 0, true));
        }
        other => panic!("another item: {other:?}"),
    }
}

#[test]
fn a_creature_of_gold_and_another_resource() {
    // Mercury and gems: the first not 0 (mercury) beside the gold; a neutral's background.
    let creature = captain([0, 2, 0, 0, 0, 1, 2000], None);
    let (dialog, shown) = popup(&art(), &creature, 0, 3, &texts());
    assert_eq!(place(&dialog, id::GOLD), [40, 238]);
    assert_eq!(place(&dialog, id::RESOURCE), [90, 238]);
    assert_eq!(shown.texts[&id::RESOURCE_COST], "2");
    assert_eq!(shown.texts[&id::GOLD_COST], "2000");
    assert!(!shown.state(id::RESOURCE).hidden);
    match dialog.item(id::RESOURCE).unwrap() {
        Item::Def(d) => assert_eq!(d.frame, 1),
        other => panic!("another item: {other:?}"),
    }
    match dialog.item(id::TOWN).unwrap() {
        Item::Picture(p) => assert_eq!(p.picture, "CrBkgNeu.pcx"),
        other => panic!("another item: {other:?}"),
    }
    assert_eq!(shown.players[&id::BACKGROUND], 3);
}

#[test]
fn a_dwellings_or_a_hordes_creature() {
    let creatures = TownCreatures {
        creatures: (0..14)
            .map(|i| (i != 3).then(|| captain([0; 7], Some(1))))
            .map(|c| c.map(|c| Creature { number: 0, ..c }))
            .enumerate()
            .map(|(i, c)| {
                c.map(|c| Creature {
                    number: u16::try_from(i).unwrap(),
                    ..c
                })
            })
            .collect(),
        hordes: vec![(18, 1), (19, 8)],
        ..TownCreatures::default()
    };
    assert_eq!(creatures.of_building(30).unwrap().number, 0);
    assert_eq!(creatures.of_building(43).unwrap().number, 13);
    assert_eq!(creatures.of_building(19).unwrap().number, 8);
    // A level the rules lack, a horde they lack, another building.
    assert!(creatures.of_building(33).is_none());
    assert!(creatures.of_building(24).is_none());
    assert!(creatures.of_building(10).is_none());
    assert!(creatures.at(14).is_none());
}
