//! The Grail's building and the Grail at a battle's end in the game (TWN-GRB-001, TWN-GRB-003;
//! E09 T83a, the town epic's design note §150, §151): the town's hero whose Grail the building
//! takes (the hall's offer, the legal builds and the build read it), and the Grail each hero of a
//! side that did not win loses when its battle ends.

use h3_adventure::HeroOnMap;
use h3_content::Ruleset;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactPlace, HeroChange, grail_place};
use h3_towns::{BuildingId, Town, TownRuleset};

use crate::GameState;
use crate::command::Sink;

/// The town's hero for its Grail's building, with its owner and its Grail's place (TWN-GRB-001).
pub(crate) type Carrier = (HeroId, PlayerId, ArtifactPlace);

/// The hero of `player`'s town whose Grail the town's Grail's building takes, of the town's
/// `visitor` (the hero on its entrance, whoever owns it) and its `garrison` hero, with its owner
/// and its Grail's place ([`grail_place`]); none when that hero carries no Grail (TWN-GRB-001;
/// design note §150; survey `E09-travel-grail.md` §8.1, `town_grail_build` 0x5D30D0: the visitor
/// if one stands there, else the garrison hero, and that hero alone is tested, so a visitor
/// without the Grail hides the garrison hero's). With `any_visitor` (`TWN-QUIRK-36`, the
/// original's) the visitor whoever owns it, an ally's hero among them; without it only
/// `player`'s visitor, else the garrison hero (E09 decision 311; the flag waits for T83b,
/// `TWN-STUB-27`).
// rule: TWN-GRB-001
pub(crate) fn carrier(
    state: &GameState,
    core: &Ruleset,
    (visitor, garrison): (Option<&HeroOnMap>, Option<&HeroOnMap>),
    (player, any_visitor): (PlayerId, bool),
) -> Option<Carrier> {
    let visitor = visitor.filter(|on| any_visitor || on.owner == player);
    let on = visitor.or(garrison)?;
    let place = state
        .hero(on.id)
        .and_then(|details| grail_place(details, core))?;
    Some((on.id, on.owner, place))
}

/// [`carrier`] of `player`'s `town` as its visitor and garrison hero stand now.
// rule: TWN-GRB-001
pub(crate) fn town_carrier(
    state: &GameState,
    core: &Ruleset,
    town: TownId,
    player: PlayerId,
) -> Option<Carrier> {
    let adventure = state.adventure();
    let visitor = adventure
        .town_visitor(town)
        .and_then(|hero| adventure.hero(hero));
    // stub: TWN-STUB-27
    carrier(
        state,
        core,
        (visitor, adventure.town_hero(town)),
        (player, true),
    )
}

/// Whether `building` of `town`'s faction's record is a Grail's building (its role `grail`).
pub(crate) fn is_grail(town: &Town, part: &TownRuleset, building: BuildingId) -> bool {
    part.town(town.faction())
        .and_then(|record| record.building(building))
        .is_some_and(|building| building.roles.grail)
}

/// The Grail's building's taking (TWN-GRB-001; design note §150): the `carrier`'s Grail removed
/// from its details (the original's `hero_take_artifact` 0x4E2DD0 before `town_screen_show_build`),
/// told to its owner as any change of its details.
// rule: TWN-GRB-001
pub(crate) fn take<S: Sink>(
    state: &mut GameState,
    core: &Ruleset,
    (hero, owner, place): Carrier,
    sink: &mut S,
) {
    let take = HeroChange::RemoveArtifact(place);
    state.change_hero(core, hero, Some(owner), take, sink);
}

/// The Grail `hero` (of `owner`, its side's) loses as its side did not win its battle
/// (TWN-GRB-003; E09 T83a, decision 310; survey `E09-travel-grail.md` §13.1, TWN-8-6): one Grail,
/// at its place ([`grail_place`]), told to its owner as any change of its details; nothing for a
/// hero without one. The original's `battle_end` 0x4774A9 to 0x4774DD, before the experience and
/// the capture, for the loser's hero, the attacker's then the defender's in a draw, whatever made
/// the side lose (a retreat and a surrender too, as the wiki says).
// rule: TWN-GRB-003
pub(crate) fn lose<S: Sink>(
    state: &mut GameState,
    core: &Ruleset,
    (hero, owner): (HeroId, Option<PlayerId>),
    sink: &mut S,
) {
    if let Some(place) = state
        .hero(hero)
        .and_then(|details| grail_place(details, core))
    {
        state.change_hero(core, hero, owner, HeroChange::RemoveArtifact(place), sink);
    }
}
