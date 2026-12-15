//! The town ruleset part (ADR-0028 point 5): compiled on the core as the adventure's and the
//! battle's parts are (ADR-0015 point 2), from the enabled packs' `towns.toml` (parsed by
//! `h3-pack-towns`, which documents the file's format). Data only: the rules that read it (the
//! setup's buildings and garrison, the day's income, the siege's facts, capture) come with E09
//! T6 and later (E09 increment 1's design note §5, §6).
//!
//! A part references core entities by handle (a faction by its [`FactionId`]) and its source by
//! key; a building is named by its key within its faction's record and compiled to its
//! [`BuildingId`]. Every enabled core pack has exactly one town pack (an empty one when the pack
//! has no `towns.toml`), so the load order and the dependency closures are the core's.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_content::{
    ArtifactClass, ArtifactTypeId, ContentKey, CreatureTypeId, FactionId, PackManifest, ResourceId,
    Ruleset, SkillId, SpellId,
};
use h3_contracts::Moat;
use h3_heroes::PrimarySkill;
use h3_kernel::hash::hash_of;
use h3_kernel::{CanonicalHash, StateHasher};

use crate::TOWN_RULESET_HASH_VERSION;
use crate::building::{BuildingId, BuildingSet, MAX_BUILDINGS};

mod compile;

/// The most creature indexes of a town part (ADR-0031 point 7, E09 design §169; E18's CT-66): a
/// town's counts by line and step, index `line − 1 + lines × step` ([`TownRuleset::index_of`]),
/// the part's [`TownRuleset::indexes`] at most this. An engine capacity: a `u32` index set (HotA's
/// combined part 8 lines × 3 steps = 24 fits, WoG's 8 × 2 = 16).
pub const MAX_CREATURE_INDEXES: usize = 32;

/// The most creatures of a creature line (ADR-0031 point 7, E09 design §169): its base and the
/// core's most upgrades of a creature (`h3_content`'s `MAX_UPGRADES`, 3), each step an upgrade of
/// the one before. An engine capacity; a pack's line past it is refused.
pub const MAX_STEPS: usize = 4;

/// The most creature lines of a town record (ADR-0031 point 7, E09 design §169, T91d2b): the legal
/// listing's upgrade keeps a stack's line + 1 in four bits (`h3_game`'s `upgrading`), so a line is
/// 1 to 15. An engine capacity; a record past it is refused ([`TownCompileError::Capacity`]).
pub const MAX_LINES: usize = 15;

// A line + 1 fits a nibble.
const _: () = assert!(MAX_LINES < 16);

/// The most building slots (ADR-0031 point 7, E09 design §169, T91c: an engine capacity, a
/// [`SlotSet`](crate::SlotSet)'s `u64`): a building's [`BuildingDef::slot`] is below this. A map
/// format names its own count of slots, the import's table (`h3_map`'s `TownFormat`: SoD's 41
/// bits a set, E09 survey §5.3); a pack's `slot` is SoD's format slot.
pub const MAX_BUILDING_SLOTS: u8 = 64;

/// The most entries of the Artifact Merchants' stock ([`TownParams::merchants_stock`];
/// TWN-TRD-001): the adventure's `MAX_STOCK`, a bit each in the sold marks (E09 design §102).
pub const MAX_MERCHANTS_STOCK: usize = 8;

/// The most basis points a building's [`BuildingRoles::necromancy`] adds (TWN-HBL-001): the
/// share's cap, 10 000 (TWN-NEC-001; E09 design §130).
pub const MAX_NECROMANCY_BASIS_POINTS: u16 = 10_000;

/// The most pieces of a puzzle ([`PuzzleParams::pieces`]; TWN-HBL-002): the original's shown
/// mask's two dwords (`puzzle_shown_mask` 0x6976E8; E09 design §142).
pub const MAX_PUZZLE_PIECES: u8 = 64;

/// The most tiles on each side of the puzzle's view ([`PuzzleParams::tiles`]; TWN-HBL-002): a
/// piece's covered tiles are a 64-bit mask a row ([`Puzzle::covers`]; E31 T5h). The original's
/// 19 × 17.
pub const MAX_PUZZLE_TILES: u16 = 64;

/// The most a building's [`BuildingRoles::owner_morale`] or [`BuildingRoles::owner_luck`] gives
/// (TWN-HBL-002): the top of the morale and luck scales (E09 design §142, §151).
pub const MAX_OWNER_BONUS: u8 = 3;

/// The most names of a record's list ([`TownRecord::names`]; TWN-NAM-001): a town's listed name
/// is its index in the list, a byte (`TownName::Listed`; E09 design §162).
pub const MAX_TOWN_NAMES: usize = 256;

/// One pack's town definitions (its `towns.toml`), with the manifest of its core pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownPack {
    /// The core pack's manifest (identity and dependencies).
    pub manifest: PackManifest,
    /// The part's parameters, if this pack provides them.
    pub params: Option<TownParamsDef>,
    /// The town records this pack defines, one per faction.
    pub towns: Vec<TownDef>,
    /// Changes to town records of packs in its dependency closure (ADR-0006's overrides).
    pub overrides: Vec<TownOverride>,
    /// The creatures this pack names as giving their hero Visions at its expert level, for the
    /// towns (TWN-VEW-003; the AB pack's Rogue, the original's creature 143 in
    /// `hero_visions_level` 0x4E5DE0): creatures of its dependency closure, each named by one
    /// pack at most.
    pub visions: Vec<ContentKey>,
    /// The creatures this pack names as becoming the part's `transformer_dragons_into` at the
    /// Skeleton Transformer (TWN-TRD-001; E09 design §102: the base pack's Green, Gold, Red and
    /// Black Dragons, Hydra and Chaos Hydra, the AB pack's Azure, Crystal, Faerie and Rust
    /// Dragons, `skeleton_transformer_targets` 0x6412FC): creatures of its dependency closure,
    /// each named by one pack at most.
    pub transformer_dragons: Vec<ContentKey>,
}

impl TownPack {
    /// An empty town pack for the core pack with this manifest.
    pub fn new(manifest: PackManifest) -> Self {
        Self {
            manifest,
            params: None,
            towns: Vec::new(),
            overrides: Vec::new(),
            visions: Vec::new(),
            transformer_dragons: Vec::new(),
        }
    }
}

/// The part's parameters in a pack: exactly one enabled pack provides them when any pack defines
/// a town record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownParamsDef {
    /// The core resource the halls and the Grail pay (gold).
    pub gold: ContentKey,
    /// A day's gold by the highest standing hall, levels 1 to 4 (TWN-INC-001).
    pub hall_gold: [u32; 4],
    /// A day's gold more with a building of role `grail` ever built (TWN-INC-001).
    pub grail_gold: u32,
    /// The tiles revealed around a town at the start and at a capture, without a building's
    /// larger [`BuildingRoles::reveal`] (TWN-CAP-001).
    pub reveal_radius: u8,
    /// The chance in 100 that an owned town of the standard set with a Fort starts with its
    /// level-2 dwelling (TWN-SET-003; 0x5C0C5B).
    pub level_2_dwelling_chance: u8,
    /// A neutral town's drawn garrison, levels 1 to 4 (TWN-SET-004; 0x688E84 to 0x688EA4).
    pub neutral_garrison: [GarrisonRow; 4],
    /// The key of the hall-3 building every faction's record has, which a captured Capitol
    /// becomes when its new owner holds another (TWN-CAP-002).
    pub capitol_demoted_to: String,
    /// Visions' factor at its expert level (TWN-VEW-003): a hero with a creature of
    /// [`TownPack::visions`] in its army sees another team's town at the top level within this
    /// many tiles per point of its Power (the original's spell 2's expert effect, read by
    /// `hero_visions_reach` 0x4E5E10; a town part parameter until the adventure map places
    /// Visions, E09 decision 31).
    pub visions_factor: u8,
    /// The least radius of that Visions (TWN-VEW-003; 0x4E5E6F).
    pub visions_min_radius: u8,
    /// The week's creature and its bonus (TWN-GRO-002, -003; E09 design §38).
    pub week: WeekParams,
    /// A neutral town's garrison week (TWN-GRO-006; E09 design §38, §44).
    pub garrison_week: GarrisonWeekParams,
    /// The most heroes a player has on the map (TWN-ROW-003; E09 design §53: the original's
    /// player record's count +1, GENRLTXT 19): a garrison hero comes out only while its owner has
    /// fewer. At least 1. A town part parameter while only the town's rows read it (the Tavern's
    /// hire, increment 4, reads it too).
    pub most_heroes: u8,
    /// A hero's price at a tavern, resources of the core as a building's cost, each once and at
    /// least 1, empty for free (TWN-TAV-003; E09 design §60: 2 500 gold, `hero_price` 0x67814C,
    /// every edition and difficulty).
    pub hire_price: Vec<(ContentKey, u32)>,
    /// The resources the Thieves' Guild's three resource rows sum, rows 2 to 4 (TWN-TAV-008; E09
    /// design §73, T39b1, decision 152: the original's gold, wood and ore, then mercury, sulfur,
    /// crystal and gems, `thieves_guild_row_value` 0x5DEE70 reading the treasury's indices 6, 0
    /// and 2, 1 and 3 to 5), resources of the core, each in at most one row; a row may be empty
    /// (every player's value 0).
    pub guild_resources: [Vec<ContentKey>; 3],
    /// The mage guild's slots by spell level 1 to 5 (TWN-GLD-001; E09 design §83: the original's
    /// 5, 4, 3, 2, 1, `guild_spell_slots` 0x6782A4), each 1 to 5: the draw fills one more a level,
    /// the spare, which a building of role `library` shows (at most six a level, the original's
    /// slots a level, survey `E09-guild.md` §3.2).
    pub guild_slots: [u8; 5],
    /// The spell book's price at a mage guild, resources of the core as a building's cost, each
    /// once and at least 1, empty for free (TWN-GLD-001; E09 design §83: 500 gold,
    /// `mage_guild_open` 0x5CE560, every purchase and edition).
    pub spell_book_price: Vec<(ContentKey, u32)>,
    /// What a standing building of role `mana_vortex` multiplies a hero's maximum spell points by
    /// (TWN-GLD-001; E09 design §83: the original's 2, `town_visit_buildings` 0x5BD8E0), 1 to 10.
    pub vortex_factor: u8,
    /// The classes of the Artifact Merchants' stock, one an entry in entry order (TWN-TRD-001;
    /// E09 design §102: the original's three treasures, three minors and a major,
    /// `new_game_heroes` 0x4C0484): at most [`MAX_MERCHANTS_STOCK`], none
    /// [`ArtifactClass::Special`].
    pub merchants_stock: Vec<ArtifactClass>,
    /// A boat's price at a town's Shipyard, resources of the core as a building's cost, each once
    /// and at least 1, empty for free (TWN-TRD-001; E09 design §102: 1 000 gold and 10 wood, code,
    /// `shipyard_dialog_create` 0x5D1EF0).
    pub boat_price: Vec<(ContentKey, u32)>,
    /// The type of a boat a town's Shipyard builds, appearance only as a map Shipyard's
    /// (TWN-TRD-001; E09 design §102: 1 from every town).
    pub boat_type: u8,
    /// The skills a building of role `university` offers, in its slots' order: skills of the
    /// core, at least one, each once (TWN-TRD-001; E09 design §102: Fire, Air, Water and Earth
    /// Magic, code, `town_university_open` 0x5D2DA0).
    pub university_skills: Vec<ContentKey>,
    /// The price of each of them, resources of the core as a building's cost, each once and at
    /// least 1, empty for free (TWN-TRD-001; E09 design §102: 2 000 gold).
    pub university_price: Vec<(ContentKey, u32)>,
    /// The creature the Skeleton Transformer makes of every creature but the packs'
    /// [`TownPack::transformer_dragons`] (TWN-TRD-001; E09 design §102: the Skeleton,
    /// `skeleton_transformer_targets` 0x6412FC), a core creature.
    pub transformer_into: ContentKey,
    /// The creature it makes of the packs' dragons (the Bone Dragon), a core creature.
    pub transformer_dragons_into: ContentKey,
    /// The resources a building of role `pond` draws from, in draw order: resources of the core,
    /// at least one, each once (TWN-HBL-001, TWN-PND-001; E09 design §122, §126: the original's
    /// mercury, sulfur, crystal and gems, table 0x63E668, `new_day` 0x4C818D).
    pub pond_resources: Vec<ContentKey>,
    /// The least and the most of the Pond's amount, `1 <= least <= most` (the original's 1 to 4,
    /// `new_day` 0x4C81A6).
    pub pond_amount: [u8; 2],
    /// The puzzle map's pieces, view and Grail's place (TWN-HBL-002; E09 design §142).
    pub puzzle: PuzzleParams,
    /// What the original computer's Castle Gate jump takes of its own visitor's movement points,
    /// at least 0 after it (TWN-CGT-002, `TWN-QUIRK-38`; E09 design §166: the original's 100,
    /// `ai_hero_walk` 0x4304A3 to 0x4304C2). Read only in the computer's form (E09 T89).
    pub castle_gate_computer_points: u32,
}

