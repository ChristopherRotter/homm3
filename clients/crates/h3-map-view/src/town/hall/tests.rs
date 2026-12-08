use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::town::Table;
use crate::town::panel::TownLayout;

fn layout() -> TownLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml")).unwrap()
}

fn table() -> Table {
    Table::parse(&[
        include_str!("../../../../../map/town/base.toml"),
        include_str!("../../../../../map/town/ab.toml"),
    ])
    .unwrap()
}

fn art(faction: u8) -> HallArt {
    table().faction(faction).unwrap().hall.clone().unwrap()
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.hall-title": "Hall", "#,
        r#""map.town.hall-info_capitol": "One Capitol", "map.town.hall-info_water": "No water", "#,
        r#""map.town.hall-info_never": "Never", "map.town.hall-info_built": "{{name}} built", "#,
        r#""map.town.hall-info_cannot": "Not {{name}}", "#,
        r#""map.town.hall-info_afford": "Afford {{name}}", "#,
        r#""map.town.hall-info_build": "Build {{name}}", "map.town.hall-info_exit": "Exit", "#,
        r#""map.town.hall-info_options": "Options", "map.town.hall-today": "Today", "#,
        r#""map.town.neutral-name_mage-guild-2": "Guild 2", "#,
        r#""map.town.neutral-name_tavern": "Tavern", "map.town.neutral-name_capitol": "Capitol", "#,
        r#""map.town.neutral-name_shipyard": "Shipyard", "#,
        r#""map.town.neutral-name_blacksmith": "Smithy", "#,
        r#""map.town.dwelling_castle-30": "Guardhouse", "map.town.dwelling_castle-37": "Upg", "#,
        r#""map.town.resource-hint_mercury": "Mercury", "#,
        r#""map.town.resource-hint_date": "Date" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// `castle-looks`' town (`map/town/kept/hall-castle-looks.toml`): the Town and City Halls, the
/// Blacksmith, the Marketplace, Mage Guild 1; a Capitol in another town, no water.
const STANDING: [u8; 5] = [0, 12, 14, 16, 23];
const EVER: [u8; 6] = [0, 10, 11, 12, 14, 16];
const POSSIBLE: [u8; 13] = [1, 5, 7, 15, 18, 21, 30, 31, 32, 33, 34, 35, 36];
const BUILDABLE: [u8; 4] = [1, 5, 7, 15];
const PAYABLE: [u8; 1] = [5];

fn facts() -> Facts<'static> {
    Facts {
        faction: 0,
        viewer: 0,
        standing: &STANDING,
        every_built: &EVER,
        built_today: false,
        possible: &POSSIBLE,
        buildable: &BUILDABLE,
        payable: &PAYABLE,
        holds_capitol: true,
        water: false,
        own: true,
    }
}

#[test]
fn the_building_a_slot_shows() {
    let castle = art(0);
    // A dwelling its upgrade once ever built.
    assert_eq!(shown(&castle, 30, &[], &[]), 30);
    assert_eq!(shown(&castle, 30, &[], &[30]), 37);
    // The guild: the level above the standing one, the faction's top at most.
    assert_eq!(shown(&castle, 0, &[], &[]), 0);
    assert_eq!(shown(&castle, 0, &[0], &[0]), 1);
    assert_eq!(shown(&castle, 0, &[1], &[0, 1]), 2);
    assert_eq!(shown(&castle, 0, &[2], &[0, 1, 2]), 3);
    assert_eq!(shown(&castle, 0, &[3], &[0, 1, 2, 3]), 3);
    assert_eq!(shown(&art(2), 0, &[2], &[0, 1, 2]), 3);
    assert_eq!(shown(&art(2), 0, &[4], &[0, 1, 2, 3, 4]), 4);
    assert_eq!(shown(&art(6), 0, &[2], &[0, 1, 2]), 2);
    // The forts: the Citadel while the Fort stands, the Castle once the Citadel was built.
    assert_eq!(shown(&castle, 7, &[], &[]), 7);
    assert_eq!(shown(&castle, 7, &[7], &[7]), 8);
    assert_eq!(shown(&castle, 7, &[9], &[7, 8, 9]), 9);
    // The halls.
    assert_eq!(shown(&castle, 10, &[], &[]), 10);
    assert_eq!(shown(&castle, 10, &[10], &[10]), 11);
    assert_eq!(shown(&castle, 10, &[11], &[10, 11]), 12);
    assert_eq!(shown(&castle, 10, &[12], &[10, 11, 12]), 13);
    // The Marketplace the Silo once built.
    assert_eq!(shown(&castle, 14, &[], &[]), 14);
    assert_eq!(shown(&castle, 14, &[14], &[14]), 15);
    // The faction's own steps: a horde its upgrade once its level's upgrade was built, the
    // Castle's Tavern, the Rampart's Pond while it or the Fountain stands.
    assert_eq!(shown(&castle, 18, &[18], &[18]), 18);
    assert_eq!(shown(&castle, 18, &[], &[39]), 19);
    assert_eq!(shown(&castle, 5, &[5], &[5]), 22);
    let rampart = art(1);
    assert_eq!(shown(&rampart, 17, &[17], &[17]), 21);
    assert_eq!(shown(&rampart, 17, &[], &[17]), 17);
    assert_eq!(shown(&castle, 16, &[16], &[16]), 16);
}

