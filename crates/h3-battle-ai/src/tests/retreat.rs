//! The computer's retreat test (0x41E570 with 0x41E440 and 0x477A00; E23 T6; BAT-AI-024) on the
//! test ruleset (which prices no surrender: the expected price is 0): its gates in order, the
//! walled-out siege, the predictions with flag 1, the funds, the share of the battle's strength
//! against its threshold; the retreat at the stack's action and the desperate cast at the hero's;
//! with BAT-QUIRK-25 the predictions' planned damage and threat records for the hero's choice
//! (survey slip 26). The price and the walled-out siege themselves: `h3-battle`'s tests.

use std::vec;

use h3_battle::computer::{self, Planned};
use h3_battle::{BattleSetup, BattleState, Command, StackId};
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleEffect, BattleSide, FortLevel, Moat, RetreatFacts};
use h3_kernel::Rng;
use h3_kernel::arith::{DOUBLE_BITS, X87};

use super::hero::until_side;
use super::{
    ARCHER, BALLISTA, GOG, IMP, RUNNER, TENT, active, at_town, decide, hero, hero_with, on, play,
    priced, ruleset, ruleset_as, setup, spell,
};
use crate::predict::Overwrite;
use crate::retreat::{self, Answer, Asker, below, scaled, strengths, threshold};
use crate::spells::SpellContext;
use crate::{Decision, Leaving, Sight};

const ATTACKER: BattleSide = BattleSide::Attacker;
const DEFENDER: BattleSide = BattleSide::Defender;

/// A hero worth keeping (5000 experience) with a Tavern town to come back from.
const KEEPER: RetreatFacts = RetreatFacts {
    experience: 5000,
    artifacts: 0,
    tavern: true,
    wanted: false,
};

/// `attacker` led by a hero with `facts` and `funds` against `defender` without one, at
/// `difficulty`.
fn led(
    (attacker, defender): super::Armies<'_>,
    facts: RetreatFacts,
    funds: u32,
    difficulty: u8,
) -> BattleSetup {
    let mut s = on(difficulty, setup(attacker, defender));
    s.heroes[0] = Some(hero(0));
    s.retreat[0] = facts;
    s.funds[0] = funds;
    s
}

/// The test's answer for the side to act, from the stream of `seed`.
fn answer(state: &BattleState, r: &BattleRuleset, seed: u64) -> Answer {
    let side = state.side_to_act().unwrap();
    retreat::test(state, r, side, &mut Rng::from_seed(seed), false)
}

/// One Imp against twenty Gogs on Hard: the Imp moves first, nothing reaches it this round.
fn hopeless(facts: RetreatFacts, funds: u32, difficulty: u8) -> BattleState {
    let s = led((&[(IMP, 1)], &[(GOG, 20)]), facts, funds, difficulty);
    let state = BattleState::new(&ruleset(), &s, 1).unwrap();
    assert_eq!(active(&state), IMP);
    state
}

// covers: BAT-AI-024
#[test]
fn a_hopeless_hero_worth_keeping_retreats() {
    let r = ruleset();
    // The Imp's 100 × 1.2 against the Gogs' 20 × 900 × 1.2 × 1.1: a share of 0.005.
    let state = hopeless(KEEPER, 10_000, 2);
    assert!(answer(&state, &r, 1).retreat);
    // It retreats at the stack's action; the hero has no spell book.
    assert_eq!(decide(&state, &r), Command::Retreat);
    // Artifacts worth 1000 keep a hero without experience too.
    let rich = RetreatFacts {
        experience: 0,
        artifacts: 1000,
        ..KEEPER
    };
    assert!(answer(&hopeless(rich, 10_000, 2), &r, 1).retreat);
    // No: on Easy (no draw), without a Tavern, when the scenario wants the hero, for a hero
    // worth too little (999 and 1999), with less gold than the price and 2500, in Shackles.
    let easy = hopeless(KEEPER, 10_000, 0);
    let mut stream = Rng::from_seed(1);
    assert!(!retreat::test(&easy, &r, ATTACKER, &mut stream, false).retreat);
    assert_eq!(stream, Rng::from_seed(1));
    let poor = RetreatFacts {
        experience: 1999,
        artifacts: 999,
        ..KEEPER
    };
    for facts in [
        RetreatFacts::default(),
        RetreatFacts {
            tavern: false,
            ..KEEPER
        },
        RetreatFacts {
            wanted: true,
            ..KEEPER
        },
        poor,
    ] {
        assert!(
            !answer(&hopeless(facts, 10_000, 2), &r, 1).retreat,
            "{facts:?}"
        );
    }
    assert!(!answer(&hopeless(KEEPER, 2499, 2), &r, 1).retreat);
    assert!(answer(&hopeless(KEEPER, 2500, 2), &r, 1).retreat);
    let mut s = led((&[(IMP, 1)], &[(GOG, 20)]), KEEPER, 10_000, 2);
    s.heroes[0].as_mut().unwrap().effects = vec![BattleEffect::NoRetreat];
    let shackled = BattleState::new(&r, &s, 1).unwrap();
    assert!(!answer(&shackled, &r, 1).retreat);
    // A side without a hero never retreats.
    let state = hopeless(KEEPER, 10_000, 2);
    assert!(!retreat::test(&state, &r, DEFENDER, &mut Rng::from_seed(1), false).retreat);
    // Ten Imps against one: no.
    let s = led((&[(IMP, 10)], &[(IMP, 1)]), KEEPER, 10_000, 2);
    assert!(!answer(&BattleState::new(&r, &s, 1).unwrap(), &r, 1).retreat);
}

