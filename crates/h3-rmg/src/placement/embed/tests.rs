use alloc::vec;

use super::super::model::Model;
use super::super::model::tests::problem;
use super::super::problem::UNIT;
use super::*;
use crate::settings::Water;

fn at(cells: &[([i32; 2], u8)]) -> Layout {
    Layout {
        at: cells.iter().map(|(p, _)| p.map(|v| v * UNIT)).collect(),
        level: cells.iter().map(|c| c.1).collect(),
        factor: UNIT,
    }
}

/// A wheel's hub and rim: its graph fits the plane in one way, and from anywhere it ends there,
/// every connection's zones side by side or above each other, none crossed.
#[test]
fn a_planar_graph_ends_flat() {
    let links = [
        [0, 1],
        [0, 2],
        [0, 3],
        [0, 4],
        [0, 5],
        [1, 2],
        [2, 3],
        [3, 4],
        [4, 5],
        [5, 1],
        [2, 1],
    ];
    let mut rng = Rng::from_seed(3);
    for levels in [1, 2] {
        let p = problem(72, levels, Water::None, &[10; 6], &links);
        let layout = embedded(&p, 60_000, &mut rng);
        let model = Model::new(&p, &layout);
        assert!(model.meetings().iter().all(|m| m.near), "{levels}");
        let energy = Energy::new(&p);
        assert_eq!(energy.links.len(), 10);
        let crossed = |i: usize| energy.crossed(&layout, i, &[]);
        assert!((0..10).all(|i| crossed(i) == 0), "{levels}");
        let under = energy.under(&layout);
        assert_eq!(
            under,
            if levels > 1 { energy.demand / 2 } else { 0 },
            "{levels}"
        );
        assert_eq!(layout.factor, UNIT);
    }
}

/// The search always ends and answers: without work, with one zone, without links, with discs of
/// no width, on a level each zone has to stay on.
#[test]
fn the_stage_ends_whatever_it_gets() {
    let mut rng = Rng::from_seed(4);
    for (bases, links) in [
        (&[10][..], &[][..]),
        (&[10, 10], &[]),
        (&[1, 1_024, 5], &[[0, 1], [1, 2]]),
        (&[1, 1_024, 1, 1_024], &[[0, 2], [1, 2]]),
    ] {
        for levels in [1, 2] {
            let mut p = problem(36, levels, Water::Normal, bases, links);
            p.anywhere = vec![false; bases.len()];
            for work in [0, 1, 5_000] {
                let layout = embedded(&p, work, &mut rng);
                assert_eq!(layout.at.len(), bases.len());
                assert!(layout.level.iter().all(|&l| l == 0));
                let range = 3 * UNIT..=32 * UNIT;
                assert!(layout.at.iter().flatten().all(|v| range.contains(v)));
            }
        }
    }
}

/// The energy's parts by hand, on a map of 36 cells.
#[test]
fn the_energy_is_what_is_amiss() {
    let of = |p: &Problem, cells: &[([i32; 2], u8)]| Energy::new(p).at(&at(cells), &[0]);
    let square = |v: i64| (v * v) >> 20;
    // Discs of 14.36 cells, 24 apart: into each other from 0.9 of 28.72 on; both over the edge,
    // which they shall keep 11.49 off.
    let p = problem(36, 1, Water::None, &[10; 2], &[]);
    assert_eq!(p.radius, [3_676; 2]);
    let clear = 7_352_i64 * 7_352 * 81 / 100;
    let deep = ONE - (24 * 256 * 24 * 256) * ONE / clear;
    let edge = ONE - 6 * 256 * ONE / 2_940;
    assert_eq!(
        of(&p, &[([6, 18], 0), ([30, 18], 0)]),
        square(deep) + square(edge)
    );
    assert_eq!(of(&p, &[([18, 18], 0); 2]), ONE);
    // Connected ones cost nothing up to 0.95 of 28.72, then 0.3 of what their distance squared is
    // more than that; above each other up to the half.
    let p = problem(36, 1, Water::None, &[10; 2], &[[1, 0]]);
    let beside = 7_352_i64 * 7_352 * 361 / 400;
    let energy = Energy::new(&p);
    let apart =
        |far: i32, level: u8| energy.apart(&at(&[([0, 0], 0), ([far, 0], level)]), energy.links[0]);
    assert_eq!(apart(27, 0), 0);
    let far = 30 * 256 * 30 * 256;
    assert_eq!(apart(30, 0), (far * ONE / beside - ONE) * 3 / 10);
    let above = 7_352_i64 * 7_352 / 4;
    assert_eq!((apart(14, 1) == 0, apart(15, 1) > 0), (true, true));
    assert_eq!(apart(30, 1), (far * ONE / above - ONE) * 3 / 10);

    // Two connections cross, or share a zone, or lie on two levels.
    let p = problem(36, 2, Water::None, &[10; 4], &[[0, 1], [2, 3], [0, 2]]);
    let energy = Energy::new(&p);
    let cross = [([5, 5], 0), ([30, 30], 0), ([5, 30], 0), ([30, 5], 0)];
    let crossed = |cells: &[([i32; 2], u8)], moved: &[usize]| energy.crossed(&at(cells), 0, moved);
    assert_eq!(crossed(&cross, &[0]), ONE / 2);
    assert_eq!(crossed(&cross, &[0, 3]), ONE / 4);
    let mut below = cross;
    (below[2].1, below[3].1) = (1, 1);
    assert_eq!(crossed(&below, &[0]), 0);
    below[3].1 = 0;
    assert_eq!(
        (crossed(&below, &[0]), energy.crossed(&at(&below), 1, &[2])),
        (0, 0)
    );
    // All zones on one level, a quarter of the demand below, half of it.
    assert_eq!(energy.balance(0), 4 * ONE);
    assert_eq!(energy.balance(energy.demand / 4), ONE);
    assert_eq!(energy.balance(energy.demand / 2), 0);
}

/// What a move changes of the parts that hang on its zones is what it changes of the whole.
#[test]
fn a_moves_part_is_the_wholes() {
    let mut rng = Rng::from_seed(8);
    let bases = [10, 24, 7, 15, 9, 30, 12];
    let mut links = vec![[0, 1], [1, 2], [2, 3], [3, 0], [1, 3], [4, 5]];
    links.extend([[5, 6], [6, 0], [2, 5], [4, 0]]);
    for levels in [1, 2] {
        let p = problem(72, levels, Water::None, &bases, &links);
        let energy = Energy::new(&p);
        let whole = |layout: &Layout| -> i64 {
            // Zone k's part among the zones from k on, each connection at its first zone.
            let all: Vec<usize> = (0..7).collect();
            let single = |k: usize| energy.at(layout, &all[..=k]) - energy.at(layout, &all[..k]);
            // Every connection hangs on a moved zone, so each of a crossing's two counts half.
            assert_eq!(energy.at(layout, &all), (0..7).map(single).sum::<i64>());
            energy.at(layout, &all)
        };
        for _ in 0..500 {
            let from = Layout::random(&p, &mut rng);
            let mut to = from.clone();
            let moved = [rng.below(7) as usize, rng.below(7) as usize];
            let moved = if moved[0] == moved[1] {
                &moved[..1]
            } else {
                &moved[..]
            };
            let other = Layout::random(&p, &mut rng);
            for &k in moved {
                (to.at[k], to.level[k]) = (other.at[k], other.level[k]);
            }
            let part = energy.at(&to, moved) - energy.at(&from, moved);
            assert_eq!(part, whole(&to) - whole(&from));
        }
    }
}
