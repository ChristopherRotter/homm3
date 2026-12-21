//! Step 6's connections (`rmg_zone_connections_make` 0x543240, the plan's seventh part; survey
//! `docs/rules/surveys/E14-generator.md` §2.3, "The connections" and "The guards"): the crossing
//! cells; per land zone generator in order its connections not yet made, by land
//! (`rmg_connection_by_land` 0x541140), else by a shipyard (`rmg_connection_by_shipyard`
//! 0x541AD0), else, the other zone being land, by gates (`rmg_connection_by_gate` 0x542080); then
//! per land zone generator with one left, by a shipyard, else, the other zone being land, by
//! monoliths (`rmg_connection_by_monoliths` 0x542CE0). A connection with the Border Guard flag
//! (E14 T4d2, RMG-CON-019) tries its Border Guards (`rmg_border_guard_place` 0x540D60,
//! `rmg_monolith_border_guard` 0x542B00) before its guard monsters: with RMG-QUIRK-27 on (the
//! Keymaster colour never set) none is placed and nothing drawn, as in the original.

use alloc::vec;
use alloc::vec::Vec;

use super::join::{GUARDS, REACHED, carve, join};
use super::{PENDING, PlanInput, around, pending};
use crate::cells::{Cell, Cells, ENTRANCE, FREE, KEPT, OBSTACLES, STEP};
use crate::generate::{Stream, Trace};
use crate::guards::{Monster, create, guard_value};
use crate::objects::{NEIGHBOURS, ObjectFault, Objects, PlaceZone, TENTS};
use crate::painter::{ROCK, WATER};
use crate::part::Connection;

/// The call site of a land passage's cell draw (`rmg_connection_by_land`,
/// `rmg_passage_cell_draw`): `rand() %` the least-cost crossings left, per passage.
pub const SITE_PASSAGE_CELL: u32 = 0x0054_146B;

/// The call site of a land passage's guard side draw (`rmg_connection_by_land`,
/// `rmg_passage_guard_side_draw`): `rand() & 1`, the monster at P (0) or Q (1).
pub const SITE_PASSAGE_GUARD_SIDE: u32 = 0x0054_1673;

/// The call site of a shipyard connection's prototype draw (`rmg_connection_by_shipyard`,
/// `rmg_shipyard_prototype_draw`): `rand() %` the shipyard prototypes, before any site is sought.
pub const SITE_SHIPYARD_PROTOTYPE: u32 = 0x0054_1B78;

/// The call site of a shipyard's site draw (`rmg_connection_by_shipyard`,
/// `rmg_shipyard_site_draw`): `rand() %` the sites found (RMG-QUIRK-19: with repeats).
pub const SITE_SHIPYARD_SITE: u32 = 0x0054_1D6C;

/// The call site of a gate connection's prototype draw (`rmg_connection_by_gate`,
/// `rmg_gate_prototype_draw`): `rand() %` the gate prototypes, before any position is sought.
pub const SITE_GATE_PROTOTYPE: u32 = 0x0054_21BC;

/// The call site of a gate pair's position draw (`rmg_connection_by_gate`, `rmg_gate_site_draw`):
/// `rand() %` the positions of greatest distance sum.
pub const SITE_GATE_SITE: u32 = 0x0054_2387;

/// The call site of an object's position draw in a zone (`rmg_object_place_in_zone`,
/// `rmg_zone_object_cell_draw`): `rand() %` the fitting positions (unsigned), only when one fits;
/// per monolith (and per Keymaster's Tent, T4d2).
pub const SITE_ZONE_OBJECT_CELL: u32 = 0x0054_2A8F;

/// +0x28 bit 24: reached by boat (`rmg_boat_reach_flood` 0x541780).
const BOAT: u32 = 1 << 24;

/// The shipyards' class (87).
const SHIPYARDS: u32 = 87;

/// The subterranean gates' class group (103, the generator's +0x6A8).
const GATES: usize = 103;

/// The two-way monoliths' class group (45, the generator's +0x308).
const TWO_WAY: usize = 45;

/// The one-way monolith entrances' class group (43, +0x2E8).
const ONE_WAY: usize = 43;

/// The one-way monolith exits' class group (44, +0x2F8).
const EXITS: usize = 44;

/// `rmg_side_steps` 0x69CE00 (`rmg_side_steps_init` 0x541910): left and right of a 3-wide
/// footprint, on its row and the one below.
const SIDE_STEPS: [[i32; 2]; 4] = [[-3, 0], [1, 0], [-3, 1], [1, 1]];

/// A land passage's crossings cost at most 100.
const COSTLIEST: u32 = 100;

/// `rmg_monolith_border_guard`'s five cells around a monolith's anchor (its stack table,
/// 0x542B0A to 0x542B40): below, right, left, below right, below left.
const MONOLITH_STEPS: [[i32; 2]; 5] = [[0, 1], [1, 0], [-1, 0], [1, 1], [-1, 1]];

/// A way step 6 made for a connection (RMG-CON-013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// By land (RMG-CON-014), for both ends.
    Land,
    /// By a shipyard, its own or one whose boats reach the zone's coast already (RMG-CON-015),
    /// for the end it was made from.
    Shipyard,
    /// By a pair of subterranean gates (RMG-CON-016), for both ends.
    Gates,
    /// By monoliths (RMG-CON-017), for both ends, each of them placed.
    Monoliths,
    /// By monoliths, one or more of which found no position (RMG-CON-017 skips it; both ends count
    /// as made): no way both ways.
    BrokenMonoliths,
}

/// What step 6's connections write besides the cells and the objects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Connected {
    /// Per zone generator its +0x404: the (x, y) of the passages' ends in its zone, in order
    /// (each land passage's P in its own zone, Q in the other's; step 7's junction paths start
    /// from them).
    pub passages: Vec<Vec<[i32; 2]>>,
    /// The guard monsters placed, in placing order.
    pub monsters: Vec<Monster>,
    /// The generator's +0x14C0: the one-way monoliths placed, entrances and exits, by their index
    /// among the placed objects, in placing order (step 14's road flood joins those of a
    /// subclass).
    pub one_way: Vec<usize>,
    /// The generator's +0x14D0: the two-way monoliths placed, alike.
    pub two_way: Vec<usize>,
    /// Per connection (the template's, then step 2's) the ways made for it, in order: one, or one
    /// from each end; none for step 2's connections made already. The original keeps none; the
    /// objectives' measure reads them (E30, RMG-AIM-001 to -003).
    pub ways: Vec<Vec<Way>>,
}

