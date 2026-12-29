//! Tests of a flying or water-walking hero's passage (E08 T41; ADV-MOV-009, ADV-MOV-010; design
//! note §7's table): what `MoveHero` lets it pass over and stop on, its visits and guards, and the
//! reachable-tiles query's two kinds of node. Batch E5's rows as sources: E5-5 (a water walk),
//! E5-7 (no stop on a tree or water), E5-9 (a flight over unexplored tiles, `ADV-QUIRK-15`; since
//! E08 T142b by both settings, batch E15's E15-13 and E15-14), E5-11 (a flight over a border gate
//! without its key). Since E12 T39 a flight with its stop (`FlyTo`, ADV-MOV-016) too; that it is
//! its walk stopped there: `testing::flies_as_it_walks_and_stops`, for every stop of every
//! accepted move here.

use alloc::sync::Arc;

use h3_heroes::HeroDetails;

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};
use crate::setup::ObjectSetup;
use crate::testing::{
    FLYING, PEASANT, WATER_WALKING, hero_at, hero_details, hero_rules, stream, walks_as_it_moved,
    world,
};

const RED: PlayerId = PlayerId::new(0);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The store of heroes' details: hero 1 with `skills`, hero 0 and the rest without.
fn store(skills: &[(h3_content::SkillId, u8)]) -> Vec<Arc<HeroDetails>> {
    vec![Arc::new(hero_details(&[])), Arc::new(hero_details(skills))]
}

/// An Expert flyer's store (the fly price 100, as Angel Wings').
fn flyer() -> Vec<Arc<HeroDetails>> {
    store(&[(FLYING, 3)])
}

/// An Expert water walker's store (the water-walk price 100, as Boots of Levitation's).
fn water_walker() -> Vec<Arc<HeroDetails>> {
    store(&[(WATER_WALKING, 3)])
}

/// The started state of [`world`]'s `rows` under the faithful [`hero_rules`], red's hero 1 (an
/// army of peasants: 1300 points) on `at` and `others`.
fn flight_world(
    rules: &(Ruleset, AdventureRuleset),
    rows: &[&str],
    at: Pos,
    others: Vec<HeroSetup>,
) -> AdventureState {
    let mut heroes = vec![hero_at(1, 0, at, &[PEASANT])];
    heroes.extend(others);
    crate::testing::started(rules, &world(rows, 1, heroes)).unwrap()
}

/// Moves red's hero 1 along `path` with `store`; the events, or the error.
fn fly(
    state: &mut AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    path: &[Pos],
) -> Result<(AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError> {
    let before = state.clone();
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HeroId::new(1),
        path: path.to_vec(),
    };
    let result = state.apply(
        &rules.0,
        &rules.1,
        store,
        (RED, Weekday::FIRST, &mut stream()),
        &command,
        &mut events,
    );
    if result.is_err() {
        assert!(events.is_empty(), "a rejected move emitted events");
        assert_eq!(*state, before, "a rejected move changed the state");
    }
    if let Ok(outcome) = &result {
        let moved = (&*state, outcome, &events[..]);
        let rules = (&rules.0, &rules.1, store);
        walks_as_it_moved(
            &before,
            rules,
            (RED, HeroId::new(1), Weekday::FIRST),
            path,
            moved,
        );
    }
    result.map(|outcome| (outcome, events))
}

fn at(state: &AdventureState) -> (Pos, u32) {
    let hero = state.hero(HeroId::new(1)).unwrap();
    (hero.pos, hero.movement)
}

fn row(x: u16) -> Vec<Pos> {
    (1..=x).map(|x| p(x, 0)).collect()
}

// covers: ADV-MOV-009, ADV-MOV-010, ADV-MOV-007
#[test]
fn a_flight_passes_over_obstacles_and_water_and_ends_only_on_land() {
    // §7: a flight passes blocked tiles and water, a water walk plain water only, a walk neither;
    // a move ends only where the hero may stop (D-25, batch E5's E5-7: no path onto a tree or
    // water). The fly price 100 from the obstacles and the water, the lesser from grass.
    let rules = hero_rules(true);
    let rows = ["gBB~~gg"];
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    let (_, events) = fly(&mut state, &rules, &flyer(), &row(5)).unwrap();
    assert_eq!(at(&state), (p(5, 0), 800));
    let steps = events
        .iter()
        .filter(|e| matches!(e.kind, AdventureEventKind::HeroStepped { .. }))
        .count();
    assert_eq!(steps, 5);
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    for (end, step) in [(2, 1), (3, 2), (4, 3)] {
        assert_eq!(
            fly(&mut state, &rules, &flyer(), &row(end)),
            Err(AdventureCommandError::NoStop { step })
        );
    }
    // A walk and a water walk stop at the obstacle.
    let blocked = Err(AdventureCommandError::Blocked {
        step: 0,
        error: StandError::Blocked,
    });
    assert_eq!(fly(&mut state, &rules, &[], &row(1)).map(|_| ()), blocked);
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &row(1)).map(|_| ()),
        blocked
    );
}

