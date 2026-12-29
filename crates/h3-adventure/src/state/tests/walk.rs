//! Tests of a walk streamed step by step and stopped (F5; GAM-DEC-014, GAM-SYS-004, ADV-MOV-013,
//! `ADV-QUIRK-72`): `Walk` takes its plan's first step and holds the rest; the steps and the end
//! leave what `MoveHero` leaves (also checked after every accepted move of the flight, sea,
//! event and command tests: `testing::walks_as_it_moved`); a stop ends on a stop node, taking the
//! steps over water or objects up to it, visits nothing, and lets a flyer's guard attack only
//! with the flag off.

use alloc::sync::Arc;

use h3_heroes::HeroDetails;

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};
use crate::testing::{
    FLYING, PEASANT, hero_at, hero_details, hero_rules, started, stream, walks_as_it_moved, world,
};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(1);

type Rules = (Ruleset, AdventureRuleset);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

fn row(x: u16) -> Vec<Pos> {
    (1..=x).map(|x| p(x, 0)).collect()
}

/// Hero 1 an Expert flyer (`flies`) or without details.
fn store(flies: bool) -> Vec<Arc<HeroDetails>> {
    let skills: &[(h3_content::SkillId, u8)] = if flies { &[(FLYING, 3)] } else { &[] };
    vec![Arc::new(hero_details(&[])), Arc::new(hero_details(skills))]
}

/// Red's hero 1 (peasants: 1300 points) on (0, 0) of `rows`.
fn state(rules: &Rules, rows: &[&str]) -> AdventureState {
    started(
        rules,
        &world(rows, 1, vec![hero_at(1, 0, p(0, 0), &[PEASANT])]),
    )
    .unwrap()
}

