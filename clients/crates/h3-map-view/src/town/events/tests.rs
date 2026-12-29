//! The town events' boxes' tests.
#[cfg(test)]
extern crate std;

use super::*;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec;
use h3_map::Limits;
use h3_map::writer::{self, ObjectTemplate};
use h3_ui::text::pack::Pack;
use std::path::Path;
use std::sync::OnceLock;

use crate::situation::Situation;
use crate::town::visit::Visited;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The map of a situation's `towns` (a Castle's and a Rampart's templates for towns with events).
fn map(towns: &str) -> RawMap {
    map_with(towns, "")
}

/// [`map`] with the situation's terrain `patches` (E24 M7 T8b: water for a boat spot).
fn map_with(towns: &str, patches: &str) -> RawMap {
    let template = |def: &str, subclass: u32| {
        ObjectTemplate::from_objects_txt(&format!(
            "{def} {} {} 111111111 111111111 98 {subclass} 0 0",
            "1".repeat(48),
            "0".repeat(47) + "1"
        ))
        .unwrap()
    };
    let templates = [template("avccast0.def", 0), template("avcramp0.def", 1)];
    let (map, extras) = Situation::parse(&format!(
        "size = 36\nterrain = \"grass\"\nview = [0, 0, 0]\npatches = [{patches}]\n\
         heroes = [{{ at = [4, 4] }}, {{ at = [30, 30], owner = 1 }}]\ntowns = [{towns}]\n"
    ))
    .unwrap()
    .build(&BTreeMap::new(), &templates)
    .unwrap();
    h3_map::parse(
        &writer::write_with(&map, &extras).unwrap(),
        &Limits::default(),
    )
    .unwrap()
}

/// Each map object's owner as the map gives it.
fn owner(raw: &RawMap) -> impl Fn(usize) -> Option<u8> + '_ {
    |k| match &raw.objects.get(k)?.body {
        Body::Town(town) => (town.owner != NEUTRAL).then_some(town.owner),
        _ => None,
    }
}

/// The game texts the boxes name buildings and creatures with: their keys themselves.
fn named() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.event.built": "{{town}}: {{buildings}}", "#,
        r#""map.town.event.creatures": "{{amount}} {{creatures}} in {{town}}", "#,
        r#""map.hint.comma": ", ", "map.hint.and": " & ", "map.find.count": "{{amount}} {{name}}" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.event.built": "{{town}} has built a {{buildings}}.", "#,
        r#""map.town.event.creatures": "{{amount}} additional {{creatures}} available to recruit in {{town}}", "#,
        r#""map.hint.comma": ", ", "map.hint.and": " and ", "#,
        r#""map.find.count": "{{amount}} {{name}}" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn a_loss_takes_at_most_what_was_held() {
    let held = [26, 10, 0, 0, 0, 0, 20_500];
    let asked = [-30, -5, -3, 0, 0, 0, 1000];
    assert_eq!(change_made(held, asked), [-26, -5, 0, 0, 0, 0, 1000]);
}

#[test]
fn the_message_shows_the_change_made_in_resource_order() {
    let told = message("A town event.", [-26, -5, 0, 0, 0, 0, 1000]);
    assert_eq!(told.text, "A town event.");
    assert_eq!(told.pictures, vec![(0, -100_026), (1, -100_005), (6, 1000)]);
}

#[test]
fn an_event_with_neither_text_nor_change_shows_an_empty_box() {
    let told = message("", [0; 7]);
    assert!(told.text.is_empty() && told.pictures.is_empty());
}

#[test]
fn the_buildings_go_eight_a_box_each_naming_its_own() {
    let texts = texts();
    let name = |b: u8| format!("B{b}");
    let built: Vec<(u8, Vec<EventBox>)> = (1..=11).map(|b| (b, Vec::new())).collect();
    let boxes = buildings(("Town", 0), &built, &name, &texts);
    assert_eq!(boxes.len(), 2);
    assert_eq!(
        boxes[0].told.text,
        "Town has built a B1, B2, B3, B4, B5, B6, B7 and B8."
    );
    assert_eq!(boxes[0].told.pictures.len(), 8);
    assert_eq!(boxes[1].told.text, "Town has built a B9, B10 and B11.");
    assert_eq!(boxes[1].told.pictures, vec![(22, 9), (22, 10), (22, 11)]);
    assert!(boxes.iter().all(|b| !b.visit && b.resources == [0; 7]));
}

