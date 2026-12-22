//! A layout judged by the map step 2 draws from it ([`Probe`]): its borders' jags are half of what
//! the objectives still cost once a search is done, and no model foresees them. The same
//! [`Estimate`] as the model's, its facts counted on the map's cells, a level at a time
//! ([`Surface`]): a search that draws one level again counts that one alone.

use alloc::vec::Vec;

use super::Probe;
use super::cut::{AREA_CELL, ONE, Shape};
use super::estimate::{Aims, Estimate, Ground, Meeting, Worth, doubt, unequal};
use super::problem::{Layout, Problem, UNIT, apart};
use crate::cells::Cell;
use crate::layout::ZoneGenerator;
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

/// A zone's cells on a map.
#[derive(Debug, Clone, Copy)]
struct Land {
    /// Its land: the cells, the sums of their x, y and x² + y².
    cells: u64,
    sum: [u64; 2],
    squares: u64,
    /// The sides of its land's cells against water.
    coast: i64,
    /// The box of all its cells, water too, as step 3 has it.
    bounds: [i32; 4],
}

impl Default for Land {
    fn default() -> Self {
        Self {
            cells: 0,
            sum: [0; 2],
            squares: 0,
            coast: 0,
            bounds: ZoneGenerator::NO_BOUNDS,
        }
    }
}

impl Land {
    /// The zone's cells `from..to` of row `y`, land or water.
    fn add(&mut self, from: usize, to: usize, y: usize, is_land: bool) {
        let b = &mut self.bounds;
        *b = [
            b[0].min(from as i32),
            b[1].min(y as i32),
            b[2].max(to as i32),
            b[3].max(y as i32 + 1),
        ];
        if !is_land {
            return;
        }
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

    /// Its centroid, in units; where it has none, that of nothing.
    fn middle(&self) -> [i32; 2] {
        self.sum
            .map(|v| (v << UNIT.ilog2()).checked_div(self.cells).unwrap_or(0) as i32)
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

/// A level of a drawn map, as the objectives see it.
#[derive(Debug, Clone)]
struct Surface {
    /// Per cell its zone's number and [`LAND`]; that of no template zone their number.
    code: Vec<u8>,
    /// Per zone its cells.
    land: Vec<Land>,
    /// Per connection the neighbouring cells of its two zones: the pairs with a common side, and
    /// those with a common corner.
    common: Vec<[u32; 2]>,
    /// The cells of no zone.
    no_zone: i64,
    /// The land outside its zone's largest piece; 0 where nobody asks for it.
    outside: i64,
}

/// The levels of a drawn map; an empty second one on one level.
#[derive(Debug, Clone)]
pub struct Map([Surface; 2]);

impl Map {
    /// The map of which nothing is drawn yet.
    pub fn new(problem: &Problem) -> Self {
        let empty = Surface {
            code: Vec::new(),
            land: alloc::vec![Land::default(); problem.zones()],
            common: alloc::vec![[0; 2]; problem.links.len()],
            no_zone: 0,
            outside: 0,
        };
        Self([empty.clone(), empty])
    }
}

/// What of a layout's map is drawn for its judgement; the rest is that of a map seen before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// All of it ([`Probe::draw`]).
    Whole,
    /// Level 0 ([`Probe::above`]).
    Above,
    /// Level 1 below the level 0 of the last whole map ([`Probe::below`]).
    Below,
}

/// The judge of layouts by their drawn maps, and its buffers.
pub struct Judge<'a> {
    problem: &'a Problem,
    aims: &'a Aims,
    probe: &'a mut dyn Probe,
    /// The levels drawn last, and which of them.
    new: Map,
    is_new: [bool; 2],
    /// Per code (without [`LAND`]) and code a level's neighbours of the two ([`Surface::common`]).
    pairs: Vec<[u32; 2]>,
    shapes: Vec<Shape>,
    meetings: Vec<Meeting>,
    /// A level's codes, and the cells to look at of a piece of land.
    pieces: Vec<u8>,
    left: Vec<usize>,
}

impl<'a> Judge<'a> {
    pub fn new(problem: &'a Problem, aims: &'a Aims, probe: &'a mut dyn Probe) -> Self {
        Self {
            problem,
            aims,
            probe,
            new: Map::new(problem),
            is_new: [false; 2],
            pairs: Vec::new(),
            shapes: Vec::new(),
            meetings: Vec::new(),
            pieces: Vec::new(),
            left: Vec::new(),
        }
    }

