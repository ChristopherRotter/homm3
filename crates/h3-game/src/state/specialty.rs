//! A hero's upgrade specialty away from a town (GAM-MAN-004, HER-ADV-010; E12 T46, `TWN-STUB-32`
//! lifted; survey `docs/rules/surveys/E09-hero-buildings.md` §8.1): Gelu's Archers into
//! Sharpshooters wherever the original's creature dialog opens with the hero and no town
//! (`creature_dialog` 0x4C6C50, the specialty's test 0x4C6D5B to 0x4C6DEB): from the hero screen
//! (0x4DDA3F), a meeting (0x5AF459), the Kingdom Overview's heroes page (0x51F02A), an army
//! dialog and a Garrison object's exchange (0x5D4D21). Each passes the hero whose army the clicked
//! stack stands in, so a specialist upgrades its own stacks alone: not the met hero's, nor the
//! garrison's, whose bar has no hero. One deviation (A-87, survey §8.5): in a hot seat the original's
//! exchange opens the dialog over a team-mate's stack too (its select asks the team there,
//! 0x5AF31F to 0x5AF364; the owner in every other game), so the acting player may upgrade an ally's
//! specialist's stack at its own price; here an ally's hero is refused always (`AllyHero`,
//! GAM-TEM-003), as every other change of it. No test of a tile, a boat, the movement points or a day: the
//! hero's whole stack, any number a turn, for the price the current player holds. The town's
//! upgrade, with the same target for a hero in a town, is `town::upgrade`.

use alloc::vec::Vec;

use h3_adventure::{ArmyCommandError, ArmyRef, ArmySlot};
use h3_content::{CompiledHeroEffect, CreatureTypeId, Ruleset};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeroDetails;

use super::GameState;
use crate::GameRuleset;
use crate::command::{GameCommandError, Sink};
use crate::manage::{Manage, ManageError};
use crate::town::upgrade::{holds, pay_and_turn};

impl GameState {
    /// [`Manage::Upgrade`]: the stack in `slot` of `player`'s hero `hero` turned into `target`, its
    /// upgrade specialty's (GAM-MAN-004; E12 T46), the turn, the decision and a meeting's ally's
    /// hero checked by [`Self::manage`]; in this order, each refusal changing nothing:
    ///
    /// 1. the hero `player`'s, on the map or in a town's garrison (whose hero screen the town
    ///    opens, 0x5D4F23), else [`ManageError::NotYourHero`];
    /// 2. the slot of the army's, else `NoSlot`, and a stack in it, else `NoStack` (the army
    ///    commands' refusals, [`ArmyCommandError`]);
    /// 3. `target` the specialty's for the stack's creature
    ///    ([`h3_heroes::upgrade_specialty`], the pack's), else [`ManageError::NoUpgrade`];
    /// 4. the price ([`h3_towns::upgrade_price`], as in a town) within `player`'s treasury, else
    ///    [`GameCommandError::CannotPay`] (the original's button disabled).
    ///
    /// Then as in a town ([`pay_and_turn`]): the price paid, the slot's creature replaced, its
    /// count kept, nothing merged, the slot told to `player`; a garrison hero's town's changed
    /// views to their viewers.
    ///
    /// # Errors
    ///
    /// The refusals above.
    // rule: GAM-MAN-004
    pub(super) fn upgrade_by_specialty<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, slot, target): (HeroId, u8, CreatureTypeId),
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        let core = rules.core();
        let specialty = h3_heroes::upgrade_specialty(self.own_details(player, hero)?, core);
        if slot >= rules.adventure().params().army_slots() {
            return Err(ManageError::Army(ArmyCommandError::NoSlot(slot)).into());
        }
        let army = ArmyRef::Hero(hero);
        let stack = self
            .stack_at(player, ArmySlot { army, slot })
            .ok_or(ManageError::Army(ArmyCommandError::NoStack(slot)))?;
        let offered = specialty.and_then(|effect| effect.upgrade_target(core, stack.creature));
        if offered != Some(target) {
            return Err(ManageError::NoUpgrade.into());
        }
        // A garrison hero's army is its town's upper bar, which the town's viewers see.
        let town = self.adventure.garrisoned(hero).map(|(town, _)| town);
        let upgrade = (town.as_slice(), stack, target);
        pay_and_turn(
            self,
            rules,
            player,
            upgrade,
            |adventure| adventure.turn_stack(hero, slot, target),
            sink,
        )
    }

    /// The upgrades [`crate::legal_management`] lists for `hero`, of `details`: each stack of its
    /// army its upgrade specialty upgrades at a price `player`'s treasury holds, in slot order
    /// (GAM-MAN-004; E12 T46), each one [`Self::upgrade_by_specialty`] accepts of `player`'s own
    /// hero. None for a hero without such a specialty, whose army is not walked.
    // rule: GAM-MAN-004
    pub(crate) fn specialty_upgrades(
        &self,
        rules: &GameRuleset,
        player: PlayerId,
        (hero, details): (HeroId, &HeroDetails),
    ) -> Vec<Manage> {
        let core = rules.core();
        h3_heroes::upgrade_specialty(details, core)
            .map(|effect| self.upgrades_held(core, player, (hero, effect)))
            .unwrap_or_default()
    }

    /// [`Self::specialty_upgrades`] of a hero whose upgrade specialty is `effect`. Out of line:
    /// two of the game's heroes have one.
    #[cold]
    #[inline(never)]
    fn upgrades_held(
        &self,
        core: &Ruleset,
        player: PlayerId,
        (hero, effect): (HeroId, &CompiledHeroEffect),
    ) -> Vec<Manage> {
        let treasury = self.treasury(player).unwrap_or_default();
        let adventure = &self.adventure;
        let on = adventure
            .hero(hero)
            .or_else(|| adventure.garrisoned(hero).map(|(_, on)| on));
        on.into_iter()
            .flat_map(|on| &on.army)
            .filter_map(|stack| {
                let target = effect.upgrade_target(core, stack.creature)?;
                holds(core, (stack, target), treasury).then_some(Manage::Upgrade {
                    hero,
                    slot: stack.slot,
                    target,
                })
            })
            .collect()
    }
}