/// The decision for `side` in `state` on the whole battle, a human's side's with `human`.
fn decision<'a>(
    state: &'a BattleState,
    r: &'a BattleRuleset,
    side: BattleSide,
    human: bool,
) -> Decision<'a> {
    let d = Decision::new(state, r, side, Sight::AllSeeing, &Rng::from_seed(1)).unwrap();
    if human { d.human() } else { d }
}

/// A human's side is asked the test without the Easy and Normal gate (0x41E590; E17 M6 T5b2):
/// on Easy and at every Normal draw its hopeless hero would leave, also in the hero's cast.
// covers: BAT-AI-024, BAT-AI-017
#[test]
fn a_human_side_is_asked_without_the_easy_and_normal_gate() {
    let r = ruleset();
    let easy = hopeless(KEEPER, 10_000, 0);
    let mut stream = Rng::from_seed(1);
    assert!(!decision(&easy, &r, ATTACKER, false).retreat_test(&mut stream));
    assert_eq!(stream, Rng::from_seed(1), "no draw");
    assert!(decision(&easy, &r, ATTACKER, true).retreat_test(&mut stream));
    let normal = hopeless(KEEPER, 10_000, 1);
    for seed in 0..12 {
        let human = retreat::asked(
            &normal,
            &r,
            (
                ATTACKER,
                Asker {
                    human: true,
                    facts: None,
                },
            ),
            &mut Rng::from_seed(seed),
            false,
        );
        assert!(human.retreat, "{seed}");
    }
    // The hero's cast asks it so too: on Easy the human's hero casts its damage spell in retreat.
    let mut s = led((&[(IMP, 1)], &[(GOG, 20)]), KEEPER, 10_000, 0);
    s.heroes[0] = Some(hero_with(&r, &["bolt"], 1, 50));
    let state = BattleState::new(&r, &s, 1).unwrap();
    assert!(matches!(
        decision(&state, &r, ATTACKER, true).hero_cast(&mut Rng::from_seed(1)),
        Some(Command::Cast { spell: s, .. }) if s == spell(&r, "bolt")
    ));
}

/// `count` Imps of a hero with `funds` against twenty Gogs, both sides led by a hero, on Hard,
/// on the priced ruleset: the attacker's army is worth 100 × `count` gold, its expected price
/// half of it.
fn offered(count: u32, funds: u32) -> BattleSetup {
    let mut s = led((&[(IMP, count)], &[(GOG, 20)]), KEEPER, funds, 2);
    s.heroes[1] = Some(hero(0));
    s
}

