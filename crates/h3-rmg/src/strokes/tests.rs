//! The road and river painter on small maps (RMG-RDR-010 to -014): the picture sets, the shape
//! rule, the line, the visit, the picture kept or drawn, another type cleared, the river view's
//! marks, the cosmetic flag's third item (RMG-QUIRK-21) and the faults. The corpus's steps 14
//! and 15 against the phase oracle are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;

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

/// A `side` × `side` map of one level, dirt with picture 0, no road, river nor mark.
fn dirt(side: i32) -> Cells {
    let mut cells = Cells::new(side, 1);
    for c in cells.cells_mut() {
        c.tile = 0;
        c.tile_data = 0;
    }
    cells
}

fn record(cells: &Cells, layer: Layer, x: i32, y: i32) -> Record {
    layer.read(cells.get(x, y, 0).unwrap())
}

fn brush<'a, 't>(
    cells: &'a mut Cells,
    stream: &'a mut Stream<'t, Log>,
    layer: Layer,
    kind: i32,
    cosmetic: bool,
) -> Brush<'a, 't, Log> {
    let (width, height, _) = cells.size();
    Brush {
        cells,
        stream,
        layer,
        z: 0,
        kind,
        width,
        height,
        cosmetic,
    }
}

/// The ring's flags with the given neighbours set.
fn ring(names: &[usize]) -> [bool; 8] {
    let mut same = [false; 8];
    for &k in names {
        same[k] = true;
    }
    same
}

/// The shape and flips the neighbours of the cell's own type give in its layer's set.
fn wanted(cells: &Cells, layer: Layer, x: i32, y: i32) -> (u8, [bool; 2]) {
    let kind = record(cells, layer, x, y).kind;
    let same = RING.map(|[dx, dy]| {
        cells
            .get(x + dx, y + dy, 0)
            .is_some_and(|c| layer.kind(c) == kind)
    });
    let set = layer.set();
    choose(&same, set.ranges[0].1 > 0, set.ranges[5].1 > 0)
}

/// Every cell of a type in `layer` holds a picture of the shape and flips its neighbours give.
fn assert_fitted(cells: &Cells, layer: Layer) {
    let (width, height, _) = cells.size();
    for y in 0..height {
        for x in 0..width {
            let r = record(cells, layer, x, y);
            if r.kind != 0 {
                let (shape, flips) = wanted(cells, layer, x, y);
                assert_eq!(
                    (layer.set().shape_of(r.picture), r.flips),
                    (Some(shape), flips),
                    "({x}, {y})"
                );
            }
        }
    }
}

const NW: usize = 7;
const SE: usize = 3;

// covers: RMG-RDR-014
/// Both sets as `road_river_picture_set_init` builds them from the executable's tables: a range's
/// first is its last run's start, its count all its pictures; every shape the choice gives has
/// pictures in its set; a picture past the set has no shape.
#[test]
fn the_picture_sets_are_the_executables_tables() {
    assert_eq!(Set::new(&ROAD_SHAPES), ROADS);
    assert_eq!(
        ROADS.ranges,
        [
            (14, 1),
            (15, 1),
            (10, 2),
            (12, 2),
            (0, 2),
            (2, 4),
            (6, 2),
            (8, 2),
            (16, 1)
        ]
    );
    assert_eq!(
        Set::new(&RIVER_SHAPES).ranges,
        [
            (0, 0),
            (0, 0),
            (9, 2),
            (11, 2),
            (0, 4),
            (0, 0),
            (7, 2),
            (5, 2),
            (4, 1)
        ]
    );
    const RUNS: [u8; 3] = [2, 3, 2];
    assert_eq!(Set::new(&RUNS).ranges[2], (2, 2));
    for set in [ROADS, RIVERS] {
        for flags in 0..256u32 {
            let same: [bool; 8] = core::array::from_fn(|k| flags >> k & 1 != 0);
            let (shape, _) = choose(&same, set.ranges[0].1 > 0, set.ranges[5].1 > 0);
            assert!(set.ranges[usize::from(shape)].1 > 0, "{flags:#x}");
        }
    }
    assert_eq!(ROADS.shape_of(16), Some(8));
    assert_eq!(ROADS.shape_of(17), None);
    assert_eq!(RIVERS.shape_of(13), None);
}