// covers: ADV-MOV-010
#[test]
fn a_water_walk_crosses_plain_water_and_lands_on_the_far_shore() {
    // Batch E5's E5-5 (Boots of Levitation): across the lake 450, the sand's 150 onto the water
    // and 100 a step after; no stop on the water; water an object blocks is not walked.
    let rules = hero_rules(true);
    let mut state = flight_world(&rules, &["s~~~s"], p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &row(3)),
        Err(AdventureCommandError::NoStop { step: 2 })
    );
    fly(&mut state, &rules, &water_walker(), &row(4)).unwrap();
    assert_eq!(at(&state), (p(4, 0), 850));
    // Without the levels, water is no land (ADV-MOV-007).
    let mut state = flight_world(&rules, &["s~~~s"], p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &[], &row(1)),
        Err(AdventureCommandError::Blocked {
            step: 0,
            error: StandError::Terrain
        })
    );
    // An obstacle on the water: a flight passes it, a water walk does not.
    let mut setup = world(&["g~~g"], 1, vec![hero_at(1, 0, p(0, 0), &[PEASANT])]);
    setup.map.objects.push(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: p(1, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::default(),
        object_type: None,
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Default::default(),
        owner: None,
    });
    let mut state = crate::testing::started(&rules, &setup).unwrap();
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &row(3)),
        Err(AdventureCommandError::Blocked {
            step: 0,
            error: StandError::Blocked
        })
    );
    fly(&mut state, &rules, &flyer(), &row(3)).unwrap();
    assert_eq!(at(&state).0, p(3, 0));
}

/// A level-1 flyer's store (the fly price 140: the lesser 100 from a free grass tile, 140 from a
/// blocked one or water, so that a hidden tile's price tells what the flight read there).
fn slow_flyer() -> Vec<Arc<HeroDetails>> {
    store(&[(FLYING, 1)])
}

/// [`flight_world`] with red's hero 2 on (15, 0) as well, so that red has explored the columns
/// 0 to 5 and 10 to 15 of every row and the four between are hidden (radius 5).
fn strip_world(rules: &(Ruleset, AdventureRuleset), rows: &[&str], at: Pos) -> AdventureState {
    flight_world(rules, rows, at, vec![hero_at(2, 0, p(15, 0), &[PEASANT])])
}

/// The `HeroStepped` events among `events`.
fn stepped(events: &[AdventureEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e.kind, AdventureEventKind::HeroStepped { .. }))
        .count()
}

/// The points red's hero 1 would have left on `pos` by the reachable-tiles query with `store`.
fn left_on(
    state: &AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    pos: Pos,
) -> Option<u32> {
    let reach = state.reach(&rules.0, &rules.1, store, HeroId::new(1));
    reach.unwrap().points_left(pos)
}

// covers: ADV-MOV-009, ADV-MOV-008
#[test]
fn a_flight_passes_over_unexplored_tiles_but_never_stops_there() {
    // ADV-QUIRK-15 (increment 15's design note §11.1): in both settings a flight passes over a
    // tile its player has not explored and never stops there (batch E5's E5-9, E15's E15-13);
    // the hero has explored up to (5, 0), the obstacles and the grass beyond are hidden. Off the
    // map: as a walk.
    for faithful in [true, false] {
        let rules = hero_rules(faithful);
        let mut state = flight_world(&rules, &["ggggBBBBBBgggggg"], p(0, 0), vec![]);
        assert_eq!(
            fly(&mut state, &rules, &flyer(), &row(11)),
            Err(AdventureCommandError::NoStop { step: 10 })
        );
        let reach = state
            .reach(&rules.0, &rules.1, &flyer(), HeroId::new(1))
            .unwrap();
        let tiles: Vec<Pos> = reach.tiles().map(|(pos, _)| pos).collect();
        assert_eq!(tiles, vec![p(1, 0), p(2, 0), p(3, 0)]);
        assert_eq!(
            fly(&mut state, &rules, &flyer(), &[p(0, 1)]),
            Err(AdventureCommandError::Blocked {
                step: 0,
                error: StandError::Outside
            })
        );
    }
}

