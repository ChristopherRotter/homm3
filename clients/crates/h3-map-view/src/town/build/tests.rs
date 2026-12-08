#[cfg(test)]
extern crate std;

use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_assets::fnt::Glyph;
use h3_ui::text::pack::Pack;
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

fn layout() -> BuildLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .build
}

/// A font whose every character is 6 pixels wide (1 + 4 + 1).
fn font() -> Font {
    Font {
        height: 10,
        y_offset: 0,
        glyphs: (0..256)
            .map(|_| Glyph {
                left: 1,
                width: 4,
                right: 1,
                pixels: Vec::new(),
            })
            .collect(),
    }
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.build-title": "Build {{name}}", "#,
        r#""map.town.build-cancel": "Keep {{name}}", "map.town.build-requires": "Requires:", "#,
        r#""map.town.build-comma": ",", "map.town.build-gap": "  ", "#,
        r#""map.town.build-line": "\n", "map.town.build-met": "All met.", "#,
        r#""map.town.hall-info_capitol": "One Capitol", "map.town.hall-info_water": "No water", "#,
        r#""map.town.hall-info_never": "Never", "#,
        r#""map.town.neutral-name_mage-guild-1": "Guild", "#,
        r#""map.town.neutral-name_tavern": "Tavern", "map.town.neutral-name_fort": "Fort", "#,
        r#""map.town.neutral-text_tavern": "Drinks.", "#,
        r#""map.town.silo-text_castle": "Ore daily.", "#,
        r#""map.town.blacksmith-text_castle": "Ballista.", "#,
        r#""map.town.special-text_castle-21": "Stables text.", "#,
        r#""map.town.dwelling-text_castle-30": "Pikemen.", "#,
        r#""map.town.cost": "{{cost}}" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A Castle that ever built the Village Hall alone, every other building possible, the Tavern
/// and the Fort buildable, the Tavern paid; the owner holds a Capitol, the town has no water.
fn facts() -> Facts<'static> {
    Facts {
        faction: 0,
        viewer: 3,
        standing: &[10],
        every_built: &[10],
        built_today: false,
        possible: &[0, 5, 7, 13, 16, 30],
        buildable: &[5, 7],
        payable: &[5],
        holds_capitol: true,
        water: false,
        own: true,
    }
}

#[test]
fn a_factions_record_from_the_rules() {
    let castle = Record::of(rules(), 0).unwrap();
    // The Tavern: 5 wood and 500 gold, in the original's order (wood 0, gold 6).
    let tavern = castle.entry(5).unwrap();
    assert_eq!(tavern.cost, [(0, 5), (6, 500)]);
    assert!(tavern.requires.is_empty());
    // The City Hall requires the Town Hall and supersedes it and the Village Hall.
    let city = castle.entry(12).unwrap();
    assert!(city.requires.contains(&11));
    assert_eq!(city.supersedes, [10, 11]);
    assert!(castle.entry(44).is_none());
    assert!(Record::of(rules(), 9).is_none());
}

#[test]
fn what_a_building_still_requires() {
    // The Tower's Cloud Temple with the Tavern, the Fort, the Village Hall and the Workshop
    // (`build-cloud`): the guild, the Parapet, the Golem Factory, the Mage Tower, the Altar and
    // the Pavilion.
    let tower = Record::of(rules(), 2).unwrap();
    assert_eq!(tower.missing(36, &[5, 7, 10, 30]), [0, 31, 32, 33, 34, 35]);
    // A building the record lacks requires nothing.
    assert!(tower.missing(44, &[]).is_empty());
    // What another missing one supersedes is left out, but a horde's.
    let entry = |requires: Vec<u8>, supersedes: Vec<u8>| Entry {
        cost: Vec::new(),
        requires,
        supersedes,
    };
    let record = Record {
        entries: [
            (1, entry(vec![0], vec![0])),
            (18, entry(Vec::new(), vec![30])),
            (40, entry(vec![0, 1, 18, 30], Vec::new())),
        ]
        .into_iter()
        .collect(),
    };
    assert_eq!(record.missing(40, &[]), [1, 18, 30]);
    assert_eq!(record.missing(40, &[1]), [0, 18, 30]);
}

#[test]
fn a_buildings_description() {
    let t = texts();
    assert_eq!(description(0, 15, &t), "Ore daily.");
    assert_eq!(description(0, 16, &t), "Ballista.");
    assert_eq!(description(0, 5, &t), "Drinks.");
    assert_eq!(description(0, 21, &t), "Stables text.");
    assert_eq!(description(0, 30, &t), "Pikemen.");
}

#[test]
fn the_requirements_text() {
    let (t, f, font) = (texts(), facts(), font());
    let text = |building: u8, missing: &[u8], width: i64, facts: &Facts<'_>| {
        requirements(facts, (building, missing), (&font, width), &t)
    };
    assert_eq!(text(13, &[], 332, &f), "One Capitol");
    assert_eq!(text(6, &[], 332, &f), "No water");
    assert_eq!(text(9, &[], 332, &f), "Never");
    assert_eq!(text(5, &[], 332, &f), "All met.");
    // Without a refusal the Capitol and the Shipyard list what they lack.
    let open = Facts {
        holds_capitol: false,
        water: true,
        possible: &[6, 13],
        ..f
    };
    assert_eq!(text(13, &[], 332, &open), "All met.");
    assert_eq!(text(6, &[], 332, &open), "All met.");
    // Wide enough: one line after the head's.
    assert_eq!(
        text(30, &[0, 5, 7], 332, &f),
        "Requires:\nGuild,  Tavern,  Fort"
    );
    // 100 pixels (16 characters): "Tavern" breaks the line before it, the gap's space left.
    assert_eq!(
        text(30, &[0, 5, 7], 100, &f),
        "Requires:\nGuild, \nTavern,  Fort"
    );
    // 90 pixels: the first comma breaks the line before "Guild" (already a break; the line starts
    // there now), "Fort" the next.
    assert_eq!(
        text(30, &[0, 5, 7], 90, &f),
        "Requires:\nGuild,  Tavern, \nFort"
    );
}