// covers: RMG-RDR-013
/// The shape and flips from the neighbours: the four orthogonals first, then the corners in
/// their order with a diagonal run, then the ends (roads) or 3 and 2 (rivers).
#[test]
fn the_shape_follows_the_neighbours() {
    let ff = [false; 2];
    let road = |names: &[usize]| choose(&ring(names), true, true);
    let river = |names: &[usize]| choose(&ring(names), false, false);
    assert_eq!(road(&[N, E, S, W]), (8, ff));
    assert_eq!(road(&[N, E, S]), (6, ff));
    assert_eq!(road(&[N, S, W]), (6, [true, false]));
    assert_eq!(road(&[N, S, NE, SW]), (2, ff));
    assert_eq!(road(&[E, W, S]), (7, ff));
    assert_eq!(road(&[E, W, N, NE]), (7, [false, true]));
    assert_eq!(road(&[E, W]), (3, ff));
    // The corners: E+S, E+N, W+S, W+N, each with its flipped NE and SW for shape 5.
    assert_eq!(road(&[E, S]), (4, ff));
    assert_eq!(road(&[E, S, SE]), (4, ff));
    assert_eq!(road(&[E, S, NE]), (5, ff));
    assert_eq!(road(&[E, S, SW]), (5, ff));
    assert_eq!(river(&[E, S, NE]), (4, ff));
    assert_eq!(road(&[E, N]), (4, [false, true]));
    assert_eq!(road(&[E, N, SE]), (5, [false, true]));
    assert_eq!(road(&[W, S]), (4, [true, false]));
    assert_eq!(road(&[W, S, NW]), (5, [true, false]));
    assert_eq!(road(&[W, N]), (4, [true, true]));
    assert_eq!(road(&[W, N, SW]), (5, [true, true]));
    // The ends: roads' 1 and 0, rivers' 3 and 2.
    assert_eq!(road(&[E]), (1, ff));
    assert_eq!(road(&[W, NE]), (1, [true, false]));
    assert_eq!(road(&[S]), (0, ff));
    assert_eq!(road(&[N]), (0, [false, true]));
    assert_eq!(road(&[]), (0, [false, true]));
    assert_eq!(river(&[E]), (3, ff));
    assert_eq!(river(&[W]), (3, ff));
    assert_eq!(river(&[N, SE]), (2, ff));
    assert_eq!(river(&[]), (2, ff));
}

// covers: RMG-RDR-010
/// The line from the target back: the longer axis once per cell (x on a tie), a step of the
/// shorter one visiting its corner, the current point only at a diagonal's end or alone.
#[test]
fn the_line_runs_from_the_target_back() {
    assert_eq!(line([2, 2], [3, 2]), vec![[3, 2]]);
    assert_eq!(line([2, 2], [2, 1]), vec![[2, 1]]);
    assert_eq!(line([3, 3], [3, 3]), vec![[3, 3]]);
    assert_eq!(line([5, 5], [5, 7]), vec![[5, 7], [5, 6]]);
    assert_eq!(line([0, 0], [1, 1]), vec![[1, 1], [1, 0], [0, 0]]);
    assert_eq!(
        line([0, 0], [2, 2]),
        vec![[2, 2], [2, 1], [1, 1], [1, 0], [0, 0]]
    );
    assert_eq!(
        line([0, 0], [4, 2]),
        vec![[4, 2], [3, 2], [3, 1], [2, 1], [1, 1], [1, 0]]
    );
    assert_eq!(line([3, 3], [1, 2]), vec![[1, 2], [2, 2], [2, 3]]);
    assert_eq!(line([0, 0], [1, 3]), vec![[1, 3], [1, 2], [1, 1], [0, 1]]);
}

