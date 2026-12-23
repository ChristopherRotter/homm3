//! The town context's commands as the game runs them (TWN-BLD-001, since E09 T27 TWN-REC-001's
//! opening; E09 T18b1, the town epic's
//! design note §29; ADR-0028 point 6): `GameCommand::Town` checks the actor's turn as an
//! adventure command does (`GameState::check_ready`), then this module checks the town, its
//! owner, the hall's tests and the treasury, and only then pays and builds. No hero, no visit, no
//! decision: the original's town list opens the hall (survey `E09-construction.md` §1.1).

use h3_adventure::AdventureState;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{BuildingId, TownCommand, TownCommandError};

use super::view::Told;
use super::{
    Draws, boat, build, buildings, gate, grail, guild, hire, holds_capitol, lighthouse, market,
    portal, recruit, rows, smith, transform, university, upgrade,
};
use crate::command::{AdventureSink, GameCommandError, GameEvent, Sink};
use crate::state::Moment;
use crate::{GameRuleset, GameState};

/// Runs `player`'s town command, whose turn [`GameState::check_ready`] checked: a recruitment
/// opens a hire dialog (TWN-REC-001, -002; E09 T27, [`recruit::open`]); a hero's move between the
/// town's bars moves it (TWN-ROW-002 to -004; E09 T28a, [`rows::heroes`]); a hire hires its tavern
/// hero (TWN-TAV-003; E09 T38a1, [`hire::hire`]); an opening visits the Mana Vortex and teaches
/// the guild's spells (TWN-GLD-006; E09 T49a2, [`guild::open`]); a spell book's purchase gives the
/// town's hero a book and teaches (TWN-GLD-007; E09 T49b, [`guild::buy_book`]); a market's
/// opening opens E08's market decision with the town as its place (TWN-MKT-002; E09 T58a1,
/// [`market::open`]); a war machine's purchase gives the town's hero the machine (TWN-SMT-001;
/// E09 T59a, [`smith::buy`]); a boat's build launches one on the town's spot (TWN-SHY-001; E09
/// T59a, [`boat::build`]); the University's opening opens E08's University decision with the town
/// as its place (TWN-UNI-001; E09 T59b1, [`university::open`]); a transformation changes a stack
/// of the town's armies at its Skeleton Transformer (TWN-TRF-001; E09 T59b2,
/// [`transform::transform`]); an upgrade turns a stack of the town's armies into the town's
/// upgrade of its creature (TWN-UPG-001; E09 T70, [`upgrade::upgrade`]); the Castle Gate sends
/// the town's visitor to another town of the player's (TWN-CGT-001; E09 T79a, [`gate::gate`]); a
/// build (TWN-BLD-001),
/// checked in this order, each refusal changing nothing:
///
/// 1. the town in the store of towns, else [`TownCommandError::UnknownTown`];
/// 2. its owner, the adventure's owner of its object, is `player`, else
///    [`TownCommandError::NotOwner`] (TD-11, E09 decision 42: a visitor of another player's town
///    does not build there);
/// 3. the hall's tests with whether `player` holds another town with a standing Capitol
///    ([`holds_capitol`]) and since E09 T83a whether the town's hero carries the Grail
///    ([`grail::town_carrier`], TWN-GRB-001): [`h3_towns::check_build`]'s refusal or the
///    building's price (none for the Grail's building);
/// 4. the treasury holds the price, else [`GameCommandError::CannotPay`] (GAM-RES-001).
///
/// Then, infallibly: the price paid (`ResourcePaid` per resource, the part's order), for the
/// Grail's building the Grail taken from the town's hero ([`grail::take`], `HeroChanged` to its
/// owner; the original's `hero_take_artifact` before the build), the building
/// built with the day's mark ([`h3_towns::Towns::build`], TWN-BLD-004, -005),
/// [`GameEvent::TownBuilt`] told to `player`, then each view the build changed told to its viewer
/// ([`Told`], E09 T18b2a: the town's by every player that sees it; for a town without a standing
/// Tavern before, the owner's of every town, whose garrison levels a new Tavern raises,
/// TWN-VEW-002). No field of the command is trusted but its two ids: the price is the part's
/// (ADR-0004).
///
/// # Errors
///
/// [`GameCommandError::Town`] with the town's refusal, or [`GameCommandError::CannotPay`].
// rule: TWN-BLD-001, TWN-GRB-001
pub(crate) fn command<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    command: TownCommand,
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let (town, building) = match command {
        TownCommand::Build { town, building } => (town, building),
        TownCommand::Recruit { town, building } => {
            return recruit::open(state, rules, player, (town, building), sink);
        }
        TownCommand::Heroes { town, change } => {
            return rows::heroes(state, rules, player, (town, change), sink);
        }
        TownCommand::Hire { town, slot } => {
            return hire::hire(state, rules, player, (town, slot), sink);
        }
        TownCommand::Open { town } => return guild::open(state, rules, player, town, sink),
        TownCommand::BuySpellBook { town } => {
            return guild::buy_book(state, rules, player, town, sink);
        }
        TownCommand::Market { town } => return market::open(state, rules, player, town, sink),
        TownCommand::BuyWarMachine { town, building } => {
            return smith::buy(state, rules, player, (town, building), sink);
        }
        TownCommand::BuildBoat { town } => return boat::build(state, rules, player, town, sink),
        TownCommand::University { town, hero } => {
            return university::open(state, rules, player, (town, hero), sink);
        }
        TownCommand::Transform { town, army, slot } => {
            return transform::transform(state, rules, player, (town, army, slot), sink);
        }
        TownCommand::Upgrade {
            town,
            army,
            slot,
            target,
        } => {
            return upgrade::upgrade(state, rules, player, (town, army, slot, target), sink);
        }
        TownCommand::CastleGate { town, target } => {
            return gate::gate(state, rules, player, (town, target), sink);
        }
        TownCommand::Switch { town } => return guild::switch(state, rules, player, town, sink),
    };
    let part = rules.towns();
    let record = state
        .towns()
        .get(town)
        .ok_or(GameCommandError::Town(TownCommandError::UnknownTown))?;
    if owner(state, town) != Some(player) {
        return Err(GameCommandError::Town(TownCommandError::NotOwner));
    }
    let holds = holds_capitol(state.adventure(), state.towns(), part, player, town);
    // rule: TWN-GRB-001
    let carrier = grail::town_carrier(state, rules.core(), town, player);
    let price = h3_towns::check_build(record, part, building, holds, carrier.is_some())
        .map_err(GameCommandError::Town)?;
    if !state.can_pay(player, price) {
        return Err(GameCommandError::CannotPay);
    }
    let grail = carrier.filter(|_| grail::is_grail(record, part, building));
    state.pay_price(player, price, sink);
    // rule: TWN-GRB-001
    if let Some(carrier) = grail {
        grail::take(state, rules.core(), carrier, sink);
    }
    // The store has the town and its record the building (both checked above).
    build_told(state, rules, player, town, building, None, sink);
    Ok(())
}

