//! Tests of the towns in a player's world (E31 T6e3; `world.rs`' "The towns", `world/contents.rs`;
//! survey §5.2's rows 17 and 38): the viewer's own town as it stands; every other town's garrison
//! its upper bar at the viewer's level (packed but to its owner's team at level 3), no garrison
//! hero but the viewer's own, its formation loose, its boat spot its owner's team's; the towns'
//! sea points the viewer's own. Each such world shows its viewer the game and is its own world,
//! and states that differ only in what red may not know of blue's town give red one world.

use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::{FactionId, Formation, Ruleset};
use h3_contracts::TownId;

use super::world::{SHOWN, TOWN_B, heroes, object, owned, setup_with, world_rules};
use super::world_contents::{change, invisible, one_world, world_of};
use super::*;
use crate::ruleset::{AdventureRuleset, MAX_PLAYERS};
use crate::setup::Holds;
use crate::testing::{GNOLL, PEASANT, PIKEMAN, WOLF};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// A viewer that is not a player of the game.
const NOBODY: PlayerId = PlayerId::new(2);

/// Red's town B (object [`TOWN_B`] of [`super::world`]'s map).
const B: TownId = TownId::new(1);
/// Blue's town D of [`towns`], which red sees: object [`TOWN_D`], after [`super::world`]'s.
const D: TownId = TownId::new(3);
const TOWN_D: usize = 13;
/// Town D's entrance.
const D_GATE: Pos = Pos::new(1, 4, 0);
/// The towns' boat spots in [`towns`] (the build fixes them, TWN-SET-011: written here).
const B_SPOT: Pos = Pos::new(5, 6, 0);
const D_SPOT: Pos = Pos::new(1, 5, 0);

/// Blue's town D's garrison in [`towns`]: twelve pikemen in slot 1, thirty gnolls in slot 3 and
/// seven peasants in slot 6.
fn army() -> Vec<ArmyStack> {
    vec![
        stack(1, PIKEMAN, 12),
        stack(3, GNOLL, 30),
        stack(6, PEASANT, 7),
    ]
}

/// [`army`]'s creatures with `counts`, packed from slot 0.
fn packed(counts: [u32; 3]) -> Vec<ArmyStack> {
    vec![
        stack(0, PIKEMAN, counts[0]),
        stack(1, GNOLL, counts[1]),
        stack(2, PEASANT, counts[2]),
    ]
}

/// Each player's towns' Lighthouses: `red`'s and `blue`'s, by player id.
fn lighthouses(red: u32, blue: u32) -> [u32; MAX_PLAYERS as usize] {
    let mut counts = [0; MAX_PLAYERS as usize];
    counts[..2].copy_from_slice(&[red, blue]);
    counts
}

/// `owner`'s garrison hero `id` with `army`, loose, in the town whose entrance is `pos`.
fn garrison_hero(id: u16, owner: PlayerId, pos: Pos, army: Vec<ArmyStack>) -> HeroOnMap {
    HeroOnMap {
        id: HeroId::new(id),
        owner,
        pos,
        army,
        formation: Formation::Loose,
        tactics: true,
        movement: 1500,
        boat: None,
        max_movement: 1500,
        listed: 0,
    }
}

/// `state` with `hero` in the garrison of `town` (object `index`) in place of any other, the
/// town's own garrison empty (as while a garrison hero stands, TWN-ROW-002).
fn garrisoned(
    state: &AdventureState,
    (town, index): (TownId, usize),
    hero: HeroOnMap,
) -> AdventureState {
    let mut state = state.clone();
    let mut all: Vec<_> = (state.town_heroes().iter())
        .filter(|(at, _)| *at != town)
        .cloned()
        .collect();
    let at = all.partition_point(|(other, _)| *other < town);
    all.insert(at, (town, hero));
    state.town_heroes = Some(Arc::new(all));
    state.set_army_left(index, vec![]);
    state
}

/// [`super::world`]'s map and state with blue's town D on (1, 4) (object 13, `TownId` 3, its
/// tiles explored by red) of `garrison`, blue on red's team where `allies`: red's garrison hero 9
/// of five wolves in town B, which is tight; each town's boat spot; the towns' sea points 500 for
/// red and 1 000 for blue (one and two towns' Lighthouses).
fn towns(rules: &Rules, garrison: Vec<ArmyStack>, allies: bool) -> AdventureState {
    let town = object(rules, Some("t:town"), (1, 4), (0b11, 0b01));
    let mut setup = setup_with(rules, &[], heroes(), vec![town]);
    setup.town_factions.push(FactionId::from_raw(0));
    setup.garrisons.push(garrison);
    if allies {
        setup.seats[1].team = 0;
    }
    let mut state = owned(rules, &setup);
    state.set_owner(TOWN_D, BLUE);
    for (index, spot) in [(TOWN_B, B_SPOT), (TOWN_D, D_SPOT)] {
        change(&mut state, index, |town| {
            town.resolved = Resolved::BoatTile(spot);
        });
    }
    tighten(&mut state, TOWN_B);
    state.set_town_lighthouses(&rules.1, lighthouses(1, 2));
    let hero = garrison_hero(9, RED, Pos::new(5, 5, 0), vec![stack(0, WOLF, 5)]);
    garrisoned(&state, (B, TOWN_B), hero)
}

