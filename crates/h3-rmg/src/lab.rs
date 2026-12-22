//! What the lab gets of the generation (feature `lab`, off in play; E30 decision 4): a layout's
//! input ([`crate::Trace::lay_out`]) and the [`Probe`], step 2 tried out on a layout before it is
//! chosen. Step 2 draws its borders' jags from the original's stream, whose state at its start is
//! known once step 1 has placed the zones: the probe goes on from a copy of it, so what it shows
//! is the map the layout gets.

use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use crate::cells::Cells;
use crate::generate::{NoTrace, Stream};
use crate::layout::{LayoutInput, ZoneGenerator, terrains};
use crate::part::Zone;
use crate::partition::partition;
use crate::settings::Water;
use crate::template::KeptConnection;
use crate::terrain::{TerrainInput, shapes};

/// What a layout of the lab's is made from.
#[derive(Debug, Clone, Copy)]
pub struct LabInput<'a> {
    /// The kept template's zones, by zone generator.
    pub zones: &'a [Zone],
    /// Its connections.
    pub connections: &'a [KeptConnection],
    /// The map's side.
    pub side: i32,
    /// Its levels.
    pub levels: i32,
    /// Its water.
    pub water: Water,
    /// Step 2 on a layout.
    pub probe: Probe<'a>,
}

/// Step 2 on a layout, and the islands' coasts of step 3, from the stream's state at step 1's end.
#[derive(Debug, Clone, Copy)]
pub struct Probe<'a> {
    rand: CrtRand,
    input: &'a LayoutInput<'a>,
}

impl<'a> Probe<'a> {
    pub(crate) const fn new(rand: CrtRand, input: &'a LayoutInput<'a>) -> Self {
        Self { rand, input }
    }

    /// The layout's input, this probe in it.
    pub(crate) const fn input(self) -> LabInput<'a> {
        LabInput {
            zones: self.input.zones,
            connections: self.input.connections,
            side: self.input.side,
            levels: self.input.levels,
            water: self.input.water,
            probe: self,
        }
    }

    /// The map after step 2 on the layout `zones` (step 1's zone generators, only their
    /// positions, levels and sizes read), each cell's land bit as step 3 paints it, and the zone
    /// generators with step 2's water zones; none where a step refuses the layout.
    pub fn draw(&self, zones: &[ZoneGenerator]) -> Option<(Cells, Vec<ZoneGenerator>)> {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.rand, &mut trace);
        let mut gens = zones.to_vec();
        terrains(&mut stream, self.input, &mut gens);
        let mut cells = Cells::new(self.input.side, self.input.levels);
        let mut all = self.input.zones.to_vec();
        let drawn = partition(
            &mut stream,
            &self.input.partition,
            &mut all,
            &mut self.input.connections.to_vec(),
            &mut gens,
            &mut cells,
        )
        .ok()?;
        if self.input.water != Water::Islands {
            return Some((cells, gens));
        }
        let input = TerrainInput {
            water: self.input.water,
            cosmetic: false,
            tables: self.input.tables,
            zones: &all,
            polygons: &drawn.polygons,
        };
        match shapes(&mut stream, &input, &mut gens, &mut cells) {
            None => Some((cells, gens)),
            Some(_) => None,
        }
    }
}
