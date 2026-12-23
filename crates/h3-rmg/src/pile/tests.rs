//! Step 10's pile on small tables (RMG-TRS-002, -003, -006, -012): the target, the fill from the
//! centre and beside the entrances (its order, its ends, its faults), the site test, the box, the
//! ring (its notch and dead-end repeats, its pockets, off the map) and bit 23, the objects
//! released and deleted. The corpus's piles against the phase oracle are `h3-pack-rmg`'s (step
//! 10).

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::choose::tests::{ZONE, generators, limits, of, plain, reads};
use crate::generators::{NewObject, ObjectGenerators, Reward, SITE_PRISON_HERO};
use crate::objects::SITE_PROTOTYPE_CHOICE;
use crate::objects::tests::{line, settings};
use crate::part::{GeneratorKind, ObjectGenerator, ObjectSettings, ObjectTemplate, TypeLimits};
use crate::plan::tests::Log;
use crate::settings::MapFormat;

/// The draws' sites: a prototype, the weight, a later object's position, a prison's hero.
const P: u32 = SITE_PROTOTYPE_CHOICE;
const W: u32 = crate::choose::SITE_OBJECT_WEIGHT;
const C: u32 = SITE_PILE_OBJECT_CELL;
const H: u32 = SITE_PRISON_HERO;

/// A pickup (entered from any side, removable), a building (visited from below), a front
/// (visited from beside, not removable), a prison, a Border Guard, a monster, a class removable
/// only and one entered from above only.
const PICKUP: u32 = 5;
const BUILDING: u32 = 7;
const FRONT: u32 = 11;
const PRISON: u32 = 62;
const BORDER_GUARD: u32 = 9;
const MONSTER: u32 = 54;
const REMOVABLE: u32 = 12;
const ABOVE: u32 = 8;

/// A 1 × 1 line of `class` whose anchor is its entrance.
fn door(class: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, 0)
    }
}

/// The settings: pickups +1 and +2, fronts +0, `REMOVABLE` +2, `ABOVE` +1.
fn flags() -> Vec<ObjectSettings> {
    let mut set = settings();
    set[PICKUP as usize].from_above = true;
    set[PICKUP as usize].removable = true;
    set[FRONT as usize].not_entered = true;
    set[REMOVABLE as usize].removable = true;
    set[ABOVE as usize].from_above = true;
    set
}

/// The objects of `lines` in SoD, one zone generator, with [`flags`].
fn objects(lines: &[ObjectTemplate]) -> Objects {
    Objects::new(lines, &flags(), MapFormat::SoD, 1)
}

/// The prototype of `class` (its group's first).
fn proto(objects: &Objects, class: u32) -> usize {
    objects.group(class as usize)[0]
}

/// A plain treasure of `prototype`, value 0.
fn treasure(prototype: usize) -> Item {
    Item::Treasure(Chosen {
        generator: 0,
        object: NewObject {
            prototype,
            content: Content::Plain(GeneratorKind::Plain),
        },
        value: 0,
    })
}

/// The objects of `lines` and the generators of `list`.
fn tables(lines: &[ObjectTemplate], list: Vec<ObjectGenerator>) -> (Objects, ObjectGenerators) {
    let mut o = objects(lines);
    let gens = generators(list, &mut o);
    (o, gens)
}

/// [`Pile::fill`] seeded with `seed`: the total and the draws.
fn fill(
    pile: &mut Pile,
    gens: &ObjectGenerators,
    lim: &TypeLimits,
    goal: Goal,
    objects: &mut Objects,
    banned: &mut [bool],
    seed: u32,
) -> (i32, Vec<(u32, u32)>) {
    let mut log = Log::default();
    let total = pile.fill(
        &mut Stream::new(seed, &mut log),
        &reads(gens, lim),
        &ZONE,
        goal,
        objects,
        banned,
    );
    (total, log.draws)
}

/// The sites of `draws`.
fn sites(draws: &[(u32, u32)]) -> Vec<u32> {
    draws.iter().map(|&(site, _)| site).collect()
}

/// The positions of the pile's objects.
fn positions(pile: &Pile) -> Vec<[i32; 3]> {
    pile.objects.iter().map(|o| o.position).collect()
}

/// The pile's cell (x, y).
fn cell(pile: &mut Pile, x: i32, y: i32) -> &mut Cell {
    pile.cells.get_mut(x, y, 0).unwrap()
}

