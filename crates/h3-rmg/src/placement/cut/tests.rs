use alloc::vec::Vec;

use super::*;

/// Positions in cells, as sites: the first `zones` of them are zones.
fn sites(at: &[[i32; 2]]) -> Vec<Site> {
    (0..)
        .zip(at)
        .map(|(id, p)| Site {
            id,
            at: p.map(|v| v * UNIT),
        })
        .collect()
}

/// The first zone's cell on a map of `side` cells, every zone (those of `sizes`) of its size;
/// `former`: the cell it is cut from.
fn cell_from(side: i32, sites: &[Site], sizes: &[i32], former: &Cell) -> Cell {
    wet_cell(side, sites, sizes, former, Water::None)
}

/// [`cell_from`] on a level with `water`.
fn wet_cell(side: i32, sites: &[Site], sizes: &[i32], former: &Cell, water: Water) -> Cell {
    let mut cutter = Cutter::new(sites.len());
    let level = Level {
        side: side * UNIT,
        sites,
        sizes,
        water,
    };
    let mut out = Cell::default();
    let find = |id: u16| sites.get(usize::from(id)).copied();
    cutter.cell(level, sites[0], former, find, &mut out);
    out
}

fn cell(side: i32, at: &[[i32; 2]], sizes: &[i32]) -> Cell {
    cell_from(side, &sites(at), sizes, &Cell::default())
}

/// The nearest whole of `v` / `ONE` in ten-thousandths.
fn parts(v: i64) -> i64 {
    (v * 10_000 + ONE / 2) / ONE
}

// covers: RMG-AIM-008, RMG-ZON-012, RMG-ZON-013
/// Two zones side by side on 36 × 36 cells halve it: 648 cells of 18 × 36, whose spread is
/// 1 - 648 / (2 π (18² + 36²) / 12) = 0.2361; one alone has the square, 1 - 3 / π = 0.0451.
#[test]
fn two_zones_halve_the_map() {
    let half = cell(36, &[[9, 18], [27, 18]], &[10, 10]);
    assert_eq!(half.shape.area, 648 * AREA_CELL);
    assert_eq!(parts(half.shape.spread), 2_361);
    assert_eq!(half.bounds, [0, 0, 18 * UNIT, 36 * UNIT]);
    assert_eq!((half.border(1), half.touches), (36 * 256, 0b10));
    let whole = cell(36, &[[5, 30]], &[10]);
    assert_eq!(whole.shape.area, 1_296 * AREA_CELL);
    assert_eq!(parts(whole.shape.spread), 451);
    assert_eq!(whole.touches, 0);
    // Only a level's zones are across a side: `loses` asks for them.
    assert!(half.loses(0b10) && !half.loses(0b101) && !whole.loses(0b1));
    assert!(half.loses_site(|id| id == 1) && !half.loses_site(|id| id == 0));
}

/// Four points in a cross around a zone, 10 cells off, leave it the square of 10 × 10 between
/// them; four on the diagonals the one stood on its corner, of 200.
#[test]
fn a_cell_is_what_is_nearest_to_its_centre() {
    let cross = [[18, 18], [28, 18], [18, 28], [8, 18], [18, 8]];
    let square = cell(36, &cross, &[5]);
    assert_eq!(square.shape.area, 100 * AREA_CELL);
    assert_eq!(square.bounds, [13, 13, 23, 23].map(|v| v * UNIT));
    assert_eq!(parts(square.shape.spread), 451);
    // Points are no zones: no border with one.
    assert_eq!((square.touches, square.zones), (0, 0));
    let corners = [[18, 18], [28, 28], [8, 28], [8, 8], [28, 8]];
    let lozenge = cell(36, &corners, &[5]);
    assert_eq!(lozenge.shape.area, 200 * AREA_CELL);
    assert_eq!(lozenge.bounds, [8, 8, 28, 28].map(|v| v * UNIT));
    assert_eq!(parts(lozenge.shape.spread), 451);
}

/// A border counts by its length, from a cell on for a meeting.
#[test]
fn short_borders_do_not_count() {
    // The second zone stands 10 cells to the right; points above and below leave the common line
    // `2 h` cells: h = 3, then 2 (their distance is twice that), then none.
    let borders = |h: i32| {
        let at = [[18, 18], [28, 18], [18, 18 + 2 * h], [18, 18 - 2 * h]];
        let cell = cell(36, &at, &[5, 5]);
        (cell.border(1), cell.touches)
    };
    assert_eq!(borders(3), (6 * 256, 0b10));
    assert_eq!(borders(2), (4 * 256, 0b10));
    assert_eq!(borders(1).1, 0b10);
    // Two corners' width of nothing: a site that only touches a corner has no side.
    let at = [[18, 18], [28, 28], [28, 18], [18, 28]];
    let cell = cell(36, &at, &[5; 4]);
    assert_eq!((cell.border(1), cell.touches), (0, 0b1100));
}

