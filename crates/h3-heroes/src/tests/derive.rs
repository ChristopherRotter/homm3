//! `derive_battle_hero` (HER-BAT-001 to HER-BAT-017).

use std::vec;

use h3_content::{Affects, HeroEffectDef, Ruleset};
use h3_contracts::{BattleEffect, BattleHero, BattleMagic, DamageBonuses, MachineControl, Rate};
use proptest::prelude::*;

use super::*;

fn primary(attack: i8, defense: i8, power: i8, knowledge: i8) -> HeroEffectDef {
    HeroEffectDef::PrimarySkills {
        attack,
        defense,
        power,
        knowledge,
    }
}

/// The test pack with effects: Tactics at its three levels and Archery with a damage bonus;
/// primary skills on the combination `t:circle` and its parts (`t:loop` needs Luck), on `t:eye`
/// and in the specialty; `t:hook` gives Tactics 1.
fn effect_pack() -> ContentPack {
    let mut p = pack();
    for s in &mut p.skills {
        match s.key.to_string().as_str() {
            "t:tactics" => {
                s.levels = [1, 2, 3].map(|level| vec![HeroEffectDef::Tactics { level }]);
            }
            "t:archery" => {
                s.levels = [(); 3].map(|()| vec![HeroEffectDef::RangedDamage { bp: 1000 }])
            }
            _ => {}
        }
    }
    for a in &mut p.artifacts {
        match a.key.to_string().as_str() {
            "t:circle" => a.effects = vec![primary(1, 1, 1, 1)],
            "t:helm" => a.effects = vec![primary(1, 2, 3, 4)],
            "t:band" => a.effects = vec![primary(-5, -5, -5, -5)],
            "t:loop" => {
                a.needs_skill = Some(key("t:luck"));
                a.effects = vec![primary(10, 10, 10, 10)];
            }
            "t:eye" => a.effects = vec![primary(2, 3, 0, 0)],
            "t:hook" => a.effects = vec![HeroEffectDef::Tactics { level: 1 }],
            _ => {}
        }
    }
    p.heroes[0].specialty = vec![primary(0, 1, 0, 0)];
    p
}

fn effect_ruleset() -> Ruleset {
    compile(effect_pack()).unwrap()
}

/// The effect pack plus morale and luck: Leadership and Luck +1/+2/+3 for the own side; the
/// combination `t:circle` morale +1, its parts `t:band` morale +1 and enemy luck at most 0 and
/// `t:helm` morale at most 1 for both sides; `t:eye` luck +1; `t:hook` enemy morale −1 and
/// morale at most 2 for both sides; the specialty enemy luck −1 and enemy morale +1.
fn morale_ruleset() -> Ruleset {
    compile(morale_pack()).unwrap()
}

/// The pack of [`morale_ruleset`].
fn morale_pack() -> ContentPack {
    use Affects::{Both, Enemy, Own};
    let morale = |amount, affects| HeroEffectDef::Morale { amount, affects };
    let luck = |amount, affects| HeroEffectDef::Luck { amount, affects };
    let mut p = effect_pack();
    for s in &mut p.skills {
        match s.key.to_string().as_str() {
            "t:leadership" => s.levels = [1, 2, 3].map(|n| vec![morale(n, Own)]),
            "t:luck" => s.levels = [1, 2, 3].map(|n| vec![luck(n, Own)]),
            _ => {}
        }
    }
    for a in &mut p.artifacts {
        let more = match a.key.to_string().as_str() {
            "t:circle" => vec![morale(1, Own)],
            "t:band" => vec![
                morale(1, Own),
                HeroEffectDef::LuckAtMost {
                    value: 0,
                    affects: Enemy,
                },
            ],
            "t:helm" => vec![HeroEffectDef::MoraleAtMost {
                value: 1,
                affects: Both,
            }],
            "t:eye" => vec![luck(1, Own)],
            "t:hook" => vec![
                morale(-1, Enemy),
                HeroEffectDef::MoraleAtMost {
                    value: 2,
                    affects: Both,
                },
            ],
            _ => vec![],
        };
        a.effects.extend(more);
    }
    p.heroes[0]
        .specialty
        .extend([luck(-1, Enemy), morale(1, Enemy)]);
    p
}

/// The effect pack plus damage bonuses: Offense +10/20/30 % melee and Armorer 5/10/15 %
/// reduction; `t:eye` +5 % ranged, `t:loop` (part of `t:circle`, needs Luck) +20 % ranged,
/// `t:helm` (another part) 90 % reduction; the specialty grows `skill` by `bp_per_level` of
/// itself per hero level and adds +1 % melee of its own.
fn damage_ruleset(skill: &str, bp_per_level: u16) -> Ruleset {
    compile(damage_pack(skill, bp_per_level)).unwrap()
}

/// The pack of [`damage_ruleset`].
fn damage_pack(skill: &str, bp_per_level: u16) -> ContentPack {
    let mut p = effect_pack();
    for s in &mut p.skills {
        match s.key.to_string().as_str() {
            "t:offense" => {
                s.levels = [1000, 2000, 3000].map(|bp| vec![HeroEffectDef::MeleeDamage { bp }]);
            }
            "t:armorer" => {
                s.levels = [500, 1000, 1500].map(|bp| vec![HeroEffectDef::DamageReduction { bp }]);
            }
            _ => {}
        }
    }
    for a in &mut p.artifacts {
        let more = match a.key.to_string().as_str() {
            "t:eye" => HeroEffectDef::RangedDamage { bp: 500 },
            "t:loop" => HeroEffectDef::RangedDamage { bp: 2000 },
            "t:helm" => HeroEffectDef::DamageReduction { bp: 9000 },
            _ => continue,
        };
        a.effects.push(more);
    }
    p.heroes[0].specialty.extend([
        HeroEffectDef::SkillSpecialty {
            skill: key(skill),
            bp_per_level,
        },
        HeroEffectDef::MeleeDamage { bp: 100 },
    ]);
    p
}

/// The battle hero with the given derived values and everything else neutral.
fn expected(r: &Ruleset, primary: [u8; 4], tactics: u8, mana: u16) -> BattleHero {
    let mut hero = BattleHero::new(r.hero_type_by_key("t:orrin").unwrap());
    [hero.attack, hero.defense, hero.power, hero.knowledge] = primary;
    hero.tactics = tactics;
    hero.magic.mana = mana;
    hero
}

// covers: HER-BAT-001, HER-BAT-002
#[test]
fn derived_primary_skills_and_tactics() {
    let r = effect_ruleset();
    let d = details(&r);
    // Base [99, 0, 1, 0]; the circle +1 each and its parts band -5 each and helm +1/+2/+3/+4
    // (the loop needs Luck); two eyes +4/+6; the specialty +1 defense. Totals 100, 5, 0, 0:
    // attack capped at 99, power and knowledge raised to their minimum 1. Tactics: the skill's
    // Expert level beats the hook's 1.
    // Basic Archery's +10 % is the only damage bonus (HER-BAT-004).
    let archer = |hero: BattleHero| BattleHero {
        damage: DamageBonuses {
            ranged: Rate::bp(1000),
            ..DamageBonuses::default()
        },
        ..hero
    };
    assert_eq!(
        derive_battle_hero(&d, BattleBonuses::NONE, &r),
        Ok(archer(expected(&r, [99, 5, 1, 1], 3, u16::MAX)))
    );

    // With Luck (any level) the loop counts: +10 each.
    let mut lucky = d.clone();
    lucky.skills.push((skill(&r, "t:luck"), 1));
    assert_eq!(
        derive_battle_hero(&lucky, BattleBonuses::NONE, &r),
        Ok(archer(expected(&r, [99, 15, 10, 10], 3, u16::MAX)))
    );

    // Without the Tactics skill the hook's level remains; without any source it is 0.
    let mut untrained = d.clone();
    untrained
        .skills
        .retain(|&(s, _)| s != skill(&r, "t:tactics"));
    assert_eq!(
        derive_battle_hero(&untrained, BattleBonuses::NONE, &r)
            .unwrap()
            .tactics,
        1
    );
    untrained.skills.push((skill(&r, "t:tactics"), 1));
    assert_eq!(
        derive_battle_hero(&untrained, BattleBonuses::NONE, &r)
            .unwrap()
            .tactics,
        1
    );
    untrained.skills.pop();
    untrained.skills.push((skill(&r, "t:tactics"), 2));
    assert_eq!(
        derive_battle_hero(&untrained, BattleBonuses::NONE, &r)
            .unwrap()
            .tactics,
        2
    );

    // Bare details: the base values (below-minimum knowledge raised) and the specialty only.
    let bare = HeroDetails {
        skills: vec![],
        worn: wearing(&r, &[]),
        backpack: vec![],
        spells: vec![],
        mana: 7,
        ..d
    };
    assert_eq!(
        derive_battle_hero(&bare, BattleBonuses::NONE, &r),
        Ok(expected(&r, [99, 1, 1, 1], 0, 7))
    );
}

