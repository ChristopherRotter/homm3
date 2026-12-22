//! Tests of the heroes' patrols (GAM-HER-007; E12 T40, E12's increment 4 design note §61): the
//! tiles inside one, the static map's table by hero and its hash (none for a map without one), the
//! owner's view alone, a player's world, and no reach moved by one.

use h3_contracts::{HeroId, PlayerId, TownId};

use super::world::{SHOWN, TOWN_B, heroes, owned, setup_with, world_rules};
use super::*;
use crate::setup::{Patrol, Pos};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// Red's hero, on (2, 2).
const OWN: HeroId = HeroId::new(1);
/// Blue's hero on (4, 4), which red sees.
const OTHER: HeroId = HeroId::new(2);

const fn patrol(x: u16, y: u16, radius: u8) -> Patrol {
    Patrol {
        centre: Pos::new(x, y, 0),
        radius,
    }
}

/// The world tests' state, `patrols` given to the heroes by id (1 to 4, listed the other way
/// round in the setup), blue on red's team where `allies`.
fn state(rules: &Rules, patrols: [Option<Patrol>; 4], allies: bool) -> AdventureState {
    let mut all = heroes();
    for (hero, patrol) in all.iter_mut().zip(patrols) {
        hero.patrol = patrol;
    }
    all.reverse();
    let mut setup = setup_with(rules, &[], all, vec![]);
    if allies {
        setup.seats[1].team = 0;
    }
    owned(rules, &setup)
}

/// `viewer`'s view of the patrol of `hero`, a hero it sees; none for one that shows nothing of
/// its own.
fn seen(
    rules: &Rules,
    state: &AdventureState,
    viewer: PlayerId,
    hero: HeroId,
) -> Option<Option<Patrol>> {
    let seen = state.observe(&rules.0, &rules.1, &[], viewer);
    let own = seen.hero(hero).unwrap().own.as_ref();
    own.map(|own| own.patrol)
}

// covers: GAM-HER-007
#[test]
fn a_patrol_holds_the_tiles_of_the_heros_level_at_most_its_radius_away() {
    let small = patrol(5, 5, 3);
    // Columns plus rows, no diagonal's shortcut.
    assert_eq!(small.distance(Pos::new(5, 5, 0)), 0);
    assert_eq!(small.distance(Pos::new(3, 6, 0)), 3);
    assert_eq!(small.distance(Pos::new(8, 8, 1)), 6);
    assert!(small.allows(0, Pos::new(5, 5, 0)));
    assert!(small.allows(0, Pos::new(3, 6, 0)) && small.allows(0, Pos::new(8, 5, 0)));
    assert!(!small.allows(0, Pos::new(3, 7, 0)) && !small.allows(0, Pos::new(7, 7, 0)));
    // The level is the hero's own now, not the centre's: underground, the same columns and rows.
    assert!(!small.allows(0, Pos::new(5, 5, 1)));
    assert!(small.allows(1, Pos::new(5, 5, 1)) && !small.allows(1, Pos::new(5, 5, 0)));
    // A radius of 0 holds the centre alone; the greatest a map gives, 127.
    assert!(patrol(5, 5, 0).allows(0, Pos::new(5, 5, 0)));
    assert!(!patrol(5, 5, 0).allows(0, Pos::new(5, 6, 0)));
    assert!(patrol(0, 0, 127).allows(0, Pos::new(127, 0, 0)));
    assert!(!patrol(0, 0, 127).allows(0, Pos::new(127, 1, 0)));
}

// covers: GAM-HER-007
#[test]
fn the_static_map_keeps_the_patrols_by_hero_and_hashes_them_only_when_there_is_one() {
    let rules = world_rules(true);
    let given = [None, Some(patrol(4, 4, 5)), None, Some(patrol(0, 8, 0))];
    let with = state(&rules, given, false);
    for (id, patrol) in (1..=4).zip(given) {
        assert_eq!(with.patrol(HeroId::new(id)), patrol, "{id}");
    }
    assert_eq!(with.patrol(HeroId::new(0)), None);
    assert_eq!(with.patrol(HeroId::new(9)), None);
    // A fork shares it; a hero that leaves the map keeps its own.
    let mut left = with.clone();
    left.heroes.retain(|hero| hero.id != OTHER);
    assert_eq!(left.patrol(OTHER), given[1]);
    // The content hash: the number of patrols, each hero, its centre and its radius.
    let hash = |given| state(&rules, given, false).map().content_hash();
    let one = |id: usize, held| core::array::from_fn(|at| (at == id).then_some(held));
    let plain = hash([None; 4]);
    let hashes = [
        plain,
        hash(given),
        hash(one(1, patrol(4, 4, 5))),
        hash(one(2, patrol(4, 4, 5))),
        hash(one(1, patrol(4, 5, 5))),
        hash(one(1, patrol(4, 4, 6))),
        hash([Some(patrol(4, 4, 5)); 4]),
    ];
    for (at, hash) in hashes.iter().enumerate() {
        assert!(!hashes[..at].contains(hash), "{at}");
    }
    assert_ne!(
        with.state_hash(),
        state(&rules, [None; 4], false).state_hash()
    );
    // A map without one writes nothing more than before: the table's part of the hash is empty.
    let bytes = |patrols: &[(HeroId, Patrol)]| {
        let mut hasher = StateHasher::new();
        crate::state::patrols::hash_into(patrols, &mut hasher);
        hasher.finish()
    };
    assert_eq!(bytes(&[]), StateHasher::new().finish());
    assert_ne!(bytes(&[(OWN, patrol(0, 0, 0))]), bytes(&[]));
}

