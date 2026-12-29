//! The format's codes and the content keys they stand for (ADR-0016 point 4: the import is the
//! only place that knows the original's numbers). Creatures and hero types follow the original
//! ids the packs record beside each entry (`# original id N`; a test keeps the tables in step
//! with `packs/*/core.toml`).

use h3_adventure::Scenery;

/// Terrains by `.h3m` code (0 to 9; `docs/formats/h3m.md`).
pub(crate) const TERRAINS: [&str; 10] = [
    "base:dirt",
    "base:desert",
    "base:grass",
    "base:snow",
    "base:swamp",
    "base:rough",
    "base:subterranean",
    "base:lava",
    "base:water",
    "base:rock",
];

/// The tile flag of land on the coast (`docs/formats/h3m.md`, "Tile"; E08 T19a).
pub(crate) const COAST: u8 = 0x40;

/// Roads by `.h3m` code 1 to 3 (0 is none).
pub(crate) const ROADS: [&str; 3] = [
    "base:dirt_road",
    "base:gravel_road",
    "base:cobblestone_road",
];

/// Rivers by `.h3m` code 1 to 4 (0 is none).
pub(crate) const RIVERS: [&str; 4] = [
    "base:clear_river",
    "base:icy_river",
    "base:muddy_river",
    "base:lava_river",
];

/// Resource piles (class 79) by subclass: the resource's `.h3m` code (0 wood to 6 gold).
const PILES: [&str; 7] = [
    "base:pile_wood",
    "base:pile_mercury",
    "base:pile_ore",
    "base:pile_sulfur",
    "base:pile_crystal",
    "base:pile_gems",
    "base:pile_gold",
];

/// Cartographers (class 13) by subclass: 0 water, 1 land, 2 subterranean.
const CARTOGRAPHERS: [&str; 3] = [
    "base:cartographer_water",
    "base:cartographer_land",
    "base:cartographer_subterranean",
];

/// Keymaster's tents (class 10) by subclass: the key colour (0 light blue to 7 black).
const KEYMASTERS: [&str; 8] = [
    "base:keymaster_light_blue",
    "base:keymaster_green",
    "base:keymaster_red",
    "base:keymaster_dark_blue",
    "base:keymaster_brown",
    "base:keymaster_purple",
    "base:keymaster_white",
    "base:keymaster_black",
];

/// Border guards (class 9) by subclass: the key colour.
const BORDER_GUARDS: [&str; 8] = [
    "base:border_guard_light_blue",
    "base:border_guard_green",
    "base:border_guard_red",
    "base:border_guard_dark_blue",
    "base:border_guard_brown",
    "base:border_guard_purple",
    "base:border_guard_white",
    "base:border_guard_black",
];

/// Border gates (class 212, AB and SoD) by subclass: the key colour.
const BORDER_GATES: [&str; 8] = [
    "ab:border_gate_light_blue",
    "ab:border_gate_green",
    "ab:border_gate_red",
    "ab:border_gate_dark_blue",
    "ab:border_gate_brown",
    "ab:border_gate_purple",
    "ab:border_gate_white",
    "ab:border_gate_black",
];

/// Class 53 by subclass (E08 T83a; increment 9's design note §4): the seven mines by their
/// resource's code, then the abandoned mine (7); class 220 by the same table (the original's
/// `object_class_values` 0x63A6E4 loads it as 53, the subclass kept: every shipped one is 220.7,
/// the abandoned mine; since E08 T103b a crafted 220.0 is a Sawmill, as in the original and VCMI).
const MINES: [&str; 8] = [
    "base:sawmill",
    "base:alchemists_lab",
    "base:ore_pit",
    "base:sulfur_dune",
    "base:crystal_cavern",
    "base:gem_pond",
    "base:gold_mine",
    "base:abandoned_mine",
];

/// Class 17 by subclass (E08 T93b; increment 10's design note §4): the one-creature dwellings,
/// by the subclass the packs record beside each type (`# original class 17 subclass N`; a test
/// keeps the table in step with `packs/*/adventure.toml`).
pub(crate) const DWELLINGS: [&str; 80] = [
    "base:basilisk_pit",
    "base:behemoth_crag",
    "base:pillar_of_eyes",
    "base:hall_of_darkness",
    "base:dragon_vault",
    "base:training_grounds",
    "base:centaur_stables",
    "base:air_elemental_conflux",
    "base:portal_of_glory",
    "base:cyclops_cave",
    "base:forsaken_palace",
    "base:serpent_fly_hive",
    "base:dwarf_cottage",
    "base:earth_elemental_conflux",
    "base:fire_lake",
    "base:homestead",
    "base:fire_elemental_conflux",
    "base:parapet",
    "base:altar_of_wishes",
    "base:wolf_pen",
    "base:gnoll_hut",
    "base:goblin_barracks",
    "base:hall_of_sins",
    "base:gorgon_lair",
    "base:dragon_cliffs",
    "base:griffin_tower",
    "base:harpy_loft",
    "base:kennels",
    "base:hydra_pond",
    "base:imp_crucible",
    "base:lizard_den",
    "base:mage_tower",
    "base:manticore_lair",
    "base:chapel_of_stilled_voices",
    "base:labyrinth",
    "base:monastery",
    "base:golden_pavilion",
    "base:demon_gate",
    "base:ogre_fort",
    "base:orc_tower",
    "base:hell_hole",
    "base:dragon_cave",
    "base:cliff_nest",
    "base:workshop",
    "base:cloud_temple",
    "base:dendroid_arches",
    "base:warren",
    "base:water_elemental_conflux",
    "base:tomb_of_souls",
    "base:wyvern_nest",
    "base:enchanted_spring",
    "base:unicorn_glade",
    "base:mausoleum",
    "base:estate",
    "base:cursed_temple",
    "base:graveyard",
    "base:guardhouse",
    "base:archers_tower",
    "base:barracks",
    "ab:magic_lantern",
    "ab:altar_of_thought",
    "ab:pyre",
    "ab:frozen_cliffs",
    "ab:crystal_cavern",
    "ab:magic_forest",
    "ab:sulfurous_lair",
    "ab:enchanters_hollow",
    "ab:treetop_tower",
    "base:unicorn_glade_2",
    "ab:altar_of_air",
    "ab:altar_of_earth",
    "ab:altar_of_fire",
    "ab:altar_of_water",
    "ab:thatched_hut",
    "ab:hovel",
    "ab:boar_glen",
    "ab:tomb_of_curses",
    "ab:nomad_tent",
    "ab:rogue_cavern",
    "ab:troll_bridge",
];

