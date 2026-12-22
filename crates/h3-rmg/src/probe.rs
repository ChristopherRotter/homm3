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
use crate::partition::{Partition, PartitionInput, partition_level};
use crate::placement::{Drawn, Placement, Probe};
#[cfg(feature = "lab")]
use crate::repair::Repair;
use crate::settings::Water;
use crate::template::KeptConnection;
#[cfg(feature = "lab")]
use crate::template::KeptTemplate;
use crate::terrain::{TerrainInput, shapes};

/// Step 2 under way: what it has made after a level, and all the next one goes on from.
#[derive(Debug, Clone)]
struct Half {
    rand: CrtRand,
    cells: Cells,
    zones: Vec<Zone>,
    gens: Vec<ZoneGenerator>,
    out: Partition,
    /// The water zones made so far.
    waters: usize,
}

impl Half {
    /// The same as `other`, in the buffers it has.
    fn copy_from(&mut self, other: &Self) {
        self.rand = other.rand;
        self.cells.copy_from(&other.cells);
        self.zones.clone_from(&other.zones);
        self.gens.clone_from(&other.gens);
        self.out.polygons.clone_from(&other.out.polygons);
        self.out.distances.clone_from(&other.out.distances);
        self.out.rock.clone_from(&other.out.rock);
        self.waters = other.waters;
    }
}

/// The probe of one map's tries: what they all start from, and the buffers a call draws into.
#[derive(Debug)]
pub struct StepTwo<'a> {
    input: &'a LayoutInput<'a>,
    partition: PartitionInput<'a>,
    /// The zone generators with their town types, unplaced.
    unplaced: &'a [ZoneGenerator],
    /// The original's stream where every try starts.
    start: CrtRand,
    now: Half,
    /// On two levels the last map drawn whole, after its level 0.
    above: Option<Half>,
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
            now: Half {
                rand: start,
                cells: Cells::new(input.side, input.levels),
                zones: input.zones.to_vec(),
                gens: Vec::new(),
                out: Partition::default(),
                waters: 0,
            },
            above: None,
        }
    }

    /// Step 1's end on `layout`.
    fn begin(&mut self, layout: &[Placement]) {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.start, &mut trace);
        let now = &mut self.now;
        place_at(
            &mut stream,
            self.input,
            self.unplaced,
            layout,
            &mut now.gens,
        );
        now.rand = stream.rand;
        now.cells.reset();
        // Step 2 only appends to the template: here its water zones alone.
        now.zones.truncate(self.input.zones.len());
        now.out = Partition::default();
        now.waters = 0;
    }

    /// Step 2 on level `z`; none where it refuses the layout.
    fn level(&mut self, z: i32) -> Option<()> {
        self.level_by(z, &mut Vec::new())
    }

    /// [`StepTwo::level`], and step 2's connections.
    fn level_by(&mut self, z: i32, connections: &mut Vec<KeptConnection>) -> Option<()> {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.now.rand, &mut trace);
        let now = &mut self.now;
        partition_level(
            &mut stream,
            &self.partition,
            &mut now.zones,
            connections,
            &mut now.gens,
            &mut now.cells,
            &mut now.out,
            &mut now.waters,
            z,
        )
        .ok()?;
        now.rand = stream.rand;
        Some(())
    }

    /// The zones' shapes as step 3 finds them before it paints; none where it refuses an island's.
    fn shape(&mut self) -> Option<()> {
        let mut trace = NoTrace;
        let mut stream = Stream::from(self.now.rand, &mut trace);
        let now = &mut self.now;
        let terrain = TerrainInput {
            water: self.input.water,
            cosmetic: false,
            tables: self.input.tables,
            zones: &now.zones,
            polygons: &now.out.polygons,
            // Nor are its maps repaired: that is for the layout chosen.
            repair: None,
        };
        let fault = shapes(&mut stream, &terrain, &mut now.gens, &mut now.cells);
        fault.is_none().then_some(())
    }

    /// The cells, with islands after step 3 has drawn their coasts: without them it changes none.
    fn cells(&mut self) -> Option<&Cells> {
        if self.input.water == Water::Islands {
            self.shape()?;
        }
        Some(&self.now.cells)
    }
}

#[cfg(feature = "lab")]
impl StepTwo<'_> {
    /// The map of `layout` as `repair` leaves it, which [`Probe`]'s own do not show; [`Probe::below`]
    /// still goes on from the last one of [`Probe::draw`].
    pub fn repaired(&mut self, layout: &[Placement], repair: &Repair) -> Option<&Cells> {
        self.begin(layout);
        // The repair keeps a coast for step 2's connections too.
        let mut connections = self.input.connections.to_vec();
        self.partition.connects_water = true;
        let drawn = (0..self.input.levels).try_for_each(|z| self.level_by(z, &mut connections));
        self.partition.connects_water = false;
        drawn?;
        let (water, now) = (self.input.water, &mut self.now);
        let template = KeptTemplate {
            index: 0,
            zones: now.zones.clone(),
            connections,
        };
        repair.zones(water, &template, &now.gens, &now.out.rock, &mut now.cells);
        if water == Water::Islands {
            self.shape()?;
            let now = &mut self.now;
            repair.coasts(&now.zones, &now.gens, &mut now.cells);
        }
        Some(&self.now.cells)
    }
}

impl Probe for StepTwo<'_> {
    fn draw(&mut self, layout: &[Placement]) -> Option<Drawn<'_>> {
        self.above = None;
        self.begin(layout);
        self.level(0)?;
        if self.input.levels > 1 {
            self.above = Some(self.now.clone());
            self.level(1)?;
        }
        self.shape()?;
        Some(Drawn {
            cells: &self.now.cells,
            zones: &self.now.gens,
        })
    }

    fn above(&mut self, layout: &[Placement]) -> Option<&Cells> {
        self.begin(layout);
        self.level(0)?;
        self.cells()
    }

    fn below(&mut self, layout: &[Placement]) -> Option<&Cells> {
        self.now.copy_from(self.above.as_ref()?);
        for (g, p) in self.now.gens.iter_mut().zip(layout) {
            if g.position[2] == 1 {
                (g.position[0], g.position[1], g.size) = (p.position[0], p.position[1], p.size);
            }
        }
        self.level(1)?;
        self.cells()
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    /// A half goes on from another as that one stood, all of step 2's output too, which a level only
    /// appends to.
    #[test]
    fn a_half_is_copied_whole() {
        let half = |seed: i32| {
            let mut cells = Cells::new(3, 2);
            cells.cells_mut()[4].mark(seed as u8, true);
            Half {
                rand: CrtRand::new(seed as u32),
                cells,
                zones: Vec::new(),
                gens: Vec::new(),
                out: Partition {
                    polygons: vec![vec![[seed; 2]]],
                    distances: vec![vec![seed as i16]],
                    rock: vec![[seed; 2]; seed as usize],
                },
                waters: seed as usize,
            }
        };
        let (mut now, from) = (half(5), half(2));
        now.copy_from(&from);
        assert_eq!((now.rand, now.waters), (from.rand, from.waters));
        assert_eq!((now.cells, now.out), (from.cells, from.out));
    }
}
