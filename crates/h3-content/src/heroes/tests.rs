extern crate std;

use std::vec;
use std::vec::Vec;

use super::*;
use crate::effect::{Affects, CreatureSelector, CreatureStat, HeroEffect, SpellGrant, SpellScope};
use crate::pack::{
    HeroClassDef, HeroParamsDef, HeroTypeDef, ProfileDef, SecondarySkillDef, SpellDef,
    SpellSchoolDef, StartingStackDef,
};
use crate::ruleset::ResourceId;
use crate::ruleset::Ruleset;
use crate::ruleset::tests::{creature, faction, key, manifest, resource};

fn school(k: &str) -> SpellSchoolDef {
    SpellSchoolDef {
        key: key(k),
        name: "S".into(),
        protection_rank: 0,
    }
}

fn spell(k: &str, schools: &[&str]) -> SpellDef {
    SpellDef {
        key: key(k),
        name: "Spell".into(),
        category: SpellCategory::Combat,
        level: 1,
        schools: schools.iter().map(|s| key(s)).collect(),
        cost: [5, 4, 4, 4],
        power: 10,
        effect: [10, 10, 20, 30],
        granted_by_name_only: false,
    }
}

fn skill(k: &str, levels: [Vec<HeroEffectDef>; 3]) -> SecondarySkillDef {
    SecondarySkillDef {
        key: key(k),
        name: "Skill".into(),
        levels,
    }
}

fn class(k: &str) -> HeroClassDef {
    HeroClassDef {
        key: key(k),
        name: "Class".into(),
        faction: key("t:town"),
        primary: [2, 2, 1, 1],
        primary_gain: [[35, 45, 10, 10], [30, 30, 20, 20]],
        skill_weights: vec![(key("t:archery"), 5), (key("t:tactics"), 3)],
        offer_intervals: [6, 4],
    }
}

fn hero(k: &str) -> HeroTypeDef {
    HeroTypeDef {
        key: key(k),
        name: "Hero".into(),
        class: key("t:knight"),
        skills: vec![(key("t:tactics"), 1), (key("t:archery"), 2)],
        spell_book: true,
        spells: vec![key("t:bolt")],
        army: vec![
            StartingStackDef {
                creature: key("t:peasant"),
                count: [10, 20],
            },
            StartingStackDef {
                creature: key("t:peasant"),
                count: [1, 1],
            },
        ],
        war_machines: vec![key("t:cart")],
        specialty: vec![HeroEffect::SkillSpecialty {
            skill: key("t:archery"),
            bp_per_level: 500,
        }],
    }
}

fn levels(effect: impl Fn(u16) -> HeroEffectDef) -> [Vec<HeroEffectDef>; 3] {
    [vec![effect(1000)], vec![effect(2500)], vec![effect(5000)]]
}

/// A pack with every hero-content kind: two schools, a hero spell and a creature ability, two
/// skills, a class and a hero, plus the creatures they refer to.
pub(crate) fn pack() -> ContentPack {
    let mut cart = creature("t:cart");
    cart.speed = 0;
    cart.info.flags = vec!["war_machine".into()];
    let mut peasant = creature("t:peasant");
    // A forward reference: `t:farmer` is defined after `t:peasant`.
    peasant.info.upgrades = vec![key("t:farmer")];
    let mut ability = spell("t:gaze", &[]);
    ability.category = SpellCategory::Ability;
    ability.level = 0;
    ContentPack {
        factions: vec![faction("t:town")],
        creatures: vec![peasant, creature("t:farmer"), cart],
        spell_schools: vec![school("t:air"), school("t:fire")],
        spells: vec![spell("t:bolt", &["t:air", "t:fire"]), ability],
        skills: vec![
            skill("t:archery", levels(|bp| HeroEffect::RangedDamage { bp })),
            skill(
                "t:tactics",
                [1, 2, 3].map(|level| vec![HeroEffect::Tactics { level }]),
            ),
        ],
        hero_classes: vec![class("t:knight")],
        heroes: vec![hero("t:orrin")],
        profiles: vec![ProfileDef {
            key: key("t:faithful"),
            quirks: vec![],
        }],
        ..ContentPack::new(manifest("t", &[]))
    }
}

/// A change to the test pack and the error it causes.
type Case = (fn(&mut ContentPack), CompileError);

fn compile(packs: &[ContentPack]) -> Result<Ruleset, CompileError> {
    Ruleset::compile(packs, "t:faithful")
}

fn fails(p: ContentPack) -> CompileError {
    compile(&[p]).unwrap_err()
}

fn invalid(kind: &'static str, k: &str, reason: &'static str) -> CompileError {
    CompileError::InvalidContent {
        kind,
        key: k.into(),
        reason,
    }
}

#[test]
fn names_round_trip() {
    for c in SpellCategory::ALL {
        assert_eq!(SpellCategory::from_name(c.name()), Some(c));
    }
    assert_eq!(SpellCategory::from_name("hero"), None);
}

#[test]
fn compiles_every_kind_with_resolved_references() {
    let r = compile(&[pack()]).unwrap();
    assert_eq!(r.spell_schools().len(), 2);
    assert_eq!(r.spell_schools()[1].key.as_str(), "t:fire");

    let bolt = r.spell_by_key("t:bolt").unwrap();
    let s = r.spell(bolt).unwrap();
    assert_eq!(s.schools.len(), 2);
    assert_eq!(
        (s.cost, s.power, s.effect),
        ([5, 4, 4, 4], 10, [10, 10, 20, 30])
    );
    assert_eq!(r.spells().len(), 2);

    let archery = r.skill_by_key("t:archery").unwrap();
    let a = r.skill(archery).unwrap();
    assert_eq!(a.effects(2), &[HeroEffect::RangedDamage { bp: 2500 }]);
    assert!(a.effects(0).is_empty() && a.effects(4).is_empty());
    assert_eq!(r.skills().len(), 2);

    let class = r.hero_class(Handle::from_raw(0)).unwrap();
    assert_eq!(r.hero_classes().len(), 1);
    assert_eq!(class.skill_weights.len(), 2);
    assert_eq!(class.skill_weights[0], (archery, 5));

    let orrin = r.hero_type_by_key("t:orrin").unwrap();
    let h = r.hero_type(orrin).unwrap();
    assert_eq!(r.hero_types().len(), 1);
    assert_eq!(h.skills[1], (archery, 2));
    assert_eq!(h.spells, vec![bolt]);
    let peasant = r.creature_by_key("t:peasant").unwrap();
    assert_eq!(h.army[1].creature, peasant);
    assert_eq!(h.army[0].count, [10, 20]);
    assert_eq!(h.war_machines, vec![r.creature_by_key("t:cart").unwrap()]);
    assert_eq!(
        h.specialty,
        vec![HeroEffect::SkillSpecialty {
            skill: archery,
            bp_per_level: 500
        }]
    );
    assert_eq!(
        r.upgrades(peasant),
        &[r.creature_by_key("t:farmer").unwrap()]
    );
    assert!(r.upgrades(Handle::from_raw(99)).is_empty());
    assert!(r.hero_type(Handle::from_raw(9)).is_none());
}

