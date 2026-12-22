//! The search's second stage (ADR-0032 point 4): one annealing on the model's estimate of the
//! objectives, one move at a time, so that the model cuts again only what a move touches.

use h3_kernel::Rng;

use super::chance::{Falling, accepts, happens, jump, step};
use super::cut::ONE;
use super::estimate::{Aims, Worth};
use super::model::Model;
use super::problem::{Layout, Problem, UNIT};

/// The temperature, in the cost's unit: from 1/370 to 1/11 000 (the lab's 0.03 and 0.001 of a sum
/// of weights of 11).
const COOLING: Falling = Falling::new(2_860, 4_069_241_754);
/// Of 256 moves so many swap two zones, move a zone to the other level, or to the middle of its
/// neighbours, or change the sizes' factor; the others move a zone a little. A zone that may not
/// change its level goes to its neighbours, without water there is no factor to change, and two
/// zones that may not swap stay.
const SWAPS: u32 = 26;
const CLIMBS: u32 = 26;
const JUMPS: u32 = 26;
const SCALES: u32 = 26;
/// Of 256 of a zone's neighbours so many count for the middle.
const COUNTED: u32 = 179;
/// How far beside the middle a zone comes to stand at most, in map sides: 3 twentieths.
const BESIDE: [i32; 2] = [3, 20];
/// The sizes' factor's least and greatest value.
pub const FACTORS: [i32; 2] = [UNIT / 4, UNIT * 5 / 4];
/// The greatest step at the end, and what the square of the work left adds, of [`ONE`]: a zone's in
/// map sides, the factor's.
const NUDGE: [i64; 2] = [ONE / 50, ONE / 5];
const SCALE: [i64; 2] = [ONE / 50, ONE * 3 / 10];
/// What a connection across the levels costs to look at, about, in site pairs.
const GROUND_PAIRS: u64 = 30;

/// A layout and what it is worth.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub layout: Layout,
    pub worth: Worth,
}

/// The best layout met within `work` site pairs from `start`, by the model's word.
pub fn anneal(
    problem: &Problem,
    aims: &Aims,
    start: &Layout,
    work: u64,
    rng: &mut Rng,
) -> Candidate {
    let mut model = Model::new(problem, start);
    let grounds = if problem.levels > 1 {
        GROUND_PAIRS * problem.links.len() as u64
    } else {
        0
    };
    let temperatures = COOLING.values();
    let mut worth = aims.worth(model.estimate());
    let mut best = Candidate {
        layout: start.clone(),
        worth,
    };
    let mut next = start.clone();
    // Beside the model's pairs; at least one a move, so that every search ends.
    let mut spent = 0;
    while model.pairs + spent < work {
        spent += 1 + grounds;
        let done = model.pairs + spent;
        next.copy_from(model.layout());
        change(&mut next, problem, left(done, work), rng);
        next.clamp(problem);
        model.go(&next);
        let new = aims.worth(model.estimate());
        if accepts(rng, new.loss(&worth), temperatures[step(done, work)]) {
            worth = new;
            if worth < best.worth {
                best.layout.copy_from(&next);
                best.worth = worth;
            }
        } else {
            model.back();
        }
    }
    best
}

/// The share of `work` left after `done`, of [`ONE`].
fn left(done: u64, work: u64) -> i64 {
    let left = u128::from(work.saturating_sub(done)) * ONE as u128;
    left.checked_div(work.into()).unwrap_or(0) as i64
}

/// `least + more × left²`, of [`ONE`].
pub const fn reach([least, more]: [i64; 2], left: i64) -> i64 {
    least + ((((left * left) >> ONE.ilog2()) * more) >> ONE.ilog2())
}

/// One move, `left` of the work left.
fn change(layout: &mut Layout, problem: &Problem, left: i64, rng: &mut Rng) {
    let n = problem.zones() as u32;
    let a = rng.below(n) as usize;
    let mut draw = rng.below(256);
    // Whether the draw falls to a kind of move of `share`; the next kind's then starts at 0.
    let mut falls = |share: u32| {
        let falls = draw < share;
        draw = if falls { u32::MAX } else { draw - share };
        falls
    };
    let [swaps, climbs, jumps, scales] = [SWAPS, CLIMBS, JUMPS, SCALES].map(&mut falls);
    if swaps && n > 1 {
        let b = (a + 1 + rng.below(n - 1) as usize) % n as usize;
        swap(layout, problem, a, b);
    } else if climbs && problem.anywhere[a] {
        layout.level[a] ^= 1;
    } else if climbs || jumps {
        layout.at[a] = among_neighbours(layout, problem, a, rng);
    } else if scales && problem.sea.is_some() {
        let most = (reach(SCALE, left) * i64::from(UNIT)) >> ONE.ilog2();
        scale(layout, most as i32, rng);
    } else {
        let most = (reach(NUDGE, left) * i64::from(problem.side)) >> ONE.ilog2();
        nudge(layout, a, most as i32, rng);
    }
}

/// Zones `a` and `b` swapped, if both may stand where the other does.
// rule: RMG-ZON-004
pub fn swap(layout: &mut Layout, problem: &Problem, a: usize, b: usize) {
    if layout.level[a] == layout.level[b] || problem.anywhere[a] && problem.anywhere[b] {
        layout.at.swap(a, b);
        layout.level.swap(a, b);
    }
}

/// A place near the middle of some of zone `a`'s neighbours in the template, or anywhere.
fn among_neighbours(layout: &Layout, problem: &Problem, a: usize, rng: &mut Rng) -> [i32; 2] {
    let (mut sum, mut of) = ([0; 2], 0);
    for ends in &problem.links {
        let [p, q] = ends.map(usize::from);
        if (p == a || q == a) && happens(rng, COUNTED) {
            let at = layout.at[if p == a { q } else { p }];
            sum = [sum[0] + i64::from(at[0]), sum[1] + i64::from(at[1])];
            of += 1;
        }
    }
    let beside = problem.side * BESIDE[0] / BESIDE[1];
    sum.map(|sum| match i64::checked_div(sum, of) {
        Some(middle) => middle as i32 - beside + rng.below(2 * beside as u32 + 1).cast_signed(),
        None => rng.below(problem.side.unsigned_abs()).cast_signed(),
    })
}

/// Zone `a` moved a little, `most` units at most along each axis.
pub fn nudge(layout: &mut Layout, a: usize, most: i32, rng: &mut Rng) {
    for v in &mut layout.at[a] {
        *v += jump(rng, most);
    }
}

/// The sizes' common factor changed by at most `most`.
pub fn scale(layout: &mut Layout, most: i32, rng: &mut Rng) {
    layout.factor = (layout.factor + jump(rng, most)).clamp(FACTORS[0], FACTORS[1]);
}

#[cfg(test)]
mod tests;