// covers: ADV-MOV-009, ADV-MOV-008, ADV-MOV-010
#[test]
fn a_flight_over_a_hidden_strip_reads_it_or_assumes_a_pass() {
    // ADV-QUIRK-15 on (the original, batch E15's E15-13): the hidden strip priced as it is, the
    // tree at (7, 0) at the fly price and the grass at the lesser walk's: 7 × 100 + 140 + 2 × 100.
    // Off (the compromise): every hidden tile priced as a blocked one, 6 × 100 + 4 × 140. Neither
    // a walk nor a water walk enters the strip (D-78, batch E15's E15-14: over hidden water
    // neither).
    let rows = ["gggggggBgggggggg"];
    for (faithful, left) in [(true, 260), (false, 140)] {
        let rules = hero_rules(faithful);
        let mut state = strip_world(&rules, &rows, p(0, 0));
        assert_eq!(left_on(&state, &rules, &slow_flyer(), p(10, 0)), Some(left));
        let (outcome, events) = fly(&mut state, &rules, &slow_flyer(), &row(10)).unwrap();
        assert_eq!((outcome.dropped, stepped(&events)), (0, 10));
        assert_eq!(at(&state), (p(10, 0), left));
        let mut state = strip_world(&rules, &["gggggg~~~~gggggg"], p(0, 0));
        for store in [vec![], water_walker()] {
            assert_eq!(
                fly(&mut state, &rules, &store, &row(10)),
                Err(AdventureCommandError::Unexplored { step: 5 })
            );
        }
    }
}

// covers: ADV-MOV-009, ADV-MOV-008
#[test]
fn a_hidden_rock_refuses_the_flight_or_stops_it_on_its_last_stop() {
    // ADV-QUIRK-15 on: the hidden rock at (8, 0) refused, so the query reaches nothing beyond it.
    // Off: the path is offered and accepted over what red knows; the step onto the rock is not
    // made, the move ends on (5, 0), the last stop node, charged its five steps; the passes over
    // (6, 0) and (7, 0) are undone, free, their reveals kept (decision 407), the rest dropped.
    let rows = ["gggggggg#ggggggg"];
    let rules = hero_rules(true);
    let mut state = strip_world(&rules, &rows, p(0, 0));
    assert_eq!(left_on(&state, &rules, &slow_flyer(), p(10, 0)), None);
    assert_eq!(
        fly(&mut state, &rules, &slow_flyer(), &row(10)),
        Err(AdventureCommandError::Blocked {
            step: 7,
            error: StandError::Terrain
        })
    );
    let rules = hero_rules(false);
    let mut state = strip_world(&rules, &rows, p(0, 0));
    assert_eq!(left_on(&state, &rules, &slow_flyer(), p(10, 0)), Some(140));
    assert!(!state.is_explored(RED, p(8, 0)));
    let (outcome, events) = fly(&mut state, &rules, &slow_flyer(), &row(10)).unwrap();
    assert_eq!(
        outcome,
        AdventureOutcome {
            dropped: 5,
            ..AdventureOutcome::default()
        }
    );
    assert_eq!(stepped(&events), 5);
    assert_eq!(at(&state), (p(5, 0), 800));
    assert!((6..=9).all(|x| state.is_explored(RED, p(x, 0))));
    // Now known, the rock ends the flight's reach as on.
    assert_eq!(left_on(&state, &rules, &slow_flyer(), p(10, 0)), None);
}

// covers: ADV-MOV-009, ADV-MOV-008
#[test]
fn a_flight_stopped_before_any_stop_stays_and_keeps_its_points() {
    // Off: over the known obstacles (passes) and the hidden grass onto the hidden rock: no stop
    // node before it, so the hero stays on its tile with all its points, the whole path dropped,
    // no step told; what the passes revealed stays, the rock's tile among it.
    let rules = hero_rules(false);
    let mut state = strip_world(&rules, &["gBBBBBgg#ggggggg"], p(0, 0));
    assert_eq!(left_on(&state, &rules, &flyer(), p(10, 0)), Some(300));
    let (outcome, events) = fly(&mut state, &rules, &flyer(), &row(10)).unwrap();
    assert_eq!((outcome.dropped, stepped(&events)), (10, 0));
    assert_eq!(at(&state), (p(0, 0), 1300));
    assert!((6..=8).all(|x| state.is_explored(RED, p(x, 0))));
}

// covers: ADV-MOV-009, ADV-MOV-008, ADV-OBJ-004
#[test]
fn a_flight_off_a_hidden_closed_top_lands_above_it() {
    // A chart not visited from above at (9, 1), hidden: the step up off its tile onto (10, 0)
    // keeps its place (0x4B2693, F4), so the path ending there is walked whole in both profiles:
    // with `ADV-QUIRK-15` on the step reads the hidden chart, off it reads nothing and is checked
    // once the walk has revealed the chart (a stop there all the same).
    let rows = ["gggggggggggggggg", "gggggggggCgggggg"];
    let path = [
        p(1, 1),
        p(2, 1),
        p(3, 1),
        p(4, 1),
        p(5, 1),
        p(6, 1),
        p(7, 1),
        p(8, 1),
        p(9, 1),
        p(10, 0),
    ];
    for faithful in [true, false] {
        let rules = hero_rules(faithful);
        let mut state = strip_world(&rules, &rows, p(0, 1));
        fly(&mut state, &rules, &slow_flyer(), &path).unwrap();
        assert_eq!(at(&state).0, p(10, 0), "{faithful}");
    }
}