/// What the computer does after the retreat test's yes (0x477FEE to 0x47828E; E17 M6 T5b2): a
/// human's side with both heroes, its funds at least the expected price and 2500, an army worth
/// more than that and outside its own town is offered the surrender at the battle's price; else
/// and for a computer side, Retreat. No draws.
// covers: BAT-AI-026
#[test]
fn a_human_side_worth_saving_is_offered_the_surrender() {
    let r = priced();
    let leaving = |s: &BattleSetup, side, human| {
        let state = BattleState::new(&r, s, 1).unwrap();
        let price = state.surrender_price(&r, side);
        (decision(&state, &r, side, human).leaving(), price)
    };
    // Sixty Imps: worth 6000, the expected price 3000, the battle's the same.
    let (offer, price) = leaving(&offered(60, 5500), ATTACKER, true);
    assert_eq!(price, Some(3000));
    assert_eq!(offer, Leaving::Offer { price: 3000 });
    // A computer side retreats.
    assert_eq!(
        leaving(&offered(60, 5500), ATTACKER, false).0,
        Leaving::Retreat
    );
    // Short of the price and 2500 by one gold.
    assert_eq!(
        leaving(&offered(60, 5499), ATTACKER, true).0,
        Leaving::Retreat
    );
    // Fifty Imps are worth the price and 2500 (5000), fifty-one more (5100 against 5050).
    assert_eq!(
        leaving(&offered(50, 10_000), ATTACKER, true).0,
        Leaving::Retreat
    );
    assert_eq!(
        leaving(&offered(51, 10_000), ATTACKER, true).0,
        Leaving::Offer { price: 2550 }
    );
    // Without a hero on the other side, or on its own.
    let mut s = offered(60, 10_000);
    s.heroes[1] = None;
    assert_eq!(leaving(&s, ATTACKER, true).0, Leaving::Retreat);
    let mut s = offered(60, 10_000);
    s.heroes[0] = None;
    assert_eq!(leaving(&s, ATTACKER, true).0, Leaving::Retreat);
    // The town's defender retreats; the defender on the field is offered it.
    let mut s = offered(1, 10_000);
    s.funds[1] = 20_000;
    s.retreat[1] = KEEPER;
    let field = leaving(&s, DEFENDER, true);
    assert_eq!(field.0, Leaving::Offer { price: 9000 });
    let mut town = at_town(
        &r,
        (&[(IMP, 1)], &[(GOG, 20)]),
        (FortLevel::None, Moat::Absent, 0),
    );
    town.heroes = s.heroes;
    town.funds = s.funds;
    town.retreat = s.retreat;
    assert_eq!(leaving(&town, DEFENDER, true).0, Leaving::Retreat);
    // The test ruleset prices no surrender: Retreat.
    let unpriced = ruleset();
    let state = BattleState::new(&unpriced, &offered(60, 10_000), 1).unwrap();
    assert_eq!(
        decision(&state, &unpriced, ATTACKER, true).leaving(),
        Leaving::Retreat
    );
}

/// A human's side whose battle keeps the default facts (the game's, GAM-BAT-015: no Tavern, so
/// never a retreat) is asked the question and offered the surrender with the facts its host
/// gives (`Decision::facts`; E24 M8 T6c), which stand in for the battle's exactly: the same
/// answers and draws as a battle that keeps them, the hero's cast's test too.
// covers: BAT-AI-024, BAT-AI-026, BAT-AI-017
#[test]
fn a_human_side_given_its_facts_is_asked_where_the_battles_default_never_is() {
    let r = priced();
    let state = |facts| {
        let mut s = led((&[(IMP, 60)], &[(GOG, 200)]), facts, 5500, 2);
        s.heroes[1] = Some(hero(0));
        BattleState::new(&r, &s, 1).unwrap()
    };
    let (default, keeping) = (state(RetreatFacts::default()), state(KEEPER));
    let human = decision(&default, &r, ATTACKER, true);
    assert!(!human.retreat_test(&mut Rng::from_seed(1)));
    let given = human.facts(KEEPER);
    let (mut a, mut b) = (Rng::from_seed(1), Rng::from_seed(1));
    assert!(given.retreat_test(&mut a));
    assert!(decision(&keeping, &r, ATTACKER, true).retreat_test(&mut b));
    assert_eq!(a, b);
    assert_eq!(given.leaving(), Leaving::Offer { price: 3000 });
    // The hero's cast asks the test with the given facts: on Easy its damage spell in retreat.
    let cast = |facts, given: Option<RetreatFacts>| {
        let mut s = led((&[(IMP, 1)], &[(GOG, 20)]), facts, 10_000, 0);
        s.heroes[0] = Some(hero_with(&r, &["bolt"], 1, 50));
        let state = BattleState::new(&r, &s, 1).unwrap();
        let d = decision(&state, &r, ATTACKER, true);
        let d = match given {
            Some(facts) => d.facts(facts),
            None => d,
        };
        let mut rng = Rng::from_seed(1);
        (d.hero_cast(&mut rng), rng)
    };
    let kept = cast(KEEPER, None);
    assert!(matches!(kept.0, Some(Command::Cast { spell: s, .. }) if s == spell(&r, "bolt")));
    assert_eq!(cast(RetreatFacts::default(), Some(KEEPER)), kept);
    // A computer's side reads given facts alike: the default's, no retreat (on Hard).
    let computer = decision(&keeping, &r, ATTACKER, false);
    assert!(computer.retreat_test(&mut Rng::from_seed(1)));
    let computer = computer.facts(RetreatFacts::default());
    assert!(!computer.retreat_test(&mut Rng::from_seed(1)));
}