// covers: RMG-RDR-010, RMG-RDR-011, RMG-RDR-012
/// A painter visits its start, each stroke its line: a lone road is an end (the one picture of
/// shape 0), a neighbour of the type is fitted again, a picture that already fits is kept, a
/// cell already of the type is left alone.
#[test]
fn a_painter_visits_its_start_and_each_stroke_its_line() {
    let mut cells = dirt(8);
    let mut log = Log::default();
    let mut stream = Stream::new(5, &mut log);
    let mut stroke = Stroke::new(&mut cells, &mut stream, Layer::Road, 2, [2, 2, 0], true);
    let lone = Record {
        kind: 2,
        picture: 14,
        flips: [false, true],
    };
    assert_eq!(record(&cells, Layer::Road, 2, 2), lone);
    // One step east: the new cell an end flipped left-right, the start an end too, both drawn.
    stroke.to(&mut cells, &mut stream, [3, 2]);
    assert_eq!(record(&cells, Layer::Road, 3, 2).picture, 15);
    assert_eq!(record(&cells, Layer::Road, 3, 2).flips, [true, false]);
    assert_eq!(record(&cells, Layer::Road, 2, 2).picture, 15);
    // Two cells south: (3, 4) a lone end, (3, 3) a straight piece, (3, 2) a corner W+S drawn
    // again; (3, 4) with its N neighbour is still an end flipped top-bottom and (2, 2) with E
    // still an end: both kept.
    stroke.to(&mut cells, &mut stream, [3, 4]);
    assert_eq!(
        record(&cells, Layer::Road, 3, 4),
        Record { kind: 2, ..lone }
    );
    assert_eq!(
        ROADS.shape_of(record(&cells, Layer::Road, 3, 3).picture),
        Some(2)
    );
    assert_eq!(record(&cells, Layer::Road, 3, 2).flips, [true, false]);
    assert_fitted(&cells, Layer::Road);
    // The current point again: already of the type, nothing.
    stroke.to(&mut cells, &mut stream, [3, 4]);
    assert_eq!(stroke.fault(), None);
    let c = cells.get(3, 3, 0).unwrap();
    assert_eq!((c.tile & 0x3FF_FFFF, c.tile_data & !0x18_00FF), (0, 0));
    assert_eq!(log.draws.len(), 6);
    assert!(log.draws.iter().all(|d| d.0 == SITE_ROAD_RIVER_PICTURE));
}

// covers: RMG-RDR-011
/// Water and rock take no road or river: the line passes over them.
#[test]
fn water_and_rock_are_left_alone() {
    let mut cells = dirt(8);
    cells.clamped_mut(1, 1, 0).tile = u32::from(WATER);
    cells.clamped_mut(2, 1, 0).tile = u32::from(ROCK);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let mut stroke = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [0, 1, 0], true);
    stroke.to(&mut cells, &mut stream, [3, 1]);
    let kinds: Vec<i32> = (0..4)
        .map(|x| record(&cells, Layer::Road, x, 1).kind)
        .collect();
    assert_eq!(kinds, [1, 0, 0, 1]);
    assert_eq!(log.draws.len(), 2);
}

// covers: RMG-RDR-012
/// A cell's picture is kept when it has the shape and the flips (a fresh cell's picture 0 is an
/// unflipped 4: no draw), drawn when the flips differ or the picture lies past the set.
#[test]
fn a_fitting_picture_is_kept() {
    let mut cells = dirt(6);
    let mut log = Log::default();
    let mut stream = Stream::new(2, &mut log);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [3, 2, 0], true);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 3, 0], true);
    // (2, 2) between them: a corner E+S, picture 0 kept; (3, 2) gains W and is drawn, (2, 3)
    // gains N and stays an end flipped top-bottom.
    let _ = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 2, 0], true);
    assert_eq!(record(&cells, Layer::Road, 2, 2).picture, 0);
    assert_fitted(&cells, Layer::Road);
    assert_eq!(log.draws.len(), 3);
    // Flips that differ, a picture past the set: drawn.
    for (picture, flips) in [(0, [true, false]), (200, [false; 2])] {
        let at = [2, 2, 0];
        let r = Record {
            kind: 1,
            picture,
            flips,
        };
        Layer::Road.write(&mut cells, at, r);
        let mut log = Log::default();
        let mut stream = Stream::new(2, &mut log);
        brush(&mut cells, &mut stream, Layer::Road, 1, true).fit([2, 2]);
        assert_eq!(log.draws.len(), 1);
        let r = record(&cells, Layer::Road, 2, 2);
        assert_eq!(
            (u32::from(r.picture), r.flips),
            (log.draws[0].1 % 2, [false; 2])
        );
    }
}

