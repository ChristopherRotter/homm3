//! The army plan's run with real purchases (E31 T3a; survey §2.3, §3.3 "Where the purchases go"):
//! `ai_army_plan_run` 0x42D690 ([`Run`], CPU-ARM-006) on a plan whose army lives in the game,
//! with the trades of `ai_army_purchase_step` 0x42D420 (0x42D4AB to 0x42D4CF: each candidate not
//! free pays with trades for its whole count, `super::super::trades::Payment`, before its
//! affordable count is read from the treasury they made). The original writes the real armies,
//! the treasury and the town's counts as the plan goes (no commit); the engine takes the human's
//! commands, so each of the plan's steps becomes a batch: the merges and the shed at the run's
//! start are moves, and each purchase is the town's recruit (`TownCommand::Recruit`, the hire
//! dialog's `Buy`, its `Close` when it sells several creatures) into the upper bar with the moves,
//! splits and dismissals that put the plan's stack into its slot and its displaced stack where the
//! plan sends it ([`Run::put`]). After each batch the game's armies are the plan's copies, slot
//! for slot; the town's counts are lowered by the recruits themselves (the original's write-back).
//!
//! The two shapes of the callers (T3b, T3e): the plan's army the town's upper bar with no spare
//! (`ai_town_defence_recruit` 0x428580: a replaced stack is lost, dismissed), or a visiting hero's
//! army with the upper bar as the spare (`ai_town_visit_recruit` 0x42BA60).

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{CreatureTypeId, FactionId};
use h3_contracts::{HeroId, TownId};
use h3_kernel::arith::SignedX87;
use h3_towns::BuildingId;

use super::{Army, Displaced, Offer, Plan, SLOTS, alliance_factions, creature_costs};
use crate::GameState;
use crate::computer::errand::{At, Bar, Ctx, Step};
use crate::computer::memory::Reader;
use crate::computer::trades::{Payment, treasury};

#[cfg(test)]
mod tests;

/// Where a run's plan finds its armies in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no caller before E31 T3b: the defence recruits")
)]
pub(in crate::computer) enum Site {
    /// The plan's army is the town's upper bar (its garrison hero's army, else its garrison), no
    /// spare.
    Upper(TownId),
    /// The plan's army is the hero's, visiting the town; the spare the town's upper bar.
    Visit(HeroId, TownId),
}

/// A run's site with the plan's spare, which lives in the visit's upper bar.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    /// [`Site::Upper`].
    Upper(TownId),
    /// [`Site::Visit`], with the plan's copy of the spare.
    Visit(HeroId, TownId, Army),
}

/// An offer of a run: a creature the town's `building` sells, with the plan's count of it (an
/// `i16`, the town's available count as the caller read it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::computer) struct Sold {
    /// The creature.
    pub(in crate::computer) creature: CreatureTypeId,
    /// How many the plan may buy.
    pub(in crate::computer) count: i16,
    /// The town's building that sells it.
    pub(in crate::computer) building: BuildingId,
}

/// The best purchase of a scan so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Best {
    gain: i32,
    index: u8,
    count: i32,
    slot: u8,
}

/// Where a [`Run`] stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Running {
    /// The merges and the shed are next.
    Start,
    /// A purchase step's scan of the offers at `next`, its payment `paid` already, `best` so far.
    Scan {
        next: u8,
        paid: bool,
        best: Option<Best>,
    },
}

/// The army plan's run in progress (`ai_army_plan_run` 0x42D690; CPU-ARM-006): the plan's copies
/// (its army, its spare in the shape, its offers, its gain), its flags (the Angelic Alliance's,
/// the costs weighed, the trades), the hero's morale, where it stands, and the payment it waits
/// on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Run {
    shape: Shape,
    army: Army,
    offers: Vec<Sold>,
    gain: i32,
    alliance: bool,
    morale: i16,
    weighed: bool,
    trades: bool,
    phase: Running,
    paying: Option<Payment>,
}

/// The engine's bar of `town`'s upper bar: its garrison hero's army, else its garrison.
fn upper(state: &GameState, town: TownId) -> Bar {
    state
        .adventure()
        .town_hero(town)
        .map_or(Bar::Garrison(town), |held| Bar::Hero(held.id))
}