#[test]
fn a_building_alone_and_its_visits_before_its_box() {
    let texts = texts();
    let name = |_: u8| String::from("Stables");
    let visit = Told {
        text: String::from("A visit."),
        pictures: Vec::new(),
    };
    let shown = EventBox {
        visit: true,
        ..EventBox::own(visit.clone(), [0; 7])
    };
    let boxes = buildings(("Town", 1), &[(21, vec![shown])], &name, &texts);
    assert_eq!(boxes.len(), 2);
    assert_eq!((&boxes[0].told, boxes[0].visit), (&visit, true));
    assert_eq!(boxes[1].told.text, "Town has built a Stables.");
    assert_eq!(
        (boxes[1].told.pictures.clone(), boxes[1].visit),
        (vec![(23, 21)], false)
    );
    // An Academy's visit tells experience, whose level-ups follow its box (0x5BDC63); no other's.
    let learns = |v: Visited| {
        (
            EventBox::visit(v, &texts).visit,
            EventBox::visit(v, &texts).learns,
        )
    };
    assert_eq!(learns(Visited::Scholars(1_000)), (true, true));
    assert_eq!(learns(Visited::Stables), (true, false));
}

#[test]
fn the_creatures_name_the_first_alone_and_count_the_rest() {
    let texts = texts();
    let name =
        |creature: u16, count: u16| format!("C{creature}{}", if count == 1 { "" } else { "s" });
    let added = [(1, 5), (3, 1), (5, 3)];
    let told = creatures("Town", &added, &name, &texts).unwrap();
    assert_eq!(
        told.text,
        "5 additional C1s, 1 C3 and 3 C5s available to recruit in Town"
    );
    assert_eq!(
        told.pictures,
        vec![(21, 1 | 5 << 16), (21, 3 | 1 << 16), (21, 5 | 3 << 16)]
    );
    assert!(creatures("Town", &[], &name, &texts).is_none());
}

#[test]
fn a_town_s_events_fire_at_its_owner_s_start_and_build_once() {
    // E24 M7 T6c3 (design-m7 §7.47; `seat-town-event`'s town): the message box with the change
    // made (wood −30 asked, 26 held), the buildings by id (the Tavern, the Marketplace, the
    // Blacksmith, the dwellings of levels 1 and 2 and the upgraded one of level 4), the creatures
    // by level (level 3's lost without a dwelling, level 4's the upgrade's); Red's town without
    // events left out; an event once.
    let raw = map(concat!(
        "{ at = [8, 3], faction = 0, owner = 0, buildings = \"fort\" }, ",
        "{ at = [26, 31], faction = 1, owner = 1, buildings = \"fort\", bits = [3], events = [",
        "{ message = \"A town event.\", resources = [-30, -5, 0, 0, 0, 0, 1000], players = [1], ",
        "day = 1, bits = [6, 7, 8, 22, 25, 32], creatures = [5, 1, 3, 2, 0, 0, 0] }] }",
    ));
    let rules = rules();
    let mut towns = EventTowns::of(&raw, rules, &|_| None);
    assert_eq!(towns.towns.len(), 1);
    let numbers = Creatures::new(rules);
    let texts = named();
    let owner = owner(&raw);
    let none = |_: usize, _: &[Visited]| Vec::new();
    let name = |order: usize| format!("T{order}");
    let start = |colour, day| Start {
        colour,
        day,
        owner: &owner,
        name: &name,
        visits: &none,
    };
    let mut held = [26, 10, 26, 10, 10, 10, 20_500];
    let told = towns.fire(rules, &numbers, &start(1, 1), &mut held, &texts);
    assert_eq!(held, [0, 5, 26, 10, 10, 10, 21_500]);
    assert_eq!(told.len(), 3);
    assert_eq!(told[0].told.text, "A town event.");
    assert_eq!(told[0].resources, [-26, -5, 0, 0, 0, 0, 1000]);
    let built: Vec<i32> = told[1].told.pictures.iter().map(|p| p.1).collect();
    assert_eq!(built, vec![5, 14, 16, 30, 31, 40]);
    assert!(told[1].told.pictures.iter().all(|p| p.0 == BUILDING + 1));
    assert_eq!(told[1].resources, [0; 7]);
    assert_eq!(
        told[2].told.pictures,
        vec![(21, 14 | 5 << 16), (21, 16 | 1 << 16), (21, 21 | 2 << 16)]
    );
    assert!(
        told[2]
            .told
            .text
            .starts_with("5 creature.14, 1 creature.16 & 2 creature.21 in T1")
    );
    // Red's start, and Blue's next day: nothing.
    assert!(
        towns
            .fire(rules, &numbers, &start(0, 1), &mut held, &texts)
            .is_empty()
    );
    assert!(
        towns
            .fire(rules, &numbers, &start(1, 2), &mut held, &texts)
            .is_empty()
    );
}

