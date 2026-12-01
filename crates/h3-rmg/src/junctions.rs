//! Step 7, the junction zones (`rmg_generate_map` 0x549B6A to 0x549BA5: per zone generator in
//! order, of a template zone of type 3 and not of water terrain, `rmg_junction_zone_paths`
//! 0x5446A0; survey `docs/rules/surveys/E14-generator.md` §2.4, "Step 7, junctions"): a junction
//! zone starts full (every empty land cell of its zone an obstacle), then its passage points
//! (step 6's +0x404) are joined by jagged free paths (`rmg_junction_path_draw` 0x5443A0), each
//! to the cell its zone's cost flood leads it back to. Step 7 places no object.

use alloc::vec;
use alloc::vec::Vec;

use crate::cells::{Cells, KEPT, OBSTACLES};
use crate::generate::{GenerateError, Stream, Trace};
use crate::layout::{ZoneGenerator, trunc_sqrt};
use crate::objects::Objects;
use crate::painter::WATER;
use crate::part::{Zone, ZoneKind};
use crate::plan::join::cost_flood;
use crate::plan::{around, pending};

/// The call site of a junction path's displacement draw (`rmg_junction_path_draw`,
/// `rmg_junction_jitter_draw`): `rand() %` min(L, the zone's size) per segment split with L > 1.
pub const SITE_JUNCTION_JITTER: u32 = 0x0054_44B4;

/// The greatest cost (+0x1C bits 0-15) a later passage point is joined from: one above it (the
/// reset 32000) is a point the flood never reached.
const JOINED: u32 = 30_000;

/// The cost of a cell reset by step 7 (+0x1C bits 0-15).
const RESET_COST: u32 = 32_000;

/// Why step 7 cannot join a junction zone's passage points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JunctionFault {
    /// A path's segment longer than one cell in a zone of size 0 or less: the original's
    /// `rand() % 0` (0x5444B4) for size 0 (RMG-QUIRK-3).
    Size,
    /// A passage point off the map, or a walk back from one that leaves the map (a cell of cost
    /// above 0 whose flood never reached it, its previous cell -1): the original reads outside
    /// the cells (RMG-QUIRK-4).
    Outside,
}

/// What step 7 reads besides the stream and the map.
#[derive(Debug, Clone, Copy)]
pub(crate) struct JunctionInput<'a> {
    /// The kept template's zones (step 2's water zones appended).
    pub zones: &'a [Zone],
    /// The zone generators.
    pub gens: &'a [ZoneGenerator],
    /// Per zone generator its passage points (+0x404, step 6's).
    pub passages: &'a [Vec<[i32; 2]>],
    /// The placed objects and their classes' object settings (the cost floods).
    pub objects: &'a Objects,
}

/// `rmg_junction_path_draw` 0x5443A0's mark of the step's start `p` on level `z`: the cell at p
/// clamped to the map, when of the zone `id`, is kept free (bit 27 set, 26 cleared) unless its
/// +0x2C bit 0, and the cells of its 3 × 3 clamped to the map of the zone `id` without +0x2C bit
/// 0 lose bit 26.
// rule: RMG-OBS-002
fn mark(cells: &mut Cells, [x, y]: [i32; 2], z: i32, id: i32) {
    let (w, h, _) = cells.size();
    let (x, y) = (x.max(0).min(w - 1), y.max(0).min(h - 1));
    let c = cells.clamped_mut(x, y, z);
    if c.zone_index() != id {
        return;
    }
    if !pending(c.pending_guard) {
        c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
    }
    for (u, v) in around(w, h, x, y) {
        let n = cells.clamped_mut(u, v, z);
        if n.zone_index() == id && !pending(n.pending_guard) {
            n.tile_data &= !OBSTACLES;
        }
    }
}

/// `rmg_junction_path_draw` 0x5443A0 from `from` to `to` on the zone generator `g`'s level, its
/// zone `id`: a stack of points holding `to`, the step's start p from `from`. The top q popped:
/// with the midpoint m = ((qx + px + 1) / 2, (qy + py + 1) / 2) (truncating) equal to p or q, p
/// is marked ([`mark`]) and q becomes p; else, with the normal n = (−(qy − py), qx − px) and
/// L = trunc(|n|) (`vector_length_int`), when L > 1 the midpoint moves by (s × nx / L,
/// s × ny / L), s = `rand() %` M − M / 2 with M = min(L, g's size) (0x5444B4, signed), and q then
/// m are pushed. `to` itself is never marked (the last step's 3 × 3 holds it).
///
/// # Errors
///
/// [`JunctionFault::Size`]: M is 0 (a zone of size 0; the original's `rand() % 0`).
// rule: RMG-OBS-002
fn path<T: Trace>(
    stream: &mut Stream<'_, T>,
    cells: &mut Cells,
    g: &ZoneGenerator,
    id: i32,
    from: [i32; 2],
    to: [i32; 2],
) -> Result<(), JunctionFault> {
    let z = g.position[2];
    let half = |a: i32, b: i32| a.wrapping_add(b).wrapping_add(1) / 2;
    let mut stack = vec![to];
    let mut p = from;
    while let Some(q) = stack.pop() {
        let mut mid = [half(q[0], p[0]), half(q[1], p[1])];
        if mid == p || mid == q {
            mark(cells, p, z, id);
            p = q;
            continue;
        }
        let n = [
            q[1].wrapping_sub(p[1]).wrapping_neg(),
            q[0].wrapping_sub(p[0]),
        ];
        let l = trunc_sqrt(
            n[0].wrapping_mul(n[0])
                .wrapping_add(n[1].wrapping_mul(n[1])),
        );
        if l > 1 {
            let m = g.size.min(l);
            if m == 0 {
                return Err(JunctionFault::Size);
            }
            // `rand()` is at most 0x7FFF; `idiv` truncates toward zero.
            let r = (stream.draw(SITE_JUNCTION_JITTER) as i32).wrapping_rem(m);
            let s = r.wrapping_sub(m / 2);
            mid[0] = mid[0].wrapping_add(s.wrapping_mul(n[0]) / l);
            mid[1] = mid[1].wrapping_add(n[1].wrapping_mul(s) / l);
        }
        stack.push(q);
        stack.push(mid);
    }
    Ok(())
}

