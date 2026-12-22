//! The objective generator's layout (E30, the ADR draft's points 2, 4 and 6): where the original's
//! step 1 places the zones greedily (RMG-ZON-002 to -006), a search over an integer model of step
//! 2's cells. This file is the seam between the generation (`generate`, `layout`) and the search:
//! the search lives in the modules below it and knows nothing of the steps.

// Not called yet: T2d's search brings them in.
#[allow(dead_code)]
pub mod cut;
#[allow(dead_code)]
pub mod model;
#[allow(dead_code)]
mod points;
#[allow(dead_code)]
pub mod problem;

use alloc::vec::Vec;

use h3_kernel::Rng;

use crate::cells::Cells;
use crate::layout::{UNDERGROUND_TOWNS, ZoneGenerator, trunc_sqrt};
use crate::objectives::Objectives;
use crate::part::{Zone, ZoneKind};
use crate::settings::Water;
use crate::template::KeptConnection;

/// What a layout is made from.
#[derive(Debug, Clone, Copy)]
pub struct PlacementInput<'a> {
    /// The kept template's zones, by zone generator.
    pub zones: &'a [Zone],
    /// Its connections.
    pub connections: &'a [KeptConnection],
    /// Per zone the town type step 1 drew before the placement (-1 none): a start zone on level 1
    /// needs an underground one (RMG-ZON-004).
    pub town_types: &'a [i32],
    /// The map's side.
    pub side: i32,
    /// Its levels.
    pub levels: i32,
    /// Its water, drawn ([`Water::Random`] never comes here).
    pub water: Water,
}

/// Where a zone stands: what the layout writes into its zone generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    /// x and y on the map, the level; no two zones of a level on one cell.
    pub position: [i32; 3],
    /// The size word, in cells: how far step 2's added points stand off and its borders jag.
    pub size: i32,
}

/// The map a layout gets, as far as it decides the objectives: after step 2, with the zones'
/// shapes as step 3 finds them before it paints.
#[derive(Debug, Clone, Copy)]
pub struct Drawn<'a> {
    /// The map: each cell's zone byte and its land bit ([`crate::Cell::is_land`]), with islands
    /// after their coasts are drawn. No terrain is painted.
    pub cells: &'a Cells,
    /// The template's zone generators, then step 2's water zones: each with its box, its position
    /// moved to its cells' centroid.
    pub zones: &'a [ZoneGenerator],
}

/// Step 2 tried on a layout, as often as the search likes: the same layout always gives the same
/// map, the one the run gives it too.
pub trait Probe {
    /// The map of `layout`, a placement per zone of the template, in the probe's own buffer until
    /// the next call; none where step 2 or an island's shape is refused, as the run would.
    fn draw(&mut self, layout: &[Placement]) -> Option<Drawn<'_>>;
}

/// The cells the stub keeps free between its positions and the map's edge: step 2 leaves a zone
/// empty whose centre lies on a drawn border, the map's edge included (RMG-QUIRK-25).
const ROOM: u32 = 4;

/// The zones laid out within `work` site pairs, one placement per zone in order; `probe` draws a
/// candidate's map. Total: never panics, always ends.
pub(crate) fn place(
    input: &PlacementInput<'_>,
    objectives: &Objectives,
    work: u64,
    probe: &mut dyn Probe,
    rng: &mut Rng,
) -> Vec<Placement> {
    // stub: RMG-STUB-5 (uniform positions, whatever the objectives, until E30 T2d's search)
    let _ = (input.connections, input.water, objectives, work, probe);
    let side = input.side.unsigned_abs().min(1 << 15);
    let inner = side.saturating_sub(2 * ROOM).max(1);
    let mut out: Vec<Placement> = Vec::with_capacity(input.zones.len());
    for (zone, &town) in input.zones.iter().zip(input.town_types) {
        let start = matches!(zone.kind, ZoneKind::HumanStart | ZoneKind::ComputerStart);
        let underground = input.levels > 1 && (!start || UNDERGROUND_TOWNS.contains(&town));
        let level = if underground { rng.below(2) } else { 0 };
        let cells = inner * inner;
        let first = rng.below(cells);
        // The first free cell from the drawn one on, row by row.
        let at = |k: u32| {
            let cell = (first + k) % cells;
            [ROOM + cell % inner, ROOM + cell / inner, level].map(u32::cast_signed)
        };
        let free = |p: &[i32; 3]| out.iter().all(|o| o.position != *p);
        let position = (0..cells).map(at).find(free).unwrap_or(at(0));
        out.push(Placement { position, size: 0 });
    }
    // Each size the radius of the zone's share of its level by its base size's square.
    let squared = |z: &Zone| u128::from(z.base_size.unsigned_abs()).pow(2);
    let levels = [0, 1].map(|level| {
        let zones = input.zones.iter().zip(&out);
        let on = zones.filter(|(_, p)| p.position[2] == level);
        on.map(|(z, _)| squared(z)).sum::<u128>().max(1)
    });
    let area = u128::from(side).pow(2);
    for (zone, p) in input.zones.iter().zip(&mut out) {
        let of = levels[usize::from(p.position[2] == 1)];
        // π is 355 / 113, as in the zones' spread.
        let share = area * squared(zone) * 113 / (of * 355);
        p.size = trunc_sqrt(i32::try_from(share).unwrap_or(i32::MAX)).max(1);
    }
    out
}

#[cfg(test)]
mod tests;
