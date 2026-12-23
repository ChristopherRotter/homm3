//! The way each hero on the map faces (ADV-MOV-017; E24 M8 T10, MCL-Q58 (a)): the original's hero
//! +0x47, one of eight directions from up, clockwise. Right when it joins the map (`hero_reset`
//! 0x4D883C, `hero_place` 0x4D79A1, `visit_prison` 0x4A40FE), then its last step's, a step toward
//! what it visits from beside too (`hero_move_step` 0x480946). Drawn for every viewer that sees the
//! hero, read by no rule, so the state's hash leaves it out: it follows from the commands as the
//! hashed state does.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_contracts::HeroId;

use super::AdventureState;
use crate::movement::direction;
use crate::setup::Pos;

/// The way a hero faces when it joins the map: right.
pub const HERO_FACING: u8 = 2;

/// The heroes on the map that face another way than right, by id, each with its facing; none while
/// all face right, so a fork costs a pointer (`bench-check`; +0.6 % with a byte on each
/// `HeroOnMap`). A step makes or copies the block, the last to face right again drops it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Facings(Option<Arc<Vec<(HeroId, u8)>>>);

impl Facings {
    /// The way `hero` faces.
    pub(crate) fn of(&self, hero: HeroId) -> u8 {
        let turned = self.0.as_deref().map_or(&[][..], Vec::as_slice);
        turned
            .binary_search_by_key(&hero, |&(id, _)| id)
            .map_or(HERO_FACING, |at| turned[at].1)
    }

    /// `hero` faces the way of a step between two neighbours (as it did for any other two tiles);
    /// whether it faced another before.
    // rule: ADV-MOV-017
    pub(crate) fn step(&mut self, hero: HeroId, (from, to): (Pos, Pos)) -> bool {
        direction(from, to).is_some_and(|way| self.face(hero, way as u8))
    }

    /// `hero` left the map: it faces right when it joins it again.
    pub(crate) fn leave(&mut self, hero: HeroId) {
        self.face(hero, HERO_FACING);
    }

    /// `hero` faces `facing`; whether it faced another way before.
    fn face(&mut self, hero: HeroId, facing: u8) -> bool {
        if self.of(hero) == facing {
            return false;
        }
        let turned = Arc::make_mut(self.0.get_or_insert_with(Arc::default));
        match turned.binary_search_by_key(&hero, |&(id, _)| id) {
            Ok(at) if facing == HERO_FACING => {
                turned.remove(at);
            }
            Ok(at) => turned[at].1 = facing,
            Err(at) => turned.insert(at, (hero, facing)),
        }
        if turned.is_empty() {
            self.0 = None;
        }
        true
    }

    /// These of the heroes `on` holds alone (a viewer's world: `world.rs`).
    pub(crate) fn of_those(&self, on: impl Fn(HeroId) -> bool) -> Self {
        let turned = self.0.iter().flat_map(|all| all.iter().copied());
        let kept: Vec<(HeroId, u8)> = turned.filter(|&(id, _)| on(id)).collect();
        Self((!kept.is_empty()).then(|| Arc::new(kept)))
    }
}

impl AdventureState {
    /// The way `hero` faces on the map (ADV-MOV-017), an index into the original's eight directions
    /// from up, clockwise: [`HERO_FACING`] since it joined the map, then its last step's. Public
    /// to whoever sees the hero ([`crate::HeroView::facing`]); not in the state's hash.
    pub fn facing(&self, hero: HeroId) -> u8 {
        self.facings.of(hero)
    }
}
