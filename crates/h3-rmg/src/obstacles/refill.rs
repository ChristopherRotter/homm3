//! Obstacles taken off a map and others grown in their place, as step 13 grows them, with every
//! change taken back exactly on demand: what a search over them needs (RMG-AIM-061).

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use super::{Fill, ObstacleInput};
use crate::cells::{Cells, KEPT, OBSTACLES};
use crate::generate::{NoTrace, Stream};
use crate::objects::Objects;

/// One change, with what takes it back.
#[derive(Debug, Clone)]
enum Done {
    /// The object was taken off the map: the cells under its body, each with its place on the
    /// cell's list.
    Lifted(usize, Vec<[usize; 2]>),
    /// The last of the placed objects was grown.
    Grown,
    /// The cell had these marks.
    Marked(usize, u32),
}

/// A map after step 13 whose obstacles change.
pub(crate) struct Refill<'a> {
    fill: Fill<'a>,
    /// The obstacles taken off the map, still among the placed objects.
    gone: BTreeSet<usize>,
    /// What was done since [`Refill::mark`], the last last.
    log: Vec<Done>,
}

impl<'a> Refill<'a> {
    /// The map of `cells` and `objects`, every free cell kept free: nothing grows but where it is
    /// asked to.
    pub(crate) fn new(
        input: &ObstacleInput<'a>,
        cells: &'a mut Cells,
        objects: &'a mut Objects,
    ) -> Self {
        Self {
            fill: Fill::new(input, cells, objects),
            gone: BTreeSet::new(),
            log: Vec::new(),
        }
    }

    /// The map as it is.
    pub(crate) const fn cells(&self) -> &Cells {
        self.fill.cells
    }

    /// The objects, those taken off the map still among them, on no cell.
    pub(crate) const fn objects(&self) -> &Objects {
        self.fill.objects
    }

    /// The cells of the map under the placed object `object`: all of its footprint, or those its
    /// body closes.
    pub(crate) fn under(&self, object: usize, body: bool) -> Vec<usize> {
        let o = &self.fill.objects.placed()[object];
        let shape = &self.fill.objects.prototypes()[o.prototype].shape;
        let [x, y, z] = o.position;
        let cells = (0..shape.height).flat_map(|r| (0..shape.width).map(move |c| (c, r)));
        cells
            .filter(|&(c, r)| !body || shape.cell(c, r).is_some_and(|(open, _)| !open))
            .filter_map(|(c, r)| self.fill.cells.index(x - c, y - r, z))
            .collect()
    }

    /// Takes the obstacle `object` off the map and returns the cells that are free now.
    pub(crate) fn lift(&mut self, object: usize) -> Vec<usize> {
        let mut places = Vec::new();
        let mut bared = Vec::new();
        for cell in self.under(object, true) {
            let place = self.fill.cells.unlist(cell, object as u32);
            places.extend(place.map(|place| [cell, place]));
            if !self.fill.cells.shut(cell) {
                bared.push(cell);
            }
        }
        self.gone.insert(object);
        self.log.push(Done::Lifted(object, places));
        bared.iter().for_each(|&cell| self.set(cell, KEPT));
        bared
    }

    /// Grows obstacles from the free cells `from`, in their order, as step 13 does from those
    /// marked for them, over `from` and `loose` alone, with the draws of `seed`. What stays free is
    /// kept free.
    pub(crate) fn grow(&mut self, from: &[usize], loose: &[usize], seed: u32) {
        loose.iter().for_each(|&cell| self.set(cell, 0));
        from.iter().for_each(|&cell| self.set(cell, OBSTACLES));
        let (width, height, _) = self.fill.cells.size();
        let mut trace = NoTrace;
        let mut stream = Stream::from(CrtRand::new(seed), &mut trace);
        for &cell in from {
            // One grown before may have reached it.
            if self.fill.cells.cells()[cell].tile_data & OBSTACLES != 0 {
                let i = cell as i32;
                let at = [i % width, i / width % height, i / (width * height)];
                let before = self.fill.objects.placed().len();
                self.fill.fill_from(&mut stream, at);
                let grown = self.fill.objects.placed().len() - before;
                self.log.extend((0..grown).map(|_| Done::Grown));
            }
        }
        for &cell in from.iter().chain(loose) {
            let shut = self.fill.cells.shut(cell);
            self.set(cell, if shut { 0 } else { KEPT });
        }
    }

    /// The marks of the cell `cell` set to `bits`.
    fn set(&mut self, cell: usize, bits: u32) {
        let c = &mut self.fill.cells.cells_mut()[cell];
        self.log
            .push(Done::Marked(cell, c.tile_data & (OBSTACLES | KEPT)));
        c.tile_data = (c.tile_data & !(OBSTACLES | KEPT)) | bits;
        self.fill.around.again(self.fill.cells, cell);
    }

    /// What is done from here on [`Refill::undo`] takes back.
    pub(crate) fn mark(&mut self) {
        self.log.clear();
    }

    /// Everything as it was at the last [`Refill::mark`].
    pub(crate) fn undo(&mut self) {
        while let Some(done) = self.log.pop() {
            match done {
                Done::Lifted(object, places) => {
                    for &[cell, place] in &places {
                        self.fill.cells.relist(cell, object as u32, place);
                        self.fill.around.again(self.fill.cells, cell);
                    }
                    self.gone.remove(&object);
                }
                Done::Grown => {
                    let last = self.fill.objects.placed().len() - 1;
                    // It stands on cells marked for it: taking those marks back notes them.
                    for cell in self.under(last, true) {
                        self.fill.cells.unlist(cell, last as u32);
                    }
                    self.fill.objects.drop_last();
                }
                Done::Marked(cell, bits) => {
                    let c = &mut self.fill.cells.cells_mut()[cell];
                    c.tile_data = (c.tile_data & !(OBSTACLES | KEPT)) | bits;
                    self.fill.around.again(self.fill.cells, cell);
                }
            }
        }
    }

    /// Forgets the obstacles taken off the map: every object placed after one moves up among the
    /// placed.
    pub(crate) fn finish(self) {
        // A fault only says where the original's own program would have gone wrong.
        self.fill.objects.take_fault();
        let now = self.fill.objects.forget(&self.gone);
        self.fill.cells.recount(&now);
    }
}

#[cfg(test)]
pub(crate) mod tests;
