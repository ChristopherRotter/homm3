//! A player's world of the game (E31 T6e4a; `state/world.rs`, `docs/epics/E31-design.md` §5): the
//! properties on the game's pairs. **Invisible:** each player's observation of its world is its
//! observation of the game, but for the gaps the module names ([`comparable`]); **one projection,
//! one world:** two games that differ only in what the viewer may not know give one world;
//! **idempotent:** the world of a world is that world. [`holds`] checks the first and the last for
//! every player of a game; the feature tests call it where a decision of theirs is open.

use super::*;
use crate::observe::{DecisionView, Viewer, observe};
use crate::state::world::guessed;
use h3_content::ResourceId;

/// The worlds' seed in these tests.
pub(crate) const WORLD_SEED: u64 = 0x5EED_0F_3071D;

/// `seen` with property 1's stated gaps cleared (`state/world.rs`): another player's town's
/// garrison-hero mark at the popup's top level (T6e3), an open exchange's garrison index (the world
/// numbers the objects anew), a guarded visit's question's guards (row 27, until T6e4b).
fn comparable(mut seen: GameObservation) -> GameObservation {
    let viewer = seen.viewer;
    for town in (seen.towns.iter_mut()).filter(|town| town.owner != Some(viewer)) {
        if let Some(facts) = &mut town.owner_facts {
            facts.garrison_hero = false;
        }
    }
    match &mut seen.decision {
        Some(DecisionView::Exchange { garrison, .. }) => *garrison = 0,
        Some(DecisionView::Offer { guards, .. }) => *guards = None,
        _ => {}
    }
    seen
}

/// Properties 1 and 3 for every player of `state`: its observation of its world is its observation
/// of the game (but for [`comparable`]'s gaps), and the world of that world is that world.
pub(crate) fn holds(state: &GameState, rules: &GameRuleset) {
    for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
        let world = state.world(rules, player, WORLD_SEED);
        let seen = |state: &GameState| comparable(observe(state, rules, Viewer::Player(player)));
        assert_eq!(seen(&world), seen(state), "{player:?}'s world shows another game");
        assert_eq!(
            world.world(rules, player, WORLD_SEED),
            world,
            "{player:?}'s world of its world is another"
        );
    }
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

// covers: GAM-HER-001, GAM-RES-001, GAM-TEM-004
#[test]
fn a_world_shows_its_viewer_the_game_and_is_its_own_world() {
    let rules = rules();
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    holds(&state, &rules);
    let world = state.world(&rules, RED, WORLD_SEED);
    // Red's own hero as it is; Blue's its type's starting record, Blue's treasury empty.
    let (own, blue) = (HeroId::new(0), HeroId::new(1));
    assert_eq!(world.hero(own), state.hero(own));
    assert_eq!(world.hero(blue), guessed(rules.core(), ORRIN).as_ref());
    assert_ne!(world.hero(blue), state.hero(blue));
    assert_eq!(world.treasury(RED), state.treasury(RED));
    assert!(world.treasury(BLUE).unwrap().iter().all(|&amount| amount == 0));
    // Every stream from the world's seed.
    assert_eq!(world.state_hash(), state.world(&rules, RED, WORLD_SEED).state_hash());
    assert_ne!(
        world.state_hash(),
        state.world(&rules, RED, WORLD_SEED + 1).state_hash()
    );
}

// covers: GAM-HER-001, GAM-RES-001
#[test]
fn two_games_that_differ_only_in_what_a_player_may_not_know_give_it_one_world() {
    let rules = rules();
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    let blue = HeroId::new(1);
    let mut other = state.clone();
    other.set_resource(BLUE, ResourceId::from_raw(0), 777);
    other.set_mana(blue, 3);
    other.set_spells(blue, Vec::new());
    other.set_backpack(blue, Vec::new());
    let seen = |state: &GameState| observe(state, &rules, Viewer::Player(RED));
    assert_eq!(seen(&other), seen(&state));
    assert_ne!(other, state);
    assert_eq!(
        other.world(&rules, RED, WORLD_SEED),
        state.world(&rules, RED, WORLD_SEED)
    );
    // Blue sees them: its world moves.
    assert_ne!(
        other.world(&rules, BLUE, WORLD_SEED),
        state.world(&rules, BLUE, WORLD_SEED)
    );
}
