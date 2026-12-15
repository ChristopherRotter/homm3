//! The week's and the month's growth of a town (E09 increment 3, design note §42, §43; survey
//! `E09-growth.md` §2, §3): the week's kind ([`WeekKind`], the town crate's type, held by the
//! game beside its month's kind), what a week adds to a town's counts (TWN-GRO-003) and what a
//! month's kind does to them ([`MonthGrowth`], TWN-GRO-004). Pure functions over one town; the
//! game computes each town's [`GrowthInputs`] and calls them in `TownId` order (E09 T26a). The
//! week's kind is drawn here from the towns' stream the game gives ([`draw_week`], TWN-GRO-002,
//! E09 T26a2); the month's kind is the game's (GAM-CAL-003).

use h3_content::{CREATURE_MONTH_EXACT, CreatureTypeId, NEUTRAL_PLAGUE_FULL_GROWTH, Ruleset};
use h3_contracts::TownId;
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use crate::growth::{GrowthInputs, TownGrowth};
use crate::record::{MAX_AVAILABLE, Town};
use crate::ruleset::{MAX_STEPS, TownRecord, TownRuleset};
use crate::store::Towns;

/// The week's kind (E09 design §42; the original's +0x1F63C kind with its two creatures and
/// bonus, `new_day_week_events` 0x4C8780): what a dwelling of the week's creatures grows more.
/// The game draws it on a week's first day (TWN-GRO-002) and keeps it beside its month's kind;
/// the game's first week is [`WeekKind::Normal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeekKind {
    /// A normal week: no creature grows more.
    #[default]
    Normal,
    /// A creature's week (the original's kind 1): a dwelling of that creature alone grows the
    /// part's [`crate::WeekParams::creature_bonus`] more (the original's 5).
    Creature(CreatureTypeId),
    /// A building's week (the original's kind 2, the Deity of Fire's; a building of role
    /// `week_of`): a dwelling of any of its line's creatures grows `bonus` more (the line's base
    /// creature's core growth, the Imp's 15).
    Of {
        /// The line's creatures by step, the base first (E09 T91d2, design §169: a capacity of
        /// [`MAX_STEPS`], none past the line's last step; SoD: the base and its upgrade).
        creatures: [Option<CreatureTypeId>; MAX_STEPS],
        /// What a dwelling of any of them grows more.
        bonus: u16,
    },
}

impl WeekKind {
    /// A building's week of `creatures`, a line's steps from the base (past [`MAX_STEPS`] left
    /// out), and `bonus`.
    pub fn of(creatures: impl IntoIterator<Item = CreatureTypeId>, bonus: u16) -> Self {
        let mut steps = [None; MAX_STEPS];
        for (at, creature) in steps.iter_mut().zip(creatures) {
            *at = Some(creature);
        }
        Self::Of {
            creatures: steps,
            bonus,
        }
    }

    /// A building's week's creatures as listed (E09 T91e, design §169): its line's steps from the
    /// base to the last present one, at least two (SoD's two: the base and its upgrade, none
    /// without one), what the hash writes and the wire lists; none for another kind.
    pub fn steps(&self) -> &[Option<CreatureTypeId>] {
        match self {
            Self::Normal | Self::Creature(_) => &[],
            Self::Of { creatures, .. } => {
                let present = creatures.iter().rposition(Option::is_some);
                let listed = present.map_or(0, |last| last + 1).max(2);
                creatures.get(..listed).unwrap_or(creatures)
            }
        }
    }

    /// Whether `creature` is one of the week's: a creature's week its creature, a building's
    /// any of its line's.
    pub fn names(&self, creature: CreatureTypeId) -> bool {
        match self {
            Self::Normal => false,
            Self::Creature(c) => *c == creature,
            Self::Of { creatures, .. } => creatures.contains(&Some(creature)),
        }
    }

    /// What a dwelling of one of the week's creatures grows more, with `part`'s parameters (a
    /// part without parameters: a creature's week none).
    pub fn bonus(&self, part: &TownRuleset) -> u16 {
        match self {
            Self::Normal => 0,
            Self::Creature(_) => part.params().map_or(0, |p| p.week.creature_bonus),
            Self::Of { bonus, .. } => *bonus,
        }
    }
}

impl CanonicalHash for WeekKind {
    /// 0 a normal week; 1 a creature's with its id; 2 a building's with its creatures (each an
    /// option) to its last present step, at least two (E09 T91d2, design §169: SoD's two
    /// options, its bytes unchanged), and its bonus (E09 design §42).
    fn hash_into(&self, h: &mut StateHasher) {
        match self {
            Self::Normal => h.write_u8(0),
            Self::Creature(creature) => {
                h.write_u8(1);
                creature.hash_into(h);
            }
            Self::Of { bonus, .. } => {
                h.write_u8(2);
                for creature in self.steps() {
                    creature.hash_into(h);
                }
                h.write_u16(*bonus);
            }
        }
    }
}

