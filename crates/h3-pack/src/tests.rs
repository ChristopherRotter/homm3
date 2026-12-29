//! The core files' own tests. The detailed syntax tests patch both files of a pack and live in
//! `h3-pack-battle` (R01b3).

use super::*;
use h3_content::ResourceId;

#[test]
fn the_core_files_parse_and_compile() {
    let r = compile(&[SYNTHETIC_CORE], "synthetic:faithful").unwrap();
    // Every creature of the file (the battle lane's synthetic pack grows with its epics).
    let creatures = SYNTHETIC_CORE.matches("\n[[creature]]").count();
    assert!(creatures >= 12);
    assert_eq!(r.creature_count(), creatures);
    let spearman = r.creature_by_key("synthetic:spearman").unwrap();
    assert_eq!(r.creature_info(spearman).unwrap().growth, 12);
    let both = compile(
        &[SYNTHETIC_EXT_CORE, SYNTHETIC_CORE],
        "synthetic:strict-fixed",
    )
    .unwrap();
    assert!(both.creature_by_key("synthetic-ext:lurker").is_some());
    let sod = compile(&[SOD_CORE, AB_CORE, BASE_CORE], "base:faithful").unwrap();
    assert!(sod.hero_type_by_key("base:orrin").is_some());
    assert!(matches!(
        compile(&[SOD_CORE, BASE_CORE], "base:faithful"),
        Err(PackError::Compile(_))
    ));
}

#[test]
fn core_files_are_strict() {
    let syntax = |text: &str| matches!(parse_pack(text), Err(PackError::Syntax(_)));
    assert!(syntax("[pack]\nid = \"x\"\n"));
    // The battle's tables and fields are not the core file's.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    for extra in [
        "[battle]\nfield_width = 17\n",
        "[[obstacle]]\nid = \"o\"\nterrains = []\nblocked = []\n",
        "[[creature]]\nid = \"c\"\nspeed = 1\nattack = 1\n",
        "[[creature_override]]\ntarget = \"x:c\"\nabilities = []\n",
        "[[spell]]\nid = \"s\"\ncategory = \"combat\"\nlevel = 1\ncost = [1, 1, 1, 1]\n\
         effect = [1, 1, 1, 1]\npolarity = \"neutral\"\n",
    ] {
        assert!(syntax(&format!("{manifest}{extra}")), "{extra}");
    }
    let pack = parse_pack(&format!(
        "{manifest}[[creature]]\nid = \"c\"\nspeed = 3\nfaction = \"y:f\"\nupgrades = [\"d\"]\n\
         [[creature_override]]\ntarget = \"x:c\"\nfixes = \"quirk.x\"\nfaction = \"\"\n\
         [[spell]]\nid = \"s\"\ncategory = \"adventure\"\nlevel = 2\ncost = [1, 1, 1, 1]\n\
         effect = [1, 2, 3, 4]\n"
    ))
    .unwrap();
    assert_eq!(pack.manifest.id, "x");
    assert_eq!(pack.creatures[0].speed, 3);
    assert_eq!(
        pack.creatures[0].info.faction.as_ref().unwrap().as_str(),
        "y:f"
    );
    assert_eq!(pack.creatures[0].info.upgrades[0].as_str(), "x:d");
    assert_eq!(pack.creature_overrides[0].patch.faction, Some(None));
    assert_eq!(pack.spells[0].category, SpellCategory::Adventure);
    let key = |text: &str| matches!(parse_pack(text), Err(PackError::Key(_)));
    assert!(key(&format!(
        "{manifest}[[resource]]\nid = \"Gold\"\nname = \"Gold\"\n"
    )));
    assert!(key(&format!(
        "{manifest}[[creature_override]]\ntarget = \"c\"\n"
    )));
}

#[test]
fn references_and_errors() {
    assert_eq!(reference("p", "a").unwrap().as_str(), "p:a");
    assert_eq!(reference("p", "q:a").unwrap().as_str(), "q:a");
    let list = references("p", &["a".into(), "q:b".into()]).unwrap();
    assert_eq!(list[1].as_str(), "q:b");
    assert!(reference("p", "A").is_err());
    assert_eq!(PackError::Syntax("x".into()).to_string(), "syntax: x");
    let key = ContentKey::parse("bad").unwrap_err();
    assert!(PackError::from(key).to_string().contains("not a valid key"));
    let e = PackError::from(CompileError::UnknownProfile("a:b".into()));
    assert_eq!(
        e.to_string(),
        CompileError::UnknownProfile("a:b".into()).to_string()
    );
}

#[test]
fn the_adventure_and_outcome_effects_parse() {
    // E08 T18a: the kinds the battle never reads; no harvested pack uses them yet.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"necromancy\", bp = 1000 }}, {{ kind = \"join_bonus\", level = 1 }}]\n\
         advanced = [{{ kind = \"experience_gain\", bp = 1000 }}]\n\
         expert = [{{ kind = \"max_mana\", bp = 10000 }}]\n"
    ))
    .unwrap();
    let levels = &pack.skills[0].levels;
    assert_eq!(
        levels[0],
        [
            HeroEffect::Necromancy {
                bp: 1000,
                unless_skill: None
            },
            HeroEffect::JoinBonus { level: 1 }
        ]
    );
    assert_eq!(levels[1], [HeroEffect::ExperienceGain { bp: 1000 }]);
    assert_eq!(levels[2], [HeroEffect::MaxMana { bp: 10_000 }]);
    // The parameters are checked when the pack compiles.
    let bad = format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"join_bonus\", level = 4 }}]\n"
    );
    let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
    assert!(
        error.to_string().contains("join_bonus level must be 1..=3"),
        "{error}"
    );
}

#[test]
fn the_raised_creature_parses() {
    // E08 T19a2 (decision 30): `raises` names one creature, or one per level of a skill.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let skill = |basic: &str| {
        parse_pack(&format!(
            "{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{basic}]\n"
        ))
    };
    let key = |text: &str| ContentKey::parse(text).unwrap();
    let pack = skill("{ kind = \"raises\", creature = \"bones\" }").unwrap();
    assert_eq!(
        pack.skills[0].levels[0],
        [HeroEffect::Raises {
            priority: 0,
            creature: RaisedCreature::Creature(key("x:bones")),
        }]
    );
    let pack = skill(
        "{ kind = \"raises\", priority = 1, skill = \"s\", \
         by_level = [\"bones\", \"y:walker\", \"wight\", \"lich\"] }",
    )
    .unwrap();
    assert_eq!(
        pack.skills[0].levels[0],
        [HeroEffect::Raises {
            priority: 1,
            creature: RaisedCreature::ByLevel {
                skill: key("x:s"),
                by_level: [
                    key("x:bones"),
                    key("y:walker"),
                    key("x:wight"),
                    key("x:lich")
                ],
            },
        }]
    );
    let four = "by_level = [\"a\", \"b\", \"c\", \"d\"]";
    for (bad, syntax) in [
        ("creature = \"a\", skill = \"s\"".to_owned(), true),
        ("skill = \"s\"".to_owned(), true),
        (four.to_owned(), true),
        (format!("creature = \"a\", skill = \"s\", {four}"), true),
        (
            "skill = \"s\", by_level = [\"a\", \"b\", \"c\"]".to_owned(),
            true,
        ),
        ("priority = 1".to_owned(), true),
        ("creature = \"A\"".to_owned(), false),
        (format!("skill = \"S\", {four}"), false),
        (
            "skill = \"s\", by_level = [\"a\", \"b\", \"C\", \"d\"]".to_owned(),
            false,
        ),
    ] {
        let error = skill(&format!("{{ kind = \"raises\", {bad} }}")).unwrap_err();
        assert_eq!(
            matches!(error, PackError::Syntax(_)),
            syntax,
            "{bad}: {error}"
        );
        assert_eq!(
            matches!(error, PackError::Key(_)),
            !syntax,
            "{bad}: {error}"
        );
    }
}

#[test]
fn the_ballistics_effect_parses() {
    // E04c T6 (BAT-Q43): the hero's Ballistics level, the battle's Catapult control.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         expert = [{{ kind = \"ballistics\", level = 3 }}]\n"
    ))
    .unwrap();
    assert_eq!(
        pack.skills[0].levels[2],
        [HeroEffect::Ballistics { level: 3 }]
    );
    let bad = format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"ballistics\", level = 0 }}]\n"
    );
    let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
    assert!(
        error.to_string().contains("ballistics level must be 1..=3"),
        "{error}"
    );
}

