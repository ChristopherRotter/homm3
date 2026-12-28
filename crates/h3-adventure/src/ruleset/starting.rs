//! The starting resources by the game's difficulty (GAM-RES-002, E08 T13a; ADR-0017 point 1): a
//! row per difficulty from 0 (easy), each with a human and a computer player's treasury. The game
//! (`h3-game`) keeps the treasuries and reads the rows; they are data of the packs'
//! `adventure.toml` and compile here with the rest of the adventure part, beside the starting
//! army's chances (GAM-SET-001), so a game's rules stay one core ruleset and one part. Exactly
//! one enabled pack provides the rows, as the parameters.
//!
//! Since E10 T15a (increment 3's design note §45, part v28) also the start's other numbers: each
//! row's computer factors (GAM-DIF-001, -002, read by the day's income from T15b), the starting
//! bonus's and the handicaps' parameters (`[params.start]`, GAM-BON-001 to -004, GAM-HCP-001) and
//! the bonus Resource by faction (`[[bonus_resource]]`, GAM-BON-003). Since E31 T5h (part v33)
//! each row's computer movement bonus by the player's kind (ADV-MOV-014); since E31 T7d (part v38)
//! the hero classes' aggression (`[class_aggression]`, CPU-SIM-014).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::{ArtifactClass, ContentKey, FactionId, HeroClassId, ResourceId};
use h3_kernel::{CanonicalHash, StateHasher};

use super::AdventureCompileError;
use super::objects::{MAX_GAIN, Scope};

/// The most difficulty rows: a difficulty is a `u8`.
pub const MAX_DIFFICULTIES: usize = 256;

/// One difficulty's starting resources as a pack defines them: amounts by resource key; a
/// resource left out starts at 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingResourcesDef {
    /// A human player's.
    pub human: Vec<(ContentKey, u32)>,
    /// A computer player's (since E10 T15a a computer seat's, GAM-RES-002; survey
    /// `E08-objects.md` §7.2).
    pub computer: Vec<(ContentKey, u32)>,
    /// A computer's day's gold factor at this difficulty as numerator and denominator (GAM-DIF-002,
    /// E10 T15a; the original's × 0.75, 1, 1, 1.25, 1.5): the denominator from 1; `[1, 1]` none.
    pub computer_gold: [u16; 2],
    /// The resources a computer's day's income raises by a quarter spread over the week
    /// (GAM-DIF-001, E10 T15a; the original's wood and ore on Expert and Impossible): distinct
    /// core resources; empty none.
    pub computer_quarter: Vec<ContentKey>,
    /// The sevenths of a day's income a computer gains on each resource but the start's gold
    /// (GAM-DIF-001, E10 T15a; the original's difficulty − 2 above Hard): 0 none, at most
    /// [`MAX_SEVENTHS`].
    pub computer_sevenths: u8,
    /// A computer player's day's movement bonus at this difficulty by its kind (ADV-MOV-014, E31
    /// T5h; the original's +75 above Hard, +50 more for kind 2, `hero_max_land_movement`
    /// 0x4E4990 at 0x4E4B78): an entry per kind from 0, at most [`crate::HUMAN_KIND`] + 1 (a seat
    /// human at the build and handed over later keeps the human's kind); a kind past the list,
    /// and every kind of a row without it, none.
    pub computer_movement: Vec<u16>,
}

/// The most sevenths a row's computer gains ([`StartingResourcesDef::computer_sevenths`]): seven
/// times an income below 2³¹ stays below 2⁶⁴ (the day's arithmetic, T15b).
pub const MAX_SEVENTHS: u8 = 7;

/// One difficulty's compiled starting resources: an amount per core resource, in the core's
/// order, each at most [`MAX_GAIN`]; since E10 T15a the computer's factors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingResources {
    human: Vec<u32>,
    computer: Vec<u32>,
    computer_gold: [u16; 2],
    computer_quarter: Vec<ResourceId>,
    computer_sevenths: u8,
    computer_movement: Vec<u16>,
}

