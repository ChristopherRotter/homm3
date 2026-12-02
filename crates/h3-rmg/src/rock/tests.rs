//! Steps 11 and 12 on small maps (RMG-TER-004, RMG-OBS-003): the underground's cells left for
//! obstacles made rock, the zones' rock cells kept free or under an object given back their
//! terrain, the painter's fault; the shores. The corpus's steps 11 and 12 against the phase
//! oracle are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::cells::Cell;
use crate::objects::{NO_ENTRANCE, Shape};
use crate::painter::{PaintFault, SITE_ROCK_PICTURE};
use crate::part::GeneratorTables;

#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: crate::generate::StepState<'_>) {}
}

const GRASS: u32 = 2;
const SNOW: u32 = 3;
const SIDE: i32 = 10;

fn generator(terrain: i32, z: i32, bounds: [i32; 4]) -> ZoneGenerator {
    ZoneGenerator {
        zone: 0,
        town_type: -1,
        town_type_2: -1,
        terrain,
        position: [0, 0, z],
        size: 10,
        bounds,
        town: None,
    }
}

/// Cell (x, y, z) made `land` with its first picture (shape 0 in every test set).
fn set_land(cells: &mut Cells, x: i32, y: i32, z: i32, land: u32) {
    let c = cells.clamped_mut(x, y, z);
    c.tile = (c.tile & !0x3FFF) | land;
}

/// A two-level map whose level 1 is all `land` of zone byte `zone(x)`, kept free and free.
fn underground_of(land: u32, zone: impl Fn(i32) -> u8) -> Cells {
    let mut cells = Cells::new(SIDE, 2);
    for y in 0..SIDE {
        for x in 0..SIDE {
            set_land(&mut cells, x, y, 1, land);
            cells.clamped_mut(x, y, 1).mark(zone(x), true);
        }
    }
    cells
}

fn lands(cells: &Cells, z: i32) -> Vec<u32> {
    let n = (SIDE * SIDE) as usize;
    let level = &cells.cells()[n * z as usize..n * (z as usize + 1)];
    level.iter().map(Cell::land).collect()
}

fn run(
    tables: &GeneratorTables,
    gens: &[ZoneGenerator],
    cells: &mut Cells,
) -> (Result<(), GenerateError>, Vec<(u32, u32)>) {
    let pictures = Pictures::new(tables);
    let mut log = Log::default();
    let mut stream = Stream::new(7, &mut log);
    let result = underground(&mut stream, &pictures, true, gens, cells);
    (result, log.draws)
}

// covers: RMG-TER-004
/// Level 1's cells neither kept free nor rock, free and without an entrance become rock; a kept
/// one, an entrance, a blocked one and level 0 keep their land; a rock cell of the zone neither
/// kept free nor under an object stays rock.
#[test]
fn the_cells_left_for_obstacles_underground_become_rock() {
    let tables = crate::painter::tests::tables();
    let mut cells = underground_of(GRASS, |_| 0);
    for y in 2..5 {
        for x in 2..5 {
            cells.clamped_mut(x, y, 1).tile_data &= !KEPT;
        }
    }
    // Not kept free, but an entrance; not kept free, but blocked; rock already.
    cells.clamped_mut(6, 3, 1).tile_data = (cells.clamped(6, 3, 1).tile_data & !KEPT) | ENTRANCE;
    cells.clamped_mut(8, 3, 1).tile_data &= !(KEPT | FREE);
    cells.clamped_mut(8, 6, 1).tile_data &= !KEPT;
    set_land(&mut cells, 8, 6, 1, u32::from(ROCK));
    let level_0 = cells.cells()[..(SIDE * SIDE) as usize].to_vec();
    let gens = [
        generator(5, 0, [0, 0, SIDE, SIDE]),
        generator(GRASS as i32, 1, [0, 0, SIDE, SIDE]),
    ];
    let (result, draws) = run(&tables, &gens, &mut cells);
    assert_eq!(result, Ok(()));
    let rock: Vec<[i32; 2]> = (0..SIDE * SIDE)
        .map(|k| [k % SIDE, k / SIDE])
        .filter(|&[x, y]| cells.clamped(x, y, 1).land() == u32::from(ROCK))
        .collect();
    let mut expected: Vec<[i32; 2]> = (2..5).flat_map(|y| (2..5).map(move |x| [x, y])).collect();
    expected.push([8, 6]);
    expected.sort_by_key(|&[x, y]| (y, x));
    assert_eq!(rock, expected);
    assert_eq!(&cells.cells()[..(SIDE * SIDE) as usize], &level_0[..]);
    // Nine cells drew a rock picture each before the pass.
    let first = draws.iter().take(9);
    assert!(first.into_iter().all(|d| d.0 == SITE_ROCK_PICTURE));
}