#[test]
fn wisdom_and_the_skill_condition_of_a_share_parse() {
    // E08 T19a2b (pack format v40): `learn_level`, the hero parameter it adds to, and the
    // `necromancy` share that counts only without a skill (the Cloak of the Undead King).
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"learn_level\", levels = 1 }}]\n\
         [[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"necromancy\", bp = 3000, unless_skill = \"s\" }}]\n\
         [hero_params]\nprimary_min = [0, 0, 1, 1]\nprimary_max = 99\nbackpack = 64\n\
         learn_level = 2\nexperience = [0, 10]\nmax_level = 1\nwisdom = \"s\"\nschools = []\n\
         mana_ceiling = 999\nbase_mana_regain = 1\nregain_specialist_bonus = 1\n"
    ))
    .unwrap();
    assert_eq!(
        pack.skills[0].levels[0],
        [HeroEffect::LearnLevel { levels: 1 }]
    );
    assert_eq!(
        pack.artifacts[0].effects,
        [HeroEffect::Necromancy {
            bp: 3000,
            unless_skill: Some(ContentKey::parse("x:s").unwrap())
        }]
    );
    assert_eq!(pack.hero_params.as_ref().map(|p| p.learn_level), Some(2));
    // The hero parameters need the learnable level; a bad skill key is a key error.
    let without = format!(
        "{manifest}[hero_params]\nprimary_min = [0, 0, 1, 1]\nprimary_max = 99\nbackpack = 64\n"
    );
    assert!(matches!(parse_pack(&without), Err(PackError::Syntax(_))));
    let bad_key = format!(
        "{manifest}[[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"necromancy\", bp = 3000, unless_skill = \"S\" }}]\n"
    );
    assert!(matches!(parse_pack(&bad_key), Err(PackError::Key(_))));
    // The parameters are checked when the pack compiles.
    let bad = format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"learn_level\", levels = 0 }}]\n"
    );
    let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
    assert!(
        error
            .to_string()
            .contains("learn_level levels must be 1..=5"),
        "{error}"
    );
}

#[test]
fn the_movement_and_scouting_kinds_parse() {
    // E08 T35b (pack format v46, increment 5): the six kinds the adventure's derivations read.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"pathfinding\", level = 1 }}, {{ kind = \"land_movement\", bp = 1000 }}]\n\
         expert = [{{ kind = \"scouting_radius\", tiles = 3 }}]\n\
         [[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"land_movement_points\", points = 600 }}, \
         {{ kind = \"flying\", level = 3 }}, {{ kind = \"water_walking\", level = 0 }}]\n"
    ))
    .unwrap();
    assert_eq!(
        pack.skills[0].levels,
        [
            vec![
                HeroEffect::Pathfinding { level: 1 },
                HeroEffect::LandMovement { bp: 1000 }
            ],
            vec![],
            vec![HeroEffect::ScoutingRadius { tiles: 3 }],
        ]
    );
    assert_eq!(
        pack.artifacts[0].effects,
        [
            HeroEffect::LandMovementPoints { points: 600 },
            HeroEffect::Flying { level: 3 },
            HeroEffect::WaterWalking { level: 0 },
        ]
    );
    // An unknown field is a syntax error; the parameters are checked when the pack compiles.
    let unknown = format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"flying\", level = 1, cost = 100 }}]\n"
    );
    assert!(matches!(parse_pack(&unknown), Err(PackError::Syntax(_))));
    for (effect, message) in [
        (
            "kind = \"pathfinding\", level = 4",
            "pathfinding level must be 1..=3",
        ),
        (
            "kind = \"land_movement\", bp = 0",
            "land_movement bp must be at least 1",
        ),
        (
            "kind = \"land_movement_points\", points = 0",
            "land_movement_points points must be at least 1",
        ),
        (
            "kind = \"water_walking\", level = 4",
            "flying and water_walking levels must be 0..=3",
        ),
        (
            "kind = \"scouting_radius\", tiles = 0",
            "scouting_radius tiles must be at least 1",
        ),
    ] {
        let bad = format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn the_meeting_and_spell_book_kinds_parse() {
    // E08 T45 (pack format v47, increment 6): Scholar at a meeting, Titan's Thunder's book.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"meeting_spells\", level = 2 }}]\n\
         [[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"gives_spell_book\" }}]\n"
    ))
    .unwrap();
    assert_eq!(
        pack.skills[0].levels,
        [vec![HeroEffect::MeetingSpells { level: 2 }], vec![], vec![]]
    );
    assert_eq!(pack.artifacts[0].effects, [HeroEffect::GivesSpellBook]);
    // An unknown field is a syntax error, also on the kind without parameters.
    for effect in [
        "kind = \"meeting_spells\", level = 2, spells = 3",
        "kind = \"gives_spell_book\", level = 1",
    ] {
        let unknown =
            format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        assert!(
            matches!(parse_pack(&unknown), Err(PackError::Syntax(_))),
            "{effect}"
        );
    }
    for level in [0, 6] {
        let bad = format!(
            "{manifest}[[secondary_skill]]\nid = \"s\"\n\
             basic = [{{ kind = \"meeting_spells\", level = {level} }}]\n"
        );
        let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("meeting_spells level must be 1..=5"),
            "{error}"
        );
    }
}

/// E08 T45 (pack format v47): Scholar's levels from the gap-fill in every expansion, Titan's
/// Thunder's book with SoD (HER-SPL-007, HER-ART-007).
#[test]
fn the_harvested_scholar_and_titans_thunder() {
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        let r = compile(packs, "base:faithful").unwrap();
        let scholar = &r
            .skill(r.skill_by_key("base:scholar").unwrap())
            .unwrap()
            .levels;
        assert_eq!(
            scholar.clone(),
            [2, 3, 4].map(|level| vec![HeroEffect::MeetingSpells { level }])
        );
    }
    let r = compile(&[SOD_CORE, AB_CORE, BASE_CORE], "base:faithful").unwrap();
    let thunder = r
        .artifact(r.artifact_by_key("sod:titans_thunder").unwrap())
        .unwrap();
    assert!(
        thunder.effects.contains(&HeroEffect::GivesSpellBook),
        "{thunder:?}"
    );
}

