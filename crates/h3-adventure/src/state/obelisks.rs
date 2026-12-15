//! The Obelisks (TWN-OBL-001; E09 T80a, the town epic's design note §146, decision 303; survey
//! `E09-travel-grail.md` §4): the static map numbers the first of the part's `obelisks` by their
//! entrance tiles at the new game (`setup_obelisk_index` 0x4C19A7), and a visit marks the
//! obelisk for every player of the visitor's team, a byte of player bits per numbered obelisk in
//! the state's flags (`visit_obelisk_case` 0x4A9872). A team's marks are what the puzzle map
//! uncovers (E09 T81) and the Thieves' Guild's row 5 ranks (TWN-TAV-008). An Obelisk past the
//! cap is not numbered and its visit is a repeat's (`TWN-QUIRK-32`, fixed by construction: the
//! original reads an index the load left in the tile's word).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};

use super::{AdventureState, StaticMap};
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::Pos;

impl StaticMap {
    /// Numbers the Obelisks (TWN-OBL-001; [`ObjectKind::Obelisk`]): the original walks the tiles
    /// level, row, then column and gives the k-th Obelisk whose entrance it meets the number k
    /// while fewer than the part's cap are numbered (`setup_obelisk_index` 0x4C19A7; the count at
    /// game +0x4E3E8 stops there); two on one entrance by their order in the map. An Obelisk
    /// visited from no tile of the map is met by no walk and not numbered.
    pub(super) fn number_obelisks(&mut self, part: &AdventureRuleset) {
        let cap = usize::from(part.params().obelisks().unwrap_or(0));
        let entrances: Vec<(u8, u16, u16, usize)> = (self.objects.iter().enumerate())
            .filter(|(_, object)| {
                object
                    .object_type
                    .and_then(|id| part.object_type(id))
                    .is_some_and(|ty| matches!(ty.kind, ObjectKind::Obelisk))
            })
            .filter_map(|(index, object)| {
                let at = object.entrance(self)?;
                Some((at.level, at.y, at.x, index))
            })
            .collect();
        // The next by (level, row, column, index), each key unique: a selection, no sort (a
        // map holds a few; a `BTreeSet` here moved the reach loops' codegen unit, the lane's
        // `TRAPS.md`).
        let mut last = None;
        while self.obelisks.len() < cap {
            let next = (entrances.iter())
                .filter(|&&key| last.is_none_or(|last| key > last))
                .min();
            let Some(&key) = next else { break };
            self.obelisks.push(key.3);
            last = Some(key);
        }
    }

    /// The numbered Obelisks' object indices by their number (TWN-OBL-001).
    pub fn obelisks(&self) -> &[usize] {
        &self.obelisks
    }

    /// How many Obelisks the new game numbered (TWN-OBL-001: the original's count, never
    /// recounted; the puzzle's n, E09 T81); in a player's world also those it does not keep
    /// (E31 T6e4b2, `world.rs`).
    pub fn obelisk_count(&self) -> u8 {
        u8::try_from(self.obelisks.len())
            .unwrap_or(u8::MAX)
            .saturating_add(self.unseen_obelisks)
    }

    /// The number of the Obelisk at object index `object`, if it was numbered.
    pub fn obelisk_number(&self, object: usize) -> Option<u8> {
        (self.obelisks.iter().position(|&index| index == object))
            .and_then(|number| u8::try_from(number).ok())
    }
}

impl AdventureState {
    /// The visit of an Obelisk (TWN-OBL-001; `visit_obelisk_case` 0x4A9872) by `player`'s hero
    /// `hero`: a numbered one whose mark the player does not hold is marked for every player of
    /// its team, humans and computers alike (its allies, [`Self::allied`]), a first visit; else,
    /// or for an Obelisk past the cap (`TWN-QUIRK-32`), nothing changes. Either way told to the
    /// team ([`AdventureEventKind::ObeliskVisited`]). The visit is the visitor's step's alone: no
    /// price, no question.
    // rule: TWN-OBL-001
    pub(super) fn visit_obelisk<S: Sink>(
        &mut self,
        (player, hero): (PlayerId, HeroId),
        (object, object_type, anchor): (usize, ObjectTypeId, Pos),
        sink: &mut S,
    ) {
        let team = (0..self.players)
            .map(PlayerId::new)
            .filter(|&p| self.allied(p, player))
            .fold(Viewers::NONE, Viewers::with);
        // TWN-QUIRK-32: an Obelisk past the cap has no number, its visit a repeat's.
        let first = self
            .map
            .obelisk_number(object)
            .filter(|&number| !self.has_obelisk(player, number));
        if let Some(number) = first {
            let count = self.map.obelisk_count();
            let flags = Arc::make_mut(self.flags.get_or_insert_with(Arc::default));
            flags.mark_obelisk(team.bits(), number, count);
        }
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::ObeliskVisited {
                hero,
                object_type,
                anchor,
                first: first.is_some(),
            },
            seen_by: team,
        });
    }

    /// Whether `player` holds the mark of the obelisk numbered `number` (TWN-OBL-001).
    pub fn has_obelisk(&self, player: PlayerId, number: u8) -> bool {
        self.flags
            .as_deref()
            .is_some_and(|flags| flags.has_obelisk(player, number))
    }

    /// The obelisks whose mark `player` holds (TWN-OBL-001; `player_obelisks_visited` 0x4BABA0):
    /// its team's marks, the puzzle's v (E09 T81) and the Thieves' Guild's row 5 (TWN-TAV-008).
    pub fn obelisks_visited(&self, player: PlayerId) -> u8 {
        self.flags
            .as_deref()
            .map_or(0, |flags| flags.obelisks(player))
    }
}
