//! The preparation of a purchase at a map dwelling or a Refugee Camp (E31, `AI-STUB-38`;
//! CPU-ARM-010): the original's run at the visit (`ai_army_plan_run` 0x42D690 from
//! `ai_dwelling_visit` 0x527B00 and `ai_refugee_camp_hire` 0x527E10) merges the hero's stacks of
//! one creature, pays each candidate with trades and lets a better creature displace a stack; the
//! engine takes only answers while the hire question and its dialog are open (GAM-DEC-001), so the
//! policy does these three before the step that visits, as an errand of the frame
//! ([`before_visit`], [`Ahead`]), and the dialog then buys what the run bought (`super::purchase`,
//! CPU-ANS-006). A stack is dismissed only where the purchase that displaces it is certain
//! ([`Ahead::displaced`]).

#[cfg(test)]
mod tests;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_adventure::{HireDialog, HireSource, HireTarget, Pos, SearchFog};
use h3_content::CreatureTypeId;
use h3_contracts::{HeroId, PlayerId};

use super::{Shop, offers, shop};
use crate::computer::armies::{Army, Offer, Plan, alliance_factions, creature_costs, joined};
use crate::computer::errand::{At, Bar, Ctx, Errand, Routine, Step};
use crate::computer::fight::Fighter;
use crate::computer::memory::{Reader, write_count};
use crate::computer::objects;
use crate::computer::towns::{morale, wears_alliance};
use crate::computer::trades::{Payment, treasury};
use crate::{GameRuleset, GameState};

/// The preparation in progress: the hero, the offers of the object it steps onto (the plan's:
/// its creatures, their counts as they stand, free by level at a dwelling), whether guards stand
/// there (their battle comes before the purchase: the army stays as it is), where it stands and
/// the payment it waits on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::computer) struct Ahead {
    hero: HeroId,
    offers: Vec<Offer>,
    guarded: bool,
    stage: Stage,
    paying: Option<Payment>,
}

/// Where an [`Ahead`] stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The merges are next.
    Merges,
    /// The payment of the offer at this place is next, past the last the displaced stacks.
    Payments(u8),
    /// All given.
    Done,
}

/// The preparation before `hero`'s step onto `pos`, whose visit starts there (CPU-ARM-010): on
/// the entrance of a dwelling not an ally's (the computer hires only at its own or an unflagged
/// one, `visit_dwelling` 0x4A2032; the visit flags another's) or of a Refugee Camp with creatures
/// left (`visit_refugee_camp` 0x4A4600), no other hero there; none anywhere else. The fair variant
/// (`fog` the human's) does not know what an object sells before its window opens (its world shows
/// a dwelling's week as it begins, a camp's none): no offers, a dwelling's merges alone.
// rule: CPU-ARM-010
pub(in crate::computer) fn before_visit(
    state: &GameState,
    rules: &GameRuleset,
    (player, hero): (PlayerId, HeroId),
    (pos, fog): (Pos, SearchFog),
) -> Option<Errand> {
    let Some(objects::At::Object { index, ty, .. }) = objects::lifted(state, rules, pos, hero)
    else {
        return None;
    };
    let kind = shop(rules, ty).filter(|&shop| shop != Shop::Factory)?;
    let adventure = state.adventure();
    let owner = adventure.owner(index);
    let other = owner.filter(|&owner| owner != player);
    if other.is_some_and(|owner| adventure.allied(owner, player)) {
        return None;
    }
    let dialog = HireDialog {
        target: HireTarget::Hero(hero),
        source: HireSource::Object {
            index,
            object_type: ty,
            anchor: adventure.object(index).map_or(pos, |object| object.anchor),
        },
    };
    let stock = Some(dialog)
        .filter(|_| fog == SearchFog::Computer)
        .and_then(|dialog| state.hire_stock(rules, &dialog))
        .unwrap_or_default();
    let offers = offers(rules, &stock, kind == Shop::Dwelling);
    let left = kind == Shop::Dwelling || offers.iter().any(|offer| offer.count > 0);
    let guards = adventure.dwelling_guards(index);
    left.then(|| {
        Errand::of(Routine::Ahead(Ahead {
            hero,
            offers,
            guarded: owner != Some(player) && !guards.is_empty(),
            stage: Stage::Merges,
            paying: None,
        }))
    })
}

