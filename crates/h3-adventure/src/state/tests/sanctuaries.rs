//! The Sanctuary (E12 T8a; ADV-OBJ-010, ADV-OBJ-011; E12's increment 1 design note §2 to §4): an
//! object entered and not visitable from above (the base pack's `base:sanctuary`, here the test
//! pack's `t:sanctuary`, two blocked tiles, the right one its entrance, as the original's class
//! 80), whose every visit tells its visitor's owner alone its message; a hero standing on its
//! entrance is met by no hero of another owner: every step there is refused as onto a blocked
//! tile, a walker's, a water walker's and (since E12 decision 43) a flyer's, which no longer
//! passes over it, and the reachable tiles leave it out; the owner's own heroes meet it as
//! anywhere.

use alloc::sync::Arc;

use h3_heroes::HeroDetails;

use super::revisits::{revisit, revisitable};
use super::rewards::{BLUE, HERO, RED, Rules};
use super::sea_pickups::{step, told};
use super::*;
use crate::command::{AdventureEvent, AdventureEventKind, AdventureOutcome, Meeting};
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{HeroSetup, Holds, ObjectSetup, TileMask};
use crate::testing::{
    FLYING, PEASANT, WATER_WALKING, hero_at, hero_details, hero_skills, key, movement_rules_with,
    started, stream, world,
};

/// The Sanctuary's entrance, its anchor; its other tile, blocked, is the one left of it.
const ENTRANCE: Pos = Pos::new(4, 1, 0);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The movement rules with the flying and water-walking skills and a `t:sanctuary` as the base
/// pack's: entered, not from above.
fn sanctuary_rules() -> Rules {
    movement_rules_with(
        true,
        16,
        |core| core.skills = hero_skills(),
        |part| {
            part.object_types.push(ObjectTypeDef {
                key: key("t:sanctuary"),
                name: "Sanctuary".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Sanctuary,
            });
        },
    )
}

/// The store of heroes' details: hero 1 with `skills`, the rest without.
fn store(skills: &[(h3_content::SkillId, u8)]) -> Vec<Arc<HeroDetails>> {
    vec![Arc::new(hero_details(&[])), Arc::new(hero_details(skills))]
}

/// A started grass map of `rows` with a Sanctuary on [`ENTRANCE`], red's hero 1 on `at` and the
/// `others`; with `allied`, red and blue one team.
fn sanctuary_world(
    rules: &Rules,
    rows: &[&str],
    at: Pos,
    others: Vec<HeroSetup>,
    allied: bool,
) -> AdventureState {
    let mut heroes = vec![hero_at(1, 0, at, &[PEASANT])];
    heroes.extend(others);
    let mut setup = world(rows, 1, heroes);
    setup.map.objects.push(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: ENTRANCE,
        blocked: TileMask::from_bits(0b11),
        visitable: TileMask::from_bits(1),
        object_type: rules.1.object_type_by_key("t:sanctuary"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    });
    if allied {
        setup.seats[1].team = 0;
    }
    started(rules, &setup).unwrap()
}

/// What red is told of a read at the Sanctuary: its message, to red alone.
fn read(rules: &Rules) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::MessageRead {
            hero: HERO,
            object_type: rules.1.object_type_by_key("t:sanctuary").unwrap(),
            anchor: ENTRANCE,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

/// The grass rows of the tests: 8 × 3.
const ROWS: [&str; 3] = ["gggggggg", "gggggggg", "gggggggg"];

/// The walker's refusal at `step`.
fn blocked(step: usize) -> AdventureCommandError {
    AdventureCommandError::Blocked {
        step,
        error: StandError::Blocked,
    }
}

// covers: ADV-OBJ-010
#[test]
fn a_sanctuary_is_entered_from_below_and_read_at_every_visit_by_its_visitor_s_owner_alone() {
    let rules = sanctuary_rules();
    // Not from above: from each of the three tiles above its entrance the step is refused.
    for x in 3..=5 {
        let mut state = sanctuary_world(&rules, &ROWS, p(x, 0), vec![], false);
        assert_eq!(
            step(&rules, &mut state, &[], &[ENTRANCE]),
            Err(AdventureCommandError::FromAbove { step: 0 }),
            "from ({x}, 0)"
        );
    }
    let blue = vec![hero_at(2, 1, p(7, 1), &[PEASANT])];
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 1), blue, false);
    // Entered: the visit ends the move on its entrance; its other tile is blocked.
    assert!(step(&rules, &mut state, &[], &[ENTRANCE, p(3, 2)]).is_err());
    assert_eq!(
        step(&rules, &mut state, &[], &[p(4, 2), p(3, 1)]),
        Err(blocked(1))
    );
    let (outcome, events) = step(&rules, &mut state, &[], &[ENTRANCE]).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(told(&events), vec![read(&rules)]);
    assert_eq!(state.hero(HERO).unwrap().pos, ENTRANCE);
    assert!(!state.is_removed(0));
    let projected: Vec<_> = events.iter().filter_map(|e| e.project(BLUE)).collect();
    assert!(
        !projected
            .iter()
            .any(|e| matches!(e.kind, AdventureEventKind::MessageRead { .. })),
        "{projected:?}"
    );
    // A revisit reads it again, at no points; it stays.
    assert_eq!(revisitable(&state, &rules, RED), [HERO]);
    let points = state.hero(HERO).unwrap().movement;
    let (_, events) = revisit(&mut state, &rules, (RED, HERO), &mut stream()).unwrap();
    assert_eq!(events, [read(&rules)]);
    assert_eq!(state.hero(HERO).unwrap().movement, points);
    // It leaves its entrance any way but up (ADV-OBJ-004).
    assert_eq!(
        step(&rules, &mut state, &[], &[p(5, 0)]),
        Err(AdventureCommandError::FromAbove { step: 0 })
    );
    step(&rules, &mut state, &[], &[p(5, 2)]).unwrap();
}

