//! The dig's find in the game (TWN-DIG-001, GAM-SCO-001; E09 T82, the town epic's design note
//! §149; `ADV-STUB-23` lifted): the adventure's `Dig` lays the Hole, clears the Grail's presence
//! where it lay and gives the core's Grail artifact (the game's outcome: `HeroChanged`, the
//! artifact moment, GAM-VIC-004); a find by a human current player then makes it the Grail's
//! finder (the original's `grail_finder` 0x69950C, set at 0x40EFF3), whose score adds 25.

use h3_adventure::AdventureCommand;
use h3_contracts::PlayerId;

use crate::GameState;

/// Whether `command` is a dig while the Grail lies buried: asked before the command, for
/// [`found`] after it.
pub(crate) fn digs_for_grail(state: &GameState, command: &AdventureCommand) -> bool {
    matches!(command, AdventureCommand::Dig { .. }) && state.adventure().grail_buried()
}

/// After a command [`digs_for_grail`] asked of (`digging`), `player`'s: a dig that found the
/// Grail (it lies buried no more) by a player that counts as human makes `player` the Grail's
/// finder (GAM-SCO-001), the last such finder kept; a computer's find leaves it as it is.
// rule: TWN-DIG-001, GAM-SCO-001
pub(crate) fn found(state: &mut GameState, player: PlayerId, digging: bool) {
    if digging && !state.adventure().grail_buried() && state.human(player) == Some(true) {
        state.set_grail_finder(Some(player));
    }
}
