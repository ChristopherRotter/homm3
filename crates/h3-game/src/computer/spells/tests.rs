//! Tests of the computer's spell gains and skill values of a hero (E31 T2e): its caster record on
//! the game, a spell's gain, the hero's spell values per unit (CPU-STA-007), a school's value,
//! what the flag-set skill value reads and a University's value. On the crate's test core with
//! AI values, the original's 28 skill places (Air's masteries at its 15th), the gust a spell of
//! one AI kind worth 5 at every mastery and the market; the numbers come from an IEEE double model
//! of the reading (`E31-log.md` T2e).

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureRuleset, HeroOnMap, MarketParamsDef, StartingResourcesDef};
use h3_content::{
    ContentPack, CreatureTypeId, HeroEffect, Ruleset, SecondarySkillDef, SkillId, SpellId,
};
use h3_content_battle::{AbilityDef, SpellAi, SpellAiKind};
use h3_contracts::{ArmyStack, PlayerId};
use h3_heroes::{ArtifactInstance, HeroDetails, computer_skill_value};
use h3_kernel::arith::SignedX87;
use h3_towns::TownRuleset;

use super::super::skills::{self, school_value, university_tested};
use super::super::start;
use super::*;
use crate::tests::{adventure_pack, battle_part_with, core_pack, key, setup};

const RED: PlayerId = PlayerId::new(0);

/// The Air school's skill, at the original's place of Air Magic.
const AIR: SkillId = SkillId::from_raw(15);

/// The rules: the crate's test core with AI values (the imp 10, the gog 40, the cart 50), its four
/// skills followed by `t:s4` to `t:s17` (`t:s15` with Air's masteries Basic to Expert), the
/// market (gold its cost resource, worth 1; the resources' rate 0.1 at one Marketplace), 1 999 gold
/// at the start on difficulty 2, the gust
/// of the AI kind `kind` worth 5 at every mastery; with `machine` the cart a shooter with First Aid.
fn rules(kind: SpellAiKind, machine: bool) -> GameRuleset {
    rules_in("t:faithful", kind, machine)
}

/// [`rules`] in the profile `profile` (`t:fixed`: without the original computer's slips,
/// AI-QUIRK-1).
fn rules_in(profile: &str, kind: SpellAiKind, machine: bool) -> GameRuleset {
    rules_with(profile, kind, machine, |_| {})
}

/// [`rules_in`] with `edit` made to the pack last.
fn rules_with(
    profile: &str,
    kind: SpellAiKind,
    machine: bool,
    edit: impl FnOnce(&mut ContentPack),
) -> GameRuleset {
    let mut pack: ContentPack = core_pack(false);
    for (creature, ai) in pack.creatures.iter_mut().zip([10, 40, 50]) {
        creature.info.ai_value = ai;
    }
    if machine {
        pack.creatures[2].info.flags.push("shooter".into());
    }
    for i in 4..18 {
        let levels = if i == 15 {
            [1, 2, 3].map(|level| {
                vec![HeroEffect::SchoolMastery {
                    school: key("t:air"),
                    level,
                }]
            })
        } else {
            [vec![], vec![], vec![]]
        };
        pack.skills.push(SecondarySkillDef {
            key: key(&alloc::format!("t:s{i}")),
            name: "Skill".into(),
            levels,
        });
    }
    crate::computer::tests::with_slips(&mut pack);
    edit(&mut pack);
    let core = Arc::new(Ruleset::compile(&[pack], profile).unwrap());
    let mut adventure = adventure_pack(vec![88, 25], 2);
    adventure.params.as_mut().unwrap().market = Some(MarketParamsDef {
        cost: key("t:gold"),
        values: vec![(key("t:gold"), 1)],
        artifact_values: vec![(key("t:gold"), 1)],
        resources: vec![10; 10],
        artifacts: vec![10; 10],
        creatures: vec![10; 10],
    });
    adventure.starting_resources.push(StartingResourcesDef {
        human: vec![(key("t:gold"), 1999)],
        computer: vec![],
        computer_gold: [1, 1],
        computer_quarter: Vec::new(),
        computer_sevenths: 0,
        computer_movement: Vec::new(),
    });
    let part = AdventureRuleset::compile(&core, &[adventure]).unwrap();
    let battle = battle_part_with(&core, 7, |pack| {
        pack.spells[0].ai = SpellAi {
            kinds: SpellAiKinds::default().with(kind),
            values: [5; 4],
        };
        if machine {
            pack.creatures[2].abilities.push(AbilityDef::FirstAid {
                min_hp: 1,
                max_hp: 25,
            });
        }
    });
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(TownRuleset::empty(&core)),
    )
    .unwrap()
}

