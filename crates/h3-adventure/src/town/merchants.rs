//! The Artifact Merchants' stock (TWN-STK-001, -002; E09 T57, the town epic's design note §108,
//! decisions 207, 212 and 214; survey `E09-trades.md` §3): one stock for the whole game, an
//! artifact or nothing per class of the town part's `merchants_stock` (the original's three
//! treasures, three minors and a major at game +0x1F664), drawn on the random artifacts' marks
//! the build left (ADV-OBJ-006, the original's game +0x4E224), which it keeps: at the new game
//! after every other setup draw and on each month's first day from the second, every entry anew
//! whether sold or not. The game calls the draws (`h3_game`'s `town/merchants.rs`); the market
//! at a town reads and empties the entries (E09 T58a1, `state/markets.rs`' checks).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::mem;

use h3_content::{ArtifactClass, ArtifactTypeId, Ruleset};
use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use super::TownSea;
use crate::ruleset::MAX_PLAYERS;
use crate::state::{AdventureState, ArtifactMarks, ArtifactPool};

/// The merchants' block of the adventure state (E09 T57): the random artifacts' marks and the
/// stock drawn on them. Since E09 T68c also the towns' sea points (`sea.rs`), since E09 T80b the
/// Grail's presence (`grail.rs`): the town lane's block, always present, so that a fork pays
/// nothing for them (a field of their own, even an empty `Option<Arc>`, cost `bench-check`'s
/// forks 9 to 21 Ir a fork: the state's copy and drop).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Merchants {
    /// The random artifacts' marks as the build's draws and every stock's since left them.
    marks: ArtifactMarks,
    /// The stock, an entry per class of the last draw's classes in order: an artifact, or none
    /// where the pool gave none (`TWN-QUIRK-21`). Empty until the game's first draw.
    stock: Vec<Option<ArtifactTypeId>>,
    /// The towns' sea points by player id (TWN-LHT-001, E09 T68c; `sea.rs`), the entries past the
    /// players 0; every one 0 until the game sets them.
    pub(super) sea: TownSea,
    /// Whether the Grail lies buried at its place (TWN-GRL-001, E09 T80b; `grail.rs`; the
    /// original's game +0x1F696): set by the new game's draw where it places one, cleared by the
    /// dig that finds it (E09 T82). Here, in the town lane's block, so a fork pays nothing.
    pub(super) grail: bool,
    /// Each town's place in its owner's list of towns, by `TownId` (TWN-LST-001; `list.rs`): an
    /// owner's towns hold the places 0 to n − 1, a neutral town 0. Here, so a fork pays nothing.
    pub(super) listed: Vec<u16>,
}

impl Merchants {
    /// The block of a state just built: the build's `marks`, no stock yet, no towns' sea points,
    /// no Grail buried and no town listed ([`AdventureState::list_towns`]).
    pub(crate) const fn new(marks: ArtifactMarks) -> Self {
        Self {
            marks,
            stock: Vec::new(),
            sea: [0; MAX_PLAYERS as usize],
            grail: false,
            listed: Vec::new(),
        }
    }
}

impl Merchants {
    /// The block in `viewer`'s world (E31 T6e2, the ai lane's `cross-lane`, AI-Q84; ADR-0030 point
    /// 14, survey §5.2 row 22): the stock while the merchants' window is open to the player
    /// (`open`), else no entry at all, where a game's holds one per class of its rules, sold or
    /// not: a stock not shown is told from one sold out (E31 T7d); the random artifacts' marks the bans alone
    /// ([`ArtifactMarks::world`]); since E31 T6e3 the towns' sea points the viewer's own alone,
    /// every other player's 0 (its towns' Lighthouses are none in a world but where its buildings
    /// show); since E31 T6e4b2 the Grail's presence the caller's guess (`grail`, `world.rs`'s
    /// `WorldShown::grail`), and the towns' places in their owners' lists the caller's too
    /// (`listed`, [`AdventureState::world_town_places`]).
    pub(crate) fn world(
        &self,
        (open, viewer): (bool, PlayerId),
        grail: bool,
        listed: Vec<u16>,
    ) -> Self {
        Self {
            marks: self.marks.world(),
            stock: if open { self.stock.clone() } else { Vec::new() },
            sea: core::array::from_fn(|player| {
                if player == viewer.index() {
                    self.sea[player]
                } else {
                    0
                }
            }),
            grail,
            listed,
        }
    }
}

impl AdventureState {
    /// The Artifact Merchants' stock (TWN-STK-001, -002; E09 T57): an entry per class of the
    /// town part's `merchants_stock` in order, an artifact or none (a draw that found none,
    /// `TWN-QUIRK-21`); empty before the game's first draw, and in a player's world while the
    /// window is closed to it. Every town's and every player's.
    pub fn merchants_stock(&self) -> &[Option<ArtifactTypeId>] {
        &self.merchants().stock
    }

