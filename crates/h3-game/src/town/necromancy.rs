//! The Necromancy's towns part as the game reads it (TWN-NEC-001; E09 T69a, the town epic's design
//! note §130, decisions 243, 249 and 265; survey `E09-hero-buildings.md` §7, the original's
//! `hero_necromancy_power` 0x4E3E41 to 0x4E3EBC, batch TWN-7's row TWN-7-8): the points the
//! Necromancy buildings of a hero's owner's towns add, a derived input of
//! [`h3_heroes::necromancy`], read at a battle's end (GAM-BAT-006) and by the computer's
//! estimates (its fight's raising and its artifacts' Necromancy room).

use h3_contracts::{PlayerId, TownId};

use crate::{GameRuleset, GameState};

/// The towns' part of `owner`'s heroes' Necromancy (TWN-NEC-001; design §130): the
/// [`h3_towns::necromancy_points`] of each town `owner` holds, town by town in `TownId` order (the
/// engine's order of a player's towns for the original's town list, player +0x40, as the upper
/// bars' and the computer's), for [`h3_heroes::necromancy`], which adds them only with the skill.
/// An ally's towns are not its (the original reads the owner's list); none without an owner.
// rule: TWN-NEC-001
pub(crate) fn points<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    owner: Option<PlayerId>,
) -> impl Iterator<Item = u16> + 'a {
    let adventure = state.adventure();
    let part = rules.towns();
    adventure
        .map()
        .towns()
        .iter()
        .zip((0..=u16::MAX).map(TownId::new))
        .filter(move |&(&index, _)| owner.is_some_and(|o| adventure.owner(index) == Some(o)))
        .filter_map(move |(_, town)| state.towns().get(town))
        .flat_map(move |record| h3_towns::necromancy_points(record, part))
}