/// From the passage point `p` on level `z`, the cells it was entered from (+0x10 to +0x18) back
/// to the first of cost 0 (+0x1C bits 0-15): its (x, y).
///
/// # Errors
///
/// [`JunctionFault::Outside`]: a previous cell off the map (the original reads outside the
/// cells).
fn joined(cells: &Cells, [x, y]: [i32; 2], z: i32) -> Result<[i32; 2], JunctionFault> {
    let mut at = cells.get(x, y, z).ok_or(JunctionFault::Outside)?;
    loop {
        let [u, v, w] = at.previous;
        at = cells.get(u, v, w).ok_or(JunctionFault::Outside)?;
        if at.near_cost() == 0 {
            return Ok([u, v]);
        }
    }
}

/// `rmg_junction_zone_paths` 0x5446A0 for the zone generator `g` of the zone `id`, its passage
/// points `passages`: on its level over its box row by row, every cell of zone byte `id` not of
/// water gets its own cost reset (+0x1C bits 0-15 32000, +0x10 to +0x18 -1) and, holding no
/// object and without +0x2C bit 0, is made an obstacle (bit 26 set, 27 cleared). With a passage
/// point, the first seeds a cost flood (RMG-CON-010, not water's); each later one of cost 1 to
/// 30000 gets a [`path`] to the cell of cost 0 its flood leads back to ([`joined`]) and a cost
/// flood from it; one of cost 0 (joined already) or above 30000 (unreached) is left.
///
/// # Errors
///
/// [`JunctionFault`]: a zone of size 0 (RMG-QUIRK-3) or a read off the map (RMG-QUIRK-4).
// rule: RMG-OBS-001, RMG-OBS-002
fn junction<T: Trace>(
    stream: &mut Stream<'_, T>,
    objects: &Objects,
    cells: &mut Cells,
    g: &ZoneGenerator,
    id: i32,
    passages: &[[i32; 2]],
) -> Result<(), JunctionFault> {
    let [x0, y0, x1, y1] = g.bounds;
    let z = g.position[2];
    for y in y0..y1 {
        for x in x0..x1 {
            let empty = cells.objects_at(x, y, z).is_empty();
            let c = cells.clamped_mut(x, y, z);
            if c.zone_index() != id || c.land() == u32::from(WATER) {
                continue;
            }
            c.movement = (c.movement & 0xFFFF_0000) | RESET_COST;
            c.previous = [-1; 3];
            if empty && !pending(c.pending_guard) {
                c.tile_data = (c.tile_data & !KEPT) | OBSTACLES;
            }
        }
    }
    let Some((&[x, y], later)) = passages.split_first() else {
        return Ok(());
    };
    // The original resets the seed's cost and previous cell, as the flood does.
    cells.get(x, y, z).ok_or(JunctionFault::Outside)?;
    cost_flood(cells, objects, [x, y, z], false);
    for &p in later {
        let cost = cells
            .get(p[0], p[1], z)
            .ok_or(JunctionFault::Outside)?
            .near_cost();
        if !(1..=JOINED).contains(&cost) {
            continue;
        }
        let to = joined(cells, p, z)?;
        path(stream, cells, g, id, p, to)?;
        cost_flood(cells, objects, [p[0], p[1], z], false);
    }
    Ok(())
}

/// Step 7 (`rmg_generate_map` 0x549B6A): per zone generator in order whose template zone is a
/// junction (type 3) and whose terrain is not water, its junction paths ([`junction`]).
///
/// # Errors
///
/// [`GenerateError::Junction`]: the first zone generator's fault (RMG-QUIRK-3, -4).
// rule: RMG-OBS-001
pub(crate) fn junctions<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &JunctionInput<'_>,
    cells: &mut Cells,
) -> Result<(), GenerateError> {
    for (k, g) in input.gens.iter().enumerate() {
        let Some(zone) = input
            .zones
            .get(g.zone)
            .filter(|zone| zone.kind == ZoneKind::Junction && g.terrain != i32::from(WATER))
        else {
            continue;
        };
        let passages = input.passages.get(k).map_or(&[][..], |p| p.as_slice());
        junction(stream, input.objects, cells, g, zone.id, passages)
            .map_err(|fault| GenerateError::Junction { zone: k, fault })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
