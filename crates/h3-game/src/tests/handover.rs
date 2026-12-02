//! Tests of the host's hand-over (GAM-END-008; E10 T6a, increment 1's design note `E10-design.md`
//! §14): a human player's colour handed to the computer by the system actor, its flag cleared and
//! told to every player, its turn, decisions and pieces kept, the last human's ending the game;
//! refused for a defeated player, a computer and after the end. A battle after it in `battles.rs`.

use super::decisions::{self, BLUE, RED, play};
use super::system::system;
use super::*;

/// The hand-over of `player`.
const fn hand_over(player: PlayerId) -> SystemCommand {
    SystemCommand::HandOver { player }
}

// covers: GAM-END-008, GAM-END-005
#[test]
fn the_host_hands_a_human_over_and_the_last_ends_the_game() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    // Blue, not in its turn: its flag cleared, told to every player; red's turn goes on, the game
    // too (red is human).
    let before = state.clone();
    let events = system(&mut state, &rules, hand_over(BLUE)).unwrap();
    let told = GameEvent::PlayerHandedOver { player: BLUE };
    assert_eq!(events, [told]);
    assert_eq!(
        (state.human(RED), state.human(BLUE)),
        (Some(true), Some(false))
    );
    assert_ne!(state.state_hash(), before.state_hash());
    for viewer in [Viewer::Player(RED), Viewer::Player(BLUE)] {
        assert_eq!(project(&told, viewer), Some(told));
    }
    let seen = observe(&state, &rules, Viewer::Player(RED));
    let humans: Vec<bool> = seen.players.iter().map(|p| p.human).collect();
    assert_eq!(humans, [true, false]);
    assert!(state.is_acting(RED) && !state.is_acting(BLUE));
    assert_eq!(state.result(), None);
    // Refused, nothing changed: blue again (a computer now), a stranger, from a player.
    use GameCommandError as E;
    assert_eq!(
        system(&mut state, &rules, hand_over(BLUE)),
        Err(E::NotHuman(BLUE))
    );
    let stranger = PlayerId::new(5);
    assert_eq!(
        system(&mut state, &rules, hand_over(stranger)),
        Err(E::UnknownPlayer(stranger))
    );
    for player in [RED, BLUE] {
        let command = GameCommand::System(hand_over(RED));
        assert_eq!(
            play(&mut state, &rules, player, command),
            Err(E::SystemOnly)
        );
    }
    // Not listed: the host issues it.
    assert_eq!(legal_commands(&state, &rules, Actor::System), []);
    // Red, the last human, in its own turn: the check ends the game for want of a human (two
    // teams left, no winner), red's turn ended without `TurnEnded`.
    let events = system(&mut state, &rules, hand_over(RED)).unwrap();
    let result = GameResult {
        winner: None,
        why: EndReason::NoHumanLeft,
    };
    assert_eq!(
        events,
        [
            GameEvent::PlayerHandedOver { player: RED },
            GameEvent::GameOver { result },
        ]
    );
    assert_eq!(state.result(), Some(result));
    assert!(!state.is_acting(RED));
    // After the end the hand-over is refused first.
    assert_eq!(
        system(&mut state, &rules, hand_over(BLUE)),
        Err(E::GameOver)
    );
}

// covers: GAM-END-008, GAM-END-003
#[test]
fn a_defeated_player_is_not_handed_over() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let defeat = Defeat {
        day: 1,
        why: DefeatReason::DaysOut,
    };
    state.set_defeated(BLUE, Some(defeat));
    assert_eq!(
        system(&mut state, &rules, hand_over(BLUE)),
        Err(GameCommandError::Defeated(BLUE))
    );
    assert_eq!(state.human(BLUE), Some(true));
}

// covers: GAM-END-008, GAM-SYS-001, GAM-SYS-002
#[test]
fn the_hand_over_keeps_the_turn_the_decisions_and_the_pieces() {
    let rules = rules();
    let mut state = decisions::game(&rules, 0);
    // Red enters the Cartographer: its offer is open in its turn.
    let enter = [Pos::new(1, 0, 0), Pos::new(2, 0, 0)];
    play(&mut state, &rules, RED, decisions::move_hero(0, &enter)).unwrap();
    assert!(state.decision(RED).is_some());
    let before = state.clone();
    let events = system(&mut state, &rules, hand_over(RED)).unwrap();
    assert_eq!(events, [GameEvent::PlayerHandedOver { player: RED }]);
    // Only the flag moved: the turn, the decision, the heroes and the treasury are as they were.
    assert!(state.is_acting(RED));
    assert_eq!(state.decision(RED), before.decision(RED));
    assert_eq!(state.adventure().heroes(), before.adventure().heroes());
    assert_eq!(state.treasury(RED), before.treasury(RED));
    assert_eq!(state.day(), before.day());
    // The host plays the colour on: its default answer, then its turn's end.
    system(&mut state, &rules, SystemCommand::Answer { player: RED }).unwrap();
    assert!(!state.has_decision(RED));
    system(&mut state, &rules, SystemCommand::EndTurn { player: RED }).unwrap();
    assert!(state.is_acting(BLUE));
    assert_eq!(hand_over(BLUE).player(), BLUE);
}
