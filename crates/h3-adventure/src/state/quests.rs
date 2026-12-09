//! The quests' state (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, ADR-0016 point 1's
//! dynamic part): one block indexed by the quest objects' places among the static map's (every
//! Seer's Hut and Quest Guard, in object order, with a quest or none), none for a map without
//! one, so a fork of such a map costs nothing more; else one block the forks share, which a visit
//! or a battle's record copies (E12 T15, T16). Each entry: the quest still held, the players
//! whose heroes visited it, a defeat mission's record. Never shown but as the quest log tells
//! (E12 T17, `docs/06-security.md`): another player's visits and the records are in no view.
//!
//! Since E12 T14b the rules the visit, the computer's search and its value share: a quest's
//! identifiers resolved and checked at the build ([`targets_found`], ADV-QST-009) and the nine
//! missions' check on a visiting hero ([`QuestSetup::met`], ADV-QST-002).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{ArmyStack, PlayerId};
use h3_heroes::{HeroDetails, primary_skills};
use h3_kernel::{CanonicalHash, StateHasher};

use super::{AdventureState, MapObject, StaticMap};
use crate::command::bit;
use crate::ruleset::{AdventureRuleset, ObjectKind};
use crate::setup::{AdventureSetup, Holds, Mission, QuestSetup};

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
    /// Whether `visitor` meets the quest of the object at `index` (ADV-QST-002; E12 T14b): its
    /// quest's check ([`QuestSetup::met`]) with the quest's state; false when the object is no
    /// quest object of the static map or holds no quest.
    pub fn quest_met(&self, core: &Ruleset, index: usize, visitor: &QuestVisitor<'_>) -> bool {
        let quest = self.map.objects.get(index).and_then(MapObject::quest);
        quest
            .zip(self.quest(index))
            .is_some_and(|(quest, state)| quest.met(core, state, visitor))
    }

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

impl MapObject {
    /// The quest it holds, if it is a Seer's Hut or a Quest Guard with one (ADV-QST-001; E12
    /// T14b: the setup gives a quest, and only a quest, to an object of those kinds).
    pub fn quest(&self) -> Option<&QuestSetup> {
        match &self.holds {
            Holds::Quest(quest) => Some(quest),
            _ => None,
        }
    }
}

/// Whether a quest's identifiers name what the game has (ADV-QST-009; E12 T14b, E12's increment 2
/// design note §24, E12 decision 47; ADR-0015 point 4), checked when the game is built: a
/// defeat-a-hero mission's hero one of the setup's placed heroes (its record, which a defeat and a
/// re-hire keep, keeps the type the build placed or drew: the original resolves the map's
/// identifier to that type, `quest_hero_resolve` 0x56E6F0; a prisoner's identifier is E12 T19's
/// reading), a
/// defeat-a-monster mission's object a wandering monster of the static map (a random monster's
/// object, whose creature the build draws in place: `quest_monster_resolve` 0x56EF20 keeps its
/// tile), a be-a-player mission's player one of the game's. A mission whose identifier names
/// nothing on the map holds none ([`Mission::DefeatHero`]'s and [`Mission::DefeatMonster`]'s):
/// kept, a quest nothing meets ([`QuestSetup::met`]). A be-a-hero mission's type is checked with
/// the static map (the ruleset's).
// rule: ADV-QST-009
pub(super) fn targets_found(setup: &AdventureSetup, quest: &QuestSetup) -> bool {
    match quest.mission {
        Mission::DefeatHero(Some(hero)) => setup.heroes.iter().any(|placed| placed.id == hero),
        Mission::DefeatMonster(Some(index)) => usize::try_from(index)
            .ok()
            .and_then(|index| setup.map.objects.get(index))
            .is_some_and(|object| object.monster.is_some()),
        Mission::Player(player) => player.index() < usize::from(setup.players),
        _ => true,
    }
}

/// The visiting hero as a quest's check reads it (ADV-QST-002; E12 T14b, E12's increment 2 design
/// note §19): its player, its details (the game's store: the hero's derived facts are
/// `h3-heroes`', ADR-0013 point 2), its army and its player's resources (a row the caller reads
/// from the game's treasury, by resource in the core's order: the adventure keeps no treasury and
/// the take crosses by outcome, ADR-0017 point 10). [`QuestVisitor::on_map`] takes the player and
/// the army from a hero on the map.
#[derive(Debug, Clone, Copy)]
pub struct QuestVisitor<'a> {
    /// The hero's player.
    pub owner: PlayerId,
    /// The hero's details.
    pub details: &'a HeroDetails,
    /// Its army, stacks by slot.
    pub army: &'a [ArmyStack],
    /// Its player's resources, by resource in the core's order (a kind past them counts 0).
    pub resources: &'a [u32],
}

