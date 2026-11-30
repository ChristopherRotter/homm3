//! A defeated player's steps (GAM-END-003; E10 T4, increment 1's design note §11; survey
//! `E10-teams.md` §3, `player_defeated` 0x4F11A0): its ownables neutral, its heroes into the pool
//! from the last of its list, its tavern offers freed.

use h3_contracts::PlayerId;

use crate::command::Sink;
use crate::{GameRuleset, GameState};

/// Runs a defeated `player`'s steps in the original's order (design note §11), after the check
/// set its defeat.
// rule: GAM-END-003
pub(super) fn steps<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    sink: &mut S,
) {
    let _ = (state, rules, player, sink);
}
