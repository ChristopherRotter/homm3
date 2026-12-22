//! The model a layout is searched on (E30, the ADR draft's points 4 and 6): from the zones'
//! Voronoi cells, step 2's added points included, an estimate of phase 1's objectives. A model
//! holds one layout; [`Model::go`] takes it to another and cuts again only the cells the change
//! can touch, [`Model::back`] undoes that. What it says depends on the layout alone, never on the
//! way there.

use alloc::vec::Vec;

use super::cut::{AREA_CELL, Cell, Cutter, Level, ONE, Shape, Site};
use super::points::{AROUND, Points, Zones};
use super::problem::{Layout, Problem};
use crate::objective::{LayoutObjective, WORST};
use crate::objectives::Objectives;
use crate::settings::Water;

/// The least common ground, in cells, of two zones a gate joins: it stands in both (RMG-CON-016;
/// the lab's tuning).
const GROUND: i64 = 100;
/// What a cell costs beside its pairs of sites, about, in pairs: the lab's count.
const CELL_PAIRS: u64 = 16;

/// A connection between two zones as the model sees it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Meeting {
    /// Whether its zones stand on two levels.
    pub across: bool,
    /// Whether a land way or a gate can join its zones: a common border of six cells, or common
    /// ground of a hundred.
    pub meets: bool,
    /// Whether its zones meet at all, as RMG-AIM-004 and -005 have it: any common border, or
    /// boxes that overlap.
    pub near: bool,
    /// How far apart its zones stand when they do not meet, in units.
    gap: i64,
}

/// What the model expects of a layout, each a share of its worst, of [`ONE`]; none: nothing to
/// measure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Estimate {
    /// The connections whose zones do not meet.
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
    /// RMG-AIM-010.
    pub levels: Option<i64>,
    /// RMG-AIM-011.
    pub no_zone: Option<i64>,
    /// RMG-AIM-012.
    pub sea: Option<i64>,
    /// The zones' mean risk of an empty fill.
    pub risk: i64,
}

/// `less / more` of [`ONE`], `more` the greater and above 0: of more than 43 bits the lowest go.
fn ratio(less: i64, more: i64) -> i64 {
    let shift = 21_u32.saturating_sub(more.leading_zeros());
    ((less >> shift) * ONE) / (more >> shift)
}

impl Estimate {
    /// The objectives of a layout whose zones stand on `level`, have the `shapes` and meet as
    /// `meetings` say, `water` level 0's share of water, of [`ONE`]: on the model's cells what their
    /// land ([`Shape::land`]) leaves.
    // rule: RMG-AIM-004, RMG-AIM-005, RMG-AIM-006, RMG-AIM-007, RMG-AIM-008, RMG-AIM-010, RMG-AIM-011, RMG-AIM-012
    pub fn new(
        problem: &Problem,
        level: &[u8],
        shapes: impl Iterator<Item = Shape> + Clone,
        meetings: &[Meeting],
        water: i64,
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
        let per = |of: [i64; 2]| [0, 1].map(|l| ((of[l] << 24) / demand[l].max(1)).max(1));
        let (cells, lands) = (per(area), per(land));
        let (mut size, mut worst, mut spread, mut risk) = (0, 0, 0, 0);
        for ((shape, &level), asked) in zones() {
            let target = (cells[usize::from(level)] * asked) >> 24;
            let (less, more) = (shape.area.min(target), shape.area.max(target).max(1));
            let error = ONE - less * ONE / more;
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
            missed += i64::from(!m.meets);
            ungated += i64::from(!m.near) * one;
            apart += i64::from(!m.near) * (1 - one);
            gaps += m.gap;
        }
        let share = |part: i64, of: i64| (part * ONE).checked_div(of);
        let two = problem.levels > 1;
        let whole = i64::from(problem.cells * problem.cells) * AREA_CELL;
        Self {
            miss: share(missed, all),
            gap: gaps * ONE / (i64::from(problem.side) * all.max(1)),
            apart: share(apart, all - across),
            ungated: share(ungated, across),
            size: size / n,
            worst,
            spread: spread / n,
            // The worst when a level has no zone.
            levels: two.then(|| match demand {
                [0, _] | [_, 0] => ONE,
                _ => ONE - ratio(lands[0].min(lands[1]), lands[0].max(lands[1])),
            }),
            // Level 0's points are water zones, the underground's no zone.
            no_zone: two.then(|| (ONE - area[1].min(whole) * ONE / whole) / 2),
            sea: problem.sea.map(|target| {
                let target = i64::from(target) * ONE / i64::from(WORST);
                let (less, more) = (water.min(target), water.max(target));
                ONE - if more > 0 { less * ONE / more } else { ONE }
            }),
            risk: risk / n,
        }
    }

