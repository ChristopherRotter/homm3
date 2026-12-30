//! The routes to every tile by one run (E24 M8, the third look; `search::ways`): each exactly the
//! route asked by itself, on drawn maps, and what the run costs of its steps.

use std::collections::BTreeMap;
use std::string::String;

use super::*;
use crate::{Way, Ways};

/// A small generator of drawn maps (no draw of the game's).
struct Draw(u64);

impl Draw {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

/// A drawn map of `side` tiles a side with its hero, monsters and a garrison: mostly land, `wild`
/// of a hundred tiles anything else; some of it unexplored.
fn drawn(rules: &Rules, seed: u64, side: u16, wild: u64) -> AdventureState {
    let mut draw = Draw(seed);
    let mut rows: Vec<String> = Vec::new();
    for _ in 0..side {
        let tile = |draw: &mut Draw| match draw.below(100) {
            n if n >= wild => 'g',
            n => ['w', '#', '~', 'w'][usize::try_from(n % 4).unwrap()],
        };
        rows.push((0..side).map(|_| tile(&mut draw)).collect());
    }
    let land = |rows: &[String], at: Pos| {
        let row = &rows[usize::from(at.y)];
        matches!(row.as_bytes()[usize::from(at.x)], b'g' | b'w')
    };
    let mut any = |rows: &[String], taken: &[Pos]| loop {
        let at = |draw: &mut Draw| u16::try_from(draw.below(u64::from(side))).unwrap();
        let at = p(at(&mut draw), at(&mut draw));
        if land(rows, at) && !taken.contains(&at) {
            return at;
        }
    };
    let mut taken = vec![any(&rows, &[])];
    for _ in 0..side / 6 {
        let at = any(&rows, &taken);
        taken.push(at);
    }
    let mut objects: Vec<ObjectSetup> = taken[2..].iter().map(|&at| monster(at)).collect();
    objects.push(garrison(rules, "t:garrison", taken[1], Some(RED)));
    let names: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut state = alone(rules, &names, taken[0], objects);
    let hidden = any(&rows, &taken);
    let (grid, _) = state.explored_mut(RED);
    for (x, y) in (0..5).flat_map(|x| (0..3).map(move |y| (x, y))) {
        let at = p(hidden.x + x, hidden.y + y);
        if at.x < side && at.y < side && at != taken[0] {
            grid.set(at, false);
        }
    }
    state.set_movement(HERO, 900);
    state
}

/// The routes of `ways` by their tiles.
fn told(ways: &Ways) -> BTreeMap<Pos, Route> {
    let routes = ways.ends.iter().map(|&end| ways.route(end));
    let told: BTreeMap<Pos, Route> = routes
        .map(|route| (route.steps.last().unwrap().pos, route))
        .collect();
    assert_eq!(told.len(), ways.ends.len(), "one route a tile");
    told
}

// covers: ADV-MOV-012
#[test]
fn the_ways_of_one_run_are_the_routes_asked_one_by_one() {
    let flyer = store(&[(FLYING, 1)]);
    let (mut several, mut asked) = (0, 0);
    for faithful in [true, false] {
        let rules = rules_of(faithful);
        for (seed, wild) in (0..6).zip([10, 30, 45, 45, 60, 80]) {
            let state = drawn(&rules, seed, 16, wild);
            for heroes in [&[][..], &flyer[..]] {
                let ways = state
                    .ways(&rules.0, &rules.1, heroes, HERO, Weekday::FIRST)
                    .unwrap();
                let told = told(&ways);
                for (x, y) in (0..16).flat_map(|x| (0..16).map(move |y| (x, y))) {
                    let route = route_on(&rules, &state, heroes, p(x, y));
                    asked += usize::from(route.is_some());
                    assert_eq!(told.get(&p(x, y)), route.as_ref(), "{seed} ({x}, {y})");
                }
                // A step stands once, after the one before it.
                let after =
                    |(k, way): (usize, &Way)| way.before.is_none_or(|before| (before as usize) < k);
                assert!(ways.steps.iter().enumerate().all(after));
                // And lies on some route: nothing is told that none of them tells.
                let mut on = vec![false; ways.steps.len()];
                for &end in &ways.ends {
                    let mut at = Some(end);
                    while let Some(k) = at.take_if(|k| !on[*k as usize]) {
                        on[k as usize] = true;
                        at = ways.steps[k as usize].before;
                    }
                }
                assert!(on.into_iter().all(|on| on));
                several += ways.steps.len() - ways.ends.len();
            }
        }
        assert!(
            (alone(&rules, &["gg"], p(0, 0), vec![]))
                .ways(&rules.0, &rules.1, &[], HeroId::new(7), Weekday::FIRST)
                .is_none()
        );
    }
    assert!(several > 0 && asked > 2000, "{several} {asked}");
}

// covers: ADV-MOV-012
#[test]
fn no_way_leads_to_the_hero_s_own_tile_or_onto_what_nobody_stands_on() {
    // A flyer passes over the rock and back over its own tile; neither is a route's end.
    let rules = rules_of(true);
    let heroes = store(&[(FLYING, 1)]);
    let state = alone(&rules, &["ggg", "g#g", "ggg"], p(0, 1), vec![]);
    let ways = state
        .ways(&rules.0, &rules.1, &heroes, HERO, Weekday::FIRST)
        .unwrap();
    let told = told(&ways);
    assert!(!told.contains_key(&p(0, 1)) && !told.contains_key(&p(1, 1)));
    assert_eq!(told.len(), 7);
}

// covers: ADV-MOV-012
#[test]
fn a_wide_map_s_ways_are_its_routes_where_the_open_list_drops_its_best() {
    // On a wide map the open list passes its bound of 500, where the original drops its best entry
    // (ADV-QUIRK-71 on). Every 97th tile's route by itself.
    let side = 120;
    let rules = rules_to(side, true, true);
    let state = drawn(&rules, 3, side, 50);
    let flyer = store(&[(FLYING, 1)]);
    for heroes in [&[][..], &flyer[..]] {
        let ways = state
            .ways(&rules.0, &rules.1, heroes, HERO, Weekday::FIRST)
            .unwrap();
        let told = told(&ways);
        let mut reached = 0;
        for k in (0..usize::from(side) * usize::from(side)).step_by(97) {
            let narrow = |n: usize| u16::try_from(n).unwrap();
            let to = p(narrow(k % usize::from(side)), narrow(k / usize::from(side)));
            let route = route_on(&rules, &state, heroes, to);
            reached += usize::from(route.is_some());
            assert_eq!(told.get(&to), route.as_ref(), "{to:?}");
        }
        assert!(reached > 50, "{reached}");
    }
}
