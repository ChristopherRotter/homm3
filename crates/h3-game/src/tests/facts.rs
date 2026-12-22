//! An own hero's facts on the adventure map (E24 M6 T1b1; GAM-HER-004, GAM-HER-005): the view's,
//! the derivation's and a battle's agreement.

use std::vec;
use std::vec::Vec;

use h3_battle::{BattleSide, BattleState};
use h3_content::{Affects, CreatureSelector, CreatureStat};
use h3_contracts::{Army, ArmyStack, BattleEffect, BattleHero, BattleSetup, EffectSource, StatOp};
use h3_heroes::{BattleBonuses, derive_battle_hero};

use super::*;
use crate::facts::{HeroFacts, StackFacts, hero_facts, hero_morale_and_luck};

const RED: PlayerId = PlayerId::new(0);
const RED_HERO: HeroId = HeroId::new(0);
const BLUE_HERO: HeroId = HeroId::new(1);

/// Red's hero as a battle derives it, with the effects `more` added.
fn red_battle_hero(game: &GameState, rules: &GameRuleset, more: &[BattleEffect]) -> BattleHero {
    let details = game.hero(RED_HERO).unwrap();
    let mut hero = derive_battle_hero(details, BattleBonuses::NONE, rules.core()).unwrap();
    hero.effects.extend(more.iter().copied());
    hero
}

/// A change of `amount` of the morale (`luck` false) or the luck of the stacks `affects` names.
fn change(luck: bool, amount: i8, affects: Affects) -> BattleEffect {
    let source = EffectSource::Temporary;
    if luck {
        BattleEffect::Luck {
            amount,
            affects,
            source,
        }
    } else {
        BattleEffect::Morale {
            amount,
            affects,
            source,
        }
    }
}

// covers: GAM-HER-004
#[test]
fn an_own_hero_s_facts_show_to_its_owner_alone() {
    let rules = rules();
    let game = GameState::new(&rules, &setup(), 1).unwrap();
    let seen = observe(&game, &rules, Viewer::Player(RED)).heroes;
    let info = |id| seen.iter().find(|info| info.id == id).unwrap();
    // Red's Orrin (each primary skill 1, no effect: 10 spell points at most) with its nine Imps
    // (2/3, 1-2, 4 hit points, speed 5): its own alignment's morale 1, no luck; its own 0.
    let facts = info(RED_HERO).facts.as_ref().unwrap();
    assert_eq!(
        *facts,
        HeroFacts {
            primary: [1, 1, 1, 1],
            morale: 0,
            luck: 0,
            mana_max: 10,
            morale_luck: vec![],
            alliance: false,
            stacks: vec![StackFacts {
                slot: 1,
                attack: 3,
                defense: 4,
                damage: [1, 2],
                health: 4,
                speed: 5,
                morale: 1,
                luck: 0,
            }],
        }
    );
    let details = game.hero(RED_HERO).unwrap();
    let army = &game.adventure().hero(RED_HERO).unwrap().army;
    let hero = red_battle_hero(&game, &rules, &[]);
    assert_eq!(*facts, hero_facts(&rules, details, &hero, army, false));
    // Blue's hero, in red's sight, shows none; blue sees its own.
    assert_eq!(info(BLUE_HERO).facts, None);
    let blue = observe(&game, &rules, Viewer::Player(PlayerId::new(1))).heroes;
    let blue = blue.iter().find(|info| info.id == BLUE_HERO).unwrap();
    assert!(blue.facts.is_some() && blue.details.is_some());
}