// covers: ADV-OBJ-011
#[test]
fn a_walker_never_meets_another_owner_s_hero_on_a_sanctuary_and_meets_its_own() {
    let rules = sanctuary_rules();
    // Blue's hero 2 on the entrance: red's step toward it is refused as onto a blocked tile,
    // from beside and from below; from above the test from above refuses first.
    let blue = || vec![hero_at(2, 1, ENTRANCE, &[PEASANT])];
    for from in [p(5, 1), p(4, 2), p(5, 2)] {
        let mut state = sanctuary_world(&rules, &ROWS, from, blue(), false);
        assert_eq!(step(&rules, &mut state, &[], &[ENTRANCE]), Err(blocked(0)));
    }
    // A path toward it is refused at that step.
    let mut state = sanctuary_world(&rules, &ROWS, p(6, 1), blue(), false);
    assert_eq!(
        step(&rules, &mut state, &[], &[p(5, 1), ENTRANCE]),
        Err(blocked(1))
    );
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 0), blue(), false);
    assert_eq!(
        step(&rules, &mut state, &[], &[ENTRANCE]),
        Err(AdventureCommandError::FromAbove { step: 0 })
    );
    // An ally's hero is met by none either (the owner test, E12 decision 22).
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 1), blue(), true);
    assert!(state.allied(RED, BLUE));
    assert_eq!(step(&rules, &mut state, &[], &[ENTRANCE]), Err(blocked(0)));
    // Red's own hero 2 there is met as anywhere (GAM-MET-001).
    let own = vec![hero_at(2, 0, ENTRANCE, &[PEASANT])];
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 1), own, false);
    let (outcome, _) = step(&rules, &mut state, &[], &[ENTRANCE]).unwrap();
    let meeting = Meeting {
        visitor: HERO,
        visited: HeroId::new(2),
    };
    assert_eq!(outcome.meeting, Some(meeting));
    assert_eq!(state.hero(HERO).unwrap().pos, p(5, 1));
    // Blue's hero off the Sanctuary is fought as anywhere.
    let off = vec![hero_at(2, 1, p(5, 1), &[PEASANT])];
    let mut state = sanctuary_world(&rules, &ROWS, p(6, 1), off, false);
    let (outcome, _) = step(&rules, &mut state, &[], &[p(5, 1)]).unwrap();
    assert!(outcome.battle.is_some());
}

