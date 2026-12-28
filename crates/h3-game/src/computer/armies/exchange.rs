//! The army exchange carried out (E31 T3e; survey §3.3 "The exchange", "The recruits" (1)):
//! `ai_army_exchange_apply` 0x42C3B0 as `ai_town_visit_recruit` 0x42BA60 inlines it at a town's
//! visit ([`Exchange`], CPU-ARM-009): §2.3's exchange value played on the real armies, the hero's
//! army the plan's, the town's upper bar (`town_garrison_army` 0x5C1460: its garrison hero's army,
//! else its garrison) the other army; since E31 T4b also another hero's army at a meeting
//! (`ai_meeting` 0x525DC0) and a map garrison's at its visit (`ai_garrison_visit` 0x524370),
//! `super::super::meeting`'s ([`Side`]). The original writes the armies as the plan goes; the engine
//! takes the human's moves, so each of the plan's steps becomes a short batch ([`Step`]): the
//! merges and the shed are moves, each transfer a move or a split, after the move that sends a
//! displaced stack where the plan sends it ([`transfer_steps`]). After each batch the
//! game's armies are the plan's, slot for slot: each call reads them again from the game. The
//! formation follows as its own errand (`super::arrange::Formation`).

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId, TownId};

use super::{Army, Displaced, Plan, Transfer, alliance_factions, joined};
use crate::GameState;
use crate::computer::errand::{At, Bar, Ctx, Step};
use crate::computer::memory::Reader;

#[cfg(test)]
mod tests;

/// The other army of an exchange: a town's upper bar, another hero's army (a meeting's), the map
/// garrison's of the player's open exchange (E31 T4b; without its object index since E12 T44).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::computer) enum Side {
    /// The town's upper bar.
    Town(TownId),
    /// The hero's army.
    Hero(HeroId),
    /// The army of the open exchange's map garrison.
    Garrison,
}

impl Side {
    /// The engine's bar of the army.
    fn bar(self, state: &GameState) -> Bar {
        match self {
            Self::Town(town) => upper(state, town),
            Self::Hero(hero) => Bar::Hero(hero),
            Self::Garrison => Bar::MapGarrison,
        }
    }

    /// The army as the game holds it (a map garrison's by `player`'s open exchange).
    fn army(self, state: &GameState, player: PlayerId) -> Army {
        let adventure = state.adventure();
        Army::of(match self {
            Self::Town(town) => adventure.upper_bar(town),
            Self::Hero(hero) => adventure.hero(hero).map_or(&[][..], |h| &h.army[..]),
            Self::Garrison => state.exchange(player).map_or(&[][..], |open| {
                adventure.garrison_army(usize::try_from(open.garrison).unwrap_or(usize::MAX))
            }),
        })
    }

    /// The side as the encoding writes it: its tag (u8: 0 a town, 1 a hero, 2 the open
    /// exchange's garrison) and a town's or a hero's id (u16).
    fn encode(self, out: &mut Vec<u8>) {
        match self {
            Self::Town(town) => {
                out.push(0);
                out.extend_from_slice(&town.raw().to_le_bytes());
            }
            Self::Hero(hero) => {
                out.push(1);
                out.extend_from_slice(&hero.raw().to_le_bytes());
            }
            Self::Garrison => out.push(2),
        }
    }

    /// The side [`Self::encode`] wrote.
    fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        Some(match reader.take()? {
            [0] => Self::Town(TownId::new(u16::from_le_bytes(reader.take()?))),
            [1] => Self::Hero(reader.hero()?),
            [2] => Self::Garrison,
            _ => return None,
        })
    }
}

