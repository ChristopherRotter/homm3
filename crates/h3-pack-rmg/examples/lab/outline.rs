//! How a level's borders and coast look, for the comparison with the original's: the look's own
//! statistics of their course ([`crate::course`], shared with the example `look`), and the zones'
//! strands.

use std::collections::{BTreeMap, BTreeSet};

use h3_rmg::StepState;

use crate::course;

/// The columns of the look's table, by the statistic's name.
pub const NAMES: [&str; 10] = [
    "zones_turns",
    "zones_teeth",
    "zones_straight_6",
    "zones_bend_24",
    "zones_bend_48",
    "coast_turns",
    "coast_straight_6",
    "coast_bend_48",
    THIN,
    STRANDS,
];
/// The zones' cells in % that no 3 × 3 of their zone holds, and those of them in runs of eight and
/// more.
const THIN: &str = "thin %";
pub const STRANDS: &str = "strands %";

/// Water's terrain, as the cells hold it.
const WATER: u32 = 8;

/// A level's statistics by name.
pub type Look = BTreeMap<String, f64>;

/// The map's levels measured.
pub fn outlines(state: &StepState<'_>) -> Vec<Look> {
    let (w, h, levels) = state.cells.size();
    let area = (w * h) as usize;
    (0..levels)
        .map(|z| {
            let mut look = course::of_cells(state.cells, z);
            let level = &state.cells.cells()[z as usize * area..][..area];
            // A pond's coast says nothing, as the look has it.
            if 100 * level.iter().filter(|c| c.land() == WATER).count() <= area {
                look.retain(|name, _| !name.starts_with("coast"));
            }
            if let Some([thin, strands]) = strands(state, z) {
                look.insert(THIN.to_owned(), thin);
                look.insert(STRANDS.to_owned(), strands);
            }
            look
        })
        .collect()
}

/// The zones' thin cells and strands on level `z`, none without a zone.
fn strands(state: &StepState<'_>, z: i32) -> Option<[f64; 2]> {
    let (w, h, _) = state.cells.size();
    let zone = |[y, x]: [i32; 2]| state.cells.get(x, y, z).map(|c| c.zone_byte());
    // The cells around one, itself among them.
    let square =
        |[y, x]: [i32; 2]| (-1..=1).flat_map(move |v| (-1..=1).map(move |u| [y + v, x + u]));
    let mut thin: BTreeSet<[i32; 2]> = BTreeSet::new();
    let mut all = 0;
    for at in (0..h).flat_map(|y| (0..w).map(move |x| [y, x])) {
        let own = zone(at);
        if own == Some(0xFF) {
            continue;
        }
        all += 1;
        // Off the map counts as the zone's.
        let full = |middle| square(middle).all(|c| zone(c).is_none_or(|o| Some(o) == own));
        if !square(at).any(full) {
            thin.insert(at);
        }
    }
    let (spikes, mut long) = (thin.len(), 0);
    while let Some(first) = thin.pop_first() {
        let mut run = vec![first];
        let mut k = 0;
        while k < run.len() {
            for near in square(run[k]) {
                if zone(near) == zone(first) && thin.remove(&near) {
                    run.push(near);
                }
            }
            k += 1;
        }
        long += if run.len() >= 8 { run.len() } else { 0 };
    }
    (all > 0).then(|| [spikes, long].map(|n| 100.0 * n as f64 / f64::from(all)))
}
