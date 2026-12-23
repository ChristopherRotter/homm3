//! Step 15, the rivers (`rmg_rivers_lay` 0x549870; survey `docs/rules/surveys/E14-generator.md`
//! §2.5, "Step 15, rivers", §2.7.4, "The river strokes", §3.2.12, RMG-RDR-005 to -009; E14
//! T6d1): the sources marked (bit 29: `rmg_river_sources_mark` 0x5497A0, [`sources`]), the ends
//! (bit 30: the delta sites and the map's border, `rmg_river_mouths_mark` 0x548C70, [`mouths`]),
//! then per Water Wheel in placing order a course up to a source (`rmg_river_to_source`
//! 0x548500) and one down to an end (`rmg_river_to_mouth` 0x548DF0): a flood from the course's
//! start drawing each step's cost ([`flood`]), then the river painted back from the end it
//! found through the game's river painter ([`paint`], [`crate::strokes`]), a lower course's
//! delta placed on the way.

use alloc::collections::BinaryHeap;
use core::cmp::Reverse;

use crate::cells::{Cell, Cells, ENTRANCE};
use crate::generate::{GenerateError, Stream, Trace};
use crate::objects::{NEIGHBOURS, Objects};
use crate::painter::{ROCK, WATER};
use crate::strokes::{Layer, RIVER, RIVER_BAND, RIVER_END, Stroke, StrokeFault};

/// The call site of the upper course's step cost (`rmg_river_to_source`,
/// `rmg_river_source_cost_draw`): `(rand() & 31) + 1`, per neighbour examined.
pub const SITE_RIVER_SOURCE_COST: u32 = 0x0054_876F;
/// The call site of the lower course's step cost (`rmg_river_to_mouth`,
/// `rmg_river_mouth_cost_draw`): the same.
pub const SITE_RIVER_MOUTH_COST: u32 = 0x0054_9153;

/// The sources' classes: a lake, a mountain, and a mine of subclass 5 (the Gem Pond).
const LAKE: u32 = 126;
const MOUNTAIN: u32 = 134;
const MINE: u32 = 53;
const GEM_POND: u32 = 5;
/// The Water Wheel's class (T1a1 read it as a shipyard).
const WATER_WHEEL: u32 = 109;
/// The river delta's class (its prototypes' class group, +0x928).
pub(crate) const DELTA: usize = 143;
/// Snow, the land of an icy river.
const SNOW: u32 = 3;

/// +0x24 bits 26-29: a road (any type).
const ROAD: u32 = 0xF << 26;
/// +0x28 bits 8-11: a delta site's direction (bit 8 + k, k by [`direction`]).
const DELTA_SITE: u32 = 0xF << 8;

/// Every cell's cost before a flood (+0x1C bits 0-15).
const UNREACHED: u32 = 32_000;
/// A step into a cell with a road costs this more.
const ROAD_COST: u32 = 30;

/// `rmg_neighbours`' orthogonal entries in the floods' order: E, S, W, N.
const ORTHOGONAL: [usize; 4] = [0, 2, 4, 6];

/// `rmg_river_delta_offsets` 0x69CE28 (set on first use): the delta object's anchor from the end,
/// by the end's direction bit k (8 + k: toward W, N, E, S of the water). Code, not data: the
/// executable's table.
const DELTA_OFFSETS: [[i32; 2]; 4] = [[4, 1], [1, 4], [-2, 1], [1, -2]];
/// `rmg_river_delta_choice_clear` 0x6409A0: which of the delta prototypes allowed on the end's
/// land a clear river takes, by k.
const DELTA_CLEAR: [usize; 4] = [2, 0, 3, 1];
/// `rmg_river_delta_choice_icy` 0x6409B0: the same for an icy river.
const DELTA_ICY: [usize; 4] = [7, 5, 4, 6];

/// RMG-QUIRK-2's oracle model (`faithful`; E14 T6d1): the cell past the generator's cells as
/// `rmg_river_delta_site_mark` reads it, its +0x24 and +0x28: land 0, no entrance (not water,
/// so refused as a cell across the water and accepted as one beyond it or inland). The phase
/// oracle logs the 0x30 bytes past the cell array at step 15's first call (`rmg1.memory`'s
/// `past` line, `clients/capture/xdd.c` section 10): zero on the corpus's 10 L and XL cases, a
/// heap header's bytes from +0xC to +0x1F on the 15 S and M ones, +0x24 and +0x28 zero in all 25.
pub(crate) const PAST: [u32; 2] = [0, 0];