/// The creatures a creature's week may name (TWN-GRO-002; E09 design §42, survey `E09-growth.md`
/// §2 point 2): every record's lines' creatures in `part`'s order, each line's base then its
/// higher steps; on a Restoration of Erathia map (`roe`) only the records with
/// [`TownRecord::roe`] (the original's creatures below 118 but the elementals: Conflux's left
/// out). A creature without a record (a neutral) never comes; upgrades do. Derived when the part
/// is built.
// rule: TWN-GRO-002
pub fn week_creatures(part: &TownRuleset, roe: bool) -> &[CreatureTypeId] {
    &part.week_draw().creatures[usize::from(roe)]
}

/// The week a town's standing building of role `week_of` makes (TWN-GRO-002; E09 design §42,
/// survey `E09-growth.md` §2 point 3: the Deity of Fire's, the original's kind 2): its line's
/// creatures by step (§169; SoD: the level's base creature and upgrade), the bonus the base's
/// growth in `core` (the Imp's 15). None without such a building standing or without the
/// faction's record in `part`.
// rule: TWN-GRO-002
pub fn building_week(town: &Town, part: &TownRuleset, core: &Ruleset) -> Option<WeekKind> {
    let faction = town.faction();
    let record = part.town(faction)?;
    let &(_, building, line) = part
        .week_draw()
        .buildings
        .iter()
        .find(|&&(f, ..)| f == faction)?;
    if !town.built().contains(building) || !town.standing(record).contains(building) {
        return None;
    }
    // The compile's check: a `week_of` line is one of the record's.
    usize::from(line)
        .checked_sub(1)
        .and_then(|index| record.creatures.get(index))
        .map(|line| {
            let bonus = core.creature(line.base()).map_or(0, |c| c.growth);
            WeekKind::of(line.steps.iter().copied(), bonus)
        })
}

/// The week's kind on a week's first day (TWN-GRO-002; E09 design §42, survey `E09-growth.md` §2,
/// the original's `new_day_week_events` 0x4C8780), from the towns' stream `draws`: unless the week
/// is a month's first (`month_first`), a creature's week with the part's
/// [`crate::WeekParams::creature_chance`] (`below(denominator)` under the numerator: the
/// original's `random_between(1, 4)` at 1), its creature `below(n)` of the `n`
/// [`week_creatures`] (by `roe`); then the first town of `towns` in `TownId` order with a
/// standing building of role `week_of`, of any owner, makes the week that building's
/// ([`building_week`]), the draw kept or not (the original's order: drawn, then overwritten, the
/// month's first week too). A part without the growth's parameters, or without a creature to
/// name, draws no creature.
// rule: TWN-GRO-002
pub fn draw_week(
    towns: &Towns,
    part: &TownRuleset,
    core: &Ruleset,
    roe: bool,
    month_first: bool,
    draws: &mut Rng,
) -> WeekKind {
    let mut kind = WeekKind::Normal;
    if let Some(params) = part.params().filter(|_| !month_first) {
        let [numerator, denominator] = params.week.creature_chance.map(u32::from);
        let creatures = week_creatures(part, roe);
        let n = u32::try_from(creatures.len()).unwrap_or(u32::MAX);
        if draws.below(denominator) < numerator && n > 0 {
            let pick = usize::try_from(draws.below(n)).unwrap_or(usize::MAX);
            kind = creatures
                .get(pick)
                .map_or(WeekKind::Normal, |&c| WeekKind::Creature(c));
        }
    }
    if part.week_draw().buildings.is_empty() {
        return kind;
    }
    (0..=u16::MAX)
        .map(TownId::new)
        .map_while(|id| towns.get(id))
        .find_map(|town| building_week(town, part, core))
        .unwrap_or(kind)
}

/// What a month's kind does to the towns' counts (E09 design §43, TWN-GRO-004): the game maps
/// its own month's kind (GAM-CAL-003) to it one to one. *Agent's call* (E09 T25b1, change
/// freely): the town crate's own type, as the month's kind stays the game's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MonthGrowth {
    /// A normal month: the counts as they are.
    #[default]
    Normal,
    /// A creature's month: the counts of that creature double.
    Creature(CreatureTypeId),
    /// The Plague: every growing count loses its growth, then halves.
    Plague,
}

/// `town`'s counts after each index's `f(count, growth)`, for the indexes whose growth (TWN-GRO-001
/// with `inputs`) is above 0, each held at [`MAX_AVAILABLE`]; the rest of the town kept (the
/// original's loops over the indexes, `town_week_growth` 0x5BFDD0 and `new_month` 0x4C8F40).
fn each_growing(
    town: &Town,
    growths: &TownGrowth<'_>,
    core: &Ruleset,
    inputs: &GrowthInputs,
    f: impl Fn(usize, u32, u32) -> u32,
) -> Town {
    // The growing indexes alone, in index order, written into one copy (E09 T91d1).
    let mut next = town.clone();
    let mut growing = growths.growing();
    while growing != 0 {
        let index = usize::try_from(growing.trailing_zeros()).unwrap_or(usize::MAX);
        growing &= growing - 1;
        let g = growths.at(core, index, inputs);
        if g == 0 {
            continue;
        }
        let count = f(index, u32::from(town.available(index)), u32::from(g));
        let count = u16::try_from(count.min(u32::from(MAX_AVAILABLE))).unwrap_or(MAX_AVAILABLE);
        next.set_available(index, count);
    }
    next
}