/// Class 20 by subclass (E08 T93b): the four-creature dwellings (`# original class 20 subclass N`).
pub(crate) const DWELLINGS_4: [&str; 2] = ["base:elemental_conflux", "base:golem_factory"];

/// The monoliths (E08 T103b; increment 11's design note §4, ADV-TEL-001) by subclass, the channel
/// 0 to 7 (the picture's colour): channels 0 to 2 the `base` pack's (RoE's and AB's `Objects.txt`
/// list them), 3 to 7 the `sod` pack's. A subclass past 7 is one its class does not define: the
/// original indexes eight lists without a bound (A-39, `ADV-QUIRK-41`; `setup_map_objects`
/// 0x4C0CC0, survey `E08-teleporters.md` §3.1). Class 43, the one-way entrances.
const MONOLITH_ENTRANCES: [&str; 8] = [
    "base:monolith_entrance_0",
    "base:monolith_entrance_1",
    "base:monolith_entrance_2",
    "sod:monolith_entrance_3",
    "sod:monolith_entrance_4",
    "sod:monolith_entrance_5",
    "sod:monolith_entrance_6",
    "sod:monolith_entrance_7",
];

/// The garrisons (E08 T113b; increment 12's design note §4, ADV-GAR-001) by subclass: 0 the
/// garrison, 1 the anti-magic one (the only two `Objects.txt` lists, survey
/// `E08-garrisons-bonuses.md` §1.1; a subclass past 1 is one the class does not define). Class 33
/// the horizontal ones, the `base` pack's.
const GARRISONS: [&str; 2] = ["base:garrison", "base:anti_magic_garrison"];

/// Class 219 by subclass (E08 T113b): the vertical garrisons, the `ab` pack's (the original loads
/// 219 as 33, `object_class_values` 0x63A6E4, keeping the subclass).
const VERTICAL_GARRISONS: [&str; 2] = ["ab:garrison_vertical", "ab:anti_magic_garrison_vertical"];

/// The fifteen bonus visitables by class (E08 T113b; increment 12's design note §4, ADV-BON-001;
/// survey `E08-garrisons-bonuses.md` §1.2), each its one type at subclass 0, the only one
/// `Objects.txt` lists (*agent's call*: a subclass past 0 is one the class does not define, as the
/// garrisons' past 1). Sorted by class.
const BONUS_VISITABLES: [(u32, &str); 15] = [
    (11, "base:buoy"),
    (14, "base:swan_pond"),
    (28, "base:faerie_ring"),
    (30, "base:fountain_of_fortune"),
    (31, "base:fountain_of_youth"),
    (38, "base:idol_of_fortune"),
    (48, "base:magic_spring"),
    (49, "base:magic_well"),
    (52, "base:mermaids"),
    (56, "base:oasis"),
    (64, "base:rally_flag"),
    (92, "base:sirens"),
    (94, "base:stables"),
    (96, "base:temple"),
    (110, "base:watering_hole"),
];

/// Class 16 by subclass (E08 T123b; increment 13's design note §3, ADV-BNK-001; survey
/// `E08-banks.md` §1): the seven land banks of the original's kinds 0 to 6 (`creature_bank_kinds`
/// 0x695038). A subclass past 6 is one the class does not define: the original indexes its kinds'
/// table by it without a test, and no shipped map has one (survey §1, §3).
const CREATURE_BANKS: [&str; 7] = [
    "base:cyclops_stockpile",
    "base:dwarven_treasury",
    "base:griffin_conservatory",
    "base:imp_cache",
    "base:medusa_stores",
    "base:naga_bank",
    "base:dragon_fly_hive",
];

/// Class 44 by subclass (E08 T103b): the one-way exits.
const MONOLITH_EXITS: [&str; 8] = [
    "base:monolith_exit_0",
    "base:monolith_exit_1",
    "base:monolith_exit_2",
    "sod:monolith_exit_3",
    "sod:monolith_exit_4",
    "sod:monolith_exit_5",
    "sod:monolith_exit_6",
    "sod:monolith_exit_7",
];

/// Class 45 by subclass (E08 T103b): the two-way monoliths.
const TWO_WAY_MONOLITHS: [&str; 8] = [
    "base:monolith_two_way_0",
    "base:monolith_two_way_1",
    "base:monolith_two_way_2",
    "sod:monolith_two_way_3",
    "sod:monolith_two_way_4",
    "sod:monolith_two_way_5",
    "sod:monolith_two_way_6",
    "sod:monolith_two_way_7",
];

/// The original's faction codes 0 to 8 (a random dwelling's faction set, bit i for code i; E08
/// T93b, increment 10's design note §4). The town lane's import reuses it for a town's faction.
pub(crate) const FACTIONS: [&str; 9] = [
    "base:castle",
    "base:rampart",
    "base:tower",
    "base:inferno",
    "base:necropolis",
    "base:dungeon",
    "base:stronghold",
    "base:fortress",
    "ab:conflux",
];

/// The abandoned mine's own class (E08 T83a): 53 in the original, its subclass kept (220.7 the
/// abandoned mine).
pub(crate) const ABANDONED_MINE: u32 = 220;

/// An object's owner byte for none (ADV-OWN-002, E08 T83a; `docs/formats/h3m.md`).
pub(crate) const NEUTRAL: u32 = 0xFF;

/// Resources by `.h3m` code (0 wood to 6 gold), as a monster's treasure lists them.
pub(crate) const RESOURCES: [&str; 7] = [
    "base:wood",
    "base:mercury",
    "base:ore",
    "base:sulfur",
    "base:crystal",
    "base:gems",
    "base:gold",
];

/// The class of a monster whose subclass names its creature (ADV-MON-001).
pub(crate) const MONSTER: u32 = 54;

/// The placed artifact's class (E08 T61a): its subclass is the artifact's code.
pub(crate) const ARTIFACT: u32 = 5;

/// The event's class (E08 T61a).
pub(crate) const EVENT: u32 = 26;

/// The boat's class (E08 T72, ADV-SEA-001): a boat of the state, no object (ADR-0016 point 1); its
/// subclass is its type, 0 to 2 (`AVXboat0` to `AVXboat2`).
pub(crate) const BOAT: u32 = 8;

/// The Grail's class (E09 T77b, TWN-GRL-001; the town epic's design note §143): no object of the
/// static layer but the setup's Grail (`MapSetup::grail`), the anchor and the low byte of the
/// body's radius (`grail_object_read` 0x5030B3), the last in the file winning. Its body is read
/// below subclass 1000 (`docs/formats/h3m.md`); a class-36 object without one is refused.
pub(crate) const GRAIL: u32 = 36;

