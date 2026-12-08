//! Tests of the Grail's place in the game (TWN-GRL-001; E09 T80b, the town epic's design note
//! §148): the new game draws it after every other setup draw, so a game with a Grail is the same
//! game but for it. The place's own rules are `h3_adventure`'s `town/grail` tests'.

use h3_adventure::{GrailSetup, Pos};

use super::growth::rules_with;
use super::towns_setup;
use crate::GameState;

// covers: TWN-GRL-001
#[test]
fn the_new_game_places_the_grail_after_every_other_setup_draw() {
    let rules = rules_with([1, 0, 0], |_| {}, |_| {});
    let plain = towns_setup(&rules);
    let place = Pos::new(2, 2, 0);
    let mut with = plain.clone();
    with.map.grail = Some(GrailSetup {
        anchor: place,
        radius: 0,
    });
    for seed in 0..4 {
        let game = GameState::new(&rules, &with, seed).unwrap();
        let other = GameState::new(&rules, &plain, seed).unwrap();
        assert_eq!(game.adventure().map().grail(), Some(place));
        assert!(game.adventure().grail_buried());
        assert_eq!(other.adventure().map().grail(), None);
        assert!(!other.adventure().grail_buried());
        // The same game but for it: no other draw moved.
        assert_eq!(game.towns(), other.towns());
        assert_eq!(game.heroes(), other.heroes());
        assert_eq!(game.adventure().heroes(), other.adventure().heroes());
        assert_eq!(
            game.adventure().merchants_stock(),
            other.adventure().merchants_stock()
        );
        assert_ne!(game.state_hash(), other.state_hash());
    }
    // A radius on a map narrower than the margins: no candidate, no Grail.
    with.map.grail = Some(GrailSetup {
        anchor: place,
        radius: 5,
    });
    let game = GameState::new(&rules, &with, 0).unwrap();
    assert_eq!(game.adventure().map().grail(), None);
    assert!(!game.adventure().grail_buried());
}