/// What step 15 reads besides the map and the objects.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RiverInput {
    /// `quirk.rmg.delta_bound` (RMG-QUIRK-2, on in `faithful`): the delta sites' x bounded by
    /// `x > width`, so x = width reads the next row's first cell (the next level's at a level's
    /// last row, [`PAST`] at the map's last); off, `x >= width` refuses it.
    pub delta_bound: bool,
    /// `quirk.rmg.cosmetic`: RMG-QUIRK-21's third item (the river painter's, [`Stroke`]) and
    /// fourth (as read, the courses test no object; off, a course refuses a cell holding an
    /// object unless it carries the course's target bit).
    pub cosmetic: bool,
    /// On an objective map: a course that cannot be finished is left out and the map goes on. The
    /// original's run ends there ([`RiverFault`]).
    pub leaves_out: bool,
}

impl RiverInput {
    /// What a course that meets `fault` before anything of it is painted ends in.
    // rule: RMG-RDR-015
    const fn unpainted(&self, fault: RiverFault) -> Result<(), RiverFault> {
        if self.leaves_out { Ok(()) } else { Err(fault) }
    }
}

/// What step 15 meets that the original does not survive: never reached by the corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiverFault {
    /// A point off the map: a Water Wheel's entrance or a lower course's seed (the original sets
    /// the cell its index names to cost 0, and a river through it strokes to the point: about
    /// 2³² cells through memory), or the cell before a flood run dry's end (its previous cell
    /// (-1, -1, -1): the original reads, for a lower course writes, the cell before the cell
    /// array and strokes to (-1, -1)).
    Outside {
        /// The point.
        at: [i32; 3],
    },
    /// A river painter's fault: a flood run dry whose last neighbour lay off the map, or a
    /// delta's stroke toward the water off the map (the original's line runs about 2³² cells
    /// through memory).
    Stroke(StrokeFault),
}

/// Step 15 (`rmg_rivers_lay` 0x549870): the sources ([`sources`]), the ends ([`mouths`]), then
/// for each placed object of class 109 (a Water Wheel) in placing order, its entrance (its
/// position less the template's +0x2C, +0x30) taken: the upper course from the entrance
/// ([`upper`]), the lower course from the cells two left of it, above that and right of that
/// ([`lower`]). Progress (+1000 per mark and per wheel) draws nothing. The objects placed here
/// (the deltas) are after every Water Wheel.
///
/// # Errors
///
/// [`GenerateError::Rivers`] at the first fault ([`RiverFault`]); [`GenerateError::Objects`]
/// for a delta's placing fault, at the step's end.
// rule: RMG-RDR-005, RMG-RDR-006, RMG-RDR-007
pub(crate) fn rivers<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RiverInput,
    objects: &mut Objects,
    cells: &mut Cells,
) -> Result<(), GenerateError> {
    sources(cells, objects);
    mouths(cells, input.delta_bound);
    let mut k = 0;
    while let Some(&o) = objects.placed().get(k) {
        k += 1;
        if o.class != WATER_WHEEL {
            continue;
        }
        let [dx, dy] = objects.prototypes()[o.prototype].shape.entrance;
        let [x, y, z] = o.position;
        let (ex, ey) = (x - dx, y - dy);
        let painted = upper(stream, input, objects, cells, [ex, ey, z]).and_then(|()| {
            lower(
                stream,
                input,
                objects,
                cells,
                [[ex - 2, ey, z], [ex - 2, ey - 1, z], [ex - 1, ey - 1, z]],
            )
        });
        painted.map_err(GenerateError::Rivers)?;
    }
    objects.take_fault().map_or(Ok(()), |fault| {
        Err(GenerateError::Objects { step: 15, fault })
    })
}

