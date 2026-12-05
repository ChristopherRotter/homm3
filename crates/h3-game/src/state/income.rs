//! A player's day's income after its sources (E10 T15b; increment 3's design note §47, §48; survey
//! `E10-bonus.md` §1.4, §1.6): a computer's factors by the game's difficulty (GAM-DIF-001, -002),
//! then the handicap (GAM-HCP-002), as the original's `player_daily_income` 0x4B8AF0 and its
//! `player_gold_income` 0x4C7930 apply them; the Treasuries' interest is added after both
//! ([`super::GameState::day_income`]; TD-33). Every product as the original's FPU computes it
//! (`X87`, 53 bits, then truncated as `crt_ftol`; A-65 accepted, `ADV-QUIRK-69`); no float.

use h3_adventure::{StartParams, StartingResources, Weekday};
use h3_kernel::arith::{DOUBLE_BITS, X87};

use crate::Handicap;
use crate::start::{kept, share};

/// The days a computer's raise spreads each share over (`computer_resource_bonus` 0x4B8E4F's
/// divisor 7: a row's quarter and sevenths are a week's, [`h3_adventure::MAX_SEVENTHS`]).
const DAYS: u64 = 7;

/// Scales `income`, a player's day's income by resource in the core's order before its
/// Treasuries' interest, as the original (design note §47 steps 2 to 4): for a computer,
/// `computer` its difficulty's row, the row's gold factor on the start's gold (GAM-DIF-002), then
/// its quarter and sevenths on `weekday` (GAM-DIF-001); then `handicap`'s cut of every resource
/// (GAM-HCP-002). A human without a handicap keeps its income.
// rule: GAM-DIF-001, GAM-DIF-002, GAM-HCP-002
pub(crate) fn scale(
    income: &mut [u32],
    params: &StartParams,
    (computer, handicap): (Option<&StartingResources>, Handicap),
    weekday: Weekday,
) {
    let gold = params.gold.index();
    if let Some(row) = computer {
        raise(income, row, gold, weekday);
    }
    if let Some(kept) = kept(handicap, params) {
        cut(income, kept, gold);
    }
}

/// A computer's raise (`player_gold_income`'s factors 0x4C7AE0 to 0x4C7B93;
/// `computer_resource_bonus` 0x4B8E4F, read whole): the gold at `gold` times the row's factor,
/// trunc(fl(g × f)) (the original's 0.75, 1.25, 1.5: exact), then each of the row's quarter
/// resources (wood and ore) by its share of t = floor(7w / 4), then each resource but the gold by
/// its share of s = sevenths × its income after the quarter (D-94 the reading's, decision 55:
/// wood and ore compound), each share spread over the week ([`spread`]).
// rule: GAM-DIF-001, GAM-DIF-002
fn raise(income: &mut [u32], row: &StartingResources, gold: usize, weekday: Weekday) {
    // The row's checks: the denominator from 1, so the factor exists.
    let [num, den] = row.computer_gold();
    if num != den
        && let (Some(factor), Some(entry)) = (
            X87::ratio(u32::from(num), u32::from(den), DOUBLE_BITS),
            income.get_mut(gold),
        )
    {
        *entry = product(*entry, factor);
    }
    // The row's quarter resources are distinct core resources (its checks): each raised once.
    let quarter = row.computer_quarter();
    let raised = |&(at, _): &(usize, &mut u32)| quarter.iter().any(|r| r.index() == at);
    for (at, entry) in income.iter_mut().enumerate().filter(raised) {
        *entry = spread(*entry, u64::from(*entry) * DAYS / 4, at, weekday);
    }
    let sevenths = u64::from(row.computer_sevenths());
    if sevenths > 0 {
        for (at, entry) in income.iter_mut().enumerate().filter(|&(at, _)| at != gold) {
            *entry = spread(*entry, sevenths * u64::from(*entry), at, weekday);
        }
    }
}

/// `amount` plus today's part of a week's `total` for the resource at `at` (GAM-DIF-001;
/// `computer_resource_bonus` 0x4B8E4F): total div 7, plus 1 when the day's place k is below
/// total mod 7, k = (weekday − 1 − at) mod 7, the original's (date + 6 − i) mod 7 with its date
/// from 1 (its offsets: wood's 6, ore's 4, resource i's 6 − i). Seven days of an unchanged
/// income give exactly `total`. Saturating.
fn spread(amount: u32, total: u64, at: usize, weekday: Weekday) -> u32 {
    let place = (u64::from(weekday.get()) + DAYS - 1 + DAYS - (at as u64) % DAYS) % DAYS;
    let part = total / DAYS + u64::from(place < total % DAYS);
    u32::try_from(u64::from(amount) + part).unwrap_or(u32::MAX)
}

/// The handicap's cut keeping `kept` percent (GAM-HCP-002; the original's `income_handicap`
/// 0x4B8FE5 and `player_gold_income`'s 0x4C7B93): each resource but the gold at `gold` r ←
/// trunc(fl(r − fl(r × c))), c the share left out as the original's double (`handicap_factors`
/// 0x677998: 0.15, 0.3), equal to floor(85r / 100) and floor(7r / 10) below 2 000 000; the gold
/// trunc(fl(g × f)), f the share kept (0x63E690, 0x63E688: 0.85, 0.7; [`share`]), one below 70 %
/// for some sums (A-65 accepted, `ADV-QUIRK-69`).
// rule: GAM-HCP-002
fn cut(income: &mut [u32], kept: u8, gold: usize) {
    let (keep, lose) = (share(kept), left_out(kept));
    for (at, entry) in income.iter_mut().enumerate() {
        let amount = X87::int(u64::from(*entry));
        *entry = if at == gold {
            product(*entry, keep)
        } else {
            u32::try_from(amount.minus(amount.times(lose)).trunc()).unwrap_or(u32::MAX)
        };
    }
}

/// The double the original subtracts the product of for a share of `kept` percent: the 53-bit
/// rounding of `(100 − kept) / 100` (`handicap_factors` 0x677998: 0.15 is 0x3FC3333333333333,
/// 0.3 is 0x3FD3333333333333).
pub(crate) fn left_out(kept: u8) -> X87 {
    X87::ratio(u32::from(100_u8.saturating_sub(kept)), 100, DOUBLE_BITS).unwrap_or(X87::ZERO)
}

/// trunc(fl(`amount` × `factor`)), saturating at `u32::MAX`.
fn product(amount: u32, factor: X87) -> u32 {
    u32::try_from(X87::int(u64::from(amount)).times(factor).trunc()).unwrap_or(u32::MAX)
}
