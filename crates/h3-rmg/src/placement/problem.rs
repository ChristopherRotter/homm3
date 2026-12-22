//! What a layout is made for, and a layout: positions in 1/256 of a cell, a level per zone and one
//! common factor of the zones' sizes (E30, ADR-0032 points 2 and 6).
//!
//! The bounds the model's products rest on: a map's side is at most 144 cells
//! ([`crate::MapSize`]), 36 864 units, under 2^15.2; a template has at most [`MAX_ZONES`] zones
//! (`RmgRuleset::compile` refuses more), each with eight of step 2's points.

use alloc::vec::Vec;

use h3_kernel::Rng;

use super::{Placement, PlacementInput};
use crate::layout::UNDERGROUND_TOWNS;
use crate::part::{MAX_ZONES, Zone, ZoneKind};
use crate::sea::bare_size;
use crate::settings::Water;
use crate::starts::Starts;

/// A map cell in the model's units.
pub const UNIT: i32 = 256;
/// The greatest factor of the sizes, in 1/256: at 4 the greatest zone's size is 460 cells, past
/// what step 2's points and borders can tell apart.
pub const MOST_FACTOR: i32 = 4 * UNIT;
/// How far a zone's centre keeps from the map's edge, in cells: step 2 draws a border along the
/// edge, and a fill that starts on it leaves the zone empty (RMG-QUIRK-25).
const EDGE_ROOM: i32 = 3;
/// The sizes' factor's least and greatest value.
pub const FACTORS: [i32; 2] = [UNIT / 4, UNIT * 5 / 4];
/// The greatest side of a map, in cells ([`crate::MapSize`]).
const MOST_SIDE: i32 = 144;
/// A base size from which on a zone keeps step 2's points off the whole map: 0.8 of it is longer
/// than any way from a zone to a point (at most 408 cells).
const FAR_BASE: i32 = 1024;
/// The bits a base size keeps for the demands: with 12, all zones' demands stay under 2^31.
const BASE_BITS: u32 = 12;

/// What a layout is made for.
#[derive(Debug, Clone)]
pub struct Problem {
    /// The map's side, in cells.
    pub cells: i32,
    /// Its side, in units.
    pub side: i32,
    /// Its levels, 1 or 2.
    pub levels: usize,
    /// Its water.
    pub water: Water,
    /// Per zone its base size, in template units (RMG-QUIRK-14), at most 1 024.
    pub base: Vec<i32>,
    /// Per zone its demand for land, the square of its base size (RMG-AIM-006), at least 1; the
    /// bases are halved together until each fits 12 bits (no template of the original's needs it).
    pub demand: Vec<i64>,
    /// The radius of the disc its demand asks for, in units: the discs together cover the map.
    pub radius: Vec<i32>,
    /// The connections between two different zones.
    pub links: Vec<[u8; 2]>,
    /// Whether a zone may stand on level 1.
    pub anywhere: Vec<bool>,
    /// The sea's target, level 0's share of water in ten-thousandths (RMG-AIM-012), 0 for a map
    /// meant dry; none without water.
    pub sea: Option<u16>,
    /// The zones the players start in (RMG-AIM-013).
    pub starts: Starts,
    /// Whether a zone keeps step 2's points off by its base ([`PlacementInput::partition_units`]).
    pub partition_units: bool,
}

impl Problem {
    /// The problem of `input`, its sea's target `sea` ([`Problem::sea`]).
    // rule: RMG-ZON-004, RMG-AIM-006
    pub fn new(input: &PlacementInput<'_>, sea: Option<u16>) -> Self {
        let zones = &input.zones[..input.zones.len().min(MAX_ZONES)];
        let raw = |z: &Zone| z.base_size.max(1);
        let most = zones.iter().map(raw).max().unwrap_or(1);
        let shift = (i32::BITS - most.leading_zeros()).saturating_sub(BASE_BITS);
        let demand: Vec<i64> = (zones.iter())
            .map(|z| i64::from(raw(z) >> shift).pow(2).max(1))
            .collect();
        let sum: i64 = demand.iter().sum();
        let levels = input.levels.clamp(1, 2);
        let side = input.side.clamp(1, MOST_SIDE);
        // A demand times this: at most 2^24 × 2^15.4 × 2^16 × 2^6.9 = 2^62.3; π is 355 / 113, as in
        // the zones' spread (RMG-AIM-008).
        let area = i64::from(side * side * levels) * i64::from(UNIT * UNIT) * 113;
        let start = |z: &Zone| matches!(z.kind, ZoneKind::HumanStart | ZoneKind::ComputerStart);
        let underground = |k: usize| {
            (input.town_types.get(k)).is_some_and(|town| UNDERGROUND_TOWNS.contains(town))
        };
        Self {
            cells: side,
            side: side * UNIT,
            levels: if levels == 2 { 2 } else { 1 },
            water: input.water,
            sea,
            starts: Starts::new(zones, input.connections, input.positions),
            partition_units: input.partition_units,
            base: zones.iter().map(|z| raw(z).min(FAR_BASE)).collect(),
            radius: (demand.iter())
                .map(|d| (d * area / (355 * sum)).isqrt() as i32)
                .collect(),
            demand,
            links: (input.connections.iter())
                .map(|c| c.zones)
                .filter(|&[a, b]| a != b && a.max(b) < zones.len())
                .map(|ends| ends.map(|k| k as u8))
                .collect(),
            anywhere: (zones.iter().enumerate())
                .map(|(k, z)| levels == 2 && (!start(z) || underground(k)))
                .collect(),
        }
    }