#[test]
fn every_effect_kind_resolves_and_the_hash_sees_all_content() {
    let mut p = pack();
    p.skills.push(skill(
        "t:all",
        [
            vec![
                HeroEffect::Morale {
                    amount: 1,
                    affects: Affects::Own,
                },
                HeroEffect::Luck {
                    amount: -1,
                    affects: Affects::Enemy,
                },
                HeroEffect::MeleeDamage { bp: 1000 },
                HeroEffect::DamageReduction { bp: 500 },
                HeroEffect::SurrenderDiscount { bp: 2000 },
            ],
            vec![
                HeroEffect::Artillery {
                    level: 2,
                    shots: 2,
                    double_damage_chance_bp: 7500,
                },
                HeroEffect::FirstAid { heal_bp: 10_000 },
                HeroEffect::SchoolMastery {
                    school: key("t:fire"),
                    level: 2,
                },
                HeroEffect::SpellDamage {
                    scope: SpellScope::School(key("t:air")),
                    bp: 5000,
                },
                HeroEffect::SpellDamage {
                    scope: SpellScope::All,
                    bp: 500,
                },
                HeroEffect::SpellBook,
            ],
            vec![
                HeroEffect::CreatureStat {
                    creatures: CreatureSelector::All,
                    stat: CreatureStat::Speed,
                    amount: 2,
                },
                HeroEffect::CreatureStat {
                    creatures: CreatureSelector::Flag(CreatureFlag::Dragon),
                    stat: CreatureStat::Attack,
                    amount: 5,
                },
                // E04b T8a: spells given and a mastery raise (a scroll belongs to an artifact).
                HeroEffect::Spells {
                    grant: SpellGrant::School(key("t:air")),
                },
                HeroEffect::Spells {
                    grant: SpellGrant::Level(1),
                },
                HeroEffect::Spells {
                    grant: SpellGrant::Spell(key("t:bolt")),
                },
                HeroEffect::SpellMastery {
                    spell: key("t:bolt"),
                    level: 3,
                },
            ],
        ],
    ));
    p.heroes[0].specialty = vec![
        HeroEffect::CreatureSpecialty {
            creature: key("t:peasant"),
            bp_per_step: 500,
            speed: 1,
        },
        HeroEffect::SpellSpecialty {
            spell: key("t:bolt"),
            bp_per_level: 300,
        },
        HeroEffect::SpellDamage {
            scope: SpellScope::Spell(key("t:bolt")),
            bp: 5000,
        },
        HeroEffect::CreatureStat {
            creatures: CreatureSelector::Creature(key("t:farmer")),
            stat: CreatureStat::MaxDamage,
            amount: 10,
        },
    ];
    let base = compile(&[pack()]).unwrap().content_hash();
    let r = compile(&[p.clone()]).unwrap();
    assert_ne!(r.content_hash(), base);
    assert_eq!(r.skills()[2].effects(3).len(), 6);
    assert_eq!(r.hero_types()[0].specialty.len(), 4);
    let fire = r.spell_schools().len() - 1;
    assert_eq!(
        r.skills()[2].effects(2)[2],
        HeroEffect::SchoolMastery {
            school: Handle::from_raw(u16::try_from(fire).unwrap()),
            level: 2
        }
    );

    let air = Handle::from_raw(0);
    assert_eq!(
        r.skills()[2].effects(3)[2],
        HeroEffect::Spells {
            grant: SpellGrant::School(air)
        }
    );
    // A grant by school or level gives the ruleset's spells of that school or level that are
    // neither abilities nor granted by name only; a named grant gives its spell (HER-SPL-002).
    let (bolt, gaze) = (Handle::from_raw(0), Handle::from_raw(1));
    assert!(SpellGrant::School(air).gives(&r, bolt));
    assert!(SpellGrant::Level(1).gives(&r, bolt));
    assert!(!SpellGrant::Level(0).gives(&r, gaze));
    assert!(!SpellGrant::Level(2).gives(&r, bolt));
    assert!(SpellGrant::Spell(gaze).gives(&r, gaze));
    assert!(!SpellGrant::Spell(gaze).gives(&r, bolt));
    assert!(!SpellGrant::Spell(Handle::from_raw(9)).gives(&r, Handle::from_raw(9)));
    let mut named = pack();
    named.spells[0].granted_by_name_only = true;
    let n = compile(&[named]).unwrap();
    assert!(!SpellGrant::School(air).gives(&n, bolt));
    assert!(!SpellGrant::Level(1).gives(&n, bolt));
    assert!(SpellGrant::Spell(bolt).gives(&n, bolt));

    // Every kind of entry contributes to the hash.
    let changes: [fn(&mut ContentPack); 8] = [
        |p| p.spell_schools[0].name = "X".into(),
        |p| p.spells[0].effect[3] = 31,
        |p| p.spells[0].granted_by_name_only = true,
        |p| p.skills[0].levels[0] = vec![HeroEffect::RangedDamage { bp: 999 }],
        |p| p.hero_classes[0].skill_weights[0].1 = 6,
        |p| p.hero_classes[0].offer_intervals[1] = 3,
        |p| p.heroes[0].army[0].count = [10, 21],
        |p| p.creatures[0].info.upgrades.clear(),
    ];
    for change in changes {
        let mut q = pack();
        change(&mut q);
        assert_ne!(compile(&[q]).unwrap().content_hash(), base);
    }
}

#[test]
fn packs_refer_to_their_closure_only() {
    let mut ext = ContentPack::new(manifest("x", &["t"]));
    let mut h = hero("x:edric");
    h.class = key("t:knight");
    ext.heroes.push(h);
    ext.skills.push(skill(
        "x:luck",
        levels(|_| HeroEffect::Luck {
            amount: 1,
            affects: Affects::Own,
        }),
    ));
    let r = compile(&[pack(), ext.clone()]).unwrap();
    assert_eq!(r.hero_types().len(), 2);
    assert_eq!(r.skill_by_key("x:luck").unwrap().raw(), 2);

    // A pack that does not depend on `x` cannot use its content.
    let mut other = ContentPack::new(manifest("y", &["t"]));
    let mut h = hero("y:gem");
    h.skills = vec![(key("x:luck"), 1)];
    other.heroes.push(h);
    assert_eq!(
        compile(&[pack(), ext, other]).unwrap_err(),
        CompileError::ReferenceOutsideDependencies {
            key: "x:luck".into(),
            pack: "y".into()
        }
    );
}

