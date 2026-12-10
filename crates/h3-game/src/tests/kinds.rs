//! Tests of the players' kinds and a computer's movement bonus in the game (E31 T5h; AI-Q72): the
//! build draws a computer seat's kind from the setup stream at the start of its per-player step,
//! before its row and its bonus (GAM-SET-005; `new_game_heroes` 0x4C0214), a human's is 3; the
//! host's hand-over gives the colour the human's kind's bonus from its next turn start, the
//! take-over takes it away (ADV-MOV-014, GAM-END-008, -009).

use h3_adventure::{AdventureState, COMPUTER_KINDS, HUMAN_KIND};
use h3_kernel::{Rng, StreamId};

use super::decisions::{BLUE, RED, play};
use super::start::plain_start_rules;
use super::system::system;
use super::*;
use crate::BonusChoice;
use crate::start::{Built, run};

/// The test rules with the base pack's bonus on difficulty 1, [`setup`]'s (Expert's numbers):
/// +75 by kind, +50 more for kind 2.
fn bonus_rules() -> GameRuleset {
    let core = Arc::new(core(false));
    let mut pack = adventure_pack(vec![88, 25], 2);
    pack.starting_resources[1].computer_movement = vec![75, 75, 125, 75];
    let part = AdventureRuleset::compile(&core, &[pack]).unwrap();
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// The build's per-player step run alone on `setup` from the setup stream of `seed` as the game
/// builds it, with the stream at the step's start; returns the adventure after it and the stream
/// at the step's start and end.
fn step(rules: &GameRuleset, setup: &GameSetup, seed: u64) -> (AdventureState, Rng, Rng) {
    let mut draws = Rng::for_stream(seed, StreamId::SETUP);
    let (part, mut heroes, mut pool, _, _) = setup.adventure_setup(rules, &mut draws).unwrap();
    let mut adventure =
        AdventureState::new(rules.core(), rules.adventure(), &part, &mut draws).unwrap();
    let row = &rules.adventure().starting_resources()[usize::from(setup.difficulty)];
    let start = draws.clone();
    let mut built = Built {
        part: &part,
        heroes: &mut heroes,
        pool: &mut pool,
        adventure: &mut adventure,
    };
    run(rules, setup, row, &mut built, &mut draws);
    (adventure, start, draws)
}

// covers: GAM-SET-005
#[test]
fn a_computer_seats_kind_is_drawn_before_its_row_and_bonus_a_humans_is_3() {
    let rules = plain_start_rules();
    let mut setup = setup();
    // Both computers, red with the gold bonus: red's kind, red's gold, then blue's kind.
    setup.players[0].human = false;
    setup.players[1].human = false;
    setup.players[0].bonus = Some(BonusChoice::Gold);
    let kinds = u32::from(COMPUTER_KINDS);
    let mut seen = [false; 3];
    for seed in 0..24 {
        let (adventure, start, end) = step(&rules, &setup, seed);
        let mut expected = start;
        let red = u8::try_from(expected.below(kinds)).unwrap();
        expected.range_inclusive(5, 10);
        let blue = u8::try_from(expected.below(kinds)).unwrap();
        assert_eq!(
            (adventure.kind(RED), adventure.kind(BLUE)),
            (Some(red), Some(blue))
        );
        // Nothing else drawn in the step.
        assert_eq!(end, expected);
        seen[usize::from(red)] = true;
    }
    assert_eq!(seen, [true; 3]);
    // Humans draw nothing: the stream as it came, their kind 3.
    let (adventure, start, end) = step(&rules, &self::setup(), 5);
    assert_eq!(end, start);
    assert_eq!(adventure.kind(RED), Some(HUMAN_KIND));
    assert_eq!(adventure.kind(BLUE), Some(HUMAN_KIND));
}

// covers: GAM-SET-005
#[test]
fn a_computer_seat_moves_the_setup_streams_later_draws() {
    let rules = plain_start_rules();
    let mut human = setup();
    human.players[1].bonus = Some(BonusChoice::Gold);
    let mut computer = human.clone();
    computer.players[0].human = false;
    // Blue's gold comes one draw later with a red computer: for some seed it differs.
    let differs = (0..16).any(|seed| {
        let gold = |setup: &GameSetup| {
            let state = GameState::new(&rules, setup, seed).unwrap();
            state.treasury(BLUE).unwrap().to_vec()
        };
        gold(&human) != gold(&computer)
    });
    assert!(differs);
    // The kind is kept in the game's state and hashed with it.
    let state = GameState::new(&rules, &computer, 3).unwrap();
    assert!(state.adventure().kind(RED).unwrap() < COMPUTER_KINDS);
    assert_eq!(state.adventure().kind(BLUE), Some(HUMAN_KIND));
}

// covers: ADV-MOV-014, GAM-END-008, GAM-END-009
#[test]
fn a_colour_handed_over_gets_the_humans_kinds_bonus_from_its_next_turn() {
    let rules = bonus_rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let blue_hero = HeroId::new(1);
    let maximum = |state: &GameState| state.adventure().hero(blue_hero).unwrap().max_movement;
    let human = maximum(&state);
    // Handed over: its maximum as it was until blue's next turn start, then +75 (kind 3).
    system(&mut state, &rules, SystemCommand::HandOver { player: BLUE }).unwrap();
    assert_eq!(maximum(&state), human);
    assert_eq!(state.adventure().kind(BLUE), Some(HUMAN_KIND));
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(maximum(&state), human + 75);
    // Taken over again: none from its next turn start.
    system(&mut state, &rules, SystemCommand::TakeOver { player: BLUE }).unwrap();
    play(&mut state, &rules, BLUE, GameCommand::EndTurn).unwrap();
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(maximum(&state), human);
}

// covers: ADV-MOV-014, GAM-SET-005
#[test]
fn a_computer_built_as_one_gets_its_drawn_kinds_bonus_from_the_start() {
    let rules = bonus_rules();
    // Blue's hero with an army of its own: the same points whatever the seed.
    let mut plain = setup();
    plain.heroes[1].army = HeroArmy::Custom(vec![ArmyStack {
        slot: 0,
        creature: IMP,
        count: 3,
    }]);
    let mut setup = plain.clone();
    setup.players[1].human = false;
    let blue_hero = HeroId::new(1);
    let human = GameState::new(&rules, &plain, 7).unwrap();
    let base = human.adventure().hero(blue_hero).unwrap().max_movement;
    for seed in 0..12 {
        let state = GameState::new(&rules, &setup, seed).unwrap();
        let kind = state.adventure().kind(BLUE).unwrap();
        let bonus = if kind == 2 { 125 } else { 75 };
        let on = state.adventure().hero(blue_hero).unwrap();
        assert_eq!(on.max_movement, base + bonus, "seed {seed}, kind {kind}");
    }
}
