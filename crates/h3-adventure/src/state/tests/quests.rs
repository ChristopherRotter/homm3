//! The quests' record (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, §19, §28): what a
//! Seer's Hut and a Quest Guard hold, checked when the game is built; the quests' block, one entry
//! per quest object, as the build leaves it; both in the hash (adventure state hash v34). Since E12
//! T14b the identifiers checked at the build (ADV-QST-009, §24) and the nine missions' check
//! (ADV-QST-002, §19). The visits: `quest_visits.rs` (E12 T15a); the records come with E12 T16.

use std::boxed::Box;
use std::format;
use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::{
    ArtifactClass, ArtifactTypeId, CreatureTypeId, Formation, HeroClassDef, HeroEffectDef,
    HeroParamsDef, HeroTypeDef, HeroTypeId, SkillId,
};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, HeroDetails, HeroReward};
use h3_kernel::hash::hash_of;

use super::draws::{object, rules_with};
use super::rewards::{GOLD, GUST, RED, RING, Rules, WOOD, setup_of};
use super::*;
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{Mission, MonsterSetup, PrisonerSetup, QuestSetup, RewardRecord};
use crate::state::QuestVisitor;
use crate::testing::{MONSTER, PEASANT, PIKEMAN, hero_details, key, started};

const BLUE: PlayerId = PlayerId::new(1);

/// The draws' rules with a Seer's Hut `t:seer` and a Quest Guard `t:quest_guard` as the base pack's, a
/// Pandora's Box `t:box`, a Prison `t:prison`, the Spell Scroll `t:spell_scroll`, a war machine
/// `t:cart` and its artifact `t:ballista`, and a hero type `t:sir`; since E12 T14b hero parameters
/// (primary skills 0 to 99, Spell Power and Knowledge at least 1), the helm giving +5 Attack and
/// −3 Knowledge, and the crown a combination of the ring and the charm (two fingers).
pub(super) fn rules() -> Rules {
    rules_lost(false)
}

/// [`rules`] with `quirk.adventure.seer_reward_lost` (`ADV-QUIRK-81`'s original side) on when
/// `lost` (E12 T15a).
pub(super) fn rules_lost(lost: bool) -> Rules {
    rules_with(
        true,
        |core| {
            if lost {
                core.profiles[0]
                    .quirks
                    .push(("quirk.adventure.seer_reward_lost".to_string(), true));
            }
            core.hero_params = Some(HeroParamsDef {
                primary_min: [0, 0, 1, 1],
                primary_max: 99,
                backpack: 64,
                learn_level: 2,
                experience: vec![0, 1000, 2000],
                max_level: 74,
                wisdom: key("t:logistics"),
                schools: vec![],
                mana_ceiling: 999,
                base_mana_regain: 1,
                regain_specialist_bonus: 1,
            });
            core.artifacts[4].effects = vec![HeroEffectDef::PrimarySkills {
                attack: 5,
                defense: 0,
                power: 0,
                knowledge: -3,
            }];
            core.artifact_slots[0].count = 2;
            core.artifacts[5].parts = vec![key("t:ring"), key("t:charm")];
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
                ty("t:prison", Visit::Neighbour, false, ObjectKindDef::Prison),
            ]);
        },
    )
}

pub(super) fn artifact(rules: &Rules, k: &str) -> ArtifactTypeId {
    rules.0.artifact_by_key(k).unwrap()
}

pub(super) fn creature(rules: &Rules, k: &str) -> CreatureTypeId {
    rules.0.creature_by_key(k).unwrap()
}

fn sir(rules: &Rules) -> HeroTypeId {
    rules.0.hero_type_by_key("t:sir").unwrap()
}

/// A quest of `mission` without a deadline or a reward.
pub(super) fn quest(mission: Mission) -> Holds {
    Holds::Quest(Box::new(QuestSetup {
        mission,
        deadline: None,
        reward: None,
    }))
}

/// [`quest`] with this deadline and reward.
pub(super) fn rewarded(mission: Mission, deadline: Option<u32>, reward: RewardRecord) -> Holds {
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
        monster(rules),
    ]);
    objects
}

