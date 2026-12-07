//! The travel to a town in the game (E09 T78; the town epic's design note §144): Town Portal's
//! arrival (TWN-TPT-003), after the adventure relocated the hero onto the town's entrance and the
//! game spent its spell points. The Castle Gate's arrival joins it with E09 T79 (§145).

use h3_contracts::{HeroId, PlayerId};

use super::guild;
use crate::command::Sink;
use crate::state::Moment;
use crate::{GameRuleset, GameState};

/// Town Portal's arrival of `player`'s hero `hero` in the game (TWN-TPT-003; survey
/// `E09-travel-grail.md` §2.4, the original's `hero_relocate_spell` after `hero_relocate`
/// 0x41D930): the town whose entrance the hero now stands on, its visitor, has its heroes learn
/// its guild's spells ([`guild::learn`]: the visitor, then the garrison hero; the original's
/// `town_heroes_learn_spells` 0x5BE030), then goal 10's test (`Moment::Entered`;
/// `town_portal_transport_test` 0x41D905, tested only in the player's own town). **No town
/// visit** (TD-32, decision 239: no building visited, no Stables, no Vortex) and no screen.
// rule: TWN-TPT-003, TWN-GLD-005, GAM-VIC-014
pub(crate) fn portal_arrival<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    (player, hero): (PlayerId, HeroId),
    sink: &mut S,
) {
    let adventure = state.adventure();
    // The cast put the hero on a town's entrance (`h3_adventure::AdventureState::apply_cast`).
    let town = adventure
        .hero(hero)
        .and_then(|on| adventure.map().town_at(on.pos));
    let _ = town.map(|town| {
        guild::learn(state, rules, town, sink);
        state.moment(rules, Moment::Entered { town, hero }, player);
    });
}
