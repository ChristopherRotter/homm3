use alloc::vec::Vec;

use super::super::estimate::tests::objectives;
use super::super::model::tests::problem;
use super::super::problem::UNIT;
use super::super::tests::Picture;
use super::*;
use crate::objective::LayoutObjective::{Pieces, Size};
use crate::part::Zone;
use crate::part::ZoneKind::{ComputerStart, HumanStart, Treasure};
use crate::plan::tests::{connection, zone};
use crate::starts::Starts;

/// A layout of zones on `levels`, 10 cells apart along x.
fn on(levels: &[u8]) -> Layout {
    Layout {
        at: (0..levels.len() as i32)
            .map(|k| [k * 10 * UNIT, 0])
            .collect(),
        level: levels.to_vec(),
        factor: UNIT,
    }
}

/// What the judge has of `rows` (level after level), its aims the pieces' with `pieces`.
fn judged(problem: &Problem, levels: &[u8], rows: &[&str], pieces: bool) -> Estimate {
    let aims = Aims::new(&objectives(&[(if pieces { Pieces } else { Size }, 1)], &[]));
    let mut picture = Picture::new(problem.zones(), problem.levels, rows);
    let mut judge = Judge::new(problem, &aims, &mut picture);
    let mut held = Map::new(problem);
    let whole = |judge: &mut Judge<'_>, held: &Map| judge.estimate(Part::Whole, &on(levels), held);
    let first = whole(&mut judge, &held).expect("a map");
    // The buffers carry nothing from map to map.
    assert_eq!(whole(&mut judge, &held), Some(first));
    judge.keep(&mut held);
    // A level drawn alone beside the other as it was gives the same.
    for part in [Part::Whole, Part::Above, Part::Below] {
        assert_eq!(judge.estimate(part, &on(levels), &held), Some(first));
        judge.keep(&mut held);
        assert_eq!(judge.worth(part, &on(levels), &held), aims.worth(&first));
    }
    first
}

// covers: RMG-AIM-004, RMG-AIM-006, RMG-AIM-007, RMG-AIM-008, RMG-AIM-011
/// Zones A, B and C on 6 × 6: 18, 12 and 5 cells of land and one of none, C only at a corner of
/// A's, B's border with both.
#[test]
fn a_drawn_map_is_measured() {
    let p = problem(6, 1, Water::None, &[10; 3], &[[0, 1], [1, 2], [2, 0]]);
    let rows = ["AAAAAA", "AAAAAA", "AAABBB", "BBBBBB", "BCCCCC", "BB...."];
    let e = judged(&p, &[0; 3], &rows, false);
    let land = [15, 12, 5];
    let target = 32.0 / 3.0;
    let errors = land.map(|l| 1.0 - f64::from(l).min(target) / f64::from(l).max(target));
    let close = |v: i64, exact: f64| (v as f64 / ONE as f64 - exact).abs() < 2e-5;
    assert!(close(e.size, errors.iter().sum::<f64>() / 3.0), "{e:?}");
    assert!(close(e.worst, errors[2]));
    // Each about its own centroid, its cells unit squares: C a row of 5 cells.
    let spread = |cells: &[(f64, f64)]| {
        let n = cells.len() as f64;
        let mean = |f: fn(&(f64, f64)) -> f64| cells.iter().map(f).sum::<f64>() / n;
        let (x, y) = (mean(|c| c.0), mean(|c| c.1));
        let squares = cells
            .iter()
            .map(|c| (c.0 - x) * (c.0 - x) + (c.1 - y) * (c.1 - y));
        1.0 - n * n / (core::f64::consts::TAU * (squares.sum::<f64>() + n / 6.0))
    };
    let of = |zone: char| -> Vec<(f64, f64)> {
        let all = rows.iter().enumerate().flat_map(|(y, row)| {
            (row.chars().enumerate()).map(move |(x, c)| (c, (x as f64, y as f64)))
        });
        all.filter(|c| c.0 == zone).map(|c| c.1).collect()
    };
    let mean = ['A', 'B', 'C'].map(|z| spread(&of(z))).iter().sum::<f64>() / 3.0;
    assert!(close(e.spread, mean), "{} {mean}", e.spread);
    assert!(close(e.no_zone, 4.0 / 36.0));
    // B has a long border with both, A and C touch nowhere.
    assert_eq!((e.miss, e.apart), (Some(ONE / 3), Some(ONE / 3)));
    assert_eq!(e.gap, 20 * ONE / 18);
    assert_eq!(
        (e.ungated, e.levels, e.sea, e.pieces),
        (None, None, None, None)
    );
}

// covers: RMG-AIM-011
/// A water zone's cells are of no template zone, but of a zone, whatever its number.
#[test]
fn a_water_zones_cells_are_of_a_zone() {
    let p = problem(4, 1, Water::Normal, &[10], &[]);
    let e = judged(&p, &[0], &["AAAA", "AA~~", "~~~~", "~..."], false);
    assert_eq!(
        (e.no_zone, e.sea),
        (3 * ONE / 16, Some(ONE - 2_000 * ONE / 6_250))
    );
}

