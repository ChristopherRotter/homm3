//! Tests of the trades (E31 T3a) on the town fixtures with a market (`market_rules`): the gog
//! costs 10 gold and 3 wood, T0's record has a Marketplace (map slot 14; 1 000 gold and 1 wood),
//! the market values gold 1 and wood 250 at the base pack's rates (one Marketplace: 0.1, the f32
//! 0.100000001490116…; the engine's lots 2 500 gold for a wood, a wood for 25 gold). Resource 0,
//! the original's wood the Marketplaces' tests read, is the fixture's gold. The record keeps no
//! reserve and means of 100 000 gold, so a surplus is the stock beyond the purchase and 20. Every
//! number is worked by hand from the reading (the doubles' products are exact enough that their
//! truncation is plain: 19 680 × 0.100000001490116 = 1 968.0000293).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{MarketParamsDef, SearchFog};
use h3_towns::{BuildingDef, BuildingRoles};

use super::*;
use crate::computer::errand::{Errand, Routine};
use crate::computer::start::Record;
use crate::computer::towns::tests::{built, game, rules_edited};
use crate::tests::key;
use crate::{Actor, GameCommand, GameEvent, GameSetup, apply};

pub(in crate::computer) const RED: PlayerId = PlayerId::new(0);
pub(in crate::computer) const T0: TownId = TownId::new(0);
const T1: TownId = TownId::new(1);
pub(in crate::computer) const GOLD: ResourceId = ResourceId::from_raw(0);
pub(in crate::computer) const TIMBER: ResourceId = ResourceId::from_raw(1);

/// The town fixtures' rules (the gog's AI value `gog`) with the gog at 10 gold and 3 wood, T0's
/// Marketplace, the market's parameters and armies of the original's seven slots; with `shooter`
/// the gog shoots.
pub(in crate::computer) fn market_rules_with(gog: u32, shooter: bool) -> GameRuleset {
    let edit = |core: &mut h3_content::ContentPack, towns: &mut h3_towns::TownPack| {
        let gog = &mut core.creatures[1].info;
        gog.cost = vec![(key("t:gold"), 10), (key("t:wood"), 3)];
        if shooter {
            gog.flags.push("shooter".into());
        }
        towns.towns[0].buildings.push(BuildingDef {
            key: "marketplace".into(),
            name: "Marketplace".into(),
            slot: Some(14),
            original_id: None,
            supersedes: vec![],
            forbidden_with: None,
            auto_with: vec![],
            requires: vec![],
            cost: vec![(key("t:gold"), 1000), (key("t:wood"), 1)],
            roles: BuildingRoles {
                marketplace: true,
                ..BuildingRoles::default()
            },
            war_machine: None,
        });
    };
    rules_edited((gog, 4), edit, |part| {
        let params = part.params.as_mut().unwrap();
        params.army_slots = core::num::NonZeroU8::new(7).unwrap();
        params.market = Some(MarketParamsDef {
            cost: key("t:gold"),
            values: vec![(key("t:gold"), 1), (key("t:wood"), 250)],
            artifact_values: vec![(key("t:gold"), 1), (key("t:wood"), 125)],
            resources: vec![10, 15, 20, 25, 30, 35, 40, 45, 50, 50],
            artifacts: vec![10; 10],
            creatures: vec![10; 10],
        });
    })
}

/// [`market_rules_with`] the gog at 40, not shooting.
pub(in crate::computer) fn market_rules() -> GameRuleset {
    market_rules_with(40, false)
}

/// The fixture's game on `rules`, red given `gold` and `wood`, T0's Marketplace built when
/// `market`, `edit` made to the setup.
pub(in crate::computer) fn market_game(
    rules: &GameRuleset,
    (gold, wood): (u32, u32),
    market: bool,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut state = game(rules, gold, |setup| {
        if market {
            setup.towns[0].buildings = built(&[0, 1, 2, 14, 22, 30, 31]);
        }
        edit(setup);
    });
    let mut events: Vec<GameEvent> = Vec::new();
    state.gain(RED, &[(TIMBER, wood)], &mut events);
    state
}

/// A record with no reserve and means of 100 000 gold.
pub(in crate::computer) fn rich() -> Record {
    Record {
        reserve: vec![0, 0],
        means: vec![100_000, 0],
        demand: vec![0, 0],
        markets: 1,
        ..Record::default()
    }
}