// covers: ADV-MOV-009, ADV-MON-006
#[test]
fn a_flight_stopped_on_a_guarded_tile_meets_its_guard() {
    // Off: the move ends on (5, 0), which the monster on (5, 1) guards: a flyer at its move's
    // end there meets it (as at an event's stop, 0x48147D), though it flew on over the tile.
    let rows = ["gggggggg#ggggggg", "gggggMgggggggggg"];
    let rules = hero_rules(false);
    let mut state = strip_world(&rules, &rows, p(0, 0));
    let (outcome, _) = fly(&mut state, &rules, &slow_flyer(), &row(10)).unwrap();
    assert_eq!(at(&state).0, p(5, 0));
    assert_eq!(outcome.dropped, 5);
    let met = AdventureOutcome {
        dropped: 0,
        ..outcome
    };
    assert_ne!(met, AdventureOutcome::default());
}

// covers: ADV-MOV-009, ADV-OBJ-003, ADV-VIS-005
#[test]
fn a_flight_visits_only_at_its_end_and_from_a_stop() {
    // §7: a flight passes over a pile without the visit, visits it as its last step from a tile it
    // may stop on (the visit from the tile before, ADV-OBJ-003), never from a tile it only passes
    // over; an entered object (a tower) is visited from any node; batch E5's E5-11: a flight
    // passes over a border gate without its key. A water walk visits from a stop only.
    let rules = hero_rules(true);
    let rows = ["gPgBPg~OgX~Pg"];
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    // Over the pile: no visit, the pile stays.
    let (outcome, _) = fly(&mut state, &rules, &flyer(), &row(2)).unwrap();
    assert_eq!(outcome, AdventureOutcome::default());
    assert_eq!(at(&state), (p(2, 0), 1100));
    // From (2, 0) over the obstacle onto the pile: a visit from a pass, refused.
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &[p(3, 0), p(4, 0)]),
        Err(AdventureCommandError::NoStop { step: 1 })
    );
    // The pile beside (0, 0), from a stop: visited, the hero stays.
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    let (outcome, _) = fly(&mut state, &rules, &flyer(), &[p(1, 0)]).unwrap();
    assert!(!outcome.gains.is_empty());
    assert_eq!(at(&state), (p(0, 0), 1200));
    // Over the water onto the tower: entered from a pass.
    let mut state = flight_world(&rules, &rows, p(5, 0), vec![]);
    fly(&mut state, &rules, &flyer(), &[p(6, 0), p(7, 0)]).unwrap();
    assert_eq!(at(&state).0, p(7, 0));
    // Over the gate without its key and over the water, onto the pile from a pass: refused; to
    // the land beyond: landed.
    let mut state = flight_world(&rules, &rows, p(8, 0), vec![]);
    let path = [p(9, 0), p(10, 0), p(11, 0)];
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &path),
        Err(AdventureCommandError::NoStop { step: 2 })
    );
    let path = [p(9, 0), p(10, 0), p(11, 0), p(12, 0)];
    fly(&mut state, &rules, &flyer(), &path).unwrap();
    assert_eq!(at(&state).0, p(12, 0));
    // A water walk: onto the tower from the water (entered), onto a pile from the water refused.
    let mut state = flight_world(&rules, &rows, p(5, 0), vec![]);
    fly(&mut state, &rules, &water_walker(), &[p(6, 0), p(7, 0)]).unwrap();
    assert_eq!(at(&state).0, p(7, 0));
    let mut state = flight_world(&rules, &["g~P"], p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &[p(1, 0), p(2, 0)]),
        Err(AdventureCommandError::NoStop { step: 1 })
    );
    // A gate whose key the owner holds is a free tile, stopped on.
    let mut state = flight_world(&rules, &rows, p(8, 0), vec![]);
    state.give_key(RED, 0);
    fly(&mut state, &rules, &flyer(), &[p(9, 0)]).unwrap();
    assert_eq!(at(&state).0, p(9, 0));
}