#[test]
fn the_sea_kinds_parse() {
    // E08 T70 (pack format v49, increment 8): Navigation, the sea points, free boarding.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"navigation\", level = 1 }}]\n\
         [[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"sea_movement_points\", points = 500 }}, \
         {{ kind = \"free_boarding\" }}]\n"
    ))
    .unwrap();
    assert_eq!(
        pack.skills[0].levels,
        [vec![HeroEffect::Navigation { level: 1 }], vec![], vec![]]
    );
    assert_eq!(
        pack.artifacts[0].effects,
        [
            HeroEffect::SeaMovementPoints { points: 500 },
            HeroEffect::FreeBoarding
        ]
    );
    // An unknown field is a syntax error, also on the kind without parameters.
    for effect in [
        "kind = \"navigation\", level = 2, bp = 3",
        "kind = \"free_boarding\", points = 1",
    ] {
        let unknown =
            format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        assert!(
            matches!(parse_pack(&unknown), Err(PackError::Syntax(_))),
            "{effect}"
        );
    }
    for (effect, message) in [
        (
            "kind = \"navigation\", level = 0",
            "navigation level must be 1..=3",
        ),
        (
            "kind = \"navigation\", level = 4",
            "navigation level must be 1..=3",
        ),
        (
            "kind = \"sea_movement_points\", points = 0",
            "sea_movement_points points must be at least 1",
        ),
    ] {
        let bad = format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

/// E08 T70 (pack format v49): Navigation's levels and the sea artifacts' points from the gap-fill
/// in every expansion, the Admiral's Hat's free boarding with SoD (HER-ADV-009).
#[test]
fn the_harvested_navigation_and_sea_artifacts() {
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        let r = compile(packs, "base:faithful").unwrap();
        let navigation = &r
            .skill(r.skill_by_key("base:navigation").unwrap())
            .unwrap()
            .levels;
        assert_eq!(
            navigation.clone(),
            [1, 2, 3].map(|level| vec![HeroEffect::Navigation { level }])
        );
        for (key, points) in [
            ("base:necklace_of_ocean_guidance", 1000),
            ("base:sea_captains_hat", 500),
        ] {
            let artifact = r.artifact(r.artifact_by_key(key).unwrap()).unwrap();
            assert!(
                artifact
                    .effects
                    .contains(&HeroEffect::SeaMovementPoints { points }),
                "{artifact:?}"
            );
            assert!(
                !artifact.effects.contains(&HeroEffect::FreeBoarding),
                "{artifact:?}"
            );
        }
    }
    let r = compile(&[SOD_CORE, AB_CORE, BASE_CORE], "base:faithful").unwrap();
    let hat = r
        .artifact(r.artifact_by_key("sod:admirals_hat").unwrap())
        .unwrap();
    // The combination's own effect; its points come through its parts (HER-ADV-009).
    assert_eq!(hat.effects, [HeroEffect::FreeBoarding], "{hat:?}");
}

/// E08 T102 (pack format v51, increment 11): the Whirlpool's protection parses, takes no
/// parameter, and is harvested onto the Sea Captain's Hat alone in every expansion; the
/// Admiral's Hat protects through its part, not by an effect of its own (HER-ADV-009).
#[test]
fn the_whirlpool_protection_parses_and_is_harvested() {
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let artifact = |effect: &str| {
        format!(
            "{manifest}[[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
             effects = [{{ {effect} }}]\n"
        )
    };
    let pack = parse_pack(&artifact("kind = \"whirlpool_protection\"")).unwrap();
    assert_eq!(pack.artifacts[0].effects, [HeroEffect::WhirlpoolProtection]);
    assert!(matches!(
        parse_pack(&artifact("kind = \"whirlpool_protection\", level = 1")),
        Err(PackError::Syntax(_))
    ));
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        let r = compile(packs, "base:faithful").unwrap();
        let protects = |key: &str| {
            r.artifact(r.artifact_by_key(key).unwrap())
                .unwrap()
                .effects
                .contains(&HeroEffect::WhirlpoolProtection)
        };
        assert!(protects("base:sea_captains_hat"));
        assert!(!protects("base:necklace_of_ocean_guidance"));
        let others = r
            .artifacts()
            .iter()
            .filter(|a| a.effects.contains(&HeroEffect::WhirlpoolProtection))
            .count();
        assert_eq!(others, 1, "only the Sea Captain's Hat");
    }
}