/// Step 3's land: with normal water a cell grows 1.6 cells over its coast with the points, an
/// island keeps 9 / 16 of its cell and 2.9 cells a cell of its perimeter, less 150, never more than
/// the cell.
#[test]
fn step_3_moves_the_coast() {
    let land = |at: &[[i32; 2]], sizes: &[i32], water: Water| {
        let cell = wet_cell(36, &sites(at), sizes, &Cell::default(), water);
        if water == Water::None {
            assert_eq!(cell.shape.land, cell.shape.area);
        }
        // Hundredths of a cell.
        (cell.shape.land * 100 + AREA_CELL / 2) / AREA_CELL
    };
    // The square of 20 × 20 between four points; its right side a zone's instead; the map's left
    // half, whose other sides are its edges.
    let points = [[18, 18], [38, 18], [18, 38], [-2, 18], [18, -2]];
    let halves = [[9, 18], [27, 18]];
    let of = |water| {
        [
            land(&points, &[5], water),
            land(&points, &[5, 5], water),
            land(&halves, &[5, 5], water),
            land(&halves, &[5], water),
        ]
    };
    assert_eq!(of(Water::None), [40_000, 40_000, 64_800, 64_800]);
    assert_eq!(of(Water::Normal), [52_800, 49_600, 64_800, 70_560]);
    assert_eq!(of(Water::Islands), [30_700, 30_700, 52_770, 52_770]);
    // Too small a cell for an island has no land, a long one no more than it is.
    let small = [[18, 18], [24, 18], [18, 24], [12, 18], [18, 12]];
    assert_eq!(land(&small, &[5], Water::Islands), 0);
    assert_eq!(land(&[[1, 1], [9, 1]], &[5], Water::Islands), 5 * 3_600);
}

/// The risk of RMG-QUIRK-25 is that of the border whose jags reach furthest: half the lesser size against half the
/// way. Zones 20 cells apart: a size of 10 reaches half the way, no risk; 15 three quarters, a
/// half; 20 all of it. The map's edge has no jags.
// covers: RMG-ZON-012
#[test]
fn jags_that_reach_the_centre_are_a_risk() {
    let risk = |size: i32, other: i32| {
        let at = [[72, 72], [92, 72]];
        cell(144, &at, &[size, other]).shape.risk
    };
    assert_eq!(risk(10, 40), 0);
    assert_eq!(risk(40, 10), 0);
    assert_eq!(parts(risk(15, 40)), 5_000);
    assert_eq!(risk(20, 40), ONE);
    assert_eq!(risk(60, 60), ONE);
}

/// Sites that cut nothing: one on the centre, one far off, one behind a nearer one. And a cell is
/// the same from whatever cell it starts.
#[test]
fn a_cell_hangs_on_the_sites_alone() {
    let at = [
        [60, 60],
        [80, 64],
        [40, 57],
        [62, 90],
        [59, 33],
        [60, 60],
        [130, 60],
        [100, 68],
    ];
    let all = sites(&at);
    let sizes = [12; 8];
    let fresh = cell_from(144, &all, &sizes, &Cell::default());
    assert_eq!(fresh.zones, 0b11110);
    assert_eq!(cell_from(144, &all, &sizes, &fresh), fresh);
    assert_eq!(cell_from(144, &all[..5], &sizes, &Cell::default()), fresh);
    let from = |sites: &[u16]| Cell {
        corners: (sites.iter())
            .map(|&site| Corner { site, at: [0; 2] })
            .collect(),
        ..Cell::default()
    };
    // In no order, twice around, on one side only, sites that are not there, and a ring whose first
    // and last sides the others cut off.
    let (right, top, left, bottom) = (8, 9, 10, 11);
    for ring in [
        &[4, 1, 3, 2][..],
        &[1, 3, 2, 4, 1, 3, 2, 4],
        &[1, 3],
        &[1, 3, 77, 2, 4],
        &[6, 1, 3, 2, 4],
        &[6, 7, 1, 3, top, 2, left, 4, bottom, right],
        &[right, top, left, bottom],
        &[7, 3, left, bottom],
        &[5, 0],
    ] {
        assert_eq!(cell_from(144, &all, &sizes, &from(ring)), fresh, "{ring:?}");
    }
}

/// Two former neighbours almost opposite each other: their sides meet far off the map, further than
/// an `i32` goes, until its edge cuts them off.
#[test]
fn sides_may_meet_far_off_the_map() {
    let middle = 72 * UNIT;
    // The third site closes the ring on one side; the first two meet on the other.
    let ring = Cell {
        corners: [1, 3, 2].map(|site| Corner { site, at: [0; 2] }).into(),
        ..Cell::default()
    };
    for more in (1..100).chain((1..60).map(|k| k * k)) {
        let mut at = [[0; 2], [15_000 + more, 1], [-15_000, -1], [0, 5_000]];
        for _ in 0..4 {
            at = at.map(|[x, y]| [-y, x]);
            let all: Vec<Site> = (0..)
                .zip(at)
                .map(|(id, p)| Site {
                    id,
                    at: p.map(|v| v + middle),
                })
                .collect();
            let of = |former: &Cell| cell_from(144, &all, &[12; 4], former);
            assert_eq!(of(&ring), of(&Cell::default()), "{at:?}");
        }
    }
}

