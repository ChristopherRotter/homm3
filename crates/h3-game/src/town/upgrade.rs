//! The town's creature upgrade in the game (TWN-UPG-001; E09 T70, the town epic's design note
//! §131, decisions 234, 245 (9a, 9b), 248; survey `E09-hero-buildings.md` §8, the original's
//! `creature_dialog` 0x4C6C50): `TownCommand::Upgrade` turns one whole stack of the upper bar of
//! the actor's own town, or of the actor's visitor's army in a town of its team, into the town's
//! upgrade of its creature, its count kept, for the cost difference times the count, any number a
//! turn, from the town screen or the Kingdom Overview alike (no visit); since E09 T92d a stack of
//! a hero whose specialty upgrades its creature (Gelu's, Dracon's: HER-ADV-010) into its
//! specialty's target too. The legal listing offers each upgrade `upgrade` accepts
//! (`town::services`).

use alloc::vec::Vec;

use h3_adventure::{AdventureState, ArmySlot};
use h3_content::{CompiledHeroEffect, CreatureTypeId, ResourceId, Ruleset};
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
///    dwelling was ever built; SoD: a level's base creature into its upgrade) or, since E09 T92d,
///    for a stack of a hero's army (the visitor's, the garrison hero's), its specialty's
///    ([`h3_towns::upgrade_targets`], HER-ADV-010: Gelu's Archers into Sharpshooters, whatever
///    the town's faction and dwellings; survey §8.2 point 4, §13.3 point 9), else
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
/// against the town's and the hero's specialty's, the price is the core's (ADR-0004). A
/// specialty's upgrade with no town (survey §8.1: the original's hero screen, meeting and Garrison
/// object) is the management command [`crate::Manage::Upgrade`] (GAM-MAN-004, E12 T46).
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
    let details = hero.and_then(|hero| state.hero(hero));
    let targets = h3_towns::upgrade_targets(&upgrades, details, rules.core(), stack.creature);
    if !targets.contains(&Some(target)) {
        return Err(refused(TownCommandError::NoUpgrade));
    }
    let turn =
        |adventure: &mut AdventureState| adventure.transform_stack(town, (hero, slot), target);
    pay_and_turn(state, rules, player, (&[town], stack, target), turn, sink)
}

/// Makes `player`'s upgrade of `stack` into `target`, both checked (TWN-UPG-001, and since E12 T46
/// GAM-MAN-004's away from a town): the price ([`h3_towns::upgrade_price`], the core's) within
/// `player`'s treasury, then paid (`ResourcePaid` per resource, the price's order), the slot's
/// creature written by `turn`, `StackChanged` of its slot to `player`, then each view of `towns`
/// that it made told to its viewer ([`Told`]): the town the command names, or the one whose
/// garrison hero's army it changes; none for a hero on the map, a visitor too, whose army no
/// town's view shows.
///
/// # Errors
///
/// [`GameCommandError::CannotPay`]; nothing changed or told.
// rule: TWN-UPG-001, GAM-MAN-004
pub(crate) fn pay_and_turn<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (towns, stack, target): (&[TownId], ArmyStack, CreatureTypeId),
    turn: impl FnOnce(&mut AdventureState) -> ArmySlot,
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let price: Vec<(ResourceId, u32)> =
        h3_towns::upgrade_price(rules.core(), (stack.creature, target), stack.count).collect();
    if !state.can_pay(player, &price) {
        return Err(GameCommandError::CannotPay);
    }
    let told = Told::before::<S>(state, rules, towns, &[]);
    state.pay_price(player, &price, sink);
    let (adventure, _) = state.adventure_with_heroes();
    let at = turn(adventure);
    let stack = state.stack_at(player, at);
    sink.emit(GameEvent::StackChanged { player, at, stack });
    told.tell(state, rules, sink);
    Ok(())
}

/// The stacks of `stacks`, the army of a hero whose upgrade specialty is `specialty`
/// ([`h3_heroes::upgrade_specialty`]), whose creature it upgrades into another target than the
/// town's at a price `treasury` holds (TWN-UPG-001, HER-ADV-010; E09 T92d): a bit a slot (none
/// past eight), with the specialty's target (one an effect, so its stacks share it). The legal
/// listing's test, [`upgrade`]'s steps 4 and 5 for the specialty's target.
// rule: TWN-UPG-001
pub(super) fn specialty_upgrading(
    stacks: &[ArmyStack],
    specialty: &CompiledHeroEffect,
    (upgrades, core, treasury): (TownUpgrades<'_>, &Ruleset, &[u32]),
) -> (u8, Option<CreatureTypeId>) {
    stacks
        .iter()
        .filter_map(|stack| {
            let target = (specialty.upgrade_target(core, stack.creature))
                .filter(|&target| upgrades.target(stack.creature) != Some(target))?;
            holds(core, (stack, target), treasury).then_some((stack.slot, target))
        })
        .fold((0, None), |(mask, _), (slot, target)| {
            let bit = 1u8.checked_shl(u32::from(slot)).unwrap_or(0);
            (mask | bit, Some(target))
        })
}

/// Whether `treasury` holds the price of upgrading `stack` into `target`
/// ([`h3_towns::upgrade_price`]; since E12 T46 the listing of an upgrade away from a town asks it
/// too, GAM-MAN-004).
pub(crate) fn holds(
    core: &Ruleset,
    (stack, target): (&ArmyStack, CreatureTypeId),
    treasury: &[u32],
) -> bool {
    h3_towns::upgrade_price(core, (stack.creature, target), stack.count).all(
        |(resource, amount)| {
            treasury
                .get(usize::from(resource.raw()))
                .is_some_and(|&held| held >= amount)
        },
    )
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
            holds(core, (stack, target), treasury).then_some((stack.slot, at))
        })
        .fold(0, |lines, (slot, at)| {
            // The line's place + 1: 1 to `h3_towns::MAX_LINES` (15), a nibble.
            let nibble = u32::from(at) + 1;
            lines | nibble.checked_shl(u32::from(slot) * 4).unwrap_or(0)
        })
}
