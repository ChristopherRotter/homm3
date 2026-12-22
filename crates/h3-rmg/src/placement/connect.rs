//! The search's first stage (ADR-0032 point 4): from anywhere to a layout whose connected zones
//! stand side by side or above each other. The zones are discs that pull at those they are
//! connected to and push away those they overlap; swaps and changes of level, likelier for the
//! zones that cost most, get them out of knots; an annealing on what is still amiss decides. The
//! user's generator project's stage 1 (`docs/epics/E30-design.md` §2), its forces' scales tuned in
//! the lab.

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::Rng;

use super::chance::{Falling, accepts, happens, step, weighted};
use super::cut::ONE;
use super::estimate::ratio;
use super::model::Model;
use super::problem::{Layout, Problem, UNIT, apart};

/// The temperature, in the costs' unit: from 1 to 1/100.
const COOLING: Falling = Falling::new(ONE, 3_992_214_149);
/// The steps the forces act for in a move.
const PUSHES: usize = 20;
/// Of 256 moves so many swap two zones, so many change a zone's level.
const SWAPS: u32 = 128;
const CLIMBS: u32 = 64;

/// The bits of a speed, or a force, behind a cell's point.
const FORCE_BITS: u32 = 16;
/// A push for each unit of an overlap: 1/50 of it, of 2^8 a speed's unit.
const PUSH: i64 = 1_311;
/// The part of its speed a zone keeps, of 2^16: 0.88, and 0.1 more at the first temperature.
const KEPT: [i64; 2] = [57_672, 6_554];
/// The greatest speed, map sides a step: a fortieth, and as much again at the first temperature.
const FASTEST: i64 = 40;
/// A zone is at most so many times lighter than the mean, of 2^16: past it the speed is at its
/// greatest anyway.
const LIGHTEST: i64 = 1 << 24;

/// The best layout met within `work` site pairs from anywhere.
pub fn connected(problem: &Problem, work: u64, rng: &mut Rng) -> Layout {
    let mut stage = Stage::new(problem, Layout::random(problem, rng));
    let temperatures = COOLING.values();
    let mut now = stage.model.layout().clone();
    let mut costs = Vec::new();
    let mut cost = stage.costs(&mut costs);
    let (mut best, mut least) = (now.clone(), cost);
    let (mut next, mut next_costs) = (now.clone(), costs.clone());
    while stage.spent() < work {
        let temperature = temperatures[step(stage.spent(), work)];
        next.copy_from(&now);
        swap(&mut next, problem, &costs, rng);
        climb(&mut next, problem, &costs, rng);
        for _ in 0..PUSHES {
            stage.push(&mut next, temperature);
        }
        stage.model.go(&next);
        let new = stage.costs(&mut next_costs);
        if accepts(rng, new - cost, temperature) {
            core::mem::swap(&mut now, &mut next);
            core::mem::swap(&mut costs, &mut next_costs);
            cost = new;
            if cost < least {
                best.copy_from(&now);
                least = cost;
            }
        } else {
            stage.model.back();
        }
    }
    best
}

/// Two zones swapped, the first by its cost, the second by its cost and its nearness.
fn swap(layout: &mut Layout, problem: &Problem, costs: &[i64], rng: &mut Rng) {
    if !happens(rng, SWAPS) {
        return;
    }
    // Every zone has a weight above 0.
    let a = weighted(rng, costs.iter().map(|c| c + 1)).unwrap_or(0);
    let n = costs.len() as i64;
    let partners = (costs.iter().enumerate()).map(|(b, cost)| {
        let fits = layout.level[a] == layout.level[b] || problem.anywhere[a] && problem.anywhere[b];
        // Of one and a half map sides, more than any two zones are apart.
        let far = apart(layout.at[a], layout.at[b]) * 2 * ONE / (3 * i64::from(problem.side));
        if b == a || !fits {
            0
        } else {
            cost + (ONE - far) / n
        }
    });
    if let Some(b) = weighted(rng, partners) {
        layout.at.swap(a, b);
        layout.level.swap(a, b);
    }
}

/// A zone that may moved to the other level, by its cost.
// rule: RMG-ZON-004
fn climb(layout: &mut Layout, problem: &Problem, costs: &[i64], rng: &mut Rng) {
    if !happens(rng, CLIMBS) {
        return;
    }
    let free = (costs.iter().zip(&problem.anywhere)).map(|(c, &may)| i64::from(may) * (c + 1));
    if let Some(a) = weighted(rng, free) {
        layout.level[a] ^= 1;
    }
}

/// What the stage looks at beside the layout.
struct Stage<'a> {
    problem: &'a Problem,
    model: Model<'a>,
    /// Per zone its speed, in 2^-16 cells a step, kept from move to move, and the force on it.
    speed: Vec<[i64; 2]>,
    force: Vec<[i64; 2]>,
    /// Per zone how many times lighter it is than the mean one, of 2^16; its disc's area is its
    /// mass.
    lightness: Vec<i64>,
    /// A pull for each unit of the root of a gap (2^-12 of a cell's root), of 2^16: a map side's
    /// 10 000th, 2 of them a step, by five connections a zone.
    pull: i64,
    /// The pairs the forces looked at.
    pairs: u64,
}