/// The boats' types: the subclasses the original's templates give (survey `E08-sea.md` §2).
pub(crate) const BOAT_KINDS: u32 = 3;

/// The Spell Scroll's artifact code, which a scroll object (class 93) gives with its spell (E08
/// T61a; `visit_spell_scroll` 0x4A5EA0 gives artifact 1).
pub(crate) const SPELL_SCROLL: u16 = 1;

/// What an object of the template class `class` is among a battle's surroundings (GAM-BAT-011, E08
/// T54; survey `E08-objects.md` §2.5), by the class the map is loaded with ([`loaded`], which a tile
/// records: `tile_refresh_object` 0x505610 takes the template's +0x38, which `map_template_read`
/// 0x503780 has replaced): ownable by the original's `class_is_ownable` (0x40FCA0: the creature
/// generators 17 and 20, a garrison 33, a lighthouse 42, a mine 53, a random town 77, a shipyard
/// 87, a town 98; since E08 T93b the random dwellings 216 to 218, whose class is 17 or 20 from the
/// load on), and the decorations 0x41ADB0 counts by its table over classes 114 to 160: trees 114,
/// 115, 135, 137, 155, 159 and 160, mountains 123, 133, 134, 136, 157 and 158, dead vegetation 119,
/// the expansions' (165 to 205) as the base game's each is loaded as.
pub(crate) fn scenery(class: u32) -> Scenery {
    match loaded(class) {
        17 | 20 | 33 | 42 | 53 | 77 | 87 | 98 | 216 | 217 | 218 => Scenery::Ownable,
        114 | 115 | 135 | 137 | 155 | 159 | 160 => Scenery::Tree,
        123 | 133 | 134 | 136 | 157 | 158 => Scenery::Mountain,
        119 => Scenery::DeadVegetation,
        _ => Scenery::Other,
    }
}

/// The classes the original loads as another (`object_class_values` 0x63A6E4, by
/// `map_template_read` 0x503780), as harvested for the generator (`object_class_groups` in
/// `packs/sod/rmg.toml`): the expansions' decorations as the base game's, the vertical garrison,
/// the AB mine, the snow Trading Post and two special grounds.
const LOADED: [(u32, u16); 46] = [
    (165, 114),
    (166, 115),
    (167, 116),
    (168, 117),
    (169, 118),
    (170, 119),
    (171, 120),
    (172, 121),
    (173, 122),
    (174, 123),
    (175, 124),
    (176, 125),
    (177, 126),
    (178, 127),
    (179, 128),
    (180, 129),
    (181, 130),
    (182, 131),
    (183, 132),
    (184, 133),
    (185, 134),
    (186, 135),
    (187, 136),
    (188, 137),
    (189, 138),
    (190, 143),
    (191, 147),
    (192, 148),
    (193, 149),
    (194, 150),
    (195, 151),
    (196, 152),
    (197, 153),
    (198, 154),
    (199, 155),
    (200, 156),
    (201, 157),
    (202, 158),
    (203, 159),
    (204, 160),
    (205, 161),
    (219, 33),
    (220, 53),
    (221, 99),
    (223, 21),
    (230, 46),
];

/// The class the original loads the template class `class` as: [`LOADED`]'s, any other its own.
fn loaded(class: u32) -> u32 {
    LOADED
        .iter()
        .find(|&&(file, _)| file == class)
        .map_or(class, |&(_, game)| u32::from(game))
}

/// The original's class of an object of the template class `class` once the map is loaded
/// ([`loaded`]) and the new game has made the random objects its (AI-Q69,
/// CPU-STA-009): a random artifact 5, a random monster 54, a random resource 79
/// (`resolve_random_objects` 0x4C9DD0), a random town 98 (`setup_towns` 0x4CAA70). A random
/// dwelling's 17 or 20 comes with its draw, when the game is built.
pub(crate) fn game_class(class: u32) -> u16 {
    match class {
        65..=69 => 5,
        71..=75 | 162..=164 => 54,
        76 => 79,
        77 => 98,
        _ => u16::try_from(loaded(class)).unwrap_or(0),
    }
}

/// The special grounds' pictures and their sizes in tiles, width then height (ADV-GRD-001, E08
/// T20a2a): the first two bytes of each picture's `.msk` in the sprite archives (`H3sprite.lod`,
/// `H3ab_spr.lod`; read 2026-10-15 for the pictures `Objects.txt` lists for classes 21, 46,
/// 222–224 and 226–231; since E08 T72 the eight holes' of class 124, every one 1 × 1, and
/// Favorable Winds' eight of class 225, read by E08 T67 from `H3sprite.lod`), sorted by name,
/// lower case without `.def`. The original takes an
/// object's width and height from its picture's `.msk` (`default.msk`, 1 × 1, without one; the
/// loader 0x514610) and places it on every tile of that rectangle (0x505B20), where the battle
/// finds its ground (0x4FCE20); VCMI 1.7.5 `ObjectTemplate::readMsk` takes the same size.
pub(crate) const GROUND_PICTURES: [(&str, u8, u8); 88] = [
    ("avlhlds0", 1, 1),
    ("avlhlsn0", 1, 1),
    ("avlhold0", 1, 1),
    ("avlholg0", 1, 1),
    ("avlholl0", 1, 1),
    ("avlholr0", 1, 1),
    ("avlhols0", 1, 1),
    ("avlholx0", 1, 1),
    ("avxcf0", 6, 4),
    ("avxcf1", 8, 6),
    ("avxcf2", 6, 6),
    ("avxcf3", 8, 3),
    ("avxcf4", 3, 6),
    ("avxcf5", 3, 3),
    ("avxcf6", 5, 2),
    ("avxcf7", 2, 5),
    ("avxcg1", 8, 6),
    ("avxcg2", 6, 6),
    ("avxcg3", 8, 3),
    ("avxcg4", 3, 6),
    ("avxcg5", 3, 3),
    ("avxcg6", 2, 5),
    ("avxcg7", 5, 2),
    ("avxcrsd0", 6, 4),
    ("avxef0", 6, 4),
    ("avxef1", 8, 6),
    ("avxef2", 6, 6),
    ("avxef3", 8, 3),
    ("avxef4", 3, 6),
    ("avxef5", 3, 3),
    ("avxef6", 5, 2),
    ("avxef7", 2, 5),
    ("avxff0", 6, 4),
    ("avxff1", 8, 6),
    ("avxff2", 6, 6),
    ("avxff3", 8, 3),
    ("avxff4", 3, 6),
    ("avxff5", 3, 3),
    ("avxff6", 5, 2),
    ("avxff7", 2, 5),
    ("avxfw0", 6, 4),
    ("avxfw1", 8, 6),
    ("avxfw2", 6, 6),
    ("avxfw3", 8, 3),
    ("avxfw4", 3, 6),
    ("avxfw5", 3, 3),
    ("avxfw6", 5, 2),
    ("avxfw7", 2, 5),
    ("avxhg0", 6, 4),
    ("avxhg1", 8, 6),
    ("avxhg2", 6, 6),
    ("avxhg3", 8, 3),
    ("avxhg4", 3, 6),
    ("avxhg5", 3, 3),
    ("avxhg6", 5, 2),
    ("avxhg7", 2, 5),
    ("avxlp0", 6, 4),
    ("avxlp1", 8, 6),
    ("avxlp2", 6, 6),
    ("avxlp3", 8, 3),
    ("avxlp4", 3, 6),
    ("avxlp5", 3, 3),
    ("avxlp6", 5, 2),
    ("avxlp7", 2, 5),
    ("avxmc0", 6, 4),
    ("avxmc1", 8, 6),
    ("avxmc2", 6, 6),
    ("avxmc3", 8, 3),
    ("avxmc4", 3, 6),
    ("avxmc5", 3, 3),
    ("avxmc6", 5, 2),
    ("avxmc7", 2, 5),
    ("avxmp1", 8, 6),
    ("avxmp2", 6, 6),
    ("avxmp3", 8, 3),
    ("avxmp4", 3, 6),
    ("avxmp5", 3, 3),
    ("avxmp6", 5, 2),
    ("avxmp7", 2, 5),
    ("avxplns0", 6, 4),
    ("avxrk0", 6, 4),
    ("avxrk1", 8, 6),
    ("avxrk2", 6, 6),
    ("avxrk3", 8, 3),
    ("avxrk4", 3, 6),
    ("avxrk5", 3, 3),
    ("avxrk6", 5, 2),
    ("avxrk7", 2, 5),
];