// covers: HER-BAT-001
#[test]
fn derivation_leaves_later_fields_neutral_and_validates_first() {
    let r = effect_ruleset();
    let hero = derive_battle_hero(&details(&r), BattleBonuses::NONE, &r).unwrap();
    assert_eq!(hero.war_machines, MachineControl::default());
    assert_eq!(hero.surrender_discount_bp, 0);
    assert!(hero.effects.is_empty());
    assert_eq!(
        hero.magic,
        BattleMagic {
            mana: u16::MAX,
            ..BattleMagic::default()
        }
    );

    let mut d = details(&r);
    d.level = 0;
    assert_eq!(
        derive_battle_hero(&d, BattleBonuses::NONE, &r),
        Err(DetailsError::LevelZero)
    );
    let mut p = effect_pack();
    p.hero_params = None;
    let without = compile(p).unwrap();
    assert_eq!(
        derive_battle_hero(&details(&without), BattleBonuses::NONE, &without),
        Err(DetailsError::NoHeroParams)
    );
}

// covers: HER-BAT-003
#[test]
fn morale_and_luck_effects_are_kept_per_source_and_count_each_artifact_once() {
    use Affects::{Both, Enemy, Own};
    use h3_contracts::EffectSource::{self, Artifact, Skill, Specialty};
    let morale = |amount, affects, source| BattleEffect::Morale {
        amount,
        affects,
        source,
    };
    let luck = |amount, affects, source| BattleEffect::Luck {
        amount,
        affects,
        source,
    };
    let morale_cap = |value, affects, source| BattleEffect::MoraleAtMost {
        value,
        affects,
        source,
    };
    let r = morale_ruleset();
    let a = |k| Artifact(art(&r, k).artifact);
    let d = details(&r);
    // Each effect with its source (CLT-Q40), the worn artifacts in their order: the circle and its
    // parts band and helm; the eye once although two are worn; the hook; the specialty, in its
    // content's order. The battle sums the changes (the hook's −1 and the specialty's +1 for the
    // enemy) and takes the smallest cap.
    let artifacts = [
        morale(1, Own, a("t:circle")),
        morale(1, Own, a("t:band")),
        BattleEffect::LuckAtMost {
            value: 0,
            affects: Enemy,
            source: a("t:band"),
        },
        morale_cap(1, Both, a("t:helm")),
        luck(1, Own, a("t:eye")),
    ];
    let specialty = [luck(-1, Enemy, Specialty), morale(1, Enemy, Specialty)];
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    let hook = [
        morale(-1, Enemy, a("t:hook")),
        morale_cap(2, Both, a("t:hook")),
    ];
    assert_eq!(hero.effects, [&artifacts[..], &hook, &specialty].concat());
    // Advanced Leadership and Basic Luck come first, each its own source; without the hook.
    let mut d = d;
    d.skills
        .extend([(skill(&r, "t:leadership"), 2), (skill(&r, "t:luck"), 1)]);
    take_off(&mut d.worn, art(&r, "t:hook"));
    let level = |key, level| -> EffectSource {
        Skill {
            skill: skill(&r, key),
            level,
        }
    };
    let skills = [
        morale(2, Own, level("t:leadership", 2)),
        luck(1, Own, level("t:luck", 1)),
    ];
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(hero.effects, [&skills[..], &artifacts, &specialty].concat());
}

// covers: HER-ADV-008, TWN-GRB-002
#[test]
fn the_battle_bonuses_are_the_own_sides_temporary_and_visits_morale_and_luck() {
    use Affects::{Enemy, Own};
    use h3_contracts::EffectSource::{Artifact, Building, Skill, Specialty, Temporary, Visit};
    let morale = |amount, affects, source| BattleEffect::Morale {
        amount,
        affects,
        source,
    };
    let luck = |amount, affects, source| BattleEffect::Luck {
        amount,
        affects,
        source,
    };
    let r = morale_ruleset();
    let a = |k| Artifact(art(&r, k).artifact);
    let leadership = Skill {
        skill: skill(&r, "t:leadership"),
        level: 1,
    };
    let mut d = details(&r);
    take_off(&mut d.worn, art(&r, "t:hook"));
    d.skills = vec![(skill(&r, "t:leadership"), 1)];
    // E08 T115a: a Pandora's Box's −1 morale and +2 luck are the temporary source's, after the
    // worn and the specialty's; the Tomb's −3 morale and the Pyramid's −2 luck each its visit's
    // (`Visit { mark }`), last, in the list's order; a mark of no amount (the Sirens') gives none.
    // The battle sums them with Basic Leadership's +1 and the circle's and band's +2, and with the
    // eye's +1 luck.
    let once = [
        VisitBonus {
            mark: 0,
            morale: -3,
            luck: 0,
        },
        VisitBonus {
            mark: 1,
            morale: 0,
            luck: -2,
        },
        VisitBonus {
            mark: 13,
            morale: 0,
            luck: 0,
        },
    ];
    let bonuses = BattleBonuses {
        morale: -1,
        luck: 2,
        once: &once,
        ..BattleBonuses::NONE
    };
    let sums = |hero: &BattleHero| -> Vec<BattleEffect> {
        hero.effects
            .iter()
            .copied()
            .filter(|e| matches!(e, BattleEffect::Morale { .. } | BattleEffect::Luck { .. }))
            .collect()
    };
    let specialty = [luck(-1, Enemy, Specialty), morale(1, Enemy, Specialty)];
    let given = [
        morale(-1, Own, Temporary),
        luck(2, Own, Temporary),
        morale(-3, Own, Visit { mark: 0 }),
        luck(-2, Own, Visit { mark: 1 }),
    ];
    let hero = derive_battle_hero(&d, bonuses, &r).unwrap();
    let worn = [
        morale(1, Own, leadership),
        morale(1, Own, a("t:circle")),
        morale(1, Own, a("t:band")),
        luck(1, Own, a("t:eye")),
    ];
    assert_eq!(sums(&hero), [&worn[..], &specialty, &given].concat());
    // Without the circle and the band.
    take_off(&mut d.worn, art(&r, "t:circle"));
    let hero = derive_battle_hero(&d, bonuses, &r).unwrap();
    let worn = [morale(1, Own, leadership), luck(1, Own, a("t:eye"))];
    assert_eq!(sums(&hero), [&worn[..], &specialty, &given].concat());
    // A hero with no other source gets the bonuses alone.
    let plain = ruleset();
    let bare = details(&plain);
    let tomb = BattleBonuses {
        once: &once[..1],
        ..BattleBonuses::NONE
    };
    let hero = derive_battle_hero(&bare, tomb, &plain).unwrap();
    assert_eq!(sums(&hero), [morale(-3, Own, Visit { mark: 0 })]);
    // E09 T83b: the owner's town buildings' morale, then their luck, last, each its building's
    // (TWN-GRB-002: the Colossus', the Spirit Guardian's).
    let faction = |i| h3_content::FactionId::from_index(i).unwrap();
    let colossus = TownBonus {
        amount: 2,
        faction: faction(0),
        index: 17,
    };
    let guardian = TownBonus {
        amount: 2,
        faction: faction(1),
        index: 17,
    };
    let towns = BattleBonuses {
        town_morale: Some(colossus),
        town_luck: Some(guardian),
        ..tomb
    };
    let hero = derive_battle_hero(&bare, towns, &plain).unwrap();
    let at = |faction, index| Building { faction, index };
    assert_eq!(
        sums(&hero),
        [
            morale(-3, Own, Visit { mark: 0 }),
            morale(2, Own, at(faction(0), 17)),
            luck(2, Own, at(faction(1), 17)),
        ]
    );
    // None (a battle's end cleared them, or the hero visited nothing): none.
    let none = derive_battle_hero(&bare, BattleBonuses::NONE, &plain).unwrap();
    assert_eq!(sums(&none), []);
    assert_eq!(BattleBonuses::default(), BattleBonuses::NONE);
}

// covers: HER-BAT-006
#[test]
fn a_worn_no_retreat_artifact_adds_one_no_retreat_effect() {
    let mut p = effect_pack();
    for a in &mut p.artifacts {
        if a.key.to_string() == "t:eye" {
            a.effects.push(HeroEffectDef::NoRetreat);
        }
    }
    let r = compile(p).unwrap();
    // Two eyes are worn (and one is in the backpack): one effect.
    let mut d = details(&r);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    let shackles = |h: &BattleHero| {
        h.effects
            .iter()
            .filter(|e| **e == BattleEffect::NoRetreat)
            .count()
    };
    assert_eq!(shackles(&hero), 1);
    take_off(&mut d.worn, art(&r, "t:eye"));
    assert_eq!(
        shackles(&derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap()),
        0
    );
}