impl Run {
    /// The run (`ai_army_plan_run` 0x42D690's stores) of `offers` on the armies at `site` as the
    /// state holds them, with the Alliance's flag and the hero's morale (the plan's +8, +0xA), the
    /// costs weighed or not (+0x28) and the trades flag.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no caller before E31 T3b: the defence recruits")
    )]
    pub(in crate::computer) fn new(
        state: &GameState,
        site: Site,
        offers: Vec<Sold>,
        (alliance, morale): (bool, i16),
        (weighed, trades): (bool, bool),
    ) -> Self {
        let adventure = state.adventure();
        let (army, shape) = match site {
            Site::Upper(town) => (Army::of(adventure.upper_bar(town)), Shape::Upper(town)),
            Site::Visit(hero, town) => {
                let army = adventure.hero(hero).map_or(&[][..], |h| &h.army[..]);
                let spare = Army::of(adventure.upper_bar(town));
                (Army::of(army), Shape::Visit(hero, town, spare))
            }
        };
        Self {
            shape,
            army,
            offers,
            gain: 0,
            alliance,
            morale,
            weighed,
            trades,
            phase: Running::Start,
            paying: None,
        }
    }

    /// The plan of the run's copies, with the Alliance's factions `join`, the owner's `weights`
    /// and the `resources` it pays with.
    fn plan<'a>(
        &self,
        rules: &'a crate::GameRuleset,
        (join, weights): (&'a [FactionId], &'a [SignedX87]),
        resources: Vec<i32>,
    ) -> Plan<'a> {
        let spare = match &self.shape {
            Shape::Upper(_) => None,
            Shape::Visit(_, _, spare) => Some(*spare),
        };
        let offers = self.offers.iter().map(|sold| Offer {
            creature: sold.creature,
            count: sold.count,
            free: false,
        });
        Plan {
            army: self.army,
            spare,
            join,
            morale: self.morale,
            gain: self.gain,
            resources,
            weighed: self.weighed,
            offers: offers.collect(),
            ..Plan::new(rules, weights, Vec::new())
        }
    }

    /// Keeps `plan`'s copies as the run's.
    fn keep(&mut self, plan: &Plan<'_>) {
        self.army = plan.army;
        if let (Shape::Visit(_, _, spare), Some(kept)) = (&mut self.shape, plan.spare) {
            *spare = kept;
        }
        for (sold, offer) in self.offers.iter_mut().zip(&plan.offers) {
            sold.count = offer.count;
        }
        self.gain = plan.gain;
    }

    /// The run's next batch (CPU-ARM-006; `Errand::resume` gives it), false at its end:
    ///
    /// - its start: the army's later stacks of a slot's creature merged into it (moves within the
    ///   army), then the shed (`ai_army_plan_shed`, CPU-ARM-003: moves into the spare);
    /// - each purchase step (`ai_army_purchase_step` 0x42D420 while it gains): the alignments
    ///   recounted, then each offer in order: with the trades flag, a count and not free, first
    ///   its payment with trades for its whole count ([`Payment`], CPU-TRD-005; waited on while
    ///   it gives commands); then its gain on the treasury now (`Plan::offer_gain`, the costs
    ///   weighed or not, the turn's record's weights as they stand); the best (the first on
    ///   ties) bought ([`Run::put`]); none: the run's end.
    // rule: CPU-ARM-006
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        if let Some(payment) = self.paying.as_mut() {
            if payment.next(ctx, queue) {
                return true;
            }
            self.paying = None;
        }
        let rules = ctx.rules;
        let factions = alliance_factions(rules);
        let join: &[FactionId] = if self.alliance { &factions } else { &[] };
        let weights = ctx.record.weights(rules);
        let stock = treasury(ctx.state, ctx.player);
        let mut plan = self.plan(rules, (join, &weights), stock.clone());
        let Running::Scan { next, paid, best } = self.phase else {
            let (army, spare) = self.bars(ctx.state);
            let merged = plan.army.merge_types();
            let moves = merged.into_iter().map(|(from, to)| (army, from, army, to));
            let shed = plan
                .shed()
                .into_iter()
                .map(|(from, to)| (army, from, spare, to));
            queue.extend(
                moves
                    .chain(shed)
                    .map(|(a, from, b, to)| Step::Move(At(a, slot(from)), At(b, slot(to)))),
            );
            self.keep(&plan);
            self.phase = Running::Scan {
                next: 0,
                paid: false,
                best: None,
            };
            return true;
        };
        plan.recount();
        let (mut at, mut paid, mut best) = (usize::from(next), paid, best);
        while let Some(&offer) = plan.offers.get(at) {
            if self.trades && !paid && offer.count > 0 && !offer.free {
                paid = true;
                let cost = creature_costs(rules, offer.creature);
                if let Some(payment) = Payment::start(ctx, cost, offer.count.into()) {
                    self.paying = Some(payment);
                    self.phase = Running::Scan {
                        next: slot(at),
                        paid,
                        best,
                    };
                    return true;
                }
            }
            if let Some((gain, count, into)) = plan.offer_gain(at)
                && best.is_none_or(|b| gain > b.gain)
            {
                best = Some(Best {
                    gain,
                    index: slot(at),
                    count,
                    slot: slot(into),
                });
            }
            (at, paid) = (at + 1, false);
        }
        self.phase = Running::Scan {
            next: 0,
            paid: false,
            best: None,
        };
        best.is_some_and(|best| self.put(ctx, (plan, &stock), best, queue))
    }

    /// The engine's bars of the plan's army and its spare (the army's for a run without one).
    fn bars(&self, state: &GameState) -> (Bar, Bar) {
        match self.shape {
            Shape::Upper(town) => (upper(state, town), upper(state, town)),
            Shape::Visit(hero, town, _) => (Bar::Hero(hero), upper(state, town)),
        }
    }

    /// The purchase `best` (`ai_army_purchase_step` 0x42D420's end, `Plan::take`; CPU-ARM-006) as
    /// the human's commands, the plan's copies kept: the recruit at the offer's building (the
    /// creature bought into the upper bar, a stack of it first, else its first free slot;
    /// TWN-REC-001), its `Buy` and, for a building selling several creatures, its `Close`; then:
    ///
    /// - no spare (the upper bar is the plan's army): a displaced stack is lost: dismissed first
    ///   when the bar is full (the purchase lands in its slot), else after the purchase, which is
    ///   moved into the slot;
    /// - a visiting hero's army: the purchase is moved, or split off a stack of its creature the
    ///   upper bar held, into its slot, else, with a displaced stack, into a free slot of the
    ///   hero's first, then the displaced stack sent where the plan sends it (moved onto its
    ///   creature's stack or into an empty slot of the upper bar; over the stack the plan
    ///   overwrites, dismissed; lost: dismissed) and the purchase moved into its slot; a hero with
    ///   no free slot sends the displaced stack first.
    ///
    /// Dropped, the run ending (`AI-STUB-28`), where the engine cannot: the treasury or the
    /// town's count no longer pays the count (a later offer's payment traded what it needs: the
    /// original's resources go below 0), or the upper bar has no room for the purchase.
    // rule: CPU-ARM-006
    fn put(
        &mut self,
        ctx: &Ctx<'_>,
        (mut plan, stock): (Plan<'_>, &[i32]),
        best: Best,
        queue: &mut Vec<Step>,
    ) -> bool {
        let (index, x) = (usize::from(best.index), usize::from(best.slot));
        let sold = self.offers[index];
        let creature = sold.creature;
        let amount = u32::try_from(best.count).unwrap_or(0);
        let state = ctx.state;
        let (town, before) = match &self.shape {
            Shape::Upper(town) => (*town, None),
            Shape::Visit(_, town, spare) => (*town, Some(*spare)),
        };
        let army = plan.army;
        let displaced = plan.take(index, best.count, x);
        let part = ctx.rules.towns();
        let selling = state.towns().get(town).map_or(Vec::new(), |record| {
            h3_towns::recruit_source(record, part, sold.building).map_or(Vec::new(), |source| {
                h3_towns::recruit_stock(record, part, source)
            })
        });
        let offered = selling
            .iter()
            .any(|&(c, count)| c == creature && u32::from(count) >= amount);
        let costs = creature_costs(ctx.rules, creature);
        let pays = stock
            .iter()
            .zip(&costs)
            .all(|(&held, &cost)| i64::from(held) >= i64::from(cost) * i64::from(best.count));
        let mut buy = vec![
            Step::Recruit(town, sold.building),
            Step::Buy(creature, amount),
        ];
        buy.extend((selling.len() > 1).then_some(Step::Close));
        let (bar, spare) = self.bars(state);
        let steps = match (before, plan.spare) {
            (Some(before), Some(after)) if offered && pays => {
                let put = (creature, best.count, x, displaced);
                visit_steps((&army, &before, &after), (spare, bar), put, buy)
            }
            (None, _) if offered && pays => Some(upper_steps(bar, (&army, x, displaced), buy)),
            // stub: AI-STUB-28
            _ => None,
        };
        let Some(steps) = steps else {
            return false;
        };
        queue.extend(steps);
        self.keep(&plan);
        true
    }

    /// The run as the encoding writes it: the shape (u8: 0 the upper bar and the town (u16); 1 a
    /// visit, the hero and the town (u16 each) and the spare, `Army::encode`), the army, the
    /// offers (their number u32, each its creature (u16), count (i16) and building (u8)), the gain
    /// (i32), the Alliance's flag (u8), the morale (i16), the costs-weighed and trades flags (u8
    /// each), the phase (u8: 0 the start; 1 a scan, the next offer (u8), the paid flag (u8) and
    /// the best (u8 0 none, else 1, its gain (i32), its offer (u8), its count (i32) and its slot
    /// (u8))), then the payment waited on (u8 0 none, else 1 and `Payment::encode`).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        match &self.shape {
            Shape::Upper(town) => {
                out.push(0);
                out.extend_from_slice(&town.raw().to_le_bytes());
            }
            Shape::Visit(hero, town, spare) => {
                out.push(1);
                out.extend_from_slice(&hero.raw().to_le_bytes());
                out.extend_from_slice(&town.raw().to_le_bytes());
                spare.encode(out);
            }
        }
        self.army.encode(out);
        crate::computer::memory::write_count(out, self.offers.len());
        for sold in &self.offers {
            out.extend_from_slice(&sold.creature.raw().to_le_bytes());
            out.extend_from_slice(&sold.count.to_le_bytes());
            out.push(sold.building.raw());
        }
        out.extend_from_slice(&self.gain.to_le_bytes());
        out.push(u8::from(self.alliance));
        out.extend_from_slice(&self.morale.to_le_bytes());
        out.push(u8::from(self.weighed));
        out.push(u8::from(self.trades));
        match self.phase {
            Running::Start => out.push(0),
            Running::Scan { next, paid, best } => {
                out.extend_from_slice(&[1, next, u8::from(paid), u8::from(best.is_some())]);
                best.iter().for_each(|best| {
                    out.extend_from_slice(&best.gain.to_le_bytes());
                    out.push(best.index);
                    out.extend_from_slice(&best.count.to_le_bytes());
                    out.push(best.slot);
                });
            }
        }
        out.push(u8::from(self.paying.is_some()));
        self.paying.iter().for_each(|payment| payment.encode(out));
    }

    /// The run [`Self::encode`] wrote, if the bytes are one's: a building past the record's most,
    /// a best's offer past the offers or its slot past the seven refused.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let id = |reader: &mut Reader<'_>| reader.take().map(u16::from_le_bytes);
        let shape = match reader.take()? {
            [0] => Shape::Upper(TownId::new(id(reader)?)),
            [1] => {
                let hero = HeroId::new(id(reader)?);
                let town = TownId::new(id(reader)?);
                Shape::Visit(hero, town, Army::decode(reader)?)
            }
            _ => return None,
        };
        let army = Army::decode(reader)?;
        let count = reader.word()?;
        let mut offers = Vec::new();
        for _ in 0..count {
            let creature = CreatureTypeId::from_raw(id(reader)?);
            let count = i16::from_le_bytes(reader.take()?);
            let [building] = reader.take()?;
            let building = BuildingId::from_index(building.into())?;
            offers.push(Sold {
                creature,
                count,
                building,
            });
        }
        let gain = reader.int()?;
        let alliance = reader.flag()?;
        let morale = i16::from_le_bytes(reader.take()?);
        let weighed = reader.flag()?;
        let trades = reader.flag()?;
        let phase = match reader.take()? {
            [0] => Running::Start,
            [1] => {
                let [next] = reader.take()?;
                let paid = reader.flag()?;
                let best = if reader.flag()? {
                    let gain = reader.int()?;
                    let [index] = reader.take()?;
                    let count = reader.int()?;
                    let [slot] = reader.take()?;
                    let best = Best {
                        gain,
                        index,
                        count,
                        slot,
                    };
                    let fits = usize::from(index) < offers.len() && usize::from(slot) < SLOTS;
                    Some(fits.then_some(best)?)
                } else {
                    None
                };
                Running::Scan { next, paid, best }
            }
            _ => return None,
        };
        let paying = if reader.flag()? {
            Some(Payment::decode(reader)?)
        } else {
            None
        };
        Some(Self {
            shape,
            army,
            offers,
            gain,
            alliance,
            morale,
            weighed,
            trades,
            phase,
            paying,
        })
    }
}