/// E09 T24 (pack format v52, increment 3): the Legion's two kinds parse with their parameters and
/// are harvested onto the five pieces (by level, every expansion) and the SoD Statue of Legion
/// alone (its own share; the pieces' amounts come through its parts; ADR-0013 point 16.4,
/// TWN-GRO-001).
#[test]
fn the_legion_growth_parses_and_is_harvested() {
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let artifact = |effect: &str| {
        format!(
            "{manifest}[[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
             effects = [{{ {effect} }}]\n"
        )
    };
    let pack = parse_pack(&artifact("kind = \"town_growth\", level = 2, amount = 5")).unwrap();
    assert_eq!(
        pack.artifacts[0].effects,
        [HeroEffect::TownGrowth {
            level: 2,
            amount: 5
        }]
    );
    let pack = parse_pack(&artifact("kind = \"owner_town_growth\", bp = 5000")).unwrap();
    assert_eq!(
        pack.artifacts[0].effects,
        [HeroEffect::OwnerTownGrowth { bp: 5000 }]
    );
    for bad in [
        "kind = \"town_growth\", level = 2",
        "kind = \"town_growth\", level = 2, amount = 5, bp = 1",
        "kind = \"owner_town_growth\", bp = -1",
    ] {
        assert!(
            matches!(parse_pack(&artifact(bad)), Err(PackError::Syntax(_))),
            "{bad}"
        );
    }
    for (effect, message) in [
        (
            "kind = \"town_growth\", level = 9, amount = 1",
            "town_growth level must be 1..=8",
        ),
        (
            "kind = \"town_growth\", level = 1, amount = 0",
            "town_growth amount must be at least 1",
        ),
        (
            "kind = \"owner_town_growth\", bp = 10001",
            "owner_town_growth bp must be 1..=10000",
        ),
    ] {
        let bad = format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
    // The capacity's last level (an extension's eighth, E09 T91a) compiles.
    let eighth = format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ kind = \"town_growth\", level = 8, amount = 1 }}]\n"
    );
    compile(&[eighth.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap();
    let pieces = [
        ("base:legs_of_legion", 2, 5),
        ("base:loins_of_legion", 3, 4),
        ("base:torso_of_legion", 4, 3),
        ("base:arms_of_legion", 5, 2),
        ("base:head_of_legion", 6, 1),
    ];
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        let r = compile(packs, "base:faithful").unwrap();
        for (key, level, amount) in pieces {
            let piece = r.artifact(r.artifact_by_key(key).unwrap()).unwrap();
            assert_eq!(
                piece.effects,
                [HeroEffect::TownGrowth { level, amount }],
                "{key}"
            );
        }
        let growing = r
            .artifacts()
            .iter()
            .filter(|a| {
                a.effects.iter().any(|e| {
                    matches!(
                        e,
                        HeroEffect::TownGrowth { .. } | HeroEffect::OwnerTownGrowth { .. }
                    )
                })
            })
            .count();
        assert_eq!(
            growing,
            5 + usize::from(packs.len() == 3),
            "the Legion only"
        );
    }
    let r = compile(&[SOD_CORE, AB_CORE, BASE_CORE], "base:faithful").unwrap();
    let statue = r
        .artifact(r.artifact_by_key("sod:statue_of_legion").unwrap())
        .unwrap();
    assert_eq!(statue.effects, [HeroEffect::OwnerTownGrowth { bp: 5000 }]);
    assert_eq!(statue.parts.len(), 5);
}

/// E09 T92d (pack format v56): a hero's upgrade specialty parses with its creatures and target,
/// resolves them, and is a specialty's only, with 1 to 8 creatures to upgrade from (HER-ADV-010,
/// TWN-UPG-001).
#[test]
fn the_upgrade_specialty_parses() {
    let specialty = "specialty = [{ kind = \"creature_upgrade\", from = [\"spearman\", \"brute\"], to = \"drake\" }]";
    let patched = SYNTHETIC_CORE.replacen(
        "specialty = [{ kind = \"skill_specialty\", skill = \"marksmanship\", bp_per_level = 500 }]",
        specialty,
        1,
    );
    assert_ne!(patched, SYNTHETIC_CORE);
    let pack = parse_pack(&patched).unwrap();
    let ansel = pack
        .heroes
        .iter()
        .find(|h| h.key.as_str() == "synthetic:ansel");
    let key = |k: &str| ContentKey::new("synthetic", k).unwrap();
    assert_eq!(
        ansel.unwrap().specialty,
        [HeroEffect::CreatureUpgrade {
            from: vec![key("spearman"), key("brute")],
            to: key("drake"),
        }]
    );
    let r = compile(&[patched.as_str()], "synthetic:faithful").unwrap();
    let [spearman, brute, drake] = ["spearman", "brute", "drake"]
        .map(|k| r.creature_by_key(&format!("synthetic:{k}")).unwrap());
    let ansel = r.hero_type(r.hero_type_by_key("synthetic:ansel").unwrap());
    assert_eq!(
        ansel.unwrap().specialty,
        [HeroEffect::CreatureUpgrade {
            from: vec![spearman, brute],
            to: drake,
        }]
    );
    assert!(matches!(
        parse_pack(&patched.replacen("to = \"drake\"", "to = \"drake\", level = 1", 1)),
        Err(PackError::Syntax(_))
    ));
    let empty = patched.replacen("from = [\"spearman\", \"brute\"]", "from = []", 1);
    let error = compile(&[empty.as_str()], "synthetic:faithful").unwrap_err();
    let message = "creature_upgrade needs 1..=8 creatures to upgrade from";
    assert!(error.to_string().contains(message), "{error}");
    let skill = "[pack]\nid = \"x\"\nversion = \"1\"\ndepends = [\"synthetic\"]\n\
         [[secondary_skill]]\nid = \"s\"\nbasic = [{ kind = \"creature_upgrade\", \
         from = [\"synthetic:brute\"], to = \"synthetic:drake\" }]\n";
    let error = compile(&[skill, SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
    let message = "specialty effects are allowed in a hero's specialty only";
    assert!(error.to_string().contains(message), "{error}");
}

/// E08 T81b (pack format v50): the day's income and spell points from the gap-fill in every
/// expansion (ADR-0013 points 3 and 16; GAM-RES-004, -005, HER-MAN-002).
#[test]
fn the_harvested_income_and_mana() {
    let all = [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ];
    for (i, packs) in all.into_iter().enumerate() {
        let r = compile(packs, "base:faithful").unwrap();
        let resource = |key: &str| {
            let at = r.resources().iter().position(|x| x.key.as_str() == key);
            ResourceId::from_index(at.unwrap()).unwrap()
        };
        let daily = |key: &str, amount| HeroEffect::DailyResource {
            resource: resource(key),
            amount,
        };
        let params = r.hero_params().unwrap();
        assert_eq!(
            (params.base_mana_regain, params.regain_specialist_bonus),
            (1, 1)
        );
        let levels = |key: &str| {
            r.skill(r.skill_by_key(key).unwrap())
                .unwrap()
                .levels
                .clone()
        };
        assert_eq!(
            levels("base:estates"),
            [125, 250, 500].map(|amount| vec![daily("base:gold", amount)])
        );
        assert_eq!(
            levels("base:mysticism"),
            [2, 3, 4].map(|points| vec![HeroEffect::ManaRegain { points }])
        );
        let effects = |key: &str| {
            r.artifact(r.artifact_by_key(key).unwrap())
                .unwrap()
                .effects
                .clone()
        };
        for (key, effect) in [
            ("base:everflowing_crystal_cloak", daily("base:crystal", 1)),
            ("base:ring_of_infinite_gems", daily("base:gems", 1)),
            ("base:everpouring_vial_of_mercury", daily("base:mercury", 1)),
            ("base:inexhaustible_cart_of_ore", daily("base:ore", 1)),
            ("base:eversmoking_ring_of_sulfur", daily("base:sulfur", 1)),
            ("base:inexhaustible_cart_of_lumber", daily("base:wood", 1)),
            ("base:endless_sack_of_gold", daily("base:gold", 1000)),
            ("base:endless_bag_of_gold", daily("base:gold", 750)),
            ("base:endless_purse_of_gold", daily("base:gold", 500)),
            (
                "base:charm_of_mana",
                HeroEffect::ExtraManaRegain { points: 1 },
            ),
            (
                "base:talisman_of_mana",
                HeroEffect::ExtraManaRegain { points: 2 },
            ),
            (
                "base:mystic_orb_of_mana",
                HeroEffect::ExtraManaRegain { points: 3 },
            ),
        ] {
            assert_eq!(effects(key), [effect], "{key}");
        }
        // The thirteen resource and gold specialists (the wiki's Hero specialty page).
        let mut specialists = std::vec![
            ("base:caitlin", "base:gold", 350),
            ("base:jenova", "base:gold", 350),
            ("base:rissa", "base:mercury", 1),
            ("base:aine", "base:gold", 350),
            ("base:octavia", "base:gold", 350),
            ("base:calid", "base:sulfur", 1),
            ("base:clavius", "base:gold", 350),
            ("base:nagash", "base:gold", 350),
            ("base:damacon", "base:gold", 350),
            ("base:sephinroth", "base:crystal", 1),
            ("base:saurug", "base:gems", 1),
        ];
        if i < 2 {
            specialists.extend([
                ("ab:gelare", "base:gold", 350),
                ("ab:grindan", "base:gold", 350),
            ]);
        }
        for (hero, key, amount) in specialists {
            let t = r.hero_type(r.hero_type_by_key(hero).unwrap()).unwrap();
            assert_eq!(t.specialty, [daily(key, amount)], "{hero}");
        }
        let incomes = r
            .hero_types()
            .iter()
            .filter(|t| matches!(t.specialty[..], [HeroEffect::DailyResource { .. }]))
            .count();
        assert_eq!(incomes, if i < 2 { 13 } else { 11 });
        // The Crystal Dragons' crystal, an ability outside battle (`ab`).
        if i < 2 {
            let dragon = r
                .creature_info(r.creature_by_key("ab:crystal_dragon").unwrap())
                .unwrap();
            assert_eq!(
                dragon.abilities,
                [CreatureAbility::WeeklyResource {
                    resource: resource("base:crystal"),
                    amount: 3
                }]
            );
        }
        if i == 0 {
            // SoD's combinations: the Cornucopia's own 4 (its parts' 1 each count through it),
            // the Wizard's Well's full mana.
            assert_eq!(
                effects("sod:cornucopia"),
                ["base:mercury", "base:sulfur", "base:crystal", "base:gems"].map(|k| daily(k, 4))
            );
            assert_eq!(effects("sod:wizards_well"), [HeroEffect::FullMana]);
        }
    }
}

#[test]
fn the_mana_ceiling_parses_and_is_required() {
    // E08 T59 (pack format v48): the most spell points a reward record leaves a hero.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let params = "[hero_params]\nprimary_min = [0, 0, 1, 1]\nprimary_max = 99\nbackpack = 64\n\
                  learn_level = 2\nexperience = [0, 10]\nmax_level = 1\nwisdom = \"s\"\n\
                  schools = []\n";
    let regain = "base_mana_regain = 1\nregain_specialist_bonus = 1\n";
    let pack = parse_pack(&format!("{manifest}{params}{regain}mana_ceiling = 999\n")).unwrap();
    assert_eq!(pack.hero_params.map(|p| p.mana_ceiling), Some(999));
    // Without it, or above a spell point's range, the parameters do not parse.
    for tail in ["", "mana_ceiling = 65536\n"] {
        assert!(matches!(
            parse_pack(&format!("{manifest}{params}{regain}{tail}")),
            Err(PackError::Syntax(_))
        ));
    }
    // The harvested base pack holds the original's 999.
    let base = compile(&[BASE_CORE], "base:faithful").unwrap();
    assert_eq!(base.hero_params().map(|p| p.mana_ceiling), Some(999));
}

#[test]
fn the_regain_parameters_parse_and_are_required() {
    // E08 T81b (pack format v50): the day's base regain and the specialists' bonus (HER-MAN-002).
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let params = "[hero_params]\nprimary_min = [0, 0, 1, 1]\nprimary_max = 99\nbackpack = 64\n\
                  learn_level = 2\nexperience = [0, 10]\nmax_level = 1\nwisdom = \"s\"\n\
                  schools = []\nmana_ceiling = 999\n";
    let pack = parse_pack(&format!(
        "{manifest}{params}base_mana_regain = 2\nregain_specialist_bonus = 3\n"
    ))
    .unwrap();
    assert_eq!(
        pack.hero_params
            .map(|p| (p.base_mana_regain, p.regain_specialist_bonus)),
        Some((2, 3))
    );
    for tail in [
        "base_mana_regain = 1\n",
        "regain_specialist_bonus = 1\n",
        "base_mana_regain = -1\nregain_specialist_bonus = 1\n",
    ] {
        assert!(
            matches!(
                parse_pack(&format!("{manifest}{params}{tail}")),
                Err(PackError::Syntax(_))
            ),
            "{tail}"
        );
    }
}

#[test]
fn the_income_and_mana_kinds_parse() {
    // E08 T81b (pack format v50, increment 9): a daily income, the day's regain, the extra
    // regain, full mana (ADR-0013 points 3 and 16).
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[secondary_skill]]\nid = \"s\"\n\
         basic = [{{ kind = \"mana_regain\", points = 2 }}, \
         {{ kind = \"daily_resource\", resource = \"gold\", amount = 125 }}]\n\
         [[artifact]]\nid = \"a\"\nname = \"A\"\nclass = \"relic\"\n\
         effects = [{{ kind = \"daily_resource\", resource = \"y:gems\", amount = 4 }}, \
         {{ kind = \"extra_mana_regain\", points = 3 }}, {{ kind = \"full_mana\" }}]\n"
    ))
    .unwrap();
    let k = |s: &str| ContentKey::parse(s).unwrap();
    assert_eq!(
        pack.skills[0].levels[0],
        [
            HeroEffect::ManaRegain { points: 2 },
            HeroEffect::DailyResource {
                resource: k("x:gold"),
                amount: 125
            }
        ]
    );
    assert_eq!(
        pack.artifacts[0].effects,
        [
            HeroEffect::DailyResource {
                resource: k("y:gems"),
                amount: 4
            },
            HeroEffect::ExtraManaRegain { points: 3 },
            HeroEffect::FullMana
        ]
    );
    // An unknown or missing field is a syntax error, also on the kind without parameters.
    for effect in [
        "kind = \"daily_resource\", resource = \"gold\"",
        "kind = \"daily_resource\", amount = 1",
        "kind = \"mana_regain\", points = 2, bp = 3",
        "kind = \"full_mana\", points = 1",
    ] {
        let unknown =
            format!("{manifest}[[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n");
        assert!(
            matches!(parse_pack(&unknown), Err(PackError::Syntax(_))),
            "{effect}"
        );
    }
    for (effect, message) in [
        (
            "kind = \"daily_resource\", resource = \"synthetic:coin\", amount = 0",
            "daily_resource amount must be 1..=2147483647",
        ),
        (
            "kind = \"daily_resource\", resource = \"synthetic:mud\", amount = 1",
            "synthetic:mud",
        ),
        (
            "kind = \"mana_regain\", points = 0",
            "mana_regain and extra_mana_regain points must be 1..=999",
        ),
        (
            "kind = \"extra_mana_regain\", points = 1000",
            "mana_regain and extra_mana_regain points must be 1..=999",
        ),
    ] {
        let bad = format!(
            "[pack]\nid = \"x\"\nversion = \"1\"\ndepends = [\"synthetic\"]\n\
             [[secondary_skill]]\nid = \"s\"\nbasic = [{{ {effect} }}]\n"
        );
        let error = compile(&[bad.as_str(), SYNTHETIC_CORE], "synthetic:faithful").unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn the_creature_abilities_parse() {
    // E08 T81b (pack format v50, increment 9): a creature's abilities outside battle, in its
    // definition and an override (ADR-0015 amendment R01 point 1, GAM-RES-005).
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let pack = parse_pack(&format!(
        "{manifest}[[creature]]\nid = \"c\"\nspeed = 5\n\
         abilities_outside_battle = [{{ kind = \"weekly_resource\", resource = \"crystal\", amount = 3 }}]\n\
         [[creature_override]]\ntarget = \"y:d\"\nabilities_outside_battle = []\n"
    ))
    .unwrap();
    assert_eq!(
        pack.creatures[0].info.abilities,
        [CreatureAbility::WeeklyResource {
            resource: ContentKey::parse("x:crystal").unwrap(),
            amount: 3
        }]
    );
    assert_eq!(pack.creature_overrides[0].patch.abilities, Some(vec![]));
    for ability in [
        "kind = \"weekly_resource\", resource = \"crystal\"",
        "kind = \"weekly_resource\", resource = \"crystal\", amount = 3, bp = 1",
        "kind = \"daily_resource\", resource = \"crystal\", amount = 3",
    ] {
        let bad = format!(
            "{manifest}[[creature]]\nid = \"c\"\nspeed = 5\nabilities_outside_battle = [{{ {ability} }}]\n"
        );
        assert!(
            matches!(parse_pack(&bad), Err(PackError::Syntax(_))),
            "{ability}"
        );
    }
    let bad = format!(
        "{manifest}[[creature]]\nid = \"c\"\nspeed = 5\n\
         abilities_outside_battle = [{{ kind = \"weekly_resource\", resource = \"a:b:c\", amount = 3 }}]\n"
    );
    assert!(parse_pack(&bad).is_err());
    let bad = format!(
        "{manifest}[[creature_override]]\ntarget = \"y:d\"\n\
         abilities_outside_battle = [{{ kind = \"weekly_resource\", resource = \"a:b:c\", amount = 3 }}]\n"
    );
    assert!(parse_pack(&bad).is_err());
    // The synthetic expansion's Lurker carries one (the every-kind check).
    let r = compile(&[SYNTHETIC_EXT_CORE, SYNTHETIC_CORE], "synthetic:faithful").unwrap();
    let lurker = r
        .creature_info(r.creature_by_key("synthetic-ext:lurker").unwrap())
        .unwrap();
    let kinds: Vec<&str> = lurker.abilities.iter().map(CreatureAbility::name).collect();
    assert_eq!(kinds, CreatureAbility::<u8>::NAMES);
}

#[test]
fn the_harvested_flags_of_increment_7() {
    // E08 T59: A-21's and A-25's flags (`ADV-QUIRK-21`, `-22`), on in `faithful` and off in
    // `strict-fixed` with every expansion.
    use h3_content::{FULL_BACKPACK_REFUSES, ROE_WITCH_HUT_MASK};
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(
                [ROE_WITCH_HUT_MASK, FULL_BACKPACK_REFUSES].map(|f| q.is_enabled(f)),
                [on; 2],
                "{profile}"
            );
        }
    }
}

