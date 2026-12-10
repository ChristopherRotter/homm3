//! The Castle Gate in the game (TWN-CGT-001; E09 T79a, the town epic's design note §145, call 2;
//! survey `E09-travel-grail.md` §3, the original's `town_castle_gate` 0x5D8480, read whole):
//! `TownCommand::CastleGate` sends a town's visitor through its standing gate to the entrance of
//! another town of the actor's own that ever built one, free, as one command (the original's
//! dialog row the command itself); the legal listing offers each destination for each visitor the
//! actor may send ([`listed`]). `TWN-QUIRK-29` (T-35, decision 279): with its flag on (`faithful`)
//! the visitor whoever owns it, the original's; off (`strict-fixed`) the actor's own alone. Since
//! E09 T89b1 (TWN-CGT-002; design §166, decisions 322, 323) the original computer's jump in its
//! own form (`TWN-QUIRK-38`, under AI-QUIRK-1's flag): 100 points and no arrival ([`Form`]).

use h3_adventure::{AdventureState, HeroOnMap};
use h3_content::{CASTLE_GATE_ANY_VISITOR, ORIGINAL_COMPUTER_SLIPS};
use h3_contracts::{PlayerId, TownId};
use h3_towns::{Town, TownCommand, TownCommandError, TownRuleset, Towns};

use super::command::access;
use super::travel;
use crate::command::{AdventureSink, GameCommandError, Sink};
use crate::{GameRuleset, GameState};

/// Sends `town`'s visitor through its Castle Gate to `target` for `player` (TWN-CGT-001; design
/// §145), `player`'s turn without an open decision checked by `GameState::check_ready`, in this
/// order, each refusal changing nothing:
///
/// 1. the town in the store of towns, else [`TownCommandError::UnknownTown`];
/// 2. its owner `player`, or an ally's town whose visitor is `player`'s hero (`command::access`:
///    the trades' and the upgrade's rule; the original's screen player at an ally's Inferno sends
///    its own visitor, survey §3), else [`TownCommandError::NotOwner`];
/// 3. a standing building of role `castle_gate` ([`h3_towns::check_castle_gate`]), else
///    [`TownCommandError::NoGate`];
/// 4. a visitor (TWN-VIS-002), else [`TownCommandError::NoVisitor`] (the original's GENRLTXT
///    127);
/// 5. with `TWN-QUIRK-29`'s flag off, the visitor `player`'s own, else
///    [`TownCommandError::NotOwner`] (with it on, an ally's visitor of `player`'s own town goes
///    too: the original tests no owner);
/// 6. `target` one of the gate's destinations ([`leads_to`]: a town of `player`'s own, not an
///    ally's, not `town`, with the role ever built and no hero on its entrance), else
///    [`TownCommandError::Target`].
///
/// Then, in the human's [`Form`], free (no movement points, no spell points, no minimum: a hero
/// with none travels): the adventure's move onto the target's entrance
/// ([`AdventureState::castle_gate`]: the arrival, `HeroTeleported`, the reveal round it for the
/// hero's owner's team), so it is the target's visitor; then the target's learning for its
/// visitor and garrison hero and its buildings' visit for the visitor alone
/// ([`travel::gate_arrival`]). In the original computer's form (TWN-CGT-002) the same move, then
/// the town part's `castle_gate_computer_points` off the visitor's points (at least 0, no
/// minimum, no refusal) and no learning and no visit (the policy's next visit on the entrance
/// makes them, as the original's next pick). **No victory test** (TD-41). No field of the command
/// is trusted but its two ids: the hero is the source's visitor (ADR-0004).
///
/// # Errors
///
/// [`GameCommandError::Town`] with the refusal.
// rule: TWN-CGT-001, TWN-CGT-002
pub(crate) fn gate<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (town, target): (TownId, TownId),
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let refused = |error| Err(GameCommandError::Town(error));
    let part = rules.towns();
    let Some(record) = state.towns().get(town) else {
        return refused(TownCommandError::UnknownTown);
    };
    access(state, town, player).map_err(GameCommandError::Town)?;
    h3_towns::check_castle_gate(record, part).map_err(GameCommandError::Town)?;
    let adventure = state.adventure();
    let Some(visitor) = adventure
        .town_visitor(town)
        .and_then(|hero| adventure.hero(hero))
    else {
        return refused(TownCommandError::NoVisitor);
    };
    let (hero, owner) = (visitor.id, visitor.owner);
    if !sends(rules, player, owner) {
        return refused(TownCommandError::NotOwner);
    }
    if !leads_to(adventure, (state.towns(), part), player, (town, target)) {
        return refused(TownCommandError::Target);
    }
    let form = Form::of(state, rules, player, owner);
    let points = match form {
        Form::Human => 0,
        Form::Computer => (rules.towns().params()).map_or(0, |p| p.castle_gate_computer_points),
    };
    let (adventure, heroes) = state.adventure_with_heroes();
    let rules_of = (rules.core(), rules.adventure(), heroes);
    let sink_of = &mut AdventureSink(&mut *sink);
    adventure.castle_gate(rules_of, (hero, target, points), sink_of);
    if form == Form::Human {
        travel::gate_arrival(state, rules, (target, hero, owner), sink);
    }
    Ok(())
}

/// The form of a Castle Gate's jump (TWN-CGT-002; design §166): the original computer's walk
/// jumps its own hero for 100 points with no arrival (`ai_hero_walk` 0x4304A3 to 0x4304D6), the
/// human's gate is free and arrives (TWN-CGT-001). Read once a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// The human's: free, the target's learning and its buildings' visit.
    Human,
    /// The original computer's (`TWN-QUIRK-38`): the part's points, no learning, no visit.
    Computer,
}

