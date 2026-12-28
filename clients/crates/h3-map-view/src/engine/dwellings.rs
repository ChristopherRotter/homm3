//! The dwellings' classes and subclasses (E24 M6 T8, R1-1, *provisional*; design-m6 §6.53): the
//! view names a random dwelling's drawn type (the adventure lane's E08 T94a), but its template is
//! the map file's (216 to 218), and the names (`CrGen1`, `CrGen4`), the pictures and the visit's
//! question are by the class and subclass it became (`random_dwellings_resolve` 0x502B60). The
//! engine's import's table (`h3_map`'s `import::codes`, crate-private there), read the other way,
//! as [`super::Creatures`]'; `tests/engine.rs` checks each entry against the import.

/// A dwelling's of one creature.
pub(super) const DWELLING: u32 = 17;
/// A dwelling's of several creatures.
pub(super) const DWELLINGS: u32 = 20;
/// The random dwellings' first and last (any, of a level, of a faction).
pub(super) const RANDOM_DWELLING: u32 = 216;
pub(super) const RANDOM_FACTION_DWELLING: u32 = 218;

/// Class 17's types by subclass.
const ONE: [&str; 80] = [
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

/// Class 20's types by subclass.
const FOUR: [&str; 2] = ["base:elemental_conflux", "base:golem_factory"];

/// The class and subclass of the dwelling type `key`; none for another type, or a dwelling the
/// original has none of.
#[must_use]
pub fn class_of(key: &str) -> Option<(u32, u32)> {
    let of = |table: &[&str], class: u32| {
        let subclass = table.iter().position(|k| *k == key)?;
        Some((class, u32::try_from(subclass).unwrap_or(u32::MAX)))
    };
    of(&ONE, DWELLING).or_else(|| of(&FOUR, DWELLINGS))
}
