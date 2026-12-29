//! Tests of a move whose last step the points left do not pay (ADV-MOV-006, MCL-Q189 (a)): the
//! original's walk tries it (`hero_move_step` 0x480864 to 0x48087A), so the hero walks the steps
//! before it and the points left are gone; a walk that ends before it keeps them, a flyer's and a
//! water walker's path is refused as before but for a key's one step, and nothing is told of it
//! but the steps taken.

use alloc::sync::Arc;

use h3_heroes::HeroDetails;

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};
use crate::testing::{
    FLYING, PEASANT, WATER_WALKING, hero_at, hero_details, hero_rules, started, stream,
    walks_as_it_moved, world,
};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(1);

type Rules = (Ruleset, AdventureRuleset);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// Hero 1 with `skill` at Expert, or without details of its own.
fn store(skill: Option<h3_content::SkillId>) -> Vec<Arc<HeroDetails>> {
    let skills: Vec<_> = skill.map(|skill| (skill, 3)).into_iter().collect();
    vec![Arc::new(hero_details(&[])), Arc::new(hero_details(&skills))]
}

/// Red's hero 1 on (0, 0) of `rows` with `points` left, everything explored, blue's hero 2 far
/// off on the last tile.
fn state(rules: &Rules, rows: &[&str], points: u32) -> AdventureState {
    let last = p(rows[0].len() as u16 - 1, rows.len() as u16 - 1);
    let heroes = vec![
        hero_at(1, 0, p(0, 0), &[PEASANT]),
        hero_at(2, 1, last, &[PEASANT]),
    ];
    let mut state = started(rules, &world(rows, 1, heroes)).unwrap();
    state.explore_all();
    state.heroes[0].movement = points;
    state
}

