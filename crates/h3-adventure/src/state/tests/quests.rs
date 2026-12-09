//! The quests' record (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, §19, §28): what a
//! Seer's Hut and a Quest Guard hold, checked when the game is built; the quests' block, one entry
//! per quest object, as the build leaves it; both in the hash (adventure state hash v34). The
//! visits, the checks and the records come with E12 T14b to T16.

use std::boxed::Box;
use std::format;
use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::{
    ArtifactClass, ArtifactTypeId, CreatureTypeId, HeroClassDef, HeroEffectDef, HeroTypeDef,
    HeroTypeId, SkillId,
};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeroReward;
use h3_kernel::hash::hash_of;

use super::draws::{object, rules_with};
use super::rewards::{GOLD, GUST, RED, RING, Rules, WOOD, setup_of};
use super::*;
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{Mission, QuestSetup, RewardRecord};
use crate::testing::{PEASANT, PIKEMAN, key, started};

const BLUE: PlayerId = PlayerId::new(1);

/// The draws' rules with a Seer's Hut `t:seer` and a Quest Guard `t:quest_guard` as the base pack's, a
/// Pandora's Box `t:box`, the Spell Scroll `t:spell_scroll`, a war machine `t:cart` and its
/// artifact `t:ballista`, and a hero type `t:sir`.
fn rules() -> Rules {
    rules_with(
        true,
        |core| {
            let mut scroll = core.artifacts[0].clone();
            scroll.key = key("t:spell_scroll");
            scroll.slot = None;
            scroll.effects = vec![HeroEffectDef::Scroll];
            let mut ballista = core.artifacts[0].clone();
            ballista.key = key("t:ballista");
            ballista.class = ArtifactClass::Special;
            ballista.war_machine = Some(key("t:cart"));
            core.artifacts.extend([scroll, ballista]);
            let mut cart = core.creatures[0].clone();
            cart.key = key("t:cart");
            cart.speed = 0;
            cart.info.flags = vec!["war_machine".into()];
            core.creatures.push(cart);
            core.hero_classes = vec![HeroClassDef {
                key: key("t:knight"),
                name: "Class".into(),
                faction: key("t:castle"),
                primary: [1, 1, 1, 1],
                primary_gain: [[25, 25, 25, 25], [25, 25, 25, 25]],
                skill_weights: vec![],
                offer_intervals: [4, 4],
            }];
            core.heroes = vec![HeroTypeDef {
                key: key("t:sir"),
                name: "Hero".into(),
                class: key("t:knight"),
                skills: vec![],
                spell_book: false,
                spells: vec![],
                army: vec![],
                war_machines: vec![],
                specialty: vec![],
            }];
        },
        |types| {
            let ty = |k: &str, visit, from_above, kind| ObjectTypeDef {
                key: key(k),
                name: "Object".into(),
                visit,
                from_above,
                kind_mark: false,
                kind,
            };
            types.extend([
                ty("t:seer", Visit::Enter, false, ObjectKindDef::SeerHut),
                ty(
                    "t:quest_guard",
                    Visit::Neighbour,
                    true,
                    ObjectKindDef::QuestGuard,
                ),
                ty("t:box", Visit::Neighbour, true, ObjectKindDef::PandoraBox),
            ]);
        },
    )
}

fn artifact(rules: &Rules, k: &str) -> ArtifactTypeId {
    rules.0.artifact_by_key(k).unwrap()
}

fn creature(rules: &Rules, k: &str) -> CreatureTypeId {
    rules.0.creature_by_key(k).unwrap()
}

fn sir(rules: &Rules) -> HeroTypeId {
    rules.0.hero_type_by_key("t:sir").unwrap()
}

/// A quest of `mission` without a deadline or a reward.
fn quest(mission: Mission) -> Holds {
    Holds::Quest(Box::new(QuestSetup {
        mission,
        deadline: None,
        reward: None,
    }))
}

/// [`quest`] with this deadline and reward.
fn rewarded(mission: Mission, deadline: Option<u32>, reward: RewardRecord) -> Holds {
    Holds::Quest(Box::new(QuestSetup {
        mission,
        deadline,
        reward: Some(reward),
    }))
}