/// The size of a special ground's picture in tiles (its `.msk`'s width and height): the table's,
/// else 1 × 1, the original's `default.msk` for a picture without its own.
pub(crate) fn ground_size(picture: &[u8]) -> (u8, u8) {
    let name = picture.to_ascii_lowercase();
    let name = name.strip_suffix(b".def").unwrap_or(&name);
    GROUND_PICTURES
        .binary_search_by(|&(p, _, _)| p.as_bytes().cmp(name))
        .map_or((1, 1), |i| (GROUND_PICTURES[i].1, GROUND_PICTURES[i].2))
}

/// The object type an object of this class and subclass has (E08 T12a, ADV-OBJ-002; survey
/// `docs/rules/surveys/E08-objects.md` §1): `None` for a class without a type (a blocker when it is
/// scenery, else refused: the class rule, ADV-OBJ-012, E12 T9; E12's listed classes typed by E12
/// T19 and T27), `Some(None)` for a subclass its class does not define.
pub(crate) fn object_type(class: u32, subclass: u32) -> Option<Option<&'static str>> {
    let by_subclass = |table: &[&'static str]| {
        usize::try_from(subclass)
            .ok()
            .and_then(|i| table.get(i))
            .copied()
    };
    Some(match class {
        9 => by_subclass(&BORDER_GUARDS),
        10 => by_subclass(&KEYMASTERS),
        12 => Some("base:campfire"),
        13 => by_subclass(&CARTOGRAPHERS),
        // E08 T20a2a: the special grounds (ADV-GRD-001) and the monsters (ADV-MON-001; the
        // subclass of class 54 is its creature, the import's other table).
        21 => Some("base:cursed_ground"),
        46 => Some("base:magic_plains"),
        MONSTER => Some("base:monster"),
        58 => Some("base:redwood_observatory"),
        60 => Some("base:pillar_of_fire"),
        71 => Some("base:random_monster"),
        72 => Some("base:random_monster_1"),
        73 => Some("base:random_monster_2"),
        74 => Some("base:random_monster_3"),
        75 => Some("base:random_monster_4"),
        76 => Some("base:random_resource"),
        79 => by_subclass(&PILES),
        162 => Some("base:random_monster_5"),
        163 => Some("base:random_monster_6"),
        164 => Some("base:random_monster_7"),
        212 => by_subclass(&BORDER_GATES),
        // E08 T61a (increment 7's design note §7): increment 7's 31 classes; a placed artifact's
        // subclass is its artifact (ARTIFACTS), a Shrine's level its class.
        4 => Some("base:arena"),
        ARTIFACT => Some("base:artifact"),
        6 => Some("base:pandoras_box"),
        22 => Some("base:corpse"),
        23 => Some("base:marletto_tower"),
        EVENT => Some("base:event"),
        32 => Some("base:garden_of_revelation"),
        39 => Some("base:lean_to"),
        41 => Some("base:library_of_enlightenment"),
        47 => Some("base:school_of_magic"),
        51 => Some("base:mercenary_camp"),
        61 => Some("base:star_axis"),
        63 => Some("base:pyramid"),
        65 => Some("base:random_artifact"),
        66 => Some("base:random_treasure_artifact"),
        67 => Some("base:random_minor_artifact"),
        68 => Some("base:random_major_artifact"),
        69 => Some("base:random_relic_artifact"),
        81 => Some("base:scholar"),
        88 => Some("base:shrine_of_magic_incantation"),
        89 => Some("base:shrine_of_magic_gesture"),
        90 => Some("base:shrine_of_magic_thought"),
        93 => Some("base:spell_scroll"),
        100 => Some("base:learning_stone"),
        101 => Some("base:treasure_chest"),
        102 => Some("base:tree_of_knowledge"),
        104 => Some("base:university"),
        105 => Some("base:wagon"),
        107 => Some("base:school_of_war"),
        108 => Some("base:warriors_tomb"),
        113 => Some("base:witch_hut"),
        222 => Some("sod:clover_field"),
        223 => Some("sod:cursed_ground"),
        224 => Some("sod:evil_fog"),
        226 => Some("sod:fiery_fields"),
        227 => Some("sod:holy_ground"),
        228 => Some("sod:lucid_pools"),
        229 => Some("sod:magic_clouds"),
        230 => Some("sod:magic_plains"),
        231 => Some("sod:rocklands"),
        // E08 T83a (increment 9's design note §4): the mines and the abandoned mines, the
        // Lighthouse, the Shipyard and the three weekly objects.
        // rule: ADV-MIN-001
        53 | ABANDONED_MINE => by_subclass(&MINES),
        42 => Some("base:lighthouse"),
        87 => Some("base:shipyard"),
        55 => Some("base:mystical_garden"),
        109 => Some("base:water_wheel"),
        112 => Some("base:windmill"),
        // E08 T72 (increment 8's design note §4): the sea's four pickups, a hole and Favorable
        // Winds; a boat (class 8) is no object ([`BOAT`]).
        29 => Some("base:flotsam"),
        59 => Some("base:ocean_bottle"),
        82 => Some("base:sea_chest"),
        86 => Some("base:shipwreck_survivor"),
        124 => Some("base:hole"),
        225 => Some("sod:favorable_winds"),
        // E09 T39a (the town epic's design note §66, §74): the map's Tavern and the Den of
        // Thieves.
        // rule: ADV-VIS-007, ADV-VIS-008
        95 => Some("base:tavern"),
        97 => Some("base:den_of_thieves"),
        // E08 T141a (increment 15's design note §1, §2, §7): the Prison with its prisoner (the body
        // the import reads as a placed hero's, `import::prisoner`) and the Market of Time, each of
        // subclass 0 alone.
        // rule: ADV-PRI-001, ADV-OBJ-008
        62 => by_subclass(&["base:prison"]),
        50 => by_subclass(&["base:market_of_time"]),
        // E12 T7 (E12's increment 1 design note §1): the Sign, at subclass 0 alone (every shipped
        // Sign, the one `Objects.txt` lists; a subclass past 0 is one the class does not define).
        // Its text, the map's, stays the map's (`Body::Sign`): no rule reads it.
        // rule: ADV-OBJ-009
        91 => by_subclass(&["base:sign"]),
        // E12 T8c (E12's increment 1 design note §2): the Sanctuary, at subclass 0 alone (every
        // shipped Sanctuary, the one `Objects.txt` lists; a subclass past 0 is one the class does
        // not define). Typed last of the Sanctuary's work (E12 decision 41): its visit, its
        // passage and the computer's search are E12 T8a's and T8b's.
        // rule: ADV-OBJ-010, ADV-OBJ-011
        80 => by_subclass(&["base:sanctuary"]),
        // E12 T19 (E12's increment 2 design note §28): the Seer's Hut at subclasses 0 to 2 (the
        // three looks `Objects.txt` lists, `AVXseer0`, `AVXseey0`, `AVXseeb0`: one rule, the
        // design note's "subclass 0" corrected) and the Quest Guard at subclass 0 alone (its one
        // line), each holding the map's quest (`quest`). Typed last of the quests' work (§33's
        // hazard): the visits, the records, the log and the computer are E12 T14 to T18's.
        // rule: ADV-QST-012
        83 => by_subclass(&["base:seer_hut"; 3]),
        215 => by_subclass(&["base:quest_guard"]),
        // E12 T27 (E12's increment 3 design note §36): the Cover of Darkness, the Eye of the Magi
        // and the Hut of the Magi, each at subclass 0 alone (`AVXcovr0`, `AVXeyem0`, `AVXhutm0`:
        // every shipped one, the one line `Objects.txt` lists each; a subclass past 0 is one the
        // class does not define), no body. Typed last of the information objects' work (§51's
        // hazard): the visits and the computer's values are E12 T24 to T26's.
        // rule: ADV-INF-012
        15 => by_subclass(&["base:cover_of_darkness"]),
        27 => by_subclass(&["base:eye_of_the_magi"]),
        37 => by_subclass(&["base:hut_of_the_magi"]),
        // E08 T93b (increment 10's design note §4): the dwellings by subclass, the Refugee Camp
        // and the random dwellings (216 to 218, a faction set and a level range the import
        // reads from the object's body; since E09 T11 one tied to a town holds its town).
        // rule: ADV-DWL-001
        17 => by_subclass(&DWELLINGS),
        20 => by_subclass(&DWELLINGS_4),
        // rule: ADV-RFG-001
        78 => Some("base:refugee_camp"),
        // rule: ADV-DWL-005
        216..=218 => Some("base:random_dwelling"),
        // E09 T8a1 (the town epic's design note §8): the random town and the town, one type
        // whatever the subclass (a town's faction is its record's, `town::towns`).
        77 | 98 => Some("base:town"),
        // E08 T103b (increment 11's design note §4): the teleporters, none with a body; the
        // monoliths by subclass (the channel; past 7 refused, A-39), the Subterranean Gate and
        // the Whirlpool whatever the subclass (the original's setup ignores 111's; every shipped
        // 103 and 111 is subclass 0, survey `E08-teleporters.md` §1).
        // rule: ADV-TEL-001
        43 => by_subclass(&MONOLITH_ENTRANCES),
        44 => by_subclass(&MONOLITH_EXITS),
        45 => by_subclass(&TWO_WAY_MONOLITHS),
        103 => Some("base:subterranean_gate"),
        111 => Some("base:whirlpool"),
        // E08 T113b (increment 12's design note §4): the garrisons by subclass (anti-magic 1),
        // their army, removable flag and owner the import's body; the fifteen bonus visitables,
        // none with a body.
        // rule: ADV-GAR-001
        33 => by_subclass(&GARRISONS),
        219 => by_subclass(&VERTICAL_GARRISONS),
        // E08 T123b (increment 13's design note §3): the creature banks, none with a body; class 16
        // by subclass, the four others at subclass 0.
        // rule: ADV-BNK-001
        16 => by_subclass(&CREATURE_BANKS),
        // The four of a class of their own, the original's kinds 7 to 10, each its one type at
        // subclass 0, the only one `Objects.txt` lists (a subclass past 0 is one the class does
        // not define, as the bonus visitables').
        85 => by_subclass(&["base:shipwreck"]),
        24 => by_subclass(&["base:derelict_ship"]),
        84 => by_subclass(&["base:crypt"]),
        25 => by_subclass(&["base:dragon_utopia"]),
        // E08 T132b (increment 14's design note §7): the trades and services, none with a body,
        // each at subclass 0, the only one `Objects.txt` lists (survey `E08-trades.md` §1: every
        // shipped one); a subclass past 0 is one the class does not define. The snow Trading Post
        // (221) is the Trading Post, as the original loads it as 99 (`object_class_values`
        // 0x63A6E4); the map keeps its class for the picture, as 220's.
        // rule: ADV-MKT-001, ADV-ALT-001, ADV-WMF-001
        2 => by_subclass(&["base:altar_of_sacrifice"]),
        7 => by_subclass(&["base:black_market"]),
        35 => by_subclass(&["base:hill_fort"]),
        99 | 221 => by_subclass(&["base:trading_post"]),
        106 => by_subclass(&["base:war_machine_factory"]),
        213 => by_subclass(&["ab:freelancers_guild"]),
        // E09 T77b (the town epic's design note §143): the Obelisk, no body, at subclass 0, the
        // only one `Objects.txt` lists (a subclass past 0 is one the class does not define); its
        // visit comes with E09 T80. The Grail (class 36, [`GRAIL`]) is no object but the setup's
        // Grail.
        // rule: TWN-HBL-002
        57 => by_subclass(&["base:obelisk"]),
        // rule: ADV-BON-001
        _ => match BONUS_VISITABLES.binary_search_by_key(&class, |&(c, _)| c) {
            Ok(i) => by_subclass(&[BONUS_VISITABLES[i].1]),
            Err(_) => return None,
        },
    })
}