    /// What `layout` is worth by its map, of which `part` is drawn and the rest is `held`'s.
    pub fn worth(&mut self, part: Part, layout: &Layout, held: &Map) -> Worth {
        self.estimate(part, layout, held)
            .map_or(Worth::REFUSED, |e| self.aims.worth(&e))
    }

    /// Puts into `held` what the last [`Judge::worth`] drew.
    pub const fn keep(&mut self, held: &mut Map) {
        let [above, below] = &mut self.new.0;
        let [held_above, held_below] = &mut held.0;
        if self.is_new[0] {
            core::mem::swap(above, held_above);
        }
        if self.is_new[1] {
            core::mem::swap(below, held_below);
        }
        self.is_new = [false; 2];
    }

    /// The objectives on `layout`'s map; none where step 2 refuses it.
    fn estimate(&mut self, part: Part, layout: &Layout, held: &Map) -> Option<Estimate> {
        let p = self.problem;
        let placed = layout.write(p);
        self.is_new = [false; 2];
        let cells = match part {
            Part::Whole => self.probe.draw(&placed)?.cells,
            Part::Above => self.probe.above(&placed)?,
            Part::Below => self.probe.below(&placed)?,
        };
        let (side, _, levels) = cells.size();
        let side = side.unsigned_abs() as usize;
        self.is_new = [
            // Islands' coasts are drawn after level 1, and with it change.
            part != Part::Below || p.water == Water::Islands,
            part != Part::Above && levels > 1,
        ];
        let drawn = cells.cells().chunks_exact((side * side).max(1));
        for ((surface, is_new), cells) in self.new.0.iter_mut().zip(self.is_new).zip(drawn) {
            if is_new {
                surface.count(p, cells, side, &mut self.pairs);
                if self.aims.ask(LayoutObjective::Pieces) {
                    surface.outside = surface.pieces(side, &mut self.pieces, &mut self.left);
                }
            }
        }
        let on = |level: usize| {
            let from = if self.is_new[level] { &self.new } else { held };
            &from.0[level]
        };
        let map = [on(0), on(1)];
        self.shapes.clear();
        self.shapes
            .extend(layout.level.iter().enumerate().map(|(k, &level)| {
                let land = &map[usize::from(level)].land[k];
                let grown = if p.water == Water::Islands && level == 0 {
                    land.coast * GROWN
                } else {
                    0
                };
                let area = land.cells as i64 * AREA_CELL + grown;
                Shape {
                    area,
                    land: area,
                    spread: land.spread(),
                    risk: 0,
                    middle: land.middle(),
                }
            }));
        let n = p.zones();
        self.pairs.clear();
        self.pairs.resize((n + 1) * (n + 1), [0; 2]);
        // Land above land.
        for (&a, &b) in map[0].code.iter().zip(&map[1].code) {
            self.pairs[pair(a, b, n)][0] += u32::from(a & b & LAND != 0);
        }
        self.meetings.clear();
        self.meetings.extend((0..p.links.len()).map(|i| {
            let [a, b] = p.links[i];
            let above = self.pairs[pair(a, b, n)][0] + self.pairs[pair(b, a, n)][0];
            meeting(p, layout, map, i, above)
        }));
        let ground = ground(p, layout, map, &self.shapes, levels, self.aims);
        Some(Estimate::new(
            p,
            &layout.level,
            self.shapes.iter().copied(),
            &self.meetings,
            ground,
        ))
    }
}

/// What the objectives see of the map beside its zones and connections.
fn ground(
    p: &Problem,
    layout: &Layout,
    map: [&Surface; 2],
    shapes: &[Shape],
    levels: i32,
    aims: &Aims,
) -> Ground {
    let surface = i64::from(p.cells * p.cells).max(1);
    let on_top = shapes.iter().zip(&layout.level).filter(|(_, l)| **l == 0);
    let land: i64 = on_top.map(|(shape, _)| shape.area).sum();
    let used = &map[..if levels > 1 { 2 } else { 1 }];
    let sum = |of: fn(&Surface) -> i64| used.iter().map(|&s| of(s)).sum::<i64>();
    Ground {
        water: (surface * AREA_CELL - land).max(0) * ONE / (surface * AREA_CELL),
        no_zone: sum(|s| s.no_zone) * ONE / (surface * used.len() as i64),
        pieces: aims.ask(LayoutObjective::Pieces).then(|| {
            let land = sum(|s| s.land.iter().map(|l| l.cells as i64).sum());
            (sum(|s| s.outside) * ONE).checked_div(land).unwrap_or(0)
        }),
        starts: unequal(p, |k| shapes[k]),
    }
}

/// How the zones of connection `i` meet on `map`, `above` cells of the one's land above the other's.
// rule: RMG-AIM-004, RMG-AIM-005
fn meeting(p: &Problem, layout: &Layout, map: [&Surface; 2], i: usize, above: u32) -> Meeting {
    let [a, b] = p.links[i].map(usize::from);
    let [on_a, on_b] = [a, b].map(|k| map[usize::from(layout.level[k])]);
    let across = layout.level[a] != layout.level[b];
    let (common, near) = if across {
        let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) =
            (on_a.land[a].bounds, on_b.land[b].bounds);
        let near = ax0.max(bx0) < ax1.min(bx1) && ay0.max(by0) < ay1.min(by1);
        (i64::from(above), near)
    } else {
        let [sides, corners] = on_a.common[i];
        (i64::from(sides + corners), sides > 0)
    };
    let safe = SAFE[match (across, p.water) {
        (true, _) => 2,
        (false, Water::Islands) => 1,
        _ => 0,
    }];
    Meeting {
        across,
        missed: doubt(common, safe),
        near,
        gap: if common > 0 {
            0
        } else {
            apart(layout.at[a], layout.at[b])
        },
    }
}