/// A wandering monster of five pikemen at (7, 1) (E12 T14b: what a defeat-a-monster mission
/// names).
fn monster(rules: &Rules) -> ObjectSetup {
    ObjectSetup {
        anchor: Pos::new(7, 1, 0),
        object_type: Some(MONSTER),
        monster: Some(MonsterSetup {
            creature: Some(PIKEMAN),
            count: 5,
            disposition: 2,
            never_flees: false,
            no_growth: false,
            treasure: vec![],
            artifact: None,
        }),
        ..object(rules, 7, "t:box", Holds::Nothing)
    }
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
        (3, quest(Mission::DefeatHero(Some(HeroId::new(1))))),
        (4, quest(Mission::DefeatMonster(Some(15)))),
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

/// [`setup_of`] with these quest objects after a wandering monster at (7, 1) (object 0) and a
/// Prison at (10, 0) (object 1) holding hero 3.
pub(super) fn with_targets(rules: &Rules, quests: Vec<ObjectSetup>) -> AdventureSetup {
    let mut objects = vec![
        monster(rules),
        object(rules, 10, "t:prison", Holds::Nothing),
    ];
    objects.extend(quests);
    let mut setup = setup_of(objects);
    setup.prisoners = vec![PrisonerSetup {
        id: HeroId::new(3),
        army: vec![ArmyStack {
            slot: 0,
            creature: PEASANT,
            count: 1,
        }],
        formation: Formation::Loose,
    }];
    setup
}

// covers: ADV-QST-009
#[test]
fn a_defeat_mission_names_a_hero_or_a_monster_on_the_map_or_nothing() {
    let rules = rules();
    let build = |mission: Mission| {
        let quests = vec![
            object(&rules, 3, "t:seer", quest(mission.clone())),
            object(&rules, 4, "t:quest_guard", quest(mission)),
        ];
        started(&rules, &with_targets(&rules, quests))
    };
    // A placed hero (red's 1, blue's 2), the wandering monster (object 0), or nothing: a quest
    // nothing meets, kept.
    for mission in [
        Mission::DefeatHero(Some(HeroId::new(1))),
        Mission::DefeatHero(Some(HeroId::new(2))),
        Mission::DefeatHero(None),
        Mission::DefeatMonster(Some(0)),
        Mission::DefeatMonster(None),
    ] {
        let state = build(mission.clone()).unwrap();
        let quest = state.map().objects()[2].quest().map(|quest| &quest.mission);
        assert_eq!(quest, Some(&mission));
    }
    // A hero of the store on no tile, a prisoner (ADR-0015 point 4: a placed hero; the original's
    // reading of a prisoner's identifier is E12 T19's); the Prison, the quest object itself or no
    // object for a monster.
    for mission in [
        Mission::DefeatHero(Some(HeroId::new(0))),
        Mission::DefeatHero(Some(HeroId::new(3))),
        Mission::DefeatHero(Some(HeroId::new(4))),
        Mission::DefeatMonster(Some(1)),
        Mission::DefeatMonster(Some(2)),
        Mission::DefeatMonster(Some(4)),
        Mission::DefeatMonster(Some(u32::MAX)),
    ] {
        assert_eq!(
            build(mission.clone()).err(),
            Some(SetupError::Holds(2)),
            "{mission:?}"
        );
    }
}

/// Hero 1's details for the checks: level 4, primary skills 1, 2, 1, 1, the type `t:sir`, the
/// crown worn (a combination of the ring and the charm) and the helm (+5 Attack, −3 Knowledge) in
/// the backpack.
fn visitor_details(rules: &Rules) -> HeroDetails {
    HeroDetails {
        hero_type: sir(rules),
        level: 4,
        primary: [1, 2, 1, 1],
        worn: vec![Some(ArtifactInstance::from(artifact(rules, "t:crown")))],
        backpack: vec![ArtifactInstance::from(artifact(rules, "t:helm"))],
        ..hero_details(&[])
    }
}

/// An army of 10 and 5 Pikemen and 3 Peasants.
fn visitor_army() -> Vec<ArmyStack> {
    let stack = |slot, creature, count| ArmyStack {
        slot,
        creature,
        count,
    };
    vec![
        stack(0, PIKEMAN, 10),
        stack(1, PEASANT, 3),
        stack(4, PIKEMAN, 5),
    ]
}

// covers: ADV-QST-002
#[test]
fn the_nine_checks_read_the_visiting_hero_its_army_and_its_player_s_resources() {
    let rules = rules();
    let core = &rules.0;
    let (crown, helm) = (artifact(&rules, "t:crown"), artifact(&rules, "t:helm"));
    let creatures_reward = RewardRecord {
        creatures: vec![ArmyStack {
            slot: 0,
            creature: PEASANT,
            count: 1,
        }],
        ..RewardRecord::default()
    };
    // (mission, a hut's reward: the creatures one or none, whether red's visitor meets it).
    let cases: Vec<(Mission, bool, bool)> = vec![
        (Mission::Level(4), false, true),
        (Mission::Level(5), false, false),
        // Shown as the base values: the helm in the backpack adds nothing (worn artifacts alone).
        (Mission::Primary([1, 2, 1, 1]), false, true),
        (Mission::Primary([2, 0, 0, 0]), false, false),
        (Mission::Primary([0, 0, 0, 2]), false, false),
        // Worn or in the backpack; the ring and the charm inside the worn crown are not (D-95).
        (Mission::Artifacts(vec![crown, helm]), false, true),
        (Mission::Artifacts(vec![RING]), false, false),
        (
            Mission::Artifacts(vec![crown, artifact(&rules, "t:charm")]),
            false,
            false,
        ),
        (Mission::Artifacts(vec![]), false, false),
        // Each type summed over its stacks; the take must leave a creature (A-68) unless the
        // reward is creatures.
        (Mission::Creatures(vec![(PIKEMAN, 15)]), false, true),
        (Mission::Creatures(vec![(PIKEMAN, 16)]), false, false),
        (
            Mission::Creatures(vec![(PIKEMAN, 14), (PEASANT, 3)]),
            false,
            true,
        ),
        (
            Mission::Creatures(vec![(PIKEMAN, 15), (PEASANT, 3)]),
            false,
            false,
        ),
        (
            Mission::Creatures(vec![(PIKEMAN, 15), (PEASANT, 3)]),
            true,
            true,
        ),
        (
            Mission::Creatures(vec![(PIKEMAN, 16), (PEASANT, 3)]),
            true,
            false,
        ),
        (Mission::Creatures(vec![]), true, false),
        (
            Mission::Resources(vec![(WOOD, 10), (GOLD, 500)]),
            false,
            true,
        ),
        (Mission::Resources(vec![(GOLD, 501)]), false, false),
        (Mission::Resources(vec![]), false, true),
        (Mission::Hero(sir(&rules)), false, true),
        (Mission::Player(RED), false, true),
        (Mission::Player(BLUE), false, false),
        // The build's records are empty: no defeat mission is met yet.
        (Mission::DefeatHero(Some(HeroId::new(2))), false, false),
        (Mission::DefeatMonster(Some(15)), false, false),
    ];
    // Each case in a game of its own, its quest on the first hut.
    let details = visitor_details(&rules);
    let army = visitor_army();
    let treasury = [10, 500];
    for (mission, joins, met) in &cases {
        let mut objects = valid(&rules);
        objects[0].holds = if *joins {
            rewarded(mission.clone(), None, creatures_reward.clone())
        } else {
            quest(mission.clone())
        };
        let state = built(&rules, objects).unwrap();
        let visitor = QuestVisitor {
            owner: RED,
            details: &details,
            army: &army,
            resources: &treasury,
        };
        assert_eq!(state.quest_met(core, 0, &visitor), *met, "{mission:?}");
    }
    // A Quest Guard has no reward: one creature beyond the mission.
    let mut objects = valid(&rules);
    objects[1].holds = quest(Mission::Creatures(vec![(PIKEMAN, 15), (PEASANT, 2)]));
    objects[3].holds = quest(Mission::Creatures(vec![(PIKEMAN, 15), (PEASANT, 3)]));
    let state = built(&rules, objects).unwrap();
    let visitor = QuestVisitor {
        owner: RED,
        details: &details,
        army: &army,
        resources: &treasury,
    };
    assert!(state.quest_met(core, 1, &visitor));
    assert!(!state.quest_met(core, 3, &visitor));
    // Another hero type, another player, a short treasury, a primary skill past the bounds.
    let state = built(&rules, valid(&rules)).unwrap();
    let blue = QuestVisitor {
        owner: BLUE,
        ..visitor
    };
    assert!(state.quest_met(core, 10, &blue), "be blue");
    assert!(!state.quest_met(core, 10, &visitor), "be blue");
    let other = HeroDetails {
        hero_type: HeroTypeId::from_raw(7),
        ..visitor_details(&rules)
    };
    let other_type = QuestVisitor {
        details: &other,
        ..visitor
    };
    assert!(!state.quest_met(core, 9, &other_type), "be sir");
    assert!(state.quest_met(core, 9, &visitor), "be sir");
    let poor = QuestVisitor {
        resources: &[u32::MAX],
        ..visitor
    };
    assert!(!state.quest_met(core, 8, &poor), "wood and gold");
    let rich = QuestVisitor {
        resources: &[1, u32::MAX],
        ..visitor
    };
    assert!(state.quest_met(core, 8, &rich), "wood and gold");
    // The helm worn: Attack 1 + 5, Knowledge 1 − 3 held to the bound, 1.
    let helmed = HeroDetails {
        worn: vec![Some(ArtifactInstance::from(helm))],
        ..visitor_details(&rules)
    };
    let helmed_visitor = QuestVisitor {
        details: &helmed,
        ..visitor
    };
    let mut objects = valid(&rules);
    objects[0].holds = quest(Mission::Primary([6, 2, 1, 1]));
    objects[1].holds = quest(Mission::Primary([7, 0, 0, 0]));
    objects[2].holds = quest(Mission::Primary([0, 0, 0, 2]));
    let state_helmed = built(&rules, objects).unwrap();
    assert!(state_helmed.quest_met(core, 0, &helmed_visitor));
    assert!(!state_helmed.quest_met(core, 0, &visitor), "not worn");
    assert!(!state_helmed.quest_met(core, 1, &helmed_visitor));
    assert!(!state_helmed.quest_met(core, 2, &helmed_visitor));
    // Primary skills held to 99: 127 is never met, 99 is.
    let strong = HeroDetails {
        primary: [99, 99, 99, 99],
        ..visitor_details(&rules)
    };
    let strong_visitor = QuestVisitor {
        details: &strong,
        ..visitor
    };
    assert!(!state.quest_met(core, 1, &strong_visitor), "127");
    let mut objects = valid(&rules);
    objects[1].holds = quest(Mission::Primary([99, 99, 99, 99]));
    let state99 = built(&rules, objects).unwrap();
    assert!(state99.quest_met(core, 1, &strong_visitor));
    // No quest: an object without one, an object of another kind, no object.
    for index in [12, 13, 14, 15, 99] {
        assert!(!state.quest_met(core, index, &rich), "{index}");
    }
    // A hero on the map visits with its own player and army.
    let hero = state.hero(HeroId::new(2)).unwrap();
    let on_map = QuestVisitor::on_map(hero, &details, &treasury);
    assert_eq!((on_map.owner, on_map.army), (BLUE, hero.army.as_slice()));
    assert!(state.quest_met(core, 10, &on_map));
}

// covers: ADV-QST-002
#[test]
fn a_defeat_mission_is_met_by_the_players_its_record_holds_once_its_target_was_found() {
    let rules = rules();
    let details = visitor_details(&rules);
    let army = visitor_army();
    let visitor = |owner| QuestVisitor {
        owner,
        details: &details,
        army: &army,
        resources: &[],
    };
    let met = |mission: Mission, record, owner| {
        let quest = QuestSetup {
            mission,
            deadline: None,
            reward: None,
        };
        let state = QuestState {
            held: true,
            visited: 0,
            record,
        };
        quest.met(&rules.0, &state, &visitor(owner))
    };
    let hero = Mission::DefeatHero(Some(HeroId::new(2)));
    assert!(met(hero.clone(), QuestRecord::Heroes(0b10), BLUE));
    assert!(!met(hero.clone(), QuestRecord::Heroes(0b10), RED));
    assert!(met(hero.clone(), QuestRecord::Heroes(0b11), RED));
    assert!(!met(hero.clone(), QuestRecord::Heroes(0), RED));
    assert!(!met(hero, QuestRecord::Monster(Some(RED)), RED));
    assert!(!met(
        Mission::DefeatHero(None),
        QuestRecord::Heroes(0xFF),
        RED
    ));
    let monster = Mission::DefeatMonster(Some(15));
    assert!(met(monster.clone(), QuestRecord::Monster(Some(BLUE)), BLUE));
    assert!(!met(monster.clone(), QuestRecord::Monster(Some(BLUE)), RED));
    assert!(!met(monster.clone(), QuestRecord::Monster(None), RED));
    assert!(!met(monster, QuestRecord::Heroes(0xFF), RED));
    let none = Mission::DefeatMonster(None);
    assert!(!met(none, QuestRecord::Monster(Some(RED)), RED));
}
