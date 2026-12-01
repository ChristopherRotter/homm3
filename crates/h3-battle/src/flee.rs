//! Leaving a battle: the price of a surrender (BAT-FLE-002). Whether a side may retreat at all
//! is the heroes' business (`hero::may_retreat`, BAT-FLE-001).

use h3_content::{FULL_BP, SINGLE_PRECISION_RATES};
use h3_content_battle::{BattleRuleset, SurrenderParams};
use h3_contracts::BattleSide;
use h3_kernel::arith::{SINGLE_FRAC_BITS, round_single, single_precision};

use crate::state::{BattleState, StackId};

/// The ruleset's surrender parameters if `side` may surrender at all (public, ADR-0013 point 9):
/// it may retreat (BAT-FLE-001), the enemy is led by a hero, it is not a town's defender (not
/// even with the Escape Tunnel, BAT-SIE-024) and the ruleset prices surrenders.
// rule: BAT-FLE-002
pub(crate) fn surrender_terms(
    state: &BattleState,
    ruleset: &BattleRuleset,
    side: BattleSide,
) -> Option<SurrenderParams> {
    ruleset.battle().surrender.filter(|_| {
        state.may_retreat(side)
            && state.has_hero(side.opponent())
            && crate::siege::may_surrender(state, side)
    })
}

/// The price of `side`'s surrender, if it may surrender at all ([`surrender_terms`]). The price
/// is the ruleset's
/// `cost_percent` of the summed cost, in its resource, of the side's living stacks with their
/// current counts less the creatures Basic Resurrection raised for the battle only (the
/// temporary counter, never below 0 for a stack: the original's 0x47502A; batch 2g SP), war
/// machines included (batch 1b R4) but not the stacks created in the battle (clones, summoned
/// stacks: batch 2d CL1, SU) or a town's turrets (BAT-SIE-016); that share rounded down first
/// (the original halves its sum, 0x47506B), then times one minus the hero's discount, rounded
/// down; with quirk Q-0005 the share enters as an `f32` and the discount as its single-precision
/// value (batch 1b R4: 179 for 300 at 40 %, not 180). Computed exactly; saturated at `u32::MAX`.
// rule: BAT-FLE-002
pub(crate) fn surrender_price(
    state: &BattleState,
    ruleset: &BattleRuleset,
    side: BattleSide,
) -> Option<u32> {
    let params = surrender_terms(state, ruleset, side)?;
    let unit_cost = |creature| {
        ruleset.creature_info(creature).map_or(0, |info| {
            info.cost
                .iter()
                .filter(|(resource, _)| *resource == params.resource)
                .map(|&(_, amount)| u128::from(amount))
                .sum::<u128>()
        })
    };
    // At most 42 stacks of u32 creatures at u32 costs: below 2^70.
    let cost: u128 = (0u8..)
        .zip(state.stacks.iter())
        .filter(|(_, s)| s.side == side && s.is_alive() && !s.is_created() && !s.is_turret())
        .map(|(id, s)| {
            let own = s.count.saturating_sub(state.temporary(StackId(id)));
            u128::from(own) * unit_cost(s.creature)
        })
        .sum();
    // The share first, rounded down (the original's halving, 0x47506B to 0x475073).
    let share = cost * u128::from(params.cost_percent) / 100;
    let discount = state.heroes[side.index()].map_or(0, |h| h.surrender_discount_bp);
    // The share as it enters the product and what the discount keeps of it, over `scale`
    // (BAT-HER-001 checks discount <= 10 000).
    let (share, kept, scale) = if ruleset.quirks().is_enabled(SINGLE_PRECISION_RATES) {
        // Stored as an `f32` (exact below 2^24); a share past 2^64 saturates, as its price.
        let share = round_single(u64::try_from(share).unwrap_or(u64::MAX));
        let one = 1u128 << SINGLE_FRAC_BITS;
        let rate = single_precision(discount, FULL_BP).map_or(0, u128::from);
        (u128::from(share), one.saturating_sub(rate), one)
    } else {
        (
            share,
            u128::from(FULL_BP.saturating_sub(discount)),
            u128::from(FULL_BP),
        )
    };
    // A share below 2^80 (2^64 as an `f32`) times at most 2^40: no overflow.
    let price = share * kept / scale;
    Some(u32::try_from(price).unwrap_or(u32::MAX))
}
