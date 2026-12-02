//! Step 14, the roads (`rmg_roads_lay` 0x548290; survey `docs/rules/surveys/E14-generator.md`
//! §2.5, "Step 14, roads", §3.2.12, RMG-RDR-001 to -004; E14 T6c): the road type drawn, then
//! every pair of road targets (+0x14B0: the towns' entrances of steps 4 and 5, then the
//! shipyards' of step 6) joined: a least-cost flood over the whole map from the earlier one
//! (`rmg_road_cost_flood` 0x547880, [`Flood`]) and a walk back from the later one
//! (`rmg_road_trace` 0x548040, [`trace`]) through the game's road painter ([`crate::strokes`]).
//!
//! The monoliths' lists (+0x14C0, +0x14D0; [`crate::plan::Connected`]) hold indices among the
//! placed objects, taken at step 6 and read here. Step 10 is the only step that takes a placed
//! object out again ([`Objects::remove`]: a failed hook's tent or quest artifact, placed by step
//! 10 itself, so after every monolith), and a removal renumbers the later indices only: the
//! lists' indices still name their monoliths, no renumbering needed (E14 T6c).

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::cells::{Cell, Cells, ENTRANCE, FREE};
use crate::generate::{GenerateError, Stream, Trace};
use crate::objects::{NEIGHBOURS, Object, Objects};
use crate::painter::{ROCK, WATER};
use crate::strokes::{Layer, Stroke, StrokeFault};

/// The call site of the road type's draw (`rmg_roads_lay`, `rmg_road_type_draw`): `rand() % 3 +
/// 1`, once per run.
pub const SITE_ROAD_TYPE: u32 = 0x0054_829B;

/// +0x24 bits 26-29: the road type (0 none).
const ROAD: u32 = 0xF << 26;

/// The one-way monoliths' classes, entrances and exits (+0x14C0's).
const ONE_WAY: [u32; 2] = [43, 44];
/// The two-way monoliths' class (+0x14D0's).
const TWO_WAY: u32 = 45;
/// The subterranean gates' class.
const GATE: u32 = 103;
/// No object's class: what a one-way exit leads to with RMG-QUIRK-17 off.
const NO_CLASS: u32 = u32::MAX;

/// A monolith's step to another of its list and subclass.
const MONOLITH_COST: u32 = 50;
/// A subterranean gate's step to the other level.
const GATE_COST: u32 = 1;

/// Every cell's cost before a flood (+0x1C bits 0-15).
const UNREACHED: u32 = 32_000;
/// A later target of a higher cost gets no road.
const FARTHEST: u32 = 30_000;

/// What step 14 reads besides the map and the objects.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RoadInput<'a> {
    /// The road targets (+0x14B0) in order.
    pub targets: &'a [[i32; 3]],
    /// The one-way monoliths (+0x14C0), by their index among the placed objects.
    pub one_way: &'a [usize],
    /// The two-way monoliths (+0x14D0), likewise.
    pub two_way: &'a [usize],
    /// `quirk.rmg.cosmetic` (RMG-QUIRK-21's third item, the road painter's).
    pub cosmetic: bool,
    /// `quirk.rmg.roads_one_way_monoliths` (RMG-QUIRK-17): a one-way monolith leads both ways,
    /// a jump lands on the far monolith's position and the walk back paints across a straight
    /// one (on); or a one-way entrance leads to its exits only, an exit nowhere, a jump lands on
    /// the far monolith's entrance and ends the painter (off).
    pub one_way_monoliths: bool,
}

/// What step 14 meets that the original does not survive: never reached by the corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadFault {
    /// No road target (no town and no shipyard placed): the original reads the first of none,
    /// through the empty vector's null pointer.
    NoTarget,
    /// A point off the map: a road target, a monolith's position or the cell a subterranean
    /// gate leads to on a map of one level. The original reads and writes outside its cells.
    Outside {
        /// The point.
        at: [i32; 3],
    },
    /// A road painter's fault: a stroke to a point off its level (never on a walk the flood
    /// laid).
    Stroke(StrokeFault),
}