/// The week's parameters (E09 design §38, §42): the chance of a creature's week and the bonus
/// the week's creature grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekParams {
    /// A week of a creature with `creature_chance[0]` in `creature_chance[1]` (the original's 1 in
    /// 4, `new_day_week_events` 0x4C8780); `1 <= numerator <= denominator`.
    pub creature_chance: [u16; 2],
    /// What a dwelling of a creature week's creature grows more (the original's 5).
    pub creature_bonus: u16,
}

/// A neutral town's garrison week's parameters (E09 design §38, §44; survey `E09-growth.md` §4):
/// the odds of a week's stack, the level's weights, the weeks counted and the upgrade's chance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarrisonWeekParams {
    /// A stack grows with `odds[0]` in `out_of` without a standing fort level and `odds[1]` with
    /// one (the original's 40 and 80 in 101); each at most `out_of`.
    pub odds: [u16; 2],
    /// The draw's denominator, at least 1.
    pub out_of: u16,
    /// The levels' weights from level 1, one to seven (`neutral_garrison_level_weights`
    /// 0x6779B0: SoD's six; E18's CT-81, the level past the last within the Legion's capacity,
    /// `h3_content::TOWN_GROWTH_LEVELS`); a sum past them all is the level after the last.
    pub weights: Vec<u8>,
    /// The most weeks the draw counts (the original's 8).
    pub weeks: u8,
    /// The chance in 100 that a base creature's stacks become its upgrade (the original's 5).
    pub upgrade: u8,
}

/// A level's row of a neutral town's drawn garrison (TWN-SET-004): the stack is there with
/// `chance` in 100, its count drawn from `count`'s bounds (inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GarrisonRow {
    /// The chance in 100 of a stack of the level.
    pub chance: u8,
    /// The stack's least and most creatures, at least 1 and ordered.
    pub count: [u16; 2],
}

/// A faction's town record in a pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownDef {
    /// The core faction.
    pub faction: ContentKey,
    /// The moat's kind from a Citadel (ADR-0023 point 2's amendment; a Tower's land mines).
    pub moat: Moat,
    /// Whether a walled siege of the town draws the field's natural obstacles (TWN-SIE-005).
    pub siege_obstacles: bool,
    /// The core resources a standing Resource Silo pays a day (TWN-INC-002; 0x688EB4).
    pub silo: Vec<(ContentKey, u32)>,
    /// The faction's creature lines, from line 1 (ADR-0031 point 7; E09 design §169): one to
    /// [`MAX_LINES`] lines, their levels (their bases' core levels) non-decreasing, several lines
    /// a level allowed (the level's first line is its lowest place, [`TownRecord::first_line`]).
    pub creatures: Vec<CreatureLineDef>,
    /// Every building of the faction, roles or not: a custom set may hold any (E09 survey §5.3),
    /// and the siege's turrets count them all.
    pub buildings: Vec<BuildingDef>,
    /// Whether the record's creatures may be a week's on a Restoration of Erathia map (TWN-GRO-002;
    /// E09 design §38: Conflux's record false).
    pub roe: bool,
    /// Per core hero class its weight in a tavern's draw for a player of the faction (TWN-TAV-001;
    /// E09 design §60: `HCTRAITS.TXT`'s tavern column), each class once; a class not given weighs
    /// 0, and the weights after the overrides must sum to more than 0.
    pub tavern: Vec<(ContentKey, u8)>,
    /// Per hero spell of the core its weight in the record's mage guild draw (TWN-GLD-001; E09
    /// design §83: `SPTRAITS.TXT`'s town column of the faction), each spell once and 1 to 10 000;
    /// a spell not given weighs 0. No sum is checked (nothing reads it).
    pub guild: Vec<(ContentKey, u16)>,
    /// The faction's puzzle (TWN-HBL-002; E09 design §142): the parameters' pieces, each inside
    /// their view.
    pub puzzle: Puzzle,
    /// The names an unnamed town of the faction draws at the game's build (TWN-NAM-001; E09
    /// design §162: `TownName.txt`'s sixteen rows of the faction, harvested names, Q13), in the
    /// list's order: none empty, none twice, at most [`MAX_TOWN_NAMES`]. Empty for none.
    pub names: Vec<String>,
}

/// A creature line in a pack (ADR-0031 point 7; E09 design §169): a faction's creature and its
/// upgrades in order, one step each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureLineDef {
    /// The line's creatures, one to [`MAX_STEPS`]: the first (step 0, the base) a core creature of
    /// the faction, each next one an upgrade (the core's) of the one before.
    pub creatures: Vec<ContentKey>,
}

/// A building of a faction's town record in a pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingDef {
    /// Unique within the faction's record (`[a-z0-9_]+`).
    pub key: String,
    /// Display name (from the original's text files, the name only: Q13).
    pub name: String,
    /// The map editor's building slot, below [`MAX_BUILDING_SLOTS`], if it has one.
    pub slot: Option<u8>,
    /// Its id in the original's tables (0 to 43 for the base game's: the executable's building
    /// ids, which the computer player's port keys on; AI-Q46), the record's only one, if it has
    /// one.
    pub original_id: Option<u8>,
    /// The buildings of the record it replaces when built (direct; the compiler closes them).
    pub supersedes: Vec<String>,
    /// The building forbidden whenever this one's key is (a horde's upgrade with its horde; E09
    /// survey §5.3), if any.
    pub forbidden_with: Option<String>,
    /// The buildings whose being ever built builds this one (an upgraded horde: its horde and
    /// the level's upgraded dwelling, as the original's `town_build`; E09 survey §16.2, decision
    /// 29); empty for a building only built itself.
    pub auto_with: Vec<String>,
    /// The buildings of the record it requires (direct, in the executable's list order; the
    /// compiler closes them, E09 design §24); empty for none.
    pub requires: Vec<String>,
    /// What it costs: core resources, each once, each amount at least 1; empty for free.
    pub cost: Vec<(ContentKey, u32)>,
    /// What the rules read of it.
    pub roles: BuildingRoles,
    /// The war machine it sells, an artifact of the core with a `war_machine` creature, if it
    /// sells one (TWN-TRD-001; E09 design §102: the Blacksmith 16 of each faction by
    /// `blacksmith_machine_creatures` 0x642E90, the Stronghold's Ballista Yard 22 the Ballista);
    /// read standing.
    pub war_machine: Option<ContentKey>,
}

