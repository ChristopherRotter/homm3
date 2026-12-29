//! The allies' shares (E31 T3d; survey §3.5): the middle's gifts of resources to the living
//! players of the computer's team (`ai_turn_middle` 0x428DD0 at 0x428EB0 to 0x429002, [`Shares::of`])
//! and the gift to one ally (`ai_ally_resource_share` 0x429110, [`given`]; CPU-TWN-015). The
//! original writes both treasuries; the engine takes the human's transfer (the market window's
//! `MarketAnswer::Transfer`, 1 : 1 to any player), so the gifts are an errand of the frame
//! ([`Shares`], CPU-TRN-006): the market window of the player's first town with a Marketplace,
//! each ally's transfers, the leave. Since E24 L5b (`MCL-STUB-152`) a human ally that is given
//! something is also asked for what the giver itself is short of ([`asked`], 0x4294FB), by
//! `MarketAnswer::Ask` after its gifts. The original's boxes (GENRLTXT 359 to 361, no answer read)
//! and its network items are the client's.

use alloc::vec::Vec;

use h3_content::ResourceId;
use h3_contracts::{PlayerId, TownId};

use super::errand::{Ctx, Step};
use super::memory::{Reader, write_count};
use super::start;
use super::trades;

#[cfg(test)]
pub(super) mod tests;

/// The gold a computer keeps (0x4291B9: 10 000) and the least gold it gives (0x429204: 1 000).
const GOLD: (i32, i32) = (10_000, 1_000);

/// Another resource's amount a computer keeps (0x4291D3: 20) and the least it gives (0x429212:
/// 5).
const OTHER: (i32, i32) = (20, 5);

/// A share is given only when it is at least this many times what the ally holds (0x429228: 5).
const TIMES_HELD: i32 = 5;

/// What the player gives `ally` (`ai_ally_resource_share` 0x429110; survey §3.5; CPU-TWN-015),
/// the resources and amounts above 0 in the core's order, on the state now and the player's
/// record: per resource its surplus, the record's means less its demand (+0x24, +0x40); above 0
/// the share is the least of the surplus, half of its own stock less the ally's (toward zero)
/// and its stock less what it keeps (gold 10 000, else 20), less the record's recruit reserve
/// (+0x8); below the least it gives (gold 1 000, else 5) or below five times the ally's stock
/// (32 bits) none. To a computer ally (not human) each share is held to the ally's need, its
/// demand less its means as its weights come out recomputed now (`ai_resource_weights`
/// 0x428740 on the ally's record, `start::weights`: the original writes the ally's record, which
/// the ally's next turn start computes anew); to a human ally each is given as it stands
/// (0x42933B).
// rule: CPU-TWN-015
pub(super) fn given(ctx: &Ctx<'_>, ally: PlayerId) -> Vec<(ResourceId, u32)> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let record = &*ctx.record;
    let own = trades::treasury(state, player);
    let theirs = trades::treasury(state, ally);
    let gold = rules.towns().params().map(|p| p.gold.index());
    let at = |list: &[i32], r: usize| list.get(r).copied().unwrap_or(0);
    let shares = (0..rules.core().resources().len()).map(|r| {
        let surplus = at(&record.means, r).wrapping_sub(at(&record.demand, r));
        if surplus <= 0 {
            return surplus;
        }
        let (keep, least) = if Some(r) == gold { GOLD } else { OTHER };
        let half = at(&own, r).wrapping_sub(at(&theirs, r)) / 2;
        let share = half
            .min(surplus)
            .min(at(&own, r).wrapping_sub(keep))
            .wrapping_sub(at(&record.reserve, r));
        let held = at(&theirs, r).wrapping_mul(TIMES_HELD);
        if share < least || share < held {
            0
        } else {
            share.max(0)
        }
    });
    let computer = state.human(ally) != Some(true);
    let need = computer.then(|| start::weights(state, rules, ally));
    shares
        .enumerate()
        .filter_map(|(r, share)| {
            let held = need.as_ref().map_or(share, |need| {
                share.min(at(&need.demand, r).wrapping_sub(at(&need.means, r)))
            });
            let resource = ResourceId::from_raw(u16::try_from(r).unwrap_or(u16::MAX));
            u32::try_from(held)
                .ok()
                .filter(|&amount| amount > 0)
                .map(|a| (resource, a))
        })
        .collect()
}

