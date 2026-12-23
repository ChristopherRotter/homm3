use alloc::vec::Vec;

use h3_kernel::Rng;

use super::*;
use crate::settings::Water;
use crate::starts::Starts;
use crate::starts::tests::first_three;

/// `bases` zones on a map of `side`, joined by `links`.
pub(crate) fn problem(
    side: i32,
    levels: usize,
    water: Water,
    bases: &[i32],
    links: &[[u8; 2]],
) -> Problem {
    let demand: Vec<i64> = bases.iter().map(|&b| i64::from(b * b)).collect();
    let sum: i64 = demand.iter().sum();
    let area = i64::from(side * side * levels as i32) * 65536 * 113;
    Problem {
        cells: side,
        side: side * 256,
        levels,
        water,
        base: bases.to_vec(),
        radius: demand
            .iter()
            .map(|d| (d * area / (355 * sum)).isqrt() as i32)
            .collect(),
        demand,
        links: links.to_vec(),
        anywhere: bases.iter().map(|_| levels > 1).collect(),
        sea: (water != Water::None).then_some(2_000),
        starts: Starts::default(),
        partition_units: true,
    }
}

fn drawn(problem: &Problem, rng: &mut Rng) -> Layout {
    let n = problem.zones();
    let side = problem.side as u32;
    let mut l = Layout {
        at: (0..n)
            .map(|_| [rng.below(side) as i32, rng.below(side) as i32])
            .collect(),
        level: (0..n)
            .map(|_| rng.below(problem.levels as u32) as u8)
            .collect(),
        factor: 128 + rng.below(192) as i32,
    };
    l.clamp(problem);
    l
}

#[test]
fn a_walk_gives_what_a_fresh_model_does() {
    let mut rng = Rng::from_seed(7);
    for (side, n) in [(36, 4), (72, 12), (108, 24), (144, 40), (144, 127)] {
        for water in [Water::None, Water::Normal] {
            for levels in [1, 2] {
                let bases: Vec<i32> = (0..n).map(|_| 5 + rng.below(30) as i32).collect();
                let links: Vec<[u8; 2]> = (1..n)
                    .map(|k| [k as u8, rng.below(k as u32) as u8])
                    .collect();
                let mut problem = problem(side, levels, water, &bases, &links);
                problem.starts = first_three(&links);
                let mut layout = drawn(&problem, &mut rng);
                let mut model = Model::new(&problem, &layout);
                for step in 0..60 {
                    let mut next = layout.clone();
                    match rng.below(4) {
                        0 => {
                            let k = rng.below(n as u32) as usize;
                            next.at[k] = drawn(&problem, &mut rng).at[k];
                        }
                        1 => {
                            let k = rng.below(n as u32) as usize;
                            next.level[k] = rng.below(levels as u32) as u8;
                        }
                        2 if step % 5 == 0 => next.factor = 128 + rng.below(192) as i32,
                        2 => {
                            let a = rng.below(n as u32) as usize;
                            let b = rng.below(n as u32) as usize;
                            next.at.swap(a, b);
                            next.level.swap(a, b);
                        }
                        _ => {
                            let k = rng.below(n as u32) as usize;
                            for v in &mut next.at[k] {
                                *v += rng.below(2048) as i32 - 1024;
                            }
                        }
                    }
                    next.clamp(&problem);
                    model.go(&next);
                    let fresh = Model::new(&problem, &next);
                    assert_eq!(
                        model.estimate(),
                        fresh.estimate(),
                        "{side} {n} {water:?} {levels} {step}"
                    );
                    assert_eq!(model.meetings(), fresh.meetings());
                    assert_eq!(model.cells(), fresh.cells());
                    if water == Water::None {
                        let sum: i64 = model
                            .cells()
                            .iter()
                            .zip(&next.level)
                            .filter(|(_, l)| **l == 0)
                            .map(|(c, _)| c.shape.area)
                            .sum();
                        // Two zones on one spot, in a corner say, have the same cell each.
                        let upper = (next.at.iter().zip(&next.level)).filter(|(_, l)| **l == 0);
                        let mut spots: Vec<[i32; 2]> = upper.map(|(at, _)| *at).collect();
                        spots.sort_unstable();
                        let alone = spots.windows(2).all(|w| w[0] != w[1]);
                        if alone && next.level.contains(&0) {
                            assert_eq!(sum, i64::from(side * side) * AREA_CELL);
                        }
                    }
                    if rng.below(2) == 0 {
                        model.back();
                        assert_eq!(model.layout(), &layout);
                    } else {
                        layout = next;
                    }
                }
            }
        }
    }
}

/// A layout of positions in cells and levels, the sizes at `factor`.
fn layout(at: &[([i32; 2], u8)], factor: i32) -> Layout {
    Layout {
        at: at.iter().map(|(p, _)| p.map(|v| v * 256)).collect(),
        level: at.iter().map(|&(_, l)| l).collect(),
        factor,
    }
}

