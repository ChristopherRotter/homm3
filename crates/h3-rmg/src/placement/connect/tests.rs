use super::super::model::tests::problem;
use super::*;
use crate::settings::Water;

fn at(cells: &[([i32; 2], u8)]) -> Layout {
    Layout {
        at: cells.iter().map(|(p, _)| p.map(|v| v * UNIT)).collect(),
        level: cells.iter().map(|c| c.1).collect(),
        factor: UNIT,
    }
}

/// Zones that may stand anywhere, no two of whose links meet at first, end side by side or above
/// each other.
#[test]
fn connected_zones_end_near_each_other() {
    let mut rng = Rng::from_seed(3);
    let links = [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 0]];
    for levels in [1, 2] {
        let p = problem(72, levels, Water::None, &[10, 14, 10, 14, 10, 14], &links);
        let layout = connected(&p, 100_000, &mut rng);
        let model = Model::new(&p, &layout);
        assert!(model.meetings().iter().all(|m| m.near), "{levels}");
        assert_eq!(layout.factor, UNIT);
    }
}

/// The search always ends and answers: without work, with one zone (which nothing moves off the
/// middle and which has no pair to count), without links, on a level each zone has to stay on.
#[test]
fn the_stage_ends_whatever_it_gets() {
    let mut rng = Rng::from_seed(4);
    for (bases, links) in [
        (&[10][..], &[][..]),
        (&[10, 10], &[]),
        (&[1, 1_024, 5], &[[0, 1], [1, 2]]),
    ] {
        for levels in [1, 2] {
            let mut p = problem(36, levels, Water::Normal, bases, links);
            p.anywhere = vec![false; bases.len()];
            for work in [0, 1, 5_000] {
                let layout = connected(&p, work, &mut rng);
                assert_eq!(layout.at.len(), bases.len());
                assert!(layout.level.iter().all(|&l| l == 0));
                let range = 3 * UNIT..=32 * UNIT;
                assert!(layout.at.iter().flatten().all(|v| range.contains(v)));
            }
        }
    }
}

/// The forces of one step from rest, by hand, in 256ths of a cell; a 50th is lost at once.
#[test]
fn the_forces_pull_and_push() {
    let pushed = |p: &Problem, cells: &[([i32; 2], u8)]| {
        let from = at(cells);
        let mut stage = Stage::new(p, from.clone());
        let mut to = from.clone();
        stage.push(&mut to, ONE);
        let moved = |k: usize| [0, 1].map(|i| to.at[k][i] - from.at[k][i]);
        [moved(0), moved(1)]
    };
    // Discs of 14.36 cells on 36 x 36, 6 cells apart, so 22.7 deep in each other: a 50th of it.
    let p = problem(36, 1, Water::None, &[10; 2], &[[0, 1]]);
    assert_eq!(p.radius, [3_676; 2]);
    let near = pushed(&p, &[([15, 18], 0), ([21, 18], 0)]);
    assert_eq!(near, [[-114, 0], [114, 0]]);
    // One on the other: 28.7 deep, along x.
    let one = pushed(&p, &[([18, 18], 0); 2]);
    assert_eq!(one, [[144, 0], [-144, 0]].map(|f: [i32; 2]| f.map(|v| -v)));
    // The edge, 10.36 cells in a disc's way, beside the push of 0.72 cells of overlap.
    let [far, _] = pushed(&p, &[([4, 18], 0), ([32, 18], 0)]);
    assert_eq!(far, [48, 0]);

    // Discs of 6.77 cells, a gap of 6.46 between them, a sixth of the mean's mass: 6 x 36 x 3 /
    // 1000 of the gap's root; half of it on two levels.
    let p = problem(36, 2, Water::None, &[10, 10, 40], &[[0, 1]]);
    let on = |level: u8| pushed(&p, &[([8, 18], 0), ([28, 18], level), ([18, 18], 1)]);
    assert_eq!(on(0), [[413, 0], [-413, 0]]);
    assert_eq!(on(1)[0], [206, 0]);
}