/// Step 14 (`rmg_roads_lay` 0x548290): the road type `rand() % 3 + 1` (0x54829B: 1 dirt, 2
/// gravel, 3 cobblestone), then for each road target i but the last, in order, every cell's
/// flood reset and the flood run from it ([`Flood::run`]); per later target j whose cost is at
/// most 30 000 ([`FARTHEST`]), a road walked back from j ([`trace`]); when it painted and j is
/// not the last target, the flood from i runs again, so the later roads follow it (cost 2).
/// Progress (+1000 per re-flood and per i) draws nothing.
///
/// # Errors
///
/// [`GenerateError::Roads`]: no target, a target off the map (both after the draw), or the
/// first fault the floods and walks met, at the step's end ([`RoadFault`]).
// rule: RMG-RDR-001, RMG-RDR-002, RMG-RDR-004
pub(crate) fn roads<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RoadInput<'_>,
    objects: &Objects,
    cells: &mut Cells,
) -> Result<(), GenerateError> {
    // `rand()` is at most 0x7FFF: the signed remainder is the unsigned one.
    let kind = stream.draw(SITE_ROAD_TYPE) % 3 + 1;
    lay(stream, input, objects, cells, kind).map_err(GenerateError::Roads)
}

/// The roads of type `kind` between the targets ([`roads`]).
fn lay<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &RoadInput<'_>,
    objects: &Objects,
    cells: &mut Cells,
    kind: u32,
) -> Result<(), RoadFault> {
    let targets = input.targets;
    let Some(last) = targets.len().checked_sub(1) else {
        return Err(RoadFault::NoTarget);
    };
    if let Some(&at) = targets
        .iter()
        .find(|&&[x, y, z]| cells.get(x, y, z).is_none())
    {
        return Err(RoadFault::Outside { at });
    }
    let mut flood = Flood::new(cells, objects, input.one_way, input.two_way);
    flood.as_read = input.one_way_monoliths;
    for (i, &from) in targets[..last].iter().enumerate() {
        flood.run(cells, from);
        for (j, &[x, y, z]) in targets.iter().enumerate().skip(i + 1) {
            // On the map: tested above.
            if cells.clamped(x, y, z).near_cost() > FARTHEST {
                continue;
            }
            let painted = trace(
                cells,
                stream,
                [x, y, z],
                kind,
                input.cosmetic,
                input.one_way_monoliths,
                &mut flood.fault,
            );
            if painted && j < last {
                flood.run(cells, from);
            }
        }
    }
    match flood.fault {
        Some(fault) => Err(fault),
        None => Ok(()),
    }
}

/// The road type of a cell, +0x24 bits 26-29 read signed (`rmg_road_trace`'s `shl 2, sar 28`).
const fn road_kind(c: &Cell) -> i32 {
    (c.tile << 2).cast_signed() >> 28
}

/// The first object on the cell at `at` (+0x0's first; the flood reads it on a cell with bit
/// 22); none without one.
fn first<'o>(cells: &Cells, objects: &'o Objects, [x, y, z]: [i32; 3]) -> Option<&'o Object> {
    cells
        .objects_at(x, y, z)
        .first()
        .and_then(|&i| objects.placed().get(i as usize))
}

/// A cell the flood never enters (a neighbour refused): water, rock, not free, or an entrance
/// whose first object's settings have +0 set and +2 clear.
const CLOSED: u8 = 1;
/// An entrance whose first object's settings +1 and +2 are clear: left only toward the first
/// five neighbours, never entered moving SE, S or SW.
const NARROW: u8 = 2;
/// An entrance whose first object is a one-way monolith.
const ONE_WAY_JUMP: u8 = 4;
/// An entrance whose first object is a two-way monolith.
const TWO_WAY_JUMP: u8 = 8;
/// An entrance whose first object is a subterranean gate.
const GATE_JUMP: u8 = 16;

/// The queue's buckets, by cost modulo their count: the costs queued lie within the largest
/// step (60) above the one taken.
const BUCKETS: usize = 64;