    /// The one number a search lowers, of [`ONE`]: the objectives' estimates by their weights,
    /// what has nothing to measure left out, and two guides on top: half a missed connection's
    /// weight for each map side its zones stand apart, and a fifth of all weights for the risk.
    ///
    /// A connection whose zones do not meet becomes a shipyard or monoliths, whole or not: the
    /// model cannot tell which, so the greatest of the three weights counts once. `pieces` it
    /// does not see.
    pub fn cost(&self, objectives: &Objectives) -> i64 {
        let weight = |o: LayoutObjective| i64::from(objectives.weights[o as usize]);
        let miss = weight(LayoutObjective::Teleports)
            .max(weight(LayoutObjective::Unmade))
            .max(weight(LayoutObjective::Shipyards));
        let terms = [
            (miss, self.miss.map(|m| m + self.gap / 2)),
            (weight(LayoutObjective::Apart), self.apart),
            (weight(LayoutObjective::Ungated), self.ungated),
            (weight(LayoutObjective::Size), Some(self.size)),
            (weight(LayoutObjective::WorstSize), Some(self.worst)),
            (weight(LayoutObjective::Spread), Some(self.spread)),
            (weight(LayoutObjective::Levels), self.levels),
            (weight(LayoutObjective::NoZone), self.no_zone),
            (weight(LayoutObjective::Sea), self.sea),
        ];
        let (mut sum, mut of) = (0, 0);
        for (weight, term) in terms {
            if let Some(v) = term {
                sum += weight * v;
                of += weight;
            }
        }
        sum / of.max(1) + self.risk / 5
    }
}

/// All of a layout but its cells.
#[derive(Debug, Clone)]
struct State {
    layout: Layout,
    sizes: Vec<i32>,
    points: Points,
    meetings: Vec<Meeting>,
    estimate: Estimate,
}

impl State {
    /// Site `id` of `level`: a zone, or one of step 2's points; none when it is not there.
    fn site(&self, id: u16, level: u8) -> Option<Site> {
        let n = self.sizes.len();
        let k = usize::from(id);
        let (zone, point) = match k.checked_sub(n) {
            None => (k, None),
            Some(point) => (point / AROUND, Some(point % AROUND)),
        };
        if *self.layout.level.get(zone)? != level {
            return None;
        }
        let at = match point {
            None => self.layout.at[zone],
            Some(point) => self.points.get(zone, point)?,
        };
        Some(Site { id, at })
    }
}

/// The model.
#[derive(Debug, Clone)]
pub struct Model<'a> {
    problem: &'a Problem,
    now: State,
    /// The layout before the last [`Model::go`].
    before: State,
    cells: Vec<Cell>,
    /// The cells the last `go` cut again, and what they were.
    changed: Vec<u8>,
    is_changed: Vec<bool>,
    former: Vec<Cell>,
    cutter: Cutter,
    /// Per level its sites, and those new on it.
    sites: [Vec<Site>; 2],
    fresh: [Vec<Site>; 2],
    /// The pairs of sites looked at so far, as the lab counts them: every cell of a level a
    /// change touches against its sites, whether it is cut again or not.
    pub pairs: u64,
}

fn bits(n: usize) -> u128 {
    (1_u128 << n) - 1
}

