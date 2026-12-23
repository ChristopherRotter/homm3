use super::*;
use alloc::string::String;
use alloc::vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose texts are their records, the hero's name after 135's.
fn texts() -> Catalogue {
    let json = r#"{ "map.shipyard.title": "JK13", "map.shipyard.cost": "JK14",
        "map.shipyard.build": "599", "map.shipyard.cancel": "600",
        "map.shipyard.blocked": "135 {{name}}", "map.shipyard.taken": "52",
        "map.shipyard.poor": "330",
        "map.shipyard.blocked-alone": "189" }"#;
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
    // No hero selected (E24 M6 T9): a player without one.
    assert_eq!(refusal(Visit::Blocked, "", &texts).unwrap(), "189");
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
    // E24 M7 T6e1: the town's faction's boat (none past the table), the price given, Build enabled
    // while the viewer holds it on its own turn; since E24 M6 T8 (R5-5) the rules' price, every
    // resource of it.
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
    let of = |place: u16| ResourceId::from_raw(place);
    let price = [(of(0), 10), (of(6), 1000)];
    let shown = town(&layout, (2, 8), (&rich, &price), false);
    assert_eq!(shown.boat.as_deref(), Some("AB01_.def"));
    assert_eq!((shown.frames, shown.price, shown.build), (8, PRICE, true));
    assert!(!town(&layout, (0, 8), (&rich, &price), true).build);
    let build = |treasury: [i32; 7], price: &[(ResourceId, u32)]| {
        town(&layout, (0, 8), (&treasury, price), false).build
    };
    assert!(!build([9, 0, 0, 0, 0, 0, 1000], &price));
    assert!(!build([10, 0, 0, 0, 0, 0, 999], &price));
    assert_eq!(town(&layout, (1, 8), (&rich, &price), false).boat, None);
    assert_eq!(town(&layout, (7, 8), (&rich, &price), false).boat, None);
    // A pack's own price: shown and tested; its gems tested, for which the dialog has no place.
    let dear = [(of(0), 4), (of(5), 1), (of(6), 2500)];
    let shown = town(&layout, (0, 8), (&rich, &dear), false);
    assert_eq!((shown.price, shown.build), ([2500, 4], false));
    assert!(!build([4, 0, 0, 0, 0, 0, 2500], &dear));
    assert!(build([4, 0, 0, 0, 0, 1, 2500], &dear));
    // Free, or without the town part: nothing asked.
    let free = town(&layout, (0, 8), (&[0; 7], &[]), false);
    assert_eq!((free.price, free.build), ([0, 0], true));
}