/// `rmg_road_cost_flood` 0x547880's state: what it reads of the map and its queue.
struct Flood<'a> {
    objects: &'a Objects,
    one_way: &'a [usize],
    two_way: &'a [usize],
    /// Per cell in the map's order what the floods read of it that step 14 never changes (the
    /// land, bits 22 and 25, the objects; the painter writes the roads alone): [`CLOSED`],
    /// [`NARROW`] and the jumps.
    marks: Vec<u8>,
    /// The cells queued (their index in the map's order), per cost modulo [`BUCKETS`], each
    /// bucket in the order queued.
    queue: [VecDeque<usize>; BUCKETS],
    /// The entries queued and not yet taken.
    queued: usize,
    /// The step's first fault: the floods and the walks go on without what it skipped.
    fault: Option<RoadFault>,
    /// The monoliths' jumps as read (RMG-QUIRK-17 on, [`RoadInput::one_way_monoliths`]).
    as_read: bool,
}

impl<'a> Flood<'a> {
    /// The flood over `cells` as step 14 finds them, with `objects` and the monoliths' lists.
    fn new(
        cells: &Cells,
        objects: &'a Objects,
        one_way: &'a [usize],
        two_way: &'a [usize],
    ) -> Self {
        let placed = objects.placed();
        let marks = (cells.cells().iter().enumerate())
            .map(|(i, c)| {
                let land = c.land();
                let mut mark = 0;
                if land == u32::from(WATER) || land == u32::from(ROCK) || c.tile_data & FREE == 0 {
                    mark |= CLOSED;
                }
                if c.tile_data & ENTRANCE != 0
                    && let Some(o) =
                        (cells.objects_of(i).first()).and_then(|&k| placed.get(k as usize))
                {
                    let settings = objects.settings_of(o.class as usize);
                    if settings.is_some_and(|s| s.not_entered && !s.removable) {
                        mark |= CLOSED;
                    }
                    if settings.is_some_and(|s| !s.from_above && !s.removable) {
                        mark |= NARROW;
                    }
                    if ONE_WAY.contains(&o.class) {
                        mark |= ONE_WAY_JUMP;
                    } else if o.class == TWO_WAY {
                        mark |= TWO_WAY_JUMP;
                    } else if o.class == GATE {
                        mark |= GATE_JUMP;
                    }
                }
                mark
            })
            .collect();
        Self {
            objects,
            one_way,
            two_way,
            marks,
            queue: core::array::from_fn(|_| VecDeque::new()),
            queued: 0,
            fault: None,
            as_read: true,
        }
    }

