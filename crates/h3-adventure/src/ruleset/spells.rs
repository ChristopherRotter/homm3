//! The adventure spells' data (E08 T142a; increment 15's design note §3, ADR-0006 tier 2;
//! ADV-SPL-001): which core spells act on the adventure map, each by a closed behaviour
//! ([`AdventureSpell`]: the behaviour is the engine's, the binding the packs'), and the parameters
//! of their effects (`[params.spells]`). What the core already holds of a spell (its level, its
//! schools, its cost and effect column by mastery: Summon Boat's and Scuttle Boat's chance,
//! Dimension Door's casts a day) is read through `h3_content`, never copied. A spell of the core's
//! adventure category without a binding is not castable on the map (the four information spells
//! until E12, `ADV-STUB-19`). Town Portal is bound since the part v29 (E09 T77b, the town epic's
//! design note §142) with its points in `[params.spells]`, cast since E09 T78 (§144): without a
//! target below Advanced, at a chosen town's entrance from Advanced ([`AdventureSpell::targets_at`]).

use alloc::collections::BTreeMap;
use alloc::string::String;
use core::num::NonZeroU16;

use h3_content::{ContentKey, SpellCategory, SpellId};
use h3_kernel::{CanonicalHash, StateHasher};

use super::AdventureCompileError;
use super::objects::Scope;

/// What a spell cast on the adventure map does (ADV-SPL-003 to -009; increment 15's design note
/// §10): the six behaviours the original's `adventure_spell` (0x41C490) switches on, bound to
/// core spells by the packs' `[[spell]]` entries. In the original's spell order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdventureSpell {
    /// Brings or makes a boat beside the caster (ADV-SPL-003; the original's spell 0).
    SummonBoat,
    /// Sinks an empty boat in a window around the caster (ADV-SPL-004; spell 1).
    ScuttleBoat,
    /// Sets the caster's flying level for the day (ADV-SPL-005; spell 6).
    Fly,
    /// Sets the caster's water-walking level for the day (ADV-SPL-006; spell 7).
    WaterWalk,
    /// Moves the caster to a tile in a window around it (ADV-SPL-007 to -009; spell 8).
    DimensionDoor,
    /// Moves the caster onto the entrance of a town of its owner's team (TWN-TPT-001 to -003;
    /// spell 9; the town epic's design note §144): bound since the part v29 (E09 T77b), cast since
    /// E09 T78. Not in [`Self::ALL`] until the env's sixth code (E09 T78b, `ADV-STUB-20`).
    TownPortal,
}

/// The mastery from which Town Portal's destination is chosen (TWN-TPT-002; the town epic's design
/// note §144): Advanced, the original's `hero_relocate_spell` 0x41D551 (mastery 2 and 3 open the
/// towns' list; below, the nearest town). The behaviour's, not a parameter: the binding names the
/// behaviour whole (increment 15's design note §3).
pub const PORTAL_CHOSEN_FROM: u8 = 2;

impl AdventureSpell {
    /// The behaviours the env encodes, in the original's order: its cast codes (`h3-sim`). Town
    /// Portal's joins them with the env's sixth code (E09 T78b; the town epic's design note §154).
    // stub: ADV-STUB-20
    pub const ALL: [Self; 5] = [
        Self::SummonBoat,
        Self::ScuttleBoat,
        Self::Fly,
        Self::WaterWalk,
        Self::DimensionDoor,
    ];

    /// The behaviour's key in the packs (`effect = "..."`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::SummonBoat => "summon_boat",
            Self::ScuttleBoat => "scuttle_boat",
            Self::Fly => "fly",
            Self::WaterWalk => "water_walk",
            Self::DimensionDoor => "dimension_door",
            Self::TownPortal => "town_portal",
        }
    }

    /// The behaviour of `key` in the packs, if it names one (Town Portal's too, outside
    /// [`Self::ALL`] until E09 T78b).
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .chain([Self::TownPortal])
            .find(|spell| spell.key() == key)
    }

    /// Whether a cast may name a target tile at some mastery (increment 15's design note §14; the
    /// town epic's §144): Scuttle Boat's boat, Dimension Door's arrival and, from Advanced, Town
    /// Portal's town ([`Self::targets_at`]); the other three act around the caster.
    pub const fn targets(self) -> bool {
        matches!(
            self,
            Self::ScuttleBoat | Self::DimensionDoor | Self::TownPortal
        )
    }

    /// Whether a cast may go without a target at some mastery: Summon Boat, Fly, Water Walk and,
    /// below Advanced, Town Portal (E09 T78; [`Self::targets_at`]).
    pub const fn untargeted(self) -> bool {
        !matches!(self, Self::ScuttleBoat | Self::DimensionDoor)
    }

    /// Whether a cast at `mastery`, 0 (none) to 3 (Expert), names a target tile (GAM-SPL-001,
    /// TWN-TPT-002; E09 T78): Scuttle Boat's and Dimension Door's always, Town Portal's from
    /// [`PORTAL_CHOSEN_FROM`] (its town's entrance; below, the nearest town without one), the
    /// other three's never.
    pub const fn targets_at(self, mastery: u8) -> bool {
        match self {
            Self::ScuttleBoat | Self::DimensionDoor => true,
            Self::TownPortal => mastery >= PORTAL_CHOSEN_FROM,
            Self::SummonBoat | Self::Fly | Self::WaterWalk => false,
        }
    }

    /// Whether the behaviour reads `[params.spells]` (Summon Boat's most boats, the window of
    /// Scuttle Boat and Dimension Door, the door's points, Town Portal's points).
    const fn needs_params(self) -> bool {
        !matches!(self, Self::Fly | Self::WaterWalk)
    }

    /// Its place in the original's spell order, 0 to 5 (the hash's and the wire's code; [`Self::ALL`]'s
    /// index, Town Portal's 5 after them).
    pub const fn code(self) -> u8 {
        match self {
            Self::SummonBoat => 0,
            Self::ScuttleBoat => 1,
            Self::Fly => 2,
            Self::WaterWalk => 3,
            Self::DimensionDoor => 4,
            Self::TownPortal => 5,
        }
    }
}

