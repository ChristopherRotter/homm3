//! The town's creature upgrade in the game (TWN-UPG-001; E09 T70, the town epic's design note
//! §131, decisions 234, 245 (9a, 9b), 248; survey `E09-hero-buildings.md` §8, the original's
//! `creature_dialog` 0x4C6C50): `TownCommand::Upgrade` turns one whole stack of the upper bar of
//! the actor's own town, or of the actor's visitor's army in a town of its team, into the town's
//! upgrade of its creature, its count kept, for the cost difference times the count, any number a
//! turn, from the town screen or the Kingdom Overview alike (no visit). The legal listing offers
//! each upgrade `upgrade` accepts (`town::services`).

use alloc::vec::Vec;

use h3_content::{CreatureTypeId, ResourceId, Ruleset};
use h3_contracts::{ArmyStack, PlayerId, TownId};
use h3_towns::{TownArmy, TownCommandError, TownUpgrades};

use super::command::{Access, access};
use super::transform::army_of;
use super::view::Told;
use crate::command::{GameCommandError, GameEvent, Sink};
use crate::{GameRuleset, GameState};

/// Upgrades the stack in `slot` of `army` at `town` into `target` for `player` (TWN-UPG-001; E09
/// T70, design §131; survey §8.1 to §8.3), `player`'s turn without an open decision checked by
/// `GameState::check_ready`, in this order, each refusal changing nothing:
///
/// 1. the town in the store of towns, else [`TownCommandError::UnknownTown`];
/// 2. the army: [`TownArmy::Garrison`] the upper bar (the garrison hero's army where one stands,
///    else the town's garrison) of `player`'s own town; [`TownArmy::Visitor`] the army of
///    `player`'s hero on the entrance of its own town or of an ally's (`command::access`: an
///    ally's visitor upgrades its own stacks by the host town's dwellings, survey §8.3); else
///    [`TownCommandError::NotOwner`] (another player's town, an ally's upper bar, an own town's
///    visitor row with no visitor of `player`'s: the original's town screen views a row only for
///    its current player, §8.1; *agent's call*, design §131's single refusal for the army);
/// 3. a stack in `slot`, else [`TownCommandError::EmptySlot`] (a slot past the army's too: no
///    stack stands there);
/// 4. `target` the town's upgrade of the stack's creature ([`h3_towns::TownUpgrades::target`]:
///    a lower step of the town faction's creature line, into the line's highest step whose
///    dwelling was ever built; SoD: a level's base creature into its upgrade), else
///    [`TownCommandError::NoUpgrade`];
/// 5. the price ([`h3_towns::upgrade_price`]: the cost difference times the count of each
///    resource, in 64 bits, `TWN-QUIRK-26`) within `player`'s treasury, else
///    [`GameCommandError::CannotPay`] (the original's Upgrade disabled; the current player pays,
///    never the town's owner).
///
/// Then, infallibly: the price paid (`ResourcePaid` per resource, the price's order), the slot's
/// creature set to the target, its count kept, nothing merged (`AdventureState::transform_stack`,
/// the Transformer's change), `StackChanged` of the slot to `player`, then each view of the town
/// the change made told to its viewer ([`Told`]: the upper bar's garrison at each viewer's level).
/// No movement point, no visit, no mark, nothing drawn (survey §8.3, batch TWN-7's TWN-7-9: from
/// the Kingdom Overview with no visit). No field of the command is trusted: the target is checked
/// against the town's, the price is the core's (ADR-0004).
///
/// # Errors
///
/// [`GameCommandError::Town`] with the refusal, or [`GameCommandError::CannotPay`].
// rule: TWN-UPG-001
pub(crate) fn upgrade<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (town, army, slot, target): (TownId, TownArmy, u8, CreatureTypeId),
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let refused = GameCommandError::Town;
    let record = state
        .towns()
        .get(town)
        .ok_or(refused(TownCommandError::UnknownTown))?;
    let access = access(state, town, player).map_err(refused)?;
    // An ally's upper bar is the ally's (as the Transformer's, E10 T3c2).
    if access != Access::Own && army == TownArmy::Garrison {
        return Err(refused(TownCommandError::NotOwner));
    }
    let (hero, stacks) =
        army_of(state, (town, player), army).ok_or(refused(TownCommandError::NotOwner))?;
    let stack = stacks
        .iter()
        .find(|stack| stack.slot == slot)
        .copied()
        .ok_or(refused(TownCommandError::EmptySlot))?;
    let upgrades = h3_towns::town_upgrades(record, rules.towns());
    if upgrades.target(stack.creature) != Some(target) {
        return Err(refused(TownCommandError::NoUpgrade));
    }
    let price: Vec<(ResourceId, u32)> =
        h3_towns::upgrade_price(rules.core(), (stack.creature, target), stack.count).collect();
    if !state.can_pay(player, &price) {
        return Err(GameCommandError::CannotPay);
    }
    let told = Told::before::<S>(state, rules, &[town], &[]);
    state.pay_price(player, &price, sink);
    let (adventure, _) = state.adventure_with_heroes();
    let at = adventure.transform_stack(town, (hero, slot), target);
    let stack = state.stack_at(player, at);
    sink.emit(GameEvent::StackChanged { player, at, stack });
    told.tell(state, rules, sink);
    Ok(())
}

/// The upgrades of `stacks` at a town that upgrades as `upgrades`, whose price `treasury` holds
/// (TWN-UPG-001; E09 T70, design §131: "listed for each stack the actor may upgrade and
/// afford"): four bits a slot, at bits `4 s` to `4 s + 3`, the stack's line's place in the
/// town's record plus one (0 for none; the target the line's highest ever-built step's creature,
/// [`h3_towns::TownUpgrades::line_target`], E09 T91d2). The legal listing's test, [`upgrade`]'s
/// steps 3 to 5; a slot past eight has none (the adventure part's seven).
// rule: TWN-UPG-001
pub(super) fn upgrading(
    stacks: &[ArmyStack],
    (upgrades, core, treasury): (TownUpgrades<'_>, &Ruleset, &[u32]),
) -> u32 {
    stacks
        .iter()
        .filter_map(|stack| {
            let (at, target) = upgrades.level_target(stack.creature)?;
            let pays = h3_towns::upgrade_price(core, (stack.creature, target), stack.count).all(
                |(resource, amount)| {
                    treasury
                        .get(usize::from(resource.raw()))
                        .is_some_and(|&held| held >= amount)
                },
            );
            pays.then_some((stack.slot, at))
        })
        .fold(0, |lines, (slot, at)| {
            // The line's place + 1: 1 to `h3_towns::MAX_LINES` (15), a nibble.
            let nibble = u32::from(at) + 1;
            lines | nibble.checked_shl(u32::from(slot) * 4).unwrap_or(0)
        })
}