/// Every reference site rejects unknown keys.
#[test]
fn unknown_references_are_rejected() {
    let unknown = |kind: &'static str, k: &str| CompileError::UnknownReference {
        kind,
        key: k.into(),
    };
    let cases: Vec<Case> = vec![
        (
            |p| p.creatures[0].info.upgrades = vec![key("t:nope")],
            unknown("creature", "t:nope"),
        ),
        (
            |p| p.spells[0].schools = vec![key("t:earth")],
            unknown("spell school", "t:earth"),
        ),
        (
            |p| p.skills[0].levels[0] = vec![creature_stat("t:nope")],
            unknown("creature", "t:nope"),
        ),
        (
            |p| p.skills[0].levels[1] = vec![creature_stat("t:nope")],
            unknown("creature", "t:nope"),
        ),
        (
            |p| p.skills[0].levels[2] = vec![creature_stat("t:nope")],
            unknown("creature", "t:nope"),
        ),
        (
            |p| p.hero_classes[0].faction = key("t:city"),
            unknown("faction", "t:city"),
        ),
        (
            |p| p.hero_classes[0].skill_weights[1].0 = key("t:magic"),
            unknown("secondary skill", "t:magic"),
        ),
        (
            |p| p.heroes[0].army[1].creature = key("t:imp"),
            unknown("creature", "t:imp"),
        ),
        (
            |p| p.heroes[0].spells = vec![key("t:nova")],
            unknown("spell", "t:nova"),
        ),
        (
            |p| p.heroes[0].war_machines = vec![key("t:tent")],
            unknown("creature", "t:tent"),
        ),
        (
            |p| p.heroes[0].class = key("t:wizard"),
            unknown("hero class", "t:wizard"),
        ),
        (
            |p| p.heroes[0].skills = vec![(key("t:magic"), 1)],
            unknown("secondary skill", "t:magic"),
        ),
        (
            |p| {
                p.heroes[0].specialty = vec![HeroEffect::SkillSpecialty {
                    skill: key("t:magic"),
                    bp_per_level: 1,
                }];
            },
            unknown("secondary skill", "t:magic"),
        ),
        (
            |p| {
                p.heroes[0].specialty = vec![HeroEffect::SpellSpecialty {
                    spell: key("t:nova"),
                    bp_per_level: 300,
                }];
            },
            unknown("spell", "t:nova"),
        ),
        (
            |p| {
                p.skills[0].levels[0] = vec![HeroEffect::SchoolMastery {
                    school: key("t:earth"),
                    level: 1,
                }];
            },
            unknown("spell school", "t:earth"),
        ),
        (
            |p| {
                p.skills[0].levels[0] = vec![HeroEffect::SpellDamage {
                    scope: SpellScope::School(key("t:earth")),
                    bp: 1,
                }];
            },
            unknown("spell school", "t:earth"),
        ),
        (
            |p| {
                p.skills[0].levels[0] = vec![HeroEffect::SpellDamage {
                    scope: SpellScope::Spell(key("t:nova")),
                    bp: 1,
                }];
            },
            unknown("spell", "t:nova"),
        ),
        (
            |p| {
                p.heroes[0].specialty = vec![HeroEffect::CreatureSpecialty {
                    creature: key("t:imp"),
                    bp_per_step: 1,
                    speed: 0,
                }];
            },
            unknown("creature", "t:imp"),
        ),
    ];
    for (change, err) in cases {
        let mut p = pack();
        change(&mut p);
        assert_eq!(fails(p), err);
    }
}

// covers: HER-ADV-010
/// E09 T92d: a `creature_upgrade` specialty resolves its creatures (an unknown one refused) and
/// upgrades its creatures and their direct upgrades into its target, never the target itself nor
/// another creature; another kind upgrades nothing.
#[test]
fn an_upgrade_specialty_names_its_creatures_and_target() {
    let upgrade = |from: &[&str], to: &str| HeroEffect::CreatureUpgrade {
        from: from.iter().map(|k| key(k)).collect(),
        to: key(to),
    };
    let mut p = pack();
    p.creatures.push(creature("t:elite"));
    p.heroes[0].specialty = vec![upgrade(&["t:peasant"], "t:elite")];
    let r = compile(&[p.clone()]).unwrap();
    let [peasant, farmer, cart, elite] =
        ["t:peasant", "t:farmer", "t:cart", "t:elite"].map(|k| r.creature_by_key(k).unwrap());
    let effect = &r.hero_types()[0].specialty[0];
    assert_eq!(
        *effect,
        HeroEffect::CreatureUpgrade {
            from: vec![peasant],
            to: elite
        }
    );
    let targets = [peasant, farmer, cart, elite].map(|c| effect.upgrade_target(&r, c));
    assert_eq!(targets, [Some(elite), Some(elite), None, None]);
    let other = HeroEffect::Tactics { level: 1 };
    assert_eq!(other.upgrade_target(&r, peasant), None);
    // Its creatures resolve as every reference does.
    for bad in [
        upgrade(&["t:imp"], "t:elite"),
        upgrade(&["t:peasant"], "t:imp"),
    ] {
        p.heroes[0].specialty = vec![bad];
        assert_eq!(
            fails(p.clone()),
            CompileError::UnknownReference {
                kind: "creature",
                key: "t:imp".into(),
            }
        );
    }
}

fn creature_stat(c: &str) -> HeroEffectDef {
    HeroEffect::CreatureStat {
        creatures: CreatureSelector::Creature(key(c)),
        stat: CreatureStat::Defense,
        amount: 1,
    }
}

#[test]
fn keys_are_unique_and_in_the_pack_namespace() {
    let outside = |k: &str| CompileError::KeyOutsidePack {
        key: k.into(),
        pack: "t".into(),
    };
    let cases: Vec<Case> = vec![
        (
            |p| p.spell_schools.push(school("o:water")),
            outside("o:water"),
        ),
        (
            |p| p.spells.push(spell("o:nova", &["t:air"])),
            outside("o:nova"),
        ),
        (
            |p| p.skills.push(skill("o:luck", Default::default())),
            outside("o:luck"),
        ),
        (
            |p| p.hero_classes.push(class("o:cleric")),
            outside("o:cleric"),
        ),
        (|p| p.heroes.push(hero("o:gem")), outside("o:gem")),
        (
            |p| p.heroes.push(hero("t:orrin")),
            CompileError::DuplicateKey("t:orrin".into()),
        ),
        (
            |p| p.spells[0].schools.push(key("t:air")),
            CompileError::DuplicateKey("t:air".into()),
        ),
        (
            |p| p.heroes[0].spells.push(key("t:bolt")),
            CompileError::DuplicateKey("t:bolt".into()),
        ),
        (
            |p| p.heroes[0].war_machines.push(key("t:cart")),
            CompileError::DuplicateKey("t:cart".into()),
        ),
        (
            |p| p.heroes[0].skills.push((key("t:tactics"), 3)),
            CompileError::DuplicateKey("t:tactics".into()),
        ),
    ];
    for (change, err) in cases {
        let mut p = pack();
        change(&mut p);
        assert_eq!(fails(p), err);
    }
}