type Moved = Result<(AdventureState, AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError>;

/// `MoveHero` of red's hero 1 along `path` from `state`, the same walked (`walks_as_it_moved`):
/// the state, the outcome and the events, or the error, the state then unchanged.
fn moved(
    state: &AdventureState,
    rules: &Rules,
    heroes: &[Arc<HeroDetails>],
    path: &[Pos],
) -> Moved {
    let (mut after, mut events) = (state.clone(), Vec::new());
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: path.to_vec(),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let result = after.apply(&rules.0, &rules.1, heroes, turn, &command, &mut events);
    match result {
        Err(refused) => {
            assert!(events.is_empty() && after == *state);
            Err(refused)
        }
        Ok(outcome) => {
            let told = (&after, &outcome, &events[..]);
            let walked = (RED, HERO, Weekday::FIRST);
            walks_as_it_moved(state, (&rules.0, &rules.1, heroes), walked, path, told);
            Ok((after, outcome, events))
        }
    }
}

/// The hero's tile and points.
fn at(state: &AdventureState) -> (Pos, u32) {
    let hero = state.hero(HERO).unwrap();
    (hero.pos, hero.movement)
}

/// The points the steps of `events` tell, their hero's owner alone; nothing else is told.
fn left(events: &[AdventureEvent]) -> Vec<u32> {
    let step = |e: &AdventureEvent| match e.kind {
        AdventureEventKind::HeroStepped {
            points: Some(points),
            owner,
            ..
        } => {
            assert_eq!(owner, Viewers::NONE.with(RED));
            points
        }
        _ => panic!("{e:?}"),
    };
    events.iter().map(step).collect()
}

fn too_few(step: usize, cost: u32, points: u32) -> AdventureCommandError {
    AdventureCommandError::TooFewPoints { step, cost, points }
}

// covers: ADV-MOV-006
#[test]
fn the_last_step_not_paid_takes_the_points_left() {
    // The user's case: 80 left on a dirt road (75 a step), and a path that leaves it (100).
    for faithful in [true, false] {
        let rules = hero_rules(faithful);
        let heroes = store(None);
        let rows = ["dddddddd", "gggggggg", "gggggggg"];
        let start = state(&rules, &rows, 230);
        let road = [p(1, 0), p(2, 0)];
        let (after, outcome, events) = moved(&start, &rules, &heroes, &road).unwrap();
        assert_eq!((at(&after), left(&events)), ((p(2, 0), 80), vec![155, 80]));
        assert_eq!(outcome.dropped, 0);
        let off = [p(1, 0), p(2, 0), p(2, 1)];
        let (after, outcome, events) = moved(&start, &rules, &heroes, &off).unwrap();
        assert_eq!((at(&after), left(&events)), ((p(2, 0), 0), vec![155, 80]));
        assert_eq!(
            outcome,
            AdventureOutcome {
                dropped: 1,
                ..AdventureOutcome::default()
            }
        );
        // The hero faces its last step's way, not the step not made (0x480946 is past the test).
        assert_eq!(after.facing(HERO), 2);
        // A step more is refused, the state untouched; so is the question of a move's points.
        let far = [p(1, 0), p(2, 0), p(2, 1), p(2, 2)];
        assert_eq!(
            moved(&start, &rules, &heroes, &far).unwrap_err(),
            too_few(2, 100, 80)
        );
        let context = (&rules.0, &rules.1, &heroes[..]);
        assert_eq!(
            start.move_points(context, (RED, HERO), &off, 230),
            Err(too_few(2, 100, 80))
        );
        // The first step not paid: the hero stays, nothing told; with no points refused.
        let start = state(&rules, &rows, 80);
        let (after, outcome, events) = moved(&start, &rules, &heroes, &[p(0, 1)]).unwrap();
        assert_eq!((at(&after), left(&events)), ((p(0, 0), 0), vec![]));
        assert_eq!(outcome.dropped, 1);
        assert_eq!(after.facing(HERO), start.facing(HERO));
        let spent = state(&rules, &rows, 0);
        assert_eq!(
            moved(&spent, &rules, &heroes, &[p(0, 1)]).unwrap_err(),
            too_few(0, 100, 0)
        );
    }
}

// covers: ADV-MOV-006, ADV-MOV-013
#[test]
fn a_walk_stopped_before_the_step_not_paid_keeps_its_points() {
    // On sand (150 a step, the drop's 100): 420 leave 270 and 120, the third step not paid.
    let rules = hero_rules(true);
    let heroes = store(None);
    let mut start = state(&rules, &["ssssss"], 420);
    let path = [p(1, 0), p(2, 0), p(3, 0)];
    let command = AdventureCommand::Walk {
        hero: HERO,
        path: path.to_vec(),
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let first = start
        .apply(&rules.0, &rules.1, &heroes, turn, &command, &mut Vec::new())
        .unwrap();
    // The held walk takes the two steps it pays; its owner sees its path whole.
    let held = first.walk.unwrap();
    assert_eq!((held.len(), held.path()), (2, &path[..]));
    let context = (&rules.0, &rules.1, &heroes[..]);
    let mut stopped = start.clone();
    assert_eq!(stopped.walk_on(context, RED, &held, 1, &mut Vec::new()), 1);
    assert_eq!(stopped.walk_stopped(context, &held, 1).dropped, 2);
    assert_eq!(at(&stopped), (p(1, 0), 270));
    // Not stopped, its end tries the third, by a step of its own: stopped before it, its points stay.
    assert!(held.ends_by_a_step() && !held.visits_from_beside());
    start.walk_step(context, RED, &held, 1, &mut Vec::new());
    assert_eq!(at(&start), (p(2, 0), 120));
    let mut stopped = start.clone();
    assert_eq!(stopped.walk_on(context, RED, &held, 2, &mut Vec::new()), 2);
    assert_eq!(stopped.walk_stopped(context, &held, 2).dropped, 1);
    assert_eq!(at(&stopped), (p(2, 0), 120));
    let turn = (Weekday::FIRST, &mut stream());
    let end = start.walk_end(context, RED, &held, turn, &mut Vec::new());
    assert_eq!((end.dropped, at(&start)), (1, (p(2, 0), 0)));
    // One paid step and the one tried: held too. The tried one alone is the whole walk.
    start.heroes[0].movement = 270;
    let turn = (RED, Weekday::FIRST, &mut stream());
    let back = AdventureCommand::Walk {
        hero: HERO,
        path: vec![p(3, 0), p(4, 0)],
    };
    let mut again = start.clone();
    let first = again.apply(&rules.0, &rules.1, &heroes, turn, &back, &mut Vec::new());
    assert_eq!(first.unwrap().walk.map(|w| w.len()), Some(1));
    start.heroes[0].movement = 120;
    let turn = (RED, Weekday::FIRST, &mut stream());
    let one = AdventureCommand::Walk {
        hero: HERO,
        path: vec![p(3, 0)],
    };
    let whole = start.apply(&rules.0, &rules.1, &heroes, turn, &one, &mut Vec::new());
    assert!(whole.unwrap().walk.is_none());
    assert_eq!(at(&start), (p(2, 0), 0));
}

// covers: ADV-MOV-006, ADV-MOV-007, ADV-MON-006, ADV-FOG-001
#[test]
fn a_last_step_not_paid_is_checked_as_any_step() {
    let rules = hero_rules(true);
    let heroes = store(None);
    // 120 points on sand pay no step: onto rock, off the map, onto a tile not explored, two
    // tiles off, each refused for what it is, not for its price.
    let mut start = state(&rules, &["ssss", "#sss", "ssss"], 120);
    let refused = |state: &AdventureState, path: &[Pos]| {
        moved(state, &rules, &heroes, path).map(|_| ()).unwrap_err()
    };
    assert_eq!(
        refused(&start, &[p(0, 1)]),
        AdventureCommandError::Blocked {
            step: 0,
            error: StandError::Terrain,
        }
    );
    assert_eq!(
        refused(&start, &[p(2, 0)]),
        AdventureCommandError::NotNeighbour { step: 0 }
    );
    start.explored[usize::from(RED.raw())] = BitGrid::new(4, 3, 1);
    assert_eq!(
        refused(&start, &[p(1, 0)]),
        AdventureCommandError::Unexplored { step: 0 }
    );
    // A guarded tile ends the path whatever the points: the guard attacks there, nothing is
    // tried after it, and the points stay.
    let start = state(&rules, &["sss", "ssM", "sss"], 270);
    assert_eq!(
        refused(&start, &[p(1, 0), p(2, 0)]),
        AdventureCommandError::PastVisit { step: 1 }
    );
    let fought = moved(&start, &rules, &heroes, &[p(1, 0)]).unwrap();
    assert_eq!(at(&fought.0), (p(1, 0), 120));
    assert_ne!(fought.1, AdventureOutcome::default());
    // What it would visit is not visited.
    let start = state(&rules, &["sPss"], 120);
    let (after, outcome, events) = moved(&start, &rules, &heroes, &[p(1, 0)]).unwrap();
    assert_eq!((at(&after), left(&events)), ((p(0, 0), 0), vec![]));
    assert!(outcome.gains.is_empty() && after.visit_at(&rules.1, RED, p(1, 0)).is_some());
}

// covers: ADV-MOV-006, ADV-MOV-009, ADV-MOV-010
#[test]
fn a_flyer_s_and_a_water_walker_s_path_is_refused_but_for_a_key_s_step() {
    // The original cuts their path to the steps the points pay (0x407D9E, 0x56A288); a direction
    // key's one step is tried as a walker's (0x409056).
    let rules = hero_rules(true);
    for (skill, points, (step, cost, left)) in [
        (FLYING, 150, (1, 100, 0)),
        (WATER_WALKING, 270, (1, 150, 120)),
    ] {
        let heroes = store(Some(skill));
        let rows = ["ssssss"];
        let start = state(&rules, &rows, points);
        assert_eq!(
            moved(&start, &rules, &heroes, &[p(1, 0), p(2, 0)]).unwrap_err(),
            too_few(step, cost, left)
        );
        let start = state(&rules, &rows, 90);
        let (after, outcome, _) = moved(&start, &rules, &heroes, &[p(1, 0)]).unwrap();
        assert_eq!((at(&after), outcome.dropped), ((p(0, 0), 0), 1));
    }
}
