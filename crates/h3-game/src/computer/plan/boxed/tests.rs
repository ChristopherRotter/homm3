//! Tests of the box a bounded search is read in: what it finds is the whole map's, node by node,
//! on the object value's fixture (`objects::tests`: a 12 × 12 map of grass at 100 a step, its road
//! 0 at 70 and its road 1 at 40) and the Castle Gates' (`gates::tests`).

use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use h3_adventure::{NoAsks, RoadId, SearchFog, SearchJumps, SearchMode, SearchNode};
use h3_contracts::{HeroId, PlayerId};

use super::super::gates::tests as castle;
use super::super::{Gates, Threat};
use super::*;
use crate::computer::objects::tests::{self as fixture, object};
use crate::{GameRuleset, GameState};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const BLUE_HERO: HeroId = HeroId::new(1);

/// `hero`'s threat to `player` from `from` with the bound and points `bound`.
fn start((player, hero): (PlayerId, HeroId), from: Pos, bound: u32) -> SearchStart {
    SearchStart {
        player,
        hero,
        from,
        boat: false,
        bound,
        points: bound,
        mode: SearchMode::Threat,
        fog: SearchFog::Computer,
        window: None,
        jumps: SearchJumps::default(),
        open: false,
    }
}

/// The ways a road runs through (5, 5): along its row, along its column.
const WAYS: [fn(usize) -> usize; 2] = [|at| 5 * 12 + at, |at| at * 12 + 5];

/// The fixture's game on two levels with `objects` and the road `road` along one of [`WAYS`],
/// blue's hero on (5, 5), red's away.
fn game(
    rules: &GameRuleset,
    objects: &[(&str, Pos)],
    (road, way): (Option<u16>, fn(usize) -> usize),
) -> GameState {
    let objects = objects.iter().map(|&(k, at)| object(rules, k, at));
    fixture::game(rules, objects.collect(), |s| {
        s.heroes[0].pos = Pos::new(0, 11, 0);
        s.heroes[1].pos = Pos::new(5, 5, 0);
        for at in 0..12 {
            s.map.tiles[way(at)].road = road.map(RoadId::from_raw);
        }
        s.map.levels = 2;
        s.map.tiles = [&s.map.tiles[..], &s.map.tiles].concat();
    })
}

/// Every node of `search` on `state`'s map: the places in the order it reached them, then the
/// pass nodes by tile.
fn nodes(state: &GameState, search: &ComputerSearch) -> [Vec<SearchNode>; 2] {
    let map = state.adventure().map();
    let tiles = (0..map.levels()).flat_map(|level| {
        let row = move |y| (0..map.width()).map(move |x| Pos::new(x, y, level));
        (0..map.height()).flat_map(row)
    });
    [
        search.reached().collect(),
        tiles.filter_map(|at| search.pass_node(at)).collect(),
    ]
}

/// The whole map's search from `start` with the asks `asks`.
fn whole(
    (state, rules): (&GameState, &GameRuleset),
    start: &SearchStart,
    asks: &impl h3_adventure::SearchAsks,
) -> ComputerSearch {
    let (core, part) = (rules.core(), rules.adventure());
    let adventure = state.adventure();
    let search = adventure.computer_search(core, part, state.heroes(), start, asks);
    search.unwrap()
}

/// The windows [`boxed`] reads blue's threat from (5, 5) with `bound` in, on the road `road`
/// whichever way it runs, its answer the whole map's.
fn windows(road: Option<u16>, bound: u32) -> Vec<Option<SearchWindow>> {
    let [along, down] = WAYS.map(|way| windows_on((road, way), bound));
    assert_eq!(along, down, "{bound}");
    along
}

/// [`windows`] on the road `road`.
fn windows_on(road: (Option<u16>, fn(usize) -> usize), bound: u32) -> Vec<Option<SearchWindow>> {
    let rules = fixture::rules();
    let state = game(&rules, &[], road);
    let start = start((RED, BLUE_HERO), Pos::new(5, 5, 0), bound);
    let asked = RefCell::new(Vec::new());
    let search = |start: &SearchStart| {
        asked.borrow_mut().push(start.window);
        Some(whole((&state, &rules), start, &NoAsks))
    };
    let found = boxed((12, 12), &start, search, || false).unwrap();
    let over = whole((&state, &rules), &start, &NoAsks);
    assert_eq!(nodes(&state, &found), nodes(&state, &over), "{bound}");
    asked.into_inner()
}

/// The box from `from` to below `to` on both axes.
const fn square(from: u16, to: u16) -> Option<SearchWindow> {
    Some(SearchWindow {
        left: from,
        top: from,
        right: to,
        bottom: to,
    })
}