#[test]
fn a_slots_look_and_frames() {
    let f = facts();
    let looks = [
        (16, Look::Built, 0, Some(0)),
        (5, Look::Paid, 1, None),
        (1, Look::Unpaid, 2, Some(2)),
        (30, Look::NotNow, 2, Some(1)),
        (13, Look::Never, 3, Some(1)),
    ];
    for (building, look, bar, mark) in looks {
        assert_eq!(Look::of(&f, building), look);
        assert_eq!(look.bar(), bar);
        assert_eq!(look.mark(), mark);
    }
}

#[test]
fn a_buildings_name_and_a_slots_text() {
    let t = texts();
    assert_eq!(name(0, 30, &t), "Guardhouse");
    assert_eq!(name(0, 37, &t), "Upg");
    assert_eq!(name(0, 5, &t), "Tavern");
    let f = facts();
    assert_eq!(slot_text(&f, 16, &t), "Smithy built");
    assert_eq!(slot_text(&f, 13, &t), "One Capitol");
    assert_eq!(slot_text(&f, 6, &t), "No water");
    assert_eq!(slot_text(&f, 30, &t), "Not Guardhouse");
    assert_eq!(slot_text(&f, 1, &t), "Afford Guild 2");
    assert_eq!(slot_text(&f, 5, &t), "Build Tavern");
    // Never: neither possible nor refused by the Capitol or the water.
    let never = Facts {
        holds_capitol: false,
        water: true,
        ..f
    };
    assert_eq!(slot_text(&never, 13, &t), "Never");
    assert_eq!(slot_text(&never, 6, &t), "Never");
    // Built today: every slot's the same, a built one's too.
    let today = Facts {
        built_today: true,
        ..f
    };
    assert_eq!(slot_text(&today, 16, &t), "Today");
    assert_eq!(slot_text(&today, 5, &t), "Today");
}

#[test]
fn an_items_text() {
    let t = texts();
    assert_eq!(item_text(id::EXIT, &t), "Exit");
    assert_eq!(item_text(1002, &t), "Mercury");
    assert_eq!(item_text(1008, &t), "Date");
    assert_eq!(item_text(1010, &t), "Mercury");
    assert_eq!(item_text(id::TITLE, &t), "Options");
    assert_eq!(item_text(id::BAR, &t), "Options");
}

