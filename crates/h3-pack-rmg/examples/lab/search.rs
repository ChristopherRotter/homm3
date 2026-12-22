//! The variant `drawn`: `hybrid`'s two stages over several starts, then a descent judged by the map
//! step 2 draws ([`crate::drawn`]). The jags are half of what is left of the objectives' cost and
//! no model foresees them; step 2 itself shows them for the price of some dozens of the model's
//! estimates, so the last part of the work tries small moves on it and keeps what comes out best.

use h3_rmg::{LabInput, Water, ZoneGenerator};

use crate::drawn::Drawn;
use crate::model::{Cutter, Expected, Layout, Problem, Rng, expected};
use crate::{embed, fast, input, refine};

/// What `--tune` sets of this variant.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The starts, how many of them are refined, how many of those the drawn maps judge.
    pub starts: f64,
    pub kept: f64,
    pub drawn: f64,
    /// The share of the work for the drawn maps.
    pub draws: f64,
    /// The step of the last descent's moves, a share of the map's side: its first and its last.
    pub far: f64,
    pub near: f64,
    /// The descent's temperature at its start, in the score's unit (0: a plain descent).
    pub warm: f64,
    /// What drawing and measuring a cell costs, about, in site pairs.
    pub cell: f64,
    /// With water the share of the moves that change the sizes' factor too, and by how much.
    pub scaled: f64,
    pub scaling: f64,
    /// The candidates of a move the model looks at before one is drawn.
    pub looks: f64,
    /// Whether the last part of the draws moves level 1's zones alone: its share.
    pub under: f64,
    /// The refinement on cells kept from move to move ([`crate::fast`]; 1: on), a connection's lack
    /// of a common border as a slope there (1: on).
    pub kept_cells: f64,
    pub soft: f64,
    /// The start by [`crate::embed`]'s energy in place of the input's stage 1 (1: on), and that
    /// energy's shape.
    pub embed: f64,
    pub shrink: f64,
    pub edge: f64,
    pub touch: f64,
    pub over: f64,
    pub pull: f64,
    pub cross: f64,
    pub balance: f64,
    pub heat: f64,
    pub cool: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            starts: 4.0,
            kept: 4.0,
            drawn: 4.0,
            draws: 0.5,
            far: 0.1,
            near: 0.03,
            warm: 0.0,
            cell: 2.5,
            scaled: 0.0,
            scaling: 0.1,
            looks: 1.0,
            under: 0.0,
            kept_cells: 1.0,
            soft: 0.0,
            embed: 1.0,
            shrink: 0.9,
            edge: 0.8,
            touch: 0.95,
            over: 0.5,
            pull: 0.3,
            cross: 0.5,
            balance: 4.0,
            heat: 0.5,
            cool: 0.01,
        }
    }
}

impl Options {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "starts" => &mut self.starts,
            "kept" => &mut self.kept,
            "drawn" => &mut self.drawn,
            "draws" => &mut self.draws,
            "far" => &mut self.far,
            "near" => &mut self.near,
            "cell" => &mut self.cell,
            "scaled" => &mut self.scaled,
            "scaling" => &mut self.scaling,
            "looks" => &mut self.looks,
            "under" => &mut self.under,
            "warm" => &mut self.warm,
            "keep" => &mut self.kept_cells,
            "soft" => &mut self.soft,
            "embed" => &mut self.embed,
            "shrink" => &mut self.shrink,
            "edge" => &mut self.edge,
            "touch" => &mut self.touch,
            "over" => &mut self.over,
            "pull" => &mut self.pull,
            "cross" => &mut self.cross,
            "balance" => &mut self.balance,
            "heat" => &mut self.heat,
            "cool" => &mut self.cool,
            _ => return None,
        } = value;
        Some(())
    }
}