#[test]
fn the_harvested_flags_of_e09_increment_3() {
    // E09 T24: T-13's and T-12's flags (`TWN-QUIRK-10`, `-9`), on in `faithful` and off in
    // `strict-fixed` with every expansion.
    use h3_content::{CREATURE_MONTH_EXACT, NEUTRAL_PLAGUE_FULL_GROWTH};
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(
                [CREATURE_MONTH_EXACT, NEUTRAL_PLAGUE_FULL_GROWTH].map(|f| q.is_enabled(f)),
                [on; 2],
                "{profile}"
            );
        }
    }
}

#[test]
fn the_harvested_flags_of_e09_increment_4() {
    // E09 T35b: T-16's and T-17's flags (`TWN-QUIRK-12`, `-13`), on in `faithful` and off in
    // `strict-fixed` with every expansion.
    use h3_content::{GUILD_ARTIFACTS_BY_BACKPACKS, LEAVE_POINTS_OVER_CLEARED_ARMY};
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(
                [LEAVE_POINTS_OVER_CLEARED_ARMY, GUILD_ARTIFACTS_BY_BACKPACKS]
                    .map(|f| q.is_enabled(f)),
                [on; 2],
                "{profile}"
            );
        }
    }
}

#[test]
fn the_harvested_flag_of_e09_increment_5() {
    // E09 T45: T-18's flag (`TWN-QUIRK-14`), on in `faithful` and off in `strict-fixed` with
    // every expansion.
    use h3_content::AURORA_IGNORES_MAP_BANS;
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(q.is_enabled(AURORA_IGNORES_MAP_BANS), on, "{profile}");
        }
    }
}

#[test]
fn the_harvested_flags_of_e09_increment_6() {
    // E09 T55b: T-28's and T-23's flags (`TWN-QUIRK-15`, `-16`), on in `faithful` and off in
    // `strict-fixed` with every expansion.
    use h3_content::{UNIVERSITY_IGNORES_MAP_BANS, VISITOR_ONLY_TRADES};
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(q.is_enabled(VISITOR_ONLY_TRADES), on, "{profile}");
            assert_eq!(q.is_enabled(UNIVERSITY_IGNORES_MAP_BANS), on, "{profile}");
        }
    }
}

#[test]
fn the_harvested_flag_of_e09_increment_7() {
    // E09 T65: T-30's flag (`TWN-QUIRK-24`, batch TWN-7's TWN-7-6), on in `faithful` and off in
    // `strict-fixed` with every expansion.
    use h3_content::LIGHTHOUSE_EVERY_OWNER;
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(q.is_enabled(LIGHTHOUSE_EVERY_OWNER), on, "{profile}");
        }
    }
}

#[test]
fn the_harvested_flags_of_e09_increment_8() {
    // E09 T76: T-35's flag (`TWN-QUIRK-29`, batch TWN-8's TWN-8-4), on in `faithful` and off in
    // `strict-fixed` with every expansion; the Grail (HER-ART-004) the base pack's artifact 2,
    // the one `grail` artifact of every closure.
    use h3_content::CASTLE_GATE_ANY_VISITOR;
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let r = compile(packs, profile).unwrap();
            assert_eq!(
                r.quirks().is_enabled(CASTLE_GATE_ANY_VISITOR),
                on,
                "{profile}"
            );
            let grail = r.grail_artifact().unwrap();
            assert_eq!(grail.index(), 2);
            assert_eq!(r.artifact_by_key("base:the_grail"), Some(grail));
        }
    }
}

