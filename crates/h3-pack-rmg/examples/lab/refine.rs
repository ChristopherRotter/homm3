//! The second part of the variants `hybrid` and `warm`: one annealing on the model's own estimate of
//! T1a's objectives ([`crate::model::expected`]), one small move at a time, no forces. A
//! connection whose zones do not meet costs more the farther they are apart, so the search has a
//! slope to follow.

use crate::model::{Cell, Cutter, Layout, Problem, Rng, expected};

/// The provisional weights the lab compares by ([`crate::WEIGHTS`]).
const MISS: f64 = 4.0;
const SIZE: f64 = 2.0;
const WORST: f64 = 1.0;
const SPREAD: f64 = 1.0;
const LEVELS: f64 = 1.0;
const NO_ZONE: f64 = 1.0;
/// The slope on a missed connection, a share of its cost at a map's side apart.
const SLOPE: f64 = 0.5;
/// What a connection across the levels costs to score, about, in site pairs.
const GROUND_PAIRS: u64 = 30;

pub fn score(problem: &Problem, layout: &Layout, cells: &[Cell]) -> f64 {
    let e = expected(problem, layout, cells);
    MISS * (e.miss + SLOPE * e.apart)
        + SIZE * e.size
        + WORST * e.worst
        + SPREAD * e.spread
        + LEVELS * e.levels
        + NO_ZONE * e.no_zone
        + problem.tuning.sea * e.sea
        + problem.tuning.risk * e.risk
}

/// `work` site pairs from `start`, the best met.
pub fn refine(problem: &Problem, start: Layout, work: u64, seed: u64) -> Layout {
    refine_by(problem, start, work, seed, score)
}

/// The same by another `score`.
pub fn refine_by(
    problem: &Problem,
    start: Layout,
    work: u64,
    seed: u64,
    score: impl Fn(&Problem, &Layout, &[Cell]) -> f64,
) -> Layout {
    let (hot, cold) = (problem.tuning.hot, problem.tuning.cold);
    let mut rng = Rng(seed);
    let mut cutter = Cutter::default();
    let mut now = start;
    let mut cells = Vec::new();
    cutter.cells(problem, &now, None, &mut cells);
    let mut cost = score(problem, &now, &cells);
    let (mut best, mut least) = (now.clone(), cost);
    let mut next_cells = cells.clone();
    // What the common grounds of the connections across the levels cost, about.
    let grounds = if problem.levels > 1 {
        GROUND_PAIRS * problem.links.len() as u64
    } else {
        0
    };
    while cutter.pairs < work {
        cutter.pairs += grounds;
        let left = 1.0 - cutter.pairs as f64 / work as f64;
        let t = cold * (hot / cold).powf(left);
        let mut next = now.clone();
        let Some(only) = moved(problem, &now, &mut next, left, &mut rng) else {
            cutter.pairs += 1;
            continue;
        };
        next_cells.clone_from(&cells);
        cutter.cells(problem, &next, only, &mut next_cells);
        let new = score(problem, &next, &next_cells);
        if new <= cost || rng.unit() < ((cost - new) / t).exp() {
            now = next;
            cost = new;
            std::mem::swap(&mut cells, &mut next_cells);
            if cost < least {
                (best, least) = (now.clone(), cost);
            }
        }
    }
    best
}

/// One small move from `now` into `next` (its copy), `left` of the work before it: the level to cut
/// again (none: both), or nothing when the move drawn is not allowed.
pub fn moved(
    problem: &Problem,
    now: &Layout,
    next: &mut Layout,
    left: f64,
    rng: &mut Rng,
) -> Option<Option<usize>> {
    let n = problem.zones();
    let a = rng.below(n);
    let draw = rng.unit();
    // The levels to cut again: one, or both.
    let mut only = Some(now.level[a]);
    if draw < 0.1 && n > 1 {
        let b = (a + 1 + rng.below(n - 1)) % n;
        let across = now.level[a] != now.level[b];
        if across && !(problem.anywhere[a] && problem.anywhere[b]) {
            return None;
        }
        next.at.swap(a, b);
        next.level.swap(a, b);
        only = only.filter(|_| !across);
    } else if draw < 0.2 && problem.anywhere[a] {
        next.level[a] = 1 - next.level[a];
        only = None;
    } else if draw < 0.3 {
        // To the middle of its neighbours in the template, or anywhere.
        let mut sum = [0.0; 3];
        for &[p, q] in &problem.links {
            let other = if p == a { q } else { p };
            if (p == a || q == a) && rng.unit() < 0.7 {
                sum = [
                    sum[0] + now.at[other][0],
                    sum[1] + now.at[other][1],
                    sum[2] + 1.0,
                ];
            }
        }
        for k in 0..2 {
            let jitter = (rng.unit() - 0.5) * problem.side * 0.3;
            next.at[a][k] = if sum[2] > 0.0 {
                sum[k] / sum[2] + jitter
            } else {
                rng.unit() * problem.side
            };
        }
    } else if draw < 0.3 + problem.tuning.scale && problem.sea.is_some() && !problem.bare() {
        // The common factor of the sizes: step 2's points nearer or farther, on both levels.
        let step = 0.02 + 0.3 * left * left;
        next.factor = (now.factor + (rng.unit() + rng.unit() - 1.0) * step)
            .clamp(problem.tuning.least, problem.tuning.most);
        only = None;
    } else {
        let step = problem.side * (0.02 + 0.2 * left * left);
        for v in &mut next.at[a] {
            *v += (rng.unit() + rng.unit() - 1.0) * step;
        }
    }
    next.clamp(problem);
    Some(only)
}