/// An entry of a zone's connection list (+0xC4, 0x1C bytes): the connection and its far zone,
/// both by index.
#[derive(Debug, Clone, Copy)]
struct End {
    connection: usize,
    far: usize,
}

/// Each template zone's list, by its index: per connection touching it, in order (the
/// template's rows, step 2's appended), the connection and its far end (a connection of a zone
/// to itself twice).
fn lists(input: &PlanInput<'_>) -> Vec<Vec<End>> {
    (0..input.zones.len())
        .map(|k| {
            input
                .connections
                .iter()
                .enumerate()
                .flat_map(|(connection, c)| {
                    let [a, b] = c.zones;
                    [
                        (a == k).then_some(End { connection, far: b }),
                        (b == k).then_some(End { connection, far: a }),
                    ]
                })
                .flatten()
                .collect()
        })
        .collect()
}

/// The cell a cost flood entered `p` from: p + `rmg_neighbours`[+0x28 bits 12-14].
fn back_of(cells: &Cells, [x, y, z]: [i32; 3]) -> [i32; 3] {
    let step = (cells.clamped(x, y, z).tile_data & STEP) >> 12;
    let [dx, dy] = NEIGHBOURS[step as usize];
    [x.wrapping_add(dx), y.wrapping_add(dy), z]
}

/// The crossing cells (`rmg_zone_connections_make` 0x543286 to 0x5433AE), level by level, row by
/// row: a cell a cost flood entered from another zone (+0x20 bits 24-31 not negative), neither
/// water nor rock, passable (bit 25), whose cell back ([`back_of`]; on the map: the flood's
/// own step) is not water and of another zone byte.
// rule: RMG-CON-013
fn crossings(cells: &Cells) -> Vec<[i32; 3]> {
    let (w, h, levels) = cells.size();
    let mut out = Vec::new();
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                let c = cells.clamped(x, y, z);
                let land = c.land();
                if c.flooded_by() < 0
                    || land == u32::from(WATER)
                    || c.tile_data & FREE == 0
                    || land == u32::from(ROCK)
                {
                    continue;
                }
                let [u, v, _] = back_of(cells, [x, y, z]);
                let q = cells.clamped(u, v, z);
                if q.land() != u32::from(WATER) && (q.zone ^ c.zone) & 0x00FF_0000 != 0 {
                    out.push([x, y, z]);
                }
            }
        }
    }
    out
}

/// Every cell of level `z` loses +0x28 bit 24 (the boat reach).
fn clear_boat(cells: &mut Cells, z: i32) {
    let (w, h, _) = cells.size();
    for y in 0..h {
        for x in 0..w {
            cells.clamped_mut(x, y, z).tile_data &= !BOAT;
        }
    }
}

/// `rmg_boat_reach_flood` 0x541780 from the cell (x, y, z) on the map: it takes +0x28 bit 24;
/// from a cell taken (the last pushed first) its four orthogonal neighbours on the map
/// (`rmg_neighbours`' even ones: E, S, W, N) without bit 24 that are kept free (bit 27) or not
/// water take it, the water ones pushed.
// rule: RMG-CON-013
fn boat_reach(cells: &mut Cells, [x, y, z]: [i32; 3]) {
    cells.clamped_mut(x, y, z).tile_data |= BOAT;
    let mut stack = vec![[x, y]];
    while let Some([x, y]) = stack.pop() {
        for [dx, dy] in NEIGHBOURS.into_iter().step_by(2) {
            let Some(c) = cells.get_mut(x.wrapping_add(dx), y.wrapping_add(dy), z) else {
                continue;
            };
            let water = c.land() == u32::from(WATER);
            if c.tile_data & BOAT != 0 || (c.tile_data & KEPT == 0 && water) {
                continue;
            }
            c.tile_data |= BOAT;
            if water {
                stack.push([x.wrapping_add(dx), y.wrapping_add(dy)]);
            }
        }
    }
}

/// The boat reach ([`boat_reach`]) from a shipyard anchored at (x, y, z): from the first of its
/// [`SIDE_STEPS`] cells on the map that is water, kept free or not (none: nothing).
fn boat_from_yard(cells: &mut Cells, [x, y, z]: [i32; 3]) {
    let water = SIDE_STEPS.into_iter().find(|&[dx, dy]| {
        cells
            .get(x.wrapping_add(dx), y.wrapping_add(dy), z)
            .is_some_and(|c| c.land() == u32::from(WATER))
    });
    if let Some([dx, dy]) = water {
        boat_reach(cells, [x.wrapping_add(dx), y.wrapping_add(dy), z]);
    }
}

/// A cell marked with a pending Border Guard of `colour` (0x541071 to 0x54109B, the gates' and
/// the monoliths' alike): unless +0x2C bit 0 already, made an obstacle (bit 26 set, 27 cleared);
/// then +0x2C bit 0 set, bits 1-4 the colour's low four bits.
fn pend_guard(c: &mut Cell, colour: u32) {
    if !pending(c.pending_guard) {
        c.tile_data = (c.tile_data & !KEPT) | OBSTACLES;
    }
    c.pending_guard = (c.pending_guard & !0x1E) | (colour & 0xF) << 1 | 1;
}

/// `rmg_border_guard_ring_mark` 0x540FC0 after a Border Guard of `colour` at `at` (a land
/// passage's P or Q, on the map): the cells of its 3 × 3 clamped to the map holding no object
/// marked ([`pend_guard`]; the guard's own holds it); then its cell back by its zone's flood
/// (+0x10 to +0x18), when its x and y are on the map (its level, the flood's, unchecked), loses
/// +0x2C bits 0-4 and is kept free (bit 27 set, 26 cleared).
// rule: RMG-CON-019
fn ring(cells: &mut Cells, [x, y, z]: [i32; 3], colour: u32) {
    let (w, h, _) = cells.size();
    for (u, v) in around(w, h, x, y) {
        if cells.objects_at(u, v, z).is_empty() {
            pend_guard(cells.clamped_mut(u, v, z), colour);
        }
    }
    let [u, v, l] = cells.clamped(x, y, z).previous;
    if let Some(c) = cells.get_mut(u, v, l) {
        c.pending_guard &= !PENDING;
        c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
    }
}