#[test]
fn the_tavern_s_dialog() {
    let (layout, t, f, font) = (layout(), texts(), facts(), font());
    let tavern = Record::of(rules(), 0).unwrap().entry(5).unwrap().clone();
    let shows = Shows {
        building: 5,
        entry: &tavern,
        missing: &[],
        popup: false,
    };
    let mut build = Build::open(&layout, ("HALLCSTL.def", &font), &f, shows, &t);
    assert_eq!(build.dialog.place, [202, 40]);
    assert_eq!(build.dialog.shadow, Some([395, 520]));
    assert_eq!(build.shown.players[&id::BACKGROUND], 3);
    assert_eq!(build.shown.defs[&id::PICTURE], "HALLCSTL.def");
    assert_eq!(build.shown.frames[&id::PICTURE], 5);
    assert_eq!(build.shown.texts[&id::TITLE], "Build Tavern");
    assert_eq!(build.shown.texts[&id::DESCRIPTION], "Drinks.");
    assert_eq!(build.shown.texts[&id::REQUIREMENTS], "All met.");
    assert!(!build.shown.state(id::BUILD).disabled);
    assert!(!build.shown.state(id::CANCEL).hidden);
    // Its two costs at the places of two: wood at (124, 340), gold at (204, 340).
    let tail: Vec<(u16, [i32; 2])> = build.dialog.items[11..]
        .iter()
        .map(|i| (i.id(), i.area().unwrap().0))
        .collect();
    assert_eq!(
        tail,
        [
            (100, [124, 380]),
            (110, [142, 340]),
            (101, [204, 380]),
            (111, [222, 340])
        ]
    );
    assert_eq!(build.shown.texts[&101], "500");
    match build.dialog.item(111) {
        Some(Item::Def(d)) => assert_eq!((d.frame, d.def.as_deref()), (6, Some("Resource.def"))),
        _ => panic!("no gold"),
    }
    // The hover: Build's, Cancel's, another item's empty; the same item again nothing; off the
    // dialog empty.
    assert!(build.hover([279, 501], &t));
    assert_eq!(build.shown.texts[&id::STATUS], "Build Tavern");
    assert!(!build.hover([280, 501], &t));
    assert!(build.hover([524, 501], &t));
    assert_eq!(build.shown.texts[&id::STATUS], "Keep Tavern");
    assert!(build.hover([400, 100], &t));
    assert_eq!(build.shown.texts[&id::STATUS].to_string(), "");
    assert!(build.hover([100, 300], &t));
    assert!(!build.hover([100, 301], &t));
}

#[test]
fn a_dialog_disabled_held_or_free() {
    let (layout, t, f, font) = (layout(), texts(), facts(), font());
    let free = Entry::default();
    let shows = |building: u8, popup: bool| Shows {
        building,
        entry: &free,
        missing: &[],
        popup,
    };
    // The Fort is not paid, the Village Hall built: Build disabled. No cost: no cost's items.
    for building in [7, 10] {
        let build = Build::open(
            &layout,
            ("HALLCSTL.def", &font),
            &f,
            shows(building, false),
            &t,
        );
        assert!(build.shown.state(id::BUILD).disabled);
        assert_eq!(build.dialog.items.len(), 11);
    }
    // The Tavern, buildable and paid: Build enabled; in an ally's town greyed (E24 M7 T4d2, the
    // constructor's owner test).
    let paid = Build::open(&layout, ("HALLCSTL.def", &font), &f, shows(5, false), &t);
    assert!(!paid.shown.state(id::BUILD).disabled);
    let ally = Facts { own: false, ..f };
    let greyed = Build::open(&layout, ("HALLCSTL.def", &font), &ally, shows(5, false), &t);
    assert!(greyed.shown.state(id::BUILD).disabled);
    // The popup without Build, Cancel and their boxes.
    let build = Build::open(&layout, ("HALLCSTL.def", &font), &f, shows(5, true), &t);
    for item in [id::BUILD_BOX, id::BUILD, id::CANCEL_BOX, id::CANCEL] {
        assert!(build.shown.state(item).hidden);
    }
    // A layout without the requirements' item: a width of 0, every name on a line of its own.
    let mut cut = layout.clone();
    cut.items.retain(|i| i.id() != id::REQUIREMENTS);
    let entry = Entry::default();
    let build = Build::open(
        &cut,
        ("HALLCSTL.def", &font),
        &f,
        Shows {
            building: 30,
            entry: &entry,
            missing: &[0, 5],
            popup: false,
        },
        &t,
    );
    assert_eq!(
        build.shown.texts[&id::REQUIREMENTS],
        "Requires:\nGuild, \nTavern"
    );
}
