//! The passages hold on maps drawn in letters, and on maps drawn at random whatever step 13 leaves
//! open.

use alloc::string::String;
use alloc::vec::Vec;

use super::why::{WayRound, why};
use super::*;
use crate::balance::tests::floods::{Numbers, world};
use crate::balance::tests::{LINES, World};

/// A map of `rows`: `.` a way of the plan, `?` left to chance, `#` marked for an obstacle, `~`
/// water that is a way, `w` water left to chance.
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
/// The cell beside a guarded passage that would let a hero walk round it is given an obstacle; one
/// that leads nowhere else, or past the same guard, is left to chance.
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
/// Two guards in line ask for both: between them lies a realm of its own, and so does each cell
/// both hold.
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
/// A place only cells left to chance lead to keeps the fewest of them free, and what the plan
/// joined to it comes with it; the cells beside are left to chance.
#[test]
fn what_only_chance_reaches_is_kept() {
    let mut world = drawn(&[
        ".??????", //
        "#?####?", "#?.##??", "##.?###", "#######", "#######", "#######",
    ]);
    // A mine with its entrance beside the way of the plan that no start reaches, and one past all.
    world.put((53, 0), [3, 3, 0]);
    world.put((53, 0), [5, 6, 0]);
    let count = held(&mut world, &[], false);
    assert_eq!(count, [0, 1], "{:#?}", shown(&world));
    let expected = [
        ".??????", //
        "#.####?", "#?.##??", "##.o###", "#######", "#######", "#####o#",
    ];
    assert_eq!(shown(&world), expected);
}

// covers: RMG-AIM-060
/// Of the ways to a place left to chance one is kept free that leads round no guard, though a shorter
/// one would. So it is where the plan leads past the guard by a teleporter, but not back.
#[test]
fn a_way_kept_free_joins_no_realms() {
    for one_way in [false, true] {
        let mut world = drawn(&[
            "...#...", //
            ".......", "...#...", "...#...", ".##?###", "#???###", "#######",
        ]);
        world.guard(1, [3, 1, 0]);
        world.put((12, 0), [3, 5, 0]);
        if one_way {
            world.put((43, 0), [0, 2, 0]);
            world.put((44, 0), [6, 2, 0]);
        }
        assert_eq!(held(&mut world, &[], false), [1, 2], "{one_way}");
        let rows = shown(&world);
        assert_eq!([&rows[4], &rows[5]], [".######", "#..o###"], "{one_way}");
    }
}

