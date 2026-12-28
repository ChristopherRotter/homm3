//! The quest log (ADV-QST-011; E12 T17, E12's increment 2 design note §29): what a player may know
//! of the quests its heroes visited, as the original's quest log shows them (`quest_log_open`
//! 0x52E430). Each quest object whose quest is still held and whose visited bit the player has
//! set, the Seer's Huts first, then the Quest Guards, each in the static map's order, by its type
//! and anchor with the quest's facts: its mission (a hero mission's target by its type, a monster
//! mission's by its creature and anchor), its deadline and a hut's reward. An expired quest stays
//! (no deadline test); a completed one leaves, for every player that visited it (the original's,
//! kept). The facts were told with the player's first visit's proposal, so the log tells nothing
//! new; the visited bits of other players and the defeat records are in no view
//! (`docs/06-security.md`, the adventure map).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, CreatureTypeId, HeroTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeroDetails;

use super::AdventureState;
use super::quests::is_guard;
use crate::command::bit;
use crate::movement::details_of;
use crate::ruleset::{AdventureRuleset, ObjectTypeId};
use crate::setup::{Mission, Pos, RewardRecord};

/// A quest in a player's quest log (ADV-QST-011; E12 T17, E12's increment 2 design note §29): its
/// object by type and anchor, with the quest's facts as the player's first visit told them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestLogEntry {
    /// The Seer's Hut's or the Quest Guard's object type.
    pub object_type: ObjectTypeId,
    /// Its anchor.
    pub anchor: Pos,
    /// What the visiting hero must meet.
    pub mission: MissionView,
    /// The last day on which the quest may be completed, counted from 1; none has no deadline.
    /// A quest past it stays in the log.
    pub deadline: Option<u32>,
    /// A Seer's Hut's reward, a record of one part (ADV-QST-005); none for a reward of nothing
    /// and for a Quest Guard.
    pub reward: Option<RewardRecord>,
    /// The variant of the quest's texts, below 3 (ADV-QST-014; E24 L9).
    pub variant: u8,
    /// A Seer's Hut's seer, by its place among the 48 names (ADV-QST-014; E24 L9); none for a Quest
    /// Guard.
    pub seer: Option<u8>,
    /// The hero the mission names, only where it has a look of its own in the game's (GAM-HER-006),
    /// so that its own name can be told; none here, the game's to fill (`h3_game::quest_log`, E24
    /// L9).
    pub hero: Option<HeroId>,
}

/// A quest's mission as the log tells it (ADV-QST-011): [`Mission`]'s, but a defeat mission's
/// target by what its player may know of it, never the game's hero id or object index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissionView {
    /// 1: the hero's level at least this.
    Level(u32),
    /// 2: the hero's primary skills as shown at least these, in [`h3_heroes::PrimarySkill`]
    /// order.
    Primary([u8; 4]),
    /// 3: a hero of this type defeated (the type the build placed or drew for the map's hero);
    /// none when the map's identifier names no placed hero (a quest nothing meets).
    DefeatHero(Option<HeroTypeId>),
    /// 4: the wandering monster of this creature at this anchor defeated (the static map's: a
    /// random monster's drawn creature, kept after it left the map); none when the map's
    /// identifier names none.
    DefeatMonster(Option<(CreatureTypeId, Pos)>),
    /// 5: these artifacts held.
    Artifacts(Vec<ArtifactTypeId>),
    /// 6: these creatures in the hero's army, each type's count at least the listed one.
    Creatures(Vec<(CreatureTypeId, u32)>),
    /// 7: the owner's resources at least these (the question's price, E12 decision 52).
    Resources(Vec<(ResourceId, u32)>),
    /// 8: a hero of this type.
    Hero(HeroTypeId),
    /// 9: a hero of this player.
    Player(PlayerId),
}

impl AdventureState {
    /// `player`'s quest log (ADV-QST-011; E12 T17, E12's increment 2 design note §29): every quest
    /// object of the static map whose quest is still held and whose visited bit `player` has set,
    /// the Seer's Huts first, then the Quest Guards, each in object order, with the quest's
    /// facts; a hero mission's target by its type in the game's store of heroes' details
    /// (`heroes`). Empty on a map without quests and for a player that visited none.
    // rule: ADV-QST-011, ADV-QST-014
    pub fn quest_log(
        &self,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        player: PlayerId,
    ) -> Vec<QuestLogEntry> {
        let map = &self.map;
        let states = self.quests.as_deref().unwrap_or(&[]);
        let visited = (map.quests.iter().zip(states).enumerate())
            .filter(|(_, (_, state))| state.held && state.visited & bit(player) != 0)
            .filter_map(|(place, (&index, _))| {
                let object = &map.objects[index];
                let typed = object.quest().zip(object.object_type);
                typed.map(|(quest, object_type)| (object, quest, object_type, place))
            })
            .map(|(object, quest, object_type, place)| {
                let words = self.quest_words(place);
                let mission = match &quest.mission {
                    Mission::Level(level) => MissionView::Level(*level),
                    Mission::Primary(skills) => MissionView::Primary(*skills),
                    Mission::DefeatHero(target) => MissionView::DefeatHero(
                        target.and_then(|hero| details_of(heroes, hero).map(|d| d.hero_type)),
                    ),
                    Mission::DefeatMonster(target) => MissionView::DefeatMonster(
                        (target.and_then(|index| usize::try_from(index).ok()))
                            .and_then(|index| map.objects.get(index))
                            .and_then(|monster| {
                                (monster.monster.as_ref()).map(|m| (m.creature, monster.anchor))
                            }),
                    ),
                    Mission::Artifacts(artifacts) => MissionView::Artifacts(artifacts.clone()),
                    Mission::Creatures(creatures) => MissionView::Creatures(creatures.clone()),
                    Mission::Resources(resources) => MissionView::Resources(resources.clone()),
                    Mission::Hero(hero_type) => MissionView::Hero(*hero_type),
                    Mission::Player(player) => MissionView::Player(*player),
                };
                let entry = QuestLogEntry {
                    object_type,
                    anchor: object.anchor,
                    mission,
                    deadline: quest.deadline,
                    reward: quest.reward.clone(),
                    variant: words.variant,
                    seer: words.seer,
                    hero: None,
                };
                (is_guard(part, object_type), entry)
            });
        let (huts, guards): (Vec<_>, Vec<_>) = visited.partition(|(guard, _)| !guard);
        (huts.into_iter().chain(guards))
            .map(|(_, entry)| entry)
            .collect()
    }
}
