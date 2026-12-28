//! The user's generator project's layout (`docs/epics/E30-design.md` §2), transcribed: two stages
//! of simulated annealing over discs and their Voronoi cells, a force simulation inside, swaps and
//! level moves weighted by the zones' costs. Its inverted acceptance is a proper Metropolis rule
//! here, its slip in stage 2's cost (the size mismatch twice) the compactness it meant. The design
//! note leaves the forces' scale open: [`PULL`] and [`PUSH`] are the lab's.

use crate::model::{Cell, Cutter, Layout, Point, Problem, Rng};

/// The forces' scale, in map sides per step², for a zone of the mean area.
const PULL: f64 = 2e-4;
const PUSH: f64 = 0.02;
/// The temperature's ends.
const HOT: f64 = 1.0;
const COLD: f64 = 0.01;

/// Per zone its cost, and their sum.
#[derive(Clone, Default)]
struct Cost {
    zones: Vec<f64>,
    sum: f64,
}

struct Run<'a> {
    problem: &'a Problem,
    cutter: Cutter,
    cells: Vec<Cell>,
    rng: Rng,
    /// Per zone its disc's area, and their mean.
    areas: Vec<f64>,
    mean: f64,
    speed: Vec<Point>,
}

fn far(a: Point, b: Point) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

