//! Tests of a boat built at an ally's visit (E10 T3c2, the adventure lane's, `cross-lane`; E10's
//! design note §7, decisions 23, 24; survey `E09-trades.md` §5.4: no owner test, the viewing
//! player builds and pays): red on blue's team, red's hero on the entrance of blue's T1 builds a
//! boat on T1's spot, red's, at red's treasury (TWN-SHY-001); an ally's town without red's visitor
//! and an enemy's refuse it.

use h3_towns::TownCommandError;

use super::super::learn::allied_setup;
use super::*;

/// The game of [`allied_setup`] with T1 built with a Shipyard and the sea on (2, 2) and (3, 2),
/// blue's hero on (0, 3); red holds 10 000 gold, blue 3.
fn allied(rules: &GameRuleset, team: bool, visiting: bool) -> GameState {
    let mut setup = allied_setup(rules, (&[], &[SHIPYARD_SLOT]), team, visiting);
    for (x, y) in [(2, 2), (3, 2)] {
        setup.map.tiles[y * 4 + x].terrain = TerrainId::from_raw(2);
    }
    setup.heroes[1].pos = Pos::new(0, 3, 0);
    let mut game = game(rules, &setup);
    game.set_resource(BLUE, GOLD, 3);
    game
}

fn listed_at(rules: &GameRuleset, game: &GameState, town: TownId) -> bool {
    crate::legal_commands(game, rules, Actor::Player(RED)).contains(&boat(town))
}

// covers: TWN-SHY-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_s_player_builds_owns_and_pays_a_boat_at_the_ally_s_spot() {
    let rules = towns_rules();
    let mut game = allied(&rules, true, true);
    let spot = game.adventure().free_town_boat_spot(T1).unwrap();
    assert!(listed_at(&rules, &game, T1));
    let events = run(&rules, &mut game, RED, boat(T1)).unwrap();
    assert_eq!(
        kinds(&events),
        [
            Ok(AdventureEventKind::BoatBuilt {
                tile: spot,
                boat_type: 1
            }),
            Err(&GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: 1000,
            }),
        ]
    );
    assert!(game.adventure().is_empty_boat(spot));
    let owner = game
        .adventure()
        .boats()
        .find(|(_, b)| b.tile == spot)
        .map(|(_, b)| b.owner);
    assert_eq!(owner, Some(Some(RED)));
    assert_eq!(game.treasury(RED).unwrap()[GOLD.index()], 9_000);
    assert_eq!(game.treasury(BLUE).unwrap()[GOLD.index()], 3);
    assert!(!listed_at(&rules, &game, T1));
}

// covers: TWN-SHY-001, GAM-TEM-001
#[test]
fn an_ally_s_town_builds_no_boat_without_the_player_s_visitor_nor_an_enemy_s() {
    let rules = towns_rules();
    for (team, visiting) in [(true, false), (false, true)] {
        let mut game = allied(&rules, team, visiting);
        assert!(game.adventure().free_town_boat_spot(T1).is_some());
        assert!(!listed_at(&rules, &game, T1));
        refused(
            &rules,
            &mut game,
            T1,
            GameCommandError::Town(TownCommandError::NotOwner),
        );
    }
}
