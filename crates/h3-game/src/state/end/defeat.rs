//! A defeated player's steps (GAM-END-003; E10 T4, increment 1's design note §11; survey
//! `E10-teams.md` §3, `player_defeated` 0x4F11A0): its ownables neutral, its heroes into the pool
//! from the last of its list, its tavern offers freed.

use h3_contracts::PlayerId;

use crate::command::{AdventureSink, Sink};
use crate::town::leave::{Leave, leave};
use crate::{GameRuleset, GameState};

/// Runs a defeated `player`'s steps in the original's order (design note §11; survey §3 steps 3
/// to 8), after the check set its defeat (step 2; step 1, the battle's retreat and surrender
/// cleared, is the tavern offers' below: a hero they returned is still in a slot):
///
/// 1. its Shipyards, then its mines and Lighthouses, then its dwellings, then its map garrisons
///    neutral, each told freed (`h3_adventure::AdventureState::free_owned`: a mine's guards, a
///    dwelling's counts and a garrison's army kept; the towns' dwelling counts follow the owners,
///    ADV-OWN-004), then each freed garrison's view told to every player that sees it, its owner
///    changed for all (ADV-GAR-006, as a capture's, [`crate::garrisons::tell_all`]);
/// 2. its heroes on the map from the last of its list to the first (GAM-HER-003's list: a
///    town's garrison hero is in none, and a defeated player owns no town), each taken off the
///    map as a dismissed hero (`h3_adventure::AdventureState::remove_hero`: `HeroRemoved` to it
///    and the players that see the tile, its boat freed, its marks gone) and leaving the game
///    without return (`town::leave::leave`, [`Leave::Gone`]: its type free, one creature of its
///    first starting stack, its spell points full, its artifacts kept);
/// 3. its two tavern offers freed ([`crate::town::tavern::free_offers`]).
///
/// Not touched: its treasury, its marks, its artifacts on the map, its open decisions and its
/// turn (the check's). `player` may be the one acting (its last hero lost in its own battle).
// rule: GAM-END-003
pub(super) fn steps<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    sink: &mut S,
) {
    let parts = (rules.core(), rules.adventure());
    let freed = state
        .adventure
        .free_owned(parts, player, &mut AdventureSink(&mut *sink));
    for index in freed {
        if state.adventure.garrison_removable(index).is_some() {
            crate::garrisons::tell_all(state, rules, index, sink);
        }
    }
    for hero in state.adventure.hero_list(player).into_iter().rev() {
        let removed = state.adventure.remove_hero(
            rules.core(),
            (player, hero),
            &mut AdventureSink(&mut *sink),
        );
        // The list's heroes are the player's on the map: each is removed.
        removed
            .into_iter()
            .for_each(|removed| leave(state, rules, &removed, Leave::Gone));
    }
    crate::town::tavern::free_offers(state, player, sink);
}
