//! The quest log's texts (E24 L9): each mission's row of the engine's log, the hero's own name, a
//! type without a log text.

#[cfg(test)]
extern crate std;

use alloc::string::ToString;
use alloc::vec;

use h3_protocol::wire::game::{
    Amount, CreatureCount, HeroLook, OwnLook, Pos, QuestMonster, TypeLook,
};
use h3_ui::text::pack::Pack;

use super::*;
use h3_game::GameRuleset;
use std::path::Path;
use std::sync::OnceLock;

const HERO: u16 = 20;

/// The repository's packs, Complete's content, the faithful profile.
pub(crate) fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

fn texts() -> Catalogue {
    let mut rows = String::new();
    for kind in 1..=8 {
        for (form, name) in [
            ("seer-1", " for {{name}}"),
            ("seer-3", " by {{name}}"),
            ("guard-2", ""),
        ] {
            rows.push_str(&format!(
                r#""{kind}_{form}": "{kind}: {{{{what}}}}{name}", "#
            ));
        }
    }
    let json = format!(
        concat!(
            r#"{{ "map": {{ "quest-log": {{ {rows} "9_seer-1": "" }}, "#,
            r#""quest": {{ "skill": "{{{{skill}}}} {{{{value}}}}", "count": "{{{{amount}}}} {{{{name}}}}" }}, "#,
            r#""hint": {{ "comma": ", ", "and": " and " }} }}, "#,
            r#""seer-name": {{ "0": "Ada", "47": "Zed" }}, "#,
            r#""hero": {{ "20": "Orrin" }}, "artifact": {{ "7": "Axe", "8": "Blade" }}, "#,
            r#""primary-skill": {{ "0": "Attack", "3": "Knowledge" }}, "#,
            r#""resource": {{ "0": "Wood", "6": "Gold" }}, "#,
            r#""creature": {{ "0_one": "Pikeman", "0_other": "Pikemen", "13_other": "Archangels" }} }}"#,
        ),
        rows = rows
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

fn entry(mission: QuestMission, variant: u8, seer: Option<u8>) -> QuestLogEntry {
    QuestLogEntry {
        object_type: 1,
        anchor: Pos {
            x: 1,
            y: 2,
            level: 0,
        },
        mission,
        deadline: Some(3),
        reward: None,
        variant,
        seer,
        hero: None,
    }
}

#[test]
fn each_mission_s_row_names_what_it_asks_and_a_hut_s_seer() {
    let creatures = Creatures::new(rules());
    let handle = |number: u16| (0..200).find(|&h| creatures.number(h) == number).unwrap();
    let texts = texts();
    let row = |mission: QuestMission| {
        let log = [entry(mission, 0, Some(0))];
        let rows = rows(&texts, &log, &HeroLooks::default(), &creatures);
        assert_eq!(rows.len(), 1, "{log:?}");
        rows[0].clone()
    };
    assert_eq!(row(QuestMission::Level { level: 12 }), "1: 12 for Ada");
    let primary = [5, 0, 0, 200];
    assert_eq!(
        row(QuestMission::Primary { primary }),
        "2: Attack 5 and Knowledge 127 for Ada"
    );
    let hero_type = Some(HERO);
    assert_eq!(
        row(QuestMission::DefeatHero { hero_type }),
        "3: Orrin for Ada"
    );
    // A hero or a monster the map does not name, a hero past the original's numbers: nothing.
    for hero_type in [None, Some(300)] {
        assert_eq!(row(QuestMission::DefeatHero { hero_type }), "3:  for Ada");
    }
    let monster = Some(QuestMonster {
        creature: handle(13),
        anchor: Pos {
            x: 0,
            y: 0,
            level: 1,
        },
    });
    assert_eq!(
        row(QuestMission::DefeatMonster { monster }),
        "4: Archangels for Ada"
    );
    assert_eq!(
        row(QuestMission::DefeatMonster { monster: None }),
        "4:  for Ada"
    );
    let artifacts = vec![7, 8, 7];
    assert_eq!(
        row(QuestMission::Artifacts { artifacts }),
        "5: Axe, Blade and Axe for Ada"
    );
    let stack = |number, count| CreatureCount {
        creature: handle(number),
        count,
    };
    let stacks = vec![stack(0, 1), stack(13, 4)];
    assert_eq!(
        row(QuestMission::Creatures { creatures: stacks }),
        "6: 1 Pikeman and 4 Archangels for Ada"
    );
    // A resource past the seven is none of the original's.
    let resources = [(6, 2500), (0, 5), (9, 1)]
        .map(|(resource, amount)| Amount { resource, amount })
        .to_vec();
    assert_eq!(
        row(QuestMission::Resources { resources }),
        "7: 5 Wood and 2500 Gold for Ada"
    );
    assert_eq!(
        row(QuestMission::Hero { hero_type: HERO }),
        "8: Orrin for Ada"
    );
}

#[test]
fn a_row_by_its_variant_a_guard_s_without_a_seer_a_player_s_quest_in_no_log() {
    let creatures = Creatures::new(rules());
    let level = |level| QuestMission::Level { level };
    let player = entry(QuestMission::Player { player: 1 }, 0, Some(0));
    let log = [
        entry(level(3), 2, Some(47)),
        player.clone(),
        entry(level(4), 1, None),
    ];
    let looks = HeroLooks::default();
    assert_eq!(
        rows(&texts(), &log, &looks, &creatures),
        ["1: 3 by Zed", "1: 4"]
    );
    assert!(lists(&log));
    let only = [player];
    assert!(rows(&texts(), &only, &looks, &creatures).is_empty());
    assert!(!lists(&only) && !lists(&[]));
    // A quest of a recording's memory: a seer past the names has none.
    let quest = Quest {
        variant: 0,
        mission: Mission::Level(5),
    };
    let names = BTreeMap::new();
    assert_eq!(text(&names, &texts(), &quest, Some(48)), "1: 5 for ");
    assert_eq!(text(&names, &Catalogue::default(), &quest, None), "");
}

#[test]
fn a_hero_is_named_as_the_map_names_it() {
    let creatures = Creatures::new(rules());
    let texts = texts();
    let look = |name: &str| HeroLook {
        name: Some(name.to_string()),
        portrait: None,
    };
    let looks = HeroLooks {
        types: vec![TypeLook {
            hero_type: HERO,
            look: look("The Wise"),
        }],
        heroes: vec![OwnLook {
            hero: 4,
            look: look("Ser Bob"),
        }],
    };
    let mut quest = entry(QuestMission::Hero { hero_type: HERO }, 0, Some(0));
    let named = |quest: &QuestLogEntry| {
        rows(&texts, core::slice::from_ref(quest), &looks, &creatures)[0].clone()
    };
    // Its type's disposed look without its own, its own where the engine tells its id.
    assert_eq!(named(&quest), "8: The Wise for Ada");
    quest.hero = Some(4);
    assert_eq!(named(&quest), "8: Ser Bob for Ada");
}
