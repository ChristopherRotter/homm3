//! The computer's trades (E31 T3a; survey `docs/rules/surveys/E31-computer-player.md` §2.3 "Paying
//! with trades", §3.3): a purchase made payable through the market, `ai_pay_with_trades` 0x42A470
//! ([`Payment`], CPU-TRD-005), on the purchase's balance (`ai_trade_balance` 0x42A2B0,
//! [`balance`], CPU-TRD-001) and the count the trades pay (`ai_trade_affordable_count` 0x42A580,
//! [`affordable`], CPU-TRD-002), the Marketplaces it buys first (`ai_buy_marketplaces` 0x42AB40,
//! [`marketplace_to_buy`], CPU-TRD-003) and its trades (`ai_market_trades` 0x42AC20, [`trades`],
//! CPU-TRD-004), after which the record's weights are recomputed on the state the trades made.
//!
//! The original trades by writing its treasury at its own lot (`market_trade_factor` 0x5ECD20:
//! ⌈f⌉-like of the given for one wanted, or one for ⌊1/f⌋; never better than the human's) in no
//! window; the engine has no such command (the user's answer AI-Q47: a faithful quirk, the town
//! lane's; ADR-0030's consequences; survey §5.3 row 10): the trades are the human's
//! (`TownCommand::Market` at the player's first town with a Marketplace standing, the window's
//! `MarketAnswer::Trade`s, `Leave`), at the window's trader's lot at the trader's count
//! (TWN-MKT-001, the original's same count of Marketplaces), in the original's order. Since E09
//! T89b2 (the town lane's, `cross-lane`; TWN-MKT-006, `TWN-QUIRK-38`) a town's window gives a
//! computer player the original computer's own lot and gain while AI-QUIRK-1's flag is on
//! (`crate::town::market::trader`), and the policy plans at the same: [`trades`]. The balance
//! and the affordable count are the original's arithmetic (the market's f32 rate widened, f64,
//! `crt_ftol` per step, through `SignedX87`; the 32-bit counts wrapping).
//!
//! The resources are the core's in its order: the base pack's are the original's (wood first,
//! the resource the Marketplaces' tests read); in the crate's test cores resource 0 is the gold.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Lot, MarketParams, Trader};
use h3_content::ResourceId;
use h3_contracts::{PlayerId, TownId};
use h3_kernel::arith::{SignedX87, X87};
use h3_towns::BuildingId;

use super::errand::{Ctx, Step};
use super::memory::{Reader, write_count};
use super::start::{self, long};
use super::turn::towns_of;
use crate::{GameRuleset, GameState};

#[cfg(test)]
pub(super) mod tests;

/// The original's resource 0, wood: the Marketplaces' tests read its balance and income.
const WOOD: usize = 0;

/// The least a resource keeps beyond a purchase before it counts as a surplus (0x42A35A: 20).
const LEAST_KEPT: i32 = 20;

/// The most Marketplaces the affordable count and the trades count (0x42A63D, 0x42AC20: 10).
const MOST_MARKETS: usize = 10;

/// Whose trades: the state, the rules, the player and the towns whose day's mark the policy keeps
/// (CPU-TWN-011).
pub(super) type Who<'w> = (&'w GameState, &'w GameRuleset, PlayerId, &'w [TownId]);

/// `player`'s treasury as the original's signed resources (player +0x9C), by resource.
pub(super) fn treasury(state: &GameState, player: PlayerId) -> Vec<i32> {
    let held = state.treasury(player).unwrap_or_default();
    held.iter().map(|&amount| long(amount)).collect()
}