/// `rmg_river_sources_mark` 0x5497A0: +0x28 bit 29 on one cell of every placed lake (126),
/// mountain (134) and Gem Pond (53, subclass 5), in placing order: its entrance (position less
/// +0x2C, +0x30) when its template has one (+0x29), else the cell half its footprint (+0x34,
/// +0x38, halved) up and left of its position; nothing off the map's columns or rows (its level
/// unchecked: an object's own).
// rule: RMG-RDR-005
fn sources(cells: &mut Cells, objects: &Objects) {
    for o in objects.placed() {
        if !(o.class == LAKE || o.class == MOUNTAIN || (o.class == MINE && o.subclass == GEM_POND))
        {
            continue;
        }
        let shape = &objects.prototypes()[o.prototype].shape;
        let [dx, dy] = if shape.has_entrance {
            shape.entrance
        } else {
            [shape.width / 2, shape.height / 2]
        };
        let [x, y, z] = o.position;
        if let Some(c) = cells.get_mut(x - dx, y - dy, z) {
            c.tile_data |= RIVER;
        }
    }
}

/// `rmg_river_mouths_mark` 0x548C70: per water cell, level by level and row by row, a delta site
/// tested toward E, S, W and N ([`site`]); then +0x28 bit 30 on every cell of each level's
/// border.
// rule: RMG-RDR-006
fn mouths(cells: &mut Cells, delta_bound: bool) {
    let (w, h, levels) = cells.size();
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                if cells.clamped(x, y, z).land() == u32::from(WATER) {
                    for d in ORTHOGONAL {
                        site(cells, [x, y, z], d, delta_bound);
                    }
                }
            }
        }
    }
    for z in 0..levels {
        for y in 0..h {
            cells.clamped_mut(0, y, z).tile_data |= RIVER_END;
            cells.clamped_mut(w - 1, y, z).tile_data |= RIVER_END;
        }
        for x in 0..w {
            cells.clamped_mut(x, 0, z).tile_data |= RIVER_END;
            cells.clamped_mut(x, h - 1, z).tile_data |= RIVER_END;
        }
    }
}

/// The direction bit k (+0x28 bit 8 + k) of `rmg_neighbours`' entry `d`: `((d - 4) >> 1) & 3`,
/// so E 2, S 3, W 0, N 1.
const fn direction(d: usize) -> u32 {
    ((d as i32 - 4) >> 1).cast_unsigned() & 3
}

/// The index `rmg_river_delta_site_mark` computes for (x, y) on level z, `(h z + y) w + x`, when
/// its bounds pass: y in 0 to h − 1, x from 0 to w as read (`delta_bound`, RMG-QUIRK-2: x = w
/// the next row's first cell, the next level's at a level's last row, the cell array's length
/// at the map's last cell), to w − 1 fixed.
fn site_index(cells: &Cells, [x, y, z]: [i32; 3], delta_bound: bool) -> Option<usize> {
    let (w, h, _) = cells.size();
    let columns = if delta_bound { w + 1 } else { w };
    ((0..columns).contains(&x) && (0..h).contains(&y))
        .then(|| ((h * z + y) * w + x).cast_unsigned() as usize)
}

/// The +0x24 and +0x28 of the cell of index `i`: past the cell array, [`PAST`] (RMG-QUIRK-2's
/// oracle model).
fn site_words(cells: &Cells, i: usize) -> [u32; 2] {
    cells.cells().get(i).map_or(PAST, |c| [c.tile, c.tile_data])
}

/// `rmg_river_delta_site_mark` 0x548A40 for the water cell at `at` and `rmg_neighbours`' entry
/// `d` (E, S, W or N): the three cells across it (from `at` + step d + 2 by step d − 2: `at`
/// and its two sides) water; the three beyond them (from `at` + step d + 1 by step d − 2) land
/// without an entrance (+0x28 bit 22); the four from `at` + step d onward in d land without an
/// entrance: the fourth gets bit 30 and bit 8 + [`direction`]`(d)`. Each cell is read by
/// [`site_index`], a cell off its bounds refusing.
// rule: RMG-RDR-006
fn site(cells: &mut Cells, [x, y, z]: [i32; 3], d: usize, delta_bound: bool) {
    let step = |k: usize| NEIGHBOURS[k & 7];
    let land = |words: [u32; 2]| words[0] & 0x3F != u32::from(WATER) && words[1] & ENTRANCE == 0;
    let [bx, by] = step(d + 6);
    let [sx, sy] = step(d + 2);
    for i in 0..3 {
        let p = [x + sx + i * bx, y + sy + i * by, z];
        match site_index(cells, p, delta_bound) {
            Some(n) if site_words(cells, n)[0] & 0x3F == u32::from(WATER) => {}
            _ => return,
        }
    }
    let [qx, qy] = step(d + 1);
    for i in 0..3 {
        let q = [x + qx + i * bx, y + qy + i * by, z];
        match site_index(cells, q, delta_bound) {
            Some(n) if land(site_words(cells, n)) => {}
            _ => return,
        }
    }
    let [dx, dy] = step(d);
    let mut last = 0;
    for i in 1..=4 {
        match site_index(cells, [x + i * dx, y + i * dy, z], delta_bound) {
            Some(n) if land(site_words(cells, n)) => last = n,
            _ => return,
        }
    }
    // Never past the array: x = w only toward E, whose cell across the water below needs y + 1
    // below h, so the fourth is the next row's first cell at most.
    let last = last.min(cells.cells().len().saturating_sub(1));
    cells.cells_mut()[last].tile_data |= RIVER_END | (1 << (8 + direction(d)));
}