/// The cell (x, y, z) beside a gate's Border Guard (`rmg_connection_by_gate` 0x542639 to
/// 0x5427EE: only when it holds no object, `empty`) or around a monolith's
/// (`rmg_monolith_border_guard` 0x542C52 to 0x542CBB: whatever it holds as read, only when it
/// holds no object with RMG-QUIRK-27 fixed) marked with its pending colour ([`pend_guard`]). Written unchecked: off the map a fault ([`ObjectFault::Outside`],
/// RMG-QUIRK-4; the original's row or level wraps), nothing marked.
fn pend_at(
    cells: &mut Cells,
    objects: &mut Objects,
    [x, y, z]: [i32; 3],
    colour: u32,
    empty: bool,
) {
    let held = !cells.objects_at(x, y, z).is_empty();
    match cells.get_mut(x, y, z) {
        Some(c) => {
            if !(empty && held) {
                pend_guard(c, colour);
            }
        }
        None => objects.fail(ObjectFault::Outside),
    }
}

/// `rmg_shipyard_site_fits` 0x541960 for a shipyard anchored at (x, y, z): the row below on the
/// map; the 3 × 2 cells x − 2..x, y..y + 1 not water, without an entrance (bit 22), free (bit 25)
/// and not rock; the first of its [`SIDE_STEPS`] cells (its column on the map) that is water and
/// kept free (bit 27); the cell on the row y on the other side (x + 1 for a side on the left,
/// x − 3 for one on the right) on the map and not water. A block cell is read unchecked
/// ([`ObjectFault::Outside`] off the map: a shipyard narrower than 3 at x < 2, RMG-QUIRK-4).
// rule: RMG-CON-015
fn site_fits(cells: &Cells, [x, y, z]: [i32; 3]) -> Result<bool, ObjectFault> {
    let below = y.wrapping_add(1);
    if below >= cells.size().1 {
        return Ok(false);
    }
    for v in y..=below {
        for u in x.wrapping_sub(2)..=x {
            let c = cells.get(u, v, z).ok_or(ObjectFault::Outside)?;
            let land = c.land();
            if land == u32::from(WATER)
                || c.tile_data & ENTRANCE != 0
                || c.tile_data & FREE == 0
                || land == u32::from(ROCK)
            {
                return Ok(false);
            }
        }
    }
    let water = SIDE_STEPS.into_iter().find(|&[dx, dy]| {
        cells
            .get(x.wrapping_add(dx), y.wrapping_add(dy), z)
            .is_some_and(|c| c.land() == u32::from(WATER) && c.tile_data & KEPT != 0)
    });
    let Some([dx, _]) = water else {
        return Ok(false);
    };
    let u = if dx < 0 {
        x.wrapping_add(1)
    } else {
        x.wrapping_sub(3)
    };
    Ok(cells
        .get(u, y, z)
        .is_some_and(|c| c.land() != u32::from(WATER)))
}

/// The cell below an entrance `at` kept free and not for obstacles (+0x28 bit 27 set, 26
/// cleared) unless a Border Guard is pending there (+0x2C bit 0). The original writes it
/// unchecked: off the map (a gate line without an entrance, offsets 8, 6) it is a fault
/// ([`ObjectFault::Outside`], RMG-QUIRK-4), nothing written.
fn keep_below(cells: &mut Cells, objects: &mut Objects, [x, y, z]: [i32; 3]) {
    match cells.get_mut(x, y.wrapping_add(1), z) {
        Some(c) => {
            if c.pending_guard & 1 == 0 {
                c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
            }
        }
        None => objects.fail(ObjectFault::Outside),
    }
}

/// The connections' work.
struct Connect<'r, 'a, 't, T: Trace> {
    stream: &'r mut Stream<'t, T>,
    input: &'r mut PlanInput<'a>,
    cells: &'r mut Cells,
    /// Each template zone's list and each entry's +0xA (made).
    lists: Vec<Vec<End>>,
    made: Vec<Vec<bool>>,
    crossings: Vec<[i32; 3]>,
    out: Connected,
}

impl<'r, 'a, 't, T: Trace> Connect<'r, 'a, 't, T> {
    /// The work over `cells`: each template zone's list, its entries' made flags from the
    /// connections' `created` (both ends alike), the crossing cells ([`crossings`]), a passage
    /// list per zone generator; the Keymaster colour unset with RMG-QUIRK-27 on.
    fn new(
        stream: &'r mut Stream<'t, T>,
        input: &'r mut PlanInput<'a>,
        cells: &'r mut Cells,
    ) -> Self {
        // RMG-QUIRK-27: the generator's +0xF5C as the original leaves it.
        if input.keymaster_colour_unset {
            input.objects.unset_keymaster();
        }
        let lists = lists(input);
        let made = lists
            .iter()
            .map(|l| {
                l.iter()
                    .map(|e| input.connections[e.connection].created)
                    .collect()
            })
            .collect();
        let gens = input.gens.len();
        let connections = input.connections.len();
        Self {
            stream,
            input,
            crossings: crossings(cells),
            cells,
            lists,
            made,
            out: Connected {
                passages: vec![Vec::new(); gens],
                ways: vec![Vec::new(); connections],
                ..Connected::default()
            },
        }
    }

    /// The zone generator of template zone `zone` (+0x10E4 by its id, unchecked: the ids are
    /// the indices); none past them, the connection skipped.
    fn gen_of(&self, zone: usize) -> Option<usize> {
        usize::try_from(self.input.zones[zone].id)
            .ok()
            .filter(|&g| g < self.input.gens.len())
    }

    /// The entry the other end marks: the first of zone generator `f`'s zone's list whose far
    /// zone's id is `k` (not the same connection's when two join the same zones); none: the
    /// original writes through a null pointer (never: the lists are symmetric), nothing marked.
    fn back(&self, f: usize, k: usize) -> Option<(usize, usize)> {
        let zone = self.input.gens[f].zone;
        self.lists[zone]
            .iter()
            .position(|e| usize::try_from(self.input.zones[e.far].id) == Ok(k))
            .map(|i| (zone, i))
    }

    /// Marks the entry `i` of zone `own`'s list and the other end's `back` by `ends`.
    fn mark(&mut self, own: usize, i: usize, back: Option<(usize, usize)>, ends: [bool; 2]) {
        self.made[own][i] |= ends[0];
        if let Some((zone, j)) = back {
            self.made[zone][j] |= ends[1];
        }
    }

