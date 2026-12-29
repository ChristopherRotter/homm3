//! Adapter: parses the packs' `towns.toml` files (one pack file per context, ADR-0006's E08
//! amendment) into the town context's definitions, which `h3-towns` compiles into its ruleset part
//! (ADR-0028 point 5): [`compile`] over the enabled packs' files in dependency order onto a
//! compiled core, overrides as ADR-0006's; a pack folder without the file reads as an empty one
//! (`packs/README.md`). The base pack holds the eight factions' town records, the AB pack
//! Conflux's, the SoD pack its overrides (harvested by `h3-harvest` since E09 T5b2b2:
//! [`ORIGINAL_PACKS`]). Parsing is strict like
//! `h3-pack`'s (unknown fields are errors, numbers must fit their types), and the compiler
//! validates everything again (E09 increment 1's design note §2).
//!
//! # Format (E09 T5a1; the requirements, costs and role `shipyard` since E09 T16a; the roles
//! `horde`, `portal`, `week_of`, a record's `roe` and the growth's parameters since E09 T25a;
//! the hire's price and the tavern weights since E09 T36; the guild weights, the roles `guild`,
//! `library`, `aurora`, `mana_vortex` and the guild's parameters since E09 T46; the trades' roles,
//! a building's `war_machine`, the trades' parameters and `[town_transformer]` since E09 T56;
//! increment 7's roles, a building's `original_id` and the Mystic Pond's parameters since E09 T66;
//! the roles `castle_gate`, `owner_morale` and `owner_luck`, the records' puzzles and the puzzle's
//! parameters since E09 T77a; the puzzles' covered tiles since E31 T5h; the records' names and
//! the Castle Gate's computer points since E09 T88)
//!
//! ```toml
//! [town_params]                    # exactly one enabled pack gives them when any pack has a
//!                                  # town record
//! gold = "gold"                    # the core resource the halls and the Grail pay
//! hall_gold = [500, 1000, 2000, 4000] # a day by the highest standing hall, 1 to 4 (TWN-INC-001)
//! grail_gold = 5000                # a day more with a `grail` building ever built
//! reveal_radius = 5                # the start's and a capture's reveal (TWN-CAP-001)
//! level_2_dwelling_chance = 30     # in 100: an owned standard town with a Fort (TWN-SET-003)
//! neutral_garrison = [             # TWN-SET-004: levels 1 to 4, a chance in 100 and the
//!   { chance = 33, count = [8, 15] }, { chance = 33, count = [5, 7] }, # count's bounds,
//!   { chance = 20, count = [3, 5] },  { chance = 13, count = [1, 3] } ] # 1 <= least <= most
//! capitol_demoted_to = "city_hall" # TWN-CAP-002: the key of a hall-3 building of every record
//! week_creature_chance = [1, 4]    # TWN-GRO-002 (E09 T25a): a week of a creature with this
//!                                  # chance, 1 <= numerator <= denominator
//! week_creature_bonus = 5          # TWN-GRO-003: what its creature's dwellings grow more
//! garrison_week = { odds = [40, 80], out_of = 101, weights = [2, 3, 4, 5, 4, 3], weeks = 8,
//!   upgrade = 5 }                  # TWN-GRO-006: a neutral town's stack a week with odds[0]
//!                                  # (no standing fort level) or odds[1] in out_of (>= 1, each
//!                                  # odds at most it); one to seven level weights; the weeks
//!                                  # counted; the upgrade's chance in 100
//! most_heroes = 8                  # TWN-ROW-003 (E09 T28a): a garrison hero comes out only
//!                                  # while its owner has fewer heroes on the map (>= 1)
//! hire_price = { gold = 2500 }     # TWN-TAV-003 (E09 T36): a hero's price at a tavern, each
//!                                  # resource >= 1, empty for free
//! guild_resources = [["gold"], ["wood", "ore"], ["mercury", "sulfur", "crystal", "gems"]]
//!                                  # TWN-TAV-008 (E09 T39b1): the resources the Thieves'
//!                                  # Guild's rows 2 to 4 sum, each in at most one row
//! guild_slots = [5, 4, 3, 2, 1]    # TWN-GLD-001 (E09 T46): the mage guild's slots by spell
//!                                  # level 1 to 5, each 1 to 5 (the draw's spare is one more)
//! spell_book_price = { gold = 500 } # TWN-GLD-001: the spell book's price at a guild, each
//!                                  # resource >= 1, empty for free
//! vortex_factor = 2                # TWN-GLD-001: the Mana Vortex's factor of a hero's maximum
//!                                  # spell points, 1 to 10
//! merchants_stock = ["treasure", "treasure", "treasure", "minor", "minor", "minor", "major"]
//!                                  # TWN-TRD-001 (E09 T56): the Artifact Merchants' stock, an
//!                                  # artifact class an entry, at most 8, none `special`
//! boat_price = { gold = 1000, wood = 10 } # TWN-TRD-001: a boat at a town's Shipyard, each
//!                                  # resource >= 1, empty for free
//! boat_type = 1                    # TWN-TRD-001: its type (appearance only, as a map Shipyard's)
//! university_skills = ["fire_magic", "air_magic", "water_magic", "earth_magic"]
//!                                  # TWN-TRD-001: a University's core skills in its slots'
//!                                  # order, at least one, each once
//! university_price = { gold = 2000 } # TWN-TRD-001: each skill's price, each resource >= 1,
//!                                  # empty for free
//! transformer_into = "skeleton"    # TWN-TRD-001: what the Skeleton Transformer makes of a core
//! transformer_dragons_into = "bone_dragon" # creature, and of the packs' `[town_transformer]`
//!                                  # dragons
//! pond_resources = ["mercury", "sulfur", "crystal", "gems"] # TWN-HBL-001 (E09 T66): what a
//!                                  # `pond` building draws from, in draw order, at least one,
//!                                  # each once
//! pond_amount = [1, 4]             # TWN-HBL-001: its amount's bounds, 1 <= least <= most
//! puzzle = { pieces = 48, tile = 32, view = [592, 544], grail = [9, 8] }
//!                                  # TWN-HBL-002 (E09 T77a): the puzzle map's pieces (1 to 64),
//!                                  # a tile's side and the view's shown width and height (each
//!                                  # >= 1; its tiles those it shows part of: 19 x 17, at most
//!                                  # 64 a side), the Grail's tile in it from its origin, one of
//!                                  # its tiles
//! castle_gate_computer_points = 100 # TWN-CGT-002 (E09 T88): what the original computer's
//!                                  # Castle Gate jump takes of its visitor's movement points
//!
//! [town_transformer]               # optional, in any pack (E09 T56): creatures that become
//! dragons = ["green_dragon", "gold_dragon"] # `transformer_dragons_into` at the Skeleton
//!                                  # Transformer (TWN-TRD-001), of the closure, each named by
//!                                  # one pack
//!
//! [[town]]                         # one per faction with towns, a faction of the closure
//! faction = "castle"
//! moat = "harmless"                # absent | harmless | damaging, from a Citadel (a Tower's
//!                                  # land mines; ADR-0023 point 2)
//! siege_obstacles = false          # optional: natural obstacles in a walled siege (TWN-SIE-005)
//! silo = { wood = 1, ore = 1 }     # optional: the Resource Silo's resources a day, each >= 1
//! creatures = [["pikeman", "halberdier"], ["archer", "marksman"]] # the creature lines from
//!                                  # line 1 (E09 T91b; one to fifteen, `MAX_LINES`), each one
//!                                  # to four creatures: the faction's creature, then each step
//!                                  # an upgrade of the one before; the lines' levels (their
//!                                  # first creatures') non-decreasing, several lines a level
//! roe = false                      # optional (true): its creatures may be a week's on a
//!                                  # Restoration of Erathia map (TWN-GRO-002; Conflux's false)
//! names = ["Castellatus", "Cornerstone"] # optional (E09 T88): TWN-NAM-001, the names an
//!                                  # unnamed town of the faction draws at the build, in order
//!                                  # (Q13: names); none empty, none twice, at most 256
//!   [town.tavern]                  # TWN-TAV-001 (E09 T36): core hero class = its weight in a
//!   knight = 6                     # tavern's draw for a player of the faction (0 to 255, a
//!   cleric = 6                     # class not given 0); each class once, the record's sum
//!                                  # after the overrides above 0
//!   [town.guild]                   # TWN-GLD-001 (E09 T46): core hero spell = its weight in the
//!   magic_arrow = 30               # record's mage guild draw (1 to 10 000, a spell not given
//!   haste = 25                     # 0), each spell once; no creature ability; no sum checked
//!   [town.puzzle]                  # TWN-HBL-002 (E09 T77a): the faction's puzzle
//!   order = [2, 7, 47, 39]         # the piece uncovered at each rank from 0, a permutation of
//!                                  # the parameters' pieces
//!   pieces = [[0, 0, 178, 179], [0, 22, 98, 169]] # by piece: left, top, width, height in the
//!                                  # parameters' unit from the view's top-left, each >= 1 wide
//!                                  # and high and inside the view's tiles
//!   covers = [[0x1, 0x2, 0xC, 0x1C, 0x8], [0, 0x1, 0x3, 0x2, 0x4, 0x4]] # optional (E31 T5h): by
//!                                  # piece, the view's tiles its picture covers (a tile's centre
//!                                  # on a drawn pixel), a mask a row from the view's top, bit c
//!                                  # for column c, the rows past its last left out, at most the
//!                                  # view's rows, no tile past its columns; absent, the tiles
//!                                  # whose centre each rectangle holds
//!   touches = [[0x3, 0x7, 0xE, 0x1C, 0x1C, 0x8], [0x1, 0x3, 0x3, 0x7, 0x6, 0x6, 0x4]]
//!                                  # optional (E24 L8): as `covers`, the view's tiles with any
//!                                  # drawn pixel of the piece on their shown part; absent, the
//!                                  # tiles each rectangle meets. Not in the part's hash (the
//!                                  # session's pictures' alone)
//!   [[town.building]]              # every building of the faction, roles or not; at most 64
//!   key = "town_hall"              # [a-z0-9_]+, unique within the record
//!   name = "Town Hall"             # the name only (Q13)
//!   slot = 1                       # optional: the map editor's slot, 0 to 40, unique
//!   original_id = 11               # optional (E09 T66, AI-Q46): its id in the original's
//!                                  # tables (the executable's 0 to 43), unique in the record
//!   supersedes = ["village_hall"]  # optional: direct; the compiler closes them, no cycle
//!   forbidden_with = "horde_1"     # optional: forbidden whenever that one is (a horde's
//!                                  # upgrade with its horde), no cycle
//!   auto_with = ["horde_1", "upg_dwelling_3"] # optional: built once each of these is ever
//!                                  # built (a horde's upgrade, E09 decision 29), not itself
//!   requires = ["village_hall", "tavern"] # optional: its direct requirements, buildings of the
//!                                  # record in the executable's list order; the compiler
//!                                  # closes them, no cycle, not itself (E09 design §24)
//!   cost = { gold = 2500 }         # optional: core resources, each amount >= 1; absent: free
//!   war_machine = "ballista"       # optional (E09 T56): the war machine it sells, a core
//!                                  # artifact with a `war_machine` creature (TWN-TRD-001), read
//!                                  # standing
//!   hall = 2                       # its roles, each optional (below)
//!
//! [[town_override]]                # ADR-0006: a record a pack of the closure defined; only the
//! faction = "castle"               # listed fields change, the silo as a whole, the tavern
//! moat = "damaging"                # weights class by class (the others keep theirs), in load
//! siege_obstacles = false          # order
//! silo = { wood = 1, ore = 1 }
//! tavern = { planeswalker = 5, elementalist = 5 }
//! creatures = [["seraph"]]         # optional (E09 T91f, E18's CT-75): lines appended after the
//!                                  # record's, as a record's lines (its levels non-decreasing
//!                                  # across the whole record, fifteen lines in all)
//!   [[town_override.building]]     # optional (E09 T91f): buildings appended after the
//!   key = "seraph_portal"          # record's, as a record's, each key new to the record; they
//!   name = "Seraph Portal"         # may name the record's buildings and the appended lines,
//!   requires = ["dwelling_7"]      # and the roles are checked again over the whole record
//!   dwelling = [8, 0]
//!   [[town_override.building_change]] # optional (E34 M2 T2d3): a building the record has, each
//!   key = "dwelling_7"             # once; `name`, `cost` and `requires` (whole lists) replace
//!   cost = { gold = 20000 }        # its own
//! ```
//!
//! A building's roles, each read over one of a town's two sets (E09 increment 1's design note §4,
//! §6): the buildings **standing** (built and not superseded by a built one, the original's +0x150)
//! or the buildings **ever built** (+0x158).
//!
//! | Role | Value | Read over |
//! |---|---|---|
//! | `hall` | 1 Village Hall to 4 Capitol; one building of each level | standing |
//! | `fort` | 1 Fort to 3 Castle; one building of each level | standing |
//! | `tavern = true` | counts for a viewer's Tavern level (TWN-VEW-002) | standing |
//! | `silo = true` | one building: pays the record's `silo` (TWN-INC-002) | standing |
//! | `grail = true` | one building: pays `grail_gold` | ever built |
//! | `shipyard = true` | at most one building: the one that needs water (TWN-SET-011, E09 decision 46) | the setup (from E09 T18a) |
//! | `horde = [line, step]` | a line of the record (from 1) and a step of the line (from 0; SoD's upgraded horde step 1); each once: its creature's `horde_growth` more a week (TWN-GRO-001) | ever built |
//! | `portal = true` | at most one building: the Portal of Summoning (TWN-GRO-007) | standing |
//! | `week_of = line` | at most one building, a line of the record: every week is the line's (TWN-GRO-002; the Inferno's Deity of Fire) | standing |
//! | `dwelling = [line, step]` | a line of the record (from 1) and a step of the line (from 0; SoD's upgraded dwelling step 1); each once, `[1, 0]` and `[2, 0]` present | the standard set's setup (TWN-SET-003) |
//! | `morale = n` | the siege's defender, -3 to 3 (the Brotherhood of the Sword replaces the Tavern) | standing |
//! | `luck = n` | the siege's defender, -3 to 3 (the Fountain of Fortune); at most 8 buildings of a record change morale or luck (a siege names each, E09 T6b) | ever built |
//! | `escape_tunnel = true` | the siege's defender may retreat | ever built |
//! | `defender = { attack, defense, power, mana }` | the defending hero's bonuses, each optional (ADR-0023 point 3) | ever built |
//! | `reveal = n` or `"all"` | a reveal larger than `reveal_radius` (the Lookout Tower, a Grail) | ever built |
//! | `guild = level` | the mage guild of a spell level, 1 to 5; at most one building a level (TWN-GLD-001) | standing (the guild level), ever built (a guild's presence) |
//! | `library = true` | at most one building: one more slot shown a level (the Tower's Library) | ever built |
//! | `aurora = true` | at most one building: the town's Aurora set taught (the Conflux's Aurora Borealis) | ever built |
//! | `mana_vortex = true` | at most one building: the Mana Vortex (the Dungeon's) | standing |
//! | `marketplace = true` | at most one building: the Marketplace, the count's and the market window's (TWN-TRD-001) | standing |
//! | `artifact_merchants = true` | at most one building: the Artifact Merchants' purchase | standing |
//! | `freelancers = true` | at most one building: the Freelancer's Guild's creature sale | standing |
//! | `university = true` | at most one building: the Magic University (`university_skills`) | standing |
//! | `transformer = true` | at most one building: the Skeleton Transformer | standing |
//! | `visit_primary = { skill, amount }` | a visit role (TWN-HBL-001, E09 T66): `attack`, `defense`, `power` or `knowledge`, the amount >= 1, once a hero (the Wall of Knowledge, the Order of Fire, the Hall of Valhalla, the Cage of Warlords; TWN-ONC-001) | standing |
//! | `visit_experience = n` | a visit role: the experience, >= 1, once a hero (the Academy of Battle Scholars); at most one visit role a building and one building with one a record | standing |
//! | `stables = true` | at most one building: the Stables' points once a week (TWN-STB-001) | standing |
//! | `lighthouse = true` | at most one building: the Lighthouse's sea points (TWN-LHT-001) | standing |
//! | `treasury = percent` | at most one building, 1 to 100: of its owner's gold each week (TWN-TRS-001) | ever built |
//! | `pond = true` | at most one building: the Mystic Pond's weekly draw (`pond_resources`, `pond_amount`; TWN-PND-001) | ever built |
//! | `cover = radius` | at most one building, >= 1: the Cover of Darkness's daily hide (TWN-COV-001) | standing |
//! | `necromancy = basis points` | 1 to 10 000, any number of buildings, summed: its owner's Necromancers raise more (the Necromancy Amplifier, the Soul Prison; TWN-NEC-001) | ever built |
//! | `castle_gate = true` | at most one building: the Castle Gate (TWN-HBL-002, E09 T77a; the Inferno's 22) | standing (its source), ever built (a destination) |
//! | `owner_morale = n` | 1 to 3, any number of buildings, the largest read: every hero of the town's owner (the Colossus; not the siege's `morale`) | ever built |
//! | `owner_luck = n` | 1 to 3, as `owner_morale` (the Spirit Guardian; not the siege's `luck`) | ever built |
//!
//! Keys without a pack prefix name an entity of the file's own pack; core references (factions,
//! creatures, resources, hero classes, spells, skills, artifacts) must lie in the pack's dependency closure.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;