/// Creatures by original id, ascending (ids without a creature are left out).
pub(crate) const CREATURES: [(u16, &str); 146] = [
    (0, "base:pikeman"),
    (1, "base:halberdier"),
    (2, "base:archer"),
    (3, "base:marksman"),
    (4, "base:griffin"),
    (5, "base:royal_griffin"),
    (6, "base:swordsman"),
    (7, "base:crusader"),
    (8, "base:monk"),
    (9, "base:zealot"),
    (10, "base:cavalier"),
    (11, "base:champion"),
    (12, "base:angel"),
    (13, "base:archangel"),
    (14, "base:centaur"),
    (15, "base:centaur_captain"),
    (16, "base:dwarf"),
    (17, "base:battle_dwarf"),
    (18, "base:wood_elf"),
    (19, "base:grand_elf"),
    (20, "base:pegasus"),
    (21, "base:silver_pegasus"),
    (22, "base:dendroid_guard"),
    (23, "base:dendroid_soldier"),
    (24, "base:unicorn"),
    (25, "base:war_unicorn"),
    (26, "base:green_dragon"),
    (27, "base:gold_dragon"),
    (28, "base:gremlin"),
    (29, "base:master_gremlin"),
    (30, "base:stone_gargoyle"),
    (31, "base:obsidian_gargoyle"),
    (32, "base:stone_golem"),
    (33, "base:iron_golem"),
    (34, "base:mage"),
    (35, "base:arch_mage"),
    (36, "base:genie"),
    (37, "base:master_genie"),
    (38, "base:naga"),
    (39, "base:naga_queen"),
    (40, "base:giant"),
    (41, "base:titan"),
    (42, "base:imp"),
    (43, "base:familiar"),
    (44, "base:gog"),
    (45, "base:magog"),
    (46, "base:hell_hound"),
    (47, "base:cerberus"),
    (48, "base:demon"),
    (49, "base:horned_demon"),
    (50, "base:pit_fiend"),
    (51, "base:pit_lord"),
    (52, "base:efreeti"),
    (53, "base:efreet_sultan"),
    (54, "base:devil"),
    (55, "base:arch_devil"),
    (56, "base:skeleton"),
    (57, "base:skeleton_warrior"),
    (58, "base:walking_dead"),
    (59, "base:zombie"),
    (60, "base:wight"),
    (61, "base:wraith"),
    (62, "base:vampire"),
    (63, "base:vampire_lord"),
    (64, "base:lich"),
    (65, "base:power_lich"),
    (66, "base:black_knight"),
    (67, "base:dread_knight"),
    (68, "base:bone_dragon"),
    (69, "base:ghost_dragon"),
    (70, "base:troglodyte"),
    (71, "base:infernal_troglodyte"),
    (72, "base:harpy"),
    (73, "base:harpy_hag"),
    (74, "base:beholder"),
    (75, "base:evil_eye"),
    (76, "base:medusa"),
    (77, "base:medusa_queen"),
    (78, "base:minotaur"),
    (79, "base:minotaur_king"),
    (80, "base:manticore"),
    (81, "base:scorpicore"),
    (82, "base:red_dragon"),
    (83, "base:black_dragon"),
    (84, "base:goblin"),
    (85, "base:hobgoblin"),
    (86, "base:wolf_rider"),
    (87, "base:wolf_raider"),
    (88, "base:orc"),
    (89, "base:orc_chieftain"),
    (90, "base:ogre"),
    (91, "base:ogre_mage"),
    (92, "base:roc"),
    (93, "base:thunderbird"),
    (94, "base:cyclops"),
    (95, "base:cyclops_king"),
    (96, "base:behemoth"),
    (97, "base:ancient_behemoth"),
    (98, "base:gnoll"),
    (99, "base:gnoll_marauder"),
    (100, "base:lizardman"),
    (101, "base:lizard_warrior"),
    (102, "base:gorgon"),
    (103, "base:mighty_gorgon"),
    (104, "base:serpent_fly"),
    (105, "base:dragon_fly"),
    (106, "base:basilisk"),
    (107, "base:greater_basilisk"),
    (108, "base:wyvern"),
    (109, "base:wyvern_monarch"),
    (110, "base:hydra"),
    (111, "base:chaos_hydra"),
    (112, "base:air_elemental"),
    (113, "base:earth_elemental"),
    (114, "base:fire_elemental"),
    (115, "base:water_elemental"),
    (116, "base:gold_golem"),
    (117, "base:diamond_golem"),
    (118, "ab:pixie"),
    (119, "ab:sprite"),
    (120, "ab:psychic_elemental"),
    (121, "ab:magic_elemental"),
    (123, "ab:ice_elemental"),
    (125, "ab:magma_elemental"),
    (127, "ab:storm_elemental"),
    (129, "ab:energy_elemental"),
    (130, "ab:firebird"),
    (131, "ab:phoenix"),
    (132, "ab:azure_dragon"),
    (133, "ab:crystal_dragon"),
    (134, "ab:faerie_dragon"),
    (135, "ab:rust_dragon"),
    (136, "ab:enchanter"),
    (137, "ab:sharpshooter"),
    (138, "ab:halfling"),
    (139, "ab:peasant"),
    (140, "ab:boar"),
    (141, "ab:mummy"),
    (142, "ab:nomad"),
    (143, "ab:rogue"),
    (144, "ab:troll"),
    (145, "base:catapult"),
    (146, "base:ballista"),
    (147, "base:first_aid_tent"),
    (148, "base:ammo_cart"),
    (149, "base:arrow_tower"),
];