/// The pile with the cells `cells` not free (bit 25 cleared).
fn blocked(cells: &[[i32; 2]]) -> Pile {
    let mut pile = Pile::new();
    for &[x, y] in cells {
        cell(&mut pile, x, y).tile_data &= !FREE;
    }
    pile
}

/// The eight neighbours of `e` from the last down (NE, N, NW, W, SW, S, SE, E).
fn around([x, y]: [i32; 2]) -> Vec<[i32; 3]> {
    (0..8)
        .rev()
        .map(|k| [x + NEIGHBOURS[k][0], y + NEIGHBOURS[k][1], 0])
        .collect()
}

// covers: RMG-TRS-002
/// The target: low + `rand() %` (high − low) when high exceeds low (signed, 32-bit: the widest
/// span wraps to −1, so low), else high without a draw.
#[test]
fn the_target_is_drawn_from_low_below_high() {
    let mut log = Log::default();
    let (t, same, below, widest) = {
        let mut s = Stream::new(7, &mut log);
        (
            target(&mut s, 1_000, 3_000),
            target(&mut s, 3_000, 3_000),
            target(&mut s, 5_000, 3_000),
            target(&mut s, i32::MIN, i32::MAX),
        )
    };
    assert_eq!(sites(&log.draws), [SITE_PILE_TARGET, SITE_PILE_TARGET]);
    assert_eq!(t, 1_000 + log.draws[0].1.cast_signed() % 2_000);
    assert_eq!((same, below, widest), (3_000, 3_000, i32::MIN));
}

