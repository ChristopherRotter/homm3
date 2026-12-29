//! A hero's ways ([`Ways`], v171) of the engine's (`h3_game::legal_ways`).

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::order::sort_by_unique_key;

use super::pos;
use crate::wire::game::{Ways, WaysWriter};

/// The engine's `ways` on the wire: their steps in the order of the ones they go on from and by
/// direction, whatever the order the search found them in ([`Ways`]).
pub(super) fn ways(ways: &h3_adventure::Ways) -> Ways {
    // Each step's place from 1, the hero's tile 0: the steps after each lie together in `after`.
    let from = |way: &h3_adventure::Way| way.before.map_or(0, |before| before as usize + 1);
    let mut starts = vec![0_usize; ways.steps.len() + 2];
    for way in &ways.steps {
        starts[from(way) + 2] += 1;
    }
    for k in 2..starts.len() {
        starts[k] += starts[k - 1];
    }
    let mut after = vec![0_usize; ways.steps.len()];
    for (k, way) in ways.steps.iter().enumerate() {
        let start = &mut starts[from(way) + 1];
        after[*start] = k;
        *start += 1;
    }
    let mut ends = vec![false; ways.steps.len()];
    for &end in &ways.ends {
        ends[end as usize] = true;
    }
    let mut writer = WaysWriter::new();
    let mut order: Vec<(usize, u32)> = vec![(0, 0)];
    let mut at = 0;
    while let Some(&(node, day)) = order.get(at) {
        let next = &mut after[starts[node]..starts[node + 1]];
        // (Unique by its last part.)
        let _ = sort_by_unique_key(next, |&k| {
            let step = &ways.steps[k].step;
            (step.direction, step.day, ends[k], k)
        });
        for &mut k in next {
            let step = &ways.steps[k].step;
            let days = step.day.saturating_sub(day);
            writer.step(at, (step.direction, days, ends[k]));
            order.push((k + 1, step.day));
        }
        at += 1;
    }
    writer.done(pos(ways.origin))
}