    /// Pass 1 (0x5433D6 to 0x5435B7): per land zone generator k in order, the boat reach cleared
    /// on its level, per entry of its zone's list not made: by land (both ends made), else by a
    /// shipyard (this end), else, the other zone generator's terrain not water, by gates (both).
    // rule: RMG-CON-013
    fn pass_1(&mut self) {
        let (gens, connections) = (self.input.gens, self.input.connections);
        for (k, g) in gens.iter().enumerate() {
            if g.terrain == i32::from(WATER) {
                continue;
            }
            clear_boat(self.cells, g.position[2]);
            let own = g.zone;
            for i in 0..self.lists[own].len() {
                let End { connection, far } = self.lists[own][i];
                if self.made[own][i] {
                    continue;
                }
                let Some(f) = self.gen_of(far) else {
                    continue;
                };
                let back = self.back(f, k);
                let row = &connections[connection].row;
                let (mut ends, mut way) = (self.by_land(k, f, row), Way::Land);
                if !ends[0] {
                    (ends, way) = (self.by_shipyard(k, f, row), Way::Shipyard);
                }
                if !ends[0] && gens[f].terrain != i32::from(WATER) {
                    (ends, way) = (self.by_gate(k, f, row), Way::Gates);
                }
                if ends[0] {
                    self.out.ways[connection].push(way);
                }
                self.mark(own, i, back, ends);
            }
        }
    }

    /// Pass 2 (0x5435BC to 0x543987): per land zone generator k with an entry not made, the
    /// boat reach cleared on its level and flooded from its shipyards ([`Connect::yards`]); per
    /// entry not made from the first: by a shipyard (this end), else, the other's terrain not
    /// water, by monoliths ([`Connect::by_monoliths`]), both ends made whatever was placed, the
    /// monolith index i from 0 becoming (i + 1) mod (the two-way and one-way entrance
    /// prototypes' count; i + 2 for a connection RMG-QUIRK-26's fix gives two channels).
    // rule: RMG-CON-013
    fn pass_2(&mut self) {
        let (gens, connections) = (self.input.gens, self.input.connections);
        let mut monolith = 0usize;
        for (k, g) in gens.iter().enumerate() {
            let own = g.zone;
            if g.terrain == i32::from(WATER) {
                continue;
            }
            let Some(first) = self.made[own].iter().position(|&m| !m) else {
                continue;
            };
            clear_boat(self.cells, g.position[2]);
            self.yards(k);
            for i in first..self.lists[own].len() {
                let End { connection, far } = self.lists[own][i];
                if self.made[own][i] {
                    continue;
                }
                let Some(f) = self.gen_of(far) else {
                    continue;
                };
                let back = self.back(f, k);
                let row = &connections[connection].row;
                let (mut ends, mut way) = (self.by_shipyard(k, f, row), Way::Shipyard);
                if !ends[0] && gens[f].terrain != i32::from(WATER) {
                    let before = [self.out.two_way.len(), self.out.one_way.len()];
                    let used = self.by_monoliths(k, f, row, monolith);
                    ends = [true, true];
                    // Two two-way monoliths, or two one-way entrances and two exits.
                    let whole = self.out.two_way.len() == before[0] + 2
                        || self.out.one_way.len() == before[1] + 4;
                    way = if whole {
                        Way::Monoliths
                    } else {
                        Way::BrokenMonoliths
                    };
                    let objects = &mut *self.input.objects;
                    let n = objects.group(TWO_WAY).len() + objects.group(ONE_WAY).len();
                    match monolith.wrapping_add(used).checked_rem(n) {
                        Some(next) => monolith = next,
                        None => objects.fail(ObjectFault::NoMonolith),
                    }
                }
                if ends[0] {
                    self.out.ways[connection].push(way);
                }
                self.mark(own, i, back, ends);
            }
        }
    }

    /// Pass 2's boat reach (0x5436DD to 0x543807): per placed shipyard (class 87) whose anchor's
    /// zone byte is `k`, the first of its [`SIDE_STEPS`] cells whose column is on the map and
    /// which is water floods it ([`boat_from_yard`]). The original leaves the row unchecked: it is
    /// on the map, every shipyard being [`Connect::by_shipyard`]'s, whose site test keeps the row
    /// below its anchor on it.
    // rule: RMG-CON-013
    fn yards(&mut self, k: usize) {
        let yards: Vec<[i32; 3]> = self
            .input
            .objects
            .placed()
            .iter()
            .filter(|o| o.class == SHIPYARDS)
            .map(|o| o.position)
            .collect();
        for [x, y, z] in yards {
            if usize::try_from(self.cells.clamped(x, y, z).zone_index()) != Ok(k) {
                continue;
            }
            boat_from_yard(self.cells, [x, y, z]);
        }
    }

    /// `rmg_connection_by_land` 0x541140 between zone generators `k` and `f` for the connection
    /// `row`: refused unless on one level and both land. The crossings P of k's zone (its zone
    /// byte k's zone's id) the other's flood entered (+0x20 bits 24-31 its id), P and its cell
    /// back Q ([`back_of`]) holding no object, counted (n); the candidates those of least
    /// entering cost (+0x1C bits 16-31, at most 100; a lower one empties them), in order; none:
    /// refused. The guard value g: 0 when wide, else [`guard_value`]. A least cost of 1 with g 0
    /// and no Border Guard: made, nothing carved (never: an entering cost is at least 10). Else
    /// min(candidates, (n + 39) / 40) passages, each: P `rand() %` the candidates left (0x54146B,
    /// unsigned), the paths carved from P and from Q ([`carve`] with the Border Guard flag), P into
    /// k's +0x404 and Q into f's, P removed from the candidates; with the flag a Border Guard at
    /// P (its tent in f's zone), then at Q (in k's; [`Connect::two_guards`], each placed ringed,
    /// [`ring`]), one placed making g 0 for this passage and the later ones; then, g above 0,
    /// `rand() & 1` (0x541673) puts a guard monster ([`Connect::guard`]) at P (0) or Q (1). Made.
    // rule: RMG-CON-014, RMG-CON-019, RMG-CON-020
    fn by_land(&mut self, k: usize, f: usize, row: &Connection) -> [bool; 2] {
        let gens = self.input.gens;
        let (g, h) = (&gens[k], &gens[f]);
        if g.position[2] != h.position[2]
            || g.terrain == i32::from(WATER)
            || h.terrain == i32::from(WATER)
        {
            return [false, false];
        }
        let (a, b) = (self.input.zones[g.zone].id, self.input.zones[h.zone].id);
        let mut least = COSTLIEST;
        let mut crossed = 0i32;
        let mut candidates: Vec<[i32; 3]> = Vec::new();
        for &[x, y, z] in &self.crossings {
            let c = self.cells.clamped(x, y, z);
            if c.zone_index() != a
                || c.flooded_by() != b
                || !self.cells.objects_at(x, y, z).is_empty()
            {
                continue;
            }
            let [u, v, _] = back_of(self.cells, [x, y, z]);
            if !self.cells.objects_at(u, v, z).is_empty() {
                continue;
            }
            crossed = crossed.wrapping_add(1);
            let cost = c.far_cost();
            if cost > least {
                continue;
            }
            if cost < least {
                candidates.clear();
                least = cost;
            }
            candidates.push([x, y, z]);
        }
        if candidates.is_empty() {
            return [false, false];
        }
        let mut value = self.value(row);
        if least == 1 && value == 0 && !row.border_guard {
            return [true, true];
        }
        let passages = candidates
            .len()
            .min(usize::try_from(crossed.wrapping_add(39) / 40).unwrap_or(0));
        for _ in 0..passages {
            // At least one candidate is left: one is removed per passage, at most their count.
            let p =
                candidates.remove(self.stream.draw(SITE_PASSAGE_CELL) as usize % candidates.len());
            let q = back_of(self.cells, p);
            let objects = &mut *self.input.objects;
            carve(self.stream, objects, self.cells, p, row.border_guard);
            self.out.passages[k].push([p[0], p[1]]);
            carve(self.stream, objects, self.cells, q, row.border_guard);
            self.out.passages[f].push([q[0], q[1]]);
            if row.border_guard && self.two_guards([(p, f), (q, k)], true) {
                value = 0;
            }
            if value > 0 {
                if self.stream.draw(SITE_PASSAGE_GUARD_SIDE) & 1 == 0 {
                    self.guard(p, k, value);
                } else {
                    self.guard(q, f, value);
                }
            }
        }
        [true, true]
    }