/// `player`'s income of the day (player +0x108), by resource: the start's (CPU-STA-003).
pub(super) fn income(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<i32> {
    let week_start = state.weekday(rules).get() == 1;
    let income = state.day_income(rules, player, week_start);
    income.into_iter().map(long).collect()
}

/// A purchase's balance (`ai_trade_balance` 0x42A2B0; CPU-TRD-001) of `count` at the unit cost
/// `cost` against the resources `stock`, with `record`'s recruit reserve, means and demand: per
/// resource the stock less the cost times the count (32 bits); below 0 with a cost above 0 it is
/// short, it stays, and the count from which it is short (the stock over the cost, truncated,
/// plus 1) joins the counts; else less the larger of the reserve and 20, at most the means less
/// the demand, at least 0: the surplus. The balance and the counts (the count first, sorted
/// ascending without repeats, as the library's sort and its unique pass leave them) when a
/// resource is short and another has a surplus, else none.
// rule: CPU-TRD-001
pub(super) fn balance(
    stock: &[i32],
    record: &start::Record,
    (cost, count): (&[i32], i32),
) -> Option<(Vec<i32>, Vec<i32>)> {
    let mut counts = BTreeSet::from([count]);
    let (mut short, mut surplus) = (false, false);
    let mut balance = Vec::with_capacity(stock.len());
    for (r, (&held, &unit)) in stock.iter().zip(cost).enumerate() {
        let left = held.wrapping_sub(unit.wrapping_mul(count));
        if left < 0 && unit > 0 {
            short = true;
            counts.insert((held / unit).wrapping_add(1));
            balance.push(left);
            continue;
        }
        let at = |list: &[i32]| list.get(r).copied().unwrap_or(0);
        let kept = at(&record.reserve).max(LEAST_KEPT);
        let most = at(&record.means).wrapping_sub(at(&record.demand));
        let spare = left.wrapping_sub(kept).min(most);
        surplus |= spare > 0;
        balance.push(spare.max(0));
    }
    (short && surplus).then_some((balance, counts.into_iter().collect()))
}

/// A town's Marketplace as the trades read it: the building, whether it was ever built (+0x158),
/// whether the hall offers it now (`town_can_buy` 0x5C0D20: the day's mark clear, its
/// requirements built; the engine's `TownOffer::buildable`) and whether the treasury pays it too
/// (`current_player_can_pay_building` 0x461130; `TownOffer::payable`).
struct Marketplace {
    building: BuildingId,
    built: bool,
    buildable: bool,
    payable: bool,
}

/// `town`'s Marketplace as `player`, its owner, sees it, `kept` the towns whose day's mark the
/// policy keeps (`super::build::marked`, CPU-TWN-011: not offered there); none for a record
/// without one.
fn marketplace((state, rules, player, kept): Who<'_>, town: TownId) -> Option<Marketplace> {
    let record = state.towns().get(town);
    let market =
        record.and_then(|record| start::marketplace(rules.towns(), record).zip(Some(record)));
    market
        .zip(state.town_offer(rules, player, town))
        .map(|((building, record), offer)| Marketplace {
            building,
            built: record.built().contains(building),
            buildable: offer.buildable.contains(building) && !kept.contains(&town),
            payable: offer.payable.contains(building),
        })
}

/// The first of the player's towns in order that has ever built its Marketplace (+0x158 with
/// building 14), none without one: the town whose market window the computer's transfers open
/// (the allies' shares, CPU-TWN-015).
pub(super) fn market_town(who: Who<'_>) -> Option<TownId> {
    let (state, _, player, _) = who;
    towns_of(state, player).find(|&town| marketplace(who, town).is_some_and(|m| m.built))
}

/// Whether the balance's wood is not short and the player's wood income is above 0 (0x42A5C0,
/// 0x42AB61): the Marketplaces the player could buy count and are bought only then.
fn wood_flows(state: &GameState, rules: &GameRuleset, player: PlayerId, balance: &[i32]) -> bool {
    balance.get(WOOD).is_some_and(|&b| b >= 0)
        && income(state, rules, player)
            .get(WOOD)
            .is_some_and(|&daily| daily > 0)
}

/// The market's resources' rate at `count` Marketplaces (`market_resource_rates` 0x678344, an
/// f32 widened): 0 without the market's parameters.
fn rate(market: Option<&MarketParams>, count: usize) -> SignedX87 {
    let count = u8::try_from(count).unwrap_or(u8::MAX);
    market
        .and_then(|m| m.factor_bits(count.min(m.counts())))
        .map_or(SignedX87::ZERO, |[resources, _, _]| {
            SignedX87::from_f32_bits(resources)
        })
}

/// Each of the first `n` resources' value (`resource_value` 0x5ECD10, `resource_values` 0x68C482
/// by the resource): 0 without the market's parameters.
fn values(market: Option<&MarketParams>, n: usize) -> Vec<i32> {
    (0..=u16::MAX)
        .take(n)
        .map(|r| {
            market
                .and_then(|m| m.value(ResourceId::from_raw(r)))
                .map_or(0, i32::from)
        })
        .collect()
}

/// Whether trades pay a purchase, and for how many (`ai_trade_affordable_count` 0x42A580;
/// CPU-TRD-002), of the unit cost `cost` against the resources `stock`, its `balance` and its
/// `counts` ([`balance`]):
///
/// - m: `player`'s towns (in its order) with a Marketplace ever built, or, when the wood is not
///   short and its income is above 0 ([`wood_flows`]), that the hall offers now; at most 10; none:
///   false;
/// - S, the surplus' worth: over the resources with a surplus, trunc(value × surplus × the rate
///   at m + S) (the product in 32 bits, the rate an f32 widened, doubles, `crt_ftol` each step);
/// - per count of `counts`, the worth of what it is short (over the short resources whose cost
///   times the count passes the stock, (that − the stock) × the value) and the slope (the cost
///   × the value), in 32 bits;
/// - the last count whose worth is at most S (none: false); the last of all: true, the balance
///   as it is; else the count it pays is that count plus (S − its worth) / its slope (truncated)
///   when the next count is more than one above it, below the next; the short balances raised by
///   the cost times the full count less that count, at most 0: true.
// rule: CPU-TRD-002
pub(super) fn affordable(
    who: Who<'_>,
    (cost, stock): (&[i32], &[i32]),
    balance: &mut [i32],
    counts: &[i32],
) -> bool {
    let (state, rules, player, _) = who;
    let widen = wood_flows(state, rules, player, balance);
    let markets = towns_of(state, player)
        .filter_map(|town| marketplace(who, town))
        .filter(|market| market.built || (widen && market.buildable))
        .count()
        .min(MOST_MARKETS);
    if markets == 0 {
        return false;
    }
    let market = rules.adventure().params().market();
    let rate = rate(market, markets);
    let values = values(market, balance.len());
    let surplus =
        balance
            .iter()
            .zip(&values)
            .filter(|&(&b, _)| b > 0)
            .fold(0_i32, |sum, (&b, &v)| {
                SignedX87::int(v.wrapping_mul(b).into())
                    .times(rate)
                    .plus(SignedX87::int(sum.into()))
                    .ftol()
            });
    let mut worth = vec![0_i32; counts.len()];
    let mut slope = vec![0_i32; counts.len()];
    let short = balance.iter().zip(cost).zip(stock.iter().zip(&values));
    for ((_, &unit), (&held, &v)) in short.filter(|&((&b, _), _)| b < 0) {
        for (at, &n) in counts.iter().enumerate() {
            let need = n.wrapping_mul(unit);
            if need > held {
                worth[at] = worth[at].wrapping_add(need.wrapping_sub(held).wrapping_mul(v));
                slope[at] = slope[at].wrapping_add(unit.wrapping_mul(v));
            }
        }
    }
    let Some(at) = worth.iter().rposition(|&w| w <= surplus) else {
        return false;
    };
    let last = counts.len().saturating_sub(1);
    if at == last {
        return true;
    }
    let (from, next) = (counts[at], counts[at + 1]);
    let most = if from.wrapping_add(1) < next {
        let more = surplus.wrapping_sub(worth[at]).checked_div(slope[at]);
        from.wrapping_add(more.unwrap_or(0))
            .min(next.wrapping_sub(1))
    } else {
        from
    };
    let less = counts[last].wrapping_sub(most);
    for (b, &unit) in balance.iter_mut().zip(cost) {
        if *b < 0 {
            *b = b.wrapping_add(unit.wrapping_mul(less)).min(0);
        }
    }
    true
}

/// The next Marketplace bought for the trades (`ai_buy_marketplaces` 0x42AB40 after its wood test;
/// CPU-TRD-003): among `player`'s towns in its order from the `from`th, the first without one ever
/// built whose hall offers it now; when the treasury pays it, that town's place in the order, the
/// town and the building, else none (the original's loop stops at the first it cannot pay). Its
/// purchase is the human's `TownCommand::Build`: the original's `town_buy` 0x5BF3C0 calls the
/// computer's hook (`ai_town_buy_hook` 0x526D20, `ai_pay_with_trades` for one), which pays with
/// no trade since the cost is payable.
// rule: CPU-TRD-003
pub(super) fn marketplace_to_buy(who: Who<'_>, from: usize) -> Option<(usize, TownId, BuildingId)> {
    let (state, _, player, _) = who;
    towns_of(state, player)
        .enumerate()
        .skip(from)
        .filter_map(|(at, town)| marketplace(who, town).map(|m| (at, town, m)))
        .find(|(_, _, market)| !market.built && market.buildable)
        .filter(|(_, _, market)| market.payable)
        .map(|(at, town, market)| (at, town, market.building))
}

/// The trades of a `balance` at `count` Marketplaces as `trader` (`ai_market_trades` 0x42AC20's
/// loops; CPU-TRD-004), as the policy plans them (the human's trades through a town's window,
/// AI-Q47): for each resource s with a surplus, for each t short while s's surplus lasts, the
/// window's lot of s for t at the count (`MarketParams::trader_lot`: G of s for T of t; since E09
/// T89b2 the original computer's own, `MarketParams::computer_lot`, for [`Trader::Computer`]),
/// the lots the shortage needs ⌈−balance[t] / T⌉ and those the surplus pays (⌊balance[s] / G⌋;
/// the computer's for a lot of one s, [`surplus_lots`]: trunc(trunc(surplus / f) × f), one short
/// where T-47 bites), the fewer; none is no trade; else s's balance less the lots × G and t's
/// plus the lots' gain (`Trader::gain`: lots × T, the computer's one short where T-47 bites), at
/// most 0. The original's units given, trunc(0.99999 − balance[t] × f), are the shortage's lots
/// rounded up exactly here: its 0.99999 never bites on a fraction k / T with T below 100 000, and
/// the integers are exact.
// rule: CPU-TRD-004
pub(super) fn trades(
    market: Option<&MarketParams>,
    (count, trader): (u8, Trader),
    balance: &mut [i32],
) -> Vec<(ResourceId, ResourceId, u32)> {
    let mut trades = Vec::new();
    let resources: Vec<ResourceId> = (0..=u16::MAX)
        .take(balance.len())
        .map(ResourceId::from_raw)
        .collect();
    for (s, &give) in resources.iter().enumerate() {
        if balance[s] <= 0 {
            continue;
        }
        for (t, &take) in resources.iter().enumerate() {
            if balance[s] <= 0 {
                break;
            }
            if balance[t] >= 0 {
                continue;
            }
            let lot = market
                .and_then(|m| m.trader_lot(trader, count, give, take))
                .map_or(
                    Lot {
                        give: u32::MAX,
                        take: 1,
                    },
                    |lot| Lot {
                        give: lot.give.max(1),
                        take: lot.take.max(1),
                    },
                );
            let needed = balance[t].unsigned_abs().div_ceil(lot.take);
            let paid = surplus_lots(trader, lot, balance[s].unsigned_abs());
            let lots = needed.min(paid);
            if lots == 0 {
                continue;
            }
            let less = i64::from(lots) * i64::from(lot.give);
            let more = i64::try_from(trader.gain(lot, lots)).unwrap_or(i64::MAX);
            balance[s] = i32::try_from(i64::from(balance[s]) - less).unwrap_or(0);
            balance[t] = i32::try_from((i64::from(balance[t]) + more).min(0)).unwrap_or(0);
            trades.push((give, take, lots));
        }
    }
    trades
}

/// The lots of `lot` a `surplus` of the given pays (CPU-TRD-004; `ai_market_trades` 0x42AD47 to
/// 0x42AD5E): ⌊surplus / G⌋; the original computer's for a lot of one given for n
/// ([`Trader::Computer`], E09 T89b2) trunc(trunc(surplus / f) × f) with f = fl64(1 / n), each
/// operation at 53 bits: the surplus less one where its gain falls one short (T-47: a surplus of
/// 3 at n = 75 sells 2).
fn surplus_lots(trader: Trader, lot: Lot, surplus: u32) -> u32 {
    if trader == Trader::Human || lot.give > 1 || lot.take == 1 {
        return surplus / lot.give;
    }
    // f · 2^32 (the same rounding as f: a power of two), then the gain times it, whose truncation
    // over 2^32 is trunc(gain × f).
    let unit = X87::int(1 << 32);
    let factor = unit
        .over(X87::int(u64::from(lot.take)))
        .unwrap_or(X87::ZERO);
    let scaled = X87::int(trader.gain(lot, surplus)).times(factor).trunc() >> 32;
    u32::try_from(scaled).unwrap_or(surplus)
}

/// A purchase paid with trades in progress (`ai_pay_with_trades` 0x42A470; CPU-TRD-005): the
/// unit cost and the count, the balance after the affordable count, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Payment {
    /// The unit cost, by resource.
    cost: Vec<i32>,
    /// The count.
    count: i32,
    /// The balance ([`balance`], [`affordable`]).
    balance: Vec<i32>,
    /// Where it stands.
    phase: Paying,
}