/// What the player asks a human ally for beside its gifts (`ai_ally_resource_share` 0x4294FB;
/// CPU-TWN-015), in the core's order: each resource its record's demand is above its means of
/// (the share below 0, 0x429161). Its own needs, so the fair variant's the same.
// rule: CPU-TWN-015
fn asked(ctx: &Ctx<'_>) -> Vec<ResourceId> {
    let record = &*ctx.record;
    let short = record.means.iter().zip(&record.demand);
    let short = short.map(|(means, demand)| means.wrapping_sub(*demand) < 0);
    (0..=u16::MAX)
        .zip(short)
        .filter_map(|(r, short)| short.then_some(ResourceId::from_raw(r)))
        .collect()
}

/// The middle's gifts in progress (`ai_turn_middle` 0x428DD0 at 0x428EB0 to 0x429002;
/// CPU-TWN-015), an errand of the frame (CPU-TRN-006): the market window's town, the allies in
/// order, the next of them, whether the window is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Shares {
    town: TownId,
    allies: Vec<PlayerId>,
    next: u8,
    open: bool,
}

impl Shares {
    /// The gifts of `player`'s middle on the state now, after its hire and its weights: none
    /// unless one of its towns has ever built its Marketplace (`trades::market_town`, whose window
    /// they use); its allies are the game's players not defeated, not itself and of its team
    /// (`players_same_team`: GAM-TEM-001), the computers first, then the humans, each in order.
    // rule: CPU-TWN-015
    pub(super) fn of(ctx: &Ctx<'_>) -> Option<Self> {
        let (state, player) = (ctx.state, ctx.player);
        let town = trades::market_town((state, ctx.rules, player, ctx.kept))?;
        let adventure = state.adventure();
        let allies: Vec<PlayerId> = (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .filter(|&p| p != player && adventure.allied(p, player))
            .filter(|&p| state.defeated(p).is_none())
            .collect();
        let human = |p: &&PlayerId| state.human(**p) == Some(true);
        let computers = allies.iter().filter(|p| !human(p));
        let ordered = computers
            .chain(allies.iter().filter(human))
            .copied()
            .collect();
        Some(Self {
            town,
            allies: ordered,
            next: 0,
            open: false,
        })
    }

    /// The gifts' next batch (CPU-TWN-015; `Errand::resume` gives it), false at their end: the
    /// next ally with something to give ([`given`], computed on the state the earlier gifts
    /// made: the original recomputes none of the giver's weights between its allies), its
    /// transfers after the window's opening (`TownCommand::Market`) when it is not open yet, then
    /// to a human the requests ([`asked`]: nothing to give, nothing asked, 0x429273); with no ally
    /// left the window's leave when it is open.
    // rule: CPU-TWN-015
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        while let Some(&ally) = self.allies.get(usize::from(self.next)) {
            self.next = self.next.saturating_add(1);
            let gifts = given(ctx, ally);
            if gifts.is_empty() {
                continue;
            }
            if !self.open {
                queue.push(Step::Market(self.town));
                self.open = true;
            }
            let transfers = gifts.into_iter();
            queue
                .extend(transfers.map(|(resource, amount)| Step::Transfer(resource, amount, ally)));
            // A human's seat the policy plays asks nobody (ADV-MKT-009: a computer's alone).
            let human = |p| ctx.state.human(p) == Some(true);
            if human(ally) && !human(ctx.player) {
                let wanted = asked(ctx).into_iter();
                queue.extend(wanted.map(|resource| Step::Ask(resource, ally)));
            }
            return true;
        }
        if self.open {
            self.open = false;
            queue.push(Step::Leave);
            return true;
        }
        false
    }

    /// The gifts as the encoding writes them: the town (u16), the allies (their count u32, each
    /// u8), the next (u8), then whether the window is open (u8, 0 or 1).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.town.raw().to_le_bytes());
        write_count(out, self.allies.len());
        out.extend(self.allies.iter().map(|ally| ally.raw()));
        out.push(self.next);
        out.push(u8::from(self.open));
    }

    /// The gifts [`Self::encode`] wrote, if the bytes are theirs (a flag not 0 or 1 refused).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let town = TownId::new(u16::from_le_bytes(reader.take()?));
        let count = reader.word()?;
        let mut allies = Vec::new();
        for _ in 0..count {
            let [raw] = reader.take()?;
            allies.push(PlayerId::new(raw));
        }
        let [next] = reader.take()?;
        let open = reader.flag()?;
        Some(Self {
            town,
            allies,
            next,
            open,
        })
    }
}