    /// `rmg_border_guard_place` 0x540D60: `count` Border Guards from `at` eastward, their
    /// Keymaster's Tent in zone generator `tent`'s zone. The colour c is +0xF5C
    /// ([`Objects::keymaster`]; unset, RMG-QUIRK-27, it is no tent's subtype); the first
    /// Keymaster's Tent prototype of subclass c (class group 10; none: none, nothing placed or
    /// drawn), then the first Border Guard prototype of subclass c (class group 9; none: colour
    /// 0 with nothing placed, which the callers take for a placed guard); the tent placed at
    /// random in the zone ([`Connect::place_in_zone`], 0x542A8F; no room: none, the tent deleted,
    /// its use count unchanged); then per guard i from 0 the cell (x + i, y, z) loses +0x2C bits
    /// 0-4 and is kept free (bit 27 set, 26 cleared; written unchecked, off the map a fault,
    /// [`ObjectFault::Outside`]) and the guard is created and placed there through the
    /// generator's slot 1; c marked and the next colour taken ([`Objects::keymaster_placed`]).
    /// Returns c.
    // rule: RMG-CON-019
    fn border_guard(&mut self, [x, y, z]: [i32; 3], count: i32, tent: usize) -> Option<u32> {
        let objects = &*self.input.objects;
        let colour = objects.keymaster()?;
        let keymaster = objects.with_subclass(TENTS, colour).next()?;
        let Some(guard) = objects.with_subclass(GUARDS, colour).next() else {
            return Some(0);
        };
        self.place_in_zone(keymaster, tent)?;
        for i in 0..count {
            let at = [x.wrapping_add(i), y, z];
            match self.cells.get_mut(at[0], y, z) {
                Some(c) => {
                    c.pending_guard &= !PENDING;
                    c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
                }
                None => self.input.objects.fail(ObjectFault::Outside),
            }
            let objects = &mut *self.input.objects;
            objects.created(guard);
            objects.add(self.cells, guard, at);
        }
        self.input.objects.keymaster_placed(colour);
        Some(colour)
    }

    /// A flagged connection's two Border Guards ([`Connect::border_guard`], one each): by land at
    /// P with its tent in f's zone, then at Q with its tent in k's (`rmg_connection_by_land`
    /// 0x5415C9 to 0x541660); gates below the entrance on k's level, then on f's, alike
    /// (`rmg_connection_by_gate` 0x542603 to 0x5427EE). The second is tried after the first was
    /// placed too (RMG-QUIRK-7 on: two guards in a row, each key beyond the other guard), or only
    /// when it was not (off). Each placed is marked: by land its ring ([`ring`], `ring` set), for
    /// gates the cells left and right of it holding no object ([`pend_at`]). Whether one was
    /// placed (the guard value 0 then).
    // rule: RMG-CON-019
    fn two_guards(&mut self, ends: [([i32; 3], usize); 2], ring_them: bool) -> bool {
        let mut placed = false;
        for (at, tent) in ends {
            if placed && !self.input.border_guard_both_sides {
                break;
            }
            let Some(colour) = self.border_guard(at, 1, tent) else {
                continue;
            };
            placed = true;
            let [x, y, z] = at;
            if ring_them {
                ring(self.cells, at, colour);
            } else {
                for u in [x.wrapping_sub(1), x.wrapping_add(1)] {
                    pend_at(self.cells, self.input.objects, [u, y, z], colour, true);
                }
            }
        }
        placed
    }

    /// A guard monster worth `value` at `at` when it holds no object (0x541692 to 0x541746, the
    /// other ways' alike): for the zone generator of its zone byte (unchecked: P's is this zone
    /// generator's, Q's the other's, below a shipyard's or gate's entrance the zone its
    /// `rmg_map_can_place` tested, below a monolith's anchor any zone's or none; `owner`, which a
    /// byte past them falls back to), created
    /// ([`crate::guards::create`]) and placed through the generator's slot 1.
    fn guard(&mut self, at: [i32; 3], owner: usize, value: i32) {
        let [x, y, z] = at;
        let (gens, zones, guards) = (self.input.gens, self.input.zones, self.input.guards);
        let zone = self.cells.clamped(x, y, z).zone_index();
        let g = usize::try_from(zone)
            .ok()
            .and_then(|i| gens.get(i))
            .unwrap_or(&gens[owner]);
        if !self.cells.objects_at(x, y, z).is_empty() {
            return;
        }
        let objects = &mut *self.input.objects;
        if let Some(m) = create(
            self.stream,
            &guards,
            objects,
            value,
            &zones[g.zone],
            g.town_type,
        ) {
            let object = objects.add(self.cells, m.prototype, at);
            self.out.monsters.push(Monster {
                object,
                serial: m.serial,
                count: m.count,
            });
        }
    }

    /// What `rmg_map_can_place` reads of zone generator `g`.
    fn place_zone(&self, g: usize) -> PlaceZone {
        let g = &self.input.gens[g];
        PlaceZone {
            id: self.input.zones[g.zone].id,
            water: g.terrain == i32::from(WATER),
        }
    }