#[test]
fn the_castles_hall_opened() {
    let layout = layout();
    let t = texts();
    let castle = art(0);
    let hall = Hall::open(&layout.hall, (&castle, "HALLCSTL.def"), &facts(), &t);
    // Its 16 slots on TPTHBkCs.pcx, in the viewer's colours; the title; the status empty.
    assert_eq!(hall.slots.len(), 16);
    assert_eq!(hall.shown.pictures[&id::BACKGROUND], "TPTHBkCs.pcx");
    assert_eq!(hall.shown.players[&id::BACKGROUND], 0);
    assert_eq!(hall.shown.texts[&id::TITLE], "Hall");
    assert_eq!(hall.status(), "");
    // The slots' buildings (kept: the guild 1, the Tavern, the Shipyard, the Silo, the Fort, the
    // Capitol, the Blacksmith, the horde, the Stables) and their items after the background.
    assert_eq!(
        hall.slots,
        [30, 31, 32, 33, 34, 35, 36, 1, 5, 6, 15, 7, 13, 16, 18, 21]
    );
    let ids: Vec<u16> = hall.dialog.items.iter().map(Item::id).collect();
    assert_eq!(&ids[..5], [0, 400, 600, 700, 800]);
    assert_eq!(&ids[ids.len() - 4..], [501, 502, 503, id::EXIT]);
    let frame = |id: u16| match hall.dialog.item(id) {
        Some(Item::Def(d)) => (d.frame, d.at),
        _ => (99, [0, 0]),
    };
    // The kept frames and places: the Capitol (k 12) at (34, 37) grey, the Tavern (k 8) green,
    // the Blacksmith (k 13) gold with the check.
    assert_eq!(frame(412), (3, [33, 108]));
    assert_eq!(frame(712), (13, [34, 37]));
    assert_eq!(frame(812), (1, [169, 91]));
    assert_eq!(frame(408), (1, [421, 108]));
    assert_eq!(frame(413), (0, [615, 108]));
    assert_eq!(frame(813), (0, [751, 91]));
    assert!(hall.shown.state(808).hidden);
    assert!(!hall.shown.state(812).hidden);
    assert_eq!(hall.shown.texts[&608], "Tavern");
    match hall.dialog.item(612) {
        Some(Item::Label(l)) => assert_eq!((l.at, l.size), ([34, 108], [150, 17])),
        _ => panic!("no name 612"),
    }
}

#[test]
fn a_hall_without_its_background() {
    // No background of its slot count: none drawn.
    let layout = layout();
    let one = HallArt {
        slots: vec![[5, 0, 0]],
        next: Vec::new(),
        guild_top: 4,
        name_dx: -1,
    };
    let hall = Hall::open(&layout.hall, (&one, "HALLCSTL.def"), &facts(), &texts());
    assert_eq!(hall.shown.pictures[&id::BACKGROUND], "");
    assert_eq!(hall.slots, [5]);
    // Every faction's names but the Castle's 1 pixel left of the picture.
    match hall.dialog.item(600) {
        Some(Item::Label(l)) => assert_eq!(l.at, [33, 108]),
        _ => panic!("no name 600"),
    }
}

#[test]
fn the_items_under_the_mouse_and_the_hover() {
    let layout = layout();
    let t = texts();
    let f = facts();
    let mut hall = Hall::open(&layout.hall, (&art(0), "HALLCSTL.def"), &f, &t);
    let bar = &layout.kingdom_bar;
    // A slot's picture, name and mark name its building; its bar none.
    assert_eq!(hall.building(712), Some(13));
    assert_eq!(hall.building(612), Some(13));
    assert_eq!(hall.building(808), Some(5));
    assert_eq!(hall.building(412), None);
    assert_eq!(hall.building(799), None);
    // The bar's first column is the bar's; the name over the bar; the mark over the picture; the
    // kingdom bar's area and amount; the wide amounts none; off the screen nothing.
    assert_eq!(hall.under(bar, [33, 116]), Some(412));
    assert_eq!(hall.under(bar, [109, 116]), Some(612));
    assert_eq!(hall.under(bar, [177, 99]), Some(812));
    assert_eq!(hall.under(bar, [100, 586]), Some(1010));
    assert_eq!(hall.under(bar, [60, 586]), Some(1001));
    assert_eq!(hall.under(bar, [772, 576]), Some(id::EXIT));
    assert_eq!(hall.under(bar, [900, 900]), None);
    // The hover writes the status once an item.
    assert!(hall.hover((bar, [109, 72]), &f, &t));
    assert_eq!(hall.status(), "One Capitol");
    assert!(!hall.hover((bar, [110, 72]), &f, &t));
    assert!(hall.hover((bar, [497, 72]), &f, &t));
    assert_eq!(hall.status(), "Build Tavern");
    assert!(hall.hover((bar, [790, 300]), &f, &t));
    assert_eq!(hall.status(), "Options");
    assert!(hall.hover((bar, [100, 586]), &f, &t));
    assert_eq!(hall.status(), "Mercury");
    assert!(!hall.hover((bar, [900, 900]), &f, &t));
    assert_eq!(hall.status().to_string(), "Mercury");
}