/// A binding in a pack (`[[spell]]`; increment 15's design note §3): the core spell `spell`, of
/// the core's adventure category, acts on the map as `effect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdventureSpellDef {
    /// The core spell.
    pub spell: ContentKey,
    /// What its cast on the map does.
    pub effect: AdventureSpell,
}

/// The adventure spells' parameters (`[params.spells]`; increment 15's design note §3): required
/// when the part binds Summon Boat, Scuttle Boat, Dimension Door or Town Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpellParams {
    /// The movement points a Dimension Door costs by mastery, 0 to 3 (ADV-SPL-009): the
    /// original's 300, 300, 300 and 200 (`adventure_spell_cast` 0x41D090; survey
    /// `E08-spells.md` §8.1).
    pub door_points: [u32; 4],
    /// The movement points a Town Portal requires and costs by mastery, 0 to 3 (TWN-TPT-001,
    /// TWN-TPT-003; E09 T77b, the town epic's design note §142): the original's 300, 300, 300 and
    /// 200 (`hero_relocate_spell` 0x41D360; survey `E09-travel-grail.md` §2.1, §2.3).
    pub portal_points: [u32; 4],
    /// The window of Dimension Door's and Scuttle Boat's targets around the caster, at most this
    /// many columns and rows away (ADV-SPL-004, ADV-SPL-008; D-76, A-54, decision 401): 9 and 8.
    /// Each from 1.
    pub target_range: [u8; 2],
    /// The most boats in use at which Summon Boat still makes one (ADV-SPL-003; the original's
    /// boat table's 64).
    pub boats_most: NonZeroU16,
}

impl SpellParams {
    pub(super) fn check(&self) -> Option<&'static str> {
        self.target_range
            .contains(&0)
            .then_some("a spells target_range entry is 0")
    }
}

/// The bindings being compiled, by core spell (each bound once).
pub(super) type Bindings = BTreeMap<SpellId, AdventureSpell>;

/// Compiles a pack's bindings into `bindings` (E08 T142a): each spell in the pack's closure, a
/// core spell of the adventure category, bound once in the whole part, each behaviour once.
pub(super) fn compile_spells(
    scope: &Scope<'_>,
    defs: &[AdventureSpellDef],
    bindings: &mut Bindings,
) -> Result<(), AdventureCompileError> {
    for def in defs {
        scope.reach(&def.spell)?;
        let key = || String::from(def.spell.as_str());
        let spell = scope
            .core
            .spell_by_key(def.spell.as_str())
            .ok_or_else(|| AdventureCompileError::UnknownSpell(key()))?;
        let invalid = |reason| AdventureCompileError::InvalidSpell { key: key(), reason };
        if scope
            .core
            .spell(spell)
            .is_none_or(|s| s.category != SpellCategory::Adventure)
        {
            return Err(invalid("not of the adventure category"));
        }
        if bindings.values().any(|&effect| effect == def.effect) {
            return Err(invalid("its effect is bound to another spell"));
        }
        if bindings.insert(spell, def.effect).is_some() {
            return Err(invalid("bound twice"));
        }
    }
    Ok(())
}

/// Checks the bindings against the parameters once every pack is in: a behaviour that reads
/// `[params.spells]` needs them.
pub(super) fn check_spells(
    bindings: &Bindings,
    params: Option<&SpellParams>,
) -> Result<(), AdventureCompileError> {
    if params.is_none() && bindings.values().any(|effect| effect.needs_params()) {
        return Err(AdventureCompileError::InvalidParams(
            "a bound Summon Boat, Scuttle Boat, Dimension Door or Town Portal needs [params.spells]",
        ));
    }
    Ok(())
}

/// Hashes the bindings and the parameters (the part's hash v26; since v29 Town Portal's points
/// after the door's).
pub(super) fn hash_spells(
    h: &mut StateHasher,
    bindings: &[(SpellId, AdventureSpell)],
    params: Option<&SpellParams>,
) {
    h.write_len(bindings.len());
    for &(spell, effect) in bindings {
        spell.hash_into(h);
        h.write_u8(effect.code());
    }
    match params {
        None => h.write_u8(0),
        Some(params) => {
            h.write_u8(1);
            for points in params.door_points.into_iter().chain(params.portal_points) {
                h.write_u32(points);
            }
            for range in params.target_range {
                h.write_u8(range);
            }
            h.write_u16(params.boats_most.get());
        }
    }
}
