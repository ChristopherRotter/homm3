use alloc::vec;

use super::super::estimate::tests::objectives;
use super::super::model::tests::problem;
use super::*;
use crate::objective::LayoutObjective::{Sea, Size, Teleports};
use crate::settings::Water;

/// The annealing ends within its work, no worse than it began, its word the model's on what it
/// gives. How good that is hangs on the start: with a sea on one level it ends above an eighth from
/// every second one, so the bound is the middle one's of many (over 400 seeds 0.127, 0.014 and 0.039).
#[test]
fn the_annealing_finds_better_layouts() {
    let links = [[0, 1], [1, 2], [2, 3], [3, 0]];
    let aims = Aims::new(&objectives(&[(Teleports, 4), (Size, 2), (Sea, 1)], &[]));
    for (levels, water, bound) in [
        (1, Water::Normal, ONE / 7),
        (2, Water::None, ONE / 25),
        (2, Water::Islands, ONE / 16),
    ] {
        let p = problem(36, levels, water, &[10, 20, 10, 20], &links);
        let word = |layout: &Layout| aims.worth(Model::new(&p, layout).estimate());
        let (mut costs, mut sized) = ([0; 31], 0);
        for (seed, cost) in (0..).zip(&mut costs) {
            let mut rng = Rng::from_seed(seed);
            let start = Layout::random(&p, &mut rng);
            let none = anneal(&p, &aims, &start, 0, &mut rng);
            assert_eq!((&none.layout, none.worth), (&start, word(&start)));
            let found = anneal(&p, &aims, &start, 100_000, &mut rng);
            assert_eq!(found.worth, word(&found.layout));
            assert!(found.worth <= none.worth, "{levels} {water:?} {seed}");
            sized += u32::from(found.layout.factor != UNIT);
            *cost = found.worth.cost;
        }
        // The sizes' factor changes with water alone, and there nearly always.
        assert!([0..1, 25..32][usize::from(water != Water::None)].contains(&sized));
        costs.sort_unstable();
        assert!(costs[15] < bound, "{levels} {water:?} {costs:?}");
    }
}

/// A map meant dry has no factor to change, and where a small one leaves no sea it stays above.
#[test]
fn the_factor_keeps_to_what_the_sea_needs() {
    let mut rng = Rng::from_seed(19);
    let aims = Aims::new(&objectives(&[(Size, 1), (Sea, 1)], &[]));
    let mut p = problem(36, 1, Water::Normal, &[10; 4], &[[0, 1], [1, 2]]);
    let start = Layout::random(&p, &mut rng);
    p.sea = Some(0);
    let dry = anneal(&p, &aims, &start, 50_000, &mut rng);
    assert_eq!(dry.layout.factor, UNIT);
    assert_ne!(dry.layout.at, start.at);
    p.sea = Some(4_500);
    let least = p.least_factor();
    assert_eq!(least, 164);
    let mut layout = start;
    for _ in 0..200 {
        scale(&mut layout, &p, 40, &mut rng);
        assert!((least..=FACTORS[1]).contains(&layout.factor));
    }
}

/// One zone without links, on one level: every kind of move there is ends.
#[test]
fn one_zone_is_annealed() {
    let p = problem(36, 1, Water::None, &[10], &[]);
    let aims = Aims::new(&objectives(&[(Size, 1)], &[]));
    let start = Layout::random(&p, &mut Rng::from_seed(1));
    let found = anneal(&p, &aims, &start, 5_000, &mut Rng::from_seed(2));
    // The ratio's rounding.
    assert!(found.worth.cost <= 1);
}

/// The moves by their shares, and what each may touch: a zone that may not go underground never
/// does, nobody goes in its place, the factor changes with water alone and within its bounds.
#[test]
fn moves_come_by_their_shares() {
    let mut rng = Rng::from_seed(13);
    let mut p = problem(72, 2, Water::Normal, &[10; 3], &[[0, 1], [1, 2]]);
    p.anywhere = vec![false, true, true];
    let from = Layout {
        at: vec![[20 * UNIT; 2], [36 * UNIT; 2], [52 * UNIT; 2]],
        level: vec![0, 1, 0],
        factor: UNIT,
    };
    let (mut still, mut climbed, mut scaled, mut swapped, mut moved) = (0, 0, 0, 0, 0);
    for _ in 0..10_000 {
        let mut layout = from.clone();
        change(&mut layout, &p, ONE, &mut rng);
        assert_eq!(layout.level[0], 0);
        assert!((FACTORS[0]..=FACTORS[1]).contains(&layout.factor));
        let places = (0..3).filter(|&k| layout.at[k] != from.at[k]).count();
        let same_level = layout.level == from.level;
        match (places, same_level, layout.factor == from.factor) {
            (0, true, true) => still += 1,
            (0, false, _) => climbed += 1,
            (0, true, false) => scaled += 1,
            (2, ..) => swapped += 1,
            _ => moved += 1,
        }
    }
    // A tenth swaps, a third of them of zones 0 and 1, refused; a tenth climbs, a third of them of
    // zone 0, which goes to its neighbours instead.
    assert!((580..780).contains(&swapped), "{swapped}");
    assert!((280..420).contains(&still), "{still}");
    assert!((580..780).contains(&climbed), "{climbed}");
    assert!((900..1_120).contains(&scaled), "{scaled}");
    assert_eq!(still + climbed + scaled + swapped + moved, 10_000);
}

/// A zone jumps to within 3 twentieths of a side beside its neighbours' middle, one without
/// neighbours anywhere.
#[test]
fn a_jump_goes_among_the_neighbours() {
    let mut rng = Rng::from_seed(17);
    let p = problem(100, 1, Water::None, &[10; 3], &[[0, 1]]);
    let layout = Layout {
        at: vec![[90 * UNIT; 2], [40 * UNIT, 60 * UNIT], [10 * UNIT; 2]],
        level: vec![0; 3],
        factor: UNIT,
    };
    let (mut near, mut far) = (0, false);
    for _ in 0..500 {
        let [x, y] = among_neighbours(&layout, &p, 0, &mut rng).map(|v| v / UNIT);
        near += u32::from((25..=55).contains(&x) && (45..=75).contains(&y));
        let anywhere = among_neighbours(&layout, &p, 2, &mut rng);
        assert!(anywhere.iter().all(|v| (0..p.side).contains(v)));
        far |= anywhere[0] > 80 * UNIT;
    }
    // Seven in ten, and some of the others by chance.
    assert!((320..410).contains(&near), "{near}");
    assert!(far);
}

#[test]
fn steps_shrink_with_the_work_left() {
    assert_eq!(
        [left(0, 10), left(5, 10), left(11, 10), left(0, 0)],
        [ONE, ONE / 2, 0, 0]
    );
    assert_eq!(left(1 << 40, 1 << 41), ONE / 2);
    assert_eq!(reach([5, 100], ONE), 105);
    assert_eq!(reach([5, 100], ONE / 2), 30);
    assert_eq!(reach([5, 100], 0), 5);
}
