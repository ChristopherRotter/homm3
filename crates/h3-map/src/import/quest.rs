//! The quests' import (ADV-QST-012, E12 T19; E12's increment 2 design note §28, §24; E12 decision
//! 47): a Seer's Hut's (class 83) and a Quest Guard's (215) body as the quest its object holds
//! ([`Holds::Quest`]), or nothing without one (an RoE hut without an artifact, a mission code of
//! 0). The forms the original reads but no shipped map holds are refused
//! ([`ImportError::Quest`]): a list with a duplicate; a value past the original's signed reads (a
//! level or an amount above `i32::MAX`, a primary skill above 127, a reward's creature count above
//! `i16::MAX`); the Spell Scroll (an artifact that holds a spell) or a war machine in a mission;
//! an artifact, creature, hero type, skill, spell or resource not the ruleset's; a player that is
//! not one of the map's; and, the agent's calls beside decision 47, a reward or a creature count
//! that gives nothing (an amount of 0: the setup holds none) and a defeat mission's identifier
//! that two heroes or two monsters share. An identifier that names nothing is kept as a quest
//! nothing meets (decision 47, ADV-QST-009). A creature mission's counts are read pair by pair
//! (`ADV-QUIRK-80`: the original's length test missing, E31 §5.5 #60, cannot arise), and no
//! Seer's name is drawn here (the game's build draws them, ADV-QST-014, where `ADV-QUIRK-79`, the
//! 49th hut's division by zero, E31 §5.5 #54, starts the names again).

use std::collections::{BTreeMap, BTreeSet};

use h3_adventure::{HeroReward, Holds, MapSetup, Mission, QuestSetup, RewardRecord};
use h3_content::{ArtifactTypeId, CreatureFlag, HeroEffect, SpellCategory};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_game::{GameRuleset, GameSetup};

use super::{
    ImportError, artifact, codes, creature, hero_type_of, in_static_layer, resource, skill, spell,
};
use crate::model::{self, Body, Object, Quest, Reward, SeerTask, Template};

/// The original's signed reads: a level, an amount or a count above it reads negative.
const SIGNED: u32 = i32::MAX.unsigned_abs();
/// A reward's creature count is the original's `i16` (`army_add_stack`).
const REWARD_COUNT: u16 = i16::MAX.unsigned_abs();
/// The highest primary skill a mission asks for: the original reads it as an `i8`.
const PRIMARY: u8 = i8::MAX.unsigned_abs();

/// A defeat mission's target by the map's identifier: one object, or two or more that share it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named<T> {
    One(T),
    Shared,
}

/// The identifiers of the static layer's wandering monsters (AB's and SoD's bodies; a random
/// monster's too, drawn in place): each with its object's index among the static map's objects
/// (`quest_monster_resolve` 0x56EF20 keeps the tile).
pub(super) struct Monsters(BTreeMap<u32, Named<u32>>);

impl Monsters {
    /// The monsters of the map's objects in order, numbered as the static layer places them.
    pub(super) fn of(objects: &[(usize, &Object, &Template)]) -> Self {
        let mut named = BTreeMap::new();
        let placed = objects.iter().filter(|(_, _, t)| in_static_layer(t.class));
        for ((_, object, _), place) in placed.zip(0..=u32::MAX) {
            if let Body::Monster(body) = &object.body
                && let Some(identifier) = body.identifier
            {
                note(&mut named, identifier, place);
            }
        }
        Self(named)
    }
}

/// The identifiers of the placed heroes (a random hero's too: its drawn type, §24) and of the
/// prisoners (E12 T19, the user's choice: the original's `quest_hero_resolve` 0x56E6F0 seeks every
/// hero record, a prisoner's included, whose identifier `load_hero_body` 0x5021C0 and
/// `placed_hero_setup` 0x4D8B30 copy from its body), each with its place.
#[derive(Default)]
pub(super) struct Heroes(BTreeMap<u32, Named<Held>>);

/// Where a hero a mission may name is: among the placed heroes or among the prisoners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Placed(usize),
    Prisoner(usize),
}

