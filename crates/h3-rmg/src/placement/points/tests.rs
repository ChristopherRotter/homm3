use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::settings::Water;
use crate::starts::Starts;

/// The kept points' directions, zone by zone, of zones of `bases` standing `at` on `level`, all of
/// `size` cells, on a map of 72 cells.
fn kept(bases: &[i32], at: &[[i32; 2]], level: u8, size: i32) -> Vec<Vec<usize>> {
    let problem = Problem {
        cells: 72,
        side: 72 * UNIT,
        levels: 2,
        water: Water::Normal,
        base: bases.to_vec(),
        demand: vec![1; bases.len()],
        radius: vec![size * UNIT; bases.len()],
        links: Vec::new(),
        anywhere: vec![true; bases.len()],
        sea: None,
        starts: Starts::default(),
        partition_units: true,
    };
    let layout = Layout {
        at: at.iter().map(|p| p.map(|v| v * UNIT)).collect(),
        level: vec![level; bases.len()],
        factor: UNIT,
    };
    let sizes = vec![size; bases.len()];
    let now = Zones {
        layout: &layout,
        sizes: &sizes,
    };
    let mut points = Points::new(bases.len());
    points.update(&problem, now, u128::MAX, [true, true]);
    let mut copy = Points::new(0);
    copy.copy_from(&points);
    assert_eq!(copy.all, points.all);
    (0..bases.len())
        .map(|k| {
            (0..AROUND)
                .filter(|&d| points.get(k, d).is_some())
                .collect()
        })
        .collect()
}

// covers: RMG-ZON-010, RMG-ZON-011
/// A zone of size 5 has its points 10 cells off, and they keep 0.8 of its base and size off it: at
/// a base of 7 all do, at 8 (10.4 cells) none. Two neighbours are 7.7 cells apart, less than the 8
/// two water zones of size 5 ask for, so level 0 keeps every other one.
#[test]
fn points_keep_off_zones_and_each_other() {
    let middle = [[36, 36]];
    assert_eq!(kept(&[7], &middle, 1, 5), [[0, 1, 2, 3, 4, 5, 6, 7]]);
    assert_eq!(kept(&[7], &middle, 0, 5), [[0, 2, 4, 6]]);
    assert_eq!(kept(&[8], &middle, 1, 5), [[]; 1]);
    // Exactly 0.8 of both away is far enough; the diagonals' points are half a unit short of it.
    assert_eq!(kept(&[15], &middle, 1, 10), [[0, 2, 4, 6]]);
    // Another zone 12 cells to the right blocks what is nearer to it than 0.8 × (10 + 5).
    assert_eq!(
        kept(&[5, 10], &[[36, 36], [48, 36]], 1, 5),
        [vec![2, 3, 4, 5, 6], vec![]]
    );
}

/// A point off the map stays while the point half-way is on it.
#[test]
fn a_point_leaves_the_map_by_half_its_way() {
    let at = |x, y| kept(&[1], &[[x, y]], 1, 5);
    assert_eq!(at(4, 36), [[0, 1, 2, 3, 5, 6, 7]]);
    assert_eq!(at(5, 36), [[0, 1, 2, 3, 4, 5, 6, 7]]);
    assert_eq!(at(67, 36), [[1, 2, 3, 4, 5, 6, 7]]);
    assert_eq!(at(66, 36), [[0, 1, 2, 3, 4, 5, 6, 7]]);
    assert_eq!(at(36, 2), [[0, 1, 2, 3, 4]]);
    assert_eq!(at(36, 71), [[0, 4, 5, 6, 7]]);
}