// covers: BAT-AI-024
#[test]
fn on_normal_half_of_the_draws_go_on() {
    let r = ruleset();
    let state = hopeless(KEEPER, 10_000, 1);
    let mut both = [false; 2];
    for seed in 0..12 {
        let goes_on = Rng::from_seed(seed).range_inclusive(1, 100) > 50;
        assert_eq!(answer(&state, &r, seed).retreat, goes_on, "{seed}");
        both[usize::from(goes_on)] = true;
    }
    assert_eq!(both, [true, true]);
}

// covers: BAT-AI-024
#[test]
fn the_predictions_leaving_no_creature_retreat_without_gold() {
    let r = ruleset();
    // Ten Runners (speed 20) defend first; in the predictions with flag 1 the Imp's run is
    // followed by theirs, which strike it dead: a retreat, though the funds fall short.
    let s = led((&[(IMP, 1)], &[(RUNNER, 10)]), KEEPER, 0, 2);
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    play(&mut state, &r, Command::Defend);
    assert_eq!(active(&state), IMP);
    assert!(answer(&state, &r, 1).retreat);
    let planned = crate::predict::plan_both(&state, &r, ATTACKER, &mut Rng::from_seed(1), None);
    assert_eq!(planned.left(&state, StackId(0)), 0);
    // The context's predictions plan the Imp's side alone.
    let alone = crate::predict::plan(&state, &r, ATTACKER, &mut Rng::from_seed(1));
    assert!(alone.left(&state, StackId(0)) > 0);
}

// covers: BAT-AI-024
#[test]
fn an_army_walled_out_of_a_siege_retreats() {
    let r = ruleset();
    // Gogs before the closed gate of a town with walls, its Imps inside, nobody to fly, shoot or
    // batter the walls: a retreat before any other term.
    let mut s = at_town(
        &r,
        (&[(GOG, 10)], &[(IMP, 10)]),
        (FortLevel::Fort, Moat::Absent, 0),
    );
    s.heroes[0] = Some(hero(0));
    s.retreat[0] = RetreatFacts {
        experience: 0,
        ..KEEPER
    };
    s.difficulty = 2;
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    until_side(&mut state, &r, ATTACKER);
    assert!(computer::walled_out(&state, &r, ATTACKER));
    assert!(answer(&state, &r, 1).retreat);
    // With archers among them it is not walled out, and the hero is worth too little.
    let mut s = at_town(
        &r,
        (&[(GOG, 10), (ARCHER, 1)], &[(IMP, 10)]),
        (FortLevel::Fort, Moat::Absent, 0),
    );
    s.heroes[0] = Some(hero(0));
    s.retreat[0] = RetreatFacts {
        experience: 0,
        ..KEEPER
    };
    s.difficulty = 2;
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    until_side(&mut state, &r, ATTACKER);
    assert!(!answer(&state, &r, 1).retreat);
}