impl<'a> Stage<'a> {
    fn new(problem: &'a Problem, start: Layout) -> Self {
        let n = problem.zones();
        let (zones, links) = (n as i64, problem.links.len().max(1) as i64);
        // The demands together are under 2^31.
        let sum: i64 = problem.demand.iter().sum();
        let lighter = |d: &i64| ((sum << FORCE_BITS) / (zones * d)).min(LIGHTEST);
        Self {
            problem,
            model: Model::new(problem, &start),
            speed: vec![[0; 2]; n],
            force: vec![[0; 2]; n],
            lightness: problem.demand.iter().map(lighter).collect(),
            pull: ((16 * i64::from(problem.cells) * zones) << 16) / (1_000 * links),
            pairs: 0,
        }
    }

    fn spent(&self) -> u64 {
        self.model.pairs + self.pairs
    }

    /// One step of the forces: connected zones apart pulled together, half as hard across the
    /// levels; those that overlap on a level, and the map's edge, pushing. The hotter the longer
    /// the zones go on.
    fn push(&mut self, layout: &mut Layout, temperature: i64) {
        let p = self.problem;
        let n = p.zones();
        // With the edges at least one a step, so that every search ends.
        self.pairs += (n * (n + 1) / 2) as u64;
        self.force.fill([0; 2]);
        let force = &mut self.force;
        // Toward each other (f above 0) or apart; one on the other, along x.
        let mut act = |[a, b]: [usize; 2], far: i64, f: i64| {
            let to = [0, 1].map(|i| i64::from(layout.at[b][i] - layout.at[a][i]));
            let push = if far > 0 {
                to.map(|v| f * v / far)
            } else {
                [f, 0]
            };
            for (i, push) in push.into_iter().enumerate() {
                force[a][i] += push;
                force[b][i] -= push;
            }
        };
        for ends in &p.links {
            let [a, b] = ends.map(usize::from);
            let far = apart(layout.at[a], layout.at[b]);
            let gap = far - i64::from(p.radius[a] + p.radius[b]);
            if gap > 0 {
                let across = u32::from(layout.level[a] != layout.level[b]);
                act(
                    [a, b],
                    far,
                    ((gap << 16).isqrt() * self.pull) >> (16 + across),
                );
            }
        }
        for b in 1..n {
            for a in 0..b {
                if layout.level[a] != layout.level[b] {
                    continue;
                }
                let reach = i64::from(p.radius[a] + p.radius[b]);
                let [dx, dy] = [0, 1].map(|i| i64::from(layout.at[a][i] - layout.at[b][i]));
                if dx * dx + dy * dy < reach * reach {
                    let far = apart(layout.at[a], layout.at[b]);
                    act([a, b], far, -(((reach - far) * PUSH) >> 8));
                }
            }
        }
        let kept = KEPT[0] + ((KEPT[1] * temperature) >> ONE.ilog2());
        let side = i64::from(p.side);
        let most = side * i64::from(UNIT) * (ONE + temperature) / (FASTEST * ONE);
        for (k, at) in layout.at.iter_mut().enumerate() {
            for (i, v) in at.iter_mut().enumerate() {
                let (here, radius) = (i64::from(*v), i64::from(p.radius[k]));
                let edge = (radius - here).max(0) - (here + radius - side).max(0);
                let push = self.force[k][i] + ((edge * PUSH) >> 8);
                let push = push.saturating_mul(self.lightness[k]) >> 16;
                let speed = &mut self.speed[k][i];
                *speed = (((*speed + push) * kept) >> 16).clamp(-most, most);
                *v += (*speed / i64::from(UNIT)) as i32;
            }
        }
        layout.clamp(p);
    }

    /// What is amiss with the model's layout, per zone, of [`ONE`], and in all: the discs' overlaps
    /// on a level (a quarter for a map's side), the connections (a quarter for all of them on a
    /// level without a common border, or on two levels, half as much again where the zones do not
    /// even stand near each other), the levels' unequal shares (a quarter).
    fn costs(&self, out: &mut Vec<i64>) -> i64 {
        let (p, layout) = (self.problem, self.model.layout());
        out.clear();
        out.resize(p.zones(), 0);
        for b in 1..p.zones() {
            for a in 0..b {
                let deep = i64::from(p.radius[a] + p.radius[b]) - apart(layout.at[a], layout.at[b]);
                if layout.level[a] == layout.level[b] && deep > 0 {
                    let cost = deep * ONE / (8 * i64::from(p.side));
                    out[a] += cost;
                    out[b] += cost;
                }
            }
        }
        let half = ONE / (16 * p.links.len().max(1) as i64);
        for (ends, meeting) in p.links.iter().zip(self.model.meetings()) {
            let [a, b] = ends.map(usize::from);
            let cost = if meeting.across {
                let near = i64::from(p.radius[a] + p.radius[b]) / 2;
                2 + i64::from(apart(layout.at[a], layout.at[b]) > near)
            } else {
                2 * i64::from(!meeting.near)
            };
            out[a] += half * cost;
            out[b] += half * cost;
        }
        if p.levels > 1 {
            let mut asked = [0; 2];
            for (&level, demand) in layout.level.iter().zip(&p.demand) {
                asked[usize::from(level)] += demand;
            }
            let [less, more] = [asked[0].min(asked[1]), asked[0].max(asked[1])];
            let each = (ONE - ratio(less, more)) / (4 * p.zones() as i64);
            out.iter_mut().for_each(|cost| *cost += each);
        }
        out.iter().sum()
    }
}

#[cfg(test)]
mod tests;
