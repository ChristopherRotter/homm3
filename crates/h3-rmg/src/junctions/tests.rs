//! Step 7 on small maps (RMG-OBS-001, -002): a junction zone made full, the paths' marks, splits
//! and displacement, the walk back, the passage points joined, skipped or refused, and which
//! zone generators step 7 takes. The corpus's against the phase oracle are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::cells::Cell;
use crate::generate::Stream;
use crate::part::ZoneKind;
use crate::plan::tests::{Log, bits, drawn, generator, no_objects, object, pend, zone};

/// A junction zone of id `id`.
fn junction_zone(id: i32) -> Zone {
    Zone {
        kind: ZoneKind::Junction,
        ..zone(id)
    }
}

/// The zone generator of template zone `zone` on level 0 over `bounds`, of size `size`.
fn gen_over(zone: usize, bounds: [i32; 4], size: i32) -> ZoneGenerator {
    ZoneGenerator {
        bounds,
        size,
        ..generator(zone)
    }
}

fn cell(cells: &Cells, x: i32, y: i32) -> Cell {
    *cells.get(x, y, 0).unwrap()
}

/// Level 0's own-zone costs (+0x1C bits 0-15), row by row.
fn near(cells: &Cells) -> Vec<Vec<u32>> {
    let (w, h, _) = cells.size();
    (0..h)
        .map(|y| (0..w).map(|x| cell(cells, x, y).near_cost()).collect())
        .collect()
}

/// Runs [`junction`] for the zone generator `g` of zone `id` from seed 1, its draws logged.
fn run(
    cells: &mut Cells,
    g: &ZoneGenerator,
    id: i32,
    passages: &[[i32; 2]],
) -> (Result<(), JunctionFault>, Vec<(u32, u32)>) {
    let mut log = Log::default();
    let result = junction(
        &mut Stream::new(1, &mut log),
        &no_objects(),
        cells,
        g,
        id,
        passages,
    );
    (result, log.draws)
}

// covers: RMG-OBS-001
/// Over its box every land cell of the junction zone gets its own cost reset (32000, its high
/// half kept) and previous cell -1, and, holding no object and without +0x2C bit 0, becomes an
/// obstacle (bit 26 set, 27 cleared); its water, another zone's cells and its own outside the box
/// keep theirs. Without a passage point nothing more, no draw.
#[test]
fn a_junction_zone_starts_full_but_its_objects_pending_guards_and_water() {
    let mut cells = drawn(&[&["0000", "0w01", "0000", "...."]]);
    for y in 0..4 {
        for x in 0..4 {
            let c = cells.get_mut(x, y, 0).unwrap();
            c.tile_data |= KEPT;
            c.movement = 0x0005_0007;
            c.previous = [9, 9, 9];
        }
    }
    object(&mut cells, [2, 0, 0], false);
    pend(&mut cells, 0, 2, 0);
    let (result, draws) = run(&mut cells, &gen_over(0, [0, 0, 3, 3], 10), 0, &[]);
    assert_eq!((result, draws), (Ok(()), vec![]));
    assert_eq!(bits(&cells, 0, OBSTACLES), ["##..", "#.#.", ".##.", "...."]);
    assert_eq!(bits(&cells, 0, KEPT), ["..##", ".#.#", "#..#", "####"]);
    for (x, y) in [
        (0, 0),
        (1, 0),
        (2, 0),
        (0, 1),
        (2, 1),
        (0, 2),
        (1, 2),
        (2, 2),
    ] {
        let c = cell(&cells, x, y);
        assert_eq!(
            (c.movement, c.previous),
            (0x0005_7D00, [-1; 3]),
            "({x}, {y})"
        );
    }
    for (x, y) in [(1, 1), (3, 1), (3, 2), (0, 3)] {
        let c = cell(&cells, x, y);
        assert_eq!(
            (c.movement, c.previous),
            (0x0005_0007, [9; 3]),
            "({x}, {y})"
        );
    }
}

