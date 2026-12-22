//! The lab's hooks in steps 2 and 3 (feature `lab`, off in play; E30's research for increment 3):
//! a border bent on its way, a level's cells redrawn after the fills, an island's land after its
//! coast. A trace that answers nothing leaves the original's map.

use alloc::vec::Vec;

use super::{Level, PartitionFault, SITE_BORDER_JITTER, Triangulation, Vertex};
use crate::cells::Cells;
use crate::generate::{Stream, Trace};
use crate::layout::{ZoneGenerator, trunc_sqrt};
use crate::part::Zone;
use crate::settings::Water;
use crate::template::KeptConnection;

/// +0x28 bit 28, the land bit.
const LAND: u32 = 1 << 28;

/// What the lab's borders are made from ([`Trace::sites`], [`Trace::redraw`]).
#[derive(Debug, Clone, Copy)]
pub struct LabPartition<'a> {
    /// The template's zones, step 2's water zones so far appended.
    pub zones: &'a [Zone],
    /// The connections, step 2's appended (none in step 3).
    pub connections: &'a [KeptConnection],
    /// The zone generators, the water zones' appended.
    pub gens: &'a [ZoneGenerator],
    /// The map's side.
    pub side: i32,
    /// Its levels.
    pub levels: i32,
    /// Its water.
    pub water: Water,
    /// The step: 2 the partition's end, 3 the islands' land.
    pub step: u8,
}

/// A site of a level's triangulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabSite {
    /// Its cell, off the map too.
    pub at: [i32; 2],
    /// Its zone generator (none: the underground's points).
    pub zone: Option<usize>,
}

/// A cell as steps 2 and 3 leave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabCell {
    /// Its zone's id (0xFF none).
    pub zone: u8,
    /// Whether it is land.
    pub land: bool,
}

/// The cells handed to the trace and what it changed written back.
pub(crate) fn redraw<T: Trace>(
    stream: &mut Stream<'_, T>,
    (zones, connections, gens): (&[Zone], &[KeptConnection], &[ZoneGenerator]),
    water: Water,
    step: u8,
    cells: &mut Cells,
) {
    if !stream.lab().redraws() {
        return;
    }
    let (side, _, levels) = cells.size();
    let input = LabPartition {
        zones,
        connections,
        gens,
        side,
        levels,
        water,
        step,
    };
    let mut now: Vec<LabCell> = (cells.cells().iter())
        .map(|c| LabCell {
            zone: c.zone_byte(),
            land: c.is_land(),
        })
        .collect();
    stream.lab().redraw(input, &mut now);
    for (c, n) in cells.cells_mut().iter_mut().zip(now) {
        c.zone = c.zone & 0xFF00_FFFF | u32::from(n.zone) << 16;
        c.tile_data = c.tile_data & !LAND | if n.land { LAND } else { 0 };
    }
}

impl<T: Trace> Level<'_, '_, '_, T> {
    /// The level's triangulation finished, its sites handed to the trace first: the weights it
    /// answers make it anew, a power diagram's.
    pub(super) fn weigh(&mut self) {
        if !self.stream.lab().redraws() {
            self.tri.finish();
            return;
        }
        let mut sites: Vec<LabSite> = Vec::new();
        for &e in self.tri.records() {
            let v = self.tri.origin(e);
            let site = LabSite {
                at: [v.x, v.y],
                zone: v.data,
            };
            // The frame's corners too: they are far off.
            if !sites.contains(&site) {
                sites.push(site);
            }
        }
        let input = LabPartition {
            zones: self.zones,
            connections: self.connections,
            gens: self.gens,
            side: self.cells.size().0,
            levels: self.input.levels,
            water: self.input.water,
            step: 2,
        };
        let weights = self.stream.lab().sites(input, &sites);
        if weights.is_empty() {
            self.tri.finish();
        } else {
            let of = sites.iter().zip(weights).map(|(s, w)| (s.at, w)).collect();
            self.tri = Triangulation::weighted(of);
            for s in &sites {
                self.tri.insert(Vertex {
                    x: s.at[0],
                    y: s.at[1],
                    data: s.zone,
                });
            }
            self.tri.finish_weighted();
        }
    }

    /// The middle of zone generator `g`'s cell, whose corners all lie around it: with weights its
    /// centre may stand outside.
    pub(super) fn middle(&self, g: usize) -> Option<[i32; 2]> {
        let corners = self.out.polygons.get(g)?;
        let n = i32::try_from(corners.len()).ok().filter(|&n| n > 0)?;
        Some([0, 1].map(|k| corners.iter().map(|c| c[k]).sum::<i32>() / n))
    }

    /// [`Level::jagged`] with the trace's bend: the first split's middle moved by it too, away from
    /// the first zone's centre, each half's by a quarter of it and so on (a parabola's sagittas).
    pub(super) fn bent(
        &mut self,
        zones: (usize, Option<usize>),
        [a, b]: [[i32; 2]; 2],
        index: u8,
        limit: i32,
    ) {
        let bend = self.stream.lab().bend(zones, [a, b]);
        let [cx, cy, _] = self.gens[zones.0].position;
        // The normal of a split, (−dy, dx), points out of the first zone or into it.
        let out = (a[1] - b[1]) * (a[0] + b[0] - 2 * cx) + (b[0] - a[0]) * (a[1] + b[1] - 2 * cy);
        let (w, h, _) = self.cells.size();
        let land = self.land();
        let mut current = a;
        let mut stack = alloc::vec![(b, if out < 0 { -bend } else { bend })];
        while let Some((end, bend)) = stack.pop() {
            let half = |u: i32, v: i32| u.wrapping_add(v).wrapping_add(1) / 2;
            let mut mid = [half(end[0], current[0]), half(end[1], current[1])];
            if mid == current || mid == end {
                let x = current[0].max(0).min(w.wrapping_sub(1));
                let y = current[1].max(0).min(h.wrapping_sub(1));
                self.cells.clamped_mut(x, y, self.z).mark(index, land);
                current = end;
                continue;
            }
            let dy = end[1].wrapping_sub(current[1]);
            let dx = end[0].wrapping_sub(current[0]);
            let l = trunc_sqrt(dy.wrapping_mul(dy).wrapping_add(dx.wrapping_mul(dx)));
            if l > 1 {
                let k = limit.min(l);
                if k == 0 {
                    self.fail(PartitionFault::Limit);
                    return;
                }
                let r = (self.stream.draw(SITE_BORDER_JITTER) as i32).wrapping_rem(k);
                let shift = r.wrapping_sub(k / 2);
                mid[0] = mid[0].wrapping_add(shift.wrapping_mul(dy.wrapping_neg()) / l);
                mid[1] = mid[1].wrapping_add(dx.wrapping_mul(shift) / l);
                if bend != 0 {
                    mid[0] -= bend * dy / (16 * l);
                    mid[1] += bend * dx / (16 * l);
                }
            }
            stack.push((end, bend / 4));
            stack.push((mid, bend / 4));
        }
    }
}
