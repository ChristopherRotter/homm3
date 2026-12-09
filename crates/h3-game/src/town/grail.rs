//! The Grail's building and the Grail at a battle's end in the game (TWN-GRB-001, TWN-GRB-003;
//! E09 T83a, the town epic's design note §150, §151): the town's hero whose Grail the building
//! takes (the hall's offer, the legal builds and the build read it), and the Grail each hero of a
//! side that did not win loses when its battle ends; since E09 T83b the morale and luck the
//! owner's Grail buildings give its heroes (TWN-GRB-002, [`owner_bonuses`]).

use h3_adventure::HeroOnMap;
use h3_content::{GRAIL_ANY_VISITOR, Ruleset};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactPlace, HeroChange, TownBonus, grail_place};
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
/// `player`'s visitor, else the garrison hero (E09 decision 311; the flag read by [`any_visitor`]
/// since T83b).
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

/// Whether the Grail's building takes the Grail of a visitor whoever owns it (`TWN-QUIRK-36`, the
/// flag `quirk.town.grail_any_visitor`, on in `faithful`: the original's), else only the town
/// owner's visitor's (E09 decision 311; T83b, `TWN-STUB-27` lifted).
// rule: TWN-GRB-001
pub(crate) fn any_visitor(core: &Ruleset) -> bool {
    core.quirks().is_enabled(GRAIL_ANY_VISITOR)
}

/// [`carrier`] of `player`'s `town` as its visitor and garrison hero stand now, the visitor by
/// [`any_visitor`].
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
    carrier(
        state,
        core,
        (visitor, adventure.town_hero(town)),
        (player, any_visitor(core)),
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

/// The morale and luck `player`'s towns give every hero of its, anywhere (TWN-GRB-002; E09 T83b,
/// design note §150; survey `E09-travel-grail.md` §8.3): each the largest over the towns it owns
/// (the adventure's owner of each town object, in `TownId` order) of [`h3_towns::owner_bonuses`],
/// with its building as the effect's source, the first such town in that order among the largest
/// (the original's `hero_morale` 0x4E39B0 and `hero_luck` 0x4E36C0 add +2 once, for the first of
/// the owner's towns with the building). None without a player (a neutral side's hero); an ally's
/// towns give nothing.
// rule: TWN-GRB-002
pub(crate) fn owner_bonuses(
    state: &GameState,
    part: &TownRuleset,
    player: Option<PlayerId>,
) -> (Option<TownBonus>, Option<TownBonus>) {
    let Some(player) = player else {
        return (None, None);
    };
    let adventure = state.adventure();
    let map = adventure.map();
    let better = |best: Option<TownBonus>, faction, given: Option<(BuildingId, u8)>| {
        let (id, amount) = given?;
        let amount = i8::try_from(amount).unwrap_or(i8::MAX);
        let index = u8::try_from(id.index()).unwrap_or(u8::MAX);
        let bonus = TownBonus {
            amount,
            faction,
            index,
        };
        Some(best.filter(|held| held.amount >= amount).unwrap_or(bonus))
    };
    (map.towns().iter())
        .filter(|&&index| adventure.owner(index) == Some(player))
        .filter_map(|&index| map.town_id(index).and_then(|id| state.towns().get(id)))
        .fold((None, None), |(morale, luck), town| {
            let given = h3_towns::owner_bonuses(town, part);
            let faction = town.faction();
            (
                better(morale, faction, given.morale).or(morale),
                better(luck, faction, given.luck).or(luck),
            )
        })
}
