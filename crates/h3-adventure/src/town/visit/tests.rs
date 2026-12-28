//! Tests of a town's buildings' adventure part (E09 T67a; TWN-STB-001, TWN-ONC-001): the town's
//! Stables give the part's Stables' points under its week mark to the visitor and to the garrison
//! hero, once a week, told by the command's movement and timed mark; the town's once-per-hero mark
//! is E08's mark of its object. On the rows' tests' map: red's town on (8, 3) with `t:stables`
//! (400 points) in the part.

extern crate std;

use std::vec::Vec;

use h3_contracts::{HeroId, TownId};

use super::town_stables;
use crate::command::AdventureEventKind;
use crate::testing::{PEASANT, movement_rules};
use crate::town::TownHeroMove;
use crate::town::rows::tests::{RED, TOWN, VISITOR, at_town, row, rules, stack};

/// A hero that is neither on the map nor in a garrison.
const NOBODY: HeroId = HeroId::new(9);

// covers: TWN-STB-001
#[test]
fn the_town_s_stables_are_the_part_s_first_stables_and_none_without_one() {
    let rules = rules();
    let stables = rules.1.object_type_by_key("t:stables").unwrap();
    assert_eq!(town_stables(&rules.1), Some((stables, 400)));
    assert_eq!(town_stables(&movement_rules(true).1), None);
}

// covers: TWN-STB-001
#[test]
fn the_town_s_stables_give_the_visitor_their_points_once_a_week_told_by_the_command() {
    let rules = rules();
    let stables = rules.1.object_type_by_key("t:stables").unwrap();
    let mut state = at_town(&rules, Vec::new(), Vec::from([stack(0, PEASANT, 1)]));
    let before = state.hero(VISITOR).unwrap().clone();
    let own = state.own_heroes((&rules.0, &rules.1, &[]));
    assert!(state.takes_town_stables(&rules.1, VISITOR));
    assert!(state.give_town_stables(&rules.1, VISITOR));
    let after = state.hero(VISITOR).unwrap();
    assert_eq!(after.movement, before.movement + 400);
    assert_eq!(after.max_movement, before.max_movement + 400);
    assert_eq!(state.visit_marks(VISITOR).timed(), [stables]);
    let mut events = Vec::new();
    own.tell(&state, (&rules.0, &rules.1, &[]), &mut events);
    let kinds: Vec<_> = events.into_iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        [
            AdventureEventKind::MovementChanged {
                hero: VISITOR,
                movement: before.movement + 400,
                max_movement: before.max_movement + 400,
                can_move: true,
            },
            AdventureEventKind::TimedMarkChanged {
                hero: VISITOR,
                object_type: stables,
                held: true,
            },
        ]
    );
    // The week's mark held: nothing more.
    let marked = state.clone();
    assert!(!state.takes_town_stables(&rules.1, VISITOR));
    assert!(!state.give_town_stables(&rules.1, VISITOR));
    assert_eq!(state, marked);
}

// covers: TWN-STB-001
#[test]
fn the_town_s_stables_give_the_garrison_hero_its_points_and_nothing_to_another() {
    let rules = rules();
    let mut state = at_town(&rules, Vec::new(), Vec::from([stack(0, PEASANT, 1)]));
    row(&rules, &mut state, RED, (TOWN, TownHeroMove::Enter)).unwrap();
    let before = state.town_hero(TOWN).unwrap().clone();
    assert!(state.give_town_stables(&rules.1, VISITOR));
    let after = state.town_hero(TOWN).unwrap();
    assert_eq!(
        (after.movement, after.max_movement),
        (before.movement + 400, before.max_movement + 400)
    );
    // A hero neither on the map nor in a garrison, a part without a Stables: nothing.
    let unchanged = state.clone();
    assert!(!state.takes_town_stables(&rules.1, NOBODY));
    assert!(!state.give_town_stables(&rules.1, NOBODY));
    let without = movement_rules(true).1;
    let mut fresh = at_town(&rules, Vec::new(), Vec::from([stack(0, PEASANT, 1)]));
    let copy = fresh.clone();
    assert!(!fresh.takes_town_stables(&without, VISITOR));
    assert!(!fresh.give_town_stables(&without, VISITOR));
    assert_eq!(fresh, copy);
    assert_eq!(state, unchanged);
}

// covers: TWN-ONC-001
#[test]
fn a_hero_takes_the_town_s_once_mark_once_and_a_town_the_map_lacks_gives_none() {
    let rules = rules();
    let mut state = at_town(&rules, Vec::new(), Vec::from([stack(0, PEASANT, 1)]));
    let index = state.map().town_object(TOWN).unwrap();
    assert!(!state.holds_town_mark(TOWN, VISITOR));
    assert!(state.mark_town(TOWN, VISITOR));
    assert!(state.holds_town_mark(TOWN, VISITOR));
    // E08's once-per-hero mark of the town's object, the hero's alone.
    assert!(state.is_marked(VISITOR, index));
    assert!(!state.holds_town_mark(TOWN, NOBODY));
    let marked = state.clone();
    assert!(!state.mark_town(TOWN, VISITOR));
    let unknown = TownId::new(5);
    assert!(state.holds_town_mark(unknown, VISITOR));
    assert!(!state.mark_town(unknown, VISITOR));
    assert_eq!(state, marked);
}