#[test]
fn the_hero_override_skills_parse() {
    // E12 T4c (pack format v55): a hero override's starting skills, the whole list, with its
    // gate; its keys are checked as a hero's.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let o = "[[hero_override]]\ntarget = \"base:h\"\nfixes = \"quirk.content.q\"\n";
    let pack = parse_pack(&format!(
        "{manifest}{o}skills = [{{ skill = \"w\", level = 1 }}, {{ skill = \"base:b\", level = 1 }}]\n"
    ))
    .unwrap();
    let patch = &pack.hero_overrides[0].patch;
    assert_eq!(patch.specialty, None);
    assert_eq!(
        patch
            .skills
            .as_ref()
            .unwrap()
            .iter()
            .map(|(k, l)| (k.as_str(), *l))
            .collect::<Vec<_>>(),
        [("x:w", 1), ("base:b", 1)]
    );
    // Without `skills` the patch keeps the hero's; a bad key or field is refused.
    let pack = parse_pack(&format!("{manifest}{o}")).unwrap();
    assert_eq!(pack.hero_overrides[0].patch.skills, None);
    assert!(matches!(
        parse_pack(&format!(
            "{manifest}{o}skills = [{{ skill = \"W\", level = 1 }}]\n"
        )),
        Err(PackError::Key(_))
    ));
    assert!(matches!(
        parse_pack(&format!("{manifest}{o}skills = [{{ skill = \"w\" }}]\n")),
        Err(PackError::Syntax(_))
    ));
}

#[test]
fn ulands_wisdom_is_fixed_in_strict_fixed() {
    // ADV-QUIRK-76 (E12 T4c): the data quirk's flag, on in `faithful` and off in `strict-fixed`
    // with every expansion; the base pack keeps the executable's Advanced Wisdom and its gated
    // override gives Basic where the flag is off.
    use h3_content::ULAND_ADVANCED_WISDOM;
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on, wisdom) in [("base:faithful", true, 2), ("base:strict-fixed", false, 1)] {
            let r = compile(packs, profile).unwrap();
            assert_eq!(
                r.quirks().is_enabled(ULAND_ADVANCED_WISDOM),
                on,
                "{profile}"
            );
            let skill = |k: &str| r.skill_by_key(k).unwrap();
            let uland = r.hero_type_by_key("base:uland").unwrap();
            assert_eq!(
                r.hero_type(uland).unwrap().skills,
                [
                    (skill("base:wisdom"), wisdom),
                    (skill("base:ballistics"), 1)
                ],
                "{profile}"
            );
        }
    }
}

#[test]
fn her_art_008_the_sod_combinations_cost_their_parts_sum() {
    // covers: HER-ART-008
    // E09 T55b (HER-ART-008; survey `E09-trades.md` §3.4): the twelve combinations name no cost in
    // the SoD pack and cost the sum of their parts' (gold only), as the original fills them at
    // start-up (a pack's own cost is kept: `h3-content`'s artifact tests).
    let r = compile(&[SOD_CORE, AB_CORE, BASE_CORE], "base:faithful").unwrap();
    let sums: Vec<(&str, u32)> = r
        .artifacts()
        .iter()
        .filter(|a| a.is_combination())
        .map(|a| {
            assert_eq!(a.cost.len(), 1, "{}", a.key.as_str());
            let resource = &r.resources()[a.cost[0].0.index()];
            assert_eq!(resource.key.as_str(), "base:gold", "{}", a.key.as_str());
            let parts: u32 = a
                .parts
                .iter()
                .map(|&p| r.artifact(p).unwrap().cost.iter().map(|c| c.1).sum::<u32>())
                .sum();
            assert_eq!(a.cost[0].1, parts, "{}", a.key.as_str());
            (a.name.as_str(), a.cost[0].1)
        })
        .collect();
    assert_eq!(
        sums,
        [
            ("Angelic Alliance", 84_000),
            ("Cloak of the Undead King", 12_000),
            ("Elixir of Life", 20_000),
            ("Armor of the Damned", 12_000),
            ("Statue of Legion", 25_000),
            ("Power of the Dragon Father", 42_000),
            ("Titan's Thunder", 40_000),
            ("Admiral's Hat", 25_000),
            ("Bow of the Sharpshooter", 12_000),
            ("Wizard's Well", 3_000),
            ("Ring of the Magi", 3_000),
            ("Cornucopia", 20_000),
        ]
    );
}

#[test]
fn the_harvested_flags_of_e08_increment_15() {
    // E08 T140: the six fix-optional flags of increment 15 (`ADV-QUIRK-15`, `-51` to `-55`; design
    // note `E08-design.md` §4), on in `faithful` and off in `strict-fixed` with every expansion.
    use h3_content::{
        DOOR_FAILURE_CHARGED, DOOR_READS_HIDDEN, FLIGHT_READS_HIDDEN, SCUTTLE_READS_HIDDEN,
        SPELL_RECAST_REFUSED, SUMMON_BOAT_BY_STEPS,
    };
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(
                [
                    FLIGHT_READS_HIDDEN,
                    DOOR_READS_HIDDEN,
                    SCUTTLE_READS_HIDDEN,
                    SUMMON_BOAT_BY_STEPS,
                    SPELL_RECAST_REFUSED,
                    DOOR_FAILURE_CHARGED,
                ]
                .map(|f| q.is_enabled(f)),
                [on; 6],
                "{profile}"
            );
        }
    }
}

#[test]
fn the_harvested_sirens_flag() {
    // E08 T115b: A-44's flag (`ADV-QUIRK-46`), on in `faithful` and off in `strict-fixed` with
    // every expansion.
    use h3_content::SIRENS_AGAIN_AFTER_BATTLE;
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let q = compile(packs, profile).unwrap().quirks();
            assert_eq!(q.is_enabled(SIRENS_AGAIN_AFTER_BATTLE), on, "{profile}");
        }
    }
}

#[test]
fn an_extension_s_overrides_of_heroes_classes_spells_and_artifacts_parse() {
    // E34 M2 T2d2 (pack format v57): each whole list or number by its field, the rest as it is;
    // a bad target, reference or field is refused.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let hero = "[[hero_override]]\ntarget = \"base:h\"\n";
    let class = "[[hero_class_override]]\ntarget = \"base:c\"\n";
    let spell = "[[spell_override]]\ntarget = \"base:s\"\n";
    let artifact = "[[artifact_override]]\ntarget = \"base:a\"\n";
    let pack = parse_pack(&format!(
        "{manifest}{hero}name = \"H\"\narmy = [{{ creature = \"newt\", count = [2, 3] }}]\n\
         {class}skill_weights = {{ \"base:luck\" = 3, runes = 2 }}\n\
         {spell}cost = [8, 6, 6, 6]\npower = 15\neffect = [1, 2, 3, 4]\n\
         {artifact}name = \"A\"\ncost = {{ \"base:gold\" = 7 }}\n\
         effects = [{{ kind = \"land_movement_points\", points = 400 }}]\n"
    ))
    .unwrap();
    let patch = &pack.hero_overrides[0].patch;
    assert_eq!(patch.name.as_deref(), Some("H"));
    let army = patch.army.as_ref().unwrap();
    assert_eq!(
        (army[0].creature.as_str(), army[0].count),
        ("x:newt", [2, 3])
    );
    let patch = &pack.hero_class_overrides[0].patch;
    assert_eq!(patch.offer_intervals, None);
    let weights: Vec<(&str, u8)> = (patch.skill_weights.as_ref().unwrap().iter())
        .map(|(k, w)| (k.as_str(), *w))
        .collect();
    assert_eq!(weights, [("base:luck", 3), ("x:runes", 2)]);
    let o = &pack.spell_overrides[0];
    assert_eq!(o.target.as_str(), "base:s");
    assert_eq!(
        (o.patch.cost, o.patch.power, o.patch.effect),
        (Some([8, 6, 6, 6]), Some(15), Some([1, 2, 3, 4]))
    );
    let o = &pack.artifact_overrides[0];
    assert_eq!(
        (o.target.as_str(), o.patch.name.as_deref()),
        ("base:a", Some("A"))
    );
    assert_eq!(o.patch.cost.as_ref().unwrap()[0].1, 7);
    assert_eq!(o.patch.effects.as_ref().unwrap().len(), 1);
    // Without a field the patch keeps the entity's.
    let pack = parse_pack(&format!("{manifest}{hero}{class}{spell}{artifact}")).unwrap();
    assert_eq!(pack.hero_overrides[0].patch, HeroPatch::default());
    assert_eq!(
        pack.hero_class_overrides[0].patch,
        HeroClassPatch::default()
    );
    assert_eq!(pack.spell_overrides[0].patch, SpellPatch::default());
    assert_eq!(pack.artifact_overrides[0].patch, ArtifactPatch::default());
    for bad in [
        format!("{hero}army = [{{ creature = \"N\", count = [1, 1] }}]\n"),
        format!("{class}skill_weights = {{ W = 1 }}\n"),
        format!("{artifact}cost = {{ G = 1 }}\n"),
        "[[spell_override]]\ntarget = \"s\"\n".to_owned(),
        "[[artifact_override]]\ntarget = \"a\"\n".to_owned(),
        format!(
            "{artifact}effects = [{{ kind = \"creature_stat\", stat = \"speed\", amount = 1, creatures = {{ creature = \"N\" }} }}]\n"
        ),
    ] {
        let parsed = parse_pack(&(manifest.to_owned() + &bad));
        assert!(
            matches!(parsed, Err(PackError::Key(_))),
            "{bad}: {parsed:?}"
        );
    }
    for bad in [
        format!("{spell}level = 2\n"),
        format!("{artifact}slot = \"s\"\n"),
    ] {
        let parsed = parse_pack(&(manifest.to_owned() + &bad));
        assert!(matches!(parsed, Err(PackError::Syntax(_))), "{bad}");
    }
}

