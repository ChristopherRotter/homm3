//! Recruitment at a town (E09 increment 3, design note §49 to §51; survey `E09-growth.md` §5, §8,
//! the original's `recruit_dialog_init_town` 0x551560 and `town_portal_hire` 0x5D2950): what a
//! building sells ([`recruit_source`]: a standing dwelling, horde or Portal of Summoning), its
//! creatures with their counts ([`recruit_stock`]), a purchase's town tests ([`check_recruit`])
//! and the town after it ([`recruit`]). Pure functions over a town's record; the game opens the
//! hire dialog, checks the room and the treasury, pays and joins the creatures (E09 T27,
//! `h3-game`'s `town::recruit`). TWN-REC-001, -002.

use alloc::vec::Vec;
use core::fmt;

use h3_content::CreatureTypeId;

use crate::building::{BuildingId, BuildingSet};
use crate::command::TownCommandError;
use crate::derive::Roles;
use crate::record::Town;
use crate::ruleset::{BuildingRoles, Dwelling, Horde, TownRuleset};

/// What a town's building sells (TWN-REC-001, -002): the creatures of one of its creature indexes
/// (the part's [`TownRuleset::index_of`]: a line's base, or its step 1 and then the base creature
/// too, from the one count), or its Portal of Summoning's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecruitSource {
    /// A dwelling's or a horde's index.
    Index(u8),
    /// The Portal of Summoning.
    Portal,
}

/// Why a purchase failed a town's tests ([`check_recruit`], in this order); the game gives them as
/// the hire dialog's `NotOffered` and `Amount`, one vocabulary whatever the source (E09 design
/// §50, *agent's call*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecruitError {
    /// The creature is not one the source sells.
    NotOffered(CreatureTypeId),
    /// The amount is 0 or above the source's count.
    Amount(u32),
}

impl fmt::Display for RecruitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOffered(creature) => {
                write!(f, "creature {} is not the source's", creature.raw())
            }
            Self::Amount(amount) => write!(f, "{amount} is not an amount the source holds"),
        }
    }
}

impl core::error::Error for RecruitError {}

/// What `building` of `town` sells (TWN-REC-001, -002; E09 design §49, survey `E09-growth.md` §8,
/// the original's click paths into `recruit_dialog_init_town` 0x551560 and `town_portal_hire`
/// 0x5D2950), with its faction's record in `part`: a standing building (ever built, no ever-built
/// building superseding it) of role `dwelling` or `horde` sells its line's and step's index
/// ([`TownRuleset::index_of`]; SoD: `level - 1`, `+ 7` upgraded), of role `portal` the Portal.
/// Refused, in this order:
///
/// - a building the record lacks ([`TownCommandError::UnknownBuilding`]);
/// - none of the three roles ([`TownCommandError::NotRecruiting`]);
/// - not standing, or an index whose line has a higher step's dwelling ever built (its count was
///   moved to that step's index, its growth is none: a base horde the upgraded horde did not
///   replace; E09 T91d2, design §169; [`TownCommandError::NotStanding`]);
/// - a Portal that holds nothing ([`TownCommandError::NothingSummoned`]: the original's message;
///   no draw, E09 decision 71; *agent's call:* tested here, with the record, rather than in the
///   game).
///
/// A count of 0 is no refusal: the original's dialog opens and its only answer is to close it.
///
/// # Errors
///
/// The refusals above; the town is unchanged in every case.
// rule: TWN-REC-001, TWN-REC-002
pub fn recruit_source(
    town: &Town,
    part: &TownRuleset,
    building: BuildingId,
) -> Result<RecruitSource, TownCommandError> {
    let roles = Roles::of(town, part);
    let of = roles
        .record()
        .and_then(|record| record.building(building))
        .ok_or(TownCommandError::UnknownBuilding)?;
    source_of((&roles, part), town, building, &of.roles)
}

/// The buildings of `town` whose recruitment opens a dialog, each [`recruit_source`] accepts,
/// with its faction's record in `part` (TWN-REC-001, -002; E09 T27, design §49: the legal
/// commands' recruitments, in the record's order): one pass over its buildings.
// rule: TWN-REC-001, TWN-REC-002
pub fn recruiting(town: &Town, part: &TownRuleset) -> BuildingSet {
    let roles = Roles::of(town, part);
    roles
        .standing_roles()
        .filter(|&(id, of)| source_of((&roles, part), town, id, of).is_ok())
        .fold(BuildingSet::EMPTY, |set, (id, _)| set.with(id))
}

