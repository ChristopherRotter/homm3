//! Tests of the Castle Gate's adventure part (E09 T79a; TWN-CGT-001): the move onto a town's
//! entrance as a teleporter's arrival, free; a hero the map lacks or a town without an entrance
//! changes nothing. On the rows' tests' map: red's town on (8, 3), red's visitor on its entrance.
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
    state.castle_gate((&rules.0, &rules.1, &[]), (VISITOR, TOWN), &mut events);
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
        state.castle_gate((&rules.0, &rules.1, &[]), (hero, town), &mut events);
        assert!(events.is_empty());
        assert_eq!(state, was);
    }
}