// covers: ADV-OBJ-011, ADV-MOV-009, ADV-MOV-010
#[test]
fn neither_a_flight_nor_a_water_walk_steps_onto_another_owner_s_hero_on_a_sanctuary() {
    let rules = sanctuary_rules();
    let (flyer, water_walker) = (store(&[(FLYING, 3)]), store(&[(WATER_WALKING, 3)]));
    let blue = || vec![hero_at(2, 1, ENTRANCE, &[PEASANT])];
    // E12 decision 43 (batch MOB-1's row 7): a flight neither ends there nor passes over it, a
    // water walk never steps there: each refused as onto a blocked tile, the state untouched;
    // an ally's hero the same (the owner test).
    for (store, allied) in [(&flyer, false), (&water_walker, false), (&flyer, true)] {
        let state = sanctuary_world(&rules, &ROWS, p(5, 1), blue(), allied);
        let paths: [&[Pos]; 3] = [
            &[ENTRANCE],
            &[ENTRANCE, p(3, 2)],
            &[p(5, 2), ENTRANCE, p(3, 1)],
        ];
        for path in paths {
            let mut moved = state.clone();
            let at = path.iter().position(|&tile| tile == ENTRANCE).unwrap();
            assert_eq!(step(&rules, &mut moved, store, path), Err(blocked(at)));
            assert!(moved == state);
        }
    }
    // A flight around it goes on beyond it, over the Sanctuary's blocked tile.
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 1), blue(), false);
    step(&rules, &mut state, &flyer, &[p(4, 2), p(3, 1), p(2, 1)]).unwrap();
    assert_eq!(state.hero(HERO).unwrap().pos, p(2, 1));
    // An own hero there: a flight meets it from a stop, as anywhere.
    let own = vec![hero_at(2, 0, ENTRANCE, &[PEASANT])];
    let mut state = sanctuary_world(&rules, &ROWS, p(5, 1), own, false);
    let (outcome, _) = step(&rules, &mut state, &flyer, &[ENTRANCE]).unwrap();
    assert!(outcome.meeting.is_some());
}

// covers: ADV-OBJ-011
#[test]
fn the_reachable_tiles_leave_out_another_owner_s_hero_on_a_sanctuary() {
    let rules = sanctuary_rules();
    // A corridor between rock: the way west crosses the Sanctuary's entrance and its blocked
    // tile. With blue's hero on the entrance a walker reaches the tile before it and not the
    // entrance (no battle there); a flyer neither (E12 decision 43), nor anything beyond it.
    let rows = ["########", "gggggggg", "########"];
    let reach = |state: &AdventureState, store: &[Arc<HeroDetails>]| {
        state.reach(&rules.0, &rules.1, store, HERO).unwrap()
    };
    let blue = vec![hero_at(2, 1, ENTRANCE, &[PEASANT])];
    let state = sanctuary_world(&rules, &rows, p(6, 1), blue.clone(), false);
    let walker = reach(&state, &[]);
    assert!(walker.points_left(p(5, 1)).is_some());
    assert_eq!(walker.points_left(ENTRANCE), None);
    assert_eq!(walker.path(ENTRANCE), None);
    let flyer = reach(&state, &store(&[(FLYING, 3)]));
    assert!(flyer.points_left(p(5, 1)).is_some());
    assert_eq!(flyer.points_left(ENTRANCE), None);
    // Not over the entrance: nothing past it.
    assert_eq!(flyer.path(p(2, 1)), None);
    let tiles: Vec<Pos> = flyer.tiles().map(|(pos, _)| pos).collect();
    assert_eq!(tiles, [p(5, 1), p(7, 1)]);
    // On the open grass a flight goes around it, over the Sanctuary's blocked tile.
    let open = sanctuary_world(&rules, &ROWS, p(6, 1), blue.clone(), false);
    let around = reach(&open, &store(&[(FLYING, 3)]));
    assert_eq!(around.points_left(ENTRANCE), None);
    let path = around.path(p(2, 1)).unwrap();
    assert!(!path.contains(&ENTRANCE), "{path:?}");
    // The walker's query is the same after another query (the closed tiles opened again), and
    // red's own hero there is a destination (a meeting from the tile before).
    assert_eq!(reach(&state, &[]), walker);
    let own = vec![hero_at(2, 0, ENTRANCE, &[PEASANT])];
    let state = sanctuary_world(&rules, &rows, p(6, 1), own, false);
    let walker = reach(&state, &[]);
    assert_eq!(walker.path(ENTRANCE), Some(vec![p(5, 1), ENTRANCE]));
    // An empty Sanctuary is a destination too, entered.
    let state = sanctuary_world(&rules, &rows, p(6, 1), vec![], false);
    assert_eq!(
        reach(&state, &[]).path(ENTRANCE),
        Some(vec![p(5, 1), ENTRANCE])
    );
    // Blue's hero, its owner's own query: the Sanctuary is no refuge from itself.
    let state = sanctuary_world(&rules, &rows, p(6, 1), blue, false);
    assert!(!state.refuge(&rules.1, BLUE, state.hero(HeroId::new(2)).unwrap()));
    assert!(state.refuge(&rules.1, RED, state.hero(HeroId::new(2)).unwrap()));
    assert!(!state.refuge(&rules.1, RED, state.hero(HERO).unwrap()));
}