/// What the rules read of a building, each optional (increment 1's roles, E09 increment 1's
/// design note §2; increment 2's `shipyard`, design §24; increment 6's trades, design §102;
/// increment 7's buildings for heroes and the map, design §122). Each
/// is read over one of a town's two sets, the buildings standing (built
/// and not superseded) or the buildings ever built, as `h3-pack-towns`' format doc lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingRoles {
    /// The hall level it gives, 1 (Village Hall) to 4 (Capitol).
    pub hall: Option<u8>,
    /// The fort level it gives, 1 (Fort) to 3 (Castle).
    pub fort: Option<u8>,
    /// It counts for a viewer's Tavern level (the Tavern, Castle's Brotherhood of the Sword).
    pub tavern: bool,
    /// The Resource Silo: the record's silo resources a day.
    pub silo: bool,
    /// The Grail building: the Grail's gold a day.
    pub grail: bool,
    /// The Shipyard: at most one building of a record, the one that needs water (TWN-SET-011,
    /// E09 decision 46; the original's building 6).
    pub shipyard: bool,
    /// The horde of an index: its creature's `horde_growth` more a week (TWN-GRO-001; E09 design
    /// §38, §41), read over the ever-built set.
    pub horde: Option<Horde>,
    /// The Portal of Summoning (TWN-GRO-007): at most one building of a record, read standing.
    pub portal: bool,
    /// Every week is its line's (TWN-GRO-002; the Inferno's Deity of Fire): at most one building
    /// of a record, a line of it (from 1), read standing.
    pub week_of: Option<u8>,
    /// The creature dwelling of a line's step, if it is one.
    pub dwelling: Option<Dwelling>,
    /// The defender's morale in a siege, -3 to 3 (the Tavern, the Brotherhood of the Sword).
    pub morale: i8,
    /// The defender's luck in a siege, -3 to 3 (the Fountain of Fortune).
    pub luck: i8,
    /// The Escape Tunnel: the defender may retreat.
    pub escape_tunnel: bool,
    /// The defending hero's bonuses (ADR-0023 point 3).
    pub defender: DefenderBonus,
    /// A reveal larger than the part's radius (the Lookout Tower, a Grail), if any.
    pub reveal: Option<Reveal>,
    /// The mage guild of a spell level, 1 to 5 (TWN-GLD-001; the original's buildings 0 to 4): at
    /// most one building of a record a level, read standing for the town's guild level and ever
    /// built for a guild's presence (E09 design §83).
    pub guild: Option<u8>,
    /// The Library (the Tower's building 22): one more slot shown at every guild level; at most
    /// one building of a record, read ever built (TWN-GLD-001).
    pub library: bool,
    /// The Aurora Borealis (the Conflux's building 26): every spell of the town's Aurora set
    /// taught; at most one building of a record, read ever built (TWN-GLD-001).
    pub aurora: bool,
    /// The Mana Vortex (the Dungeon's building 21): a hero's spell points to the part's factor of
    /// its maximum, once a week; at most one building of a record, read standing (TWN-GLD-001).
    pub mana_vortex: bool,
    /// The Marketplace (building 14 of every faction): the count's building and the market
    /// window's entry; at most one building of a record, read standing (TWN-TRD-001).
    pub marketplace: bool,
    /// The Artifact Merchants (the Tower's, the Dungeon's and the Conflux's 17): the stock's
    /// purchase; at most one building of a record, read standing (TWN-TRD-001).
    pub artifact_merchants: bool,
    /// The Freelancer's Guild (the Stronghold's 21): the creature sale; at most one building of a
    /// record, read standing (TWN-TRD-001).
    pub freelancers: bool,
    /// The Magic University (the Conflux's 21): the part's `university_skills`; at most one
    /// building of a record, read standing (TWN-TRD-001).
    pub university: bool,
    /// The Skeleton Transformer (the Necropolis's 22): the part's transformation; at most one
    /// building of a record, read standing (TWN-TRD-001).
    pub transformer: bool,
    /// A primary skill a hero gains once at the town (the Wall of Knowledge, the Order of Fire,
    /// the Hall of Valhalla, the Cage of Warlords; TWN-HBL-001, TWN-ONC-001): a visit role, read
    /// standing.
    pub visit_primary: Option<VisitPrimary>,
    /// The experience a hero gains once at the town (the Academy of Battle Scholars' 1 000; the
    /// Learning Stone's rule, TWN-ONC-001): a visit role, at least 1, read standing.
    pub visit_experience: Option<u32>,
    /// The Stables (the Castle's 21): the adventure part's Stables' points once a week
    /// (TWN-STB-001); read standing.
    pub stables: bool,
    /// The Lighthouse (the Castle's 17): the adventure part's Lighthouse's sea points by the
    /// profile's reach (TWN-LHT-001, `TWN-QUIRK-24`); read standing.
    pub lighthouse: bool,
    /// The Treasury (the Rampart's 22): this percent, 1 to 100, of its owner's gold on a week's
    /// first day (the original's 10; TWN-TRS-001); read ever built.
    pub treasury: Option<u8>,
    /// The Mystic Pond (the Rampart's 17): the parameters' resource and amount drawn each week
    /// (TWN-PND-001); read ever built.
    pub pond: bool,
    /// The Cover of Darkness (the Necropolis's 17): the tiles within this radius, at least 1,
    /// hidden from the other teams each day (the original's 20; TWN-COV-001); read standing.
    pub cover: Option<u8>,
    /// The basis points, 1 to [`MAX_NECROMANCY_BASIS_POINTS`], its owner's Necromancers raise
    /// more (the Necromancy Amplifier's 1 000, the Soul Prison's 2 000; TWN-NEC-001): the only
    /// role of this increment several buildings of a record may have, summed; read ever built.
    pub necromancy: Option<u16>,
    /// The Castle Gate (the Inferno's 22; TWN-HBL-002, E09 design §142, §145): the gate's source
    /// while standing, a destination where ever built; at most one building of a record.
    pub castle_gate: bool,
    /// The morale every hero of the town's owner gains, 1 to [`MAX_OWNER_BONUS`] (the Castle's
    /// Colossus, 26: 2; TWN-HBL-002, E09 design §142, §151): the game passes each player's largest
    /// over its towns' ever-built sets to the hero model (E09 decision 297: not the siege's
    /// [`BuildingRoles::morale`]); read ever built.
    pub owner_morale: Option<u8>,
    /// The luck every hero of the town's owner gains, as [`BuildingRoles::owner_morale`] (the
    /// Rampart's Spirit Guardian, 26: 2); read ever built.
    pub owner_luck: Option<u8>,
}

/// A building's primary skill gained once a hero ([`BuildingRoles::visit_primary`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisitPrimary {
    /// The skill.
    pub skill: PrimarySkill,
    /// How much, at least 1 (the original's 1).
    pub amount: u8,
}

impl BuildingRoles {
    /// Whether it has a visit role (`visit_primary`, `visit_experience`): the buildings a hero
    /// visits once, at most one a record (TWN-HBL-001: one mark a town, E09 decision 246).
    pub fn visited_once(&self) -> bool {
        self.visit_primary.is_some() || self.visit_experience.is_some()
    }
}

/// The puzzle map's parameters (TWN-HBL-002; E09 design §142, §147): the pieces, the view and the
/// Grail's place in it, in the unit of the pieces' rectangles (the original's pixels).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuzzleParams {
    /// The pieces of every record's puzzle, 1 to [`MAX_PUZZLE_PIECES`] (the original's 48,
    /// `puzzle_pieces_draw` 0x52C6C0's ranks).
    pub pieces: u8,
    /// A tile's side, at least 1 (the original's 32).
    pub tile: u16,
    /// The view's shown width and height, each at least 1 (the original's 592 and 544 from the
    /// screen's (8, 8): the rectangle `puzzle_map_show` 0x41A7F0 saves and dissolves, E09 T77a):
    /// its tiles are those it shows part of ([`PuzzleParams::tiles`]).
    pub view: [u16; 2],
    /// The Grail's tile in the view from its origin, one of its tiles (the original's (9, 8),
    /// `puzzle_origin` 0x4CEA70).
    pub grail: [u8; 2],
}

impl PuzzleParams {
    /// The view's columns and rows: its sides in tiles, a tile shown in part counted (the
    /// original's 19 and 17, the last column half shown).
    pub fn tiles(&self) -> [u16; 2] {
        self.view.map(|side| side.div_ceil(self.tile.max(1)))
    }
}

/// A piece's rectangle in the puzzle's view (TWN-HBL-002): from the view's top-left, in
/// [`PuzzleParams::tile`]'s unit, inside the view's tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuzzlePiece {
    /// Its left.
    pub x: u16,
    /// Its top.
    pub y: u16,
    /// Its width, at least 1.
    pub width: u16,
    /// Its height, at least 1.
    pub height: u16,
}

/// A record's puzzle (TWN-HBL-002; E09 design §142): the original's `puzzle_piece_order`
/// 0x681F64 and `puzzle_piece_positions` 0x6818A4 with the pieces' pictures' sizes, harvested;
/// since E31 T5h the view's tiles each piece's picture covers, harvested from the pictures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    /// The piece uncovered at each rank, from rank 0: a permutation of the parameters' pieces.
    pub order: Vec<u8>,
    /// Each piece's rectangle, by piece: the parameters' pieces.
    pub pieces: Vec<PuzzlePiece>,
    /// The view's tiles each piece covers, by piece (E31 T5h; the original's `puzzle_mask_piece`
    /// 0x52C8B0, which the computer's Grail target reads, CPU-STA-009): a mask a row of the view
    /// from its top, bit c for column c, each tile whose centre (`tile` × column + `tile` / 2,
    /// likewise the row, from the view's top-left over [`PuzzleParams::tiles`]' whole tiles)
    /// lies on a drawn pixel (not 0) of the piece's picture at its rectangle. In a definition the
    /// rows past a piece's last are left out, and none at all stands for each rectangle's own
    /// tiles (an opaque picture's: [`PuzzleParams::covered`]); compiled, a piece's masks are the
    /// view's rows.
    pub covers: Vec<Vec<u64>>,
}

/// A dwelling's creature line and step (ADR-0031 point 7; E09 design §169): the step's creature
/// grows there (SoD's level and its upgraded flag: step 1 the upgraded dwelling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dwelling {
    /// The creature line, from 1, within the record's lines.
    pub line: u8,
    /// The step, from 0 (the line's base), within the line's steps.
    pub step: u8,
}

/// A horde's creature line and step (E09 design §38, §169): it grows at the step's index (SoD's
/// upgraded horde step 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Horde {
    /// The creature line, from 1, within the record's lines.
    pub line: u8,
    /// The step, from 0 (the line's base), within the line's steps.
    pub step: u8,
}

/// The defending hero's bonuses a building gives in a siege (ADR-0023 point 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DefenderBonus {
    /// Attack.
    pub attack: u8,
    /// Defense.
    pub defense: u8,
    /// Spell power.
    pub power: u8,
    /// Spell points.
    pub mana: u16,
}

/// A building's reveal at the start and at a capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reveal {
    /// The tiles within this radius of the town.
    Radius(u8),
    /// The whole map (a Grail's).
    All,
}

/// A partial change to a faction's town record of a pack in the overriding pack's dependency
/// closure (ADR-0006: only the listed fields change, applied in load order; the SoD pack's moats,
/// E09 decision 20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownOverride {
    /// The core faction whose record changes.
    pub faction: ContentKey,
    /// The fields to change.
    pub patch: TownPatch,
}

