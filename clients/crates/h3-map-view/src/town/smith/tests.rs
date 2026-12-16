//! The Blacksmith's dialog's tests.
#[cfg(test)]
extern crate std;

use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;
use h3_view::tables;
use std::path::Path;
use std::sync::OnceLock;

use crate::town::panel::TownLayout;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The battle's committed asset tables, Complete's.
fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let files: Vec<_> = ["base", "ab", "sod"]
            .iter()
            .map(|id| {
                let text = std::fs::read_to_string(dir.join(alloc::format!("{id}.toml"))).unwrap();
                tables::parse(&text).unwrap()
            })
            .collect();
        tables::load(&files, "sod").unwrap()
    })
}

fn layout() -> SmithLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .smith
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.smith-title": "Build a new {{name}}", "#,
        r#""map.town.smith-cost": "Resource cost:", "map.town.smith-buy": "Build {{name}}", "#,
        r#""map.town.smith-cancel": "Don't build {{name}}", "creature.146": "Ballista" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn ballista() -> Machine {
    Machine {
        creature: 146,
        def: "smbal.def".to_string(),
        artifact: 4,
        price: 2500,
    }
}

fn opened(buy: bool) -> Smith {
    let machine = ballista();
    let facts = Facts {
        viewer: 3,
        machine: &machine,
        buy,
    };
    Smith::open(&layout(), &facts, &texts())
}

/// The centre of the item `id`.
fn centre(smith: &Smith, id: u16) -> [i32; 2] {
    let d = &smith.dialog;
    let ([x, y], [w, h]) = d.item(id).and_then(Item::area).unwrap();
    [d.place[0] + x + w / 2, d.place[1] + y + h / 2]
}

#[test]
fn the_blacksmith_and_a_stronghold_s_ballista_yard_sell() {
    // By the record's `war_machine` (E24 M7 T8, R2-4); the Transformer by its role.
    use crate::town::dwelling::TownCreatures;
    let of = |faction| TownCreatures::of(rules(), tables(), faction).unwrap();
    let (castle, stronghold, necropolis) = (of(0), of(6), of(4));
    assert!(sells(&castle, 16));
    assert!(sells(&stronghold, 16));
    assert!(sells(&stronghold, 22));
    assert!(!sells(&castle, 22));
    assert!(!sells(&stronghold, 15));
    assert!(!sells(&TownCreatures::default(), 16));
    assert_eq!(
        (castle.transformer, necropolis.transformer),
        (None, Some(22))
    );
    assert!(sells(&necropolis, 16) && !sells(&necropolis, 22));
}

#[test]
fn a_building_s_machine_is_the_engine_s_by_the_tables() {
    let (rules, tables) = (rules(), tables());
    // The Castle's Blacksmith: the Ballista at 2 500 gold.
    let castle = machine(rules, tables, 0, 16).unwrap();
    assert_eq!(castle.price, 2500);
    assert_eq!(castle.artifact, 4);
    // The Stronghold's Blacksmith the Ammo Cart (1 000), its Ballista Yard the Ballista.
    let cart = machine(rules, tables, 6, 16).unwrap();
    assert_eq!(cart.price, 1000);
    assert_eq!(
        machine(rules, tables, 6, 22).unwrap().creature,
        castle.creature
    );
    // A building that sells none, or none of that id.
    assert_eq!(machine(rules, tables, 0, 15), None);
    assert_eq!(machine(rules, tables, 0, 99), None);
    // A faction without a record.
    assert_eq!(machine(rules, tables, 99, 16), None);
}

#[test]
fn the_dialog_opens_with_its_texts_and_its_machine_standing() {
    let smith = opened(true);
    assert_eq!(smith.dialog.place, [235, 106]);
    assert_eq!(smith.dialog.shadow, Some([329, 388]));
    assert_eq!(smith.shown.players.get(&id::BACKGROUND), Some(&3));
    assert_eq!(smith.shown.players.len(), 1);
    assert_eq!(smith.shown.texts[&id::TITLE], "Build a new Ballista");
    assert_eq!(smith.shown.texts[&id::COST], "Resource cost:");
    assert_eq!(smith.shown.texts[&id::PRICE], "2500");
    assert_eq!(smith.status(), "");
    assert!(smith.buys());
    let machine = smith.dialog.item(id::MACHINE).unwrap();
    assert!(
        matches!(machine, Item::Def(d) if d.def.as_deref() == Some("smbal.def")
        && d.group == 2 && d.frame == 0 && d.creature)
    );
    assert!(!opened(false).buys());
}

#[test]
fn the_hover_names_buy_and_cancel_once_and_skips_a_disabled_buy() {
    let texts = texts();
    let machine = ballista();
    let mut smith = opened(true);
    let buy = centre(&smith, id::BUY);
    assert_eq!(smith.under(buy), Some(id::BUY));
    assert!(smith.hover(buy, &machine, &texts));
    assert_eq!(smith.status(), "Build Ballista");
    assert!(!smith.hover(buy, &machine, &texts));
    assert!(smith.hover(centre(&smith, id::CANCEL), &machine, &texts));
    assert_eq!(smith.status(), "Don't build Ballista");
    assert!(smith.hover(centre(&smith, id::MACHINE), &machine, &texts));
    assert_eq!(smith.status(), "");
    // Outside the dialog nothing.
    assert_eq!(smith.under([0, 0]), None);
    assert!(!smith.hover([0, 0], &machine, &texts));
    // A disabled Buy is not found: the background under it.
    let poor = opened(false);
    assert_eq!(poor.under(buy), Some(id::BACKGROUND));
}

#[test]
fn the_machine_steps_through_its_group() {
    let mut smith = opened(true);
    // A group of one frame never moves.
    assert!(!smith.step(1));
    assert!(!smith.step(0));
    assert!(smith.step(3));
    assert_eq!(smith.frame, 1);
    assert!(smith.step(3));
    assert!(smith.step(3));
    assert_eq!(smith.frame, 0);
    let machine = smith.dialog.item(id::MACHINE).unwrap();
    assert!(matches!(machine, Item::Def(d) if d.frame == 0));
}

#[test]
fn a_machine_without_names_is_unnamed() {
    let unknown = Machine {
        creature: 999,
        ..ballista()
    };
    assert_eq!(name(&unknown, &texts()), "");
}
