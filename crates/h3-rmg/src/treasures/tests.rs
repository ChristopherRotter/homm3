//! Step 10's piles built, guarded, placed and committed on small tables (RMG-TRS-002, -006 to
//! -008, -012): the guard's marks, its cell drawn from the ring with its repeats, the cells it
//! frees round the last treasure's offsets, a Border Guard's, a refused guard; the fit at an
//! offset (footprints, the guard's 3 × 3, the way in, the ring, the box) and its faults; the
//! farthest offsets, their ties and their range in the zone's box; the commit's objects, marks and
//! hooks; the build's guard, unguarded (RMG-QUIRK-15) and refused. The piles' quirks both ways
//! (RMG-QUIRK-15, -29, -30: `faithful`'s side and `strict-fixed`'s, E14 T5e). The corpus's piles
//! against the phase oracle are `h3-pack-rmg`'s (step 10).

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use super::*;
use crate::cells::Cell;
use crate::choose::Chosen;
use crate::choose::tests::{generators, limits, plain, reads};
use crate::generators::{NewObject, ObjectGenerators, Reward};
use crate::guards::{
    GuardCreature, NewMonster, SITE_GUARD_COUNT_MINUS, SITE_GUARD_COUNT_PLUS, SITE_GUARD_CREATURE,
};
use crate::objects::SITE_PROTOTYPE_CHOICE;
use crate::objects::tests::{line, settings};
use crate::part::{GeneratorKind, ObjectSettings, ObjectTemplate, Strength, TypeLimits};
use crate::pile::SITE_PILE_OBJECT_CELL;
use crate::plan::tests::{Log, generator, zone};
use crate::settings::MapFormat;

/// The draws' sites: a prototype, the weight, a later object's position, the guard's creature
/// and count, its cell, the offset.
const P: u32 = SITE_PROTOTYPE_CHOICE;
const W: u32 = crate::choose::SITE_OBJECT_WEIGHT;
const C: u32 = SITE_PILE_OBJECT_CELL;
const G: u32 = SITE_GUARD_CREATURE;
const PLUS: u32 = SITE_GUARD_COUNT_PLUS;
const MINUS: u32 = SITE_GUARD_COUNT_MINUS;
const CELL: u32 = SITE_PILE_GUARD_CELL;
const OFFSET: u32 = SITE_PILE_OFFSET;

/// The masks' 48 bits.
const ALL: u64 = (1 << 48) - 1;

/// Grass, a land type.
const GRASS: u32 = 2;

/// A pickup (entered from any side, removable), a building (visited from below), a monster, a
/// Border Guard.
const PICKUP: u32 = 5;
const BUILDING: u32 = 7;
const MONSTER: u32 = 54;
const BORDER_GUARD: u32 = 9;

/// The prototypes of [`lines`]: a pickup, a building, a monster, a Border Guard (each 1 × 1, its
/// anchor its entrance), a 2 × 1 pickup whose entrance is its left cell (offsets (1, 0)).
const PICK: usize = 0;
const BUILD: usize = 1;
const MON: usize = 2;
const BG: usize = 3;
const WIDE: usize = 4;

/// A 1 × 1 line of `class` whose anchor is its entrance.
fn door(class: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, 0)
    }
}

fn lines() -> Vec<ObjectTemplate> {
    vec![
        door(PICKUP),
        door(BUILDING),
        door(MONSTER),
        door(BORDER_GUARD),
        ObjectTemplate {
            passability: ALL & !0b11,
            actions: 0b10,
            width: 2,
            ..line(PICKUP, 1)
        },
    ]
}

/// The settings: pickups +1 and +2, every other class none.
fn flags() -> Vec<ObjectSettings> {
    let mut set = settings();
    set[PICKUP as usize].from_above = true;
    set[PICKUP as usize].removable = true;
    set
}

/// The objects of [`lines`] in SoD, one zone generator.
fn objects() -> Objects {
    Objects::new(&lines(), &flags(), MapFormat::SoD, 1)
}

/// A treasure of `prototype` holding `content`, value 0.
fn holding(prototype: usize, content: Content) -> Item {
    Item::Treasure(Chosen {
        generator: 0,
        object: NewObject { prototype, content },
        value: 0,
    })
}

/// A plain treasure of `prototype`.
fn treasure(prototype: usize) -> Item {
    holding(prototype, Content::Plain(GeneratorKind::Plain))
}

/// A guard monster of `prototype`.
pub(crate) const fn monster(prototype: usize) -> NewMonster {
    NewMonster {
        prototype,
        serial: 7,
        count: 10,
    }
}

/// A pile of plain treasures `items` (prototype, anchor), its box computed.
fn pile_of(o: &mut Objects, items: &[(usize, [i32; 2])]) -> Pile {
    let mut pile = Pile::new();
    for &(p, [x, y]) in items {
        pile.place(o, treasure(p), [x, y, 0]);
    }
    pile.compute_box();
    pile
}

/// [`Pile::guard`] with `m`, seeded with `seed`, RMG-QUIRK-29 on: whether it guarded and the
/// draws.
fn guard(pile: &mut Pile, o: &mut Objects, m: NewMonster, seed: u32) -> (bool, Vec<(u32, u32)>) {
    shifted(pile, o, m, seed, true)
}

/// [`Pile::guard`] with `m`, seeded with `seed`, RMG-QUIRK-29 `shift`: whether it guarded and the
/// draws.
fn shifted(
    pile: &mut Pile,
    o: &mut Objects,
    m: NewMonster,
    seed: u32,
    shift: bool,
) -> (bool, Vec<(u32, u32)>) {
    let mut log = Log::default();
    let guarded = pile.guard(&mut Stream::new(seed, &mut log), o, Item::Guard(m), shift);
    (guarded, log.draws)
}

/// The sites of `draws`.
fn sites(draws: &[(u32, u32)]) -> Vec<u32> {
    draws.iter().map(|&(site, _)| site).collect()
}

/// The cells `xs` × `ys` of level 0 with `bit` as rows of `#`, the others `.`.
fn picture(cells: &Cells, bit: u32, xs: Range<i32>, ys: Range<i32>) -> Vec<String> {
    ys.map(|y| {
        xs.clone()
            .map(|x| {
                if cells.get(x, y, 0).unwrap().tile_data & bit != 0 {
                    '#'
                } else {
                    '.'
                }
            })
            .collect()
    })
    .collect()
}