/// The changed fields of a [`TownOverride`]. `None` fields stay as they are; the silo replaces
/// the whole list, the tavern weights only the classes they list; the lines and buildings join
/// the record's after them (E18's CT-75, E09 T91f: an extension's appended level, as WoG's
/// eighth on SoD's records).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TownPatch {
    /// New moat.
    pub moat: Option<Moat>,
    /// New natural obstacles in a walled siege.
    pub siege_obstacles: Option<bool>,
    /// New silo resources.
    pub silo: Option<Vec<(ContentKey, u32)>>,
    /// Tavern weights that change or join the record's, class by class (each class once; the
    /// other classes keep theirs): the AB pack's two Conflux classes in the base records.
    pub tavern: Option<Vec<(ContentKey, u8)>>,
    /// Creature lines appended after the record's, in order (their numbers the record's lines +
    /// 1 on): each checked as a record's ([`TownDef::creatures`]), the levels still
    /// non-decreasing across the whole record, at most [`MAX_LINES`] in all.
    pub creatures: Vec<CreatureLineDef>,
    /// Buildings appended after the record's, in order (their ids the record's count on, so the
    /// record's own keep theirs): each key new to the record, each checked as a record's
    /// building ([`TownDef::buildings`]; its references may name the record's buildings and the
    /// other appended ones), the roles checked again over the whole record.
    pub buildings: Vec<BuildingDef>,
}

/// Why the town packs could not be compiled into a [`TownRuleset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TownCompileError {
    /// A core pack has no town pack.
    MissingPack(String),
    /// A town pack's manifest names no pack of the core ruleset (id and version).
    UnknownPack(String),
    /// Two town packs belong to one core pack.
    DuplicatePack(String),
    /// A pack's dependency does not load before it.
    UnknownDependency {
        /// The depending pack.
        pack: String,
        /// The dependency.
        dependency: String,
    },
    /// A pack references a key, or overrides a record, of a pack outside its dependency closure.
    ReferenceOutsideDependencies {
        /// The referenced key (a faction's for a record).
        key: String,
        /// The referencing pack.
        pack: String,
    },
    /// A faction the core ruleset does not define.
    UnknownFaction(String),
    /// A resource the core ruleset does not define.
    UnknownResource(String),
    /// A creature the core ruleset does not define.
    UnknownCreature(String),
    /// A hero class the core ruleset does not define (a tavern weight's).
    UnknownHeroClass(String),
    /// A spell the core ruleset does not define (a guild weight's).
    UnknownSpell(String),
    /// An artifact the core ruleset does not define (a building's `war_machine`).
    UnknownArtifact(String),
    /// A secondary skill the core ruleset does not define (the University's).
    UnknownSkill(String),
    /// Two packs define a town record for one faction.
    DuplicateTown(String),
    /// An override names a faction without a town record.
    UnknownTown(String),
    /// A pack defines town records, Visions creatures or Transformer dragons and no enabled pack
    /// provides the parameters.
    MissingParams,
    /// A second pack provides the parameters.
    DuplicateParams(String),
    /// The parameters are invalid.
    InvalidParams(&'static str),
    /// A faction's town record is invalid.
    InvalidTown {
        /// The faction.
        faction: String,
        /// Why.
        reason: &'static str,
    },
    /// A building of a faction's record is invalid.
    InvalidBuilding {
        /// The faction.
        faction: String,
        /// The building's key as written.
        building: String,
        /// Why.
        reason: &'static str,
    },
    /// A part past an engine capacity (ADR-0031 point 7; E09 design §169): a record's creature
    /// lines past [`MAX_LINES`], or, after the records, the part's creature indexes (its most
    /// lines × its most steps, [`TownRuleset::indexes`]) past [`MAX_CREATURE_INDEXES`].
    Capacity {
        /// The faction whose record passes it; none for the part's indexes.
        faction: Option<String>,
        /// What passes it: `"creature lines"` or `"creature indexes"`.
        what: &'static str,
        /// The count asked.
        count: usize,
        /// The engine's capacity.
        capacity: usize,
    },
}

impl fmt::Display for TownCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPack(p) => write!(f, "pack `{p}` has no town part"),
            Self::UnknownPack(p) => write!(f, "town part of `{p}`, which the core lacks"),
            Self::DuplicatePack(p) => write!(f, "pack `{p}` has two town parts"),
            Self::UnknownDependency { pack, dependency } => write!(
                f,
                "pack `{pack}` depends on `{dependency}`, which is not loaded"
            ),
            Self::ReferenceOutsideDependencies { key, pack } => write!(
                f,
                "pack `{pack}` references `{key}` outside its dependencies"
            ),
            Self::UnknownFaction(k) => write!(f, "unknown faction `{k}`"),
            Self::UnknownResource(k) => write!(f, "unknown resource `{k}`"),
            Self::UnknownCreature(k) => write!(f, "unknown creature `{k}`"),
            Self::UnknownHeroClass(k) => write!(f, "unknown hero class `{k}`"),
            Self::UnknownSpell(k) => write!(f, "unknown spell `{k}`"),
            Self::UnknownArtifact(k) => write!(f, "unknown artifact `{k}`"),
            Self::UnknownSkill(k) => write!(f, "unknown skill `{k}`"),
            Self::DuplicateTown(k) => write!(f, "faction `{k}` has two town records"),
            Self::UnknownTown(k) => write!(f, "faction `{k}` has no town record to override"),
            Self::MissingParams => f.write_str("no pack provides the town parameters"),
            Self::DuplicateParams(p) => {
                write!(f, "pack `{p}` provides the town parameters a second time")
            }
            Self::InvalidParams(reason) => write!(f, "town parameters: {reason}"),
            Self::InvalidTown { faction, reason } => {
                write!(f, "town record of `{faction}`: {reason}")
            }
            Self::InvalidBuilding {
                faction,
                building,
                reason,
            } => write!(f, "building `{building}` of `{faction}`: {reason}"),
            Self::Capacity {
                faction: Some(faction),
                what,
                count,
                capacity,
            } => write!(
                f,
                "town record of `{faction}`: {count} {what}, past the engine's {capacity}"
            ),
            Self::Capacity {
                faction: None,
                what,
                count,
                capacity,
            } => write!(f, "town part: {count} {what}, past the engine's {capacity}"),
        }
    }
}

impl core::error::Error for TownCompileError {}

/// The compiled parameters ([`TownParamsDef`] with the gold resolved).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownParams {
    /// The resource the halls and the Grail pay.
    pub gold: ResourceId,
    /// A day's gold by the highest standing hall, levels 1 to 4.
    pub hall_gold: [u32; 4],
    /// A day's gold more with a Grail building ever built.
    pub grail_gold: u32,
    /// The reveal's radius without a larger building's.
    pub reveal_radius: u8,
    /// The chance in 100 of an owned standard town's level-2 dwelling.
    pub level_2_dwelling_chance: u8,
    /// A neutral town's drawn garrison, levels 1 to 4.
    pub neutral_garrison: [GarrisonRow; 4],
    /// The key of the hall a demoted Capitol becomes (each record holds its building as
    /// [`TownRecord::capitol_demoted_to`]).
    pub capitol_demoted_to: String,
    /// Visions' expert factor, tiles per point of Power (TWN-VEW-003).
    pub visions_factor: u8,
    /// Visions' least radius (TWN-VEW-003).
    pub visions_min_radius: u8,
    /// The creatures that give their hero's army Visions at its expert level, every enabled
    /// pack's [`TownPack::visions`] in handle order.
    pub visions_creatures: Vec<CreatureTypeId>,
    /// The week's creature and its bonus.
    pub week: WeekParams,
    /// A neutral town's garrison week.
    pub garrison_week: GarrisonWeekParams,
    /// The most heroes a player has on the map (TWN-ROW-003).
    pub most_heroes: u8,
    /// A hero's price at a tavern, in the core's resource order (TWN-TAV-003).
    pub hire_price: Vec<(ResourceId, u32)>,
    /// The resources of the Thieves' Guild's rows 2 to 4, each row in the core's order
    /// (TWN-TAV-008).
    pub guild_resources: [Vec<ResourceId>; 3],
    /// The mage guild's slots by spell level 1 to 5, each 1 to 5 (TWN-GLD-001).
    pub guild_slots: [u8; 5],
    /// The spell book's price at a mage guild, in the core's resource order (TWN-GLD-001).
    pub spell_book_price: Vec<(ResourceId, u32)>,
    /// The Mana Vortex's factor of a hero's maximum spell points, 1 to 10 (TWN-GLD-001).
    pub vortex_factor: u8,
    /// The classes of the Artifact Merchants' stock in entry order, at most
    /// [`MAX_MERCHANTS_STOCK`], none special (TWN-TRD-001).
    pub merchants_stock: Vec<ArtifactClass>,
    /// A boat's price at a town's Shipyard, in the core's resource order (TWN-TRD-001).
    pub boat_price: Vec<(ResourceId, u32)>,
    /// The type of a boat a town's Shipyard builds (TWN-TRD-001).
    pub boat_type: u8,
    /// The skills a University offers, in its slots' order, distinct (TWN-TRD-001).
    pub university_skills: Vec<SkillId>,
    /// The price of each, in the core's resource order (TWN-TRD-001).
    pub university_price: Vec<(ResourceId, u32)>,
    /// What the Skeleton Transformer makes of a creature not in `transformer_dragons`
    /// (TWN-TRD-001).
    pub transformer_into: CreatureTypeId,
    /// What it makes of a creature in `transformer_dragons` (TWN-TRD-001).
    pub transformer_dragons_into: CreatureTypeId,
    /// Every enabled pack's [`TownPack::transformer_dragons`], in handle order (TWN-TRD-001).
    pub transformer_dragons: Vec<CreatureTypeId>,
    /// The resources a Mystic Pond draws from, in draw order, distinct (TWN-HBL-001).
    pub pond_resources: Vec<ResourceId>,
    /// The least and the most of its amount, `1 <= least <= most` (TWN-HBL-001).
    pub pond_amount: [u8; 2],
    /// The puzzle map's pieces, view and Grail's place (TWN-HBL-002).
    pub puzzle: PuzzleParams,
    /// What the original computer's Castle Gate jump takes of its visitor's movement points
    /// (TWN-CGT-002, `TWN-QUIRK-38`).
    pub castle_gate_computer_points: u32,
}

