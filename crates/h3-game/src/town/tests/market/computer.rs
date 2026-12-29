//! Tests of the original computer's market at a town (E09 T89b2, the town epic's design note
//! §165; TWN-MKT-006, `TWN-QUIRK-38`): a player whose setup is not human trades at the original
//! computer's own lot, gains one short on some sales for the cost resource (T-47) and buys at the
//! merchants for its own price, while AI-QUIRK-1's flag is on (`t:slips`); a human, or every
//! player with the flag off (`t:faithful`, the test pack's profile with no flag), at the human's.
//! One row of factors, the fifth's resources' (0.30: a wood for 834 gold, the human's 833; a wood
//! sold for 75 gold) and the first's artifacts' (0.20: an artifact of 2 000 for 9 999 gold, the
//! human's 10 000).

use super::*;
use crate::town::market::trader;
use crate::{Defeat, DefeatReason, project};
use h3_adventure::Trader;

/// The rules under `profile` with one row of factors (resources 0.30, artifacts 0.20).
fn one_row(profile: &str) -> GameRuleset {
    rules_in(profile, vec![30])
}

/// The game of both towns built by `slots`, red's hero on T0's entrance (`visitor`) or off it,
/// red `human` or not, with 10 000 gold and 10 wood.
fn played(rules: &GameRuleset, slots: &[u8], (visitor, human): (bool, bool)) -> GameState {
    let mut setup = setup(rules, slots);
    if !visitor {
        setup.heroes[0].pos = Pos::new(0, 0, 0);
    }
    setup.players[0].human = human;
    let mut game = game(rules, &setup);
    game.set_resource(RED, WOOD, 10);
    game
}

const fn trade(give: ResourceId, take: ResourceId, lots: u32) -> GameCommand {
    answer(MarketAnswer::Trade { give, take, lots })
}

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_a_computer_trades_at_its_own_lot_and_gain_with_the_flag_on() {
    // (profile, red human, red the computer): the flag on with red not human, the human's
    // seat, the flag off with red not human.
    for (profile, human, computer) in [
        ("t:slips", false, true),
        ("t:slips", true, false),
        ("t:faithful", false, false),
    ] {
        let rules = one_row(profile);
        let mut game = played(&rules, &[MARKET_SLOT], (true, human));
        let expected = if computer {
            Trader::Computer
        } else {
            Trader::Human
        };
        assert_eq!(trader(&game, &rules, RED), expected, "{profile} {human}");
        run(&rules, &mut game, RED, market(T0)).unwrap();
        // The view's lots: a wood for 834 gold (the human's 833); a wood sold for 75 gold.
        let wood = if computer { 834 } else { 833 };
        let lots: Vec<_> = (view(&rules, &game).offers.trades.iter())
            .map(|offer| (offer.give, offer.take, offer.lot.give, offer.lot.take))
            .collect();
        assert_eq!(lots, [(GOLD, WOOD, wood, 1), (WOOD, GOLD, 1, 75)]);
        let bought = run(&rules, &mut game, RED, trade(GOLD, WOOD, 2)).unwrap();
        assert_eq!(
            bought,
            [
                GameEvent::ResourcePaid {
                    player: RED,
                    resource: GOLD,
                    amount: 2 * wood,
                },
                GameEvent::ResourceGained {
                    player: RED,
                    resource: WOOD,
                    amount: 2,
                },
            ]
        );
        // T-47: three wood sold for 224 gold by the computer (trunc(3 / fl64(1/75))), 225 else;
        // one for 75 by both.
        let gold = held(&game, GOLD);
        run(&rules, &mut game, RED, trade(WOOD, GOLD, 3)).unwrap();
        let three = if computer { 224 } else { 225 };
        assert_eq!(held(&game, GOLD), gold + three);
        run(&rules, &mut game, RED, trade(WOOD, GOLD, 1)).unwrap();
        assert_eq!(held(&game, GOLD), gold + three + 75);
        // The refusals as before: more lots than the treasury pays.
        let most = held(&game, GOLD) / wood;
        let error = Err(GameCommandError::Market(MarketError::Amount(most + 1)));
        assert_eq!(
            run(&rules, &mut game, RED, trade(GOLD, WOOD, most + 1)),
            error
        );
    }
}