// covers: RMG-RDR-011, RMG-RDR-012
/// After the cell, its neighbours of the type are fitted again in the ring's order (N, NE, E,
/// SE, S, SW, W, NW): each draw's value gives the picture of the next cell in that order.
#[test]
fn the_neighbours_are_fitted_in_the_rings_order() {
    let mut cells = dirt(5);
    for [x, y] in [
        [2, 0],
        [2, 1],
        [3, 1],
        [3, 2],
        [4, 2],
        [2, 3],
        [2, 4],
        [1, 2],
        [0, 2],
    ] {
        Layer::Road.write_kind(&mut cells, [x, y, 0], 1);
    }
    let mut log = Log::default();
    let mut stream = Stream::new(7, &mut log);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 2, 0], true);
    // The centre, then N, NE, E, S, W (the outer cells are no neighbours).
    let order = [[2, 2], [2, 1], [3, 1], [3, 2], [2, 3], [1, 2]];
    assert_eq!(log.draws.len(), order.len());
    for (k, [x, y]) in order.into_iter().enumerate() {
        let (shape, flips) = wanted(&cells, Layer::Road, x, y);
        let (first, count) = ROADS.ranges[usize::from(shape)];
        let r = record(&cells, Layer::Road, x, y);
        assert_eq!(
            (u32::from(r.picture), r.flips),
            (log.draws[k].1 % count + first, flips)
        );
    }
    let parities: Vec<u32> = log.draws[1..].iter().map(|d| d.1 % 2).collect();
    assert!(
        parities.contains(&0) && parities.contains(&1),
        "{parities:?}"
    );
    assert_eq!(
        (1..6)
            .map(|k| wanted(&cells, Layer::Road, order[k][0], order[k][1]).0)
            .collect::<Vec<_>>(),
        [6, 5, 7, 2, 3]
    );
}

// covers: RMG-RDR-011
/// A cell of another type is cleared first (type 0, picture 0, no flips) and the cells around
/// it of a type fitted again; the edges' columns and rows are skipped off the map.
#[test]
fn another_type_is_cleared_first() {
    for layer in [Layer::Road, Layer::River] {
        let mut cells = dirt(6);
        let mut log = Log::default();
        let mut stream = Stream::new(3, &mut log);
        let mut stroke = Stroke::new(&mut cells, &mut stream, layer, 1, [1, 2, 0], true);
        stroke.to(&mut cells, &mut stream, [3, 2]);
        let mut log = Log::default();
        let mut stream = Stream::new(3, &mut log);
        let _ = Stroke::new(&mut cells, &mut stream, layer, 2, [2, 2, 0], true);
        assert_eq!(record(&cells, layer, 2, 2).kind, 2);
        assert_eq!(record(&cells, layer, 1, 2).kind, 1);
        assert_fitted(&cells, layer);
        // (1, 2) and (3, 2) fitted again as lone cells, then (2, 2) drawn.
        assert_eq!(log.draws.len(), 3);
        // The corners: no column or row off the map.
        let mut log = Log::default();
        let mut stream = Stream::new(3, &mut log);
        let mut stroke = Stroke::new(&mut cells, &mut stream, layer, 1, [0, 0, 0], true);
        stroke.to(&mut cells, &mut stream, [1, 0]);
        let _ = Stroke::new(&mut cells, &mut stream, layer, 2, [0, 0, 0], true);
        let mut stroke = Stroke::new(&mut cells, &mut stream, layer, 1, [5, 5, 0], true);
        stroke.to(&mut cells, &mut stream, [5, 4]);
        let _ = Stroke::new(&mut cells, &mut stream, layer, 2, [5, 5, 0], true);
        assert_fitted(&cells, layer);
        assert_eq!(record(&cells, layer, 5, 5).kind, 2);
    }
}

// covers: RMG-RDR-011
/// RMG-QUIRK-21's third item: clearing a cell on the map's second-last row, the right column's
/// cell on the last row is fitted again only with the cosmetic flag off; on, a diagonal road's
/// corner there keeps its stale shape 5.
#[test]
fn the_right_column_is_fitted_whole_only_with_the_cosmetic_flag_off() {
    for cosmetic in [true, false] {
        let mut cells = dirt(6);
        let mut log = Log::default();
        let mut stream = Stream::new(4, &mut log);
        let mut stroke = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 4, 0], cosmetic);
        for at in [[3, 4], [3, 5], [4, 5]] {
            stroke.to(&mut cells, &mut stream, at);
        }
        assert_eq!(wanted(&cells, Layer::Road, 3, 5), (5, [false, true]));
        assert_fitted(&cells, Layer::Road);
        let _ = Stroke::new(&mut cells, &mut stream, Layer::Road, 2, [2, 4, 0], cosmetic);
        let shape = ROADS.shape_of(record(&cells, Layer::Road, 3, 5).picture);
        assert_eq!(wanted(&cells, Layer::Road, 3, 5), (4, [false, true]));
        if cosmetic {
            assert_eq!(shape, Some(5), "stale");
        } else {
            assert_eq!(shape, Some(4));
            assert_fitted(&cells, Layer::Road);
        }
    }
}

