//! Content definitions, content-pack model and the pure `Ruleset` compiler (ADR-0006): the core
//! every context reads (ADR-0015 point 3). The battle's part is `h3-content-battle` (R01).
//!
//! Logic crate: pure, deterministic, `no_std` + `alloc` (ADR-0003, ADR-0005). The lint header
//! below is required and checked by `cargo xtask check-arch`.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::float_arithmetic,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit
)]
#![warn(missing_docs)]

extern crate alloc;

mod ability;
mod artifacts;
mod effect;
mod error;
mod flags;
mod heroes;
mod key;
mod options;
mod overlap;
mod pack;
mod quirks;
mod ruleset;
mod setup;
mod switches;

pub use ability::{
    CompiledCreatureAbility, CreatureAbility, CreatureAbilityDef, MAX_CREATURE_ABILITIES,
};
pub use artifacts::{
    ArtifactClass, ArtifactSlot, ArtifactSlotId, ArtifactType, ArtifactTypeId, MAX_PARTS,
    MAX_SLOT_COUNT, MAX_SLOT_POSITIONS,
};
pub use effect::{
    Affects, CompiledHeroEffect, CreatureSelector, CreatureStat, FULL_BP, HeroEffect,
    HeroEffectDef, MAX_ALIGNMENT_FACTIONS, MAX_DAILY_AMOUNT, MAX_EFFECTS, MAX_REGAIN,
    MAX_SKILL_LEVEL, MAX_UPGRADE_SOURCES, RAISED_LEVELS, RaisedCreature, SpellGrant, SpellScope,
    TOWN_GROWTH_LEVELS,
};
pub use error::CompileError;
pub use flags::{CreatureFlag, CreatureFlags};
pub use heroes::{
    HeroClass, HeroClassId, HeroParams, HeroType, HeroTypeId, MAX_HERO_SKILLS, MAX_SPELL_LEVEL,
    MAX_SPELL_SCHOOLS, MAX_SPELLS, SchoolId, SecondarySkill, SkillId, Spell, SpellCategory,
    SpellId, SpellSchool, StartingStack,
};
pub use key::{ContentKey, KeyError};
pub use options::{
    GameOption, OptionDecl, OptionHandle, OptionKind, OptionRequirement, OptionValue,
};
pub use overlap::Overlap;
pub use pack::{
    ArtifactDef, ArtifactOverride, ArtifactPatch, ArtifactSlotDef, ArtifactSlotOverride,
    ContentPack, CreatureDef, CreatureInfoDef, CreatureOverride, CreaturePatch, FactionDef,
    HeroClassDef, HeroClassOverride, HeroClassPatch, HeroOverride, HeroParamsDef, HeroPatch,
    HeroTypeDef, PackManifest, ProfileDef, ResourceDef, SecondarySkillDef, SpellDef, SpellOverride,
    SpellPatch, SpellSchoolDef, StartingStackDef, SwitchDef, TerrainDef,
};
pub use quirks::{
    AURORA_IGNORES_MAP_BANS, BERSERK_WALKS_TO_POSITION_HEX, BREATH_SKIPS_SIDE_COLUMNS,
    CAPTURE_CLEARS_FOR_HUMAN, CASTLE_GATE_ANY_VISITOR, CLONE_ON_ITS_ORIGINAL,
    COMPUTER_BONUS_FIRST_SIX_COLOURS, COMPUTER_MORALE_LET_OFF, COMPUTER_MOVES_INTO_THE_FOG,
    COMPUTER_QUICK_BATTLE, COMPUTER_TAKES_FROM_ALLIES, COMPUTER_TOWN_EXCHANGE,
    COUNTERSTRIKE_EXTRA_ROUND, CREATURE_MONTH_EXACT, DATA_QUIRK_PREFIX,
    DIAGONAL_CHECK_IGNORES_NATIVE, DIAGONAL_CHECK_IGNORES_ROADS, DISGUISE_TO_ALLIES,
    DOOR_FAILURE_CHARGED, DOOR_ONTO_OWN_TILE, DOOR_READS_HIDDEN, DRAWS_AVOID_HIDDEN,
    DROP_IGNORES_ARTIFACTS, EARLY_MASS_VERSION, ELEMENTAL_LEVELS, ELEMENTALIST_OFFER_INTERVALS,
    FIRE_SHIELD_FIRST_STAGE, FIRST_PROTECTION, FLIGHT_READS_HIDDEN, FRENZY_REDUCED_DEFENSE,
    FRINGE_SHOWS_OBJECTS, FULL_BACKPACK_REFUSES, GRAIL_ANY_VISITOR, GUILD_ARTIFACTS_BY_BACKPACKS,
    LEAVE_POINTS_OVER_CLEARED_ARMY, LEVEL_UP_FROM_SEED, LIGHTHOUSE_EVERY_OWNER,
    MASS_CURE_SKIPS_HYPNOTIZED, NATIVE_SKIPS_LEADING_NEUTRALS, NEUTRAL_PLAGUE_FULL_GROWTH,
    NO_DEFENDER_BALLISTA_AT_FORT, NO_LUCK_WITHOUT_HERO, OBSTACLE_ANCHORS, OBSTACLES_FROM_TILE,
    ORIGINAL_AI_SLIPS, ORIGINAL_COMPUTER_SLIPS, PERIODIC_FIRST_STACK, QuirkFlag, QuirkRegistry,
    Quirks, RADIUS_WAITS_FOR_A_STEP, RAISE_BY_REAR_HEX, REGISTRY, RETALIATION_AT_A_DEAD_STRIKER,
    RMG_8XM8_ZONE_IDS, RMG_BORDER_GUARD_BOTH_SIDES, RMG_COSMETIC, RMG_DELTA_BOUND,
    RMG_EDGE_WALK_CHORD, RMG_FILL_START_ON_BORDER, RMG_FORMAT_CONTENT, RMG_KEYMASTER_COLOUR_UNSET,
    RMG_LEAST_TOWN_SKIPPED, RMG_MONOLITH_CHANNELS_SHARED, RMG_NEUTRAL_TOWN_VALUE,
    RMG_PARTITION_UNITS, RMG_PILE_GUARD_SHIFT, RMG_PILE_UNGUARDED, RMG_PILE_WAY_IN_OTHER_ZONE,
    RMG_ROADS_ONE_WAY_MONOLITHS, RMG_ROE_GUARD_WALK, RMG_ROE_MONSTER_TOWN_BYTE,
    RMG_SHIPYARD_SITES_REPEATED, RMG_TERRAIN_TOWNS_COUNT, RMG_TOWN_COUNT_BY_ZONE,
    RMG_UNDERGROUND_WIDE_WALLED, RMG_UNOWNED_START_SEVENTH, RMG_WALLED_SEA_UNKEPT,
    RMG_WITCH_HUT_MASK, RMG_ZONE_MEMORY_MODEL, ROE_WITCH_HUT_MASK, ROLAND_CRUSADER_SPECIALTY,
    ROUTE_SLIPS, SACRIFICE_TESTS_AS_RESURRECTION, SCUTTLE_READS_HIDDEN, SEER_REWARD_LOST,
    SINGLE_PRECISION_RATES, SIRENS_AGAIN_AFTER_BATTLE, SPELL_RECAST_REFUSED, SPLIT_FROM_TILE,
    STOPPED_FLIGHT_UNGUARDED, SUMMON_BOAT_BY_STEPS, ULAND_ADVANCED_WISDOM,
    UNIVERSITY_IGNORES_MAP_BANS, UNLIMITED_BALLISTA_SHOTS, VISIONS_POPUP_NO_EASY_RAISE,
    VISITOR_ONLY_TRADES, WORLD_VIEW_HERO_HIDES_OBJECT,
};
pub use ruleset::{
    CreatureInfo, CreatureTypeId, FactionId, FactionInfo, Formation, MAX_ARMY_SLOTS, MAX_UPGRADES,
    RULESET_HASH_VERSION, ResourceId, ResourceInfo, Ruleset, TerrainId, TerrainInfo,
    override_applies,
};
pub use setup::RulesetSetup;
pub use switches::{
    CORE_SWITCHES, ResolvedSwitches, SWITCH_CONTEXTS, SwitchEntry, SwitchId, SwitchRegistry,
    SwitchValues, VariantEntry, VariantId,
};