#[test]
fn the_level_data_and_class_overrides_parse() {
    // E08 T26b (pack format v44): the experience of the first levels, the highest level, the
    // skills offered when due, the class's intervals and a gated class override.
    let manifest = "[pack]\nid = \"x\"\nversion = \"1\"\n";
    let class = "[[hero_class]]\nid = \"c\"\nfaction = \"f\"\nprimary = [1, 1, 1, 1]\n\
                 primary_gain = [[25, 25, 25, 25], [25, 25, 25, 25]]\n";
    let params = "[hero_params]\nprimary_min = [0, 0, 1, 1]\nprimary_max = 99\nbackpack = 64\n\
                  learn_level = 2\nexperience = [0, 1000, 2000]\nmax_level = 74\n\
                  mana_ceiling = 999\nbase_mana_regain = 1\nregain_specialist_bonus = 1\n";
    let pack = parse_pack(&format!(
        "{manifest}{params}wisdom = \"w\"\nschools = [\"base:fire\", \"air\"]\n\
         {class}offer_intervals = [6, 4]\n\
         [[hero_class_override]]\ntarget = \"x:c\"\nfixes = \"quirk.content.q\"\n\
         offer_intervals = [3, 3]\n"
    ))
    .unwrap();
    let p = pack.hero_params.as_ref().unwrap();
    assert_eq!(
        (p.experience.as_slice(), p.max_level),
        (&[0, 1000, 2000][..], 74)
    );
    assert_eq!(p.wisdom.as_str(), "x:w");
    assert_eq!(
        p.schools.iter().map(ContentKey::as_str).collect::<Vec<_>>(),
        ["base:fire", "x:air"]
    );
    assert_eq!(pack.hero_classes[0].offer_intervals, [6, 4]);
    let o = &pack.hero_class_overrides[0];
    assert_eq!(
        (o.target.as_str(), o.fixes.as_deref()),
        ("x:c", Some("quirk.content.q"))
    );
    assert_eq!(o.patch.offer_intervals, Some([3, 3]));
    // A class needs its intervals; the parameters need the level data; keys are checked.
    let syntax = |text: &str| matches!(parse_pack(text), Err(PackError::Syntax(_)));
    assert!(syntax(&format!("{manifest}{class}")));
    assert!(syntax(&format!("{manifest}{params}wisdom = \"w\"\n")));
    let key = |text: &str| matches!(parse_pack(text), Err(PackError::Key(_)));
    assert!(key(&format!(
        "{manifest}{params}wisdom = \"W\"\nschools = []\n"
    )));
    assert!(key(&format!(
        "{manifest}{params}wisdom = \"w\"\nschools = [\"A\"]\n"
    )));
    assert!(key(&format!(
        "{manifest}[[hero_class_override]]\ntarget = \"c\"\noffer_intervals = [3, 3]\n"
    )));
}

/// E08 T26b: the harvested packs' level data (HER-EXP-002, HER-LVL-004) and the Elementalist's
/// intervals, the executable's in `faithful` and the magic classes' in `strict-fixed`
/// (ADV-QUIRK-10), with and without SoD.
#[test]
fn the_harvested_movement_and_scouting_effects() {
    // E08 T35b (pack format v46): the three skills' and six artifacts' effects from the gap-fill,
    // and the flags of increment 5, on in `faithful` and off in `strict-fixed` (the third, flag
    // 30, retired in E08 T41: ADV-Q22).
    use h3_content::{DROP_IGNORES_ARTIFACTS, RADIUS_WAITS_FOR_A_STEP};
    for packs in [
        &[SOD_CORE, AB_CORE, BASE_CORE][..],
        &[AB_CORE, BASE_CORE],
        &[BASE_CORE],
    ] {
        for (profile, on) in [("base:faithful", true), ("base:strict-fixed", false)] {
            let r = compile(packs, profile).unwrap();
            let skill = |k: &str| {
                let levels = &r.skill(r.skill_by_key(k).unwrap()).unwrap().levels;
                levels.clone().map(|l| l.into_iter().next().unwrap())
            };
            assert_eq!(
                skill("base:pathfinding"),
                [1, 2, 3].map(|level| HeroEffect::Pathfinding { level })
            );
            assert_eq!(
                skill("base:logistics"),
                [1000, 2000, 3000].map(|bp| HeroEffect::LandMovement { bp })
            );
            assert_eq!(
                skill("base:scouting"),
                [1, 2, 3].map(|tiles| HeroEffect::ScoutingRadius { tiles })
            );
            let artifact = |k: &str| {
                r.artifact(r.artifact_by_key(k).unwrap())
                    .unwrap()
                    .effects
                    .clone()
            };
            assert_eq!(
                [
                    "base:boots_of_speed",
                    "base:equestrians_gloves",
                    "base:angel_wings",
                    "base:boots_of_levitation",
                    "base:speculum",
                    "base:spyglass"
                ]
                .map(artifact),
                [
                    vec![HeroEffect::LandMovementPoints { points: 600 }],
                    vec![HeroEffect::LandMovementPoints { points: 300 }],
                    vec![HeroEffect::Flying { level: 3 }],
                    vec![HeroEffect::WaterWalking { level: 3 }],
                    vec![HeroEffect::ScoutingRadius { tiles: 1 }],
                    vec![HeroEffect::ScoutingRadius { tiles: 1 }],
                ]
            );
            let q = r.quirks();
            assert_eq!(
                [DROP_IGNORES_ARTIFACTS, RADIUS_WAITS_FOR_A_STEP].map(|f| q.is_enabled(f)),
                [on; 2],
                "{profile}"
            );
        }
    }
}

#[test]
fn the_harvested_level_data_and_the_elementalists_intervals() {
    for packs in [&[SOD_CORE, AB_CORE, BASE_CORE][..], &[AB_CORE, BASE_CORE]] {
        for (profile, elementalist) in [("base:faithful", [6, 4]), ("base:strict-fixed", [3, 3])] {
            let r = compile(packs, profile).unwrap();
            let p = r.hero_params().unwrap();
            assert_eq!((p.max_level, p.experience.len()), (74, 75));
            assert_eq!(
                [
                    p.experience[1],
                    p.experience[11],
                    p.experience[12],
                    p.experience[74]
                ],
                [1000, 20_600, 24_320, 1_810_034_207]
            );
            let skill = |k: &str| r.skill_by_key(k).unwrap();
            assert_eq!(p.wisdom, skill("base:wisdom"));
            assert_eq!(
                p.schools,
                [
                    "base:fire_magic",
                    "base:air_magic",
                    "base:water_magic",
                    "base:earth_magic"
                ]
                .map(skill)
            );
            let intervals = |k: &str| {
                r.hero_classes()
                    .iter()
                    .find(|c| c.key.as_str() == k)
                    .unwrap()
                    .offer_intervals
            };
            assert_eq!(
                [
                    "base:knight",
                    "base:cleric",
                    "base:witch",
                    "ab:planeswalker",
                    "ab:elementalist"
                ]
                .map(intervals),
                [[6, 4], [3, 3], [3, 3], [6, 4], elementalist],
                "{profile}"
            );
            let short = r
                .hero_classes()
                .iter()
                .filter(|c| c.offer_intervals == [3, 3])
                .count();
            assert_eq!(short, if elementalist == [3, 3] { 9 } else { 8 });
        }
    }
}

// ---- Game options (`options.toml`, E18 T4) on synthetic inline packs ----

