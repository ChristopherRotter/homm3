//! The town's creature upgrade, the town's part (TWN-UPG-001; E09 T70, the town epic's design note
//! §131, decisions 234, 245 (9a, 9b), 248; survey `E09-hero-buildings.md` §8, the original's
//! `creature_dialog` 0x4C6C50 and `upgrade_cost` 0x54E750; by line and step since E09 T91d2,
//! §169): a stack whose creature is a step of the town faction's creature line below the line's
//! highest step whose dwelling was ever built becomes that step's creature, whole, its count
//! kept, for the cost difference times the count (SoD: a level's base creature becomes its
//! upgrade once the upgraded dwelling was ever built); since E09 T92d a stack of a hero whose
//! specialty upgrades its creature (Gelu's, Dracon's: HER-ADV-010) its specialty's target too
//! ([`upgrade_targets`]). The town context says which creatures a town upgrades and into what,
//! and the price; the game checks the army, the stack and the treasury, pays and changes the stack
//! (ADR-0028 point 6).

use h3_content::{CreatureTypeId, ResourceId, Ruleset};
use h3_heroes::HeroDetails;

use crate::building::BuildingSet;
use crate::record::Town;
use crate::ruleset::{MAX_LINES, MAX_STEPS, TownRecord, TownRuleset, UpgradeRoles};

/// The bits of a line in [`TownUpgrades`]' steps (E09 T91d2): one a step, [`MAX_STEPS`].
pub(crate) const LINE_BITS: u32 = 4;

const _: () = assert!(MAX_STEPS as u32 <= LINE_BITS);
// Every line of a record within the `u64` (E09 T91d2b: `MAX_LINES`).
const _: () = assert!(MAX_LINES as u32 * LINE_BITS <= u64::BITS);

/// The bits of a line's steps in a line's [`LINE_BITS`].
const LINE_MASK: u64 = (1 << LINE_BITS) - 1;

/// What a town upgrades (TWN-UPG-001; E09 T70, design §131; survey §8.2; T91d2, §169), read by
/// [`Self::target`]: its faction's record and the steps past 0 whose dwelling it ever built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownUpgrades<'a> {
    /// The town's faction's record; none for a faction without one or a town that ever built no
    /// dwelling past step 0.
    record: Option<&'a TownRecord>,
    /// The steps past 0 whose dwelling the town ever built, [`LINE_BITS`] a line (line `at + 1`
    /// at bits `4 at` to `4 at + 3`, a bit a step: a line's highest bit its highest built step).
    steps: u64,
}

/// The highest step of the line steps `nibble` holds (not 0).
const fn top(nibble: u64) -> usize {
    (u64::BITS - 1 - nibble.leading_zeros()) as usize
}

impl<'a> TownUpgrades<'a> {
    /// A town that upgrades nothing.
    pub const NONE: Self = Self {
        record: None,
        steps: 0,
    };

    /// Whether the town upgrades no creature: it ever built no dwelling past step 0 (most towns
    /// of a listing early in a game).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.steps == 0
    }

    /// The creature a stack of `creature` becomes at the town (TWN-UPG-001; survey §8.2, the
    /// original's test 0x4C6C89 to 0x4C6D58 with `creature_upgrade` 0x47B1A0; §169 by line and
    /// step): the creature of the highest step whose dwelling was ever built of the line in the
    /// town's faction's record of which `creature` is a lower step (built today included: no day
    /// mark; the base dwelling and the hordes not tested; a superseded one counts, as every
    /// ever-built building; SoD: a level's base creature its upgrade). None for any other
    /// creature: another faction's, the line's highest built step's own or a higher one's, a
    /// neutral, a line without a dwelling past step 0 ever built. The original's game version 0
    /// (RoE) leaves out the four elementals, which only a Conflux town, never on an RoE map,
    /// upgrades. A hero's specialty of type 6 (Gelu's, Dracon's), which replaces the target in
    /// the town screen, is not the town's: [`upgrade_targets`] (E09 T92d).
    // rule: TWN-UPG-001
    #[must_use]
    pub fn target(&self, creature: CreatureTypeId) -> Option<CreatureTypeId> {
        self.level_target(creature).map(|(_, target)| target)
    }

    /// [`Self::target`] with the line's place in the record, from 0 (the legal listing keeps a
    /// stack's line and reads its target back by [`Self::line_target`]). The lines the town
    /// upgrades in are walked alone, in the record's order (`bench-check`'s `legal-towns-36`).
    #[must_use]
    pub fn level_target(&self, creature: CreatureTypeId) -> Option<(u8, CreatureTypeId)> {
        let record = self.record?;
        let mut lines = self.steps;
        while lines != 0 {
            let at = lines.trailing_zeros() / LINE_BITS;
            let nibble = (self.steps >> (at * LINE_BITS)) & LINE_MASK;
            lines &= !(LINE_MASK << (at * LINE_BITS));
            let top = top(nibble);
            // A line the record lacks (the compile keeps a dwelling's line the record's) is
            // passed over.
            let line = record.creatures.get(at as usize);
            if let Some(line) = line
                && line
                    .steps
                    .get(..top)
                    .unwrap_or_default()
                    .contains(&creature)
            {
                // `at` below 16: a `u64`'s lines of four bits.
                return line.steps.get(top).map(|&target| (at as u8, target));
            }
        }
        None
    }

    /// The creature a lower step of the record's line at place `at` (from 0) becomes at the town
    /// ([`Self::level_target`]'s target for that line): the line's highest step whose dwelling
    /// was ever built; none for a line without one past step 0.
    #[must_use]
    pub fn line_target(&self, at: u8) -> Option<CreatureTypeId> {
        let record = self.record?;
        let shift = u32::from(at) * LINE_BITS;
        let nibble = self.steps.checked_shr(shift).unwrap_or(0) & LINE_MASK;
        let line = record.creatures.get(usize::from(at))?;
        (nibble != 0)
            .then(|| line.steps.get(top(nibble)).copied())
            .flatten()
    }
}