/// Hero types by original id (the index).
pub(crate) const HERO_TYPES: [&str; 156] = [
    "base:orrin",
    "base:valeska",
    "base:edric",
    "base:sylvia",
    "base:lord_haart",
    "base:sorsha",
    "base:christian",
    "base:tyris",
    "base:rion",
    "base:adela",
    "base:cuthbert",
    "base:adelaide",
    "base:ingham",
    "base:sanya",
    "base:loynis",
    "base:caitlin",
    "base:mephala",
    "base:ufretin",
    "base:jenova",
    "base:ryland",
    "base:thorgrim",
    "base:ivor",
    "base:clancy",
    "base:kyrre",
    "base:coronius",
    "base:uland",
    "base:elleshar",
    "base:gem",
    "base:malcom",
    "base:melodia",
    "base:alagar",
    "base:aeris",
    "base:piquedram",
    "base:thane",
    "base:josephine",
    "base:neela",
    "base:torosar",
    "base:fafner",
    "base:rissa",
    "base:iona",
    "base:astral",
    "base:halon",
    "base:serena",
    "base:daremyth",
    "base:theodorus",
    "base:solmyr",
    "base:cyra",
    "base:aine",
    "base:fiona",
    "base:rashka",
    "base:marius",
    "base:ignatius",
    "base:octavia",
    "base:calh",
    "base:pyre",
    "base:nymus",
    "base:ayden",
    "base:xyron",
    "base:axsis",
    "base:olema",
    "base:calid",
    "base:ash",
    "base:zydar",
    "base:xarfax",
    "base:straker",
    "base:vokial",
    "base:moandor",
    "base:charna",
    "base:tamika",
    "base:isra",
    "base:clavius",
    "base:galthran",
    "base:septienna",
    "base:aislinn",
    "base:sandro",
    "base:nimbus",
    "base:thant",
    "base:xsi",
    "base:vidomina",
    "base:nagash",
    "base:lorelei",
    "base:arlach",
    "base:dace",
    "base:ajit",
    "base:damacon",
    "base:gunnar",
    "base:synca",
    "base:shakti",
    "base:alamar",
    "base:jaegar",
    "base:malekith",
    "base:jeddite",
    "base:geon",
    "base:deemer",
    "base:sephinroth",
    "base:darkstorn",
    "base:yog",
    "base:gurnisson",
    "base:jabarkas",
    "base:shiva",
    "base:gretchin",
    "base:krellion",
    "base:crag_hack",
    "base:tyraxor",
    "base:gird",
    "base:vey",
    "base:dessa",
    "base:terek",
    "base:zubin",
    "base:gundula",
    "base:oris",
    "base:saurug",
    "base:bron",
    "base:drakon",
    "base:wystan",
    "base:tazar",
    "base:alkin",
    "base:korbac",
    "base:gerwulf",
    "base:broghild",
    "base:mirlanda",
    "base:rosic",
    "base:voy",
    "base:verdish",
    "base:merist",
    "base:styg",
    "base:andra",
    "base:tiva",
    "ab:pasis",
    "ab:thunar",
    "ab:ignissa",
    "ab:lacus",
    "ab:monere",
    "ab:erdamon",
    "ab:fiur",
    "ab:kalt",
    "ab:luna",
    "ab:brissa",
    "ab:ciele",
    "ab:labetha",
    "ab:inteus",
    "ab:aenain",
    "ab:gelare",
    "ab:grindan",
    "ab:sir_mullich",
    "ab:adrienne",
    "ab:catherine",
    "ab:dracon",
    "ab:gelu",
    "ab:kilgor",
    "ab:lord_haart_death_knight",
    "ab:mutare",
    "ab:roland",
    "ab:mutare_drake",
    "ab:boragus",
    "ab:xeron",
];