/// The test for a cut errs on one side only: a site it lets go cuts nothing.
#[test]
fn a_site_that_cuts_is_never_passed_over() {
    let at = [[60, 60], [80, 64], [40, 57], [62, 90], [59, 33]];
    let mut all = sites(&at);
    let sizes = [12; 5];
    let fresh = cell_from(144, &all, &sizes, &Cell::default());
    all.push(Site { id: 5, at: [0; 2] });
    let (mut cuts, mut passed) = (0, 0);
    for k in 0..4_000 {
        let [x, y] = [(k * 6_151) % (144 * UNIT), (k * 9_973) % (144 * UNIT)];
        all[5].at = [x, y];
        let cut = cell_from(144, &all, &sizes, &Cell::default()) != fresh;
        let may = fresh.may_lose_to(minus([x, y], all[0].at));
        assert!(may || !cut);
        cuts += u32::from(cut);
        passed += u32::from(!may);
    }
    assert!(cuts > 200 && passed > 2_000);
}

/// The greatest map's extremes: centres and points on its corners and a side off it, all near one
/// corner, a unit apart.
#[test]
fn the_greatest_maps_corners_hold() {
    let far = 144 * UNIT;
    let site = |id, at| Site { id, at };
    let cell = |all: &[Site]| cell_from(144, all, &[144, 144], &Cell::default());
    let alone = cell(&[site(0, [0, 0])]);
    assert_eq!(alone.shape.area, 144 * 144 * AREA_CELL);
    assert_eq!(parts(alone.shape.spread), 451);
    assert_eq!(alone.shape.risk, 0);
    let across = cell(&[site(0, [0, 0]), site(1, [far, far])]);
    assert_eq!(across.shape.area, 72 * 144 * AREA_CELL);
    assert_eq!(across.bounds, [0, 0, far, far]);
    let off = cell(&[
        site(0, [far, far]),
        site(1, [far, far - 2]),
        site(2, [2 * far, far]),
    ]);
    assert_eq!(off.bounds, [0, far - 1, far, far]);
    assert_eq!(off.shape.area, 2 * i64::from(far));
    // A strip a unit wide: the greatest spread there is.
    assert_eq!(parts(off.shape.spread), 9_999);
    // Two zones a unit apart in the corner: nothing is left of the first.
    let sliver = cell(&[site(0, [0, 0]), site(1, [1, 0])]);
    assert_eq!(
        (sliver.shape.area, sliver.bounds),
        (2 * i64::from(far), [0, 0, 1, far])
    );
}

// covers: RMG-CON-016
/// The common ground of two cells: around one centre the lozenge of 200 holds the square of
/// 10 × 10, its sides pass the square's corners. Ten cells apart they share a quarter of the
/// square.
#[test]
fn common_ground_is_the_cells_overlap() {
    let cross = [[18, 18], [28, 18], [18, 28], [8, 18], [18, 8]];
    let corners = [[18, 18], [28, 28], [8, 28], [8, 8], [28, 8]];
    let (square, lozenge) = (cell(36, &cross, &[5]), cell(36, &corners, &[5]));
    let mut cutter = Cutter::default();
    let at = [18 * UNIT; 2];
    let mut common = |[(p, dp), (q, dq)]: [(&Cell, [i32; 2]); 2]| {
        let place = |d: [i32; 2]| [at[0] + d[0] * UNIT, at[1] + d[1] * UNIT];
        cutter.common([(p, place(dp)), (q, place(dq))])
    };
    let none = [0; 2];
    assert_eq!(common([(&square, none), (&lozenge, none)]), 100 * AREA_CELL);
    assert_eq!(common([(&lozenge, none), (&square, none)]), 100 * AREA_CELL);
    // Ten to the right: the lozenge's right corner, a triangle 5 deep and 10 high.
    assert_eq!(
        common([(&lozenge, none), (&square, [10, 0])]),
        25 * AREA_CELL
    );
    assert_eq!(
        common([(&square, [10, 0]), (&lozenge, none)]),
        25 * AREA_CELL
    );
    assert_eq!(common([(&square, [40, 0]), (&lozenge, none)]), 0);
    assert_eq!(
        common([(&square, none), (&Cell::default(), none)]),
        100 * AREA_CELL
    );
    assert_eq!(common([(&Cell::default(), none), (&square, none)]), 0);
    assert_eq!(square.common_box(&lozenge), 100 * square_units());
    assert_eq!(
        square.common_box(&cell(36, &[[1, 1], [3, 1], [1, 3]], &[1; 3])),
        0
    );
}

fn square_units() -> i64 {
    i64::from(UNIT * UNIT)
}