/// Which course a flood lays: its draw site, its target bit and its refusals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Course {
    /// Up to a source (`rmg_river_to_source`): target bit 29.
    Upper,
    /// Down to an end (`rmg_river_to_mouth`): target bit 30, a cell beside a river (bit 31)
    /// refused, a delta site refused when entered along its direction.
    Lower,
}

impl Course {
    const fn site(self) -> u32 {
        match self {
            Self::Upper => SITE_RIVER_SOURCE_COST,
            Self::Lower => SITE_RIVER_MOUTH_COST,
        }
    }

    const fn target(self) -> u32 {
        match self {
            Self::Upper => RIVER,
            Self::Lower => RIVER_END,
        }
    }
}

/// Where a flood ended: the last cell it examined (by its index; a found end, else the last
/// on-map neighbour of the last cell taken) and the last neighbour point it computed (the same
/// cell, or a point off the map past it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct End {
    last: usize,
    point: [i32; 3],
}

/// The flood of `rmg_river_to_source` 0x548500 and `rmg_river_to_mouth` 0x548DF0 from the
/// cells of index `starts` (one, or a lower course's three seeds), on the map:
///
/// Every cell reset (+0x1C bits 0-15 32 000, bits 16-31 kept; +0x10 to +0x18 -1), each start's
/// cost 0. The queue is a vector kept sorted from the highest cost, a new entry put before its
/// equals and the last taken (least cost first, ties first in, first out); the seeds are
/// appended after the first, so they are taken last first. Here a heap on (cost, order queued)
/// gives that order. A cell is queued again whenever its cost falls and **every entry taken is
/// expanded** (draws included) at the cell's current cost. Its neighbours E, S, W, N: each off
/// the map skipped; else examined (the last examined kept): refused on water (8) or rock (9),
/// for the lower course beside a river (bit 31), of the other snowness than `snow` (snow, 3),
/// and with `cosmetic` off holding an object unless it carries the target bit (RMG-QUIRK-21's
/// fourth item); else a step drawn, `(rand() & 31) + 1` (0x54876F, 0x549153), + 30 into a road
/// cell (+0x24 bits 26-29); not below its cost (unsigned): nothing more; for the lower course
/// a delta site entered along its direction (bit 8 + [`direction`] of the step) refused; else
/// the cost written (bits 16-31 kept), the taken cell its previous, the cell queued, and when it
/// carries the course's target bit the flood ends there.
// rule: RMG-RDR-008, RMG-RDR-009
fn flood<T: Trace>(
    stream: &mut Stream<'_, T>,
    cells: &mut Cells,
    starts: &[usize],
    course: Course,
    snow: bool,
    cosmetic: bool,
) -> End {
    let (w, h, _) = cells.size();
    let (side, area) = (w.cast_unsigned() as usize, (w * h).cast_unsigned() as usize);
    for c in cells.cells_mut() {
        c.movement = (c.movement & 0xFFFF_0000) | UNREACHED;
        c.previous = [-1; 3];
    }
    let mut queue = BinaryHeap::new();
    let mut order = 0u32;
    // The seeds after the first are appended behind it: taken last first.
    for &i in starts.iter().rev() {
        cells.cells_mut()[i].movement &= 0xFFFF_0000;
        queue.push(Reverse((0, order, i)));
        order += 1;
    }
    let (site, target) = (course.site(), course.target());
    let mut end = End {
        last: starts[starts.len() - 1],
        point: [-1; 3],
    };
    while let Some(Reverse((_, _, i))) = queue.pop() {
        end.last = i;
        let cost = cells.cells()[i].near_cost();
        let at = [
            (i % side) as i32,
            (i % area / side) as i32,
            (i / area) as i32,
        ];
        for k in ORTHOGONAL {
            let [dx, dy] = NEIGHBOURS[k];
            end.point = [at[0] + dx, at[1] + dy, at[2]];
            let [u, v, z] = end.point;
            let Some(n) = cells.index(u, v, z) else {
                continue;
            };
            end.last = n;
            let c = cells.cells()[n];
            let land = c.land();
            if land == u32::from(WATER)
                || land == u32::from(ROCK)
                || (course == Course::Lower && c.tile_data & RIVER_BAND != 0)
                || (land == SNOW) != snow
                || (!cosmetic && c.tile_data & target == 0 && !cells.objects_of(n).is_empty())
            {
                continue;
            }
            let mut next = cost + (stream.draw(site) & 31) + 1;
            if c.tile & ROAD != 0 {
                next += ROAD_COST;
            }
            if next >= c.near_cost()
                || (course == Course::Lower && (c.tile_data >> 8) & (1 << direction(k)) != 0)
            {
                continue;
            }
            let cell = &mut cells.cells_mut()[n];
            cell.movement = (cell.movement & 0xFFFF_0000) | next;
            cell.previous = at;
            queue.push(Reverse((next, order, n)));
            order += 1;
            if c.tile_data & target != 0 {
                return end;
            }
        }
    }
    end
}

