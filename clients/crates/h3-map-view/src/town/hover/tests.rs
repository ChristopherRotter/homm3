use super::*;
use alloc::string::ToString;
use h3_ui::text::pack::Pack;

use crate::layout::AdventureLayout;
use crate::town::dwelling::{Creature, TownCreatures};
use crate::town::panel::TownLayout;
use crate::town::{Buildings, Faction, PieceArt, Table};

fn panel() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .panel
}

fn bar() -> Dialog {
    let text = include_str!("../../../../../map/layouts/adventure.toml");
    AdventureLayout::parse(text).unwrap().resource_bar
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.building_castle": "Castle", "map.town.building_mage-guild": "Guild", "#,
        r#""map.town.building_tavern": "Tavern", "map.town.building_shipyard": "Shipyard", "#,
        r#""map.town.building_fort": "Fort", "map.town.building_citadel": "Citadel", "#,
        r#""map.town.building_village-hall": "Village", "map.town.building_town-hall": "Town", "#,
        r#""map.town.building_city-hall": "City", "map.town.building_capitol": "Capitol", "#,
        r#""map.town.building_marketplace": "Market", "map.town.building_silo": "Silo", "#,
        r#""map.town.building_blacksmith": "Smith", "map.town.special_rampart-21": "Pond", "#,
        r#""map.town.special": "special", "map.town.recruit": "Recruit {{creature}}", "#,
        r#""map.garrison.hint.split-army": "Split army", "map.town.view": "View {{town}}", "#,
        r#""map.town.exit": "Exit town", "map.town.daily-income": "Daily Income", "#,
        r#""map.town.growth-hint": "{{creature}} growth", "#,
        r#""map.town.resource-hint_wood": "Wood", "map.town.resource-hint_gold": "Gold", "#,
        r#""map.town.resource-hint_date": "Date", "map.town.resource-hint": "resource", "#,
        r#""map.garrison.hint.empty": "Empty", "#,
        r#""map.garrison.hint.select-garrison": "Select {{creature}} (in garrison)", "#,
        r#""map.garrison.hint.select-visiting": "Select {{creature}} (visiting)", "#,
        r#""creature.0_one": "Pikeman", "creature.0_other": "Pikemen", "#,
        r#""creature.2_one": "Archer", "creature.2_other": "Archers" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A view of two pieces (buildings 9 and 13), their zones 4 × 2 each, the second over the first
/// one column to the right.
fn view(shown: [bool; 2]) -> View {
    let pieces =
        [(9, 10, "TOCsCas3"), (13, 11, "TOCsCap")]
            .into_iter()
            .map(|(building, x, outline)| PieceArt {
                building,
                def: format!("d{building}"),
                x,
                y: 20,
                outline: outline.to_string(),
            });
    let table = Table {
        factions: vec![Faction {
            index: 0,
            background: "Back.pcx".to_string(),
            music: "CstleTown".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces: pieces.collect(),
        }],
    };
    let standing: Vec<u8> = [9, 13]
        .into_iter()
        .zip(shown)
        .filter_map(|(b, s)| s.then_some(b))
        .collect();
    let town = Buildings {
        standing: &standing,
        every_built: &[],
    };
    View::load(&table, 0, town, &|_| Some(1)).unwrap()
}

/// Zones of 4 × 2: the castle's every pixel set but its last, the capitol's first column clear.
fn zone(name: &str) -> Option<Zone<'static>> {
    let pixels: &'static [u8] = match name {
        "TZCsCas3.pcx" => &[1, 1, 1, 1, 1, 1, 1, 0],
        "TZCsCap.pcx" => &[0, 2, 2, 2, 0, 2, 2, 2],
        _ => return None,
    };
    Some(Zone {
        width: 4,
        height: 2,
        pixels,
    })
}

#[test]
fn a_zone_is_its_outlines_name_with_z() {
    assert_eq!(zone_name("TOCsCas1"), "TZCsCas1.pcx");
    assert_eq!(zone_name("T"), "TZ.pcx");
}

#[test]
fn the_click_map_is_the_last_zone_over_each_pixel() {
    let map = ClickMap::build(&view([true, true]), &zone).unwrap();
    // The castle's column 0 alone; the capitol's over the castle from column 2 (its column 1).
    assert_eq!(map.building([10, 20]), Some(9));
    assert_eq!(map.building([11, 20]), Some(9));
    assert_eq!(map.building([12, 20]), Some(13));
    assert_eq!(map.building([14, 21]), Some(13));
    assert_eq!(map.building([15, 21]), None);
    assert_eq!(map.building([10, 22]), None);
    // Off the screen: nothing.
    assert_eq!(map.building([-1, 20]), None);
    assert_eq!(map.building([10, -1]), None);
    assert_eq!(map.building([800, 20]), None);
    assert_eq!(map.building([10, 600]), None);
    // A hidden piece writes nothing; a missing zone fails.
    let map = ClickMap::build(&view([true, false]), &zone).unwrap();
    assert_eq!(map.building([12, 20]), Some(9));
    assert_eq!(map.building([13, 21]), None);
    assert_eq!(
        ClickMap::build(&view([true, true]), &|_| None),
        Err("TZCsCas3.pcx: no such zone".to_string())
    );
}

