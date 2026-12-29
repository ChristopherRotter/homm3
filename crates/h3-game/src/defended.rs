//! The towns and map garrisons an army defends (TWN-VEW-010; E24 L5, MCL-Q37 (a)): what the
//! original's map cursor shows over them (the swords, `adventure_mouse_move` 0x40EA1F by
//! `town_defended` 0x5BDFE0) whatever the viewer's level of their garrisons (TWN-VEW-002), so
//! known play and no leak (the user's answer). Asked with a hero's moves, never in a view.

use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_contracts::PlayerId;

use crate::GameState;

/// The entrances of the towns and map garrisons that are not `player`'s team's and that an army
/// defends, each a tile the player has explored, in object order: a town whose entrance a hero
/// stands on, else its upper bar's army (its garrison hero's while one stands there, else its own;
/// `town_defended`), a garrison its army. Empty for a player outside the game.
// rule: TWN-VEW-010
#[must_use]
pub fn defended(state: &GameState, player: PlayerId) -> Vec<Pos> {
    let adventure = state.adventure();
    let map = adventure.map();
    (map.ownables().iter())
        .filter(|&&index| {
            let army = if let Some(town) = map.town_id(index) {
                adventure.town_visitor(town).is_some() || !adventure.upper_bar(town).is_empty()
            } else {
                let garrison = adventure.garrison_removable(index).is_some();
                garrison && !adventure.garrison_army(index).is_empty()
            };
            let owner = adventure.owner(index);
            army && !owner.is_some_and(|owner| adventure.allied(owner, player))
        })
        .filter_map(|&index| map.objects()[index].entrance(map))
        .filter(|&at| adventure.is_explored(player, at))
        .collect()
}