#[test]
fn a_building_an_earlier_event_built_is_not_built_again() {
    // Two events of one start both building the same: the second's box names nothing of it, so
    // none shows; its message box always (an empty one).
    let raw = map(concat!(
        "{ at = [26, 31], faction = 0, owner = 1, buildings = \"fort\", bits = [3], events = [",
        "{ players = [1], day = 1, bits = [6] }, { players = [1], day = 1, bits = [6] }] }",
    ));
    let rules = rules();
    let mut towns = EventTowns::of(&raw, rules, &|_| None);
    let (owner, texts) = (owner(&raw), named());
    let start = Start {
        colour: 1,
        day: 1,
        owner: &owner,
        name: &|_| String::from("T"),
        visits: &|_, _| Vec::new(),
    };
    let told = towns.fire(rules, &Creatures::new(rules), &start, &mut [0; 7], &texts);
    let boxes: Vec<usize> = told.iter().map(|b| b.told.pictures.len()).collect();
    assert_eq!(boxes, vec![0, 1, 0]);
    assert!(told[0].told.text.is_empty() && told[2].told.text.is_empty());
}

#[test]
fn an_event_s_shipyard_is_built_where_the_town_has_a_boat_spot() {
    // E24 M7 T8b (readings R5; `town_events_apply` 0x5BFEB0, `town_boat_spot` 0x5C0C90): two of
    // Blue's Castles with an event building the Shipyard (bit 16, building 6), the first by the
    // water (the tile two rows below its entrance and a column left of it is water: the test
    // template's entrance is its top-left tile, (19, 26)), the second inland: the first's box
    // names the Shipyard, the second shows none (the Shipyard taken out).
    let event = "events = [{ players = [1], day = 1, bits = [16] }]";
    let raw = map_with(
        &format!(
            "{{ at = [26, 31], faction = 0, owner = 1, buildings = \"fort\", bits = [3], {event} }}, \
             {{ at = [12, 20], faction = 0, owner = 1, buildings = \"fort\", bits = [3], {event} }}"
        ),
        "{ terrain = \"water\", from = [10, 28], to = [18, 35] }",
    );
    let rules = rules();
    let mut towns = EventTowns::of(&raw, rules, &|_| None);
    let water: Vec<bool> = towns.towns.iter().map(|t| t.water).collect();
    assert_eq!(water, vec![true, false]);
    let (owner, texts) = (owner(&raw), named());
    let start = Start {
        colour: 1,
        day: 1,
        owner: &owner,
        name: &|order| format!("T{order}"),
        visits: &|_, _| Vec::new(),
    };
    let told = towns.fire(rules, &Creatures::new(rules), &start, &mut [0; 7], &texts);
    let shown: Vec<(&str, Vec<i32>)> = (told.iter())
        .map(|b| {
            (
                b.told.text.as_str(),
                b.told.pictures.iter().map(|p| p.1).collect(),
            )
        })
        .collect();
    assert_eq!(shown.len(), 3, "{shown:?}");
    assert_eq!(shown[1].1, vec![6]);
    assert!(shown[1].0.starts_with("T0: "), "{shown:?}");
    assert!(shown[2].0.is_empty() && shown[2].1.is_empty(), "{shown:?}");
    // A map whose game does not build (no player): no town has a spot.
    let mut setup = h3_map::import(&raw, rules).unwrap();
    setup.players.clear();
    assert!(boat_spots(&setup, rules).is_empty());
}

#[test]
fn a_random_town_takes_its_drawn_faction_and_a_map_without_events_none() {
    let raw = map(concat!(
        "{ at = [26, 31], faction = 0, owner = 1, buildings = \"fort\", bits = [3], events = [",
        "{ players = [1], day = 1, bits = [6] }] }",
    ));
    let rules = rules();
    let mut random = raw.clone();
    for object in &random.objects {
        if matches!(object.body, Body::Town(_)) {
            let template = usize::try_from(object.template).unwrap();
            random.templates[template].class = 77;
        }
    }
    let town = |raw: &RawMap, drawn: &dyn Fn(usize) -> Option<u8>| {
        EventTowns::of(raw, rules, drawn)
            .towns
            .first()
            .map(|t| t.faction)
    };
    assert_eq!(town(&random, &|_| Some(1)), Some(1));
    assert_eq!(town(&random, &|_| None), None);
    assert_eq!(town(&random, &|_| Some(9)), None);
    // A map that does not import, and one whose towns have no events.
    let mut broken = raw.clone();
    broken.objects[0].template = 99;
    assert_eq!(town(&broken, &|_| None), None);
    let plain = map("{ at = [26, 31], faction = 0, owner = 1, buildings = \"fort\" }");
    assert!(EventTowns::of(&plain, rules, &|_| None).towns.is_empty());
    assert_eq!(faction_id(rules, 9), None);
}

