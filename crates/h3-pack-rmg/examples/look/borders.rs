//! The statistics of the borders' course alone: the zones', the terrains' and the coast's outlines on
//! one level, from its cells' zones and lands. Of its own, with `shape.rs`, so that another example can
//! take it in (`#[path = "../look/borders.rs"]`) and measure a map as soon as its zones are fitted
//! (after step 6) as well as the finished one.

use std::collections::BTreeMap;

use h3_rmg::Cells;

use crate::shape::{Grid, chains, deviation, straight, teeth, turns};

const WATER: u8 = 8;
const ROCK: u8 = 9;
/// A map file's: no zones known.
const NO_ZONE: u8 = 0xFF;
/// The lengths a straight run is counted from, and the stretches a border's bend is measured over.
const RUNS: [usize; 3] = [3, 6, 12];
const STRETCHES: [usize; 3] = [12, 24, 48];

/// Three kinds of outline by the statistics' prefix, each a list of chains of cell corners.
pub fn outlines(side: i32, zone: &[u8], land: &[u8]) -> [(&'static str, Vec<Vec<[i32; 2]>>); 3] {
    let grid = Grid(side);
    let zoned = zone.iter().any(|&z| z != NO_ZONE);
    [
        (
            "zones",
            chains(grid, |i| zoned.then_some(i32::from(zone[i]))),
        ),
        (
            "terrains",
            chains(grid, |i| (land[i] != WATER).then_some(i32::from(land[i]))),
        ),
        (
            "coast",
            chains(grid, |i| {
                (land[i] != ROCK).then_some(i32::from(land[i] == WATER))
            }),
        ),
    ]
}

/// The statistics of one kind of outline, named `<kind>_<statistic>`; none where there is no outline.
///
/// `turns`: corners per edge. `teeth`: of the corners, those that turn back within two edges.
/// `straight_n`: the share of the edges in runs of `n` or more. `bend_n`: how far, in cells, a stretch
/// of `n` edges stands off its chord.
pub fn course(kind: &str, lines: &[Vec<[i32; 2]>]) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    let mut put = |name: String, value: Option<f64>| {
        if let Some(v) = value {
            out.insert(format!("{kind}_{name}"), v);
        }
    };
    put("turns".to_owned(), turns(lines));
    put("teeth".to_owned(), teeth(lines));
    for n in RUNS {
        put(format!("straight_{n}"), straight(lines, n));
    }
    for n in STRETCHES {
        put(format!("bend_{n}"), deviation(lines, n));
    }
    out
}

/// All of a level's borders' statistics straight from the generator's cells, whichever step left them.
#[allow(dead_code)] // For the examples that take this file in.
pub fn of_cells(cells: &Cells, z: i32) -> BTreeMap<String, f64> {
    let (side, _, _) = cells.size();
    let level = (side * side) as usize;
    let of = &cells.cells()[z as usize * level..][..level];
    let zone: Vec<u8> = of.iter().map(|c| c.zone_byte()).collect();
    let land: Vec<u8> = of.iter().map(|c| c.land() as u8).collect();
    (outlines(side, &zone, &land).iter())
        .flat_map(|(kind, lines)| course(kind, lines))
        .collect()
}
