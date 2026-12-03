//! Tests of the score (GAM-SCO-001, -002; E10 T10c, increment 2's design note §32): the base and
//! the final score on every difficulty against the original's `f32` factors, who has a score
//! once the game is over, the Grail's finder in the score and the state's hash, and the
//! observation's (the viewer's own).

use h3_adventure::AdventureCommand;
use h3_content::ResourceId;
use h3_kernel::num::Real;
use proptest::prelude::*;

use super::*;
use crate::conditions::{Goal, GoalKind};
use crate::state::score::{DIFFICULTY_SCORE_FACTORS, base, total};
use crate::town::tests::{towns_rules, towns_setup};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The original's `difficulty_score_factors` 0x67F558 as its `f32` bits, Easy to Impossible
/// (read from `Heroes3.exe`: 0.8, 1.0, 1.3, 1.6, 2.0).
const FACTOR_BITS: [u32; 5] = [
    0x3F4C_CCCD,
    0x3F80_0000,
    0x3FA6_6666,
    0x3FCC_CCCD,
    0x4000_0000,
];

/// An `f32`'s value from its bits (a normal positive number): the 24-bit mantissa over the power
/// of two its exponent gives.
fn f32_value(bits: u32) -> Real {
    let mantissa = i32::try_from(bits & 0x7F_FFFF | 0x80_0000).unwrap();
    let exponent = i32::try_from(bits >> 23 & 0xFF).unwrap() - 127 - 23;
    let two = Real::from_i32(2);
    let mut value = Real::from_i32(mantissa);
    for _ in 0..exponent.abs() {
        value = if exponent < 0 {
            value.checked_div(two).unwrap()
        } else {
            value.checked_mul(two).unwrap()
        };
    }
    value
}

/// The original's final score: the base times the `f32` factor in the x87 (the product exact),
/// truncated toward zero.
fn x87(base: i32, difficulty: usize) -> i32 {
    let product = Real::from_i32(base).checked_mul(f32_value(FACTOR_BITS[difficulty]));
    i32::try_from(product.unwrap().trunc_to_i64().unwrap()).unwrap()
}

/// GAM-SCO-001: 200 − (day + 10) / (towns + 5), + 25 for the Grail's finder, + 25 for a
/// conquest; negative after a long game (survey `E10-conditions.md` §3: 2 000 days, one town).
// covers: GAM-SCO-001
#[test]
fn the_base_falls_with_the_days_and_rises_with_the_towns_the_grail_and_a_conquest() {
    assert_eq!(base(1, 0, false, false), 198);
    assert_eq!(base(1, 1, false, false), 199);
    assert_eq!(base(84, 3, false, true), 214);
    assert_eq!(base(84, 3, true, true), 239);
    assert_eq!(base(84, 3, true, false), 214);
    assert_eq!(base(2_000, 1, false, false), -135);
    assert_eq!(base(u32::MAX, 0, false, false), -858_993_261);
}

/// GAM-SCO-002, A-63 (`ADV-QUIRK-67`): the factors are the executable's `f32` values; Easy is
/// 4·base/5, Very Hard 8·base/5, Normal and Impossible exact, and on Hard a multiple of 10 one
/// nearer zero than 13·base/10 (200 → 259, −130 → −168), any other base 13·base/10; a difficulty
/// past the five scores with Normal's factor (the module's agent's call).
// covers: GAM-SCO-002
#[test]
fn the_total_is_the_base_times_the_difficultys_f32_factor_truncated() {
    for ((factor, shift), bits) in DIFFICULTY_SCORE_FACTORS.into_iter().zip(FACTOR_BITS) {
        let exact = Real::from_i32(i32::try_from(factor).unwrap())
            .checked_div(Real::from_i32(1 << shift))
            .unwrap();
        assert_eq!(exact, f32_value(bits));
    }
    let totals = |base| (0..=5).map(|d| total(base, d)).collect::<Vec<_>>();
    assert_eq!(totals(200), [160, 200, 259, 320, 400, 200]);
    assert_eq!(totals(201), [160, 201, 261, 321, 402, 201]);
    assert_eq!(totals(-130), [-104, -130, -168, -208, -260, -130]);
    assert_eq!(totals(0), [0; 6]);
}

proptest! {
    /// GAM-SCO-002: on every difficulty the total equals the `f32` product's truncation, for
    /// every base an `i16` holds (design note §35's property).
    // covers: GAM-SCO-002
    #[test]
    fn the_total_equals_the_f32_product(base in any::<i16>(), difficulty in 0_u8..5) {
        let base = i32::from(base);
        prop_assert_eq!(total(base, difficulty), x87(base, usize::from(difficulty)));
    }
}