// covers: HER-BAT-015
#[test]
fn casting_limits_are_kept_once_with_the_smallest_level() {
    let mut p = effect_pack();
    for a in &mut p.artifacts {
        match a.key.to_string().as_str() {
            "t:eye" => a.effects.extend([
                HeroEffectDef::NoCasting,
                HeroEffectDef::SpellLevelLimit { level: 3 },
            ]),
            "t:hook" => a.effects.push(HeroEffectDef::SpellLevelLimit { level: 2 }),
            _ => {}
        }
    }
    let r = compile(p).unwrap();
    let limits = |d: &HeroDetails| {
        derive_battle_hero(d, BattleBonuses::NONE, &r)
            .unwrap()
            .effects
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    BattleEffect::NoCasting | BattleEffect::SpellLevelLimit { .. }
                )
            })
            .collect::<Vec<_>>()
    };
    // Two eyes and the hook are worn (an eye is in the backpack): one of each, the smaller level.
    let mut d = details(&r);
    assert_eq!(
        limits(&d),
        vec![
            BattleEffect::NoCasting,
            BattleEffect::SpellLevelLimit { max_level: 2 }
        ]
    );
    take_off(&mut d.worn, art(&r, "t:hook"));
    assert_eq!(
        limits(&d),
        vec![
            BattleEffect::NoCasting,
            BattleEffect::SpellLevelLimit { max_level: 3 }
        ]
    );
    take_off(&mut d.worn, art(&r, "t:eye"));
    assert_eq!(limits(&d), vec![]);
}

// covers: HER-BAT-016
#[test]
fn spell_defences_are_kept_once_with_the_largest_level() {
    let mut p = effect_pack();
    for a in &mut p.artifacts {
        match a.key.to_string().as_str() {
            "t:eye" => a.effects.extend([
                HeroEffectDef::SpellImmunity {
                    spell: key("t:bolt"),
                },
                HeroEffectDef::SpellLevelImmunity { level: 3 },
                HeroEffectDef::MindImmunity,
            ]),
            "t:hook" => a.effects.extend([
                HeroEffectDef::SpellImmunity {
                    spell: key("t:portal"),
                },
                HeroEffectDef::SpellImmunity {
                    spell: key("t:bolt"),
                },
                HeroEffectDef::SpellLevelImmunity { level: 4 },
                HeroEffectDef::NegateImmunities,
            ]),
            _ => {}
        }
    }
    let r = compile(p).unwrap();
    let defences = |d: &HeroDetails| {
        derive_battle_hero(d, BattleBonuses::NONE, &r)
            .unwrap()
            .effects
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    BattleEffect::SpellImmunity { .. }
                        | BattleEffect::SpellLevelImmunity { .. }
                        | BattleEffect::MindImmunity
                        | BattleEffect::NegateImmunities
                )
            })
            .collect::<Vec<_>>()
    };
    let (bolt, portal) = (spell_id(&r, "t:bolt"), spell_id(&r, "t:portal"));
    // Two eyes and the hook are worn: each spell once, the larger level, one of each flag.
    let mut d = details(&r);
    assert_eq!(
        defences(&d),
        vec![
            BattleEffect::SpellImmunity { spell: bolt },
            BattleEffect::SpellImmunity { spell: portal },
            BattleEffect::SpellLevelImmunity { max_level: 4 },
            BattleEffect::MindImmunity,
            BattleEffect::NegateImmunities,
        ]
    );
    take_off(&mut d.worn, art(&r, "t:hook"));
    assert_eq!(
        defences(&d),
        vec![
            BattleEffect::SpellImmunity { spell: bolt },
            BattleEffect::SpellLevelImmunity { max_level: 3 },
            BattleEffect::MindImmunity,
        ]
    );
    take_off(&mut d.worn, art(&r, "t:eye"));
    assert_eq!(defences(&d), vec![]);
}

// covers: HER-BAT-007
#[test]
fn surrender_discounts_add_up_to_at_most_all() {
    let discount = |eye: u16, helm: u16| {
        let mut p = effect_pack();
        for a in &mut p.artifacts {
            let bp = match a.key.to_string().as_str() {
                "t:eye" => eye,
                "t:helm" => helm,
                _ => continue,
            };
            a.effects.push(HeroEffectDef::SurrenderDiscount { bp });
        }
        let r = compile(p).unwrap();
        derive_battle_hero(&details(&r), BattleBonuses::NONE, &r)
            .unwrap()
            .surrender_discount_bp
    };
    // The eye once although two are worn, plus the helm (a part of the worn circle): they add
    // (batch 1b R4: 20 % + 10 % + 10 % = 40 %).
    assert_eq!(discount(1000, 2000), 3000);
    assert_eq!(discount(9000, 2000), 10_000);
}

// covers: HER-BAT-004
#[test]
fn damage_bonuses_sum_skills_artifacts_and_specialty() {
    let r = damage_ruleset("t:archery", 500);
    let d = HeroDetails {
        level: 10,
        experience: xp(&r, 10),
        ..details(&r)
    };
    let bonuses = |ranged, melee, reduction| DamageBonuses {
        ranged: Rate::bp(ranged),
        melee: Rate::bp(melee),
        reduction: Rate::bp(reduction),
    };
    // Basic Archery 10 % grown by 5 % of itself per level (×1.5 at level 10) and the eye once
    // although two are worn; the specialty's own melee 1 %; the helm's 90 % (a part of the
    // worn circle). The loop needs Luck.
    let derive = |d: &HeroDetails| {
        derive_battle_hero(d, BattleBonuses::NONE, &r)
            .unwrap()
            .damage
    };
    assert_eq!(derive(&d), bonuses(1500 + 500, 100, 9000));
    // Advanced Offense 20 % (no specialty for it); Expert Armorer's 15 % takes the reduction
    // past 100 %, so it stops there; with Luck the loop's 20 % counts.
    let mut more = d.clone();
    more.skills.extend([
        (skill(&r, "t:offense"), 2),
        (skill(&r, "t:armorer"), 3),
        (skill(&r, "t:luck"), 1),
    ]);
    assert_eq!(
        derive(&more),
        bonuses(1500 + 500 + 2000, 2000 + 100, 10_000)
    );
    // An Offense specialist: Archery does not grow now, the artifacts never do; a growth of
    // 655.35 % per level at level 3 gives 2000 + floor(2000 · 196 605 / 10 000) = 41 321; at
    // level 10 the sum saturates.
    let r = damage_ruleset("t:offense", 65_535);
    let fast = HeroDetails {
        level: 3,
        experience: xp(&r, 3),
        ..more.clone()
    };
    let grown = derive_battle_hero(&fast, BattleBonuses::NONE, &r)
        .unwrap()
        .damage;
    assert_eq!(grown, bonuses(1000 + 500 + 2000, 41_321 + 100, 10_000));
    let saturated = HeroDetails {
        level: 10,
        experience: xp(&r, 10),
        ..more
    };
    assert_eq!(
        derive_battle_hero(&saturated, BattleBonuses::NONE, &r)
            .unwrap()
            .damage
            .melee
            .bp,
        u32::from(u16::MAX)
    );
}

// covers: HER-BAT-005
#[test]
fn artillery_and_first_aid_make_the_hero_command_its_war_machines() {
    // Artillery: levels 1 to 3 with one shot and 50 %, two and 75 %, two and 100 % (the base
    // pack's values); First Aid: +100/200/300 % of the tent's largest heal. `t:kit` (worn) brings
    // Basic, one shot at 90 % and +50 % heal as an artifact could. The specialty grows First Aid by 5 % of itself
    // per level (an Artillery specialty would grow nothing; one specialty per skill only).
    let mut p = effect_pack();
    for s in &mut p.skills {
        match s.key.to_string().as_str() {
            "t:artillery" => {
                s.levels =
                    [(1, 1, 5000), (2, 2, 7500), (3, 2, 10_000)].map(|(level, shots, chance)| {
                        vec![HeroEffectDef::Artillery {
                            level,
                            shots,
                            double_damage_chance_bp: chance,
                        }]
                    });
            }
            "t:first_aid" => {
                s.levels = [10_000, 20_000, 30_000]
                    .map(|heal_bp| vec![HeroEffectDef::FirstAid { heal_bp }]);
            }
            _ => {}
        }
    }
    p.heroes[0].specialty.push(HeroEffectDef::SkillSpecialty {
        skill: key("t:first_aid"),
        bp_per_level: 500,
    });
    let without_kit = compile(p.clone()).unwrap();
    for a in &mut p.artifacts {
        if a.key.to_string() == "t:kit" {
            a.effects = vec![
                HeroEffectDef::Artillery {
                    level: 1,
                    shots: 1,
                    double_damage_chance_bp: 9000,
                },
                HeroEffectDef::FirstAid { heal_bp: 5000 },
            ];
        }
    }
    let r = compile(p).unwrap();
    let control = |r: &Ruleset, level: u8, artillery: Option<u8>, first_aid: Option<u8>| {
        let mut d = HeroDetails {
            level,
            experience: xp(r, level),
            ..details(r)
        };
        d.skills
            .extend(artillery.map(|l| (skill(r, "t:artillery"), l)));
        d.skills
            .extend(first_aid.map(|l| (skill(r, "t:first_aid"), l)));
        let machines = derive_battle_hero(&d, BattleBonuses::NONE, r)
            .unwrap()
            .war_machines;
        (
            machines
                .ballista
                .map(|b| (b.level, b.shots, b.double_damage_chance_bp)),
            machines.tent.map(|t| t.heal_bonus.bp),
        )
    };
    assert_eq!(control(&without_kit, 20, None, None), (None, None));
    assert_eq!(
        control(&without_kit, 20, Some(1), None),
        (Some((1, 1, 5000)), None)
    );
    assert_eq!(
        control(&without_kit, 20, Some(2), None).0,
        Some((2, 2, 7500))
    );
    assert_eq!(
        control(&without_kit, 20, Some(3), None).0,
        Some((3, 2, 10_000))
    );
    // First Aid at level 1: +5 % of itself; Expert at level 10: 300 % × 1.5 = 450 % (the
    // executable's 1 + 3 × (1 + 0.05 × 10) = 5.5 times the tent's 25, 137).
    assert_eq!(
        control(&without_kit, 1, None, Some(1)),
        (None, Some(10_500))
    );
    assert_eq!(control(&without_kit, 10, None, Some(3)).1, Some(45_000));
    // With the kit: the highest level, the most shots and the highest chance of all sources;
    // heal bonuses add up, the artifact's not grown.
    assert_eq!(
        control(&r, 20, None, None),
        (Some((1, 1, 9000)), Some(5000))
    );
    assert_eq!(control(&r, 20, Some(2), None).0, Some((2, 2, 9000)));
    assert_eq!(control(&r, 20, Some(3), None).0, Some((3, 2, 10_000)));
    assert_eq!(control(&r, 10, None, Some(3)).1, Some(45_000 + 5000));
    // Beyond `u16`: level 74, the highest (HER-EXP-002).
    assert_eq!(
        control(&r, 74, None, Some(3)).1,
        Some(30_000 + 30_000 * 500 * 74 / 10_000 + 5000)
    );
}