// covers: RMG-AIM-004
/// A border of less than eight common cells is doubted; a common corner is no border.
#[test]
fn a_short_border_is_doubted() {
    let p = problem(4, 1, Water::None, &[10; 2], &[[0, 1]]);
    // A side and a corner: two of eight.
    let short = judged(&p, &[0; 2], &["A...", "AB..", "....", "...."], false);
    assert_eq!((short.miss, short.apart), (Some(ONE * 36 / 64), Some(0)));
    let corner = judged(&p, &[0; 2], &["A...", ".B..", "....", "...."], false);
    assert_eq!(
        (corner.miss, corner.apart),
        (Some(ONE * 49 / 64), Some(ONE))
    );
    assert_eq!(corner.gap, 0);
    // Water of a zone is of its border too; among islands it takes 40 cells.
    let water = judged(&p, &[0; 2], &["AaB.", "AbB.", "AaBB", "AAbB"], false);
    assert_eq!((water.miss, water.apart), (Some(0), Some(0)));
    let p = problem(4, 1, Water::Islands, &[10; 2], &[[0, 1]]);
    let islands = judged(&p, &[0; 2], &["A...", "AB..", "....", "...."], false);
    let lacks = 40 - 2;
    assert_eq!(islands.miss, Some(lacks * lacks * ONE / 1_600));
}

// covers: RMG-AIM-006, RMG-AIM-012
/// Islands grow by half a cell for each side of their coast, on level 0; the sea is the rest.
#[test]
fn islands_grow_and_the_sea_is_what_is_left() {
    let rows = ["....", ".AA.", ".Aa.", "...."];
    let map = |water: Water, level: u8| {
        let mut p = problem(4, 2, water, &[10], &[]);
        p.sea = Some(5_000);
        let above = if level == 0 { rows } else { ["...."; 4] };
        let below = if level == 0 { ["...."; 4] } else { rows };
        let both: Vec<&str> = above.into_iter().chain(below).collect();
        let e = judged(&p, &[level], &both, false);
        assert_eq!(e.no_zone, 28 * ONE / 32);
        e.sea.expect("a sea")
    };
    // Three cells and eight sides: 7 of 16 land; the target is 8.
    assert_eq!(map(Water::Islands, 0), ONE - ONE * 8 / 9);
    assert_eq!(map(Water::Normal, 0), ONE - ratio_of(8, 13));
    assert_eq!(map(Water::Islands, 1), ONE / 2);
}

fn ratio_of(less: i64, more: i64) -> i64 {
    super::super::estimate::ratio(less * ONE / 16, more * ONE / 16)
}

// covers: RMG-AIM-013
/// The players' starts on the drawn map, one of them on each level; nothing without players.
#[test]
fn unlike_starts_are_seen() {
    let mut p = problem(6, 2, Water::None, &[10; 3], &[[0, 1], [1, 2]]);
    let zones = [(0, HumanStart), (1, Treasure), (2, ComputerStart)].map(|(id, kind)| Zone {
        kind,
        ownership: id + 1,
        ..zone(id)
    });
    let ends = [connection(0, 1, false), connection(1, 2, false)];
    let above = ["AAAA..", "AAAA..", "......", "BBBB..", "BBBB..", "......"];
    let below = ["......", "CCC...", "CCC...", "......", "......", "......"];
    let rows: Vec<&str> = above.into_iter().chain(below).collect();
    assert_eq!(judged(&p, &[0, 0, 1], &rows, false).starts, None);
    p.starts = Starts::new(&zones, &ends, &[Some(0); 8]);
    // Land 8 and 6; ways 3 and, half a column aside, 2.
    let ways = 1.0 - 4.25_f64.sqrt() / 3.0;
    let mean = (0.25 + ways) / 2.0 * ONE as f64;
    let seen = judged(&p, &[0, 0, 1], &rows, false).starts;
    let seen = seen.expect("two players") as f64;
    assert!((seen - mean).abs() < 1e-3 * ONE as f64, "{seen} {mean}");
}

// covers: RMG-AIM-009
/// The land off its zone's largest piece, looked at only when it is asked for: corners join, a
/// zone's water and the other level do not.
#[test]
fn pieces_are_counted_when_asked_for() {
    let p = problem(4, 2, Water::None, &[10; 2], &[]);
    let rows = [
        "AA..", "..A.", "...a", "A..A", // A: 3 and two single ones.
        "BB.B", "BB.B", "...B", "B...",
    ];
    assert_eq!(judged(&p, &[0, 1], &rows, false).pieces, None);
    let e = judged(&p, &[0, 1], &rows, true);
    assert_eq!(e.pieces, Some(6 * ONE / 13));
    let none = judged(&p, &[0, 1], &["...."; 8], true);
    assert_eq!((none.pieces, none.size), (Some(0), 0));
    assert_eq!(none.spread, ONE);
}

/// A map step 2 refuses is worth less than any other.
#[test]
fn a_refused_map_is_the_worst() {
    let p = problem(4, 1, Water::None, &[10], &[]);
    let aims = Aims::new(&objectives(&[(Size, 1)], &[]));
    let mut picture = Picture::new(1, 1, &[]);
    let mut judge = Judge::new(&p, &aims, &mut picture);
    let mut held = Map::new(&p);
    for part in [Part::Whole, Part::Above, Part::Below] {
        assert_eq!(judge.worth(part, &on(&[0]), &held), Worth::REFUSED);
        judge.keep(&mut held);
    }
}

/// The sums of a row's cells are those of its cells one by one.
#[test]
fn a_run_adds_its_cells() {
    for (from, to, y) in [(0, 1, 0), (0, 144, 143), (7, 19, 5), (143, 144, 2)] {
        let mut land = Land::default();
        land.add(from, to, y, true);
        let sum = |f: fn(u64, u64) -> u64| (from..to).map(|x| f(x as u64, y as u64)).sum::<u64>();
        assert_eq!(land.cells, sum(|_, _| 1));
        assert_eq!(land.sum, [sum(|x, _| x), sum(|_, y| y)]);
        assert_eq!(land.squares, sum(|x, y| x * x + y * y));
    }
}