/// A reward record of these resources alone.
fn resources(resources: Vec<(ResourceId, i32)>) -> RewardRecord {
    RewardRecord {
        resources,
        ..RewardRecord::default()
    }
}

/// Every mission valid, at its bounds where it has some, one per quest object in a row (a hut
/// with a one-part reward and a deadline among them, a hut and a guard without a quest), a box
/// last.
fn valid(rules: &Rules) -> Vec<ObjectSetup> {
    let max = i32::MAX.unsigned_abs();
    let missions = [
        Mission::Level(max),
        Mission::Primary([127, 0, 1, 127]),
        Mission::DefeatHero(Some(HeroId::new(2))),
        Mission::DefeatHero(None),
        Mission::DefeatMonster(None),
        Mission::Artifacts(vec![RING, artifact(rules, "t:helm")]),
        Mission::Artifacts(vec![]),
        Mission::Creatures(vec![(PIKEMAN, max), (PEASANT, 1)]),
        Mission::Resources(vec![(WOOD, 1), (GOLD, max)]),
        Mission::Hero(sir(rules)),
        Mission::Player(BLUE),
    ];
    let mut objects: Vec<ObjectSetup> = (missions.into_iter().enumerate())
        .map(|(x, mission)| {
            let k = if x % 2 == 0 {
                "t:seer"
            } else {
                "t:quest_guard"
            };
            object(rules, u16::try_from(x).unwrap(), k, quest(mission))
        })
        .collect();
    objects.extend([
        object(
            rules,
            11,
            "t:seer",
            rewarded(Mission::Level(5), Some(0), resources(vec![(GOLD, -500)])),
        ),
        object(rules, 12, "t:seer", Holds::Nothing),
        object(rules, 13, "t:quest_guard", Holds::Nothing),
        object(rules, 14, "t:box", Holds::Record(Box::default())),
    ]);
    objects
}

fn built(rules: &Rules, objects: Vec<ObjectSetup>) -> Result<AdventureState, SetupError> {
    started(rules, &setup_of(objects))
}

// covers: ADV-QST-001
#[test]
fn a_seer_s_hut_or_a_quest_guard_holds_a_valid_quest_or_none() {
    let rules = rules();
    let objects = valid(&rules);
    let state = built(&rules, objects.clone()).unwrap();
    for (index, object) in objects.iter().enumerate() {
        assert_eq!(state.map().objects()[index].holds, object.holds, "{index}");
    }
    // Each object of another kind refuses a quest, each quest object any other holding.
    let other = quest(Mission::Level(1));
    for (index, holds) in [
        (14, other.clone()),
        (0, Holds::Record(Box::default())),
        (1, Holds::Artifact(RING.into())),
    ] {
        let mut objects = objects.clone();
        objects[index].holds = holds;
        assert_eq!(
            built(&rules, objects).err(),
            Some(SetupError::Holds(index)),
            "{index}"
        );
    }
}