// covers: ADV-MOV-009, ADV-MOV-010, GAM-MET-001
#[test]
fn a_flight_passes_objects_whose_visit_is_not_built_and_heroes() {
    // §7: an object's visitable tile no visit is built for (`V`, a town's `T`) a flight passes
    // and a water walk does not enter (as a walk, `Visit`); another hero is visited from a stop
    // (a meeting with an own one, E08 T50; a battle with another player's) and passed by a
    // flight.
    let rules = hero_rules(true);
    let rows = ["gVTgggg"];
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &row(1)),
        Err(AdventureCommandError::Visit { step: 0 })
    );
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &row(2)),
        Err(AdventureCommandError::NoStop { step: 1 })
    );
    fly(&mut state, &rules, &flyer(), &row(3)).unwrap();
    assert_eq!(at(&state).0, p(3, 0));
    // Heroes: red's 2 on (4, 0), blue's 3 on (6, 0).
    let others = vec![
        hero_at(2, 0, p(4, 0), &[PEASANT]),
        hero_at(3, 1, p(6, 0), &[PEASANT]),
    ];
    let rows = ["gggggggg"];
    for store in [water_walker(), flyer()] {
        let mut state = flight_world(&rules, &rows, p(3, 0), others.clone());
        let (outcome, _) = fly(&mut state, &rules, &store, &[p(4, 0)]).unwrap();
        let meeting = Meeting {
            visitor: HeroId::new(1),
            visited: HeroId::new(2),
        };
        assert_eq!(outcome.meeting, Some(meeting));
        assert_eq!(at(&state).0, p(3, 0));
    }
    let mut state = flight_world(&rules, &rows, p(3, 0), others.clone());
    // Over the own hero onto (5, 0), then over the blue hero to (7, 0).
    fly(&mut state, &rules, &flyer(), &[p(4, 0), p(5, 0)]).unwrap();
    fly(&mut state, &rules, &flyer(), &[p(6, 0), p(7, 0)]).unwrap();
    assert_eq!(at(&state).0, p(7, 0));
    // From a stop, the blue hero is visited: a battle; from over the own hero, refused.
    let mut state = flight_world(&rules, &rows, p(3, 0), others.clone());
    let (outcome, _) = fly(&mut state, &rules, &flyer(), &[p(4, 0), p(5, 0), p(6, 0)]).unwrap();
    assert!(outcome.battle.is_some());
    assert_eq!(at(&state).0, p(5, 0));
    let blue = vec![hero_at(3, 1, p(4, 0), &[PEASANT])];
    let mut state = flight_world(&rules, &["ggg~ggg"], p(2, 0), blue);
    for store in [water_walker(), flyer()] {
        assert_eq!(
            fly(&mut state, &rules, &store, &[p(3, 0), p(4, 0)]),
            Err(AdventureCommandError::NoStop { step: 1 })
        );
    }
}

// covers: ADV-MOV-009, ADV-MON-006
#[test]
fn a_flight_meets_a_guard_only_where_it_ends() {
    // §7, the original's search (0x56BBCE) and move (0x48147D): a flight goes on over guarded
    // tiles and a monster's tile, the guard visiting only at its last tile; a walk and a water
    // walk end on the first guarded tile. The monster on (2, 0) guards (1, 0) and (3, 0).
    let rules = hero_rules(true);
    let rows = ["ggMgg"];
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    let (outcome, _) = fly(&mut state, &rules, &flyer(), &row(4)).unwrap();
    assert_eq!(outcome, AdventureOutcome::default());
    assert_eq!(at(&state), (p(4, 0), 900));
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    let (outcome, _) = fly(&mut state, &rules, &flyer(), &row(3)).unwrap();
    assert_ne!(outcome, AdventureOutcome::default());
    assert_eq!(at(&state).0, p(3, 0));
    for store in [Vec::new(), water_walker()] {
        let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
        assert_eq!(
            fly(&mut state, &rules, &store, &row(2)),
            Err(AdventureCommandError::PastVisit { step: 1 })
        );
        let reach = state
            .reach(&rules.0, &rules.1, &store, HeroId::new(1))
            .unwrap();
        assert_eq!(reach.points_left(p(1, 0)), Some(1200));
        assert_eq!(reach.points_left(p(3, 0)), None);
    }
    let reach = state_reach(
        &flight_world(&rules, &rows, p(0, 0), vec![]),
        &rules,
        &flyer(),
    );
    assert_eq!(reach.points_left(p(4, 0)), Some(900));
    assert_eq!(reach.path(p(4, 0)), Some(row(4)));
    // The monster's tile: visited from (1, 0), a stop; passed over.
    assert_eq!(reach.points_left(p(2, 0)), Some(1100));
    assert_eq!(reach.path(p(2, 0)), Some(row(2)));
}

/// The reachable tiles of red's hero 1 with `store`.
fn state_reach(
    state: &AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
) -> crate::reach::Reach {
    state
        .reach(&rules.0, &rules.1, store, HeroId::new(1))
        .unwrap()
}

