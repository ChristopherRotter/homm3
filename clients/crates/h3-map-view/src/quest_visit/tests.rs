//! A quest object's visit's boxes (E24 L9b): each mission's proposal, progress and question with its
//! pictures, the days left, what is missing alone, the map's own text, an empty hut, an expired guard,
//! the rewards' pictures.

#[cfg(test)]
extern crate std;

use alloc::vec;

use h3_protocol::wire::game::{
    ArmyStack, Pos, QuestMission, QuestMonster, ResourceChange, SkillLevel,
};
use h3_ui::text::pack::Pack;

use super::*;

/// The day of the tests' visits: the first's week's fifth.
const PLACE: Place = Place {
    size: [36, 36],
    day: 5,
};

fn texts() -> Catalogue {
    let mut keys = Vec::new();
    for (record, name) in [("first", "ask"), ("next", "wait"), ("done", "take")] {
        let rows: Vec<String> = (1..=9)
            .map(|kind| {
                let what = match kind {
                    1 => "{{level}}",
                    4 => "{{what}} in {{region}}",
                    _ => "{{what}}",
                };
                format!(
                    r#""{kind}_seer-2": "{name} {what}", "{kind}_guard-1": "guard {name} {what}""#
                )
            })
            .collect();
        keys.push(format!(r#""quest-{record}": {{ {} }}"#, rows.join(", ")));
    }
    let regions: Vec<String> = (0..9).map(|n| format!(r#""{n}": "r{n}""#)).collect();
    let json = format!(
        concat!(
            r#"{{ "map": {{ {keys}, "quest": {{ "skill": "{{{{skill}}}} {{{{value}}}}", "#,
            r#""count": "{{{{amount}}}} {{{{name}}}}", "days_seer-2": "({{{{days}}}} days)", "#,
            r#""days_guard-1": "({{{{days}}}} left)", "underground": " below", "#,
            r#""empty_seer-1": "{{{{name}}}} one", "empty_seer-2": "{{{{name}}}} two", "#,
            r#""empty_seer-3": "{{{{name}}}} three", "expired_guard-3": "too late" }}, "#,
            r#""hint": {{ "comma": ", ", "and": " and " }} }}, "#,
            r#""rumour-region": {{ {regions} }}, "seer-name": {{ "4": "Ada" }}, "#,
            r#""hero": {{ "20": "Orrin" }}, "artifact": {{ "7": "Axe", "8": "Blade", "9": "Cup" }}, "#,
            r#""primary-skill": {{ "0": "Attack", "1": "Defense", "3": "Knowledge" }}, "#,
            r#""player-colour": {{ "2": "Tan" }}, "#,
            r#""resource": {{ "0": "Wood", "5": "Gems", "6": "Gold" }}, "#,
            r#""creature": {{ "0_other": "Pikemen", "13_other": "Archangels" }} }}"#,
        ),
        keys = keys.join(", "),
        regions = regions.join(", "),
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// A hut's quest of `mission` with a deadline, its monster below the map's north-eastern corner.
fn asked(mission: &Mission, deadline: Option<u32>) -> Asked {
    Asked {
        names: BTreeMap::new(),
        quest: Quest {
            variant: 1,
            mission: mission.clone(),
        },
        seer: Some(4),
        deadline,
        monster: Some([35, 0, 1]),
    }
}

/// The box of a hut's `mission` with a deadline on day 9: its text and pictures.
fn hut(mission: &Mission, says: Says) -> (String, Vec<(u32, i32)>) {
    told_of(mission, says, Some(9))
}

fn told_of(mission: &Mission, says: Says, deadline: Option<u32>) -> (String, Vec<(u32, i32)>) {
    let place = (PLACE, Bugs::Original);
    let told = told(&texts(), &asked(mission, deadline), says, None, place);
    (told.text, told.pictures)
}

const PROGRESS: Says = Says::Progress { missing: 0 };

#[test]
fn a_log_s_quest_is_asked_with_its_monster_s_place() {
    let creatures = Creatures::new(quest_log::tests::rules());
    let entry = |mission| QuestLogEntry {
        object_type: 1,
        anchor: Pos {
            x: 1,
            y: 2,
            level: 0,
        },
        mission,
        deadline: Some(3),
        reward: None,
        variant: 2,
        seer: Some(7),
        hero: None,
    };
    let of = |mission| Asked::of(&entry(mission), &HeroLooks::default(), &creatures);
    let anchor = Pos {
        x: 5,
        y: 6,
        level: 1,
    };
    let monster = Some(QuestMonster {
        creature: 0,
        anchor,
    });
    let asked = of(QuestMission::DefeatMonster { monster });
    assert_eq!(asked.monster, Some([5, 6, 1]));
    assert_eq!((asked.seer, asked.deadline), (Some(7), Some(3)));
    assert_eq!(asked.context(), "seer-3");
    assert_eq!(
        of(QuestMission::DefeatMonster { monster: None }).monster,
        None
    );
    let level = of(QuestMission::Level { level: 9 });
    assert_eq!(
        (level.monster, level.quest.mission),
        (None, Mission::Level(9))
    );
}

#[test]
fn a_proposal_asks_with_its_pictures_and_the_days_left_but_of_resources() {
    let first = |mission| hut(&mission, Says::Proposal);
    assert_eq!(
        first(Mission::Level(12)),
        ("ask 12 (4 days)".into(), vec![(17, 12)])
    );
    assert_eq!(
        first(Mission::Skills([5, 0, 0, 7])),
        (
            "ask Attack 5 and Knowledge 7 (4 days)".into(),
            vec![(31, 0x1_0005), (34, 0x1_0007)]
        )
    );
    assert_eq!(
        first(Mission::DefeatHero(Some((20, false)))),
        ("ask Orrin (4 days)".into(), vec![])
    );
    assert_eq!(
        first(Mission::DefeatMonster(13)),
        ("ask Archangels in r1 below (4 days)".into(), vec![(21, 13)])
    );
    assert_eq!(
        first(Mission::Artifacts(vec![7, 8])),
        ("ask Axe and Blade (4 days)".into(), vec![(8, 7), (8, 8)])
    );
    assert_eq!(
        first(Mission::Creatures(vec![(0, 20), (13, 2)])),
        (
            "ask 20 Pikemen and 2 Archangels (4 days)".into(),
            vec![(21, 20 << 16), (21, 2 << 16 | 13)]
        )
    );
    assert_eq!(
        first(Mission::Resources([10, 0, 0, 0, 0, 0, 500])),
        ("ask 10 Wood and 500 Gold".into(), vec![(0, 10), (6, 500)])
    );
    assert_eq!(
        first(Mission::BeHero(Some((20, false)))),
        ("ask Orrin (4 days)".into(), vec![])
    );
    assert_eq!(
        first(Mission::BePlayer(2)),
        ("ask tan (4 days)".into(), vec![])
    );
}

#[test]
fn a_hero_or_a_monster_the_map_does_not_name_has_no_text_but_the_days() {
    for mission in [Mission::DefeatHero(None), Mission::BeHero(None)] {
        assert_eq!(
            hut(&mission, Says::Proposal),
            (" (4 days)".into(), vec![]),
            "{mission:?}"
        );
    }
    let quest = Asked {
        monster: None,
        ..asked(&Mission::DefeatMonster(u32::MAX), None)
    };
    let told = told(&texts(), &quest, Says::Proposal, None, (PLACE, Bugs::Fixed));
    assert_eq!((told.text.as_str(), told.pictures), ("", vec![]));
}

#[test]
fn a_progress_text_names_what_is_missing_alone_and_the_days_where_the_original_does() {
    let next = |mission, missing| hut(&mission, Says::Progress { missing });
    assert_eq!(
        next(Mission::Level(12), 1),
        ("wait 12 (4 days)".into(), vec![(17, 12)])
    );
    assert_eq!(
        next(Mission::Skills([5, 6, 0, 7]), 0b1010),
        (
            "wait Defense 6 and Knowledge 7 (4 days)".into(),
            vec![(32, 0x1_0006), (34, 0x1_0007)]
        )
    );
    assert_eq!(
        next(Mission::Artifacts(vec![7, 8, 9]), 0b101),
        ("wait Axe and Cup".into(), vec![(8, 7), (8, 9)])
    );
    assert_eq!(
        next(Mission::Creatures(vec![(0, 20), (13, 2)]), 0b10),
        ("wait 2 Archangels".into(), vec![(21, 2 << 16 | 13)])
    );
    // The bits count the amounts the quest asks, not the seven resources.
    assert_eq!(
        next(Mission::Resources([10, 0, 0, 0, 0, 3, 500]), 0b110),
        ("wait 3 Gems and 500 Gold".into(), vec![(5, 3), (6, 500)])
    );
    // Nothing missing: the whole list; an entry past the bits is not missing.
    assert_eq!(
        next(Mission::Artifacts(vec![7, 8]), 0),
        ("wait Axe and Blade".into(), vec![(8, 7), (8, 8)])
    );
    let many = Mission::Artifacts(vec![7; 40]);
    assert_eq!(next(many, 1 << 31).1, vec![(8, 7)]);
}

#[test]
fn the_primary_skills_default_progress_counts_the_days_without_a_deadline_too() {
    // The original's slip (MCL-Q566), recorded (`quest-skills`).
    let skills = Mission::Skills([5, 0, 0, 0]);
    let text = |says, deadline| told_of(&skills, says, deadline).0;
    assert_eq!(text(PROGRESS, None), "wait Attack 5 (-6 days)");
    assert_eq!(text(PROGRESS, Some(9)), "wait Attack 5 (4 days)");
    assert_eq!(text(Says::Proposal, None), "ask Attack 5");
    // The other missions' never.
    assert_eq!(told_of(&Mission::Level(3), PROGRESS, None).0, "wait 3");
    // The client's with a deadline alone (MCL-Q566 (b)).
    let ours = |deadline| {
        let place = (PLACE, Bugs::Fixed);
        told(&texts(), &asked(&skills, deadline), PROGRESS, None, place).text
    };
    assert_eq!(ours(None), "wait Attack 5");
    assert_eq!(ours(Some(9)), "wait Attack 5 (4 days)");
}

#[test]
fn the_engine_s_own_refusal_has_the_client_s_own_words() {
    // MCL-Q567 (b): the last creature kept; the reward's part that finds no room or cannot be learnt.
    let words = OWN_KEYS.map(|id| format!(r#""{id}": "{id}""#)).join(", ");
    let pack = Pack::from_json("en", &format!("{{ {words} }}")).unwrap();
    let texts = Catalogue { packs: vec![pack] };
    let none = Reward {
        experience: 0,
        primary: [0; 4],
        skills: vec![],
        mana: 0,
        morale: 0,
        luck: 0,
        artifacts: vec![],
        spells: vec![],
        resources: vec![],
        creatures: vec![],
    };
    let artifact = Reward {
        artifacts: vec![7],
        ..none.clone()
    };
    let skill = Reward {
        skills: vec![SkillLevel { skill: 3, level: 1 }],
        ..none.clone()
    };
    let spell = Reward {
        spells: vec![15],
        ..none
    };
    let said = |why, reward: &Reward| refused(&texts, why, Some(reward));
    let [creature, full, taught, unlearnt] = OWN_KEYS;
    assert_eq!(said(QuestRefusal::LastCreature, &artifact), creature);
    assert_eq!(said(QuestRefusal::Reward, &artifact), full);
    assert_eq!(said(QuestRefusal::Reward, &skill), taught);
    assert_eq!(said(QuestRefusal::Reward, &spell), unlearnt);
    assert_eq!(refused(&texts, QuestRefusal::LastCreature, None), creature);
}

#[test]
fn the_question_has_neither_days_nor_the_quest_s_pictures() {
    let mission = Mission::Artifacts(vec![7]);
    assert_eq!(hut(&mission, Says::Question), ("take Axe".into(), vec![]));
}

#[test]
fn the_map_s_own_text_stands_in_the_default_s_place_with_the_days() {
    let texts = texts();
    let own = |mission, says, deadline| {
        let mut asked = asked(&mission, deadline);
        (asked.seer, asked.quest.variant) = (None, 0);
        told(&texts, &asked, says, Some("Halt!"), (PLACE, Bugs::Original)).text
    };
    let skills = Mission::Skills([1, 0, 0, 0]);
    let last = Some(6);
    assert_eq!(own(skills.clone(), Says::Proposal, last), "Halt! (1 left)");
    assert_eq!(own(skills.clone(), PROGRESS, last), "Halt! (1 left)");
    assert_eq!(own(skills, PROGRESS, None), "Halt!");
    let artifacts = Mission::Artifacts(vec![7]);
    assert_eq!(own(artifacts.clone(), PROGRESS, last), "Halt!");
    assert_eq!(own(artifacts, Says::Question, last), "Halt!");
}

#[test]
fn a_monster_s_region_is_its_third_of_the_map() {
    let texts = texts();
    let at = |x, y| region(&texts, [x, y, 0], [36, 72]);
    let rows = [[7, 0, 1], [6, 8, 2], [5, 4, 3]];
    for (y, row) in [(0, 23), (24, 48), (49, 71)].into_iter().zip(rows) {
        for (x, name) in [(0, 11), (12, 24), (25, 35)].into_iter().zip(row) {
            let name = format!("r{name}");
            assert_eq!(
                [at(x.0, y.0), at(x.1, y.1)],
                [name.clone(), name],
                "{x:?} {y:?}"
            );
        }
    }
    // A text the packs lack is none.
    let none = region(&Catalogue { packs: vec![] }, [0, 0, 0], [36, 36]);
    assert_eq!(none, "");
}

#[test]
fn an_empty_hut_tells_in_turn_and_an_expired_guard_by_its_variant() {
    let texts = texts();
    let told: Vec<String> = (0..4).map(|n| empty(&texts, Some(4), n)).collect();
    assert_eq!(told, ["Ada one", "Ada two", "Ada three", "Ada one"]);
    assert_eq!(empty(&texts, None, 0), " one");
    assert_eq!(expired(&texts, 2), "too late");
}

/// A reward of nothing.
fn nothing() -> Reward {
    Reward {
        experience: 0,
        primary: [0; 4],
        skills: vec![],
        mana: 0,
        morale: 0,
        luck: 0,
        artifacts: vec![],
        spells: vec![],
        resources: vec![],
        creatures: vec![],
    }
}

#[test]
fn a_reward_shows_the_picture_of_its_one_part() {
    let creature = |handle: u16| handle + 100;
    let of = |part: Reward| reward(&part, 1500, creature);
    assert_eq!(of(nothing()), None);
    let mut parts = vec![nothing(); 10];
    parts[0].experience = 1000;
    parts[1].mana = 25;
    parts[2].morale = 2;
    parts[3].luck = 1;
    parts[4].resources = vec![ResourceChange {
        resource: 5,
        amount: 10,
    }];
    parts[5].primary = [0, 0, 3, 0];
    parts[6].skills = vec![SkillLevel { skill: 7, level: 2 }];
    parts[7].artifacts = vec![44];
    parts[8].spells = vec![15];
    parts[9].creatures = vec![ArmyStack {
        slot: 0,
        creature: 1,
        count: 5,
    }];
    let shown: Vec<_> = parts.into_iter().map(|part| of(part).unwrap()).collect();
    assert_eq!(
        shown,
        [
            (17, 1500),
            (35, 25),
            (14, 2),
            (11, 1),
            (5, 10),
            (33, 3),
            (20, 25),
            (8, 44),
            (9, 15),
            (21, 5 << 16 | 101),
        ]
    );
}

#[test]
fn a_box_takes_a_list_s_pictures_together_and_another_s_alone() {
    assert!(lists(&Mission::Resources([0; 7])) && lists(&Mission::Creatures(vec![])));
    assert!(!lists(&Mission::Level(1)) && !lists(&Mission::BePlayer(0)));
}