/// `rmg_river_to_source` 0x548500 from the cell at `start` (a Water Wheel's entrance): a clear
/// river (1), icy (2) when the start's land is snow; [`flood`], then [`paint`].
// rule: RMG-RDR-007, RMG-RDR-008
fn upper<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RiverInput,
    objects: &mut Objects,
    cells: &mut Cells,
    start: [i32; 3],
) -> Result<(), RiverFault> {
    let [x, y, z] = start;
    let Some(i) = cells.index(x, y, z) else {
        return input.unpainted(RiverFault::Outside { at: start });
    };
    let snow = cells.cells()[i].land() == SNOW;
    let end = flood(stream, cells, &[i], Course::Upper, snow, input.cosmetic);
    paint(stream, input, objects, cells, Course::Upper, snow, end)
}

/// `rmg_river_to_mouth` 0x548DF0 from the three `seeds` (each on the map, unchecked in the
/// original): the type from the first seed's land, [`flood`], then [`paint`].
// rule: RMG-RDR-007, RMG-RDR-009
fn lower<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RiverInput,
    objects: &mut Objects,
    cells: &mut Cells,
    seeds: [[i32; 3]; 3],
) -> Result<(), RiverFault> {
    let mut starts = [0; 3];
    for (s, at) in starts.iter_mut().zip(seeds) {
        let [x, y, z] = at;
        let Some(i) = cells.index(x, y, z) else {
            return input.unpainted(RiverFault::Outside { at });
        };
        *s = i;
    }
    let snow = cells.cells()[starts[0]].land() == SNOW;
    let end = flood(stream, cells, &starts, Course::Lower, snow, input.cosmetic);
    paint(stream, input, objects, cells, Course::Lower, snow, end)
}

/// The end test (0x54887A, 0x5492A7) and the river painted back (survey §2.7.4, "The river
/// strokes"): nothing unless the last cell the flood examined carries the course's target bit
/// (the end found, or a flood run dry whose last examined cell has it: refused, or a start).
/// Then one river painter of the end's level (RMG-RDR-010) of type 2 with `snow`, else 1, made
/// at the last neighbour point computed (off the map: [`RiverFault::Stroke`]), which visits it;
/// for the lower course with a delta site's direction at the end (bits 8-11, k the lowest), the
/// delta ([`delta`]); then from the end, while the current cell's cost is not 0, its previous
/// cell (off the map: [`RiverFault::Outside`]) given bit 30 for the lower course and stroked to,
/// one orthogonal step each. On an objective map nothing either where a fault waits ([`finishes`]).
// rule: RMG-RDR-008, RMG-RDR-009, RMG-RDR-015
fn paint<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RiverInput,
    objects: &mut Objects,
    cells: &mut Cells,
    course: Course,
    snow: bool,
    end: End,
) -> Result<(), RiverFault> {
    let at = cells.cells()[end.last];
    if at.tile_data & course.target() == 0 || (input.leaves_out && !finishes(cells, course, end)) {
        return Ok(());
    }
    let kind = if snow { 2 } else { 1 };
    let mut stroke = Stroke::new(cells, stream, Layer::River, kind, end.point, input.cosmetic);
    if let Some(f) = stroke.fault() {
        return Err(RiverFault::Stroke(f));
    }
    // The point is the last cell examined, on the map.
    if course == Course::Lower
        && at.tile_data & DELTA_SITE != 0
        && !delta(stream, objects, cells, &mut stroke, snow, end.point)?
    {
        return Ok(());
    }
    let mut i = end.last;
    while cells.cells()[i].near_cost() != 0 {
        let [x, y, z] = cells.cells()[i].previous;
        let p = cells
            .index(x, y, z)
            .ok_or(RiverFault::Outside { at: [x, y, z] })?;
        if course == Course::Lower {
            cells.cells_mut()[p].tile_data |= RIVER_END;
        }
        // On the painter's level: a flood stays on its start's.
        stroke.to(cells, stream, [x, y]);
        i = p;
    }
    Ok(())
}

