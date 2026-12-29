//! A hidden battle's end by the simulation (E31 T5f1, AI-Q66; BAT-END-004): past its 30th round
//! the armies as they stood at the start are fought again by the simulated combat and its result
//! written into the living army stacks, after the original's `battle_sim_finish_stacks`
//! 0x476200 and `sim_battle_finish` 0x427210.

use std::vec;
use std::vec::Vec;

use h3_content::SpellScope;
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleEffect, BattleResult, BattleSetup, BattleSide, FortLevel};
use h3_kernel::arith::{SINGLE_BITS, X87};

use super::support::*;
use crate::estimate::{self, EstimateHero, Ground};
use crate::hidden::{HIDDEN_ROUNDS, fort_code};
use crate::{BattleState, Event, StackId};

/// The test ruleset with Fight Values, the simulation's worth of a creature (the other test
/// creatures have none).
fn rules() -> BattleRuleset {
    let fights = [("fixed", 100), ("brute", 150), ("tank", 400), ("spear", 60)];
    ruleset_from(
        "t:faithful",
        |_| {},
        |core, _| {
            for def in &mut core.creatures {
                if let Some(&(_, value)) = fights.iter().find(|(n, _)| def.key.name() == *n) {
                    def.info.fight_value = value;
                }
            }
        },
    )
}

/// The attacker's hero with a Ballista against two defending stacks, three of the attacker's.
fn hidden_setup(r: &BattleRuleset) -> BattleSetup {
    let mut setup = setup(
        r,
        &[(0, "fixed", 10), (1, "brute", 5), (2, "spear", 8)],
        &[(0, "tank", 3), (1, "fixed", 4)],
    );
    setup.heroes[0] = Some(hero(r));
    setup.war_machines[0] = vec![r.creature_by_key("t:ballista").unwrap()];
    setup
}

/// The simulation `finish` runs on `setup`'s armies with the next two draws of `rng`, its hero's
/// spell points `mana`: each side's survivors by slot and spell points left.
fn simulated(
    r: &BattleRuleset,
    setup: &BattleSetup,
    rng: &mut h3_kernel::Rng,
    mana: u16,
) -> ([Vec<(u8, u32)>; 2], i32) {
    let factor = |n: u32| X87::ratio(n, 100, SINGLE_BITS).unwrap();
    let (a, b) = (
        factor(rng.range_inclusive(75, 125)),
        factor(rng.range_inclusive(75, 125)),
    );
    let mut hero = setup.heroes[0].clone().unwrap();
    hero.magic.mana = mana;
    let spells = hero.magic.spell_book.clone().unwrap_or_default();
    let own = EstimateHero {
        hero: &hero,
        spells: &spells,
    };
    let ground = Ground::default();
    let mut sa = estimate::side(
        r,
        &setup.attacker.stacks,
        a,
        (Some(own), None),
        FortLevel::None,
        ground,
    );
    let mut sb = estimate::side(
        r,
        &setup.defender.stacks,
        b,
        (None, Some(own)),
        FortLevel::None,
        ground,
    );
    estimate::run(r, &mut sa, &mut sb);
    let by_slot = |side: &estimate::Side, army: &[h3_contracts::ArmyStack]| {
        side.survivors(army)
            .iter()
            .map(|s| (s.slot, s.count))
            .collect::<Vec<_>>()
    };
    (
        [
            by_slot(&sa, &setup.attacker.stacks),
            by_slot(&sb, &setup.defender.stacks),
        ],
        sa.mana(),
    )
}

/// The count `survivors` gives slot `slot`, 0 without it.
fn count(survivors: &[(u8, u32)], slot: u8) -> u32 {
    survivors
        .iter()
        .find(|(s, _)| *s == slot)
        .map_or(0, |&(_, c)| c)
}

