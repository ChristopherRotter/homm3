//! The search's first stage (ADR-0032 point 4): from anywhere to a layout whose connected zones
//! can stand side by side or above each other. The template's graph is laid out by an annealing
//! over an energy of the zones' discs, no cell cut: discs into each other or over the map's edge,
//! connected ones apart, connections that cross, the levels' unequal demands. Every template's
//! graph is planar, so what keeps it from standing on the map are crossings, which the energy
//! counts and forces do not see (the lab's `embed.rs`, E30 T3a).
//!
//! The bounds: a distance squared is under 2^31.4, so a connection's part is under 2^53 where its
//! discs are a unit wide, and the at most 252 of two zones are under 2^61 together.

use alloc::vec::Vec;

use h3_kernel::Rng;

use super::anneal::{nudge, reach, swap};
use super::chance::{Falling, STEPS, accepts, step};
use super::cut::ONE;
use super::problem::{Layout, Problem};

/// The temperature, in the energy's unit ([`ONE`]: one disc on the other): from 1/2 to 1/100.
const COOLING: Falling = Falling::new(ONE / 2, 4_036_380_351);
/// Of 256 moves so many swap two zones, change a zone's level, or put a zone beside one it is
/// connected to; the others move a zone. A zone that may not change its level goes beside a
/// neighbour instead, one without any moves.
const SWAPS: u32 = 38;
const CLIMBS: u32 = 38;
const JOINS: u32 = 38;
/// The greatest step at the end, and what the square of the work left adds, in map sides.
const NUDGE: [i64; 2] = [ONE * 3 / 100, ONE * 2 / 5];

/// The squares of the shares of two radii's sum from which discs do not count as into each other,
/// up to which connected ones count as side by side, or, on two levels, above each other: 0.9, 0.95
/// and 0.5.
const CLEAR: [i64; 2] = [81, 100];
const BESIDE: [i64; 2] = [361, 400];
const ABOVE: [i64; 2] = [1, 4];
/// The share of its radius a zone keeps off the map's edge.
const EDGE: [i64; 2] = [4, 5];
/// What connected zones cost that stand apart: so much of their distance squared over the one up to
/// which they count as beside each other, less one.
const PULL: [i64; 2] = [3, 10];
/// What two connections that cross cost: seen from one of the two half of it.
const CROSSED: i64 = ONE / 2;
/// The weight of the levels' balance: at all zones on one level.
const BALANCE: i64 = 4;

/// What one zone against another and one connection against another cost, in hundredths of a site
/// pair, on one level and on two ([`Energy::price`]).
const PRICE: [[u64; 2]; 2] = [[78, 108], [47, 54]];

/// The energy's fixed part.
struct Energy<'a> {
    problem: &'a Problem,
    /// The pairs of connected zones, each once.
    links: Vec<[usize; 2]>,
    /// Per zone its connections among them.
    of: Vec<Vec<usize>>,
    /// Per zone, per other zone the distance squared within which their discs count as into each
    /// other ([`CLEAR`]); its own 0.
    clear: Vec<i64>,
    /// All zones' demand.
    demand: i64,
}

/// The distance squared of two positions.
fn squared(a: [i32; 2], b: [i32; 2]) -> i64 {
    let [dx, dy] = [0, 1].map(|k| i64::from(a[k] - b[k]));
    dx * dx + dy * dy
}

/// Whether the points `c` and `d` stand on two sides of the line from `a` to `b`, one on it on the
/// right.
fn parts(a: [i32; 2], b: [i32; 2], c: [i32; 2], d: [i32; 2]) -> bool {
    let [dx, dy] = [0, 1].map(|k| i64::from(b[k] - a[k]));
    let side = |p: [i32; 2]| dx * i64::from(p[1]) - dy * i64::from(p[0]);
    let line = side(a);
    (side(c) > line) != (side(d) > line)
}

/// The square of `share` of two zones' radii together, at least 1.
const fn within(both: i64, [share, of]: [i64; 2]) -> i64 {
    let square = both * both * share / of;
    if square > 0 { square } else { 1 }
}

impl<'a> Energy<'a> {
    fn new(problem: &'a Problem) -> Self {
        let mut links: Vec<[usize; 2]> = Vec::new();
        for ends in &problem.links {
            let [a, b] = ends.map(usize::from);
            let link = [a.min(b), a.max(b)];
            if !links.contains(&link) {
                links.push(link);
            }
        }
        let at = |z: usize| {
            (0..links.len())
                .filter(|&i| links[i].contains(&z))
                .collect()
        };
        let radius = &problem.radius;
        let clear = |a: usize, b: usize| {
            if a == b {
                0
            } else {
                within(i64::from(radius[a]) + i64::from(radius[b]), CLEAR)
            }
        };
        let n = problem.zones();
        Self {
            of: (0..n).map(at).collect(),
            clear: (0..n * n).map(|k| clear(k / n, k % n)).collect(),
            demand: problem.demand.iter().sum(),
            problem,
            links,
        }
    }

