//! The game's road and river painter (survey `docs/rules/surveys/E14-generator.md` §2.7.4): the
//! game's own code outside the generator's range, which step 14 reaches through a road view of
//! one level of the generator's map (`rmg_road_view_vtable` 0x640A04) and step 15 through a river
//! view (`rmg_river_view_vtable` 0x640A3C). A painter is made at a point with a type
//! (`road_painter_init` 0x55F3B0, `river_painter_init` 0x55EE50) and visits it; each
//! `road_river_stroke_to` 0x4FA2B0 walks a line to a new point and visits its cells: a cell's
//! type set, its picture fitted to its neighbours, then those of its neighbours that hold the type
//! fitted again. One draw site, at most one draw per cell fitted.
//!
//! The painter keeps no copy of the map (the views read and write the generator's cells), so
//! [`Stroke`] holds none: each call takes the map and the stream, and the step reads and writes
//! the map between calls as the original's walks do (the previous cells, a lower course's bit 30).

use alloc::vec::Vec;

use crate::cells::{Cell, Cells};
use crate::generate::{Stream, Trace};
use crate::painter::{RING, ROCK, WATER};

/// `road_river_picture_draw` 0x4F9F00's roll (`road_river_picture_roll`): `rand() %` the chosen
/// shape's pictures plus its first, when the cell's stored picture lacks the shape or its flips.
pub const SITE_ROAD_RIVER_PICTURE: u32 = 0x004F_A00F;

/// +0x28 bit 29: a river (the river view's slots 1 and 2) or a source (step 15's marks).
pub(crate) const RIVER: u32 = 1 << 29;
/// +0x28 bit 30: a river's end (step 15's marks); the river view clears it around a river.
pub(crate) const RIVER_END: u32 = 1 << 30;
/// +0x28 bit 31: beside a river (the river view sets it on a river cell's 3 × 3).
pub(crate) const RIVER_BAND: u32 = 1 << 31;

/// The ring's indexes the shape rule reads by name (`neighbour_offsets` 0x6A80A8's order).
/// N and W: read by the tests only (the rule takes them by destructuring).
#[cfg(test)]
const N: usize = 0;
const NE: usize = 1;
const E: usize = 2;
const S: usize = 4;
const SW: usize = 5;
#[cfg(test)]
const W: usize = 6;

/// `road_river_corner_flips` 0x63FF1C: the corners in the order the shape rule tries them, as
/// (left-right, top-bottom) flips: E+S, E+N, W+S, W+N.
const CORNERS: [[bool; 2]; 4] = [[false, false], [false, true], [true, false], [true, true]];

/// `road_river_mirror_maps` 0x63FE9C: the neighbour that plays each role of the ring under a
/// flip, by left-right × 2 + top-bottom: none, top-bottom (N and S swapped), left-right (E and W
/// swapped), both.
const MIRRORS: [[usize; 8]; 4] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [4, 3, 2, 1, 0, 7, 6, 5],
    [0, 7, 6, 5, 4, 3, 2, 1],
    [4, 5, 6, 7, 0, 1, 2, 3],
];

/// `road_picture_shapes` 0x6411AC: the 17 road pictures' shapes. Code, not data: the
/// executable's table, which `road_river_picture_set_init` 0x4F9BE0 copies.
const ROAD_SHAPES: [u8; 17] = [4, 4, 5, 5, 5, 5, 6, 6, 7, 7, 2, 2, 3, 3, 0, 1, 8];

/// `river_picture_shapes` 0x641140: the 13 river pictures' shapes (none of 0, 1 or 5).
const RIVER_SHAPES: [u8; 13] = [4, 4, 4, 4, 8, 7, 7, 6, 6, 2, 2, 3, 3];

/// `road_picture_set` 0x69E650.
const ROADS: Set = Set::new(&ROAD_SHAPES);
/// `river_picture_set` 0x69E5D0.
const RIVERS: Set = Set::new(&RIVER_SHAPES);

/// A picture set as `road_river_picture_set_init` 0x4F9BE0 builds it: the pictures' shapes and,
/// per shape 0 to 8, the first picture of its last run and the count of all its pictures (one
/// pass; both tables hold each shape in one run).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Set {
    shapes: &'static [u8],
    /// (first, count) by shape.
    ranges: [(u32, u32); 9],
}