// covers: GAM-HER-004, GAM-HER-005
#[test]
fn the_facts_are_the_numbers_morale_and_luck_a_battle_starts_the_stacks_with() {
    let rules = rules();
    let game = GameState::new(&rules, &setup(), 1).unwrap();
    let details = game.hero(RED_HERO).unwrap();
    // Two stacks; the hero's effects: +2 speed to every creature, +5 % attack (rounded up),
    // +25 % hit points (rounded down) to the Gog, morale +2 and luck +1 for its own stacks, and
    // the enemy's -1 morale and -1 luck, which its own stacks do not feel.
    let all = CreatureSelector::All;
    let gog = CreatureSelector::Creature(CreatureTypeId::from_raw(1));
    let stat = |creatures, stat, op, amount| BattleEffect::StackStat {
        creatures,
        stat,
        op,
        amount,
    };
    let more = [
        stat(all, CreatureStat::Speed, StatOp::Add, 2),
        stat(gog, CreatureStat::Attack, StatOp::PercentBp, 500),
        stat(gog, CreatureStat::HitPoints, StatOp::PercentBpDown, 2500),
        change(false, 2, Affects::Own),
        change(true, 1, Affects::Both),
        change(false, -1, Affects::Enemy),
        change(true, -1, Affects::Enemy),
    ];
    let hero = red_battle_hero(&game, &rules, &more);
    let army = vec![
        ArmyStack {
            slot: 0,
            creature: CreatureTypeId::from_raw(1),
            count: 3,
        },
        ArmyStack {
            slot: 2,
            creature: CreatureTypeId::from_raw(0),
            count: 7,
        },
    ];
    let facts = hero_facts(&rules, details, &hero, &army, false);
    // Only the changes and caps, in their order; the hero's own morale and luck those its own side
    // feels (E24 M6 T3a).
    assert_eq!(facts.morale_luck, more[3..]);
    assert_eq!((facts.morale, facts.luck), (2, 1));
    // The Gog: 4 + 1 + 5 % (rounded up 1), 4 + 1, 2-3, 13 + 3, 2 + 2; its army's alignments (the
    // Gog and the Imp, both neutral here: one) give 1, +2: morale 3, luck 1.
    let expected = [
        StackFacts {
            slot: 0,
            attack: 6,
            defense: 5,
            damage: [2, 3],
            health: 16,
            speed: 4,
            morale: 3,
            luck: 1,
        },
        StackFacts {
            slot: 2,
            attack: 3,
            defense: 4,
            damage: [1, 2],
            health: 4,
            speed: 7,
            morale: 3,
            luck: 1,
        },
    ];
    assert_eq!(facts.stacks, expected);
    // The same hero and army as a battle's attacker on no native terrain, against a Gog without a
    // hero: each stack starts with these numbers, morale and luck (BAT-HER-002, BAT-HER-005,
    // BAT-MOR-002, BAT-HER-003).
    let setup = BattleSetup {
        attacker: Army {
            stacks: army.clone(),
        },
        defender: Army {
            stacks: vec![ArmyStack {
                slot: 0,
                creature: CreatureTypeId::from_raw(1),
                count: 1,
            }],
        },
        heroes: [Some(hero), None],
        ..BattleSetup::default()
    };
    let battle = BattleState::new(rules.battle(), &setup, 1).unwrap();
    let seen = h3_battle::observe(&battle, rules.battle(), BattleSide::Attacker);
    let started: Vec<StackFacts> = seen
        .stacks
        .iter()
        .enumerate()
        .filter(|(_, s)| s.side == BattleSide::Attacker)
        .map(|(i, s)| StackFacts {
            slot: s.slot,
            attack: s.attack,
            defense: s.defense,
            damage: [s.damage_min, s.damage_max],
            health: s.max_hp,
            speed: s.speed,
            morale: seen.unclamped_morale[i],
            luck: seen.unclamped_luck[i],
        })
        .collect();
    assert_eq!(started, expected);
}

// covers: GAM-HER-004
#[test]
fn the_facts_give_the_hero_s_primary_skills_and_its_most_spell_points() {
    let rules = rules();
    let game = GameState::new(&rules, &setup(), 1).unwrap();
    // Its base skills raised and Expert Wits (+100 % spell points); its own morale and luck as its
    // battle hero carries them, its luck cut to 3 only in a stack (E24 M6 T3a, MCL-Q65).
    let mut details = game.hero(RED_HERO).unwrap().clone();
    details.primary = [4, 0, 2, 7];
    details.skills = vec![(rules.core().skill_by_key("t:wits").unwrap(), 3)];
    let more = [
        change(false, -5, Affects::Own),
        change(true, 4, Affects::Own),
    ];
    let hero = red_battle_hero(&game, &rules, &more);
    let army = &game.adventure().hero(RED_HERO).unwrap().army;
    let facts = hero_facts(&rules, &details, &hero, army, false);
    assert_eq!(facts.primary, [4, 0, 2, 7]);
    assert_eq!(
        facts.primary,
        h3_heroes::primary_skills(&details, rules.core())
    );
    assert_eq!(facts.mana_max, 140);
    assert_eq!(facts.mana_max, h3_heroes::max_mana(&details, rules.core()));
    assert_eq!((facts.morale, facts.luck), (-5, 4));
    assert!(facts.stacks.iter().all(|s| s.luck == 3));
}

