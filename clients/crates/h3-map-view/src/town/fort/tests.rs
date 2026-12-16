#[cfg(test)]
extern crate std;

use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_kernel::Handle;
use h3_towns::{BuildingId, BuildingSet};
use h3_ui::text::pack::Pack;
use h3_view::tables;
use std::path::Path;
use std::sync::OnceLock;

use crate::town::panel::TownLayout;

/// The Dungeon's Portal of Summoning (its record's building of the role `portal`).
const PORTAL: u8 = 22;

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

fn layout() -> FortLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .fort
}

fn bar() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .kingdom_bar
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.fort-name_fort": "Fort", "map.town.fort-name_citadel": "Citadel", "#,
        r#""map.town.fort-name_castle": "Castle", "#,
        r#""map.town.available": "{{word}} {{count}}", "map.town.available-word": "Available:", "#,
        r#""map.town.fort-label_attack": "Attack", "map.town.fort-label_growth": "Growth", "#,
        r#""map.town.fort-hint_attack": "Attack Skill", "#,
        r#""map.town.fort-hint_defense": "Defense Skill", "#,
        r#""map.town.fort-exit": "Exit {{name}}", "#,
        r#""map.town.fort-recruit": "{{word}} {{creature}}", "#,
        r#""map.town.fort-recruit-word": "Recruit", "map.town.fort-value": "{{value}}", "#,
        r#""map.town.fort-damage-high": "-{{high}}", "#,
        r#""map.town.dwelling_castle-30": "Guardhouse", "map.town.dwelling_castle-37": "Upg", "#,
        r#""creature.0_other": "Pikemen", "creature.1_other": "Halberdiers", "#,
        r#""creature.12_other": "Angels", "map.town.resource-hint_mercury": "Mercury" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The record's buildings of the faction `code` by their original ids.
fn set(code: u8, originals: &[u8]) -> BuildingSet {
    let faction = rules()
        .core()
        .faction_by_key(FACTION_KEYS[usize::from(code)])
        .unwrap();
    let record = rules().towns().town(faction).unwrap();
    (record.buildings.iter())
        .zip((0..).map_while(BuildingId::from_index))
        .filter(|(b, _)| b.original_id.is_some_and(|o| originals.contains(&o)))
        .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id))
}

/// A town of the faction `code` with the buildings `built` ever built.
fn engine_town(code: u8, built: &[u8]) -> h3_towns::Town {
    let faction = rules()
        .core()
        .faction_by_key(FACTION_KEYS[usize::from(code)])
        .unwrap();
    h3_towns::Town::new(faction, set(code, built), BuildingSet::EMPTY)
}

/// `castle-mixed`'s town (`map/town/kept/fort-castle-mixed.toml`): the Fort, the upgraded
/// Guardhouse, the Archers' Tower, the Barracks and the upgraded Monastery.
const EVER: [u8; 11] = [0, 1, 5, 7, 10, 30, 31, 33, 35, 37, 42];
const STANDING: [u8; 9] = [1, 5, 7, 10, 23, 31, 33, 37, 42];
const AVAILABLE: [i32; 14] = [0, 9, 0, 4, 0, 0, 0, 14, 0, 0, 0, 0, 2, 0];

fn castle_rows() -> Vec<Row> {
    let growths = growths(rules(), &engine_town(0, &EVER), true);
    rows(
        rules(),
        tables(),
        &Town {
            faction: 0,
            every_built: &EVER,
            available: &AVAILABLE,
            growths: &growths,
            portal: None,
        },
    )
    .unwrap()
}

fn texts_of(fort: &Fort, ids: &[u16]) -> Vec<String> {
    ids.iter()
        .map(|id| fort.shown.texts.get(id).cloned().unwrap_or_default())
        .collect()
}

#[test]
fn a_castles_rows_and_their_growths() {
    let growths = growths(rules(), &engine_town(0, &EVER), true);
    // Each built index its creature's own (the Fort adds nothing, the Citadel half, the Castle
    // the whole), an upgraded level's at its upgrade's index, a level never built none.
    assert_eq!(&growths[..], &[0, 9, 0, 4, 0, 0, 0, 14, 0, 0, 0, 0, 2, 0]);
    let rows = castle_rows();
    assert_eq!(rows.len(), 7);
    let first = &rows[0];
    assert_eq!(
        (
            first.building,
            first.creature.number,
            first.count,
            first.growth
        ),
        (37, 1, Some(14), Some(14))
    );
    let c = &first.creature;
    assert_eq!(
        (c.attack, c.defense, c.damage, c.health, c.speed, c.town),
        (6, 5, [2, 3], 10, 5, Some(0))
    );
    assert_eq!(c.def.to_ascii_lowercase(), "chalbd.def");
    // A level never built: its base creature, no count, no growth.
    assert_eq!(
        (
            rows[2].building,
            rows[2].creature.number,
            rows[2].count,
            rows[2].growth
        ),
        (32, 4, None, None)
    );
    assert!(!rows.iter().any(|r| r.portal));
}