/// `town` after a week's growth (TWN-GRO-003; E09 design §42, survey `E09-growth.md` §2, the
/// original's `town_week_growth` 0x5BFDD0) in the week of `kind`, with its faction's record in
/// `part`, the growths in `core` and the game's `inputs`: each index whose growth g is above 0
/// gains g, + the week's [`WeekKind::bonus`] when the index's creature is one of the week's
/// ([`WeekKind::names`]), halved (truncated, after the bonus) in a town without an owner, the
/// count held at [`MAX_AVAILABLE`] (`TWN-QUIRK-8`). The Portal is untouched; a faction without a
/// record in `part` grows nothing.
// rule: TWN-GRO-003
pub fn week_growth(
    town: &Town,
    part: &TownRuleset,
    core: &Ruleset,
    kind: &WeekKind,
    inputs: &GrowthInputs,
) -> Town {
    let Some(growths) = TownGrowth::of(town, part) else {
        return town.clone();
    };
    let (record, bonus) = (growths.record(), u32::from(kind.bonus(part)));
    each_growing(town, &growths, core, inputs, |index, count, g| {
        let named = part
            .index_creature(record, index)
            .is_some_and(|c| kind.names(c));
        let added = if named { g + bonus } else { g };
        count + if inputs.owned { added } else { added / 2 }
    })
}

/// Whether a creature's month of `creature` doubles the count at `index` of `record` (`part`'s
/// index, [`TownRuleset::line_step`]): with `exact` only when the index's creature is the
/// month's (the original's), else when the month's is any of the index's line's creatures
/// (VCMI 1.7.5's level rule, `TWN-QUIRK-10` off; read by line since E09 T91d2).
fn doubles(
    (part, record): (&TownRuleset, &TownRecord),
    index: usize,
    creature: CreatureTypeId,
    exact: bool,
) -> bool {
    if exact {
        return part.index_creature(record, index) == Some(creature);
    }
    part.line_step(index)
        .and_then(|(line, _)| record.creatures.get(usize::from(line) - 1))
        .is_some_and(|l| l.step_of(creature).is_some())
}

/// `town` after a month's start of `month` (TWN-GRO-004; E09 design §43, survey `E09-growth.md`
/// §3, the original's `new_month` 0x4C8F40 at its towns), after the week's growth of the
/// month's first week, of `week`, with its faction's record in `part`, the growths and the quirk
/// flags in `core` and the game's `inputs`; each index whose growth g (TWN-GRO-001, unhalved, no
/// week's bonus) is above 0:
///
/// - a creature's month of c, unless `week` is a building's ([`WeekKind::Of`]: the month is then
///   its line's base creature's, which spawns on the map and doubles no count): the count
///   doubles, held at [`MAX_AVAILABLE`] (`TWN-QUIRK-8`), when the index's creature is c; with
///   `quirk.town.creature_month_exact` off when c is any of the index's line's creatures
///   (`TWN-QUIRK-10`; SoD: either of the level's);
/// - the Plague: the count less g (at least 0), then halved (truncated); with
///   `quirk.town.neutral_plague_full_growth` off a town without an owner loses g ÷ 2 (what its
///   week added), so every town keeps half of its count before the week (`TWN-QUIRK-9`).
///
/// A normal month, the Portal and the other indexes are untouched; a faction without a record in
/// `part` keeps its counts.
// rule: TWN-GRO-004
pub fn month(
    town: &Town,
    part: &TownRuleset,
    core: &Ruleset,
    month: MonthGrowth,
    week: &WeekKind,
    inputs: &GrowthInputs,
) -> Town {
    let Some(growths) = TownGrowth::of(town, part) else {
        return town.clone();
    };
    let (record, quirks) = (growths.record(), core.quirks());
    match month {
        MonthGrowth::Normal => town.clone(),
        MonthGrowth::Creature(_) if matches!(week, WeekKind::Of { .. }) => town.clone(),
        MonthGrowth::Creature(creature) => {
            let exact = quirks.is_enabled(CREATURE_MONTH_EXACT);
            each_growing(town, &growths, core, inputs, |index, count, _| {
                if doubles((part, record), index, creature, exact) {
                    count * 2
                } else {
                    count
                }
            })
        }
        MonthGrowth::Plague => {
            let full = inputs.owned || quirks.is_enabled(NEUTRAL_PLAGUE_FULL_GROWTH);
            each_growing(town, &growths, core, inputs, |_, count, g| {
                count.saturating_sub(if full { g } else { g / 2 }) / 2
            })
        }
    }
}

#[cfg(test)]
mod tests;
