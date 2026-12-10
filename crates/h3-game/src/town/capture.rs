//! The capture of a town as the game composes it (TWN-CAP-001, TWN-CAP-002; E09 T8a2, the town
//! epic's design note §11, ADR-0017's amendment point 7): the step that entered an undefended
//! town, or since E09 T8b1 a siege won (after the winner's levels, TWN-CAP-003), returned it
//! (`AdventureOutcome::capture`), and the game applies it at once.

use alloc::vec::Vec;

use h3_adventure::AdventureState;
use h3_content::CAPTURE_CLEARS_FOR_HUMAN;
use h3_contracts::{PlayerId, TownId};
use h3_towns::{TownRuleset, Towns};

use super::leave::{self, Leave};
use super::view::Told;
use super::{adventure_reveal, lighthouse, portal, team};
use crate::command::{AdventureSink, Sink};
use crate::{GameRuleset, GameState};

/// Captures `town` for `player`, whose hero entered it undefended or won its siege: the town's
/// reveal (`h3_towns::reveal`, [`adventure_reveal`]), since E09 T28a its garrison hero out of the
/// game first, its type back in the pool (since E09 T28b2 only a garrison hero without a stack,
/// which did not defend: `TWN-QUIRK-11`, T-5, faithful; one that defended and lost left with its
/// battle; [`AdventureState::release_town_hero`]), then the adventure's capture
/// ([`AdventureState::capture_town`]: the owner, the empty garrison, the reveal; `TownCaptured`
/// then `TilesRevealed`), then, only after a capture, the day's mark's rule (since E09 T18b1,
/// decision 43; since E09 T89a by teams under `TWN-QUIRK-42`'s flag, [`clears_mark`]:
/// [`Towns::captured`] clears it when a team with a human takes the town from a team without
/// one; otherwise it is kept), then the Capitol's
/// limit on the store of towns ([`Towns::apply_capitol_limit`]) with whether `player` owns another
/// town (by the adventure's owners) with a standing Capitol ([`holds_capitol`]), then a standing
/// Portal of Summoning that holds nothing drawn for `player` from its stream (TWN-GRO-007, E09
/// T26b, decision 82: [`portal::at_capture`]), then the towns' sea points counted anew
/// (TWN-LHT-001, E09 T68c, [`lighthouse::changed`]: `strict-fixed`'s own towns), then each view
/// the capture changed told to its viewer (E09 T18b2a, [`Told`]: the town's by every player that
/// sees it, its owner, mark, Capitol and garrison; for a town with a standing Tavern, the old and
/// the new owner's of every town, whose garrison levels it counts, TWN-VEW-002; E09 T8a2 told the
/// Capitol's limit alone). One infallible application: the step checked it; a town the store or
/// the map lacks changes nothing (the store holds every town of the map). A team is its players
/// by the setup's teams (E10 T3a, `AdventureState::allied`): a town of the hero's team is no
/// capture.
// rule: TWN-CAP-001, TWN-CAP-002, TWN-BLD-004, TWN-VEW-002, TWN-GRO-007, TWN-SET-005
// rule: TWN-LHT-001
pub(crate) fn capture<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    (town, player): (TownId, PlayerId),
    sink: &mut S,
) {
    let part = rules.towns();
    let adventure = state.adventure();
    let old_owner = adventure
        .map()
        .town_object(town)
        .and_then(|index| adventure.owner(index));
    let Some(record) = state.towns().get(town) else {
        return;
    };
    let reveal = adventure_reveal(record, rules);
    // rule: TWN-VEW-002
    let told = if S::RECORDS {
        let every: Vec<PlayerId> = if h3_towns::has_tavern(record, part) {
            old_owner.into_iter().chain([player]).collect()
        } else {
            Vec::new()
        };
        Told::before::<S>(state, rules, &[town], &every)
    } else {
        Told::default()
    };
    // rule: TWN-CAP-001
    // The map has the town: the store and the map hold the same towns (`GameSetupError::
    // TownCount`), so the capture's viewers (none for a town the map lacks) are not needed.
    let (adventure, _) = state.adventure_with_heroes();
    let events = &mut AdventureSink(&mut *sink);
    // `TWN-QUIRK-11` (T-5): a garrison hero without a stack leaves the game (TWN-SET-005; since
    // E09 T38b1 the leave's, TWN-TAV-006: no return).
    let released = adventure.release_town_hero(town, events);
    let _ = adventure.capture_town(rules.core(), town, player, reveal, events);
    if let Some(released) = released {
        leave::leave(state, rules, &released, Leave::Gone);
    }
    // rule: TWN-BLD-004
    let clear = clears_mark(state, rules, old_owner, player);
    state.towns_mut().captured(town, clear);
    // rule: TWN-CAP-002
    let holds_another = holds_capitol(state.adventure(), state.towns(), part, player, town);
    state
        .towns_mut()
        .apply_capitol_limit(town, part, holds_another);
    // rule: TWN-GRO-007
    portal::at_capture(state, rules, town, player);
    // rule: TWN-LHT-001
    lighthouse::changed(state, rules);
    told.tell(state, rules, sink);
}

/// Whether a capture by `captor` from `old_owner` (read before it) clears the town's day's mark
/// (TWN-BLD-004 amended; `TWN-QUIRK-42`, E09 T89a, design note §164): with
/// `quirk.town.capture_clears_for_human` on (`faithful`), when the old owner's team holds no human
/// and the captor's does ([`team::team_has_human`]; the original's `town_change_owner` 0x4C633B to
/// 0x4C63B8), so a human team builds the same day where a computer-only team built in today, never
/// the reverse; a neutral old owner keeps it (the original skips the test; no build marks a
/// neutral town). Off (`strict-fixed`): every capture keeps the mark (the town was built in today,
/// whoever owns it).
// rule: TWN-BLD-004
fn clears_mark(
    state: &GameState,
    rules: &GameRuleset,
    old_owner: Option<PlayerId>,
    captor: PlayerId,
) -> bool {
    rules.core().quirks().is_enabled(CAPTURE_CLEARS_FOR_HUMAN)
        && old_owner.is_some_and(|old| !team::team_has_human(state, old))
        && team::team_has_human(state, captor)
}

/// Whether `player` owns a town other than `town` (by the adventure's owners) with a standing
/// Capitol (TWN-CAP-002, TWN-BLD-002: one Capitol a player, the original's `player_has_capitol`
/// 0x4B9F40): the capture's limit and the build's test (E09 T18b1) read it alike.
pub(crate) fn holds_capitol(
    adventure: &AdventureState,
    towns: &Towns,
    part: &TownRuleset,
    player: PlayerId,
    town: TownId,
) -> bool {
    let map = adventure.map();
    map.towns().iter().any(|&index| {
        adventure.owner(index) == Some(player)
            && map
                .town_id(index)
                .is_some_and(|other| other != town && towns.capitol(other, part))
    })
}