use h3_content::{ArtifactClass, ContentKey, KeyError, PackManifest, Ruleset, RulesetSetup};
use h3_pack::PackError;
use h3_towns::{
    BuildingChange, BuildingDef, BuildingRoles, CreatureLineDef, DefenderBonus, Dwelling,
    GarrisonRow, GarrisonWeekParams, Horde, MAX_STEPS, Moat, PrimarySkill, Puzzle, PuzzleParams,
    PuzzlePiece, Reveal, TownCompileError, TownDef, TownOverride, TownPack, TownParamsDef,
    TownPatch, TownRuleset, VisitPrimary, WeekParams,
};
use serde::Deserialize;

/// The synthetic pack's town file (tests).
pub const SYNTHETIC_TOWNS: &str = include_str!("../../../packs/synthetic/towns.toml");
/// The synthetic expansion's town file (tests).
pub const SYNTHETIC_EXT_TOWNS: &str = include_str!("../../../packs/synthetic-ext/towns.toml");
/// The base pack's town file (harvested, E09 T5b2b2): the eight RoE factions' records and the
/// parameters.
pub const BASE_TOWNS: &str = include_str!("../../../packs/base/towns.toml");
/// The AB pack's town file (harvested): Conflux's record.
pub const AB_TOWNS: &str = include_str!("../../../packs/ab/towns.toml");
/// The SoD pack's town file (harvested): the moats as SoD plays them, overrides.
pub const SOD_TOWNS: &str = include_str!("../../../packs/sod/towns.toml");