impl Heroes {
    /// The placed hero at `place` among the setup's heroes, with its body's identifier.
    pub(super) fn placed(&mut self, identifier: Option<u32>, place: usize) {
        if let Some(identifier) = identifier {
            note(&mut self.0, identifier, Held::Placed(place));
        }
    }

    /// The prisoner at `place` among the setup's prisoners, with its body's identifier.
    pub(super) fn prisoner(&mut self, identifier: Option<u32>, place: usize) {
        if let Some(identifier) = identifier {
            note(&mut self.0, identifier, Held::Prisoner(place));
        }
    }
}

/// `identifier` names `place`, or is shared once named twice.
fn note<T>(named: &mut BTreeMap<u32, Named<T>>, identifier: u32, place: T) {
    named
        .entry(identifier)
        .and_modify(|found| *found = Named::Shared)
        .or_insert(Named::One(place));
}

/// A defeat-a-hero mission the static layer leaves without its target ([`Mission::DefeatHero`]'s
/// none) for [`resolve_heroes`]: its object's index among the static map's objects and in the
/// map, and the map's identifier.
pub(super) struct HeroMission {
    object: usize,
    index: usize,
    identifier: u32,
}

/// The defeat-a-hero mission of a quest object's body (a hut's or a guard's), placed at `object`
/// among the static map's objects and at `index` in the map.
pub(super) fn hero_mission(body: &Body, object: usize, index: usize) -> Option<HeroMission> {
    let quest = match body {
        Body::SeerHut(Some(task)) => &task.quest,
        Body::QuestGuard(Some(quest)) => quest,
        _ => return None,
    };
    let model::Mission::KillHero(identifier) = quest.mission else {
        return None;
    };
    Some(HeroMission {
        object,
        index,
        identifier,
    })
}

/// Each defeat-a-hero mission's target (ADV-QST-009; E12's increment 2 design note §24): the
/// placed hero its identifier names, by its `HeroId` (its index among the setup's heroes, as the
/// scenario's goal 5), or the prisoner, by the hero the build makes of it
/// ([`GameSetup::prisoner_hero`]); none when nothing has it (a quest nothing meets).
///
/// # Errors
///
/// [`ImportError::Quest`] for an identifier two heroes share.
pub(super) fn resolve_heroes(
    setup: &mut GameSetup,
    missions: &[HeroMission],
    heroes: &Heroes,
) -> Result<(), ImportError> {
    for mission in missions {
        let target = match heroes.0.get(&mission.identifier) {
            None => None,
            Some(Named::Shared) => return Err(ImportError::Quest(mission.index)),
            Some(&Named::One(Held::Placed(place))) => {
                Some(HeroId::new(u16::try_from(place).unwrap_or(u16::MAX)))
            }
            Some(&Named::One(Held::Prisoner(place))) => Some(setup.prisoner_hero(place)),
        };
        if let Holds::Quest(quest) = &mut setup.map.objects[mission.object].holds {
            quest.mission = Mission::DefeatHero(target);
        }
    }
    Ok(())
}

/// The quest artifacts banned from the random draws (ADV-QST-010; E12's increment 2 design note
/// §28; `quest_artifacts_map_load` 0x56FEA0 at 0x570071, RoE's hut at 0x5746DF, every version):
/// each artifacts mission's artifact joins `banned` once, in the static map's object order; a
/// reward's does not.
// rule: ADV-QST-010
pub(super) fn ban_quest_artifacts(map: &MapSetup, banned: &mut Vec<ArtifactTypeId>) {
    for object in &map.objects {
        if let Holds::Quest(quest) = &object.holds
            && let Mission::Artifacts(artifacts) = &quest.mission
        {
            for &artifact in artifacts {
                if !banned.contains(&artifact) {
                    banned.push(artifact);
                }
            }
        }
    }
}

/// What the quests' bodies are read with: the rules, the map's colours (the player each colour
/// is) and its monsters' identifiers.
pub(super) struct Quests<'a> {
    pub(super) rules: &'a GameRuleset,
    pub(super) colours: &'a [Option<PlayerId>; 8],
    pub(super) monsters: &'a Monsters,
}