// covers: RMG-AIM-060
/// A sea lane no start gets to by the plan, but whose boats would land behind a guard, is no way to
/// what lies beyond it: that keeps a way of its own, and the lane is closed where it is passed.
#[test]
fn a_lane_that_lands_behind_a_guard_is_closed() {
    let mut world = drawn(&[
        "...##...", //
        "........", "...##...", "...##...", "~~~w~~~~", "##wwwwww", "~~~~~~~~", "~~~~~~~~",
    ]);
    for cell in 48..64 {
        PlanMark::Obstacle.set(&mut world.cells.cells_mut()[cell]);
    }
    world.guard(1, [3, 1, 0]);
    world.put((87, 0), [0, 3, 0]);
    world.put((12, 0), [7, 6, 0]);
    assert_eq!(held(&mut world, &[], true), [4, 4]);
    let rows = shown(&world);
    assert_eq!([&rows[4], &rows[5]], ["....####", "##??...?"]);
    // Whatever is open, what lies behind the guard is reached past him alone, the place past nobody.
    let pace = Passages::pace(true);
    let mut map = Passages::new(&world.cells, &world.objects, &[0], &pace);
    let closed = |&i: &usize| PlanMark::of(&world.cells.cells()[i]) == Some(PlanMark::Obstacle);
    map.close(&(0..64).filter(closed).collect::<Vec<_>>(), true);
    let front = map.flood(0);
    assert_eq!([front[7], front[46]], [1, 0]);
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
/// Two Border Guards on one cell ask for both their tents, and each of them holds the passage.
#[test]
fn two_border_guards_on_a_cell_both_hold_it() {
    let rows = [
        "...#...", //
        ".......", "...#...", "...#...", "...?...", "...#...", "...#...",
    ];
    for tents in [&[1][..], &[2], &[1, 2]] {
        let mut world = drawn(&rows);
        let borders = [1, 2].map(|key| world.put((9, key), [3, 1, 0]));
        for &key in tents {
            world.put((10, key), [0, key as i32 * 2, 0]);
        }
        let behind = world.put((53, 0), [5, 6, 0]);
        let both = tents.len() == 2;
        if both {
            assert_eq!(held(&mut world, &borders, false), [1, 0]);
        }
        let (pace, shut) = (Passages::pace(false), [3, 17, 24, 31, 38, 45]);
        for guards in [&[][..], &borders[..1], &borders[1..], &borders] {
            let mut map = Passages::new(&world.cells, &world.objects, guards, &pace);
            map.close(&shut, true);
            let least = Passages::least(&map.flood(0), &map.visitors(&world.objects, behind));
            let past = guards.len().min(1) as u32;
            assert_eq!(
                least,
                if both { past } else { NEVER },
                "{tents:?} {guards:?}"
            );
        }
    }
}

// covers: RMG-AIM-060
/// Teleporters join what they stand on: the way between them past no guard may as well stay open.
/// Shores are no way round where no boat lands; where one does, those behind a guard are closed.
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
/// Who comes out of a teleporter has not passed the guard that holds it: a way on from there that
/// the guard does not hold is closed if the plan's own leads past it, and left if the plan has one
/// too.
#[test]
fn a_teleporter_leads_behind_no_guard() {
    let rows = [
        "..#####", //
        "#######", "..#..##", "..?.###", ".......", "#######", "#######",
    ];
    for [onto, out] in [[45, 45], [43, 44]] {
        let mut world = drawn(&rows);
        world.put((onto, 0), [1, 0, 0]);
        world.put((out, 0), [3, 2, 0]);
        world.guard(1, [4, 2, 0]);
        assert_eq!(held(&mut world, &[], false), [1, 0], "{onto}");
        assert_eq!(shown(&world)[3], "..#.###");
        // Where the plan leads on from there past nobody, and by boat back, the way there from the
        // start is worth no more.
        let mut world = drawn(&[
            "..#####", //
            ".######", ".#...##", ".?.....", ".#.....", "~~~~~~~", "~~~~~~~",
        ]);
        world.put((onto, 0), [1, 0, 0]);
        world.put((out, 0), [3, 2, 0]);
        world.put((87, 0), [4, 4, 0]);
        world.guard(1, [4, 2, 0]);
        assert_eq!(held(&mut world, &[], true), [0, 0], "{onto}");
    }
    // One walks over where a teleporter only leads out, too.
    let mut world = drawn(&[
        ".......", //
        "#???###", "#######", "#######", "#######", "#######", "#######",
    ]);
    world.put((44, 0), [2, 0, 0]);
    assert_eq!(held(&mut world, &[], false), [0, 0]);
}

// covers: RMG-AIM-060
/// A boat lands on every coast, but from none one gets back to sea: that the plan's boat lands on
/// two does not join them.
#[test]
fn a_landing_leads_one_way() {
    let mut world = drawn(&[
        "~~~~~~~", //
        "..?..#.", ".#####.", ".......", "#######", "#######", "#######",
    ]);
    world.guard(1, [3, 3, 0]);
    world.put((87, 0), [6, 1, 0]);
    let held = Held {
        objects: &world.objects,
        guards: &[0],
        starts: &[7],
        boats: true,
    };
    assert_eq!(hold(&mut world.cells, &held), [1, 0]);
    assert_eq!(shown(&world)[1], "..#..#o");
}

// covers: RMG-AIM-060
/// On any map, whatever of the cells still left to chance step 13 leaves open: every place reached
/// with all of them open is reached with all of them closed, and no cell a start's plan led to is
/// reached and no place visited past less of its guards, each asked alone, than by the plan's own
/// ways.
#[test]
fn no_draw_leads_round_a_guard_or_cuts_a_place_off() {
    let mut rng = Numbers(64);
    let mut seen = [0; 4];
    for _ in 0..400 {
        let mut world = world(&mut rng);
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
        let boats = rng.below(2) == 0;
        let pace = Passages::pace(boats);
        // Heroes set out from any cell, one a guard holds too.
        let free: Vec<usize> = (0..world.cells.cells().len())
            .filter(|&i| {
                let data = world.cells.cells()[i].tile_data;
                data & FREE != 0 && data & (KEPT | ENTRANCE) != 0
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
        // The ways of the plan no start gets to are as good as left to chance.
        let (led, _) = fronts(&world, None, &|_| false);
        let held = Held {
            objects: &world.objects,
            guards: &guards,
            starts: &starts,
            boats,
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
            for (cell, (now, plan)) in (now.iter().flatten().zip(plan.iter().flatten())).enumerate()
            {
                let cell = cell % world.cells.cells().len();
                let led = led.iter().any(|front| front[cell] != NEVER);
                assert!(now == plan || *plan == NEVER || !led, "round {guard}");
                seen[2] += usize::from(*plan == 1 && led);
            }
            for (now, plan) in now.iter().zip(&plan) {
                for visitors in &places {
                    let [now, plan] = [now, plan].map(|f| Passages::least(f, visitors));
                    assert!(now == plan || plan == NEVER, "seen past {guard}");
                }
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

/// The ways round guards the passages of `world` keep, held by all its monsters and `more`, for a
/// start on the cell (0, 0, 0), before they are made to hold; and the guards walked round for no such
/// way.
fn reasons(world: &World, more: &[usize], boats: bool) -> (Vec<WayRound>, u32) {
    let monsters = world.guards.iter().map(|g| g.0);
    let guards: Vec<usize> = monsters.chain(more.iter().copied()).collect();
    let held = Held {
        objects: &world.objects,
        guards: &guards,
        starts: &[0],
        boats,
    };
    why(&world.cells, &held)
}

/// A way from the cell 0 to the cell `to` that leads round a guard, `forced` or not.
fn round(to: usize, forced: bool, tent: bool) -> WayRound {
    WayRound {
        start: 0,
        to,
        forced,
        tent,
    }
}

// covers: RMG-AIM-060
/// A way to a place is kept clear of an entrance no start gets to by the plan if that leads behind a
/// guard: into a monolith, or into a shipyard whose boat lands there. Where there is no other way it
/// is kept all the same, and forced.
#[test]
fn a_way_kept_free_shuns_an_entrance_that_leads_behind_a_guard() {
    let rows = |third, fourth| {
        [
            "...#...#", //
            ".......#", "...#...#", third, fourth, "?##?####", "???.####", "########",
        ]
    };
    for boats in [false, true] {
        for other in [true, false] {
            let mut world = drawn(&match boats {
                true => rows("?#?##~##", "?##?.###"),
                false => rows("?#?#####", "?##?####"),
            });
            world.guard(1, [3, 1, 0]);
            if boats {
                world.put((87, 0), [4, 4, 0]);
            } else {
                // One way only, so that nobody comes from there.
                world.put((43, 0), [4, 3, 0]);
                world.put((44, 0), [6, 2, 0]);
            }
            world.put((12, 0), [3, 6, 0]);
            if !other {
                PlanMark::Obstacle.set(&mut world.cells.cells_mut()[32]);
            }
            let (ways, more) = reasons(&world, &[], boats);
            let counts = held(&mut world, &[], boats);
            let to = if boats { 36 } else { 28 };
            assert_eq!((ways, more), (Vec::from([round(to, true, false)]), 0));
            // The long way to the campfire on the left leads past no such entrance.
            let kept = match (other, boats) {
                (true, false) => 7,
                (true, true) => 6,
                (false, _) => 3,
            };
            assert_eq!(counts, [0, kept]);
            let left = if other { "?..o####" } else { "???o####" };
            assert_eq!(shown(&world)[6], left);
        }
    }
}

// covers: RMG-AIM-060
/// The way to a tent the plan leads nobody to is kept free, though its Border Guards then let him
/// pass to where he walks round a guard: so it is forced.
#[test]
fn a_tent_kept_reachable_lets_pass_its_border_guards() {
    let rows = [
        "...#...#", //
        ".......#", "...#...#", "...#...#", ".......#", "...#...#", "?#######", "?.######",
    ];
    let mut world = drawn(&rows);
    world.guard(1, [3, 1, 0]);
    let border = world.objects.placed().len();
    world.put((9, 1), [3, 4, 0]);
    world.put((10, 1), [1, 7, 0]);
    let (ways, more) = reasons(&world, &[border], false);
    let counts = held(&mut world, &[border], false);
    assert_eq!((ways, more), (Vec::from([round(0, true, true)]), 0));
    assert_eq!(counts, [0, 2]);
    assert_eq!(shown(&world)[6..], [".#######", ".o######"]);
}

/// A small map drawn at random, few of its cells left to chance.
struct Small {
    world: World,
    guards: Vec<usize>,
    starts: Vec<usize>,
    boats: bool,
}

impl Small {
    fn new(rng: &mut Numbers) -> Option<Self> {
        let (side, levels) = (5 + rng.below(3), 1 + rng.below(2));
        let letters = [*b"...#", *b"..~#"][rng.below(2)];
        let mut row = || {
            (0..side)
                .map(|_| char::from(letters[rng.below(4)]))
                .collect()
        };
        let rows: Vec<String> = (0..side * levels).map(|_| row()).collect();
        let mut world = World::new(&rows.iter().map(String::as_str).collect::<Vec<_>>());
        for _ in 0..4 + rng.below(6) {
            let at = [rng.below(side), rng.below(side), rng.below(levels)].map(|v| v as i32);
            if rng.below(3) == 0 {
                world.guard(1, at);
            } else {
                world.put(LINES[rng.below(LINES.len())], at);
            }
        }
        for cell in world.cells.cells_mut() {
            if PlanMark::of(cell).is_some() {
                let mark = match rng.below(7) {
                    0 | 1 => PlanMark::Loose,
                    2..=4 => PlanMark::Kept,
                    _ => PlanMark::Obstacle,
                };
                mark.set(cell);
            }
        }
        let borders = world.objects.placed().iter().enumerate();
        let borders = borders.filter(|(_, o)| o.class == 9).map(|(k, _)| k);
        let guards: Vec<usize> = world.guards.iter().map(|g| g.0).chain(borders).collect();
        let boats = rng.below(2) == 0;
        // Heroes set out from towns: from no teleporter and no Border Guard.
        let pace = Passages::pace(boats);
        let map = Passages::new(&world.cells, &world.objects, &[], &pace);
        let town = |&i: &usize| {
            let data = world.cells.cells()[i].tile_data;
            data & FREE != 0 && data & (KEPT | ENTRANCE) != 0 && !map.carries(i) && map.bars(i) == 0
        };
        let towns: Vec<usize> = (0..world.cells.cells().len()).filter(town).collect();
        let any = !towns.is_empty() && !guards.is_empty();
        let starts = any.then(|| (0..2).map(|_| towns[rng.below(towns.len())]).collect())?;
        Some(Self {
            world,
            guards,
            starts,
            boats,
        })
    }

    fn held(&self) -> Held<'_> {
        Held {
            objects: &self.world.objects,
            guards: &self.guards,
            starts: &self.starts,
            boats: self.boats,
        }
    }

    /// Per guard asked, each alone and then all together, and start the cells' fronts with the cells
    /// `shut` closed.
    /// The colours of the tents each start gets to with the cells `shut` closed.
    fn keys(&self, shut: &[usize]) -> Vec<u8> {
        let pace = Passages::pace(self.boats);
        let mut map = Passages::new(&self.world.cells, &self.world.objects, &[], &pace);
        map.close(shut, true);
        self.starts.iter().map(|&start| map.keys(start)).collect()
    }

    fn fronts(&self, shut: &[usize]) -> Vec<Vec<u32>> {
        let pace = Passages::pace(self.boats);
        let asked = self.guards.chunks(1).chain([&self.guards[..]]);
        let each = asked.flat_map(|guards| {
            let mut map = Passages::new(&self.world.cells, &self.world.objects, guards, &pace);
            map.close(shut, true);
            let fronts = self.starts.iter().map(|&start| map.flood(start));
            fronts.collect::<Vec<_>>()
        });
        each.collect()
    }

    /// The cells marked for an obstacle or left to chance.
    fn shut(&self) -> Vec<usize> {
        let marks = self
            .world
            .cells
            .cells()
            .iter()
            .map(PlanMark::of)
            .enumerate();
        let shut =
            marks.filter(|(_, mark)| matches!(mark, Some(PlanMark::Obstacle | PlanMark::Loose)));
        shut.map(|(i, _)| i).collect()
    }
}

// covers: RMG-AIM-060
/// A way round a guard that stays is told, and said to be forced only where it is: whichever of the
/// cells left to chance are opened instead, the place it leads to or a tent is cut off from that
/// start, or a guard is walked round. On small maps every choice of them is tried.
#[test]
fn a_way_round_that_stays_is_forced() {
    let mut rng = Numbers(7);
    // The maps, the ways told, those said to be forced and those that are; the maps where one stays
    // though there is a better choice, and where none of the ways kept says so.
    let mut seen = [0; 6];
    for round in 0..8_000 {
        let Some(mut small) = Small::new(&mut rng) else {
            continue;
        };
        let pace = Passages::pace(small.boats);
        let plan = Plan::new(&small.world.cells, &small.held(), &pace);
        let of = |kinds: &[Ground]| -> Vec<usize> {
            let all = plan.ground.iter().enumerate();
            all.filter(|(_, g)| kinds.contains(g))
                .map(|(i, _)| i)
                .collect()
        };
        let [loose, shut] = [&[Ground::Chance, Ground::Idle][..], &[Ground::Shut]].map(of);
        if loose.len() > 9 {
            continue;
        }
        let places = plan.places;
        let (told, other) = why(&small.world.cells, &small.held());
        let after = {
            let mut after = small.world.cells.clone();
            hold(&mut after, &small.held());
            after
        };
        // Which start gets to which place, and his keys, with the cells `shut` closed; and whether a
        // guard is walked round there.
        let planned = small.fronts(&[&loose[..], &shut].concat());
        let of = |small: &Small, shut: &[usize]| {
            let fronts = small.fronts(shut);
            let mut both = fronts.iter().flatten().zip(planned.iter().flatten());
            let round = both.any(|(now, plan)| now < plan && *plan != NEVER);
            let gets = fronts.iter().take(small.starts.len()).map(|front| {
                let there = places.iter().map(|v| Passages::least(front, v) != NEVER);
                there.collect::<Vec<bool>>()
            });
            (gets.collect::<Vec<_>>(), small.keys(shut), round)
        };
        let (before, ..) = of(&small, &[&loose[..], &shut].concat());
        let all = of(&small, &shut);
        let better: Vec<_> = (0..(1 << loose.len()) * usize::from(!told.is_empty()))
            .map(|open| {
                let closed = loose.iter().enumerate().filter(|(k, _)| open >> k & 1 == 0);
                let closed: Vec<usize> = closed.map(|(_, &i)| i).chain(shut.clone()).collect();
                of(&small, &closed)
            })
            .filter(|&(_, _, round)| !round)
            .collect();
        small.world.cells = after;
        let held = of(&small, &small.shut());
        assert_eq!((&held.0, &held.1), (&all.0, &all.1), "{round}");
        assert!(!held.2 || !told.is_empty() || other > 0, "{round}");
        seen[0] += 1;
        seen[4] += usize::from(better.iter().any(|(gets, ..)| *gets == all.0));
        seen[5] += usize::from(held.2 && told.is_empty());
        for way in &told {
            let s = small.starts.iter().position(|&start| start == way.start);
            let s = s.expect("one of the starts");
            let gained: Vec<usize> = (0..places.len())
                .filter(|&p| all.0[s][p] && !before[s][p])
                .collect();
            let there: Vec<usize> = (gained.iter().copied())
                .filter(|&p| places[p].contains(&way.to))
                .collect();
            let there = if there.is_empty() { gained } else { there };
            // Another start's key may be what leads round one.
            let mut keyed = better.iter().filter(|(_, keys, _)| *keys == all.1);
            let forced = if way.tent {
                keyed.next().is_none()
            } else {
                let keyed: Vec<_> = keyed.collect();
                (there.iter()).any(|&p| !keyed.iter().any(|(gets, ..)| gets[s][p]))
            };
            assert!(forced || !way.forced, "{round}: {way:?}");
            seen[1] += 1;
            seen[2] += usize::from(way.forced);
            seen[3] += usize::from(forced);
        }
    }
    // Nearly all that stay are shown to be forced.
    assert!(seen[1] > 30 && seen[2] * 10 > seen[1] * 9, "{seen:?}");
    assert!(
        seen[3] - seen[2] < 2 && seen[4] < 4 && seen[5] < 2,
        "{seen:?}"
    );
}
