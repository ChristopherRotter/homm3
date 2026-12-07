//! The Sign (E12 T7; ADV-OBJ-009; E12's increment 1 design note §1): a message that stays, entered
//! and not visitable from above (the base pack's `base:sign`, here the test pack's `t:sign`): every
//! visit, a revisit too, tells its visitor's owner alone what it read; from a boat on water as on
//! land; a computer player's hero reads it as a human's.

use super::revisits::{revisit, revisitable};
use super::rewards::{BLUE, HERO, RED, Rules, rules, type_of};
use super::sea_pickups::{AT, afloat_as, step, told};
use super::*;
use crate::command::{AdventureEvent, AdventureEventKind};
use crate::setup::{Holds, ObjectSetup, Pos};
use crate::testing::{PEASANT, hero_at, started, stream, world};

/// The Sign's entrance on the land map, its one tile.
const SIGN: Pos = Pos::new(3, 1, 0);

/// What red is told of a read at `anchor`: the Sign's message, to red alone.
fn read(rules: &Rules, anchor: Pos) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::MessageRead {
            hero: HERO,
            object_type: type_of(rules, "t:sign"),
            anchor,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

/// A started 7 × 3 grass map with a Sign on [`SIGN`], red's hero 1 on `at` (red human when
/// `human`) and blue's hero 2 at (6, 1), who sees the Sign's tile.
fn signed(rules: &Rules, at: Pos, human: bool) -> AdventureState {
    let mut setup = world(
        &["ggggggg", "ggggggg", "ggggggg"],
        1,
        vec![
            hero_at(1, 0, at, &[PEASANT]),
            hero_at(2, 1, Pos::new(6, 1, 0), &[PEASANT]),
        ],
    );
    setup.map.objects.push(ObjectSetup {
        anchor: SIGN,
        ..super::draws::object(rules, 0, "t:sign", Holds::Nothing)
    });
    setup.seats[0].human = human;
    started(rules, &setup).unwrap()
}

// covers: ADV-OBJ-009
#[test]
fn a_sign_is_entered_and_read_at_every_visit_by_its_visitor_s_owner_alone() {
    let rules = rules(true);
    let mut state = signed(&rules, Pos::new(2, 1, 0), true);
    // No path goes on past it: the step onto its entrance visits it and ends the move.
    let past = [SIGN, Pos::new(4, 1, 0)];
    assert!(step(&rules, &mut state, &[], &past).is_err());
    let (outcome, events) = step(&rules, &mut state, &[], &[SIGN]).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(told(&events), vec![read(&rules, SIGN)]);
    assert_eq!(state.hero(HERO).unwrap().pos, SIGN);
    assert!(!state.is_removed(0));
    // Blue sees the step and nothing of the message.
    let projected: Vec<_> = events.iter().filter_map(|e| e.project(BLUE)).collect();
    assert!(
        !projected
            .iter()
            .any(|e| matches!(e.kind, AdventureEventKind::MessageRead { .. })),
        "{projected:?}"
    );
    // A revisit reads it again, at no points, as often as asked; it stays.
    assert_eq!(revisitable(&state, &rules, RED), [HERO]);
    let points = state.hero(HERO).unwrap().movement;
    for _ in 0..2 {
        let (outcome, events) = revisit(&mut state, &rules, (RED, HERO), &mut stream()).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(events, [read(&rules, SIGN)]);
    }
    assert_eq!(state.hero(HERO).unwrap().movement, points);
    assert!(!state.is_removed(0));
}

// covers: ADV-OBJ-009
#[test]
fn a_sign_is_not_entered_from_above() {
    let rules = rules(true);
    // From each of the three tiles above its entrance the step is refused; from beside and from
    // each tile below it is taken.
    for x in 2..=4 {
        let mut state = signed(&rules, Pos::new(x, 0, 0), true);
        assert!(
            step(&rules, &mut state, &[], &[SIGN]).is_err(),
            "from ({x}, 0)"
        );
        let mut state = signed(&rules, Pos::new(x, 2, 0), true);
        let (_, events) = step(&rules, &mut state, &[], &[SIGN]).unwrap();
        assert_eq!(told(&events), vec![read(&rules, SIGN)], "from ({x}, 2)");
    }
}

// covers: ADV-OBJ-009
#[test]
fn a_sign_on_water_is_entered_from_a_boat_and_a_computer_s_hero_reads_it_too() {
    // The one shipped on water (`Pandora's Box`, (134, 104)): a hero in a boat steps onto its
    // entrance and reads it, staying aboard; a computer player's hero reads it as a human's (the
    // original's computer is shown nothing; an event only, no state: no quirk).
    let rules = rules(true);
    for human in [true, false] {
        let mut state = afloat_as(&rules, "t:sign", human);
        let (outcome, events) = step(&rules, &mut state, &[], &[AT]).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(told(&events), vec![read(&rules, AT)], "human {human}");
        assert_eq!(state.hero(HERO).unwrap().pos, AT);
        assert!(state.hero(HERO).unwrap().boat.is_some());
        assert!(!state.is_removed(0));
    }
    let mut computer = signed(&rules, Pos::new(2, 1, 0), false);
    let (_, events) = step(&rules, &mut computer, &[], &[SIGN]).unwrap();
    assert_eq!(told(&events), vec![read(&rules, SIGN)]);
}