impl Ahead {
    /// The preparation's next batch (CPU-ARM-010; `Errand::resume` gives it), false at its end, in
    /// the run's order: the army's later stacks of a slot's creature merged into it (moves within
    /// the army); each offer in order with a count and not free paid with trades for its whole
    /// count, bought or not after it, as the run's first purchase step pays it
    /// ([`Payment`], CPU-TRD-005; the Marketplaces bought and the trades at a town's window: E09
    /// decision 325); then the stacks the run's purchases displace dismissed
    /// ([`Self::displaced`]). Where guards stand their battle comes first: the payments alone.
    // rule: CPU-ARM-010
    pub(in crate::computer) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        if let Some(payment) = self.paying.as_mut() {
            if payment.next(ctx, queue) {
                return true;
            }
            self.paying = None;
        }
        let at = |slot: usize| At(Bar::Hero(self.hero), u8::try_from(slot).unwrap_or(u8::MAX));
        match self.stage {
            Stage::Merges => {
                self.stage = Stage::Payments(0);
                let own = ctx.state.adventure().hero(self.hero);
                let own = own.filter(|_| !self.guarded);
                let merges = own.map(|hero| Army::of(&hero.army).merge_types());
                let merges = merges.into_iter().flatten();
                queue.extend(merges.map(|(from, to)| Step::Move(at(from), at(to))));
            }
            Stage::Payments(next) => {
                let Some(&offer) = self.offers.get(usize::from(next)) else {
                    self.stage = Stage::Done;
                    let lost = self.displaced(ctx).into_iter();
                    queue.extend(lost.map(|slot| Step::Dismiss(at(slot))));
                    return true;
                };
                self.stage = Stage::Payments(next.saturating_add(1));
                let count = Some(i32::from(offer.count)).filter(|&count| count > 0 && !offer.free);
                self.paying = count.and_then(|count| {
                    Payment::start(ctx, creature_costs(ctx.rules, offer.creature), count)
                });
            }
            Stage::Done => return false,
        }
        true
    }

    /// The slots of the hero's stacks the run displaces, lost there (`ai_army_plan_put` 0x42C130
    /// without a spare; CPU-ARM-003): the plan's purchases to their end on the army and the
    /// treasury as they stand ([`Plan::bought`]). Only where the purchases are certain: without
    /// those stacks the dialog's own (the same plan on the army they leave) displace none and end
    /// in the same army, every free creature in it (they join first, whatever the plan
    /// weighs: ADV-HIR-001); else none, and nothing where guards stand. The run never displaces
    /// every stack: one is displaced from a full army, by at most the object's four creatures, or
    /// as the one that spoils the morale of nine times its worth.
    // rule: CPU-ARM-010
    fn displaced(&self, ctx: &Ctx<'_>) -> Vec<usize> {
        let (state, rules) = (ctx.state, ctx.rules);
        let own = state.adventure().hero(self.hero).zip(state.hero(self.hero));
        let Some((on_map, details)) = own.filter(|_| !self.guarded) else {
            return Vec::new();
        };
        let factions = alliance_factions(rules);
        let join = joined(&factions, wears_alliance(state, ctx.player));
        let own = (join, morale(state, rules, Fighter { on_map, details }));
        let weights = ctx.record.weights(rules);
        let run = |army: &[h3_contracts::ArmyStack]| {
            let mut plan = Plan::new(rules, &weights, self.offers.clone());
            let (army, lost) = plan.bought(army, treasury(state, ctx.player), own);
            let stacks: BTreeMap<CreatureTypeId, i32> = army.0.into_iter().flatten().collect();
            (stacks, lost)
        };
        let (bought, lost) = run(&on_map.army);
        let mut left = on_map.army.clone();
        left.retain(|stack| !lost.contains(&usize::from(stack.slot)));
        let (again, more) = run(&left);
        let mut free = self.offers.iter().filter(|o| o.free && o.count > 0);
        let certain = more.is_empty() && again == bought;
        if certain && free.all(|offer| bought.contains_key(&offer.creature)) {
            lost
        } else {
            Vec::new()
        }
    }

    /// The preparation as the encoding writes it: the hero (u16), the offers (their number u32,
    /// each its creature (u16), count (i16) and free flag (u8)), the guarded flag (u8), the stage
    /// (u8: 0 the merges, 1 the payments and the next offer (u8), 2 done) and the payment (u8 0
    /// none, else 1 and `Payment::encode`).
    pub(in crate::computer) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        write_count(out, self.offers.len());
        for offer in &self.offers {
            out.extend_from_slice(&offer.creature.raw().to_le_bytes());
            out.extend_from_slice(&offer.count.to_le_bytes());
            out.push(u8::from(offer.free));
        }
        out.push(u8::from(self.guarded));
        match self.stage {
            Stage::Merges => out.push(0),
            Stage::Payments(next) => out.extend_from_slice(&[1, next]),
            Stage::Done => out.push(2),
        }
        out.push(u8::from(self.paying.is_some()));
        self.paying.iter().for_each(|payment| payment.encode(out));
    }

    /// The preparation [`Self::encode`] wrote, if the bytes are one's.
    pub(in crate::computer) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let mut offers = Vec::new();
        for _ in 0..reader.word()? {
            offers.push(Offer {
                creature: CreatureTypeId::from_raw(u16::from_le_bytes(reader.take()?)),
                count: i16::from_le_bytes(reader.take()?),
                free: reader.flag()?,
            });
        }
        let guarded = reader.flag()?;
        let stage = match reader.take()? {
            [0] => Stage::Merges,
            [1] => Stage::Payments(reader.take().map(u8::from_le_bytes)?),
            [2] => Stage::Done,
            _ => return None,
        };
        let paying = if reader.flag()? {
            Some(Payment::decode(reader)?)
        } else {
            None
        };
        Some(Self {
            hero,
            offers,
            guarded,
            stage,
            paying,
        })
    }
}