/// Sets the formation of the town at object `index` tight.
fn tighten(state: &mut AdventureState, index: usize) {
    change(state, index, |town| {
        town.holds = Holds::Town {
            formation: Formation::Tight,
        };
    });
}

/// What the game shows a viewer of every garrison's army at `level`, the rest [`SHOWN`].
fn at_level(level: &dyn Fn(usize) -> u8) -> WorldShown<'_> {
    WorldShown {
        garrison_level: level,
        ..SHOWN
    }
}

// covers: TWN-VEW-002, TWN-VEW-003, TWN-SET-011, TWN-LHT-001
#[test]
fn a_world_with_towns_shows_its_viewer_the_game_and_is_its_own_world() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        for allies in [false, true] {
            // Red's garrison hero in its tight town; blue's town with a garrison, then with a
            // garrison hero of its own; each a boat spot, each player its sea points.
            let state = towns(&rules, army(), allies);
            let hero = garrison_hero(8, BLUE, D_GATE, vec![stack(0, WOLF, 4)]);
            let held = garrisoned(&state, (D, TOWN_D), hero);
            for level in 0..=3u8 {
                let shows = move |_: usize| level;
                for state in [&state, &held] {
                    invisible(&rules, state, &[RED, BLUE, NOBODY], &at_level(&shows));
                }
            }
        }
    }
}

// covers: TWN-VEW-002, TWN-VEW-003, TWN-ROW-001, TWN-LHT-001
#[test]
fn what_red_may_not_know_of_another_players_town_never_changes_its_world() {
    let rules = world_rules(false);
    let base = towns(&rules, army(), false);
    let with = |garrison: Vec<ArmyStack>| towns(&rules, garrison, false);
    // Blue's town's formation, its boat spot (none, another), blue's sea points.
    let mut tight = base.clone();
    tighten(&mut tight, TOWN_D);
    let spot = |resolved: Resolved| {
        let mut state = base.clone();
        change(&mut state, TOWN_D, |town| town.resolved = resolved);
        state
    };
    let mut sea = base.clone();
    sea.set_town_lighthouses(&rules.1, lighthouses(1, 3));
    // A garrison hero of the town's garrison's army in its place (the hero-free town's garrison
    // that army), and another hero of that army, its other parts not alike.
    let held = garrisoned(&base, (D, TOWN_D), garrison_hero(8, BLUE, D_GATE, army()));
    let other = HeroOnMap {
        formation: Formation::Tight,
        tactics: false,
        movement: 0,
        max_movement: 2000,
        ..garrison_hero(10, BLUE, D_GATE, army())
    };
    let other = garrisoned(&base, (D, TOWN_D), other);
    for level in 0..=3u8 {
        let mut states = vec![
            base.clone(),
            // The same stacks in other slots: packed alike at every level but to blue's team.
            with(vec![
                stack(0, PIKEMAN, 12),
                stack(2, GNOLL, 30),
                stack(4, PEASANT, 7),
            ]),
            tight.clone(),
            spot(Resolved::Nothing),
            spot(Resolved::BoatTile(Pos::new(0, 5, 0))),
            sea.clone(),
            held.clone(),
            other.clone(),
        ];
        if level <= 2 {
            // Counts that keep their words (10 to 19, 20 to 49, 5 to 9).
            states.push(with(vec![
                stack(1, PIKEMAN, 17),
                stack(3, GNOLL, 45),
                stack(6, PEASANT, 9),
            ]));
        }
        if level <= 1 {
            // Any counts of the same creatures in the same order.
            states.push(with(vec![
                stack(0, PIKEMAN, 3),
                stack(2, GNOLL, 400),
                stack(5, PEASANT, 1),
            ]));
        }
        if level == 0 {
            // Any garrison, none, or a garrison hero of any army.
            states.push(with(vec![stack(4, WOLF, 2)]));
            states.push(with(vec![]));
            let hero = garrison_hero(8, BLUE, D_GATE, vec![stack(0, WOLF, 9)]);
            states.push(garrisoned(&base, (D, TOWN_D), hero));
        }
        let shows = move |_: usize| level;
        let world = one_world(&rules, &states, &at_level(&shows));
        let town = world.map().town_object(D).unwrap();
        assert_eq!(world.owner(town), Some(BLUE), "{level}");
    }
}