impl Run<'_> {
    /// Stage 1: overlap, adjacency misses, cross-level connections, the levels' balance.
    fn connectivity(&mut self, layout: &Layout) -> Cost {
        let p = self.problem;
        self.cutter.cells(p, layout, None, &mut self.cells);
        let n = p.zones();
        let mut zones = vec![0.0; n];
        for a in 0..n {
            for b in a + 1..n {
                if layout.level[a] == layout.level[b] {
                    let deep = p.radius[a] + p.radius[b] - far(layout.at[a], layout.at[b]);
                    let cost = 0.25 * deep.max(0.0) / p.side;
                    zones[a] += cost / 2.0;
                    zones[b] += cost / 2.0;
                }
            }
        }
        let each = 0.25 / p.links.len().max(1) as f64;
        for &[a, b] in &p.links {
            let cost = if layout.level[a] == layout.level[b] {
                f64::from(u8::from(self.cells[a].near >> b & 1 == 0))
            } else {
                let beyond = far(layout.at[a], layout.at[b]) > (p.radius[a] + p.radius[b]) / 2.0;
                1.0 + if beyond { 0.5 } else { 0.0 }
            };
            zones[a] += each * cost / 2.0;
            zones[b] += each * cost / 2.0;
        }
        if p.levels > 1 {
            let mut areas = [0.0; 2];
            for (k, &level) in layout.level.iter().enumerate() {
                areas[level] += self.areas[k];
            }
            let off = 1.0 - areas[0].min(areas[1]) / areas[0].max(areas[1]);
            for z in &mut zones {
                *z += 0.25 * off / n as f64;
            }
        }
        let sum = zones.iter().sum();
        Cost { zones, sum }
    }

    /// Stage 2: the cells' areas against the discs', their compactness (Polsby–Popper).
    fn shape(&mut self, layout: &Layout) -> Cost {
        let p = self.problem;
        self.cutter.cells(p, layout, None, &mut self.cells);
        let n = p.zones() as f64;
        let zones: Vec<f64> = (self.cells.iter().zip(&self.areas))
            .map(|(c, &t)| {
                let size = 1.0 - c.area.min(t) / c.area.max(t);
                let round = 4.0 * std::f64::consts::PI * c.area / (c.perimeter * c.perimeter);
                (0.75 * size + 0.25 * (1.0 - round)) / n
            })
            .collect();
        let sum = zones.iter().sum();
        Cost { zones, sum }
    }

    /// `steps` of the force simulation: connected zones pulled together, overlapping ones and the
    /// map's border pushing.
    fn forces(&mut self, layout: &mut Layout, steps: usize, pull: f64, t: f64) {
        let p = self.problem;
        let n = p.zones();
        let k = 5.0 * n as f64 / p.links.len().max(1) as f64;
        let (damping, cap) = (0.98 - 0.1 * (1.0 - t), (0.05 - 0.025 * (1.0 - t)) * p.side);
        for _ in 0..steps {
            // A step's pairs weigh as much as the cutting's, about.
            self.cutter.pairs += (n * n / 2) as u64;
            let mut force = vec![[0.0; 2]; n];
            let mut act = |a: usize, b: usize, f: f64| {
                // Toward each other (f above 0), or apart; one on the other, along x.
                let d = far(layout.at[a], layout.at[b]);
                let unit = if d < 1e-6 {
                    [1.0, 0.0]
                } else {
                    [0, 1].map(|i| (layout.at[b][i] - layout.at[a][i]) / d)
                };
                for i in 0..2 {
                    force[a][i] += f * unit[i];
                    force[b][i] -= f * unit[i];
                }
            };
            for &[a, b] in &p.links {
                let gap = far(layout.at[a], layout.at[b]) - p.radius[a] - p.radius[b];
                if gap > 0.0 {
                    let f = if layout.level[a] == layout.level[b] {
                        gap.sqrt()
                    } else {
                        gap.ln_1p()
                    };
                    act(a, b, pull * PULL * p.side * k * f);
                }
            }
            for a in 0..n {
                for b in a + 1..n {
                    let deep = p.radius[a] + p.radius[b] - far(layout.at[a], layout.at[b]);
                    if deep > 0.0 && layout.level[a] == layout.level[b] {
                        act(a, b, -PUSH * deep);
                    }
                }
            }
            for (a, force) in force.iter().enumerate() {
                let mass = self.areas[a] / self.mean;
                for (i, f) in force.iter().enumerate() {
                    let (v, r) = (layout.at[a][i], p.radius[a]);
                    let border = (r - v).max(0.0) - (v + r - p.side).max(0.0);
                    let push = (f + PUSH * border) / mass;
                    self.speed[a][i] = ((self.speed[a][i] + push) * damping).clamp(-cap, cap);
                    layout.at[a][i] += self.speed[a][i];
                }
            }
            layout.clamp(p);
        }
    }

    /// Stage 1's moves: two zones swapped, the first by its cost, the second by its cost and its
    /// nearness; a zone moved to the other level, by its cost.
    fn moves(&mut self, layout: &mut Layout, cost: &Cost) {
        let p = self.problem;
        let n = p.zones();
        if self.rng.unit() < 0.5 && n > 1 {
            let a = self.rng.weighted(cost.zones.iter().map(|c| c + 1e-9));
            let near = |b: usize| 1.0 - far(layout.at[a], layout.at[b]) / (1.5 * p.side);
            let partner = |b: usize| {
                let fits = layout.level[a] == layout.level[b] || p.anywhere[a] && p.anywhere[b];
                if b == a || !fits {
                    0.0
                } else {
                    cost.zones[b] + near(b) / n as f64
                }
            };
            let b = self.rng.weighted((0..n).map(partner));
            if partner(b) > 0.0 {
                layout.at.swap(a, b);
                layout.level.swap(a, b);
            }
        }
        let free = |k: usize| f64::from(u8::from(p.anywhere[k]));
        if self.rng.unit() < 0.25 && p.anywhere.contains(&true) {
            let a = (self.rng).weighted((0..n).map(|k| free(k) * (cost.zones[k] + 1e-9)));
            if p.anywhere[a] {
                layout.level[a] = 1 - layout.level[a];
            }
        }
    }

    /// One stage of `work` site pairs from `start`: the best met.
    fn anneal(&mut self, start: Layout, first: bool, work: u64) -> Layout {
        let score = |run: &mut Self, layout: &Layout| match first {
            true => run.connectivity(layout),
            false => run.shape(layout),
        };
        let from = self.cutter.pairs;
        let (mut t, mut now) = (HOT, start);
        let mut cost = score(self, &now);
        let (mut best, mut least) = (now.clone(), cost.sum);
        while self.cutter.pairs - from < work {
            let mut next = now.clone();
            if first {
                self.moves(&mut next, &cost);
                self.forces(&mut next, 20, 1.0, t);
            } else {
                self.forces(&mut next, 2, 0.2, t / 10.0);
            }
            let new = score(self, &next);
            if new.sum <= cost.sum || self.rng.unit() < ((cost.sum - new.sum) / t).exp() {
                (now, cost) = (next, new);
                if cost.sum < least {
                    (best, least) = (now.clone(), cost.sum);
                }
            }
            let done = (self.cutter.pairs - from) as f64 / work as f64;
            t = HOT * (COLD / HOT).powf(done.min(1.0));
        }
        best
    }
}

impl<'a> Run<'a> {
    fn new(problem: &'a Problem, seed: u64) -> Self {
        let areas: Vec<f64> = (problem.radius.iter())
            .map(|r| std::f64::consts::PI * r * r)
            .collect();
        Self {
            problem,
            cutter: Cutter::default(),
            cells: Vec::new(),
            rng: Rng(seed),
            mean: areas.iter().sum::<f64>() / areas.len().max(1) as f64,
            areas,
            speed: vec![[0.0; 2]; problem.zones()],
        }
    }
}

/// Stage 1 alone, from random positions.
pub fn connected(problem: &Problem, work: u64, seed: u64) -> Layout {
    let mut run = Run::new(problem, seed);
    let start = Layout::random(problem, &mut run.rng);
    run.anneal(start, true, work)
}

/// The layout of the input's approach, half the work a stage.
pub fn lay_out(problem: &Problem, work: u64, seed: u64) -> Layout {
    let mut run = Run::new(problem, seed);
    let start = Layout::random(problem, &mut run.rng);
    let connected = run.anneal(start, true, work / 2);
    run.speed.fill([0.0; 2]);
    run.anneal(connected, false, work / 2)
}