impl StartingResources {
    /// A human player's treasury at the start, by resource (GAM-RES-002: a seat whose player
    /// counts as human, E10 decision 54).
    pub fn human(&self) -> &[u32] {
        &self.human
    }

    /// A computer player's treasury at the start, by resource (GAM-RES-002: every other seat,
    /// since E10 T15a).
    pub fn computer(&self) -> &[u32] {
        &self.computer
    }

    /// A computer's day's gold factor as numerator and denominator, the denominator from 1
    /// (GAM-DIF-002, E10 T15a).
    pub const fn computer_gold(&self) -> [u16; 2] {
        self.computer_gold
    }

    /// The resources a computer's day's income raises by a quarter (GAM-DIF-001, E10 T15a), in
    /// the row's order.
    pub fn computer_quarter(&self) -> &[ResourceId] {
        &self.computer_quarter
    }

    /// The sevenths of a day's income a computer gains on each resource but the start's gold
    /// (GAM-DIF-001, E10 T15a), at most [`MAX_SEVENTHS`].
    pub const fn computer_sevenths(&self) -> u8 {
        self.computer_sevenths
    }

    /// A computer player's day's movement bonus for its `kind` (ADV-MOV-014, E31 T5h): the row's
    /// entry, none past it.
    pub fn computer_movement(&self, kind: u8) -> u32 {
        (self.computer_movement)
            .get(usize::from(kind))
            .map_or(0, |&points| u32::from(points))
    }
}

impl CanonicalHash for StartingResources {
    /// The human's and the computer's amounts as length and entries; since v28 (E10 T15a) the
    /// computer's gold factor (numerator, denominator), its quarter's resources as length and
    /// handles, its sevenths; since v33 (E31 T5h) its movement bonus by kind as length and entries.
    fn hash_into(&self, h: &mut StateHasher) {
        self.human.hash_into(h);
        self.computer.hash_into(h);
        h.write_u16(self.computer_gold[0]);
        h.write_u16(self.computer_gold[1]);
        h.write_len(self.computer_quarter.len());
        for resource in &self.computer_quarter {
            resource.hash_into(h);
        }
        h.write_u8(self.computer_sevenths);
        h.write_len(self.computer_movement.len());
        for &points in &self.computer_movement {
            h.write_u16(points);
        }
    }
}

/// The start's parameters in a pack (`[params.start]`; E10 T15a, increment 3's design note §45):
/// the starting bonus's gold and artifact (GAM-BON-002, -004) and the handicaps' shares
/// (GAM-HCP-001). Optional: a part without them gives no bonus and cuts nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartParamsDef {
    /// The core resource the bonus Gold adds, which a computer's gold factor scales and the
    /// sevenths leave out (GAM-DIF-001, -002).
    pub gold: ContentKey,
    /// The bonus Gold's unit (the original's 100), from 1.
    pub gold_unit: u32,
    /// The bonus Gold's draw's bounds (5 to 10), the lower at most the upper; the unit times the
    /// upper at most [`MAX_GAIN`].
    pub gold_range: [u32; 2],
    /// The class of the bonus Artifact's draw (the original's `random_artifact_of_level(2)`,
    /// treasure); not Special.
    pub artifact: ArtifactClass,
    /// The percent of every amount a handicap keeps, Mild's then Severe's (85, 70), each from 1
    /// to 100.
    pub handicaps: [u8; 2],
}

/// The compiled [`StartParamsDef`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartParams {
    /// The gold resource.
    pub gold: ResourceId,
    /// The bonus Gold's unit.
    pub gold_unit: u32,
    /// The bonus Gold's draw's bounds.
    pub gold_range: [u32; 2],
    /// The bonus Artifact's class.
    pub artifact: ArtifactClass,
    /// The percent a handicap keeps, Mild's then Severe's.
    pub handicaps: [u8; 2],
}

impl CanonicalHash for StartParams {
    /// The gold, its unit and bounds, the artifact's class, the two shares (part v28).
    fn hash_into(&self, h: &mut StateHasher) {
        self.gold.hash_into(h);
        h.write_u32(self.gold_unit);
        h.write_u32(self.gold_range[0]);
        h.write_u32(self.gold_range[1]);
        h.write_u8(self.artifact as u8);
        h.write_u8(self.handicaps[0]);
        h.write_u8(self.handicaps[1]);
    }
}

