//! A town's growth (E09 increment 3, design note §41, §46; survey `E09-growth.md` §1, §6): a
//! dwelling's growth a week (TWN-GRO-001) from the town and the inputs the game computes
//! ([`GrowthInputs`]), a dwelling's first creatures when it is built (TWN-GRO-005) and since E09
//! T26a1 a town event's creatures (TWN-EVT-004), since E24 M7 R6 with those added
//! ([`added_creatures`]). The week and the month read them (`week.rs`, E09 T25b1), a neutral
//! town's garrison week and the Portal's draw too (T25b2).

use h3_content::{CreatureTypeId, Ruleset, TOWN_GROWTH_LEVELS};
use h3_contracts::FortLevel;

use crate::building::BuildingSet;
use crate::derive::Roles;
use crate::record::{MAX_AVAILABLE, Town};
use crate::ruleset::{Dwelling, Horde, MAX_CREATURE_INDEXES, TownRecord, TownRuleset};
use crate::setup::indexed;
use crate::siege::fort;

/// What a town's growth reads beside the town (E09 design §41), computed by the game once per
/// town and step: its owner's share of the Statue of Legion, its heroes' Legion pieces, its owner's
/// dwellings on the map. A neutral town's are [`GrowthInputs::NEUTRAL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GrowthInputs {
    /// Whether the town has an owner (the adventure's).
    pub owned: bool,
    /// The share a week more, in basis points of the base and the castle's: the highest
    /// `owner_town_growth` among the owner's heroes (the Statue of Legion's 5 000,
    /// `player_hero_wears_artifact` 0x4BACB0); read only for an owned town.
    pub share_bp: u16,
    /// What each creature level grows more, from level 1 (the Legion's capacity,
    /// `h3_content::TOWN_GROWTH_LEVELS`; E09 T91d1): the town's heroes' `town_growth`, each hero
    /// once (the Legion's pieces, `town_legion_growth`), a line's by its level; read only for an
    /// owned town.
    pub legion: [u16; TOWN_GROWTH_LEVELS as usize],
    /// What each creature index grows more (the part's [`TownRuleset::index_of`], E09 T91d1): the
    /// owner's dwellings on the map whose kind's first creature is the index's (a base creature's
    /// at its upgrade's index too; the original's +0x118).
    pub dwellings: [u16; MAX_CREATURE_INDEXES],
}

impl GrowthInputs {
    /// A neutral town's inputs: no owner, nothing more.
    pub const NEUTRAL: Self = Self {
        owned: false,
        share_bp: 0,
        legion: [0; TOWN_GROWTH_LEVELS as usize],
        dwellings: [0; MAX_CREATURE_INDEXES],
    };
}

/// The bit of the creature index of `line` (from 1) and `step` in `part`
/// ([`TownRuleset::index_of`]) in a set of indexes (one bit each, [`MAX_CREATURE_INDEXES`]); none
/// for a line or step the part lacks.
fn index_bit(part: &TownRuleset, line: u8, step: u8) -> u32 {
    part.index_of(line, step).map_or(0, |index| 1 << index)
}

/// The creature indexes of `part` whose dwelling (a building of role `dwelling`) is ever built in
/// `roles`' town, a bit per index.
fn ever_dwellings(roles: &Roles<'_>, part: &TownRuleset) -> u32 {
    roles
        .built_roles()
        .filter_map(|(_, r)| r.dwelling)
        .fold(0, |set, d| set | index_bit(part, d.line, d.step))
}

/// What a town's growth reads of the town, read once for its indexes (E09 T26a1: one pass over
/// its buildings, where a pass per index cost the day's step of a week's start 2 to 3 times over,
/// `day-start-builds-36`).
pub(crate) struct TownGrowth<'a> {
    /// The town part: its indexes.
    part: &'a TownRuleset,
    /// The faction's record.
    record: &'a TownRecord,
    /// The indexes that may grow: their dwelling ever built and no higher step's of their line
    /// ([`Self::growing`]).
    growing: u32,
    /// The indexes with a horde ever built.
    hordes: u32,
    /// Whether a `grail` building is ever built.
    grail: bool,
    /// The standing fort level.
    fort: FortLevel,
}

impl<'a> TownGrowth<'a> {
    /// `town` read with its faction's record in `part`; none without one.
    pub(crate) fn of(town: &Town, part: &'a TownRuleset) -> Option<Self> {
        let roles = Roles::of(town, part);
        let record = roles.record()?;
        let (mut dwellings, mut hordes, mut grail) = (0, 0, false);
        for (_, r) in roles.built_roles() {
            if let Some(Dwelling { line, step }) = r.dwelling {
                dwellings |= index_bit(part, line, step);
            }
            if let Some(Horde { line, step }) = r.horde {
                hordes |= index_bit(part, line, step);
            }
            grail |= r.grail;
        }
        Some(Self {
            part,
            record,
            growing: growing(part, dwellings),
            hordes,
            grail,
            fort: fort(&roles),
        })
    }