/// What is amiss, by hand.
#[test]
fn the_costs_are_what_is_amiss() {
    let costs = |p: &Problem, cells: &[([i32; 2], u8)]| {
        let mut out = Vec::new();
        let sum = Stage::new(p, at(cells)).costs(&mut out);
        assert_eq!(sum, out.iter().sum::<i64>());
        out
    };
    // Three strips of 12 cells, the outer two connected: half of a quarter each; discs of 11.7
    // cells radius, 11.45 deep in each other: 11.45 / 36 of an eighth.
    let p = problem(36, 1, Water::None, &[10; 3], &[[0, 2]]);
    let strips = costs(&p, &[([6, 18], 0), ([18, 18], 0), ([30, 18], 0)]);
    let deep = i64::from(2 * p.radius[0] - 12 * UNIT) * ONE / (8 * i64::from(p.side));
    assert_eq!(strips, [ONE / 8 + deep, 2 * deep, ONE / 8 + deep]);
    // The two that meet cost nothing for it.
    let p = problem(36, 1, Water::None, &[10; 3], &[[0, 1]]);
    let strips = costs(&p, &[([6, 18], 0), ([18, 18], 0), ([30, 18], 0)]);
    assert_eq!(strips, [deep, 2 * deep, deep]);
    // On two levels: a connection above each other an eighth each, far apart half as much again;
    // the levels asked for 1 : 1, or for all and nothing.
    let p = problem(72, 2, Water::None, &[10; 2], &[[0, 1]]);
    assert_eq!(costs(&p, &[([36, 36], 0), ([40, 36], 1)]), [ONE / 8; 2]);
    assert_eq!(costs(&p, &[([6, 6], 0), ([60, 60], 1)]), [ONE * 3 / 16; 2]);
    let p = problem(72, 2, Water::None, &[1; 2], &[]);
    let one = costs(&p, &[([4, 4], 0), ([66, 66], 0)]);
    let deep = i64::from(2 * p.radius[0]) - apart([4 * UNIT; 2], [66 * UNIT; 2]);
    let deep = deep.max(0) * ONE / (8 * i64::from(p.side));
    assert_eq!(one, [ONE / 8 + deep; 2]);
}

/// A swap goes by the costs and never puts a zone where it may not stand; a climb likewise.
#[test]
fn moves_keep_to_the_levels_allowed() {
    let mut rng = Rng::from_seed(6);
    let mut p = problem(72, 2, Water::None, &[10; 4], &[]);
    p.anywhere = vec![false, true, true, false];
    let from = at(&[([10, 10], 0), ([60, 10], 1), ([10, 60], 1), ([60, 60], 0)]);
    let costs = [ONE / 8, 0, ONE / 4, 0];
    let (mut swapped, mut climbed) = ([0; 4], [0; 4]);
    for _ in 0..2_000 {
        let mut layout = from.clone();
        swap(&mut layout, &p, &costs, &mut rng);
        assert_eq!((layout.level[0], layout.level[3]), (0, 0));
        (0..4).for_each(|k| swapped[k] += u32::from(layout.at[k] != from.at[k]));
        let mut layout = from.clone();
        climb(&mut layout, &p, &costs, &mut rng);
        (0..4).for_each(|k| climbed[k] += u32::from(layout.level[k] != from.level[k]));
    }
    // Zones 0 and 3, or 1 and 2, half of the time; zone 2 a quarter, all of it by its cost.
    assert_eq!([swapped[0], swapped[1]], [swapped[3], swapped[2]]);
    assert!((900..1_100).contains(&(swapped[0] + swapped[1])));
    assert!(swapped[2] > swapped[0]);
    assert_eq!([climbed[0], climbed[1], climbed[3]], [0; 3]);
    assert!((420..580).contains(&climbed[2]));
}