// covers: TWN-MKT-006
#[test]
fn twn_mkt_006_a_computer_buys_at_the_merchants_for_its_own_price() {
    // One Marketplace's artifacts' factor 0.20: 5 × 2 000 − 1 gold for the computer (the binary32
    // 0.2 lies above 0.2), the human's 10 000; in the view and the purchase alike.
    for (human, price) in [(false, 9_999), (true, 10_000)] {
        let rules = one_row("t:slips");
        let mut game = played(&rules, &[MERCHANTS_SLOT], (true, human));
        let stock = game.adventure().merchants_stock().to_vec();
        run(&rules, &mut game, RED, market(T0)).unwrap();
        let seen = view(&rules, &game);
        assert!(seen.offers.stock[0].prices.contains(&(GOLD, price)));
        let buy = answer(MarketAnswer::Buy {
            entry: 0,
            pay: GOLD,
        });
        let legal = crate::legal_commands(&game, &rules, crate::Actor::Player(RED));
        assert!(legal.contains(&buy));
        let bought = run(&rules, &mut game, RED, buy).unwrap();
        assert_eq!(
            bought,
            [
                GameEvent::ResourcePaid {
                    player: RED,
                    resource: GOLD,
                    amount: price,
                },
                GameEvent::HeroChanged {
                    player: RED,
                    hero: RED_HERO,
                    change: HeroChange::AddArtifact(stock[0].unwrap().into()),
                },
            ]
        );
        assert_eq!(held(&game, GOLD), 10_000 - price);
    }
}

// covers: TWN-MKT-006, TWN-MKT-002
#[test]
fn twn_mkt_006_the_listing_reads_the_computer_s_lot() {
    // A Marketplace without a hero and a treasury of 833 gold, no wood: a lot of the human's,
    // not of the computer's (834). Listed for a human red, not for the computer; inside the
    // window the computer's answers list no trade.
    for (human, listed) in [(true, true), (false, false)] {
        let rules = one_row("t:slips");
        let mut game = played(&rules, &[MARKET_SLOT], (false, human));
        game.set_resource(RED, GOLD, 833);
        game.set_resource(RED, WOOD, 0);
        let window = TownCommand::Market { town: T0 };
        assert_eq!(listed_at(&rules, &game, T0).contains(&window), listed);
        run(&rules, &mut game, RED, market(T0)).unwrap();
        let legal = crate::legal_commands(&game, &rules, crate::Actor::Player(RED));
        assert_eq!(legal.contains(&trade(GOLD, WOOD, 1)), listed);
        let refused = run(&rules, &mut game, RED, trade(GOLD, WOOD, 1));
        let error = Err(GameCommandError::Market(MarketError::Amount(1)));
        assert_eq!(refused.is_ok(), listed);
        if !listed {
            assert_eq!(refused, error);
        }
    }
}

// covers: ADV-MKT-009
#[test]
fn a_computer_asks_a_human_ally_for_a_resource_and_tells_it_alone() {
    let rules = one_row("t:faithful");
    let ask = |resource, to| answer(MarketAnswer::Ask { resource, to });
    let refused = |error| Err(GameCommandError::Market(error));
    // Red the computer, blue its human ally; then red human, blue a computer, blue no ally.
    let game_of = |red: bool, blue: bool, team: u8| {
        let mut setup = setup(&rules, &[MARKET_SLOT]);
        setup.players[0].human = red;
        setup.players[1].human = blue;
        setup.players[1].team = team;
        let mut game = game(&rules, &setup);
        run(&rules, &mut game, RED, market(T0)).unwrap();
        game
    };
    let mut game = game_of(false, true, 0);
    let before = game.clone();
    let events = run(&rules, &mut game, RED, ask(WOOD, BLUE)).unwrap();
    let asked = GameEvent::ResourceAsked {
        player: BLUE,
        from: RED,
        resource: WOOD,
    };
    assert_eq!(events, [asked]);
    assert_eq!(game, before, "nothing moved");
    assert_eq!(project(&asked, Viewer::Player(BLUE)), Some(asked));
    assert_eq!(project(&asked, Viewer::Player(RED)), None);
    for to in [RED, PlayerId::new(5)] {
        let wrong = run(&rules, &mut game, RED, ask(WOOD, to));
        assert_eq!(wrong, refused(MarketError::Recipient), "{to:?}");
    }
    let nothing = ResourceId::from_raw(u16::MAX);
    let wrong = run(&rules, &mut game, RED, ask(nothing, BLUE));
    assert_eq!(wrong, refused(MarketError::NoPrice));
    // An ally out of the game is asked no more (GAM-END-003).
    let defeat = Defeat {
        day: 1,
        why: DefeatReason::NoHeroNoTown,
    };
    game.set_defeated(BLUE, Some(defeat));
    let before = game.clone();
    let wrong = run(&rules, &mut game, RED, ask(WOOD, BLUE));
    assert_eq!(wrong, refused(MarketError::Recipient));
    assert_eq!(game, before);
    for (red, blue, team) in [(true, true, 0), (false, false, 0), (false, true, 1)] {
        let mut game = game_of(red, blue, team);
        let before = game.clone();
        let wrong = run(&rules, &mut game, RED, ask(WOOD, BLUE));
        assert_eq!(
            wrong,
            refused(MarketError::Recipient),
            "{red} {blue} {team}"
        );
        assert_eq!(game, before);
    }
}
