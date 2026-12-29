//! Tests of a player's list of towns and of the defended places (E24 L5; TWN-CAP-004,
//! TWN-VEW-010): the start's by their entrances' tiles, a town taken last, one lost closing the
//! list, the same in a player's world; the towns the map's cursor shows its swords over.

use h3_content::CreatureTypeId;
use h3_towns::TownSetup;

use super::learn::{RED_HERO, step};
use super::*;
use crate::town::capture::capture;
use crate::{NoopSink, Viewer, defended, observe, town_list};

const T: [TownId; 4] = [
    TownId::new(0),
    TownId::new(1),
    TownId::new(2),
    TownId::new(3),
];
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// [`towns_setup`] with four towns of `t:town` and empty garrisons, in this order of ids: red's on
/// (1, 1), blue's on (3, 0), red's on (3, 3) and red's on (0, 0), before red's first by its tile.
fn four(rules: &GameRuleset) -> GameSetup {
    let castle = faction(rules, "t:town");
    let mut setup = towns_setup(rules);
    let empty = || TownSetup {
        garrison: Some(vec![]),
        ..town(TownFaction::Fixed(castle))
    };
    setup.towns = vec![empty(), empty(), empty(), empty()];
    setup.map.objects = [((1, 1), 0), ((3, 0), 1), ((3, 3), 0), ((0, 0), 0)]
        .map(|(at, owner)| town_object(rules, at, Some(owner)))
        .to_vec();
    setup.heroes[0].pos = Pos::new(2, 1, 0);
    setup
}

/// Each player's list: as the engine keeps it and as the player's observation and its world's show
/// it.
fn lists(game: &GameState, rules: &GameRuleset) -> [Vec<TownId>; 2] {
    [RED, BLUE].map(|player| {
        let list = town_list(game, player);
        let seen = |game: &GameState| observe(game, rules, Viewer::Player(player)).town_list;
        assert_eq!(seen(game), list);
        assert_eq!(seen(&game.world(rules, player, 5)), list);
        list
    })
}

// covers: TWN-CAP-004
#[test]
fn a_town_taken_goes_last_in_its_owner_s_list_and_leaves_the_other_s() {
    let rules = towns_rules();
    let mut game = GameState::new(&rules, &four(&rules), 7).unwrap();
    // The new game's: by the tile, row by row, not by the id (`setup_towns` 0x4CAA70).
    assert_eq!(lists(&game, &rules), [vec![T[3], T[0], T[2]], vec![T[1]]]);
    let start = game.state_hash();
    // Blue takes red's first two, the later tile first: each behind the last, red's closing up.
    capture(&mut game, &rules, (T[0], BLUE), &mut NoopSink);
    capture(&mut game, &rules, (T[3], BLUE), &mut NoopSink);
    assert_eq!(lists(&game, &rules), [vec![T[2]], vec![T[1], T[0], T[3]]]);
    // Red takes one back: last in its list, though its tile is before the other's.
    capture(&mut game, &rules, (T[3], RED), &mut NoopSink);
    assert_eq!(lists(&game, &rules), [vec![T[2], T[3]], vec![T[1], T[0]]]);
    // The order is the state's (the towns' hash v7), and a world of a world is that world.
    assert_ne!(game.state_hash(), start);
    let world = game.world(&rules, RED, 5);
    assert_eq!(world.world(&rules, RED, 5), world);
    // A player outside the game has none.
    assert_eq!(town_list(&game, PlayerId::new(7)), []);
}

// covers: TWN-CAP-004
#[test]
fn two_games_that_show_a_player_one_list_give_it_one_world() {
    // Red's list the start's again after its town was lost and taken back alone behind none: the
    // places differ, the order and red's world do not.
    let rules = towns_rules();
    let mut setup = four(&rules);
    setup.map.objects[2].owner = Some(BLUE);
    setup.map.objects[3].owner = Some(BLUE);
    let game = GameState::new(&rules, &setup, 7).unwrap();
    let mut other = game.clone();
    capture(&mut other, &rules, (T[0], BLUE), &mut NoopSink);
    capture(&mut other, &rules, (T[0], RED), &mut NoopSink);
    assert_eq!(town_list(&other, RED), town_list(&game, RED));
    assert_ne!(other.state_hash(), game.state_hash());
    let towns = |game: &GameState| game.world(&rules, RED, 5).towns().clone();
    assert_eq!(towns(&other), towns(&game));
}

// covers: TWN-VEW-010
#[test]
fn a_town_is_defended_by_its_army_or_its_visitor_and_told_to_every_other_team_that_sees_it() {
    let rules = towns_rules();
    let mut setup = four(&rules);
    // Blue's T1 holds a stack; its hero stands off every town.
    setup.towns[1].garrison = Some(vec![h3_towns::GarrisonStack {
        slot: 0,
        creature: h3_towns::GarrisonCreature::Creature(CreatureTypeId::from_raw(0)),
        count: 1,
    }]);
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let at = |x, y| Pos::new(x, y, 0);
    // Red has no Tavern, so its view of the garrison tells nothing (TWN-VEW-002): the cursor does.
    let view = observe(&game, &rules, Viewer::Player(RED)).towns[1].clone();
    assert_eq!((view.garrison.level, view.garrison.stacks.len()), (0, 0));
    assert_eq!(defended(&game, RED), [at(3, 0)]);
    // Red's three hold nothing: none for blue, nor for red its own whatever they hold.
    assert_eq!(defended(&game, BLUE), []);
    // Red's hero on its T0: a visitor defends it.
    step(&rules, &mut game, Pos::new(1, 1, 0));
    assert_eq!(game.adventure().town_visitor(T[0]), Some(RED_HERO));
    assert_eq!(defended(&game, BLUE), [at(1, 1)]);
    assert_eq!(defended(&game, RED), [at(3, 0)]);
    // An ally's is no team's to attack; a player outside the game is told none.
    let mut allied = setup.clone();
    allied.players[1].team = 0;
    let allied = GameState::new(&rules, &allied, 7).unwrap();
    assert_eq!(defended(&allied, RED), []);
    assert_eq!(defended(&game, PlayerId::new(7)), []);
}

// covers: TWN-VEW-010
#[test]
fn a_defended_town_under_the_fog_is_told_once_its_entrance_is_explored() {
    // R-l5-5: blue's town far from red's hero and towns.
    let rules = towns_rules();
    let mut setup = four(&rules);
    setup.map.width = 48;
    setup.map.height = 48;
    setup.map.tiles = vec![setup.map.tiles[0]; 48 * 48];
    let far = Pos::new(40, 40, 0);
    setup.map.objects[1].anchor = far;
    setup.towns[1].garrison = Some(vec![h3_towns::GarrisonStack {
        slot: 0,
        creature: h3_towns::GarrisonCreature::Creature(CreatureTypeId::from_raw(0)),
        count: 1,
    }]);
    let game = GameState::new(&rules, &setup, 7).unwrap();
    assert!(!game.adventure().is_explored(RED, far));
    assert_eq!(defended(&game, RED), []);
    // The same town in red's sight.
    let mut near = setup.clone();
    near.heroes[0].pos = Pos::new(38, 40, 0);
    let game = GameState::new(&rules, &near, 7).unwrap();
    assert_eq!(defended(&game, RED), [far]);
}
