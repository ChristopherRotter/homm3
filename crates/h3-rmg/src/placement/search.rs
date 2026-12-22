//! The search for a layout (ADR-0032 point 4), in three parts: several starts, each from anywhere
//! to one whose connected zones meet ([`embedded`]); each annealed on the model's estimate of the
//! objectives ([`anneal`]); then, half of the work, small moves judged by the map step 2 draws
//! ([`Judge`]), first for all, then for the better half, till the best is left. How the work is
//! shared out is the lab's tuning (E30 T3a).

use alloc::vec::Vec;

use h3_kernel::Rng;
use h3_kernel::order::sort_by_unique_key;

use super::Probe;
use super::anneal::{Candidate, anneal, nudge};
use super::chance::{Falling, step};
use super::cut::ONE;
use super::drawn::{Judge, Map, Part};
use super::embed::embedded;
use super::estimate::{Aims, Worth};
use super::problem::{Layout, Problem};
use crate::settings::Water;

/// The layouts the search starts from.
const STARTS: u64 = 4;
/// The parts of the work: for the drawn maps a half, for the starts and for the annealing a
/// quarter each.
const DRAWN: u64 = 2;
const STARTED: u64 = 4;
/// What drawing a level and measuring the map costs, about, in tenths of a site pair of 110
/// instructions a cell: level 0 without water, with it, with islands, whose coasts step 3 draws;
/// level 1 likewise, below which the islands' coasts are drawn again. In `strict-fixed` a map of
/// many water zones costs up to twice as much (8XM8 on L).
const PRICE: [[u64; 3]; 2] = [[23, 25, 41], [30, 33, 64]];
/// The greatest step of the drawn moves, map sides along each axis: from 1/10 to 3/100.
const NUDGES: Falling = Falling::new(ONE / 10, 4_213_666_880);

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
        let start = embedded(problem, started / STARTS, rng);
        pool.push(anneal(problem, aims, &start, annealed / STARTS, rng));
    }
    let draws = work / DRAWN / price(problem);
    let judge = Judge::new(problem, aims, probe);
    chosen(pool, draws, judge, problem, rng)
}

/// What a drawn map costs, in site pairs.
fn price(problem: &Problem) -> u64 {
    let water = match problem.water {
        Water::None => 0,
        Water::Islands => 2,
        _ => 1,
    };
    let levels = PRICE.iter().take(problem.levels);
    let tenths: u64 = levels.map(|level| level[water]).sum();
    u64::from(problem.cells.unsigned_abs()).pow(2) * tenths / 10
}

/// A layout under way, the map drawn of it and what it is worth by that.
#[derive(Debug, Clone)]
struct Seen {
    layout: Layout,
    map: Map,
    worth: Worth,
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
    best_first(&mut pool, |c| c.worth);
    if draws == 0 {
        // The model's word chooses.
        return pool.swap_remove(0).layout;
    }
    pool.truncate(draws as usize);
    let mut left = draws - pool.len() as u64;
    let mut seen: Vec<Seen> = (pool.into_iter())
        .map(|c| {
            let mut map = Map::new(problem);
            let worth = judge.worth(Part::Whole, &c.layout, &map);
            judge.keep(&mut map);
            let layout = c.layout;
            Seen { layout, map, worth }
        })
        .collect();
    while seen.len() > 1 {
        let each = left / 2 / seen.len() as u64;
        // On two levels one draw moves nothing: the next round has more for each.
        let each = if each < problem.levels as u64 {
            0
        } else {
            each
        };
        left -= each * seen.len() as u64;
        for s in &mut seen {
            descend(s, each, &mut judge, problem, rng);
        }
        best_first(&mut seen, |s| s.worth);
        seen.truncate(seen.len().div_ceil(2));
    }
    let mut last = seen.swap_remove(0);
    descend(&mut last, left, &mut judge, problem, rng);
    last.layout
}

/// The layouts by their worth, equal ones in their order.
fn best_first<T>(pool: &mut Vec<T>, worth: impl Fn(&T) -> Worth) {
    let mut numbered: Vec<(usize, T)> = pool.drain(..).enumerate().collect();
    // Never two of one number.
    let _ = sort_by_unique_key(&mut numbered, |(k, c)| (worth(c), *k));
    pool.extend(numbered.into_iter().map(|(_, c)| c));
}

/// `draws` maps' work of small moves from `from`, each judged by its map, each kept that is no
/// worse. On two levels a map is drawn for two moves: first level 0's zones move above level 1 as it
/// was drawn last, whose jags every draw of level 0 changes, so that what the moves are judged by is
/// near the map, not the map; then, below the level 0 found, level 1's, by the very map. That no
/// round makes a layout worse is looked at in the end.
fn descend(from: &mut Seen, draws: u64, judge: &mut Judge<'_>, problem: &Problem, rng: &mut Rng) {
    if problem.levels < 2 {
        moves(from, Part::Above, draws, judge, problem, rng);
        return;
    }
    // One for the whole map between the two.
    let each = draws.saturating_sub(1);
    if each == 0 {
        return;
    }
    let mut to = from.clone();
    moves(&mut to, Part::Above, each, judge, problem, rng);
    to.worth = judge.worth(Part::Whole, &to.layout, &to.map);
    judge.keep(&mut to.map);
    moves(&mut to, Part::Below, each, judge, problem, rng);
    if to.worth <= from.worth {
        *from = to;
    }
}

/// `draws` small moves of the zones of the level that is `part` of the map.
fn moves(
    at: &mut Seen,
    part: Part,
    draws: u64,
    judge: &mut Judge<'_>,
    problem: &Problem,
    rng: &mut Rng,
) {
    let on = u8::from(part == Part::Below);
    let zones: Vec<usize> = (0..problem.zones())
        .filter(|&k| at.layout.level[k] == on)
        .collect();
    if zones.is_empty() {
        return;
    }
    let steps = NUDGES.values();
    let mut next = at.layout.clone();
    for k in 0..draws {
        next.copy_from(&at.layout);
        let most = (steps[step(k, draws)] * i64::from(problem.side)) >> ONE.ilog2();
        let zone = zones[rng.below(zones.len() as u32) as usize];
        nudge(&mut next, zone, most as i32, rng);
        next.clamp(problem);
        let worth = judge.worth(part, &next, &at.map);
        if worth <= at.worth {
            at.layout.copy_from(&next);
            judge.keep(&mut at.map);
            at.worth = worth;
        }
    }
}

#[cfg(test)]
mod tests;