// covers: CPU-PLN-001, CPU-PLN-002
#[test]
fn a_search_is_read_in_the_first_box_it_stays_in_else_over_the_whole_map() {
    // Two steps of plain ground stay a step inside the first box.
    assert_eq!(windows(None, 200), [square(2, 9)]);
    // Three steps of road at 70 reach its edge, inside the second box.
    assert_eq!(windows(Some(0), 210), [square(2, 9), square(0, 11)]);
    // Five at 40 reach the second's too: the whole map.
    assert_eq!(windows(Some(1), 200), [square(2, 9), square(0, 11), None]);
    // No bound: both boxes a tile around the start, then the whole map.
    assert_eq!(windows(None, 0), [square(4, 7), square(4, 7), None]);
    // A box as large as the map is the whole map's search, once: the first, or the second.
    assert_eq!(windows(None, 700), [None]);
    assert_eq!(windows(Some(1), 400), [square(0, 11), None]);
}

// covers: CPU-PLN-001
#[test]
fn a_search_through_a_passage_is_read_over_the_whole_map() {
    let rules = fixture::rules();
    let state = game(&rules, &[], (None, WAYS[0]));
    let start = start((RED, BLUE_HERO), Pos::new(5, 5, 0), 200);
    let asked = RefCell::new(Vec::new());
    let search = |start: &SearchStart| {
        asked.borrow_mut().push(start.window);
        Some(whole((&state, &rules), start, &NoAsks))
    };
    assert!(boxed((12, 12), &start, search, || true).is_some());
    assert_eq!(asked.into_inner(), [square(2, 9), None]);
    // No search, no answer.
    assert_eq!(boxed((12, 12), &start, |_| None, || false), None);
}

// covers: CPU-PLN-001, CPU-STA-004
#[test]
fn a_threat_reaches_from_every_tile_what_it_does_over_the_whole_map() {
    let rules = fixture::rules();
    let objects = [
        ("t:way", Pos::new(1, 1, 0)),
        ("t:way", Pos::new(10, 9, 1)),
        ("t:stairs", Pos::new(7, 3, 0)),
        ("t:stairs", Pos::new(7, 3, 1)),
        ("t:campfire", Pos::new(4, 8, 0)),
    ];
    let mut through = 0;
    let roads = [(None, 0), (Some(0), 0), (Some(1), 0), (Some(1), 1)];
    for (road, way) in roads {
        let state = game(&rules, &objects, (road, WAYS[way]));
        let gates = Gates::built(&state, &rules);
        let threat = Threat::new(&gates, Some(HeroId::new(0)));
        let tiles = (0..2).flat_map(|level| {
            (0..12).flat_map(move |y| (0..12).map(move |x| Pos::new(x, y, level)))
        });
        for from in tiles {
            for bound in [0, 100, 210, 400] {
                let start = start((RED, BLUE_HERO), from, bound);
                let found = threat.search(&state, &rules, &start).unwrap();
                let over = whole((&state, &rules), &start, &threat);
                assert_eq!(
                    nodes(&state, &found),
                    nodes(&state, &over),
                    "{from:?} {bound} {road:?} {way}"
                );
                let left = found.reached().any(|node| node.pos.level != from.level);
                through += usize::from(left && bound == 210);
            }
        }
    }
    // Some of the bounded ones went through a teleporter to the other level.
    assert!(through > 20, "{through}");
}

// covers: CPU-PLN-001, CPU-PLN-010
#[test]
fn a_threat_through_a_built_castle_gate_leaves_its_box() {
    let rules = castle::gate_rules(0, true);
    // Red's hero on T0's entrance, its box a tile around it, T1 past it: with 99 points it takes
    // no step, and the gate, once built in both, alone.
    let reached = |built| {
        let state = castle::gate_game(&rules, (built, built), RED, 0);
        let gates = Gates::built(&state, &rules);
        let threat = Threat::new(&gates, None);
        let start = start((BLUE, HeroId::new(0)), castle::T0_ENTRANCE, 99);
        let found = threat.search(&state, &rules, &start).unwrap();
        let over = whole((&state, &rules), &start, &threat);
        assert_eq!(nodes(&state, &found), nodes(&state, &over), "{built}");
        found.reached().map(|node| node.pos).collect::<Vec<_>>()
    };
    assert_eq!(reached(false), [castle::T0_ENTRANCE]);
    assert_eq!(
        reached(true),
        vec![castle::T0_ENTRANCE, castle::T1_ENTRANCE]
    );
}