// covers: TWN-VEW-002, TWN-VEW-003, TWN-ROW-001, GAM-TEM-001
#[test]
fn another_players_town_shows_its_garrison_at_the_viewers_level_in_a_world() {
    let rules = world_rules(false);
    let hero_army = vec![stack(0, WOLF, 4), stack(5, PIKEMAN, 25)];
    for allies in [false, true] {
        let state = towns(&rules, army(), allies);
        let hero = garrison_hero(8, BLUE, D_GATE, hero_army.clone());
        let held = garrisoned(&state, (D, TOWN_D), hero);
        for level in 0..=3u8 {
            let shows = move |_: usize| level;
            let shown = at_level(&shows);
            // Blue's town's garrison: none at level 0 (no entry), each stack's creature packed at
            // 1, a week's growth of it (one of the peasant, which grows none here), with its
            // word's middle count at 2, its count at 3; by slot to blue's team at 3.
            let world = world_of(&rules, &state, RED, &shown);
            let town = world.map().town_object(D).unwrap();
            let seen = match level {
                0 => vec![],
                1 => packed([14, 12, 1]),
                2 => packed([15, 35, 7]),
                _ if allies => army(),
                _ => packed([12, 30, 7]),
            };
            assert_eq!(
                world.town_garrison(town),
                Some(&seen[..]),
                "{allies} {level}"
            );
            assert_eq!(
                world.army_left(town).is_some(),
                level > 0,
                "{allies} {level}"
            );
            // Blue's garrison hero is not in red's world, its army there the town's garrison;
            // red's own garrison hero is.
            let world = world_of(&rules, &held, RED, &shown);
            let seen = match level {
                0 => vec![],
                1 => vec![stack(0, WOLF, 8), stack(1, PIKEMAN, 14)],
                2 => vec![stack(0, WOLF, 3), stack(1, PIKEMAN, 35)],
                _ if allies => hero_army.clone(),
                _ => vec![stack(0, WOLF, 4), stack(1, PIKEMAN, 25)],
            };
            assert_eq!(world.town_hero(D), None, "{allies} {level}");
            assert_eq!(world.upper_bar(D), &seen[..], "{allies} {level}");
            let garrisons: Vec<(TownId, HeroId)> = (world.town_heroes().iter())
                .map(|(town, hero)| (*town, hero.id))
                .collect();
            assert_eq!(garrisons, [(B, HeroId::new(9))], "{allies} {level}");
        }
    }
}

// covers: TWN-SET-011, TWN-LHT-001, TWN-VEW-002, GAM-TEM-001
#[test]
fn a_world_keeps_its_viewers_own_town_its_teams_boat_spots_and_its_own_sea_points() {
    let rules = world_rules(false);
    let mut state = towns(&rules, army(), false);
    tighten(&mut state, TOWN_D);
    // Red's town as it stands (its garrison hero, its garrison, tight, its boat spot); blue's
    // loose, without a boat spot.
    let world = world_of(&rules, &state, RED, &SHOWN);
    let map = world.map();
    let own = map.town_object(B).unwrap();
    assert_eq!(world.town_hero(B), state.town_hero(B));
    assert!(world.town_hero(B).is_some());
    assert_eq!(world.army_left(own), state.army_left(TOWN_B));
    let towns_of =
        |map: &StaticMap| [B, D].map(|town| (map.town_formation(town), map.town_boat_spot(town)));
    let loose = Some(Formation::Loose);
    let tight = Some(Formation::Tight);
    assert_eq!(
        towns_of(state.map()),
        [(tight, Some(B_SPOT)), (tight, Some(D_SPOT))]
    );
    assert_eq!(towns_of(map), [(tight, Some(B_SPOT)), (loose, None)]);
    // Blue's world: its own town as it stands, red's loose without a boat spot or a hero.
    let blue = world_of(&rules, &state, BLUE, &SHOWN);
    assert_eq!(towns_of(blue.map()), [(loose, None), (tight, Some(D_SPOT))]);
    let theirs = blue.map().town_object(D).unwrap();
    assert_eq!(blue.town_garrison(theirs), Some(&army()[..]));
    assert!(blue.town_heroes().is_empty());
    // Red's town without a hero: its garrison by slot, which no level hides.
    let mut bare = state.clone();
    bare.town_heroes = None;
    let gaps = vec![stack(2, PEASANT, 3), stack(5, GNOLL, 17)];
    bare.set_army_left(TOWN_B, gaps.clone());
    invisible(&rules, &bare, &[RED, BLUE, NOBODY], &SHOWN);
    let world = world_of(&rules, &bare, RED, &SHOWN);
    assert_eq!(world.town_garrison(own), Some(&gaps[..]));
    assert!(world.town_heroes().is_empty());
    // An ally's town: its boat spot kept, its formation loose (its owner's alone).
    let mut allied = towns(&rules, army(), true);
    tighten(&mut allied, TOWN_D);
    let world = world_of(&rules, &allied, RED, &SHOWN);
    assert_eq!(towns_of(world.map())[1], (loose, Some(D_SPOT)));
    // The towns' sea points: each viewer's own, every other player's 0.
    let sea = |viewer| {
        let world = world_of(&rules, &state, viewer, &SHOWN);
        [RED, BLUE].map(|player| world.town_sea_points(player))
    };
    assert_eq!(
        [RED, BLUE].map(|player| state.town_sea_points(player)),
        [500, 1000]
    );
    assert_eq!(sea(RED), [500, 0]);
    assert_eq!(sea(BLUE), [0, 1000]);
    assert_eq!(sea(NOBODY), [0, 0]);
}