/// The original packs' `(core.toml, towns.toml)` texts in load order (`base`, `ab`, `sod`), for
/// [`compile`].
pub const ORIGINAL_PACKS: [(&str, &str); 3] = [
    (h3_pack::BASE_CORE, BASE_TOWNS),
    (h3_pack::AB_CORE, AB_TOWNS),
    (h3_pack::SOD_CORE, SOD_TOWNS),
];

/// Errors of this adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TownPackError {
    /// The text is not valid TOML for the expected schema.
    Syntax(String),
    /// A key or id is malformed.
    Key(KeyError),
    /// A line of a town record's `creatures`, or of an override's appended ones, does not hold
    /// one to [`MAX_STEPS`] creatures; the payload is the record's faction as written.
    CreatureLine(String),
    /// A core pack does not parse, or the core packs do not compile.
    Core(PackError),
    /// The town packs do not compile into the town part.
    Compile(TownCompileError),
}

impl fmt::Display for TownPackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(e) => write!(f, "syntax: {e}"),
            Self::Key(e) => write!(f, "{e}"),
            Self::CreatureLine(faction) => write!(
                f,
                "town `{faction}`: a creature line holds one to {MAX_STEPS} creatures"
            ),
            Self::Core(e) => write!(f, "core packs: {e}"),
            Self::Compile(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TownPackError {}

impl From<KeyError> for TownPackError {
    fn from(e: KeyError) -> Self {
        Self::Key(e)
    }
}

impl From<PackError> for TownPackError {
    fn from(e: PackError) -> Self {
        Self::Core(e)
    }
}

impl From<TownCompileError> for TownPackError {
    fn from(e: TownCompileError) -> Self {
        Self::Compile(e)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TownsFile {
    town_params: Option<ParamsDto>,
    town_transformer: Option<TransformerDto>,
    #[serde(default)]
    town: Vec<TownDto>,
    #[serde(default)]
    town_override: Vec<OverrideDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParamsDto {
    gold: String,
    hall_gold: [u32; 4],
    grail_gold: u32,
    reveal_radius: u8,
    level_2_dwelling_chance: u8,
    neutral_garrison: [GarrisonDto; 4],
    capitol_demoted_to: String,
    week_creature_chance: [u16; 2],
    week_creature_bonus: u16,
    garrison_week: GarrisonWeekDto,
    most_heroes: u8,
    hire_price: BTreeMap<String, u32>,
    guild_resources: [Vec<String>; 3],
    guild_slots: [u8; 5],
    spell_book_price: BTreeMap<String, u32>,
    vortex_factor: u8,
    merchants_stock: Vec<ClassDto>,
    boat_price: BTreeMap<String, u32>,
    boat_type: u8,
    university_skills: Vec<String>,
    university_price: BTreeMap<String, u32>,
    transformer_into: String,
    transformer_dragons_into: String,
    pond_resources: Vec<String>,
    pond_amount: [u8; 2],
    puzzle: PuzzleParamsDto,
    castle_gate_computer_points: u32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct PuzzleParamsDto {
    pieces: u8,
    tile: u16,
    view: [u16; 2],
    grail: [u8; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PuzzleDto {
    order: Vec<u8>,
    pieces: Vec<[u16; 4]>,
    #[serde(default)]
    covers: Vec<Vec<u64>>,
    #[serde(default)]
    touches: Vec<Vec<u64>>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum ClassDto {
    Treasure,
    Minor,
    Major,
    Relic,
    Special,
}

impl From<ClassDto> for ArtifactClass {
    fn from(class: ClassDto) -> Self {
        match class {
            ClassDto::Treasure => Self::Treasure,
            ClassDto::Minor => Self::Minor,
            ClassDto::Major => Self::Major,
            ClassDto::Relic => Self::Relic,
            ClassDto::Special => Self::Special,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GarrisonWeekDto {
    odds: [u16; 2],
    out_of: u16,
    weights: Vec<u8>,
    weeks: u8,
    upgrade: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TransformerDto {
    dragons: Vec<String>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct GarrisonDto {
    chance: u8,
    count: [u16; 2],
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum MoatDto {
    Absent,
    Harmless,
    Damaging,
}

impl From<MoatDto> for Moat {
    fn from(moat: MoatDto) -> Self {
        match moat {
            MoatDto::Absent => Self::Absent,
            MoatDto::Harmless => Self::Harmless,
            MoatDto::Damaging => Self::Damaging,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TownDto {
    faction: String,
    moat: MoatDto,
    #[serde(default)]
    siege_obstacles: bool,
    #[serde(default)]
    silo: BTreeMap<String, u32>,
    creatures: Vec<Vec<String>>,
    #[serde(default = "yes")]
    roe: bool,
    #[serde(default)]
    tavern: BTreeMap<String, u8>,
    #[serde(default)]
    guild: BTreeMap<String, u16>,
    puzzle: PuzzleDto,
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    building: Vec<BuildingDto>,
}

/// A field's default of true (a record's `roe`).
const fn yes() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildingDto {
    key: String,
    name: String,
    slot: Option<u8>,
    original_id: Option<u8>,
    #[serde(default)]
    supersedes: Vec<String>,
    forbidden_with: Option<String>,
    #[serde(default)]
    auto_with: Vec<String>,
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default)]
    cost: BTreeMap<String, u32>,
    hall: Option<u8>,
    fort: Option<u8>,
    #[serde(default)]
    tavern: bool,
    #[serde(default)]
    silo: bool,
    #[serde(default)]
    grail: bool,
    #[serde(default)]
    shipyard: bool,
    horde: Option<(u8, u8)>,
    #[serde(default)]
    portal: bool,
    week_of: Option<u8>,
    dwelling: Option<(u8, u8)>,
    #[serde(default)]
    morale: i8,
    #[serde(default)]
    luck: i8,
    #[serde(default)]
    escape_tunnel: bool,
    #[serde(default)]
    defender: DefenderDto,
    reveal: Option<RevealDto>,
    guild: Option<u8>,
    #[serde(default)]
    library: bool,
    #[serde(default)]
    aurora: bool,
    #[serde(default)]
    mana_vortex: bool,
    #[serde(default)]
    marketplace: bool,
    #[serde(default)]
    artifact_merchants: bool,
    #[serde(default)]
    freelancers: bool,
    #[serde(default)]
    university: bool,
    #[serde(default)]
    transformer: bool,
    visit_primary: Option<VisitPrimaryDto>,
    visit_experience: Option<u32>,
    #[serde(default)]
    stables: bool,
    #[serde(default)]
    lighthouse: bool,
    treasury: Option<u8>,
    #[serde(default)]
    pond: bool,
    cover: Option<u8>,
    necromancy: Option<u16>,
    #[serde(default)]
    castle_gate: bool,
    owner_morale: Option<u8>,
    owner_luck: Option<u8>,
    war_machine: Option<String>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct VisitPrimaryDto {
    skill: PrimaryDto,
    amount: u8,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum PrimaryDto {
    Attack,
    Defense,
    Power,
    Knowledge,
}

impl From<VisitPrimaryDto> for VisitPrimary {
    fn from(v: VisitPrimaryDto) -> Self {
        Self {
            skill: match v.skill {
                PrimaryDto::Attack => PrimarySkill::Attack,
                PrimaryDto::Defense => PrimarySkill::Defense,
                PrimaryDto::Power => PrimarySkill::Power,
                PrimaryDto::Knowledge => PrimarySkill::Knowledge,
            },
            amount: v.amount,
        }
    }
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct DefenderDto {
    #[serde(default)]
    attack: u8,
    #[serde(default)]
    defense: u8,
    #[serde(default)]
    power: u8,
    #[serde(default)]
    mana: u16,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(untagged)]
enum RevealDto {
    Radius(u8),
    Word(RevealWord),
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum RevealWord {
    All,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OverrideDto {
    faction: String,
    moat: Option<MoatDto>,
    siege_obstacles: Option<bool>,
    silo: Option<BTreeMap<String, u32>>,
    tavern: Option<BTreeMap<String, u8>>,
    #[serde(default)]
    creatures: Vec<Vec<String>>,
    #[serde(default)]
    building: Vec<BuildingDto>,
    #[serde(default)]
    building_change: Vec<BuildingChangeDto>,
}

/// A change to a building of the record (E34 M2 T2d3).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildingChangeDto {
    key: String,
    name: Option<String>,
    cost: Option<BTreeMap<String, u32>>,
    requires: Option<Vec<String>>,
}

/// A key as written: `pack:name`, or a name of the file's own pack.
fn reference(pack: &str, text: &str) -> Result<ContentKey, KeyError> {
    if text.contains(':') {
        ContentKey::parse(text)
    } else {
        ContentKey::new(pack, text)
    }
}

/// Keys as written (creatures, skills), resolved.
fn references(pack: &str, keys: &[String]) -> Result<Vec<ContentKey>, KeyError> {
    keys.iter().map(|k| reference(pack, k)).collect()
}

/// Weights as written (a tavern's class = weight, a guild's spell = weight), their keys resolved.
fn weights<W>(pack: &str, weights: BTreeMap<String, W>) -> Result<Vec<(ContentKey, W)>, KeyError> {
    weights
        .into_iter()
        .map(|(k, w)| Ok((reference(pack, &k)?, w)))
        .collect()
}

/// Amounts of resources (a silo's, a cost) as written, their keys resolved.
/// The Thieves' Guild's resource rows as written, their keys resolved.
fn guild_resources(pack: &str, rows: [Vec<String>; 3]) -> Result<[Vec<ContentKey>; 3], KeyError> {
    let [gold, common, rare] = rows.map(|row| {
        row.iter()
            .map(|resource| reference(pack, resource))
            .collect::<Result<Vec<_>, _>>()
    });
    Ok([gold?, common?, rare?])
}

fn amounts(pack: &str, amounts: BTreeMap<String, u32>) -> Result<Vec<(ContentKey, u32)>, KeyError> {
    amounts
        .into_iter()
        .map(|(resource, amount)| Ok((reference(pack, &resource)?, amount)))
        .collect()
}

fn building(pack: &str, b: BuildingDto) -> Result<BuildingDef, KeyError> {
    Ok(BuildingDef {
        key: b.key,
        name: b.name,
        slot: b.slot,
        original_id: b.original_id,
        supersedes: b.supersedes,
        forbidden_with: b.forbidden_with,
        auto_with: b.auto_with,
        requires: b.requires,
        cost: amounts(pack, b.cost)?,
        roles: BuildingRoles {
            hall: b.hall,
            fort: b.fort,
            tavern: b.tavern,
            silo: b.silo,
            grail: b.grail,
            shipyard: b.shipyard,
            horde: b.horde.map(|(line, step)| Horde { line, step }),
            portal: b.portal,
            week_of: b.week_of,
            dwelling: b.dwelling.map(|(line, step)| Dwelling { line, step }),
            morale: b.morale,
            luck: b.luck,
            escape_tunnel: b.escape_tunnel,
            defender: DefenderBonus {
                attack: b.defender.attack,
                defense: b.defender.defense,
                power: b.defender.power,
                mana: b.defender.mana,
            },
            reveal: b.reveal.map(|r| match r {
                RevealDto::Radius(radius) => Reveal::Radius(radius),
                RevealDto::Word(RevealWord::All) => Reveal::All,
            }),
            guild: b.guild,
            library: b.library,
            aurora: b.aurora,
            mana_vortex: b.mana_vortex,
            marketplace: b.marketplace,
            artifact_merchants: b.artifact_merchants,
            freelancers: b.freelancers,
            university: b.university,
            transformer: b.transformer,
            visit_primary: b.visit_primary.map(Into::into),
            visit_experience: b.visit_experience,
            stables: b.stables,
            lighthouse: b.lighthouse,
            treasury: b.treasury,
            pond: b.pond,
            cover: b.cover,
            necromancy: b.necromancy,
            castle_gate: b.castle_gate,
            owner_morale: b.owner_morale,
            owner_luck: b.owner_luck,
        },
        war_machine: b
            .war_machine
            .map(|machine| reference(pack, &machine))
            .transpose()?,
    })
}

/// A record's creature lines as written (a record's or an override's appended ones), each one to
/// [`MAX_STEPS`] creatures, their keys resolved.
fn lines(
    pack: &str,
    faction: &str,
    lines: &[Vec<String>],
) -> Result<Vec<CreatureLineDef>, TownPackError> {
    lines
        .iter()
        .map(|line| {
            if line.is_empty() || line.len() > MAX_STEPS {
                return Err(TownPackError::CreatureLine(String::from(faction)));
            }
            let creatures = line
                .iter()
                .map(|key| reference(pack, key))
                .collect::<Result<_, _>>()?;
            Ok(CreatureLineDef { creatures })
        })
        .collect()
}

fn town(pack: &str, t: TownDto) -> Result<TownDef, TownPackError> {
    let creatures = lines(pack, &t.faction, &t.creatures)?;
    Ok(TownDef {
        faction: reference(pack, &t.faction)?,
        moat: t.moat.into(),
        siege_obstacles: t.siege_obstacles,
        silo: amounts(pack, t.silo)?,
        creatures,
        buildings: t
            .building
            .into_iter()
            .map(|b| building(pack, b))
            .collect::<Result<_, _>>()?,
        roe: t.roe,
        tavern: weights(pack, t.tavern)?,
        guild: weights(pack, t.guild)?,
        puzzle: Puzzle {
            order: t.puzzle.order,
            pieces: t
                .puzzle
                .pieces
                .into_iter()
                .map(|[x, y, width, height]| PuzzlePiece {
                    x,
                    y,
                    width,
                    height,
                })
                .collect(),
            covers: t.puzzle.covers,
            touches: t.puzzle.touches,
        },
        names: t.names,
    })
}

/// Parses the `towns.toml` of the core pack with this manifest (`""` for a pack without the
/// file).
///
/// # Errors
///
/// [`TownPackError::Syntax`] for text that does not fit the format, [`TownPackError::Key`] for
/// a malformed key, [`TownPackError::CreatureLine`] for a line of other than one to four
/// creatures.
pub fn parse_towns(manifest: &PackManifest, text: &str) -> Result<TownPack, TownPackError> {
    let file: TownsFile = toml::from_str(text).map_err(|e| TownPackError::Syntax(e.to_string()))?;
    let pack = manifest.id.as_str();
    let params = file
        .town_params
        .map(|p| {
            Ok::<_, KeyError>(TownParamsDef {
                gold: reference(pack, &p.gold)?,
                hall_gold: p.hall_gold,
                grail_gold: p.grail_gold,
                reveal_radius: p.reveal_radius,
                level_2_dwelling_chance: p.level_2_dwelling_chance,
                neutral_garrison: p.neutral_garrison.map(|row| GarrisonRow {
                    chance: row.chance,
                    count: row.count,
                }),
                capitol_demoted_to: p.capitol_demoted_to,
                week: WeekParams {
                    creature_chance: p.week_creature_chance,
                    creature_bonus: p.week_creature_bonus,
                },
                garrison_week: GarrisonWeekParams {
                    odds: p.garrison_week.odds,
                    out_of: p.garrison_week.out_of,
                    weights: p.garrison_week.weights,
                    weeks: p.garrison_week.weeks,
                    upgrade: p.garrison_week.upgrade,
                },
                most_heroes: p.most_heroes,
                hire_price: amounts(pack, p.hire_price)?,
                guild_resources: guild_resources(pack, p.guild_resources)?,
                guild_slots: p.guild_slots,
                spell_book_price: amounts(pack, p.spell_book_price)?,
                vortex_factor: p.vortex_factor,
                merchants_stock: p.merchants_stock.into_iter().map(Into::into).collect(),
                boat_price: amounts(pack, p.boat_price)?,
                boat_type: p.boat_type,
                university_skills: references(pack, &p.university_skills)?,
                university_price: amounts(pack, p.university_price)?,
                transformer_into: reference(pack, &p.transformer_into)?,
                transformer_dragons_into: reference(pack, &p.transformer_dragons_into)?,
                pond_resources: references(pack, &p.pond_resources)?,
                pond_amount: p.pond_amount,
                puzzle: PuzzleParams {
                    pieces: p.puzzle.pieces,
                    tile: p.puzzle.tile,
                    view: p.puzzle.view,
                    grail: p.puzzle.grail,
                },
                castle_gate_computer_points: p.castle_gate_computer_points,
            })
        })
        .transpose()?;
    let transformer_dragons = references(
        pack,
        &file.town_transformer.map_or_else(Vec::new, |t| t.dragons),
    )?;
    let towns = file
        .town
        .into_iter()
        .map(|t| town(pack, t))
        .collect::<Result<_, _>>()?;
    let overrides = file
        .town_override
        .into_iter()
        .map(|o| {
            Ok::<_, TownPackError>(TownOverride {
                faction: reference(pack, &o.faction)?,
                patch: TownPatch {
                    moat: o.moat.map(Moat::from),
                    siege_obstacles: o.siege_obstacles,
                    silo: o.silo.map(|s| amounts(pack, s)).transpose()?,
                    tavern: o.tavern.map(|t| weights(pack, t)).transpose()?,
                    creatures: lines(pack, &o.faction, &o.creatures)?,
                    buildings: o
                        .building
                        .into_iter()
                        .map(|b| building(pack, b))
                        .collect::<Result<_, _>>()?,
                    building_changes: o
                        .building_change
                        .into_iter()
                        .map(|b| {
                            Ok::<_, KeyError>(BuildingChange {
                                key: b.key,
                                name: b.name,
                                cost: b.cost.map(|c| amounts(pack, c)).transpose()?,
                                requires: b.requires,
                            })
                        })
                        .collect::<Result<_, _>>()?,
                },
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(TownPack {
        manifest: manifest.clone(),
        params,
        towns,
        overrides,
        transformer_dragons,
    })
}

/// Compiles the core packs and the town part from `(core.toml, towns.toml)` texts in load order
/// (`""` for a pack folder without a `towns.toml`), with the profile `profile` alone (no
/// ranking, every game option at its default): [`compile_setup`] with packs without an options
/// file. The original packs declare no options and depend on each other in a chain, so a
/// profile is all their games choose (E18's O1).
///
/// # Errors
///
/// As [`compile_setup`].
pub fn compile(packs: &[(&str, &str)], profile: &str) -> Result<TownRuleset, TownPackError> {
    let texts: Vec<[&str; 3]> = packs
        .iter()
        .map(|&(core, towns)| [core, "", towns])
        .collect();
    compile_setup(&texts, &RulesetSetup::new(profile))
}

/// Compiles the core packs and the town part from `[core.toml, options.toml, towns.toml]` texts
/// in load order (`""` for a pack folder without an options file or a `towns.toml`) with a game's
/// ruleset `setup` (E18 T4: the profile, the packs' ranking and the game options): the core once
/// with the setup, then the town part on it (R01; E18 T6's inbox item (b), E09 T92).
///
/// # Errors
///
/// [`TownPackError::Core`] if a core pack or its options do not parse or the core does not
/// compile with the setup, the parse errors of [`parse_towns`], [`TownPackError::Compile`] if the
/// town packs do not compile.
pub fn compile_setup(
    packs: &[[&str; 3]],
    setup: &RulesetSetup,
) -> Result<TownRuleset, TownPackError> {
    let core_packs = packs
        .iter()
        .map(|&[core, options, _]| {
            let mut pack = h3_pack::parse_pack(core)?;
            pack.options = h3_pack::parse_options(options)?;
            Ok(pack)
        })
        .collect::<Result<Vec<_>, PackError>>()?;
    let towns = core_packs
        .iter()
        .zip(packs)
        .map(|(core, [_, _, text])| parse_towns(&core.manifest, text))
        .collect::<Result<Vec<_>, _>>()?;
    let core = Ruleset::compile_setup(&core_packs, setup).map_err(PackError::from)?;
    Ok(TownRuleset::compile(&core, &towns)?)
}

#[cfg(test)]
mod tests;