/// A slot or an offer's place as the plan's byte (below 7, below the offers' count).
fn slot(at: usize) -> u8 {
    u8::try_from(at).unwrap_or(u8::MAX)
}

/// The commands that put the purchase `buy` makes into slot `x` of the upper bar `bar` (`army`,
/// no spare; [`Run::put`]): a displaced stack is lost, dismissed first when the bar is full (the
/// purchase lands in its slot), else after the purchase, which lands in the first free slot and
/// is moved into the slot.
fn upper_steps(
    bar: Bar,
    (army, x, displaced): (&Army, usize, Option<Displaced>),
    buy: Vec<Step>,
) -> Vec<Step> {
    let at = |at: usize| At(bar, slot(at));
    match (displaced, army.first_empty()) {
        (None, _) => buy,
        (Some(_), None) => [vec![Step::Dismiss(at(x))], buy].concat(),
        (Some(_), Some(free)) => {
            let after = vec![Step::Dismiss(at(x)), Step::Move(at(free), at(x))];
            [buy, after].concat()
        }
    }
}

/// The commands that put `count` of `creature` into slot `x` of a visiting hero's army (`army`,
/// the bar `hero`), the upper bar (`upper`) the spare (`before` the put, `after` it), the
/// displaced stack sent where the plan sent it ([`Run::put`]), `buy` the recruit's steps. None when
/// the upper bar has no room for the purchase: no stack of its creature and no free slot (before
/// the displaced stack arrives, or after it for a hero with no free slot to stage the purchase
/// in).
fn visit_steps(
    (army, before, after): (&Army, &Army, &Army),
    (upper, hero): (Bar, Bar),
    (creature, count, x, displaced): (CreatureTypeId, i32, usize, Option<Displaced>),
    buy: Vec<Step>,
) -> Option<Vec<Step>> {
    let up = |at: usize| At(upper, slot(at));
    let own = |at: usize| At(hero, slot(at));
    let staging = displaced.and_then(|_| army.first_empty());
    let first_out = displaced.is_some() && staging.is_none();
    let to = staging.unwrap_or(x);
    let held = if first_out { after } else { before };
    let land = held.slot_of(creature).or_else(|| held.first_empty())?;
    let have = if displaced.is_none() {
        army.0[x].map_or(0, |(_, n)| n)
    } else {
        0
    };
    let transfer = match held.0[land] {
        None => Step::Move(up(land), own(to)),
        Some(_) => Step::Split(
            up(land),
            own(to),
            u32::try_from(have.wrapping_add(count)).unwrap_or(0),
        ),
    };
    let evict = displaced.map_or(Vec::new(), |went| match went {
        Displaced::Into(y) => vec![Step::Move(own(x), up(y))],
        Displaced::Over(w) => vec![Step::Dismiss(up(w)), Step::Move(own(x), up(w))],
        Displaced::Lost => vec![Step::Dismiss(own(x))],
    });
    let steps = if first_out {
        [evict, buy, vec![transfer]].concat()
    } else {
        let back = (to != x).then_some(Step::Move(own(to), own(x)));
        [buy, vec![transfer], evict, back.into_iter().collect()].concat()
    };
    Some(steps)
}
