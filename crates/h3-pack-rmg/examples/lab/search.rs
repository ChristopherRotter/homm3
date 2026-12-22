//! The variant `drawn`: `hybrid`'s two stages over several starts, then a descent judged by the map
//! step 2 draws ([`crate::drawn`]). The jags are half of what is left of the objectives' cost and
//! no model foresees them; step 2 itself shows them for the price of some dozens of the model's
//! estimates, so the last part of the work tries small moves on it and keeps what comes out best.

use h3_rmg::{LabInput, Water, ZoneGenerator};

use crate::borders::Borders;
use crate::drawn::{Drawn, codes};
use crate::model::{Cutter, Expected, Layout, Problem, Rng, expected};
use crate::symmetry::{Symmetry, symmetries};
use crate::{embed, fair, fast, input, refine};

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
    /// What drawing and measuring a cell costs, about, in site pairs.
    pub cell: f64,
    /// With water the share of the moves that change the sizes' factor too, and by how much.
    pub scaled: f64,
    pub scaling: f64,
    /// On two levels a round's share of the draws that move level 0's zones and draw that level
    /// alone; the rest move level 1's below it, that level alone drawn (0: both levels a draw).
    pub above: f64,
    /// The weight, in the drawn maps' score, of how unlike the players are served
    /// ([`crate::fair::Fair::mean`]).
    pub fair: f64,
    /// With a variant's repair ([`crate::borders`]): the part of the draws' work spent, at the end, on
    /// maps already repaired, and what a cell's repair costs beside its draw, in site pairs.
    pub seen: f64,
    pub mend: f64,
    /// The layouts that reach the repaired maps where others are drawn before.
    pub finalists: f64,
    /// The part of their weight the sizes keep in what is judged unrepaired.
    pub sized: f64,
    /// The refinement on cells kept from move to move ([`crate::fast`]; 1: on), a connection's lack
    /// of a common border as a slope there (1: on).
    pub kept_cells: f64,
    pub soft: f64,
    /// The common border and the common ground from which that refinement takes a connection for
    /// safe, in place of the model's.
    pub border: f64,
    pub ground: f64,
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
            cell: 2.5,
            scaled: 0.0,
            scaling: 0.1,
            above: 0.5,
            fair: 0.0,
            seen: 0.0,
            mend: 15.0,
            finalists: 1.0,
            sized: 1.0,
            kept_cells: 1.0,
            soft: 1.0,
            border: 12.0,
            ground: 150.0,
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
            "above" => &mut self.above,
            "fair" => &mut self.fair,
            "seen" => &mut self.seen,
            "mend" => &mut self.mend,
            "finalists" => &mut self.finalists,
            "sized" => &mut self.sized,
            "keep" => &mut self.kept_cells,
            "soft" => &mut self.soft,
            "safe_border" => &mut self.border,
            "safe_ground" => &mut self.ground,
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
/// distance a tie-breaker; the sizes at `sized` of theirs.
pub fn score(e: &Expected, sea: f64, sized: f64) -> f64 {
    4.0 * (e.miss + 0.5 * e.apart)
        + 2.0 * e.size * sized
        + e.worst * sized
        + e.spread
        + e.levels
        + e.no_zone
        + sea * e.sea
}

struct Run<'a> {
    problem: &'a Problem,
    input: &'a LabInput<'a>,
    zones: &'a [ZoneGenerator],
    /// The variant's borders, and whether the draws have them now.
    borders: &'a Borders,
    seen: bool,
    rng: Rng,
}

