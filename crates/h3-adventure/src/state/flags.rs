//! The per-player state of object types (ADR-0016 point 1): the Cartographer types each player
//! bought (ADV-VIS-001, E08 T14b), the keys each player holds (ADV-VIS-003, T15a) and since E08
//! T115b the kind marks each player's team holds (ADV-BON-009, decision 302) and since E09 T80a
//! the Obelisks' marks (TWN-OBL-001; the town epic's design note §146, decision 303), laid out as
//! the original's flags, a byte of player bits per entry (bit `n` for the player with id `n`).
//! Only a player's own commands write its bits (ADR-0017 point 7; a kind mark the visitor's team's
//! bits, its allies' too since E10 T3a). The state holds them as one
//! small block the forks share, none until the first purchase or key: a fork costs nothing more
//! before and a reference count after (`bench-check`), and a write copies the block.

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, StateHasher};

use crate::command::bit;
use crate::ruleset::{KEY_COLOURS, ObjectTypeId};

/// The Cartographer types bought, the keys held, the kind marks and the Obelisks' marks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Flags {
    /// The Cartographer types bought, in type order, each with its player bits (game +0x4E372, a
    /// byte per kind).
    bought: Vec<(ObjectTypeId, u8)>,
    /// The keys, by colour: the player bits of the players holding it (game +0x4E364, a byte per
    /// colour; H3API's `keymasterVisited`).
    keys: [u8; KEY_COLOURS as usize],
    /// The kind marks (E08 T115b; ADV-BON-009), in type order, each with its player bits (game
    /// +0x4E344 + k, a byte per kind; `kinds_visited`).
    kinds: Vec<(ObjectTypeId, u8)>,
    /// The Obelisks' marks (E09 T80a; TWN-OBL-001), by the static map's obelisk number, each its
    /// player bits (game +0x4E3E9 + index, a byte per obelisk): empty until the first mark, then
    /// one byte per numbered obelisk.
    obelisks: Vec<u8>,
}

impl Flags {
    /// No type bought, no key held, no kind marked.
    pub(crate) const NONE: Self = Self {
        bought: Vec::new(),
        keys: [0; KEY_COLOURS as usize],
        kinds: Vec::new(),
        obelisks: Vec::new(),
    };

    /// The flags in `viewer`'s world (E31 T6e1, `world.rs`): its own bits alone (another
    /// player's purchases, keys and marks never show, ADR-0016 point 6), the Obelisks' marks by
    /// the world's `obelisks` numbers, each of which `old` gives the old number of; none when
    /// nothing is left.
    pub(crate) fn world(
        &self,
        viewer: PlayerId,
        obelisks: usize,
        old: impl Fn(usize) -> Option<usize>,
    ) -> Option<Self> {
        let own = bit(viewer);
        let types = |types: &[(ObjectTypeId, u8)]| -> Vec<(ObjectTypeId, u8)> {
            (types.iter())
                .map(|&(ty, players)| (ty, players & own))
                .filter(|&(_, players)| players != 0)
                .collect()
        };
        let marks: Vec<u8> = (0..obelisks)
            .map(|number| {
                old(number)
                    .and_then(|n| self.obelisks.get(n))
                    .map_or(0, |p| p & own)
            })
            .collect();
        let world = Self {
            bought: types(&self.bought),
            keys: self.keys.map(|players| players & own),
            kinds: types(&self.kinds),
            obelisks: if marks.iter().any(|&players| players != 0) {
                marks
            } else {
                Vec::new()
            },
        };
        (world != Self::NONE).then_some(world)
    }

    /// Whether `player` holds the kind mark of `object_type`.
    pub(crate) fn knows_kind(&self, player: PlayerId, object_type: ObjectTypeId) -> bool {
        self.kinds
            .binary_search_by_key(&object_type, |&(ty, _)| ty)
            .is_ok_and(|at| self.kinds[at].1 & bit(player) != 0)
    }