// covers: HER-BAT-018
#[test]
fn ballistics_makes_the_hero_command_its_catapult() {
    // E04c T6 (BAT-Q43): the skill's level, the highest of all sources; `t:logistics` stands in
    // for Ballistics, `t:kit` brings Advanced as an artifact could.
    let mut p = effect_pack();
    for s in &mut p.skills {
        if s.key.to_string() == "t:logistics" {
            s.levels = [1, 2, 3].map(|level| vec![HeroEffectDef::Ballistics { level }]);
        }
    }
    let plain = compile(p.clone()).unwrap();
    for a in &mut p.artifacts {
        if a.key.to_string() == "t:kit" {
            a.effects = vec![HeroEffectDef::Ballistics { level: 2 }];
        }
    }
    let with_kit = compile(p).unwrap();
    let level = |r: &Ruleset, skill_level: Option<u8>| {
        let mut d = details(r);
        d.skills
            .extend(skill_level.map(|l| (skill(r, "t:logistics"), l)));
        derive_battle_hero(&d, BattleBonuses::NONE, r)
            .unwrap()
            .war_machines
            .catapult
            .map(|c| c.level)
    };
    assert_eq!(level(&plain, None), None);
    for l in 1..=3 {
        assert_eq!(level(&plain, Some(l)), Some(l));
    }
    assert_eq!(level(&with_kit, None), Some(2));
    assert_eq!(level(&with_kit, Some(1)), Some(2));
    assert_eq!(level(&with_kit, Some(3)), Some(3));
}

/// The test pack plus stack statistics: `t:squire` (level 2, alive) upgrades into `t:knight`;
/// the combination `t:circle` +25 % hit points of living creatures, its parts `t:band` +1 hit
/// point and +1 speed for all and `t:helm` +5 attack for squires; `t:eye` +1 hit point for all;
/// `t:hook` −1 speed for all; the specialty a squire specialty (+5 % attack and defense per two
/// levels, +1 speed).
fn stat_ruleset() -> Ruleset {
    use h3_content::{CreatureFlag, CreatureSelector, CreatureStat};
    let all = CreatureSelector::All;
    let squires = CreatureSelector::Creature(key("t:squire"));
    let stat = |creatures, stat, amount| HeroEffectDef::CreatureStat {
        creatures,
        stat,
        amount,
    };
    let mut p = pack();
    let mut squire = creature("t:squire", &["alive"]);
    squire.info.level = 2;
    squire.info.upgrades = vec![key("t:knight")];
    let mut knight = creature("t:knight", &["alive"]);
    squire.speed = 5;
    knight.speed = 5;
    p.creatures.extend([squire, knight]);
    for a in &mut p.artifacts {
        a.effects = match a.key.to_string().as_str() {
            "t:circle" => vec![HeroEffectDef::CreatureStatPercent {
                creatures: CreatureSelector::Flag(CreatureFlag::Alive),
                stat: CreatureStat::HitPoints,
                bp: 2500,
            }],
            "t:band" => vec![
                stat(all.clone(), CreatureStat::HitPoints, 1),
                stat(all.clone(), CreatureStat::Speed, 1),
            ],
            "t:helm" => vec![stat(squires.clone(), CreatureStat::Attack, 5)],
            "t:eye" => vec![stat(all.clone(), CreatureStat::HitPoints, 1)],
            "t:hook" => vec![stat(all.clone(), CreatureStat::Speed, -1)],
            _ => continue,
        };
    }
    p.heroes[0].specialty = vec![HeroEffectDef::CreatureSpecialty {
        creature: key("t:squire"),
        bp_per_step: 500,
        speed: 1,
    }];
    compile(p).unwrap()
}

// covers: HER-BAT-008
#[test]
fn stack_statistics_are_summed_per_creatures_statistic_and_operation() {
    use h3_content::{CreatureFlag, CreatureSelector, CreatureStat};
    use h3_contracts::StatOp;
    let r = stat_ruleset();
    let squires = CreatureSelector::Creature(r.creature_by_key("t:squire").unwrap());
    let effect = |creatures, stat, op, amount| BattleEffect::StackStat {
        creatures,
        stat,
        op,
        amount,
    };
    let specialty = |bp| {
        [
            effect(squires, CreatureStat::Attack, StatOp::PercentBp, bp),
            effect(squires, CreatureStat::Defense, StatOp::PercentBp, bp),
            effect(squires, CreatureStat::Speed, StatOp::Add, 1),
        ]
    };
    // The circle's share; band and one eye +2 hit points (the second eye counts not); band and
    // hook cancel in speed; the helm's +5 attack. Level 5: two full steps of the squire's level
    // 2, +10 % attack and defense; the speed in any case.
    let mut d = details(&r);
    d.level = 5;
    d.experience = xp(&r, 5);
    let mut want = vec![
        effect(
            CreatureSelector::Flag(CreatureFlag::Alive),
            CreatureStat::HitPoints,
            StatOp::PercentBpDown,
            2500,
        ),
        effect(
            CreatureSelector::All,
            CreatureStat::HitPoints,
            StatOp::Add,
            2,
        ),
        effect(squires, CreatureStat::Attack, StatOp::Add, 5),
    ];
    want.extend(specialty(1000));
    assert_eq!(
        derive_battle_hero(&d, BattleBonuses::NONE, &r)
            .unwrap()
            .effects,
        want
    );
    // Level 1 is no full step: only the speed.
    d.level = 1;
    want.truncate(3);
    want.push(specialty(0)[2]);
    assert_eq!(
        derive_battle_hero(&d, BattleBonuses::NONE, &r)
            .unwrap()
            .effects,
        want
    );
    // At level 74, the highest (HER-EXP-002), 37 steps of 5 %; the largest growth per step at
    // level 1 of a level-1 creature, whose specialty without speed gives none, saturates at
    // i16::MAX basis points.
    d.level = 74;
    d.experience = xp(&r, 74);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(hero.effects.get(3..), Some(&specialty(18_500)[..]));
    let mut p = pack();
    p.heroes[0].specialty = vec![HeroEffectDef::CreatureSpecialty {
        creature: key("t:peasant"),
        bp_per_step: u16::MAX,
        speed: 0,
    }];
    let r = compile(p).unwrap();
    let peasants = CreatureSelector::Creature(r.creature_by_key("t:peasant").unwrap());
    assert_eq!(
        derive_battle_hero(&details(&r), BattleBonuses::NONE, &r)
            .unwrap()
            .effects,
        [CreatureStat::Attack, CreatureStat::Defense].map(|stat| effect(
            peasants,
            stat,
            StatOp::PercentBp,
            i16::MAX
        ))
    );
}

// covers: HER-BAT-009
#[test]
fn stack_trait_effects_are_kept_once_per_kind_and_creatures() {
    use h3_content::{CreatureFlag, CreatureSelector};
    let alive = CreatureSelector::Flag(CreatureFlag::Alive);
    let shooters = CreatureSelector::Flag(CreatureFlag::Shooter);
    let regeneration = |creatures, hit_points| HeroEffectDef::Regeneration {
        creatures,
        hit_points,
    };
    let mut p = pack();
    for a in &mut p.artifacts {
        a.effects = match a.key.to_string().as_str() {
            "t:circle" => vec![regeneration(alive.clone(), 50)],
            "t:band" => vec![
                HeroEffectDef::NoRangePenalty {
                    creatures: shooters.clone(),
                },
                HeroEffectDef::ShootWhenAdjacent {
                    creatures: shooters.clone(),
                },
            ],
            "t:helm" => vec![regeneration(alive.clone(), 70)],
            "t:eye" => vec![
                HeroEffectDef::NoRangePenalty {
                    creatures: shooters.clone(),
                },
                regeneration(CreatureSelector::All, 10),
            ],
            _ => continue,
        };
    }
    let r = compile(p).unwrap();
    let (alive, shooters) = (
        CreatureSelector::Flag(CreatureFlag::Alive),
        CreatureSelector::Flag(CreatureFlag::Shooter),
    );
    // The helm's 70 beats the circle's 50 for the same creatures; the eye's second no range
    // penalty is dropped, its regeneration for all creatures kept.
    assert_eq!(
        derive_battle_hero(&details(&r), BattleBonuses::NONE, &r)
            .unwrap()
            .effects,
        [
            BattleEffect::Regeneration {
                creatures: alive,
                hit_points: 70
            },
            BattleEffect::NoRangePenalty {
                creatures: shooters
            },
            BattleEffect::ShootWhenAdjacent {
                creatures: shooters
            },
            BattleEffect::Regeneration {
                creatures: CreatureSelector::All,
                hit_points: 10
            },
        ]
    );
}