/// Builds `building` in `player`'s `town` and tells it (TWN-BLD-005, TWN-VEW-004; E09 T18b2a,
/// T18c): the command's build (`event` none) with the day's mark, a town event's (`event` its
/// place in the town's list, TWN-EVT-003) without it ([`h3_towns::Towns::build`]); a build that
/// made the town's Portal of Summoning stand draws it (TWN-GRO-007, E09 T26b, [`portal::at_build`]:
/// a command's from `player`'s stream, an event's from the towns' stream), the towns' sea points
/// counted anew before it (TWN-LHT-001, E09 T68c, [`lighthouse::changed`]: a hero at sea takes
/// them at its next maximum); then [`GameEvent::TownBuilt`] to `player`, then the scenario's town
/// goals tested for `player` (E10 T10b1b, `cross-lane`: `town_build_effects` 0x5BF0C9 tests goal 3
/// after every build, the Grail's build goal 4: [`Moment::Built`]), then a building with a
/// `reveal` role reveals around the town for `player`, told as the capture's reveal (TWN-SGT-001,
/// E09 T69a: the Lookout Tower, 0x5BF0E3; [`build::build_reveal`]), then each view the build
/// changed told to its viewer
/// ([`Told`]: the town's by every player that sees it; for a town without a standing Tavern
/// before, the owner's of every town, whose garrison levels a new Tavern raises, TWN-VEW-002);
/// then the town's heroes learn its guild's spells (TWN-GLD-005, E09 T48a, [`guild::learn`]: the
/// original's `town_build_effects` 0x5BEDE0 after every build, before the building's visit), so a
/// guild level's, the Library's or the Aurora Borealis' build teaches at once; then the garrison
/// hero, then the visitor, visit its buildings (E09 T67a, [`buildings::by_both`]: the building's
/// visit, 0x5BF1B1: the Mana Vortex, TWN-GLD-009, E09 T49a1; the Stables, TWN-STB-001; the
/// building visited once, TWN-ONC-001), so each one's own build gives it at once. The caller checked
/// the store's town and its record's building; the treasury holds nothing a view shows, so a
/// price paid before changes no view.
// rule: TWN-BLD-005, TWN-VEW-004, TWN-GRO-007, TWN-GLD-005, TWN-GLD-009, TWN-STB-001
// rule: TWN-ONC-001, TWN-LHT-001, TWN-SGT-001
pub(crate) fn build_told<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
    building: BuildingId,
    event: Option<u16>,
    sink: &mut S,
) {
    let part = rules.towns();
    // rule: TWN-VEW-002
    let every: &[PlayerId] = match state.towns().get(town) {
        Some(record) if !h3_towns::has_tavern(record, part) => &[player],
        _ => &[],
    };
    let told = Told::before::<S>(state, rules, &[town], every);
    let had = state
        .towns()
        .get(town)
        .is_some_and(|record| h3_towns::has_portal(record, part));
    let _before = state
        .towns_mut()
        .build(town, building, part, rules.core(), event.is_none());
    // rule: TWN-LHT-001
    lighthouse::changed(state, rules);
    // rule: TWN-GRO-007
    let draws = event.map_or(Draws::Player(player), |_| Draws::Towns);
    portal::at_build(state, rules, town, had, draws);
    sink.emit(GameEvent::TownBuilt {
        player,
        town,
        building,
        event,
    });
    // rule: GAM-VIC-007, GAM-VIC-008
    state.moment(rules, Moment::Built { town, building }, player);
    // rule: TWN-SGT-001
    let (adventure, towns) = state.adventure_and_towns();
    let reveal = towns
        .get(town)
        .and_then(|t| build::build_reveal(t, building, rules));
    if let Some(reveal) = reveal {
        adventure.reveal_town(town, player, reveal, &mut AdventureSink(&mut *sink));
    }
    told.tell(state, rules, sink);
    // rule: TWN-GLD-005
    guild::learn(state, rules, town, sink);
    // rule: TWN-GLD-009, TWN-STB-001, TWN-ONC-001
    buildings::by_both(state, rules, town, sink);
}