/// The starting bonus Resource of a faction in a pack (`[[bonus_resource]]`; GAM-BON-003, E10
/// T15a): one draw within the bounds, added to each of the resources (the original's 5 to 10
/// wood and ore for Castle, Necropolis, Stronghold and Fortress, 3 to 6 of the faction's rare
/// resource for the others; survey `E10-bonus.md` §1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BonusResourceDef {
    /// A core faction; one entry per faction in the whole part.
    pub faction: ContentKey,
    /// The core resources the draw is added to: distinct, from one.
    pub resources: Vec<ContentKey>,
    /// The draw's bounds, from 1, the lower at most the upper, the upper at most [`MAX_GAIN`].
    pub range: [u32; 2],
}

/// The compiled [`BonusResourceDef`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BonusResource {
    /// The resources, in the entry's order.
    pub resources: Vec<ResourceId>,
    /// The draw's bounds.
    pub range: [u32; 2],
}

impl CanonicalHash for BonusResource {
    /// The resources as length and handles, then the bounds (part v28).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_len(self.resources.len());
        for resource in &self.resources {
            resource.hash_into(h);
        }
        h.write_u32(self.range[0]);
        h.write_u32(self.range[1]);
    }
}

/// A hero class's aggression in a pack (`[class_aggression]`; CPU-SIM-014, E31 T7d; the
/// original's `HCTRAITS.TXT`, its column Aggression, 0.80 to 1.20): the class's part of the factor
/// its heroes fight at in the computer player's fight estimate, which draws the rest. No rule of
/// the game reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassAggressionDef {
    /// A core hero class; one entry per class in the whole part.
    pub class: ContentKey,
    /// The aggression in hundredths, from 1 to [`MAX_AGGRESSION`].
    pub hundredths: u16,
}

/// The most aggression a class has, in hundredths: ten times the usual 100.
pub const MAX_AGGRESSION: u16 = 1000;

/// Compiles one hero class's aggression into `table`, by class.
// rule: CPU-SIM-014
pub(super) fn compile_class_aggression(
    scope: &Scope<'_>,
    def: &ClassAggressionDef,
    table: &mut BTreeMap<HeroClassId, u16>,
) -> Result<(), AdventureCompileError> {
    let invalid = |reason| AdventureCompileError::ClassAggression {
        class: String::from(def.class.as_str()),
        reason,
    };
    scope.reach(&def.class)?;
    let class = scope
        .core
        .hero_classes()
        .iter()
        .position(|class| class.key == def.class)
        .and_then(HeroClassId::from_index)
        .ok_or_else(|| invalid("no such hero class"))?;
    if !(1..=MAX_AGGRESSION).contains(&def.hundredths) {
        return Err(invalid("it is not 1 to 1000 hundredths"));
    }
    if table.insert(class, def.hundredths).is_some() {
        return Err(invalid("it has a second entry"));
    }
    Ok(())
}

/// Compiles the start's parameters: the gold a core resource of the pack's closure, then their
/// checks.
pub(super) fn compile_start_params(
    scope: &Scope<'_>,
    def: &StartParamsDef,
) -> Result<StartParams, AdventureCompileError> {
    let gold = scope.resource(&def.gold)?;
    let [low, high] = def.gold_range;
    let reason = if def.gold_unit == 0 {
        Some("start.gold_unit is 0")
    } else if low > high {
        Some("start.gold_range's lower bound is above its upper")
    } else if u64::from(def.gold_unit) * u64::from(high) > u64::from(MAX_GAIN) {
        Some("start.gold_unit times the upper bound is above 2^31 - 1")
    } else if def.artifact == ArtifactClass::Special {
        Some("start.artifact is the special class")
    } else if def.handicaps.iter().any(|&kept| !(1..=100).contains(&kept)) {
        Some("a start.handicaps share is not 1 to 100")
    } else {
        None
    };
    match reason {
        Some(reason) => Err(AdventureCompileError::InvalidParams(reason)),
        None => Ok(StartParams {
            gold,
            gold_unit: def.gold_unit,
            gold_range: def.gold_range,
            artifact: def.artifact,
            handicaps: def.handicaps,
        }),
    }
}