/// `command` of red, which must apply.
pub(in crate::computer) fn run(state: &mut GameState, rules: &GameRuleset, command: GameCommand) {
    let mut events: Vec<GameEvent> = Vec::new();
    apply(
        state,
        rules,
        Actor::Player(RED),
        command.clone(),
        &mut events,
    )
    .unwrap_or_else(|e| panic!("{command:?}: {e:?}"));
}

/// `errand` resumed on `state` to its end with `record`, each command applied: the commands.
pub(in crate::computer) fn drive(
    state: &mut GameState,
    rules: &GameRuleset,
    record: &mut Record,
    mut errand: Errand,
) -> Vec<GameCommand> {
    let mut commands = Vec::new();
    loop {
        let mut ctx = Ctx {
            state,
            rules,
            player: RED,
            record: &mut *record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let Some(command) = errand.resume(&mut ctx) else {
            return commands;
        };
        run(state, rules, command.clone());
        commands.push(command);
        assert!(commands.len() < 40, "{commands:?}");
    }
}

/// The payment of `count` at `cost` on `state` with `record`, driven to its end: the commands.
fn pay(
    state: &mut GameState,
    rules: &GameRuleset,
    record: &mut Record,
    (cost, count): (&[i32], i32),
) -> Option<Vec<GameCommand>> {
    let ctx = Ctx {
        state,
        rules,
        player: RED,
        record: &mut *record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let payment = Payment::start(&ctx, cost.to_vec(), count)?;
    Some(drive(
        state,
        rules,
        record,
        Errand::of(Routine::Payment(payment)),
    ))
}

/// The fixture's Marketplace.
fn market(state: &GameState, rules: &GameRuleset) -> BuildingId {
    start::marketplace(rules.towns(), state.towns().get(T0).unwrap()).unwrap()
}

// covers: CPU-TRD-001
#[test]
fn a_balance_keeps_the_shortages_and_the_surplus_beyond_the_reserve() {
    let record = Record {
        reserve: vec![30, 0, 50],
        means: vec![5_000, 10, 100],
        demand: vec![0, 0, 40],
        ..Record::default()
    };
    // Four at 100 gold, 3 wood and nothing else from 1 000 gold and 2 wood: 570 gold spare (30
    // kept), 10 wood short from the first (2 / 3 + 1), the third resource nothing (20 kept is 50).
    let four = (&[100, 3, 0][..], 4);
    assert_eq!(
        balance(&[1_000, 2, 0], &record, four),
        Some((vec![570, -10, 0], vec![1, 4]))
    );
    // A second shortage from the first too counts once; the surplus at most the means less the
    // demand.
    let capped = Record {
        means: vec![200, 10, 100],
        ..record.clone()
    };
    assert_eq!(
        balance(&[1_000, 2, 0], &capped, (&[100, 3, 1], 4)),
        Some((vec![200, -10, -4], vec![1, 4]))
    );
    // Nothing short, or no surplus (all kept, or none beyond the means): none. A stock below 0
    // without a cost is no shortage.
    assert_eq!(balance(&[1_000, 2, 0], &record, (&[100, 0, 0], 4)), None);
    assert_eq!(balance(&[420, 2, 0], &record, four), None);
    let spent = Record {
        demand: vec![5_000, 0, 0],
        ..record.clone()
    };
    assert_eq!(balance(&[1_000, 2, 0], &spent, four), None);
    assert_eq!(
        balance(&[1_000, 2, -5], &record, (&[100, 3, 0], 4)),
        Some((vec![570, -10, 0], vec![1, 4]))
    );
}

// covers: CPU-TRD-002
#[test]
fn the_trades_pay_the_counts_whose_shortage_the_surplus_is_worth() {
    let rules = market_rules();
    let state = market_game(&rules, (0, 0), true, |_| {});
    let who = (&state, &rules, RED, &[][..]);
    let cost = [10, 3];
    let stock = [0, 2];
    // 57 000 gold spare is worth trunc(5 700.0000849) = 5 700; 40 gogs are short 118 wood, worth
    // 29 500, the first 1 wood (250), the slope 750: (5 700 − 250) / 750 = 7 more, 8 gogs; their
    // wood short is 22.
    let mut b = [57_000, -118];
    assert!(affordable(who, (&cost, &stock), &mut b, &[1, 40]));
    assert_eq!(b, [57_000, -22]);
    // All of them (4: 2 500), the balance as it is; none (2 000 spare: 200 below 250).
    let mut b = [57_000, -10];
    assert!(affordable(who, (&cost, &stock), &mut b, &[1, 4]));
    assert_eq!(b, [57_000, -10]);
    let mut b = [2_000, -10];
    assert!(!affordable(who, (&cost, &stock), &mut b, &[1, 4]));
    // Two counts one apart: the first (500 pays 250, not 1 000), the wood short 1.
    let mut b = [5_000, -4];
    assert!(affordable(who, (&cost, &stock), &mut b, &[1, 2]));
    assert_eq!(b, [5_000, -1]);
    // Without a Marketplace one the hall offers counts while the gold (the original's wood) is
    // not short and has an income; else none, and nothing pays.
    let bare = market_game(&rules, (0, 0), false, |_| {});
    assert!(income(&bare, &rules, RED)[0] > 0);
    let who = (&bare, &rules, RED, &[][..]);
    let mut b = [57_000, -10];
    assert!(affordable(who, (&cost, &stock), &mut b, &[1, 4]));
    let mut b = [-1, 57_000];
    assert!(!affordable(who, (&[1, 0], &[0, 57_000]), &mut b, &[1]));
    // Two shortages from different counts, no surplus: the gold is short only from the third
    // gog, so the first count's worth is the wood's alone; nothing pays.
    let who = (&state, &rules, RED, &[][..]);
    let mut b = [-25, -13];
    assert!(!affordable(who, (&cost, &[25, 2]), &mut b, &[1, 3, 5]));
}

// covers: CPU-TRD-003
#[test]
fn a_marketplace_is_bought_in_the_first_town_offering_it_while_the_treasury_pays() {
    let rules = market_rules();
    let both = |s: &mut GameSetup| s.map.objects[1].owner = Some(RED);
    let mut state = market_game(&rules, (2_000, 2), false, both);
    let market = market(&state, &rules);
    assert_eq!(
        marketplace_to_buy((&state, &rules, RED, &[][..]), 0),
        Some((0, T0, market))
    );
    assert_eq!(
        marketplace_to_buy((&state, &rules, RED, &[][..]), 1),
        Some((1, T1, market))
    );
    // T0's mark kept by the policy (CPU-TWN-011): T1 is the first offering it.
    assert_eq!(
        marketplace_to_buy((&state, &rules, RED, &[T0][..]), 0),
        Some((1, T1, market))
    );
    // Built in T0: T1 next.
    run(&mut state, &rules, Step::Build(T0, market).command());
    assert_eq!(
        marketplace_to_buy((&state, &rules, RED, &[][..]), 0),
        Some((1, T1, market))
    );
    // The first it cannot pay stops the search.
    let poor = market_game(&rules, (999, 2), false, both);
    assert_eq!(marketplace_to_buy((&poor, &rules, RED, &[][..]), 0), None);
}

// covers: CPU-TRD-004
#[test]
fn the_trades_cover_each_shortage_from_each_surplus_in_order() {
    let rules = market_rules();
    let market = rules.adventure().params().market();
    let lot = |give, take| {
        let lot = market.unwrap().resource_lot(1, give, take).unwrap();
        (lot.give, lot.take)
    };
    assert_eq!(
        (lot(GOLD, TIMBER), lot(TIMBER, GOLD)),
        ((2_500, 1), (1, 25))
    );
    // Gold for wood: 3 short, 5 000 pays 2 lots.
    let mut b = [5_000, -3];
    assert_eq!(trades(market, HUMAN_AT_1, &mut b), [(GOLD, TIMBER, 2)]);
    assert_eq!(b, [0, -1]);
    // Wood for gold: 2 lots cover 30 gold short (its balance held at 0); the wood spent, the
    // search ends.
    let mut b = [-30, 2];
    assert_eq!(trades(market, HUMAN_AT_1, &mut b), [(TIMBER, GOLD, 2)]);
    assert_eq!(b, [0, 0]);
    // Too little for a lot, or no market: no trade.
    let mut b = [100, -1];
    assert!(trades(market, HUMAN_AT_1, &mut b).is_empty());
    assert_eq!(b, [100, -1]);
    assert!(trades(None, HUMAN_AT_1, &mut [5_000, -3]).is_empty());
}

/// One Marketplace, the human's lots.
const HUMAN_AT_1: (u8, Trader) = (1, Trader::Human);

// covers: CPU-TRD-004
#[test]
fn the_computer_s_trades_are_at_its_own_lot_and_gain() {
    // E09 T89b2 (TWN-MKT-006, `TWN-QUIRK-38`): at five Marketplaces (0.30) the computer gives
    // 834 gold for a wood (the human's 833) and sells a wood for 75 gold, three surplus wood
    // selling two (T-47: trunc(trunc(3 / f) × f) with f = fl64(1/75)), three lots gaining 224.
    let rules = market_rules();
    let market = rules.adventure().params().market();
    let (human, computer) = ((5, Trader::Human), (5, Trader::Computer));
    let mut b = [1_668, -2];
    assert_eq!(trades(market, computer, &mut b), [(GOLD, TIMBER, 2)]);
    assert_eq!(b, [0, 0]);
    let mut b = [1_668, -2];
    assert_eq!(trades(market, human, &mut b), [(GOLD, TIMBER, 2)]);
    assert_eq!(b, [2, 0]);
    let mut b = [-300, 3];
    assert_eq!(trades(market, computer, &mut b), [(TIMBER, GOLD, 2)]);
    assert_eq!(b, [-150, 1]);
    let mut b = [-300, 3];
    assert_eq!(trades(market, human, &mut b), [(TIMBER, GOLD, 3)]);
    assert_eq!(b, [-75, 0]);
    let mut b = [-225, 6];
    assert_eq!(trades(market, computer, &mut b), [(TIMBER, GOLD, 3)]);
    assert_eq!(b, [-1, 3]);
    let mut b = [-225, 6];
    assert_eq!(trades(market, human, &mut b), [(TIMBER, GOLD, 3)]);
    assert_eq!(b, [0, 3]);
    // A surplus of one sells one; no market, no trade.
    let mut b = [-75, 1];
    assert_eq!(trades(market, computer, &mut b), [(TIMBER, GOLD, 1)]);
    assert_eq!(b, [0, 0]);
    assert!(trades(None, computer, &mut [-75, 1]).is_empty());
}

// covers: CPU-TRD-005
#[test]
fn a_payment_trades_at_the_marketplace_then_weighs_its_resources_again() {
    let rules = market_rules();
    // 3 gogs from 20 000 gold: 19 680 spare (worth 1 968), 9 wood short; 2 gogs paid (6 wood,
    // 1 500): 6 lots of 2 500 gold.
    let mut state = market_game(&rules, (20_000, 0), true, |_| {});
    let mut record = rich();
    let commands = pay(&mut state, &rules, &mut record, (&[100, 3], 3)).unwrap();
    let steps = [Step::Market(T0), Step::Trade(GOLD, TIMBER, 6), Step::Leave];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(state.treasury(RED), Some(&[5_000, 6][..]));
    let fresh = start::weights(&state, &rules, RED);
    assert_eq!(
        (&record.means, &record.demand, record.markets, record.mean),
        (&fresh.means, &fresh.demand, fresh.markets, fresh.mean)
    );
    assert_eq!(record.reserve, [0, 0]);
    // Nothing short: no payment.
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    assert_eq!(Payment::start(&ctx, vec![1, 0], 1), None);
}

// covers: CPU-TRD-003, CPU-TRD-005
#[test]
fn a_payment_buys_a_marketplace_first_and_weighs_the_purchase_again() {
    let rules = market_rules();
    let build = |state: &GameState| Step::Build(T0, market(state, &rules)).command();
    // A gog from 10 000 gold and 1 wood: 9 880 spare (988) pays its 2 wood short (500); the
    // Marketplace (1 000 gold, 1 wood), then 8 880 spare (888) pays 3 wood (750): 3 lots.
    let mut state = market_game(&rules, (10_000, 1), false, |_| {});
    let mut record = rich();
    let commands = pay(&mut state, &rules, &mut record, (&[100, 3], 1)).unwrap();
    let trades = [Step::Market(T0), Step::Trade(GOLD, TIMBER, 3), Step::Leave];
    let mut expected = vec![build(&state)];
    expected.extend(trades.map(Step::command));
    assert_eq!(commands, expected);
    assert_eq!(state.treasury(RED), Some(&[1_500, 3][..]));
    // From 6 000 gold: 4 880 spare after the Marketplace (488) no longer pays 3 wood: no trade,
    // the weights as they were.
    let mut state = market_game(&rules, (6_000, 1), false, |_| {});
    let mut record = rich();
    let commands = pay(&mut state, &rules, &mut record, (&[100, 3], 1)).unwrap();
    assert_eq!(commands, [build(&state)]);
    assert_eq!(record, rich());
    // Without the wood the Marketplace costs it is not bought, and with none ever built no trade.
    let mut state = market_game(&rules, (10_000, 0), false, |_| {});
    let mut record = rich();
    let commands = pay(&mut state, &rules, &mut record, (&[100, 3], 1)).unwrap();
    assert!(commands.is_empty());
    assert_eq!(record, rich());
}
