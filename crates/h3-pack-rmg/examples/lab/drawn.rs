//! A layout judged by the map step 2 draws from it ([`h3_rmg::Probe`]), its borders' jags included:
//! the objectives' estimate from the cells themselves, where [`crate::model`] has it from the
//! Voronoi cells. It costs as much as some dozens of the model's estimates, a small part of steps 3
//! to 6.

use h3_rmg::{Cell, Cells, LabInput, Water, ZoneGenerator};

use crate::model::{Expected, Layout, Problem};

/// The common cells from which a connection is safe: on one level, among islands (a shipyard needs
/// its site on both coasts), on two levels (a gate needs its footprint in both zones).
const SAFE: [f64; 3] = [8.0, 40.0, 60.0];

/// How likely, about, a connection of `common` cells still ends in monoliths: 1 of none, 0 from
/// [`SAFE`] on.
fn doubt(water: Water, across: bool, common: u32) -> f64 {
    let safe = SAFE[match (across, water) {
        (true, _) => 2,
        (false, Water::Islands) => 1,
        _ => 0,
    }];
    (1.0 - f64::from(common) / safe).max(0.0).powi(2)
}

/// The land an island gains per side of its coast's cells, fitted to the maps.
const GROWN: f64 = 0.5;

/// A cell of no template zone.
const NONE: u8 = u8::MAX;
/// A water zone's.
const SEA: u8 = 0x7F;

/// A template zone's cell that is its land.
const LAND: u8 = 0x80;

/// Per cell of the level its template zone and whether it is land of it, [`SEA`] a water zone's.
pub fn codes(problem: &Problem, cells: &Cells, level: usize) -> Vec<u8> {
    let n = problem.zones();
    let size = (problem.side * problem.side) as usize;
    let of = |c: &Cell| match c.zone_byte() {
        zone if usize::from(zone) < n => zone | if c.is_land() { LAND } else { 0 },
        zone if zone < 0x80 => SEA,
        _ => NONE,
    };
    cells.cells()[level * size..(level + 1) * size]
        .iter()
        .map(of)
        .collect()
}

/// What the drawn map has of the template's zones and connections.
#[derive(Clone, Default, Debug)]
pub struct Drawn {
    /// Per zone its land, the sums of its cells' x, y and x² + y².
    pub land: Vec<[u64; 4]>,
    /// Per zone its coast: the sides of its land cells against water.
    pub coast: Vec<u32>,
    /// The cells of no zone.
    pub no_zone: u32,
    /// Per connection of [`Problem::links`] the pairs of neighbouring cells of its zones on one
    /// level (water included: a shipyard does), or on two the cells that are land of the one
    /// above land of the other.
    pub common: Vec<u32>,
}

impl Drawn {
    pub fn new(problem: &Problem, cells: &Cells) -> Self {
        let level = |z| codes(problem, cells, z);
        Self::of(problem, &(0..problem.levels).map(level).collect::<Vec<_>>())
    }

    /// The same of the levels' [`codes`].
    pub fn of(problem: &Problem, levels: &[Vec<u8>]) -> Self {
        let n = problem.zones();
        let (w, h) = (problem.side as usize, problem.side as usize);
        let code = levels.concat();
        let mut out = Self {
            land: vec![[0; 4]; n],
            coast: vec![0; n],
            no_zone: code.iter().map(|&c| u32::from(c == NONE)).sum(),
            ..Self::default()
        };
        let mut pairs = vec![0u32; n * n];
        let mut pair = |a: u8, b: u8| {
            let (a, b) = (a & !LAND, b & !LAND);
            if a != b && a != SEA && b != SEA {
                pairs[usize::from(a.min(b)) * n + usize::from(a.max(b))] += 1;
            }
        };
        let coast = &mut out.coast;
        let mut shore = |a: u8, b: u8| {
            let dry = |c: u8| c != NONE && c & LAND != 0;
            if dry(a) != dry(b) {
                coast[usize::from(if dry(a) { a } else { b } & !LAND)] += 1;
            }
        };
        for (y, row) in code.chunks_exact(w).enumerate() {
            // Its runs of one code: their land's sums, then the cells beside other codes.
            let mut from = 0;
            while from < w {
                let a = row[from];
                let run = row[from..].iter().take_while(|&&c| c == a).count();
                let to = from + run;
                if a & LAND != 0 && a != NONE {
                    let sums = &mut out.land[usize::from(a & !LAND)];
                    let (n, first, last) = (run as u64, from as u64, to as u64 - 1);
                    let y = (y % h) as u64;
                    let squares = |v: u64| v * (v + 1) * (2 * v + 1) / 6;
                    sums[0] += n;
                    sums[1] += (first + last) * n / 2;
                    sums[2] += n * y;
                    sums[3] += squares(last + 1) - squares(first) - (last + 1).pow(2)
                        + first.pow(2)
                        + n * y * y;
                }
                if to < w {
                    pair(a, row[to]);
                    shore(a, row[to]);
                }
                from = to;
            }
            if y % h + 1 == h {
                continue;
            }
            let next = &code[(y + 1) * w..(y + 2) * w];
            for x in 0..w {
                if row[x] != next[x] {
                    pair(row[x], next[x]);
                    shore(row[x], next[x]);
                }
                if x + 1 < w {
                    if row[x] != next[x + 1] {
                        pair(row[x], next[x + 1]);
                    }
                    if row[x + 1] != next[x] {
                        pair(row[x + 1], next[x]);
                    }
                }
            }
        }
        if levels.len() > 1 {
            let (above, below) = code.split_at(w * h);
            for (&a, &b) in above.iter().zip(below) {
                if a & b & LAND != 0 && a != NONE && b != NONE {
                    pair(a, b);
                }
            }
        }
        out.common = (problem.links.iter())
            .map(|&[a, b]| pairs[a.min(b) * n + a.max(b)])
            .collect();
        out
    }

