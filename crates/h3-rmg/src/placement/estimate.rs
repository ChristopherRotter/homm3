//! What a layout is worth to the search: phase 1's objectives estimated ([`Estimate`]), from the
//! model's cells or from the map step 2 draws, and weighed by the configuration ([`Aims`]) into the
//! one thing layouts are compared by ([`Worth`]).

use super::cut::{ONE, Shape};
use super::problem::Problem;
use crate::objective::{LayoutObjective, WORST};
use crate::objectives::{AIMS, Objectives};
use crate::sea::DRY_WORST;

/// A connection between two zones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Meeting {
    /// Whether its zones stand on two levels.
    pub across: bool,
    /// How likely no land way and no gate can join its zones, of [`ONE`] ([`doubt`]).
    pub missed: i64,
    /// Whether its zones meet at all, as RMG-AIM-004 and -005 have it: any common border, or
    /// boxes that overlap.
    pub near: bool,
    /// How far apart its zones stand when they do not meet, in units.
    pub gap: i64,
}

/// How likely, about, a connection whose zones have `common` in common still ends in monoliths, of
/// [`ONE`]: 1 with nothing, 0 from `safe` on, the square of what is lacking between, so that a
/// search has a slope to follow.
pub const fn doubt(common: i64, safe: i64) -> i64 {
    let lacks = safe - common;
    if lacks <= 0 {
        return 0;
    }
    let share = lacks * ONE / safe;
    (share * share) >> ONE.ilog2()
}

/// What the objectives see of a layout beside its zones and connections, each of [`ONE`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ground {
    /// Level 0's share of water.
    pub water: i64,
    /// The share of the map's cells that are no zone's.
    pub no_zone: i64,
    /// The share of the zones' land outside its zone's largest piece; none: not looked at.
    pub pieces: Option<i64>,
    /// How unlike the players' starts are ([`unequal`]); none: nothing to compare, or not asked for.
    pub starts: Option<i64>,
}

/// How unlike the players' starts are served, by the ways between zones of these shapes; none where
/// nobody asks ([`Problem::starts`]). Of their land nothing, though it is half of the measure: the
/// repair gives every zone its share whatever the search leaves (RMG-ZON-015, RMG-ZON-016), and a
/// search that looks at it pays for what it gets anyway.
// rule: RMG-AIM-013
pub fn unequal(problem: &Problem, shape: impl Fn(usize) -> Shape) -> Option<i64> {
    let middle = |k: usize| {
        let Shape { land, middle, .. } = shape(k);
        (land > 0).then_some(middle)
    };
    let ways = problem.starts.ways(ONE as u32, middle)?;
    Some(i64::from(ways) / 2)
}

/// What a layout is expected to score, each objective a share of its worst, of [`ONE`]; none:
/// nothing to measure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Estimate {
    /// The connections whose zones do not meet: a shipyard or monoliths, whole or not
    /// (RMG-AIM-001 to -003, which nothing before step 6 tells apart).
    pub miss: Option<i64>,
    /// How far apart those zones stand, in map sides over all connections: a slope for a search
    /// to follow.
    pub gap: i64,
    /// RMG-AIM-004.
    pub apart: Option<i64>,
    /// RMG-AIM-005.
    pub ungated: Option<i64>,
    /// RMG-AIM-006.
    pub size: i64,
    /// RMG-AIM-007.
    pub worst: i64,
    /// RMG-AIM-008.
    pub spread: i64,
    /// RMG-AIM-009; none also where it was not looked at.
    pub pieces: Option<i64>,
    /// RMG-AIM-010.
    pub levels: Option<i64>,
    /// RMG-AIM-011.
    pub no_zone: i64,
    /// RMG-AIM-012.
    pub sea: Option<i64>,
    /// RMG-AIM-013; none also where nobody asks for it.
    pub starts: Option<i64>,
    /// The zones' mean risk of an empty fill.
    pub risk: i64,
}

/// `less / more` of [`ONE`], `more` the greater and above 0: of more than 43 bits the lowest go.
pub fn ratio(less: i64, more: i64) -> i64 {
    let shift = 21_u32.saturating_sub(more.leading_zeros());
    ((less >> shift) * ONE) / (more >> shift)
}