impl Set {
    // rule: RMG-RDR-014
    const fn new(shapes: &'static [u8]) -> Self {
        let mut ranges = [(0u32, 0u32); 9];
        let mut i = 0;
        let mut previous = usize::MAX;
        while i < shapes.len() {
            let shape = shapes[i] as usize;
            if shape != previous {
                ranges[shape].0 = i as u32;
                previous = shape;
            }
            ranges[shape].1 += 1;
            i += 1;
        }
        Self { shapes, ranges }
    }

    /// The stored picture's shape; none for a picture past the set (never written: the
    /// original reads its shape outside the table).
    fn shape_of(&self, picture: u8) -> Option<u8> {
        self.shapes.get(usize::from(picture)).copied()
    }
}

/// A cell's road or river as the views' slots 1 and 4 pass it: the type, the picture and two
/// flips (left-right, top-bottom).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    kind: i32,
    picture: u8,
    flips: [bool; 2],
}

/// Which of the cell's layers a painter draws, through which view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    /// Roads (step 14; `rmg_road_view_*` 0x532320 to 0x5324B0): the type in +0x24 bits 26-29,
    /// the picture in +0x28 bits 0-7, the flips in +0x28 bits 19 (left-right) and 20.
    Road,
    /// Rivers (step 15; `rmg_river_view_*` 0x5324E0 to 0x532860): the type in +0x24 bits 14-17,
    /// the picture in +0x24 bits 18-25, the flips in +0x28 bits 17 (left-right) and 18; bit 29
    /// with a type, and slot 1 marks the river's surroundings ([`Layer::write`]).
    River,
}

impl Layer {
    /// Slot 0 (`road_painter_picture_set` 0x55F320, `river_painter_picture_set` 0x55EDB0): the
    /// layer's set, whatever the type.
    const fn set(self) -> &'static Set {
        match self {
            Self::Road => &ROADS,
            Self::River => &RIVERS,
        }
    }

    /// Slot 5 (`rmg_road_view_get_type` 0x532480, `rmg_river_view_get_type` 0x532830): the
    /// type's 4 bits, signed.
    const fn kind(self, c: &Cell) -> i32 {
        let shift = match self {
            Self::Road => 2,
            Self::River => 14,
        };
        (c.tile << shift).cast_signed() >> 28
    }

    /// Slot 4 (`rmg_road_view_get` 0x532410, `rmg_river_view_get` 0x5327C0). The original
    /// reads the picture as a signed byte; every picture written is a set's, so below 128.
    const fn read(self, c: &Cell) -> Record {
        let (picture, lr) = match self {
            Self::Road => (c.tile_data as u8, 19),
            Self::River => ((c.tile >> 18) as u8, 17),
        };
        Record {
            kind: self.kind(c),
            picture,
            flips: [
                (c.tile_data >> lr) & 1 != 0,
                (c.tile_data >> (lr + 1)) & 1 != 0,
            ],
        }
    }

    /// Slot 2 (`rmg_road_view_set_type` 0x5323D0, `rmg_river_view_set_type` 0x532730): the type
    /// alone; a river's bit 29 = a type.
    fn write_kind(self, cells: &mut Cells, [x, y, z]: [i32; 3], kind: i32) {
        let bits = kind.cast_unsigned() & 0xF;
        let c = cells.clamped_mut(x, y, z);
        match self {
            Self::Road => c.tile = (c.tile & !(0xF << 26)) | (bits << 26),
            Self::River => {
                c.tile = (c.tile & !(0xF << 14)) | (bits << 14);
                c.tile_data = (c.tile_data & !RIVER) | (u32::from(kind != 0) << 29);
            }
        }
    }

    /// Slot 1 (`rmg_road_view_set` 0x532360, `rmg_river_view_set` 0x532520): the type, the
    /// picture and the flips; a river's bit 29 = a type and, with a type, bit 31 on the cell's
    /// 3 × 3 and bit 30 cleared on its 5 × 5's cells without a river type (both clipped to the
    /// level, the cell itself included).
    fn write(self, cells: &mut Cells, [x, y, z]: [i32; 3], r: Record) {
        let bits = r.kind.cast_unsigned() & 0xF;
        let [lr, tb] = r.flips.map(u32::from);
        let c = cells.clamped_mut(x, y, z);
        match self {
            Self::Road => {
                c.tile = (c.tile & !(0xF << 26)) | (bits << 26);
                c.tile_data = (c.tile_data & !((0x3 << 19) | 0xFF))
                    | u32::from(r.picture)
                    | (lr << 19)
                    | (tb << 20);
            }
            Self::River => {
                c.tile = (c.tile & !(0xFFF << 14)) | (((u32::from(r.picture) << 4) | bits) << 14);
                c.tile_data = (c.tile_data & !((0x3 << 17) | RIVER))
                    | (lr << 17)
                    | (tb << 18)
                    | (u32::from(r.kind != 0) << 29);
                if r.kind != 0 {
                    Self::mark(cells, [x, y, z]);
                }
            }
        }
    }

    /// The river view's marks around a river cell (slot 1's, [`Layer::write`]): bit 31 on its
    /// 3 × 3 and bit 30 cleared on its 5 × 5's cells without a river type, both clipped to the
    /// level, the cell itself included.
    fn mark(cells: &mut Cells, [x, y, z]: [i32; 3]) {
        let (width, height, _) = cells.size();
        for v in (y - 1).max(0)..(y + 2).min(height) {
            for u in (x - 1).max(0)..(x + 2).min(width) {
                cells.clamped_mut(u, v, z).tile_data |= RIVER_BAND;
            }
        }
        for v in (y - 2).max(0)..(y + 3).min(height) {
            for u in (x - 2).max(0)..(x + 3).min(width) {
                let c = cells.clamped_mut(u, v, z);
                if c.tile & (0xF << 14) == 0 {
                    c.tile_data &= !RIVER_END;
                }
            }
        }
    }
}