// covers: ADV-QST-001
#[test]
fn a_quest_s_mission_is_one_the_original_reads_with_no_duplicate() {
    let rules = rules();
    let past = i32::MAX.unsigned_abs() + 1;
    let (helm, scroll, ballista, cart) = (
        artifact(&rules, "t:helm"),
        artifact(&rules, "t:spell_scroll"),
        artifact(&rules, "t:ballista"),
        creature(&rules, "t:cart"),
    );
    let refused = [
        Mission::Level(past),
        Mission::Primary([0, 128, 0, 0]),
        Mission::Artifacts(vec![RING, helm, RING]),
        Mission::Artifacts(vec![scroll]),
        Mission::Artifacts(vec![ballista]),
        Mission::Artifacts(vec![ArtifactTypeId::from_raw(99)]),
        Mission::Creatures(vec![(PIKEMAN, 1), (PIKEMAN, 2)]),
        Mission::Creatures(vec![(cart, 1)]),
        Mission::Creatures(vec![(PIKEMAN, 0)]),
        Mission::Creatures(vec![(PIKEMAN, past)]),
        Mission::Creatures(vec![(CreatureTypeId::from_raw(99), 1)]),
        Mission::Resources(vec![(GOLD, 1), (WOOD, 1)]),
        Mission::Resources(vec![(WOOD, 1), (WOOD, 2)]),
        Mission::Resources(vec![(WOOD, 0)]),
        Mission::Resources(vec![(GOLD, past)]),
        Mission::Resources(vec![(ResourceId::from_raw(99), 1)]),
        Mission::Hero(HeroTypeId::from_raw(99)),
        // A player past the game's two.
        Mission::Player(PlayerId::new(2)),
    ];
    for k in ["t:seer", "t:quest_guard"] {
        for mission in &refused {
            let objects = vec![
                object(&rules, 0, k, quest(Mission::Level(1))),
                object(&rules, 3, k, quest(mission.clone())),
            ];
            assert_eq!(
                built(&rules, objects).err(),
                Some(SetupError::Holds(1)),
                "{k} {mission:?}"
            );
        }
    }
}