// covers: GAM-HER-005
#[test]
fn a_hero_s_own_morale_and_luck_sum_its_own_side_s_and_a_luck_cap_makes_its_luck_0() {
    let rules = rules();
    let game = GameState::new(&rules, &setup(), 1).unwrap();
    let source = EffectSource::Specialty;
    let cap = |affects| BattleEffect::LuckAtMost {
        value: 1,
        affects,
        source,
    };
    let morale_cap = BattleEffect::MoraleAtMost {
        value: 0,
        affects: Affects::Both,
        source,
    };
    let effects = [
        change(false, 3, Affects::Own),
        change(false, -1, Affects::Both),
        change(true, 2, Affects::Own),
        cap(Affects::Enemy),
        morale_cap,
    ];
    let hero = red_battle_hero(&game, &rules, &effects);
    assert_eq!(hero_morale_and_luck(&hero), (2, 2));
    let hero = red_battle_hero(
        &game,
        &rules,
        &[change(true, 2, Affects::Own), cap(Affects::Own)],
    );
    assert_eq!(hero_morale_and_luck(&hero), (0, 0));
    // The stacks: morale 1 + 2, luck 2; with the luck cap luck 0. A morale cap among the effects
    // is not what the map's routine reads (the Spirit of Oppression worn, `facts::wears`): morale
    // 1. The view's effects list both caps.
    let details = game.hero(RED_HERO).unwrap();
    let army = &game.adventure().hero(RED_HERO).unwrap().army;
    let hero = red_battle_hero(&game, &rules, &effects[..3]);
    let facts = hero_facts(&rules, details, &hero, army, false);
    assert_eq!((facts.stacks[0].morale, facts.stacks[0].luck), (3, 2));
    let hero = red_battle_hero(&game, &rules, &[cap(Affects::Own), morale_cap]);
    let facts = hero_facts(&rules, details, &hero, army, false);
    assert_eq!((facts.stacks[0].morale, facts.stacks[0].luck), (1, 0));
    assert_eq!(facts.morale_luck, [cap(Affects::Own), morale_cap]);
}

/// What the own heroes' facts are made of (E24 M8 T3c to T3e1; the ai lane's E31 T5f2 note): on
/// the management tests' game (`manage.rs`), red's two heroes in the state's order, each with its
/// army and its details; the facts derived from them the state's own; a change in an army no
/// longer theirs, the inputs keeping what they were taken with.
// covers: GAM-HER-004
#[test]
fn the_facts_inputs_hold_the_own_heroes_parts_and_give_their_facts() {
    use super::manage::{SECOND, army, game, imp, manage_rules, run, slot};
    let rules = manage_rules();
    let mut game = game(&rules);
    let inputs = FactsInputs::of(&game, &rules, RED);
    let army_of = |game: &GameState, hero| game.adventure().hero(hero).unwrap().army.clone();
    let armies: Vec<(HeroId, Vec<ArmyStack>)> = (inputs.armies())
        .map(|(hero, stacks)| (hero, stacks.to_vec()))
        .collect();
    assert_eq!(
        armies,
        [
            (RED_HERO, army_of(&game, RED_HERO)),
            (SECOND, army_of(&game, SECOND))
        ]
    );
    let details: Vec<_> = inputs.details().collect();
    assert_eq!(
        details,
        [(RED_HERO, game.hero(RED_HERO)), (SECOND, game.hero(SECOND))]
    );
    assert_eq!(facts_from(&rules, &inputs), own_facts(&game, &rules, RED));
    // The second hero's stack moved: no longer what the facts are made of; the inputs keep its
    // army as it was, and new ones are the state's again.
    let moved = ArmyCommand::Move {
        from: slot(SECOND, 0),
        to: slot(SECOND, 6),
    };
    run(&mut game, &rules, Actor::Player(RED), army(moved)).unwrap();
    assert!(!inputs.is_of(&game, &rules, RED));
    let kept = inputs.armies().find(|(hero, _)| *hero == SECOND).unwrap();
    assert_eq!(kept.1, [imp(0, 3)]);
    let now = FactsInputs::of(&game, &rules, RED);
    assert!(now.is_of(&game, &rules, RED));
    assert_eq!(now.armies().nth(1), Some((SECOND, &[imp(6, 3)][..])));
}
