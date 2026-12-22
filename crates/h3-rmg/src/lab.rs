//! What the lab gets of the generation (feature `lab`, off in play; E30 decision 4): a layout's
//! input ([`crate::Trace::lay_out`]) and the [`LabProbe`], step 2 tried out on a layout before it is
//! chosen. Step 2 draws its borders' jags from the original's stream, whose state at its start is
//! known once step 1 has placed the zones: the probe goes on from a copy of it, so what it shows
//! is the map the layout gets.

use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

mod aims;
mod evened;
mod made;
mod piles;

pub use aims::{LabAims, LabHooks, LabSearch, LabStage};
pub use evened::LabPromise;
pub use made::{LabHeld, LabMap, LabPainted};
pub use piles::{Groups, LabPile};

use crate::cells::Cells;
use crate::generate::{NoTrace, Stream, Trace};
use crate::layout::{LayoutInput, ZoneGenerator, terrains};
use crate::part::Zone;
use crate::partition::lab::redraw;
use crate::partition::{Partition, partition_level};
use crate::settings::{COLOURS, Water};
use crate::template::KeptConnection;
use crate::terrain::{TerrainInput, shapes};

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
    /// Step 2 on a layout.
    pub probe: LabProbe<'a>,
}

/// Step 2 on a layout, and the islands' coasts of step 3, from the stream's state at step 1's end.
#[derive(Debug, Clone, Copy)]
pub struct LabProbe<'a> {
    rand: CrtRand,
    input: &'a LayoutInput<'a>,
}

impl<'a> LabProbe<'a> {
    pub(crate) const fn new(rand: CrtRand, input: &'a LayoutInput<'a>) -> Self {
        Self { rand, input }
    }

    /// The layout's input, this probe in it.
    pub(crate) const fn input(self) -> LabInput<'a> {
        LabInput {
            zones: self.input.zones,
            connections: self.input.connections,
            positions: self.input.positions,
            side: self.input.side,
            levels: self.input.levels,
            water: self.input.water,
            probe: self,
        }
    }

    /// The map after step 2 on the layout `zones` (step 1's zone generators, only their
    /// positions, levels and sizes read), each cell's land bit as step 3 paints it, and the zone
    /// generators with step 2's water zones; none where a step refuses the layout. `trace` is asked
    /// for its own borders ([`Trace::redraws`]) as the run's is.
    pub fn draw<T: Trace>(
        &self,
        zones: &[ZoneGenerator],
        trace: &mut T,
    ) -> Option<(Cells, Vec<ZoneGenerator>)> {
        let mut half = self.start(zones);
        for z in 0..self.input.levels {
            half.level(self, z, trace)?;
        }
        half.end(self, trace)
    }

    /// Step 1's end on a layout: what step 2 starts from.
    fn start(&self, zones: &[ZoneGenerator]) -> LabHalf {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.rand, &mut trace);
        let mut gens = zones.to_vec();
        terrains(&mut stream, self.input, &mut gens);
        LabHalf {
            rand: stream.rand(),
            cells: Cells::new(self.input.side, self.input.levels),
            zones: self.input.zones.to_vec(),
            connections: self.input.connections.to_vec(),
            gens,
            out: Partition::default(),
            waters: 0,
        }
    }

    /// Step 2 on level 0 alone: what level 1 goes on from.
    pub fn above(&self, zones: &[ZoneGenerator]) -> Option<LabHalf> {
        let mut half = self.start(zones);
        half.level(self, 0, &mut NoTrace)?;
        Some(half)
    }

    /// The map of `above` with level 1's zones where `zones` has them.
    pub fn below(&self, above: &LabHalf, zones: &[ZoneGenerator]) -> Option<Cells> {
        let mut half = above.clone();
        for (g, z) in half.gens.iter_mut().zip(zones) {
            (g.position, g.size) = (z.position, z.size);
        }
        half.level(self, 1, &mut NoTrace)?;
        half.finish(self).map(|(cells, _)| cells)
    }
}

/// Step 2 under way: a level drawn, the next to come.
#[derive(Debug, Clone)]
pub struct LabHalf {
    rand: CrtRand,
    cells: Cells,
    zones: Vec<Zone>,
    connections: Vec<KeptConnection>,
    gens: Vec<ZoneGenerator>,
    out: Partition,
    waters: usize,
}

impl LabHalf {
    fn level<T: Trace>(&mut self, probe: &LabProbe<'_>, z: i32, trace: &mut T) -> Option<()> {
        let mut stream = Stream::from(self.rand, trace);
        partition_level(
            &mut stream,
            &probe.input.partition,
            &mut self.zones,
            &mut self.connections,
            &mut self.gens,
            &mut self.cells,
            &mut self.out,
            &mut self.waters,
            z,
        )
        .ok()?;
        self.rand = stream.rand();
        Some(())
    }

    /// With islands their coasts, as step 3 draws them from here.
    pub fn finish(self, probe: &LabProbe<'_>) -> Option<(Cells, Vec<ZoneGenerator>)> {
        self.end(probe, &mut NoTrace)
    }

    /// The trace's borders after step 2's last level, then the coasts.
    fn end<T: Trace>(
        mut self,
        probe: &LabProbe<'_>,
        trace: &mut T,
    ) -> Option<(Cells, Vec<ZoneGenerator>)> {
        let input = probe.input;
        let mut stream = Stream::from(self.rand, trace);
        redraw(
            &mut stream,
            (&self.zones, &self.connections, &self.gens),
            input.water,
            2,
            &mut self.cells,
        );
        if input.water == Water::Islands {
            let terrain = TerrainInput {
                water: input.water,
                cosmetic: false,
                tables: input.tables,
                zones: &self.zones,
                polygons: &self.out.polygons,
                repair: None,
            };
            if shapes(&mut stream, &terrain, &mut self.gens, &mut self.cells).is_some() {
                return None;
            }
        }
        Some((self.cells, self.gens))
    }
}
