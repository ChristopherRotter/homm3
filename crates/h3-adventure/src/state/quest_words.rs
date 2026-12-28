//! What a quest object speaks with (ADV-QST-014; E24 L9, MCL-Q564): which of the original's three
//! text variants its quest keeps and, for a Seer's Hut, its seer's name. Both are drawn when the
//! game is built, as the original draws them when it reads the map (`quest_init` 0x56CB80 the
//! variant, `seer_hut_load` 0x574610 the name), kept for the whole game and the same for every
//! player: the texts themselves are the client's (E12's increment 2 design note §25). No rule
//! reads them.
//!
//! The setup stream's last draws, after the towns' names (TWN-NAM-001), so no earlier draw moves;
//! none on a map without quest objects. Kept in the static map beside the quest objects, in the
//! state's hash with the quests' block.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_kernel::{Rng, StateHasher};

use super::AdventureState;
use super::quests::is_guard;
use crate::ruleset::AdventureRuleset;

/// The seers' names of the original (`SeerHut.txt`'s last 48 records, `seer_names_pointer`
/// 0x69FAB8): a name is its place among them, the text the client's.
pub const SEER_NAMES: u8 = 48;

/// The text variants of a quest (`SeerHut.txt`'s three columns of a seer's and of a guard's).
pub const QUEST_VARIANTS: u8 = 3;

/// What a quest object speaks with (ADV-QST-014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuestWords {
    /// Its quest's text variant, below [`QUEST_VARIANTS`]; 0 for an object without a quest.
    pub variant: u8,
    /// A Seer's Hut's seer, by its place among the names, below [`SEER_NAMES`]; none for a Quest
    /// Guard.
    pub seer: Option<u8>,
}

/// The names not given yet, in the names' order.
fn all() -> Vec<u8> {
    (0..SEER_NAMES).collect()
}

/// An index below `n` drawn from `draws`.
fn pick(n: usize, draws: &mut Rng) -> usize {
    let n = u32::try_from(n).unwrap_or(u32::MAX);
    usize::try_from(draws.below(n)).unwrap_or(0)
}

impl AdventureState {
    /// Draws what each quest object speaks with (ADV-QST-014), once, when the game is built: in the
    /// static map's object order, a quest's variant uniform below 3 (none for an object without
    /// a quest), then a Seer's Hut's seer uniform among the names no hut before it has, a hut
    /// without a quest too. Once every name is given they start again (ADV-QUIRK-79: the original
    /// divides by zero at the 49th hut).
    // rule: ADV-QST-014
    pub fn draw_quest_words(&mut self, part: &AdventureRuleset, draws: &mut Rng) {
        if self.map.quests.is_empty() {
            return;
        }
        let mut left = all();
        let words: Vec<QuestWords> = (self.map.quests.iter())
            .map(|&index| {
                let object = &self.map.objects[index];
                let variant = object.quest().map_or(0, |_| {
                    u8::try_from(draws.below(u32::from(QUEST_VARIANTS))).unwrap_or(0)
                });
                let hut = object.object_type.is_some_and(|ty| !is_guard(part, ty));
                let seer = hut.then(|| {
                    if left.is_empty() {
                        left = all();
                    }
                    left.remove(pick(left.len(), draws))
                });
                QuestWords { variant, seer }
            })
            .collect();
        Arc::make_mut(&mut self.map).quest_words = words;
    }

    /// What the quest object at `place` among the static map's speaks with
    /// ([`Self::draw_quest_words`]); before the draw, and in a player's world, the first variant
    /// and no name.
    pub(super) fn quest_words(&self, place: usize) -> QuestWords {
        (self.map.quest_words.get(place).copied()).unwrap_or_default()
    }

    /// The quest objects' words in the state's hash, after the quests' block: each one's variant
    /// and seer (255 for none); nothing before the draw and on a map without quest objects, whose
    /// encoding stays v34's.
    pub(super) fn hash_quest_words(&self, h: &mut StateHasher) {
        for words in &self.map.quest_words {
            h.write_u8(words.variant);
            h.write_u8(words.seer.unwrap_or(u8::MAX));
        }
    }
}
