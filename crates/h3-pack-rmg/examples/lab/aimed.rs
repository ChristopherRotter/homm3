//! The variant `aimed`: `hybrid`'s search with the repair of increment 3 ([`crate::borders`]) in
//! mind. What the repair settles after step 2 (the sizes, the land of each level, the rock)
//! weighs little or is taken as it will be; what it cannot (which zones meet, on which level they
//! stand, how round they are) is what the search looks for.

use h3_rmg::Water;

use crate::input;
use crate::model::{Cell, Cutter, Layout, Problem, Rng, expected};
use crate::refine::refine_by;

/// What the search tunes (`--tune a.name=value`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The sizes' weights, a share of the cost's own.
    pub sized: f64,
    /// The risk's weight ([`Cell::risk`]).
    pub risk: f64,
    /// The part of level 0 that islands' land takes, and the most of the underground left rock.
    pub isles: f64,
    pub rock: f64,
    /// Level 0's share of sea with normal water that the borders will reach (0: as it comes).
    pub sea: f64,
    pub spread: f64,
    /// `power`: how often a candidate's weights are corrected (0: only once it is taken).
    pub steps: f64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            sized: 0.3,
            risk: 2.0,
            isles: 0.65,
            rock: 0.25,
            sea: 0.0,
            spread: 1.0,
            steps: 0.0,
        }
    }
}

impl Tuning {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "sized" => &mut self.sized,
            "risk" => &mut self.risk,
            "isles" => &mut self.isles,
            "rock" => &mut self.rock,
            "sea" => &mut self.sea,
            "spread" => &mut self.spread,
            "steps" => &mut self.steps,
            _ => return None,
        } = value;
        Some(())
    }
}

/// What each level's zones ask for, and the land they will have: level 0's as the water leaves it,
/// level 1's as much as makes the levels even, within the rock allowed.
fn plan(problem: &Problem, tuning: &Tuning, layout: &Layout, cells: &[Cell]) -> [[f64; 2]; 2] {
    let area = problem.side * problem.side;
    let (mut land_0, mut asked) = (0.0, [0.0; 2]);
    for (k, cell) in cells.iter().enumerate() {
        asked[layout.level[k]] += problem.share[k];
        if layout.level[k] == 0 {
            land_0 += cell.area;
        }
    }
    land_0 = match problem.water {
        Water::None => area,
        Water::Islands => tuning.isles * area,
        _ if tuning.sea > 0.0 => (1.0 - tuning.sea) * area,
        _ => land_0,
    };
    let even = asked[1] * land_0 / asked[0].max(1e-9);
    [
        [asked[0], land_0],
        [asked[1], even.clamp((1.0 - tuning.rock) * area, area)],
    ]
}

/// The levels' error and the cells of no zone once the repair has given level 1 its land.
fn levels(problem: &Problem, tuning: &Tuning, layout: &Layout, cells: &[Cell]) -> f64 {
    if problem.levels < 2 {
        return 0.0;
    }
    let area = problem.side * problem.side;
    let [[asked_0, land_0], [asked_1, land_1]] = plan(problem, tuning, layout, cells);
    if asked_0 == 0.0 || asked_1 == 0.0 {
        return 1.0;
    }
    let per = [land_0 / asked_0, land_1 / asked_1];
    1.0 - per[0].min(per[1]) / per[0].max(per[1]) + (1.0 - land_1 / area) / 2.0
}

pub fn lay_out(problem: &Problem, tuning: &Tuning, work: u64, seed: u64) -> Layout {
    let first = (work as f64 * problem.tuning.split) as u64;
    let from = input::connected(problem, first, seed);
    refine_by(
        problem,
        from,
        work - first,
        seed,
        |problem, layout, cells| {
            let e = expected(problem, layout, cells);
            4.0 * (e.miss + 0.5 * e.apart)
                + tuning.sized * (2.0 * e.size + e.worst)
                + problem.tuning.sea * e.sea
                + tuning.spread * e.spread
                + levels(problem, tuning, layout, cells)
                + tuning.risk * e.risk
        },
    )
}

/// A layout with its power diagram: each zone's cell has the area it is to have, about.
#[derive(Clone)]
struct State {
    layout: Layout,
    /// Per zone a weight, per level that of step 2's points.
    weights: (Vec<f64>, [f64; 2]),
    cells: Vec<Cell>,
}