// covers: RMG-TRS-003
/// A new pile and a cleared one: 16 × 16 on one level, every cell reset with land 0 (bits 25 and
/// 27), no object, no ring; clearing keeps the box. Without a cell not free the box is
/// (32000, 32000, −32000, −32000) and the walk lists nothing.
#[test]
fn a_pile_starts_as_land_0_free_and_empty() {
    let mut o = objects(&[door(PICKUP)]);
    let mut pile = Pile::new();
    assert_eq!(pile.cells.size(), (16, 16, 1));
    assert!(
        pile.cells
            .cells()
            .iter()
            .all(|c| c.tile == 0 && c.tile_data == FREE | KEPT && c.zone == 0xFFFF_7FBC)
    );
    assert_eq!(pile.bounds, NO_BOX);
    pile.compute_box();
    pile.trace();
    assert_eq!((pile.bounds, pile.ring.len()), (NO_BOX, 0));
    let pickup = treasure(proto(&o, PICKUP));
    let i = pile.place(&mut o, pickup, [4, 5, 0]);
    pile.compute_box();
    pile.trace();
    assert_eq!((i, pile.bounds, pile.ring.len()), (0, [4, 5, 5, 6], 8));
    assert_eq!(pile.cells.objects_at(4, 5, 0), [0]);
    assert_eq!(pile.objects[0].entrance(&o), [4, 5]);
    pile.clear();
    assert_eq!(
        pile,
        Pile {
            bounds: [4, 5, 5, 6],
            ..Pile::new()
        }
    );
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// The box: min x, min y, max x + 1, max y + 1 of the cells not free, each way of not being
/// free: an entrance (bit 22), not passable (no bit 25), rock, not kept free (no bit 27). The
/// object lists are not read.
#[test]
fn the_box_holds_every_cell_not_free() {
    let mut pile = Pile::new();
    cell(&mut pile, 2, 3).tile_data |= ENTRANCE;
    cell(&mut pile, 4, 3).tile_data &= !FREE;
    cell(&mut pile, 6, 7).tile |= u32::from(ROCK);
    cell(&mut pile, 8, 3).tile_data &= !KEPT;
    pile.compute_box();
    assert_eq!(pile.bounds, [2, 3, 9, 8]);
    for (x, y) in [(2, 3), (4, 3), (6, 7), (8, 3)] {
        assert!(!pile.free_at(x, y));
    }
    assert!(pile.free_at(3, 3) && pile.free_at(-1, 0) && pile.free_at(0, 16));
}

// covers: RMG-TRS-006
/// The ring round one cell: from the cell above it eastward, clockwise, each cell once, the start
/// once; marked with bit 23. A walk while the ring is not empty changes nothing.
#[test]
fn the_ring_goes_clockwise_round_a_cell() {
    let mut o = objects(&[]);
    let mut pile = blocked(&[[5, 5]]);
    pile.trace();
    let ring = vec![
        [5, 4],
        [6, 4],
        [6, 5],
        [6, 6],
        [5, 6],
        [4, 6],
        [4, 5],
        [4, 4],
    ];
    assert_eq!(pile.ring, ring);
    cell(&mut pile, 9, 9).tile_data &= !FREE;
    pile.trace();
    assert_eq!(pile.ring, ring);
    pile.mark_ring(&mut o);
    let marked: Vec<[i32; 2]> = (0..16)
        .flat_map(|y| (0..16).map(move |x| [x, y]))
        .filter(|&[x, y]| pile.cells.get(x, y, 0).unwrap().tile_data & RING != 0)
        .collect();
    assert_eq!(marked.len(), 8);
    assert!(marked.iter().all(|c| ring.contains(c)));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-006
/// A one-cell notch: the walk goes in and back, so the cell at its mouth is listed twice; three
/// one-cell dead ends off one cell list it four times, and the corridor to it twice. A pocket
/// (a free cell the group encloses) and the cells round another group are not listed.
#[test]
fn the_ring_repeats_the_cells_of_notches() {
    // A U open upward, the notch at (5, 5).
    let mut pile = blocked(&[[4, 5], [6, 5], [4, 6], [5, 6], [6, 6]]);
    pile.trace();
    #[rustfmt::skip]
    let ring = vec![
        [4, 4], [5, 4], [5, 5], [5, 4], [6, 4], [7, 4], [7, 5], [7, 6], [7, 7], [6, 7], [5, 7],
        [4, 7], [3, 7], [3, 6], [3, 5], [3, 4],
    ];
    assert_eq!(pile.ring, ring);
    // A 5 × 5 block at (4, 4) with a plus carved round (6, 6), its west arm open to (3, 6); a
    // pocket at (12, 12) in another group.
    let mut cells: Vec<[i32; 2]> = (4..9)
        .flat_map(|y| (4..9).map(move |x| [x, y]))
        .filter(|c| ![[6, 6], [6, 5], [7, 6], [6, 7], [5, 6], [4, 6]].contains(c))
        .collect();
    cells.extend((11..14).flat_map(|y| (11..14).map(move |x| [x, y])));
    cells.retain(|&c| c != [12, 12]);
    let mut pile = blocked(&cells);
    pile.trace();
    #[rustfmt::skip]
    let ring = vec![
        [4, 3], [5, 3], [6, 3], [7, 3], [8, 3], [9, 3],
        [9, 4], [9, 5], [9, 6], [9, 7], [9, 8], [9, 9],
        [8, 9], [7, 9], [6, 9], [5, 9], [4, 9], [3, 9],
        [3, 8], [3, 7], [3, 6],
        [4, 6], [5, 6], [6, 6], [6, 7], [6, 6], [7, 6], [6, 6], [6, 5], [6, 6], [5, 6], [4, 6],
        [3, 6], [3, 5], [3, 4], [3, 3],
    ];
    assert_eq!(pile.ring, ring);
    assert_eq!(pile.ring.iter().filter(|&&c| c == [6, 6]).count(), 4);
    pile.compute_box();
    assert_eq!(pile.bounds, [4, 4, 14, 14]);
    // The pocket alone: the ring round its group lists the 16 cells about it, not (12, 12).
    let mut pocket = blocked(&cells[cells.len() - 8..]);
    pocket.trace();
    assert_eq!(pocket.ring.len(), 16);
    assert!(!pocket.ring.contains(&[12, 12]));
}

// covers: RMG-TRS-006
/// The guard's tail: the ring emptied, the box computed and the ring traced again round the
/// cells now not free.
#[test]
fn a_ring_is_traced_again_after_the_guard() {
    let mut pile = blocked(&[[5, 5]]);
    pile.trace();
    cell(&mut pile, 6, 5).tile_data &= !KEPT;
    pile.retrace();
    assert_eq!(pile.bounds, [5, 5, 7, 6]);
    #[rustfmt::skip]
    assert_eq!(pile.ring, [
        [5, 4], [6, 4], [7, 4], [7, 5], [7, 6], [6, 6], [5, 6], [4, 6], [4, 5], [4, 4],
    ]);
}

// covers: RMG-TRS-006
/// A cell not free on the pile's edge: the walk lists cells off the map (counted free), whose
/// bit 23 the original writes unchecked: a fault (RMG-QUIRK-4), the cells on the map marked.
#[test]
fn a_ring_off_the_pile_is_a_fault() {
    let mut o = objects(&[]);
    let mut pile = blocked(&[[0, 0]]);
    pile.trace();
    #[rustfmt::skip]
    assert_eq!(pile.ring, [
        [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1],
    ]);
    pile.mark_ring(&mut o);
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
    for (x, y) in [(1, 0), (1, 1), (0, 1)] {
        assert_ne!(pile.cells.get(x, y, 0).unwrap().tile_data & RING, 0);
    }
}

// covers: RMG-TRS-003
/// A fill: the first object at the pile's centre ((16 + w) / 2, (16 + h) / 2), the later ones
/// beside the earlier entrances (each object's eight neighbours from the last down for a type
/// with settings +1, the cells holding an entrance refused, repeats kept), drawn; the draws per
/// object its candidates' prototypes and the weight, then for a later one its position. It ends
/// at the target; the box holds the objects.
#[test]
fn a_pile_fills_from_its_centre_beside_the_entrances() {
    let (mut o, gens) = tables(&[door(PICKUP)], vec![plain(PICKUP as i32, 1_000, 1)]);
    let lim = limits();
    for seed in 1..6 {
        let mut pile = Pile::new();
        let goal = Goal {
            target: 3_000,
            density: false,
        };
        let (total, draws) = fill(&mut pile, &gens, &lim, goal, &mut o, &mut [], seed);
        assert_eq!(total, 3_000);
        assert_eq!(sites(&draws), [P, W, P, W, C, P, W, C]);
        let at = positions(&pile);
        assert_eq!(at[0], [8, 8, 0]);
        let first = around([8, 8]);
        assert_eq!(at[1], first[draws[4].1 as usize % 8]);
        let taken = [[8, 8, 0], at[1]];
        let second: Vec<[i32; 3]> = first
            .into_iter()
            .chain(around([at[1][0], at[1][1]]))
            .filter(|c| !taken.contains(c))
            .collect();
        assert_eq!(at[2], second[draws[7].1 as usize % second.len()]);
        let (xs, ys) = (at.iter().map(|a| a[0]), at.iter().map(|a| a[1]));
        let b = [
            xs.clone().min().unwrap(),
            ys.clone().min().unwrap(),
            xs.max().unwrap() + 1,
            ys.max().unwrap() + 1,
        ];
        assert_eq!(pile.bounds, b);
        assert_eq!(o.prototypes()[0].used, 3 * seed.cast_signed());
    }
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// The rest asks for another object while it is 1500 or more or not below half the total
/// (truncated): of 2500, 1000 and 1000 leave 500, below both; of 3000 the third is asked at
/// 1000 = 2000 / 2. The density filter is the goal's.
#[test]
fn a_fill_stops_when_the_rest_is_small() {
    let (mut o, gens) = tables(&[door(PICKUP)], vec![plain(PICKUP as i32, 1_000, 1)]);
    let mut pile = Pile::new();
    let goal = Goal {
        target: 2_500,
        density: true,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut [], 3);
    assert_eq!(total, 2_000);
    assert_eq!(sites(&draws), [P, W, P, W, C]);
    assert_eq!(pile.objects.len(), 2);
}

// covers: RMG-TRS-003
/// No first object in three tries: 0, no draw, the pile and its box untouched. A first object of
/// value 0 for a target of 0 is placed, the box computed, the total 0.
#[test]
fn a_fill_without_a_first_object_gives_0() {
    let (mut o, gens) = tables(&[door(PICKUP)], vec![plain(PICKUP as i32, 1_000, 1)]);
    let mut pile = Pile::new();
    pile.bounds = [1, 2, 3, 4];
    let goal = Goal {
        target: 900,
        density: false,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut [], 1);
    assert_eq!((total, draws.len(), pile.objects.len()), (0, 0, 0));
    assert_eq!(pile.bounds, [1, 2, 3, 4]);
    let (mut o, gens) = tables(&[door(PICKUP)], vec![plain(PICKUP as i32, 0, 1)]);
    let goal = Goal {
        target: 0,
        density: false,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut [], 1);
    assert_eq!((total, sites(&draws)), (0, vec![P, W]));
    assert_eq!(pile.bounds, [8, 8, 9, 9]);
}

// covers: RMG-TRS-003
/// The first object may be of any type (a front: settings +0 set, +2 clear), the later ones not:
/// three null choices end the fill. The first stands at ((16 + 3) / 2, (16 + 2) / 2) for a
/// 3 × 2 line, unsigned halves.
#[test]
fn three_null_choices_end_a_fill() {
    let wide = ObjectTemplate {
        width: 3,
        height: 2,
        ..door(FRONT)
    };
    let (mut o, gens) = tables(&[wide], vec![plain(FRONT as i32, 1_000, 1)]);
    let mut pile = Pile::new();
    let goal = Goal {
        target: 4_000,
        density: false,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut [], 1);
    assert_eq!((total, sites(&draws)), (1_000, vec![P, W]));
    assert_eq!(positions(&pile), [[9, 9, 0]]);
    assert_eq!(pile.bounds, [9, 9, 10, 10]);
}

// covers: RMG-TRS-003, RMG-TRS-012
/// A later object with no position (a type without settings +1 below a building's entrance, the
/// building's above it) is released and deleted: a prison's hero free again, its prototype's use
/// count back; the third failure ends the fill. Each try draws again (the prison its hero).
#[test]
fn three_failed_additions_end_a_fill() {
    let (mut o, gens) = tables(
        &[door(FRONT), door(PRISON)],
        vec![
            plain(FRONT as i32, 1_000, 1),
            of(GeneratorKind::Prison, PRISON as i32, 900, 1),
        ],
    );
    let mut pile = Pile::new();
    let mut banned = [false, false];
    let goal = Goal {
        target: 4_000,
        density: false,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut banned, 1);
    assert_eq!(total, 1_000);
    assert_eq!(sites(&draws), [P, W, P, W, H, P, W, H, P, W, H]);
    assert_eq!(banned, [false, false]);
    let used: Vec<i32> = o.prototypes().iter().map(|p| p.used).collect();
    assert_eq!(used, [1, 0]);
    assert_eq!(o.serial(), 4);
    assert_eq!(pile.objects.len(), 1);
}

// covers: RMG-TRS-003
/// A pile holding as many objects as its cells asks for no more: the original's loop would not
/// end for objects that take no room (RMG-QUIRK-4's class), a fault.
#[test]
fn a_full_pile_ends_its_fill_with_a_fault() {
    let (mut o, gens) = tables(&[door(PICKUP)], vec![plain(PICKUP as i32, 1_000, 1)]);
    let mut pile = Pile::new();
    let filler = PileObject {
        position: [0, 0, 0],
        item: treasure(0),
    };
    pile.objects = vec![filler; 255];
    let goal = Goal {
        target: 3_000,
        density: false,
    };
    let (total, draws) = fill(&mut pile, &gens, &limits(), goal, &mut o, &mut [], 1);
    assert_eq!((total, sites(&draws)), (1_000, vec![P, W]));
    assert_eq!(pile.objects.len(), 256);
    assert_eq!(o.take_fault(), Some(ObjectFault::PileFull));
    assert_eq!(pile.bounds, [8, 8, 9, 9]);
}

// covers: RMG-TRS-003
/// The positions are listed per object in order, per neighbour from the last down (SW, S, SE
/// for a type without settings +1), a cell beside two entrances twice; the draw takes one by
/// `rand() %` their count. None: the object comes back, no draw.
#[test]
fn later_objects_are_listed_beside_each_entrance_in_order() {
    let mut o = objects(&[door(BUILDING), door(PICKUP)]);
    let (building, pickup) = (proto(&o, BUILDING), proto(&o, PICKUP));
    let list = [
        [5, 9, 0],
        [6, 9, 0],
        [7, 9, 0],
        [7, 9, 0],
        [8, 9, 0],
        [9, 9, 0],
    ];
    for seed in 1..8 {
        let mut pile = Pile::new();
        pile.place(&mut o, treasure(building), [6, 8, 0]);
        pile.place(&mut o, treasure(building), [8, 8, 0]);
        let mut log = Log::default();
        let added = pile.add(&mut Stream::new(seed, &mut log), &mut o, treasure(pickup));
        assert_eq!((added, sites(&log.draws)), (Ok(2), vec![C]));
        let r = log.draws[0].1 as usize;
        assert_eq!(pile.objects[2].position, list[r % 6]);
    }
    // A building below a building: its entrance's NW, N or NE holds an entrance.
    let mut pile = Pile::new();
    pile.place(&mut o, treasure(building), [8, 8, 0]);
    let mut log = Log::default();
    let back = pile.add(&mut Stream::new(1, &mut log), &mut o, treasure(building));
    assert_eq!((back, log.draws.len()), (Err(treasure(building)), 0));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// A position is kept when its x is in width + 2 to 12 and its y in height + 2 to 12: beside
/// (12, 12) three of eight; a 3-wide line beside (4, 8) only at x = 5.
#[test]
fn positions_keep_the_bodies_in_3_to_12() {
    let wide = ObjectTemplate {
        width: 3,
        ..door(ABOVE)
    };
    let mut o = objects(&[door(PICKUP), wide]);
    let (pickup, three) = (proto(&o, PICKUP), proto(&o, ABOVE));
    for (at, item, kept) in [
        (
            [12, 12, 0],
            pickup,
            vec![[12, 11, 0], [11, 11, 0], [11, 12, 0]],
        ),
        ([4, 8, 0], three, vec![[5, 7, 0], [5, 9, 0], [5, 8, 0]]),
    ] {
        for seed in 1..5 {
            let mut pile = Pile::new();
            pile.place(&mut o, treasure(pickup), at);
            let mut log = Log::default();
            pile.add(&mut Stream::new(seed, &mut log), &mut o, treasure(item))
                .unwrap();
            let r = log.draws[0].1 as usize;
            assert_eq!(pile.objects[1].position, kept[r % kept.len()]);
        }
    }
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// The site test's neighbours: without settings +1 an entrance on the new entrance's NW, N or NE
/// refuses; on its E, SE, S, SW or W one only of a type with settings +1 and +2.
#[test]
fn a_site_tests_the_entrances_about_its_own() {
    let mut o = objects(&[door(BUILDING), door(PICKUP), door(ABOVE), door(REMOVABLE)]);
    let [building, pickup, above, removable] =
        [BUILDING, PICKUP, ABOVE, REMOVABLE].map(|c| proto(&o, c));
    let mut pile = Pile::new();
    pile.place(&mut o, treasure(building), [8, 8, 0]);
    for at in [[7, 9, 0], [8, 9, 0], [9, 9, 0]] {
        assert!(!pile.site_fits(&mut o, building, at));
        assert!(pile.site_fits(&mut o, pickup, at));
    }
    assert!(pile.site_fits(&mut o, building, [8, 10, 0]));
    // Beside: (7, 8) has the building on its E, (8, 7) on its S.
    for at in [[7, 8, 0], [8, 7, 0], [9, 7, 0], [9, 8, 0]] {
        assert!(!pile.site_fits(&mut o, pickup, at));
    }
    for (beside, fits) in [(above, false), (removable, false), (pickup, true)] {
        let mut pile = Pile::new();
        pile.place(&mut o, treasure(beside), [8, 8, 0]);
        assert_eq!(pile.site_fits(&mut o, pickup, [7, 8, 0]), fits);
    }
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// The footprint: an entrance cell must be free of entrances and, for any object but a guard,
/// of bit 26; a guard (a monster or Border Guard) also needs one of its entrance's eight
/// neighbours open (no bit 22, bit 25, not rock, no bit 26).
#[test]
fn a_guard_needs_an_open_neighbour() {
    let mut o = objects(&[door(MONSTER), door(BORDER_GUARD), door(PICKUP)]);
    let [monster, guard, pickup] = [MONSTER, BORDER_GUARD, PICKUP].map(|c| proto(&o, c));
    let mut pile = Pile::new();
    cell(&mut pile, 8, 8).tile_data |= OBSTACLES;
    assert!(pile.site_fits(&mut o, monster, [8, 8, 0]));
    assert!(pile.site_fits(&mut o, guard, [8, 8, 0]));
    assert!(!pile.site_fits(&mut o, pickup, [8, 8, 0]));
    // Its E an entrance (a pickup's, which the test beside allows); the others closed by bit 25,
    // rock or bit 26 in turn.
    pile.place(&mut o, treasure(pickup), [9, 8, 0]);
    let shut: [fn(&mut Cell); 3] = [
        |c| c.tile_data &= !FREE,
        |c| c.tile |= u32::from(ROCK),
        |c| c.tile_data |= OBSTACLES,
    ];
    for (k, [dx, dy]) in NEIGHBOURS.into_iter().enumerate().skip(1) {
        shut[k % 3](cell(&mut pile, 8 + dx, 8 + dy));
    }
    assert!(!pile.site_fits(&mut o, monster, [8, 8, 0]));
    cell(&mut pile, 9, 7).tile &= !0x3F;
    assert!(pile.site_fits(&mut o, monster, [8, 8, 0]));
    cell(&mut pile, 8, 8).tile_data |= ENTRANCE;
    assert!(!pile.site_fits(&mut o, monster, [8, 8, 0]));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-003
/// What the original reads unchecked or throws: an entrance's neighbour off the pile, an
/// entrance cell listing no object, a footprint past the masks' bits: refused, a fault.
#[test]
fn a_sites_faults_are_refused() {
    let tall = ObjectTemplate {
        height: 7,
        ..door(PICKUP)
    };
    let mut o = objects(&[door(BUILDING), door(PICKUP), tall]);
    let building = proto(&o, BUILDING);
    let [pickup, tall] = [o.group(PICKUP as usize)[0], o.group(PICKUP as usize)[1]];
    let mut pile = Pile::new();
    for (prototype, at, fault) in [
        (pickup, [15, 8, 0], ObjectFault::Outside),
        (building, [0, 0, 0], ObjectFault::Outside),
        (tall, [8, 8, 0], ObjectFault::MaskBit),
    ] {
        assert!(!pile.site_fits(&mut o, prototype, at));
        assert_eq!(o.take_fault(), Some(fault));
    }
    cell(&mut pile, 9, 8).tile_data |= ENTRANCE;
    assert!(!pile.site_fits(&mut o, pickup, [8, 8, 0]));
    assert_eq!(o.take_fault(), Some(ObjectFault::NoObject));
    // A Border Guard entered from above on the top row, its E to W closed: its NW is read first
    // by the guard's own test.
    let mut set = flags();
    set[BORDER_GUARD as usize].from_above = true;
    let mut g = Objects::new(&[door(BORDER_GUARD)], &set, MapFormat::SoD, 1);
    let mut top = Pile::new();
    for &[dx, dy] in &NEIGHBOURS[..5] {
        cell(&mut top, 5 + dx, dy).tile_data &= !FREE;
    }
    assert!(!top.site_fits(&mut g, 0, [5, 0, 0]));
    assert_eq!(g.take_fault(), Some(ObjectFault::Outside));
    let item = PileObject {
        position: [3, 4, 0],
        item: Item::Guard(NewMonster {
            prototype: building,
            serial: 1,
            count: 5,
            value: 0,
        }),
    };
    assert_eq!(item.entrance(&o), [3, 4]);
    pile.place(&mut o, item.item.clone(), [0, 0, 7]);
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-TRS-012
/// Released and deleted: a prison frees its hero (one past the list is left alone), every object
/// gives its prototype's use back (a plain one too), a quest artifact its seer hut's too, a
/// guard its own; the pile's list emptied.
#[test]
fn discarded_objects_give_back_their_uses() {
    let mut o = objects(&[door(PICKUP), door(PRISON), door(MONSTER)]);
    let [pickup, prison, monster] = [PICKUP, PRISON, MONSTER].map(|c| proto(&o, c));
    for p in [pickup, pickup, pickup, prison, prison, monster] {
        o.created(p);
    }
    let jailed = |hero| {
        Item::Treasure(Chosen {
            generator: 1,
            object: NewObject {
                prototype: prison,
                content: Content::Prison {
                    hero,
                    serial: 1,
                    experience: 0,
                },
            },
            value: 0,
        })
    };
    let seer = Item::Treasure(Chosen {
        generator: 2,
        object: NewObject {
            prototype: pickup,
            content: Content::Seer {
                hut: pickup,
                reward: Reward::Gold(1_000),
            },
        },
        value: 0,
    });
    let guard = Item::Guard(NewMonster {
        prototype: monster,
        serial: 2,
        count: 9,
        value: 0,
    });
    let mut pile = Pile::new();
    for item in [jailed(1), jailed(7), seer, guard, treasure(pickup)] {
        pile.objects.push(PileObject {
            position: [0, 0, 0],
            item,
        });
    }
    let mut banned = [true, true];
    pile.discard_objects(&mut o, &mut banned);
    assert_eq!(banned, [true, false]);
    assert!(pile.objects.is_empty());
    assert!(o.prototypes().iter().all(|p| p.used == 0));
}