    /// The growth at `index` ([`growth`]'s rule) with `inputs` and the growths in `core`.
    pub(crate) fn at(&self, core: &Ruleset, index: usize, inputs: &GrowthInputs) -> u16 {
        let Some((line, step)) = self.part.line_step(index) else {
            return 0;
        };
        // An index below the part's `indexes()`, at most `MAX_CREATURE_INDEXES` (a `u32` set).
        if self.growing & 1 << index == 0 {
            return 0;
        }
        let line = self.record.creatures.get(usize::from(line) - 1);
        let creature = line.and_then(|l| {
            let info = l.step(step).and_then(|c| core.creature(c));
            info.map(|info| (l.level, info))
        });
        let Some((level, info)) = creature else {
            return 0;
        };
        let g = u64::from(info.growth);
        let castle = match self.fort {
            FortLevel::Castle => g,
            FortLevel::Citadel => g / 2,
            FortLevel::None | FortLevel::Fort => 0,
        };
        let mut sum = g + castle;
        if inputs.owned {
            // A level past the Legion's capacity grows no Legion (`TOWN_GROWTH_LEVELS`).
            let legion = inputs.legion.get(usize::from(level).wrapping_sub(1));
            let legion = legion.copied().unwrap_or(0);
            sum += (g + castle) * u64::from(inputs.share_bp) / 10_000 + u64::from(legion);
        }
        if self.hordes & 1 << index != 0 {
            sum += u64::from(info.horde_growth);
        }
        sum += u64::from(inputs.dwellings.get(index).copied().unwrap_or(0));
        if self.grail {
            sum += sum / 2;
        }
        u16::try_from(sum.min(u64::from(MAX_AVAILABLE))).unwrap_or(MAX_AVAILABLE)
    }

    /// The faction's record.
    pub(crate) const fn record(&self) -> &'a TownRecord {
        self.record
    }

    /// The indexes [`Self::at`] may grow, a bit each: those whose dwelling is ever built but an
    /// index whose line has a higher step's dwelling ever built (rule 1 of [`growth`]); the walks
    /// over a town's indexes visit these alone (E09 T91d1).
    pub(crate) const fn growing(&self) -> u32 {
        self.growing
    }
}

/// The indexes of `part` in `dwellings` (a bit each, the dwellings ever built) that no higher step
/// of their line has in it (E09 T91d2: a line grows at its highest ever-built step alone). A step
/// `k` above an index is `k × lines` bits above it ([`TownRuleset::index_of`]), so each step's
/// shift down marks the indexes it supersedes.
// stub: TWN-STUB-29 (a line's steps past the first upgrade a chain, each above the lower)
fn growing(part: &TownRuleset, dwellings: u32) -> u32 {
    let lines = u32::from(part.lines());
    let superseded = (1..u32::from(part.steps()))
        .map(|k| dwellings.checked_shr(k * lines).unwrap_or(0))
        .fold(0, |set, above| set | above);
    dwellings & !superseded
}

/// What the dwelling at `index` of `town` grows a week (TWN-GRO-001; E09 design §41, survey
/// `E09-growth.md` §1, the original's `town_dwelling_growth`), with the town's faction's record in
/// `part`, the creatures' growths in `core` and the game's `inputs`, summed in the original's
/// order and held at [`MAX_AVAILABLE`]:
///
/// 1. none without the index's dwelling ever built (a building of role `dwelling` of its line and
///    step, [`TownRuleset::line_step`]), and none where a higher step's dwelling of its line is
///    ever built (the line grows at its highest ever-built step; SoD: the upgrade's index);
/// 2. g, the index's creature's core `growth`;
/// 3. the castle's: + g with a standing fort level 3, + g ÷ 2 with level 2;
/// 4. for an owned town: + (g + the castle's) × `share_bp` ÷ 10 000 (truncated: the Statue's
///    5 000 is the original's ÷ 2), + the `legion` of the line's level;
/// 5. + the index's creature's `horde_growth` with a horde of the index ever built;
/// 6. + the index's `dwellings`;
/// 7. with a `grail` building ever built, + the sum so far ÷ 2 (truncated).
///
/// 0 for a faction without a record in `part`, an index from the part's
/// [`TownRuleset::indexes`] or a creature the core lacks.
// rule: TWN-GRO-001
pub fn growth(
    town: &Town,
    part: &TownRuleset,
    core: &Ruleset,
    index: usize,
    inputs: &GrowthInputs,
) -> u16 {
    TownGrowth::of(town, part).map_or(0, |g| g.at(core, index, inputs))
}

