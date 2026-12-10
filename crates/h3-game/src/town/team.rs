//! A team's humans as the town's rules read them (E09 T89a; design note `E09-design.md` §164): the
//! original's `team_has_human` 0x42B9E0 tests every colour of a team by its human flag, being in
//! the game or not (survey `E09-last-rules.md` §3.1: a defeated human counts).

use h3_contracts::PlayerId;

use crate::GameState;

/// Whether `player`'s team (GAM-TEM-001, [`GameState::team`]) holds a human player
/// ([`GameState::human`]), a defeated one included; false for a player that does not exist.
pub(crate) fn team_has_human(state: &GameState, player: PlayerId) -> bool {
    let Some(team) = state.team(player) else {
        return false;
    };
    (0..state.players())
        .filter_map(|p| u8::try_from(p).ok().map(PlayerId::new))
        .any(|p| state.team(p) == Some(team) && state.human(p) == Some(true))
}