    /// The layout drawn, if step 2 takes it.
    pub fn draw(
        problem: &Problem,
        layout: &Layout,
        input: &LabInput<'_>,
        zones: &[ZoneGenerator],
    ) -> Option<Self> {
        let mut gens = zones.to_vec();
        layout.write(problem, &mut gens);
        let (cells, _) = input.probe.draw(&gens)?;
        Some(Self::new(problem, &cells))
    }

    /// The objectives as the drawn map has them; a connection whose zones have little in common
    /// is missed in part ([`doubt`]).
    pub fn expected(&self, problem: &Problem, layout: &Layout) -> Expected {
        let n = problem.zones() as f64;
        let links = problem.links.len().max(1) as f64;
        let mut out = Expected::default();
        for (&[a, b], &common) in problem.links.iter().zip(&self.common) {
            let across = layout.level[a] != layout.level[b];
            out.miss += doubt(problem.water, across, common) / links;
            if common == 0 {
                let (p, q) = (layout.at[a], layout.at[b]);
                out.apart += (p[0] - q[0]).hypot(p[1] - q[1]) / problem.side / links;
            }
        }
        // Step 3's painter fills the notches of an island's coast.
        let grown: Vec<f64> = (0..self.land.len())
            .map(|k| {
                let island = problem.water == Water::Islands && layout.level[k] == 0;
                let more = if island {
                    GROWN * f64::from(self.coast[k])
                } else {
                    0.0
                };
                self.land[k][0] as f64 + more
            })
            .collect();
        let (mut land, mut demand) = ([0.0; 2], [0.0; 2]);
        for (k, grown) in grown.iter().enumerate() {
            land[layout.level[k]] += grown;
            demand[layout.level[k]] += problem.share[k];
        }
        for (k, sums) in self.land.iter().enumerate() {
            let level = layout.level[k];
            let [a, x, y, squares] = sums.map(|v| v as f64);
            let target = land[level] * problem.share[k] / demand[level];
            let error = 1.0 - grown[k].min(target) / grown[k].max(target).max(1e-9);
            out.size += error / n;
            out.worst = out.worst.max(error);
            let inertia = squares - (x * x + y * y) / a.max(1.0) + a / 6.0;
            out.spread +=
                (1.0 - a * a / (std::f64::consts::TAU * inertia.max(1e-9))).clamp(0.0, 1.0) / n;
        }
        if problem.levels > 1 {
            let per = [0, 1].map(|l| {
                if demand[l] > 0.0 {
                    land[l] / demand[l]
                } else {
                    0.0
                }
            });
            out.levels = 1.0 - per[0].min(per[1]) / per[0].max(per[1]).max(1e-9);
        }
        if let Some(target) = problem.sea {
            out.water = (1.0 - land[0] / (problem.side * problem.side)).max(0.0);
            out.sea = 1.0 - out.water.min(target) / out.water.max(target);
        }
        out.no_zone =
            f64::from(self.no_zone) / (problem.side * problem.side * problem.levels as f64);
        out
    }

    /// Per zone its part in the cost: its size's error, the worst one's in full, its spread, its
    /// connections' doubt.
    pub fn blame(&self, problem: &Problem, layout: &Layout) -> Vec<f64> {
        let n = problem.zones();
        let (mut land, mut demand) = ([0.0; 2], [0.0; 2]);
        for k in 0..n {
            land[layout.level[k]] += self.land[k][0] as f64;
            demand[layout.level[k]] += problem.share[k];
        }
        let error = |k: usize| {
            let level = layout.level[k];
            let (a, target) = (
                self.land[k][0] as f64,
                land[level] * problem.share[k] / demand[level],
            );
            1.0 - a.min(target) / a.max(target).max(1e-9)
        };
        let worst = (0..n).map(error).fold(0.0, f64::max);
        let mut out: Vec<f64> = (0..n)
            .map(|k| 2.0 * error(k) / n as f64 + if error(k) >= worst { worst } else { 0.0 })
            .collect();
        for (&[a, b], &common) in problem.links.iter().zip(&self.common) {
            let across = layout.level[a] != layout.level[b];
            let miss = 4.0 * doubt(problem.water, across, common) / problem.links.len() as f64;
            out[a] += miss;
            out[b] += miss;
        }
        out
    }
}