// covers: RMG-RDR-011, RMG-RDR-012
/// The views' bits: a road's type, picture and flips (+0x24 bits 26-29, +0x28 bits 0-7, 19,
/// 20), a river's (+0x24 bits 14-25, +0x28 bits 17, 18) with bit 29 = a type; the type's 4 bits
/// read signed; nothing else changed.
#[test]
fn the_views_write_their_bits() {
    let mut cells = dirt(4);
    let r = Record {
        kind: 3,
        picture: 16,
        flips: [true, false],
    };
    Layer::Road.write(&mut cells, [1, 1, 0], r);
    let c = *cells.get(1, 1, 0).unwrap();
    assert_eq!((c.tile, c.tile_data), (3 << 26, 16 | 1 << 19));
    assert_eq!(Layer::Road.read(&c), r);
    let c = cells.clamped_mut(2, 1, 0);
    (c.tile, c.tile_data) = (u32::MAX, u32::MAX);
    Layer::Road.write(&mut cells, [2, 1, 0], r);
    let c = *cells.get(2, 1, 0).unwrap();
    assert_eq!((c.tile, c.tile_data), (0xCFFF_FFFF, 0xFFEF_FF10));
    Layer::Road.write_kind(&mut cells, [2, 1, 0], -1);
    assert_eq!(Layer::Road.kind(cells.get(2, 1, 0).unwrap()), -1);
    let r = Record {
        kind: 2,
        picture: 12,
        flips: [false, true],
    };
    Layer::River.write(&mut cells, [3, 3, 0], r);
    let c = *cells.get(3, 3, 0).unwrap();
    assert_eq!(c.tile, (12 << 4 | 2) << 14);
    assert_eq!(c.tile_data, 1 << 18 | RIVER | RIVER_BAND);
    assert_eq!(Layer::River.read(&c), r);
    // Slot 2: the type and bit 29 alone; a river cleared through slot 1 loses bit 29.
    Layer::River.write_kind(&mut cells, [0, 0, 0], 4);
    let c = *cells.get(0, 0, 0).unwrap();
    assert_eq!((c.tile, c.tile_data), (4 << 14, RIVER));
    Layer::River.write_kind(&mut cells, [0, 0, 0], 0);
    assert_eq!(cells.get(0, 0, 0).unwrap().tile_data, 0);
    let none = Record {
        kind: 0,
        picture: 0,
        flips: [false; 2],
    };
    Layer::River.write(&mut cells, [3, 3, 0], none);
    let c = *cells.get(3, 3, 0).unwrap();
    assert_eq!((c.tile, c.tile_data), (0, RIVER_BAND));
}

