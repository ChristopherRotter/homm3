//! Tests of the scenario's conditions as the computer reads them (E31 T5a): the settled goal and
//! loss, and whether the goal counts for a player, on the crate's plain game (red and blue, both
//! human, teams 0 and 1).

use h3_contracts::HeroId;

use super::*;
use crate::GameSetup;
use crate::tests::{rules, setup};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The plain game with `edit` made to its setup.
fn game(edit: impl FnOnce(&mut GameSetup)) -> GameState {
    let rules = rules();
    let mut setup = setup();
    edit(&mut setup);
    GameState::new(&rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Flag every mine, computers too or not.
fn mines(computers_too: bool) -> Victory {
    Victory::Special {
        goal: Goal::Mines,
        standard_also: true,
        computers_too,
    }
}

// covers: CPU-SIM-013
#[test]
fn a_goal_counts_for_a_team_with_a_human_or_with_its_computers_flag() {
    // The standard victory: no goal, and it counts for nobody.
    let state = game(|_| {});
    assert_eq!(goal(&state), None);
    assert!(!counts(&state, RED));
    // Red a computer alone on its team: only blue counts.
    let state = game(|s| {
        s.victory = mines(false);
        s.players[0].human = false;
    });
    assert_eq!(goal(&state), Some(Goal::Mines));
    assert!(!counts(&state, RED));
    assert!(counts(&state, BLUE));
    // Its ally human: it counts for red too.
    let state = game(|s| {
        s.victory = mines(false);
        s.players[0].human = false;
        s.players[1].team = 0;
    });
    assert!(counts(&state, RED));
    // The computers' flag: for every player, a player outside the game too.
    let state = game(|s| {
        s.victory = mines(true);
        s.players[0].human = false;
        s.players[1].human = false;
    });
    assert!(counts(&state, RED));
    assert!(counts(&state, PlayerId::new(7)));
    // Without it and no human at all: for nobody.
    let state = game(|s| {
        s.victory = mines(false);
        s.players[0].human = false;
        s.players[1].human = false;
    });
    assert!(!counts(&state, BLUE));
}

// covers: CPU-SIM-013
#[test]
fn the_values_read_a_town_or_hero_loss_and_never_the_times() {
    let state = game(|s| s.loss = Loss::Time { days: 30 });
    assert_eq!(state.loss(), Loss::Time { days: 30 });
    assert_eq!(loss(&state), None);
    // Red's hero's loss, blue a computer: kept by the build, read.
    let red_hero = Loss::Hero(Some(HeroId::new(0)));
    let state = game(|s| {
        s.loss = red_hero;
        s.players[1].human = false;
    });
    assert_eq!(loss(&state), Some(red_hero));
    // Two human teams: the build drops it.
    let state = game(|s| s.loss = red_hero);
    assert_eq!(loss(&state), None);
}
