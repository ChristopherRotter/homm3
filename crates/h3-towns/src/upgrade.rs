//! The town's creature upgrade, the town's part (TWN-UPG-001; E09 T70, the town epic's design note
//! §131, decisions 234, 245 (9a, 9b), 248; survey `E09-hero-buildings.md` §8, the original's
//! `creature_dialog` 0x4C6C50 and `upgrade_cost` 0x54E750): a stack whose creature is the town
//! faction's base creature of a level whose upgraded dwelling was ever built becomes that level's
//! upgrade, whole, its count kept, for the cost difference times the count. The town context says
//! which creatures a town upgrades and into what, and the price; the game checks the army, the
//! stack and the treasury, pays and changes the stack (ADR-0028 point 6).

use h3_content::{CreatureTypeId, ResourceId, Ruleset};

use crate::building::BuildingSet;
use crate::record::Town;
use crate::ruleset::{TownRecord, TownRuleset, UpgradeRoles};

/// What a town upgrades (TWN-UPG-001; E09 T70, design §131; survey §8.2), read by
/// [`Self::target`]: its faction's record and the levels whose upgraded dwelling it ever built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownUpgrades<'a> {
    /// The town's faction's record; none for a faction without one or a town that ever built no
    /// upgraded dwelling.
    record: Option<&'a TownRecord>,
    /// The levels whose upgraded dwelling the town ever built, a bit per level (bit 0 level 1).
    levels: u8,
}

impl<'a> TownUpgrades<'a> {
    /// A town that upgrades nothing.
    pub const NONE: Self = Self {
        record: None,
        levels: 0,
    };

    /// Whether the town upgrades no creature: it ever built no upgraded dwelling (most towns of a
    /// listing early in a game).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.levels == 0
    }

    /// The creature a stack of `creature` becomes at the town (TWN-UPG-001; survey §8.2, the
    /// original's test 0x4C6C89 to 0x4C6D58 with `creature_upgrade` 0x47B1A0): the upgrade of the
    /// level whose base creature in the town's faction's record `creature` is, where the level's
    /// upgraded dwelling was ever built (built today included: no day mark; the base dwelling and
    /// the hordes not tested; a superseded one counts, as every ever-built building). None for
    /// any other creature: another faction's, an upgraded one, a neutral, a level without its
    /// upgraded dwelling or without an upgrade. The original's game version 0 (RoE) leaves out the
    /// four elementals, which only a Conflux town, never on an RoE map, upgrades. A hero's
    /// specialty of type 6 (Gelu's, Dracon's), which replaces the target in the town screen, is
    /// not the town's (`TWN-STUB-23`).
    // rule: TWN-UPG-001
    // stub: TWN-STUB-23
    #[must_use]
    pub fn target(&self, creature: CreatureTypeId) -> Option<CreatureTypeId> {
        self.level_target(creature).map(|(_, target)| target)
    }

    /// [`Self::target`] with the level's place in the record, from 0 (the legal listing keeps a
    /// stack's level and reads its target from the record, [`Self::record`]). The levels the
    /// town upgrades are walked alone (`bench-check`'s `legal-towns-36`).
    #[must_use]
    pub fn level_target(&self, creature: CreatureTypeId) -> Option<(u8, CreatureTypeId)> {
        let record = self.record?;
        let mut levels = self.levels;
        while levels != 0 {
            let at = levels.trailing_zeros();
            levels &= levels - 1;
            let found = record
                .creatures
                .get(usize::try_from(at).unwrap_or(usize::MAX))
                .filter(|level| level.base() == creature);
            if let Some(level) = found {
                let at = u8::try_from(at).unwrap_or(u8::MAX);
                return level.step(1).map(|target| (at, target));
            }
        }
        None
    }

    /// The town's faction's record, where the town upgrades something: a level's target is its
    /// `creatures`' upgrade at the level's place.
    #[must_use]
    pub const fn record(&self) -> Option<&'a TownRecord> {
        self.record
    }
}

/// What a town of `record` whose ever-built set is `built` upgrades, its record's upgraded
/// dwellings `roles` ([`town_upgrades`], [`crate::service_offers`]).
pub(crate) fn upgrades_of<'a>(
    record: &'a TownRecord,
    roles: &UpgradeRoles,
    built: BuildingSet,
) -> TownUpgrades<'a> {
    if !built.intersects(roles.any) {
        return TownUpgrades::NONE;
    }
    let levels = roles
        .by_level
        .iter()
        .zip(0..u8::BITS)
        .filter(|&(set, _)| built.intersects(*set))
        .fold(0, |levels, (_, at)| levels | 1 << at);
    TownUpgrades {
        record: Some(record),
        levels,
    }
}

/// What `town` upgrades, with its faction's record in `part` ([`TownUpgrades`]; TWN-UPG-001, E09
/// T70): the part's derived upgraded dwellings by level read against the town's ever-built set,
/// no building of the town walked (the legal listing asks every owned town with a stack,
/// `bench-check`'s `legal-towns-36`).
// rule: TWN-UPG-001
pub fn town_upgrades<'a>(town: &Town, part: &'a TownRuleset) -> TownUpgrades<'a> {
    part.town_with_upgrade_roles(town.faction())
        .map_or(TownUpgrades::NONE, |(record, roles)| {
            upgrades_of(record, roles, town.built())
        })
}

/// The price of upgrading `count` `creature`s into `target` (TWN-UPG-001; E09 T70, design §131;
/// survey §8.3, the original's `upgrade_cost` 0x54E750): for each resource of the target's cost,
/// in its order (the core's), max(0, the target's cost − the creature's) × the count, the whole
/// stack, no gold factor (the Hill Fort's ADV-HFT-002 scales its gold by level); a resource at 0
/// left out. **`TWN-QUIRK-26`** (T-31, fixed by construction): the original multiplies in 32
/// bits, so about 1.07 million Angels wrap the price negative and the "payment" adds resources;
/// here the product is taken in 64 bits and saturated to 32, above any treasury
/// (`h3_adventure::MAX_GAIN`, 2³¹ − 1), so such a price is refused, never paid.
// rule: TWN-UPG-001
pub fn upgrade_price(
    core: &Ruleset,
    (creature, target): (CreatureTypeId, CreatureTypeId),
    count: u32,
) -> impl Iterator<Item = (ResourceId, u32)> + '_ {
    let cost = |id: CreatureTypeId| core.creature(id).map_or(&[][..], |info| &info.cost[..]);
    let base = cost(creature);
    cost(target).iter().filter_map(move |&(resource, each)| {
        let less = base
            .iter()
            .find(|&&(r, _)| r == resource)
            .map_or(0, |&(_, b)| b);
        let more = u64::from(each.saturating_sub(less)) * u64::from(count);
        (more > 0).then(|| (resource, u32::try_from(more).unwrap_or(u32::MAX)))
    })
}

#[cfg(test)]
mod tests;