impl Run<'_> {
    fn draw(&self, layout: &Layout) -> f64 {
        self.drawn(layout)
            .map_or(f64::MAX, |d| self.value(&d, layout))
    }

    fn drawn(&self, layout: &Layout) -> Option<Drawn> {
        let mut borders = if self.seen {
            self.borders.again()
        } else {
            Borders::default()
        };
        Drawn::draw(self.problem, layout, self.input, self.zones, &mut borders)
    }

    /// What a drawn map is worth.
    fn value(&self, drawn: &Drawn, layout: &Layout) -> f64 {
        let p = self.problem;
        let o = p.tuning.search;
        let unlike = if o.fair > 0.0 {
            fair::fair(p, drawn).map_or(0.0, |f| o.fair * f.mean())
        } else {
            0.0
        };
        let sized = if self.seen { 1.0 } else { o.sized };
        score(&drawn.expected(p, layout), p.tuning.sea, sized) + unlike
    }

    /// [`Run::descend`] on two levels a level at a time, at half a draw's price each: first level
    /// 0's zones over level 1's cells as they were drawn last (its jags change with every draw of
    /// level 0, so they are only near), then level 1's below the level 0 found, exactly.
    fn descend_levels(
        &mut self,
        start: (Layout, f64),
        symmetry: Option<&Symmetry>,
        draws: usize,
    ) -> (Layout, f64) {
        let o = self.problem.tuning.search;
        let (p, probe) = (self.problem, &self.input.probe);
        let (mut now, cost) = start;
        let on = |l: &Layout, z: usize| -> Vec<usize> {
            (0..p.zones()).filter(|&k| l.level[k] == z).collect()
        };
        let gens = |l: &Layout| {
            let mut gens = self.zones.to_vec();
            l.write(p, &mut gens);
            gens
        };
        let Some(half) = probe.above(&gens(&now)) else {
            return (now, cost);
        };
        let Some(cells) = probe.below(&half, &gens(&now)) else {
            return (now, cost);
        };
        let mut held = [codes(p, &cells, 0), codes(p, &cells, 1)].to_vec();
        let first = now.clone();
        let mut half = half;
        // Half a draw a move, and one for level 1 below the level 0 found. What a round starts from is
        // drawn again here; a port keeps it, so it is not counted.
        let moves = (2 * draws).saturating_sub(1);
        let above = (moves as f64 * o.above) as usize;
        let mut cost_now = self.value(&Drawn::of(p, &held), &now);
        for (z, from, count) in [(0, 0, above), (1, above, moves - above)] {
            let zones = on(&now, z);
            if zones.is_empty() {
                continue;
            }
            if z == 1 && from > 0 {
                // The level found, and what level 1 looks like below it.
                let Some(h) = probe.above(&gens(&now)) else {
                    break;
                };
                half = h;
                match probe.below(&half, &gens(&now)) {
                    Some(cells) => {
                        held = [codes(p, &cells, 0), codes(p, &cells, 1)].to_vec();
                        cost_now = self.value(&Drawn::of(p, &held), &now);
                    }
                    None => cost_now = f64::MAX,
                }
            }
            for k in 0..count {
                let left = 1.0 - k as f64 / count as f64;
                let step = p.side * o.near * (o.far / o.near).powf(left);
                let mut next = now.clone();
                let a = zones[self.rng.below(zones.len())];
                for v in &mut next.at[a] {
                    *v += (self.rng.unit() + self.rng.unit() - 1.0) * step;
                }
                next.clamp(p);
                if let Some(s) = symmetry {
                    s.settle(p, &mut next, a);
                }
                let drawn = if z == 0 {
                    (probe.above(&gens(&next)))
                        .and_then(|h| h.finish(probe))
                        .map(|(cells, _)| codes(p, &cells, 0))
                        .map(|c| [c, held[1].clone()].to_vec())
                } else {
                    (probe.below(&half, &gens(&next)))
                        .map(|cells| [codes(p, &cells, 0), codes(p, &cells, 1)].to_vec())
                };
                let Some(drawn) = drawn else { continue };
                let new = self.value(&Drawn::of(p, &drawn), &next);
                if new <= cost_now {
                    (now, held, cost_now) = (next, drawn, new);
                }
            }
        }
        if cost_now <= cost {
            (now, cost_now)
        } else {
            (first, cost)
        }
    }

    /// `draws` small moves from `start`, each judged by its drawn map.
    fn descend(
        &mut self,
        start: (Layout, f64),
        symmetry: Option<&Symmetry>,
        draws: usize,
    ) -> (Layout, f64) {
        let p = self.problem;
        let t = p.tuning;
        let o = t.search;
        let apart = symmetry.is_none_or(|s| !s.under());
        // A repair looks at both levels, so a level alone does not show it.
        if p.levels > 1 && o.above > 0.0 && apart && !self.seen {
            return self.descend_levels(start, symmetry, draws);
        }
        let zones: Vec<usize> = (0..p.zones()).collect();
        let (mut now, mut cost) = start;
        for k in 0..draws {
            let left = 1.0 - k as f64 / draws as f64;
            let step = p.side * o.near * (o.far / o.near).powf(left);
            let mut next = now.clone();
            if p.sea.is_some() && self.rng.unit() < o.scaled {
                let by = (self.rng.unit() + self.rng.unit() - 1.0) * o.scaling * left.sqrt();
                next.factor = (now.factor + by).clamp(t.least, t.most);
            }
            let a = zones[self.rng.below(zones.len())];
            for v in &mut next.at[a] {
                *v += (self.rng.unit() + self.rng.unit() - 1.0) * step;
            }
            next.clamp(p);
            if let Some(s) = symmetry {
                s.settle(p, &mut next, a);
            }
            let Some(drawn) = self.drawn(&next) else {
                continue;
            };
            let new = self.value(&drawn, &next);
            if new <= cost {
                (now, cost) = (next, new);
            }
        }
        (now, cost)
    }
}

