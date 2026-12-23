//! Tests of a hero's facing (ADV-MOV-017; E24 M8 T10, MCL-Q58 (a)): right as it joins the map,
//! then its last step's way, a step toward what it visits from beside too, which is told; read by
//! no rule and left out of the state's hash. A jump keeps it (`super::door`, `super::teleporters`),
//! a hero out of a garrison, hired or freed faces right again (`crate::town`'s and
//! `super::prisons`' tests).

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};
use crate::testing::{PEASANT, hero_at, hero_rules, started, stream, world};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(1);

type Rules = (Ruleset, AdventureRuleset);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// Red's hero 1 on (2, 2), blue's hero 2 on (4, 1), all of grass.
fn state(rules: &Rules) -> AdventureState {
    let heroes = vec![
        hero_at(1, 0, p(2, 2), &[PEASANT]),
        hero_at(2, 1, p(4, 1), &[PEASANT]),
    ];
    started(rules, &world(&["ggggg"; 5], 1, heroes)).unwrap()
}

/// Red's hero 1 moved along `path` at once, or walked, its first step alone taken: the events.
fn moved(
    state: &mut AdventureState,
    rules: &Rules,
    path: &[Pos],
    walk: bool,
) -> Result<Vec<AdventureEvent>, AdventureCommandError> {
    let (hero, path) = (HERO, path.to_vec());
    let command = if walk {
        AdventureCommand::Walk { hero, path }
    } else {
        AdventureCommand::MoveHero { hero, path }
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let mut events = Vec::new();
    state
        .apply(&rules.0, &rules.1, &[], turn, &command, &mut events)
        .map(|_| events)
}

fn facing(state: &AdventureState) -> u8 {
    state.facing(HERO)
}

/// Where the events tell a turn without a step, by their place, with its viewers.
fn turns(events: &[AdventureEvent]) -> Vec<(usize, AdventureEventKind, Viewers)> {
    let turned = |e: &AdventureEvent| matches!(e.kind, AdventureEventKind::HeroTurned { .. });
    let turns = events.iter().enumerate().filter(|(_, e)| turned(e));
    turns.map(|(i, e)| (i, e.kind, e.seen_by)).collect()
}

// covers: ADV-MOV-017
#[test]
fn a_hero_faces_right_then_its_last_step_s_way() {
    let rules = hero_rules(true);
    let ways = [
        p(2, 1),
        p(3, 1),
        p(3, 2),
        p(3, 3),
        p(2, 3),
        p(1, 3),
        p(1, 2),
        p(1, 1),
    ];
    let start = state(&rules);
    assert_eq!(facing(&start), HERO_FACING);
    for walk in [false, true] {
        for (way, to) in (0..).zip(ways) {
            let mut state = start.clone();
            // (3, 1) lies beside blue's hero, which no step there meets.
            let events = moved(&mut state, &rules, &[to], walk).unwrap();
            assert_eq!((facing(&state), turns(&events)), (way, vec![]), "{to:?}");
        }
        // The last step's way: the path's at once, the first step's of a walk.
        let mut state = start.clone();
        moved(&mut state, &rules, &[p(1, 1), p(1, 0), p(2, 0)], walk).unwrap();
        assert_eq!(facing(&state), if walk { 7 } else { 2 });
    }
    // A refused move turns nobody.
    let mut state = start.clone();
    assert!(moved(&mut state, &rules, &[p(4, 4)], false).is_err());
    assert_eq!(state, start);
}

// covers: ADV-MOV-017
#[test]
fn a_visit_from_beside_turns_the_hero_and_is_told_first_and_once() {
    let rules = hero_rules(true);
    let mut state = state(&rules);
    let both = Viewers::NONE.with(RED).with(BLUE);
    let turned = |facing| AdventureEventKind::HeroTurned { hero: HERO, facing };
    // A step up-right, then blue's hero beside it, attacked from where it stands: the turn after
    // the step, told to the two that see it.
    let events = moved(&mut state, &rules, &[p(3, 1), p(4, 1)], false).unwrap();
    assert_eq!(state.hero(HERO).unwrap().pos, p(3, 1));
    assert_eq!(turns(&events), [(events.len() - 1, turned(2), both)]);
    assert_eq!(
        events.last().unwrap().project(BLUE).unwrap().kind,
        turned(2)
    );
    // Again, facing it already: nothing told.
    assert_eq!(moved(&mut state, &rules, &[p(4, 1)], false).unwrap(), []);
    assert_eq!(facing(&state), 2);
}

// covers: ADV-MOV-017
#[test]
fn the_hash_leaves_the_facing_out_and_every_viewer_sees_it() {
    let rules = hero_rules(true);
    let start = state(&rules);
    let mut turned = start.clone();
    assert!(turned.facings.step(HERO, (p(2, 2), p(1, 2))));
    assert_ne!(turned, start);
    assert_eq!(turned.state_hash(), start.state_hash());
    for viewer in [RED, BLUE] {
        let seen = turned.observe(&rules.0, &rules.1, viewer);
        assert_eq!(seen.hero(HERO).map(|hero| hero.facing), Some(6));
    }
}