impl<'a> Model<'a> {
    /// The model of `layout`.
    pub fn new(problem: &'a Problem, layout: &Layout) -> Self {
        let n = problem.zones();
        let state = State {
            layout: layout.clone(),
            sizes: (0..n).map(|k| problem.size(k, layout.factor)).collect(),
            points: Points::new(n),
            meetings: alloc::vec![Meeting::default(); problem.links.len()],
            estimate: Estimate::default(),
        };
        let mut model = Self {
            problem,
            before: state.clone(),
            now: state,
            cells: alloc::vec![Cell::default(); n],
            changed: Vec::new(),
            is_changed: alloc::vec![false; n],
            former: alloc::vec![Cell::default(); n],
            cutter: Cutter::new(n * (1 + AROUND)),
            sites: Default::default(),
            fresh: Default::default(),
            pairs: 0,
        };
        model.update(bits(n));
        model
    }

    /// The layout it holds.
    pub fn layout(&self) -> &Layout {
        &self.now.layout
    }

    /// Per zone its cell.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Per connection of [`Problem::links`] how its zones meet.
    pub fn meetings(&self) -> &[Meeting] {
        &self.now.meetings
    }

    /// Where `level`'s zones and points stand, the zones first.
    #[cfg(feature = "lab")]
    pub fn sites(&self, level: usize) -> impl Iterator<Item = [i32; 2]> + '_ {
        self.sites[level].iter().map(|s| s.at)
    }

    /// What it expects of the layout.
    pub fn estimate(&self) -> &Estimate {
        &self.now.estimate
    }

    /// Takes the model to `layout`.
    pub fn go(&mut self, layout: &Layout) {
        core::mem::swap(&mut self.now, &mut self.before);
        let (now, before) = (&mut self.now, &self.before);
        now.layout.copy_from(layout);
        now.sizes.clone_from(&before.sizes);
        if layout.factor != before.layout.factor {
            let sizes = now.sizes.iter_mut().enumerate();
            sizes.for_each(|(k, s)| *s = self.problem.size(k, layout.factor));
        }
        now.points.copy_from(&before.points);
        now.meetings.clone_from(&before.meetings);
        let mut moved = 0;
        for k in 0..now.sizes.len() {
            let same = now.layout.at[k] == before.layout.at[k]
                && now.layout.level[k] == before.layout.level[k]
                && now.sizes[k] == before.sizes[k];
            moved |= u128::from(!same) << k;
        }
        self.update(moved);
    }

    /// Back to the layout before the last [`Model::go`]; once after each.
    pub fn back(&mut self) {
        core::mem::swap(&mut self.now, &mut self.before);
        for (&k, former) in self.changed.iter().zip(&mut self.former) {
            core::mem::swap(&mut self.cells[usize::from(k)], former);
        }
        self.changed.clear();
    }

    /// Everything that hangs on the zones in `moved`, a bit each.
    fn update(&mut self, moved: u128) {
        let mut levels = [false; 2];
        for k in (0..self.problem.zones()).filter(|k| moved >> k & 1 != 0) {
            for state in [&self.before, &self.now] {
                levels[usize::from(state.layout.level[k])] = true;
            }
        }
        let now = Zones {
            layout: &self.now.layout,
            sizes: &self.now.sizes,
        };
        (self.now.points).update(self.problem, now, moved, levels);
        self.gather(levels);
        self.recut(moved, levels);
        self.meet();
        self.estimate_all();
    }

    /// The sites of the `levels` a change touches, and those it brought.
    fn gather(&mut self, levels: [bool; 2]) {
        let n = self.problem.zones();
        for level in [0, 1].into_iter().filter(|&l| levels[usize::from(l)]) {
            let (sites, fresh) = (
                &mut self.sites[usize::from(level)],
                &mut self.fresh[usize::from(level)],
            );
            sites.clear();
            sites.extend((0..n as u16).filter_map(|id| self.now.site(id, level)));
            let zones = sites.len();
            if self.problem.has_points(level) {
                for i in 0..zones {
                    let first = n as u16 + sites[i].id * AROUND as u16;
                    let points = first..first + AROUND as u16;
                    sites.extend(points.filter_map(|id| self.now.site(id, level)));
                }
                // Each point tried looks at a quarter of the sites, those kept before it among
                // them (the lab's count, its divisions' losses taken off).
                self.pairs += (zones * (zones + sites.len()).saturating_sub(3)) as u64;
            }
            self.pairs += zones as u64 * (sites.len() as u64 + CELL_PAIRS);
            fresh.clear();
            let new = |s: &&Site| self.before.site(s.id, level) != Some(**s);
            fresh.extend(sites.iter().filter(new));
        }
    }

    /// The cells a change can touch, cut again: a moved zone's, one that had a border with a site
    /// that is gone, one a new site may cut.
    fn recut(&mut self, moved: u128, levels: [bool; 2]) {
        let (now, before) = (&self.now, &self.before);
        let layout = &now.layout;
        self.changed.clear();
        for (k, (cell, is_changed)) in self.cells.iter().zip(&mut self.is_changed).enumerate() {
            let (at, level) = (layout.at[k], layout.level[k]);
            let gone = |id: u16| before.site(id, level) != now.site(id, level);
            let fresh = &self.fresh[usize::from(level)];
            *is_changed = levels[usize::from(level)]
                && (moved >> k & 1 != 0
                    || cell.loses(moved)
                    || cell.loses_site(gone)
                    || (fresh.iter())
                        .any(|s| cell.may_lose_to([s.at[0] - at[0], s.at[1] - at[1]])));
            if *is_changed {
                self.changed.push(k as u8);
            }
        }
        for (&k, former) in self.changed.iter().zip(&mut self.former) {
            let cell = &mut self.cells[usize::from(k)];
            core::mem::swap(cell, former);
            let level = layout.level[usize::from(k)];
            let of = Level {
                side: self.problem.side,
                sites: &self.sites[usize::from(level)],
                sizes: &now.sizes,
                water: if level == 0 {
                    self.problem.water
                } else {
                    Water::None
                },
            };
            let centre = Site {
                id: k.into(),
                at: layout.at[usize::from(k)],
            };
            self.cutter
                .cell(of, centre, former, |id| now.site(id, level), cell);
        }
    }

    /// How the zones of the connections meet whose cells changed.
    // rule: RMG-AIM-004, RMG-AIM-005
    fn meet(&mut self) {
        let layout = &self.now.layout;
        for (&[a, b], meeting) in self.problem.links.iter().zip(&mut self.now.meetings) {
            let (i, j) = (usize::from(a), usize::from(b));
            if !self.is_changed[i] && !self.is_changed[j] {
                continue;
            }
            let (p, q) = (&self.cells[i], &self.cells[j]);
            let (at_p, at_q) = (layout.at[i], layout.at[j]);
            let across = layout.level[i] != layout.level[j];
            let (near, meets) = if across {
                let common = p.common_box(q);
                let ground = GROUND * AREA_CELL;
                // The boxes' overlap comes first: what they do not share the cells do not.
                let meets =
                    2 * common >= ground && self.cutter.common([(p, at_p), (q, at_q)]) >= ground;
                (common > 0, meets)
            } else {
                (p.touches >> b & 1 != 0, p.borders >> b & 1 != 0)
            };
            let gap = if meets {
                0
            } else {
                let [dx, dy] = [0, 1].map(|k| i64::from(at_p[k] - at_q[k]));
                (dx * dx + dy * dy).isqrt()
            };
            *meeting = Meeting {
                across,
                meets,
                near,
                gap,
            };
        }
    }

    /// The objectives on the cells.
    fn estimate_all(&mut self) {
        let level = &self.now.layout.level;
        let land: i64 = (self.cells.iter().zip(level))
            .filter(|(_, level)| **level == 0)
            .map(|(cell, _)| cell.shape.land)
            .sum();
        let whole = i64::from(self.problem.cells * self.problem.cells) * AREA_CELL;
        let shapes = self.cells.iter().map(|c| c.shape);
        // Zones on one spot have the same cell each: a search leaves such a layout at once.
        let water = ONE - land.min(whole) * ONE / whole;
        self.now.estimate = Estimate::new(self.problem, level, shapes, &self.now.meetings, water);
    }
}

#[cfg(test)]
mod tests;