/// The design note's example (E18 design §5).
const OPTIONS: &str = r#"
[[option]]
name = "stack_experience"
kind = "bool"
default = false
requires = [{ option = "option.base.commanders", is = true }]

[[option]]
name = "neutral_growth"
kind = "choice"
choices = ["none", "weekly", "daily"]
default = "weekly"
requires = [{ option = "option.base.guard", is = 100 }, { option = "option.base.pace", is = "fast" }]

[[option]]
name = "bank_guard_percent"
kind = "int"
min = 50
max = 200
default = 100
"#;

#[test]
fn options_files_parse() {
    let decls = parse_options(OPTIONS).unwrap();
    let req = |option: &str, is: OptionValue| OptionRequirement {
        option: option.into(),
        is,
    };
    assert_eq!(
        decls,
        [
            OptionDecl {
                name: "stack_experience".into(),
                kind: OptionKind::Bool,
                default: OptionValue::Bool(false),
                requires: vec![req("option.base.commanders", OptionValue::Bool(true))],
            },
            OptionDecl {
                name: "neutral_growth".into(),
                kind: OptionKind::Choice(vec!["none".into(), "weekly".into(), "daily".into()]),
                default: OptionValue::Choice("weekly".into()),
                requires: vec![
                    req("option.base.guard", OptionValue::Int(100)),
                    req("option.base.pace", OptionValue::Choice("fast".into())),
                ],
            },
            OptionDecl {
                name: "bank_guard_percent".into(),
                kind: OptionKind::Int { min: 50, max: 200 },
                default: OptionValue::Int(100),
                requires: vec![],
            },
        ]
    );
    assert_eq!(parse_options("").unwrap(), []);
}

#[test]
fn options_files_are_strict() {
    let syntax = |text: &str| matches!(parse_options(text), Err(PackError::Syntax(_)));
    for text in [
        // Unknown tables and fields, a kind's fields on another kind.
        "[pack]\nid = \"x\"\n",
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = true\nlabel = \"O\"\n",
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = true\nchoices = [\"a\"]\n",
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = true\nmin = 0\n",
        // Unknown kind, missing fields.
        "[[option]]\nname = \"o\"\nkind = \"float\"\ndefault = 1\n",
        "[[option]]\nname = \"o\"\nkind = \"choice\"\ndefault = \"a\"\n",
        "[[option]]\nname = \"o\"\nkind = \"int\"\nmin = 0\ndefault = 0\n",
        "[[option]]\nkind = \"bool\"\ndefault = true\n",
        // A default of another kind, bounds beyond `i32`, a float.
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = 1\n",
        "[[option]]\nname = \"o\"\nkind = \"int\"\nmin = 0\nmax = 3000000000\ndefault = 0\n",
        "[[option]]\nname = \"o\"\nkind = \"int\"\nmin = 0\nmax = 3\ndefault = 1.5\n",
        // Requirements: unknown fields, a float.
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = true\nrequires = [{ option = \"option.a.b\", is = true, not = 1 }]\n",
        "[[option]]\nname = \"o\"\nkind = \"bool\"\ndefault = true\nrequires = [{ option = \"option.a.b\", is = 1.5 }]\n",
    ] {
        assert!(syntax(text), "{text}");
    }
}

#[test]
fn options_compile_with_the_core_files() {
    let base = "[pack]\nid = \"base\"\nversion = \"1\"\n\n[[profile]]\nid = \"p\"\n";
    let ext = "[pack]\nid = \"ext-a\"\nversion = \"1\"\ndepends = [\"base\"]\n";
    let mut base_pack = parse_pack(base).unwrap();
    base_pack.options = parse_options(
        "[[option]]\nname = \"commanders\"\nkind = \"bool\"\ndefault = false\n\n\
         [[option]]\nname = \"guard\"\nkind = \"int\"\nmin = 50\nmax = 200\ndefault = 100\n\n\
         [[option]]\nname = \"pace\"\nkind = \"choice\"\nchoices = [\"slow\", \"fast\"]\n\
         default = \"slow\"\n",
    )
    .unwrap();
    let mut ext_pack = parse_pack(ext).unwrap();
    ext_pack.options = parse_options(OPTIONS).unwrap();
    let r = Ruleset::compile(&[ext_pack.clone(), base_pack.clone()], "base:p").unwrap();
    let keys: Vec<&str> = r.options().iter().map(|o| o.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "option.base.commanders",
            "option.base.guard",
            "option.base.pace",
            "option.ext-a.stack_experience",
            "option.ext-a.neutral_growth",
            "option.ext-a.bank_guard_percent",
        ]
    );
    let growth = r.option("option.ext-a.neutral_growth").unwrap();
    assert_eq!(r.option_value(growth), Some(1));
    assert!(r.options_differing().is_empty());
    // Declaring options changes the hash; the same packs without them keep the plain one.
    base_pack.options.clear();
    ext_pack.options.clear();
    let plain = Ruleset::compile(&[ext_pack.clone(), base_pack.clone()], "base:p").unwrap();
    assert_ne!(plain.content_hash(), r.content_hash());
    assert_eq!(
        plain.content_hash(),
        Ruleset::compile(
            &[parse_pack(ext).unwrap(), parse_pack(base).unwrap()],
            "base:p"
        )
        .unwrap()
        .content_hash()
    );
    // A requirement on an option no enabled pack declares.
    ext_pack.options = parse_options(OPTIONS).unwrap();
    assert_eq!(
        Ruleset::compile(&[ext_pack, base_pack], "base:p").map_err(PackError::from),
        Err(PackError::Compile(CompileError::UnknownReference {
            kind: "option",
            key: "option.base.commanders".into(),
        }))
    );
}

#[test]
fn the_switch_rows_parse_and_resolve() {
    // E18 T5 (ADR-0031 point 4): `[[switch]]` rows, with and without a toggle, on inline packs;
    // the toggle is a bool option of the pack's `options.toml`.
    let base = r#"
[pack]
id = "base"
version = "1"

[[profile]]
id = "faithful"

[[switch]]
switch = "battle.rule"
variant = "base"
"#;
    let ext = r#"
[pack]
id = "ext-a"
version = "1"
depends = ["base"]

[[switch]]
switch = "battle.rule"
variant = "hota"
toggle = "option.ext-a.rule"

[[switch]]
switch = "town.rule"
variant = "hota"
"#;
    let options = "[[option]]\nname = \"rule\"\nkind = \"bool\"\ndefault = true\n";
    let mut ext_pack = parse_pack(ext).unwrap();
    assert_eq!(
        ext_pack.switches,
        [
            SwitchDef {
                switch: "battle.rule".into(),
                variant: "hota".into(),
                toggle: Some("option.ext-a.rule".into()),
            },
            SwitchDef {
                switch: "town.rule".into(),
                variant: "hota".into(),
                toggle: None,
            },
        ]
    );
    assert!(parse_pack(SYNTHETIC_CORE).unwrap().switches.is_empty());
    // Without its options file the toggle names no option.
    assert_eq!(
        compile(&[ext, base], "base:faithful"),
        Err(PackError::Compile(CompileError::UnknownReference {
            kind: "option",
            key: "option.ext-a.rule".into(),
        }))
    );
    ext_pack.options = parse_options(options).unwrap();
    let packs = [ext_pack, parse_pack(base).unwrap()];
    let r = Ruleset::compile(&packs, "base:faithful").unwrap();
    assert_eq!(
        r.switches().rows().collect::<Vec<_>>(),
        [("battle.rule", "hota"), ("town.rule", "hota")]
    );
    let setup = h3_content::RulesetSetup::new("base:faithful")
        .with_options([("option.ext-a.rule", OptionValue::Bool(false))]);
    let off = Ruleset::compile_setup(&packs, &setup).unwrap();
    assert_eq!(
        off.switches().rows().collect::<Vec<_>>(),
        [("battle.rule", "base"), ("town.rule", "hota")]
    );
    assert_ne!(off.content_hash(), r.content_hash());
    // Unknown fields are refused; the names are the compiler's to check.
    let unknown = format!("{base}when = 1\n");
    assert!(matches!(parse_pack(&unknown), Err(PackError::Syntax(_))));
    let twice = format!("{base}\n[[switch]]\nswitch = \"battle.rule\"\nvariant = \"sod\"\n");
    assert!(matches!(
        compile(&[&twice], "base:faithful"),
        Err(PackError::Compile(CompileError::SwitchProvidedTwice { .. }))
    ));
}