#[test]
// covers: BAT-END-004
fn a_hidden_battle_past_round_30_is_fought_again_by_the_simulation() {
    let r = rules();
    let setup = hidden_setup(&r);
    let mut s = BattleState::new(&r, &setup, 7).unwrap();
    s.hide(&setup);
    assert!(s.is_hidden());
    // The battle as it stands: the attacker's spears dead, its brutes and the defender's tanks
    // hurt, its hero's spell points spent to 9.
    let id = |s: &BattleState, side: usize, slot: u8| {
        StackId(
            u8::try_from(
                s.stacks()
                    .iter()
                    .position(|x| x.side.index() == side && x.slot == slot)
                    .unwrap(),
            )
            .unwrap(),
        )
    };
    let (spears, brutes, tanks) = (id(&s, 0, 2), id(&s, 0, 1), id(&s, 1, 0));
    s.at_mut(spears).count = 0;
    s.at_mut(spears).top_hp = 0;
    s.at_mut(brutes).count = 2;
    s.at_mut(tanks).count = 1;
    s.heroes[0].as_mut().unwrap().view.mana = 9;
    let ballista = (s.stacks().iter())
        .position(|x| x.creature == r.creature_by_key("t:ballista").unwrap())
        .unwrap();
    let machine = s.stacks()[ballista].count;
    // Round 30: nothing.
    s.round = HIDDEN_ROUNDS;
    let before = s.clone();
    crate::combat::check_end(&mut s, &r, &mut Vec::<Event>::new());
    assert_eq!(s, before);
    // Round 31: the simulation's counts in the living army stacks.
    s.round = HIDDEN_ROUNDS + 1;
    let mut rng = s.rng.clone();
    let (survivors, mana) = simulated(&r, &setup, &mut rng, 9);
    let counts = |s: &BattleState| s.stacks().iter().map(|x| x.count).collect::<Vec<_>>();
    let fought = counts(&s);
    crate::combat::check_end(&mut s, &r, &mut Vec::<Event>::new());
    assert_ne!(
        counts(&s),
        fought,
        "the simulation's counts replace the fought ones"
    );
    assert_eq!(s.rng, rng, "two draws");
    assert_eq!(i32::from(s.heroes[0].as_ref().unwrap().view.mana), mana);
    for x in s.stacks() {
        if x.creature == r.creature_by_key("t:ballista").unwrap() {
            assert_eq!(x.count, machine, "a war machine keeps its count");
        } else if x.side.index() == 0 && x.slot == 2 {
            assert_eq!(x.count, 0, "a dead stack stays dead");
        } else {
            assert_eq!(x.count, count(&survivors[x.side.index()], x.slot));
        }
    }
    // The simulation leaves a side without its army: the battle is over, its winner (if any) the
    // side with a living army stack.
    let lives = |side: usize| {
        s.stacks().iter().any(|x| {
            x.side.index() == side
                && x.is_alive()
                && x.creature != r.creature_by_key("t:ballista").unwrap()
        })
    };
    match s.result() {
        Some(BattleResult::Victory(side)) => {
            assert!(lives(side.index()) && !lives(1 - side.index()));
        }
        Some(BattleResult::Draw) => assert!(!lives(0) && !lives(1)),
        other => panic!("{other:?}"),
    }
}

#[test]
// covers: BAT-END-004
fn a_battle_not_hidden_is_left_alone_and_hashes_as_before() {
    let r = rules();
    let setup = hidden_setup(&r);
    let mut s = BattleState::new(&r, &setup, 7).unwrap();
    let plain = s.state_hash();
    s.round = HIDDEN_ROUNDS + 5;
    let before = s.clone();
    crate::combat::check_end(&mut s, &r, &mut Vec::<Event>::new());
    assert_eq!(s, before);
    assert!(!s.is_hidden());
    let mut hidden = BattleState::new(&r, &setup, 7).unwrap();
    assert_eq!(hidden.state_hash(), plain);
    hidden.hide(&setup);
    assert_ne!(hidden.state_hash(), plain);
    // A fort level each its own code in the hash.
    let codes = [
        FortLevel::None,
        FortLevel::Fort,
        FortLevel::Citadel,
        FortLevel::Castle,
    ]
    .map(fort_code);
    assert_eq!(codes, [0, 1, 2, 3]);
}

#[test]
// covers: BAT-END-004
fn a_hidden_battle_played_out_ends_at_its_31st_round() {
    // Two sides that never hurt each other: each stack only defends.
    let r = rules();
    let setup = setup(&r, &[(0, "tank", 2)], &[(0, "tank", 2)]);
    let mut s = BattleState::new(&r, &setup, 3).unwrap();
    s.hide(&setup);
    while s.result().is_none() {
        assert!(s.round() <= HIDDEN_ROUNDS + 1);
        let side = s.side_to_act().unwrap();
        crate::apply(
            &mut s,
            &r,
            side,
            crate::Command::Defend,
            &mut crate::NoopSink,
        )
        .unwrap();
    }
    assert_eq!(s.round(), HIDDEN_ROUNDS + 1);
}

#[test]
// covers: BAT-END-004
fn a_world_of_a_hidden_battle_simulates_the_guessed_hero() {
    // Two battles that differ only in the defender's hero's private part (its book, its Orb): the
    // attacker's worlds of them are the same, the simulation's inputs included, and past round 30
    // both end alike.
    let r = rules();
    let world = |book: &[&str], rate: u32| {
        let mut setup = hidden_setup(&r);
        let mut other = super::spells::mage(&r, book);
        other.effects.push(BattleEffect::SpellDamage {
            scope: SpellScope::All,
            rate: Rate::bp(rate),
        });
        setup.heroes[1] = Some(other);
        let mut s = BattleState::new(&r, &setup, 7).unwrap();
        s.hide(&setup);
        let guess = super::spells::mage(&r, &["bolt"]);
        let w = s
            .determinized(&r, BattleSide::Attacker, Some(&guess), 1)
            .unwrap();
        assert!(w.is_hidden());
        assert_ne!(w.hidden, s.hidden);
        w
    };
    let (mut a, mut b) = (world(&["haste"], 1000), world(&["sprites"], 5000));
    assert_eq!(a.hidden, b.hidden);
    for w in [&mut a, &mut b] {
        w.round = HIDDEN_ROUNDS + 1;
        crate::combat::check_end(w, &r, &mut Vec::<Event>::new());
        assert!(w.result().is_some());
    }
    assert_eq!(a.state_hash(), b.state_hash());
}