#[test]
fn a_portals_row_and_what_lacks() {
    let pikeman = Handle::from_raw(0);
    let none: [i32; 14] = [0; 14];
    let dungeon = Town {
        faction: 5,
        every_built: &[],
        available: &none,
        growths: &none,
        portal: Some((pikeman, 14)),
    };
    let rows = rows(rules(), tables(), &dungeon).unwrap();
    assert_eq!(rows.len(), 8);
    let portal = &rows[7];
    assert_eq!(
        (
            portal.building,
            portal.creature.number,
            portal.count,
            portal.growth,
            portal.portal
        ),
        (PORTAL, 0, Some(14), Some(0), true)
    );
    // A Portal's creature told in a town whose record has no building of the role (E24 M7 T8,
    // R2-4: the record's, no faction's code): no eighth row.
    let castle = Town {
        faction: 0,
        ..dungeon
    };
    assert_eq!(super::rows(rules(), tables(), &castle).unwrap().len(), 7);
    // A faction the rules lack; a Portal's creature they lack; creatures the tables lack.
    assert_eq!(rules_lacking(9, None, tables()), None);
    let unknown = Some((Handle::from_raw(9_999), 1));
    assert_eq!(rules_lacking(5, unknown, tables()), None);
    let empty = Tables {
        creatures: alloc::collections::BTreeMap::new(),
        ..tables().clone()
    };
    assert_eq!(rules_lacking(0, None, &empty), None);
    assert_eq!(
        Creature::of(rules(), tables(), Handle::from_raw(9_999)),
        None
    );
}

fn rules_lacking(
    faction: u8,
    portal: Option<(CreatureTypeId, i32)>,
    tables: &Tables,
) -> Option<Vec<Row>> {
    rows(
        rules(),
        tables,
        &Town {
            faction,
            every_built: &[],
            available: &[],
            growths: &[],
            portal,
        },
    )
}

#[test]
fn the_title_is_the_standing_forts() {
    let t = texts();
    assert_eq!(title_building(&[7]), 7);
    assert_eq!(title_building(&[8]), 8);
    assert_eq!(title_building(&[9]), 9);
    assert_eq!(title_building(&[]), 9);
    assert_eq!(title(&[7], &t), "Fort");
    assert_eq!(title(&[8], &t), "Citadel");
    assert_eq!(title(&[9], &t), "Castle");
}

#[test]
fn seven_rows_open() {
    let rows = castle_rows();
    let facts = Facts {
        faction: 0,
        viewer: 3,
        standing: &STANDING,
        rows: &rows,
    };
    let fort = Fort::open(&layout(), "HALLCSTL.def", &facts, &texts());
    assert_eq!(fort.rows, 7);
    assert_eq!(fort.shown.pictures[&id::BACKGROUND], "TPCastl7.pcx");
    assert_eq!(fort.shown.players[&id::BACKGROUND], 3);
    assert_eq!(fort.shown.texts[&id::BACKGROUND], "Fort");
    assert_eq!(fort.status(), "");
    // The background and the title first, then the rows' items kind by kind, the bar, its text
    // and Exit last.
    let ids: Vec<u16> = fort.dialog.items.iter().map(Item::id).collect();
    assert_eq!(&ids[..2], &[0, 0]);
    assert_eq!(
        &ids[ids.len() - 3..],
        &[id::STATUS_BAR, id::STATUS, id::EXIT]
    );
    assert_eq!(ids.len(), 2 + 7 * 20 + 3);
    // Row 0's texts: the upgraded Guardhouse's name, its count, its plural, its values.
    assert_eq!(
        texts_of(&fort, &[id::NAME, id::COUNT, id::PLURAL]),
        ["Upg", "Available: 14", "Halberdiers"]
    );
    let values: Vec<u16> = id::VALUES.to_vec();
    assert_eq!(texts_of(&fort, &values), ["6", "5", "2-3", "10", "5", "14"]);
    // Row 6 (the Angels' portal, never built: no count, no growth; their damage alone).
    let six: Vec<u16> = id::VALUES.iter().map(|v| v + 6).collect();
    assert_eq!(texts_of(&fort, &six), ["20", "20", "50", "200", "12", ""]);
    assert_eq!(texts_of(&fort, &[id::COUNT + 6]), [""]);
    assert_eq!(fort.shown.texts[&id::FIRST_LABEL], "Attack");
    // Row 6 in the middle; its picture the dwelling, its creature standing.
    let at = |id: u16| fort.dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(at(id::PICTURE + 6), ([210, 442], [150, 70]));
    assert_eq!(at(id::AREA), ([10, 22], [386, 126]));
    assert_eq!(at(id::VALUES[0]), ([300, 26], [91, 30]));
    assert_eq!(at(id::LABELS[5] + 1), ([694, 128], [91, 30]));
    let creatures: Vec<&Def> = (fort.dialog.items.iter())
        .filter_map(|i| match i {
            Item::Def(d) if d.creature => Some(d),
            _ => None,
        })
        .collect();
    assert_eq!(creatures.len(), 7);
    assert_eq!(
        (creatures[0].at, creatures[0].group, creatures[0].frame),
        ([169, 26], 2, 0)
    );
}

