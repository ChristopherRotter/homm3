//! The variant `drawn`: `hybrid`'s two stages over several starts, then a descent judged by the map
//! step 2 draws ([`crate::drawn`]). The jags are half of what is left of the objectives' cost and
//! no model foresees them; step 2 itself shows them for the price of some dozens of the model's
//! estimates, so the last part of the work tries small moves on it and keeps what comes out best.

use h3_rmg::{LabInput, ZoneGenerator};

use crate::drawn::Drawn;
use crate::model::{Cutter, Expected, Layout, Problem, Rng, expected};
use crate::{input, refine};

/// What `--tune` sets of this variant.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The starts, and how many of them the drawn maps judge.
    pub starts: f64,
    pub drawn: f64,
    /// The share of the work for the drawn maps.
    pub draws: f64,
    /// The step of the last descent's moves, a share of the map's side: its first and its last.
    pub far: f64,
    pub near: f64,
    /// The descent's temperature at its start, in the score's unit (0: a plain descent).
    pub warm: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            starts: 1.0,
            drawn: 1.0,
            draws: 0.5,
            far: 0.05,
            near: 0.01,
            warm: 0.0,
        }
    }
}

impl Options {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "starts" => &mut self.starts,
            "drawn" => &mut self.drawn,
            "draws" => &mut self.draws,
            "far" => &mut self.far,
            "near" => &mut self.near,
            "warm" => &mut self.warm,
            _ => return None,
        } = value;
        Some(())
    }
}

/// What drawing and measuring a cell costs, about, in site pairs.
const CELL_PAIRS: f64 = 6.0;
/// The common cells a connection needs: any on one level, a gate's room on two.
pub const LEAST: [u32; 2] = [1, 17];

/// The lab's own cost of an estimate, the weights of [`crate::WEIGHTS`], a missed connection's
/// distance a tie-breaker.
pub fn score(e: &Expected) -> f64 {
    4.0 * (e.miss + 0.5 * e.apart) + 2.0 * e.size + e.worst + e.spread + e.levels + e.no_zone
}

struct Run<'a> {
    problem: &'a Problem,
    input: &'a LabInput<'a>,
    zones: &'a [ZoneGenerator],
    rng: Rng,
}

impl Run<'_> {
    fn draw(&self, layout: &Layout) -> f64 {
        Drawn::draw(self.problem, layout, self.input, self.zones).map_or(f64::MAX, |d| {
            score(&d.expected(self.problem, layout, LEAST))
        })
    }

    /// `draws` small moves from `start`, each judged by its drawn map.
    fn descend(&mut self, start: (Layout, f64), draws: usize) -> (Layout, f64) {
        let o = self.problem.tuning.search;
        let n = self.problem.zones();
        let (mut now, mut cost) = start;
        let (mut best, mut least) = (now.clone(), cost);
        for k in 0..draws {
            let left = 1.0 - k as f64 / draws as f64;
            let step = self.problem.side * o.near * (o.far / o.near).powf(left);
            let mut next = now.clone();
            let a = self.rng.below(n);
            for v in &mut next.at[a] {
                *v += (self.rng.unit() + self.rng.unit() - 1.0) * step;
            }
            next.clamp(self.problem);
            let new = self.draw(&next);
            if new <= cost
                || o.warm > 0.0 && self.rng.unit() < ((cost - new) / (o.warm * left)).exp()
            {
                (now, cost) = (next, new);
                if cost < least {
                    (best, least) = (now.clone(), cost);
                }
            }
        }
        (best, least)
    }
}

pub fn lay_out(
    problem: &Problem,
    input: &LabInput<'_>,
    zones: &[ZoneGenerator],
    work: u64,
    seed: u64,
) -> Layout {
    let o = problem.tuning.search;
    let mut run = Run {
        problem,
        input,
        zones,
        rng: Rng(seed ^ 0x5EA7),
    };
    let starts = o.starts.max(1.0) as u64;
    let per = work as f64 * (1.0 - o.draws) / starts as f64;
    let mut pool: Vec<(Layout, f64)> = (0..starts)
        .map(|k| {
            let seed = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
            let first = (per * problem.tuning.split) as u64;
            let from = input::connected(problem, first, seed);
            let layout = refine::refine(problem, from, per as u64 - first, seed);
            let mut cells = Vec::new();
            Cutter::default().cells(problem, &layout, None, &mut cells);
            let cost = score(&expected(problem, &layout, &cells));
            (layout, cost)
        })
        .collect();
    pool.sort_by(|a, b| a.1.total_cmp(&b.1));
    pool.truncate(o.drawn.max(1.0) as usize);
    let cell = problem.side * problem.side * problem.levels as f64 * CELL_PAIRS;
    let draws = (work as f64 * o.draws / cell) as usize;
    for (layout, cost) in &mut pool {
        *cost = run.draw(layout);
    }
    let mut left = draws.saturating_sub(pool.len());
    // Halving: a round's share of the draws over the layouts left, the better half kept.
    while pool.len() > 1 {
        let each = left / 2 / pool.len();
        left -= each * pool.len();
        pool = pool.into_iter().map(|l| run.descend(l, each)).collect();
        pool.sort_by(|a, b| a.1.total_cmp(&b.1));
        pool.truncate(pool.len().div_ceil(2));
    }
    let first = pool.swap_remove(0);
    run.descend(first, left).0
}