/// The crate's test game on `rules`: on difficulty 1 (2 000 gold) or, `poor`, 2 (1 999).
fn game(rules: &GameRuleset, poor: bool) -> GameState {
    let mut setup = setup();
    if poor {
        setup.difficulty = 2;
    }
    GameState::new(rules, &setup, 3).unwrap()
}

/// Red's hero with 10 gogs and these details: the spell book (with `book`), the gust learned,
/// Spell Power 3, Knowledge 2 (20 spell points at most), 8 left, `skills` at their levels.
fn caster(
    state: &GameState,
    rules: &GameRuleset,
    book: bool,
    skills: &[(SkillId, u8)],
) -> (HeroOnMap, HeroDetails) {
    let core = rules.core();
    let mut on_map = state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == RED)
        .unwrap()
        .clone();
    on_map.army = vec![ArmyStack {
        slot: 0,
        creature: CreatureTypeId::from_raw(1),
        count: 10,
    }];
    let mut details = state.hero(on_map.id).unwrap().clone();
    if book {
        details.worn[0] = Some(core.artifact_by_key("t:book").unwrap().into());
    }
    details.spells = vec![gust(rules)];
    details.primary = [1, 1, 3, 2];
    details.mana = 8;
    details.skills = skills.to_vec();
    (on_map, details)
}

fn gust(rules: &GameRuleset) -> SpellId {
    rules.core().spell_by_key("t:gust").unwrap()
}

// covers: CPU-SPL-001, CPU-STA-007
#[test]
fn a_heros_spell_values_per_unit_are_its_best_spell_with_one_more_of_each() {
    let rules = rules(SpellAiKind::Damage, false);
    let state = game(&rules, false);
    let (on_map, details) = caster(&state, &rules, true, &[(AIR, 1)]);
    let hero = Fighter {
        on_map: &on_map,
        details: &details,
    };
    let r = record(&state, &rules, hero);
    assert_eq!((r.strength, r.power, r.rounds, r.mana), (400, 3, 3, 20));
    // The gust at Basic costs 4: with 20 points, b = 5 × 4, X = 0.5, row 3, Y = 1.218, five casts
    // Z = 1.495: 400 × Y = 487. One more power: b = 25, X = 0.625, 400 × 1.3995 = 559: 72; one
    // more round: nothing (10 at least for the power); 50 points: still 487: 0 / 3, 10 at least.
    // With its 8 points two casts, Z = 0.765: 306; refilled 487, doubled (ten casts) 487.
    assert_eq!(
        gains(&rules, &r, 8),
        SpellGains {
            power: 72,
            rounds: 0,
            knowledge: 10,
            doubled: 181,
            refilled: 181,
        }
    );
    // With its maximum the refill is nothing; with twice it the doubling too.
    assert_eq!(
        (
            gains(&rules, &r, 20).refilled,
            gains(&rules, &r, 20).doubled
        ),
        (0, 0)
    );
    assert_eq!(gains(&rules, &r, 40).doubled, 0);
}

// covers: CPU-SPL-007
#[test]
fn a_spells_gain_is_its_value_less_the_best_of_its_damage_kinds() {
    let damage = rules(SpellAiKind::Damage, false);
    let state = game(&damage, false);
    let gain_of = |rules: &GameRuleset, book: bool, learned: bool| {
        let (on_map, mut details) = caster(&state, rules, book, &[(AIR, 1)]);
        if !learned {
            details.spells.clear();
        }
        let hero = Fighter {
            on_map: &on_map,
            details: &details,
        };
        gain(rules, &record(&state, rules, hero), gust(rules))
    };
    // Its own best (487) is the gust's value: 1; without it in the book its whole value.
    assert_eq!(gain_of(&damage, true, true), 1);
    assert_eq!(gain_of(&damage, true, false), 487);
    // No spell book: no power, no gain.
    assert_eq!(gain_of(&damage, false, true), 0);
    // An other spell's gain is its value: every stack (the gust aims at none) for 7 rounds, 5 ×
    // 400 × 7 / 700.
    let effect = rules(SpellAiKind::Effect, false);
    assert_eq!(gain_of(&effect, true, true), 20);
}