// covers: BAT-AI-024
#[test]
fn the_strengths_weigh_the_stacks_yet_to_act_and_the_town() {
    let r = ruleset();
    // Ten Gogs (900) and ten Imps (100), none acted: 10 800 and 1200; the other side's × 1.1.
    let s = on(2, setup(&[(GOG, 10)], &[(IMP, 10)]));
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    assert_eq!(strengths(&state, &r, ATTACKER), [10_800, 1320]);
    assert_eq!(strengths(&state, &r, DEFENDER), [11_880, 1200]);
    // The Imps acted: 1000, × 1.1.
    play(&mut state, &r, Command::Defend);
    assert_eq!(strengths(&state, &r, ATTACKER), [10_800, 1100]);
    // At a town the defender's sum is 1.1 times, its enemy's again 1.1 times.
    let s = at_town(
        &r,
        (&[(GOG, 10)], &[(IMP, 10)]),
        (FortLevel::Fort, Moat::Absent, 0),
    );
    let state = BattleState::new(&r, &s, 1).unwrap();
    assert_eq!(strengths(&state, &r, ATTACKER), [10_800, 1452]);
    assert_eq!(strengths(&state, &r, DEFENDER), [11_880, 1320]);
    // `_ftol` of the products: 1.2 times 5 is 6, of −5 −6.
    let more = X87::ratio(12, 10, DOUBLE_BITS).unwrap();
    assert_eq!((scaled(5, more), scaled(-5, more)), (6, -6));
}

// covers: BAT-AI-024
#[test]
fn the_threshold_steps_through_f32() {
    use BattleSide::{Attacker, Defender};
    let f = |bits| X87::from_f32_bits(bits);
    // The expected `f32`s, each step rounded as the original stores it.
    for (difficulty, side, artifacts, experience, bits) in [
        (1, Attacker, 0, 0, 0x3D61_47AD),
        (1, Defender, 0, 0, 0x3DEB_851E),
        (1, Attacker, 1, 0, 0x3DC2_8F5A),
        (2, Attacker, 5001, 0, 0x3DF5_C28E),
        (3, Attacker, 10_001, 0, 0x3E14_7AE1),
        (1, Attacker, 0, 200_000, 0x3DAE_147A),
        (0, Attacker, 0, 0, 0x3D23_D709),
        // At most 0.16.
        (4, Defender, 1, 0, 0x3E23_D70A),
        (4, Defender, 0, 200_000, 0x3E23_D70A),
    ] {
        let x = threshold(difficulty, side, artifacts, experience);
        assert_eq!(x, f(bits), "{difficulty} {side:?} {artifacts} {experience}");
    }
}

// covers: BAT-AI-024
#[test]
fn the_share_is_an_f32_quotient() {
    let x = X87::from_f32_bits(0x3E23_D70A);
    assert!(below(120, 23_760, x));
    assert!(!below(1, 1, x));
    // 16 of 100 lies on 0.16f's other side: 0.16f is a hair below 0.16.
    assert!(!below(16, 84, x));
    assert!(below(15, 85, x));
    // 0 / 0 is unordered, 0 / t is 0, a negative quotient (32-bit sums wrapped) lies below, two
    // negatives give a positive one; `own / 0` is an infinity of `own`'s sign.
    assert!(below(0, 0, x) && below(0, 5, x) && below(5, -10, x));
    assert!(!below(-5, 3, x));
    assert!(below(-5, 5, x) && !below(5, -5, x));
}

// covers: BAT-AI-024, BAT-AI-017
#[test]
fn the_hero_casts_its_damage_spell_in_retreat_and_else_the_side_retreats() {
    let r = ruleset();
    let mut s = led((&[(IMP, 1)], &[(GOG, 20)]), KEEPER, 10_000, 2);
    s.heroes[0] = Some(hero_with(&r, &["bolt"], 1, 50));
    let state = BattleState::new(&r, &s, 1).unwrap();
    assert!(matches!(
        decide(&state, &r),
        Command::Cast { spell: s, .. } if s == spell(&r, "bolt")
    ));
    // A hero without a damage spell casts nothing in retreat: the side retreats.
    let mut s = led((&[(IMP, 1)], &[(GOG, 20)]), KEEPER, 10_000, 2);
    s.heroes[0] = Some(hero_with(&r, &["dispel"], 1, 50));
    let state = BattleState::new(&r, &s, 1).unwrap();
    assert_eq!(decide(&state, &r), Command::Retreat);
}

