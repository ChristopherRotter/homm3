//! Tests of the game's Visions reach (ADV-INF-005; E12 T29a, increment 3's design note §43):
//! a viewer's seers, its own heroes with a level, and the best level among those that hold a
//! tile.

use h3_adventure::{AdventureSpell, VisionsReach};

use super::casts::{cast, cast_rules_with, game};
use super::decisions::play;
use super::*;
use crate::visions::{best, seers};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

// covers: ADV-INF-005
#[test]
fn a_viewers_seers_are_its_own_heroes_with_a_visions_level() {
    // `town_popup` 0x4167A0 asks the viewer's own heroes: red's hero after its cast of Visions
    // (bound to `t:summon`) at None, blue's never; the reach the adventure's for the game's store.
    let rules = cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
    });
    let mut state = game(&rules, &["t:summon"], 30, vec![]);
    assert!(seers(&state, &rules, RED).is_empty());
    play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    let red = seers(&state, &rules, RED);
    let hero = &state.adventure().heroes()[0];
    let reach = VisionsReach::of(
        (rules.core(), rules.adventure()),
        state.adventure(),
        state.heroes(),
        hero,
    );
    assert_eq!(red, reach.into_iter().collect::<Vec<_>>());
    assert_eq!((red[0].pos, red[0].level), (Pos::new(0, 0, 0), 0));
    assert_eq!(best(&red, red[0].pos), Some(0));
    // Blue's hero has no level, and red's sees nothing for blue.
    assert!(seers(&state, &rules, BLUE).is_empty());
}

// covers: ADV-INF-005
#[test]
fn the_best_level_is_the_highest_among_the_reaches_that_hold_the_tile() {
    // Increment 3's design note §43: the hero, town and garrison popups' rule.
    let reach = |x, level, square| VisionsReach {
        pos: Pos::new(x, 0, 0),
        level,
        square,
    };
    let seers = [reach(0, 1, 16), reach(4, 3, 4), reach(1, 2, 1)];
    let at = |x| best(&seers, Pos::new(x, 0, 0));
    assert_eq!(at(0), Some(1));
    assert_eq!(at(1), Some(2));
    assert_eq!(at(2), Some(1));
    assert_eq!(at(3), Some(3));
    assert_eq!(at(7), None);
    assert_eq!(best(&seers, Pos::new(0, 0, 1)), None);
    assert_eq!(best(&[], Pos::new(0, 0, 0)), None);
}