/// `road_river_shape_choose` 0x4F9CB0: a cell's shape and flips (left-right, top-bottom) from
/// which of its 8 neighbours (N, NE, …, NW) hold its type, for a set with pictures of shape 0
/// (`ends`) and of shape 5 (`diagonals`): all of N, E, S, W 8; N and S 6 with E, 6 flipped
/// left-right with W, else 2; E and W 7 with S, 7 flipped top-bottom with N, else 3; else the
/// first corner of E+S, E+N, W+S, W+N, with its flips: 5 with `diagonals` when the flipped NE or
/// SW neighbour holds the type, else 4; else with `ends` 1 for E or W (flipped left-right with
/// W), 0 otherwise (flipped top-bottom unless S); without them 3 for E or W, else 2.
// rule: RMG-RDR-013
const fn choose(same: &[bool; 8], ends: bool, diagonals: bool) -> (u8, [bool; 2]) {
    let [n, _, e, _, s, _, w, _] = *same;
    if n && e && s && w {
        return (8, [false; 2]);
    }
    if n && s {
        return if e {
            (6, [false; 2])
        } else if w {
            (6, [true, false])
        } else {
            (2, [false; 2])
        };
    }
    if e && w {
        return if s {
            (7, [false; 2])
        } else if n {
            (7, [false, true])
        } else {
            (3, [false; 2])
        };
    }
    let mut k = 0;
    while k < CORNERS.len() {
        let flips = CORNERS[k];
        let m = &MIRRORS[flips[0] as usize * 2 + flips[1] as usize];
        if same[m[E]] && same[m[S]] {
            let shape = if diagonals && (same[m[NE]] || same[m[SW]]) {
                5
            } else {
                4
            };
            return (shape, flips);
        }
        k += 1;
    }
    if ends {
        if e || w {
            (1, [w, false])
        } else {
            (0, [false, !s])
        }
    } else if e || w {
        (3, [false; 2])
    } else {
        (2, [false; 2])
    }
}

/// `road_river_stroke_to` 0x4FA2B0's line from `target` back toward `from`: the longer axis
/// stepped once per cell (x on a tie), the shorter by an error sum, a step of the shorter axis
/// visiting its corner cell too; `from` itself only when the error sum reaches the longer
/// length at the end (a diagonal run, or `from` itself).
// rule: RMG-RDR-010
fn line(from: [i32; 2], target: [i32; 2]) -> Vec<[i32; 2]> {
    let mut len = [0; 2];
    let mut step = [0; 2];
    for i in 0..2 {
        (len[i], step[i]) = if target[i] > from[i] {
            (target[i] - from[i], -1)
        } else {
            (from[i] - target[i], 1)
        };
    }
    let a = usize::from(len[0] < len[1]);
    let b = 1 - a;
    let mut cells = Vec::new();
    let mut at = target;
    let mut error = 0;
    for _ in 0..len[a] {
        cells.push(at);
        error += len[b];
        if error >= len[a] {
            at[b] += step[b];
            error -= len[a];
            cells.push(at);
        }
        at[a] += step[a];
    }
    if len[b] + error >= len[a] {
        cells.push(at);
    }
    cells
}

