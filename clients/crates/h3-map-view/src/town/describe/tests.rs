use super::*;
use alloc::vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.neutral-name_village-hall": "Village Hall", "#,
        r#""map.town.neutral-name_fort": "Fort", "map.town.neutral-name_blacksmith": "Smithy", "#,
        r#""map.town.neutral-text_village-hall": "It pays.", "map.town.neutral-text_fort": "Walls.", "#,
        r#""map.town.blacksmith-text_rampart": "First Aid.", "#,
        r#""map.town.silo-name_rampart": "Crystal Silo", "#,
        r#""map.town.silo-text_rampart": "Crystal daily.", "#,
        r#""map.town.special_rampart-17": "Mystic Pond", "#,
        r#""map.town.special_rampart-21": "Fountain", "map.town.special_castle-21": "Stables", "#,
        r#""map.town.special-text_rampart-17": "Pond text.", "#,
        r#""map.town.special-text_rampart-21": "Fountain text.", "#,
        r#""map.town.special-text_castle-21": "Stables text.", "#,
        r#""map.town.title": "[{{name}}] ", "map.town.paragraph": " | ", "#,
        r#""map.town.pond-none": "Nothing yet.", "#,
        r#""map.town.pond": "{{amount}} {{resource}} this week.", "#,
        r#""resource.4": "crystal" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn what_a_right_press_on_a_building_shows() {
    let hordes = [(18, 0), (19, 7), (24, 3)];
    for building in [0, 5, 9, 10, 14, 15, 16, 17, 21, 22, 26] {
        assert_eq!(press(0, building, &hordes), Some(Press::Describe(building)));
    }
    // 23 in the Tower, the Inferno, the Dungeon and the Stronghold only (the switch 0x5D3C65).
    for faction in [2, 3, 5, 6] {
        assert_eq!(press(faction, 23, &hordes), Some(Press::Describe(23)));
    }
    for faction in [0, 1, 4, 7, 8] {
        assert_eq!(press(faction, 23, &hordes), None);
    }
    // A horde by its hire level; one the hordes lack, the ship, 27 to 29: nothing.
    assert_eq!(press(1, 19, &hordes), Some(Press::Dwelling(7)));
    assert_eq!(press(1, 24, &hordes), Some(Press::Dwelling(3)));
    assert_eq!(press(1, 25, &hordes), None);
    for building in [20, 27, 28, 29, 44] {
        assert_eq!(press(1, building, &hordes), None);
    }
    // A dwelling by its index.
    assert_eq!(press(1, 30, &hordes), Some(Press::Dwelling(0)));
    assert_eq!(press(1, 43, &hordes), Some(Press::Dwelling(13)));
}

#[test]
fn a_buildings_name() {
    let t = texts();
    assert_eq!(name(0, 10, &t), "Village Hall");
    assert_eq!(name(1, 16, &t), "Smithy");
    // The Silo its faction's own; a special building BLDGSPEC's.
    assert_eq!(name(1, 15, &t), "Crystal Silo");
    assert_eq!(name(1, 21, &t), "Fountain");
}

#[test]
fn a_buildings_description_titled() {
    let t = texts();
    assert_eq!(text(0, 10, [0, -1], &t), "[Village Hall] It pays.");
    assert_eq!(text(0, 7, [0, -1], &t), "[Fort] Walls.");
    // The Silo's and the Blacksmith's their faction's own.
    assert_eq!(text(1, 15, [0, -1], &t), "[Crystal Silo] Crystal daily.");
    assert_eq!(text(1, 16, [0, -1], &t), "[Smithy] First Aid.");
    // Another faction's 21 tells no pond.
    assert_eq!(text(0, 21, [3, 4], &t), "[Stables] Stables text.");
}

#[test]
fn the_rampart_pond_and_fountain_tell_the_ponds_week() {
    let t = texts();
    // The Mystic Pond: its text and the week's (nothing yet, `rampart-right`'s).
    assert_eq!(
        text(1, 17, [0, -1], &t),
        "[Mystic Pond] Pond text. | Nothing yet."
    );
    // The Fountain adds the pond's text first.
    assert_eq!(
        text(1, 21, [0, -1], &t),
        "[Fountain] Fountain text. | Pond text. | Nothing yet."
    );
    assert_eq!(
        text(1, 21, [3, 4], &t),
        "[Fountain] Fountain text. | Pond text. | 3 crystal this week."
    );
}

#[test]
fn a_left_click_describes_the_buildings_that_open_nothing() {
    // The Silo and the Grail's building of any town.
    assert!(left(0, 15) && left(8, 26));
    // 17 but the Tower's, the Dungeon's and the Conflux's.
    assert!(left(1, 17) && !left(2, 17) && !left(5, 17) && !left(8, 17));
    // 21 but the Stronghold's and the Conflux's.
    assert!(left(0, 21) && !left(6, 21) && !left(8, 21));
    // 22 of the Rampart, the Tower and the Fortress.
    assert!(left(1, 22) && left(7, 22) && !left(0, 22) && !left(8, 22));
    // 23 of the Tower, the Inferno, the Dungeon and the Stronghold.
    assert!(left(3, 23) && left(6, 23) && !left(0, 23));
    // Anything else (the Tavern, a dwelling) opens its own.
    assert!(!left(0, 5) && !left(0, 30));
}

#[test]
fn a_left_click_on_the_ship_the_companions_and_some_22s_and_23s_does_nothing() {
    // E24 M7 T8b (K9, `town_screen_proc` 0x5D3240's cases straight to its end 0x5D4217): the ship
    // and the halls' companions of every faction, the Conflux's 22, the 23 of the Castle, the
    // Rampart, the Necropolis, the Fortress and the Conflux; not the others'.
    for building in [20, 27, 28, 29] {
        assert!(left_nothing(0, building), "{building}");
    }
    assert!(left_nothing(8, 22) && !left_nothing(1, 22));
    for faction in [0, 1, 4, 7, 8] {
        assert!(left_nothing(faction, 23), "{faction}");
    }
    for faction in [2, 3, 5, 6] {
        assert!(!left_nothing(faction, 23), "{faction}");
    }
    assert!(!left_nothing(0, 5));
}
