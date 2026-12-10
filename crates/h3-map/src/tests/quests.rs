//! The quests' import (E12 T19; E12's increment 2 design note §28, §24; E12 decision 47): the Seer's
//! Hut (class 83, subclasses 0 to 2) and the Quest Guard (215, subclass 0) typed, each holding its
//! quest as the setup's (ADV-QST-012), the defeat missions' targets by the map's identifiers
//! (ADV-QST-009), the forms no shipped map holds refused, and the quests' artifacts banned from the
//! random draws (ADV-QST-010). The shipped maps' census is `examples/original_data.rs`'.

use h3_adventure::{Holds, Mission, QuestSetup, RewardRecord};
use h3_content::{ArtifactTypeId, CreatureTypeId, HeroTypeId, ResourceId, SkillId, SpellId};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_game::GameState;

use super::import::{ROE, SOD, map, object, template, typed_map};
use crate::import::codes;
use crate::model::{
    self, Body, HeroBody, MonsterBody, Quest, RawMap, Reward, SeerTask, Stack, Text, Tile, Version,
};
use crate::writer as w;
use crate::{ImportError, Limits, import, import_map, read};

/// A quest of `mission` without a deadline or texts.
fn quest(mission: model::Mission) -> Quest {
    Quest {
        mission,
        deadline: -1,
        first_visit: Text::default(),
        next_visit: Text::default(),
        completed: Text::default(),
    }
}

fn hut(mission: model::Mission, reward: Reward) -> Body {
    Body::SeerHut(Some(SeerTask {
        quest: quest(mission),
        reward,
    }))
}

fn guard(mission: model::Mission) -> Body {
    Body::QuestGuard(Some(quest(mission)))
}

/// What the object of `body` (class 83 or 215 by its kind) holds once imported with SoD's rules.
fn holds(body: Body) -> Result<Holds, ImportError> {
    let class = if matches!(body, Body::SeerHut(_)) {
        83
    } else {
        215
    };
    let m = typed_map(class, 0, body);
    let setup = import(&m, &SOD)?;
    setup.validate(&SOD).unwrap();
    Ok(setup.map.objects[0].holds.clone())
}

/// The quest a guard of `mission` holds.
fn mission(mission: model::Mission) -> Result<Mission, ImportError> {
    holds(guard(mission)).map(|holds| quest_of(&holds).mission)
}

/// The reward a hut of `reward` (asking for level 1) holds.
fn reward(reward: Reward) -> Result<Option<RewardRecord>, ImportError> {
    holds(hut(model::Mission::Level(1), reward)).map(|holds| quest_of(&holds).reward)
}

fn quest_of(holds: &Holds) -> QuestSetup {
    let Holds::Quest(quest) = holds else {
        panic!("no quest: {holds:?}")
    };
    (**quest).clone()
}

fn artifact(code: usize) -> ArtifactTypeId {
    SOD.core().artifact_by_key(codes::ARTIFACTS[code]).unwrap()
}

fn creature(key: &str) -> CreatureTypeId {
    SOD.core().creature_by_key(key).unwrap()
}

fn resource(code: usize) -> ResourceId {
    let key = codes::RESOURCES[code];
    let index = SOD
        .core()
        .resources()
        .iter()
        .position(|r| r.key.as_str() == key);
    ResourceId::from_index(index.unwrap()).unwrap()
}

fn skill(code: usize) -> SkillId {
    SOD.core().skill_by_key(codes::SKILLS[code]).unwrap()
}

fn spell(code: usize) -> SpellId {
    SOD.core().spell_by_key(codes::SPELLS[code]).unwrap()
}

fn hero_type(code: usize) -> HeroTypeId {
    SOD.core()
        .hero_type_by_key(codes::HERO_TYPES[code])
        .unwrap()
}

/// A stack of the map's model.
fn stack(creature: u16, count: u16) -> Stack {
    Stack { creature, count }
}

