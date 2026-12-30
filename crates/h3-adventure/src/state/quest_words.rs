//! What a quest object speaks with (ADV-QST-014; E24 L9, MCL-Q564): which of the original's three
//! text variants its quest keeps and, for a Seer's Hut, its seer's name. Both are drawn when the
//! game is built, as the original draws them when it reads the map (`quest_init` 0x56CB80 the
//! variant, `seer_hut_load` 0x574610 the name), kept for the whole game and the same for every
//! player: the texts themselves are the client's (E12's increment 2 design note §25). Beside them
//! the hero its mission names, where the map gives it a look of its own, so that the log names it
//! by it (ADV-QST-011). No rule reads them.
//!
//! The setup stream's last draws, after the towns' names (TWN-NAM-001), so no earlier draw moves;
//! none on a map without quest objects. Kept in the static map beside the quest objects, in the
//! state's hash with the quests' block.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{Rng, StateHasher};

use super::quests::is_guard;
use super::{AdventureState, StaticMap};
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::observe::{Known, KnownObject, KnownPart};
use crate::ruleset::AdventureRuleset;
use crate::setup::Mission;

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
    /// The hero its quest's mission names, only where the map gives it a look of its own in the
    /// game's (GAM-HER-006); fixed by the map, no draw.
    pub hero: Option<HeroId>,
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
    /// divides by zero at the 49th hut). `named` gives the hero a mission names where the map gives
    /// it a look of its own (`h3_game`'s, which keeps the looks).
    // rule: ADV-QST-014
    pub fn draw_quest_words(
        &mut self,
        part: &AdventureRuleset,
        named: impl Fn(&Mission) -> Option<HeroId>,
        draws: &mut Rng,
    ) {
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
                let hero = object.quest().and_then(|quest| named(&quest.mission));
                QuestWords {
                    variant,
                    seer,
                    hero,
                }
            })
            .collect();
        Arc::make_mut(&mut self.map).quest_words = words;
    }

    /// Every hut `player` visited with its seer (ADV-QST-014, ADV-VIS-006; E24 L9b: the original's
    /// hint names the seer of a hut whose visited bit the viewing player has, whatever became of
    /// its quest), in the static map's order; none before the words' draw.
    pub(crate) fn known_seers(&self, player: PlayerId) -> impl Iterator<Item = KnownObject> + '_ {
        let states = self.quests.as_deref().unwrap_or(&[]);
        (self.map.quests.iter().zip(states).enumerate())
            .filter(move |(_, (_, state))| state.visited_by(player))
            .filter_map(|(place, (&index, _))| self.known_seer(place, index))
    }

    /// The seer of the quest object at `place` among them, `index` among the map's objects; none
    /// for a guard.
    fn known_seer(&self, place: usize, index: usize) -> Option<KnownObject> {
        let object = &self.map.objects[index];
        let told = object.object_type.zip(self.quest_words(place).seer);
        told.map(|(object_type, seer)| KnownObject {
            object_type,
            anchor: object.anchor,
            known: Known::Seer(seer),
        })
    }

    /// Tells `player` alone the seer of the hut at `index`, which it visited for the first time
    /// ([`AdventureEventKind::ObjectKnown`]); nothing for a guard.
    pub(super) fn tell_seer<S: Sink>(&self, index: usize, player: PlayerId, sink: &mut S) {
        let place = self.map.quest_index(index);
        let told = place.and_then(|place| self.known_seer(place, index));
        if let Some(KnownObject {
            object_type,
            anchor,
            known: Known::Seer(seer),
        }) = told
        {
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::ObjectKnown {
                    object_type,
                    anchor,
                    part: KnownPart::Seer(seer),
                },
                seen_by: Viewers::NONE.with(player),
            });
        }
    }

    /// The words of a player's world `map` (`world.rs`; E31 T6e4a), whose object at each index was
    /// this map's at `old_of`'s: a quest of the viewer's log's (the only quests a world's objects
    /// hold), which its log tells, as they are; of a hut the viewer visited its seer alone
    /// ([`Self::known_seers`]); every other object's none.
    pub(super) fn world_quest_words(
        &self,
        map: &StaticMap,
        old_of: &[Option<usize>],
        viewer: PlayerId,
    ) -> Vec<QuestWords> {
        (map.quests.iter())
            .map(|&index| {
                let old = old_of[index].filter(|&old| self.quest_seen(old, viewer));
                let place = old.and_then(|old| self.map.quest_index(old));
                let words = place.map_or_else(QuestWords::default, |place| self.quest_words(place));
                if map.objects[index].quest().is_some() {
                    words
                } else {
                    QuestWords {
                        seer: words.seer,
                        ..QuestWords::default()
                    }
                }
            })
            .collect()
    }

    /// Whether `player` visited the quest object at `index` (its visited bit).
    pub(super) fn quest_seen(&self, index: usize, player: PlayerId) -> bool {
        self.quest(index)
            .is_some_and(|state| state.visited_by(player))
    }

    /// What the quest object at `place` among the static map's speaks with
    /// ([`Self::draw_quest_words`]); before the draw the first variant and no name.
    pub(super) fn quest_words(&self, place: usize) -> QuestWords {
        (self.map.quest_words.get(place).copied()).unwrap_or_default()
    }

    /// The quest objects' words in the state's hash, after the quests' block: each one's variant
    /// and seer (255 for none; its hero follows from the heroes and their looks, hashed by the
    /// game); nothing before the draw and on a map without quest objects, whose encoding stays
    /// v34's.
    pub(super) fn hash_quest_words(&self, h: &mut StateHasher) {
        for words in &self.map.quest_words {
            h.write_u8(words.variant);
            h.write_u8(words.seer.unwrap_or(u8::MAX));
        }
    }
}