/// A faction's compiled town record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownRecord {
    /// The faction.
    pub faction: FactionId,
    /// The moat's kind from a Citadel.
    pub moat: Moat,
    /// Whether a walled siege draws natural obstacles.
    pub siege_obstacles: bool,
    /// The silo's resources a day, in the core's resource order, each at least 1.
    pub silo: Vec<(ResourceId, u32)>,
    /// The creature lines: index 0 is line 1 (ADR-0031 point 7; E09 design §169).
    pub creatures: Vec<CreatureLine>,
    /// The buildings, a [`BuildingId`] indexing the list.
    pub buildings: Vec<Building>,
    /// The record's hall-3 building a demoted Capitol becomes.
    pub capitol_demoted_to: BuildingId,
    /// Whether its creatures may be a week's on a Restoration of Erathia map (TWN-GRO-002).
    pub roe: bool,
    /// Per core hero class (indexed by its [`h3_content::HeroClassId`]) its weight in a tavern's
    /// draw for a player of the faction (TWN-TAV-001); 0 for a class the packs give none. Not all
    /// 0.
    pub tavern: Vec<u8>,
    /// Per core spell (indexed by its [`SpellId`]) its weight in the record's mage guild draw
    /// (TWN-GLD-001); 0 for a spell the packs give none (every creature ability).
    pub guild: Vec<u16>,
    /// The faction's puzzle (TWN-HBL-002): a player of the faction sees it.
    pub puzzle: Puzzle,
    /// The names an unnamed town draws at the game's build, in the list's order (TWN-NAM-001):
    /// distinct, none empty, at most [`MAX_TOWN_NAMES`]; empty for none.
    pub names: Vec<String>,
}

impl TownRecord {
    /// The weight of `spell` in the record's mage guild draw (TWN-GLD-001): 0 for a spell the packs
    /// give none or the core lacks.
    // rule: TWN-GLD-001
    pub fn guild_weight(&self, spell: SpellId) -> u16 {
        self.guild.get(spell.index()).copied().unwrap_or(0)
    }

    /// A building of the record.
    pub fn building(&self, id: BuildingId) -> Option<&Building> {
        self.buildings.get(id.index())
    }

    /// The building with this key.
    pub fn building_by_key(&self, key: &str) -> Option<BuildingId> {
        self.buildings
            .iter()
            .position(|b| b.key == key)
            .and_then(BuildingId::from_index)
    }

    /// The building of an original id ([`Building::original_id`]), if the record has one.
    pub fn building_by_original_id(&self, original_id: u8) -> Option<BuildingId> {
        self.buildings
            .iter()
            .position(|b| b.original_id == Some(original_id))
            .and_then(BuildingId::from_index)
    }

    /// The first creature line of creature level `level` and its number (from 1) (E09 design
    /// §169, T91d2b): what a level-keyed input reads (the garrison week's drawn level,
    /// TWN-GRO-006; a map's random garrison stack and the neutral garrison's rows, TWN-SET-004;
    /// the computer's SoD tables by level), its step 1 for an upgraded one. The lines' levels are
    /// non-decreasing (the compile's), so it is the level's lowest place; none for a level
    /// without a line (SoD: line `n` for level `n`).
    // stub: TWN-STUB-28 (a level of several lines read by its first)
    #[must_use]
    pub fn first_line(&self, level: u8) -> Option<(u8, &CreatureLine)> {
        (1..=u8::MAX)
            .zip(&self.creatures)
            .find(|(_, line)| line.level == level)
    }
}

/// A compiled creature line (ADR-0031 point 7; E09 design §169): a faction's creature and its
/// upgrades in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureLine {
    /// The line's level: its base's core level (derived, not hashed).
    pub level: u8,
    /// The creatures by step, one to [`MAX_STEPS`]: `steps[0]` the base, each next one an upgrade
    /// of the one before.
    pub steps: Vec<CreatureTypeId>,
}

impl CreatureLine {
    /// The line's base: its step 0's creature.
    pub fn base(&self) -> CreatureTypeId {
        self.steps[0]
    }

    /// The creature of step `step`, if the line has it.
    pub fn step(&self, step: u8) -> Option<CreatureTypeId> {
        self.steps.get(usize::from(step)).copied()
    }

    /// The step's index of `creature` in the line, if it is one of the line's.
    pub fn step_of(&self, creature: CreatureTypeId) -> Option<u8> {
        self.steps
            .iter()
            .position(|&c| c == creature)
            .and_then(|at| u8::try_from(at).ok())
    }
}

/// A compiled building.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    /// Its key within the record.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Its map editor slot, if any.
    pub slot: Option<u8>,
    /// Its id in the original's tables, if any ([`BuildingDef::original_id`]; unique in the
    /// record).
    pub original_id: Option<u8>,
    /// Every building it replaces, directly or through another (the closure; never itself).
    pub supersedes: BuildingSet,
    /// The building forbidden whenever this one is, if any (never itself, no cycle).
    pub forbidden_with: Option<BuildingId>,
    /// The buildings that, once each is ever built, make this one ever built too (never itself;
    /// empty for none; read over the ever-built set by the setup and, from increment 2,
    /// construction).
    pub auto_with: BuildingSet,
    /// Every building it requires, directly or through another (the closure, as the original's
    /// `building_requirements` 0x697798; never itself; E09 design §24).
    pub requires: BuildingSet,
    /// What it costs, in the core's resource order, each amount at least 1; empty for free.
    pub cost: Vec<(ResourceId, u32)>,
    /// What the rules read of it.
    pub roles: BuildingRoles,
    /// The war machine it sells, an artifact with a `war_machine` creature (TWN-TRD-001).
    pub war_machine: Option<ArtifactTypeId>,
}

/// The town context's immutable compiled ruleset part: the parameters and every faction's town
/// record, its own canonical hash ([`TOWN_RULESET_HASH_VERSION`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownRuleset {
    core_hash: u64,
    params: Option<TownParams>,
    towns: Vec<TownRecord>,
    /// What the week's draw reads, derived from the records (not hashed: the records are).
    week: WeekDraw,
    /// Each record's buildings of role `portal`, where it has some, in faction order (E09 T26b,
    /// [`crate::has_portal`]; derived, not hashed).
    portals: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings of role `pond`, where it has some, in faction order (E09 T68b,
    /// [`crate::has_pond`]: the week's draw tests every town; derived, not hashed).
    ponds: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings of role `lighthouse`, where it has some, in faction order (E09
    /// T68c, [`crate::has_lighthouse`]: the game counts every town's at a build and a capture;
    /// derived, not hashed).
    lighthouses: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings of role `necromancy`, where it has some, in faction order (E09
    /// T69a, [`crate::necromancy_points`]: the Necromancy asks every owned town at a battle's end
    /// and in the computer's estimates; derived, not hashed).
    necromancers: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings of role `owner_morale` or `owner_luck`, where it has some, in
    /// faction order (E09 T83b, [`crate::owner_bonuses`]: every battle hero and every hero's facts
    /// ask its owner's towns; derived, not hashed).
    owners: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings of role `cover`, where it has some, in faction order (E09 T69b,
    /// [`crate::cover_radius`]: the new day asks every town; derived, not hashed).
    covers: Vec<(FactionId, BuildingSet)>,
    /// Each record's buildings the town screen's opening reads, in faction order beside `towns`
    /// (E09 T49a2, [`crate::opening_gives`]; derived, not hashed).
    guilds: Vec<GuildRoles>,
    /// Each record's buildings a market window reads, in faction order beside `towns` (E09
    /// T58a2, [`crate::check_market`], [`crate::marketplaces`]; derived, not hashed).
    markets: Vec<MarketRoles>,
    /// Each record's buildings the services read, in faction order beside `towns` (E09 T59a,
    /// [`crate::check_war_machine`], [`crate::check_boat`]; derived, not hashed).
    services: Vec<ServiceRoles>,
    /// Each record's upgraded dwellings by level, in faction order beside `towns` (E09 T70,
    /// [`crate::town_upgrades`]; derived, not hashed).
    upgrades: Vec<UpgradeRoles>,
    /// The records' tree (E09 design §169, E18's CT-66): their most lines, a line's most steps and
    /// the highest line level, from the records (derived, not hashed: the records are).
    tree: Tree,
    hash: u64,
}

/// The part's tree counts ([`TownRuleset::lines`], [`TownRuleset::steps`],
/// [`TownRuleset::levels`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Tree {
    lines: u8,
    steps: u8,
    levels: u8,
}

impl Tree {
    /// The counts over `towns`' lines (0 each without a record).
    fn of(towns: &[TownRecord]) -> Self {
        let lines = towns.iter().map(|t| t.creatures.len()).max().unwrap_or(0);
        let all = || towns.iter().flat_map(|t| &t.creatures);
        let steps = all().map(|line| line.steps.len()).max().unwrap_or(0);
        Self {
            lines: u8::try_from(lines).unwrap_or(u8::MAX),
            steps: u8::try_from(steps).unwrap_or(u8::MAX),
            levels: all().map(|line| line.level).max().unwrap_or(0),
        }
    }
}

/// Each record's buildings of the role `role` picks, where it has some, in faction order (the
/// part's derived sets: the Portals', E09 T26b; the Ponds', E09 T68b).
fn role_sets(
    towns: &[TownRecord],
    role: impl Fn(&BuildingRoles) -> bool,
) -> Vec<(FactionId, BuildingSet)> {
    towns
        .iter()
        .map(|record| {
            let ids = (0..).map_while(BuildingId::from_index);
            let set = record
                .buildings
                .iter()
                .zip(ids)
                .filter(|(b, _)| role(&b.roles))
                .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id));
            (record.faction, set)
        })
        .filter(|(_, set)| !set.is_empty())
        .collect()
}

/// The set of `faction` among `sets` ([`role_sets`]); none for a faction without one.
fn set_of(sets: &[(FactionId, BuildingSet)], faction: FactionId) -> BuildingSet {
    sets.iter()
        .find_map(|&(f, set)| (f == faction).then_some(set))
        .unwrap_or(BuildingSet::EMPTY)
}

/// A record's buildings of the roles a town screen's opening reads (E09 T49a2,
/// [`crate::opening_gives`]; derived from the record when the part is built, so that the legal
/// listing's test of an opening walks no town's buildings: `bench-check`'s `legal-towns-36`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct GuildRoles {
    /// Of role `guild`.
    pub(crate) guild: BuildingSet,
    /// Of role `mana_vortex`.
    pub(crate) vortex: BuildingSet,
    /// Of role `aurora`.
    pub(crate) aurora: BuildingSet,
    /// Of role `library`.
    pub(crate) library: BuildingSet,
    /// Of role `stables` (E09 T67a, TWN-STB-001: the visit's second branch).
    pub(crate) stables: BuildingSet,
    /// Of a visit role, `visit_primary` or `visit_experience` (E09 T67a, TWN-ONC-001: the
    /// building visited once; at most one, TWN-HBL-001).
    pub(crate) once: BuildingSet,
    /// Those that supersede one of `guild`, `vortex`, `stables` or `once`: of a town's buildings
    /// only these can make such a building not stand.
    pub(crate) superseding: BuildingSet,
}