// covers: RMG-TER-004
/// Per zone generator of level 1, its rock cells kept free or under an object get its terrain
/// back (the painter flushed to each zone's terrain); another zone's cells in its box, its
/// cells of another land and its other rock cells keep theirs; a generator of level 0 is skipped.
#[test]
fn the_zones_rock_cells_kept_free_or_under_an_object_get_their_terrain_back() {
    let tables = crate::painter::tests::tables();
    // Zone 0 left of column 5, zone 2 right of it (generator 1 is level 0's).
    let mut cells = underground_of(u32::from(ROCK), |x| if x < 5 { 0 } else { 2 });
    for c in &mut cells.cells_mut()[(SIDE * SIDE) as usize..] {
        c.tile_data &= !KEPT;
    }
    // Kept free: two 2 × 2 blocks, and a grass cell (no rock for step 11's first part).
    for [x, y] in [
        [1, 1],
        [2, 1],
        [1, 2],
        [2, 2],
        [6, 1],
        [7, 1],
        [6, 2],
        [7, 2],
        [4, 9],
    ] {
        cells.clamped_mut(x, y, 1).tile_data |= KEPT;
    }
    // A 2 × 2 blocked object with its anchor at (2, 6).
    let block = Shape {
        passable: 0,
        entrances: 0,
        has_entrance: false,
        entrance: NO_ENTRANCE,
        width: 2,
        height: 2,
        sea: false,
        class: 5,
        subclass: 0,
        page: 0,
        terrains: 0,
    };
    assert_eq!(cells.place(0, &block, [2, 6, 1]), Ok(()));
    set_land(&mut cells, 4, 9, 1, GRASS);
    let gens = [
        generator(GRASS as i32, 1, [0, 0, 5, SIDE]),
        generator(5, 0, [0, 0, SIDE, SIDE]),
        generator(SNOW as i32, 1, [4, 0, SIDE, SIDE]),
    ];
    let (result, _) = run(&tables, &gens, &mut cells);
    assert_eq!(result, Ok(()));
    let mut expected = vec![u32::from(ROCK); (SIDE * SIDE) as usize];
    for [x, y] in [
        [1, 1],
        [2, 1],
        [1, 2],
        [2, 2],
        [1, 5],
        [2, 5],
        [1, 6],
        [2, 6],
        [4, 9],
    ] {
        expected[(y * SIDE + x) as usize] = GRASS;
    }
    for [x, y] in [[6, 1], [7, 1], [6, 2], [7, 2]] {
        expected[(y * SIDE + x) as usize] = SNOW;
    }
    assert_eq!(lands(&cells, 1), expected);
}

// covers: RMG-TER-004
/// A fault of step 11's painter (`rand() % 0`: rock without pictures, RMG-QUIRK-3) is the step's.
#[test]
fn step_11s_painter_fault_is_the_steps() {
    let mut tables = crate::painter::tests::tables();
    tables.rock_pictures.clear();
    let mut cells = underground_of(GRASS, |_| 0);
    cells.clamped_mut(4, 4, 1).tile_data &= !KEPT;
    let (result, _) = run(&tables, &[], &mut cells);
    assert_eq!(
        result,
        Err(GenerateError::Paint {
            step: 11,
            fault: PaintFault::NoPicture {
                terrain: ROCK,
                shape: 0
            }
        })
    );
}

// covers: RMG-OBS-003
/// Every cell neither water nor rock in a water cell's 3 × 3 on its level (clamped to the map)
/// gets bit 21; no other bit or cell changes.
#[test]
fn the_land_beside_water_is_marked_a_shore() {
    let mut cells = Cells::new(6, 2);
    for z in 0..2 {
        for y in 0..6 {
            for x in 0..6 {
                set_land(&mut cells, x, y, z, if z == 0 { GRASS } else { 9 });
            }
        }
    }
    for [x, y] in [[0, 0], [3, 3], [4, 4]] {
        set_land(&mut cells, x, y, 0, 8);
    }
    set_land(&mut cells, 2, 3, 0, 9);
    set_land(&mut cells, 5, 4, 1, 8);
    set_land(&mut cells, 5, 5, 1, SNOW);
    set_land(&mut cells, 0, 0, 1, SNOW);
    cells.clamped_mut(5, 0, 0).tile_data |= SHORE;
    let before = cells.clone();
    shores(&mut cells);
    let beside = |x: i32, y: i32, z: i32| {
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| before.get(x + dx, y + dy, z).is_some_and(|c| c.land() == 8))
        })
    };
    let mut marked = 0;
    for z in 0..2 {
        for y in 0..6 {
            for x in 0..6 {
                let (a, b) = (before.get(x, y, z).unwrap(), cells.get(x, y, z).unwrap());
                let shore = !matches!(a.land(), 8 | 9) && beside(x, y, z);
                marked += usize::from(shore);
                let expected = Cell {
                    tile_data: a.tile_data | if shore { SHORE } else { 0 },
                    ..*a
                };
                assert_eq!(*b, expected, "({x}, {y}, {z})");
            }
        }
    }
    // (0, 0)'s three, (3, 3)'s and (4, 4)'s eleven but rock (2, 3); level 1's (5, 5).
    assert_eq!(marked, 3 + 11 + 1);
    assert_ne!(cells.get(5, 0, 0).unwrap().tile_data & SHORE, 0);
}
