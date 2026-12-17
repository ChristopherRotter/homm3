//! Tests of a player's Quick Combat setting (GAM-BAT-017; E24 M8 T6c, design-m8 §8.39): its own
//! command at any time while the game runs, never listed, told and shown to its player alone,
//! hashed; the hidden rule it feeds in `battles.rs`, the tactics phase in `manage.rs`, the
//! level-up's hold in `level_ups.rs`, the game's end in `end.rs`.

use super::decisions::{BLUE, RED, play};
use super::*;

const ON: GameCommand = GameCommand::QuickCombat { on: true };
const OFF: GameCommand = GameCommand::QuickCombat { on: false };

// covers: GAM-BAT-017
#[test]
fn a_players_quick_combat_is_its_own_set_at_any_time() {
    let rules = rules();
    let game = GameState::new(&rules, &setup(), 1).unwrap();
    assert!(game.is_acting(RED) && !game.is_acting(BLUE));
    assert_eq!(game.quick_combat(BLUE), Some(false));
    // Blue sets its own in red's turn; told to blue alone.
    let mut state = game.clone();
    let set = GameEvent::QuickCombatSet {
        player: BLUE,
        on: true,
    };
    assert_eq!(play(&mut state, &rules, BLUE, ON), Ok(vec![set]));
    assert_eq!(project(&set, Viewer::Player(BLUE)), Some(set));
    assert_eq!(project(&set, Viewer::Player(RED)), None);
    assert_eq!(
        (state.quick_combat(BLUE), state.quick_combat(RED)),
        (Some(true), Some(false))
    );
    assert!(state.is_acting(RED) && !state.is_acting(BLUE));
    // The observation's field its owner's alone; the hash covers it.
    let seen = |state: &GameState, player| observe(state, &rules, Viewer::Player(player));
    assert!(seen(&state, BLUE).quick_combat && !seen(&state, RED).quick_combat);
    assert_ne!(state.state_hash(), game.state_hash());
    // An unchanged value is accepted and told alike; off again is the game it was.
    let unchanged = state.clone();
    assert_eq!(play(&mut state, &rules, BLUE, ON), Ok(vec![set]));
    assert_eq!(state, unchanged);
    let off = vec![GameEvent::QuickCombatSet {
        player: BLUE,
        on: false,
    }];
    assert_eq!(play(&mut state, &rules, BLUE, OFF), Ok(off));
    assert_eq!((&state, state.state_hash()), (&game, game.state_hash()));
    // A world of red's (E31 T6e4a) keeps red's own, never blue's.
    for player in [RED, BLUE] {
        play(&mut state, &rules, player, ON).unwrap();
    }
    let world = state.world(&rules, RED, 7);
    assert_eq!(
        (world.quick_combat(RED), world.quick_combat(BLUE)),
        (Some(true), Some(false))
    );
}

// covers: GAM-BAT-017
#[test]
fn quick_combat_is_refused_for_an_unknown_player_and_the_system_and_never_listed() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 1).unwrap();
    let nobody = PlayerId::new(9);
    assert_eq!(state.quick_combat(nobody), None);
    assert_eq!(
        play(&mut state, &rules, nobody, ON),
        Err(GameCommandError::UnknownPlayer(nobody))
    );
    let mut events = Vec::new();
    let system = apply(&mut state, &rules, Actor::System, ON, &mut events);
    assert_eq!(
        (system, events.len()),
        (Err(GameCommandError::NotForSystem), 0)
    );
    // A setting, not a move: no actor's legal commands list it, on or off.
    for on in [false, true] {
        for player in [RED, BLUE] {
            play(&mut state, &rules, player, GameCommand::QuickCombat { on }).unwrap();
        }
        for actor in [Actor::Player(RED), Actor::Player(BLUE), Actor::System] {
            let listed = legal_commands(&state, &rules, actor);
            assert!(
                !listed
                    .iter()
                    .any(|c| matches!(c, GameCommand::QuickCombat { .. })),
                "{actor:?}"
            );
        }
    }
}
