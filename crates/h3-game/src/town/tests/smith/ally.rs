//! Tests of a war machine bought at an ally's visit (E10 T3c2, the adventure lane's, `cross-lane`;
//! E10's design note §7, decisions 23, 24; survey `E09-trades.md` §4.2): red on blue's team, red's
//! hero on the entrance of blue's T1 buys there at red's treasury (TWN-SMT-001); an ally's town
//! without red's visitor and an enemy's refuse it; an ally's visitor at an own town never buys.

use h3_adventure::Pos;

use super::super::command::BLUE;
use super::super::learn::{BLUE_HERO, ENTRANCE, allied_setup};
use super::*;

/// The game of red's T0 built by `own` and blue's T1 by `ally` ([`allied_setup`]), red's hero
/// wearing the cart when `cart`; red holds 10 000 gold and 5 wood, blue 3 gold.
fn allied(
    rules: &GameRuleset,
    (own, ally): (&[u8], &[u8]),
    (team, visiting): (bool, bool),
    cart: bool,
) -> GameState {
    let mut setup = allied_setup(rules, (own, ally), team, visiting);
    let worn: Vec<_> = if cart {
        vec![self::cart(rules).into()]
    } else {
        vec![]
    };
    setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
        worn: h3_heroes::wearing(rules.core(), &worn),
        backpack: vec![],
    });
    let mut game = game(rules, &setup);
    game.set_resource(RED, WOOD, 5);
    game.set_resource(BLUE, GOLD, 3);
    game
}

// covers: TWN-SMT-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_buys_at_the_ally_s_blacksmith_at_its_own_treasury() {
    let rules = rules();
    let smith = building(&rules, "smith");
    let mut game = allied(&rules, (&[], &[SMITH_SLOT]), (true, true), false);
    assert_eq!(listed(&rules, &game), [machine(T1, smith)]);
    let events = run(&rules, &mut game, RED, machine(T1, smith)).unwrap();
    assert_eq!(
        events,
        [
            GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: 1000,
            },
            GameEvent::ResourcePaid {
                player: RED,
                resource: WOOD,
                amount: 2,
            },
            GameEvent::HeroChanged {
                player: RED,
                hero: RED_HERO,
                change: HeroChange::AddArtifact(cart(&rules).into()),
            },
        ]
    );
    assert!(holds_cart(&rules, &game, RED_HERO));
    assert_eq!(game.treasury(RED).unwrap()[GOLD.index()], 9_000);
    assert_eq!(game.treasury(BLUE).unwrap()[GOLD.index()], 3);
    // Held now: neither listed nor bought again.
    assert!(listed(&rules, &game).is_empty());
    refused(
        &rules,
        &mut game,
        (RED, T1, smith),
        TownCommandError::HasWarMachine,
    );
}

// covers: TWN-SMT-001, GAM-TEM-001
#[test]
fn an_ally_s_town_sells_nothing_without_the_player_s_visitor_nor_an_enemy_s() {
    let rules = rules();
    let smith = building(&rules, "smith");
    for (team, visiting) in [(true, false), (false, true)] {
        let mut game = allied(&rules, (&[], &[SMITH_SLOT]), (team, visiting), false);
        assert!(listed(&rules, &game).is_empty());
        refused(
            &rules,
            &mut game,
            (RED, T1, smith),
            TownCommandError::NotOwner,
        );
    }
}

// covers: TWN-SMT-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_never_buys_at_an_own_town() {
    // `TWN-QUIRK-15`'s flag off: the garrison hero would buy without a visitor of red's; an
    // ally's visitor is none (decision 24).
    let rules = rules();
    let smith = building(&rules, "smith");
    let mut setup = allied_setup(&rules, (&[SMITH_SLOT], &[]), true, false);
    setup.heroes[0].pos = Pos::new(0, 0, 0);
    setup.heroes[1].pos = ENTRANCE;
    let mut game = game(&rules, &setup);
    game.set_resource(RED, WOOD, 5);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    assert!(listed(&rules, &game).is_empty());
    refused(
        &rules,
        &mut game,
        (RED, T0, smith),
        TownCommandError::NoVisitor,
    );
}