/// The cell (x, y) of level 0.
fn at(cells: &mut Cells, x: i32, y: i32) -> &mut Cell {
    cells.get_mut(x, y, 0).unwrap()
}

/// A `side` × `side` map, every cell grass of zone 0, free and kept free, its object distance
/// 32 700.
fn grass(side: i32) -> Cells {
    let mut cells = Cells::new(side, 1);
    for c in cells.cells_mut() {
        c.mark(0, true);
        c.tile = (c.tile & !0x3F) | GRASS;
    }
    cells
}

/// The guard's marked cells before the draw: the pickup's eight neighbours.
const ROUND: [[i32; 2]; 8] = [
    [7, 7],
    [8, 7],
    [9, 7],
    [7, 8],
    [9, 8],
    [7, 9],
    [8, 9],
    [9, 9],
];

// covers: RMG-TRS-006
/// A pickup's guard: its entrance's eight neighbours marked (bit 26, 27 cleared) and their
/// 3 × 3 losing bit 27; the ring round it, clockwise from the cell above, filtered to the marked
/// cells where the monster fits (its N, NE, NW without an entrance: none of the row below; its
/// other sides the pickup's), order kept: one drawn, the monster placed there (listed last), its
/// neighbours freed and beyond them one cell (three from a diagonal) when unmarked. Above the
/// pickup the guard leaves the row below marked: the box and ring traced again round it.
#[test]
fn a_guard_marks_the_entrances_and_stands_on_a_ring_cell() {
    let fits = [[8, 7], [9, 7], [9, 8], [7, 8], [7, 7]];
    let mut above = false;
    for seed in 1..12 {
        let mut o = objects();
        let mut pile = pile_of(&mut o, &[(PICK, [8, 8])]);
        let (guarded, draws) = guard(&mut pile, &mut o, monster(MON), seed);
        assert!(guarded);
        assert_eq!(sites(&draws), [CELL]);
        let c = fits[draws[0].1 as usize % fits.len()];
        assert_eq!(pile.guard, Some(c));
        assert_eq!(pile.objects.len(), 2);
        assert_eq!(pile.objects[1].item, Item::Guard(monster(MON)));
        assert_eq!(pile.objects[1].position, [c[0], c[1], 0]);
        for [x, y] in ROUND {
            let near = (x - c[0]).abs() <= 1 && (y - c[1]).abs() <= 1;
            let t = pile.cells.get(x, y, 0).unwrap().tile_data;
            assert_eq!(t & OBSTACLES == 0, near, "{c:?} {x} {y}");
        }
        if c != [8, 7] {
            continue;
        }
        above = true;
        let xs = 5..12;
        assert_eq!(
            picture(&pile.cells, KEPT, xs.clone(), 5..12),
            [
                "#######", "#######", "#######", "#######", "##...##", "#.....#", "#######",
            ]
        );
        assert_eq!(
            picture(&pile.cells, OBSTACLES, xs, 5..12),
            [
                ".......", ".......", ".......", ".......", "..###..", ".......", ".......",
            ]
        );
        assert_eq!(pile.bounds, [6, 7, 11, 11]);
        assert_eq!(pile.ring.first(), Some(&[8, 6]));
    }
    assert!(above);
}

// covers: RMG-TRS-006
/// A Border Guard frees no marked neighbour: the marks round it stay.
#[test]
fn a_border_guard_leaves_the_marks_beside_it() {
    for seed in 1..6 {
        let mut o = objects();
        let mut pile = pile_of(&mut o, &[(PICK, [8, 8])]);
        let (guarded, draws) = guard(&mut pile, &mut o, monster(BG), seed);
        assert!(guarded);
        let c = pile.guard.unwrap();
        assert_eq!(sites(&draws), [CELL]);
        for [x, y] in ROUND {
            let t = pile.cells.get(x, y, 0).unwrap().tile_data;
            assert_eq!(t & OBSTACLES != 0, [x, y] != c, "{c:?} {x} {y}");
        }
    }
}

// covers: RMG-TRS-006
/// The ring's repeats stay through the filter and weigh the draw (the T5a candidate): a ring of
/// [(8, 7), (8, 7), (9, 7), (8, 9)] (traced already: not traced again) keeps three, so
/// `rand() % 3` and the cell above the pickup twice as likely.
#[test]
fn the_rings_repeats_weigh_the_guards_draw() {
    for seed in 1..10 {
        let mut o = objects();
        let mut pile = pile_of(&mut o, &[(PICK, [8, 8])]);
        pile.ring = vec![[8, 7], [8, 7], [9, 7], [8, 9]];
        let (guarded, draws) = guard(&mut pile, &mut o, monster(MON), seed);
        assert!(guarded);
        let kept = [[8, 7], [8, 7], [9, 7]];
        assert_eq!(pile.guard, Some(kept[draws[0].1 as usize % 3]));
    }
}

// covers: RMG-TRS-006
/// RMG-QUIRK-29 on (`faithful`): the cells the guard frees are round its cell less the last
/// treasure's entrance offsets: after
/// a 2 × 1 pickup entered at its left cell (offsets (1, 0)), the guard on c records and frees
/// round c − (1, 0): a mark beside c but not beside that stays.
#[test]
fn the_guard_frees_round_the_last_treasures_offsets() {
    let fits = [[8, 7], [9, 7], [7, 8], [7, 7]];
    let mut seen = false;
    for seed in 1..10 {
        let mut o = objects();
        let mut pile = pile_of(&mut o, &[(WIDE, [9, 8])]);
        let (guarded, draws) = guard(&mut pile, &mut o, monster(MON), seed);
        assert!(guarded);
        let c = fits[draws[0].1 as usize % fits.len()];
        assert_eq!(pile.objects[1].position, [c[0], c[1], 0]);
        assert_eq!(pile.guard, Some([c[0] - 1, c[1]]));
        if c == [8, 7] {
            seen = true;
            let t = |x, y| pile.cells.get(x, y, 0).unwrap().tile_data;
            assert_ne!(t(9, 7) & OBSTACLES, 0);
            assert_eq!(t(6, 8) & (OBSTACLES | KEPT), KEPT);
        }
    }
    assert!(seen);
}