/// Artifacts by original id (the index; E08 T18b): the packs' `# original id`. 141 to 143 are
/// unused.
pub(crate) const ARTIFACTS: [&str; 141] = [
    "base:spell_book",
    "base:spell_scroll",
    "base:the_grail",
    "base:catapult",
    "base:ballista",
    "base:ammo_cart",
    "base:first_aid_tent",
    "base:centaurs_axe",
    "base:blackshard_of_the_dead_knight",
    "base:greater_gnolls_flail",
    "base:ogres_club_of_havoc",
    "base:sword_of_hellfire",
    "base:titans_gladius",
    "base:shield_of_the_dwarven_lords",
    "base:shield_of_the_yawning_dead",
    "base:buckler_of_the_gnoll_king",
    "base:targ_of_the_rampaging_ogre",
    "base:shield_of_the_damned",
    "base:sentinels_shield",
    "base:helm_of_the_alabaster_unicorn",
    "base:skull_helmet",
    "base:helm_of_chaos",
    "base:crown_of_the_supreme_magi",
    "base:hellstorm_helmet",
    "base:thunder_helmet",
    "base:breastplate_of_petrified_wood",
    "base:rib_cage",
    "base:scales_of_the_greater_basilisk",
    "base:tunic_of_the_cyclops_king",
    "base:breastplate_of_brimstone",
    "base:titans_cuirass",
    "base:armor_of_wonder",
    "base:sandals_of_the_saint",
    "base:celestial_necklace_of_bliss",
    "base:lions_shield_of_courage",
    "base:sword_of_judgement",
    "base:helm_of_heavenly_enlightenment",
    "base:quiet_eye_of_the_dragon",
    "base:red_dragon_flame_tongue",
    "base:dragon_scale_shield",
    "base:dragon_scale_armor",
    "base:dragonbone_greaves",
    "base:dragon_wing_tabard",
    "base:necklace_of_dragonteeth",
    "base:crown_of_dragontooth",
    "base:still_eye_of_the_dragon",
    "base:clover_of_fortune",
    "base:cards_of_prophecy",
    "base:ladybird_of_luck",
    "base:badge_of_courage",
    "base:crest_of_valor",
    "base:glyph_of_gallantry",
    "base:speculum",
    "base:spyglass",
    "base:amulet_of_the_undertaker",
    "base:vampires_cowl",
    "base:dead_mans_boots",
    "base:garniture_of_interference",
    "base:surcoat_of_counterpoise",
    "base:boots_of_polarity",
    "base:bow_of_elven_cherrywood",
    "base:bowstring_of_the_unicorns_mane",
    "base:angel_feather_arrows",
    "base:bird_of_perception",
    "base:stoic_watchman",
    "base:emblem_of_cognizance",
    "base:statesmans_medal",
    "base:diplomats_ring",
    "base:ambassadors_sash",
    "base:ring_of_the_wayfarer",
    "base:equestrians_gloves",
    "base:necklace_of_ocean_guidance",
    "base:angel_wings",
    "base:charm_of_mana",
    "base:talisman_of_mana",
    "base:mystic_orb_of_mana",
    "base:collar_of_conjuring",
    "base:ring_of_conjuring",
    "base:cape_of_conjuring",
    "base:orb_of_the_firmament",
    "base:orb_of_silt",
    "base:orb_of_tempestuous_fire",
    "base:orb_of_driving_rain",
    "base:recanters_cloak",
    "base:spirit_of_oppression",
    "base:hourglass_of_the_evil_hour",
    "base:tome_of_fire_magic",
    "base:tome_of_air_magic",
    "base:tome_of_water_magic",
    "base:tome_of_earth_magic",
    "base:boots_of_levitation",
    "base:golden_bow",
    "base:sphere_of_permanence",
    "base:orb_of_vulnerability",
    "base:ring_of_vitality",
    "base:ring_of_life",
    "base:vial_of_lifeblood",
    "base:necklace_of_swiftness",
    "base:boots_of_speed",
    "base:cape_of_velocity",
    "base:pendant_of_dispassion",
    "base:pendant_of_second_sight",
    "base:pendant_of_holiness",
    "base:pendant_of_life",
    "base:pendant_of_death",
    "base:pendant_of_free_will",
    "base:pendant_of_negativity",
    "base:pendant_of_total_recall",
    "base:pendant_of_courage",
    "base:everflowing_crystal_cloak",
    "base:ring_of_infinite_gems",
    "base:everpouring_vial_of_mercury",
    "base:inexhaustible_cart_of_ore",
    "base:eversmoking_ring_of_sulfur",
    "base:inexhaustible_cart_of_lumber",
    "base:endless_sack_of_gold",
    "base:endless_bag_of_gold",
    "base:endless_purse_of_gold",
    "base:legs_of_legion",
    "base:loins_of_legion",
    "base:torso_of_legion",
    "base:arms_of_legion",
    "base:head_of_legion",
    "base:sea_captains_hat",
    "base:spellbinders_hat",
    "base:shackles_of_war",
    "base:orb_of_inhibition",
    "ab:vial_of_dragon_blood",
    "ab:armageddons_blade",
    "sod:angelic_alliance",
    "sod:cloak_of_the_undead_king",
    "sod:elixir_of_life",
    "sod:armor_of_the_damned",
    "sod:statue_of_legion",
    "sod:power_of_the_dragon_father",
    "sod:titans_thunder",
    "sod:admirals_hat",
    "sod:bow_of_the_sharpshooter",
    "sod:wizards_well",
    "sod:ring_of_the_magi",
    "sod:cornucopia",
];

