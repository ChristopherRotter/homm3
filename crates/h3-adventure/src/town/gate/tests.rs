//! Tests of the Castle Gate's adventure part (E09 T79a; TWN-CGT-001): the move onto a town's
//! entrance as a teleporter's arrival, free; a hero the map lacks or a town without an entrance
//! changes nothing; since E09 T89b1 (TWN-CGT-002) the points the computer's form takes after the
//! move, at least 0. On the rows' tests' map: red's town on (8, 3), red's visitor on its entrance.
//! The game's checks and the move between two towns are `h3_game`'s tests (`town/tests/gate.rs`).

extern crate std;

use std::vec::Vec;

use h3_contracts::{HeroId, TownId};

use crate::command::AdventureEventKind;
use crate::setup::Pos;
use crate::testing::{PEASANT, started};
use crate::town::rows::tests::{TOWN, VISITOR, rules, setup, stack};

// covers: TWN-CGT-001
#[test]
fn the_gate_moves_the_hero_onto_the_entrance_free_and_nothing_else() {
    // Red's visitor off its town's entrance, then through the gate onto it: its points kept.
    let rules = rules();
    let away = Pos::new(9, 4, 0);
    let army = Vec::from([stack(0, PEASANT, 1)]);
    let mut state = started(&rules, &setup(&rules, Some(0), Vec::new(), (away, army))).unwrap();
    let entrance = state.map().town_entrance(TOWN).unwrap();
    assert_ne!(entrance, away);
    assert_eq!(state.town_visitor(TOWN), None);
    let before = state.hero(VISITOR).unwrap().clone();
    let mut events = Vec::new();
    state.castle_gate((&rules.0, &rules.1, &[]), (VISITOR, TOWN, 0), &mut events);
    let on = state.hero(VISITOR).unwrap();
    assert_eq!(on.pos, entrance);
    assert_eq!(
        (on.movement, on.max_movement),
        (before.movement, before.max_movement)
    );
    assert_eq!(state.town_visitor(TOWN), Some(VISITOR));
    assert!(
        matches!(
            events.last().map(|e| e.kind),
            Some(AdventureEventKind::HeroTeleported { hero: VISITOR, from, to, .. })
                if from == Some(away) && to == Some(entrance)
        ),
        "{events:?}"
    );
    // A hero the map lacks, a town the map lacks: nothing.
    let was = state.clone();
    for (hero, town) in [(HeroId::new(9), TOWN), (VISITOR, TownId::new(4))] {
        let mut events = Vec::new();
        state.castle_gate((&rules.0, &rules.1, &[]), (hero, town, 100), &mut events);
        assert!(events.is_empty());
        assert_eq!(state, was);
    }
}

// covers: TWN-CGT-002
#[test]
fn the_computer_s_form_takes_its_points_after_the_move_at_least_0() {
    // The same move taking 100 points: from the hero's own (above 100) 100 less, then from 60 to
    // 0 (no minimum, no refusal); the day's maximum kept both times, the hero on the entrance.
    let rules = rules();
    let away = Pos::new(9, 4, 0);
    let army = Vec::from([stack(0, PEASANT, 1)]);
    let start = started(&rules, &setup(&rules, Some(0), Vec::new(), (away, army))).unwrap();
    let entrance = start.map().town_entrance(TOWN).unwrap();
    let before = start.hero(VISITOR).unwrap().clone();
    assert!(before.movement > 100, "{before:?}");
    for (points, left) in [(before.movement, before.movement - 100), (60, 0)] {
        let mut state = start.clone();
        state.hero_mut(VISITOR).unwrap().movement = points;
        let mut events = Vec::new();
        state.castle_gate((&rules.0, &rules.1, &[]), (VISITOR, TOWN, 100), &mut events);
        let on = state.hero(VISITOR).unwrap();
        assert_eq!(on.pos, entrance);
        assert_eq!((on.movement, on.max_movement), (left, before.max_movement));
        assert_eq!(state.town_visitor(TOWN), Some(VISITOR));
    }
}