// covers: RMG-OBS-002
/// A step's start clamped to the map, of the zone, is kept free unless it has +0x2C bit 0, and
/// the cells of the zone in its 3 × 3 without +0x2C bit 0 lose bit 26; a start of another zone
/// marks nothing.
#[test]
fn a_paths_step_frees_its_start_and_clears_its_zones_3x3() {
    let mut cells = drawn(&[&["0000", "0100", "0000", "...."]]);
    for y in 0..4 {
        for x in 0..4 {
            cells.get_mut(x, y, 0).unwrap().tile_data |= OBSTACLES;
        }
    }
    pend(&mut cells, 0, 0, 0);
    let before = cells.clone();
    // (−1, 5) clamps to (0, 3), of no zone; (1, 1) is zone 1's.
    mark(&mut cells, [-1, 5], 0, 0);
    mark(&mut cells, [1, 1], 0, 0);
    assert_eq!(cells, before);
    mark(&mut cells, [1, 0], 0, 0);
    assert_eq!(bits(&cells, 0, KEPT), [".#..", "....", "....", "...."]);
    assert_eq!(bits(&cells, 0, OBSTACLES), ["#..#", ".#.#", "####", "####"]);
    mark(&mut cells, [0, 0], 0, 0);
    assert_eq!(bits(&cells, 0, KEPT), [".#..", "....", "....", "...."]);
    assert_eq!(bits(&cells, 0, OBSTACLES), ["#..#", ".#.#", "####", "####"]);
    mark(&mut cells, [5, -2], 0, 0);
    assert_eq!(bits(&cells, 0, KEPT), [".#.#", "....", "....", "...."]);
    assert_eq!(bits(&cells, 0, OBSTACLES), ["#...", ".#..", "####", "####"]);
}

/// The map of eight rows of zone 0 (`full`) or three, a cell of zone 0 alone at (1, 5).
fn eight(full: bool) -> Cells {
    if full {
        return drawn(&[&["00000000"; 8]]);
    }
    drawn(&[&[
        "00000000", "00000000", "00000000", "........", "........", ".0......", "........",
        "........",
    ]])
}