impl GuildRoles {
    /// The roles of `record`'s buildings.
    fn of(record: &TownRecord) -> Self {
        let ids = (0..).map_while(BuildingId::from_index);
        let mut roles =
            record
                .buildings
                .iter()
                .zip(ids)
                .fold(Self::default(), |mut roles, (b, id)| {
                    let add = |set: &mut BuildingSet, role: bool| {
                        if role {
                            *set = set.with(id);
                        }
                    };
                    add(&mut roles.guild, b.roles.guild.is_some());
                    add(&mut roles.vortex, b.roles.mana_vortex);
                    add(&mut roles.aurora, b.roles.aurora);
                    add(&mut roles.library, b.roles.library);
                    add(&mut roles.stables, b.roles.stables);
                    add(&mut roles.once, b.roles.visited_once());
                    roles
                });
        let read = (roles.guild.union(roles.vortex))
            .union(roles.stables)
            .union(roles.once);
        let ids = (0..).map_while(BuildingId::from_index);
        roles.superseding = record
            .buildings
            .iter()
            .zip(ids)
            .filter(|(b, _)| b.supersedes.intersects(read))
            .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id));
        roles
    }
}

/// A record's buildings of the roles a town's market window reads (E09 T58a2,
/// [`crate::check_market`], [`crate::marketplaces`]; derived from the record when the part is
/// built, so that the legal listing's test of a window walks no town's buildings: `bench-check`'s
/// `legal-towns-36`, as [`GuildRoles`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct MarketRoles {
    /// Of role `marketplace`.
    pub(crate) marketplace: BuildingSet,
    /// Of role `artifact_merchants`.
    pub(crate) merchants: BuildingSet,
    /// Of role `freelancers`.
    pub(crate) freelancers: BuildingSet,
    /// Those that supersede one of the three: of a town's buildings only these can make such a
    /// building not stand.
    pub(crate) superseding: BuildingSet,
}

impl MarketRoles {
    /// The roles of `record`'s buildings.
    fn of(record: &TownRecord) -> Self {
        let ids = (0..).map_while(BuildingId::from_index);
        let mut roles =
            record
                .buildings
                .iter()
                .zip(ids)
                .fold(Self::default(), |mut roles, (b, id)| {
                    let add = |set: &mut BuildingSet, role: bool| {
                        if role {
                            *set = set.with(id);
                        }
                    };
                    add(&mut roles.marketplace, b.roles.marketplace);
                    add(&mut roles.merchants, b.roles.artifact_merchants);
                    add(&mut roles.freelancers, b.roles.freelancers);
                    roles
                });
        let read = roles.any();
        let ids = (0..).map_while(BuildingId::from_index);
        roles.superseding = record
            .buildings
            .iter()
            .zip(ids)
            .filter(|(b, _)| b.supersedes.intersects(read))
            .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id));
        roles
    }

    /// The buildings of the three roles.
    pub(crate) const fn any(&self) -> BuildingSet {
        self.marketplace
            .union(self.merchants)
            .union(self.freelancers)
    }
}

/// A record's buildings the services read (E09 T59a, [`crate::check_war_machine`],
/// [`crate::check_boat`]; since E09 T59b1 [`crate::check_university`], since E09 T59b2
/// [`crate::check_transformer`]; derived from the record when the part is built, so that the legal
/// listing's tests walk no town's buildings: `bench-check`'s `legal-towns-36`, as
/// [`MarketRoles`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ServiceRoles {
    /// Those that sell a war machine (a `war_machine`: the Blacksmith, the Ballista Yard).
    pub(crate) smiths: BuildingSet,
    /// Of role `shipyard`.
    pub(crate) shipyard: BuildingSet,
    /// Of role `university` (E09 T59b1).
    pub(crate) university: BuildingSet,
    /// Of role `transformer` (E09 T59b2).
    pub(crate) transformer: BuildingSet,
    /// Of role `castle_gate` (E09 T79a).
    pub(crate) castle_gate: BuildingSet,
    /// Those that supersede one of the others: of a town's buildings only these can make such a
    /// building not stand.
    pub(crate) superseding: BuildingSet,
}

impl ServiceRoles {
    /// The roles of `record`'s buildings.
    fn of(record: &TownRecord) -> Self {
        let ids = (0..).map_while(BuildingId::from_index);
        let mut roles =
            record
                .buildings
                .iter()
                .zip(ids)
                .fold(Self::default(), |mut roles, (b, id)| {
                    let add = |set: &mut BuildingSet, role: bool| {
                        if role {
                            *set = set.with(id);
                        }
                    };
                    add(&mut roles.smiths, b.war_machine.is_some());
                    add(&mut roles.shipyard, b.roles.shipyard);
                    add(&mut roles.university, b.roles.university);
                    add(&mut roles.transformer, b.roles.transformer);
                    add(&mut roles.castle_gate, b.roles.castle_gate);
                    roles
                });
        let read = roles.read();
        let ids = (0..).map_while(BuildingId::from_index);
        roles.superseding = record
            .buildings
            .iter()
            .zip(ids)
            .filter(|(b, _)| b.supersedes.intersects(read))
            .fold(BuildingSet::EMPTY, |set, (_, id)| set.with(id));
        roles
    }

    /// The buildings of the roles the services read.
    pub(crate) const fn read(&self) -> BuildingSet {
        self.smiths
            .union(self.shipyard)
            .union(self.university)
            .union(self.transformer)
            .union(self.castle_gate)
    }
}

/// A record's dwellings past step 0 (TWN-UPG-001; E09 T70, [`crate::town_upgrades`]: the
/// original's test of the upgraded dwelling `37 + L` in the ever-built set, survey
/// `E09-hero-buildings.md` §8.2; by line and step since E09 T91d2, §169), derived from the record
/// when the part is built, so that the legal listing's test of a town walks none of its buildings
/// (`bench-check`'s `legal-towns-36`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UpgradeRoles {
    /// Each building's bit in [`crate::TownUpgrades`]' steps by its index: a dwelling past step 0
    /// of line `at + 1` and step `s` at `4 at + s` (a line's four bits, `upgrade::LINE_BITS`);
    /// 0 for a building not in `any`.
    pub(crate) bits: [u8; MAX_BUILDINGS],
    /// The buildings of role `dwelling` past step 0: a town that ever built none of them upgrades
    /// nothing.
    pub(crate) any: BuildingSet,
}

impl UpgradeRoles {
    /// The dwellings past step 0 of `record`'s buildings in a part of `tree`'s lines and steps; a
    /// line or step past the part's, or a line past a `u64`'s sixteen of four bits, is none's (the
    /// compile keeps a dwelling's line and step within the record's).
    fn of(record: &TownRecord, tree: Tree) -> Self {
        let ids = (0..).map_while(BuildingId::from_index);
        let bit = |line: u8, step: u8| {
            let at = line
                .checked_sub(1)
                .filter(|&at| at < tree.lines && step < tree.steps)?;
            let bit = u32::from(at) * crate::upgrade::LINE_BITS + u32::from(step);
            u8::try_from(bit).ok().filter(|&b| u32::from(b) < u64::BITS)
        };
        let none = Self {
            bits: [0; MAX_BUILDINGS],
            any: BuildingSet::EMPTY,
        };
        record
            .buildings
            .iter()
            .zip(ids)
            .filter_map(|(b, id)| {
                let d = b.roles.dwelling.filter(|d| d.step != 0)?;
                bit(d.line, d.step).map(|bit| (id, bit))
            })
            .fold(none, |mut roles, (id, bit)| {
                roles.bits[id.index()] = bit;
                roles.any = roles.any.with(id);
                roles
            })
    }
}

/// What the week's draw reads (TWN-GRO-002, E09 T26a2; [`crate::draw_week`]), derived from the
/// records when the part is built, so that a week's draw walks neither the records nor a town's
/// buildings (`bench-check`: both every week cost `day-start-builds-36` +8.7 %).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct WeekDraw {
    /// The creatures a creature's week may name ([`crate::week_creatures`]): every record's, then
    /// the records' with `roe` alone.
    pub(crate) creatures: [Vec<CreatureTypeId>; 2],
    /// Each record's building of role `week_of` (at most one, the compile's check), with its
    /// faction and its line (from 1), in faction order.
    pub(crate) buildings: Vec<(FactionId, BuildingId, u8)>,
}

impl WeekDraw {
    /// The draw's inputs of `towns`.
    fn of(towns: &[TownRecord]) -> Self {
        let creatures = |roe: bool| {
            towns
                .iter()
                .filter(|record| !roe || record.roe)
                .flat_map(|record| &record.creatures)
                .flat_map(|line| line.steps.iter().copied())
                .collect()
        };
        let buildings = towns
            .iter()
            .filter_map(|record| {
                let ids = (0..).map_while(BuildingId::from_index);
                record
                    .buildings
                    .iter()
                    .zip(ids)
                    .find_map(|(b, id)| Some((record.faction, id, b.roles.week_of?)))
            })
            .collect();
        Self {
            creatures: [creatures(false), creatures(true)],
            buildings,
        }
    }
}

impl TownRuleset {
    /// The part without towns on `core` (what packs without a `towns.toml` compile to; an
    /// encounter's game, which has no towns).
    pub fn empty(core: &Ruleset) -> Self {
        Self::new(core, None, Vec::new())
    }

    /// Compiles one town pack per pack of `core`, in the core's load order.
    ///
    /// # Errors
    ///
    /// A [`TownCompileError`] for the first check that fails (E09 increment 1's design note §2).
    pub fn compile(core: &Ruleset, packs: &[TownPack]) -> Result<Self, TownCompileError> {
        let (params, towns) = compile::compile(core, packs)?;
        Ok(Self::new(core, params, towns))
    }