    /// The types whose kind mark `player` holds, in type order.
    pub(crate) fn kinds(&self, player: PlayerId) -> impl Iterator<Item = ObjectTypeId> + '_ {
        let player = bit(player);
        self.kinds
            .iter()
            .filter(move |&&(_, players)| players & player != 0)
            .map(|&(ty, _)| ty)
    }

    /// The players of the bits `players` hold the kind mark of `object_type`.
    pub(crate) fn mark_kind(&mut self, players: u8, object_type: ObjectTypeId) {
        match self.kinds.binary_search_by_key(&object_type, |&(ty, _)| ty) {
            Ok(at) => self.kinds[at].1 |= players,
            Err(at) => self.kinds.insert(at, (object_type, players)),
        }
    }

    /// Whether `player` has bought `object_type`.
    pub(crate) fn has_bought(&self, player: PlayerId, object_type: ObjectTypeId) -> bool {
        self.bought
            .binary_search_by_key(&object_type, |&(ty, _)| ty)
            .is_ok_and(|at| self.bought[at].1 & bit(player) != 0)
    }

    /// The types `player` has bought, in type order.
    pub(crate) fn bought(&self, player: PlayerId) -> impl Iterator<Item = ObjectTypeId> + '_ {
        let player = bit(player);
        self.bought
            .iter()
            .filter(move |&&(_, players)| players & player != 0)
            .map(|&(ty, _)| ty)
    }

    /// `player` has bought `object_type`.
    pub(crate) fn buy(&mut self, player: PlayerId, object_type: ObjectTypeId) {
        match self
            .bought
            .binary_search_by_key(&object_type, |&(ty, _)| ty)
        {
            Ok(at) => self.bought[at].1 |= bit(player),
            Err(at) => self.bought.insert(at, (object_type, bit(player))),
        }
    }

    /// The keys `player` holds: bit `c` for the colour `c`.
    pub(crate) fn keys(&self, player: PlayerId) -> u8 {
        let player = bit(player);
        self.keys
            .iter()
            .zip(0u8..)
            .filter(|&(&players, _)| players & player != 0)
            .fold(0, |keys, (_, colour)| keys | 1 << colour)
    }

    /// Whether `player` holds the key of `colour` (none of a colour past [`KEY_COLOURS`]).
    pub(crate) fn has_key(&self, player: PlayerId, colour: u8) -> bool {
        self.keys
            .get(usize::from(colour))
            .is_some_and(|&players| players & bit(player) != 0)
    }

    /// Whether `player` holds the mark of the obelisk numbered `number`.
    pub(crate) fn has_obelisk(&self, player: PlayerId, number: u8) -> bool {
        self.obelisks
            .get(usize::from(number))
            .is_some_and(|&players| players & bit(player) != 0)
    }

    /// The obelisks whose mark `player` holds (`player_obelisks_visited` 0x4BABA0).
    pub(crate) fn obelisks(&self, player: PlayerId) -> u8 {
        let player = bit(player);
        let held = self
            .obelisks
            .iter()
            .filter(|&&players| players & player != 0);
        u8::try_from(held.count()).unwrap_or(u8::MAX)
    }

    /// The players of the bits `players` hold the mark of the obelisk numbered `number`, below
    /// `count`, the numbered (the marks laid out for all of them at the first).
    pub(crate) fn mark_obelisk(&mut self, players: u8, number: u8, count: u8) {
        if self.obelisks.is_empty() {
            self.obelisks = vec![0; usize::from(count)];
        }
        self.obelisks[usize::from(number)] |= players;
    }

    /// `player` holds the key of `colour` (a colour of [`KEY_COLOURS`]; another holds nothing).
    pub(crate) fn give_key(&mut self, player: PlayerId, colour: u8) {
        self.keys
            .get_mut(usize::from(colour))
            .into_iter()
            .for_each(|players| *players |= bit(player));
    }
}

impl CanonicalHash for Flags {
    /// The types bought as length and entries in type order (the type, then its player bits);
    /// then the keys, a byte of player bits per colour; since the adventure state hash v24 (E08
    /// T115b) the kind marks as the types bought; since v33 (E09 T80a) the Obelisks' marks, their
    /// length and a byte each.
    fn hash_into(&self, h: &mut StateHasher) {
        hash_types(&self.bought, h);
        for players in self.keys {
            h.write_u8(players);
        }
        hash_types(&self.kinds, h);
        h.write_len(self.obelisks.len());
        for players in &self.obelisks {
            h.write_u8(*players);
        }
    }
}

/// A list of types with their player bits: its length, then each type and its byte.
fn hash_types(types: &[(ObjectTypeId, u8)], h: &mut StateHasher) {
    h.write_len(types.len());
    for (object_type, players) in types {
        object_type.hash_into(h);
        h.write_u8(*players);
    }
}