/// How far two sizes are apart, 1 − the lesser / the greater, of [`ONE`]; 0 for two zeros.
fn error(a: i64, b: i64) -> i64 {
    let more = a.max(b);
    if more > 0 {
        ONE - ratio(a.min(b), more)
    } else {
        0
    }
}

/// The error of a share of water, of [`ONE`], against its target, as `h3_rmg::LayoutMeasure` has
/// it.
// rule: RMG-AIM-012
fn sea(water: i64, target: u16) -> i64 {
    let whole = i64::from(WORST);
    match target {
        // Up to 2^32 × 10 000.
        0 => (water * whole / i64::from(DRY_WORST)).min(ONE),
        _ => error(water, i64::from(target) * ONE / whole),
    }
}

impl Estimate {
    /// The objectives of a layout whose zones stand on `level`, have the `shapes` and meet as
    /// `meetings` say, on such `ground`.
    // rule: RMG-AIM-004, RMG-AIM-005, RMG-AIM-006, RMG-AIM-007, RMG-AIM-008, RMG-AIM-009, RMG-AIM-010, RMG-AIM-011, RMG-AIM-012
    pub fn new(
        problem: &Problem,
        level: &[u8],
        shapes: impl Iterator<Item = Shape> + Clone,
        meetings: &[Meeting],
        ground: Ground,
    ) -> Self {
        // Per level its zones' cells and land (under 2^39 for as many zones on one spot, else
        // 2^31.4) and their demand (2^31).
        let (mut area, mut land, mut demand) = ([0; 2], [0; 2], [0; 2]);
        let zones = || shapes.clone().zip(level).zip(&problem.demand);
        for ((shape, &level), asked) in zones() {
            area[usize::from(level)] += shape.area;
            land[usize::from(level)] += shape.land;
            demand[usize::from(level)] += asked;
        }
        // The cells, and the land, for one of demand, of 2^24.
        let per = |of: [i64; 2]| [0, 1].map(|l| (of[l] << 24) / demand[l].max(1));
        let (cells, lands) = (per(area), per(land));
        let (mut size, mut worst, mut spread, mut risk) = (0, 0, 0, 0);
        for ((shape, &level), asked) in zones() {
            let error = error(shape.area, (cells[usize::from(level)] * asked) >> 24);
            size += error;
            worst = worst.max(error);
            spread += shape.spread;
            risk += shape.risk;
        }
        let n = problem.zones().max(1) as i64;
        let (mut all, mut across, mut missed, mut apart, mut ungated, mut gaps) =
            (0, 0, 0, 0, 0, 0);
        for m in meetings {
            let one = i64::from(m.across);
            all += 1;
            across += one;
            missed += m.missed;
            ungated += i64::from(!m.near) * one;
            apart += i64::from(!m.near) * (1 - one);
            gaps += m.gap;
        }
        Self {
            miss: i64::checked_div(missed, all),
            gap: gaps * ONE / (i64::from(problem.side) * all.max(1)),
            apart: (apart * ONE).checked_div(all - across),
            ungated: (ungated * ONE).checked_div(across),
            size: size / n,
            worst,
            spread: spread / n,
            pieces: ground.pieces,
            // The worst when a level has no zone.
            levels: (problem.levels > 1).then(|| match demand {
                [0, _] | [_, 0] => ONE,
                _ => error(lands[0], lands[1]),
            }),
            no_zone: ground.no_zone,
            sea: problem.sea.map(|target| sea(ground.water, target)),
            starts: ground.starts,
            risk: risk / n,
        }
    }

    /// The estimate of `objective`.
    const fn of(&self, objective: LayoutObjective) -> Option<i64> {
        match objective {
            LayoutObjective::Teleports | LayoutObjective::Shipyards | LayoutObjective::Unmade => {
                self.miss
            }
            LayoutObjective::Apart => self.apart,
            LayoutObjective::Ungated => self.ungated,
            LayoutObjective::Size => Some(self.size),
            LayoutObjective::WorstSize => Some(self.worst),
            LayoutObjective::Spread => Some(self.spread),
            LayoutObjective::Pieces => self.pieces,
            LayoutObjective::Levels => self.levels,
            LayoutObjective::NoZone => Some(self.no_zone),
            LayoutObjective::Sea => self.sea,
            LayoutObjective::Starts => self.starts,
        }
    }
}