    /// The part of `params` and `towns` (in faction order) on `core`, hashed; the derivations'
    /// tests build theirs so (`crate::fixture`).
    pub(crate) fn new(core: &Ruleset, params: Option<TownParams>, towns: Vec<TownRecord>) -> Self {
        let tree = Tree::of(&towns);
        let mut part = Self {
            core_hash: core.content_hash(),
            params,
            week: WeekDraw::of(&towns),
            portals: role_sets(&towns, |r| r.portal),
            ponds: role_sets(&towns, |r| r.pond),
            lighthouses: role_sets(&towns, |r| r.lighthouse),
            necromancers: role_sets(&towns, |r| r.necromancy.is_some()),
            owners: role_sets(&towns, |r| {
                r.owner_morale.is_some() || r.owner_luck.is_some()
            }),
            covers: role_sets(&towns, |r| r.cover.is_some()),
            guilds: towns.iter().map(GuildRoles::of).collect(),
            markets: towns.iter().map(MarketRoles::of).collect(),
            services: towns.iter().map(ServiceRoles::of).collect(),
            upgrades: towns.iter().map(|t| UpgradeRoles::of(t, tree)).collect(),
            tree,
            towns,
            hash: 0,
        };
        part.hash = hash_of(&part);
        part
    }

    /// The most creature lines of a record (E09 design §169, E18's CT-66; SoD's 7): 0 without a
    /// record.
    pub const fn lines(&self) -> u8 {
        self.tree.lines
    }

    /// The most steps of a record's creature line (E09 design §169; SoD's 2: a base and its
    /// upgrade): 0 without a record.
    pub const fn steps(&self) -> u8 {
        self.tree.steps
    }

    /// The highest level of a record's creature line (E09 design §169; SoD's 7): 0 without a
    /// record.
    pub const fn levels(&self) -> u8 {
        self.tree.levels
    }

    /// The creature indexes of a town (E09 design §169, E18's CT-66): [`Self::lines`] ×
    /// [`Self::steps`] (SoD's 14), at most [`MAX_CREATURE_INDEXES`]; 0 without a record.
    pub fn indexes(&self) -> usize {
        usize::from(self.tree.lines) * usize::from(self.tree.steps)
    }

    /// The creature index of `line` (from 1) and `step` (from 0): `line − 1 + lines × step` (SoD's
    /// 0 to 13: `level − 1`, `+ 7` for the upgrade); none for line 0, a line past [`Self::lines`]
    /// or a step from [`Self::steps`].
    pub fn index_of(&self, line: u8, step: u8) -> Option<usize> {
        let at = line.checked_sub(1).filter(|&at| at < self.tree.lines)?;
        (step < self.tree.steps)
            .then(|| usize::from(at) + usize::from(self.tree.lines) * usize::from(step))
    }

    /// The line (from 1) and step (from 0) of creature index `index` ([`Self::index_of`]'s
    /// inverse); none from [`Self::indexes`].
    pub fn line_step(&self, index: usize) -> Option<(u8, u8)> {
        let lines = usize::from(self.tree.lines);
        (index < self.indexes()).then(|| {
            let (at, step) = (index % lines, index / lines);
            // Both below the tree's `u8` counts.
            (
                u8::try_from(at + 1).unwrap_or(u8::MAX),
                u8::try_from(step).unwrap_or(u8::MAX),
            )
        })
    }

    /// The creature of `record` at creature index `index` (E09 design §169; [`Self::line_step`]):
    /// the line's step; none past [`Self::indexes`], for a line the record lacks or a step its
    /// line lacks.
    pub fn index_creature(&self, record: &TownRecord, index: usize) -> Option<CreatureTypeId> {
        let (line, step) = self.line_step(index)?;
        let line = record.creatures.get(usize::from(line) - 1);
        line.and_then(|line| line.step(step))
    }

    /// The content hash of the core ruleset this part was compiled on; a game bundles the part
    /// only with that ruleset.
    pub const fn core_hash(&self) -> u64 {
        self.core_hash
    }

    /// Canonical hash of the compiled part (recorded in replays beside the core's).
    pub const fn content_hash(&self) -> u64 {
        self.hash
    }

    /// The parameters: present whenever a town record is.
    pub const fn params(&self) -> Option<&TownParams> {
        self.params.as_ref()
    }

    /// The town records, in the core's faction order (the factions a random town may take,
    /// ADR-0028 point 7).
    pub fn towns(&self) -> &[TownRecord] {
        &self.towns
    }

    /// What the week's draw reads (E09 T26a2).
    pub(crate) const fn week_draw(&self) -> &WeekDraw {
        &self.week
    }

    /// The buildings of role `portal` of `faction`'s record (E09 T26b); none for a record without
    /// one or a faction without a record.
    pub(crate) fn portals(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.portals, faction)
    }

    /// The buildings of role `pond` of `faction`'s record (E09 T68b); none for a record without
    /// one or a faction without a record.
    pub(crate) fn ponds(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.ponds, faction)
    }

    /// The buildings of role `lighthouse` of `faction`'s record (E09 T68c); none for a record
    /// without one or a faction without a record.
    pub(crate) fn lighthouses(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.lighthouses, faction)
    }

    /// The buildings of role `necromancy` of `faction`'s record (E09 T69a); none for a record
    /// without one or a faction without a record.
    pub(crate) fn necromancers(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.necromancers, faction)
    }

    /// The buildings of role `owner_morale` or `owner_luck` of `faction`'s record (E09 T83b); none
    /// for a record without one or a faction without a record.
    pub(crate) fn owners(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.owners, faction)
    }

    /// The buildings of role `cover` of `faction`'s record (E09 T69b); none for a record without
    /// one or a faction without a record.
    pub(crate) fn covers(&self, faction: FactionId) -> BuildingSet {
        set_of(&self.covers, faction)
    }

    /// The town record of `faction` with its buildings' roles an opening reads (E09 T49a2), if
    /// it has one.
    pub(crate) fn town_with_guild_roles(
        &self,
        faction: FactionId,
    ) -> Option<(&TownRecord, GuildRoles)> {
        let at = self.record_index(faction)?;
        Some((&self.towns[at], self.guilds[at]))
    }

    /// The town record of `faction` with its buildings' roles a market window reads (E09
    /// T58a2), if it has one.
    pub(crate) fn town_with_market_roles(
        &self,
        faction: FactionId,
    ) -> Option<(&TownRecord, MarketRoles)> {
        let at = self.record_index(faction)?;
        Some((&self.towns[at], self.markets[at]))
    }

    /// The town record of `faction` with its dwellings past step 0 (E09 T70, T91d2), if it has
    /// one.
    pub(crate) fn town_with_upgrade_roles(
        &self,
        faction: FactionId,
    ) -> Option<(&TownRecord, &UpgradeRoles)> {
        let at = self.record_index(faction)?;
        Some((&self.towns[at], &self.upgrades[at]))
    }

    /// The town record of `faction` with its buildings' roles the services read and its
    /// dwellings past step 0 (E09 T70: the legal listing's one lookup of a town's record), if it
    /// has one.
    #[inline]
    pub(crate) fn town_with_offer_roles(
        &self,
        faction: FactionId,
    ) -> Option<(&TownRecord, ServiceRoles, &UpgradeRoles)> {
        let at = self.record_index(faction)?;
        Some((&self.towns[at], self.services[at], &self.upgrades[at]))
    }

    /// The town record of `faction` with its buildings' roles the services read (E09 T59a), if
    /// it has one.
    pub(crate) fn town_with_service_roles(
        &self,
        faction: FactionId,
    ) -> Option<(&TownRecord, ServiceRoles)> {
        let at = self.record_index(faction)?;
        Some((&self.towns[at], self.services[at]))
    }

    /// The town record of `faction`, if it has one.
    pub fn town(&self, faction: FactionId) -> Option<&TownRecord> {
        self.record_index(faction).map(|at| &self.towns[at])
    }

    /// The place of `faction`'s record among the records, in faction order: its faction's index
    /// when every faction before it has one (the original packs' nine), else by a search (E09
    /// T58a2: the legal listing reads a record per owned town, `bench-check`'s `legal-towns-36`).
    fn record_index(&self, faction: FactionId) -> Option<usize> {
        let at = faction.index();
        if self.towns.get(at).is_some_and(|t| t.faction == faction) {
            return Some(at);
        }
        self.towns
            .binary_search_by_key(&faction, |t| t.faction)
            .ok()
    }
}

/// A moat's code in the hash.
fn moat_code(moat: Moat) -> u8 {
    match moat {
        Moat::Absent => 0,
        Moat::Harmless => 1,
        Moat::Damaging => 2,
    }
}

/// An optional value: 0 for none, else 1 and the value.
fn hash_option<T>(h: &mut StateHasher, value: Option<T>, write: impl FnOnce(&mut StateHasher, T)) {
    match value {
        None => h.write_u8(0),
        Some(v) => {
            h.write_u8(1);
            write(h, v);
        }
    }
}