/// The lab's own cost of an estimate, the weights of [`crate::WEIGHTS`], a missed connection's
/// distance a tie-breaker.
pub fn score(e: &Expected, sea: f64) -> f64 {
    4.0 * (e.miss + 0.5 * e.apart)
        + 2.0 * e.size
        + e.worst
        + e.spread
        + e.levels
        + e.no_zone
        + sea * e.sea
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
            score(&d.expected(self.problem, layout), self.problem.tuning.sea)
        })
    }

    /// `draws` small moves from `start`, each judged by its drawn map.
    fn descend(&mut self, start: (Layout, f64), draws: usize) -> (Layout, f64) {
        let o = self.problem.tuning.search;
        let n = self.problem.zones();
        let (mut now, mut cost) = start;
        let start_level = now.level.clone();
        let (mut best, mut least) = (now.clone(), cost);
        let below: Vec<usize> = (0..n).filter(|&k| start_level[k] == 1).collect();
        for k in 0..draws {
            let left = 1.0 - k as f64 / draws as f64;
            let step = self.problem.side * o.near * (o.far / o.near).powf(left);
            let mut found: Option<(Layout, f64)> = None;
            for _ in 0..o.looks.max(1.0) as usize {
                let mut next = now.clone();
                if self.problem.sea.is_some() && self.rng.unit() < o.scaled {
                    let t = self.problem.tuning;
                    let by = (self.rng.unit() + self.rng.unit() - 1.0) * o.scaling * left.sqrt();
                    next.factor = (now.factor + by).clamp(t.least, t.most);
                }
                let a = if left < o.under && !below.is_empty() {
                    below[self.rng.below(below.len())]
                } else {
                    self.rng.below(n)
                };
                for v in &mut next.at[a] {
                    *v += (self.rng.unit() + self.rng.unit() - 1.0) * step;
                }
                next.clamp(self.problem);
                let hope = if o.looks > 1.0 {
                    word(self.problem, &next)
                } else {
                    0.0
                };
                if found.as_ref().is_none_or(|(_, h)| hope < *h) {
                    found = Some((next, hope));
                }
            }
            let (next, _) = found.expect("a look");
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

/// The model's word on a layout.
fn word(problem: &Problem, layout: &Layout) -> f64 {
    let mut cells = Vec::new();
    Cutter::default().cells(problem, layout, None, &mut cells);
    score(&expected(problem, layout, &cells), problem.tuning.sea)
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
    let model = work as f64 * (1.0 - o.draws);
    // The starts, the better ones by the model's word refined, the better of those drawn.
    let starts = o.starts.max(1.0) as u64;
    let mut pool: Vec<(Layout, f64)> = (0..starts)
        .map(|k| {
            let seed = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
            let each = model * problem.tuning.split / starts as f64;
            let layout = if o.embed > 0.0 {
                embed::embed(problem, each, &mut Rng(seed))
            } else {
                input::connected(problem, each as u64, seed)
            };
            let cost = word(problem, &layout);
            (layout, cost)
        })
        .collect();
    pool.sort_by(|a, b| a.1.total_cmp(&b.1));
    pool.truncate(o.kept.max(1.0) as usize);
    let each = (model * (1.0 - problem.tuning.split) / pool.len() as f64) as u64;
    for (k, (layout, cost)) in pool.iter_mut().enumerate() {
        let seed = seed ^ (k as u64) << 32;
        if o.kept_cells > 0.0 {
            (*layout, *cost) = fast::refine(problem, layout.clone(), each as f64, seed);
        } else {
            *layout = refine::refine(problem, layout.clone(), each, seed);
            *cost = word(problem, layout);
        }
    }
    pool.sort_by(|a, b| a.1.total_cmp(&b.1));
    pool.truncate(o.drawn.max(1.0) as usize);
    // The islands' coasts of step 3 cost as much again as half of step 2.
    let islands = if problem.water == Water::Islands {
        1.4
    } else {
        1.0
    };
    let cell = problem.side * problem.side * problem.levels as f64 * o.cell * islands;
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
