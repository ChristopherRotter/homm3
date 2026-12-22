//! The passages hold on maps drawn in letters, and on maps drawn at random whatever step 13 leaves open.

use alloc::string::String;
use alloc::vec::Vec;

use super::*;
use crate::balance::tests::World;
use crate::balance::tests::floods::{Numbers, world};
use crate::objects::Object;

/// A map of `rows`: `.` a way of the plan, `?` left to chance, `#` marked for an obstacle, `~` water that
/// is a way, `w` water left to chance.
fn drawn(rows: &[&str]) -> World {
    let ground = |row: &&str| row.replace(['?', '#'], ".").replace('w', "~");
    let ground: Vec<String> = rows.iter().map(ground).collect();
    let mut world = World::new(&ground.iter().map(String::as_str).collect::<Vec<_>>());
    let letters = rows.iter().flat_map(|row| row.bytes());
    for (cell, letter) in world.cells.cells_mut().iter_mut().zip(letters) {
        let mark = match letter {
            b'?' | b'w' => PlanMark::Loose,
            b'#' => PlanMark::Obstacle,
            _ => PlanMark::Kept,
        };
        mark.set(cell);
    }
    world
}

/// Makes the passages of `world`, held by all its monsters and `more`, hold for a start on the cell
/// (0, 0, 0).
fn held(world: &mut World, more: &[usize], boats: bool) -> [u32; 2] {
    let monsters = world.guards.iter().map(|g| g.0);
    let guards: Vec<usize> = monsters.chain(more.iter().copied()).collect();
    let held = Held {
        objects: &world.objects,
        guards: &guards,
        starts: &[0],
        boats,
    };
    hold(&mut world.cells, &held)
}

/// The marks in letters, a row each; `o` for none.
fn shown(world: &World) -> Vec<String> {
    let (width, _, _) = world.cells.size();
    let letter = |cell| match PlanMark::of(cell) {
        Some(PlanMark::Loose) => '?',
        Some(PlanMark::Obstacle) => '#',
        Some(PlanMark::Kept) => '.',
        None => 'o',
    };
    let rows = world.cells.cells().chunks(width as usize);
    rows.map(|row| row.iter().map(letter).collect()).collect()
}

// covers: RMG-AIM-060
/// The cell beside a guarded passage that would let a hero walk round it is given an obstacle; one that
/// leads nowhere else, or past the same guard, is left to chance.
#[test]
fn the_way_round_a_guard_is_closed() {
    let mut world = drawn(&[
        "...#...", //
        ".......", "...#...", "?..#...", "...?...", "...#...", "...#..?",
    ]);
    world.guard(1, [3, 1, 0]);
    assert_eq!(held(&mut world, &[], false), [1, 0]);
    let expected = [
        "...#...", //
        "...o...", "...#...", "?..#...", "...#...", "...#...", "...#..?",
    ];
    assert_eq!(shown(&world), expected);
}

// covers: RMG-AIM-060
/// Two guards in line ask for both: between them lies a realm of its own, and so does each cell both
/// hold.
#[test]
fn a_guard_is_not_skipped_past_another() {
    let mut world = drawn(&[
        ".......", //
        "..???..", "#######", "#######", "#######", "#######", "#######",
    ]);
    for x in [2, 4] {
        world.guard(1, [x, 0, 0]);
    }
    // Every cell of the second row is in the reach of the guard one steps past above it.
    assert_eq!(held(&mut world, &[], false), [0, 0]);
    let mut world = drawn(&[
        ".......", //
        "#.###.#", "#.???.#", "#######", "#######", "#######", "#######",
    ]);
    for x in [2, 4] {
        world.guard(1, [x, 0, 0]);
    }
    assert_eq!(held(&mut world, &[], false), [1, 0]);
    assert_eq!(shown(&world)[2], "#.??#.#");
}

// covers: RMG-AIM-060
/// A place only cells left to chance lead to keeps the fewest of them free, and what the plan joined to it
/// comes with it; the cells beside are left to chance.
#[test]
fn what_only_chance_reaches_is_kept() {
    let mut world = drawn(&[
        ".??????", //
        "#?####?", "#?.##??", "##.?###", "#######", "#######", "#######",
    ]);
    // A mine with its entrance beside the way of the plan that no start reaches, and one past all.
    world.put((53, 0), [3, 3, 0]);
    world.put((53, 0), [5, 6, 0]);
    assert_eq!(held(&mut world, &[], false), [0, 1]);
    let expected = [
        ".??????", //
        "#.####?", "#?.##??", "##.o###", "#######", "#######", "#####o#",
    ];
    assert_eq!(shown(&world), expected);
}

// covers: RMG-AIM-060
/// A Border Guard is not walked round, whether or not its tent lies on the way.
#[test]
fn a_border_guard_holds_its_passage() {
    let rows = [
        "...#...", //
        ".......", "...#...", "...#...", "...?...", "...#...", "...#...",
    ];
    let mut world = drawn(&rows);
    let border = world.put((9, 1), [3, 1, 0]);
    world.put((10, 1), [0, 6, 0]);
    assert_eq!(held(&mut world, &[border], false), [1, 0]);
    assert_eq!(shown(&world)[4], "...#...");
    // Without one the passage is free, and so is the way beside it.
    assert_eq!(held(&mut drawn(&rows), &[], false), [0, 0]);
}

