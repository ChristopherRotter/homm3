//! `h3_map_view::town::dwelling::TownCreatures` and `town::quick::silo` (E24 M7 T2c2b, design
//! §7.18): a faction's town creatures, its hordes' hire levels and its Resource Silo's yield from
//! the engine's rules (the repository's packs, Complete's content, the faithful profile) and the
//! battle's asset tables, against the executable's tables `town_creatures` 0x6747B4,
//! `horde1_hire_levels` 0x68A364 and `horde2_hire_levels` 0x68A378 as read.

use std::path::Path;
use std::sync::OnceLock;

use h3_game::GameRuleset;
use h3_map_view::town::dwelling::TownCreatures;
use h3_map_view::town::quick;
use h3_view::tables::{self, Tables};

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
                let text = std::fs::read_to_string(dir.join(format!("{id}.toml"))).unwrap();
                tables::parse(&text).unwrap()
            })
            .collect();
        tables::load(&files, "sod").unwrap()
    })
}

/// The executable's hordes' hire levels by faction: (18, 19) and (24, 25), the buildings the
/// faction has (`horde1_hire_levels` and `horde2_hire_levels`, a pair a faction).
const HORDES: [&[(u8, u8)]; 9] = [
    &[(18, 2), (19, 9)],
    &[(18, 1), (19, 8), (24, 4), (25, 11)],
    &[(18, 1), (19, 8)],
    &[(18, 0), (19, 7), (24, 2), (25, 9)],
    &[(18, 0), (19, 7)],
    &[(18, 0), (19, 7)],
    &[(18, 0), (19, 7)],
    &[(18, 0), (19, 7)],
    &[(18, 0), (19, 7)],
];

/// `town_creatures` 0x6747B4 as read: 14 a faction, the levels then their upgrades.
const TOWN_CREATURES: [u16; 126] = [
    0, 2, 4, 6, 8, 10, 12, 1, 3, 5, 7, 9, 11, 13, 14, 16, 18, 20, 22, 24, 26, 15, 17, 19, 21, 23,
    25, 27, 28, 30, 32, 34, 36, 38, 40, 29, 31, 33, 35, 37, 39, 41, 42, 44, 46, 48, 50, 52, 54, 43,
    45, 47, 49, 51, 53, 55, 56, 58, 60, 62, 64, 66, 68, 57, 59, 61, 63, 65, 67, 69, 70, 72, 74, 76,
    78, 80, 82, 71, 73, 75, 77, 79, 81, 83, 84, 86, 88, 90, 92, 94, 96, 85, 87, 89, 91, 93, 95, 97,
    98, 100, 104, 106, 102, 108, 110, 99, 101, 105, 107, 103, 109, 111, 118, 112, 115, 114, 113,
    120, 130, 119, 127, 123, 129, 125, 121, 131,
];

#[test]
fn each_factions_creatures_by_index_and_its_hordes() {
    for (faction, hordes) in (0u8..).zip(HORDES) {
        let town = TownCreatures::of(rules(), tables(), faction).unwrap();
        assert_eq!(town.creatures.len(), 14, "{faction}");
        // The original's numbers as `town_creatures` holds them (the Fortress's and the
        // Conflux's out of their numbers' order).
        let numbers: Vec<u16> = town
            .creatures
            .iter()
            .map(|c| c.as_ref().unwrap().number)
            .collect();
        let at = 14 * usize::from(faction);
        assert_eq!(numbers, TOWN_CREATURES[at..at + 14], "{faction}");
        let mut found = town.hordes.clone();
        found.sort_unstable();
        assert_eq!(found, hordes, "{faction}");
        for creature in town.creatures.iter().flatten() {
            assert_eq!(creature.town, Some(faction));
            assert!(!creature.def.is_empty());
        }
    }
    // The Rampart's Centaur Captain (`rampart-right`'s popup): 90 gold, its DEF.
    let rampart = TownCreatures::of(rules(), tables(), 1).unwrap();
    let captain = rampart.creatures[7].as_ref().unwrap();
    assert_eq!(captain.number, 15);
    assert_eq!(captain.cost, [0, 0, 0, 0, 0, 0, 90]);
    assert_eq!(captain.def.to_ascii_uppercase(), "CECENT.DEF");
    // A creature of another resource: the Castle's Angel (12): gems and gold.
    let castle = TownCreatures::of(rules(), tables(), 0).unwrap();
    assert_eq!(
        castle.creatures[6].as_ref().unwrap().cost,
        [0, 0, 0, 0, 0, 1, 3000]
    );
    // A faction the rules lack.
    assert_eq!(TownCreatures::of(rules(), tables(), 9), None);
}

#[test]
fn a_silos_resources_by_faction() {
    assert_eq!(quick::silo(rules(), 0), [0, 2]);
    assert_eq!(quick::silo(rules(), 1), [4]);
    assert_eq!(quick::silo(rules(), 2), [5]);
    assert_eq!(quick::silo(rules(), 9), Vec::<u8>::new());
}