    /// `rmg_roads_lay`'s reset, then `rmg_road_cost_flood` 0x547880 from `from`.
    ///
    /// The reset: every cell's +0x1C bits 0-15 32 000 ([`UNREACHED`]; bits 16-31 kept) and
    /// +0x10 to +0x18 -1. The flood: `from` gets cost 0 and is queued. The original's queue is a
    /// vector kept sorted from the highest cost, a new entry put before its equals and the last
    /// taken: least cost first, ties first in first out; here a bucket per cost, each first in
    /// first out (the same order: every step costs 1 to 60). A cell is queued again whenever its
    /// cost falls; a taken entry is expanded at the cell's current cost, so an entry above it
    /// (the cell improved since) improves nothing and is skipped. A cell taken: when it has an
    /// object's entrance (bit 22) its first object's settings +1 and +2 clear leave it only
    /// toward [`NEIGHBOURS`]' first five (E, SE, S, SW, W), and that object, by class, also
    /// reaches (RMG-RDR-003, [`Flood::monoliths`], [`Flood::enter`]): a one-way monolith (43,
    /// 44) the position of every monolith of +0x14C0 (entrances and exits) of its subclass at +
    /// 50, itself among them (RMG-QUIRK-17: as read, a one-way monolith leads both ways; off,
    /// an entrance (43) the entrances of the exits (44) of its subclass, an exit nothing); a
    /// two-way one (45) those of +0x14D0 (off, their entrances); a subterranean gate (103) the
    /// same x, y on the other
    /// level (1 − z) at + 1. Then its neighbours from the last to the first (`rmg_neighbours` k
    /// down to 0), each refused off the map, on water (8), not free (+0x28 bit 25 clear), on
    /// rock (9), or with an entrance whose first object's settings have +0 set and +2 clear, or
    /// +1 and +2 clear and k is 1 to 3 (entered moving SE, S or SW); a step costs 2 from a road
    /// cell onto a road cell, else 20, × 3 diagonally (k odd); entered when that is below its
    /// cost (unsigned): the cost written (bits 16-31 kept), the cell taken into +0x10 to +0x18,
    /// the cell queued. A monolith's position or a gate's other cell off the map is skipped,
    /// the fault kept ([`RoadFault::Outside`]).
    // rule: RMG-RDR-002, RMG-RDR-003
    fn run(&mut self, cells: &mut Cells, from: [i32; 3]) {
        let (w, h, _) = cells.size();
        for c in cells.cells_mut() {
            c.movement = (c.movement & 0xFFFF_0000) | UNREACHED;
            c.previous = [-1; 3];
        }
        // On the map: `lay` tests the targets.
        let [x, y, z] = from;
        let start = ((h * z + y) * w + x).cast_unsigned() as usize;
        cells.cells_mut()[start].movement &= 0xFFFF_0000;
        self.push(0, start);
        let (side, area) = (w.cast_unsigned() as usize, (w * h).cast_unsigned() as usize);
        let mut cost = 0;
        while self.queued > 0 {
            let Some(i) = self.queue[cost as usize % BUCKETS].pop_front() else {
                cost += 1;
                continue;
            };
            self.queued -= 1;
            let c = cells.cells()[i];
            if c.near_cost() != cost {
                continue;
            }
            let at = [
                (i % side) as i32,
                (i % area / side) as i32,
                (i / area) as i32,
            ];
            let [x, y, z] = at;
            let mark = self.marks[i];
            if mark & (ONE_WAY_JUMP | TWO_WAY_JUMP) != 0 {
                let list = if mark & ONE_WAY_JUMP != 0 {
                    self.one_way
                } else {
                    self.two_way
                };
                let o = first(cells, self.objects, at);
                let subclass = o.map_or(0, |o| o.subclass);
                // RMG-QUIRK-17 off: the class led to (none from an exit), on its entrance.
                let to = if self.as_read {
                    None
                } else if mark & ONE_WAY_JUMP == 0 {
                    Some(TWO_WAY)
                } else if o.is_some_and(|o| o.class == ONE_WAY[0]) {
                    Some(ONE_WAY[1])
                } else {
                    Some(NO_CLASS)
                };
                self.monoliths(cells, list, subclass, to, cost, at);
            } else if mark & GATE_JUMP != 0 {
                self.enter(cells, [x, y, 1 - z], cost + GATE_COST, at);
            }
            let ways = if mark & NARROW != 0 {
                5
            } else {
                NEIGHBOURS.len()
            };
            let road = c.tile & ROAD != 0;
            for k in (0..ways).rev() {
                let [dx, dy] = NEIGHBOURS[k];
                let (u, v) = (x + dx, y + dy);
                if !(0..w).contains(&u) || !(0..h).contains(&v) {
                    continue;
                }
                let n = i.wrapping_add_signed((dy * w + dx) as isize);
                let m = self.marks[n];
                if m & CLOSED != 0 || (m & NARROW != 0 && (1..4).contains(&k)) {
                    continue;
                }
                let cell = &mut cells.cells_mut()[n];
                let step = if road && cell.tile & ROAD != 0 { 2 } else { 20 };
                let next = cost + if k % 2 == 1 { step * 3 } else { step };
                if next < cell.near_cost() {
                    cell.movement = (cell.movement & 0xFFFF_0000) | next;
                    cell.previous = at;
                    self.push(next, n);
                }
            }
        }
    }

