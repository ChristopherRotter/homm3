//! The objective generator's layout (E30, ADR-0032 points 2, 4 and 6): where the original's
//! step 1 places the zones greedily (RMG-ZON-002 to -006), a search over an integer model of step
//! 2's cells. This file is the seam between the generation (`generate`, `layout`) and the search:
//! the search lives in the modules below it and knows nothing of the steps.

mod anneal;
mod chance;
pub mod cut;
mod drawn;
mod embed;
pub mod estimate;
pub mod model;
mod points;
pub mod problem;
mod search;

use alloc::vec::Vec;

use h3_kernel::Rng;

use self::estimate::Aims;
use self::problem::Problem;
use self::search::search;
use crate::cells::Cells;
use crate::layout::ZoneGenerator;
use crate::objective::LayoutObjective;
use crate::objectives::Objectives;
use crate::part::Zone;
use crate::settings::{COLOURS, Water};
use crate::starts::Starts;
use crate::template::KeptConnection;

/// What a layout is made from.
#[derive(Debug, Clone, Copy)]
pub struct PlacementInput<'a> {
    /// The kept template's zones, by zone generator.
    pub zones: &'a [Zone],
    /// Its connections.
    pub connections: &'a [KeptConnection],
    /// Each start position's colour (RMG-TPL-008): the start zones that have a player.
    pub positions: &'a [Option<u8>; COLOURS],
    /// Per zone the town type step 1 drew before the placement (-1 none): a start zone on level 1
    /// needs an underground one (RMG-ZON-004).
    pub town_types: &'a [i32],
    /// The map's side.
    pub side: i32,
    /// Its levels.
    pub levels: i32,
    /// Its water, drawn ([`Water::Random`] never comes here).
    pub water: Water,
    /// `quirk.rmg.partition_units` (RMG-QUIRK-14): a zone keeps step 2's points off by its base
    /// size, else by its size word.
    pub partition_units: bool,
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
    /// The map of `layout` with level 0 alone drawn: on one level the whole map, on two its level 0
    /// as it will be. Only islands' coasts are drawn after level 1, from the same draws, and are not
    /// yet those of the whole map.
    fn above(&mut self, layout: &[Placement]) -> Option<&Cells>;
    /// The map of `layout` drawn on from level 0 of the last one drawn whole ([`Probe::draw`]): of
    /// level 1's zones the placements are `layout`'s, the levels those they had there. The whole
    /// map where the two layouts differ on level 1 alone; none where there was no such level 0.
    fn below(&mut self, layout: &[Placement]) -> Option<&Cells>;
}

/// The zones laid out within `work` site pairs, one placement per zone in order; `probe` draws a
/// candidate's map. Total: never panics, always ends.
pub(crate) fn place(
    input: &PlacementInput<'_>,
    objectives: &Objectives,
    work: u64,
    probe: &mut dyn Probe,
    rng: &mut Rng,
) -> Vec<Placement> {
    let mut problem = Problem::new(input, objectives.sea_target(input.water));
    let aims = Aims::new(objectives);
    if !aims.ask(LayoutObjective::Starts) {
        problem.starts = Starts::default();
    }
    if problem.zones() == 0 {
        return Vec::new();
    }
    search(&problem, &aims, work, probe, rng).write(&problem)
}

#[cfg(test)]
mod tests;