// covers: RMG-TRS-006
/// RMG-QUIRK-29 off (`strict-fixed`): after the same 2 × 1 pickup the guard on c records c itself
/// and frees round it, the draws unchanged: on c = (8, 7) its marked neighbours (9, 7) and (7, 7)
/// freed, which round c − (1, 0) stay marked.
#[test]
fn the_guard_frees_round_its_own_cell_with_the_fix() {
    let fits = [[8, 7], [9, 7], [7, 8], [7, 7]];
    let mut seen = false;
    for seed in 1..10 {
        let mut o = objects();
        let mut on = pile_of(&mut o, &[(WIDE, [9, 8])]);
        let mut off = on.clone();
        let (_, draws_on) = guard(&mut on, &mut o.clone(), monster(MON), seed);
        let (guarded, draws) = shifted(&mut off, &mut o, monster(MON), seed, false);
        assert!(guarded);
        assert_eq!(draws, draws_on);
        let c = fits[draws[0].1 as usize % fits.len()];
        assert_eq!(off.objects[1].position, [c[0], c[1], 0]);
        assert_eq!(off.guard, Some(c));
        if c == [8, 7] {
            seen = true;
            let t = |pile: &Pile, x, y| pile.cells.get(x, y, 0).unwrap().tile_data & OBSTACLES;
            for [x, y] in [[9, 7], [7, 7]] {
                assert_eq!(t(&off, x, y), 0);
                assert_ne!(t(&on, x, y), 0);
            }
        }
    }
    assert!(seen);
}