    /// Whether the scenario bans `artifact` (GAM-SET-003; its victory's artifact too, GAM-VIC-016):
    /// the random artifacts' ban marks kept here since the build (ADV-OBJ-006; never drawn). Read
    /// by the original computer's fixed side of its artifacts' mean (E31 T4d1c, survey §5.5 #71,
    /// CPU-STA-008; `cross-lane`, the user's). An artifact past the marks is not banned.
    pub fn artifact_banned(&self, artifact: ArtifactTypeId) -> bool {
        self.merchants().marks.banned(artifact.index())
    }

    /// Draws the Artifact Merchants' whole stock anew from `draws` (TWN-STK-001 at the new game,
    /// TWN-STK-002 on a month's first day; E09 T57, the town epic's design note §108): for each of
    /// `classes` in order (the town part's `merchants_stock`) one artifact of that class from the
    /// random artifacts' pool on the marks kept (ADV-OBJ-006's picker: equal chances among the
    /// class's unmarked artifacts, the marks restarting from the bans when none is left, then any
    /// class but Special; the drawn one marked), the old entries replaced whether sold or not and
    /// their marks kept. **`TWN-QUIRK-21`** (T-24 fixed): where even the fallback finds none
    /// (every artifact banned) the entry stays empty; the original's picker loops for ever. With
    /// no class nothing is drawn and the stock is empty.
    // rule: TWN-STK-001, TWN-STK-002
    pub fn draw_merchants(&mut self, core: &Ruleset, classes: &[ArtifactClass], draws: &mut Rng) {
        // A fork's shared block is copied first; the game's own is drawn in place.
        let merchants = Arc::make_mut(self.merchants_mut());
        let mut pool = ArtifactPool::resume(core, mem::take(&mut merchants.marks));
        merchants.stock.clear();
        let stock = classes.iter().map(|&class| pool.draw(&[class], draws));
        merchants.stock.extend(stock);
        merchants.marks = pool.into_marks();
    }

    /// Draws one artifact of `class` from the random artifacts' pool on the marks kept, marked
    /// given (ADV-OBJ-006's picker, as [`Self::draw_merchants`]' entries): the starting bonus
    /// Artifact's treasure (GAM-BON-004; E10 T15a, the adventure lane's `cross-lane`, increment 3's
    /// design note §44), which the game draws from the setup stream before the merchants' first
    /// stock, so their picker sees it given (the original's `new_game_heroes` 0x4C035F before
    /// `merchant_stock_draw` 0x4C0477). None where even the picker's fallback finds none.
    // rule: GAM-BON-004
    pub fn draw_start_artifact(
        &mut self,
        core: &Ruleset,
        class: ArtifactClass,
        draws: &mut Rng,
    ) -> Option<ArtifactTypeId> {
        // A fork's shared block is copied first; the game's own is drawn in place.
        let merchants = Arc::make_mut(self.merchants_mut());
        let mut pool = ArtifactPool::resume(core, mem::take(&mut merchants.marks));
        let drawn = pool.draw(&[class], draws);
        merchants.marks = pool.into_marks();
        drawn
    }

    /// Empties the stock's entry `entry` (TWN-MKT-004; E09 T58a1): a purchase at any town's
    /// Artifact Merchants, the entry empty for every town and player until the next month's draw
    /// (survey `E09-trades.md` §3.3). An entry past the stock changes nothing (the purchase's
    /// check found it).
    // rule: TWN-MKT-004
    pub(crate) fn empty_merchants_entry(&mut self, entry: u8) {
        // A fork's shared block is copied first; the game's own is changed in place.
        let merchants = Arc::make_mut(self.merchants_mut());
        if let Some(slot) = merchants.stock.get_mut(usize::from(entry)) {
            *slot = None;
        }
    }

    /// Hashes the merchants' block (the adventure state hash v30, E09 T57): the stock as its
    /// length and each entry (0 for none, else 1 and the artifact), then the marks
    /// ([`ArtifactMarks::hash_into`]).
    pub(crate) fn hash_merchants(&self, h: &mut StateHasher) {
        let merchants = self.merchants();
        h.write_len(merchants.stock.len());
        for entry in &merchants.stock {
            match entry {
                None => h.write_u8(0),
                Some(artifact) => {
                    h.write_u8(1);
                    artifact.hash_into(h);
                }
            }
        }
        merchants.marks.hash_into(h);
    }
}

#[cfg(test)]
mod tests;
