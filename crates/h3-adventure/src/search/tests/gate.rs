//! Tests of the computer's town travel in its search (E31 T6c1; CPU-PTH-008, CPU-PTH-009), each
//! expectation computed by hand from `gate.rs`' readings of `pathfinder_castle_gate` 0x56A850 and
//! `pathfinder_town_portal` 0x56B050: a gate's copy at its source's cost and second cost, a
//! portal's at the price, its second cost 50 × (|dx| + |dy| + |dz| × (width + height) / 2 + 4)
//! plus the price; grass 100 a step.

use super::*;
use crate::setup::AdventureSetup;

/// The asks of the town travel: each town's gate by `TownId` (none for the others), the purse.
#[derive(Default)]
struct Gates {
    gates: Vec<(u16, GateTown)>,
    purse: GatePurse,
}

impl SearchAsks for Gates {
    fn fight_answer(&self, _pos: Pos) -> i32 {
        0
    }

    fn castle_gate(&self, town: TownId) -> Option<GateTown> {
        (self.gates.iter())
            .find(|&&(at, _)| TownId::new(at) == town)
            .map(|&(_, gate)| gate)
    }

    fn gate_purse(&self) -> GatePurse {
        self.purse
    }
}

/// Every town of `towns` with the gate `gate`.
fn gates(towns: &[u16], gate: GateTown) -> Vec<(u16, GateTown)> {
    towns.iter().map(|&town| (town, gate)).collect()
}

/// The setup of `rows` on `levels` levels with `heroes` and one-tile towns of `towns`' owners on
/// their tiles, in that order (their `TownId`s 0, 1, …).
fn towns_setup(
    rules: &Rules,
    (rows, levels): (&[&str], u8),
    heroes: Vec<HeroSetup>,
    towns: &[(Pos, Option<PlayerId>)],
) -> AdventureSetup {
    let mut setup = world(rows, levels, heroes);
    for &(at, owner) in towns {
        setup.town_factions.push(FactionId::from_raw(0));
        setup.garrisons.push(Vec::new());
        setup.map.objects.push(town(rules, at, owner));
    }
    setup
}

/// The started game of [`towns_setup`], red and blue one team when `allied`, every tile
/// explored.
fn towns_game(
    rules: &Rules,
    rows: (&[&str], u8),
    heroes: Vec<HeroSetup>,
    towns: &[(Pos, Option<PlayerId>)],
    allied: bool,
) -> AdventureState {
    let mut setup = towns_setup(rules, rows, heroes, towns);
    if allied {
        setup.seats[1].team = 0;
    }
    let mut state = started(rules, &setup).unwrap();
    state.explore_all();
    state
}

/// The search of `start` on `state` with `asks`, no details.
fn travel(
    rules: &Rules,
    state: &AdventureState,
    start: &SearchStart,
    asks: &Gates,
) -> ComputerSearch {
    search_with(rules, state, &[], start, asks)
}

/// The marks of `found`'s place on `pos`, 0 without one.
fn marks_at(found: &ComputerSearch, pos: Pos) -> u32 {
    found.node(pos).map_or(0, |node| node.marks)
}

/// A row of tiles with rock between the towns, so that only the travel reaches them.
const ROW: [&str; 1] = ["g#g#g#g#g"];

/// The towns of [`ROW`]: red's on (0, 0), (2, 0) and (4, 0), blue's on (6, 0), red's on (8, 0).
fn row_towns() -> [(Pos, Option<PlayerId>); 5] {
    [
        (p(0, 0), Some(RED)),
        (p(2, 0), Some(RED)),
        (p(4, 0), Some(RED)),
        (p(6, 0), Some(BLUE)),
        (p(8, 0), Some(RED)),
    ]
}

