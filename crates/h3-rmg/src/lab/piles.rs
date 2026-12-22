//! Which treasures lie in one pile behind which guard (feature `lab`): step 10 forgets it once a pile
//! is placed, and who exchanges treasures needs it, since a pile's guard follows its value.

use alloc::vec::Vec;

use crate::pile::Item;
use crate::treasures::Placement;

/// A pile step 10 placed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabPile {
    /// Its treasures: the objects, by their index among the placed ones, and their values as the
    /// fill counted them.
    pub treasures: Vec<(usize, i32)>,
    /// Its guard monster's object.
    pub guard: Option<usize>,
}

impl LabPile {
    /// The value its guard is made for.
    pub fn value(&self) -> i32 {
        self.treasures.iter().fold(0, |s, t| s.wrapping_add(t.1))
    }
}

/// The piles in placing order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Groups {
    piles: Vec<LabPile>,
    /// The pile the last object was taken out of.
    open: Option<usize>,
}

impl Groups {
    /// The piles.
    pub fn piles(&self) -> &[LabPile] {
        &self.piles
    }

    pub(super) fn piles_mut(&mut self) -> &mut [LabPile] {
        &mut self.piles
    }

    /// A pile placed.
    pub(crate) fn committed(&mut self, placement: &Placement) {
        let mut pile = LabPile::default();
        for c in &placement.objects {
            match &c.item {
                Item::Treasure(chosen) => pile.treasures.push((c.object, chosen.value)),
                Item::Guard(_) => pile.guard = Some(c.object),
                Item::Hut(_) | Item::BorderGuard(_) => {}
            }
        }
        self.piles.push(pile);
    }

    /// The placed object `index` taken out again: the later ones' indices less 1.
    pub(crate) fn removed(&mut self, index: usize) {
        self.open = None;
        for (k, pile) in self.piles.iter_mut().enumerate() {
            let before = pile.treasures.len();
            pile.treasures.retain(|t| t.0 != index);
            if pile.treasures.len() < before {
                self.open = Some(k);
            }
            let less = |o: &mut usize| *o -= usize::from(*o > index);
            pile.treasures.iter_mut().for_each(|t| less(&mut t.0));
            pile.guard.iter_mut().for_each(less);
        }
    }

    /// Another object of `value` in the place of the one taken out last.
    pub(crate) fn replaced(&mut self, index: usize, value: i32) {
        let open = self.open.take().and_then(|k| self.piles.get_mut(k));
        if let Some(pile) = open {
            pile.treasures.push((index, value));
        }
    }
}