impl<'a> QuestVisitor<'a> {
    /// `hero` on the map with its `details` and its player's `resources`: its player and army the
    /// state's.
    pub fn on_map(
        hero: &'a super::HeroOnMap,
        details: &'a HeroDetails,
        resources: &'a [u32],
    ) -> Self {
        Self {
            owner: hero.owner,
            details,
            army: &hero.army,
            resources,
        }
    }
}

impl QuestSetup {
    /// Whether `visitor` meets the quest's mission (ADV-QST-002; E12 T14b, E12's increment 2
    /// design note §19, the original's check, vtable +8 of each type), its state `state`: the
    /// one check the visit (E12 T15), the computer's search and its value (T18) share, a pure
    /// function of the record, the state and the hero's facts. Neither the quest's deadline nor
    /// whether it is still held is read: the visit and the computer test those first.
    ///
    /// - **Level:** the hero's level at least the mission's (0x56D490).
    /// - **Primary skills:** each of the four as the adventure map reads it (`h3-heroes`'
    ///   `primary_skills`: worn artifacts included, held to the ruleset's bounds, the original's
    ///   0 to 99 with Spell Power and Knowledge at least 1) at least the mission's (0x56DA70).
    /// - **Defeat a hero:** the hero's player's bit in the quest's record (0x56E3E0); **defeat a
    ///   monster:** the record's player is the hero's (0x56EBD0); neither when the identifier named
    ///   nothing (ADV-QST-009).
    /// - **Artifacts:** a list of at least one, each type worn or in the backpack (0x56F800,
    ///   `hero_has_artifact` 0x4D91B0): a part inside a worn assembled combination is neither
    ///   (D-95, E12 decision 13: the combination is one artifact).
    /// - **Creatures:** a list of at least one, each type's count in the army (that exact type, its
    ///   stacks summed) at least the listed count (0x570760), **and the take leaves a creature**
    ///   (A-68, E12 decision 12: the original's take may empty the army; VCMI's rule) unless the
    ///   reward is creatures, which join the emptied army. A Quest Guard has no reward, so it
    ///   needs one creature beyond the mission.
    /// - **Resources:** each listed amount at most the player's (0x5717B0); an empty list passes.
    /// - **Be a hero:** the hero's type is the mission's (0x571F00); **be a player:** the hero's
    ///   player is the mission's (0x5724F0).
    // rule: ADV-QST-002
    pub fn met(&self, core: &Ruleset, state: &QuestState, visitor: &QuestVisitor<'_>) -> bool {
        let details = visitor.details;
        match &self.mission {
            Mission::Level(level) => u32::from(details.level) >= *level,
            Mission::Primary(skills) => (primary_skills(details, core).iter())
                .zip(skills)
                .all(|(shown, asked)| shown >= asked),
            Mission::DefeatHero(target) => {
                target.is_some()
                    && matches!(state.record, QuestRecord::Heroes(players)
                        if players & bit(visitor.owner) != 0)
            }
            Mission::DefeatMonster(target) => {
                target.is_some() && state.record == QuestRecord::Monster(Some(visitor.owner))
            }
            Mission::Artifacts(artifacts) => {
                let held = |artifact| {
                    (details.worn.iter().flatten())
                        .chain(&details.backpack)
                        .any(|item| item.artifact == artifact)
                };
                !artifacts.is_empty() && artifacts.iter().all(|&artifact| held(artifact))
            }
            Mission::Creatures(creatures) => {
                let count_of = |creature| {
                    (visitor.army.iter())
                        .filter(|stack| stack.creature == creature)
                        .map(|stack| u64::from(stack.count))
                        .sum::<u64>()
                };
                let asked = creatures.iter().map(|&(_, count)| u64::from(count)).sum();
                let joins =
                    (self.reward.as_ref()).is_some_and(|reward| !reward.creatures.is_empty());
                !creatures.is_empty()
                    && creatures
                        .iter()
                        .all(|&(creature, count)| count_of(creature) >= u64::from(count))
                    && (joins
                        || visitor.army.iter().map(|s| u64::from(s.count)).sum::<u64>() > asked)
            }
            Mission::Resources(resources) => resources.iter().all(|&(resource, amount)| {
                (visitor.resources.get(usize::from(resource.raw())))
                    .is_some_and(|&held| held >= amount)
            }),
            Mission::Hero(hero_type) => details.hero_type == *hero_type,
            Mission::Player(player) => visitor.owner == *player,
        }
    }
}