/// Where a [`Payment`] stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paying {
    /// Buying Marketplaces from the `next`th town, `bought` one already.
    Markets {
        /// The place in the player's towns the search goes on from.
        next: u16,
        /// Whether a Marketplace was bought.
        bought: bool,
    },
    /// The trades given: the weights are recomputed next.
    Weights,
}

impl Payment {
    /// The payment of `count` at the unit cost `cost` (`ai_pay_with_trades` 0x42A470 to
    /// 0x42A4E4): its [`balance`] and [`affordable`] count on the state now; none when either is
    /// false (nothing to trade: no command, the weights as they are).
    // rule: CPU-TRD-005
    pub(super) fn start(ctx: &Ctx<'_>, cost: Vec<i32>, count: i32) -> Option<Self> {
        let balance = Self::balanced(ctx, &cost, count)?;
        Some(Self {
            cost,
            count,
            balance,
            phase: Paying::Markets {
                next: 0,
                bought: false,
            },
        })
    }

    /// The balance after the affordable count, on the state now; none when either is false.
    fn balanced(ctx: &Ctx<'_>, cost: &[i32], count: i32) -> Option<Vec<i32>> {
        let stock = treasury(ctx.state, ctx.player);
        let (mut balance, counts) = balance(&stock, &*ctx.record, (cost, count))?;
        let who = (ctx.state, ctx.rules, ctx.player, ctx.kept);
        affordable(who, (cost, &stock), &mut balance, &counts).then_some(balance)
    }