    /// The number of zones.
    pub fn zones(&self) -> usize {
        self.base.len()
    }

    /// Whether step 2 adds its points on `level` (RMG-ZON-010, -011): on level 1, and on level 0
    /// with water.
    pub fn has_points(&self, level: u8) -> bool {
        level == 1 || self.water != Water::None
    }

    /// Whether the map is meant dry: its zones' sizes on level 0 keep it so ([`Problem::size`]). Not
    /// with islands: they have their shallows whatever the sizes, so there the factor is searched.
    pub fn dry(&self) -> bool {
        self.sea == Some(0) && self.water == Water::Normal
    }

    /// Whether the search may change the sizes' factor: it steers the sea, where there is one to
    /// steer.
    pub fn scales(&self) -> bool {
        self.sea.is_some() && !self.dry()
    }

    /// The least factor the search may take, [`FACTORS`]' or, with normal water, the one from which
    /// on a zone's size passes [`bare_size`]: with less there is no sea and nothing tells the search
    /// so. The size asked for at most.
    // rule: RMG-ZON-010
    pub fn least_factor(&self) -> i32 {
        if self.water != Water::Normal || !self.partition_units {
            return FACTORS[0];
        }
        // From half a cell over it on the size is rounded up: at most 1 365 × 2^15.
        let passes = |(&base, &radius): (&i32, &i32)| {
            ((2 * bare_size(base) + 1) * (UNIT * UNIT / 2) - 1) / radius.max(1) + 1
        };
        let zones = self.base.iter().zip(&self.radius);
        (zones.map(passes).min().unwrap_or(UNIT)).clamp(FACTORS[0], UNIT)
    }

    /// Zone `k`'s size word on `level` at a common `factor` (1/256), in cells: how far step 2's added
    /// points stand off and its borders jag. On level 0 of a map meant dry the size that keeps the
    /// sea off: where step 2 compares with the bases one too small for the zone's own points
    /// ([`bare_size`]), else (no RMG-QUIRK-14) one so great that every point is off the map or too
    /// near to a zone.
    // rule: RMG-ZON-006
    pub fn size(&self, k: usize, level: u8, factor: i32) -> i32 {
        let at = |factor: i32| {
            let scaled = self.radius[k] * factor.clamp(0, MOST_FACTOR);
            ((scaled + UNIT * UNIT / 2) / (UNIT * UNIT)).max(1)
        };
        match (level == 0 && self.dry(), self.partition_units) {
            (false, _) => at(factor),
            (true, true) => at(factor).min(bare_size(self.base[k])),
            (true, false) => at(MOST_FACTOR),
        }
    }
}

/// How far apart two positions are, in units.
pub fn apart(a: [i32; 2], b: [i32; 2]) -> i64 {
    let [dx, dy] = [0, 1].map(|k| i64::from(a[k] - b[k]));
    (dx * dx + dy * dy).isqrt()
}

/// Where the zones stand, and how large step 2 takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// Per zone its position, in units.
    pub at: Vec<[i32; 2]>,
    /// Per zone its level, 0 or 1.
    pub level: Vec<u8>,
    /// The common factor of the zones' sizes, in 1/256, at most [`MOST_FACTOR`]: a smaller one puts
    /// step 2's points nearer and gives them more of the map, on level 0 the sea.
    pub factor: i32,
}

impl Layout {
    /// Every zone somewhere, on a level it may stand on, the sizes as they are asked.
    // rule: RMG-ZON-004
    pub fn random(problem: &Problem, rng: &mut Rng) -> Self {
        let side = problem.side.unsigned_abs();
        let mut out = Self {
            at: (0..problem.zones())
                .map(|_| [0, 1].map(|_| rng.below(side).cast_signed()))
                .collect(),
            level: (problem.anywhere.iter())
                .map(|&may| if may { rng.below(2) as u8 } else { 0 })
                .collect(),
            factor: UNIT,
        };
        out.clamp(problem);
        out
    }

    /// Takes `other` without a new allocation.
    pub fn copy_from(&mut self, other: &Self) {
        self.at.clone_from(&other.at);
        self.level.clone_from(&other.level);
        self.factor = other.factor;
    }

    /// Every zone kept off the map's edge.
    pub fn clamp(&mut self, problem: &Problem) {
        let last = problem.cells - 1;
        let room = EDGE_ROOM.min(last / 2);
        for v in self.at.iter_mut().flatten() {
            *v = (*v).clamp(room * UNIT, (last - room) * UNIT);
        }
    }

    /// What the zone generators get: whole cells, no two zones of a level on one (the later zone on
    /// the nearest free cell, ring by ring), the size words.
    pub fn write(&self, problem: &Problem) -> Vec<Placement> {
        let last = problem.cells - 1;
        let mut out: Vec<Placement> = Vec::with_capacity(self.at.len());
        for (k, (at, &level)) in self.at.iter().zip(&self.level).enumerate() {
            let [x, y] = at.map(|v| ((v + UNIT / 2) / UNIT).clamp(0, last));
            let z = i32::from(level);
            let position = (0..=last)
                .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| [dx, dy])))
                .map(|[dx, dy]| [x + dx, y + dy, z])
                .find(|p| {
                    (0..=last).contains(&p[0])
                        && (0..=last).contains(&p[1])
                        && out.iter().all(|o| o.position != *p)
                });
            out.push(Placement {
                // Fewer zones than cells: one is free.
                position: position.unwrap_or([x, y, z]),
                size: problem.size(k, level, self.factor),
            });
        }
        out
    }
}

#[cfg(test)]
mod tests;
