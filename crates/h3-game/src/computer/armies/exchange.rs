//! The army exchange carried out (E31 T3e; survey §3.3 "The exchange", "The recruits" (1)):
//! `ai_army_exchange_apply` 0x42C3B0 as `ai_town_visit_recruit` 0x42BA60 inlines it at a town's
//! visit ([`Exchange`], CPU-ARM-009): §2.3's exchange value played on the real armies, the hero's
//! army the plan's, the town's upper bar (`town_garrison_army` 0x5C1460: its garrison hero's army,
//! else its garrison) the other army. The original writes the armies as the plan goes; the engine
//! takes the human's moves, so each of the plan's steps becomes a short batch ([`Step`]): the
//! merges and the shed are moves, each transfer a move or a split with the moves and the dismissal
//! that send a displaced stack where the plan sends it ([`transfer_steps`]). After each batch the
//! game's armies are the plan's, slot for slot: each call reads them again from the game. The
//! formation follows as its own errand (`super::arrange::Formation`).

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::{HeroId, TownId};

use super::{Army, Displaced, Plan, Transfer, alliance_factions, joined};
use crate::GameState;
use crate::computer::errand::{At, Bar, Ctx, Step};
use crate::computer::memory::Reader;

#[cfg(test)]
mod tests;

/// The exchange in progress (`ai_army_exchange_apply` 0x42C3B0; CPU-ARM-009): the hero and the
/// town whose upper bar is the other army, the plan's flags (the Angelic Alliance's +8, the hero's
/// own morale +0xA, the primary advantage +0x1C) and whether its merges and shed are done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Exchange {
    hero: HeroId,
    town: TownId,
    alliance: bool,
    morale: i16,
    advantage: i16,
    started: bool,
}

/// The engine's bar of `town`'s upper bar: its garrison hero's army, else its garrison.
fn upper(state: &GameState, town: TownId) -> Bar {
    state
        .adventure()
        .town_hero(town)
        .map_or(Bar::Garrison(town), |held| Bar::Hero(held.id))
}

/// A slot as the plan's byte.
fn slot(at: usize) -> u8 {
    u8::try_from(at).unwrap_or(u8::MAX)
}

impl Exchange {
    /// The exchange of `hero`'s army with `town`'s upper bar, with the Alliance's flag, the hero's
    /// morale and the primary advantage as the caller read them (the plan's +8, +0xA, +0x1C: the
    /// advantage's low 16 bits, at least 0 when the plan reads it).
    pub(in crate::computer) const fn new(
        (hero, town): (HeroId, TownId),
        (alliance, morale, advantage): (bool, i16, i16),
    ) -> Self {
        Self {
            hero,
            town,
            alliance,
            morale,
            advantage,
            started: false,
        }
    }

    /// The exchange's next batch (CPU-ARM-009; `Errand::resume` gives it), false at its end (the
    /// hero no longer on the map ends it too): its start, the hero's later stacks of a slot's
    /// creature merged into it (moves within its army, `ai_army_merge_types` 0x42D870) and its
    /// worthless stacks shed into the upper bar (`ai_army_plan_shed` 0x42C5B0, CPU-ARM-003); then
    /// each transfer (`ai_army_exchange_step` 0x42C280 while it gains, its flag the upper bar
    /// holding more than one stack) on the armies as the game holds them, as the moves of
    /// [`transfer_steps`]; one the engine's moves cannot make (`AI-STUB-28`) ends it.
    // rule: CPU-ARM-009
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        let (state, rules) = (ctx.state, ctx.rules);
        let Some(hero) = state.adventure().hero(self.hero) else {
            return false;
        };
        let factions = alliance_factions(rules);
        let up = upper(state, self.town);
        let mut plan = Plan {
            army: Army::of(&hero.army),
            spare: Some(Army::of(state.adventure().upper_bar(self.town))),
            join: joined(&factions, self.alliance),
            morale: self.morale,
            advantage: self.advantage.max(0),
            ..Plan::new(rules, &[], Vec::new())
        };
        let own = Bar::Hero(self.hero);
        if !self.started {
            self.started = true;
            let merges = plan.army.merge_types().into_iter().map(|(from, to)| {
                Step::Move(At(own, slot(from)), At(own, slot(to)))
            });
            queue.extend(merges);
            let shed = plan.shed().into_iter().map(|(from, to)| {
                Step::Move(At(own, slot(from)), At(up, slot(to)))
            });
            queue.extend(shed);
            return true;
        }
        let before = plan.army;
        let several = plan.spare.is_some_and(|spare| spare.stacks() > 1);
        let steps = plan
            .transfer(several)
            .and_then(|transfer| transfer_steps(&before, (own, up), transfer));
        // stub: AI-STUB-28
        steps.is_some_and(|steps| {
            queue.extend(steps);
            true
        })
    }

    /// The exchange as the encoding writes it: the hero and the town (u16 each), the Alliance's
    /// flag (u8), the morale and the advantage (i16 each), the started flag (u8).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        out.extend_from_slice(&self.town.raw().to_le_bytes());
        out.push(u8::from(self.alliance));
        out.extend_from_slice(&self.morale.to_le_bytes());
        out.extend_from_slice(&self.advantage.to_le_bytes());
        out.push(u8::from(self.started));
    }

    /// The exchange [`Self::encode`] wrote, if the bytes are one's.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let town = TownId::new(u16::from_le_bytes(reader.take()?));
        let alliance = reader.flag()?;
        let morale = i16::from_le_bytes(reader.take()?);
        let advantage = i16::from_le_bytes(reader.take()?);
        let started = reader.flag()?;
        Some(Self {
            hero,
            town,
            alliance,
            morale,
            advantage,
            started,
        })
    }
}

/// The moves that carry out `transfer` (CPU-ARM-009) on the hero's `army` as it stood before it,
/// `own` its bar and `up` the upper bar's: without a displaced
/// stack the whole stack moved (into the slot or onto its creature's stack) or the count split off
/// onto the slot (its total); with one, a whole stack taken from the slot the displaced one goes
/// back into is one move (the two swap); else the displaced stack first moved where the plan sends
/// it (onto its creature's stack or into an empty slot of the upper bar), or over the upper bar's
/// stack the plan overwrites (dismissed first), or dismissed when lost, then the transfer into the
/// emptied slot. None where the moves cannot make the plan's armies: a stack the plan overwrites in
/// the slot the transfer leaves one creature in.
fn transfer_steps(
    army: &Army,
    (own, up): (Bar, Bar),
    transfer: Transfer,
) -> Option<Vec<Step>> {
    let Transfer {
        from,
        taken,
        whole,
        into,
        displaced,
        ..
    } = transfer;
    let mine = At(own, slot(into));
    let theirs = |at: usize| At(up, slot(at));
    let have = army.0[into].map_or(0, |(_, n)| n);
    let take = if whole {
        Step::Move(theirs(from), mine)
    } else {
        let left = if displaced.is_some() { 0 } else { have };
        Step::Split(
            theirs(from),
            mine,
            u32::from_ne_bytes(left.wrapping_add(taken).to_ne_bytes()),
        )
    };
    let evict = match displaced {
        None => Vec::new(),
        Some(Displaced::Into(back)) if whole && back == from => Vec::new(),
        Some(Displaced::Into(back)) => vec![Step::Move(mine, theirs(back))],
        Some(Displaced::Over(over)) if over == from => return None,
        Some(Displaced::Over(over)) => vec![Step::Dismiss(theirs(over)), Step::Move(mine, theirs(over))],
        Some(Displaced::Lost) => vec![Step::Dismiss(mine)],
    };
    Some([evict, vec![take]].concat())
}
