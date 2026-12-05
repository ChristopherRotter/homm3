//! `h3_map_view::town::growth` (E24 M7 T2c2a, design §7.17): a creature cell's growth box's parts
//! from the engine's rules (the repository's packs, Complete's content, the faithful profile) and
//! a town still's kept part, as the original's `dungeon-portal-cells` showed them.

use std::path::Path;
use std::sync::OnceLock;

use h3_game::GameRuleset;
use h3_map_view::town::Buildings;
use h3_map_view::town::growth::{self, Growth};
use h3_map_view::town::still::Still;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The Dungeon with every building and the Portal's Pikeman (the still `dungeon-portal`).
fn dungeon() -> Still {
    Still::parse(include_str!("../../../map/town/kept/dungeon-portal.toml")).unwrap()
}

#[test]
fn a_dungeons_cells_as_the_original_told_them() {
    let cells = dungeon().growths(rules());
    assert_eq!(cells.len(), 8);
    // The Black Dragon (`dungeon-portal-cells` at 1 300): its own 1, the Castle's 1, the Grail's
    // the rest.
    assert_eq!(
        cells[6],
        Some(Growth {
            creature: 83,
            level: 6,
            total: 3,
            base: 1,
            castle: Some((9, 1)),
            statue: 0,
            legion: 0,
            horde: None,
            external: 0,
            grail: true,
        })
    );
    // The Infernal Troglodyte with the upgraded Mushroom Rings (19).
    let trogs = cells[0].unwrap();
    assert_eq!((trogs.creature, trogs.total, trogs.base), (71, 52, 14));
    assert_eq!(trogs.horde, Some((19, 7)));
    // The Portal's creature: "+0", nothing more.
    let portal = cells[7].unwrap();
    assert_eq!((portal.creature, portal.total, portal.base), (0, 0, 0));
}

#[test]
fn the_owners_dwellings_count_in_an_owned_town_only() {
    let mut still = dungeon();
    // The Infernal Troglodyte's index 7 (the level's upgrade).
    still.dwellings = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
    assert_eq!(still.growths(rules())[0].unwrap().external, 2);
    still.owner = -1;
    assert_eq!(still.growths(rules())[0].unwrap().external, 0);
}

#[test]
fn a_cell_without_its_kept_numbers_or_a_town_without_the_portal() {
    let mut still = dungeon();
    // A growth text that is no number: that cell none.
    for item in &mut still.items {
        if item.0 == 0xAC {
            item.3 = "many".to_string();
        }
    }
    still.portal = [-1, 0];
    let cells = still.growths(rules());
    assert_eq!(cells[0], None);
    assert!(cells[1].is_some());
    assert_eq!(cells[7], None);
}

#[test]
fn the_parts_by_the_fort_standing_and_what_the_rules_lack() {
    let every = [30, 31, 32, 33, 34, 35, 36];
    let town = |standing: &'static [u8]| Buildings {
        standing,
        every_built: &every,
    };
    // A Castle's Pikeman (base 14): the Citadel half, no fort none, no Grail.
    let citadel = growth::of(rules(), (0, 0, false), town(&[8]), (0, 21, 0)).unwrap();
    assert_eq!((citadel.base, citadel.castle), (14, Some((8, 7))));
    assert!(!citadel.grail && citadel.horde.is_none());
    let none = growth::of(rules(), (0, 0, false), town(&[]), (0, 14, 0)).unwrap();
    assert_eq!(none.castle, None);
    // The upgrade's growth is its own creature's (the Halberdier's 14 too).
    let upgraded = growth::of(rules(), (0, 0, true), town(&[9]), (1, 28, 0)).unwrap();
    assert_eq!(upgraded.castle, Some((9, 14)));
    // A faction past the rules' and a level past the faction's: none.
    assert_eq!(
        growth::of(rules(), (9, 0, false), town(&[]), (0, 0, 0)),
        None
    );
    assert_eq!(
        growth::of(rules(), (0, 7, false), town(&[]), (0, 0, 0)),
        None
    );
}

#[test]
fn a_town_without_every_dwelling_fills_its_cells_in_order() {
    // castle-heroes: the Pikeman's and the Archer's dwellings (30, 31), not upgraded; no Grail.
    let still = Still::parse(include_str!("../../../map/town/kept/castle-heroes.toml")).unwrap();
    let cells = still.growths(rules());
    let pikemen = cells[0].unwrap();
    assert_eq!((pikemen.creature, pikemen.level, pikemen.base), (0, 0, 14));
    assert!(!pikemen.grail);
    assert_eq!(cells[1].unwrap().level, 1);
    assert_eq!(cells[2..], [None; 6]);
}
