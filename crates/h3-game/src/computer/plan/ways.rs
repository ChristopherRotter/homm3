//! The teleporters' ways a hero came back through this turn (E31, AI-Q102; CPU-PLN-012): each
//! closed to it for the rest of the turn, or a value that reads the ground under the hero
//! (`ai_caster_record` 0x526D40, CPU-SPL-001) sends it back and forth between the two ends, a
//! point each, until its points are gone.

use h3_adventure::Pos;
use h3_contracts::HeroId;

use crate::GameState;

#[cfg(test)]
mod tests;

/// The one exit of the teleporter on `pos`: a Subterranean Gate's pair, the other member of a
/// two-way monolith's channel of two. None for any other tile, and for a teleporter with no exit
/// on `state`'s map or several, as the engine draws one of them (ADV-TEL-003); a player's world
/// ([`GameState::world`]) shows those it saw.
// rule: CPU-PLN-012
pub(in crate::computer) fn exit(state: &GameState, pos: Pos) -> Option<Pos> {
    let channels = state.adventure().map().channels();
    let mut members = channels.two_way_channels().map(|(_, members)| members);
    channels.gate_pair(pos).or_else(|| {
        members.find_map(|members| match *members {
            [at, other] | [other, at] if at == pos => Some(other),
            _ => None,
        })
    })
}

/// Whether the teleporter on `pos` is closed to `hero`, which came out this turn at each of its
/// own tiles in `crossed` (the turn's [`super::super::memory::Turn::crossed`]): at both its ends,
/// so through it and back.
// rule: CPU-PLN-012
pub(in crate::computer) fn closed(
    state: &GameState,
    crossed: &[(HeroId, Pos)],
    hero: HeroId,
    pos: Pos,
) -> bool {
    let came_out = |at: Pos| crossed.binary_search(&(hero, at)).is_ok();
    came_out(pos) && exit(state, pos).is_some_and(came_out)
}