    /// The prototype of class group `class` drawn at `site` (`rand() %` its prototypes,
    /// unsigned); none: the original divides by zero (`fault`, RMG-QUIRK-3).
    fn prototype(&mut self, class: usize, site: u32, fault: ObjectFault) -> Option<usize> {
        let r = self.stream.draw(site) as usize;
        let group = self.input.objects.group(class);
        let found = r.checked_rem(group.len()).map(|i| group[i]);
        if found.is_none() {
            self.input.objects.fail(fault);
        }
        found
    }

    /// The guard value of the connection `row` (0x541F24 to 0x541F97, 0x54250D to 0x542582,
    /// inline: [`guard_value`]'s), 0 when wide.
    fn value(&self, row: &Connection) -> i32 {
        if row.wide {
            0
        } else {
            guard_value(
                row.value,
                self.input.guards.strength,
                self.input.guards.values,
            )
        }
    }

    /// `rmg_connection_by_shipyard` 0x541AD0 between zone generators `k` and `f` for the
    /// connection `row`: refused unless on one level. A shipyard prototype drawn first (0x541B78,
    /// [`ObjectFault::NoShipyard`] without one). Over k's box row by row, its cells of k's zone
    /// the other's flood entered (+0x20 bits 24-31 its id): one reached by boat (+0x28 bit 24)
    /// makes it at once; per land one whose row below is on the map, the anchors x..x + 2 on
    /// its row that `rmg_map_can_place` (in k's zone) and [`site_fits`] allow, a site once per
    /// such cell (RMG-QUIRK-19 on, else once); none: refused. The shipyard created (its use count
    /// raised), its site `rand() %` the sites (0x541D6C, unsigned), placed through the
    /// generator's slot 1; its entrance a road target (+0x14B0); the row below its footprint
    /// (x − width + 1..x, y + 1) kept free unless a Border Guard is pending and each cell into
    /// k's +0x404; the boat reach flooded from its water side ([`boat_from_yard`]). Its guard, on
    /// the row below the anchor: with the Border Guard flag three Border Guards from the
    /// entrance's column less 1 ([`Connect::border_guard`]), the tent in f's zone (RMG-QUIRK-8 on;
    /// off, f being water, in k's); none placed, g above 0, a guard monster in the entrance's
    /// column ([`Connect::guard`]). Made at this end only.
    // rule: RMG-CON-015, RMG-CON-019, RMG-CON-020
    fn by_shipyard(&mut self, k: usize, f: usize, row: &Connection) -> [bool; 2] {
        let gens = self.input.gens;
        let (g, h) = (&gens[k], &gens[f]);
        let z = g.position[2];
        if z != h.position[2] {
            return [false, false];
        }
        let Some(prototype) = self.prototype(
            SHIPYARDS as usize,
            SITE_SHIPYARD_PROTOTYPE,
            ObjectFault::NoShipyard,
        ) else {
            return [false, false];
        };
        let (a, b) = (self.input.zones[g.zone].id, self.input.zones[h.zone].id);
        let place = self.place_zone(k);
        let height = self.cells.size().1;
        let [x0, y0, x1, y1] = g.bounds;
        let mut sites: Vec<[i32; 3]> = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                // The box is on the map.
                let c = self.cells.clamped(x, y, z);
                if c.zone_index() != a || c.flooded_by() != b {
                    continue;
                }
                if c.tile_data & BOAT != 0 {
                    return [true, false];
                }
                if c.land() == u32::from(WATER) || y.wrapping_add(1) >= height {
                    continue;
                }
                for u in x..=x.wrapping_add(2) {
                    let at = [u, y, z];
                    let fits = self
                        .input
                        .objects
                        .can_place(self.cells, prototype, at, place)
                        && site_fits(self.cells, at).unwrap_or_else(|fault| {
                            self.input.objects.fail(fault);
                            false
                        });
                    if fits && (self.input.shipyard_sites_repeated || !sites.contains(&at)) {
                        sites.push(at);
                    }
                }
            }
        }
        if sites.is_empty() {
            return [false, false];
        }
        let objects = &mut *self.input.objects;
        objects.created(prototype);
        // `rand()` is at most 0x7FFF: an unsigned division.
        let at = sites[self.stream.draw(SITE_SHIPYARD_SITE) as usize % sites.len()];
        objects.add(self.cells, prototype, at);
        let shape = objects.prototypes()[prototype].shape;
        let [x, y, _] = at;
        let entrance = [
            x.wrapping_sub(shape.entrance[0]),
            y.wrapping_sub(shape.entrance[1]),
            z,
        ];
        self.input.road_targets.push(entrance);
        let below = y.wrapping_add(1);
        for u in x.wrapping_sub(shape.width).wrapping_add(1)..=x {
            // On the map: the footprint test keeps x at least the width less 1, the site test
            // the row below on the map.
            let c = self.cells.clamped_mut(u, below, z);
            if c.pending_guard & 1 == 0 {
                c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
            }
            self.out.passages[k].push([u, below]);
        }
        // Its site's water side is still water: one floods.
        boat_from_yard(self.cells, at);
        // The guards' row is the anchor's below (0x541FAA, 0x541FE6), the entrance's below for an
        // entrance on the anchor's row.
        let mut value = self.value(row);
        let ex = entrance[0];
        if row.border_guard {
            // The tent in the far zone generator's zone as the original passes it (0x541FA1); a
            // flagged connection's is a template zone, never water (RMG-QUIRK-8 retired).
            if self
                .border_guard([ex.wrapping_sub(1), below, z], 3, f)
                .is_some()
            {
                value = 0;
            }
        }
        if value > 0 {
            self.guard([ex, below, z], k, value);
        }
        [true, false]
    }

    /// `rmg_connection_by_gate` 0x542080 between zone generators `k` and `f` for the connection
    /// `row`: refused on one level, for k on water, or when their boxes do not overlap. A gate
    /// prototype drawn first (0x5421BC, [`ObjectFault::NoGate`] without one). Over the overlap
    /// row by row, the (x, y) of k's zone on k's level and of f's on f's, whose sum of the two
    /// cells' object distances (+0x20 bits 0-15, §2.1's flood) is at least the greatest kept
    /// (from 0) and where `rmg_map_can_place` allows the prototype on both levels (in k's zone,
    /// then f's); a greater sum empties them; none: refused. One drawn (0x542387, unsigned); a
    /// gate created and placed there on k's level, then one on f's; the entrance (x, y) into
    /// k's +0x404 and f's; the cell below the entrance kept free on each level ([`keep_below`]).
    /// Its guards: with the Border Guard flag one below the entrance on k's level, the tent in
    /// f's zone, then one on f's level, the tent in k's ([`Connect::two_guards`]); none placed, g
    /// above 0, a guard monster below each entrance, k's level first ([`Connect::guard`]). Made
    /// at both ends.
    // rule: RMG-CON-016, RMG-CON-019, RMG-CON-020
    fn by_gate(&mut self, k: usize, f: usize, row: &Connection) -> [bool; 2] {
        let gens = self.input.gens;
        let (g, h) = (&gens[k], &gens[f]);
        let (kz, fz) = (g.position[2], h.position[2]);
        if kz == fz || g.terrain == i32::from(WATER) {
            return [false, false];
        }
        let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (g.bounds, h.bounds);
        let (x0, y0, x1, y1) = (ax0.max(bx0), ay0.max(by0), ax1.min(bx1), ay1.min(by1));
        if x0 >= x1 || y0 >= y1 {
            return [false, false];
        }
        let Some(prototype) = self.prototype(GATES, SITE_GATE_PROTOTYPE, ObjectFault::NoGate)
        else {
            return [false, false];
        };
        let (a, b) = (self.input.zones[g.zone].id, self.input.zones[h.zone].id);
        let (near, far) = (self.place_zone(k), self.place_zone(f));
        let mut best = 0u32;
        let mut sites: Vec<[i32; 2]> = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                // The overlap is on the map.
                let c = self.cells.clamped(x, y, kz);
                if c.zone_index() != a {
                    continue;
                }
                let d = self.cells.clamped(x, y, fz);
                if d.zone_index() != b {
                    continue;
                }
                let sum = (c.zone & 0xFFFF) + (d.zone & 0xFFFF);
                if sum < best {
                    continue;
                }
                let objects = &mut *self.input.objects;
                if !objects.can_place(self.cells, prototype, [x, y, kz], near)
                    || !objects.can_place(self.cells, prototype, [x, y, fz], far)
                {
                    continue;
                }
                if sum > best {
                    sites.clear();
                    best = sum;
                }
                sites.push([x, y]);
            }
        }
        if sites.is_empty() {
            return [false, false];
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        let [x, y] = sites[self.stream.draw(SITE_GATE_SITE) as usize % sites.len()];
        let objects = &mut *self.input.objects;
        for z in [kz, fz] {
            objects.created(prototype);
            objects.add(self.cells, prototype, [x, y, z]);
        }
        let [dx, dy] = objects.prototypes()[prototype].shape.entrance;
        let (ex, ey) = (x.wrapping_sub(dx), y.wrapping_sub(dy));
        self.out.passages[k].push([ex, ey]);
        self.out.passages[f].push([ex, ey]);
        let mut value = self.value(row);
        for z in [kz, fz] {
            keep_below(self.cells, self.input.objects, [ex, ey, z]);
        }
        let (p, q) = ([ex, ey.wrapping_add(1), kz], [ex, ey.wrapping_add(1), fz]);
        if row.border_guard && self.two_guards([(p, f), (q, k)], false) {
            value = 0;
        }
        if value > 0 {
            self.guard(p, k, value);
            self.guard(q, f, value);
        }
        [true, true]
    }

    /// `rmg_object_place_in_zone` 0x542930: `prototype` at random in zone generator `g`'s zone.
    /// The anchors (x, y) of g's box from its least x plus the footprint's width less 1 and its
    /// least y plus its height less 1, row by row, on g's level, whose cell is of g's zone (its
    /// zone byte g's zone's id; read unchecked, on the map for a footprint of a column and a row
    /// at least) and where `rmg_map_can_place` allows it (in g's zone); none: nothing, no draw.
    /// One `rand() %` them (0x542A8F, unsigned); the object created (its use count raised: the
    /// original creates it before and its deleting on failure lowers it again) and placed
    /// through the generator's slot 1. Its index among the placed objects and its anchor.
    // rule: RMG-CON-017
    fn place_in_zone(&mut self, prototype: usize, g: usize) -> Option<(usize, [i32; 3])> {
        let place = self.place_zone(g);
        let zone = &self.input.gens[g];
        let ([x0, y0, x1, y1], z) = (zone.bounds, zone.position[2]);
        let shape = self.input.objects.prototypes()[prototype].shape;
        let mut sites: Vec<[i32; 3]> = Vec::new();
        for y in y0.wrapping_add(shape.height).wrapping_sub(1)..y1 {
            for x in x0.wrapping_add(shape.width).wrapping_sub(1)..x1 {
                let at = [x, y, z];
                if self
                    .cells
                    .get(x, y, z)
                    .is_some_and(|c| c.zone_index() == place.id)
                    && self
                        .input
                        .objects
                        .can_place(self.cells, prototype, at, place)
                {
                    sites.push(at);
                }
            }
        }
        if sites.is_empty() {
            return None;
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        let at = sites[self.stream.draw(SITE_ZONE_OBJECT_CELL) as usize % sites.len()];
        let objects = &mut *self.input.objects;
        objects.created(prototype);
        Some((objects.add(self.cells, prototype, at), at))
    }

    /// A monolith of `prototype` placed in zone generator `g`'s zone ([`Connect::place_in_zone`]):
    /// listed in +0x14C0 (`one_way`) or +0x14D0, its anchor's (x, y) into g's +0x404. Its anchor;
    /// none when no position fits.
    fn monolith(&mut self, prototype: usize, g: usize, one_way: bool) -> Option<[i32; 3]> {
        let (object, at) = self.place_in_zone(prototype, g)?;
        if one_way {
            self.out.one_way.push(object);
        } else {
            self.out.two_way.push(object);
        }
        self.out.passages[g].push([at[0], at[1]]);
        Some(at)
    }

    /// `rmg_connection_by_monoliths` 0x542CE0 between the land zone generators `k` and `f` (pass
    /// 2 calls it for f on land, k being; its own test of both, 0x542D0B, is not ported) for the
    /// connection `row` with the monolith index i (`index`). i below the two-way prototypes'
    /// count n45 takes two-way prototype i (class group 45) for both ends; else one-way channel
    /// j = i − n45: entrance and exit prototypes j (class groups 43 and 44, whose subclasses
    /// agree in the shipped tables). Without any monolith prototype the original reads class
    /// 43's empty vector ([`ObjectFault::NoMonolith`]), with fewer exits than entrances past the
    /// exits' ([`ObjectFault::Prototype`]): nothing placed. The guard value g
    /// ([`Connect::value`]; the inline copy at 0x542D80 is [`guard_value`]'s). An entrance in
    /// k's zone ([`Connect::monolith`]), then with the Border Guard flag its Border Guard
    /// ([`Connect::monolith_border_guard`], the tent in f's zone; once placed g is 0), then, g
    /// above 0, a guard monster below its anchor ([`Connect::guard`]); the same in f's zone, the
    /// tent in k's, its Border Guard tried after the first was placed too (RMG-QUIRK-7 on) or only
    /// when it was not (off); for one-way an exit in k's
    /// zone, then one in f's, unguarded. A monolith that finds no position is skipped. So a
    /// one-way connection is one channel whose entrances lead to either exit, its own zone's
    /// among them (RMG-QUIRK-26 on). Off (`monolith_channels_shared` clear), a one-way connection
    /// whose channel j is not the last takes the next, j + 1, for f's entrance and k's exit:
    /// each entrance leads to the other zone's exit alone; at the last channel (no next one free
    /// in the cycle) it keeps one. Returns the indices it took: 2 then, else 1.
    // rule: RMG-CON-017, RMG-CON-019, RMG-CON-020
    fn by_monoliths(&mut self, k: usize, f: usize, row: &Connection, index: usize) -> usize {
        let objects = &mut *self.input.objects;
        let two_way = objects.group(TWO_WAY);
        let mut used = 1;
        let (entrances, exits) = if let Some(&p) = two_way.get(index) {
            ([p, p], None)
        } else {
            let j = index.wrapping_sub(two_way.len());
            let Some(&entrance) = objects.group(ONE_WAY).get(j) else {
                objects.fail(ObjectFault::NoMonolith);
                return used;
            };
            let Some(&exit) = objects.group(EXITS).get(j) else {
                objects.fail(ObjectFault::Prototype);
                return used;
            };
            let next = j.wrapping_add(1);
            let back = match (
                self.input.monolith_channels_shared,
                objects.group(ONE_WAY).get(next),
                objects.group(EXITS).get(next),
            ) {
                (false, Some(&e), Some(&x)) => {
                    used = 2;
                    [e, x]
                }
                _ => [entrance, exit],
            };
            ([entrance, back[0]], Some([back[1], exit]))
        };
        let mut value = self.value(row);
        let mut guarded = false;
        for ((g, tent), prototype) in [(k, f), (f, k)].into_iter().zip(entrances) {
            let Some([x, y, z]) = self.monolith(prototype, g, exits.is_some()) else {
                continue;
            };
            if row.border_guard
                && (!guarded || self.input.border_guard_both_sides)
                && self.monolith_border_guard([x, y, z], tent)
            {
                guarded = true;
                value = 0;
            }
            if value > 0 {
                self.guard([x, y.wrapping_add(1), z], g, value);
            }
        }
        for (g, prototype) in [k, f].into_iter().zip(exits.into_iter().flatten()) {
            self.monolith(prototype, g, true);
        }
        used
    }

    /// `rmg_monolith_border_guard` 0x542B00 before a monolith anchored at (x, y, z): the zones'
    /// free cells joined again first ([`join`]: every zone flooded anew, the pending Border Guards
    /// a carve crosses placed; a zone generator without an empty cell before any had one a fault,
    /// [`ObjectFault::NoEmptyCell`]), whatever the colour. Then by the anchor's own cost (+0x1C
    /// bits 0-15): 30000 or more, none; above 0, the guard at its cell back by the flood (+0x10
    /// to +0x18); 0, at the first of [`MONOLITH_STEPS`] around it of the anchor's zone byte and
    /// kept free (bit 27), else at (x, y + 1). One Border Guard there ([`Connect::border_guard`],
    /// the tent in zone generator `tent`'s zone); placed, the five cells of [`MONOLITH_STEPS`]
    /// around the anchor marked with its pending colour ([`pend_at`]): as read whatever they hold
    /// (0x542C52 to 0x542CBB, the guard's own cell among them, so step 9's carve can place a
    /// second guard there), with RMG-QUIRK-27's flag off (the colour set) only those holding no
    /// object. The five are read and written unchecked: off the map a fault
    /// ([`ObjectFault::Outside`], RMG-QUIRK-4; the original's row wraps), passed. Whether a guard
    /// was placed.
    // rule: RMG-CON-019
    fn monolith_border_guard(&mut self, [x, y, z]: [i32; 3], tent: usize) -> bool {
        if let Err(zone) = join(self.stream, self.input.gens, self.input.objects, self.cells) {
            self.input.objects.fail(ObjectFault::NoEmptyCell { zone });
        }
        // The anchor is on the map, its zone generator's box's.
        let c = *self.cells.clamped(x, y, z);
        let cost = c.near_cost();
        if cost >= REACHED {
            return false;
        }
        let mut at = [x, y.wrapping_add(1), z];
        if cost > 0 {
            at = c.previous;
        } else {
            for [dx, dy] in MONOLITH_STEPS {
                let (u, v) = (x.wrapping_add(dx), y.wrapping_add(dy));
                let Some(n) = self.cells.get(u, v, z) else {
                    self.input.objects.fail(ObjectFault::Outside);
                    continue;
                };
                if n.zone_index() == c.zone_index() && n.tile_data & KEPT != 0 {
                    at = [u, v, z];
                    break;
                }
            }
        }
        let Some(colour) = self.border_guard(at, 1, tent) else {
            return false;
        };
        // RMG-QUIRK-27 fixed (E14 T7e, agent decision): with the colour set the marks skip a
        // cell holding an object (the guard's own among them), as the gates' and the land ring's
        // do, so step 9's carve places no second Border Guard on the first's cell.
        let empty = !self.input.keymaster_colour_unset;
        for [dx, dy] in MONOLITH_STEPS {
            let cell = [x.wrapping_add(dx), y.wrapping_add(dy), z];
            pend_at(self.cells, self.input.objects, cell, colour, empty);
        }
        true
    }
}

/// `rmg_zone_connections_make` 0x543240: the crossing cells ([`crossings`]), then pass 1 and
/// pass 2 ([`Connect::pass_1`], [`Connect::pass_2`]) over each template zone's list.
// rule: RMG-CON-013
pub(crate) fn connect<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &mut PlanInput<'_>,
    cells: &mut Cells,
) -> Connected {
    let mut work = Connect::new(stream, input, cells);
    work.pass_1();
    work.pass_2();
    work.out
}

#[cfg(test)]
mod tests;
