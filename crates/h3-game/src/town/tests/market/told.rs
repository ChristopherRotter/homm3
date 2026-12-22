//! Tests of the Artifact Merchants told with the town screen's facts (MCL-Q315 (a); TWN-VEW-008,
//! TWN-MKT-004, -005): [`town_screen`]'s `merchants` on any turn are the merchants' part of the
//! market window the asking player's `TownCommand::Market` opens in its own turn, and none exactly
//! where that command is refused or its window has no such screen.

use h3_contracts::TownId;

use super::super::command::end_turn;
use super::super::learn::{T1_ENTRANCE, allied_setup};
use super::*;
use crate::{MerchantsView, town_screen};

/// The merchants `player`'s screen of `town` tells; asking changes nothing.
fn told(
    (rules, game): (&GameRuleset, &GameState),
    player: PlayerId,
    town: TownId,
) -> Option<MerchantsView> {
    let before = game.state_hash();
    let screen = town_screen(game, rules, player, town);
    assert_eq!(game.state_hash(), before);
    screen.and_then(|screen| screen.merchants)
}

/// The merchants' part of the window red's command opens at `town` now, on a copy.
fn decided(rules: &GameRuleset, game: &GameState, town: TownId) -> Option<MerchantsView> {
    let mut game = game.clone();
    run(rules, &mut game, RED, market(town)).ok()?;
    let seen = view(rules, &game);
    seen.offers
        .screens
        .contains(&MarketScreen::Buy)
        .then(|| MerchantsView {
            hero: seen.hero.unwrap(),
            stock: seen.offers.stock,
            artifacts: seen.offers.artifacts,
        })
}

// covers: TWN-VEW-008, TWN-MKT-002, TWN-MKT-004, TWN-MKT-005
#[test]
fn the_merchants_told_on_any_turn_are_the_decision_s_own() {
    let mut seen = [0; 2];
    let enter = town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    let sets: [&[u8]; 7] = [
        &[],
        &[MARKET_SLOT],
        &[MERCHANTS_SLOT],
        &[GUILD_SLOT],
        &[MARKET_SLOT, MERCHANTS_SLOT],
        &[MARKET_SLOT, GUILD_SLOT],
        &[MERCHANTS_SLOT, GUILD_SLOT],
    ];
    for profile in ["t:faithful", "t:visitor"] {
        let rules = rules_in(profile, vec![10, 15, 20, 25, 30]);
        // Red's hero: on T0's entrance, in its garrison, away, on T1's (an ally's, an enemy's).
        for (slots, place) in sets
            .iter()
            .flat_map(|s| (0..5).map(move |place| (*s, place)))
        {
            let mut setup = match place {
                0..=2 => setup(&rules, slots),
                _ => allied_setup(&rules, (slots, slots), place == 3, true),
            };
            if place == 2 {
                setup.heroes[0].pos = Pos::new(0, 0, 0);
            }
            // Artifacts to sell where it buys none (the tests' hero has room for one ring).
            let buys = matches!(place, 0 | 3);
            if !buys {
                setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
                    worn: h3_heroes::wearing(rules.core(), &[BOOK.into(), RING.into()]),
                    backpack: vec![CHARM.into()],
                });
            }
            let mut game = game(&rules, &setup);
            if place == 1 {
                run(&rules, &mut game, RED, enter.clone()).unwrap();
            }
            for bought in [false, true] {
                let now: Vec<_> = [T0, T1].map(|town| decided(&rules, &game, town)).into();
                for (town, expected) in [T0, T1].into_iter().zip(&now) {
                    assert_eq!(told((&rules, &game), RED, town), *expected);
                    seen[usize::from(expected.is_some())] += 1;
                }
                // On blue's turn the same: the day's end changes no stock.
                let mut later = game.clone();
                end_turn(&rules, &mut later, RED);
                let refused = run(&rules, &mut later, RED, market(T0));
                assert_eq!(refused, Err(GameCommandError::NotYourTurn(RED)));
                for (town, expected) in [T0, T1].into_iter().zip(&now) {
                    assert_eq!(told((&rules, &later), RED, town), *expected);
                }
                // An entry bought by red: told empty.
                let Some(at) = now
                    .iter()
                    .position(Option::is_some)
                    .filter(|_| buys && !bought)
                else {
                    break;
                };
                run(&rules, &mut game, RED, market([T0, T1][at])).unwrap();
                let buy = answer(MarketAnswer::Buy {
                    entry: 0,
                    pay: GOLD,
                });
                run(&rules, &mut game, RED, buy).unwrap();
                run(&rules, &mut game, RED, answer(MarketAnswer::Leave)).unwrap();
                let after = told((&rules, &game), RED, [T0, T1][at]).unwrap();
                assert_eq!((after.stock[0].artifact, after.artifacts.len()), (None, 1));
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}

// covers: TWN-VEW-008, TWN-MKT-004, GAM-TEM-001
#[test]
fn a_town_s_owner_is_told_no_merchants_for_its_ally_s_visitor() {
    // E10 decision 24: an ally's visitor is never the owner's window's hero; the visitor's player
    // is told them on the owner's turn too, a stranger nothing.
    let rules = rules();
    let mut setup = allied_setup(&rules, (&[], &[MERCHANTS_SLOT]), true, true);
    setup.heroes[0].pos = T1_ENTRANCE;
    let mut game = game(&rules, &setup);
    end_turn(&rules, &mut game, RED);
    let visitor = told((&rules, &game), RED, T1).unwrap();
    assert_eq!((visitor.hero, visitor.stock.len()), (RED_HERO, 7));
    assert_eq!(told((&rules, &game), BLUE, T1), None);
    assert_eq!(told((&rules, &game), BLUE, T0), None);
}
