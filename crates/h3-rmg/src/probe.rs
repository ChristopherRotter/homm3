//! Step 2 tried on a layout before it is chosen (E30; [`Probe`]): the search judges its candidates
//! on the map the ported step draws, not on a model of it. Step 2 draws its borders' jags from the
//! original's stream, whose state where a try starts is known, so the probe goes on from a copy of
//! it and shows the very cells the layout gets. It works on state of its own and reports nothing:
//! the run's stream, template and trace never notice it (ADR-0032 point 5).

use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use crate::cells::Cells;
use crate::generate::{NoTrace, Stream};
use crate::layout::{LayoutInput, ZoneGenerator, place_at};
use crate::part::Zone;
use crate::partition::{PartitionInput, partition};
use crate::placement::{Drawn, Placement, Probe};
use crate::terrain::{TerrainInput, shapes};

/// The probe of one map's tries: what they all start from, and the buffers a call draws into.
pub(crate) struct StepTwo<'a> {
    input: &'a LayoutInput<'a>,
    partition: PartitionInput<'a>,
    /// The zone generators with their town types, unplaced.
    unplaced: &'a [ZoneGenerator],
    /// The original's stream where every try starts.
    start: CrtRand,
    cells: Cells,
    gens: Vec<ZoneGenerator>,
    zones: Vec<Zone>,
}

impl<'a> StepTwo<'a> {
    pub(crate) fn new(
        input: &'a LayoutInput<'a>,
        partition: PartitionInput<'a>,
        unplaced: &'a [ZoneGenerator],
        start: CrtRand,
    ) -> Self {
        Self {
            input,
            // Nobody asks the probe for connections.
            partition: PartitionInput {
                connects_water: false,
                ..partition
            },
            unplaced,
            start,
            cells: Cells::new(input.side, input.levels),
            gens: Vec::new(),
            zones: input.zones.to_vec(),
        }
    }
}

impl Probe for StepTwo<'_> {
    fn draw(&mut self, layout: &[Placement]) -> Option<Drawn<'_>> {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.start, &mut trace);
        place_at(
            &mut stream,
            self.input,
            self.unplaced,
            layout,
            &mut self.gens,
        );
        self.cells.reset();
        // Step 2 only appends to the template: here its water zones alone.
        self.zones.truncate(self.input.zones.len());
        let drawn = partition(
            &mut stream,
            &self.partition,
            &mut self.zones,
            &mut Vec::new(),
            &mut self.gens,
            &mut self.cells,
        )
        .ok()?;
        let terrain = TerrainInput {
            water: self.input.water,
            cosmetic: false,
            tables: self.input.tables,
            zones: &self.zones,
            polygons: &drawn.polygons,
            // Nor are its maps repaired: that is for the layout chosen.
            repair: None,
        };
        match shapes(&mut stream, &terrain, &mut self.gens, &mut self.cells) {
            None => Some(Drawn {
                cells: &self.cells,
                zones: &self.gens,
            }),
            Some(_) => None,
        }
    }
}