#[test]
fn a_building_s_visits_come_before_its_box_for_each_hero_there() {
    // E24 M7 T6c3b (design-m7 §7.48; `turn-town-visit`'s town): the Stables built by Red's event
    // (bit 20), each hero there taking its box before the buildings' box (two here: the closure's
    // heroes, the garrison hero's first); the Stables' points the rules' (TWN-STB-001).
    let raw = map(concat!(
        "{ at = [8, 3], faction = 0, owner = 0, buildings = \"fort\", bits = [3], events = [",
        "{ message = \"Built.\", players = [0], day = 2, bits = [20] }] }",
    ));
    let rules = rules();
    let mut towns = EventTowns::of(&raw, rules, &|_| None);
    let (owner, texts) = (owner(&raw), named());
    let asked = core::cell::RefCell::new(Vec::new());
    let visits = |object: usize, one: &[Visited]| {
        asked.borrow_mut().push((object, one.to_vec()));
        one.iter().chain(one).copied().collect()
    };
    let start = Start {
        colour: 0,
        day: 2,
        owner: &owner,
        name: &|_| String::from("T"),
        visits: &visits,
    };
    let told = towns.fire(rules, &Creatures::new(rules), &start, &mut [0; 7], &texts);
    let visit: Vec<bool> = told.iter().map(|b| b.visit).collect();
    assert_eq!(visit, vec![false, true, true, false]);
    assert_eq!(told[3].told.pictures, vec![(BUILDING, 21)]);
    assert_eq!(asked.into_inner(), vec![(2, vec![Visited::Stables])]);
    assert_eq!(visit::stables_points(rules), Some(400));
}

#[test]
fn a_town_event_s_boxes_as_play_lays_them_out() {
    // E24 M7 T6c4 (design-m7 §7.49): the record's facts laid out as a recording's.
    let json = concat!(
        r#"{ "map.town.event.built": "{{town}} has built a {{buildings}}.", "#,
        r#""map.town.event.creatures": "{{amount}} {{creatures}} in {{town}}", "#,
        r#""map.hint.comma": ", ", "map.hint.and": " and ", "map.find.count": "{{amount}} {{name}}", "#,
        r#""map.town.visit.stables": "Stables!", "#,
        r#""creature.1_one": "Halberdier", "creature.1_other": "Halberdiers", "#,
        r#""creature.4_one": "Swordsman", "creature.4_other": "Swordsmen", "town-name.3": "Listed" }"#,
    );
    let texts = Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    };
    let fired = TownFired {
        town: 0,
        name: TownName::Record(3),
        faction: 0,
        text: String::from("Built."),
        change: [0, 0, 0, 0, 0, 0, 1000],
        built: vec![(21, vec![Visited::Stables]), (5, Vec::new())],
        added: vec![(1, 4), (4, 1)],
    };
    let boxes = of_fired(&fired, &texts);
    let shown: Vec<(&str, bool, [i32; 7])> = (boxes.iter())
        .map(|b| (b.told.text.as_str(), b.visit, b.resources))
        .collect();
    assert_eq!(shown.len(), 4, "{shown:?}");
    assert_eq!(shown[0], ("Built.", false, [0, 0, 0, 0, 0, 0, 1000]));
    assert_eq!(shown[1], ("Stables!", true, [0; 7]));
    assert!(shown[2].0.starts_with("Listed has built a "), "{shown:?}");
    assert_eq!(boxes[2].told.pictures, vec![(22, 21), (22, 5)]);
    assert_eq!(shown[3].0, "4 Halberdiers and 1 Swordsman in Listed");
    // A town of its own name with nothing built and no creature: its message alone.
    let alone = TownFired {
        name: TownName::Own(String::from("Own")),
        built: Vec::new(),
        added: Vec::new(),
        ..fired
    };
    assert_eq!(of_fired(&alone, &texts).len(), 1);
}