// covers: CPU-PTH-008
#[test]
fn from_mode_3_the_start_on_a_town_with_a_gate_gates_to_each_other_own_one_without_a_visitor() {
    let rules = rules();
    // Red's hero on its town 0; red's hero 2 the visitor of town 2; town 4 without a gate.
    let heroes = vec![
        hero_at(1, 0, p(0, 0), &[PIKEMAN]),
        hero_at(2, 0, p(4, 0), &[PIKEMAN]),
    ];
    let state = towns_game(&rules, (&ROW, 1), heroes, &row_towns(), false);
    let asks = Gates {
        gates: gates(&[0, 1, 2, 3], GateTown::Built),
        ..Gates::default()
    };
    let found = travel(&rules, &state, &start(p(0, 0), SearchMode::Threat), &asks);
    // Town 1: a copy of the start node, no stop, at its cost and second cost, direction 0.
    let gated = SearchNode {
        pos: p(2, 0),
        marks: placed(0) | CASTLE_GATE,
        from: p(0, 0),
        guard: None,
        key: 0,
        danger: 0,
        cost: 0,
        cost2: 0,
        points: 1000,
    };
    assert_eq!(found.node(p(2, 0)), Some(gated));
    // The visited town 2, blue's town 3 and the gateless town 4 are not reached.
    for at in [p(4, 0), p(6, 0), p(8, 0)] {
        assert_eq!(found.node(at), None, "{at:?}");
    }
    // The start node itself is a place in direction 2, no gate.
    assert_eq!(marks_at(&found, p(0, 0)), placed(2));
    // Below mode 3 no gate.
    let claims = travel(&rules, &state, &start(p(0, 0), SearchMode::Claims), &asks);
    assert_eq!(claims.node(p(2, 0)), None);
    // Without gates (the default asks: no town's gate, an empty purse) none either.
    let none = search(&rules, &state, &start(p(0, 0), SearchMode::Threat));
    assert_eq!(none.node(p(2, 0)), None);
    assert_eq!(NoAsks.castle_gate(TownId::new(0)), None);
    assert_eq!(NoAsks.gate_purse(), GatePurse::default());
}

// covers: CPU-PTH-008
#[test]
fn the_gate_s_source_is_a_town_of_the_hero_s_team_an_ally_s_too() {
    let rules = rules();
    // Red's hero on its town 1 (2, 0); the searches start on blue's town 3 (6, 0).
    let heroes = vec![hero_at(1, 0, p(2, 0), &[PIKEMAN])];
    let asks = Gates {
        gates: gates(&[0, 1, 2, 3, 4], GateTown::Built),
        ..Gates::default()
    };
    let gated = |towns: &[(Pos, Option<PlayerId>)], allied| {
        let state = towns_game(&rules, (&ROW, 1), heroes.clone(), towns, allied);
        let found = travel(&rules, &state, &start(p(6, 0), SearchMode::Threat), &asks);
        [p(0, 0), p(2, 0), p(4, 0), p(8, 0)].map(|at| marks_at(&found, at) & CASTLE_GATE != 0)
    };
    // An enemy's town: nothing.
    assert_eq!(gated(&row_towns(), false), [false; 4]);
    // An ally's: to red's own towns but town 1, whose visitor the hero is.
    assert_eq!(gated(&row_towns(), true), [true, false, true, true]);
    // A neutral town: nothing.
    let mut neutral = row_towns();
    neutral[3].1 = None;
    assert_eq!(gated(&neutral, false), [false; 4]);
}

