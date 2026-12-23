//! The ways of a finished map beside those of its plan.

use alloc::vec::Vec;

use super::*;
use crate::balance::tests::{World, finished};

// covers: RMG-AIM-060
/// Two passages lead to a mine, a guard in each, and between them a gap left to chance leads past
/// neither. Each guard asked alone does not tell, as the plan leads past him through the other
/// passage; both together do. With the gap kept free, or one passage without a guard, the plan
/// itself leads past nobody.
#[test]
fn two_guards_are_walked_round_together() {
    let round = |gap, held: usize| {
        let mut world = World::new(&[
            "...#....", //
            "........", "...#....", "...#....", "........", "...#....", "...#....", "........",
        ]);
        let towns = vec![(world.put((98, 7), [0, 4, 0]), 0)];
        let mines = vec![world.put((53, 0), [7, 4, 0])];
        let guards = [1, 7].map(|y| (world.put((54, 0), [3, y, 0]), 9));
        let mut map = finished(world, towns, mines, Vec::new(), guards[..held].to_vec());
        map.colours.computer.fill(false);
        let mut marks: Vec<_> = map.cells.cells().iter().map(PlanMark::of).collect();
        marks.fill(Some(PlanMark::Kept));
        marks[4 * 8 + 3] = Some(gap);
        Ways::of(&map, &marks, false)
    };
    let ways = round(PlanMark::Loose, 2);
    assert_eq!([ways.round, ways.cut, ways.chance], [1, 0, 0]);
    assert_eq!(round(PlanMark::Loose, 1).round, 0);
    assert_eq!(round(PlanMark::Kept, 2).round, 0);
}
