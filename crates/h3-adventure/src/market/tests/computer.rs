//! Tests of the original computer's market (TWN-MKT-006, `TWN-QUIRK-38`; E09 T89b2, the town
//! epic's design note §165): its lot (T-45), its gain on a sale for the cost resource (T-47) and
//! its Artifact Merchants' price (T-46) against the readings of survey `E09-last-rules.md` §4.1
//! and T89b1's blind re-reads (`E09-log.md`): the 98 of the base pack's 420 cells, the 3 781
//! lots one gold short at n = 75 and 150, the 61.0 % of the price grid one unit less.

use proptest::prelude::prop_assert_eq;

use super::*;

const CRYSTAL: ResourceId = ResourceId::from_raw(4);

/// Every count's cells where the computer's lot is not the human's, by count 1 to 10 (survey
/// §4.1).
const WORSE_BY_COUNT: [usize; 10] = [0, 20, 0, 0, 16, 16, 8, 38, 0, 0];

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_the_computer_s_lot_is_worse_in_98_of_420_cells_and_never_better() {
    let market = original();
    let resources = || (0..7).map(resource);
    for count in 1..=10u8 {
        let mut worse = 0;
        for give in resources() {
            for take in resources() {
                let human = market.resource_lot(count, give, take);
                let computer = market.computer_lot(count, give, take);
                assert_eq!(
                    market.trader_lot(Trader::Computer, count, give, take),
                    computer
                );
                assert_eq!(market.trader_lot(Trader::Human, count, give, take), human);
                let (Some(h), Some(c)) = (human, computer) else {
                    assert!(give == take && human.is_none() && computer.is_none());
                    continue;
                };
                // Never better: at least as much given for each wanted.
                assert!(
                    u64::from(c.give) * u64::from(h.take) >= u64::from(h.give) * u64::from(c.take),
                    "{give:?} for {take:?} at {count}: {c:?} better than {h:?}"
                );
                assert!(c.give == 1 || c.take == 1);
                worse += usize::from(c != h);
            }
        }
        assert_eq!(worse, WORSE_BY_COUNT[usize::from(count) - 1], "at {count}");
    }
    // The readings' examples (T-45): a gem for 4 crystal at five (the human's 3), 14 wood for a
    // mercury at two (13), 174 gold for a gem and 87 for a wood at six (175, 88), 715 gold for a
    // wood at six (714); 1 429 gold for a gem at six and 75 for a gem at two as the human.
    assert_eq!(market.computer_lot(5, CRYSTAL, GEMS), lot(4, 1));
    assert_eq!(market.resource_lot(5, CRYSTAL, GEMS), lot(3, 1));
    assert_eq!(market.computer_lot(2, WOOD, MERCURY), lot(14, 1));
    assert_eq!(market.resource_lot(2, WOOD, MERCURY), lot(13, 1));
    assert_eq!(market.computer_lot(6, GEMS, GOLD), lot(1, 174));
    assert_eq!(market.resource_lot(6, GEMS, GOLD), lot(1, 175));
    assert_eq!(market.computer_lot(6, WOOD, GOLD), lot(1, 87));
    assert_eq!(market.computer_lot(6, GOLD, WOOD), lot(715, 1));
    assert_eq!(market.resource_lot(6, GOLD, WOOD), lot(714, 1));
    assert_eq!(market.computer_lot(6, GOLD, GEMS), lot(1429, 1));
    assert_eq!(market.computer_lot(2, GEMS, GOLD), lot(1, 75));
    // None outside the counts, for a resource for itself or one not valued.
    for (count, give, take) in [(0, GOLD, WOOD), (11, GOLD, WOOD), (1, GOLD, GOLD)] {
        assert_eq!(market.computer_lot(count, give, take), None);
    }
    assert_eq!(market.computer_lot(1, UNKNOWN, GOLD), None);
    assert_eq!(market.computer_lot(1, GOLD, UNKNOWN), None);
}

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_the_computer_s_sale_for_gold_is_one_short_at_75_and_150() {
    // T-47: trunc(g / fl64(1 / n)) at 53 bits, one short for 3 781 of the lots 1 to 20 000 at
    // n = 75 and at n = 150; every other n of the base pack loses nothing.
    for n in [75, 150] {
        let at = Lot { give: 1, take: n };
        let short = (1..=20_000)
            .filter(|&g| Trader::Computer.gain(at, g) != u64::from(g) * u64::from(n))
            .count();
        assert_eq!(short, 3781, "n = {n}");
        for g in 1..=20_000 {
            let whole = u64::from(g) * u64::from(n);
            let gain = Trader::Computer.gain(at, g);
            assert!(gain == whole || gain + 1 == whole, "{g} at {n}: {gain}");
            assert_eq!(Trader::Human.gain(at, g), whole);
        }
    }
    let gems = |g| Trader::Computer.gain(Lot { give: 1, take: 75 }, g);
    assert_eq!((gems(1), gems(3), gems(6), gems(100)), (75, 224, 449, 7499));
    for n in [25, 37, 50, 62, 87, 100, 112, 125, 174, 200, 224, 250] {
        let at = Lot { give: 1, take: n };
        assert!((1..=20_000).all(|g| Trader::Computer.gain(at, g) == u64::from(g) * u64::from(n)));
    }
    // A lot of more than one given, one for one and no lot gain whole lots.
    assert_eq!(Trader::Computer.gain(Lot { give: 4, take: 1 }, 7), 7);
    assert_eq!(Trader::Computer.gain(Lot { give: 1, take: 1 }, 7), 7);
    assert_eq!(Trader::Computer.gain(Lot { give: 1, take: 75 }, 0), 0);
    assert_eq!(
        Trader::Computer.gain(Lot { give: 1, take: 2 }, u32::MAX),
        2 * u64::from(u32::MAX)
    );
}

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_the_computer_s_price_is_the_human_s_or_one_less() {
    // T-46 over the grid: costs 50 to 20 000 by 50, the ten counts, the seven resources; never
    // more than the human's, one unit less in 17 089 of 28 000 cells (61.0 %).
    let market = original();
    let mut less = 0;
    for cost in (50..=20_000).step_by(50) {
        for count in 1..=10u8 {
            for pay in (0..7).map(resource) {
                let human = market.artifact_price(count, cost, pay).unwrap_or(0);
                let computer = market
                    .computer_artifact_price(count, cost, pay)
                    .unwrap_or(0);
                assert_eq!(
                    market.trader_artifact_price(Trader::Computer, count, cost, pay),
                    market.computer_artifact_price(count, cost, pay)
                );
                assert_eq!(
                    market.trader_artifact_price(Trader::Human, count, cost, pay),
                    market.artifact_price(count, cost, pay)
                );
                assert!(
                    computer <= human && human - computer <= 1,
                    "{cost} at {count}"
                );
                less += usize::from(computer < human);
            }
        }
    }
    assert_eq!(less, 17_089);
    // One Marketplace: 5 × cost − 1 gold (the binary32 0.2 lies above 0.2).
    assert_eq!(market.computer_artifact_price(1, 1000, GOLD), Some(4999));
    assert_eq!(market.artifact_price(1, 1000, GOLD), Some(5000));
    // The Black Market's row 5: 2 499 gold, 19 wood, 9 gems for a cost of 1 000 (the human's
    // 2 500, 20, 10).
    let row5 = |pay| market.computer_artifact_price(5, 1000, pay);
    assert_eq!(
        (row5(GOLD), row5(WOOD), row5(GEMS)),
        (Some(2499), Some(19), Some(9))
    );
    // A rare's price is 0 once p < 250 (T-48, none: the human's is 1 gem for a cost of 50 at one
    // Marketplace), and none for no cost, a count outside the rows or a resource not valued.
    assert_eq!(market.artifact_price(1, 50, GEMS), Some(1));
    assert_eq!(market.computer_artifact_price(1, 50, GEMS), None);
    assert_eq!(market.computer_artifact_price(1, 50, GOLD), Some(249));
    assert_eq!(market.computer_artifact_price(1, 0, GOLD), None);
    assert_eq!(market.computer_artifact_price(0, 1000, GOLD), None);
    assert_eq!(market.computer_artifact_price(11, 1000, GOLD), None);
    assert_eq!(market.computer_artifact_price(1, 1000, UNKNOWN), None);
    assert_eq!(market.computer_artifact_price(1, u32::MAX, GOLD), None);
}

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_the_computer_s_cheapest_lot_is_its_lots_own() {
    // E09 T58a2's tables for the computer's lots: the least given over the wanted at each count,
    // the most of those over the counts; never below the human's.
    let market = original();
    let resources = || (0..7).map(resource);
    for give in resources() {
        let mut most = 0;
        for count in 1..=market.counts() {
            let least = resources()
                .filter_map(|take| market.computer_lot(count, give, take))
                .map(|lot| lot.give.max(1))
                .min();
            assert_eq!(
                market.trader_cheapest_lot(Trader::Computer, count, give),
                least
            );
            assert!(least >= market.cheapest_lot(count, give));
            most = most.max(least.unwrap());
        }
        let worst = market.trader_cheapest_at_every_count(Trader::Computer, give);
        assert_eq!(worst, Some(most));
        assert!(worst >= market.cheapest_at_every_count(give));
    }
    assert_eq!(
        market.trader_cheapest_lot(Trader::Human, 1, GOLD),
        Some(2500)
    );
    assert_eq!(market.trader_cheapest_lot(Trader::Computer, 0, GOLD), None);
    assert_eq!(
        market.trader_cheapest_lot(Trader::Computer, 1, UNKNOWN),
        None
    );
    assert_eq!(
        market.trader_cheapest_at_every_count(Trader::Computer, UNKNOWN),
        None
    );
}