// covers: CPU-PTH-008
#[test]
fn in_mode_4_a_gate_never_built_is_bought_with_a_cover_and_its_value_lowers_the_key() {
    let rules = rules();
    let heroes = vec![hero_at(1, 0, p(0, 0), &[PIKEMAN])];
    let state = towns_game(&rules, (&ROW, 1), heroes, &row_towns(), false);
    // The keys of towns 1 and 2 from town 0 with its gate `source`, the destinations' `others`
    // and `covers` at a value of 7, in `mode`.
    let keys = |source, others: [GateTown; 2], covers, mode| {
        let asks = Gates {
            gates: vec![(0, source), (1, others[0]), (2, others[1])],
            purse: GatePurse { covers, value: 7 },
        };
        let found = travel(&rules, &state, &start(p(0, 0), mode), &asks);
        [p(2, 0), p(4, 0)].map(|at| found.node(at).map(|node| node.key))
    };
    let (built, buyable, closed) = (GateTown::Built, GateTown::Buyable, GateTown::Closed);
    let plan = SearchMode::Plan;
    // The source bought with the one cover: a built destination at its value, a buyable one
    // passed (no cover left).
    assert_eq!(keys(buyable, [built, buyable], 1, plan), [Some(-7), None]);
    // Two covers: the buyable destination at both values.
    assert_eq!(
        keys(buyable, [built, buyable], 2, plan),
        [Some(-7), Some(-14)]
    );
    // A built source keeps its cover for the destinations, each testing it.
    assert_eq!(
        keys(built, [buyable, buyable], 1, plan),
        [Some(-7), Some(-7)]
    );
    // A closed destination is passed.
    assert_eq!(keys(built, [closed, built], 2, plan), [None, Some(0)]);
    // A source never built without a cover, or closed: nothing.
    assert_eq!(keys(buyable, [built, built], 0, plan), [None, None]);
    assert_eq!(keys(closed, [built, built], 2, plan), [None, None]);
    // Outside mode 4 no cover: only built gates.
    let threat = SearchMode::Threat;
    assert_eq!(keys(buyable, [built, built], 2, threat), [None, None]);
    assert_eq!(keys(built, [built, buyable], 2, threat), [Some(0), None]);
    let replan = SearchMode::Replan;
    assert_eq!(keys(built, [built, buyable], 2, replan), [Some(0), None]);
}

// covers: CPU-PTH-005, CPU-PTH-008
#[test]
fn a_town_on_the_path_gates_from_its_node_after_its_passage() {
    let rules = rules();
    // Red's hero on (0, 0) beside its town 0 on (1, 0); its town 1 past rock on (3, 0), the
    // grass below it reached only through it; blue's town 2 on (1, 1), passed without a gate.
    let rows = ["gg#g", "gg#g"];
    let hero = || vec![hero_at(1, 0, p(0, 0), &[PIKEMAN])];
    let towns = [
        (p(1, 0), Some(RED)),
        (p(3, 0), Some(RED)),
        (p(1, 1), Some(BLUE)),
    ];
    let state = towns_game(&rules, (&rows, 1), hero(), &towns, false);
    let asks = Gates {
        gates: gates(&[0, 1, 2], GateTown::Built),
        ..Gates::default()
    };
    let found = travel(&rules, &state, &start(p(0, 0), SearchMode::Threat), &asks);
    let town = found.node(p(1, 0)).unwrap();
    assert_eq!(town.marks & STOP, STOP);
    // A copy of the town's node, its stop and direction gone, its gate mark set.
    let gated = SearchNode {
        pos: p(3, 0),
        marks: town.marks & !(STOP | DIRECTION_MASK) | CASTLE_GATE,
        from: p(1, 0),
        ..town
    };
    assert_eq!(found.node(p(3, 0)), Some(gated));
    // Its neighbour reached from it, the gate's mark not carried on.
    let beyond = found
        .node(p(3, 1))
        .map(|node| (node.from, node.marks & CASTLE_GATE));
    assert_eq!(beyond, Some((p(3, 0), 0)));
    // Below mode 3 the town is no passage.
    let claims = travel(&rules, &state, &start(p(0, 0), SearchMode::Claims), &asks);
    assert_eq!(claims.node(p(3, 0)), None);
    // A guard stopping the town's node (a monster beside it on (0, 1)): no passage, no gate.
    let mut setup = towns_setup(&rules, (&rows, 1), hero(), &towns[..2]);
    setup.map.objects.push(monster(p(0, 1)));
    let mut guarded = started(&rules, &setup).unwrap();
    guarded.explore_all();
    let found = travel(&rules, &guarded, &start(p(0, 0), SearchMode::Threat), &asks);
    assert_eq!(found.node(p(3, 0)), None);
}

/// The jumps of Town Portal alone at `mastery`, for 300 points (200 at Expert).
fn portal(mastery: u8) -> SearchJumps {
    let price = if mastery == 3 { 200 } else { 300 };
    SearchJumps {
        portal: Some(SearchPortal { mastery, price }),
        ..SearchJumps::default()
    }
}

