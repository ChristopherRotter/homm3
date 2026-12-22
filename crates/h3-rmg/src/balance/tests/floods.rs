//! The fast flood against the one it replaced ([`model`]), on maps drawn at random: every land,
//! roads, water, two levels, guards, every kind of door, at the game's pace and at odd ones.

use alloc::string::String;
use alloc::vec::Vec;

use super::super::queue::Queue;
use super::super::travel::{Land, Pace};
use super::{LINES, World, model};

/// Numbers that look drawn, the same on every run (splitmix64).
pub(crate) struct Numbers(pub(crate) u64);

impl Numbers {
    /// One below `n`.
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// The classes of doors: Border Guards, tents, monoliths, shipyards, gates.
const DOORS: [u32; 7] = [9, 10, 43, 44, 45, 87, 103];

/// A map of patches of land and water with walls, roads, objects and guards strewn on it, every other
/// one without doors.
pub(crate) fn world(rng: &mut Numbers) -> World {
    let side = 5 + rng.below(36);
    let levels = 1 + rng.below(2);
    let kinds = *b".......ss~~~^#";
    let few = 1 + rng.below(kinds.len());
    let patches: Vec<u8> = (0..levels * 100).map(|_| kinds[rng.below(few)]).collect();
    let rows: Vec<String> = (0..side * levels)
        .map(|row| {
            let (y, z) = (row % side, row / side);
            let letter = |x: usize| match rng.below(12) {
                0 | 1 => '#',
                2 => 'r',
                3 => 'c',
                _ => char::from(patches[100 * z + y / 5 * 10 + x / 5]),
            };
            (0..side).map(letter).collect()
        })
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut world = World::new(&rows);
    let doors = rng.below(2) == 0;
    for _ in 0..rng.below(side * side * levels / 12) {
        let at = [rng.below(side), rng.below(side), rng.below(levels)].map(|v| v as i32);
        if rng.below(4) == 0 {
            world.guard(rng.below(60_000) as u32, at);
        } else {
            let line = LINES[rng.below(LINES.len())];
            if doors || !DOORS.contains(&line.0) {
                world.put(line, at);
            }
        }
    }
    world
}

/// The game's pace, or one with every number drawn anew, small or huge.
pub(super) fn pace(rng: &mut Numbers) -> Pace {
    let game = Pace::default();
    let most = [3, 300, 5_000, 1 << 31][rng.below(4)];
    let mut price = || rng.below(most) as u32;
    let odd = Pace {
        land: core::array::from_fn(|_| price()),
        water: price(),
        roads: core::array::from_fn(|_| price()),
        native: price(),
        pickup: price() % 5,
        boats: price() % 4 != 0,
        day: price() + 1,
        ..game
    };
    [game, odd][rng.below(2)]
}

// covers: RMG-AIM-020
/// The times of every cell, and when what stands on it is visited, are the first flood's from any
/// start at any pace.
#[test]
fn the_fast_flood_is_the_plain_one() {
    let mut rng = Numbers(20);
    let mut reached = 0;
    for _ in 0..300 {
        let world = world(&mut rng);
        let pace = pace(&mut rng);
        let land = Land::new(&world.cells, &world.objects, world.beaten(&pace), &pace);
        let plain = model::Land::new(&world.cells, &world.objects, &world.guards, &pace);
        for _ in 0..3 {
            let count = world.cells.cells().len();
            let (start, home) = (rng.below(count), rng.below(10) as u32);
            let times = land.flood(start, home);
            assert_eq!(times, plain.flood(start, home));
            for cell in 0..count {
                let visited = plain.visited(&times, cell, home);
                assert_eq!(land.visited(&times, cell, home), visited, "cell {cell}");
            }
            reached += times.iter().filter(|&&t| t != super::NEVER).count();
        }
    }
    assert!(reached > 100_000, "{reached}");
}

// covers: RMG-AIM-020
/// Days of no length take no rest at sea and turn no time back.
#[test]
fn a_day_of_no_length_is_no_way_back() {
    let world = World::new(&["....~", "....~", "....~", "....~", "....~"]);
    let mut world = world;
    world.put((87, 0), [2, 2, 0]);
    let [none, one] = [0, 1].map(|day| Pace {
        day,
        ..Pace::default()
    });
    let times = world.flood([0, 0], &none);
    assert_eq!(times, world.flood([0, 0], &one));
    assert!(times[0][4] > times[2][2] && times[2][2] > 0, "{times:?}");
}

/// The queue gives every place at its time, the soonest first, whatever lies between them: a bucket's
/// length, a time under way again, a long way off.
#[test]
fn the_queue_gives_places_by_their_time() {
    let mut rng = Numbers(3);
    let (mut queue, mut waiting) = (Queue::new(4), Vec::new());
    let mut now = 0;
    for place in 0..4_000 {
        let ahead = [0, 1, 63, 64, 511, 512, 513, 5_000][rng.below(8)];
        queue.push(now + ahead, place);
        waiting.push((now + ahead, place));
        // Often more go than come: it runs empty now and then.
        for _ in 0..rng.below(4) {
            let next = queue.pop();
            let first = waiting.iter().map(|w| w.0).min();
            assert_eq!(next.map(|n| n.0), first);
            waiting.retain(|&w| Some(w) != next);
            now = next.map_or(now, |n| n.0);
        }
    }
    let left = core::iter::from_fn(|| queue.pop()).count();
    assert_eq!(left, waiting.len());
}