// covers: CPU-SKL-002
#[test]
fn a_school_is_worth_its_next_level_and_a_new_one_counts_at_expert() {
    let rules = rules(SpellAiKind::Damage, false);
    let state = game(&rules, false);
    let value = |skills: &[(SkillId, u8)], school: SkillId| {
        let (on_map, details) = caster(&state, &rules, true, skills);
        let hero = Fighter {
            on_map: &on_map,
            details: &details,
        };
        school_value(&state, &rules, hero, school)
    };
    // Basic to Advanced: the cost stays 4, b = 5 × 5: 559 - 487.
    assert_eq!(value(&[(AIR, 1)], AIR), 72);
    // None (cost 5, four casts, b = 15: 400 × 0.97125 = 388) to Expert (b = 30: 632).
    assert_eq!(value(&[], AIR), 244);
    // A school none of the spells is of.
    assert_eq!(value(&[(AIR, 1)], SkillId::from_raw(14)), 0);
}

// covers: CPU-SKL-002, CPU-SKL-003
/// AI-QUIRK-1 off (`t:fixed`, E31 T4d1a): a new school counts at Basic (survey §5.5 #17: the flag's
/// Expert); a University's value is the skills the hero may learn, the best first and only those
/// above 0, no more than its free slots and, with the gold's test, 2 000 gold apiece buys (#20:
/// the flag's sum of all).
#[test]
fn without_ai_quirk_1_a_new_school_and_a_university_are_their_rules() {
    let rules = rules_in("t:fixed", SpellAiKind::Damage, false);
    let state = game(&rules, false);
    let (on_map, details) = caster(&state, &rules, true, &[]);
    let hero = Fighter {
        on_map: &on_map,
        details: &details,
    };
    // None (388) to Basic (487); Basic to Advanced as with the flag.
    assert_eq!(school_value(&state, &rules, hero, AIR), 99);
    let (on_map, details) = caster(&state, &rules, true, &[(AIR, 1)]);
    let hero = Fighter {
        on_map: &on_map,
        details: &details,
    };
    assert_eq!(school_value(&state, &rules, hero, AIR), 72);
    // Dark 140 and Lore 80 with 2 000 gold: one bought, the best, in either order; untested, both
    // (seven slots free); a hero with one slot free, the best alone.
    let start = start::record(&state, &rules, RED);
    let gains = gains(&rules, &record(&state, &rules, hero), 8);
    let reads = skills::reads(&state, &rules, hero, &gains, &start);
    let offer = [2, 1, 15, 5].map(SkillId::from_raw);
    let reversed = [1, 2, 15, 5].map(SkillId::from_raw);
    let university = |hero, offer: &[SkillId], tested| {
        university_tested(&state, &rules, hero, &reads, (offer, tested))
    };
    assert_eq!(university(hero, &offer, true), 140);
    assert_eq!(university(hero, &reversed, true), 140);
    assert_eq!(university(hero, &offer, false), 220);
    let seven: Vec<(SkillId, u8)> = (6..13).map(|i| (SkillId::from_raw(i), 1)).collect();
    let (on_map, details) = caster(&state, &rules, true, &seven);
    let crowded = Fighter {
        on_map: &on_map,
        details: &details,
    };
    assert_eq!(university(crowded, &offer, false), 140);
}