#[test]
fn too_many_entries() {
    let mut p = pack();
    p.spell_schools = (0..=usize::from(u16::MAX) + 1)
        .map(|i| school(&std::format!("t:s{i}")))
        .collect();
    assert_eq!(fails(p), CompileError::TooManyEntries("spell school"));
}

#[test]
fn at_most_128_spells() {
    let mut p = pack();
    p.spells = (0..=MAX_SPELLS)
        .map(|i| spell(&std::format!("t:s{i}"), &["t:air"]))
        .collect();
    p.heroes[0].spells.clear();
    p.heroes[0].specialty.clear();
    assert_eq!(fails(p.clone()), CompileError::TooManyEntries("spell"));
    p.spells.pop();
    assert!(compile(&[p]).is_ok());
}

#[test]
fn at_most_four_spell_schools() {
    let mut p = pack();
    p.spell_schools = (0..5).map(|i| school(&std::format!("t:s{i}"))).collect();
    p.spells[0].schools = vec![key("t:s0")];
    assert_eq!(
        fails(p.clone()),
        CompileError::TooManyEntries("spell school")
    );
    p.spell_schools.pop();
    assert!(compile(&[p]).is_ok());
}

#[test]
fn invalid_entries_are_rejected() {
    let cases: Vec<Case> = vec![
        // The spell effects (E04b T8a): a scroll belongs to an artifact; a grant or a raise
        // names a hero spell, never a creature ability (on a skill, a specialty, an artifact).
        (
            |p| p.skills[0].levels[0] = vec![HeroEffect::Scroll],
            invalid(
                "secondary skill",
                "t:archery",
                "scroll is allowed on artifacts only",
            ),
        ),
        (
            |p| p.heroes[0].specialty = vec![HeroEffect::Scroll],
            invalid(
                "hero type",
                "t:orrin",
                "scroll is allowed on artifacts only",
            ),
        ),
        (
            |p| {
                p.skills[0].levels[0] = vec![HeroEffect::SpellMastery {
                    spell: key("t:gaze"),
                    level: 1,
                }];
            },
            invalid(
                "secondary skill",
                "t:archery",
                "spells and spell_mastery name hero spells, not creature abilities",
            ),
        ),
        (
            |p| {
                p.heroes[0].specialty = vec![HeroEffect::Spells {
                    grant: SpellGrant::Spell(key("t:gaze")),
                }];
            },
            invalid(
                "hero type",
                "t:orrin",
                "spells and spell_mastery name hero spells, not creature abilities",
            ),
        ),
        (
            |p| {
                p.artifact_slots.push(crate::pack::ArtifactSlotDef {
                    key: key("t:misc"),
                    name: "Misc".into(),
                    count: 1,
                    backpack: true,
                });
                p.artifacts.push(crate::pack::ArtifactDef {
                    key: key("t:wand"),
                    name: "Wand".into(),
                    class: crate::ArtifactClass::Treasure,
                    cost: vec![],
                    slot: Some(key("t:misc")),
                    war_machine: None,
                    needs_skill: None,
                    effects: vec![HeroEffect::Spells {
                        grant: SpellGrant::Spell(key("t:gaze")),
                    }],
                    parts: vec![],
                    grail: false,
                });
            },
            invalid(
                "artifact",
                "t:wand",
                "spells and spell_mastery name hero spells, not creature abilities",
            ),
        ),
        (
            |p| p.spells[0].level = 6,
            invalid(
                "spell",
                "t:bolt",
                "level must be 1..=5 (creature abilities: 0..=5)",
            ),
        ),
        (
            |p| p.spells[0].level = 0,
            invalid(
                "spell",
                "t:bolt",
                "level must be 1..=5 (creature abilities: 0..=5)",
            ),
        ),
        (
            |p| p.spells[0].schools.clear(),
            invalid(
                "spell",
                "t:bolt",
                "hero spells need a school, creature abilities have none",
            ),
        ),
        (
            |p| p.spells[1].schools = vec![key("t:air")],
            invalid(
                "spell",
                "t:gaze",
                "hero spells need a school, creature abilities have none",
            ),
        ),
        (
            |p| p.skills[1].levels[2] = vec![HeroEffect::Tactics { level: 4 }],
            invalid(
                "secondary skill",
                "t:tactics",
                "tactics level must be 1..=3",
            ),
        ),
        (
            |p| p.hero_classes[0].primary_gain[1][0] = 31,
            invalid(
                "hero class",
                "t:knight",
                "each primary_gain row must sum to 100",
            ),
        ),
        (
            |p| p.hero_classes[0].offer_intervals = [6, 0],
            invalid(
                "hero class",
                "t:knight",
                "offer_intervals must be at least 1",
            ),
        ),
        (
            |p| {
                p.heroes[0].skills = (0..9).map(|i| (key(&std::format!("t:s{i}")), 1)).collect();
                for i in 0..9 {
                    p.skills
                        .push(skill(&std::format!("t:s{i}"), Default::default()));
                }
            },
            invalid("hero type", "t:orrin", "at most 8 secondary skills"),
        ),
        (
            |p| p.heroes[0].skills[0].1 = 0,
            invalid("hero type", "t:orrin", "skill levels must be 1..=3"),
        ),
        (
            |p| p.heroes[0].spell_book = false,
            invalid("hero type", "t:orrin", "starting spells need a spell book"),
        ),
        (
            |p| p.heroes[0].army[1].count = [0, 0],
            invalid(
                "hero type",
                "t:orrin",
                "starting stacks need 1 <= low <= high",
            ),
        ),
        (
            |p| p.heroes[0].army[1].count = [5, 4],
            invalid(
                "hero type",
                "t:orrin",
                "starting stacks need 1 <= low <= high",
            ),
        ),
        (
            |p| p.heroes[0].army[1].creature = key("t:cart"),
            invalid(
                "hero type",
                "t:orrin",
                "war machines belong in war_machines, not in the army",
            ),
        ),
        (
            |p| p.heroes[0].war_machines = vec![key("t:farmer")],
            invalid(
                "hero type",
                "t:orrin",
                "war_machines must have flag war_machine",
            ),
        ),
        (
            |p| {
                p.heroes[0].specialty = vec![HeroEffect::SkillSpecialty {
                    skill: key("t:archery"),
                    bp_per_level: 0,
                }];
            },
            invalid(
                "hero type",
                "t:orrin",
                "skill_specialty bp_per_level must be at least 1",
            ),
        ),
        (
            |p| {
                p.skills[0].levels[0] = vec![HeroEffect::SpellSpecialty {
                    spell: key("t:bolt"),
                    bp_per_level: 300,
                }];
            },
            invalid(
                "secondary skill",
                "t:archery",
                "specialty effects are allowed in a hero's specialty only",
            ),
        ),
    ];
    for (change, err) in cases {
        let mut p = pack();
        change(&mut p);
        assert_eq!(fails(p), err);
    }
}