/// [`towns_setup`]'s game on `difficulty`: red's hero beside blue's town, red's own town, blue's
/// hero; blue's town taken and its days out, the check ends the game by conquest.
fn conquered(rules: &GameRuleset, difficulty: u8) -> GameState {
    let mut setup = towns_setup(rules);
    setup.heroes[0].pos = Pos::new(3, 1, 0);
    setup.difficulty = difficulty;
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![Pos::new(3, 0, 0)],
    });
    apply(&mut state, rules, Actor::Player(RED), step, &mut Vec::new()).unwrap();
    assert_eq!(state.score(RED), None, "the game goes on");
    state.set_days_without_town(BLUE, Some(0));
    state.check_end(rules, &mut Vec::new());
    assert_eq!(
        state.result(),
        Some(GameResult {
            winner: Some(0),
            why: EndReason::Conquest,
        })
    );
    state
}

/// GAM-SCO-001, -002: once the game is over each human player of the winning team not defeated
/// has a score, from the day, its own towns at the end and the conquest, on the game's
/// difficulty; the losers, a computer (one handed over too), a defeated ally and a player not in
/// the game have none, nor has anyone after a loss.
// covers: GAM-SCO-001, GAM-SCO-002
#[test]
fn a_won_games_human_winners_have_a_score() {
    let rules = towns_rules();
    // Day 1, red's two towns: 200 − 11 / 7 + 25.
    let state = conquered(&rules, 1);
    assert_eq!(
        state.score(RED),
        Some(Score {
            base: 224,
            total: 224,
        })
    );
    assert_eq!(state.score(BLUE), None);
    assert_eq!(state.score(PlayerId::new(5)), None);
    let state = conquered(&rules, 0);
    assert_eq!(state.score(RED).map(|s| s.total), Some(179));
    // Red a computer: no score.
    let mut computer = conquered(&rules, 1);
    computer.hand_over(RED, &mut Vec::new()).unwrap();
    assert_eq!(computer.score(RED), None);
    // A defeated player of the winning team has none (the module's agent's call).
    let mut defeated = conquered(&rules, 1);
    defeated.set_defeated(
        RED,
        Some(Defeat {
            day: 1,
            why: DefeatReason::DaysOut,
        }),
    );
    assert_eq!(defeated.score(RED), None);
    // A goal met by a human: no conquest's 25; a loss: nobody scores.
    let mut setup = towns_setup(&rules);
    setup.victory = Victory::Special {
        goal: Goal::Resources {
            resource: ResourceId::from_raw(0),
            amount: 1,
        },
        standard_also: true,
        computers_too: true,
    };
    let mut goal = GameState::new(&rules, &setup, 7).unwrap();
    goal.set_latches(Some(RED), None);
    goal.check_end(&rules, &mut Vec::new());
    assert_eq!(
        goal.result().map(|r| r.why),
        Some(EndReason::Goal {
            goal: GoalKind::Resources,
            player: RED,
        })
    );
    assert_eq!(
        goal.score(RED),
        Some(Score {
            base: 199,
            total: 199
        })
    );
    setup.loss = Loss::Time { days: 1 };
    let mut timed = GameState::new(&rules, &setup, 7).unwrap();
    timed.set_latches(None, Some(RED));
    timed.check_end(&rules, &mut Vec::new());
    assert_eq!(timed.result().map(|r| r.winner), Some(None));
    assert_eq!(timed.score(RED), None);
}

/// GAM-SCO-001, `ADV-STUB-23`: the Grail's finder adds 25 to its base alone; nobody is the finder
/// until E09's increment 8 digs; the state's hash tells a finder (the switch's byte's bit 1, its id
/// after it) and hashes a state without one as before.
// covers: GAM-SCO-001
#[test]
fn the_grails_finder_adds_25_and_is_hashed_only_when_set() {
    let rules = towns_rules();
    let mut state = conquered(&rules, 1);
    assert_eq!(state.grail_finder(), None);
    let hash = state.state_hash();
    state.set_grail_finder(Some(RED));
    assert_eq!(state.grail_finder(), Some(RED));
    assert_eq!(state.score(RED).map(|s| s.base), Some(249));
    let red = state.state_hash();
    state.set_grail_finder(Some(BLUE));
    assert_eq!(state.score(RED).map(|s| s.base), Some(224));
    let blue = state.state_hash();
    assert!(hash != red && red != blue && hash != blue);
    state.set_grail_finder(None);
    assert_eq!(state.state_hash(), hash);
    let endless = state.clone().endless();
    assert_ne!(endless.state_hash(), hash);
}

/// GAM-SCO-001, -002: the observation shows the viewer's own score, never another player's.
// covers: GAM-SCO-001, GAM-SCO-002
#[test]
fn the_observation_shows_the_viewers_own_score() {
    let rules = towns_rules();
    let state = conquered(&rules, 1);
    let seen = |player| observe(&state, &rules, Viewer::Player(player)).score;
    assert_eq!(seen(RED), state.score(RED));
    assert!(seen(RED).is_some());
    assert_eq!(seen(BLUE), None);
}