/// Compiles one bonus Resource entry into `table`, by faction.
pub(super) fn compile_bonus_resource(
    scope: &Scope<'_>,
    def: &BonusResourceDef,
    table: &mut BTreeMap<FactionId, BonusResource>,
) -> Result<(), AdventureCompileError> {
    let name = || String::from(def.faction.as_str());
    let invalid = |reason| AdventureCompileError::BonusResource {
        faction: name(),
        reason,
    };
    scope.reach(&def.faction)?;
    let faction = scope
        .core
        .faction_by_key(def.faction.as_str())
        .ok_or_else(|| AdventureCompileError::UnknownFaction(name()))?;
    let mut resources = Vec::with_capacity(def.resources.len());
    for key in &def.resources {
        let resource = scope.resource(key)?;
        if resources.contains(&resource) {
            return Err(invalid("a resource is named twice"));
        }
        resources.push(resource);
    }
    let [low, high] = def.range;
    if resources.is_empty() {
        return Err(invalid("it names no resource"));
    }
    if !(1 <= low && low <= high && high <= MAX_GAIN) {
        return Err(invalid("its range is not 1 <= lower <= upper <= 2^31 - 1"));
    }
    let entry = BonusResource {
        resources,
        range: def.range,
    };
    if table.insert(faction, entry).is_some() {
        return Err(invalid("it has a second entry"));
    }
    Ok(())
}

/// Compiles one pack's rows.
pub(super) fn compile_starting(
    scope: &Scope<'_>,
    defs: &[StartingResourcesDef],
) -> Result<Vec<StartingResources>, AdventureCompileError> {
    if defs.len() > MAX_DIFFICULTIES {
        return Err(AdventureCompileError::TooManyEntries("difficulty"));
    }
    defs.iter()
        .enumerate()
        .map(|(row, def)| {
            let invalid = |reason| AdventureCompileError::InvalidDifficulty { row, reason };
            if def.computer_gold[1] == 0 {
                return Err(invalid("computer_gold's denominator is 0"));
            }
            if def.computer_sevenths > MAX_SEVENTHS {
                return Err(invalid("computer_sevenths is above 7"));
            }
            // rule: ADV-MOV-014
            if def.computer_movement.len() > usize::from(crate::HUMAN_KIND) + 1 {
                return Err(invalid(
                    "computer_movement has an entry past the human's kind",
                ));
            }
            let mut quarter = Vec::with_capacity(def.computer_quarter.len());
            for key in &def.computer_quarter {
                let resource = scope.resource(key)?;
                if quarter.contains(&resource) {
                    return Err(invalid("computer_quarter names a resource twice"));
                }
                quarter.push(resource);
            }
            Ok(StartingResources {
                human: amounts(scope, row, &def.human)?,
                computer: amounts(scope, row, &def.computer)?,
                computer_gold: def.computer_gold,
                computer_quarter: quarter,
                computer_sevenths: def.computer_sevenths,
                computer_movement: def.computer_movement.clone(),
            })
        })
        .collect()
}

/// A row's amounts by resource: each named once, at most [`MAX_GAIN`].
fn amounts(
    scope: &Scope<'_>,
    row: usize,
    list: &[(ContentKey, u32)],
) -> Result<Vec<u32>, AdventureCompileError> {
    let invalid = |reason| AdventureCompileError::InvalidDifficulty { row, reason };
    let mut out: Vec<Option<u32>> = vec![None; scope.core.resources().len()];
    for (key, amount) in list {
        let resource = scope.resource(key)?;
        if *amount > MAX_GAIN {
            return Err(invalid("an amount is above 2^31 - 1"));
        }
        let slot = &mut out[usize::from(resource.raw())];
        if slot.replace(*amount).is_some() {
            return Err(invalid("a resource is named twice"));
        }
    }
    Ok(out.into_iter().map(|a| a.unwrap_or(0)).collect())
}
