//! What the lab gets of the generation (feature `lab`, off in play; E30 decision 4): a layout's
//! input ([`crate::Trace::lay_out`]) beside the engine's probe, step 2 tried out on a layout before
//! it is chosen, and its borders' repair, which it shares ([`LabProbe`], [`LabRepair`]).

use crate::part::Zone;
pub use crate::probe::StepTwo as LabProbe;
pub use crate::repair::Repair as LabRepair;
use crate::settings::{COLOURS, Water};
use crate::template::KeptConnection;

/// What a layout of the lab's is made from.
#[derive(Debug, Clone, Copy)]
pub struct LabInput<'a> {
    /// The kept template's zones, by zone generator.
    pub zones: &'a [Zone],
    /// Its connections.
    pub connections: &'a [KeptConnection],
    /// Each start position's colour: a start zone of position `ownership` − 1 is that player's.
    pub positions: &'a [Option<u8>; COLOURS],
    /// The map's side.
    pub side: i32,
    /// Its levels.
    pub levels: i32,
    /// Its water.
    pub water: Water,
}