/// `v` of [`ONE`] in ten-thousandths.
fn parts(v: i64) -> i64 {
    (v * 10_000 + ONE / 2) / ONE
}

// covers: RMG-AIM-004, RMG-AIM-006, RMG-AIM-007, RMG-AIM-008
/// Three zones in strips of a 36 × 36 map, 12, 12 and 12 cells wide, that ask for 1 : 1 : 4 of
/// it: 216, 216 and 864 cells against 432 each, off by a half each. The outer two do not meet.
#[test]
fn three_strips_are_estimated() {
    let p = problem(36, 1, Water::None, &[5, 5, 10], &[[0, 1], [1, 2], [2, 0]]);
    let model = Model::new(
        &p,
        &layout(&[([6, 18], 0), ([18, 18], 0), ([30, 18], 0)], 256),
    );
    let e = *model.estimate();
    assert_eq!([e.size, e.worst].map(parts), [5_000, 5_000]);
    // A strip of 12 × 36: 1 - 432 × 12 / (2 π (12² + 36²)) = 0.4270.
    assert_eq!(parts(e.spread), 4_270);
    assert_eq!([e.miss, e.apart].map(|v| v.map(parts)), [Some(3_333); 2]);
    // 24 cells of 36, over three connections.
    assert_eq!(parts(e.gap), 2_222);
    assert_eq!(([e.ungated, e.levels, e.sea], e.no_zone), ([None; 3], 0));
    let missed: Vec<i64> = model.meetings().iter().map(|m| m.missed).collect();
    assert_eq!(missed, [0, 0, ONE]);
}

// covers: RMG-AIM-005, RMG-AIM-010, RMG-AIM-011, RMG-CON-016
/// A zone alone on each level: the upper has all of it, the lower the octagon its points leave,
/// 3.3137 times its size squared. They share that; a gate is sure of its place from 150 cells on.
#[test]
fn two_levels_are_estimated() {
    let p = problem(36, 2, Water::None, &[5, 5], &[[0, 1]]);
    // A disc of half the land has the radius 20.3.
    let at = [([18, 18], 0), ([18, 18], 1)];
    let model = Model::new(&p, &layout(&at, 126));
    assert_eq!(p.size(1, 1, 126), 10);
    let e = *model.estimate();
    let area = model.cells()[1].shape.area as f64 / AREA_CELL as f64;
    assert!((area - 331.37).abs() < 0.1);
    assert_eq!(parts(e.levels.unwrap()), 10_000 - 2_557);
    assert_eq!(parts(e.no_zone), (10_000 - 2_557) / 2 + 1);
    assert_eq!([e.miss, e.ungated], [Some(0); 2]);
    assert_eq!([e.apart, e.sea], [None; 2]);
    assert_eq!(e.size, 0);
    // A size of 5 leaves 82.8 cells of the 150 that make a gate sure: the boxes overlap, it is
    // missed by the square of what is lacking.
    let small = Model::new(&p, &layout(&at, 63));
    assert_eq!(small.estimate().miss.map(parts), Some(2_005));
    assert_eq!(small.estimate().ungated, Some(0));
    assert_eq!(small.estimate().gap, 0);
    // Nobody below: the levels are as wrong as can be, half the map no zone's.
    let above = [([9, 18], 0), ([27, 18], 0)];
    let above = *Model::new(&p, &layout(&above, 256)).estimate();
    assert_eq!((above.levels, above.no_zone), (Some(ONE), ONE / 2));
}

// covers: RMG-AIM-005
/// Two octagons on two levels whose boxes do not overlap have no gate.
#[test]
fn zones_beside_each_other_have_no_gate() {
    let p = problem(72, 2, Water::Normal, &[10, 10], &[[0, 1]]);
    let model = Model::new(&p, &layout(&[([15, 36], 0), ([57, 36], 1)], 64));
    let e = *model.estimate();
    assert_eq!((e.miss, e.ungated, e.apart), (Some(ONE), Some(ONE), None));
    assert_eq!(parts(e.gap), 5_833);
}

// covers: RMG-AIM-012
/// The sea is what level 0's land leaves of it, against its target. A zone of size 10 on 36 × 36
/// stands between four water zones, 20 cells off (the diagonal ones are too near to those), in a
/// square of 400 cells: an island of 307, or with normal water land of 528.
#[test]
fn the_sea_is_held_against_its_target() {
    let at = [([18, 18], 0)];
    let sea = |water: Water, target: Option<u16>, size: i32| {
        let mut p = problem(36, 1, water, &[10], &[]);
        p.sea = target;
        let factor = size * 65_536 / p.radius[0] + 1;
        if target != Some(0) {
            assert_eq!(p.size(0, 0, factor), size);
        }
        let e = *Model::new(&p, &layout(&at, factor)).estimate();
        assert_eq!((e.miss, e.gap), (None, 0));
        e.sea.map(parts)
    };
    let islands = |target| sea(Water::Islands, target, 10);
    assert_eq!(islands(None), None);
    assert_eq!(islands(Some(5_000)), Some(3_448));
    assert_eq!(islands(Some(10_000)), Some(2_369));
    assert_eq!(islands(Some(0)), Some(10_000));
    assert_eq!(sea(Water::Normal, Some(2_000), 10), Some(6_625));
    // At a size of 36 no point is on the map: no sea but around an island.
    assert_eq!(sea(Water::Normal, Some(2_000), 36), Some(10_000));
    assert_eq!(sea(Water::Normal, Some(0), 36), Some(0));
    assert_eq!(sea(Water::Islands, Some(5_000), 36), Some(5_380));
}

