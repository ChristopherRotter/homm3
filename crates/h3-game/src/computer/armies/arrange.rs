//! The computer's formation (E31 T3a; survey §3.3 "The formation"): `ai_army_arrange` 0x42D8E0
//! ([`Formation`], CPU-ARM-007) on a hero's army: every stack taken out in slot order, sorted by
//! its creature's speed lowest first, stably (`army_entries_insertion_sort_low` 0x435310: an
//! entry moves only past a higher speed; the quicksort `army_entries_sort_part_low` 0x434E80
//! runs only past 16 entries, never on seven slots), the shooters from the fastest into slots 0,
//! 2, 4, 6, 1, 3, 5, then the others from the slowest into the first empty slots. The original
//! writes the army's slots; the engine takes the human's moves within the army, so the formation
//! is an errand of the frame that moves one stack a call into the order computed at its start.
//!
//! The original keeps a stack's count in 16 bits on the way (0x42D922, read back with its sign at
//! 0x42DA39 and 0x42DAD9: a stack above 32 767 comes back wrapped, a state-changing slip); the
//! moves keep every count, so the port has no wrap.

use alloc::vec::Vec;

use h3_content::CreatureFlag;
use h3_contracts::HeroId;
use h3_kernel::order::sort_by_unique_key;

use super::{Army, SLOTS, has, info};
use crate::computer::errand::{At, Bar, Ctx, Step};
use crate::computer::memory::Reader;
use crate::{GameRuleset, GameState};

#[cfg(test)]
mod tests;

/// The slots the shooters take from the fastest (0x42DA48: from 0 by 2, past 6 from 1).
const SHOOTER_SLOTS: [usize; SLOTS] = [0, 2, 4, 6, 1, 3, 5];

/// A formation in progress (`ai_army_arrange` 0x42D8E0; CPU-ARM-007): the hero and the order its
/// army takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Formation {
    hero: HeroId,
    target: Army,
}

/// `army` in the formation's order (CPU-ARM-007).
// rule: CPU-ARM-007
pub(in crate::computer) fn arranged(rules: &GameRuleset, army: &Army) -> Army {
    let speed = |creature| info(rules, creature).map_or(0, |c| c.speed);
    let mut entries: Vec<_> = (0..SLOTS)
        .filter_map(|at| army.0[at].map(|stack| (speed(stack.0), at, stack)))
        .collect();
    let _ = sort_by_unique_key(&mut entries, |&(speed, at, _)| (speed, at));
    let shoots = |creature| has(rules, creature, CreatureFlag::Shooter);
    let mut target = [None; SLOTS];
    let shooters = entries.iter().rev().filter(|&&(_, _, (c, _))| shoots(c));
    for (&(_, _, stack), at) in shooters.zip(SHOOTER_SLOTS) {
        target[at] = Some(stack);
    }
    for &(_, _, stack) in entries.iter().filter(|&&(_, _, (c, _))| !shoots(c)) {
        let free = target.iter().position(Option::is_none).unwrap_or(0);
        target[free] = Some(stack);
    }
    Army(target)
}

impl Formation {
    /// The formation of `hero`'s army as the state holds it (empty for a hero not on the map).
    pub(in crate::computer) fn new(state: &GameState, rules: &GameRuleset, hero: HeroId) -> Self {
        let stacks = state
            .adventure()
            .hero(hero)
            .map_or(&[][..], |h| &h.army[..]);
        Self::of(rules, hero, &Army::of(stacks))
    }

    /// The formation of `hero` once its army is `army` (E31 T4c: after the attacker's split,
    /// `super::super::battle`, whose merges and splits come first in its errand).
    pub(in crate::computer) fn of(rules: &GameRuleset, hero: HeroId, army: &Army) -> Self {
        Self {
            hero,
            target: arranged(rules, army),
        }
    }

    /// The formation's next move (CPU-ARM-007; `Errand::resume` gives it), false once the army is
    /// in its order (or the hero left the map): at the first slot whose stack is not the
    /// order's, the order's stack brought from a later slot (moved: into the slot or swapped with
    /// its stack; split off, the two counts exchanged, when the slot holds another stack of its
    /// creature, which a move would merge), or, for a slot the order leaves empty, its stack moved
    /// to the first empty later slot.
    // rule: CPU-ARM-007
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        let hero = ctx.state.adventure().hero(self.hero);
        let step = hero.and_then(|hero| self.step(&Army::of(&hero.army)));
        queue.extend(step);
        step.is_some()
    }

    /// The move that brings `army` one slot nearer the order, none once it is in it.
    fn step(&self, army: &Army) -> Option<Step> {
        let y = (0..SLOTS).find(|&y| army.0[y] != self.target.0[y])?;
        let at = |slot: usize| At(Bar::Hero(self.hero), u8::try_from(slot).unwrap_or(u8::MAX));
        let later = |stack| (y + 1..SLOTS).find(|&p| army.0[p] == stack).unwrap_or(y);
        Some(match (self.target.0[y], army.0[y]) {
            (Some((creature, count)), Some((held, _))) if held == creature => {
                let count = u32::from_ne_bytes(count.to_ne_bytes());
                Step::Split(at(later(self.target.0[y])), at(y), count)
            }
            (Some(_), _) => Step::Move(at(later(self.target.0[y])), at(y)),
            (None, _) => Step::Move(at(y), at(later(None))),
        })
    }

    /// The formation as the encoding writes it: the hero (u16), then the order (`Army::encode`).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        self.target.encode(out);
    }

    /// The formation [`Self::encode`] wrote, if the bytes are one's.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let target = Army::decode(reader)?;
        Some(Self { hero, target })
    }
}