/// The exchange in progress (`ai_army_exchange_apply` 0x42C3B0; CPU-ARM-009): the hero and the
/// other army ([`Side`]), the plan's flags (the Angelic Alliance's +8, the hero's own morale +0xA,
/// the primary advantage +0x1C) and whether its merges and shed are done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Exchange {
    hero: HeroId,
    side: Side,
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
        flags: (bool, i16, i16),
    ) -> Self {
        Self::with((hero, Side::Town(town)), flags)
    }

    /// The exchange of `hero`'s army with the army of `side` (E31 T4b: a meeting's other hero, a
    /// map garrison), the flags as [`Self::new`]'s.
    pub(in crate::computer) const fn with(
        (hero, side): (HeroId, Side),
        (alliance, morale, advantage): (bool, i16, i16),
    ) -> Self {
        Self {
            hero,
            side,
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
    /// [`transfer_steps`]; none: its end.
    // rule: CPU-ARM-009
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        let (state, rules) = (ctx.state, ctx.rules);
        let Some(hero) = state.adventure().hero(self.hero) else {
            return false;
        };
        let factions = alliance_factions(rules);
        let up = self.side.bar(state);
        let mut plan = Plan {
            army: Army::of(&hero.army),
            spare: Some(self.side.army(state, ctx.player)),
            join: joined(&factions, self.alliance),
            morale: self.morale,
            advantage: self.advantage.max(0),
            ..Plan::new(rules, &[], Vec::new())
        };
        let own = Bar::Hero(self.hero);
        if !self.started {
            self.started = true;
            let merges = plan
                .army
                .merge_types()
                .into_iter()
                .map(|(from, to)| Step::Move(At(own, slot(from)), At(own, slot(to))));
            queue.extend(merges);
            let shed = plan
                .shed()
                .into_iter()
                .map(|(from, to)| Step::Move(At(own, slot(from)), At(up, slot(to))));
            queue.extend(shed);
            return true;
        }
        let before = plan.army;
        let several = plan.spare.is_some_and(|spare| spare.stacks() > 1);
        // The other army a hero's with one stack: its last (ADV-ARM-002).
        let last = !several && matches!(up, Bar::Hero(_));
        let steps = plan
            .transfer(several)
            .map(|transfer| transfer_steps(&before, (own, up), transfer, last));
        steps.is_some_and(|steps| {
            queue.extend(steps);
            true
        })
    }

    /// The exchange as the encoding writes it: the hero (u16), the side ([`Side::encode`]), the
    /// Alliance's flag (u8), the morale and the advantage (i16 each), the started flag (u8).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        self.side.encode(out);
        out.push(u8::from(self.alliance));
        out.extend_from_slice(&self.morale.to_le_bytes());
        out.extend_from_slice(&self.advantage.to_le_bytes());
        out.push(u8::from(self.started));
    }

    /// The exchange [`Self::encode`] wrote, if the bytes are one's.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let side = Side::decode(reader)?;
        let alliance = reader.flag()?;
        let morale = i16::from_le_bytes(reader.take()?);
        let advantage = i16::from_le_bytes(reader.take()?);
        let started = reader.flag()?;
        Some(Self {
            hero,
            side,
            alliance,
            morale,
            advantage,
            started,
        })
    }
}

/// The moves that carry out `transfer` (CPU-ARM-009) on the hero's `army` as it stood before it,
/// `own` its bar and `up` the upper bar's: the whole stack moved (into the slot or onto its
/// creature's stack) or the count split off onto the slot (its total there). A stack it displaces
/// goes where the plan sends it (onto its creature's stack or into an empty slot of the upper bar):
/// when that is the slot a whole stack leaves, the one move swaps the two; else the transfer lands
/// in the hero's first free slot, the displaced stack is moved out and the transfer into its slot
/// (so the hero's last stack never leaves it alone, ADV-ARM-002), or, for a hero with no free
/// slot, the displaced stack is moved out first; but the other army's `last` stack (a hero's
/// single stack, which may only swap, ADV-ARM-002: E31 T4e1) taken whole is swapped, then the
/// displaced stack moved within that army to where the plan puts it. An exchange's displaced stack
/// always finds room in the other army (a whole stack taken frees its slot, a part is taken only
/// from a single stack), so never overwrites nor is lost (`Displaced::Over`, `Displaced::Lost`:
/// the run's alone).
fn transfer_steps(army: &Army, (own, up): (Bar, Bar), transfer: Transfer, last: bool) -> Vec<Step> {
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
    let have = army.0[into]
        .filter(|_| displaced.is_none())
        .map_or(0, |(_, n)| n);
    let take = |to: At| {
        if whole {
            Step::Move(theirs(from), to)
        } else {
            let total = have.wrapping_add(taken);
            Step::Split(theirs(from), to, u32::from_ne_bytes(total.to_ne_bytes()))
        }
    };
    let back = match displaced {
        Some(Displaced::Into(back)) if !(whole && back == from) => back,
        _ => return vec![take(mine)],
    };
    if whole && last {
        return vec![take(mine), Step::Move(theirs(from), theirs(back))];
    }
    let staged = army.first_empty();
    let to = staged.map_or(mine, |free| At(own, slot(free)));
    let mut steps = vec![Step::Move(mine, theirs(back)), take(to)];
    // With a free slot the transfer lands there first.
    steps.rotate_left(usize::from(staged.is_some()));
    steps.extend(staged.map(|free| Step::Move(At(own, slot(free)), mine)));
    steps
}