    /// The part of the energy that hangs on the zones `moved`, one or two.
    fn at(&self, layout: &Layout, moved: &[usize]) -> i64 {
        let p = self.problem;
        let mut sum = 0;
        for (i, &z) in moved.iter().enumerate() {
            // What hangs on two moved zones counts at the first.
            let before = &moved[..i];
            let (at, level, radius) = (layout.at[z], layout.level[z], i64::from(p.radius[z]));
            let n = layout.at.len();
            let others = layout.at.iter().zip(&layout.level);
            let others = others.zip(&self.clear[z * n..(z + 1) * n]);
            for (k, ((&other, &on), &clear)) in others.enumerate() {
                if on != level {
                    continue;
                }
                let far = squared(at, other);
                if far < clear && !before.contains(&k) {
                    let deep = ONE - far * ONE / clear;
                    sum += (deep * deep) >> ONE.ilog2();
                }
            }
            let edge = (radius * EDGE[0] / EDGE[1]).max(1);
            for v in at {
                let room = i64::from(v.min(p.side - v));
                if room < edge {
                    let over = ONE - room * ONE / edge;
                    sum += (over * over) >> ONE.ilog2();
                }
            }
            for &i in &self.of[z] {
                if !before.iter().any(|b| self.links[i].contains(b)) {
                    sum += self.apart(layout, self.links[i]) + self.crossed(layout, i, moved);
                }
            }
        }
        sum
    }

    /// What two connected zones cost for standing apart.
    fn apart(&self, layout: &Layout, [a, b]: [usize; 2]) -> i64 {
        let share = if layout.level[a] == layout.level[b] {
            BESIDE
        } else {
            ABOVE
        };
        let radius = |k: usize| i64::from(self.problem.radius[k]);
        let near = within(radius(a) + radius(b), share);
        let far = squared(layout.at[a], layout.at[b]);
        (far * ONE / near - ONE).max(0) * PULL[0] / PULL[1]
    }

    /// What connection `i` costs for the others of its level it crosses, half of it for one that
    /// hangs on a moved zone too and so counts itself.
    fn crossed(&self, layout: &Layout, i: usize, moved: &[usize]) -> i64 {
        let [a, b] = self.links[i];
        let level = layout.level[a];
        if layout.level[b] != level {
            return 0;
        }
        let (p, q) = (layout.at[a], layout.at[b]);
        let mut halves = 0;
        for &[c, d] in &self.links {
            if layout.level[c] != level || layout.level[d] != level {
                continue;
            }
            let (r, s) = (layout.at[c], layout.at[d]);
            // Itself among them.
            let is_apart = || ![c, d].contains(&a) && ![c, d].contains(&b);
            if parts(p, q, r, s) && parts(r, s, p, q) && is_apart() {
                halves += if moved.contains(&c) || moved.contains(&d) {
                    1
                } else {
                    2
                };
            }
        }
        halves * CROSSED / 2
    }

    /// The levels' unequal demands, `under` level 1's.
    fn balance(&self, under: i64) -> i64 {
        if self.problem.levels < 2 {
            return 0;
        }
        let off = (2 * under - self.demand) * ONE / self.demand;
        BALANCE * ((off * off) >> ONE.ilog2())
    }

    /// Level 1's demand.
    fn under(&self, layout: &Layout) -> i64 {
        let on = layout.level.iter().zip(&self.problem.demand);
        on.map(|(&level, demand)| i64::from(level) * demand).sum()
    }

    /// What a move of the zones `moved` costs, about, in site pairs of 110 instructions (callgrind):
    /// each is looked at against the other zones, each of its connections against the others,
    /// before and after. Of two levels half are passed over.
    fn price(&self, moved: &[usize]) -> u64 {
        let [zone, link] = PRICE[usize::from(self.problem.levels > 1)];
        let links: usize = moved.iter().map(|&z| self.of[z].len()).sum();
        let zones = moved.len() * self.problem.zones();
        let hundredths =
            zones as u64 * zone + links as u64 * (430 + self.links.len() as u64 * link);
        9 + hundredths / 100
    }
}

/// `work` site pairs of moves from anywhere: the last layout, cold.
pub fn embedded(problem: &Problem, work: u64, rng: &mut Rng) -> Layout {
    let energy = Energy::new(problem);
    let temperatures = COOLING.values();
    let n = problem.zones() as u32;
    let mut layout = Layout::random(problem, rng);
    let mut under = energy.under(&layout);
    let mut next = layout.clone();
    let mut spent = 0;
    while spent < work {
        let k = step(spent, work);
        let a = rng.below(n) as usize;
        let mut pair = [a, a];
        let mut moved = 1;
        let draw = rng.below(256);
        if draw < SWAPS && n > 1 {
            pair[1] = (a + 1 + rng.below(n - 1) as usize) % n as usize;
            moved = 2;
            swap(&mut next, problem, a, pair[1]);
        } else if draw < SWAPS + CLIMBS && problem.anywhere[a] {
            next.level[a] ^= 1;
        } else if draw < SWAPS + CLIMBS + JOINS && !energy.of[a].is_empty() {
            let of = &energy.of[a];
            let [p, q] = energy.links[of[rng.below(of.len() as u32) as usize]];
            let other = if p == a { q } else { p };
            let off = problem.radius[a] + problem.radius[other];
            let beside = |v: i32| v - off + rng.below(2 * off.unsigned_abs() + 1).cast_signed();
            next.at[a] = layout.at[other].map(beside);
        } else {
            let left = ONE - k as i64 * (ONE / i64::from(STEPS));
            let most = (reach(NUDGE, left) * i64::from(problem.side)) >> ONE.ilog2();
            nudge(&mut next, a, most as i32, rng);
        }
        next.clamp(problem);
        let moved = &pair[..moved];
        spent += energy.price(moved);
        let below = energy.under(&next);
        let rise = energy.at(&next, moved) + energy.balance(below)
            - energy.at(&layout, moved)
            - energy.balance(under);
        let (from, to) = if accepts(rng, rise, temperatures[k]) {
            under = below;
            (&next, &mut layout)
        } else {
            (&layout, &mut next)
        };
        for &z in moved {
            to.at[z] = from.at[z];
            to.level[z] = from.level[z];
        }
    }
    layout
}

#[cfg(test)]
mod tests;
