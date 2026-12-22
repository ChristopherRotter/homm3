//! Tests of the town screen's facts asked (E09 T90a, the town epic's design note §168.1, §168.2;
//! TWN-VEW-008, MCL-Q300, MCL-Q303): `town_screen` draws the ship while the Shipyard stands and
//! the town's spot is taken (an empty boat, a hero in a boat), never
//! without the Shipyard or a spot; it answers the town's owner and an ally's visiting player, no
//! one else; its growth is the town's inputs and the cells' growth with them, which the week then
//! adds; asking changes nothing. The ship on the boat tests' game (red's T0 on (1, 1) with the
//! sea on (0, 3) and (1, 3), its spot (0, 3)); the growth on the growth tests' four towns.

use h3_adventure::{AdventureCommand, Pos};
use h3_content::TerrainId;
use h3_contracts::{PlayerId, TownId};
use h3_towns::TownCommand;

use super::command::{BLUE, RED, T0, T1, end_turn, run};
use super::learn::{BESIDE_T1, RED_HERO, allied_setup, game, setup, step, town_command};
use super::{SHIPYARD_SLOT, towns_rules};
use crate::{GameCommand, GameRuleset, GameSetup, GameState, town_screen};

/// T0's spot.
const SPOT: Pos = Pos::new(0, 3, 0);

/// `setup` with the sea on (0, 3) and (1, 3).
fn wet_setup(mut setup: GameSetup) -> GameSetup {
    for (x, y) in [(0, 3), (1, 3)] {
        setup.map.tiles[y * 4 + x].terrain = TerrainId::from_raw(2);
    }
    setup
}

/// Whether `player`'s screen of `town` draws the ship, none without a screen; asking leaves the
/// state's hash where it was.
fn ship(rules: &GameRuleset, game: &GameState, player: PlayerId, town: TownId) -> Option<bool> {
    let before = game.state_hash();
    let ship = town_screen(game, rules, player, town).map(|screen| screen.ship);
    assert_eq!(game.state_hash(), before);
    ship
}

// covers: TWN-VEW-008, TWN-SHY-001
#[test]
fn the_ship_is_drawn_while_the_shipyard_stands_and_its_spot_is_taken() {
    let rules = towns_rules();
    let mut game = game(&rules, &wet_setup(setup(&rules, &[SHIPYARD_SLOT])));
    // The spot free: no ship.
    assert_eq!(ship(&rules, &game, RED, T0), Some(false));
    // An empty boat built on it: the ship.
    let boat = town_command(TownCommand::BuildBoat { town: T0 });
    run(&rules, &mut game, RED, boat).unwrap();
    assert_eq!(ship(&rules, &game, RED, T0), Some(true));
    // Red's hero boards it: still the ship, the hero in its boat on the spot.
    let path = [Pos::new(1, 2, 0), SPOT].to_vec();
    let board = AdventureCommand::MoveHero {
        hero: RED_HERO,
        path,
    };
    run(&rules, &mut game, RED, GameCommand::Adventure(board)).unwrap();
    assert_eq!(ship(&rules, &game, RED, T0), Some(true));
    // It sails off the next day: no ship.
    end_turn(&rules, &mut game, RED);
    end_turn(&rules, &mut game, BLUE);
    let sail = AdventureCommand::MoveHero {
        hero: RED_HERO,
        path: [Pos::new(1, 3, 0)].to_vec(),
    };
    run(&rules, &mut game, RED, GameCommand::Adventure(sail)).unwrap();
    assert_eq!(ship(&rules, &game, RED, T0), Some(false));
}

// covers: TWN-VEW-008, TWN-SHY-001
#[test]
fn no_ship_without_a_standing_shipyard_or_a_spot() {
    let rules = towns_rules();
    // A boat on T0's spot, then the towns of a game without the Shipyard (no command removes a
    // building; the setup puts no hero on the sea): no ship, the spot taken.
    let mut game = game(&rules, &wet_setup(setup(&rules, &[SHIPYARD_SLOT])));
    let boat = town_command(TownCommand::BuildBoat { town: T0 });
    run(&rules, &mut game, RED, boat).unwrap();
    let bare = self::game(&rules, &wet_setup(setup(&rules, &[])));
    *game.towns_mut() = bare.towns().clone();
    assert_eq!(game.adventure().free_town_boat_spot(T0), None);
    assert_eq!(ship(&rules, &game, RED, T0), Some(false));
    assert_eq!(ship(&rules, &bare, RED, T0), Some(false));
    // No spot: an inland town with its Shipyard.
    let dry = self::game(&rules, &setup(&rules, &[SHIPYARD_SLOT]));
    assert_eq!(dry.adventure().map().town_boat_spot(T0), None);
    assert_eq!(ship(&rules, &dry, RED, T0), Some(false));
}

// covers: TWN-VEW-008, TWN-VEW-004
#[test]
fn the_screen_is_its_owner_s_and_an_ally_s_visiting_player_s_alone() {
    let rules = towns_rules();
    let own = game(&rules, &wet_setup(setup(&rules, &[SHIPYARD_SLOT])));
    assert!(town_screen(&own, &rules, RED, T0).is_some());
    assert_eq!(town_screen(&own, &rules, BLUE, T0), None);
    assert_eq!(town_screen(&own, &rules, RED, T1), None);
    assert_eq!(town_screen(&own, &rules, RED, TownId::new(9)), None);
    // Red's hero on the entrance of blue's T1: red sees blue's screen while blue is its ally.
    let allied = |team, visiting| {
        let setup = allied_setup(&rules, (&[], &[SHIPYARD_SLOT]), team, visiting);
        game(&rules, &setup)
    };
    let mut visit = allied(true, true);
    let mut blue = town_screen(&visit, &rules, BLUE, T1).unwrap();
    // The same town's facts but the ally's heroes, each its own (`ally`'s tests).
    assert_eq!(blue.allies.len(), 1);
    blue.allies.clear();
    assert_eq!(town_screen(&visit, &rules, RED, T1), Some(blue));
    assert_eq!(town_screen(&allied(true, false), &rules, RED, T1), None);
    assert_eq!(town_screen(&allied(false, true), &rules, RED, T1), None);
    // The hero steps off: no screen.
    step(&rules, &mut visit, BESIDE_T1);
    assert_eq!(town_screen(&visit, &rules, RED, T1), None);
}

mod ally;
mod growth;
