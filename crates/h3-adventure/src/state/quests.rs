//! The quests' state (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, ADR-0016 point 1's
//! dynamic part): one block indexed by the quest objects' places among the static map's (every
//! Seer's Hut and Quest Guard, in object order, with a quest or none), none for a map without
//! one, so a fork of such a map costs nothing more; else one block the forks share, which a visit
//! or a battle's record copies (E12 T15, T16). Each entry: the quest still held, the players
//! whose heroes visited it, a defeat mission's record. Never shown but as the quest log tells
//! (E12 T17, `docs/06-security.md`): another player's visits and the records are in no view.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, StateHasher};

use super::{AdventureState, StaticMap};
use crate::ruleset::{AdventureRuleset, ObjectKind};
use crate::setup::{Holds, Mission};

/// What a quest object's quest stands at (ADV-QST-001; E12's increment 2 design note §18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestState {
    /// Whether its object holds a quest not yet completed: false for an object without a quest,
    /// cleared for everyone at its completion (E12 T15; a Quest Guard then leaves the map, a
    /// Seer's Hut stays).
    pub held: bool,
    /// The players whose heroes visited it, a bit by player id: set at each of its heroes'
    /// visits, before the check (E12 T15); per player, not per team, as the original's colours.
    pub visited: u8,
    /// A defeat mission's record (ADV-QST-008, E12 T16).
    pub record: QuestRecord,
}

/// A quest's defeat record (ADV-QST-008; E12's increment 2 design note §18, §23), by its mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestRecord {
    /// Not a defeat mission: nothing is recorded.
    Nothing,
    /// A hero mission's (3): the players whose heroes won or drew a battle against a hero of the
    /// quest's, a bit by player id.
    Heroes(u8),
    /// A monster mission's (4): the first player whose hero won or drew the monster's battle, let
    /// it flee or took it into its army; none yet.
    Monster(Option<PlayerId>),
}

impl QuestState {
    /// A quest object's state when the game is built: held when it holds a quest, visited by no
    /// one, its record empty.
    fn at_start(holds: &Holds) -> Self {
        let (held, record) = match holds {
            Holds::Quest(quest) => (
                true,
                match quest.mission {
                    Mission::DefeatHero(_) => QuestRecord::Heroes(0),
                    Mission::DefeatMonster(_) => QuestRecord::Monster(None),
                    _ => QuestRecord::Nothing,
                },
            ),
            _ => (false, QuestRecord::Nothing),
        };
        Self {
            held,
            visited: 0,
            record,
        }
    }
}

impl CanonicalHash for QuestState {
    /// The held flag, the visited bits, then the record: 0 nothing; 1 and the players' bits; 2,
    /// then 0 for none or 1 and the player.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_bool(self.held);
        h.write_u8(self.visited);
        match self.record {
            QuestRecord::Nothing => h.write_u8(0),
            QuestRecord::Heroes(players) => {
                h.write_u8(1);
                h.write_u8(players);
            }
            QuestRecord::Monster(first) => {
                h.write_u8(2);
                match first {
                    None => h.write_u8(0),
                    Some(player) => {
                        h.write_u8(1);
                        h.write_u8(player.raw());
                    }
                }
            }
        }
    }
}

impl StaticMap {
    /// Lists the quest objects (E12 T14a): every object of kind [`ObjectKind::SeerHut`] or
    /// [`ObjectKind::QuestGuard`], in object order, with a quest or none.
    pub(super) fn list_quests(&mut self, part: &AdventureRuleset) {
        self.quests = (self.objects.iter().enumerate())
            .filter(|(_, object)| {
                object
                    .object_type
                    .and_then(|id| part.object_type(id))
                    .is_some_and(|ty| {
                        matches!(ty.kind, ObjectKind::SeerHut | ObjectKind::QuestGuard)
                    })
            })
            .map(|(index, _)| index)
            .collect();
    }

    /// The quest objects' indices, in object order (ADV-QST-001; E12 T14a): every Seer's Hut and
    /// Quest Guard, with a quest or none; the state's quests are by their place here
    /// ([`AdventureState::quest`]).
    pub fn quests(&self) -> &[usize] {
        &self.quests
    }

    /// The place of the object at `index` among the quest objects, if it is one.
    pub fn quest_index(&self, index: usize) -> Option<usize> {
        self.quests.binary_search(&index).ok()
    }
}

/// The quests' block when the game is built (ADV-QST-001): each quest object's state at the start
/// ([`QuestState::at_start`]), none for a map without one.
pub(super) fn quests_at_start(map: &StaticMap) -> Option<Arc<[QuestState]>> {
    (!map.quests.is_empty()).then(|| {
        (map.quests.iter())
            .map(|&index| QuestState::at_start(&map.objects[index].holds))
            .collect::<Vec<_>>()
            .into()
    })
}

impl AdventureState {
    /// What the quest of the object at `index` stands at (ADV-QST-001; E12 T14a), if the object is
    /// a Seer's Hut or a Quest Guard of the static map ([`StaticMap::quests`]).
    pub fn quest(&self, index: usize) -> Option<&QuestState> {
        self.quests
            .as_deref()
            .zip(self.map.quest_index(index))
            .and_then(|(quests, place)| quests.get(place))
    }

    /// The quests' block in the state's hash (v34, E12 T14a): its number of entries (0 for none),
    /// then each one's ([`QuestState`]'s encoding).
    pub(super) fn hash_quests(&self, h: &mut StateHasher) {
        let quests = self.quests.as_deref().unwrap_or(&[]);
        h.write_len(quests.len());
        quests.iter().for_each(|quest| quest.hash_into(h));
    }
}