/// Whether [`paint`] gets from `end` back to a start: its point lies on the map, the flood entered
/// the end or started there (every cell entered leads back to a start), and a delta's water, which is
/// stroked to, lies on the map too.
// rule: RMG-RDR-015
fn finishes(cells: &Cells, course: Course, end: End) -> bool {
    let [x, y, z] = end.point;
    let at = &cells.cells()[end.last];
    let entered = at.near_cost() == 0 || at.previous != [-1; 3];
    let delta = course == Course::Lower && at.tile_data & DELTA_SITE != 0;
    let [dx, dy] = if delta {
        NEIGHBOURS[2 * site_direction(at)]
    } else {
        [0, 0]
    };
    entered
        && [[x, y], [x + dx, y + dy]]
            .iter()
            .all(|&[x, y]| cells.index(x, y, z).is_some())
}

/// The direction k of a delta site: the lowest of its bits 8 + k.
const fn site_direction(cell: &Cell) -> usize {
    ((cell.tile_data & DELTA_SITE) >> 8).trailing_zeros() as usize
}

/// A lower course's delta at the end `at` (on the map), from its direction bits (+0x28 bits
/// 8-11, k the lowest set): the n-th (n by k, [`DELTA_ICY`] with `snow`, else [`DELTA_CLEAR`])
/// of class group 143's prototypes whose template allows the end's land (+0x18); none: false,
/// the painter dropped (only the end painted; never with SoD's table, whose 8 deltas stand on
/// every land). Else an object of it created (its use count raised) and placed through the
/// generator's slot 1 ([`Objects::add`]) at `at` + [`DELTA_OFFSETS`]`[k]`; a stroke to the end's
/// neighbour `rmg_neighbours[2k]` (toward the water: off the map, [`RiverFault::Stroke`]), that
/// cell given bit 30, a stroke back to the end (already of the type: nothing); true.
// rule: RMG-RDR-009
fn delta<T: Trace>(
    stream: &mut Stream<'_, T>,
    objects: &mut Objects,
    cells: &mut Cells,
    stroke: &mut Stroke,
    snow: bool,
    at: [i32; 3],
) -> Result<bool, RiverFault> {
    let [x, y, z] = at;
    let end = *cells.clamped(x, y, z);
    let k = site_direction(&end);
    let n = if snow { DELTA_ICY[k] } else { DELTA_CLEAR[k] };
    let land = end.land();
    let chosen = (objects.group(DELTA).iter().copied())
        .filter(|&p| objects.prototypes()[p].shape.on_terrain(land))
        .nth(n);
    let Some(p) = chosen else {
        return Ok(false);
    };
    objects.created(p);
    let [ox, oy] = DELTA_OFFSETS[k];
    objects.add(cells, p, [x + ox, y + oy, z]);
    let [dx, dy] = NEIGHBOURS[2 * k];
    stroke.to(cells, stream, [x + dx, y + dy]);
    if let Some(f) = stroke.fault() {
        return Err(RiverFault::Stroke(f));
    }
    // On the level: the stroke reached it.
    cells.clamped_mut(x + dx, y + dy, z).tile_data |= RIVER_END;
    stroke.to(cells, stream, [x, y]);
    Ok(true)
}

#[cfg(test)]
mod tests;
