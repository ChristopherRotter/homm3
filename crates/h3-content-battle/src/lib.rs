//! The battle's ruleset part (R01; ADR-0006, ADR-0015 point 3): the battle rows of creatures and
//! spells, creature abilities (ADR-0012), what spells do in battle (ADR-0014), special
//! battlefields (E04c), obstacle types and the battle parameters, compiled into a
//! [`BattleRuleset`] on a core `h3_content::Ruleset` from one [`BattlePack`] per core pack.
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
mod battlefield;
mod error;
mod machines;
mod pack;
mod params;
mod ruleset;
mod siege;
mod spell;

pub use ability::{
    Ability, AbilityDef, AreaShot, AuraTarget, CompiledAbility, MAX_RAISED_CREATURES,
};
pub use battlefield::{
    Battlefield, BattlefieldDef, BattlefieldId, FactionChange, FactionChangeDef,
    MAX_BATTLEFIELD_CHANGE,
};
pub use error::BattleCompileError;
pub use machines::{MACHINE_ROLES, MAX_WAR_MACHINE_KINDS, MachineKind, MachineRole, WarMachineDef};
pub use pack::{
    BattleCreatureDef, BattleCreatureOverride, BattleCreaturePatch, BattlePack, BattleParamsDef,
    BattleSpellDef, ObstacleDef, SurrenderDef,
};
pub use params::{
    BattleParams, FieldParams, MAX_AURA_VALUES, MAX_FIELD_HEXES, MAX_ROLL_LEVELS, MAX_SIDE_STACKS,
    RollTable, SurrenderParams,
};
pub use ruleset::{
    BATTLE_RULESET_HASH_VERSION, BattleRuleset, BattleSpell, CreatureType, MAX_SUMMON_SPELLS,
    MAX_USUAL_OBSTACLE_HEXES, ObstacleType, ObstacleTypeId,
};
pub use siege::{
    BALLISTICS_LEVELS, BallisticsRecord, MAX_MOAT_DAMAGE, MAX_TURRETS, MAX_WALL_HIT_POINTS,
    MAX_WALL_SHOTS, MAX_WALL_TARGETS, Siege, SiegeDef, SiegeField, SiegeFieldDef, WallKind,
    WallTarget,
};
pub use spell::{
    EffectDuration, EffectEnd, HexStep, LevelValues, MASTERY_NAMES, MAX_AREA_RADIUS,
    MAX_CHAIN_TARGETS, MAX_MASTERY, MAX_OBSTACLE_HEXES, MAX_SPECIALIST_LEVELS, MAX_SPELL_EFFECTS,
    ObstacleKind, ObstacleShape, SpecialistBonus, SpellAi, SpellAiKind, SpellAiKinds, SpellArea,
    SpellChain, SpellEffect, SpellMagic, SpellPolarity, SpellTarget, TargetConditions, TargetSide,
    TimedChange, Usefulness,
};