/// What the original's painter does not survive: never reached by the corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeFault {
    /// A point off the painter's level (step 15's flood run dry, survey §2.7.4, "The end
    /// test"): the original's visit reads and writes memory outside the cells, and its line, by
    /// unsigned comparisons, runs about 2³² cells through it. The stroke paints nothing more.
    OffMap {
        /// The point's column.
        x: i32,
        /// The point's row.
        y: i32,
    },
}

/// A road or river painter on one level of the generator's map, with its stroke
/// (`road_river_stroke_start` 0x4FA280: the type and the current point).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stroke {
    layer: Layer,
    z: i32,
    kind: i32,
    at: [i32; 2],
    /// `quirk.rmg.cosmetic` (RMG-QUIRK-21's third and seventh items): `road_river_rect_clear`'s
    /// right column one row short on the map's second-last row, and a river cell marked only
    /// with a picture written, as read; off, the whole column, and every river cell visited
    /// marked.
    cosmetic: bool,
    fault: Option<StrokeFault>,
}

impl Stroke {
    /// `road_painter_init` or `river_painter_init` (by `layer`) on level z with type `kind`
    /// (roads 1 to 3, rivers 1 to 4) at (x, y, z): the point visited
    /// ([`StrokeFault::OffMap`] off the level: nothing painted).
    // rule: RMG-RDR-010
    pub(crate) fn new<T: Trace>(
        cells: &mut Cells,
        stream: &mut Stream<'_, T>,
        layer: Layer,
        kind: u32,
        [x, y, z]: [i32; 3],
        cosmetic: bool,
    ) -> Self {
        let mut stroke = Self {
            layer,
            z,
            kind: kind.cast_signed(),
            at: [x, y],
            cosmetic,
            fault: None,
        };
        if cells.get(x, y, z).is_none() {
            stroke.fault = Some(StrokeFault::OffMap { x, y });
        } else {
            stroke.brush(cells, stream).visit([x, y]);
        }
        stroke
    }

    /// `road_river_stroke_to(target)`: the cells of [`line`] from the current point to
    /// `target` visited in its order; `target` becomes the current point. A one-cell orthogonal
    /// step visits `target` alone. After a fault, or with `target` off the level
    /// ([`StrokeFault::OffMap`]), nothing.
    // rule: RMG-RDR-010
    pub(crate) fn to<T: Trace>(
        &mut self,
        cells: &mut Cells,
        stream: &mut Stream<'_, T>,
        target: [i32; 2],
    ) {
        if self.fault.is_some() {
            return;
        }
        let [x, y] = target;
        if cells.get(x, y, self.z).is_none() {
            self.fault = Some(StrokeFault::OffMap { x, y });
            return;
        }
        let mut brush = self.brush(cells, stream);
        for at in line(self.at, target) {
            brush.visit(at);
        }
        self.at = target;
    }

    /// The first fault met in the stroke's life.
    pub(crate) const fn fault(&self) -> Option<StrokeFault> {
        self.fault
    }

    fn brush<'a, 't, T: Trace>(
        &self,
        cells: &'a mut Cells,
        stream: &'a mut Stream<'t, T>,
    ) -> Brush<'a, 't, T> {
        let (width, height, _) = cells.size();
        Brush {
            cells,
            stream,
            layer: self.layer,
            z: self.z,
            kind: self.kind,
            width,
            height,
            cosmetic: self.cosmetic,
        }
    }
}

/// The painter at work on the map: its points on the level (the stroke's guards).
struct Brush<'a, 't, T: Trace> {
    cells: &'a mut Cells,
    stream: &'a mut Stream<'t, T>,
    layer: Layer,
    z: i32,
    kind: i32,
    width: i32,
    height: i32,
    cosmetic: bool,
}

impl<T: Trace> Brush<'_, '_, T> {
    fn cell(&self, [x, y]: [i32; 2]) -> &Cell {
        self.cells.clamped(x, y, self.z)
    }

    /// Per neighbour in the ring's order: on the level and of type `kind` (`neighbours_on_map`
    /// 0x5BC910's flags, the same as the bounds on a map of 2 × 2 or more).
    fn same(&self, [x, y]: [i32; 2], kind: i32) -> [bool; 8] {
        let layer = self.layer;
        RING.map(|[dx, dy]| {
            (self.cells.get(x + dx, y + dy, self.z)).is_some_and(|c| layer.kind(c) == kind)
        })
    }