/// [`recruit_source`]'s tests of `building` of `town`, read as `roles` with `part`, with its
/// roles `of`.
fn source_of(
    (roles, part): (&Roles<'_>, &TownRuleset),
    town: &Town,
    building: BuildingId,
    of: &BuildingRoles,
) -> Result<RecruitSource, TownCommandError> {
    let level = match (of.dwelling, of.horde) {
        (Some(Dwelling { line, step }), _) | (None, Some(Horde { line, step })) => {
            Some((line, step))
        }
        (None, None) if of.portal => None,
        (None, None) => return Err(TownCommandError::NotRecruiting),
    };
    if !roles.standing().contains(building) {
        return Err(TownCommandError::NotStanding);
    }
    let Some((line, step)) = level else {
        return match town.portal() {
            Some(_) => Ok(RecruitSource::Portal),
            None => Err(TownCommandError::NothingSummoned),
        };
    };
    // A line's top step has none above it: no walk (SoD's upgraded dwellings and hordes).
    let moved = step + 1 < part.steps()
        && roles
            .built_roles()
            .any(|(_, r)| r.dwelling.is_some_and(|d| d.line == line && d.step > step));
    // The compile's check: a dwelling's or horde's line and step are the part's (an index below
    // `MAX_CREATURE_INDEXES`).
    let index = part.index_of(line, step).and_then(|i| u8::try_from(i).ok());
    match index {
        Some(index) if !moved => Ok(RecruitSource::Index(index)),
        _ => Err(TownCommandError::NotStanding),
    }
}

/// The creatures `source` of `town` sells, with their counts as they stand, in the dialog's order
/// (TWN-REC-001, -002; E09 design §50, survey `E09-growth.md` §8, the original's
/// `recruit_dialog_init_town` 0x551560: the upgrade selected first), with its faction's record in
/// `part`: the creature of the index's step, then its line's lower steps' down to the base, **each
/// with the index's one count** (E09 T91d2, design §169; SoD: a base index its creature, an
/// upgraded index its upgrade, then the base); the Portal its creature and count. Empty for a
/// Portal that holds nothing, an index from the part's [`TownRuleset::indexes`] or a line the
/// record lacks.
// rule: TWN-REC-001, TWN-REC-002
pub fn recruit_stock(
    town: &Town,
    part: &TownRuleset,
    source: RecruitSource,
) -> Vec<(CreatureTypeId, u16)> {
    let index = match source {
        RecruitSource::Portal => {
            return town
                .portal()
                .map(|held| (held.creature, held.count))
                .into_iter()
                .collect();
        }
        RecruitSource::Index(index) => usize::from(index),
    };
    let record = part.town(town.faction());
    let Some((record, (line, step))) = record.zip(part.line_step(index)) else {
        return Vec::new();
    };
    let count = town.available(index);
    (0..=step)
        .rev()
        .map_while(|step| part.index_of(line, step))
        .map_while(|at| part.index_creature(record, at))
        .map(|creature| (creature, count))
        .collect()
}

/// Checks a purchase of `amount` `creature`s from `source` of `town` (TWN-REC-001, -002; E09
/// design §50), the town's part of it, before the game's room and treasury: the creature one of
/// [`recruit_stock`]'s ([`RecruitError::NotOffered`]), then the amount from 1 to its count
/// ([`RecruitError::Amount`]).
///
/// # Errors
///
/// The two refusals above.
// rule: TWN-REC-001, TWN-REC-002
pub fn check_recruit(
    town: &Town,
    part: &TownRuleset,
    source: RecruitSource,
    (creature, amount): (CreatureTypeId, u32),
) -> Result<(), RecruitError> {
    let stock = recruit_stock(town, part, source);
    let &(_, count) = stock
        .iter()
        .find(|&&(sold, _)| sold == creature)
        .ok_or(RecruitError::NotOffered(creature))?;
    if (1..=u32::from(count)).contains(&amount) {
        Ok(())
    } else {
        Err(RecruitError::Amount(amount))
    }
}

/// `town` after a purchase of `amount` creatures from `source` (TWN-REC-001, -002; E09 design §50,
/// §51), which [`check_recruit`] accepted: the index's one count lowered by the amount, whichever
/// of its creatures was bought; the Portal's count lowered, its creature kept until a draw sets it
/// again (the original's +0x3C stays). Saturating: a purchase never drives a count below 0.
// rule: TWN-REC-001, TWN-REC-002
pub fn recruit(town: &Town, source: RecruitSource, amount: u32) -> Town {
    let lowered = |count: u16| count.saturating_sub(u16::try_from(amount).unwrap_or(u16::MAX));
    match source {
        RecruitSource::Index(index) => {
            let index = usize::from(index);
            town.with_available(index, lowered(town.available(index)))
        }
        RecruitSource::Portal => town.with_portal(town.portal().map(|mut held| {
            held.count = lowered(held.count);
            held
        })),
    }
}

#[cfg(test)]
mod tests;
