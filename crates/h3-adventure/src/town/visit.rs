//! A town's buildings a hero visits, their adventure part (E09 T67a; the town epic's design note
//! §121 calls 1 and 3, §123, §124; survey `E09-hero-buildings.md` §2.2, §3): the town's Stables
//! give the map's Stables' points under its week mark (TWN-STB-001: one value for the map's and
//! the town's, the original's one global and one bit), and the building visited once marks a hero
//! with E08's once-per-hero mark of the town's object (TWN-ONC-001, the town epic's decision 246).
//! The town context says what stands, the game gives the gains (`h3-game`'s `town::buildings`).

use h3_contracts::{HeroId, TownId};

use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::state::AdventureState;

/// The adventure part's Stables a town's Stables give (TWN-STB-001; the town epic's design note
/// §121 call 3: the original reads one global for the map's and the town's, MOVEMENT.TXT's
/// "Stables" row, and one hero bit, +0x105 bit 1): the first object type of kind
/// [`ObjectKind::Stables`] in the part's order, with its points; none for a part without one, whose
/// town's Stables give nothing.
pub(crate) fn town_stables(part: &AdventureRuleset) -> Option<(ObjectTypeId, u32)> {
    part.object_types()
        .iter()
        .enumerate()
        .find_map(|(index, ty)| match ty.kind {
            ObjectKind::Stables { points, .. } => {
                ObjectTypeId::from_index(index).map(|id| (id, points))
            }
            _ => None,
        })
}

impl AdventureState {
    /// Whether `hero` would take a town's Stables (TWN-STB-001): the part has a Stables
    /// ([`town_stables`]) whose week mark the hero does not hold, the hero on the map or in a
    /// town's garrison. The legal listing's test of an opening.
    pub fn takes_town_stables(&self, part: &AdventureRuleset, hero: HeroId) -> bool {
        town_stables(part).is_some_and(|(ty, _)| self.takes_stables_of(hero, ty))
    }

    /// Whether `hero`, on the map or in a town's garrison, does not hold the week mark of the
    /// Stables type `ty`.
    fn takes_stables_of(&self, hero: HeroId, ty: ObjectTypeId) -> bool {
        (self.hero(hero).is_some() || self.garrisoned(hero).is_some())
            && self.visit_marks(hero).timed().binary_search(&ty).is_err()
    }

    /// A town's Stables to `hero` (TWN-STB-001; the town epic's design note §124; survey
    /// `E09-hero-buildings.md` §3: the original's `town_visit_buildings` 0x5BD99A to 0x5BDA2D):
    /// without the week mark of the part's Stables ([`town_stables`]) the mark set and the points
    /// added to the hero's points left and its day's maximum, saturating, as a map Stables' week's
    /// first visit (ADV-BON-005, without its creature upgrade: the town's upgrade nothing); later
    /// days' points and the week's clearing are the mark's (ADV-BON-001, HER-ADV-003). The hero
    /// on the map (the visitor) or in a town's garrison (the garrison hero; its next turn's points
    /// are its week marks' too, TWN-ROW-005). `false`, nothing changed, when it holds the mark, the
    /// part has no Stables or the hero is neither. Nothing is told here: the command's
    /// `MovementChanged` and `TimedMarkChanged` tell its owner ([`crate::OwnHeroes`]).
    // rule: TWN-STB-001
    pub fn give_town_stables(&mut self, part: &AdventureRuleset, hero: HeroId) -> bool {
        let stables = town_stables(part).filter(|&(ty, _)| self.takes_stables_of(hero, ty));
        let Some((ty, points)) = stables else {
            return false;
        };
        self.change_marks(hero, |marks| marks.add_timed(ty));
        let on = match self.hero_mut(hero) {
            Some(on) => Some(on),
            None => self.garrisoned_mut(hero),
        };
        on.into_iter().for_each(|on| {
            on.movement = on.movement.saturating_add(points);
            on.max_movement = on.max_movement.saturating_add(points);
        });
        true
    }

    /// Whether `hero` holds `town`'s once-per-hero mark (TWN-ONC-001; the town epic's decision
    /// 246: E08's mark of the town's object, [`Self::is_marked`]; survey `E09-hero-buildings.md`
    /// §2.2, the original's hero +0x121 bit of the town). A town the map does not have: held (it
    /// gives nothing).
    pub fn holds_town_mark(&self, town: TownId, hero: HeroId) -> bool {
        self.map()
            .town_object(town)
            .is_none_or(|index| self.is_marked(hero, index))
    }

    /// `hero` takes `town`'s once-per-hero mark (TWN-ONC-001): `false`, nothing changed, when it
    /// holds it ([`Self::holds_town_mark`]). Kept through the hero's leaving and re-hire (survey
    /// §2.2; E08's marks have no removal), saved with the state.
    // rule: TWN-ONC-001
    pub fn mark_town(&mut self, town: TownId, hero: HeroId) -> bool {
        let Some(index) = self.map().town_object(town) else {
            return false;
        };
        if self.is_marked(hero, index) {
            return false;
        }
        self.visits_mut().mark(hero, index);
        true
    }
}

#[cfg(test)]
mod tests;
