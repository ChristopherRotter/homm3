//! The travel to a town in the game (E09 T78; the town epic's design note §144): Town Portal's
//! arrival (TWN-TPT-003), after the adventure relocated the hero onto the town's entrance and the
//! game spent its spell points; since E09 T79a the Castle Gate's (TWN-CGT-001, §145), after the
//! adventure moved the source's visitor onto the destination's entrance. Since E09 T92c the
//! original computer's Town Portal in its own form (TWN-TPT-004, `TWN-QUIRK-38`, under AI-QUIRK-1's
//! flag; [`computer_portal`]): no arrival here at all.

use h3_content::ORIGINAL_COMPUTER_SLIPS;
use h3_contracts::{HeroId, PlayerId, TownId};

use super::{buildings, guild};
use crate::command::Sink;
use crate::state::Moment;
use crate::{GameRuleset, GameState};

/// Town Portal's arrival of `player`'s hero `hero` in the game (TWN-TPT-003; survey
/// `E09-travel-grail.md` §2.4, the original's `hero_relocate_spell` after `hero_relocate`
/// 0x41D930): the town whose entrance the hero now stands on, its visitor, has **its garrison
/// hero alone** learn its guild's spells ([`guild::learn_garrison`]; MCL-Q219, the user's (a),
/// design-m6 §6.25: the original lands the traveller lifted, so its `town_heroes_learn_spells`
/// 0x5BE030 finds no visitor; the traveller learns at its next trigger, a `Revisit`, the town's
/// opening, a build), then goal 10's test (`Moment::Entered`; `town_portal_transport_test`
/// 0x41D905, tested only in the player's own town). **No town visit** (TD-32, decision 239: no
/// building visited, no Stables, no Vortex) and no screen.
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
        guild::learn_garrison(state, rules, town, sink);
        state.moment(rules, Moment::Entered { town, hero }, player);
    });
}

/// Whether `player`'s Town Portal takes the original computer's form (TWN-TPT-004; E09 T92c,
/// `TWN-QUIRK-38`, as the Castle Gate's `town::gate::Form`): its `PlayerSetup::human` false
/// ([`GameState::human`]; never the seat's controller) and AI-QUIRK-1's
/// `quirk.computer.original_ai_slips` on (`faithful`; no flag of its own, decision 323). The caster
/// is always the player's own hero (GAM-SPL-001's first test), as the original's walk moves its
/// own. In that form the cast is the walk's jump (`ai_hero_walk` 0x4304DD..0x430539, `hero_relocate`
/// 0x41D930, not the human's `hero_relocate_spell` 0x41D360): no points minimum, no ground test,
/// the owner's own towns (below Advanced the nearest on the hero's level), the points and the cost
/// at the mastery on the destination's tile, and **no arrival** (no guild learning, no goal 10 test,
/// no visit: [`portal_arrival`] is the human's alone). Else the human's cast (TWN-TPT-001 to -003).
// rule: TWN-TPT-004
pub(crate) fn computer_portal(state: &GameState, rules: &GameRuleset, player: PlayerId) -> bool {
    state.human(player) == Some(false) && rules.core().quirks().is_enabled(ORIGINAL_COMPUTER_SLIPS)
}

/// The Castle Gate's arrival of `owner`'s hero `hero` at `town` in the game (TWN-CGT-001; design
/// §145; survey `E09-travel-grail.md` §3, the original's `town_castle_gate` 0x5D8480 after
/// `hero_relocate`): the town, whose visitor the hero now is, has its heroes learn its guild's
/// spells ([`guild::learn`]: the visitor, then the garrison hero), then **its buildings' visit
/// for the visitor alone** ([`buildings::by`]: the Mana Vortex, the Stables, the building visited
/// once; TD-32's Castle Gate trigger, decision 239: the original's `town_visit_buildings` for the
/// visitor, the destination's Order of Fire at once) with the visit's learning after it, as a
/// visit's end ([`buildings::visit`]'s). **No victory test** (TD-41: no `Moment`).
// rule: TWN-CGT-001, TWN-GLD-005, TWN-GLD-009, TWN-STB-001, TWN-ONC-001
pub(crate) fn gate_arrival<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    (town, hero, owner): (TownId, HeroId, PlayerId),
    sink: &mut S,
) {
    guild::learn(state, rules, town, sink);
    buildings::by(state, rules, town, [None, Some((hero, owner))], sink);
    guild::learn(state, rules, town, sink);
}