#[test]
fn upgrades_are_checked_and_overridable() {
    let creature_err = |reason| CompileError::InvalidCreature {
        key: "t:peasant".into(),
        reason,
    };
    let cases: Vec<Case> = vec![
        (
            |p| p.creatures[0].info.upgrades = vec![key("t:farmer"); 4],
            creature_err("at most 3 upgrades"),
        ),
        (
            |p| p.creatures[0].info.upgrades = vec![key("t:peasant")],
            creature_err("a creature cannot upgrade into itself"),
        ),
        (
            |p| p.creatures[0].info.upgrades = vec![key("t:farmer"), key("t:farmer")],
            creature_err("an upgrade is listed twice"),
        ),
    ];
    for (change, err) in cases {
        let mut p = pack();
        change(&mut p);
        assert_eq!(fails(p), err);
    }
    // An override replaces the list; unknown targets are errors.
    let mut ext = ContentPack::new(manifest("x", &["t"]));
    ext.creature_overrides.push(crate::CreatureOverride {
        fixes: None,
        target: key("t:farmer"),
        patch: crate::CreaturePatch {
            upgrades: Some(vec![key("t:peasant")]),
            ..Default::default()
        },
    });
    let r = compile(&[pack(), ext.clone()]).unwrap();
    let farmer = r.creature_by_key("t:farmer").unwrap();
    assert_eq!(
        r.upgrades(farmer),
        &[r.creature_by_key("t:peasant").unwrap()]
    );
    ext.creature_overrides[0].patch.upgrades = Some(vec![key("t:nope")]);
    assert_eq!(
        compile(&[pack(), ext]).unwrap_err(),
        CompileError::UnknownReference {
            kind: "creature",
            key: "t:nope".into()
        }
    );
}

#[test]
fn a_later_override_can_invalidate_a_hero() {
    // `t:cart` stops being a war machine: the hero's war machine is no longer valid.
    let mut ext = ContentPack::new(manifest("x", &["t"]));
    ext.creature_overrides.push(crate::CreatureOverride {
        fixes: None,
        target: key("t:cart"),
        patch: crate::CreaturePatch {
            flags: Some(vec![]),
            speed: Some(1),
            ..Default::default()
        },
    });
    assert_eq!(
        compile(&[pack(), ext]).unwrap_err(),
        invalid(
            "hero type",
            "t:orrin",
            "war_machines must have flag war_machine"
        )
    );
}

/// The original's experience of levels 1 to 12 (`experience_by_level` 0x679C88).
const EXPERIENCE: [u32; 12] = [
    0, 1000, 2000, 3200, 4600, 6200, 8000, 10000, 12200, 14700, 17500, 20600,
];

fn params() -> HeroParamsDef {
    HeroParamsDef {
        primary_min: [0, 0, 1, 1],
        primary_max: 99,
        backpack: 64,
        learn_level: 2,
        experience: EXPERIENCE.to_vec(),
        max_level: 74,
        wisdom: key("t:tactics"),
        schools: vec![key("t:archery")],
        mana_ceiling: 999,
        base_mana_regain: 1,
        regain_specialist_bonus: 1,
    }
}

/// The test pack with `def` as its hero parameters.
fn with_params(def: HeroParamsDef) -> ContentPack {
    let mut p = pack();
    p.hero_params = Some(def);
    p
}

#[test]
fn a_daily_resource_names_a_resource_of_the_closure() {
    // E08 T81b: a `daily_resource` effect's resource resolves like a cost's (pack format v50).
    let mut p = pack();
    p.resources = vec![resource("t:gold")];
    p.skills.push(skill(
        "t:estates",
        [125, 250, 500].map(|amount| {
            vec![HeroEffect::DailyResource {
                resource: key("t:gold"),
                amount,
            }]
        }),
    ));
    let r = compile(std::slice::from_ref(&p)).unwrap();
    let estates = r.skill(r.skill_by_key("t:estates").unwrap()).unwrap();
    assert_eq!(
        estates.levels[2],
        [HeroEffect::DailyResource {
            resource: ResourceId::from_raw(0),
            amount: 500
        }]
    );
    if let Some(s) = p.skills.last_mut() {
        s.levels[0] = vec![HeroEffect::DailyResource {
            resource: key("t:mud"),
            amount: 1,
        }];
    }
    assert_eq!(
        fails(p),
        CompileError::UnknownReference {
            kind: "resource",
            key: "t:mud".into()
        }
    );
}

#[test]
fn hero_params_are_optional_unique_and_checked() {
    let without = compile(&[pack()]).unwrap();
    assert_eq!(without.hero_params(), None);
    let p = with_params(params());
    let with = compile(std::slice::from_ref(&p)).unwrap();
    let compiled = with.hero_params().unwrap();
    assert_eq!(
        (
            compiled.primary_min,
            compiled.primary_max,
            compiled.backpack,
            compiled.learn_level
        ),
        ([0, 0, 1, 1], 99, 64, 2)
    );
    assert_eq!(compiled.max_level, 74);
    assert_eq!(compiled.experience.len(), 75);
    assert_eq!(compiled.experience[..12], EXPERIENCE);
    assert_eq!(compiled.wisdom, with.skill_by_key("t:tactics").unwrap());
    assert_eq!(
        compiled.schools,
        vec![with.skill_by_key("t:archery").unwrap()]
    );
    assert_eq!(compiled.mana_ceiling, 999);
    assert_eq!(
        (compiled.base_mana_regain, compiled.regain_specialist_bonus),
        (1, 1)
    );
    // The hash sees presence and every field.
    let changes: [fn(&mut HeroParamsDef); 11] = [
        |d| d.primary_min[3] = 2,
        |d| d.primary_max = 98,
        |d| d.backpack = 0,
        |d| d.learn_level = 3,
        |d| d.experience[11] = 20601,
        |d| d.max_level = 73,
        |d| d.wisdom = key("t:archery"),
        |d| d.schools.clear(),
        |d| d.mana_ceiling = 998,
        |d| d.base_mana_regain = 0,
        |d| d.regain_specialist_bonus = 2,
    ];
    let hash = with.content_hash();
    assert_ne!(without.content_hash(), hash);
    for change in changes {
        let mut q = pack();
        let mut def = params();
        change(&mut def);
        q.hero_params = Some(def);
        assert_ne!(compile(&[q]).unwrap().content_hash(), hash);
    }
    // A minimum above the maximum.
    let mut q = pack();
    q.hero_params = Some(HeroParamsDef {
        primary_max: 0,
        ..params()
    });
    assert_eq!(
        fails(q),
        CompileError::InvalidHeroParams("primary_min must not exceed primary_max")
    );
    // A learnable level above the highest spell level; 5 is the highest allowed.
    let mut q = pack();
    q.hero_params = Some(HeroParamsDef {
        learn_level: 6,
        ..params()
    });
    assert_eq!(
        fails(q),
        CompileError::InvalidHeroParams("learn_level must be at most 5")
    );
    let mut q = pack();
    q.hero_params = Some(HeroParamsDef {
        learn_level: 5,
        ..params()
    });
    assert!(compile(&[q]).is_ok());
    // The regain parameters: 999 at most each.
    let regain = CompileError::InvalidHeroParams(
        "base_mana_regain and regain_specialist_bonus must be at most 999",
    );
    for (base, bonus, ok) in [(1000, 1, false), (1, 1000, false), (999, 999, true)] {
        let mut q = pack();
        q.hero_params = Some(HeroParamsDef {
            base_mana_regain: base,
            regain_specialist_bonus: bonus,
            ..params()
        });
        if ok {
            assert!(compile(&[q]).is_ok());
        } else {
            assert_eq!(fails(q), regain);
        }
    }
    // Provided twice in the closure.
    let mut ext = ContentPack::new(manifest("x", &["t"]));
    ext.hero_params = Some(params());
    assert_eq!(
        compile(&[p, ext]).unwrap_err(),
        CompileError::DuplicateHeroParams("x".into())
    );
}

