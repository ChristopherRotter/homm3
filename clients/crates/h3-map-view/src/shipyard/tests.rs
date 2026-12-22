use super::*;
use alloc::string::String;
use alloc::vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose texts are their records, the hero's name after 135's.
fn texts() -> Catalogue {
    let json = r#"{ "map.shipyard.title": "JK13", "map.shipyard.cost": "JK14",
        "map.shipyard.build": "599", "map.shipyard.cancel": "600",
        "map.shipyard.blocked": "135 {{name}}", "map.shipyard.taken": "52",
        "map.shipyard.poor": "330" }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

const TILE: Pos = Pos { x: 4, y: 6, z: 0 };

#[test]
fn the_boat_tile_is_the_words_second_and_third_bytes() {
    assert_eq!(boat_tile(0x0006_0400, 0), Some(TILE));
    assert_eq!(boat_tile(0x0006_0401, 1), Some(Pos { z: 1, ..TILE }));
    assert_eq!(boat_tile(0x00FF_FFFF, 0), None);
    assert_eq!(boat_tile(0x00FF_04FF, 0), None);
    assert_eq!(boat_tile(0x0006_FF00, 0), None);
}

#[test]
fn the_visit_by_its_facts() {
    let rich = [20, 10, 20, 10, 10, 10, 20000];
    assert_eq!(visit(None, false, &rich), Visit::Blocked);
    assert_eq!(visit(Some(TILE), true, &rich), Visit::Taken);
    assert_eq!(
        visit(Some(TILE), false, &rich),
        Visit::Dialog { tile: Some(TILE) }
    );
    let mut poor = rich;
    poor[6] = 999;
    assert_eq!(visit(Some(TILE), false, &poor), Visit::Poor);
    let mut no_wood = rich;
    no_wood[0] = 9;
    assert_eq!(visit(Some(TILE), false, &no_wood), Visit::Poor);
    // A boat tile taken comes before the treasury.
    assert_eq!(visit(Some(TILE), true, &poor), Visit::Taken);
}

#[test]
fn the_boat_built_and_its_price() {
    assert_eq!(
        boat(TILE),
        LiveBoat {
            at: TILE,
            kind: 1,
            facing: Facing::Right,
        }
    );
    assert_eq!(paid(PRICE), [-10, 0, 0, 0, 0, 0, -1000]);
}

#[test]
fn the_taken_box_stands_off_the_middle() {
    assert_eq!(placed(Visit::Taken), Some([208, 40]));
    assert_eq!(placed(Visit::Poor), None);
}

#[test]
fn the_boxes_and_the_dialogs_texts() {
    let texts = texts();
    assert_eq!(
        refusal(Visit::Blocked, "Orrin", &texts).unwrap(),
        "135 Orrin"
    );
    assert_eq!(refusal(Visit::Taken, "Orrin", &texts).unwrap(), "52");
    assert_eq!(refusal(Visit::Poor, "Orrin", &texts).unwrap(), "330");
    assert_eq!(refusal(Visit::Dialog { tile: None }, "Orrin", &texts), None);
    let shown = super::texts(&texts);
    assert_eq!(
        [shown.title, shown.cost, shown.build, shown.cancel],
        ["JK13", "JK14", "599", "600"].map(String::from)
    );
}

#[test]
fn the_maps_dialog_shows_faction_0s_boat() {
    let layout = ShipyardLayout {
        picture: String::new(),
        backdrop: String::new(),
        title_font: String::new(),
        cost_font: String::new(),
        font: String::new(),
        font_palette: String::new(),
        resources: String::new(),
        status: String::new(),
        build: String::new(),
        cancel: String::new(),
        boats: vec![String::from("AB02_.def")],
    };
    let shown = dialog(&layout, 8, PRICE);
    assert_eq!(shown.boat.as_deref(), Some("AB02_.def"));
    assert_eq!(shown.frames, 8);
    assert_eq!(shown.price, [1000, 10]);
    assert!(shown.build);
}

#[test]
fn a_towns_dialog_shows_its_factions_boat_and_builds_while_the_treasury_pays() {
    // E24 M7 T6e1: the town's faction's boat (none past the table), the rules' price (T6E-10),
    // Build enabled while the viewer holds it on its own turn.
    let layout = ShipyardLayout {
        picture: String::new(),
        backdrop: String::new(),
        title_font: String::new(),
        cost_font: String::new(),
        font: String::new(),
        font_palette: String::new(),
        resources: String::new(),
        status: String::new(),
        build: String::new(),
        cancel: String::new(),
        boats: vec![
            String::from("AB02_.def"),
            String::new(),
            String::from("AB01_.def"),
        ],
    };
    let rich = [10, 0, 0, 0, 0, 0, 1000];
    let town = |of, treasury: &[i32; 7], waiting| town(&layout, of, (treasury, PRICE), waiting);
    let shown = town((2, 8), &rich, false);
    assert_eq!(shown.boat.as_deref(), Some("AB01_.def"));
    assert_eq!((shown.frames, shown.price, shown.build), (8, PRICE, true));
    assert!(!town((0, 8), &rich, true).build);
    assert!(!town((0, 8), &[9, 0, 0, 0, 0, 0, 1000], false).build);
    assert!(!town((0, 8), &[10, 0, 0, 0, 0, 0, 999], false).build);
    assert_eq!(town((1, 8), &rich, false).boat, None);
    assert_eq!(town((7, 8), &rich, false).boat, None);
    // Another ruleset's price shown and tested.
    let poor = [5, 0, 0, 0, 0, 0, 900];
    let cheap = super::town(&layout, (2, 8), (&poor, [900, 5]), false);
    assert_eq!((cheap.price, cheap.build), ([900, 5], true));
    assert!(!super::town(&layout, (2, 8), (&poor, [901, 5]), false).build);
    assert!(!super::town(&layout, (2, 8), (&poor, [900, 6]), false).build);
}
