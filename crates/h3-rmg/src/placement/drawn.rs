//! A layout judged by the map step 2 draws from it ([`Probe`]): its borders' jags are half of what
//! the objectives still cost once a search is done, and no model foresees them. The same
//! [`Estimate`] as the model's, its facts counted on the map's cells.

use alloc::vec::Vec;

use super::Probe;
use super::cut::{AREA_CELL, ONE, Shape};
use super::estimate::{Aims, Estimate, Ground, Meeting, Worth};
use super::problem::{Layout, Problem, apart};
use crate::cells::Cell;
use crate::objective::LayoutObjective;
use crate::settings::Water;

/// The common cells from which a connection is safe: on one level, among islands (a shipyard needs
/// its site on both coasts), on two levels (a gate needs its footprint in both zones). Fitted to
/// the maps after step 6 (the lab).
const SAFE: [i64; 3] = [8, 40, 60];
/// The land an island gains for each side of its coast's cells, of a cell's area: step 3's painter
/// fills its notches (the lab's fit).
const GROWN: i64 = AREA_CELL / 2;

/// The bit of a cell's code for land of its zone, over the zone's number.
const LAND: u8 = 0x80;

/// The judge of layouts by their drawn maps, and its buffers.
pub struct Judge<'a> {
    problem: &'a Problem,
    aims: &'a Aims,
    probe: &'a mut dyn Probe,
    /// Per cell its zone's number and [`LAND`]; that of no template zone their number.
    code: Vec<u8>,
    /// Per zone its land.
    land: Vec<Land>,
    /// Per code (without [`LAND`]) and code the neighbouring cells of the two: the pairs with a
    /// common side, and those with a common corner or, on two levels, land above land.
    pairs: Vec<[u32; 2]>,
    shapes: Vec<Shape>,
    meetings: Vec<Meeting>,
    /// The cells to look at of a piece of land.
    left: Vec<usize>,
}

/// A zone's land: its cells, the sums of their x, y and x² + y², and its coast, the sides of its
/// cells against water.
#[derive(Debug, Clone, Copy, Default)]
struct Land {
    cells: u64,
    sum: [u64; 2],
    squares: u64,
    coast: i64,
}

impl Land {
    /// The cells `from..to` of row `y`.
    const fn add(&mut self, from: usize, to: usize, y: usize) {
        let (n, from, to, y) = ((to - from) as u64, from as u64, to as u64, y as u64);
        // Σ v² below `end`, six times.
        const fn squares(end: u64) -> u64 {
            (end.wrapping_sub(1)).wrapping_mul(end) * (2 * end).wrapping_sub(1)
        }
        self.cells += n;
        self.sum[0] += (from + to - 1) * n / 2;
        self.sum[1] += n * y;
        self.squares += (squares(to) - squares(from)) / 6 + n * y * y;
    }

    /// The compactness, of [`ONE`], as `h3_rmg::LayoutMeasure` has it.
    // rule: RMG-AIM-008
    fn spread(&self) -> i64 {
        let a = u128::from(self.cells);
        let [sx, sy] = self.sum.map(u128::from);
        // Cauchy–Schwarz: never below 0.
        let about = a * u128::from(self.squares) - (sx * sx + sy * sy);
        let round = (339 * a * a * a * ONE as u128).checked_div(355 * (6 * about + a * a));
        ONE - (round.unwrap_or(0) as i64).min(ONE)
    }
}

impl<'a> Judge<'a> {
    pub fn new(problem: &'a Problem, aims: &'a Aims, probe: &'a mut dyn Probe) -> Self {
        Self {
            problem,
            aims,
            probe,
            code: Vec::new(),
            land: Vec::new(),
            pairs: Vec::new(),
            shapes: Vec::new(),
            meetings: Vec::new(),
            left: Vec::new(),
        }
    }

    /// What `layout` is worth by its map.
    pub fn worth(&mut self, layout: &Layout) -> Worth {
        self.estimate(layout)
            .map_or(Worth::REFUSED, |e| self.aims.worth(&e))
    }