// covers: RMG-RDR-011, RMG-RDR-012
/// The river view's slot 1 with a type marks the cell's 3 × 3 with bit 31 and clears bit 30 on
/// its 5 × 5's cells without a river, clipped to the map; a river cell whose picture is kept
/// (slot 2 alone) marks nothing as read, and is marked with the cosmetic flag off
/// (RMG-QUIRK-21's seventh item).
#[test]
fn the_river_view_marks_its_surroundings() {
    let mut cells = dirt(7);
    for c in cells.cells_mut() {
        c.tile_data = RIVER_END;
    }
    let mut log = Log::default();
    let mut stream = Stream::new(6, &mut log);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::River, 1, [0, 0, 0], true);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::River, 2, [6, 6, 0], true);
    for y in 0..7 {
        for x in 0..7 {
            let d = cells.get(x, y, 0).unwrap().tile_data;
            let band = (x < 2 && y < 2) || (x > 4 && y > 4);
            let near = (x < 3 && y < 3) || (x > 3 && y > 3);
            let river = (x, y) == (0, 0) || (x, y) == (6, 6);
            assert_eq!(d & RIVER_BAND != 0, band, "({x}, {y})");
            assert_eq!(d & RIVER_END != 0, river || !near, "({x}, {y})");
            assert_eq!(d & RIVER != 0, river, "({x}, {y})");
        }
    }
    // A corner E+S between rivers whose pictures already fit with it (E with its own E a 3, S
    // with its own S a 2, with or without the new cell): nothing drawn, no mark.
    let mut cells = dirt(7);
    let course = [[3, 2], [4, 2], [2, 3], [2, 4]];
    for [x, y] in course {
        Layer::River.write_kind(&mut cells, [x, y, 0], 1);
    }
    let mut log = Log::default();
    let mut stream = Stream::new(6, &mut log);
    let mut b = brush(&mut cells, &mut stream, Layer::River, 1, true);
    for [x, y] in course {
        b.fit([x, y]);
    }
    for c in cells.cells_mut() {
        c.tile_data &= !RIVER_BAND;
    }
    cells.clamped_mut(2, 1, 0).tile_data |= RIVER_END;
    let mut log = Log::default();
    let mut stream = Stream::new(6, &mut log);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::River, 1, [2, 2, 0], true);
    assert!(log.draws.is_empty());
    assert_eq!(record(&cells, Layer::River, 2, 2).kind, 1);
    assert_fitted(&cells, Layer::River);
    assert!(cells.cells().iter().all(|c| c.tile_data & RIVER_BAND == 0));
    assert_eq!(cells.get(2, 2, 0).unwrap().tile_data & RIVER, RIVER);
    assert_eq!(cells.get(2, 1, 0).unwrap().tile_data & RIVER_END, RIVER_END);
    // The same with the cosmetic flag off (RMG-QUIRK-21's seventh item): still nothing drawn,
    // but the cell visited is marked: bit 31 on its 3 × 3, bit 30 cleared above it.
    for c in cells.cells_mut() {
        c.tile &= !(0xFFF << 14);
        c.tile_data = 0;
    }
    for [x, y] in course {
        Layer::River.write_kind(&mut cells, [x, y, 0], 1);
    }
    let mut log = Log::default();
    let mut stream = Stream::new(6, &mut log);
    let mut b = brush(&mut cells, &mut stream, Layer::River, 1, false);
    for [x, y] in course {
        b.fit([x, y]);
    }
    for c in cells.cells_mut() {
        c.tile_data &= !RIVER_BAND;
    }
    cells.clamped_mut(2, 1, 0).tile_data |= RIVER_END;
    let mut log = Log::default();
    let mut stream = Stream::new(6, &mut log);
    let _ = Stroke::new(&mut cells, &mut stream, Layer::River, 1, [2, 2, 0], false);
    assert!(log.draws.is_empty());
    assert_fitted(&cells, Layer::River);
    for y in 0..7 {
        for x in 0..7 {
            let band = (1..4).contains(&x) && (1..4).contains(&y);
            let d = cells.get(x, y, 0).unwrap().tile_data;
            assert_eq!(d & RIVER_BAND != 0, band, "({x}, {y})");
        }
    }
    assert_eq!(cells.get(2, 1, 0).unwrap().tile_data & RIVER_END, 0);
}

// covers: RMG-RDR-010
/// A point off the painter's level (a row, a column or the level) is a fault: nothing painted
/// then or after.
#[test]
fn a_point_off_the_level_paints_nothing_more() {
    let mut cells = dirt(8);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let mut stroke = Stroke::new(&mut cells, &mut stream, Layer::River, 1, [-1, 2, 0], true);
    assert_eq!(stroke.fault(), Some(StrokeFault::OffMap { x: -1, y: 2 }));
    stroke.to(&mut cells, &mut stream, [2, 2]);
    let stroke = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 2, 1], true);
    assert_eq!(stroke.fault(), Some(StrokeFault::OffMap { x: 2, y: 2 }));
    assert!(
        cells
            .cells()
            .iter()
            .all(|c| (c.tile, c.tile_data) == (0, 0))
    );
    let mut stroke = Stroke::new(&mut cells, &mut stream, Layer::Road, 1, [2, 2, 0], true);
    stroke.to(&mut cells, &mut stream, [8, 2]);
    stroke.to(&mut cells, &mut stream, [3, 2]);
    assert_eq!(stroke.fault(), Some(StrokeFault::OffMap { x: 8, y: 2 }));
    assert_eq!(record(&cells, Layer::Road, 3, 2).kind, 0);
    assert_eq!(log.draws.len(), 1);
}