// covers: ADV-MOV-009, ADV-MOV-010, ADV-OBJ-004
#[test]
fn a_flight_up_off_a_closed_top_lands_where_the_tile_allows() {
    // §7 (the original's search): a step up off the visitable tile of an object not visited from
    // above (a chart) is a flight's only, never a water walk's, and keeps its place
    // (`pathfinder_up_off_entrance` 0x4B2693, F4; E08's §3.1 point 3 had it a pass alone): the
    // flight lands on a free tile there; a step down onto it never, flying or not; rock never.
    let rules = hero_rules(true);
    let rows = ["g#g", "gCg", "ggg"];
    let mut state = flight_world(&rules, &rows, p(0, 1), vec![]);
    // Over the chart (passed, not entered), up off it: onto rock never, onto grass a stop.
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &[p(1, 1), p(1, 0)]),
        Err(AdventureCommandError::Blocked {
            step: 1,
            error: StandError::Terrain
        })
    );
    fly(&mut state, &rules, &flyer(), &[p(1, 1), p(2, 0)]).unwrap();
    assert_eq!(at(&state).0, p(2, 0));
    let mut state = flight_world(&rules, &rows, p(0, 1), vec![]);
    fly(&mut state, &rules, &flyer(), &[p(1, 1), p(2, 0), p(2, 1)]).unwrap();
    assert_eq!(at(&state).0, p(2, 1));
    // From above onto it: never.
    let mut state = flight_world(&rules, &rows, p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &[p(1, 1)]),
        Err(AdventureCommandError::FromAbove { step: 0 })
    );
    // Standing on it after its visit: a water walk may not step up, a flight lands above it.
    let mut state = flight_world(&rules, &rows, p(0, 1), vec![]);
    fly(&mut state, &rules, &water_walker(), &[p(1, 1)]).unwrap();
    assert_eq!(
        fly(&mut state, &rules, &water_walker(), &[p(0, 0)]),
        Err(AdventureCommandError::FromAbove { step: 0 })
    );
    let reach = state_reach(&state, &rules, &flyer());
    assert!(reach.points_left(p(0, 0)).is_some());
    assert_eq!(reach.points_left(p(1, 0)), None);
    fly(&mut state, &rules, &flyer(), &[p(0, 0)]).unwrap();
    assert_eq!(at(&state).0, p(0, 0));
}

// covers: ADV-MOV-009, ADV-MOV-010, ADV-MOV-008
#[test]
fn the_query_reports_where_a_flight_or_a_water_walk_may_stop() {
    // E08 T41: the destinations are the stop nodes, their paths over pass nodes, as `MoveHero`
    // takes them (the property test `the_query_and_move_hero_agree` covers the rest).
    let rules = hero_rules(true);
    let state = flight_world(&rules, &["gBB~~gg"], p(0, 0), vec![]);
    let reach = state_reach(&state, &rules, &flyer());
    let tiles: Vec<(Pos, u32)> = reach.tiles().collect();
    assert_eq!(tiles, vec![(p(5, 0), 800)]);
    assert_eq!(reach.path(p(5, 0)), Some(row(5)));
    assert_eq!(reach.path(p(3, 0)), None);
    assert_eq!(reach.points_left(p(0, 0)), Some(1300));
    let state = flight_world(&rules, &["s~~~s"], p(0, 0), vec![]);
    let reach = state_reach(&state, &rules, &water_walker());
    assert_eq!(reach.tiles().collect::<Vec<_>>(), vec![(p(4, 0), 850)]);
    assert_eq!(reach.path(p(4, 0)), Some(row(4)));
    // A walker's query from the same tile: none.
    assert_eq!(state_reach(&state, &rules, &[]).tiles().count(), 0);
}

// covers: ADV-MOV-009, ADV-MOV-006
#[test]
fn the_query_replaces_a_node_by_a_better_one_of_its_kind() {
    // As a walker's (`a_better_path_found_later_replaces_the_first`), a flight at level 1 (the
    // fly price 140): (2, 0) is first reached over the swamp at (1, 0) with 1300 − 140 − 140 =
    // 1020 points, then from the road at (1, 1) by a road diagonal with 1300 − 197 − 70 = 1033.
    let rules = hero_rules(false);
    let state = flight_world(&rules, &["wwG", "gGg"], p(0, 0), vec![]);
    let reach = state_reach(&state, &rules, &store(&[(FLYING, 1)]));
    assert_eq!(reach.points_left(p(2, 0)), Some(1033));
    assert_eq!(reach.path(p(2, 0)), Some(vec![p(1, 1), p(2, 0)]));
    // Rock: never, a flight included.
    let mut state = flight_world(&rules, &["g#g"], p(0, 0), vec![]);
    assert_eq!(
        fly(&mut state, &rules, &flyer(), &row(1)),
        Err(AdventureCommandError::Blocked {
            step: 0,
            error: StandError::Terrain
        })
    );
}

// covers: ADV-MOV-009, ADV-MOV-006
#[test]
fn a_flight_goes_as_far_as_its_points() {
    // 1300 points: five steps east and five back leave 300, three more steps of 100; the third
    // leaves 0, and no fourth is paid.
    let rules = hero_rules(true);
    let mut state = flight_world(&rules, &["gggggggggggg"], p(0, 0), vec![]);
    fly(&mut state, &rules, &flyer(), &row(5)).unwrap();
    let back: Vec<Pos> = (0..5).rev().map(|x| p(x, 0)).collect();
    fly(&mut state, &rules, &flyer(), &back).unwrap();
    assert_eq!(at(&state), (p(0, 0), 300));
    let reach = state_reach(&state, &rules, &flyer());
    assert_eq!(reach.points_left(p(3, 0)), Some(0));
    assert_eq!(reach.points_left(p(4, 0)), None);
}