// covers: ADV-QST-001
#[test]
fn a_seer_s_reward_is_one_valid_part_and_a_guard_has_none() {
    let rules = rules();
    let with = |k: &str, reward| {
        built(
            &rules,
            vec![object(
                &rules,
                3,
                k,
                rewarded(Mission::Level(1), None, reward),
            )],
        )
    };
    let one_part = [
        RewardRecord {
            hero: HeroReward {
                experience: 500,
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        RewardRecord {
            hero: HeroReward {
                primary: [0, 0, 3, 0],
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        RewardRecord {
            hero: HeroReward {
                luck: -1,
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        RewardRecord {
            hero: HeroReward {
                spells: vec![GUST],
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        resources(vec![(GOLD, 1000)]),
        RewardRecord {
            creatures: vec![ArmyStack {
                slot: 0,
                creature: PIKEMAN,
                count: 20,
            }],
            ..RewardRecord::default()
        },
    ];
    for reward in &one_part {
        assert_eq!(reward.parts(), 1, "{reward:?}");
        assert!(with("t:seer", reward.clone()).is_ok(), "{reward:?}");
        assert_eq!(
            with("t:quest_guard", reward.clone()).err(),
            Some(SetupError::Holds(0)),
            "{reward:?}"
        );
    }
    // No part, two parts, one invalid part (an amount of 0, a level past Expert).
    let refused = [
        RewardRecord::default(),
        RewardRecord {
            hero: HeroReward {
                primary: [-2, 0, 0, 0],
                morale: 0,
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        resources(vec![(WOOD, 5), (GOLD, 1000)]),
        RewardRecord {
            hero: HeroReward {
                mana: 10,
                artifacts: vec![RING],
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
        resources(vec![(GOLD, 0)]),
        RewardRecord {
            hero: HeroReward {
                skills: vec![(SkillId::from_raw(0), 4)],
                ..HeroReward::default()
            },
            ..RewardRecord::default()
        },
    ];
    for reward in refused {
        assert_eq!(
            with("t:seer", reward.clone()).err(),
            Some(SetupError::Holds(0)),
            "{reward:?}"
        );
    }
}

// covers: ADV-QST-001
#[test]
fn every_quest_object_has_its_quest_s_state_held_unvisited_with_its_record() {
    let rules = rules();
    let objects = valid(&rules);
    let state = built(&rules, objects.clone()).unwrap();
    let quests: Vec<usize> = (0..14).collect();
    assert_eq!(state.map().quests(), quests.as_slice());
    let held = |record| QuestState {
        held: true,
        visited: 0,
        record,
    };
    for (index, object) in objects.iter().enumerate() {
        let expected = match &object.holds {
            Holds::Quest(quest) => Some(held(match quest.mission {
                Mission::DefeatHero(_) => QuestRecord::Heroes(0),
                Mission::DefeatMonster(_) => QuestRecord::Monster(None),
                _ => QuestRecord::Nothing,
            })),
            _ if index < 14 => Some(QuestState {
                held: false,
                visited: 0,
                record: QuestRecord::Nothing,
            }),
            _ => None,
        };
        assert_eq!(state.quest(index).copied(), expected, "{index}");
        assert_eq!(
            state.map().quest_index(index),
            (index < 14).then_some(index)
        );
    }
    assert_eq!(state.quest(15), None);
    assert_eq!(state.quest(usize::MAX), None);
    // The records follow the missions.
    assert_eq!(
        state.quest(2).map(|quest| quest.record),
        Some(QuestRecord::Heroes(0))
    );
    assert_eq!(
        state.quest(4).map(|quest| quest.record),
        Some(QuestRecord::Monster(None))
    );
    // A map without a quest object has no block: every object reads none.
    let box_only = object(&rules, 3, "t:box", Holds::Record(Box::default()));
    let other = built(&rules, vec![box_only]).unwrap();
    assert!(other.quests.is_none() && other.map().quests().is_empty());
    assert_eq!(other.quest(0), None);
    // The forks share the block.
    let fork = state.clone();
    let (ours, theirs) = (state.quests.as_ref(), fork.quests.as_ref());
    assert!(ours.zip(theirs).is_some_and(|(a, b)| Arc::ptr_eq(a, b)));
}

// covers: ADV-QST-001
#[test]
fn the_hash_sees_the_quests_and_their_state() {
    let rules = rules();
    let state = built(&rules, valid(&rules)).unwrap();
    let hash = hash_of(&state);
    // The static part: a mission, a deadline, a reward.
    for (index, holds) in [
        (0, quest(Mission::Level(1))),
        (1, quest(Mission::Primary([127, 0, 1, 126]))),
        (2, quest(Mission::DefeatHero(Some(HeroId::new(1))))),
        (3, quest(Mission::DefeatHero(Some(HeroId::new(0))))),
        (4, quest(Mission::DefeatMonster(Some(14)))),
        (5, quest(Mission::Artifacts(vec![RING]))),
        (7, quest(Mission::Creatures(vec![(PIKEMAN, 1)]))),
        (8, quest(Mission::Resources(vec![(WOOD, 1)]))),
        (9, quest(Mission::Level(1))),
        (10, quest(Mission::Player(RED))),
        (
            11,
            rewarded(Mission::Level(5), None, resources(vec![(GOLD, -500)])),
        ),
        (
            11,
            rewarded(Mission::Level(5), Some(1), resources(vec![(GOLD, -500)])),
        ),
        (11, quest(Mission::Level(5))),
        (12, quest(Mission::Level(5))),
    ] {
        let mut objects = valid(&rules);
        objects[index].holds = holds;
        let other = built(&rules, objects).unwrap();
        assert_ne!(hash_of(&other), hash, "{index}");
    }
    // The dynamic part: each field of an entry.
    let entries = state.quests.as_deref().unwrap().to_vec();
    for (place, change) in [
        (
            12,
            QuestState {
                held: true,
                ..entries[12]
            },
        ),
        (
            0,
            QuestState {
                held: false,
                ..entries[0]
            },
        ),
        (
            0,
            QuestState {
                visited: 0b10,
                ..entries[0]
            },
        ),
        (
            2,
            QuestState {
                record: QuestRecord::Heroes(0b01),
                ..entries[2]
            },
        ),
        (
            4,
            QuestState {
                record: QuestRecord::Monster(Some(RED)),
                ..entries[4]
            },
        ),
        (
            4,
            QuestState {
                record: QuestRecord::Nothing,
                ..entries[4]
            },
        ),
    ] {
        let mut other = state.clone();
        let mut changed = entries.clone();
        changed[place] = change;
        other.quests = Some(changed.into());
        assert_ne!(hash_of(&other), hash, "{place} {change:?}");
        assert_ne!(other, state);
    }
    let mut same = state.clone();
    same.quests = Some(entries.into());
    assert_eq!(hash_of(&same), hash);
    assert_eq!(same, state);
    assert!(format!("{:?}", state.quest(2)).contains("Heroes"));
}