// covers: TWN-MKT-006, ADV-MKT-008
#[test]
fn every_lot_of_a_count_is_its_traders_table_in_the_cores_order() {
    // E09 T89b2: the view's trades read from the count's row once, each pair as `trader_lot`.
    let market = original();
    for trader in [Trader::Human, Trader::Computer] {
        for count in 1..=10u8 {
            let listed: Vec<_> = market.trader_lots(trader, count).collect();
            let pairs = (0..7).flat_map(|give| (0..7).map(move |take| (give, take)));
            let expected: Vec<_> = pairs
                .map(|(give, take)| (resource(give), resource(take)))
                .filter_map(|(give, take)| {
                    let lot = market.trader_lot(trader, count, give, take)?;
                    Some((give, take, lot))
                })
                .collect();
            assert_eq!(listed, expected);
            assert_eq!(listed.len(), 42);
        }
        assert_eq!(market.trader_lots(trader, 0).count(), 0);
        assert_eq!(market.trader_lots(trader, 11).count(), 0);
    }
}

proptest! {
    // covers: TWN-MKT-006
    #[test]
    fn the_computer_s_lot_is_never_better_than_the_human_s(
        values in proptest::collection::vec(1u16..=1000, 2..=8),
        factor in 1u16..=100,
        given in 0usize..8,
        wanted in 0usize..8,
        lots in 0u32..=1_000_000,
    ) {
        let width = values.len();
        let market =
            MarketParams::new(resource(0), values.clone(), values, &[[factor, factor, factor]])
                .unwrap();
        let (given, wanted) = (resource(given % width), resource(wanted % width));
        let human = market.resource_lot(1, given, wanted);
        let computer = market.computer_lot(1, given, wanted);
        prop_assert_eq!(human.is_some(), computer.is_some());
        if let (Some(h), Some(c)) = (human, computer) {
            prop_assert!(c.give >= 1 && c.take >= 1 && (c.give == 1 || c.take == 1));
            prop_assert!(
                u64::from(c.give) * u64::from(h.take) >= u64::from(h.give) * u64::from(c.take)
            );
            // The gain is whole lots or one short.
            let whole = u64::from(lots) * u64::from(c.take);
            let gain = Trader::Computer.gain(c, lots);
            prop_assert!(gain == whole || gain + 1 == whole);
        }
    }
}