    /// The objectives on `layout`'s map; none where step 2 refuses it.
    // rule: RMG-AIM-004, RMG-AIM-005
    fn estimate(&mut self, layout: &Layout) -> Option<Estimate> {
        let p = self.problem;
        let n = p.zones();
        let drawn = self.probe.draw(&layout.write(p))?;
        let (side, _, levels) = drawn.cells.size();
        let side = side.unsigned_abs() as usize;
        let all = drawn.cells.cells();

        let mut no_zone = 0;
        self.code.clear();
        self.code.extend(all.iter().map(|c| {
            let zone = c.zone_byte();
            no_zone += i64::from(zone == Cell::NO_ZONE);
            match usize::from(zone) < n {
                true if c.is_land() => zone | LAND,
                true => zone,
                false => n as u8,
            }
        }));
        self.land.clear();
        self.land.resize(n, Land::default());
        self.pairs.clear();
        self.pairs.resize((n + 1) * (n + 1), [0; 2]);
        for level in self.code.chunks_exact(side * side) {
            count(level, side, &mut self.land, &mut self.pairs);
        }
        if levels > 1 {
            let (above, below) = self.code.split_at(side * side);
            for (&a, &b) in above.iter().zip(below) {
                if a & b & LAND != 0 {
                    self.pairs[pair(a, b, n)][1] += 1;
                }
            }
        }

        let mut water = i64::from(p.cells * p.cells) * AREA_CELL;
        let whole = water;
        self.shapes.clear();
        self.shapes
            .extend(self.land.iter().zip(&layout.level).map(|(land, &level)| {
                let grown = if p.water == Water::Islands && level == 0 {
                    land.coast * GROWN
                } else {
                    0
                };
                let area = land.cells as i64 * AREA_CELL + grown;
                water -= if level == 0 { area } else { 0 };
                Shape {
                    area,
                    land: area,
                    spread: land.spread(),
                    risk: 0,
                }
            }));

        let bounds = |k: usize| drawn.zones.get(k).map_or([0; 4], |g| g.bounds);
        self.meetings.clear();
        self.meetings.extend(p.links.iter().map(|ends| {
            let [a, b] = ends.map(usize::from);
            let across = layout.level[a] != layout.level[b];
            let [p0, p1] = [a * (n + 1) + b, b * (n + 1) + a].map(|k| self.pairs[k]);
            let (sides, others) = (p0[0] + p1[0], p0[1] + p1[1]);
            let common = i64::from(sides + others);
            let near = if across {
                let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (bounds(a), bounds(b));
                ax0.max(bx0) < ax1.min(bx1) && ay0.max(by0) < ay1.min(by1)
            } else {
                sides > 0
            };
            Meeting {
                across,
                missed: doubt(p.water, across, common),
                near,
                gap: if common > 0 {
                    0
                } else {
                    apart(layout.at[a], layout.at[b])
                },
            }
        }));

        let ground = Ground {
            water: water.max(0) * ONE / whole,
            no_zone: no_zone * ONE / all.len().max(1) as i64,
            pieces: (self.aims.ask(LayoutObjective::Pieces)).then(|| self.outside(side)),
        };
        Some(Estimate::new(
            p,
            &layout.level,
            self.shapes.iter().copied(),
            &self.meetings,
            ground,
        ))
    }

    /// The share of the zones' land outside its zone's largest piece, of [`ONE`]; takes the codes'
    /// land away.
    // rule: RMG-AIM-009
    fn outside(&mut self, side: usize) -> i64 {
        let mut largest = alloc::vec![0; self.land.len()];
        for from in 0..self.code.len() {
            let code = self.code[from];
            if code & LAND == 0 {
                continue;
            }
            self.code[from] = 0;
            self.left.push(from);
            let mut piece = 0;
            while let Some(at) = self.left.pop() {
                piece += 1;
                let (x, row, level) = (at % side, at / side % side, at / (side * side));
                for v in row.saturating_sub(1)..(row + 2).min(side) {
                    for u in x.saturating_sub(1)..(x + 2).min(side) {
                        let near = (level * side + v) * side + u;
                        if self.code[near] == code {
                            self.code[near] = 0;
                            self.left.push(near);
                        }
                    }
                }
            }
            let largest = &mut largest[usize::from(code & !LAND)];
            *largest = piece.max(*largest);
        }
        let all: i64 = self.land.iter().map(|l| l.cells as i64).sum();
        let outside = all - largest.into_iter().sum::<i64>();
        i64::checked_div(outside * ONE, all).unwrap_or(0)
    }
}

/// How likely, about, a connection of `common` cells still ends in monoliths, of [`ONE`]: 1 of
/// none, 0 from [`SAFE`] on.
fn doubt(water: Water, across: bool, common: i64) -> i64 {
    let safe = SAFE[match (across, water) {
        (true, _) => 2,
        (false, Water::Islands) => 1,
        _ => 0,
    }];
    let lacks = (safe - common).max(0);
    lacks * lacks * ONE / (safe * safe)
}

/// Where the pairs of codes `a` and `b` are counted.
fn pair(a: u8, b: u8, n: usize) -> usize {
    usize::from(a & !LAND) * (n + 1) + usize::from(b & !LAND)
}

/// The zones' land on a level of codes and the pairs of different neighbours on it.
fn count(level: &[u8], side: usize, land: &mut [Land], pairs: &mut [[u32; 2]]) {
    let n = land.len();
    // Two cells side by side or one above the other: a border, a coast where one alone is land.
    let mut beside = |land: &mut [Land], a: u8, b: u8| {
        pairs[pair(a, b, n)][0] += u32::from(a != b);
        if (a ^ b) & LAND != 0 {
            let dry = if a & LAND != 0 { a } else { b };
            land[usize::from(dry & !LAND)].coast += 1;
        }
    };
    for (y, row) in level.chunks_exact(side).enumerate() {
        // Its runs of one code.
        let mut from = 0;
        while from < side {
            let code = row[from];
            let to = (row[from..].iter()).position(|&c| c != code);
            let to = to.map_or(side, |run| from + run);
            if code & LAND != 0 {
                land[usize::from(code & !LAND)].add(from, to, y);
            }
            if to < side {
                beside(land, code, row[to]);
            }
            from = to;
        }
    }
    let rows = || {
        level
            .chunks_exact(side)
            .zip(level.chunks_exact(side).skip(1))
    };
    for (row, next) in rows() {
        for (&a, &b) in row.iter().zip(next) {
            if a != b {
                beside(land, a, b);
            }
        }
    }
    for (row, next) in rows() {
        for (a, b) in row.windows(2).zip(next.windows(2)) {
            for (a, b) in [(a[0], b[1]), (a[1], b[0])] {
                if a != b {
                    pairs[pair(a, b, n)][1] += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