#[test]
fn eight_rows_with_the_portal_and_a_neutral_creature() {
    let mut rows = castle_rows();
    let mut portal = rows[0].clone();
    portal.portal = true;
    portal.building = PORTAL;
    portal.creature.town = None;
    rows.push(portal);
    let facts = Facts {
        faction: 5,
        viewer: 0,
        standing: &[9],
        rows: &rows,
    };
    let fort = Fort::open(&layout(), "HALLDUNG.def", &facts, &texts());
    assert_eq!(fort.rows, 8);
    assert_eq!(fort.shown.pictures[&id::BACKGROUND], "TPCastl8.pcx");
    assert_eq!(fort.shown.texts[&id::BACKGROUND], "Castle");
    let at = |id: u16| fort.dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(at(id::PICTURE + 6).0, [14, 442]);
    assert_eq!(at(id::PICTURE + 7).0, [408, 442]);
    // The Portal's creature first among the creatures; a neutral's background none.
    let first = (fort.dialog.items.iter()).find_map(|i| match i {
        Item::Def(d) if d.creature => Some(d.at),
        _ => None,
    });
    assert_eq!(first, Some([563, 425]));
    let blank = (fort.dialog.items.iter())
        .any(|i| matches!(i, Item::Picture(p) if p.id == id::NONE && p.picture.is_empty()));
    assert!(blank);
}

#[test]
fn the_hover_and_a_press() {
    let rows = castle_rows();
    let facts = Facts {
        faction: 0,
        viewer: 0,
        standing: &STANDING,
        rows: &rows,
    };
    let t = texts();
    let bar = bar();
    let mut fort = Fort::open(&layout(), "HALLCSTL.def", &facts, &t);
    let hover = |fort: &mut Fort, point: [i32; 2]| {
        fort.hover((&bar, point), &facts, &t)
            .then(|| fort.status().to_string())
    };
    // A label; an overlap answered by the later kind; the same item again nothing.
    assert_eq!(hover(&mut fort, [320, 35]).as_deref(), Some("Attack Skill"));
    assert_eq!(
        hover(&mut fort, [320, 50]).as_deref(),
        Some("Defense Skill")
    );
    assert_eq!(hover(&mut fort, [321, 51]), None);
    // A built row's area and its creature; an unbuilt one's nothing.
    assert_eq!(
        hover(&mut fort, [100, 30]).as_deref(),
        Some("Recruit Halberdiers")
    );
    assert_eq!(hover(&mut fort, [100, 200]).as_deref(), Some(""));
    // Exit, the bar's amount and area, the title; off the screen none.
    assert_eq!(hover(&mut fort, [770, 575]).as_deref(), Some("Exit Fort"));
    assert_eq!(hover(&mut fort, [120, 585]).as_deref(), Some("Mercury"));
    assert_eq!(hover(&mut fort, [90, 585]).as_deref(), Some("Mercury"));
    assert_eq!(hover(&mut fort, [400, 10]).as_deref(), Some(""));
    assert_eq!(hover(&mut fort, [900, 900]), None);
    // A press on a built row's area or label hires it; an unbuilt row, the title nothing.
    assert_eq!(fort.hires((&bar, [100, 60]), &facts), Some(0));
    assert_eq!(fort.hires((&bar, [320, 35]), &facts), Some(0));
    assert_eq!(fort.hires((&bar, [100, 200]), &facts), None);
    assert_eq!(fort.hires((&bar, [400, 10]), &facts), None);
    // The rows' items: the eighth's label is none of seven rows'.
    assert_eq!(fort.row_of(id::AREA + 6), Some(6));
    assert_eq!(fort.row_of(id::LABELS[1] + 7), None);
    assert_eq!(fort.row_of(id::NAME), None);
}

#[test]
fn the_portals_row_is_silent_but_hires() {
    let mut rows = castle_rows();
    let mut portal = rows[0].clone();
    portal.portal = true;
    rows.push(portal);
    let facts = Facts {
        faction: 5,
        viewer: 0,
        standing: &[9],
        rows: &rows,
    };
    let t = texts();
    let fort = Fort::open(&layout(), "HALLDUNG.def", &facts, &t);
    assert_eq!(fort.text(id::AREA + 7, &facts, &t), "");
    assert_eq!(fort.text(id::LABELS[0] + 7, &facts, &t), "Attack Skill");
    assert_eq!(fort.text(id::NAME, &facts, &t), "");
    assert_eq!(fort.hires((&bar(), [450, 470]), &facts), Some(7));
}