// covers: CPU-SKL-001, CPU-SKL-003
#[test]
fn the_flag_set_path_reads_the_computers_values_and_a_university_sums_what_it_would_take() {
    let rules = rules(SpellAiKind::Damage, false);
    let state = game(&rules, false);
    let start = start::record(&state, &rules, RED);
    let (on_map, details) = caster(&state, &rules, true, &[(AIR, 1)]);
    let hero = Fighter {
        on_map: &on_map,
        details: &details,
    };
    let gains = gains(&rules, &record(&state, &rules, hero), 8);
    let reads = skills::reads(&state, &rules, hero, &gains, &start);
    assert_eq!(reads.worth, (1400, 500));
    assert_eq!((reads.power_gain, reads.knowledge_gain), (72, 10));
    // The gold weight: no demand, the rate f32(0.1) times gold's value 1.
    assert_eq!(reads.gold_weight, SignedX87::from_f32_bits(0x3DCC_CCCD));
    // Only Air's value is reached and not 0.
    assert_eq!(reads.schools, [0, 72, 0, 0]);
    assert!(!reads.ballista && !reads.tent);
    assert_eq!(reads.shares, state.adventure().map().terrain_shares());
    // Estates (the 14th place): trunc(725 × 0.1000000015) = 72; Air its school value.
    let core = rules.core();
    let value = |skill| computer_skill_value(&details, core, &reads, SkillId::from_raw(skill));
    assert_eq!((value(13), value(15)), (72, 72));
    // A University of Dark (Logistics' place: 1 400 / 10), Lore (Archery's: 16 × 500 / 100), the
    // known Air and `t:s5` (no class weight): the first two, which it would take.
    let offer = [2, 1, 15, 5].map(SkillId::from_raw);
    assert_eq!(
        university_tested(&state, &rules, hero, &reads, (&offer, true)),
        220
    );
    // 1 999 gold fail the University's gold test; a hero of eight skills takes none.
    let poor = game(&rules, true);
    assert_eq!(
        university_tested(&poor, &rules, hero, &reads, (&offer, true)),
        0
    );
    assert_eq!(
        university_tested(&poor, &rules, hero, &reads, (&offer, false)),
        220
    );
    let eight: Vec<(SkillId, u8)> = (4..12).map(|i| (SkillId::from_raw(i), 1)).collect();
    let (on_map, details) = caster(&state, &rules, true, &eight);
    let full = Fighter {
        on_map: &on_map,
        details: &details,
    };
    assert_eq!(
        university_tested(&state, &rules, full, &reads, (&offer, false)),
        0
    );
    // With eight skills no school is reached; on a ruleset whose cart shoots and heals, a hero
    // wearing it has a Ballista and a Tent.
    assert_eq!(
        skills::reads(&state, &rules, full, &gains, &start).schools,
        [0; 4]
    );
    let machine = rules_machine();
    let state = game(&machine, false);
    let (on_map, mut details) = caster(&state, &machine, true, &[(AIR, 3)]);
    let cart = machine.core().artifact_by_key("t:cart_art").unwrap();
    details.worn[1] = Some(ArtifactInstance::from(cart));
    let armed = Fighter {
        on_map: &on_map,
        details: &details,
    };
    let reads = skills::reads(
        &state,
        &machine,
        armed,
        &gains,
        &start::record(&state, &machine, RED),
    );
    assert!(reads.ballista && reads.tent);
    // Air at Expert is not reached.
    assert_eq!(reads.schools, [0; 4]);
}

/// [`rules`] with the damage kind and the shooting, healing cart.
fn rules_machine() -> GameRuleset {
    rules(SpellAiKind::Damage, true)
}