    /// The monoliths of `list` (indices among the placed objects) of `subclass`, in the list's
    /// order, entered from `from` at `cost` + 50: as read (`to` none) each at its position; else
    /// those of class `to` at their entrance (the position less the template's entrance offsets).
    fn monoliths(
        &mut self,
        cells: &mut Cells,
        list: &[usize],
        subclass: u32,
        to: Option<u32>,
        cost: u32,
        from: [i32; 3],
    ) {
        let objects = self.objects;
        for m in list.iter().filter_map(|&k| objects.placed().get(k)) {
            if m.subclass != subclass {
                continue;
            }
            let at = match to {
                None => m.position,
                Some(class) if class == m.class => {
                    let [ex, ey] = objects.prototypes()[m.prototype].shape.entrance;
                    let [x, y, z] = m.position;
                    [x - ex, y - ey, z]
                }
                Some(_) => continue,
            };
            self.enter(cells, at, cost + MONOLITH_COST, from);
        }
    }

    /// The cell `at` entered from `from` at `cost` when that is below its own (+0x1C bits 0-15,
    /// unsigned): the cost written (bits 16-31 kept), `from` into +0x10 to +0x18, the cell
    /// queued. Off the map, nothing: the fault kept ([`RoadFault::Outside`]).
    fn enter(&mut self, cells: &mut Cells, at: [i32; 3], cost: u32, from: [i32; 3]) {
        let [x, y, z] = at;
        let Some(i) = cells.index(x, y, z) else {
            self.fault.get_or_insert(RoadFault::Outside { at });
            return;
        };
        let c = &mut cells.cells_mut()[i];
        if cost < c.near_cost() {
            c.movement = (c.movement & 0xFFFF_0000) | cost;
            c.previous = from;
            self.push(cost, i);
        }
    }

    /// The cell of index `i` queued at `cost`.
    fn push(&mut self, cost: u32, i: usize) {
        self.queue[cost as usize % BUCKETS].push_back(i);
        self.queued += 1;
    }
}

/// `rmg_road_trace` 0x548040 from the target `from` back to the flood's origin (cost 0) along
/// +0x10 to +0x18, with roads of type `kind`: whether it painted. Per run on one level: the
/// stretch from the walk's point already of the type is skipped (a cell of the type and cost 0
/// ends the walk); a level change while skipping starts the run again on the new level from
/// there. Else a painter of the level ([`Stroke::new`]) is made at the stretch's last cell (the
/// point itself when none), and each previous cell on the same level in its row or column is
/// stroked to ([`Stroke::to`]) until the cost-0 cell; a diagonal step or a level change ends
/// the painter, and the run starts again from that previous cell; so does a monolith's jump of
/// more than one cell along a row or column with RMG-QUIRK-17 off (as read the jump is painted
/// as a straight road). A painter's fault, read once its run ends, is kept in `fault`
/// ([`RoadFault::Stroke`]) and ends the walk.
// rule: RMG-RDR-004
fn trace<T: Trace>(
    cells: &mut Cells,
    stream: &mut Stream<'_, T>,
    from: [i32; 3],
    kind: u32,
    cosmetic: bool,
    jumps_painted: bool,
    fault: &mut Option<RoadFault>,
) -> bool {
    let kind_read = kind.cast_signed();
    let mut painted = false;
    let mut at = from;
    loop {
        let z = at[2];
        let mut last = at;
        // Every cell a flood reached has its previous one on the map, down to the origin.
        loop {
            let c = cells.clamped(at[0], at[1], at[2]);
            if road_kind(c) != kind_read {
                break;
            }
            if c.near_cost() == 0 {
                return painted;
            }
            last = at;
            at = c.previous;
        }
        if at[2] != z {
            continue;
        }
        at = last;
        let mut stroke = Stroke::new(cells, stream, Layer::Road, kind, at, cosmetic);
        painted = true;
        let ended = loop {
            let c = cells.clamped(at[0], at[1], at[2]);
            if c.near_cost() == 0 {
                break true;
            }
            let next = c.previous;
            at = next;
            let jump = next[0].abs_diff(last[0]) + next[1].abs_diff(last[1]) > 1;
            if next[2] != z
                || (next[0] != last[0] && next[1] != last[1])
                || (jump && !jumps_painted)
            {
                break false;
            }
            stroke.to(cells, stream, [next[0], next[1]]);
            last = next;
        };
        if let Some(f) = stroke.fault() {
            fault.get_or_insert(RoadFault::Stroke(f));
            return true;
        }
        if ended {
            return true;
        }
    }
}

#[cfg(test)]
mod tests;