#[test]
fn the_experience_table_continues_with_the_originals_steps() {
    // HER-EXP-002's vectors (survey `E08-progression.md` §1.1): from level 13 each step is the
    // previous one + a fifth of it, rounded down.
    let r = compile(&[with_params(params())]).unwrap();
    let table = &r.hero_params().unwrap().experience;
    for (level, threshold) in [
        (13, 24_320),
        (14, 28_784),
        (15, 34_140),
        (16, 40_567),
        (20, 81_961),
        (30, 496_963),
        (40, 3_066_455),
        (50, 18_975_933),
        (60, 117_483_099),
        (70, 727_413_425),
        (74, 1_508_362_195),
        (75, 1_810_034_207),
    ] {
        assert_eq!(table[level - 1], threshold, "level {level}");
    }
    // The highest level whose bound fits 32 bits is 78 (level 79's threshold 3 753 284 634).
    let r = compile(&[with_params(HeroParamsDef {
        max_level: 78,
        ..params()
    })])
    .unwrap();
    assert_eq!(
        r.hero_params().unwrap().experience.last(),
        Some(&3_753_284_634)
    );
    // A table as long as max_level + 1 is kept as it is.
    let r = compile(&[with_params(HeroParamsDef {
        experience: vec![0, 10],
        max_level: 1,
        ..params()
    })])
    .unwrap();
    assert_eq!(r.hero_params().unwrap().experience, vec![0, 10]);
}

/// A change to the test pack's hero parameters and the error it causes.
type ParamsCase = (fn(&mut HeroParamsDef), CompileError);

#[test]
fn the_experience_table_and_the_offered_skills_are_checked() {
    let rising = CompileError::InvalidHeroParams(
        "experience must start at 0 and rise strictly over at least two levels",
    );
    let cases: Vec<ParamsCase> = vec![
        (|d| d.experience = vec![0], rising.clone()),
        (|d| d.experience = vec![5, 10], rising.clone()),
        (|d| d.experience = vec![0, 10, 10], rising.clone()),
        (|d| d.experience = vec![0, 10, 5], rising.clone()),
        (
            |d| {
                d.experience = vec![0, 10, 20];
                d.max_level = 1;
            },
            CompileError::InvalidHeroParams("experience must list at most max_level + 1 levels"),
        ),
        (
            |d| d.max_level = 79,
            CompileError::InvalidHeroParams("experience must fit 32 bits up to max_level + 1"),
        ),
        (
            |d| d.wisdom = key("t:nope"),
            CompileError::UnknownReference {
                kind: "secondary skill",
                key: "t:nope".into(),
            },
        ),
        (
            |d| d.schools = vec![key("t:archery"), key("t:archery")],
            CompileError::DuplicateKey("t:archery".into()),
        ),
    ];
    for (change, err) in cases {
        let mut def = params();
        change(&mut def);
        assert_eq!(fails(with_params(def)), err);
    }
}

// ---- E04b T8e: data quirks through gated overrides (ADR-0007, amendment E04b T8e) ----

const DATA_REGISTRY: crate::QuirkRegistry = crate::QuirkRegistry::new(&[
    "quirk.battle.x",
    "quirk.content.levels",
    "quirk.content.specialty",
]);

/// The test pack with a `faithful` profile that keeps both data quirks and a `fixed` one that
/// fixes them, and a pack `x` whose overrides fix them.
fn data_quirk_packs() -> [ContentPack; 2] {
    let mut t = pack();
    t.profiles = vec![
        ProfileDef {
            key: key("t:faithful"),
            quirks: vec![
                ("quirk.content.levels".into(), true),
                ("quirk.content.specialty".into(), true),
            ],
        },
        ProfileDef {
            key: key("t:fixed"),
            quirks: vec![("quirk.content.levels".into(), false)],
        },
    ];
    let mut x = ContentPack::new(manifest("x", &["t"]));
    x.creature_overrides.push(crate::CreatureOverride {
        target: key("t:farmer"),
        fixes: Some("quirk.content.levels".into()),
        patch: crate::CreaturePatch {
            level: Some(5),
            ..Default::default()
        },
    });
    x.hero_overrides.push(crate::HeroOverride {
        target: key("t:orrin"),
        fixes: Some("quirk.content.specialty".into()),
        patch: crate::HeroPatch {
            specialty: Some(vec![creature_stat("t:farmer")]),
            ..Default::default()
        },
    });
    [t, x]
}

fn compile_data(packs: &[ContentPack], profile: &str) -> Result<Ruleset, CompileError> {
    Ruleset::compile_with(packs, profile, &DATA_REGISTRY)
}

#[test]
fn gated_overrides_apply_only_where_the_profile_fixes_the_quirk() {
    let packs = data_quirk_packs();
    let faithful = compile_data(&packs, "t:faithful").unwrap();
    let fixed = compile_data(&packs, "t:fixed").unwrap();
    let plain = compile_data(&packs[..1], "t:faithful").unwrap();
    let farmer = faithful.creature_by_key("t:farmer").unwrap();
    let orrin = faithful.hero_type_by_key("t:orrin").unwrap();
    // `faithful` keeps the original's values: the gated overrides change nothing.
    assert_eq!(faithful.creature_info(farmer), plain.creature_info(farmer));
    assert_eq!(faithful.hero_type(orrin), plain.hero_type(orrin));
    // `fixed` turns both flags off (the specialty's by leaving it out): both overrides apply.
    assert_eq!(fixed.creature_info(farmer).unwrap().level, 5);
    assert!(matches!(
        fixed.hero_type(orrin).unwrap().specialty.as_slice(),
        [HeroEffect::CreatureStat { .. }]
    ));
    assert_ne!(faithful.content_hash(), fixed.content_hash());
}