// covers: BAT-AI-024
#[test]
fn the_ballista_retreats_the_tent_heals() {
    let r = ruleset();
    // Fifty Imps with the hero's Ballista and Tent against a Runner and two hundred Gogs: a share
    // of 0.03. The Runner wounds the Imps, so that the commanded Tent has a patient and takes its
    // turns (BAT-WAR-007); the Ballista's turn asks the retreat test, the Tent's does not.
    let mut s = led(
        (&[(IMP, 50)], &[(RUNNER, 1), (GOG, 200)]),
        KEEPER,
        10_000,
        2,
    );
    s.war_machines[0] = vec![super::creature(BALLISTA), super::creature(TENT)];
    let mut state = BattleState::new(&r, &s, 4).unwrap();
    let mut seen = [false; 2];
    let mut legal = h3_battle::LegalCommands::new();
    for _ in 0..12 {
        let Some(side) = state.side_to_act() else {
            break;
        };
        let command = match (side, active(&state)) {
            (DEFENDER, RUNNER) => {
                h3_battle::legal_commands(&state, &r, side, &mut legal);
                legal
                    .iter()
                    .copied()
                    .find(|c| matches!(c, Command::Attack { target, .. } if *target == StackId(0)))
                    .unwrap_or(Command::Defend)
            }
            (_, BALLISTA) => {
                assert_eq!(decide(&state, &r), Command::Retreat);
                seen[0] = true;
                Command::Defend
            }
            (_, TENT) => {
                let heal = decide(&state, &r);
                assert!(matches!(heal, Command::Heal { .. }), "{heal:?}");
                seen[1] = true;
                heal
            }
            _ => Command::Defend,
        };
        play(&mut state, &r, command);
    }
    assert_eq!(seen, [true, true]);
}

// covers: BAT-AI-024
#[test]
fn with_the_slip_the_choice_reads_what_the_predictions_left() {
    let r = ruleset_as("t:faithful");
    // The Runners' (stack 1) strike plans the Imp (stack 0) dead; each walker's records of its
    // side clear its own.
    let s = led((&[(IMP, 1)], &[(RUNNER, 10)]), KEEPER, 0, 2);
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    play(&mut state, &r, Command::Defend);
    let (imp, runners) = (StackId(0), StackId(1));
    let ctx = computer::context(&state, &r, ATTACKER);
    let mut sc = SpellContext::new(&state, &r, (&ctx, ATTACKER), &mut Rng::from_seed(1));
    assert!(!sc.at_risk());
    assert_eq!(sc.threat_enemy(runners), Some(imp));
    let answer = retreat::test(&state, &r, ATTACKER, &mut Rng::from_seed(1), true);
    let predicted = answer.predicted.unwrap();
    assert!(matches!(
        predicted.overwrites,
        [
            Some(Overwrite::Walker { walker: w0, .. }),
            Some(Overwrite::Walker { walker: w1, .. })
        ] if w0 == imp && w1 == runners
    ));
    sc.after_retreat(&predicted);
    assert!(sc.at_risk());
    assert_eq!(sc.threat_enemy(runners), None);
    // Teleport's refill brings the context's records back; the planned damage stays.
    sc.refill();
    assert_eq!(sc.threat_enemy(runners), Some(imp));
    assert!(sc.at_risk());
    // Without the slip the test keeps nothing.
    let fixed = ruleset_as("t:fixed");
    let a = retreat::test(&state, &fixed, ATTACKER, &mut Rng::from_seed(1), false);
    assert!(a.retreat && a.predicted.is_none());
}

// covers: BAT-AI-024
#[test]
fn a_predicted_shot_leaves_the_other_sides_records() {
    let r = ruleset_as("t:faithful");
    // The Imp walks, then the defender's Archer shoots: the attacker's records are the shot's, in
    // the Archer's context with the damage planned before it.
    let s = led((&[(IMP, 1)], &[(ARCHER, 5)]), KEEPER, 0, 2);
    let state = BattleState::new(&r, &s, 1).unwrap();
    assert_eq!(active(&state), IMP);
    let answer = retreat::test(&state, &r, ATTACKER, &mut Rng::from_seed(1), true);
    let predicted = answer.predicted.unwrap();
    let Some(Overwrite::Shot { planned }) = predicted.overwrites[0] else {
        panic!("{:?}", predicted.overwrites);
    };
    assert!(predicted.overwrites[1].is_none());
    let ctx = computer::context(&state, &r, ATTACKER);
    let mut sc = SpellContext::new(&state, &r, (&ctx, ATTACKER), &mut Rng::from_seed(1));
    sc.after_retreat(&predicted);
    let shot = computer::context(&state, &r, DEFENDER).predicting(&planned);
    let want = computer::threat(&state, &r, &shot, StackId(0)).map(|t| t.enemy);
    assert_eq!(sc.threat_enemy(StackId(0)), want);
    assert_eq!(want, Some(StackId(1)));
    // A predicting context passes over a stack without hit points left, and its enemies so.
    let mut dead = Planned::default();
    dead.add(&state, StackId(1), u64::MAX);
    let spent = computer::context(&state, &r, ATTACKER).predicting(&dead);
    assert_eq!(computer::threat(&state, &r, &spent, StackId(0)), None);
    assert_eq!(computer::threat(&state, &r, &spent, StackId(1)), None);
}