/// Spells by original id (the index; E08 T18b): the packs' `# original id`; a hero's spells are
/// 0 to 69, the rest are creature abilities.
pub(crate) const SPELLS: [&str; 81] = [
    "base:summon_boat",
    "base:scuttle_boat",
    "base:visions",
    "base:view_earth",
    "base:disguise",
    "base:view_air",
    "base:fly",
    "base:water_walk",
    "base:dimension_door",
    "base:town_portal",
    "base:quicksand",
    "base:land_mine",
    "base:force_field",
    "base:fire_wall",
    "base:earthquake",
    "base:magic_arrow",
    "base:ice_bolt",
    "base:lightning_bolt",
    "base:implosion",
    "base:chain_lightning",
    "base:frost_ring",
    "base:fireball",
    "base:inferno",
    "base:meteor_shower",
    "base:death_ripple",
    "base:destroy_undead",
    "base:armageddon",
    "base:shield",
    "base:air_shield",
    "base:fire_shield",
    "base:protection_from_air",
    "base:protection_from_fire",
    "base:prot_from_water",
    "base:prot_from_earth",
    "base:anti_magic",
    "base:dispel",
    "base:magic_mirror",
    "base:cure",
    "base:resurrection",
    "base:animate_dead",
    "base:sacrifice",
    "base:bless",
    "base:curse",
    "base:bloodlust",
    "base:precision",
    "base:weakness",
    "base:stone_skin",
    "base:disrupting_ray",
    "base:prayer",
    "base:mirth",
    "base:sorrow",
    "base:fortune",
    "base:misfortune",
    "base:haste",
    "base:slow",
    "base:slayer",
    "base:frenzy",
    "sod:titans_lightning_bolt",
    "base:counterstrike",
    "base:berserk",
    "base:hypnotize",
    "base:forgetfulness",
    "base:blind",
    "base:teleport",
    "base:remove_obstacle",
    "base:clone",
    "base:fire_elemental",
    "base:earth_elemental",
    "base:water_elemental",
    "base:air_elemental",
    "base:stone_gaze",
    "base:poison",
    "base:bind",
    "base:disease",
    "base:paralyze",
    "base:age",
    "base:death_cloud",
    "base:thunderbolt",
    "base:dispel_helpful_spells",
    "base:death_stare",
    "base:acid_breath",
];

/// A hero's worn entries by their index in the map (E08 T49a; `docs/formats/h3m.md`, the
/// customised hero's artifacts, `ArtSlots.txt`'s order): each one's slot and its rank among that
/// slot's positions. 18 before SoD; SoD's 19th is the fifth misc position, which the content
/// numbers before the war machines (ADR-0013 point 1).
pub(crate) const WORN: [(&str, usize); 19] = [
    ("base:head", 0),
    ("base:shoulders", 0),
    ("base:neck", 0),
    ("base:right_hand", 0),
    ("base:left_hand", 0),
    ("base:torso", 0),
    ("base:ring", 0),
    ("base:ring", 1),
    ("base:feet", 0),
    ("base:misc", 0),
    ("base:misc", 1),
    ("base:misc", 2),
    ("base:misc", 3),
    ("base:war_machine_1", 0),
    ("base:war_machine_2", 0),
    ("base:war_machine_3", 0),
    ("base:war_machine_4", 0),
    ("base:spell_book", 0),
    ("base:misc", 4),
];

/// Secondary skills by original id (the index; E08 T18b): the base pack's order (`SSTRAITS.TXT`).
pub(crate) const SKILLS: [&str; 28] = [
    "base:pathfinding",
    "base:archery",
    "base:logistics",
    "base:scouting",
    "base:diplomacy",
    "base:navigation",
    "base:leadership",
    "base:wisdom",
    "base:mysticism",
    "base:luck",
    "base:ballistics",
    "base:eagle_eye",
    "base:necromancy",
    "base:estates",
    "base:fire_magic",
    "base:air_magic",
    "base:water_magic",
    "base:earth_magic",
    "base:scholar",
    "base:tactics",
    "base:artillery",
    "base:learning",
    "base:offense",
    "base:armorer",
    "base:intelligence",
    "base:sorcery",
    "base:resistance",
    "base:first_aid",
];