#[test]
fn a_hero_override_without_a_gate_applies_in_every_profile() {
    let [t, mut x] = data_quirk_packs();
    x.creature_overrides.clear();
    x.hero_overrides[0].fixes = None;
    let r = compile_data(&[t.clone(), x.clone()], "t:faithful").unwrap();
    let orrin = r.hero_type_by_key("t:orrin").unwrap();
    assert!(matches!(
        r.hero_type(orrin).unwrap().specialty.as_slice(),
        [HeroEffect::CreatureStat { .. }]
    ));
    // A patch without a specialty keeps the hero's.
    x.hero_overrides[0].patch.specialty = None;
    let r = compile_data(&[t.clone(), x], "t:faithful").unwrap();
    let plain = compile_data(&[t], "t:faithful").unwrap();
    assert_eq!(r.hero_type(orrin), plain.hero_type(orrin));
}

#[test]
fn gated_overrides_are_checked_in_every_profile() {
    let not_data = |flag: &str| CompileError::NotADataQuirk(flag.into());
    let cases: Vec<Case> = vec![
        // The gate must name a registered data quirk flag, not a behaviour flag.
        (
            |x| x.creature_overrides[0].fixes = Some("quirk.content.nope".into()),
            not_data("quirk.content.nope"),
        ),
        (
            |x| x.hero_overrides[0].fixes = Some("quirk.battle.x".into()),
            not_data("quirk.battle.x"),
        ),
        // A patch that does not apply in `faithful` is still resolved there.
        (
            |x| x.creature_overrides[0].patch.upgrades = Some(vec![key("t:nope")]),
            CompileError::UnknownReference {
                kind: "creature",
                key: "t:nope".into(),
            },
        ),
        (
            |x| x.hero_overrides[0].patch.specialty = Some(vec![creature_stat("t:nope")]),
            CompileError::UnknownReference {
                kind: "creature",
                key: "t:nope".into(),
            },
        ),
        (
            |x| x.hero_overrides[0].target = key("t:nobody"),
            CompileError::UnknownReference {
                kind: "hero type",
                key: "t:nobody".into(),
            },
        ),
        (
            |x| x.hero_overrides[0].target = key("y:orrin"),
            CompileError::ReferenceOutsideDependencies {
                key: "y:orrin".into(),
                pack: "x".into(),
            },
        ),
    ];
    for (change, err) in cases {
        let [t, mut x] = data_quirk_packs();
        change(&mut x);
        assert_eq!(compile_data(&[t, x], "t:faithful").unwrap_err(), err);
    }
}

#[test]
fn gated_and_ungated_overrides_apply_in_load_order() {
    let level = |packs: &[ContentPack], profile: &str| {
        let r = compile_data(packs, profile).unwrap();
        r.creature_info(r.creature_by_key("t:farmer").unwrap())
            .unwrap()
            .level
    };
    let later = |fixes: Option<&str>, level: u8| {
        let mut y = ContentPack::new(manifest("y", &["x"]));
        y.creature_overrides.push(crate::CreatureOverride {
            target: key("t:farmer"),
            fixes: fixes.map(Into::into),
            patch: crate::CreaturePatch {
                level: Some(level),
                ..Default::default()
            },
        });
        y
    };
    // x's gated level 5, then y's ungated 6: y's wins in both profiles.
    let [t, x] = data_quirk_packs();
    let packs = [t, x, later(None, 6)];
    assert_eq!(
        (level(&packs, "t:faithful"), level(&packs, "t:fixed")),
        (6, 6)
    );
    // x's ungated level 6, then y's gated 5: y's only where it applies.
    let [t, mut x] = data_quirk_packs();
    x.creature_overrides[0].fixes = None;
    x.creature_overrides[0].patch.level = Some(6);
    let packs = [t, x, later(Some("quirk.content.levels"), 5)];
    assert_eq!(
        (level(&packs, "t:faithful"), level(&packs, "t:fixed")),
        (6, 5)
    );
}

// ---- E08 T26b: hero class overrides (the Elementalist's intervals, ADV-QUIRK-10) ----

/// [`data_quirk_packs`] with a class override in `x`, gated by the `levels` data quirk.
fn class_override_packs() -> [ContentPack; 2] {
    let [t, mut x] = data_quirk_packs();
    x.hero_class_overrides.push(crate::HeroClassOverride {
        target: key("t:knight"),
        fixes: Some("quirk.content.levels".into()),
        patch: crate::HeroClassPatch {
            offer_intervals: Some([3, 3]),
            ..Default::default()
        },
    });
    [t, x]
}

fn intervals(packs: &[ContentPack], profile: &str) -> [u8; 2] {
    let r = compile_data(packs, profile).unwrap();
    r.hero_class(Handle::from_raw(0)).unwrap().offer_intervals
}

#[test]
fn a_gated_class_override_applies_only_where_the_profile_fixes_the_quirk() {
    let packs = class_override_packs();
    assert_eq!(intervals(&packs, "t:faithful"), [6, 4]);
    assert_eq!(intervals(&packs, "t:fixed"), [3, 3]);
    // Ungated, it applies in every profile; a patch without intervals changes nothing.
    let [t, mut x] = class_override_packs();
    x.hero_class_overrides[0].fixes = None;
    assert_eq!(intervals(&[t.clone(), x.clone()], "t:faithful"), [3, 3]);
    x.hero_class_overrides[0].patch.offer_intervals = None;
    assert_eq!(intervals(&[t, x], "t:fixed"), [6, 4]);
}

#[test]
fn class_overrides_are_checked_in_every_profile() {
    let cases: Vec<Case> = vec![
        (
            |x| x.hero_class_overrides[0].fixes = Some("quirk.battle.x".into()),
            CompileError::NotADataQuirk("quirk.battle.x".into()),
        ),
        (
            |x| x.hero_class_overrides[0].target = key("t:nobody"),
            CompileError::UnknownReference {
                kind: "hero class",
                key: "t:nobody".into(),
            },
        ),
        // An applied override's intervals are validated with the class.
        (
            |x| {
                x.hero_class_overrides[0].fixes = None;
                x.hero_class_overrides[0].patch.offer_intervals = Some([0, 3]);
            },
            invalid(
                "hero class",
                "t:knight",
                "offer_intervals must be at least 1",
            ),
        ),
    ];
    for (change, err) in cases {
        let [t, mut x] = class_override_packs();
        change(&mut x);
        assert_eq!(compile_data(&[t, x], "t:faithful").unwrap_err(), err);
    }
}

// ---- E12 T4c: a hero override's starting skills (Uland's Wisdom, ADV-QUIRK-76) ----

/// [`data_quirk_packs`] whose hero override also sets Orrin's starting skills (Basic Tactics,
/// Basic Archery for the fixture's Advanced).
fn skills_override_packs() -> [ContentPack; 2] {
    let [t, mut x] = data_quirk_packs();
    x.hero_overrides[0].patch.skills = Some(vec![(key("t:tactics"), 1), (key("t:archery"), 1)]);
    [t, x]
}

