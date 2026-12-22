//! The objective generator's layout (E30, the ADR draft's points 2, 4 and 6): where the original's
//! step 1 places the zones greedily (RMG-ZON-002 to -006), a search over an integer model of step
//! 2's cells. This file is the seam between the generation (`generate`, `layout`) and the search:
//! the search lives in the modules below it and knows nothing of the steps.

pub mod cut;
pub mod model;
mod points;
pub mod problem;

use alloc::vec::Vec;

use h3_kernel::Rng;

use crate::objectives::Objectives;
use crate::part::Zone;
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

/// The zones laid out within `work` site pairs, one placement per zone in order. Total: never
/// panics, always ends.
pub(crate) fn place(
    input: &PlacementInput<'_>,
    objectives: &Objectives,
    work: u64,
    rng: &mut Rng,
) -> Vec<Placement> {
    let _ = (
        input.connections,
        input.town_types,
        input.levels,
        input.water,
    );
    let _ = (objectives, work);
    // RMG-STUB-5: uniform positions on level 0 until E30 T2d's search.
    let side = input.side.max(1).unsigned_abs();
    (input.zones.iter())
        .map(|z| Placement {
            position: [
                (rng.next_u64() % u64::from(side)) as i32,
                (rng.next_u64() % u64::from(side)) as i32,
                0,
            ],
            size: z.base_size,
        })
        .collect()
}

#[cfg(test)]
mod tests;