/// `FlyTo` of red's hero 1 along `path`, stopped after its step `stop`, with `store`: the outcome
/// and the events, or the error (nothing then changed or told).
fn fly_to(
    state: &mut AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    (path, stop): (&[Pos], usize),
) -> Result<(AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError> {
    let before = state.clone();
    let mut events = Vec::new();
    let command = AdventureCommand::FlyTo {
        hero: HeroId::new(1),
        path: path.to_vec(),
        stop: u32::try_from(stop).unwrap(),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let result = state.apply(&rules.0, &rules.1, store, turn, &command, &mut events);
    if result.is_err() {
        assert!(events.is_empty() && *state == before);
    }
    result.map(|outcome| (outcome, events))
}

/// The outcome of a walk stopped `dropped` steps short of its path's end, nothing met.
fn stopped(dropped: usize) -> AdventureOutcome {
    AdventureOutcome {
        dropped,
        ..AdventureOutcome::default()
    }
}

// covers: ADV-MOV-016, ADV-MON-006
#[test]
fn a_flight_stopped_beside_a_monster_is_attacked_only_with_the_flag_off() {
    // The monster on (2, 0) guards (1, 0) and (3, 0): a move onto (1, 0) meets it; a flight to
    // (4, 0) stopped there does not (`ADV-QUIRK-72` on), and flies on; off, the stop is the
    // move's end. Nothing past the stop is entered or told.
    for faithful in [true, false] {
        let rules = hero_rules(faithful);
        let mut state = flight_world(&rules, &["ggMggg"], p(0, 0), vec![]);
        let mut moved = state.clone();
        let whole = fly(&mut moved, &rules, &flyer(), &row(1)).unwrap();
        assert_ne!(whole.0, AdventureOutcome::default());
        let flown = fly_to(&mut state, &rules, &flyer(), (&row(4), 0)).unwrap();
        assert_eq!((&state, &flown.1), (&moved, &whole.1), "{faithful}");
        assert_eq!(at(&state), (p(1, 0), 1200));
        let attacked = AdventureOutcome {
            dropped: 3,
            ..whole.0
        };
        let end = if faithful { stopped(3) } else { attacked };
        assert_eq!(flown.0, end, "{faithful}");
        if faithful {
            let on = [p(2, 0), p(3, 0), p(4, 0)];
            let on = fly_to(&mut state, &rules, &flyer(), (&on, 1)).unwrap();
            assert_eq!((on.0, at(&state)), (stopped(1), (p(3, 0), 1000)));
        }
    }
}

// covers: ADV-MOV-016, ADV-MON-006
#[test]
fn a_flight_stops_only_where_a_walk_that_goes_on_may() {
    // ADV-Q78: the stop is a stopped walk's, so there is none where no walk could go on: the
    // hero's last points beside a monster are its guard's, as its move's.
    let rules = hero_rules(true);
    // A level-1 flyer on sand: 140 a step (150 walked), 197 a diagonal; 250 points leave 110 on
    // (1, 1), beside the monster on (2, 1), and pay no step off it.
    let mut state = flight_world(&rules, &["ssss", "ssMs", "ssss"], p(0, 1), vec![]);
    state.heroes[0].movement = 250;
    let onto = p(1, 1);
    let mut attacked = state.clone();
    let (outcome, _) = fly(&mut attacked, &rules, &slow_flyer(), &[onto]).unwrap();
    assert_ne!(outcome, AdventureOutcome::default());
    assert_eq!(at(&attacked), (onto, 110));
    assert_eq!(
        fly_to(&mut state, &rules, &slow_flyer(), (&[onto], 0)),
        Err(AdventureCommandError::NoStop { step: 0 })
    );
    for next in [
        p(1, 0),
        p(2, 0),
        p(2, 1),
        p(2, 2),
        p(1, 2),
        p(0, 2),
        p(0, 1),
        p(0, 0),
    ] {
        let refused = fly_to(&mut state, &rules, &slow_flyer(), (&[onto, next], 0));
        assert!(
            matches!(
                refused,
                Err(AdventureCommandError::TooFewPoints {
                    step: 1,
                    points: 110,
                    ..
                })
            ),
            "{next:?}: {refused:?}"
        );
    }
    // An islet, (2, 0) with the monster on (3, 0), two steps from the shore and four from the
    // next: with 390 points no walk goes on from it but to the monster, which is its fight.
    let mut state = flight_world(&rules, &["g~gM~~g"], p(0, 0), vec![]);
    state.heroes[0].movement = 390;
    let back = [p(1, 0), p(2, 0), p(1, 0), p(0, 0)];
    for path in [&row(6)[..], &back] {
        assert!(matches!(
            fly_to(&mut state, &rules, &flyer(), (path, 1)),
            Err(AdventureCommandError::TooFewPoints { step: 3, .. })
        ));
    }
    let mut moved = state.clone();
    let fight = fly(&mut moved, &rules, &flyer(), &row(3)).unwrap();
    assert_ne!(fight.0, AdventureOutcome::default());
    let flown = fly_to(&mut state, &rules, &flyer(), (&row(3), 1)).unwrap();
    assert_eq!((flown, state), (fight, moved));
}

// covers: ADV-MOV-016, ADV-MOV-013
#[test]
fn a_flight_stopped_over_water_goes_on_to_the_next_stop_and_one_before_a_visit_visits() {
    // A walk's stop (ADV-MOV-013): over the obstacles and the water on to (4, 0); beside the pile
    // the walk's last step is the one onto (1, 0), whose visit ends it.
    let rules = hero_rules(true);
    let mut state = flight_world(&rules, &["gBB~ggg"], p(0, 0), vec![]);
    let (outcome, events) = fly_to(&mut state, &rules, &flyer(), (&row(5), 0)).unwrap();
    assert_eq!((outcome, stepped(&events)), (stopped(1), 4));
    assert_eq!(at(&state), (p(4, 0), 900));
    let mut state = flight_world(&rules, &["ggPg"], p(0, 0), vec![]);
    let (outcome, _) = fly_to(&mut state, &rules, &flyer(), (&row(2), 0)).unwrap();
    assert!(!outcome.gains.is_empty());
    assert_eq!(at(&state), (p(1, 0), 1100));
}

// covers: ADV-MOV-016
#[test]
fn a_flight_with_a_stop_is_refused_as_its_walk_and_for_a_hero_that_does_not_fly() {
    let rules = hero_rules(true);
    let mut state = flight_world(&rules, &["ggg#", "gggg"], p(0, 0), vec![]);
    state.heroes[0].movement = 100;
    // No stop short of the path's end.
    for (path, stop) in [(0, 0), (1, 0), (2, 1), (2, 2), (2, u32::MAX as usize)] {
        assert_eq!(
            fly_to(&mut state, &rules, &flyer(), (&row(path), stop)),
            Err(AdventureCommandError::NoStop { step: stop })
        );
    }
    // `Walk`'s refusals, of the steps past the stop too.
    for (path, error) in [
        (
            vec![p(2, 0), p(1, 0)],
            AdventureCommandError::NotNeighbour { step: 0 },
        ),
        (
            row(2),
            AdventureCommandError::TooFewPoints {
                step: 1,
                cost: 100,
                points: 0,
            },
        ),
    ] {
        let refused = fly_to(&mut state, &rules, &flyer(), (&path, 0));
        assert_eq!(refused, Err(error));
    }
    // A walker, a water walker and a flyer in a boat do not fly; another player's hero is its
    // owner's to move.
    let refused = Err(AdventureCommandError::NotFlying);
    for store in [Vec::new(), water_walker()] {
        assert_eq!(fly_to(&mut state, &rules, &store, (&row(2), 0)), refused);
    }
    state.heroes[0].boat = Some(0);
    assert_eq!(fly_to(&mut state, &rules, &flyer(), (&row(2), 0)), refused);
    state.heroes[0].owner = PlayerId::new(1);
    assert_eq!(
        fly_to(&mut state, &rules, &flyer(), (&row(2), 0)),
        Err(AdventureCommandError::NotYourHero(HeroId::new(1)))
    );
}

// covers: ADV-MOV-016, ADV-MOV-008
#[test]
fn a_flight_stopped_before_the_unexplored_tells_nothing_of_it() {
    // `ADV-QUIRK-15` off, the strip 6 to 9 hidden: stopped on (2, 0) the flight is the same with
    // and without the hidden rock on its way, and neither reveals it; stopped past it, the rock
    // cuts it as it cuts a move (decision 407).
    let rules = hero_rules(false);
    let near = |rows: &[&str], stop| {
        let mut state = strip_world(&rules, rows, p(0, 0));
        let flown = fly_to(&mut state, &rules, &slow_flyer(), (&row(10), stop)).unwrap();
        (flown, state)
    };
    let (rock, grass) = (["gggggggg#ggggggg"], ["gggggggggggggggg"]);
    let (flown, state) = near(&rock, 1);
    assert_eq!((&flown.0, at(&state).0), (&stopped(8), p(2, 0)));
    assert!(!state.is_explored(RED, p(8, 0)));
    let (over, past) = near(&grass, 1);
    assert_eq!((flown, at(&state)), (over, at(&past)));
    let mut moved = strip_world(&rules, &rock, p(0, 0));
    let cut = fly(&mut moved, &rules, &slow_flyer(), &row(10)).unwrap();
    assert_eq!((at(&moved).0, cut.0.dropped), (p(5, 0), 5));
    assert_eq!(near(&rock, 7), (cut, moved));
}
