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

/// The heroes on the map that face another way than right, by id, each with its facing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Facings(Vec<(HeroId, u8)>);

impl Facings {
    /// Whether every hero faces right.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The way `hero` faces.
    fn of(&self, hero: HeroId) -> u8 {
        self.0
            .binary_search_by_key(&hero, |&(id, _)| id)
            .map_or(HERO_FACING, |at| self.0[at].1)
    }

    /// `hero` faces `facing`.
    fn set(&mut self, hero: HeroId, facing: u8) {
        self.0.retain(|&(id, _)| id != hero);
        if facing != HERO_FACING {
            let at = self.0.partition_point(|&(id, _)| id < hero);
            self.0.insert(at, (hero, facing));
        }
    }

    /// These of the heroes `on` holds alone (a viewer's world: `world.rs`).
    pub(super) fn of_those(&self, on: impl Fn(HeroId) -> bool) -> Self {
        Self(self.0.iter().copied().filter(|&(id, _)| on(id)).collect())
    }
}

impl AdventureState {
    /// The way `hero` faces on the map (ADV-MOV-017), an index into the original's eight directions
    /// from up, clockwise: [`HERO_FACING`] since it joined the map, then its last step's. Public
    /// to whoever sees the hero ([`crate::HeroView::facing`]); not in the state's hash.
    pub fn facing(&self, hero: HeroId) -> u8 {
        (self.visited.as_deref()).map_or(HERO_FACING, |held| held.facings.of(hero))
    }

    /// `hero` faces the way of a step between two neighbours (as it did for any other two tiles);
    /// whether it faced another before.
    // rule: ADV-MOV-017
    pub(crate) fn face(&mut self, hero: HeroId, (from, to): (Pos, Pos)) -> bool {
        direction(from, to).is_some_and(|way| self.turn(hero, way as u8))
    }

    /// `hero` left the map: it faces right when it joins it again.
    // rule: ADV-MOV-017
    pub(crate) fn face_right(&mut self, hero: HeroId) {
        self.turn(hero, HERO_FACING);
    }

    /// `hero` faces `facing`; whether it faced another way before, nothing written else.
    fn turn(&mut self, hero: HeroId, facing: u8) -> bool {
        if self.facing(hero) == facing {
            return false;
        }
        let held = Arc::make_mut(self.visited.get_or_insert_with(Arc::default));
        held.facings.set(hero, facing);
        if held.is_empty() {
            self.visited = None;
        }
        true
    }
}
