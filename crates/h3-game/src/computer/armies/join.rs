//! The join without room (E31 T3b; survey §3.4, the human's `army_full_dialog`'s place):
//! `ai_join_without_room` 0x52BC60 ([`Join`], CPU-ARM-008). Where a group finds no free slot in
//! its hero's army (a joining monster, `monster_join_free` 0x4A711D and `monster_join_for_gold`
//! 0x4A748B; a reward's creatures, `grant_rewards` 0x4A09D4; a bank's, `bank_battle_reward`
//! 0x4AC40D; a Seer's, `seer_reward_give` 0x573ED8), the original's computer runs the army plan
//! on the hero's army with the group free (`ai_army_plan_init_creature` 0x42CF50 with the free
//! flag, so the costs weighed but none paid; `ai_army_plan_run` 0x42D690 with no spare army, the
//! trades off, the hero's morale and the Alliance's flag): the army's stacks of one creature
//! merged, then the group put over the slot of the best marginal value above 0, the stack there
//! lost; none above 0: the group lost.
//!
//! The engine opens the human's army dialog for the computer too (GAM-DEC-004), its group the
//! stacks that found no room (a reward's at their record's slots, ADV-RWD-001: the stacks with
//! room joined first, where the original tries each stack's room and its join without room in
//! slot order, `AI-STUB-30`). The policy answers it with the human's commands ([`Join::next`]):
//! for each of the group's stacks in slot order, joined where `army_add_stack` 0x44ACE0 puts it
//! when the army takes it now (its creature's stack, else its first free slot: an earlier stack's
//! merges may have freed one), else the plan's merges as moves within the army and its put as the
//! group's stack moved onto its slot (a swap when a stack is displaced: the displaced stack goes
//! into the group, lost with it); then the dialog's `Close`, which loses what the group holds.

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::{ArmyStack, HeroId};

use super::{Army, Offer, Plan, alliance_factions, joined, short, word};
use crate::computer::errand::{At, Bar, Ctx, Step};
use crate::computer::memory::{Reader, write_count};
use crate::computer::start::fighter;
use crate::computer::towns::{morale, wears_alliance};
use crate::computer::trades::treasury;

#[cfg(test)]
mod tests;

/// The join without room of an open army dialog in progress (`ai_join_without_room` 0x52BC60;
/// CPU-ARM-008): the hero the group joined, the group's slots not joined yet and whether the
/// dialog's close was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Join {
    hero: HeroId,
    left: Vec<u8>,
    closed: bool,
}

impl Join {
    /// The join of `group`, the army dialog's group of `hero`'s army.
    pub(in crate::computer) fn new(hero: HeroId, group: &[ArmyStack]) -> Self {
        Self {
            hero,
            left: group.iter().map(|stack| stack.slot).collect(),
            closed: false,
        }
    }

    /// The join's next batch (CPU-ARM-008; `Errand::resume` gives it), false at its end: the next
    /// stack of the group that gives one ([`Join::stack`]; a stack lost gives none), then the
    /// dialog's `Close`.
    // rule: CPU-ARM-008
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        // stub: AI-STUB-30
        while !self.left.is_empty() {
            let slot = self.left.remove(0);
            let batch = self.stack(ctx, slot);
            if !batch.is_empty() {
                queue.extend(batch);
                return true;
            }
        }
        if self.closed {
            return false;
        }
        self.closed = true;
        queue.push(Step::CloseDialog);
        true
    }

    /// The commands that join the group's stack in `slot` as the state now holds the group and
    /// the hero's army: into its creature's stack or the first free slot when there is one
    /// (`army_add_stack` 0x44ACE0); else the plan's run (`ai_army_plan_run` 0x42D690 on the hero's
    /// army, no spare, the stack's count as a word, free; the plan's merges, then one purchase
    /// step, the offer's count then spent), its merges as moves and its put as the move of the
    /// group's stack onto its slot. None: the stack is lost (no gain above 0, or gone).
    fn stack(&self, ctx: &Ctx<'_>, slot: u8) -> Vec<Step> {
        let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
        let joining = state
            .army_dialog(player)
            .and_then(|(_, group)| group.iter().find(|stack| stack.slot == slot).copied());
        let own = |at: usize| At(Bar::Hero(self.hero), u8::try_from(at).unwrap_or(u8::MAX));
        let from = At(Bar::Group, slot);
        joining
            .zip(fighter(state, self.hero))
            .map_or(Vec::new(), |(stack, hero)| {
                let army = Army::of(&hero.on_map.army);
                let room = army.slot_of(stack.creature).or_else(|| army.first_empty());
                if let Some(to) = room {
                    return vec![Step::Move(from, own(to))];
                }
                let factions = alliance_factions(rules);
                let join = joined(&factions, wears_alliance(state, player));
                let weights = ctx.record.weights(rules);
                let offer = Offer {
                    creature: stack.creature,
                    count: short(word(stack.count)),
                    free: true,
                };
                let mut plan = Plan {
                    army,
                    join,
                    morale: morale(state, rules, hero),
                    resources: treasury(state, player),
                    offers: vec![offer],
                    ..Plan::new(rules, &weights, Vec::new())
                };
                let merged = plan.army.merge_types();
                let mut steps: Vec<Step> = merged
                    .into_iter()
                    .map(|(later, at)| Step::Move(own(later), own(at)))
                    .collect();
                plan.recount();
                plan.offer_gain(0).into_iter().for_each(|(_, count, to)| {
                    let _ = plan.take(0, count, to);
                    steps.push(Step::Move(from, own(to)));
                });
                steps
            })
    }

    /// The join as the encoding writes it: the hero's id (u16), the slots left (their number
    /// u32, each u8), the close given (u8).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        write_count(out, self.left.len());
        out.extend_from_slice(&self.left);
        out.push(u8::from(self.closed));
    }

    /// The join [`Self::encode`] wrote, if the bytes are one's.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = HeroId::new(u16::from_le_bytes(reader.take()?));
        let count = reader.word()?;
        let mut left = Vec::new();
        for _ in 0..count {
            let [slot] = reader.take()?;
            left.push(slot);
        }
        let closed = reader.flag()?;
        Some(Self { hero, left, closed })
    }
}