// covers: RMG-TRS-006
/// No marked ring cell where the monster fits (a building's entrance has every ring cell beside
/// it, the monster's settings +1 clear): false, no draw, the monster not placed.
#[test]
fn a_guard_without_a_cell_is_refused() {
    let mut o = objects();
    let mut pile = pile_of(&mut o, &[(BUILD, [8, 8])]);
    let (guarded, draws) = guard(&mut pile, &mut o, monster(MON), 1);
    assert!(!guarded && draws.is_empty());
    assert_eq!((pile.objects.len(), pile.guard), (1, None));
    assert!(pile.ring.is_empty());
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-006
/// The guard indexes the pile's cells unchecked (RMG-QUIRK-4's class): an entrance on the pile's
/// edge marks and filters cells off it, the cells round a guard on its edge's next column are off
/// it; each a fault, the cell skipped.
#[test]
fn a_guard_off_the_pile_is_a_fault() {
    let mut o = objects();
    let mut pile = pile_of(&mut o, &[(PICK, [0, 7])]);
    guard(&mut pile, &mut o, monster(MON), 1);
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
    let mut o = objects();
    let mut pile = pile_of(&mut o, &[(WIDE, [12, 12])]);
    pile.ring = vec![[1, 7]];
    at(&mut pile.cells, 1, 7).tile_data |= OBSTACLES;
    let (guarded, _) = guard(&mut pile, &mut o, monster(MON), 1);
    assert!(guarded);
    assert_eq!(pile.guard, Some([0, 7]));
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
}

/// A pickup at (8, 8) unguarded, its ring traced and marked.
fn ringed(o: &mut Objects) -> Pile {
    let mut pile = pile_of(o, &[(PICK, [8, 8])]);
    pile.trace();
    pile.mark_ring(o);
    pile
}

/// Zone 0 on land.
const LAND: PlaceZone = PlaceZone {
    id: 0,
    water: false,
};

// covers: RMG-TRS-007
/// The fit at an offset: the footprints free on the map (the zone's, bit 26 refusing an
/// entrance), the way in (a neighbour of the last entrance on the pile's ring whose map cell is
/// on the map, of the zone's water, free, not rock, no entrance and kept free, whatever its zone;
/// off the map the next), the ring's open cells one arc.
#[test]
fn a_pile_fits_where_its_footprints_way_in_and_ring_allow() {
    let mut o = objects();
    let pile = ringed(&mut o);
    let cells = grass(16);
    assert!(pile.fits_at(&cells, &mut o, [0, 0, 0], LAND, true));
    assert!(pile.fits_at(&cells, &mut o, [7, -8, 0], LAND, true));
    assert!(!pile.fits_at(&cells, &mut o, [0, 0, 0], PlaceZone { id: 1, ..LAND }, true));
    let mut c = grass(16);
    at(&mut c, 8, 8).tile_data |= OBSTACLES;
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    // No way in: the eight map cells round the entrance each refused once.
    let mut c = grass(16);
    let refuse: [fn(&mut Cell); 5] = [
        |c| c.tile = (c.tile & !0x3F) | u32::from(WATER),
        |c| c.tile_data &= !FREE,
        |c| c.tile = (c.tile & !0x3F) | u32::from(ROCK),
        |c| c.tile_data |= ENTRANCE,
        |c| c.tile_data &= !KEPT,
    ];
    for (k, [dx, dy]) in NEIGHBOURS.into_iter().enumerate() {
        refuse[k % 5](at(&mut c, 8 + dx, 8 + dy));
    }
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    // The way in's zone is not tested (RMG-QUIRK-30 on): a building's (SE, S, SW) only way in of
    // zone 1, the ring's open arc the rest. A water zone's needs water.
    let mut building = pile_of(&mut o, &[(BUILD, [8, 8])]);
    building.trace();
    building.mark_ring(&mut o);
    let mut c = grass(16);
    at(&mut c, 8, 9).mark(1, true);
    at(&mut c, 9, 9).tile_data &= !KEPT;
    at(&mut c, 7, 9).tile_data &= !KEPT;
    assert!(building.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    let water = PlaceZone {
        water: true,
        ..LAND
    };
    assert!(!building.fits_at(&c, &mut o, [0, 0, 0], water, true));
    // Two closed stretches of the ring: two arcs.
    let mut c = grass(16);
    at(&mut c, 7, 7).tile_data &= !FREE;
    at(&mut c, 9, 9).tile_data &= !FREE;
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-007
/// RMG-QUIRK-30 off (`strict-fixed`): the way in's map cell must be of the zone. A building's way
/// in below it (S) of zone 1: with SE and SW kept free the pile still fits through them; without,
/// it fits only with the flag on (the way in opening into zone 1).
#[test]
fn a_piles_way_in_keeps_to_its_zone_with_the_fix() {
    let mut o = objects();
    let mut building = pile_of(&mut o, &[(BUILD, [8, 8])]);
    building.trace();
    building.mark_ring(&mut o);
    let mut c = grass(16);
    assert!(building.fits_at(&c, &mut o, [0, 0, 0], LAND, false));
    at(&mut c, 8, 9).mark(1, true);
    assert!(building.fits_at(&c, &mut o, [0, 0, 0], LAND, false));
    at(&mut c, 9, 9).tile_data &= !KEPT;
    at(&mut c, 7, 9).tile_data &= !KEPT;
    assert!(building.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    assert!(!building.fits_at(&c, &mut o, [0, 0, 0], LAND, false));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-007
/// The ring's object flag: set (a map entrance on the ring only closes its cell) for an unguarded
/// pile of removable types; clear (it refuses at once) for one with a type not removable or a
/// guard.
#[test]
fn a_ring_entrance_refuses_unless_every_object_is_removable() {
    let mut o = objects();
    let mut c = grass(16);
    at(&mut c, 7, 7).tile_data |= ENTRANCE;
    let pile = ringed(&mut o);
    assert!(pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    let mut guarded = pile.clone();
    guarded.guard = Some([3, 3]);
    assert!(!guarded.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    let mut pile = pile_of(&mut o, &[(BUILD, [8, 8])]);
    pile.trace();
    pile.mark_ring(&mut o);
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    at(&mut c, 7, 7).tile_data &= !ENTRANCE;
    assert!(pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
}

// covers: RMG-TRS-007
/// A guard's entrance (its record, offset added) within 1 to W − 2 and 1 to H − 2, its 3 × 3
/// without an entrance whose first object is a monster (another object's entrance is no bar).
#[test]
fn a_guards_entrance_keeps_off_the_edge_and_other_monsters() {
    let mut o = objects();
    let mut pile = ringed(&mut o);
    pile.guard = Some([8, 8]);
    let cells = grass(16);
    for (offset, fits) in [
        ([0, 0, 0], true),
        ([-7, 0, 0], true),
        ([-8, 0, 0], false),
        ([6, 0, 0], true),
        ([7, 0, 0], false),
        ([0, -8, 0], false),
        ([0, 7, 0], false),
        ([0, 6, 0], true),
    ] {
        assert_eq!(
            pile.fits_at(&cells, &mut o, offset, LAND, true),
            fits,
            "{offset:?}"
        );
    }
    pile.guard = Some([8, 5]);
    let mut c = grass(16);
    o.add(&mut c, BUILD, [7, 4, 0]);
    assert!(pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    o.add(&mut c, MON, [9, 6, 0]);
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-007
/// The box's cells not kept free (bit 27 clear) may not lie on a map entrance; those past the
/// map's right or bottom edge are skipped.
#[test]
fn the_box_refuses_a_cell_not_kept_over_an_entrance() {
    let mut o = objects();
    let mut pile = ringed(&mut o);
    at(&mut pile.cells, 9, 9).tile_data &= !KEPT;
    pile.bounds = [8, 8, 10, 10];
    let mut c = grass(16);
    assert!(pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    assert!(pile.fits_at(&c, &mut o, [7, 0, 0], LAND, true));
    assert!(pile.fits_at(&c, &mut o, [0, 7, 0], LAND, true));
    at(&mut c, 9, 9).tile_data |= ENTRANCE;
    assert!(!pile.fits_at(&c, &mut o, [0, 0, 0], LAND, true));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-007
/// What the original reads unchecked (RMG-QUIRK-4) or divides by (RMG-QUIRK-3): a pile without
/// objects, a footprint or a guard's 3 × 3 on a level the map has not, an entrance listing no
/// object in the guard's 3 × 3, the way in's pile cell off the pile, an empty ring, the box off
/// the pile, a box cell left of the map: each a fault, the offset refused.
#[test]
fn a_fits_faults_are_refused() {
    let mut o = objects();
    let cells = grass(16);
    let refused = |pile: &Pile, cells: &Cells, o: &mut Objects, at, fault| {
        assert!(!pile.fits_at(cells, o, at, LAND, true));
        assert_eq!(o.take_fault(), Some(fault));
    };
    let mut empty = Pile::new();
    refused(&empty, &cells, &mut o, [0, 0, 0], ObjectFault::NoObject);
    empty.guard = Some([8, 8]);
    refused(&empty, &cells, &mut o, [0, 0, 1], ObjectFault::Outside);
    let mut c = grass(16);
    at(&mut c, 8, 8).tile_data |= ENTRANCE;
    refused(&empty, &c, &mut o, [0, 0, 0], ObjectFault::NoObject);
    let edge = pile_of(&mut o, &[(PICK, [0, 8])]);
    refused(&edge, &cells, &mut o, [5, 0, 0], ObjectFault::Outside);
    let mut unringed = pile_of(&mut o, &[(PICK, [8, 8])]);
    at(&mut unringed.cells, 9, 8).tile_data |= RING;
    refused(
        &unringed,
        &cells,
        &mut o,
        [0, 0, 0],
        ObjectFault::EmptyOutline,
    );
    let mut pile = ringed(&mut o);
    refused(&pile, &cells, &mut o, [0, 0, 1], ObjectFault::Outside);
    pile.bounds = [-1, 8, 9, 9];
    refused(&pile, &cells, &mut o, [0, 0, 0], ObjectFault::Outside);
    at(&mut pile.cells, 7, 8).tile_data &= !KEPT;
    pile.bounds = [7, 8, 9, 9];
    refused(&pile, &cells, &mut o, [-8, 0, 0], ObjectFault::Outside);
}

/// Zone generator 0 of zone 0 on grass, its box `bounds` on level 0.
fn zone_generator(bounds: [i32; 4]) -> ZoneGenerator {
    ZoneGenerator {
        terrain: GRASS as i32,
        bounds,
        ..generator(0)
    }
}

/// [`Pile::place_in_zone`] of `pile` in zone generator `zg` (zone 0) at `spacing`, seeded with
/// `seed`: the placement and the draws.
fn place(
    pile: &mut Pile,
    cells: &mut Cells,
    o: &mut Objects,
    zg: &ZoneGenerator,
    spacing: i32,
    seed: u32,
) -> (Option<Placement>, Vec<(u32, u32)>) {
    let z = zone(0);
    let mut log = Log::default();
    let zone = PileZone {
        index: 0,
        generator: zg,
        zone: &z,
    };
    let placed = pile.place_in_zone(
        &mut Stream::new(seed, &mut log),
        cells,
        o,
        &zone,
        spacing,
        true,
    );
    (placed, log.draws)
}

/// Sets the object distance of the map cell (x, y).
fn distance(cells: &mut Cells, x: i32, y: i32, d: u32) {
    let c = at(cells, x, y);
    c.zone = (c.zone & 0xFFFF_0000) | d;
}

// covers: RMG-TRS-007
/// The offsets, rows outer, keeping the box in the zone's box; kept where the cell under the box's
/// centre is of the zone, at an object distance at least the spacing and the greatest so far, and
/// the pile fits; the greatest distance empties the list; one drawn among the ties.
#[test]
fn a_pile_goes_to_the_farthest_offset_ties_drawn() {
    let zg = zone_generator([0, 0, 16, 16]);
    for seed in 1..6 {
        let mut o = objects();
        let mut pile = ringed(&mut o);
        let mut cells = grass(16);
        let (placed, draws) = place(&mut pile, &mut cells, &mut o, &zg, 0, seed);
        assert_eq!(sites(&draws), [OFFSET]);
        let k = draws[0].1 as i32 % 256;
        let placed = placed.unwrap();
        assert_eq!(placed.offset, [-8 + k % 16, -8 + k / 16, 0]);
        assert_eq!(o.placed()[0].position, [k % 16, k / 16, 0]);
    }
    let mut o = objects();
    let mut pile = ringed(&mut o);
    let mut cells = grass(16);
    distance(&mut cells, 3, 4, 40_000);
    distance(&mut cells, 5, 5, 50_000);
    at(&mut cells, 5, 5).mark(1, true);
    distance(&mut cells, 12, 12, 60_000);
    at(&mut cells, 12, 12).tile = u32::from(ROCK);
    let (placed, draws) = place(&mut pile, &mut cells, &mut o, &zg, 0, 1);
    assert_eq!(sites(&draws), [OFFSET]);
    assert_eq!(placed.unwrap().offset, [-5, -4, 0]);
    let mut pile = ringed(&mut o);
    let (placed, draws) = place(&mut pile, &mut grass(16), &mut o, &zg, 32_701, 1);
    assert!(placed.is_none() && draws.is_empty());
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-007
/// RMG-QUIRK-20's `faithful` side as read: the offsets run to the zone's greatest x + 1, plus 1,
/// less the box's greatest x + 1, so the box ends at the zone's greatest cell at most (both
/// greatests are + 1): a farther cell under the centre one past the zone's box is never
/// reached, the farthest on its edge is.
#[test]
fn the_offsets_keep_the_box_in_the_zones_box() {
    let zg = zone_generator([0, 0, 10, 10]);
    let mut o = objects();
    let mut pile = ringed(&mut o);
    let mut cells = grass(16);
    distance(&mut cells, 9, 5, 40_000);
    let (placed, _) = place(&mut pile, &mut cells, &mut o, &zg, 0, 1);
    assert_eq!(placed.unwrap().offset, [1, -3, 0]);
    for seed in 1..6 {
        let mut pile = ringed(&mut o);
        let mut cells = grass(16);
        distance(&mut cells, 10, 5, 40_000);
        distance(&mut cells, 5, 10, 40_000);
        let (placed, draws) = place(&mut pile, &mut cells, &mut o, &zg, 0, seed);
        let k = draws[0].1 as i32 % 100;
        assert_eq!(placed.unwrap().offset, [-8 + k % 10, -8 + k / 10, 0]);
    }
}

// covers: RMG-TRS-007
/// A pile without a ring is a fault (RMG-QUIRK-3's class), not placed; a centre cell off the map
/// (a zone's box past it) a fault, the offset skipped.
#[test]
fn a_pile_without_a_ring_or_with_its_centre_off_the_map_is_a_fault() {
    let zg = zone_generator([0, 0, 16, 16]);
    let mut o = objects();
    let mut pile = pile_of(&mut o, &[(PICK, [8, 8])]);
    let (placed, draws) = place(&mut pile, &mut grass(16), &mut o, &zg, 0, 1);
    assert!(placed.is_none() && draws.is_empty());
    assert_eq!(o.take_fault(), Some(ObjectFault::EmptyOutline));
    let mut pile = ringed(&mut o);
    let zg = zone_generator([0, 0, 17, 16]);
    let (placed, _) = place(&mut pile, &mut grass(16), &mut o, &zg, 0, 1);
    assert!(placed.is_some());
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-TRS-008
/// The commit: each object placed through the generator's slot 1 at its position plus the
/// offset; under a pile cell not kept free, passable, not rock and no entrance, a land map cell
/// passable, not rock, no entrance and not pending loses bit 27 and, under a mark (bit 26),
/// becomes an obstacle cell; water, rock, an entrance or a pending guard below is left alone. The
/// pile cell takes the map cell's former bit 27, and its bit 26 when the map cell had not bit 27.
#[test]
fn a_commit_places_the_objects_and_closes_the_marks_under_the_pile() {
    let mut o = objects();
    let mut pile = ringed(&mut o);
    let p = |pile: &mut Pile, x, y, set: u32, clear: u32| {
        let c = at(&mut pile.cells, x, y);
        c.tile_data = (c.tile_data & !clear) | set;
    };
    p(&mut pile, 7, 8, OBSTACLES, KEPT);
    p(&mut pile, 9, 8, 0, KEPT);
    p(&mut pile, 8, 9, 0, KEPT);
    p(&mut pile, 7, 9, 0, KEPT);
    p(&mut pile, 9, 9, 0, KEPT);
    p(&mut pile, 7, 7, OBSTACLES, KEPT);
    let mut cells = grass(16);
    at(&mut cells, 10, 12).tile = u32::from(WATER);
    at(&mut cells, 9, 12).pending_guard = 1;
    at(&mut cells, 11, 12).tile_data |= ENTRANCE;
    at(&mut cells, 9, 10).tile = u32::from(ROCK);
    at(&mut cells, 10, 10).tile_data |= OBSTACLES;
    let c = at(&mut cells, 11, 10);
    c.tile_data = (c.tile_data | OBSTACLES) & !KEPT;
    let before = cells.clone();
    let placed = pile.commit(&mut cells, &mut o, [2, 3, 0]);
    assert_eq!(placed.offset, [2, 3, 0]);
    assert_eq!(placed.objects.len(), 1);
    assert_eq!(placed.objects[0].object, 0);
    assert_eq!(o.placed()[0].position, [10, 11, 0]);
    assert!(pile.objects.is_empty());
    let changed: Vec<([i32; 2], u32)> = (0..16)
        .flat_map(|y| (0..16).map(move |x| [x, y]))
        .filter_map(|[x, y]| {
            let (b, a) = (before.get(x, y, 0).unwrap(), cells.get(x, y, 0).unwrap());
            (b.tile_data != a.tile_data).then_some(([x, y], a.tile_data ^ b.tile_data))
        })
        .collect();
    assert_eq!(
        changed,
        [
            ([9, 11], OBSTACLES | KEPT),
            ([10, 11], ENTRANCE),
            ([11, 11], KEPT)
        ]
    );
    let t = |x, y| pile.cells.get(x, y, 0).unwrap().tile_data & (OBSTACLES | KEPT);
    assert_eq!([t(7, 8), t(9, 8), t(8, 9), t(8, 8)], [KEPT; 4]);
    assert_eq!([t(8, 7), t(9, 7)], [KEPT, OBSTACLES]);
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-008
/// The pile cells whose map cells are off the map are skipped; a level the map has not is a
/// fault (the objects' placing meets it first).
#[test]
fn a_commit_off_the_map_skips_those_cells() {
    let mut o = objects();
    let mut pile = ringed(&mut o);
    for [x, y] in [[7, 8], [8, 7]] {
        let c = at(&mut pile.cells, x, y);
        c.tile_data = (c.tile_data | OBSTACLES) & !KEPT;
    }
    let mut cells = grass(16);
    pile.commit(&mut cells, &mut o, [-8, -8, 0]);
    assert_eq!(o.placed()[0].position, [0, 0, 0]);
    assert_eq!(o.take_fault(), None);
    let mut pile = ringed(&mut o);
    pile.commit(&mut grass(16), &mut o, [0, 0, 1]);
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-TRS-008
/// Each object's placed hook in order, by its placed index: a Keymaster's Tent's (its value) and a
/// quest artifact's (its hut's prototype and generator) listed for the step to run, the other
/// objects' and the guard's none; no draw (the commit has no stream).
#[test]
fn the_commit_records_the_placed_hooks_in_order() {
    let mut o = objects();
    let mut pile = Pile::new();
    let items = [
        holding(PICK, Content::Tent { value: 5_000 }),
        treasure(PICK),
        holding(
            PICK,
            Content::Seer {
                hut: BUILD,
                reward: Reward::Gold(1_000),
            },
        ),
        Item::Guard(monster(MON)),
    ];
    for (k, item) in items.into_iter().enumerate() {
        pile.place(&mut o, item, [4 + 2 * k as i32, 8, 0]);
    }
    let placed = pile.commit(&mut grass(16), &mut o, [0, 0, 0]);
    assert_eq!(
        placed.hooks,
        [
            (0, Hook::Keymaster { value: 5_000 }),
            (
                2,
                Hook::QuestArtifact {
                    hut: BUILD,
                    generator: 0
                }
            )
        ]
    );
    let objects: Vec<usize> = placed.objects.iter().map(|c| c.object).collect();
    assert_eq!(objects, [0, 1, 2, 3]);
    assert_eq!(placed.objects[3].item, Item::Guard(monster(MON)));
}

// covers: RMG-TRS-009, RMG-TRS-010
/// A failed hook's object removed from the step's records: its treasure dropped, every later
/// object's index less 1 (treasures, monsters, seer huts and their artifacts, Border Guards),
/// the earlier ones kept.
#[test]
fn a_removed_object_moves_the_records_down() {
    let treasure = |object| Treasure {
        object,
        generator: 0,
        content: Content::Plain(GeneratorKind::Plain),
    };
    let mut out = Treasured {
        treasures: vec![treasure(0), treasure(2), treasure(3)],
        monsters: vec![Monster {
            object: 4,
            serial: 1,
            count: 1,
        }],
        seers: vec![SeerHut {
            hut: 6,
            artifact: 3,
            quest: 7,
        }],
        border_guards: vec![1, 5],
        piles: 1,
        #[cfg(feature = "lab")]
        groups: crate::lab::Groups::default(),
    };
    out.removed(2);
    let objects: Vec<usize> = out.treasures.iter().map(|t| t.object).collect();
    assert_eq!(objects, [0, 2]);
    assert_eq!(out.monsters[0].object, 3);
    assert_eq!((out.seers[0].hut, out.seers[0].artifact), (5, 2));
    assert_eq!(out.border_guards, [1, 4]);
    assert_eq!(out.piles, 1);
}

/// What a build reads: the objects, a generator, the creature 0 (neutral, level 1, AI 50, counts
/// 10), a zone and its zone generator; the map's strength 3.
struct Build {
    o: Objects,
    gens: ObjectGenerators,
    creatures: Vec<GuardCreature>,
    zone: Zone,
    zg: ZoneGenerator,
    /// The piles' quirks off (`strict-fixed`: RMG-QUIRK-15, -29, -30).
    fixed: bool,
}

impl Build {
    /// A treasure `prototype` worth `value` (density 1) in a zone of `strength` with neutral
    /// monsters.
    fn new(prototype: usize, value: i32, strength: Strength) -> Self {
        let mut o = objects();
        let class = o.prototypes()[prototype].shape.class as i32;
        let gens = generators(vec![plain(class, value, 1)], &mut o);
        let mut creatures = vec![GuardCreature::UNUSED; 145];
        creatures[0] = GuardCreature {
            faction: -1,
            level: 0,
            ai_value: 50,
            growth: 0,
            counts: [10, 10],
        };
        Self {
            o,
            gens,
            creatures,
            zone: Zone {
                strength,
                neutral_monsters: true,
                ..zone(0)
            },
            zg: zone_generator([0, 0, 16, 16]),
            fixed: false,
        }
    }

    /// What a build reads of its generators `gens` and creatures, with the limits `lim`, the
    /// piles' quirks off when `fixed`.
    fn input<'a>(
        gens: &'a ObjectGenerators,
        creatures: &'a [GuardCreature],
        lim: &'a TypeLimits,
        fixed: bool,
    ) -> PileInput<'a> {
        PileInput {
            choose: reads(gens, lim),
            guards: GuardInput {
                creatures,
                format: MapFormat::SoD,
                strength: 3,
                values: &crate::guards::tests::TABLES,
                roe_guard_walk: true,
            },
            pile_unguarded: !fixed,
            pile_guard_shift: !fixed,
            pile_way_in_other_zone: !fixed,
        }
    }

    /// [`Pile::build`] of `pile` for the band `low` to `high` without the density filter, seeded
    /// with 1: whether built and the draws.
    fn run(&mut self, pile: &mut Pile, low: i32, high: i32) -> (bool, Vec<(u32, u32)>) {
        let lim = limits();
        let input = Self::input(&self.gens, &self.creatures, &lim, self.fixed);
        let zone = PileZone {
            index: 0,
            generator: &self.zg,
            zone: &self.zone,
        };
        let band = Band {
            low,
            high,
            density: false,
        };
        let mut log = Log::default();
        let built = pile.build(
            &mut Stream::new(1, &mut log),
            &input,
            &zone,
            band,
            &mut self.o,
            &mut [],
        );
        (built, log.draws)
    }
}

// covers: RMG-TRS-002, RMG-TRS-006
/// A build: the pile emptied, the target (high − low drawn), the fill (3 × 1000 for 3000), then
/// at an average zone and map the guard value of 3000 (2000) and its monster (creature, count
/// up and down), its cell; the ring marked (bit 23). Below a guard value of 2000 (a weak zone:
/// index 2, 1125) or at zone strength none: no guard drawn, the ring traced and marked.
#[test]
fn a_pile_is_built_guarded_and_its_ring_marked() {
    let mut b = Build::new(PICK, 1_000, Strength::Average);
    let mut pile = ringed(&mut b.o);
    let (built, draws) = b.run(&mut pile, 3_000, 3_000);
    assert!(built);
    assert_eq!(
        sites(&draws),
        [P, W, P, W, C, P, W, C, G, PLUS, MINUS, CELL]
    );
    assert_eq!(pile.objects.len(), 4);
    assert!(matches!(pile.objects[3].item, Item::Guard(_)));
    assert!(pile.guard.is_some());
    assert!(!pile.ring.is_empty());
    for &[x, y] in &pile.ring {
        assert_ne!(pile.cells.get(x, y, 0).unwrap().tile_data & RING, 0);
    }
    let (_, draws) = b.run(&mut pile, 3_000, 3_002);
    assert_eq!(sites(&draws)[..2], [crate::pile::SITE_PILE_TARGET, P]);
    for strength in [Strength::None, Strength::Weak] {
        let mut b = Build::new(PICK, 1_000, strength);
        let mut pile = Pile::new();
        let (built, draws) = b.run(&mut pile, 3_000, 3_000);
        assert!(built);
        assert_eq!(sites(&draws), [P, W, P, W, C, P, W, C]);
        assert_eq!((pile.objects.len(), pile.guard), (3, None));
        assert!(!pile.ring.is_empty());
        assert!(
            pile.ring
                .iter()
                .all(|&[x, y]| pile.cells.get(x, y, 0).unwrap().tile_data & RING != 0)
        );
    }
}

// covers: RMG-TRS-006
/// RMG-QUIRK-15's `faithful` side: a guard value of 2000 or more with no creature fitting it (no
/// monster): the pile stays unguarded, no draw for its guard.
#[test]
fn a_pile_without_a_fitting_monster_stays_unguarded() {
    let mut b = Build::new(PICK, 1_000, Strength::Average);
    b.creatures.clear();
    let mut pile = Pile::new();
    let (built, draws) = b.run(&mut pile, 3_000, 3_000);
    assert!(built);
    assert_eq!(sites(&draws), [P, W, P, W, C, P, W, C]);
    assert_eq!((pile.objects.len(), pile.guard), (3, None));
    assert!(!pile.ring.is_empty());
}

// covers: RMG-TRS-006, RMG-TRS-012
/// RMG-QUIRK-15 off (`strict-fixed`): the same pile without a fitting monster is released as one
/// whose guard finds no cell: false, the same draws, the pile cleared, every use count back to 0.
/// With a fitting monster the build guards it as with the flag on.
#[test]
fn a_pile_without_a_fitting_monster_is_released_with_the_fix() {
    let mut b = Build::new(PICK, 1_000, Strength::Average);
    b.creatures.clear();
    b.fixed = true;
    let mut pile = Pile::new();
    let (built, draws) = b.run(&mut pile, 3_000, 3_000);
    assert!(!built);
    assert_eq!(sites(&draws), [P, W, P, W, C, P, W, C]);
    assert_eq!(
        pile,
        Pile {
            bounds: pile.bounds,
            ..Pile::new()
        }
    );
    let used: Vec<i32> = b.o.prototypes().iter().map(|p| p.used).collect();
    assert_eq!(used, [0; 5]);
    let mut b = Build::new(PICK, 1_000, Strength::Average);
    b.fixed = true;
    let (built, draws) = b.run(&mut pile, 3_000, 3_000);
    assert!(built);
    assert_eq!(
        sites(&draws),
        [P, W, P, W, C, P, W, C, G, PLUS, MINUS, CELL]
    );
    assert!(matches!(pile.objects[3].item, Item::Guard(_)));
}

// covers: RMG-TRS-006, RMG-TRS-012
/// A guard monster that finds no cell: the pile's objects released and deleted, the pile
/// cleared, the monster deleted: false, every use count back to 0.
#[test]
fn a_pile_whose_guard_finds_no_cell_is_released() {
    let mut b = Build::new(BUILD, 3_000, Strength::Average);
    let mut pile = Pile::new();
    let (built, draws) = b.run(&mut pile, 3_000, 3_000);
    assert!(!built);
    assert_eq!(sites(&draws), [P, W, G, PLUS, MINUS]);
    assert_eq!(
        pile,
        Pile {
            bounds: pile.bounds,
            ..Pile::new()
        }
    );
    let used: Vec<i32> = b.o.prototypes().iter().map(|p| p.used).collect();
    assert_eq!(used, [0; 5]);
}

// covers: RMG-TRS-002
/// A fill that totals 0 (a first object of value 0 for a target of 0) is no pile: false, its
/// object left in it unreleased.
#[test]
fn a_pile_of_total_0_is_no_pile() {
    let mut b = Build::new(PICK, 0, Strength::Strong);
    let mut pile = Pile::new();
    let (built, draws) = b.run(&mut pile, 0, 0);
    assert!(!built);
    assert_eq!(sites(&draws), [P, W]);
    assert_eq!(pile.objects.len(), 1);
    assert_eq!(b.o.prototypes()[PICK].used, 1);
}

/// [`treasures`] over `b`'s zone generator, its zone's bands `bands`, on `cells`, seeded with 1:
/// the step's result and the draws.
fn step(
    b: &mut Build,
    bands: [[i32; 3]; 3],
    cells: &mut Cells,
) -> (Result<Treasured, GenerateError>, Vec<(u32, u32)>) {
    let lim = limits();
    let zones = [Zone {
        treasure: bands,
        ..b.zone.clone()
    }];
    let gens = [b.zg];
    let input = TreasureInput {
        zones: &zones,
        connections: &[],
        gens: &gens,
        pile: Build::input(&b.gens, &b.creatures, &lim, b.fixed),
        quests: &[],
    };
    let mut log = Log::default();
    let r = treasures(
        &mut Stream::new(1, &mut log),
        &input,
        cells,
        &mut b.o,
        &mut [],
    );
    (r, log.draws)
}

/// The draws' sites split at each offset drawn (a pile placed), the rest last.
fn piles(draws: &[(u32, u32)]) -> Vec<Vec<u32>> {
    sites(draws)
        .split_inclusive(|&s| s == OFFSET)
        .map(<[u32]>::to_vec)
        .collect()
}

// covers: RMG-TRS-001
/// Only the bands of high 100 or more and positive density count (high 90 and density 0 never
/// draw); a pick's pile is placed at the farthest offset at spacing r = trunc(sqrt(800 / 1)) =
/// 28, three of them. Once the map's object distances are below it (the piles' floods), every
/// try fails: three without the density filter and three with it, each pile built and released;
/// the band is exhausted and the step ends.
#[test]
fn a_zones_bands_place_piles_until_each_fails() {
    let mut b = Build::new(PICK, 1_000, Strength::None);
    let mut cells = grass(16);
    let bands = [[1_000, 1_000, 1], [100, 90, 3], [1_000, 1_000, 0]];
    let (r, draws) = step(&mut b, bands, &mut cells);
    let out = r.unwrap();
    let mut expected = vec![vec![P, W, OFFSET]; 3];
    expected.push([P, W].repeat(6));
    assert_eq!(piles(&draws), expected);
    assert_eq!(out.piles, 3);
    assert_eq!(out.monsters, []);
    let treasures: Vec<Treasure> = (0..3)
        .map(|object| Treasure {
            object,
            generator: 0,
            content: Content::Plain(GeneratorKind::Plain),
        })
        .collect();
    assert_eq!(out.treasures, treasures);
    assert_eq!(b.o.placed().len(), 3);
    // The six released piles' prototypes back.
    assert_eq!(b.o.prototypes()[PICK].used, 3);
}

// covers: RMG-TRS-001
/// The spacing is an object distance: at 28 (trunc(sqrt(800 / 1))) everywhere piles are placed,
/// at 27 none.
/// Without a band that counts the zone draws nothing.
#[test]
fn the_spacing_is_the_bands_densities_root() {
    for (distance, placed) in [(28, 3), (27, 0)] {
        let mut b = Build::new(PICK, 1_000, Strength::None);
        let mut cells = grass(16);
        for c in cells.cells_mut() {
            c.zone = (c.zone & 0xFFFF_0000) | distance;
        }
        let bands = [[1_000, 1_000, 1], [0; 3], [0; 3]];
        let (r, draws) = step(&mut b, bands, &mut cells);
        assert_eq!(r.unwrap().piles, placed, "{distance}");
        assert_eq!(piles(&draws).len(), 1 + placed, "{distance}");
    }
    let mut b = Build::new(PICK, 1_000, Strength::None);
    let (r, draws) = step(&mut b, [[0, 99, 5], [100, 100, 0], [0; 3]], &mut grass(16));
    assert_eq!((r.unwrap(), draws), (Treasured::default(), vec![]));
}

// covers: RMG-TRS-001
/// The band not exhausted with the least key (the first on ties) adds its step (P / d: densities
/// 100 and 200, steps 200 and 100) and is picked: A, B, B, A, B, B. B's band draws its target (high
/// above low), A's not. The spacing trunc(sqrt(800 / 300)) is 1.
#[test]
fn the_least_key_picks_the_band() {
    let mut b = Build::new(PICK, 1_000, Strength::None);
    let mut cells = grass(16);
    let bands = [[1_000, 1_000, 100], [1_000, 1_001, 200], [0; 3]];
    let (r, draws) = step(&mut b, bands, &mut cells);
    let picked: Vec<char> = piles(&draws)
        .iter()
        .take(r.unwrap().piles)
        .map(|p| {
            if p[0] == crate::pile::SITE_PILE_TARGET {
                'B'
            } else {
                'A'
            }
        })
        .collect();
    assert_eq!(picked[..6], ['A', 'B', 'B', 'A', 'B', 'B']);
}

/// The step's first object fault at its end is its error (`GenerateError::Objects` at step 10).
#[test]
fn a_fault_ends_the_step() {
    let mut b = Build::new(PICK, 1_000, Strength::None);
    b.o.fail(ObjectFault::Outside);
    let (r, _) = step(&mut b, [[0; 3]; 3], &mut grass(16));
    assert_eq!(
        r,
        Err(GenerateError::Objects {
            step: 10,
            fault: ObjectFault::Outside,
        })
    );
}