/// One Newton step of `level`'s weights toward its zones' areas; `land` what they take together
/// (none: what they have).
fn correct(problem: &Problem, state: &mut State, level: usize, land: Option<f64>) {
    let here: Vec<usize> = (0..problem.zones())
        .filter(|&k| state.layout.level[k] == level)
        .collect();
    let (mut now, mut asked) = (0.0, 0.0);
    for &k in &here {
        now += state.cells[k].area;
        asked += problem.share[k];
    }
    let points = (here.iter()).any(|&k| state.cells[k].gives.iter().any(|g| g.0.is_none()));
    let land = land.filter(|_| points).unwrap_or(now);
    let more = |k: usize| land * problem.share[k] / asked - state.cells[k].area;
    let n = problem.zones();
    // The points together are the region n.
    let mut step = vec![0.0; n + 1];
    for _ in 0..30 {
        let mut change: f64 = 0.0;
        let (mut sum, mut of) = (now - land, 0.0);
        for &k in &here {
            let (mut own, mut own_of) = (more(k), 0.0);
            for &(b, g) in &state.cells[k].gives {
                own += g * step[b.unwrap_or(n)];
                own_of += g;
                if b.is_none() {
                    sum += g * step[k];
                    of += g;
                }
            }
            // An empty cell has no border to grow by: its site is lifted over the others.
            let new = if own_of > 0.0 { own / own_of } else { more(k) };
            change = change.max((new - step[k]).abs());
            step[k] = new;
        }
        if of > 0.0 {
            step[n] = sum / of;
        }
        if change < 0.5 {
            break;
        }
    }
    // No farther than half a zone's way at once.
    let most = |k: usize| problem.radius[k] * problem.radius[k];
    for &k in &here {
        state.weights.0[k] += step[k].clamp(-most(k), most(k));
    }
    let most = here.iter().map(|&k| most(k)).fold(0.0, f64::max);
    state.weights.1[level] += step[n].clamp(-most, most);
}

/// The variant `power`: the input's stage 1, then an annealing over power diagrams whose cells keep
/// the zones' areas, so it looks for borders, levels and round shapes alone.
pub fn weighted(problem: &Problem, tuning: &Tuning, work: u64, seed: u64) -> Layout {
    let first = (work as f64 * problem.tuning.split) as u64;
    let from = input::connected(problem, first, seed);
    let work = work - first;
    let score = |state: &State| {
        let (layout, cells) = (&state.layout, &state.cells);
        let e = expected(problem, layout, cells);
        4.0 * (e.miss + 0.5 * e.apart)
            + tuning.sized * (2.0 * e.size + e.worst)
            + problem.tuning.sea * e.sea
            + tuning.spread * e.spread
            + levels(problem, tuning, layout, cells)
    };
    let mut rng = Rng(seed);
    let mut cutter = Cutter::default();
    let n = problem.zones();
    let cut = |cutter: &mut Cutter, state: &mut State, only: Option<usize>| {
        cutter.weights = Some(state.weights.clone());
        cutter.cells(problem, &state.layout, only, &mut state.cells);
    };
    let settle = |cutter: &mut Cutter, state: &mut State, only: Option<usize>, times: usize| {
        for _ in 0..times {
            for level in (0..problem.levels).filter(|&l| only.is_none_or(|o| o == l)) {
                let [_, [_, below]] = plan(problem, tuning, &state.layout, &state.cells);
                let land = match (level, problem.water) {
                    (1, _) => Some(below),
                    (_, Water::Normal) if tuning.sea > 0.0 => {
                        Some((1.0 - tuning.sea) * problem.side * problem.side)
                    }
                    _ => None,
                };
                correct(problem, state, level, land);
            }
            cut(cutter, state, only);
        }
    };
    let mut now = State {
        layout: from,
        weights: (vec![0.0; n], [0.0; 2]),
        cells: Vec::new(),
    };
    cut(&mut cutter, &mut now, None);
    settle(&mut cutter, &mut now, None, 6);
    let mut cost = score(&now);
    let (mut best, mut least) = (now.layout.clone(), cost);
    let (hot, cold) = (problem.tuning.hot, problem.tuning.cold);
    let steps = tuning.steps as usize;
    let grounds = if problem.levels > 1 {
        30 * problem.links.len() as u64
    } else {
        0
    };
    while cutter.pairs < work {
        cutter.pairs += grounds;
        let left = 1.0 - cutter.pairs as f64 / work as f64;
        let t = cold * (hot / cold).powf(left);
        let mut next = now.clone();
        let Some(only) =
            crate::refine::moved(problem, &now.layout, &mut next.layout, left, &mut rng)
        else {
            cutter.pairs += 1;
            continue;
        };
        for k in 0..n {
            // A zone on another level starts there without a weight of its own.
            if next.layout.level[k] != now.layout.level[k] {
                next.weights.0[k] = 0.0;
            }
        }
        cut(&mut cutter, &mut next, only);
        settle(&mut cutter, &mut next, only, steps);
        let mut new = score(&next);
        if new <= cost || rng.unit() < ((cost - new) / t).exp() {
            if steps == 0 {
                settle(&mut cutter, &mut next, only, 1);
                new = score(&next);
            }
            (now, cost) = (next, new);
            if cost < least {
                (best, least) = (now.layout.clone(), cost);
            }
        }
    }
    best
}