/// `Walk` of red's hero 1 along `path`: the outcome and the events, or the error (the state then
/// unchanged).
fn walk(
    state: &mut AdventureState,
    rules: &Rules,
    heroes: &[Arc<HeroDetails>],
    path: &[Pos],
) -> Result<(AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError> {
    let before = state.clone();
    let mut events = Vec::new();
    let command = AdventureCommand::Walk {
        hero: HERO,
        path: path.to_vec(),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let result = state.apply(&rules.0, &rules.1, heroes, turn, &command, &mut events);
    if result.is_err() {
        assert!(events.is_empty() && *state == before);
    }
    result.map(|outcome| (outcome, events))
}

/// The hero's tile and points.
fn at(state: &AdventureState) -> (Pos, u32) {
    let hero = state.hero(HERO).unwrap();
    (hero.pos, hero.movement)
}

/// The points of a move asked, step by step.
fn lefts(
    moved: Result<MovePoints, AdventureCommandError>,
) -> Result<Vec<u32>, AdventureCommandError> {
    moved.map(|moved| {
        (0..moved.len())
            .filter_map(|step| moved.left(step))
            .collect()
    })
}

/// The points each `HeroStepped` of `events` tells.
fn points(events: &[AdventureEvent]) -> Vec<Option<u32>> {
    events
        .iter()
        .filter_map(|e| match e.kind {
            AdventureEventKind::HeroStepped { points, .. } => Some(points),
            _ => None,
        })
        .collect()
}

// covers: GAM-DEC-014, GAM-SYS-004
#[test]
fn a_walk_takes_its_first_step_and_holds_the_rest() {
    let rules = hero_rules(true);
    let rows = ["ggggg"];
    let heroes = store(false);
    let mut state = state(&rules, &rows);
    let (outcome, events) = walk(&mut state, &rules, &heroes, &row(4)).unwrap();
    let held = outcome.walk.clone().unwrap();
    assert_eq!(
        outcome,
        AdventureOutcome {
            walk: Some(Arc::clone(&held)),
            ..AdventureOutcome::default()
        }
    );
    assert_eq!(
        (held.hero(), held.path(), held.len()),
        (HERO, &row(4)[..], 4)
    );
    // The first step taken, its points told to red.
    assert_eq!(at(&state), (p(1, 0), 1200));
    assert_eq!(points(&events), [Some(1200)]);
    // The host's steps, then the end: nothing there.
    let context = (&rules.0, &rules.1, &heroes[..]);
    for (step, left) in [(1, 1100), (2, 1000), (3, 900)] {
        let mut told = Vec::new();
        state.walk_step(context, RED, &held, step, &mut told);
        assert_eq!(at(&state), (p(u16::try_from(step).unwrap() + 1, 0), left));
        assert_eq!(points(&told), [Some(left)]);
    }
    let end = state.walk_end(
        context,
        RED,
        &held,
        (Weekday::FIRST, &mut stream()),
        &mut Vec::new(),
    );
    assert_eq!(end, AdventureOutcome::default());
    // A step past the walk's, or of a hero no longer on the map, does nothing.
    let before = state.clone();
    state.walk_step(context, RED, &held, 4, &mut Vec::new());
    let mut gone = before.clone();
    gone.heroes.clear();
    let after = gone.clone();
    gone.walk_step(context, RED, &held, 1, &mut Vec::new());
    let ended = gone.walk_end(
        context,
        RED,
        &held,
        (Weekday::FIRST, &mut stream()),
        &mut Vec::new(),
    );
    assert_eq!(
        (state, gone, ended),
        (before, after, AdventureOutcome::default())
    );
}

// covers: ADV-MOV-005, ADV-MOV-006
#[test]
fn the_move_s_points_are_moveheros_from_any_points_and_name_the_step_they_do_not_pay() {
    let rules = hero_rules(true);
    let heroes = store(false);
    let mut state = state(&rules, &["ggggg", "ggggg"]);
    let context = (&rules.0, &rules.1, &heroes[..]);
    // From the hero's own points: each step's points as `MoveHero` tells them.
    let own = state.hero(HERO).unwrap().movement;
    let points = lefts(state.move_points(context, (RED, HERO), &row(4), own));
    let mut told = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: row(4),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    state
        .clone()
        .apply(&rules.0, &rules.1, &heroes, turn, &command, &mut told)
        .unwrap();
    let told: Vec<_> = self::points(&told).into_iter().flatten().collect();
    assert_eq!(points, Ok(told));
    assert_eq!(points, Ok(vec![1200, 1100, 1000, 900]));
    // From 250: 50 left after the second step drop to 0, so the third is not paid.
    assert_eq!(
        lefts(state.move_points(context, (RED, HERO), &row(4), 250)),
        Err(AdventureCommandError::TooFewPoints {
            step: 2,
            cost: 100,
            points: 0,
        })
    );
    // A diagonal priced at the points it starts from: 141 from 241, 100 from 141 (the
    // exception), whose 41 left drop to 0.
    let diagonal = [p(1, 1), p(2, 1)];
    assert_eq!(
        lefts(state.move_points(context, (RED, HERO), &diagonal, 241)),
        Ok(vec![100, 0])
    );
    assert_eq!(
        lefts(state.move_points(context, (RED, HERO), &diagonal, 141)),
        Err(AdventureCommandError::TooFewPoints {
            step: 1,
            cost: 100,
            points: 0,
        })
    );
    // `MoveHero`'s other errors; nothing written.
    let before = state.clone();
    assert_eq!(
        lefts(state.move_points(context, (RED, HERO), &[p(2, 0)], own)),
        Err(AdventureCommandError::NotNeighbour { step: 0 })
    );
    state.heroes[0].owner = PlayerId::new(1);
    assert_eq!(
        lefts(state.move_points(context, (RED, HERO), &row(1), own)),
        Err(AdventureCommandError::NotYourHero(HERO))
    );
    state.heroes[0].owner = RED;
    assert_eq!(state, before);
}

// covers: GAM-DEC-014
#[test]
fn a_walk_of_one_step_or_a_refused_path_is_moveheros() {
    let rules = hero_rules(true);
    let heroes = store(false);
    let mut state = state(&rules, &["ggg~"]);
    let (outcome, events) = walk(&mut state, &rules, &heroes, &row(1)).unwrap();
    assert_eq!(
        (outcome, points(&events)),
        (AdventureOutcome::default(), vec![Some(1200)])
    );
    assert_eq!(
        walk(&mut state, &rules, &heroes, &[p(2, 0), p(3, 0)]),
        Err(AdventureCommandError::Blocked {
            step: 1,
            error: StandError::Terrain,
        })
    );
    assert_eq!(
        walk(&mut state, &rules, &heroes, &[]),
        Err(AdventureCommandError::EmptyPath)
    );
}

// covers: ADV-MOV-013, GAM-DEC-014
#[test]
fn a_stop_ends_on_a_stop_node_going_on_over_water_and_objects() {
    // A flight over two obstacles and a water to grass (§7): the nodes after its steps 1 to 3
    // are passes, 4 and 5 stops.
    let rules = hero_rules(true);
    let heroes = store(true);
    let mut state = state(&rules, &["gBB~ggg"]);
    let (outcome, _) = walk(&mut state, &rules, &heroes, &row(5)).unwrap();
    let held = outcome.walk.unwrap();
    assert!(held.stands_after(0) && !held.stands_after(1) && !held.stands_after(3));
    assert!(held.stands_after(4) && held.stands_after(5));
    let context = (&rules.0, &rules.1, &heroes[..]);
    // Stopped over the first obstacle: the steps up to (4, 0) taken now, the walk short of its
    // end there with the points of its fourth step.
    let mut events = Vec::new();
    let taken = state.walk_on(context, RED, &held, 1, &mut events);
    assert_eq!((taken, at(&state)), (4, (p(4, 0), 900)));
    assert_eq!(points(&events), [Some(1100), Some(1000), Some(900)]);
    let stopped = state.walk_stopped(context, &held, taken);
    assert_eq!(
        stopped,
        AdventureOutcome {
            dropped: 1,
            ..AdventureOutcome::default()
        }
    );
    // On a stop node it ends where it stands, nothing taken.
    assert_eq!(state.walk_on(context, RED, &held, 4, &mut events), 4);
    assert_eq!(at(&state).0, p(4, 0));
    // A walker's every node is a stop.
    let walker = store(false);
    let mut state = self::state(&rules, &["gggg"]);
    let (outcome, _) = walk(&mut state, &rules, &walker, &row(2)).unwrap();
    let held = outcome.walk.unwrap();
    assert!(held.stands_after(1));
    let context = (&rules.0, &rules.1, &walker[..]);
    assert_eq!(state.walk_on(context, RED, &held, 1, &mut Vec::new()), 1);
}

// covers: ADV-MOV-013
#[test]
fn a_stop_whose_next_stop_is_the_last_step_ends_the_walk_whole() {
    let rules = hero_rules(true);
    let heroes = store(true);
    let mut state = state(&rules, &["gBB~~ggg"]);
    let moved = {
        let mut moved = state.clone();
        let command = AdventureCommand::MoveHero {
            hero: HERO,
            path: row(5),
        };
        let turn = (RED, Weekday::FIRST, &mut stream());
        moved
            .apply(&rules.0, &rules.1, &heroes, turn, &command, &mut Vec::new())
            .unwrap();
        moved
    };
    let (outcome, _) = walk(&mut state, &rules, &heroes, &row(5)).unwrap();
    let held = outcome.walk.unwrap();
    let context = (&rules.0, &rules.1, &heroes[..]);
    assert_eq!(
        state.walk_on(context, RED, &held, 1, &mut Vec::new()),
        held.len()
    );
    let end = state.walk_end(
        context,
        RED,
        &held,
        (Weekday::FIRST, &mut stream()),
        &mut Vec::new(),
    );
    assert_eq!((end, state), (AdventureOutcome::default(), moved));
}

// covers: ADV-MOV-013, ADV-MON-006
#[test]
fn a_flyer_stopped_on_a_guarded_tile_is_attacked_only_with_the_flag_off() {
    // The monster on (2, 0) guards (1, 0) and (3, 0); the flight to (4, 0) passes them, its
    // first step a stop on the guarded (1, 0) (ADV-QUIRK-72, A-67).
    for faithful in [true, false] {
        let rules = hero_rules(faithful);
        let heroes = store(true);
        let mut state = state(&rules, &["ggMggg"]);
        let (outcome, _) = walk(&mut state, &rules, &heroes, &row(4)).unwrap();
        let held = outcome.walk.unwrap();
        assert_eq!(at(&state).0, p(1, 0));
        let context = (&rules.0, &rules.1, &heroes[..]);
        assert_eq!(state.walk_on(context, RED, &held, 1, &mut Vec::new()), 1);
        let stopped = state.walk_stopped(context, &held, 1);
        assert_eq!(stopped.dropped, 3);
        let unguarded = stopped
            == AdventureOutcome {
                dropped: 3,
                ..AdventureOutcome::default()
            };
        assert_eq!(unguarded, faithful, "faithful: {faithful}");
    }
}

// covers: ADV-MOV-013, ADV-OBJ-003
#[test]
fn a_stopped_walk_visits_nothing() {
    // A walk toward the wood pile on (3, 0) visits it from (2, 0) at its end; stopped at (1, 0)
    // nothing is visited and the pile stays.
    let rules = hero_rules(true);
    let heroes = store(false);
    let fresh = state(&rules, &["gggPg"]);
    let mut state = fresh.clone();
    let (outcome, _) = walk(&mut state, &rules, &heroes, &row(3)).unwrap();
    let held = outcome.walk.unwrap();
    assert_eq!(held.len(), 2);
    let context = (&rules.0, &rules.1, &heroes[..]);
    let mut ended = state.clone();
    ended.walk_step(context, RED, &held, 1, &mut Vec::new());
    let end = ended.walk_end(
        context,
        RED,
        &held,
        (Weekday::FIRST, &mut stream()),
        &mut Vec::new(),
    );
    assert_eq!(end.moments.visit, Some(HERO));
    assert!(!end.gains.is_empty());
    let stopped = state.walk_stopped(context, &held, 1);
    assert_eq!(
        stopped,
        AdventureOutcome {
            dropped: 2,
            ..AdventureOutcome::default()
        }
    );
    assert!(state.visit_at(&rules.1, RED, p(3, 0)).is_some());
    // Stopped on (2, 0), after the walk's last step and before its visit (a step of its own).
    assert!(held.visits_from_beside());
    state.walk_step(context, RED, &held, 1, &mut Vec::new());
    assert_eq!(state.walk_on(context, RED, &held, 2, &mut Vec::new()), 2);
    assert_eq!(state.walk_stopped(context, &held, 2).dropped, 1);
    assert_eq!(at(&state).0, p(2, 0));
    assert!(state.visit_at(&rules.1, RED, p(3, 0)).is_some());
    // A step, then the visit: held too; the visit alone, or a walk to the tile beside, not.
    let mut near = fresh.clone();
    near.heroes[0].pos = p(1, 0);
    let to = [p(2, 0), p(3, 0)];
    let (outcome, _) = walk(&mut near.clone(), &rules, &heroes, &to).unwrap();
    let held = outcome.walk.unwrap();
    assert_eq!((held.len(), held.visits_from_beside()), (1, true));
    near.heroes[0].pos = p(2, 0);
    let (outcome, _) = walk(&mut near, &rules, &heroes, &to[1..]).unwrap();
    assert!(outcome.walk.is_none() && !outcome.gains.is_empty());
    let (outcome, _) = walk(&mut fresh.clone(), &rules, &heroes, &row(2)).unwrap();
    assert!(!outcome.walk.unwrap().visits_from_beside());
}

/// `MoveHero` of red's hero 1 along `path` from `state`, then the same walked from it
/// ([`walks_as_it_moved`]): the move's outcome.
fn moved_and_walked(
    state: &AdventureState,
    rules: &Rules,
    heroes: &[Arc<HeroDetails>],
    path: &[Pos],
) -> AdventureOutcome {
    let mut moved = state.clone();
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: path.to_vec(),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let outcome = moved
        .apply(&rules.0, &rules.1, heroes, turn, &command, &mut events)
        .unwrap();
    let after = (&moved, &outcome, &events[..]);
    let walked = (RED, HERO, Weekday::FIRST);
    walks_as_it_moved(state, (&rules.0, &rules.1, heroes), walked, path, after);
    outcome
}

// covers: GAM-DEC-014, ADV-SEA-002, GAM-BAT-004, GAM-MET-001
#[test]
fn a_walk_to_a_boat_or_a_hero_ends_as_the_move() {
    // Two steps to the empty boat on (2, 0): boarded at the end. Two steps toward blue's hero on
    // (3, 0) (a battle) and red's own on (3, 0) (a meeting), visited from (2, 0).
    let rules = hero_rules(true);
    let heroes = store(false);
    let boat = state(&rules, &["ggb~"]);
    let outcome = moved_and_walked(&boat, &rules, &heroes, &row(2));
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    for owner in [1, 0] {
        let setup = world(
            &["gggggg"],
            1,
            vec![
                hero_at(1, 0, p(0, 0), &[PEASANT]),
                hero_at(2, owner, p(3, 0), &[PEASANT]),
            ],
        );
        let met = started(&rules, &setup).unwrap();
        let outcome = moved_and_walked(&met, &rules, &heroes, &row(3));
        assert_eq!(outcome.battle.is_some(), owner == 1);
        assert_eq!(outcome.meeting.is_some(), owner == 0);
    }
}