// covers: CPU-SKL-004
#[test]
fn a_level_ups_choice_reads_the_hero_with_its_primary_skill_raised() {
    use h3_heroes::{Choice, LevelUp, OfferLevels, Offers, PrimarySkill};
    let rules = rules(SpellAiKind::Damage, false);
    let state = game(&rules, false);
    let (on_map, details) = caster(&state, &rules, true, &[(AIR, 1)]);
    let hero = Fighter {
        on_map: &on_map,
        details: &details,
    };
    // The record's gains: one Spell Power worth 93. Wisdom (7) is SP × 93 / 2: 139 at 3, 186 at
    // 4; Logistics (2) the counted army's 1 400 / 10: 140.
    let mut record = start::record(&state, &rules, RED);
    let gains = SpellGains {
        power: 93,
        ..SpellGains::default()
    };
    record.heroes = vec![(
        on_map.id,
        start::HeroValues {
            experience: 0,
            spells: gains,
        },
    )];
    let level_up = |primary, offers| LevelUp {
        level: 2,
        primary,
        offers,
        offered: OfferLevels::default(),
    };
    let wisdom = SkillId::from_raw(7);
    let logistics = SkillId::from_raw(2);
    let choice = |primary, offers| {
        skills::level_up_choice(&state, &rules, hero, &level_up(primary, offers), &record)
    };
    // Both new: Spell Power raised, Wisdom; Knowledge raised, Logistics.
    let both = Offers::Two(wisdom, logistics);
    assert_eq!(choice(PrimarySkill::Power, both), Choice::First);
    assert_eq!(choice(PrimarySkill::Knowledge, both), Choice::Second);
    // A tie: the first.
    let same = Offers::Two(logistics, logistics);
    assert_eq!(choice(PrimarySkill::Attack, same), Choice::First);
    // Both known (Air and, on a copy, Logistics): the higher value, the first on a tie.
    let mut knowing = details.clone();
    knowing.skills.push((logistics, 1));
    let knower = Fighter {
        on_map: &on_map,
        details: &knowing,
    };
    let known = |offers| {
        skills::level_up_choice(
            &state,
            &rules,
            knower,
            &level_up(PrimarySkill::Attack, offers),
            &record,
        )
    };
    let reads = skills::reads(&state, &rules, knower, &gains, &record);
    let value = |skill| computer_skill_value(&knowing, rules.core(), &reads, skill);
    let expected = if value(AIR) < value(logistics) {
        Choice::Second
    } else {
        Choice::First
    };
    assert_eq!(known(Offers::Two(AIR, logistics)), expected);
    // An advance and a new skill: the new one when the computer takes it, else the advance; in
    // either order.
    let takes = h3_heroes::computer_takes_new_skill(
        &details,
        rules.core(),
        &skills::reads(&state, &rules, hero, &gains, &record),
        logistics,
    );
    let (advance_first, new_first) = if takes {
        (Choice::Second, Choice::First)
    } else {
        (Choice::First, Choice::Second)
    };
    assert_eq!(
        choice(PrimarySkill::Attack, Offers::Two(AIR, logistics)),
        advance_first
    );
    assert_eq!(
        choice(PrimarySkill::Attack, Offers::Two(logistics, AIR)),
        new_first
    );
    // A new skill the computer would not take: the advance, in either order.
    let reads = skills::reads(&state, &rules, hero, &gains, &record);
    let refused = (0..18)
        .map(SkillId::from_raw)
        .filter(|&skill| skill != AIR)
        .find(|&skill| !h3_heroes::computer_takes_new_skill(&details, rules.core(), &reads, skill))
        .unwrap();
    assert_eq!(
        choice(PrimarySkill::Attack, Offers::Two(AIR, refused)),
        Choice::First
    );
    assert_eq!(
        choice(PrimarySkill::Attack, Offers::Two(refused, AIR)),
        Choice::Second
    );
    // One offer or none: the first.
    assert_eq!(
        choice(PrimarySkill::Attack, Offers::One(wisdom)),
        Choice::First
    );
    assert_eq!(choice(PrimarySkill::Attack, Offers::None), Choice::First);
}