// covers: ADV-QST-012
#[test]
fn the_seer_s_hut_and_the_quest_guard_import_typed_with_their_quests() {
    let part = SOD.adventure();
    let hut_type = part.object_type_by_key("base:seer_hut");
    let guard_type = part.object_type_by_key("base:quest_guard");
    assert!(hut_type.is_some() && guard_type.is_some());
    // The hut's three looks, the guard's one; a subclass past them is one the class does not
    // define.
    for subclass in 0..3 {
        let body = hut(model::Mission::Level(3), Reward::Experience(500));
        let setup = import(&typed_map(83, subclass, body.clone()), &SOD).unwrap();
        assert_eq!(setup.map.objects[0].object_type, hut_type, "{subclass}");
        setup.validate(&SOD).unwrap();
        if subclass == 0 {
            let err = import(&typed_map(83, 3, body), &SOD);
            assert_eq!(err.err(), Some(ImportError::Subclass(0)));
        }
    }
    let setup = import(&typed_map(215, 0, guard(model::Mission::Level(3))), &SOD).unwrap();
    assert_eq!(setup.map.objects[0].object_type, guard_type);
    let err = import(&typed_map(215, 1, guard(model::Mission::Level(3))), &SOD);
    assert_eq!(err.err(), Some(ImportError::Subclass(0)));
    // A hut's quest and its reward, a record of one part; a guard's quest without a reward.
    let given = RewardRecord {
        hero: h3_adventure::HeroReward {
            experience: 500,
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        holds(hut(model::Mission::Level(3), Reward::Experience(500))).map(|h| quest_of(&h)),
        Ok(QuestSetup {
            mission: Mission::Level(3),
            deadline: None,
            reward: Some(given),
        })
    );
    assert_eq!(
        holds(guard(model::Mission::Level(3))).map(|h| quest_of(&h)),
        Ok(QuestSetup {
            mission: Mission::Level(3),
            deadline: None,
            reward: None,
        })
    );
    // rule: ADV-QST-006
    // The deadline: the map's day kept from 0 (0 has expired at the start), none below it.
    for (day, deadline) in [(-1, None), (-7, None), (0, Some(0)), (30, Some(30))] {
        let mut q = quest(model::Mission::Level(3));
        q.deadline = day;
        let held = holds(Body::QuestGuard(Some(q))).map(|h| quest_of(&h).deadline);
        assert_eq!(held, Ok(deadline), "{day}");
    }
    // Without a quest: nothing (an RoE hut without an artifact, a mission code of 0).
    assert_eq!(holds(Body::SeerHut(None)), Ok(Holds::Nothing));
    assert_eq!(holds(Body::QuestGuard(None)), Ok(Holds::Nothing));
    // A reward of nothing.
    assert_eq!(reward(Reward::Nothing), Ok(None));
    // An RoE hut: its one artifact (the reader's artifacts mission) with RoE's rules.
    let mut m = typed_map(
        83,
        0,
        hut(model::Mission::Artifacts(vec![7]), Reward::Luck(1)),
    );
    m.header.version = Version::RoE;
    let setup = import(&m, &ROE).unwrap();
    setup.validate(&ROE).unwrap();
    let held = quest_of(&setup.map.objects[0].holds);
    let axe = ROE.core().artifact_by_key(codes::ARTIFACTS[7]).unwrap();
    assert_eq!(held.mission, Mission::Artifacts(vec![axe]));
}

// covers: ADV-QST-012
#[test]
fn every_mission_imports_as_the_setup_holds_it() {
    assert_eq!(mission(model::Mission::Level(7)), Ok(Mission::Level(7)));
    assert_eq!(
        mission(model::Mission::Level(i32::MAX.unsigned_abs())),
        Ok(Mission::Level(i32::MAX.unsigned_abs()))
    );
    assert_eq!(
        mission(model::Mission::PrimarySkills([0, 3, 127, 8])),
        Ok(Mission::Primary([0, 3, 127, 8]))
    );
    // A defeat mission whose identifier names nothing: a quest nothing meets (decision 47).
    assert_eq!(
        mission(model::Mission::KillHero(9)),
        Ok(Mission::DefeatHero(None))
    );
    assert_eq!(
        mission(model::Mission::KillCreature(9)),
        Ok(Mission::DefeatMonster(None))
    );
    // The artifacts in the map's order (the Spell Book is no scroll nor war machine).
    assert_eq!(
        mission(model::Mission::Artifacts(vec![7, 0, 72])),
        Ok(Mission::Artifacts(vec![
            artifact(7),
            artifact(0),
            artifact(72)
        ]))
    );
    // rule: ADV-QUIRK-80
    // The creatures pair by pair as the reader reads them: the count beside its creature.
    assert_eq!(
        mission(model::Mission::Army(vec![
            stack(13, 5),
            stack(0, 1),
            stack(1, 65_535)
        ])),
        Ok(Mission::Creatures(vec![
            (creature("base:archangel"), 5),
            (creature("base:pikeman"), 1),
            (creature("base:halberdier"), 65_535),
        ]))
    );
    // The resources above 0 in the core's order.
    assert_eq!(
        mission(model::Mission::Resources([5, 0, 0, 0, 0, 2, 1_000])),
        Ok(Mission::Resources(vec![
            (resource(0), 5),
            (resource(5), 2),
            (resource(6), 1_000)
        ]))
    );
    assert_eq!(
        mission(model::Mission::Resources([0; 7])),
        Ok(Mission::Resources(vec![]))
    );
    assert_eq!(
        mission(model::Mission::Hero(155)),
        Ok(Mission::Hero(hero_type(155)))
    );
    // A player by its colour: red plays first.
    assert_eq!(
        mission(model::Mission::Player(0)),
        Ok(Mission::Player(PlayerId::new(0)))
    );
}

// covers: ADV-QST-005, ADV-QST-012
#[test]
fn every_reward_imports_as_a_record_of_one_part() {
    let record = |edit: &dyn Fn(&mut RewardRecord)| {
        let mut record = RewardRecord::default();
        edit(&mut record);
        Ok(Some(record))
    };
    assert_eq!(
        reward(Reward::Experience(1_000)),
        record(&|r| r.hero.experience = 1_000)
    );
    assert_eq!(reward(Reward::Mana(100)), record(&|r| r.hero.mana = 100));
    assert_eq!(reward(Reward::Morale(3)), record(&|r| r.hero.morale = 3));
    assert_eq!(reward(Reward::Morale(-2)), record(&|r| r.hero.morale = -2));
    assert_eq!(reward(Reward::Luck(-1)), record(&|r| r.hero.luck = -1));
    assert_eq!(
        reward(Reward::Resource {
            resource: 6,
            amount: 5_000
        }),
        record(&|r| r.resources = vec![(resource(6), 5_000)])
    );
    assert_eq!(
        reward(Reward::PrimarySkill {
            skill: 2,
            amount: 16
        }),
        record(&|r| r.hero.primary[2] = 16)
    );
    assert_eq!(
        reward(Reward::SecondarySkill {
            skill: 14,
            level: 3
        }),
        record(&|r| r.hero.skills = vec![(skill(14), 3)])
    );
    assert_eq!(
        reward(Reward::Artifact(129)),
        record(&|r| r.hero.artifacts = vec![artifact(129)])
    );
    // A war machine and the Spell Scroll may be given, as a Pandora's Box gives them.
    assert_eq!(
        reward(Reward::Artifact(4)),
        record(&|r| r.hero.artifacts = vec![artifact(4)])
    );
    assert_eq!(
        reward(Reward::Spell(10)),
        record(&|r| r.hero.spells = vec![spell(10)])
    );
    assert_eq!(
        reward(Reward::Creatures(stack(0, 400))),
        record(&|r| {
            r.creatures = vec![ArmyStack {
                slot: 0,
                creature: creature("base:pikeman"),
                count: 400,
            }];
        })
    );
}

// covers: ADV-QST-012
#[test]
fn the_forms_no_shipped_map_holds_are_refused() {
    let refused = Err(ImportError::Quest(0));
    let signed = i32::MAX.unsigned_abs();
    let ability = codes::SPELLS
        .iter()
        .position(|&key| key == "base:stone_gaze")
        .unwrap();
    // Missions: past the signed reads, a duplicate, the Spell Scroll or a war machine, a content
    // or a player not the game's, a creature count of 0.
    for m in [
        model::Mission::Level(signed + 1),
        model::Mission::PrimarySkills([0, 128, 0, 0]),
        model::Mission::Artifacts(vec![7, 8, 7]),
        model::Mission::Artifacts(vec![1]),
        model::Mission::Artifacts(vec![4]),
        model::Mission::Artifacts(vec![500]),
        model::Mission::Army(vec![stack(13, 1), stack(13, 2)]),
        model::Mission::Army(vec![stack(146, 1)]),
        model::Mission::Army(vec![stack(13, 0)]),
        model::Mission::Army(vec![stack(u16::MAX - 1, 1)]),
        model::Mission::Resources([0, 0, 0, 0, 0, 0, signed + 1]),
        model::Mission::Hero(200),
        model::Mission::Player(1),
        model::Mission::Player(8),
    ] {
        assert_eq!(mission(m.clone()).map(drop), refused, "{m:?}");
    }
    // Rewards: past the signed reads, an amount that gives nothing, a code or a content not the
    // game's, a war machine's creature, a count past the original's `i16`.
    for r in [
        Reward::Experience(0),
        Reward::Experience(signed + 1),
        Reward::Mana(0),
        Reward::Mana(signed + 1),
        Reward::Morale(0),
        Reward::Luck(0),
        Reward::Resource {
            resource: 7,
            amount: 1,
        },
        Reward::Resource {
            resource: 0,
            amount: 0,
        },
        Reward::Resource {
            resource: 0,
            amount: signed + 1,
        },
        Reward::PrimarySkill {
            skill: 4,
            amount: 1,
        },
        Reward::PrimarySkill {
            skill: 0,
            amount: 0,
        },
        Reward::PrimarySkill {
            skill: 0,
            amount: 0x80,
        },
        Reward::SecondarySkill {
            skill: 28,
            level: 1,
        },
        Reward::SecondarySkill { skill: 0, level: 0 },
        Reward::SecondarySkill { skill: 0, level: 4 },
        Reward::Artifact(500),
        Reward::Spell(u8::try_from(ability).unwrap()),
        Reward::Spell(200),
        Reward::Creatures(stack(146, 1)),
        Reward::Creatures(stack(0, 0)),
        Reward::Creatures(stack(0, 0x8000)),
        Reward::Creatures(stack(u16::MAX - 1, 1)),
    ] {
        assert_eq!(reward(r).map(drop), refused, "{r:?}");
    }
    // The reward is refused with a quest the hut could hold.
    assert_eq!(
        holds(hut(model::Mission::Level(signed + 1), Reward::Nothing)).map(drop),
        refused
    );
    assert_eq!(
        ImportError::Quest(3).to_string(),
        "object 3 holds a quest the import refuses"
    );
}

/// The test map with a monster of each identifier appended (class 54, subclass 13: Archangels;
/// at most three, down the first column), the n-th at index `2 + n`.
fn with_monsters(m: &mut RawMap, identifiers: &[Option<u32>]) {
    let t = u32::try_from(m.templates.len()).unwrap();
    let mut monster = template(54, &[(0, 0)], &[(0, 0)]);
    monster.subclass = 13;
    m.templates.push(monster);
    for (&identifier, y) in identifiers.iter().zip([2, 1, 0]) {
        m.objects.push(object(
            0,
            y,
            t,
            Body::Monster(MonsterBody {
                identifier,
                count: 5,
                ..MonsterBody::default()
            }),
        ));
    }
}

// covers: ADV-QST-009
#[test]
fn a_defeat_mission_s_identifier_names_a_monster_a_placed_hero_or_a_prisoner() {
    // A monster: its object's index among the static map's objects (the hero is none of them).
    let mut m = typed_map(215, 0, guard(model::Mission::KillCreature(7)));
    with_monsters(&mut m, &[Some(6), Some(7)]);
    let setup = import(&m, &SOD).unwrap();
    setup.validate(&SOD).unwrap();
    assert!(setup.map.objects[2].monster.is_some());
    let held = quest_of(&setup.map.objects[0].holds);
    assert_eq!(held.mission, Mission::DefeatMonster(Some(2)));
    assert_eq!(
        import_map(&m, &SOD).unwrap().objects[0],
        setup.map.objects[0]
    );
    // Two monsters sharing it: refused.
    let mut m = typed_map(215, 0, guard(model::Mission::KillCreature(7)));
    with_monsters(&mut m, &[Some(7), None, Some(7)]);
    assert_eq!(import(&m, &SOD).err(), Some(ImportError::Quest(0)));
    // A placed hero: its HeroId; the static layer alone leaves it none.
    let mut m = typed_map(83, 0, hut(model::Mission::KillHero(9), Reward::Morale(1)));
    let Body::Hero(body) = &mut m.objects[1].body else {
        panic!("the test map's hero")
    };
    body.identifier = Some(9);
    let setup = import(&m, &SOD).unwrap();
    setup.validate(&SOD).unwrap();
    let held = quest_of(&setup.map.objects[0].holds);
    assert_eq!(held.mission, Mission::DefeatHero(Some(HeroId::new(0))));
    let layer = import_map(&m, &SOD).unwrap();
    assert_eq!(
        quest_of(&layer.objects[0].holds).mission,
        Mission::DefeatHero(None)
    );
    // A prisoner (the user's choice at E12 T19: the original seeks every hero record): the hero
    // the build makes of it, whose type the game's store holds.
    let mut m = prisoner_map(Some(11));
    let setup = import(&m, &SOD).unwrap();
    let id = setup.prisoner_hero(0);
    assert_eq!(id, HeroId::new(1));
    let held = quest_of(&setup.map.objects[0].holds);
    assert_eq!(held.mission, Mission::DefeatHero(Some(id)));
    let game = GameState::new(&SOD, &setup, 1).unwrap();
    assert_eq!(game.hero(id).map(|h| h.hero_type), Some(hero_type(155)));
    // A placed hero and a prisoner sharing it: refused.
    let Body::Hero(body) = &mut m.objects[1].body else {
        panic!("the test map's hero")
    };
    body.identifier = Some(11);
    assert_eq!(import(&m, &SOD).err(), Some(ImportError::Quest(0)));
}

/// The test map with a guard asking for the defeat of hero 11 and a prison holding Gelu (type 155)
/// with `identifier`.
fn prisoner_map(identifier: Option<u32>) -> RawMap {
    let mut m = typed_map(215, 0, guard(model::Mission::KillHero(11)));
    let t = u32::try_from(m.templates.len()).unwrap();
    m.templates.push(template(62, &[(1, 0)], &[(1, 0)]));
    m.objects.push(object(
        2,
        1,
        t,
        Body::Hero(Box::new(HeroBody {
            identifier,
            owner: 0xFF,
            hero_type: 155,
            sex: 0xFF,
            ..HeroBody::default()
        })),
    ));
    m
}

// covers: ADV-QST-010
#[test]
fn the_quests_artifacts_are_banned_from_the_random_draws() {
    // Every version, the map's set kept first: a guard's and a hut's mission's artifacts join it
    // once; a hut's reward does not.
    let mut m = typed_map(215, 0, guard(model::Mission::Artifacts(vec![9, 7])));
    m.banned_artifacts = model::Bits([vec![0x80], vec![0; 17]].concat());
    let t = u32::try_from(m.templates.len()).unwrap();
    m.templates.push(template(83, &[(0, 0)], &[(0, 1)]));
    m.objects.push(object(
        0,
        1,
        t,
        hut(model::Mission::Artifacts(vec![10, 9]), Reward::Artifact(11)),
    ));
    let setup = import(&m, &SOD).unwrap();
    setup.validate(&SOD).unwrap();
    assert_eq!(
        setup.banned_artifacts,
        [artifact(7), artifact(9), artifact(10)]
    );
    // The static layer alone bans nothing.
    assert!(import_map(&m, &SOD).is_ok());
}

// covers: ADV-QST-012
#[test]
fn a_forty_ninth_hut_loads() {
    // rule: ADV-QUIRK-79
    // The original's 49th hut divides by zero drawing a name of 48; the engine keeps none.
    let mut m = map();
    m.header.size = 16;
    m.terrain.size = 16;
    m.terrain.tiles = vec![Tile::default(); 256];
    m.templates.push(template(83, &[(0, 0)], &[(0, 1)]));
    let t = u32::try_from(m.templates.len() - 1).unwrap();
    for i in 0..49u8 {
        let (x, y) = (1 + 2 * (i % 7), 3 + 2 * (i / 7));
        let body = hut(model::Mission::Level(u32::from(i) + 1), Reward::Luck(1));
        m.objects.push(object(x, y, t, body));
    }
    let setup = import(&m, &SOD).unwrap();
    let huts = (setup.map.objects.iter()).filter(|o| matches!(o.holds, Holds::Quest(_)));
    assert_eq!(huts.count(), 49);
    GameState::new(&SOD, &setup, 1).unwrap();
}

/// The game's `Objects.txt` line of the Seer's Hut's first look: the anchor's west neighbour and
/// the anchor blocked, the anchor entered.
const SEER: &str = "AVXseer0.def 101111111111111111111111111111111111111111111111 \
                    010000000000000000000000000000000000000000000000 111111111 011111111 \
                    83 0 0 0";

// covers: ADV-QST-013
#[test]
fn the_generated_seer_s_hut_reads_back_typed_in_every_format() {
    // E12's increment 2 design note §28 (ADV-QST-013): the generator's Seer asks for its one
    // placed treasure artifact, no deadline, and gives experience, gold or a creature stack; the
    // writer lays it out as `h3_map::generated::write` does (an extra object, its quest and a
    // laid-out reward) and the same import types it, in RoE as the one artifact.
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1,
    });
    let map = w::Map {
        name: "Seers".into(),
        description: "E12 T19".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects: vec![w::MapObject::Hero(super::sea_map::hero((4, 4), 0, 0))],
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    let template = w::ObjectTemplate::from_objects_txt(SEER).unwrap();
    let rewards = [
        Reward::Experience(5_000),
        Reward::Resource {
            resource: 6,
            amount: 20_000,
        },
        Reward::Creatures(stack(13, 2)),
    ];
    let mut extras = w::Extras::default();
    let mut layout = w::Layout::default();
    for (i, &given) in rewards.iter().enumerate() {
        extras.objects.push(w::AnyObject {
            level: 0,
            tile: (10 + 3 * u8::try_from(i).unwrap(), 10),
            template: template.clone(),
            owner: None,
        });
        extras.quests.insert(i, model::Mission::Artifacts(vec![7]));
        layout.rewards.insert(i, given);
    }
    for (format, rules) in [
        (w::Format::RoE, &*ROE),
        (w::Format::Ab, &*SOD),
        (w::Format::Sod, &*SOD),
    ] {
        let bytes = w::write_laid_out(&map, &extras, &layout, format).unwrap();
        let raw = read(&w::gzip(&bytes), &Limits::default()).unwrap();
        let setup = import(&raw, rules).unwrap();
        setup.validate(rules).unwrap();
        let core = rules.core();
        let axe = core.artifact_by_key(codes::ARTIFACTS[7]).unwrap();
        let held: Vec<_> = (setup.map.objects.iter())
            .map(|o| quest_of(&o.holds))
            .collect();
        let gold = core
            .resources()
            .iter()
            .position(|r| r.key.as_str() == "base:gold");
        let expected = [
            RewardRecord {
                hero: h3_adventure::HeroReward {
                    experience: 5_000,
                    ..Default::default()
                },
                ..Default::default()
            },
            RewardRecord {
                resources: vec![(ResourceId::from_index(gold.unwrap()).unwrap(), 20_000)],
                ..Default::default()
            },
            RewardRecord {
                creatures: vec![ArmyStack {
                    slot: 0,
                    creature: core.creature_by_key("base:archangel").unwrap(),
                    count: 2,
                }],
                ..Default::default()
            },
        ];
        for (quest, record) in held.iter().zip(expected) {
            assert_eq!(
                quest,
                &QuestSetup {
                    mission: Mission::Artifacts(vec![axe]),
                    deadline: None,
                    reward: Some(record),
                },
                "{format:?}"
            );
        }
        assert!(setup.banned_artifacts.contains(&axe), "{format:?}");
    }
}