/// What a town of `record` whose ever-built set is `built` upgrades, its record's dwellings past
/// step 0 `roles` ([`town_upgrades`], [`crate::service_offers`]): each of them ever built sets its
/// line's step bit, the town's other buildings not walked.
pub(crate) fn upgrades_of<'a>(
    record: &'a TownRecord,
    roles: &UpgradeRoles,
    built: BuildingSet,
) -> TownUpgrades<'a> {
    let mut ids = built.intersection(roles.any).bits();
    if ids == 0 {
        return TownUpgrades::NONE;
    }
    let mut steps = 0;
    while ids != 0 {
        let id = ids.trailing_zeros() as usize;
        ids &= ids - 1;
        steps |= 1 << roles.bits[id];
    }
    TownUpgrades {
        record: Some(record),
        steps,
    }
}

/// What `town` upgrades, with its faction's record in `part` ([`TownUpgrades`]; TWN-UPG-001, E09
/// T70): the part's derived dwellings past step 0 read against the town's ever-built set, no
/// building of the town walked (the legal listing asks every owned town with a stack,
/// `bench-check`'s `legal-towns-36`).
// rule: TWN-UPG-001
pub fn town_upgrades<'a>(town: &Town, part: &'a TownRuleset) -> TownUpgrades<'a> {
    part.town_with_upgrade_roles(town.faction())
        .map_or(TownUpgrades::NONE, |(record, roles)| {
            upgrades_of(record, roles, town.built())
        })
}

/// The targets a stack of `creature` may be upgraded into at a town that upgrades as `upgrades`,
/// the stack of `hero`'s army (the town's visitor's or its garrison hero's; none for the town's
/// own garrison) (TWN-UPG-001, HER-ADV-010; E09 T92d, survey `E09-hero-buildings.md` §8.2 point 4
/// and §13.3 point 9): first the hero's specialty's ([`h3_heroes::upgrade_specialty`]: Gelu's
/// Archers, Marksmen, Wood Elves and Grand Elves into Sharpshooters), then the town's
/// ([`TownUpgrades::target`]), none where it equals the first. The original's `creature_dialog`
/// 0x4C6D5B to 0x4C6DEB tests the specialty whatever the town's test gave (its faction, its
/// dwellings) and replaces the town's target with it, so its town screen, which passes the row's
/// hero, offers the first, and its Kingdom Overview, which passes none, the town's: either is the
/// command's (§13.3 point 9; VCMI offers both).
// rule: TWN-UPG-001
#[must_use]
pub fn upgrade_targets(
    upgrades: &TownUpgrades<'_>,
    hero: Option<&HeroDetails>,
    core: &Ruleset,
    creature: CreatureTypeId,
) -> [Option<CreatureTypeId>; 2] {
    let specialty = hero
        .and_then(|details| h3_heroes::upgrade_specialty(details, core))
        .and_then(|effect| effect.upgrade_target(core, creature));
    let town = upgrades.target(creature).filter(|&t| Some(t) != specialty);
    [specialty, town]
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
