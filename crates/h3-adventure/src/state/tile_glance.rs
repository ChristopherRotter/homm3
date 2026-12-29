//! What a right press on a tile tells its viewer beside its view (ADV-INF-009; E24 L3, the map
//! client's, `cross-lane`; the original's `object_popup_text` 0x4137C0): whether the ground can be
//! dug (`tile_diggable` 0x4FCCF0, GENRLTXT 331) and, where the hint shows an object's guards (a
//! mine's to every viewer, ADV-OWN-003; a creature bank's to a team that visited it, ADV-BNK-006),
//! each of their kinds with the size word of its count (`army_description_text` 0x40ABE0 with its
//! argument set), where the hint names one kind alone. Never a count. And the seer of a Seer's Hut
//! the player visited, also once its quest is done (`seer_hut_popup_text` 0x5743E0: the record's bit
//! of the player and its name; the quest log tells it with a quest still held alone, ADV-QST-014).

use alloc::vec::Vec;

use h3_content::CreatureTypeId;
use h3_contracts::{ArmyStack, PlayerId};

use super::AdventureState;
use crate::ruleset::AdventureRuleset;
use crate::setup::Pos;

/// What a right press on a tile tells its viewer beside its view (ADV-INF-009,
/// [`AdventureState::tile_glance`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TileGlance {
    /// Whether the tile can be dug as it stands ([`AdventureState::diggable`]).
    pub diggable: bool,
    /// The kinds of the guards the viewer's hint shows, in the order of their first stacks; empty
    /// without such guards.
    pub guards: Vec<GuardKind>,
    /// The seer of the Seer's Hut visited from the tile, by its place among the 48 names
    /// ([`super::QuestWords::seer`]), once a hero of the viewer visited it.
    pub seer: Option<u8>,
}

/// A kind among an object's guards as the popup names it (ADV-INF-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardKind {
    /// Its creature.
    pub creature: CreatureTypeId,
    /// The word of its count, its stacks together ([`crate::MonsterParams::count_word`]).
    pub count_word: u8,
}

impl AdventureState {
    /// What a right press on `at` tells `viewer` beside its view (ADV-INF-009; E24 L3): none for a
    /// tile it has not explored that no object with an explored tile is visited from, one off the
    /// map among them. A look: it changes nothing.
    // rule: ADV-INF-009
    pub fn tile_glance(
        &self,
        part: &AdventureRuleset,
        viewer: PlayerId,
        at: Pos,
    ) -> Option<TileGlance> {
        let object = self.tile_index(at);
        let seen = self.is_explored(viewer, at)
            || object.is_some_and(|index| {
                self.object_at(index)
                    .tiles(&self.map)
                    .any(|pos| self.is_explored(viewer, pos))
            });
        seen.then(|| TileGlance {
            diggable: self.diggable(part, at),
            guards: object.map_or_else(Vec::new, |index| self.guard_kinds(part, viewer, index)),
            seer: object.and_then(|index| self.seer_met(viewer, index)),
        })
    }

    /// The seer of the Seer's Hut at `index` that a hero of `viewer` visited, its quest held or
    /// not; none for any other object.
    fn seer_met(&self, viewer: PlayerId, index: usize) -> Option<u8> {
        let place = self.map.quest_index(index)?;
        let met = (self.quest(index)).is_some_and(|state| state.visited_by(viewer));
        self.quest_words(place).seer.filter(|_| met)
    }

    /// The kinds of the guards of the object at `index` that `viewer`'s hint shows
    /// ([`crate::ObjectView::guards`]'s: a mine's, a visited bank's with guards standing), their
    /// stacks merged by creature in slot order as `army_add_stack` 0x44ACE0 merges them.
    fn guard_kinds(
        &self,
        part: &AdventureRuleset,
        viewer: PlayerId,
        index: usize,
    ) -> Vec<GuardKind> {
        let mine = self.mine_guards(part, index);
        let bank = || {
            // A bank's alone: a guarded pile's stay hidden (ADV-PIK-004).
            (self.object_at(index).object_type)
                .and_then(|ty| part.object_type(ty))
                .and_then(|ty| ty.kind.bank())
                .and_then(|_| self.bank_view(part, viewer, index).1)
                .map_or(&[][..], |_| self.guards_left(index))
        };
        let army: &[ArmyStack] = if mine.is_empty() { bank() } else { &mine };
        let mut kinds: Vec<(CreatureTypeId, u32)> = Vec::new();
        for stack in army {
            match kinds.iter_mut().find(|(kind, _)| *kind == stack.creature) {
                Some((_, count)) => *count = count.saturating_add(stack.count),
                None => kinds.push((stack.creature, stack.count)),
            }
        }
        let words = part.params().monsters();
        kinds
            .into_iter()
            .map(|(creature, count)| GuardKind {
                creature,
                count_word: words.map_or(0, |words| words.count_word(count)),
            })
            .collect()
    }
}