fn orrin_skills(packs: &[ContentPack], profile: &str) -> Vec<(SkillId, u8)> {
    let r = compile_data(packs, profile).unwrap();
    let orrin = r.hero_type_by_key("t:orrin").unwrap();
    r.hero_type(orrin).unwrap().skills.clone()
}

#[test]
fn a_gated_skills_override_applies_only_where_the_profile_fixes_the_quirk() {
    // ADV-QUIRK-76: the override's shape (the harvested one: `h3-pack`'s data quirks).
    let packs = skills_override_packs();
    let r = compile_data(&packs, "t:faithful").unwrap();
    let skill = |k: &str| r.skill_by_key(k).unwrap();
    let (tactics, archery) = (skill("t:tactics"), skill("t:archery"));
    assert_eq!(
        orrin_skills(&packs, "t:faithful"),
        [(tactics, 1), (archery, 2)]
    );
    assert_eq!(
        orrin_skills(&packs, "t:fixed"),
        [(tactics, 1), (archery, 1)]
    );
    // Ungated, it applies in every profile; a patch without skills keeps the hero's.
    let [t, mut x] = skills_override_packs();
    x.hero_overrides[0].fixes = None;
    let both = [t.clone(), x.clone()];
    assert_eq!(
        orrin_skills(&both, "t:faithful"),
        [(tactics, 1), (archery, 1)]
    );
    x.hero_overrides[0].patch.skills = None;
    assert_eq!(
        orrin_skills(&[t, x], "t:faithful"),
        [(tactics, 1), (archery, 2)]
    );
}

#[test]
fn skills_overrides_are_checked_in_every_profile() {
    let cases: Vec<Case> = vec![
        // A patch that does not apply in `faithful` is still resolved there.
        (
            |x| x.hero_overrides[0].patch.skills = Some(vec![(key("t:nope"), 1)]),
            CompileError::UnknownReference {
                kind: "secondary skill",
                key: "t:nope".into(),
            },
        ),
        (
            |x| {
                x.hero_overrides[0].patch.skills =
                    Some(vec![(key("t:archery"), 1), (key("t:archery"), 2)]);
            },
            CompileError::DuplicateKey("t:archery".into()),
        ),
        // An applied override's skills are validated with the hero.
        (
            |x| {
                x.hero_overrides[0].fixes = None;
                x.hero_overrides[0].patch.skills = Some(vec![(key("t:archery"), 4)]);
            },
            invalid("hero type", "t:orrin", "skill levels must be 1..=3"),
        ),
    ];
    for (change, err) in cases {
        let [t, mut x] = skills_override_packs();
        change(&mut x);
        assert_eq!(compile_data(&[t, x], "t:faithful").unwrap_err(), err);
    }
}

// ---- E34 M2 T2d2: an extension's numbers of the game's heroes, classes and spells ----

/// `t`'s Orrin renamed with another army, the knight's weights and a spell's numbers changed, all
/// without a gate.
fn extension_packs() -> [ContentPack; 2] {
    let [t, mut x] = data_quirk_packs();
    x.creature_overrides.clear();
    x.hero_overrides[0] = crate::HeroOverride {
        target: key("t:orrin"),
        fixes: None,
        patch: crate::HeroPatch {
            name: Some("Orrin the Second".into()),
            army: Some(vec![crate::StartingStackDef {
                creature: key("t:farmer"),
                count: [6, 8],
            }]),
            ..Default::default()
        },
    };
    x.hero_class_overrides.push(crate::HeroClassOverride {
        target: key("t:knight"),
        fixes: None,
        patch: crate::HeroClassPatch {
            skill_weights: Some(vec![(key("t:archery"), 9)]),
            ..Default::default()
        },
    });
    let spell = t.spells[0].key.clone();
    x.spell_overrides.push(crate::SpellOverride {
        target: spell,
        patch: crate::SpellPatch {
            cost: Some([4, 3, 2, 1]),
            power: Some(77),
            effect: Some([5, 6, 7, 8]),
        },
    });
    [t, x]
}

#[test]
fn an_extension_changes_a_hero_s_army_a_class_s_weights_and_a_spell_s_numbers() {
    let [t, mut x] = extension_packs();
    let plain = compile_data(std::slice::from_ref(&t), "t:faithful").unwrap();
    let r = compile_data(&[t.clone(), x.clone()], "t:faithful").unwrap();
    let orrin = r.hero_type_by_key("t:orrin").unwrap();
    let (new, old) = (r.hero_type(orrin).unwrap(), plain.hero_type(orrin).unwrap());
    let farmer = r.creature_by_key("t:farmer").unwrap();
    assert_eq!(new.name, "Orrin the Second");
    assert_eq!(new.army.len(), 1);
    assert_eq!((new.army[0].creature, new.army[0].count), (farmer, [6, 8]));
    assert_eq!((&new.skills, &new.specialty), (&old.skills, &old.specialty));
    let knight = r.hero_class(new.class).unwrap();
    let archery = r.skill_by_key("t:archery").unwrap();
    assert_eq!(knight.skill_weights, [(archery, 9)]);
    assert_eq!(knight.offer_intervals, [6, 4]);
    let numbers = |r: &Ruleset| {
        let s = &r.spells()[0];
        (s.cost, s.power, s.effect)
    };
    assert_eq!(numbers(&r), ([4, 3, 2, 1], 77, [5, 6, 7, 8]));
    // Empty patches keep every value.
    x.hero_overrides[0].patch = crate::HeroPatch::default();
    x.hero_class_overrides[0].patch = crate::HeroClassPatch::default();
    x.spell_overrides[0].patch = crate::SpellPatch::default();
    let r = compile_data(&[t, x], "t:faithful").unwrap();
    assert_eq!(numbers(&r), numbers(&plain));
    assert_eq!(r.hero_types(), plain.hero_types());
    assert_eq!(r.hero_classes(), plain.hero_classes());
}

#[test]
fn an_extension_s_overrides_are_checked() {
    let unknown = |kind: &'static str| CompileError::UnknownReference {
        kind,
        key: "t:nope".into(),
    };
    let cases: Vec<Case> = vec![
        (
            |x| {
                let army = x.hero_overrides[0].patch.army.as_mut().unwrap();
                army[0].creature = key("t:nope");
            },
            unknown("creature"),
        ),
        (
            |x| {
                let army = x.hero_overrides[0].patch.army.as_mut().unwrap();
                army[0].count = [3, 2];
            },
            invalid(
                "hero type",
                "t:orrin",
                "starting stacks need 1 <= low <= high",
            ),
        ),
        (
            |x| x.hero_class_overrides[0].patch.skill_weights = Some(vec![(key("t:nope"), 1)]),
            unknown("secondary skill"),
        ),
        (
            |x| x.spell_overrides[0].target = key("t:nope"),
            unknown("spell"),
        ),
    ];
    for (change, err) in cases {
        let [t, mut x] = extension_packs();
        change(&mut x);
        assert_eq!(compile_data(&[t, x], "t:faithful").unwrap_err(), err);
    }
}