// covers: HER-BAT-010
#[test]
fn alignment_groups_are_kept_once_each() {
    use h3_content::FactionDef;
    use h3_contracts::FactionGroup;
    let mut p = pack();
    for f in ["t:vale", "t:marsh"] {
        p.factions.push(FactionDef {
            key: key(f),
            name: "Faction".into(),
            native_terrain: None,
        });
    }
    let group = |keys: &[&str]| HeroEffectDef::AlignmentGroup {
        factions: keys.iter().map(|k| key(k)).collect(),
    };
    for a in &mut p.artifacts {
        a.effects = match a.key.to_string().as_str() {
            "t:circle" | "t:helm" => vec![group(&["t:town", "t:vale"])],
            "t:eye" => vec![group(&["t:vale", "t:marsh"])],
            _ => continue,
        };
    }
    let r = compile(p).unwrap();
    let id = |i| h3_content::FactionId::from_index(i).unwrap();
    // The circle's and its part's equal groups once, with the circle as their source, then the
    // eye's (CLT-Q40).
    let source = |k| h3_contracts::EffectSource::Artifact(art(&r, k).artifact);
    assert_eq!(
        derive_battle_hero(&details(&r), BattleBonuses::NONE, &r)
            .unwrap()
            .effects,
        [([0, 1], "t:circle"), ([1, 2], "t:eye")].map(|(ids, k)| BattleEffect::AlignmentGroup {
            factions: FactionGroup::new(&ids.map(id)).unwrap(),
            source: source(k),
        })
    );
    // At most 16 factions in a group.
    assert_eq!(FactionGroup::new(&[id(0); 17]), None);
    assert_eq!(
        FactionGroup::new(&[id(2), id(0)]).unwrap().factions(),
        [id(2), id(0)]
    );
}

/// The test pack with magic: a second school `t:fire`; Wisdom gives air mastery 1/2/3 and
/// Logistics a spell-damage bonus of 5/10/15 % for every spell (as Sorcery); the book gives a
/// spell book; `t:band` (a part of `t:circle`) fire mastery 2 and +50 % fire damage, `t:helm`
/// (another part) +25 % for `t:bolt`, `t:eye` +50 % air damage, `t:hook` +1 % for every spell
/// and 5 % magic resistance; Logistics also gives 5/10/20 % magic resistance (as Resistance);
/// the specialty grows Logistics by 5 % per level and is a `t:bolt` specialty of 3 % per level.
fn magic_ruleset() -> Ruleset {
    compile(magic_pack()).unwrap()
}

/// The pack of [`magic_ruleset`].
fn magic_pack() -> ContentPack {
    use h3_content::SpellScope;
    let mut p = pack();
    p.spell_schools.push(SpellSchoolDef {
        key: key("t:fire"),
        name: "Fire".into(),
        protection_rank: 0,
    });
    for s in &mut p.skills {
        match s.key.to_string().as_str() {
            "t:wisdom" => {
                s.levels = [1, 2, 3].map(|level| {
                    vec![HeroEffectDef::SchoolMastery {
                        school: key("t:air"),
                        level,
                    }]
                });
            }
            "t:logistics" => {
                s.levels = [(500, 500), (1000, 1000), (1500, 2000)].map(|(bp, resistance)| {
                    vec![
                        HeroEffectDef::SpellDamage {
                            scope: SpellScope::All,
                            bp,
                        },
                        HeroEffectDef::MagicResistance { bp: resistance },
                    ]
                });
            }
            _ => {}
        }
    }
    let damage = |scope, bp| HeroEffectDef::SpellDamage { scope, bp };
    for a in &mut p.artifacts {
        a.effects = match a.key.to_string().as_str() {
            "t:book" => vec![HeroEffectDef::SpellBook],
            "t:band" => vec![
                HeroEffectDef::SchoolMastery {
                    school: key("t:fire"),
                    level: 2,
                },
                damage(SpellScope::School(key("t:fire")), 5000),
            ],
            "t:helm" => vec![
                damage(SpellScope::Spell(key("t:bolt")), 2500),
                HeroEffectDef::SpellDuration { rounds: 2 },
            ],
            "t:eye" => vec![
                damage(SpellScope::School(key("t:air")), 5000),
                HeroEffectDef::SpellDuration { rounds: 3 },
            ],
            "t:hook" => vec![
                damage(SpellScope::All, 100),
                HeroEffectDef::MagicResistance { bp: 500 },
            ],
            _ => continue,
        };
    }
    p.heroes[0].specialty = vec![
        HeroEffectDef::SkillSpecialty {
            skill: key("t:logistics"),
            bp_per_level: 500,
        },
        HeroEffectDef::SpellSpecialty {
            spell: key("t:bolt"),
            bp_per_level: 300,
        },
    ];
    p
}