    /// `road_river_stroke_visit` 0x4FA3C0: nothing when the cell holds the stroke's type or its
    /// land is water or rock (the painter's slot 3, `road_river_painter_blocked` 0x55EE00); a
    /// cell of another type cleared first ([`Brush::clear`]); the type set (slot 2), the cell
    /// fitted, then each neighbour holding the type fitted again, in the ring's order.
    // rule: RMG-RDR-011
    fn visit(&mut self, at: [i32; 2]) {
        let cell = self.cell(at);
        let here = self.layer.kind(cell);
        let land = cell.land();
        if here == self.kind || land == u32::from(WATER) || land == u32::from(ROCK) {
            return;
        }
        if here != 0 {
            self.clear(at);
        }
        let [x, y] = at;
        self.layer.write_kind(self.cells, [x, y, self.z], self.kind);
        // As read (`cosmetic`) only slot 1 marks, so a cell whose stored picture already fits
        // gets no marks of its own; off, every river cell visited is marked (RMG-QUIRK-21's
        // seventh item, E14 decision 30).
        if self.layer == Layer::River && !self.cosmetic {
            Layer::mark(self.cells, [x, y, self.z]);
        }
        self.fit(at);
        let same = self.same(at, self.kind);
        for (k, [dx, dy]) in RING.iter().enumerate() {
            if same[k] {
                self.fit([x + dx, y + dy]);
            }
        }
    }

    /// `road_river_rect_clear` 0x4FA080 for the visit's one cell: type 0, picture 0, no flips
    /// (slot 1); then the cells around it of a type fitted again: the column left from the row
    /// above to the row below, the column right the same but, as read (`cosmetic`), without its
    /// row below when the cell lies on the second-last row (its bound the height − 1:
    /// RMG-QUIRK-21's third item), the cell above, the cell below (each on the level).
    // rule: RMG-RDR-011
    fn clear(&mut self, [x, y]: [i32; 2]) {
        let none = Record {
            kind: 0,
            picture: 0,
            flips: [false; 2],
        };
        self.layer.write(self.cells, [x, y, self.z], none);
        if x > 0 {
            self.refit_column(x - 1, y, self.height);
        }
        if x + 1 < self.width {
            let bound = if self.cosmetic {
                self.height - 1
            } else {
                self.height
            };
            self.refit_column(x + 1, y, bound);
        }
        if y > 0 {
            self.refit([x, y - 1]);
        }
        if y + 1 < self.height {
            self.refit([x, y + 1]);
        }
    }

    /// Column `u` from the row above `y` (on the level) to the row below it while that is
    /// below `bound`.
    fn refit_column(&mut self, u: i32, y: i32, bound: i32) {
        let end = if y + 1 < bound { y + 2 } else { y + 1 };
        for v in (y - 1).max(0)..end {
            self.refit([u, v]);
        }
    }

    /// A cell fitted again when it holds a type.
    fn refit(&mut self, at: [i32; 2]) {
        if self.layer.kind(self.cell(at)) != 0 {
            self.fit(at);
        }
    }

    /// `road_river_picture_draw` 0x4F9F00: the shape and flips its neighbours of its own type
    /// give ([`choose`]); kept when its stored picture has that shape and those flips (a cell
    /// never drawn holds picture 0, of shape 4 in both sets, unflipped); else `rand() %` the
    /// shape's count plus its first (0x4FA00F), written with the flips (slot 1).
    // rule: RMG-RDR-012
    fn fit(&mut self, at: [i32; 2]) {
        let set = self.layer.set();
        let mut record = self.layer.read(self.cell(at));
        let same = self.same(at, record.kind);
        let ends = set.ranges[0].1 > 0;
        let diagonals = set.ranges[5].1 > 0;
        let (shape, flips) = choose(&same, ends, diagonals);
        if set.shape_of(record.picture) == Some(shape) && record.flips == flips {
            return;
        }
        // Every shape the choice gives has pictures in its set (RMG-RDR-014's test).
        let (first, count) = set.ranges[usize::from(shape)];
        let value = self.stream.draw(SITE_ROAD_RIVER_PICTURE);
        record.picture = (value % count.max(1) + first) as u8;
        record.flips = flips;
        let [x, y] = at;
        self.layer.write(self.cells, [x, y, self.z], record);
    }
}

#[cfg(test)]
mod tests;