impl CanonicalHash for TownRuleset {
    /// Encoding v14 (E09 T88; v13, E31 T5h's, without the Castle Gate's computer points and the
    /// records' names; v12, E09 T77a's, without the pieces' covered tiles; v11, T66's,
    /// without the puzzle's parameters, the records' puzzles
    /// and the roles `castle_gate`, `owner_morale` and `owner_luck`; v10, T56's, without the Mystic Pond's parameters, a building's
    /// original id and the roles `visit_primary`, `visit_experience`, `stables`, `lighthouse`,
    /// `treasury`, `pond`, `cover` and `necromancy`; v9, T46's, without the trades' parameters, the roles
    /// `marketplace`, `artifact_merchants`, `freelancers`, `university` and `transformer` and a
    /// building's war machine; v8, T39b1's, without the mage guild's slots, the spell book's price,
    /// the Vortex's factor, the records' guild weights and the roles `guild`, `library`, `aurora`
    /// and `mana_vortex`; v7, T36's, without the Thieves' Guild's resource rows; v6, T28a's,
    /// without the hire's price and the records' tavern weights; v5, T25a's, without the most heroes on the map; v4, T16a's, without the roles `horde`,
    /// `portal`, `week_of`, a record's `roe` and the week's and garrison week's parameters; v3, T8c2's, without the
    /// requirements, the costs and the role `shipyard`; v2, T5b2a's, without Visions; v1, T5a1's
    /// first, without the automatic set): version; the parameters (0 for none, else 1, the gold
    /// resource's handle, the four hall amounts, the Grail's, the reveal radius, the level-2
    /// dwelling chance, the four garrison rows' chance and bounds, the demoted Capitol's key,
    /// Visions' factor and least radius, its creatures as their number and handles, the week's
    /// creature chance and bonus, the garrison week's two odds, its denominator, its weights as
    /// their number and values, its weeks and its upgrade chance, the most heroes on the map, the
    /// hire's price (length, each resource handle and amount), the Thieves' Guild's three resource
    /// rows (each its length and resource handles), the guild's five slot counts, the spell
    /// book's price (length, each resource handle and amount), the Vortex's factor, the merchants'
    /// stock (length, each class's place in [`ArtifactClass::ALL`]), the boat's price (length,
    /// each resource handle and amount), the boat's type, the University's skills (length, each
    /// handle), its price (length, each resource handle and amount), the Transformer's two
    /// targets' handles and its dragons (length, each handle), the Pond's resources (length, each
    /// handle) and its amount's least and most, the puzzle's pieces, tile, view's width and height
    /// and the Grail's column and row, the Castle Gate's computer points); the records
    /// in faction order as
    /// their number and each one's faction handle, moat (0 absent, 1 harmless, 2 damaging),
    /// natural obstacles, the silo (length, each resource handle and amount), the creature lines
    /// (length, each line's base handle, its upgrades' count as a byte and each upgrade's handle:
    /// since E09 T91b, the bytes of the base and the upgrade as an option for SoD's lines of one
    /// or two steps), the buildings (length, each key,
    /// name, slot as an option, the original id as an option, the superseded set's bits, the forbidden-with building as an
    /// option, the automatic set's bits (`auto_with`), the required set's bits (the closure), the
    /// cost (length, each resource handle and amount), then the roles: hall and fort as options,
    /// tavern, silo, grail, shipyard, the horde as an option of its line and step (each a byte,
    /// the bytes of v12's level and upgrade flag), portal, `week_of` as an option (a line), the
    /// dwelling as an option of its line and step,
    /// morale, luck, the escape tunnel, the defender's attack, defense, power and mana, the reveal
    /// as 0 none, 1 and the radius, 2 all, the guild level as an option, the library, the aurora,
    /// the Mana Vortex, the Marketplace, the Artifact Merchants, the Freelancer's Guild, the
    /// University, the Transformer, the visit's primary skill as an option of its index and
    /// amount, the visit's experience as an option, the Stables, the Lighthouse, the Treasury's
    /// percent as an option, the Pond, the Cover's radius as an option, the Necromancy's basis
    /// points as an option, the Castle Gate, the owner's morale and luck as options), the war
    /// machine as an option of its handle), `roe`, the demoted Capitol's building, the tavern
    /// weights (length, each weight by class index), the guild weights (length, each weight by
    /// spell index) and the puzzle (the order's length and pieces, the rectangles' length and
    /// each one's left, top, width and height, the covered tiles' length and each piece's masks
    /// as their length and values), the names (length, each text). The
    /// core's hash is not part of it: replays record both.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(TOWN_RULESET_HASH_VERSION);
        hash_option(h, self.params.as_ref(), |h, p| {
            p.gold.hash_into(h);
            p.hall_gold.iter().for_each(|&g| h.write_u32(g));
            h.write_u32(p.grail_gold);
            h.write_u8(p.reveal_radius);
            h.write_u8(p.level_2_dwelling_chance);
            for row in &p.neutral_garrison {
                h.write_u8(row.chance);
                row.count.iter().for_each(|&c| h.write_u16(c));
            }
            p.capitol_demoted_to.as_str().hash_into(h);
            h.write_u8(p.visions_factor);
            h.write_u8(p.visions_min_radius);
            h.write_len(p.visions_creatures.len());
            p.visions_creatures.iter().for_each(|c| c.hash_into(h));
            p.week.creature_chance.iter().for_each(|&n| h.write_u16(n));
            h.write_u16(p.week.creature_bonus);
            let g = &p.garrison_week;
            g.odds.iter().for_each(|&n| h.write_u16(n));
            h.write_u16(g.out_of);
            h.write_len(g.weights.len());
            g.weights.iter().for_each(|&w| h.write_u8(w));
            h.write_u8(g.weeks);
            h.write_u8(g.upgrade);
            h.write_u8(p.most_heroes);
            h.write_len(p.hire_price.len());
            for &(resource, amount) in &p.hire_price {
                resource.hash_into(h);
                h.write_u32(amount);
            }
            for row in &p.guild_resources {
                h.write_len(row.len());
                row.iter().for_each(|resource| resource.hash_into(h));
            }
            p.guild_slots.iter().for_each(|&n| h.write_u8(n));
            h.write_len(p.spell_book_price.len());
            for &(resource, amount) in &p.spell_book_price {
                resource.hash_into(h);
                h.write_u32(amount);
            }
            h.write_u8(p.vortex_factor);
            h.write_len(p.merchants_stock.len());
            p.merchants_stock.iter().for_each(|&c| h.write_u8(c as u8));
            h.write_len(p.boat_price.len());
            for &(resource, amount) in &p.boat_price {
                resource.hash_into(h);
                h.write_u32(amount);
            }
            h.write_u8(p.boat_type);
            h.write_len(p.university_skills.len());
            p.university_skills.iter().for_each(|s| s.hash_into(h));
            h.write_len(p.university_price.len());
            for &(resource, amount) in &p.university_price {
                resource.hash_into(h);
                h.write_u32(amount);
            }
            p.transformer_into.hash_into(h);
            p.transformer_dragons_into.hash_into(h);
            h.write_len(p.transformer_dragons.len());
            p.transformer_dragons.iter().for_each(|c| c.hash_into(h));
            h.write_len(p.pond_resources.len());
            p.pond_resources.iter().for_each(|r| r.hash_into(h));
            p.pond_amount.iter().for_each(|&n| h.write_u8(n));
            let z = &p.puzzle;
            h.write_u8(z.pieces);
            h.write_u16(z.tile);
            z.view.iter().for_each(|&n| h.write_u16(n));
            z.grail.iter().for_each(|&n| h.write_u8(n));
            h.write_u32(p.castle_gate_computer_points);
        });
        h.write_len(self.towns.len());
        for t in &self.towns {
            t.faction.hash_into(h);
            h.write_u8(moat_code(t.moat));
            h.write_bool(t.siege_obstacles);
            h.write_len(t.silo.len());
            for &(resource, amount) in &t.silo {
                resource.hash_into(h);
                h.write_u32(amount);
            }
            h.write_len(t.creatures.len());
            // v12's bytes since E09 T91b (decision 330): a line of one or two steps is the base and
            // the upgrade as an option was; a longer line (E09 T91d2) its further steps after.
            for line in &t.creatures {
                line.base().hash_into(h);
                let upgrades = line.steps.len() - 1;
                h.write_u8(u8::try_from(upgrades).unwrap_or(u8::MAX));
                line.steps[1..].iter().for_each(|c| c.hash_into(h));
            }
            h.write_len(t.buildings.len());
            for b in &t.buildings {
                b.key.as_str().hash_into(h);
                b.name.as_str().hash_into(h);
                hash_option(h, b.slot, StateHasher::write_u8);
                hash_option(h, b.original_id, StateHasher::write_u8);
                h.write_u64(b.supersedes.bits());
                hash_option(h, b.forbidden_with, |h, w| h.write_u8(w.raw()));
                h.write_u64(b.auto_with.bits());
                h.write_u64(b.requires.bits());
                h.write_len(b.cost.len());
                for &(resource, amount) in &b.cost {
                    resource.hash_into(h);
                    h.write_u32(amount);
                }
                hash_roles(h, &b.roles);
                hash_option(h, b.war_machine, |h, a| a.hash_into(h));
            }
            h.write_bool(t.roe);
            h.write_u8(t.capitol_demoted_to.raw());
            h.write_len(t.tavern.len());
            t.tavern.iter().for_each(|&w| h.write_u8(w));
            h.write_len(t.guild.len());
            t.guild.iter().for_each(|&w| h.write_u16(w));
            h.write_len(t.puzzle.order.len());
            t.puzzle.order.iter().for_each(|&p| h.write_u8(p));
            h.write_len(t.puzzle.pieces.len());
            for r in &t.puzzle.pieces {
                [r.x, r.y, r.width, r.height]
                    .iter()
                    .for_each(|&n| h.write_u16(n));
            }
            h.write_len(t.puzzle.covers.len());
            for masks in &t.puzzle.covers {
                h.write_len(masks.len());
                masks.iter().for_each(|&m| h.write_u64(m));
            }
            h.write_len(t.names.len());
            t.names.iter().for_each(|n| n.as_str().hash_into(h));
        }
    }
}

/// A building's roles in the hash.
fn hash_roles(h: &mut StateHasher, r: &BuildingRoles) {
    hash_option(h, r.hall, StateHasher::write_u8);
    hash_option(h, r.fort, StateHasher::write_u8);
    h.write_bool(r.tavern);
    h.write_bool(r.silo);
    h.write_bool(r.grail);
    h.write_bool(r.shipyard);
    hash_option(h, r.horde, |h, d| {
        h.write_u8(d.line);
        h.write_u8(d.step);
    });
    h.write_bool(r.portal);
    hash_option(h, r.week_of, StateHasher::write_u8);
    hash_option(h, r.dwelling, |h, d| {
        h.write_u8(d.line);
        h.write_u8(d.step);
    });
    h.write_i32(i32::from(r.morale));
    h.write_i32(i32::from(r.luck));
    h.write_bool(r.escape_tunnel);
    h.write_u8(r.defender.attack);
    h.write_u8(r.defender.defense);
    h.write_u8(r.defender.power);
    h.write_u16(r.defender.mana);
    match r.reveal {
        None => h.write_u8(0),
        Some(Reveal::Radius(radius)) => {
            h.write_u8(1);
            h.write_u8(radius);
        }
        Some(Reveal::All) => h.write_u8(2),
    }
    hash_option(h, r.guild, StateHasher::write_u8);
    h.write_bool(r.library);
    h.write_bool(r.aurora);
    h.write_bool(r.mana_vortex);
    h.write_bool(r.marketplace);
    h.write_bool(r.artifact_merchants);
    h.write_bool(r.freelancers);
    h.write_bool(r.university);
    h.write_bool(r.transformer);
    hash_option(h, r.visit_primary, |h, v| {
        h.write_u8(v.skill as u8);
        h.write_u8(v.amount);
    });
    hash_option(h, r.visit_experience, StateHasher::write_u32);
    h.write_bool(r.stables);
    h.write_bool(r.lighthouse);
    hash_option(h, r.treasury, StateHasher::write_u8);
    h.write_bool(r.pond);
    hash_option(h, r.cover, StateHasher::write_u8);
    hash_option(h, r.necromancy, StateHasher::write_u16);
    h.write_bool(r.castle_gate);
    hash_option(h, r.owner_morale, StateHasher::write_u8);
    hash_option(h, r.owner_luck, StateHasher::write_u8);
}

#[cfg(test)]
mod tests;