// covers: RMG-AIM-060
/// Teleporters join what they stand on: the way between them past no guard may as well stay open. Shores
/// are no way round where no boat lands; where one does, those behind a guard are closed.
#[test]
fn doors_and_landings_are_ways() {
    let rows = [
        "...#...", //
        "...#...", "...?...", "...#...", "...#...", "...#...", "...#...",
    ];
    let mut world = drawn(&rows);
    for x in [0, 6] {
        world.put((45, 0), [x, 6, 0]);
    }
    assert_eq!(held(&mut world, &[], false), [0, 0]);
    let coast = [
        "...#...", //
        ".......", "...#...", "...#...", "...#...", "~~~~~~~", "~~~~~~~",
    ];
    let mut coast: Vec<String> = coast.iter().map(|r| String::from(*r)).collect();
    coast[4] = String::from("...#???");
    for (boats, walled) in [(false, 0), (true, 3)] {
        let mut world = drawn(&coast.iter().map(String::as_str).collect::<Vec<_>>());
        world.guard(1, [3, 1, 0]);
        world.put((87, 0), [1, 4, 0]);
        assert_eq!(held(&mut world, &[], boats), [walled, 0], "{boats}");
    }
}

// covers: RMG-AIM-060
/// On any map without teleporters, whatever of the cells still left to chance step 13 leaves open: every place reached with
/// all of them open is reached with all of them closed, and no cell of the plan is reached past less of
/// its guards, each asked alone, than by the plan's own ways.
#[test]
fn no_draw_leads_round_a_guard_or_cuts_a_place_off() {
    let mut rng = Numbers(60);
    let mut seen = [0; 4];
    for _ in 0..400 {
        let mut world = world(&mut rng);
        // A teleporter drawn into a corner lets nobody come back; the plan's have room around them.
        let carries = |o: &Object| matches!(o.class, 43 | 45 | 103);
        if world.objects.placed().iter().any(carries) {
            continue;
        }
        for cell in world.cells.cells_mut() {
            let mark = [
                PlanMark::Loose,
                PlanMark::Loose,
                PlanMark::Obstacle,
                PlanMark::Kept,
            ];
            if PlanMark::of(cell).is_some() {
                mark[rng.below(4)].set(cell);
            }
        }
        let borders = world.objects.placed().iter().enumerate();
        let borders = borders.filter(|(_, o)| o.class == 9).map(|(k, _)| k);
        let guards: Vec<usize> = world.guards.iter().map(|g| g.0).chain(borders).collect();
        let pace = Passages::pace(false);
        // Heroes set out from cells no guard holds.
        let map = Passages::new(&world.cells, &world.objects, &guards, &pace);
        let free: Vec<usize> = (0..world.cells.cells().len())
            .filter(|&i| {
                let data = world.cells.cells()[i].tile_data;
                data & FREE != 0 && data & (KEPT | ENTRANCE) != 0 && map.post(i) == 0
            })
            .collect();
        let starts: Vec<usize> = (0..free.len().min(2))
            .map(|_| free[rng.below(free.len())])
            .collect();
        // Per start its cells' fronts past the `guard`, with the cells `closed` closed.
        let fronts = |world: &World, guard: Option<usize>, open: &dyn Fn(usize) -> bool| {
            let guard = guard.as_slice();
            let mut map = Passages::new(&world.cells, &world.objects, guard, &pace);
            let closed: Vec<usize> = (0..world.cells.cells().len())
                .filter(|&i| match PlanMark::of(&world.cells.cells()[i]) {
                    Some(PlanMark::Obstacle) => true,
                    Some(PlanMark::Loose) => !open(i),
                    _ => false,
                })
                .collect();
            map.close(&closed, true);
            let fronts = starts.iter().map(|&s| map.flood(s)).collect::<Vec<_>>();
            let visitors = |k| map.visitors(&world.objects, k);
            let places = (0..world.objects.placed().len()).map(visitors);
            (fronts, places.collect::<Vec<_>>())
        };
        let (before, _) = fronts(&world, None, &|_| true);
        let held = Held {
            objects: &world.objects,
            guards: &guards,
            starts: &starts,
            boats: false,
        };
        let [walled, kept] = hold(&mut world.cells, &held);
        let (after, places) = fronts(&world, None, &|_| false);
        for (before, after) in before.iter().zip(&after) {
            for visitors in &places {
                let [before, after] = [before, after].map(|f| Passages::least(f, visitors));
                assert_eq!(before, after);
            }
        }
        let salt = rng.below(1 << 30);
        let open = |i: usize| Numbers((salt + i) as u64).below(3) > 0;
        for &guard in guards.iter().take(8) {
            let [now, plan] = [&open as &dyn Fn(usize) -> bool, &|_| false]
                .map(|o| fronts(&world, Some(guard), o).0);
            for (now, plan) in now.iter().flatten().zip(plan.iter().flatten()) {
                assert!(now == plan || *plan == NEVER, "round {guard}");
                seen[2] += usize::from(*plan == 1);
            }
        }
        seen[0] += walled as usize;
        seen[1] += kept as usize;
        seen[3] += guards.len() - world.guards.len();
    }
    // The maps ask for all of it.
    assert!(
        seen[0] > 1_000 && seen[1] > 300 && seen[2] > 1_000,
        "{seen:?}"
    );
}