// covers: GAM-HER-007, ADV-FOG-006
#[test]
fn its_owner_alone_sees_a_heros_patrol_not_an_enemy_nor_an_ally() {
    let given = [Some(patrol(2, 2, 4)), Some(patrol(4, 4, 5)), None, None];
    let rules = world_rules(true);
    for allies in [false, true] {
        let state = state(&rules, given, allies);
        assert_eq!(seen(&rules, &state, RED, OWN), Some(given[0]));
        assert_eq!(seen(&rules, &state, BLUE, OTHER), Some(given[1]));
        // Its own hero without one: none.
        assert_eq!(seen(&rules, &state, BLUE, HeroId::new(4)), Some(None));
        // Another player's hero on a tile the viewer explored: nothing of its own, on one team
        // too.
        assert_eq!(seen(&rules, &state, RED, OTHER), None);
        assert_eq!(state.allied(RED, BLUE), allies);
    }
}

// covers: GAM-HER-007
#[test]
fn a_players_world_keeps_its_own_heroes_patrols_alone() {
    let rules = world_rules(true);
    let given = [Some(patrol(2, 2, 4)), Some(patrol(4, 4, 5)), None, None];
    let world = |state: &AdventureState, viewer| state.world(&rules.0, &rules.1, viewer, &SHOWN);
    let base = state(&rules, given, false);
    let reds = world(&base, RED);
    assert_eq!((reds.patrol(OWN), reds.patrol(OTHER)), (given[0], None));
    let blues = world(&base, BLUE);
    assert_eq!((blues.patrol(OWN), blues.patrol(OTHER)), (None, given[1]));
    // Its viewer's observation is the game's; the world of a world is that world; what blue's
    // heroes patrol never changes red's.
    let observed = |state: &AdventureState| state.observe(&rules.0, &rules.1, &[], RED);
    assert_eq!(observed(&reds), observed(&base));
    assert!(world(&reds, RED) == reds);
    let other = state(&rules, [given[0], None, Some(patrol(1, 1, 1)), None], false);
    assert_eq!(observed(&other), observed(&base));
    assert!(world(&other, RED) == reds);
    // A hero in its town's garrison keeps its own, seen by its owner there.
    let mut held = base.clone();
    let at = held.heroes.iter().position(|hero| hero.id == OWN).unwrap();
    let hero = held.heroes.remove(at);
    let town = held.map().town_id(TOWN_B).unwrap();
    held.town_heroes = Some(Arc::new(vec![(town, hero)]));
    held.set_army_left(TOWN_B, vec![]);
    let garrison = |state: &AdventureState| -> Vec<(TownId, Option<Patrol>)> {
        let heroes = observed(state).garrison_heroes;
        heroes.iter().map(|h| (h.town, h.own.patrol)).collect()
    };
    assert_eq!(garrison(&held), [(town, given[0])]);
    assert_eq!(world(&held, RED).patrol(OWN), given[0]);
    assert_eq!(garrison(&world(&held, RED)), [(town, given[0])]);
}

// covers: GAM-HER-007
#[test]
fn a_patrol_bounds_no_reach() {
    // The engine reads none: a hero of radius 0 reaches what it reaches without one.
    let rules = world_rules(true);
    let still = state(&rules, [Some(patrol(2, 2, 0)), None, None, None], false);
    let free = state(&rules, [None; 4], false);
    let reach = |state: &AdventureState| state.reach(&rules.0, &rules.1, &[], OWN).unwrap();
    assert!(reach(&still).tiles().count() > 20);
    assert_eq!(reach(&still), reach(&free));
}
