//! Tests of each player's list of towns (TWN-LST-001): the new game's order, a capture's move, a
//! world's places, the hash.

extern crate std;

use std::vec;
use std::vec::Vec;

use h3_content::{FactionId, Formation};
use h3_contracts::{PlayerId, TownId};
use h3_kernel::hash::hash_of;

use crate::setup::{Holds, ObjectSetup, Pos, Scenery, TileMask};
use crate::state::AdventureState;
use crate::testing::{PEASANT, hero_at, started, world};
use crate::town::TownReveal;
use crate::town::rows::tests::{Rules, rules};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

fn ids(ids: &[u16]) -> Vec<TownId> {
    ids.iter().copied().map(TownId::new).collect()
}

/// A two-level grass map with a town a row of `towns`, in this map order: its gate and its owner.
fn state_of(rules: &Rules, towns: &[(Pos, Option<PlayerId>)]) -> AdventureState {
    let mut setup = world(
        &["gggggggggggggggg"; 32],
        2,
        vec![
            hero_at(1, 0, Pos::new(0, 0, 0), &[PEASANT]),
            hero_at(2, 1, Pos::new(15, 15, 0), &[PEASANT]),
        ],
    );
    setup.map.objects = (towns.iter())
        .map(|&(anchor, owner)| ObjectSetup {
            class: 0,
            scenery: Scenery::Ownable,
            anchor,
            blocked: TileMask::from_bits(0b11),
            visitable: TileMask::from_bits(1),
            object_type: rules.1.object_type_by_key("t:town"),
            amount: None,
            drawn: TileMask::default(),
            monster: None,
            guards: None,
            holds: Holds::Town {
                formation: Formation::Loose,
            },
            owner,
        })
        .collect();
    setup.town_factions = vec![FactionId::from_raw(0); towns.len()];
    setup.garrisons = vec![vec![]; towns.len()];
    started(rules, &setup).unwrap()
}

/// Seven towns out of their tiles' order: red's 0, 1, 3, 5 and 6, blue's 2, neutral 4.
fn seven(rules: &Rules) -> AdventureState {
    let at = Pos::new;
    state_of(
        rules,
        &[
            (at(4, 4, 1), Some(RED)),
            (at(9, 8, 0), Some(RED)),
            (at(5, 8, 0), Some(BLUE)),
            (at(3, 8, 0), Some(RED)),
            (at(12, 2, 0), None),
            (at(13, 5, 0), Some(RED)),
            (at(2, 2, 1), Some(RED)),
        ],
    )
}

fn capture(rules: &Rules, state: &mut AdventureState, town: u16, player: PlayerId) {
    let reveal = TownReveal::Radius(1);
    let told = state.capture_town(&rules.0, TownId::new(town), player, reveal, &mut Vec::new());
    assert!(told.is_some());
}

// covers: TWN-LST-001
#[test]
fn a_new_games_towns_are_listed_by_their_entrances_tiles() {
    let rules = rules();
    let state = seven(&rules);
    // The surface first, then row by row, each from the left; a neutral town in no list.
    assert_eq!(state.town_list(RED), ids(&[5, 3, 1, 6, 0]));
    assert_eq!(state.town_list(BLUE), ids(&[2]));
    assert_eq!(state.town_list(PlayerId::new(7)), []);
    assert_eq!(state_of(&rules, &[]).town_list(RED), []);
}

// covers: TWN-LST-001, TWN-CAP-001
#[test]
fn a_town_taken_joins_the_end_and_the_list_it_leaves_closes_up() {
    let rules = rules();
    let mut state = seven(&rules);
    let before = state.clone();
    // A neutral town joins the end, whatever its tile; nobody's list closes up.
    capture(&rules, &mut state, 4, RED);
    assert_eq!(state.town_list(RED), ids(&[5, 3, 1, 6, 0, 4]));
    assert_eq!(state.town_list(BLUE), ids(&[2]));
    // One from the middle of red's.
    capture(&rules, &mut state, 1, BLUE);
    assert_eq!(state.town_list(RED), ids(&[5, 3, 6, 0, 4]));
    assert_eq!(state.town_list(BLUE), ids(&[2, 1]));
    // Red's first, then the town back: at the end now, not at its old place.
    capture(&rules, &mut state, 5, BLUE);
    capture(&rules, &mut state, 1, RED);
    assert_eq!(state.town_list(RED), ids(&[3, 6, 0, 4, 1]));
    assert_eq!(state.town_list(BLUE), ids(&[2, 5]));
    // Blue's only towns: its list is empty, then starts anew.
    capture(&rules, &mut state, 2, RED);
    capture(&rules, &mut state, 5, RED);
    assert_eq!(state.town_list(BLUE), []);
    capture(&rules, &mut state, 0, BLUE);
    assert_eq!(state.town_list(BLUE), ids(&[0]));
    assert_eq!(state.town_list(RED), ids(&[3, 6, 4, 1, 2, 5]));
    // The fork kept its own.
    assert_eq!(before.town_list(RED), ids(&[5, 3, 1, 6, 0]));
}

// covers: TWN-LST-001
#[test]
fn the_order_alone_changes_the_hash() {
    let rules = rules();
    let mut state = seven(&rules);
    capture(&rules, &mut state, 1, BLUE);
    capture(&rules, &mut state, 1, RED);
    let mut placed = state.clone();
    placed.list_towns();
    assert_ne!(placed.town_list(RED), state.town_list(RED));
    assert_ne!(hash_of(&placed), hash_of(&state));
    placed.relist_town(TownId::new(1), RED);
    assert_eq!(
        (placed.town_list(RED), hash_of(&placed)),
        (state.town_list(RED), hash_of(&state))
    );
}

// covers: TWN-LST-001
#[test]
fn a_worlds_places_are_the_viewers_own_and_every_other_players_by_id() {
    let rules = rules();
    let mut state = seven(&rules);
    capture(&rules, &mut state, 6, BLUE);
    capture(&rules, &mut state, 0, BLUE);
    assert_eq!(state.town_list(BLUE), ids(&[2, 6, 0]));
    // Red sees towns 0 to 5, but not blue's 2 (none's there).
    let owners = [Some(BLUE), Some(RED), None, Some(RED), None, Some(RED)];
    let places = |viewer, owners: &[Option<PlayerId>]| {
        state.world_town_places(viewer, owners.iter().copied())
    };
    assert_eq!(places(RED, &owners), [0, 2, 0, 1, 0, 0]);
    // The order blue's towns joined it in is not told: a list by their ids.
    let all = state.town_owners();
    assert_eq!(places(RED, &all), [0, 2, 1, 1, 0, 0, 2]);
    assert_eq!(places(BLUE, &all), [2, 0, 0, 1, 0, 2, 1]);
}