impl Form {
    /// The computer's form when all hold: the actor is not human ([`GameState::human`]); the
    /// visitor is the actor's own (an ally's visitor sent under `TWN-QUIRK-29` keeps the human's
    /// form: the original's walk moves its own hero); AI-QUIRK-1's
    /// `quirk.computer.original_ai_slips` is on (`faithful`; `TWN-QUIRK-38` has no flag of its
    /// own, decision 323). Else the human's.
    // rule: TWN-CGT-002
    fn of(state: &GameState, rules: &GameRuleset, player: PlayerId, owner: PlayerId) -> Self {
        let slips = rules.core().quirks().is_enabled(ORIGINAL_COMPUTER_SLIPS);
        if slips && owner == player && state.human(player) == Some(false) {
            Self::Computer
        } else {
            Self::Human
        }
    }
}

/// Whether `player` may send a visitor of `owner`'s through a gate it may use (TWN-CGT-001,
/// `TWN-QUIRK-29`): its own always; another player's (an ally's at `player`'s own town: the only
/// visitor of another player there, `TWN-QUIRK-25`) only with the flag on.
// rule: TWN-CGT-001
fn sends(rules: &GameRuleset, player: PlayerId, owner: PlayerId) -> bool {
    owner == player || rules.core().quirks().is_enabled(CASTLE_GATE_ANY_VISITOR)
}

/// Whether `town`'s gate leads `player`'s visitor to `target` (TWN-CGT-001; survey §3, the
/// original's list of the screen player's towns): `target` is not `town`, its owner is `player`
/// (not an ally), it ever built a building of role `castle_gate`
/// ([`h3_towns::castle_gate_built`]) and no hero stands on its entrance (a garrison hero is no
/// obstacle; a town without an entrance is none).
// rule: TWN-CGT-001
fn leads_to(
    adventure: &AdventureState,
    (towns, part): (&Towns, &TownRuleset),
    player: PlayerId,
    (town, target): (TownId, TownId),
) -> bool {
    target != town
        && adventure
            .map()
            .town_object(target)
            .is_some_and(|index| adventure.owner(index) == Some(player))
        && towns
            .get(target)
            .is_some_and(|record| h3_towns::castle_gate_built(record, part))
        && adventure
            .town_entrance_hero(target)
            .is_some_and(|(_, at)| at.is_none())
}

/// The Castle Gate's commands [`crate::legal_commands`] lists at `town`, its record `record`,
/// for `player` in its turn without a decision (TWN-CGT-001; design §145): where `visitor`, the
/// hero on the town's entrance, is one `player` may send (its own; with `TWN-QUIRK-29`'s flag on
/// an ally's at `player`'s own town; at an ally's town, `player`'s by
/// `command::ally_visitor`) and the gate stands, each destination [`gate`] accepts, in `TownId`
/// order (the original's dialog's rows, `player`'s town list). The cheapest test first: a hero
/// there, then its owner, then the gate (the record's derived roles); the walk over the map's
/// towns only where the gate opens ([`Gates`]: `bench-check`'s `legal-towns-36`).
// rule: TWN-CGT-001
pub(crate) fn listed<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    (town, player, record): (TownId, PlayerId, Option<&Town>),
    visitor: Option<&HeroOnMap>,
) -> Gates<'a> {
    let open = visitor.is_some_and(|on| {
        state.adventure().allied(on.owner, player) && sends(rules, player, on.owner)
    }) && record
        .is_some_and(|record| h3_towns::check_castle_gate(record, rules.towns()).is_ok());
    Gates {
        walk: open.then_some((state, rules, (player, town, 0))),
    }
}

/// [`listed`]'s commands at a town: the walk over the map's towns from the next `TownId`, none
/// where the gate does not open (most towns), which ends at once. One small iterator, so that the
/// listing's chain of a town carries little (`bench-check`'s `legal-towns-36`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Gates<'a> {
    /// The game, the rules, the player, the source and the next target's `TownId`.
    walk: Option<(&'a GameState, &'a GameRuleset, (PlayerId, TownId, u16))>,
}

impl Iterator for Gates<'_> {
    type Item = TownCommand;

    fn next(&mut self) -> Option<TownCommand> {
        let (state, rules, (player, town, from)) = self.walk?;
        let adventure = state.adventure();
        let read = (state.towns(), rules.towns());
        // The map's towns are `TownId`s 0 to `u16::MAX` at most (`h3_towns::MAX_TOWNS`).
        let found = (usize::from(from)..adventure.map().towns().len())
            .filter_map(|at| u16::try_from(at).ok().map(TownId::new))
            .find(|&target| leads_to(adventure, read, player, (town, target)));
        // The walk goes on after a destination; none found (or the last `TownId`) ends it.
        self.walk = found
            .and_then(|target| target.raw().checked_add(1))
            .map(|next| (state, rules, (player, town, next)));
        found.map(|target| TownCommand::CastleGate { town, target })
    }

    /// The listing folds its chain (`legal_commands`): a town whose gate does not open ends here
    /// without a call to [`Self::next`].
    #[inline]
    fn fold<B, F>(mut self, init: B, mut f: F) -> B
    where
        F: FnMut(B, TownCommand) -> B,
    {
        let mut acc = init;
        while self.walk.is_some()
            && let Some(command) = self.next()
        {
            acc = f(acc, command);
        }
        acc
    }
}
