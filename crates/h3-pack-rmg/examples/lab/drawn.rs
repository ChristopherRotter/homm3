//! A layout judged by the map step 2 draws from it ([`h3_rmg::Probe`]), its borders' jags included:
//! the objectives' estimate from the cells themselves, where [`crate::model`] has it from the
//! Voronoi cells. It costs as much as some dozens of the model's estimates, a small part of steps 3
//! to 6.

use h3_rmg::{Cells, LabInput, Water, ZoneGenerator};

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

/// What the drawn map has of the template's zones and connections.
#[derive(Clone, Default, Debug)]
pub struct Drawn {
    /// Per zone its land, the sums of its cells' x, y and x² + y².
    pub land: Vec<[u64; 4]>,
    /// The cells of no zone, and level 0's of water.
    pub no_zone: u32,
    pub sea: u32,
    /// Per connection of [`Problem::links`] the pairs of neighbouring cells of its zones on one
    /// level (water included: a shipyard does), or on two the cells that are land of the one
    /// above land of the other.
    pub common: Vec<u32>,
}

impl Drawn {
    pub fn new(problem: &Problem, layout: &Layout, cells: &Cells) -> Self {
        let n = problem.zones();
        let (w, h, levels) = cells.size();
        let (w, h) = (w as usize, h as usize);
        let mut out = Self {
            land: vec![[0; 4]; n],
            ..Self::default()
        };
        let all = cells.cells();
        // Per cell its template zone, land or water.
        let mut zone = vec![u8::MAX; all.len()];
        for (z, (cell, c)) in zone.iter_mut().zip(all).enumerate() {
            let k = usize::from(c.zone_byte());
            if c.zone_byte() >= 0x80 {
                out.no_zone += 1;
            }
            if k < n {
                *cell = k as u8;
            }
            if k < n && c.is_land() {
                let (x, y) = ((z % w) as u64, (z / w % h) as u64);
                let sums = &mut out.land[k];
                sums[0] += 1;
                sums[1] += x;
                sums[2] += y;
                sums[3] += x * x + y * y;
            } else if z < w * h {
                out.sea += u32::from(c.zone_byte() < 0x80);
            }
        }
        let mut pairs = vec![0u32; n * n];
        let mut pair = |a: u8, b: u8| {
            if a != b && a != u8::MAX && b != u8::MAX {
                pairs[usize::from(a.min(b)) * n + usize::from(a.max(b))] += 1;
            }
        };
        for z in 0..levels as usize {
            let level = &zone[z * w * h..(z + 1) * w * h];
            for y in 0..h {
                for x in 0..w {
                    let a = level[y * w + x];
                    if x + 1 < w {
                        pair(a, level[y * w + x + 1]);
                    }
                    if y + 1 < h {
                        for v in x.saturating_sub(1)..(x + 2).min(w) {
                            pair(a, level[(y + 1) * w + v]);
                        }
                    }
                }
            }
        }
        if levels > 1 {
            for k in 0..w * h {
                if all[k].is_land() && all[w * h + k].is_land() {
                    pair(zone[k], zone[w * h + k]);
                }
            }
        }
        let _ = layout;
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
        Some(Self::new(problem, layout, &cells))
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
        let (mut land, mut demand) = ([0.0; 2], [0.0; 2]);
        for (k, sums) in self.land.iter().enumerate() {
            land[layout.level[k]] += sums[0] as f64;
            demand[layout.level[k]] += problem.share[k];
        }
        for (k, sums) in self.land.iter().enumerate() {
            let level = layout.level[k];
            let [a, x, y, squares] = sums.map(|v| v as f64);
            let target = land[level] * problem.share[k] / demand[level];
            let error = 1.0 - a.min(target) / a.max(target).max(1e-9);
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
        out.no_zone =
            f64::from(self.no_zone) / (problem.side * problem.side * problem.levels as f64);
        out
    }
}