#[test]
fn a_zone_past_the_screens_edge_is_clipped() {
    let mut v = view([true, false]);
    v.pieces[0].x = 798;
    v.pieces[0].y = 599;
    let map = ClickMap::build(&v, &zone).unwrap();
    assert_eq!(map.building([799, 599]), Some(9));
    assert_eq!(map.building([798, 599]), Some(9));
    // A zone of no width writes nothing.
    let empty = |_: &str| {
        Some(Zone {
            width: 0,
            height: 0,
            pixels: &[],
        })
    };
    let map = ClickMap::build(&view([true, false]), &empty).unwrap();
    assert_eq!(map.building([10, 20]), None);
}

#[test]
fn the_item_under_the_mouse() {
    let (panel, bar) = (panel(), bar());
    let under = |point| under(&panel, &bar, 1, point);
    // The view's area; the hall's icon; Exit; the status bar.
    assert_eq!(under([300, 100]), Under::View);
    assert_eq!(under([99, 432]), Under::Item(id::HALL));
    assert_eq!(under([768, 559]), Under::Item(id::EXIT));
    assert_eq!(under([370, 564]), Under::Item(id::STATUS));
    // The list's frame takes no mouse: the first slot under it does; a slot past the count none
    // (the panel's picture under it).
    assert_eq!(under([768, 446]), Under::Item(id::SLOTS));
    assert_eq!(under([768, 478]), Under::Item(id::PANEL));
    // A bar's hidden selection frame over its slot; the crest under the portrait's frame.
    assert_eq!(under([334, 419]), Under::Item(0x73));
    assert_eq!(under([270, 419]), Under::Item(0x7B));
    // The resource bar over the panel: an amount (not the client's wide one over it), an area,
    // the date.
    assert_eq!(under([65, 587]), Under::Item(1001));
    assert_eq!(under([25, 587]), Under::Item(1009));
    assert_eq!(under([700, 587]), Under::Item(1008));
    assert_eq!(under([-5, -5]), Under::Nothing);
}

fn facts<'a>(standing: &'a [u8], towns: &'a [String]) -> Facts<'a> {
    Facts {
        faction: 1,
        standing,
        cells: &[Some(0), None],
        towns,
        top: 0,
        garrison: Side {
            hero: Some("Valeska"),
            army: Some(&[[0, 1], [-1, 0], [2, 5], [151, 1]]),
        },
        visitor: Side {
            hero: None,
            army: None,
        },
        creatures: &CREATURES,
        ally: false,
        visitor_ally: false,
        portal: None,
    }
}

/// The Rampart's creatures: the Pikeman at index 0 (named so by the catalogue), the Archer at
/// the first horde's index 1 (18), none at 7 (19's).
static CREATURES: TownCreatures = TownCreatures {
    creatures: Vec::new(),
    hordes: Vec::new(),
    smiths: Vec::new(),
    transformer: None,
};

fn creatures() -> TownCreatures {
    let creature = |number| {
        Some(Creature {
            number,
            def: String::new(),
            town: Some(1),
            cost: [0; 7],
        })
    };
    TownCreatures {
        creatures: vec![creature(0), creature(2)],
        hordes: vec![(18, 1), (19, 7)],
        ..TownCreatures::default()
    }
}

#[test]
fn a_buildings_text() {
    let t = texts();
    let cases: [(u8, &str); 23] = [
        (0, "Guild"),
        (4, "Guild"),
        (5, "Tavern"),
        (6, "Shipyard"),
        (20, "Shipyard"),
        (7, "Fort"),
        (8, "Citadel"),
        (9, "Castle"),
        (10, "Village"),
        (11, "Town"),
        (12, "City"),
        (13, "Capitol"),
        (14, "Market"),
        (15, "Silo"),
        (16, "Smith"),
        (21, "Pond"),
        // A dwelling's and a horde's creature by the town's creatures (MCL-STUB-200 lifted);
        // a level and a horde they lack: the empty name.
        (30, "Recruit Pikemen"),
        (18, "Recruit Archers"),
        (19, "Recruit "),
        (31, "Recruit Archers"),
        (32, "Recruit "),
        (24, "Recruit "),
        (27, ""),
    ];
    let creatures = creatures();
    for (building, text) in cases {
        assert_eq!(
            building_text(building, 1, &creatures, &t),
            text,
            "{building}"
        );
    }
    // Another faction's special building, and a faction past the table: the key's own form.
    assert_eq!(building_text(21, 0, &creatures, &t), "special");
    assert_eq!(building_text(26, 9, &creatures, &t), "special");
}