// covers: CPU-PTH-009
#[test]
fn from_advanced_the_portal_leads_to_every_own_town_without_a_visitor() {
    let rules = rules();
    // [`ROW`]'s towns, red's hero on (1, 0) between towns 0 and 1; hero 2 town 2's visitor.
    let rows = ["ggg#g#g#g"];
    let heroes = vec![
        hero_at(1, 0, p(1, 0), &[PIKEMAN]),
        hero_at(2, 0, p(4, 0), &[PIKEMAN]),
    ];
    let state = towns_game(&rules, (&rows, 1), heroes, &row_towns(), false);
    let asks = Gates::default();
    let plan = |jumps, boat| {
        let start = SearchStart {
            boat,
            jumps,
            ..start(p(1, 0), SearchMode::Plan)
        };
        travel(&rules, &state, &start, &asks)
    };
    let found = plan(portal(2), false);
    // Town 4 on (8, 0): 7 columns away, the second cost 50 × (7 + 4) plus the price.
    let ported = SearchNode {
        pos: p(8, 0),
        marks: placed(0) | TOWN_PORTAL,
        from: p(1, 0),
        guard: None,
        key: 0,
        danger: 0,
        cost: 300,
        cost2: 850,
        points: 1000,
    };
    assert_eq!(found.node(p(8, 0)), Some(ported));
    // Town 1 beside the start (its copy's second cost 550) is walked to at 100 instead.
    let walked = found
        .node(p(2, 0))
        .map(|node| (node.cost, node.marks & TOWN_PORTAL));
    assert_eq!(walked, Some((100, 0)));
    // The visited town 2 and blue's town 3: none.
    assert_eq!((found.node(p(4, 0)), found.node(p(6, 0))), (None, None));
    // At Expert the price 200.
    let expert = plan(portal(3), false).node(p(8, 0));
    assert_eq!(expert.map(|node| (node.cost, node.cost2)), Some((200, 750)));
    // From a boat node, without the spell or outside mode 4: none.
    assert_eq!(plan(portal(2), true).node(p(8, 0)), None);
    assert_eq!(plan(SearchJumps::default(), false).node(p(8, 0)), None);
    let replan = SearchStart {
        jumps: portal(2),
        ..start(p(1, 0), SearchMode::Replan)
    };
    assert_eq!(travel(&rules, &state, &replan, &asks).node(p(8, 0)), None);
}

// covers: CPU-PTH-009
#[test]
fn below_advanced_the_portal_leads_to_the_nearest_own_town_on_the_level_if_free() {
    let rules = rules();
    // Two levels of five columns and three rows; red's hero on (2, 2) above. Red's towns: (0, 2)
    // and (4, 2) above, each at the squared distance 4; (2, 1) below, nearer but on the other
    // level. Rock between them all.
    let rows = ["g#g#g", "#####", "g#g#g", "g#g#g", "##g##", "g#g#g"];
    let heroes = |visitor: bool| {
        let mut heroes = vec![hero_at(1, 0, p(2, 2), &[PIKEMAN])];
        heroes.extend(visitor.then(|| hero_at(2, 0, p(0, 2), &[PIKEMAN])));
        heroes
    };
    let towns = [
        (p(0, 2), Some(RED)),
        (p(4, 2), Some(RED)),
        (Pos::new(2, 1, 1), Some(RED)),
    ];
    let reached = |visitor, mastery| {
        let state = towns_game(&rules, (&rows, 2), heroes(visitor), &towns, false);
        let start = SearchStart {
            jumps: portal(mastery),
            ..start(p(2, 2), SearchMode::Plan)
        };
        let found = travel(&rules, &state, &start, &Gates::default());
        [p(0, 2), p(4, 2), Pos::new(2, 1, 1)].map(|at| {
            found
                .node(at)
                .map(|node| (node.marks & TOWN_PORTAL != 0, node.cost2))
        })
    };
    // Basic: the first of the two nearest, 2 columns off: 50 × (2 + 4) plus 300.
    assert_eq!(reached(false, 1), [Some((true, 600)), None, None]);
    // Its visitor there: none at all, the other not taken instead.
    assert_eq!(reached(true, 0), [None, None, None]);
    // Advanced: each, the level below at 50 × (1 + 1 × (5 + 3) / 2 + 4) plus 300.
    assert_eq!(
        reached(false, 2),
        [Some((true, 600)), Some((true, 600)), Some((true, 750))]
    );
}