/// The skill the default answer takes at the level-up red's hero of Spell Power `power` (its book,
/// the gust, 10 gogs, no skill) gets for a won battle when only `offered` may be offered, and the
/// one the setup's inputs take (HER-LVL-006's flag-clear path), under `profile`.
fn defaulted(profile: &str, power: u8, offered: [SkillId; 2]) -> [SkillId; 2] {
    use h3_contracts::{Army, BattleOutcome, BattleResult, BattleSide, StackOrigin, StackRecord};
    use h3_heroes::{ArmyWorth, Choice, Offers, original_choice};
    let rules = rules_with(profile, SpellAiKind::Damage, false, |pack| {
        for i in [7, 13, 15] {
            let skill = key(&alloc::format!("t:s{i}"));
            pack.hero_classes[0].skill_weights.push((skill, 1));
        }
    });
    let mut setup = setup();
    setup.banned_skills = (0..18)
        .map(SkillId::from_raw)
        .filter(|skill| !offered.contains(skill))
        .collect();
    let gogs = vec![ArmyStack {
        slot: 0,
        creature: CreatureTypeId::from_raw(1),
        count: 10,
    }];
    let book = ArtifactInstance::from(rules.core().artifact_by_key("t:book").unwrap());
    let details = &mut setup.heroes[0].details;
    details.experience = Some(950);
    details.primary = Some([1, 1, power, 2]);
    details.skills = Some(vec![]);
    details.spells = Some(vec![gust(&rules)]);
    details.artifacts = Some(crate::HeroArtifactsSetup {
        worn: h3_heroes::wearing(rules.core(), &[book]),
        backpack: vec![],
    });
    // Blue's second hero keeps it in the game.
    let mut other = setup.heroes[1].clone();
    other.pos = h3_adventure::Pos::new(0, 3, 0);
    setup.heroes.push(other);
    let mut state = GameState::new(&rules, &setup, 3).unwrap();
    let hero = |at: usize| Some(h3_contracts::HeroId::new(u16::try_from(at).unwrap()));
    let sides = (
        [Some(RED), Some(PlayerId::new(1))],
        [hero(0), hero(1)],
        h3_adventure::Pos::new(0, 0, 0),
    );
    let outcome = BattleOutcome {
        result: BattleResult::Victory(BattleSide::Attacker),
        survivors: [Army { stacks: gogs }, Army { stacks: vec![] }],
        war_machines: [vec![], vec![]],
        stacks: [
            vec![],
            vec![StackRecord {
                origin: StackOrigin::Army(0),
                creature: CreatureTypeId::from_raw(1),
                start: 2,
                end: 0,
            }],
        ],
        surrender_cost: None,
        heroes: [None, None],
        rounds: 1,
    };
    state.end_battle(&rules, sides, None, &outcome, &mut Vec::new());
    let (view, level_up) = state.open_level_up(RED).unwrap();
    let Offers::Two(first, second) = level_up.offers else {
        panic!("{level_up:?} has no two offers");
    };
    let taken = |choice| match choice {
        Choice::First => first,
        Choice::Second => second,
    };
    let default = match crate::default_answer(&state, &rules, RED) {
        Some(crate::Answer::LevelUp(crate::SkillOffer::First)) => first,
        Some(crate::Answer::LevelUp(crate::SkillOffer::Second)) => second,
        other => panic!("{other:?}"),
    };
    let details = state.hero(view.hero).unwrap();
    let shares = state.adventure().map().terrain_shares();
    let setups = original_choice(details, rules.core(), &level_up, ArmyWorth::SETUP, shares);
    [default, taken(setups)]
}

// covers: HER-LVL-006, GAM-DEC-002, CPU-SKL-004
/// The default answer to a level-up is the original's when the dialog's time runs out: the
/// computer's choice on a hero and an owner no computer's turn valued (E31 T7f5).
#[test]
fn the_default_answer_to_a_level_up_values_the_hero_as_the_computer_does() {
    let [archery, logistics, wisdom, estates] = [1, 2, 7, 13].map(SkillId::from_raw);
    // Estates (725 at the setup) is worth nothing without a gold weight, Wisdom (25 a Spell Power)
    // nothing without a value of one: Logistics (1 400 / 10) and Archery (16 x 500 / 100) win.
    for profile in ["t:faithful", "t:fixed"] {
        assert_eq!(
            defaulted(profile, 3, [estates, logistics]),
            [logistics, estates]
        );
        assert_eq!(defaulted(profile, 9, [wisdom, archery]), [archery, wisdom]);
    }
    // A new school by its spells (25 without Wisdom at the setup): Air at Expert (the slip, over
    // 200) beats Logistics' 140, at Basic (about 100) it does not.
    assert_eq!(
        defaulted("t:faithful", 3, [AIR, logistics]),
        [AIR, logistics]
    );
    assert_eq!(defaulted("t:fixed", 3, [AIR, logistics]), [logistics; 2]);
}