// covers: BAT-AI-024
#[test]
fn a_predicted_walker_leaves_its_sides_records_by_stack_id() {
    let r = ruleset_as("t:faithful");
    // Two Runners against Gogs: on the first Runner's predicted turn the second records the Gogs,
    // which act after it, as its nearest within a turn; the walker's own record is cleared.
    let s = led((&[(RUNNER, 1), (RUNNER, 1)], &[(GOG, 5)]), KEEPER, 0, 2);
    let state = BattleState::new(&r, &s, 1).unwrap();
    let (first, second, gogs) = (StackId(0), StackId(1), StackId(2));
    assert_eq!(state.active(), Some(first));
    let o = Overwrite::Walker {
        walker: first,
        planned: Planned::default(),
    };
    let records = crate::spells::records_after(&state, &r, ATTACKER, o);
    assert!(records[first.index()].is_none());
    let t = records[second.index()].unwrap();
    assert_eq!((t.enemy, t.turns, t.mask), (gogs, 1, 1 << gogs.index()));
    assert!(records[gogs.index()].is_none());
}

/// `attacker` with the hero's Ballista, the hero without Artillery, its side marked to be asked
/// at the automatic Ballista's turn (BAT-WAR-009), against `defender`; the Ballista active.
fn handed(armies: super::Armies<'_>, facts: RetreatFacts) -> BattleState {
    let r = ruleset();
    let mut s = led(armies, facts, 10_000, 2);
    s.heroes[0].as_mut().unwrap().war_machines.ballista = None;
    s.war_machines[0] = vec![super::creature(BALLISTA)];
    s.leave_question = [true, false];
    let mut state = BattleState::new(&r, &s, 1).unwrap();
    while !state.automatic_turn() {
        play(&mut state, &r, Command::Defend);
    }
    assert_eq!(active(&state), BALLISTA);
    state
}

/// At the automatic Ballista's turn handed to its side the computer asks its retreat test and
/// leaves on a yes, else lets the machine act (0x477EE0; ADR-0027 point 15).
// covers: BAT-AI-027, BAT-AI-024
#[test]
fn at_the_handed_ballista_s_turn_the_computer_retreats_or_lets_it_act() {
    let r = ruleset();
    let automatic = Command::Automatic { ask_no_more: false };
    // Hopeless and worth keeping: Retreat, the fair actor alike; the parts as a human's.
    let state = handed((&[(IMP, 1)], &[(GOG, 20)]), KEEPER);
    assert_eq!(decide(&state, &r), Command::Retreat);
    let fair = crate::choose_fair(&state, &r, ATTACKER, &mut Rng::from_seed(5));
    assert_eq!(fair, Command::Retreat);
    let human = decision(&state, &r, ATTACKER, true);
    let mut stream = Rng::from_seed(5);
    assert!(human.retreat_test(&mut stream));
    assert_eq!(human.hero_cast(&mut stream), None);
    assert_eq!(human.action(&mut stream), automatic);
    // A hero not worth keeping: the machine acts, and the computer is asked again next turn.
    let state = handed((&[(IMP, 1)], &[(GOG, 20)]), RetreatFacts::default());
    assert_eq!(decide(&state, &r), automatic);
    assert_eq!(
        crate::choose_fair(&state, &r, ATTACKER, &mut Rng::from_seed(5)),
        automatic
    );
    // A choice the battle refuses there falls back to the machine's own turn, not Defend.
    assert_eq!(
        crate::checked(&state, &r, ATTACKER, Command::Defend),
        automatic
    );
    assert_eq!(
        crate::checked(&state, &r, ATTACKER, Command::Retreat),
        Command::Retreat
    );
}
