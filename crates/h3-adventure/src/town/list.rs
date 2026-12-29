//! Each player's list of towns (TWN-LST-001; the map client lane's ask of 2026-12-23, MCL-Q38 (a);
//! `docs/epics/E24-design-m7.md` §7.92): the original's player record's list at +0x40 with its count
//! at +0x3E. At the new game the towns stand by their entrances' tiles, level by level, row by row,
//! each row from the left (`setup_towns` 0x4CAA70 walks the map so and `town_change_owner`
//! 0x4C61E0 writes each town at the end of its owner's list); a town taken later joins the end of
//! its new owner's (0x4C6414 to 0x4C642E), and the list it leaves closes up
//! (`town_remove_from_owner` 0x5BE2D0). Kept as each town's place in its owner's list, as the
//! heroes' is ([`crate::HeroOnMap::listed`]), in the town lane's block of the state (the
//! merchants', so that a fork pays nothing for it).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_contracts::{PlayerId, TownId};
use h3_kernel::StateHasher;

use crate::ruleset::MAX_PLAYERS;
use crate::state::AdventureState;

/// Each player's number of towns counted so far, by player id.
type Counts = [u16; MAX_PLAYERS as usize];

/// The next place in `owner`'s list by `counts`, which counts it; 0 for a neutral town.
fn next_place(counts: &mut Counts, owner: Option<PlayerId>) -> u16 {
    owner
        .and_then(|owner| counts.get_mut(usize::from(owner.raw())))
        .map_or(0, |count| {
            let place = *count;
            *count += 1;
            place
        })
}

impl AdventureState {
    /// The owner of each town, by `TownId`.
    fn town_owners(&self) -> Vec<Option<PlayerId>> {
        (self.map().towns().iter())
            .map(|&index| self.owner(index))
            .collect()
    }

    /// `player`'s list of towns (TWN-LST-001): the towns it owns in the order they joined it, the
    /// new game's by their entrances' tiles. Empty for a player without towns or outside the game.
    // rule: TWN-LST-001
    pub fn town_list(&self, player: PlayerId) -> Vec<TownId> {
        let mut listed: Vec<(u16, TownId)> = (0..=u16::MAX)
            .map(TownId::new)
            .zip(self.town_owners())
            .zip(&self.merchants().listed)
            .filter(|&((_, owner), _)| owner == Some(player))
            .map(|((town, _), &place)| (place, town))
            .collect();
        // One owner's places are distinct; the id makes the key unique whatever happens.
        let _ = h3_kernel::order::sort_by_unique_key(&mut listed, |&key| key);
        listed.into_iter().map(|(_, town)| town).collect()
    }

    /// Lists the towns of a game just built (TWN-LST-001): each owner's by their entrances' tiles
    /// (the anchor for a town visited from no tile of the map), level by level, row by row, each
    /// row from the left, whatever the map's order.
    // rule: TWN-LST-001
    pub(crate) fn list_towns(&mut self) {
        let map = self.map();
        let mut order: Vec<_> = (0..=u16::MAX)
            .map(TownId::new)
            .zip(map.towns())
            .map(|(town, &index)| {
                let at = map
                    .town_entrance(town)
                    .unwrap_or(map.objects()[index].anchor);
                (at.level, at.y, at.x, town)
            })
            .collect();
        // The id makes the key unique.
        let _ = h3_kernel::order::sort_by_unique_key(&mut order, |&key| key);
        let owners = self.town_owners();
        let mut counts = Counts::default();
        let mut listed = alloc::vec![0; owners.len()];
        for (.., town) in order {
            listed[town.index()] = next_place(&mut counts, owners[town.index()]);
        }
        Arc::make_mut(self.merchants_mut()).listed = listed;
    }

    /// Moves `town`, a town of the map still its old owner's, to the end of `player`'s list
    /// (TWN-LST-001), as [`Self::capture_town`] gives it: the towns after it in its old owner's
    /// list move up one place.
    // rule: TWN-LST-001
    pub(super) fn relist_town(&mut self, town: TownId, player: PlayerId) {
        let owners = self.town_owners();
        let old = owners[town.index()];
        // A fork's shared block is copied first; the game's own is changed in place.
        let listed = &mut Arc::make_mut(self.merchants_mut()).listed;
        let left = listed[town.index()];
        let mut end = 0;
        for (at, (place, owner)) in listed.iter_mut().zip(owners).enumerate() {
            // A neutral town is in no list: its place stays 0.
            if at == town.index() || owner.is_none() {
                continue;
            }
            if owner == old && *place > left {
                *place -= 1;
            }
            if owner == Some(player) {
                end += 1;
            }
        }
        listed[town.index()] = end;
    }

    /// The towns' places in `viewer`'s world (the ai lane's `world.rs`), whose towns, by `TownId`,
    /// have the owners `owners`: the viewer's own as they stand; another player's list is never
    /// told (TWN-LST-001), so its towns there stand in id order.
    pub(crate) fn world_town_places(
        &self,
        viewer: PlayerId,
        owners: impl Iterator<Item = Option<PlayerId>>,
    ) -> Vec<u16> {
        let mut counts = Counts::default();
        owners
            .zip(&self.merchants().listed)
            .map(|(owner, &place)| {
                if owner == Some(viewer) {
                    place
                } else {
                    next_place(&mut counts, owner)
                }
            })
            .collect()
    }

    /// Hashes the towns' places in their owners' lists (the adventure state hash v37), by
    /// `TownId`, 0 for a neutral town.
    pub(crate) fn hash_town_list(&self, h: &mut StateHasher) {
        let listed = &self.merchants().listed;
        h.write_len(listed.len());
        for &place in listed {
            h.write_u16(place);
        }
    }
}

#[cfg(test)]
mod tests;
