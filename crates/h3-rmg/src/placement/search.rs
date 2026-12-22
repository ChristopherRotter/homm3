//! The search for a layout (ADR-0032 point 4), in three parts: several starts, each from anywhere
//! to one whose connected zones meet ([`connected`]); each annealed on the model's estimate of the
//! objectives ([`anneal`]); then, half of the work, small moves judged by the map step 2 draws
//! ([`Judge`]), first for all, then for the better half, till the best is left. How the work is
//! shared out is the lab's tuning (E30 T3a).

use alloc::vec::Vec;

use h3_kernel::Rng;
use h3_kernel::order::sort_by_unique_key;

use super::Probe;
use super::anneal::{Candidate, anneal, nudge, scale};
use super::chance::{Falling, happens, step};
use super::connect::connected;
use super::cut::ONE;
use super::drawn::Judge;
use super::estimate::{Aims, Worth};
use super::problem::{Layout, Problem, UNIT};
use crate::settings::Water;

/// The layouts the search starts from. More of them lose: the drawn maps better what they get, and a
/// run's tries are starts too.
const STARTS: u64 = 2;
/// The parts of the work: for the drawn maps a half, for the starts and for the annealing a
/// quarter each.
const DRAWN: u64 = 2;
const STARTED: u64 = 4;
/// What drawing a map and measuring it costs, about, in site pairs a cell: on level 0 without
/// water, with it, with islands, whose coasts step 3 draws; and on level 1.
const PRICE: [u64; 3] = [3, 4, 5];
const PRICE_BELOW: u64 = 2;
/// The greatest step of the drawn moves, map sides along each axis: from 1/10 to 3/100.
const NUDGES: Falling = Falling::new(ONE / 10, 4_213_666_880);
/// With a sea to steer so many of 256 drawn moves change the sizes' factor instead, by at most a tenth at
/// first and less as the steps get smaller.
const SCALES: u32 = 26;
const SCALE: i64 = UNIT as i64;

/// The best layout met within `work` site pairs.
pub fn search(
    problem: &Problem,
    aims: &Aims,
    work: u64,
    probe: &mut dyn Probe,
    rng: &mut Rng,
) -> Layout {
    let started = work / STARTED;
    let annealed = work - work / DRAWN - started;
    let mut pool = Vec::new();
    for _ in 0..STARTS {
        let start = connected(problem, started / STARTS, rng);
        pool.push(anneal(problem, aims, &start, annealed / STARTS, rng));
    }
    let draws = work / DRAWN / price(problem);
    let judge = Judge::new(problem, aims, probe);
    chosen(pool, draws, judge, problem, rng)
}

/// What a drawn map costs, in site pairs.
fn price(problem: &Problem) -> u64 {
    let surface = PRICE[match problem.water {
        Water::None => 0,
        Water::Islands => 2,
        _ => 1,
    }];
    let below = if problem.levels > 1 { PRICE_BELOW } else { 0 };
    u64::from(problem.cells.unsigned_abs()).pow(2) * (surface + below)
}

/// The best of `pool` after `draws` of drawn maps: one of each, then rounds of small moves, each
/// round half of the draws left, after it the better half kept; the last one gets what is left.
fn chosen(
    mut pool: Vec<Candidate>,
    draws: u64,
    mut judge: Judge<'_>,
    problem: &Problem,
    rng: &mut Rng,
) -> Layout {
    best_first(&mut pool);
    // Too few to see each: the model's word chooses.
    pool.truncate(draws.max(1) as usize);
    let mut left = draws.saturating_sub(pool.len() as u64);
    if draws > 0 {
        for c in &mut pool {
            c.worth = judge.worth(&c.layout);
        }
    }
    while pool.len() > 1 {
        let each = left / 2 / pool.len() as u64;
        left -= each * pool.len() as u64;
        for c in &mut pool {
            descend(c, each, &mut judge, problem, rng);
        }
        best_first(&mut pool);
        pool.truncate(pool.len().div_ceil(2));
    }
    let mut last = pool.swap_remove(0);
    descend(&mut last, left, &mut judge, problem, rng);
    last.layout
}

/// The candidates by their worth, equal ones in their order.
fn best_first(pool: &mut Vec<Candidate>) {
    let mut numbered: Vec<(usize, Candidate)> = pool.drain(..).enumerate().collect();
    // Never two of one number.
    let _ = sort_by_unique_key(&mut numbered, |(k, c)| (c.worth, *k));
    pool.extend(numbered.into_iter().map(|(_, c)| c));
}

/// `draws` small moves from `from`, each judged by its map, each kept that is no worse.
fn descend(
    from: &mut Candidate,
    draws: u64,
    judge: &mut Judge<'_>,
    problem: &Problem,
    rng: &mut Rng,
) {
    let steps = NUDGES.values();
    let zones = problem.zones() as u32;
    let mut next = from.layout.clone();
    for k in 0..draws {
        let reach = steps[step(k, draws)];
        next.copy_from(&from.layout);
        if problem.scales() && happens(rng, SCALES) {
            scale(
                &mut next,
                problem,
                ((reach * SCALE) >> ONE.ilog2()) as i32,
                rng,
            );
        } else {
            let most = (reach * i64::from(problem.side)) >> ONE.ilog2();
            nudge(&mut next, rng.below(zones) as usize, most as i32, rng);
            next.clamp(problem);
        }
        let worth: Worth = judge.worth(&next);
        if worth <= from.worth {
            from.layout.copy_from(&next);
            from.worth = worth;
        }
    }
}

#[cfg(test)]
mod tests;
