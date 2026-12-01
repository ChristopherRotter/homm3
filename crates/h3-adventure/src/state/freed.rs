//! A defeated player's ownable objects made neutral (GAM-END-003, ADV-OWN-004; E10 T4, E10's
//! increment 1's design note §11; survey `E10-teams.md` §3 steps 3 to 6, the original's
//! `player_defeated` 0x4F11A0): its Shipyards, then its mines and Lighthouses, then its dwellings,
//! then its garrisons, each told freed. Its own module (the adventure lane's trap: code added to a
//! module of the reach's unit can move its codegen).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::PlayerId;

use super::AdventureState;
use super::economy::kind_at;
use crate::command::{AdventureEvent, AdventureEventKind, Sink};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};

/// The step of survey §3 that frees an ownable object of `kind` (3 the Shipyards, 4 the mines and
/// Lighthouses, 5 the dwellings, 6 the garrisons, from 0); none for a town, which no step frees
/// (a defeated player owns none: survey §2's rule).
const fn step(kind: &ObjectKind) -> Option<u8> {
    match kind {
        ObjectKind::Shipyard { .. } => Some(0),
        ObjectKind::Mine { .. }
        | ObjectKind::AbandonedMine { .. }
        | ObjectKind::Lighthouse { .. } => Some(1),
        ObjectKind::Dwelling { .. } | ObjectKind::RandomDwelling => Some(2),
        ObjectKind::Garrison { .. } => Some(3),
        _ => None,
    }
}

impl AdventureState {
    /// `player`'s ownable objects made neutral at its defeat (GAM-END-003, ADV-OWN-004; E10 T4,
    /// E10's design note §11; survey `E10-teams.md` §3 steps 3 to 6, `player_defeated` 0x4F11A0
    /// with `set_shipyard_owner` 0x4C6A30, `set_mine_owner` 0x4C66E0, `set_dwelling_owner`
    /// 0x4C67B0 and `garrison_set_owner` 0x4C6960, each with −1): in the original's order, every
    /// Shipyard it owns, then every mine (an abandoned one too) and Lighthouse, then every
    /// dwelling, then every map garrison, each in object order; each told as
    /// [`AdventureEventKind::ObjectFreed`] to the players that see it and to `player`, as a flag
    /// is ([`Self::flag`]). A mine's guards, a dwelling's counts and guards and a garrison's army
    /// stay; a Lighthouse's sea points stop counting for `player` and a dwelling's first creature
    /// for its towns' growth (both read the owners: the towns' counts follow, ADV-OWN-004). Its
    /// towns are not touched (it owns none, survey §2's rule), nor an ally's objects. Returns the
    /// freed objects' indices in the order told (the game tells the freed garrisons' views).
    /// Nothing is written when `player` owns none (a fork keeps sharing the owners' block).
    // rule: GAM-END-003, ADV-OWN-004
    pub fn free_owned<S: Sink>(
        &mut self,
        (core, part): (&Ruleset, &AdventureRuleset),
        player: PlayerId,
        sink: &mut S,
    ) -> Vec<usize> {
        let Some(owners) = self.owners.as_deref() else {
            return Vec::new();
        };
        let mut owned: Vec<(u8, usize, usize, ObjectTypeId)> = self
            .map
            .ownables()
            .iter()
            .zip(owners)
            .enumerate()
            .filter(|&(_, (_, &owner))| owner == Some(player))
            .filter_map(|(place, (&index, _))| {
                // An ownable always has a type of an owned kind (the map's ownables).
                kind_at(part, &self.map, index)
                    .and_then(step)
                    .zip(self.map.objects()[index].object_type)
                    .map(|(step, ty)| (step, place, index, ty))
            })
            .collect();
        // By step, then object order (an ownable's place is unique and in object order).
        let _ =
            h3_kernel::order::sort_by_unique_key(&mut owned, |&(step, place, ..)| (step, place));
        let mut freed = Vec::with_capacity(owned.len());
        for (_, place, index, object_type) in owned {
            self.owners
                .iter_mut()
                .for_each(|owners| Arc::make_mut(owners)[place] = None);
            let object = self.object_at(index);
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::ObjectFreed {
                    object_type,
                    anchor: object.anchor,
                },
                seen_by: self.object_viewers(core, object).with(player),
            });
            freed.push(index);
        }
        freed
    }
}
