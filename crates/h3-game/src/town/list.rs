//! A player's list of towns (TWN-CAP-004; E24 L5, MCL-Q38 (a)): the original's player record keeps
//! it (+0x40, its count +0x3E): at a new game the player's towns by their entrances' tiles, level
//! by level, row by row (`setup_towns` 0x4CAA70), a town taken later at its end
//! (`town_change_owner` 0x4C61E0), closing over one lost (`town_remove_from_owner` 0x5BE2D0), as
//! `AdventureState::hero_list` keeps the heroes' (GAM-HER-003). The engine keeps each town's place
//! among the towns taken (`h3_towns::Town::taken`), from which every player's list follows: a
//! town that changes owner goes behind every other, and one lost leaves the rest in their order.

use alloc::vec::Vec;

use h3_contracts::{PlayerId, TownId};
use h3_towns::{Town, Towns};

use crate::GameState;

/// `player`'s towns as [`town_list`] orders them: by the place each was taken at (`placed`; 0 for
/// one held since the start), then by the entrance's tile, level by level, row by row.
fn listed(state: &GameState, player: PlayerId, placed: impl Fn(&Town) -> u32) -> Vec<TownId> {
    let (adventure, towns) = (state.adventure(), state.towns());
    let map = adventure.map();
    let mut listed: Vec<((u32, u8, u16, u16), TownId)> = (map.towns().iter())
        .zip((0..=u16::MAX).map(TownId::new))
        .filter(|&(&index, _)| adventure.owner(index) == Some(player))
        .filter_map(|(&index, town)| {
            let object = &map.objects()[index];
            let at = object.entrance(map).unwrap_or(object.anchor);
            (towns.get(town)).map(|t| ((placed(t), at.level, at.y, at.x), town))
        })
        .collect();
    // Two towns share no entrance; the id makes the key unique whatever happens.
    let _ = h3_kernel::order::sort_by_unique_key(&mut listed, |&key| key);
    listed.into_iter().map(|(_, town)| town).collect()
}

/// `player`'s list of towns, in its order (TWN-CAP-004); empty for a player without a town or
/// outside the game.
// rule: TWN-CAP-004
#[must_use]
pub fn town_list(state: &GameState, player: PlayerId) -> Vec<TownId> {
    listed(state, player, Town::taken)
}

/// Keeps `viewer`'s list of its towns in its world `towns` (E31's `super::super::state::world`):
/// the places from 1 in the list's order where that is not the start's, else none, so that two
/// games that show the viewer the same list give one world. No other player's order is shown.
pub(crate) fn keep(state: &GameState, viewer: PlayerId, towns: &mut Towns) {
    let list = town_list(state, viewer);
    if list != listed(state, viewer, |_| 0) {
        for (town, place) in list.into_iter().zip(1..) {
            towns.set_taken(town, place);
        }
    }
}