    /// The payment's next batch (CPU-TRD-005; `Errand::resume` gives it), false at its end:
    /// while the wood flows ([`wood_flows`] on the balance), each Marketplace bought
    /// ([`marketplace_to_buy`]) a `Build`; after them, when one was bought, the balance and the
    /// affordable count again on the state they made (either false: the end); then the trades
    /// ([`trades`]) at the player's Marketplaces ever built, at most 10 (none: the end, the
    /// weights as they are), as the human's window at its first town with one (`Market`, the
    /// trades, `Leave`; no window without a trade); then the record's weights recomputed on the
    /// state after them (`ai_resource_weights` 0x428740, CPU-STA-003: the means, the demand, the
    /// rate's row and the mean; a Marketplace bought changes the demand too).
    // rule: CPU-TRD-005
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
        let Paying::Markets { next, bought } = self.phase else {
            start::reweigh(ctx.record, state, rules, player);
            return false;
        };
        let who = (state, rules, player, ctx.kept);
        let flows = wood_flows(state, rules, player, &self.balance);
        let buy = flows
            .then(|| marketplace_to_buy(who, next.into()))
            .flatten();
        if let Some((at, town, building)) = buy {
            queue.push(Step::Build(town, building));
            let next = u16::try_from(at + 1).unwrap_or(u16::MAX);
            self.phase = Paying::Markets { next, bought: true };
            return true;
        }
        if bought {
            let Some(balance) = Self::balanced(ctx, &self.cost, self.count) else {
                return false;
            };
            self.balance = balance;
        }
        let markets: Vec<TownId> = towns_of(state, player)
            .filter(|&town| marketplace(who, town).is_some_and(|m| m.built))
            .collect();
        let Some(&town) = markets.first() else {
            return false;
        };
        let count = u8::try_from(markets.len().min(MOST_MARKETS)).unwrap_or(u8::MAX);
        let market = rules.adventure().params().market();
        let trader = crate::town::market::trader(state, rules, player);
        let trades = trades(market, (count, trader), &mut self.balance);
        let window = !trades.is_empty();
        queue.extend(window.then_some(Step::Market(town)));
        let each = trades.into_iter();
        queue.extend(each.map(|(give, take, lots)| Step::Trade(give, take, lots)));
        queue.extend(window.then_some(Step::Leave));
        self.phase = Paying::Weights;
        true
    }

    /// The payment as the encoding writes it: the cost (its length u32, each i32), the count
    /// (i32), the balance (its length u32, each i32), then its phase (u8: 0 the Marketplaces,
    /// the next town (u16) and the bought flag (u8, 0 or 1); 1 the weights).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_ints(out, &self.cost);
        out.extend_from_slice(&self.count.to_le_bytes());
        write_ints(out, &self.balance);
        match self.phase {
            Paying::Markets { next, bought } => {
                out.push(0);
                out.extend_from_slice(&next.to_le_bytes());
                out.push(u8::from(bought));
            }
            Paying::Weights => out.push(1),
        }
    }

    /// The payment [`Self::encode`] wrote, if the bytes are one's.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let cost = read_ints(reader)?;
        let count = reader.int()?;
        let balance = read_ints(reader)?;
        let phase = match reader.take()? {
            [0] => Paying::Markets {
                next: u16::from_le_bytes(reader.take()?),
                bought: reader.flag()?,
            },
            [1] => Paying::Weights,
            _ => return None,
        };
        Some(Self {
            cost,
            count,
            balance,
            phase,
        })
    }
}

/// A list of `i32` as the encoding writes it: its length (u32), then each.
pub(super) fn write_ints(out: &mut Vec<u8>, ints: &[i32]) {
    write_count(out, ints.len());
    ints.iter()
        .for_each(|i| out.extend_from_slice(&i.to_le_bytes()));
}

/// A list [`write_ints`] wrote. No room reserved by the length: a forged one ends at the first
/// missing entry.
pub(super) fn read_ints(reader: &mut Reader<'_>) -> Option<Vec<i32>> {
    let count = reader.word()?;
    let mut ints = Vec::new();
    for _ in 0..count {
        ints.push(reader.int()?);
    }
    Some(ints)
}