impl Surface {
    /// Counts the `cells` of a level of `side`.
    fn count(&mut self, p: &Problem, cells: &[Cell], side: usize, pairs: &mut Vec<[u32; 2]>) {
        let n = p.zones();
        self.no_zone = 0;
        self.outside = 0;
        self.code.clear();
        self.code.extend(cells.iter().map(|c| {
            let zone = c.zone_byte();
            self.no_zone += i64::from(zone == Cell::NO_ZONE);
            match usize::from(zone) < n {
                true if c.is_land() => zone | LAND,
                true => zone,
                false => n as u8,
            }
        }));
        self.land.clear();
        self.land.resize(n, Land::default());
        pairs.clear();
        pairs.resize((n + 1) * (n + 1), [0; 2]);
        count(&self.code, side, &mut self.land, pairs);
        self.common.clear();
        self.common.extend(p.links.iter().map(|&[a, b]| {
            let [p, q] = [pair(a, b, n), pair(b, a, n)].map(|at| pairs[at]);
            [p[0] + q[0], p[1] + q[1]]
        }));
    }

    /// The land outside its zone's largest piece.
    // rule: RMG-AIM-009
    fn pieces(&self, side: usize, codes: &mut Vec<u8>, left: &mut Vec<usize>) -> i64 {
        codes.clone_from(&self.code);
        let mut largest = alloc::vec![0; self.land.len()];
        for from in 0..codes.len() {
            let code = codes[from];
            if code & LAND == 0 {
                continue;
            }
            codes[from] = 0;
            left.push(from);
            let mut piece = 0;
            while let Some(at) = left.pop() {
                piece += 1;
                let (x, y) = (at % side, at / side);
                for v in y.saturating_sub(1)..(y + 2).min(side) {
                    for u in x.saturating_sub(1)..(x + 2).min(side) {
                        if codes[v * side + u] == code {
                            codes[v * side + u] = 0;
                            left.push(v * side + u);
                        }
                    }
                }
            }
            let largest = &mut largest[usize::from(code & !LAND)];
            *largest = piece.max(*largest);
        }
        let all: i64 = self.land.iter().map(|l| l.cells as i64).sum();
        all - largest.into_iter().sum::<i64>()
    }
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
            if let Some(land) = land.get_mut(usize::from(code & !LAND)) {
                land.add(from, to, y, code & LAND != 0);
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