/// `town` with the first creatures of the dwellings among `new`, buildings just made ever built
/// (TWN-GRO-005; E09 design §46, §40: the original's `town_build`, in id order; §169 by line and
/// step), of `record` (its faction's in `part`, whose indexes count), the growths in `core`: each
/// base dwelling first, in index order, sets its index's count to its creature's growth (the count
/// before overwritten); then each dwelling of a higher step, in id order, sets its index's count
/// to its line's lower steps' counts, summed (held at [`MAX_AVAILABLE`]), and theirs to 0 (SoD:
/// the upgraded dwelling takes its base's). A horde adds nothing at once; a creature the core
/// lacks gives 0.
// rule: TWN-GRO-005
pub(crate) fn first_creatures(
    town: Town,
    part: &TownRuleset,
    record: &TownRecord,
    core: &Ruleset,
    new: BuildingSet,
) -> Town {
    // Each new dwelling's line and step and its own index (the compile's check: the part's).
    let dwellings = |upgraded: bool| {
        indexed(record)
            .filter(move |(id, _)| new.contains(*id))
            .filter_map(move |(_, b)| b.roles.dwelling.filter(|d| (d.step != 0) == upgraded))
            .filter_map(|d| part.index_of(d.line, d.step).map(|index| (d, index)))
    };
    let base = dwellings(false).fold(town, |town, (_, index)| {
        let growth = part
            .index_creature(record, index)
            .and_then(|c| core.creature(c))
            .map_or(0, |c| c.growth);
        town.with_available(index, growth)
    });
    dwellings(true).fold(base, |town, (d, index)| {
        let lower = (0..d.step).filter_map(|step| part.index_of(d.line, step));
        let (sum, town) = lower.fold((0_u16, town), |(sum, town), from| {
            let count = town.available(from);
            (sum.saturating_add(count), town.with_available(from, 0))
        });
        town.with_available(index, sum.min(MAX_AVAILABLE))
    })
}

/// `town` with a town event's `creatures` by line, from line 1 (TWN-EVT-004; E09 design §46,
/// §169, survey `E09-construction.md` §8.4, the original's `town_events_apply` 0x5BFEB0, after the
/// event's buildings; the map's slot of level `n` is line `n`, E09 T91d2b), with its faction's
/// record in `part`: each line's count added at the line's highest step whose dwelling is ever
/// built ([`TownRuleset::index_of`]; SoD: the upgraded dwelling's index, else the base's), else
/// lost (a line past the part's or without a dwelling ever built); held at [`MAX_AVAILABLE`]
/// (`TWN-QUIRK-8`: the original's 16-bit add wraps). The week's growth is not involved; a faction
/// without a record in `part` keeps its counts.
// rule: TWN-EVT-004
pub fn event_creatures(town: &Town, part: &TownRuleset, creatures: &[u16]) -> Town {
    if creatures.iter().all(|&count| count == 0) {
        return town.clone();
    }
    let ever = ever_dwellings(&Roles::of(town, part), part);
    (1..=u8::MAX)
        .zip(creatures)
        .fold(town.clone(), |next, (line, &count)| {
            let built = |index: &usize| ever & 1 << index != 0;
            let mut at = (0..part.steps())
                .rev()
                .filter_map(|step| part.index_of(line, step));
            let Some(index) = at.find(built) else {
                return next;
            };
            let added = next.available(index).saturating_add(count);
            next.with_available(index, added)
        })
}

/// The creatures `after` holds more of than `before`, a town event's added ones
/// ([`event_creatures`]; TWN-EVT-004, E24 M7 R6): per line of the town's faction's record in
/// `part`, in its order, the creature of the index whose count rose (an event raises one a line:
/// its highest step's ever built) with the rise, what the bound left of it; none for a faction
/// without a record.
// rule: TWN-EVT-004
pub fn added_creatures(
    part: &TownRuleset,
    (before, after): (&Town, &Town),
) -> impl Iterator<Item = (CreatureTypeId, u16)> {
    let rise = move |index: usize| {
        after
            .available(index)
            .saturating_sub(before.available(index))
    };
    part.town(after.faction())
        .into_iter()
        .flat_map(move |record| {
            (1..=part.lines()).filter_map(move |line| {
                (0..part.steps())
                    .filter_map(|step| part.index_of(line, step))
                    .find(|&index| rise(index) > 0)
                    .and_then(|index| {
                        let creature = part.index_creature(record, index);
                        creature.map(|creature| (creature, rise(index)))
                    })
            })
        })
}

#[cfg(test)]
mod tests;