// covers: HER-BAT-011, HER-BAT-012, HER-BAT-013, HER-BAT-014
#[test]
fn magic_and_spell_bonuses_are_derived() {
    use h3_content::{SchoolId, SpellScope};
    let r = magic_ruleset();
    let mut d = details(&r);
    d.level = 10;
    d.experience = xp(&r, 10);
    d.skills
        .extend([(skill(&r, "t:wisdom"), 2), (skill(&r, "t:logistics"), 3)]);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    // The book gives the known spells; air from Wisdom, fire from the band: every air spell at
    // Advanced (the ability has no school); mana as given.
    let air = |level| {
        ["t:bolt", "t:portal", "t:titan"]
            .map(|k| (spell_id(&r, k), level))
            .to_vec()
    };
    assert_eq!(
        hero.magic,
        BattleMagic {
            // In spell order (HER-SPL-002), not in the order learned.
            spell_book: Some(vec![spell_id(&r, "t:bolt"), spell_id(&r, "t:portal")]),
            masteries: air(2),
            mana: u16::MAX,
            max_mana: 0,
            eagle_eye: None,
        }
    );
    // Every spell: Expert Logistics 15 % grown by 5 % x 10 levels (22.5 %) plus the hook's 1 %;
    // then bolt, fire and air in the order of the artifact types, as the original's getters add
    // them (the eye once); then the specialty, 3 % per level at level 10.
    let bolt = spell_id(&r, "t:bolt");
    assert_eq!(
        hero.effects,
        vec![
            BattleEffect::SpellDamage {
                scope: SpellScope::All,
                rate: Rate::bp(2350),
            },
            BattleEffect::SpellDamage {
                scope: SpellScope::Spell(bolt),
                rate: Rate::bp(2500),
            },
            BattleEffect::SpellDamage {
                scope: SpellScope::School(SchoolId::from_raw(1)),
                rate: Rate::bp(5000),
            },
            BattleEffect::SpellDamage {
                scope: SpellScope::School(SchoolId::from_raw(0)),
                rate: Rate::bp(5000),
            },
            BattleEffect::SpellSpecialty {
                spell: bolt,
                bp_per_level: 300,
                level: 10,
            },
            // Expert Logistics' 20 % grown by 50 %, then the hook's 5 % (HER-BAT-013).
            BattleEffect::MagicResistance {
                rate: Rate::bp(3000)
            },
            BattleEffect::MagicResistance {
                rate: Rate::bp(500)
            },
            // The helm's 2 and the eye's 3 rounds, the eye once (HER-BAT-014).
            BattleEffect::SpellDuration { rounds: 5 },
        ]
    );
    // Without the book no spell book; the highest mastery counts; an empty book is a book.
    let mut d2 = d.clone();
    take_off(&mut d2.worn, art(&r, "t:book"));
    let plain = derive_battle_hero(&d2, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(plain.magic.spell_book, None);
    d2.skills.retain(|&(s, _)| s != skill(&r, "t:wisdom"));
    d2.skills.push((skill(&r, "t:wisdom"), 1));
    put_on(&r, &mut d2.worn, art(&r, "t:book"));
    d2.spells.clear();
    let novice = derive_battle_hero(&d2, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(novice.magic.masteries, air(1));
    assert_eq!(novice.magic.spell_book, Some(vec![]));
}

// covers: HER-SPL-002, HER-SPL-003, HER-ART-003, HER-BAT-011
#[test]
fn available_spells_and_masteries_come_from_the_details() {
    let r = magic_ruleset();
    let id = |k| spell_id(&r, k);
    let scroll_of = |k| ArtifactInstance::scroll(art(&r, "t:scroll").artifact, id(k));
    let bare = HeroDetails {
        skills: vec![],
        worn: wearing(&r, &[]),
        backpack: vec![],
        spells: vec![id("t:portal")],
        ..details(&r)
    };
    let have = |worn: &[ArtifactInstance]| {
        let d = HeroDetails {
            worn: wearing(&r, worn),
            ..bare.clone()
        };
        available_spells(&d, &r).unwrap()
    };
    // The learned spells; a worn scroll adds its spell, one carried does not.
    assert_eq!(have(&[]), [id("t:portal")]);
    assert_eq!(have(&[scroll_of("t:bolt")]), [id("t:bolt"), id("t:portal")]);
    let carried = HeroDetails {
        backpack: vec![scroll_of("t:bolt")],
        ..bare.clone()
    };
    assert_eq!(available_spells(&carried, &r), Ok(vec![id("t:portal")]));
    // The tome every air spell, the crown every level-1 spell, both without the ability and
    // without the spell only a grant naming it gives; the wand names it. Each spell once.
    let both = [id("t:bolt"), id("t:portal")];
    assert_eq!(have(&[art(&r, "t:tome")]), both);
    assert_eq!(have(&[art(&r, "t:crown")]), both);
    assert_eq!(have(&[art(&r, "t:crown"), art(&r, "t:tome")]), both);
    assert_eq!(have(&[art(&r, "t:wand")]), [id("t:portal"), id("t:titan")]);
    // Masteries: none without a school; the wand raises the bolt to Expert; with Advanced air
    // (Wisdom) every air spell at Advanced, the bolt still at Expert, whether the hero has the
    // spell or not.
    let wand = HeroDetails {
        worn: wearing(&r, &[art(&r, "t:wand")]),
        ..bare.clone()
    };
    assert_eq!(spell_masteries(&bare, &r), Ok(vec![]));
    assert_eq!(spell_masteries(&wand, &r), Ok(vec![(id("t:bolt"), 3)]));
    let wise = HeroDetails {
        skills: vec![(skill(&r, "t:wisdom"), 2)],
        ..wand.clone()
    };
    assert_eq!(
        spell_masteries(&wise, &r),
        Ok(vec![
            (id("t:bolt"), 3),
            (id("t:portal"), 2),
            (id("t:titan"), 2)
        ])
    );
    // The battle hero's book holds them with a worn book.
    let booked = HeroDetails {
        worn: wearing(&r, &[art(&r, "t:wand"), art(&r, "t:book")]),
        ..wise
    };
    let hero = derive_battle_hero(&booked, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(
        hero.magic.spell_book,
        Some(vec![id("t:portal"), id("t:titan")])
    );
    assert_eq!(hero.magic.masteries, spell_masteries(&booked, &r).unwrap());
    // Invalid details are reported.
    let wrong = HeroDetails { level: 0, ..bare };
    assert_eq!(available_spells(&wrong, &r), Err(DetailsError::LevelZero));
    assert_eq!(spell_masteries(&wrong, &r), Err(DetailsError::LevelZero));
}

// covers: HER-BAT-008
#[test]
fn more_battle_effects_than_the_seam_holds_are_an_error() {
    use h3_content::{CreatureFlag, CreatureSelector, CreatureStat};
    // 16 distinct statistic effects on each of the circle, its three parts and the eye: 80.
    let mut keys = CreatureFlag::ALL
        .into_iter()
        .flat_map(|flag| CreatureStat::ALL.map(|stat| (flag, stat)));
    let mut p = pack();
    for a in &mut p.artifacts {
        if ["t:circle", "t:band", "t:loop", "t:helm", "t:eye"].contains(&a.key.to_string().as_str())
        {
            a.effects = keys
                .by_ref()
                .take(16)
                .map(|(flag, stat)| HeroEffectDef::CreatureStat {
                    creatures: CreatureSelector::Flag(flag),
                    stat,
                    amount: 1,
                })
                .collect();
        }
    }
    let r = compile(p).unwrap();
    let error = derive_battle_hero(&details(&r), BattleBonuses::NONE, &r).unwrap_err();
    assert_eq!(error, DetailsError::TooManyBattleEffects);
    assert_eq!(error.to_string(), "too many battle effects");
    // Without the eye's 16: 64, the limit.
    let mut d = details(&r);
    take_off(&mut d.worn, art(&r, "t:eye"));
    assert_eq!(
        derive_battle_hero(&d, BattleBonuses::NONE, &r)
            .unwrap()
            .effects
            .len(),
        64
    );
}

proptest! {
    // covers: HER-BAT-001, HER-BAT-002, HER-BAT-003, HER-BAT-004, HER-ADV-008
    #[test]
    fn derivation_succeeds_exactly_for_valid_details_and_stays_in_limits(
        worn in proptest::collection::vec(0u16..10, 0..8),
        // A swap of two positions makes some placements invalid.
        swap in proptest::option::of((0usize..9, 0usize..9)),
        skills in proptest::collection::vec((0u16..10, 1u8..=3), 0..3),
        primary in proptest::array::uniform4(0u8..=100),
        // E08 T60a: the battle bonuses join the morale and luck sums (HER-ADV-008); since E08
        // T115a an input, with once-marks of their own amounts (unique marks: the adventure's
        // list).
        (morale, luck) in (any::<i8>(), any::<i8>()),
        once in proptest::collection::btree_map(any::<u8>(), (any::<i8>(), any::<i8>()), 0..16),
    ) {
        let r = morale_ruleset();
        let listed: Vec<ArtifactInstance> =
            worn.iter().map(|&a| ArtifactTypeId::from_raw(a).into()).collect();
        let mut worn = wearing(&r, &listed);
        if let Some((i, j)) = swap {
            worn.swap(i, j);
        }
        let d = HeroDetails {
            primary,
            skills: skills.iter().map(|&(s, l)| (SkillId::from_raw(s), l)).collect(),
            worn,
            ..details(&r)
        };
        let once: Vec<VisitBonus> = once
            .into_iter()
            .map(|(mark, (morale, luck))| VisitBonus { mark, morale, luck })
            .collect();
        let bonuses = BattleBonuses {
            morale,
            luck,
            once: &once,
            ..BattleBonuses::NONE
        };
        let derived = derive_battle_hero(&d, bonuses, &r);
        prop_assert_eq!(derived.is_ok(), validate(&d, &r).is_ok());
        if let Ok(hero) = derived {
            let values = [hero.attack, hero.defense, hero.power, hero.knowledge];
            for (value, min) in values.into_iter().zip([0, 0, 1, 1]) {
                prop_assert!((min..=99).contains(&value));
            }
            prop_assert!(hero.tactics <= 3);
            prop_assert!(hero.damage.reduction.bp <= 10_000);
            // Within the seam's limit (HER-BAT-008), and at most one morale or luck effect per
            // kind, affected sides and source (HER-BAT-003): since CLT-Q40 each source keeps its
            // own effect, so the sum is no longer one per kind and sides (CI on 2030ef5: 13).
            prop_assert!(hero.effects.len() <= h3_contracts::MAX_BATTLE_EFFECTS);
            let keys: Vec<_> = hero
                .effects
                .iter()
                .filter_map(|e| match *e {
                    BattleEffect::Morale { affects, source, .. } => Some((0, affects, source)),
                    BattleEffect::Luck { affects, source, .. } => Some((1, affects, source)),
                    BattleEffect::MoraleAtMost { affects, source, .. } => Some((2, affects, source)),
                    BattleEffect::LuckAtMost { affects, source, .. } => Some((3, affects, source)),
                    _ => None,
                })
                .collect();
            for (i, key) in keys.iter().enumerate() {
                prop_assert!(!keys[..i].contains(key), "{:?} twice", key);
            }
        }
    }
}

/// `p` compiled with the original's single-precision rates (quirk Q-0005).
fn original(p: ContentPack) -> Ruleset {
    Ruleset::compile(&[p], "t:original").unwrap()
}

// covers: HER-BAT-004, HER-BAT-005, HER-BAT-012, HER-BAT-013
#[test]
fn with_quirk_q0005_rates_carry_the_originals_single_precision_values() {
    // An Archery specialist at level 1 with Luck: Basic Archery's 10 % grown by 5 % in the
    // original's single precision, then the loop's 20 % and the eye's 5 % in the order of their
    // types, each sum stored as f32: one unit above f32(0.355). Offense's 10 % and the
    // specialty's 1 %, and the helm's 90 %, equal their basis points' single values: none of
    // their own.
    let d = |r: &Ruleset| {
        let mut d = details(r);
        d.skills
            .extend([(skill(r, "t:luck"), 1), (skill(r, "t:offense"), 1)]);
        d
    };
    let r = original(damage_pack("t:archery", 500));
    let damage = derive_battle_hero(&d(&r), BattleBonuses::NONE, &r)
        .unwrap()
        .damage;
    assert_eq!(
        damage.ranged,
        Rate {
            bp: 1050 + 2000 + 500,
            single: core::num::NonZeroU32::new(0x3eb5_c290),
        }
    );
    assert_eq!(damage.melee, Rate::bp(1100));
    assert_eq!(damage.reduction, Rate::bp(9000));
    // Without the quirk only the basis points.
    let r = damage_ruleset("t:archery", 500);
    let exact = derive_battle_hero(&d(&r), BattleBonuses::NONE, &r)
        .unwrap()
        .damage;
    assert_eq!(exact.ranged, Rate::bp(3550));
    // Expert Logistics (15 % to every spell, 20 % resistance) at level 10 (OPEN-QUESTIONS Q45's
    // example): 22.5 % in single precision is 0.2250000089…, above f32(0.225); with the hook's
    // 1 % the sum stays one unit above f32(0.235). The resistance's 30 % is f32(0.3).
    let r = original(magic_pack());
    let mut d = details(&r);
    d.level = 10;
    d.experience = xp(&r, 10);
    d.skills.push((skill(&r, "t:logistics"), 3));
    let effects = derive_battle_hero(&d, BattleBonuses::NONE, &r)
        .unwrap()
        .effects;
    assert_eq!(
        effects[0],
        BattleEffect::SpellDamage {
            scope: h3_content::SpellScope::All,
            rate: Rate {
                bp: 2350,
                single: core::num::NonZeroU32::new(0x3e70_a3d8),
            },
        }
    );
    assert!(effects.contains(&BattleEffect::MagicResistance {
        rate: Rate::bp(3000)
    }));
    // A First Aid specialist at level 23 with Expert First Aid: 300 % grown by 115 %, one unit
    // above f32(6.45).
    let mut p = effect_pack();
    for s in &mut p.skills {
        if s.key.to_string() == "t:first_aid" {
            s.levels =
                [10_000, 20_000, 30_000].map(|heal_bp| vec![HeroEffectDef::FirstAid { heal_bp }]);
        }
    }
    p.heroes[0].specialty = vec![HeroEffectDef::SkillSpecialty {
        skill: key("t:first_aid"),
        bp_per_level: 500,
    }];
    let r = original(p);
    let mut d = details(&r);
    d.level = 23;
    d.experience = xp(&r, 23);
    d.skills.push((skill(&r, "t:first_aid"), 3));
    let tent = derive_battle_hero(&d, BattleBonuses::NONE, &r)
        .unwrap()
        .war_machines
        .tent
        .unwrap();
    assert_eq!(
        tent.heal_bonus,
        Rate {
            bp: 64_500,
            single: core::num::NonZeroU32::new(0x40ce_6667),
        }
    );
}

/// The test pack with the hero's battle-time magic (E04b T8c, T8d): Luck stands for Eagle Eye
/// (40/50/60 %, spell levels 2/3/4), grown 5 % per level by the specialty; `t:eye` adds 5 % with
/// the skill only; `t:helm` (a part of `t:circle`), `t:circle` and `t:hook` have opening spells;
/// `t:storm` is a level-3 combat spell.
fn opening_pack() -> ContentPack {
    let mut p = pack();
    p.spells.push(SpellDef {
        level: 3,
        ..spell("t:storm", SpellCategory::Combat)
    });
    for s in &mut p.skills {
        if s.key.to_string() == "t:luck" {
            s.levels = [(4000, 2), (5000, 3), (6000, 4)]
                .map(|(bp, max_level)| vec![HeroEffectDef::EagleEye { bp, max_level }]);
        }
    }
    let opening = |spell: &str, mastery, power| HeroEffectDef::OpeningSpell {
        spell: key(spell),
        mastery,
        power,
    };
    for a in &mut p.artifacts {
        match a.key.to_string().as_str() {
            "t:eye" => {
                a.effects = vec![HeroEffectDef::EagleEye {
                    bp: 500,
                    max_level: 0,
                }];
                a.needs_skill = Some(key("t:luck"));
            }
            "t:helm" => a.effects = vec![opening("t:storm", 3, 50)],
            "t:circle" => a.effects = vec![opening("t:titan", 2, 10)],
            "t:hook" => {
                a.effects = vec![opening("t:bolt", 3, 50), opening("t:titan", 3, 50)];
            }
            _ => {}
        }
    }
    p.heroes[0].specialty = vec![HeroEffectDef::SkillSpecialty {
        skill: key("t:luck"),
        bp_per_level: 500,
    }];
    p
}

// covers: HER-BAT-017, HER-SPL-004
#[test]
fn opening_spells_and_eagle_eye_are_derived() {
    for r in [compile(opening_pack()).unwrap(), original(opening_pack())] {
        let id = |k| spell_id(&r, k);
        let mut d = details(&r);
        d.level = 2;
        d.experience = xp(&r, 2);
        d.skills.push((skill(&r, "t:luck"), 1));
        let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
        // In the order of the artifact types, whatever the positions worn: the helm (a part of the
        // circle), the circle, then the hook's two in their order (HER-BAT-017).
        let opening = |spell, mastery, power| BattleEffect::OpeningSpell {
            spell,
            mastery,
            power,
        };
        let expected = vec![
            opening(id("t:storm"), 3, 50),
            opening(id("t:titan"), 2, 10),
            opening(id("t:bolt"), 3, 50),
            opening(id("t:titan"), 3, 50),
        ];
        assert_eq!(hero.effects, expected);
        let mut moved = d.clone();
        moved.worn.swap(1, 2);
        moved.worn.swap(3, 5);
        assert_eq!(
            derive_battle_hero(&moved, BattleBonuses::NONE, &r)
                .unwrap()
                .effects,
            expected
        );
        // Basic Eagle Eye's 40 % grown by 10 %, then the eye's 5 % once; the combat spells of
        // level 2 at most the hero has not learned (the bolt is learned, the portal an adventure
        // spell, the gaze an ability, the storm of level 3) (HER-SPL-004). In single precision
        // 44 % and 49 % are the basis points' own values.
        let eagle = hero.magic.eagle_eye.unwrap();
        assert_eq!(eagle.chance, Rate::bp(4900));
        assert_eq!(eagle.spells, vec![id("t:titan")]);
        // Expert at level 20: 60 % doubled and the eye's 5 %, at most 100 %; spells to level 4.
        let mut expert = d.clone();
        expert.level = 20;
        expert.experience = xp(&r, 20);
        expert.skills.retain(|&(s, _)| s != skill(&r, "t:luck"));
        expert.skills.push((skill(&r, "t:luck"), 3));
        expert.spells.clear();
        let eagle = derive_battle_hero(&expert, BattleBonuses::NONE, &r)
            .unwrap()
            .magic
            .eagle_eye
            .unwrap();
        assert_eq!(eagle.chance, Rate::bp(10_000));
        assert_eq!(
            eagle.spells,
            vec![id("t:bolt"), id("t:titan"), id("t:storm")]
        );
        // Without the skill the eye adds nothing: no Eagle Eye.
        let mut plain = d.clone();
        plain.skills.retain(|&(s, _)| s != skill(&r, "t:luck"));
        assert_eq!(
            derive_battle_hero(&plain, BattleBonuses::NONE, &r)
                .unwrap()
                .magic
                .eagle_eye,
            None
        );
    }
}

/// The effect pack with Offense standing for Intelligence (25/50/100 % more spell points); with
/// `specialist` the hero's specialty grows it by 5 % of itself per level (E08 T18b).
fn mana_pack(specialist: bool) -> ContentPack {
    let mut p = effect_pack();
    for s in &mut p.skills {
        if s.key.to_string() == "t:offense" {
            s.levels = [2500, 5000, 10_000].map(|bp| vec![HeroEffectDef::MaxMana { bp }]);
        }
    }
    if specialist {
        p.heroes[0].specialty = vec![HeroEffectDef::SkillSpecialty {
            skill: key("t:offense"),
            bp_per_level: 500,
        }];
    }
    p
}

// covers: HER-MAN-001
#[test]
fn the_maximum_spell_points_come_from_knowledge_and_intelligence() {
    let r = compile(mana_pack(false)).unwrap();
    // Knowledge as the battle hero's: the base and the worn artifacts', within the bounds.
    let d = details(&r);
    let knowledge = derive_battle_hero(&d, BattleBonuses::NONE, &r)
        .unwrap()
        .knowledge;
    assert_eq!(max_mana(&d, &r), 10 * u16::from(knowledge));
    let mut d = details(&r);
    d.worn.fill(None);
    d.primary[3] = 0;
    assert_eq!(max_mana(&d, &r), 10, "Knowledge counts at least 1");
    d.primary[3] = 8;
    assert_eq!(max_mana(&d, &r), 80);
    let offense = skill(&r, "t:offense");
    for (level, points) in [(1, 100), (2, 120), (3, 160)] {
        d.skills.push((offense, level));
        assert_eq!(max_mana(&d, &r), points);
        d.skills.pop();
    }
    // A specialist at level 1 with Basic: 25 % grown by 5 % is 26.25 %, 101 of 80 × 1.2625;
    // with quirk Q-0005 the original's f32(0.2625) is below it: 100.
    d.skills.push((offense, 1));
    let r = compile(mana_pack(true)).unwrap();
    assert_eq!(max_mana(&d, &r), 101);
    let r = original(mana_pack(true));
    assert_eq!(max_mana(&d, &r), 100);
    // Without hero parameters (validation refuses them) Knowledge counts as given.
    let mut p = mana_pack(false);
    p.hero_params = None;
    let r = compile(p).unwrap();
    d.skills.clear();
    d.primary[3] = 0;
    assert_eq!(max_mana(&d, &r), 0);
}

/// The effect pack with Offense standing for Learning (5/10/15 % more experience); with
/// `specialist` the hero's specialty grows it by 5 % of itself per level (E08 T19a2a).
fn learning_pack(specialist: bool) -> ContentPack {
    let mut p = effect_pack();
    for s in &mut p.skills {
        if s.key.to_string() == "t:offense" {
            s.levels = [500, 1000, 1500].map(|bp| vec![HeroEffectDef::ExperienceGain { bp }]);
        }
    }
    if specialist {
        p.heroes[0].specialty = vec![HeroEffectDef::SkillSpecialty {
            skill: key("t:offense"),
            bp_per_level: 500,
        }];
    }
    p
}

// covers: HER-EXP-001
#[test]
fn learning_grows_the_experience_gained() {
    let r = compile(learning_pack(false)).unwrap();
    let mut d = details(&r);
    d.skills.clear();
    assert_eq!(gained_experience(&d, &r, 550), 550);
    // Batch 1b R5: 550 with Expert Learning, ⌊550 × 1.15⌋ = 632; Basic and Advanced.
    let offense = skill(&r, "t:offense");
    for (level, points) in [(1, 577), (2, 605), (3, 632)] {
        d.skills.push((offense, level));
        assert_eq!(gained_experience(&d, &r, 550), points);
        assert_eq!(
            gained_experience(&d, &original(learning_pack(false)), 550),
            points
        );
        d.skills.pop();
    }
    // A specialist at level 2 with Basic: 5 % grown by 10 % is 5.5 %, 211 of 200 × 1.055; with
    // quirk Q-0005 the original's f32(0.055) is below it: 210.
    d.skills.push((offense, 1));
    d.level = 2;
    let r = compile(learning_pack(true)).unwrap();
    assert_eq!(gained_experience(&d, &r, 200), 211);
    let r = original(learning_pack(true));
    assert_eq!(gained_experience(&d, &r, 200), 210);
    // With Q-0005 the base is a single-precision number even without Learning: 2^24 + 1 is 2^24.
    d.skills.clear();
    let big = (1 << 24) + 1;
    assert_eq!(gained_experience(&d, &r, big), big - 1);
    let r = compile(learning_pack(false)).unwrap();
    assert_eq!(gained_experience(&d, &r, big), big);
    // The gain saturates.
    d.skills.push((offense, 3));
    assert_eq!(gained_experience(&d, &r, u32::MAX), u32::MAX);
}

// covers: HER-ADV-001
#[test]
fn the_map_reads_attack_and_defense_as_the_battle_hero_has_them() {
    let r = compile(effect_pack()).unwrap();
    // The base, the worn artifacts' per copy (the combination `t:circle` with its parts but
    // `t:loop`, which needs a skill) and the specialty's, within the bounds: Defense
    // 0 + 1 - 5 + 2 + 3 + 3 + 1 is 5, Attack 99 and more is 99.
    let d = details(&r);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(attack_defense(&d, &r), (hero.attack, hero.defense));
    assert_eq!(attack_defense(&d, &r), (99, 5));
    let mut d = details(&r);
    d.worn = wearing(&r, &[art(&r, "t:band")]);
    d.primary = [3, 4, 1, 1];
    assert_eq!(attack_defense(&d, &r), (0, 0), "-5 each, at least 0");
    d.worn.fill(None);
    assert_eq!(attack_defense(&d, &r), (3, 5));
    // Without hero parameters (validation refuses them) the base values.
    let mut p = effect_pack();
    p.hero_params = None;
    let r = compile(p).unwrap();
    d.worn = wearing(&r, &[art(&r, "t:eye")]);
    assert_eq!(attack_defense(&d, &r), (3, 4));
}

// covers: HER-ADV-001
#[test]
fn the_map_reads_power_as_the_battle_hero_has_it() {
    let r = compile(effect_pack()).unwrap();
    let d = details(&r);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(power(&d, &r), hero.power);
    let mut d = details(&r);
    d.worn = wearing(&r, &[art(&r, "t:band")]);
    d.primary = [3, 4, 7, 1];
    let least = r.hero_params().unwrap().primary_min[PrimarySkill::Power.index()];
    assert_eq!(power(&d, &r), least.max(2), "7 - 5, at least the minimum");
    d.worn.fill(None);
    assert_eq!(power(&d, &r), 7);
    // Without hero parameters (validation refuses them) the base value.
    let mut p = effect_pack();
    p.hero_params = None;
    let r = compile(p).unwrap();
    d.worn = wearing(&r, &[art(&r, "t:band")]);
    assert_eq!(power(&d, &r), 7);
}

// covers: HER-ADV-001
#[test]
fn the_map_reads_the_four_primary_skills_as_the_battle_hero_has_them() {
    let r = compile(effect_pack()).unwrap();
    let d = details(&r);
    let hero = derive_battle_hero(&d, BattleBonuses::NONE, &r).unwrap();
    assert_eq!(
        primary_skills(&d, &r),
        [hero.attack, hero.defense, hero.power, hero.knowledge]
    );
    let (attack, defense) = attack_defense(&d, &r);
    assert_eq!(
        primary_skills(&d, &r)[..3],
        [attack, defense, power(&d, &r)]
    );
    // Without hero parameters (validation refuses them) the base values.
    let mut p = effect_pack();
    p.hero_params = None;
    let r = compile(p).unwrap();
    let mut d = details(&r);
    d.worn = wearing(&r, &[art(&r, "t:band")]);
    d.primary = [3, 4, 7, 1];
    assert_eq!(primary_skills(&d, &r), [3, 4, 7, 1]);
}

/// The effect pack with Offense standing for Diplomacy (a join bonus of 1/2/3) and `t:helm`
/// adding 2 (E08 T20a1).
fn join_pack() -> ContentPack {
    let mut p = effect_pack();
    for s in &mut p.skills {
        if s.key.to_string() == "t:offense" {
            s.levels = [1, 2, 3].map(|level| vec![HeroEffectDef::JoinBonus { level }]);
        }
    }
    for a in &mut p.artifacts {
        if a.key.to_string() == "t:helm" {
            a.effects = vec![HeroEffectDef::JoinBonus { level: 2 }];
        }
    }
    p
}

// covers: HER-ADV-002
#[test]
fn the_join_bonus_adds_the_levels_up_to_three() {
    let r = compile(join_pack()).unwrap();
    let mut d = details(&r);
    // The combination `t:circle` brings its part `t:helm`'s 2.
    assert_eq!(join_bonus(&d, &r), 2);
    d.worn.fill(None);
    assert_eq!(join_bonus(&d, &r), 0);
    let offense = skill(&r, "t:offense");
    for level in 1..=3 {
        d.skills = vec![(offense, level)];
        assert_eq!(join_bonus(&d, &r), level);
    }
    // An artifact type counts once, however many copies are worn; the sum at most 3.
    d.skills.clear();
    // Two helms (on the head and a misc position: the derivation reads every worn copy).
    d.worn[0] = Some(art(&r, "t:helm"));
    d.worn[3] = Some(art(&r, "t:helm"));
    assert_eq!(join_bonus(&d, &r), 2);
    d.skills = vec![(offense, 2)];
    assert_eq!(join_bonus(&d, &r), MAX_JOIN_BONUS);
}

// covers: HER-ADV-010
/// E09 T92d: a `creature_upgrade` specialty upgrades its creatures and their direct upgrades into
/// its target (not the target itself, not another creature); a hero without one upgrades
/// nothing; the battle hero reads nothing of it.
#[test]
fn an_upgrade_specialty_upgrades_its_creatures_and_their_upgrades() {
    let mut p = pack();
    p.creatures[0].info.upgrades = vec![key("t:farmer")];
    p.creatures.push(creature("t:farmer", &[]));
    p.creatures.push(creature("t:elite", &[]));
    let plain = compile(p.clone()).unwrap();
    p.heroes[0].specialty = vec![HeroEffectDef::CreatureUpgrade {
        from: vec![key("t:peasant")],
        to: key("t:elite"),
    }];
    let r = compile(p).unwrap();
    let id = |r: &Ruleset, k: &str| r.creature_by_key(k).unwrap();
    let h = details(&r);
    let specialty = upgrade_specialty(&h, &r).unwrap();
    let targets = ["t:peasant", "t:farmer", "t:elite", "t:ballista"]
        .map(|k| specialty.upgrade_target(&r, id(&r, k)));
    let elite = Some(id(&r, "t:elite"));
    assert_eq!(targets, [elite, elite, None, None]);
    assert_eq!(upgrade_specialty(&details(&plain), &plain), None);
    assert_eq!(
        derive_battle_hero(&h, BattleBonuses::NONE, &r),
        derive_battle_hero(&details(&plain), BattleBonuses::NONE, &plain)
    );
}