/// What a layout is worth, the least the best: less over the bounds, then less cost, as the tries
/// are compared ([`crate::LayoutReport::better_than`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Worth {
    /// How far the estimates lie above the bounds in all, of [`ONE`].
    pub excess: i64,
    /// The estimates' weighted mean, of [`ONE`], and the search's guides ([`Aims::worth`]).
    pub cost: i64,
}

impl Worth {
    /// Of a layout the ported steps refuse.
    pub const REFUSED: Self = Self {
        excess: i64::MAX,
        cost: i64::MAX,
    };

    /// How much worse it is than `other`, below 0 when better, where one number has to say it: a
    /// share above a bound weighs [`STRICT`] times one of the cost.
    pub const fn loss(&self, other: &Self) -> i64 {
        let excess = self.excess.saturating_sub(other.excess);
        let cost = self.cost.saturating_sub(other.cost);
        excess.saturating_mul(STRICT).saturating_add(cost)
    }
}

/// How much more a share above a bound weighs than one of the cost while a search trades them.
const STRICT: i64 = 8;
/// The guide on a missed connection: a map side its zones stand apart counts as this part of
/// another one missed, so that a search has a slope to follow.
const SLOPE: i64 = 2;
/// The guide on the zones' risk of an empty fill: this part of all weights together.
/// `strict-fixed`, whose fills find another cell (RMG-QUIRK-25), keeps it: its layouts are neither
/// better nor worse without.
const RISK: i64 = 5;

/// The configured objectives as the search weighs them.
#[derive(Debug, Clone, Copy)]
pub struct Aims {
    /// Per objective its weight. What becomes of a connection that is missed, the search cannot
    /// tell: the greatest of the three weights stands at the first of the three, once.
    weights: [i64; AIMS],
    /// Per objective its bound, of [`ONE`]; the least of the three likewise.
    bounds: [Option<i64>; AIMS],
}

impl Aims {
    /// The aims of `objectives`.
    pub fn new(objectives: &Objectives) -> Self {
        let mut weights = objectives.weights.map(i64::from);
        let whole = |b: u16| i64::from(b) * ONE / i64::from(WORST);
        let mut bounds = objectives.bounds.map(|b| b.map(whole));
        let first = LayoutObjective::Teleports as usize;
        for other in [LayoutObjective::Shipyards, LayoutObjective::Unmade] {
            let other = other as usize;
            weights[first] = weights[first].max(core::mem::take(&mut weights[other]));
            let bound = bounds[other].take();
            bounds[first] = bounds[first].into_iter().chain(bound).min();
        }
        Self { weights, bounds }
    }

    /// Whether `objective` counts at all.
    pub const fn ask(&self, objective: LayoutObjective) -> bool {
        self.weights[objective as usize] > 0 || self.bounds[objective as usize].is_some()
    }

    /// What `estimate` is worth: what has nothing to measure left out, and two guides on top: a
    /// part of a missed connection for how far apart its zones stand, and the risk of an empty
    /// fill.
    pub fn worth(&self, estimate: &Estimate) -> Worth {
        let (mut sum, mut of, mut excess) = (0, 0, 0);
        for (k, objective) in LayoutObjective::ALL.into_iter().enumerate() {
            let Some(score) = estimate.of(objective) else {
                continue;
            };
            let slope = if objective == LayoutObjective::Teleports {
                estimate.gap / SLOPE
            } else {
                0
            };
            sum += self.weights[k] * (score + slope);
            of += self.weights[k];
            if let Some(bound) = self.bounds[k]
                && score > bound
            {
                excess += score - bound + slope;
            }
        }
        Worth {
            excess,
            cost: sum / of.max(1) + estimate.risk / RISK,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