/// How `player` may give a town command at `town` ([`access`]; E10 T3c2, E10's design note §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    /// The town is `player`'s own.
    Own,
    /// An ally's visit: the town is an ally's of `player` and its visitor is this hero of
    /// `player`'s.
    Visit(HeroId),
}

/// Whether `player`'s town command at `town` is its own town's or an ally's visit (E10 T3c2,
/// E10's design note §7, decision 23; survey `E10-teams.md`, "Towns", and `E09-trades.md` §2.1,
/// §2.2, as read then; since E24 M8, MCL-Q195, the original is known to open an ally's town screen
/// from afar too, which gives no command: `view::tells_buildings`): [`Access::Own`] where
/// `player` owns the town; else [`Access::Visit`] where its owner is `player`'s ally
/// (`h3_adventure::AdventureState::allied`) and its visitor (TWN-VIS-002) is `player`'s hero
/// ([`ally_visitor`]); else [`TownCommandError::NotOwner`] (a neutral town, an enemy's, an ally's
/// without `player`'s visitor). Only the market's window asks it (TWN-MKT-002); building, hiring,
/// recruiting, the rows, the garrison, the guild's spell book and the tavern stay the owner's
/// ([`owner`], TD-11).
// rule: TWN-MKT-002
pub(super) fn access(
    state: &GameState,
    town: TownId,
    player: PlayerId,
) -> Result<Access, TownCommandError> {
    let owner = owner(state, town);
    if owner == Some(player) {
        return Ok(Access::Own);
    }
    ally_visitor(state.adventure(), town, (owner, player))
        .map(Access::Visit)
        .ok_or(TownCommandError::NotOwner)
}

/// `player`'s hero visiting `town` (TWN-VIS-002, its entrance's hero) where the town's `owner` is
/// another player of `player`'s team (E10 T3c2: an ally's visit, [`access`]; the Mana Vortex's
/// flag in its view, TWN-VEW-004); none else (a neutral town, `player`'s own, an enemy's, no visitor of
/// `player`'s). The visitor is looked for only at an ally's town (a game without teams has none).
pub(crate) fn ally_visitor(
    adventure: &AdventureState,
    town: TownId,
    (owner, player): (Option<PlayerId>, PlayerId),
) -> Option<HeroId> {
    owner.filter(|&owner| owner != player && adventure.allied(owner, player))?;
    adventure
        .town_visitor(town)
        .and_then(|hero| adventure.hero(hero))
        .filter(|on| on.owner == player)
        .map(|on| on.id)
}

/// The owner of `town` (the adventure's owner of its object; E09 increment 1's design note §11),
/// none for a neutral town or a town the map lacks.
pub(super) fn owner(state: &GameState, town: TownId) -> Option<PlayerId> {
    let adventure = state.adventure();
    adventure
        .map()
        .town_object(town)
        .and_then(|index| adventure.owner(index))
}