#[test]
fn the_hover_over_the_view_the_panel_and_nothing() {
    let t = texts();
    let map = ClickMap::build(&view([true, true]), &zone).unwrap();
    let towns = ["Ashford".to_string()];
    let f = facts(&[], &towns);
    assert_eq!(
        hover(Under::View, &map, &f, [10, 20], &t),
        Hovered {
            building: Some(9),
            status: Some("Castle".to_string()),
        }
    );
    assert_eq!(
        hover(Under::View, &map, &f, [300, 300], &t),
        Hovered {
            building: None,
            status: Some(String::new()),
        }
    );
    assert_eq!(
        hover(Under::Item(id::EXIT), &map, &f, [0, 0], &t),
        Hovered {
            building: None,
            status: Some("Exit town".to_string()),
        }
    );
    assert_eq!(
        hover(Under::Nothing, &map, &f, [0, 0], &t),
        Hovered {
            building: None,
            status: Some(String::new()),
        }
    );
}

#[test]
fn the_panels_texts() {
    let t = texts();
    let towns = ["Ashford".to_string()];
    let text = |item, standing: &[u8]| item_text(item, &facts(standing, &towns), &t);
    let some = |s: &str| Some(s.to_string());
    // The hall: the first standing of the Village, Town and City Halls, else the Capitol.
    assert_eq!(text(id::HALL, &[10, 11]), some("Village"));
    assert_eq!(text(id::HALL, &[11]), some("Town"));
    assert_eq!(text(id::HALL, &[12]), some("City"));
    assert_eq!(text(id::HALL, &[13]), some("Capitol"));
    // The fort: the first standing of the Fort, Citadel and Castle, else an empty text.
    assert_eq!(text(id::FORT, &[7, 8]), some("Fort"));
    assert_eq!(text(id::FORT, &[8]), some("Citadel"));
    assert_eq!(text(id::FORT, &[9]), some("Castle"));
    assert_eq!(text(id::FORT, &[]), some(""));
    assert_eq!(text(id::INCOME, &[]), some("Daily Income"));
    // A cell and its text the creature's singular; a hidden cell empty; the eighth empty too.
    assert_eq!(text(id::CELLS, &[]), some("Pikeman growth"));
    assert_eq!(text(id::GROWTHS, &[]), some("Pikeman growth"));
    assert_eq!(text(id::CELLS + 1, &[]), some(""));
    assert_eq!(text(id::GROWTHS + 6, &[]), some(""));
    assert_eq!(text(id::CELLS + 7, &[]), some(""));
    assert_eq!(text(id::GROWTHS + 7, &[]), some(""));
    // The list's slots: the town at top + n, none past the list.
    assert_eq!(text(id::SLOTS, &[]), some("View Ashford"));
    assert_eq!(text(id::SLOTS + 2, &[]), some("View "));
    assert_eq!(text(id::SPLIT, &[]), some("Split army"));
    assert_eq!(text(id::EXIT, &[]), some("Exit town"));
    // The resource bar: amounts, areas, the date.
    assert_eq!(text(1001, &[]), some("Wood"));
    assert_eq!(text(1007, &[]), some("Gold"));
    assert_eq!(text(1008, &[]), some("Date"));
    assert_eq!(text(1009, &[]), some("Wood"));
    assert_eq!(text(1015, &[]), some("Gold"));
    assert_eq!(text(1016, &[]), some(""));
    // The bars' pictures.
    assert_eq!(text(0x64, &[]), some("Select Valeska (in garrison)"));
    assert_eq!(text(0x7A, &[]), some("Select Valeska (in garrison)"));
    assert_eq!(text(0x7B, &[]), some("Select Valeska (in garrison)"));
    assert_eq!(text(0x7C, &[]), some("Empty"));
    assert_eq!(text(0x7D, &[]), some("Empty"));
    // The garrison's slots: one creature, an empty slot, several, a creature past 150, past
    // the army's slots; the visitor's bar without an army keeps the text.
    assert_eq!(text(0x73, &[]), some("Select Pikeman (in garrison)"));
    assert_eq!(text(0x74, &[]), some("Empty"));
    assert_eq!(text(0x75, &[]), some("Select Archers (in garrison)"));
    assert_eq!(text(0x76, &[]), some("Select  (in garrison)"));
    assert_eq!(text(0x77, &[]), some("Empty"));
    assert_eq!(text(0x8C, &[]), None);
    // Every other item an empty text.
    assert_eq!(text(id::NAME, &[]), some(""));
}

#[test]
fn the_visitors_bar_with_its_hero_and_army() {
    let t = texts();
    let towns = [];
    let mut f = facts(&[], &towns);
    f.visitor = Side {
        hero: Some("Ryland"),
        army: Some(&[[2, 1]]),
    };
    let text = |item| item_text(item, &f, &t);
    assert_eq!(text(0x7C), Some("Select Ryland (visiting)".to_string()));
    assert_eq!(text(0x8C), Some("Select Archer (visiting)".to_string()));
    // A resource past the bar's eight (none such): the key's own form.
    assert_eq!(resource_hint(9, &t), "resource");
}