// covers: RMG-OBS-002
/// The first passage point seeds the zone's flood; a later one of cost 1 to 30000 is joined by a
/// path to the cell of cost 0 its flood leads back to and flooded from; one joined already (cost
/// 0) or unreached (32000) is left. At size 1 every split draws `rand() % 1` and moves nothing:
/// from (7, 1) to (0, 1) six splits (L 7, 3, 2, 4, 2, 2), every cell but the end kept free and
/// the zone's 3 × 3s cleared.
#[test]
fn a_junctions_passage_points_are_joined_straight_at_size_1() {
    let mut cells = eight(false);
    let g = gen_over(0, [0, 0, 8, 6], 1);
    let (result, draws) = run(&mut cells, &g, 0, &[[0, 1], [7, 1], [3, 1], [1, 5]]);
    assert_eq!(result, Ok(()));
    assert_eq!(draws.len(), 6);
    assert!(draws.iter().all(|&(site, _)| site == SITE_JUNCTION_JITTER));
    let kept = [
        "........", ".#######", "........", "........", "........", "........", "........",
        "........",
    ];
    assert_eq!(bits(&cells, 0, KEPT), kept);
    let obstacles = [
        "........", "........", "........", "........", "........", ".#......", "........",
        "........",
    ];
    assert_eq!(bits(&cells, 0, OBSTACLES), obstacles);
    // The second flood, from (7, 1), joins the kept-free cells at 0 but (1, 1), whose 1 from
    // the first is not above the step's 1 tested before the join's 0.
    let costs = near(&cells);
    assert_eq!(costs[0], [1; 8]);
    assert_eq!(costs[1], [0, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(costs[2], [1; 8]);
    assert_eq!(costs[5][1], RESET_COST);
}

// covers: RMG-OBS-002
/// Above size 1 a split's midpoint moves by s × (−dy, dx) / L, s = `rand() %` min(L, size) less
/// half of it: from (7, 1) to (0, 1) the first midpoint (4, 1 − s) with s from the first draw % 7
/// is marked (clamped to the map); size 0 draws nothing and is refused, the junction's too.
#[test]
fn a_junction_paths_midpoint_moves_within_the_zones_size() {
    let mut cells = eight(true);
    let mut log = Log::default();
    let g = gen_over(0, [0, 0, 8, 8], 10);
    let mut stream = Stream::new(1, &mut log);
    assert_eq!(path(&mut stream, &mut cells, &g, 0, [7, 1], [0, 1]), Ok(()));
    let (site, value) = log.draws[0];
    assert_eq!(site, SITE_JUNCTION_JITTER);
    let s = (value % 7) as i32 - 3;
    assert!(cell(&cells, 4, (1 - s).clamp(0, 7)).tile_data & KEPT != 0);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let g = gen_over(0, [0, 0, 8, 8], 0);
    let result = path(&mut stream, &mut cells, &g, 0, [7, 1], [0, 1]);
    assert_eq!((result, log.draws.len()), (Err(JunctionFault::Size), 0));
    let (result, draws) = run(&mut eight(true), &g, 0, &[[0, 1], [7, 1]]);
    assert_eq!((result, draws), (Err(JunctionFault::Size), vec![]));
}

// covers: RMG-OBS-002
/// The walk back follows the previous cells to the first of cost 0; a previous cell off the map
/// (a cell of cost whose flood never reached it) or a point off the map is refused, as is a
/// junction's passage point off the map, first or later, and a later one on the zone's water
/// whose old cost leads back to a cell step 7 reset.
#[test]
fn the_walk_back_and_passage_points_off_the_map_are_refused() {
    let mut cells = eight(true);
    for (x, cost) in [(0, 0), (1, 1), (2, 2)] {
        let c = cells.get_mut(x, 0, 0).unwrap();
        c.movement = cost;
        c.previous = [x - 1, 0, 0];
    }
    assert_eq!(joined(&cells, [2, 0], 0), Ok([0, 0]));
    cells.get_mut(1, 0, 0).unwrap().previous = [-1; 3];
    assert_eq!(joined(&cells, [2, 0], 0), Err(JunctionFault::Outside));
    assert_eq!(joined(&cells, [8, 0], 0), Err(JunctionFault::Outside));
    let g = gen_over(0, [0, 0, 8, 8], 10);
    for passages in [&[[0, 8]][..], &[[0, 0], [-1, 0]][..]] {
        let (result, draws) = run(&mut eight(true), &g, 0, passages);
        assert_eq!((result, draws), (Err(JunctionFault::Outside), vec![]));
    }
    // The zone's water at (1, 0) keeps its cost 5 (5 is below the flood's 10 onto water) and
    // leads back to (3, 2), reset and never reached: its previous cell is -1.
    let mut cells = drawn(&[&["0w..", "....", "...0", "...."]]);
    let water = cells.get_mut(1, 0, 0).unwrap();
    water.movement = 5;
    water.previous = [3, 2, 0];
    let (result, draws) = run(
        &mut cells,
        &gen_over(0, [0, 0, 4, 4], 10),
        0,
        &[[0, 0], [1, 0]],
    );
    assert_eq!((result, draws), (Err(JunctionFault::Outside), vec![]));
    assert_eq!(cell(&cells, 3, 2).previous, [-1; 3]);
}

// covers: RMG-OBS-001
/// Step 7 takes the zone generators in order whose template zone is a junction and whose terrain
/// is not water; a fault names the zone generator.
#[test]
fn step_7_takes_the_junction_zones_not_of_water() {
    let zones = [zone(0), junction_zone(1), junction_zone(2)];
    let gens = [
        gen_over(0, [0, 0, 2, 2], 10),
        ZoneGenerator {
            terrain: i32::from(WATER),
            ..gen_over(1, [2, 0, 4, 2], 10)
        },
        gen_over(2, [0, 2, 4, 4], 10),
    ];
    let mut cells = drawn(&[&["0011", "0011", "2222", "2222"]]);
    let objects = no_objects();
    let mut input = JunctionInput {
        zones: &zones,
        gens: &gens,
        passages: &[],
        objects: &objects,
    };
    let mut log = Log::default();
    let result = junctions(&mut Stream::new(1, &mut log), &input, &mut cells);
    assert!(result.is_ok());
    assert_eq!(bits(&cells, 0, OBSTACLES), ["....", "....", "####", "####"]);
    let passages = [vec![], vec![], vec![[0, 4]]];
    input.passages = &passages;
    let result = junctions(&mut Stream::new(1, &mut log), &input, &mut cells);
    let Err(error) = result else {
        panic!("{result:?}");
    };
    assert_eq!(
        error,
        GenerateError::Junction {
            zone: 2,
            fault: JunctionFault::Outside
        }
    );
    assert_eq!(
        alloc::format!("{error}"),
        "step 7, junction zone generator 2: Outside"
    );
}