impl Quests<'_> {
    /// A Seer's Hut's holds (ADV-QST-012): its quest and its reward (ADV-QST-005: a record of one
    /// part, none for nothing), nothing without a quest (its reward dropped by the reader).
    ///
    /// # Errors
    ///
    /// [`ImportError::Quest`] for a form the module refuses.
    // rule: ADV-QST-012, ADV-QST-013
    pub(super) fn seer_hut(
        &self,
        index: usize,
        task: Option<&SeerTask>,
    ) -> Result<Holds, ImportError> {
        task.map_or(Ok(Holds::Nothing), |task| {
            let reward = self.reward(index, task.reward)?;
            self.quest(index, &task.quest, reward)
        })
    }

    /// A Quest Guard's holds (ADV-QST-012): its quest, nothing without one (a guard that never
    /// leaves).
    ///
    /// # Errors
    ///
    /// [`ImportError::Quest`] for a form the module refuses.
    // rule: ADV-QST-012
    pub(super) fn quest_guard(
        &self,
        index: usize,
        quest: Option<&Quest>,
    ) -> Result<Holds, ImportError> {
        quest.map_or(Ok(Holds::Nothing), |quest| self.quest(index, quest, None))
    }

    /// A quest: its mission, its deadline (the map's `i32`: below 0 none, else the last day
    /// counted from 1, ADV-QST-006) and the hut's reward.
    fn quest(
        &self,
        index: usize,
        quest: &Quest,
        reward: Option<RewardRecord>,
    ) -> Result<Holds, ImportError> {
        Ok(Holds::Quest(Box::new(QuestSetup {
            mission: self.mission(index, &quest.mission)?,
            deadline: u32::try_from(quest.deadline).ok(),
            reward,
        })))
    }

    /// A mission as the setup holds it (ADV-QST-002): a defeat-a-hero mission without its target
    /// ([`resolve_heroes`] names it), a defeat-a-monster mission's by the static map's object.
    fn mission(&self, index: usize, mission: &model::Mission) -> Result<Mission, ImportError> {
        let refused = ImportError::Quest(index);
        let core = self.rules.core();
        Ok(match mission {
            model::Mission::Level(level) => Mission::Level(signed(index, *level)?),
            model::Mission::PrimarySkills(skills) => {
                if skills.iter().any(|&skill| skill > PRIMARY) {
                    return Err(refused);
                }
                Mission::Primary(*skills)
            }
            model::Mission::KillHero(_) => Mission::DefeatHero(None),
            model::Mission::KillCreature(identifier) => {
                Mission::DefeatMonster(match self.monsters.0.get(identifier) {
                    None => None,
                    Some(Named::Shared) => return Err(refused),
                    Some(&Named::One(place)) => Some(place),
                })
            }
            model::Mission::Artifacts(codes) => {
                let artifacts = codes
                    .iter()
                    .map(|&code| {
                        let id = ours(index, artifact(self.rules, code))?;
                        let held = core.artifact(id).is_some_and(|ty| {
                            ty.war_machine.is_none()
                                && !ty.effects.iter().any(|e| matches!(e, HeroEffect::Scroll))
                        });
                        held.then_some(id).ok_or(refused)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Mission::Artifacts(distinct(index, artifacts, |&id| id)?)
            }
            model::Mission::Army(stacks) => {
                let creatures = stacks
                    .iter()
                    .map(|stack| {
                        let id = self.fighter(index, stack.creature)?;
                        (stack.count > 0)
                            .then_some((id, u32::from(stack.count)))
                            .ok_or(refused)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Mission::Creatures(distinct(index, creatures, |&(id, _)| id)?)
            }
            model::Mission::Resources(amounts) => {
                let mut resources = codes::RESOURCES
                    .iter()
                    .zip(amounts)
                    .filter(|&(_, &amount)| amount != 0)
                    .map(|(&key, &amount)| {
                        Ok((
                            ours(index, resource(self.rules, key))?,
                            signed(index, amount)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, ImportError>>()?;
                // The core's order (each resource once: a unique key).
                resources.sort_by_key(|&(resource, _)| resource);
                Mission::Resources(resources)
            }
            model::Mission::Hero(code) => {
                Mission::Hero(ours(index, hero_type_of(self.rules, *code))?)
            }
            model::Mission::Player(colour) => Mission::Player(
                (self.colours.get(usize::from(*colour)).copied())
                    .flatten()
                    .ok_or(refused)?,
            ),
        })
    }

    /// A creature of the ruleset that is no war machine.
    fn fighter(&self, index: usize, code: u16) -> Result<h3_content::CreatureTypeId, ImportError> {
        let id = ours(index, creature(self.rules, code))?;
        let core = self.rules.core();
        core.creature(id)
            .filter(|c| !c.flags.contains(CreatureFlag::WarMachine))
            .map(|_| id)
            .ok_or(ImportError::Quest(index))
    }

    /// A Seer's Hut's reward as a record of exactly one part (ADV-QST-005; E12's increment 2
    /// design note §22): none for nothing (kind 0).
    fn reward(&self, index: usize, reward: Reward) -> Result<Option<RewardRecord>, ImportError> {
        let refused = ImportError::Quest(index);
        let mut hero = HeroReward::default();
        let mut resources = Vec::new();
        let mut creatures = Vec::new();
        match reward {
            Reward::Nothing => return Ok(None),
            Reward::Experience(points) => hero.experience = signed(index, points)?,
            Reward::Mana(points) => hero.mana = signed(index, points)?.cast_signed(),
            Reward::Morale(change) => hero.morale = change,
            Reward::Luck(change) => hero.luck = change,
            Reward::Resource {
                resource: code,
                amount,
            } => {
                let key = codes::RESOURCES.get(usize::from(code)).ok_or(refused)?;
                let amount = signed(index, amount)?.cast_signed();
                resources.push((ours(index, resource(self.rules, key))?, amount));
            }
            Reward::PrimarySkill { skill, amount } => {
                let place = hero.primary.get_mut(usize::from(skill)).ok_or(refused)?;
                *place = amount.cast_signed();
            }
            Reward::SecondarySkill { skill: code, level } => {
                let skill = ours(index, skill(self.rules, code))?;
                if !(1..=3).contains(&level) {
                    return Err(refused);
                }
                hero.skills.push((skill, level));
            }
            Reward::Artifact(code) => hero
                .artifacts
                .push(ours(index, artifact(self.rules, code))?),
            Reward::Spell(code) => {
                let spell = ours(index, spell(self.rules, code))?;
                let core = self.rules.core();
                if core
                    .spell(spell)
                    .is_none_or(|s| s.category == SpellCategory::Ability)
                {
                    return Err(refused);
                }
                hero.spells.push(spell);
            }
            Reward::Creatures(stack) => {
                let creature = self.fighter(index, stack.creature)?;
                if !(1..=REWARD_COUNT).contains(&stack.count) {
                    return Err(refused);
                }
                creatures.push(ArmyStack {
                    slot: 0,
                    creature,
                    count: u32::from(stack.count),
                });
            }
        }
        let record = RewardRecord {
            hero,
            resources,
            creatures,
        };
        let given = record.parts() == 1 && record.resources.iter().all(|&(_, a)| a != 0);
        given.then_some(Some(record)).ok_or(refused)
    }
}

/// A value within the original's signed reads.
fn signed(index: usize, value: u32) -> Result<u32, ImportError> {
    (value <= SIGNED)
        .then_some(value)
        .ok_or(ImportError::Quest(index))
}

/// A content handle the ruleset has, else the quest refused.
fn ours<T>(index: usize, found: Result<T, ImportError>) -> Result<T, ImportError> {
    found.map_err(|_| ImportError::Quest(index))
}

/// A mission's list with no two entries of one key.
fn distinct<T, K: Ord>(
    index: usize,
    list: Vec<T>,
    key: impl Fn(&T) -> K,
) -> Result<Vec<T>, ImportError> {
    let keys: BTreeSet<K> = list.iter().map(key).collect();
    (keys.len() == list.len())
        .then_some(list)
        .ok_or(ImportError::Quest(index))
}