/// The pairs are 12 a zone and 50 a cell cut, and 18 a ground two zones on two levels may share.
#[test]
fn the_work_is_counted_in_pairs() {
    let p = problem(36, 1, Water::None, &[10, 10], &[]);
    let mut model = Model::new(&p, &layout(&[([9, 18], 0), ([27, 18], 0)], 256));
    assert_eq!(model.pairs, 2 * 12 + 2 * 50);
    let next = layout(&[([10, 18], 0), ([27, 18], 0)], 256);
    model.go(&next);
    assert_eq!(model.pairs, 2 * (2 * 12 + 2 * 50));
    // Nothing moved, nothing cut.
    model.go(&next);
    assert_eq!(model.pairs, 2 * (2 * 12 + 2 * 50) + 2 * 12);
    assert_eq!(model.layout(), &next);
    let p = problem(36, 2, Water::None, &[10, 10], &[[0, 1]]);
    let above = |x: i32| layout(&[([18, 18], 0), ([x, 18], 1)], 64);
    assert_eq!(Model::new(&p, &above(18)).pairs, 2 * 12 + 2 * 50 + 18);
}

/// As many zones as a template may have, all on one cell, on the map's corners or on its middle,
/// and no zone at all: the estimates stay between nothing and the worst.
#[test]
fn crowded_and_empty_layouts_are_estimated() {
    let within = |e: &Estimate| {
        let all = [e.miss, e.apart, e.ungated, e.levels, e.sea];
        (all.into_iter().flatten())
            .chain([e.size, e.worst, e.spread, e.no_zone, e.risk])
            .all(|v| (0..=ONE).contains(&v))
            && (0..=2 * ONE).contains(&e.gap)
    };
    let bases: Vec<i32> = (0..127)
        .map(|k| if k % 2 == 0 { 1_024 } else { 1 })
        .collect();
    let links: Vec<[u8; 2]> = (1..127).map(|k| [k - 1, k]).collect();
    for water in [Water::None, Water::Islands] {
        let p = problem(144, 2, water, &bases, &links);
        for spots in [
            &[[72, 72]][..],
            &[[0, 0], [143, 143]],
            &[[0, 143], [1, 143], [143, 0]],
        ] {
            for levels in [1, 2] {
                let at: Vec<_> = (0..127)
                    .map(|k| (spots[k % spots.len()], (k / 3 % levels) as u8))
                    .collect();
                for factor in [0, 256, 1_024] {
                    let model = Model::new(&p, &layout(&at, factor));
                    let e = model.estimate();
                    assert!(within(e), "{spots:?} {levels} {factor} {e:?}");
                }
            }
        }
        let none = problem(36, 2, water, &[], &[]);
        assert!(within(Model::new(&none, &layout(&[], 256)).estimate()));
    }
}

/// Zones on the crossings of a coarse grid, where many share a spot and many sides run through one
/// point: moves back and forth leave the cells a fresh model cuts, whatever came first.
#[test]
fn ties_do_not_hang_on_the_way_there() {
    let mut rng = Rng::from_seed(5);
    for round in 0..12 {
        let side = [36, 72, 144][round % 3];
        let n = 4 + rng.below(12) as u8;
        let water = [Water::None, Water::Normal, Water::Islands][round / 3 % 3];
        let bases: Vec<i32> = (0..n).map(|_| 5 + rng.below(30) as i32).collect();
        let links: Vec<[u8; 2]> = (1..n).map(|k| [k, k - 1]).collect();
        let mut problem = problem(side, 1 + round % 2, water, &bases, &links);
        problem.starts = first_three(&links);
        let mut layout = drawn(&problem, &mut rng);
        let mut model = Model::new(&problem, &layout);
        for _ in 0..80 {
            let mut next = layout.clone();
            let k = rng.below(n.into()) as usize;
            next.at[k] = [0; 2].map(|_| rng.below(7) as i32 * problem.side / 6);
            next.clamp(&problem);
            model.go(&next);
            let fresh = Model::new(&problem, &next);
            assert_eq!(model.cells(), fresh.cells());
            assert_eq!(model.meetings(), fresh.meetings());
            assert_eq!(model.estimate(), fresh.estimate());
            if rng.below(3) == 0 {
                model.back();
            } else {
                layout = next;
            }
        }
    }
}