impl Run<'_> {
    /// Halving over `draws` maps: a round's share of them over the layouts left, the better half
    /// kept, down to `to`.
    fn halve(&mut self, pool: &mut Vec<Start>, draws: usize, to: usize) {
        for s in &mut *pool {
            s.cost = self.draw(&s.layout);
        }
        let mut left = draws.saturating_sub(pool.len());
        loop {
            let last = pool.len() <= to.max(1);
            let share = if last { left } else { left / 2 };
            let each = share / pool.len();
            left -= each * pool.len();
            for s in &mut *pool {
                let start = (s.layout.clone(), s.cost);
                (s.layout, s.cost) = self.descend(start, s.symmetry.as_ref(), each);
            }
            if last {
                return;
            }
            let half = pool.len().div_ceil(2);
            best_first(pool, half);
        }
    }
}

/// The model's word on a layout.
fn word(problem: &Problem, layout: &Layout) -> f64 {
    let mut cells = Vec::new();
    Cutter::default().cells(problem, layout, None, &mut cells);
    let t = problem.tuning;
    score(&expected(problem, layout, &cells), t.sea, t.search.sized)
}

/// A layout under way: its symmetry, if it keeps one, and what it is worth.
struct Start {
    layout: Layout,
    cost: f64,
    symmetry: Option<Symmetry>,
}

fn best_first(pool: &mut Vec<Start>, kept: usize) {
    pool.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    pool.truncate(kept.max(1));
}

/// The best layout of `work` site pairs; with `symmetric` among those that treat the players
/// alike, where the template has any. `borders` are the variant's, for [`Options::seen`].
pub fn lay_out(
    problem: &Problem,
    (input, zones, borders): (&LabInput<'_>, &[ZoneGenerator], &Borders),
    symmetric: bool,
    work: u64,
    seed: u64,
) -> (Layout, Option<Symmetry>) {
    let o = problem.tuning.search;
    let mut run = Run {
        problem,
        input,
        zones,
        borders,
        seen: false,
        rng: Rng(seed ^ 0x5EA7),
    };
    // One symmetry a start, each motion of the map in its turn.
    let mut motions: Vec<Vec<Symmetry>> = Vec::new();
    for s in if symmetric {
        symmetries(problem, input)
    } else {
        Vec::new()
    } {
        match motions.iter_mut().find(|m| m[0].name() == s.name()) {
            Some(m) => m.push(s),
            None => motions.push(vec![s]),
        }
    }
    let first = run.rng.below(motions.len().max(1));
    let model = work as f64 * (1.0 - o.draws);
    // The starts, the better ones by the model's word refined, the better of those drawn.
    let starts = o.starts.max(1.0) as u64;
    let mut pool: Vec<Start> = (0..starts)
        .map(|k| {
            let seed = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
            let each = model * problem.tuning.split / starts as f64;
            let symmetry = (!motions.is_empty()).then(|| {
                let of = &motions[(first + k as usize) % motions.len()];
                of[run.rng.below(of.len())].clone()
            });
            let layout = if o.embed > 0.0 || symmetry.is_some() {
                embed::embed(problem, each, symmetry.as_ref(), &mut Rng(seed))
            } else {
                input::connected(problem, each as u64, seed)
            };
            let cost = word(problem, &layout);
            Start {
                layout,
                cost,
                symmetry,
            }
        })
        .collect();
    best_first(&mut pool, o.kept as usize);
    let each = model * (1.0 - problem.tuning.split) / pool.len() as f64;
    for (k, s) in pool.iter_mut().enumerate() {
        let seed = seed ^ (k as u64) << 32;
        let from = s.layout.clone();
        if o.kept_cells > 0.0 || s.symmetry.is_some() {
            (s.layout, s.cost) = fast::refine(problem, from, each, s.symmetry.as_ref(), seed);
        } else {
            s.layout = refine::refine(problem, from, each as u64, seed);
            s.cost = word(problem, &s.layout);
        }
    }
    best_first(&mut pool, o.drawn as usize);
    // The islands' coasts of step 3 cost as much again as half of step 2.
    let islands = if problem.water == Water::Islands {
        1.4
    } else {
        1.0
    };
    // A level at a time costs more than its half: the lab copies and measures both.
    let halves = if problem.levels > 1 && o.above > 0.0 {
        1.3
    } else {
        1.0
    };
    let cells = problem.side * problem.side * problem.levels as f64;
    let all = work as f64 * o.draws;
    let seen = if borders.style.repair { o.seen } else { 0.0 };
    if seen < 1.0 {
        let draws = (all * (1.0 - seen) / (cells * o.cell * islands * halves)) as usize;
        let to = if seen > 0.0 { o.finalists as usize } else { 1 };
        run.halve(&mut pool, draws, to);
    }
    if seen > 0.0 {
        run.seen = true;
        let draws = (all * seen / (cells * (o.cell * islands + o.mend))) as usize;
        run.halve(&mut pool, draws, 1);
    }
    let s = pool.swap_remove(0);
    (s.layout, s.symmetry)
}
