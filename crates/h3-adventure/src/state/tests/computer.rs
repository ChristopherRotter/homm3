//! Tests of a computer player's movement bonus (ADV-MOV-014, E31 T5h; AI-Q72): the kinds at the
//! build and as the game sets them, the seats' human flag, the bonus by the difficulty's row and
//! the owner's kind, colour (`AI-QUIRK-6` both ways) and human flag, on land and at sea, at the
//! game's and a turn's start and in the day's maximum the computer reads, and the hash.

use std::string::ToString;
use std::vec;
use std::vec::Vec;

use super::*;
use crate::setup::{HUMAN_KIND, Pos, Seat};
use crate::testing::{PIKEMAN, army, hero_at, movement_rules_with, world};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const SAILOR: HeroId = HeroId::new(1);
const WALKER: HeroId = HeroId::new(2);

/// The base pack's bonus above Hard, by kind 0 to 3.
const BONUS: [u32; 4] = [75, 75, 125, 75];

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The `faithful` test rules with two difficulty rows: 0 without a bonus (Hard's), 1 with the
/// base pack's (Expert's); `AI-QUIRK-6` on when `limited`.
fn rules(limited: bool) -> Rules {
    movement_rules_with(
        true,
        16,
        |core| {
            if limited {
                let flag = "quirk.adventure.computer_bonus_first_six_colours".to_string();
                core.profiles[0].quirks.push((flag, true));
            }
        },
        |part| {
            let mut expert = part.starting_resources[0].clone();
            expert.computer_movement = vec![75, 75, 125, 75];
            part.starting_resources.push(expert);
        },
    )
}

/// A 16 × 16 map, grass but for the sea from column 4, an empty boat at (5, 2): blue's hero 1 on
/// the shore at (3, 2), red's hero 2 at (1, 12); red human, blue a computer of `colour`, at
/// `difficulty`.
fn setup(difficulty: u8, colour: u8) -> AdventureSetup {
    let mut rows = vec!["gggg~~~~~~~~~~~~"; 16];
    rows[2] = "gggg~b~~~~~~~~~~";
    let heroes = vec![
        hero_at(1, 1, p(3, 2), &[PIKEMAN]),
        hero_at(2, 0, p(1, 12), &[PIKEMAN]),
    ];
    let mut setup = world(&rows, 1, heroes);
    setup.difficulty = difficulty;
    setup.seats[1] = Seat {
        colour,
        human: false,
        team: 1,
    };
    setup
}

fn started(rules: &Rules, setup: &AdventureSetup) -> AdventureState {
    let mut state = AdventureState::new(&rules.0, &rules.1, setup, &mut draws()).unwrap();
    state.start_game(&rules.0, &rules.1, &[], &[]);
    state
}

/// The day's land points of a pikeman's army without details or bonus.
fn land(rules: &Rules) -> u32 {
    crate::day_points(&rules.0, &rules.1, None, &army(&[PIKEMAN]), (0, 0))
}

/// `player`'s hero's day's maximum after its turn's start.
fn maximum(state: &mut AdventureState, rules: &Rules, player: PlayerId, hero: HeroId) -> u32 {
    state.start_turn(&rules.0, &rules.1, &[], player);
    let on = state.hero(hero).unwrap();
    assert_eq!(on.movement, on.max_movement);
    on.max_movement
}

// covers: ADV-MOV-014, GAM-SET-005
#[test]
fn a_computers_heroes_get_their_rows_bonus_by_kind_on_land_and_at_sea() {
    let rules = rules(true);
    let land = land(&rules);
    let mut state = started(&rules, &setup(1, 1));
    // The build's kinds: a human's 3, a computer's 0 until the game's draw.
    assert_eq!(state.kind(RED), Some(HUMAN_KIND));
    assert_eq!(state.kind(BLUE), Some(0));
    assert_eq!(state.kind(PlayerId::new(2)), None);
    // The game's start already counts it; the human's hero none.
    assert_eq!(state.hero(SAILOR).unwrap().max_movement, land + 75);
    assert_eq!(state.hero(SAILOR).unwrap().movement, land + 75);
    assert_eq!(state.hero(WALKER).unwrap().max_movement, land);
    // Each kind its entry: +75, +50 more for kind 2, the human's kind +75; on land and at sea.
    let sea = crate::sea_day_points(&rules.0, &rules.1, None, (0, 0));
    for kind in 0..=HUMAN_KIND {
        state.set_kind(BLUE, kind);
        assert_eq!(state.kind(BLUE), Some(kind));
        let bonus = BONUS[usize::from(kind)];
        assert_eq!(state.computer_points(&rules.0, &rules.1, BLUE), bonus);
        let mut afloat = state.clone();
        assert_eq!(maximum(&mut state, &rules, BLUE, SAILOR), land + bonus);
        let maximum_of = state.day_maximum_of(&rules.0, &rules.1, &[], SAILOR);
        assert_eq!(maximum_of, Some(land + bonus));
        afloat.put_aboard(SAILOR, 0);
        assert_eq!(maximum(&mut afloat, &rules, BLUE, SAILOR), sea + bonus);
    }
    // The human's hero and a player not in the game get none.
    assert_eq!(maximum(&mut state, &rules, RED, WALKER), land);
    assert_eq!(state.computer_points(&rules.0, &rules.1, RED), 0);
    let nobody = PlayerId::new(2);
    assert_eq!(state.computer_points(&rules.0, &rules.1, nobody), 0);
    // A kind past the human's, or a player not in the game, is not set.
    state.set_kind(BLUE, HUMAN_KIND + 1);
    state.set_kind(nobody, 1);
    assert_eq!(
        (state.kind(BLUE), state.kind(nobody)),
        (Some(HUMAN_KIND), None)
    );
}

// covers: ADV-MOV-014
#[test]
fn a_row_without_the_bonus_gives_none() {
    let rules = rules(true);
    let land = land(&rules);
    let mut state = started(&rules, &setup(0, 1));
    for kind in 0..=HUMAN_KIND {
        state.set_kind(BLUE, kind);
        assert_eq!(state.computer_points(&rules.0, &rules.1, BLUE), 0);
        assert_eq!(maximum(&mut state, &rules, BLUE, SAILOR), land);
    }
    // A difficulty past the rows (a state built without the game's check): none either.
    let mut past = started(&rules, &setup(7, 1));
    assert_eq!(maximum(&mut past, &rules, BLUE, SAILOR), land);
}

// covers: ADV-MOV-014
#[test]
fn ai_quirk_6_the_bonus_skips_teal_and_pink_or_not() {
    for (limited, colour, bonus) in [
        (true, 5, 125),
        (true, 6, 0),
        (true, 7, 0),
        (false, 5, 125),
        (false, 6, 125),
        (false, 7, 125),
    ] {
        let rules = rules(limited);
        let mut state = started(&rules, &setup(1, colour));
        state.set_kind(BLUE, 2);
        let land = land(&rules);
        let got = maximum(&mut state, &rules, BLUE, SAILOR);
        assert_eq!(got, land + bonus, "flag {limited}, colour {colour}");
    }
}

// covers: ADV-MOV-014, GAM-SET-005
#[test]
fn a_hand_over_gives_the_bonus_of_the_humans_kind_and_a_take_over_takes_it() {
    let rules = rules(true);
    let land = land(&rules);
    let mut state = started(&rules, &setup(1, 1));
    let before = state.state_hash();
    // Red handed to the computer: its kind stays the human's, +75 from its next maximum.
    state.set_human(RED, false);
    assert_ne!(state.state_hash(), before);
    assert_eq!(state.hero(WALKER).unwrap().max_movement, land);
    assert_eq!(state.kind(RED), Some(HUMAN_KIND));
    assert_eq!(maximum(&mut state, &rules, RED, WALKER), land + 75);
    // Taken over again: none.
    state.set_human(RED, true);
    assert_eq!(maximum(&mut state, &rules, RED, WALKER), land);
    // A player not in the game changes nothing.
    let hash = state.state_hash();
    state.set_human(PlayerId::new(5), false);
    assert_eq!(state.state_hash(), hash);
}

// covers: GAM-SET-005
#[test]
fn the_kind_is_in_the_state_hash_and_a_fork_shares_it() {
    let rules = rules(true);
    let base = started(&rules, &setup(1, 1));
    let mut drawn = base.clone();
    drawn.set_kind(BLUE, 2);
    assert_ne!(drawn.state_hash(), base.state_hash());
    // The static map keeps it: the base state, which shared the map, still reads its own.
    assert_eq!((base.kind(BLUE), drawn.kind(BLUE)), (Some(0), Some(2)));
    let fork = drawn.clone();
    assert_eq!(fork.state_hash(), drawn.state_hash());
    let kinds: Vec<Option<u8>> = [RED, BLUE].iter().map(|&p| fork.kind(p)).collect();
    assert_eq!(kinds, [Some(HUMAN_KIND), Some(2)]);
}
