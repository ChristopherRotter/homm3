//! What a right press on a tile tells (ADV-INF-009; E24 L3): the actor's test and a look's calm;
//! the tile's facts are `h3_adventure`'s tests'.

use h3_adventure::{AdventureSpell, Pos};
use h3_contracts::PlayerId;

use super::casts::{cast_rules_with, game};
use super::*;
use crate::{TileGlance, tile_glance};

// covers: ADV-INF-009
#[test]
fn a_tile_tells_a_player_whether_it_can_be_dug_and_the_system_nothing() {
    let rules = cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
    });
    let state = game(&rules, &["t:summon"], 30, vec![]);
    let hash = state.state_hash();
    let asked = |actor, at| tile_glance(&state, &rules, actor, at);
    let red = Actor::Player(PlayerId::new(0));
    let free = TileGlance {
        diggable: true,
        guards: vec![],
        seer: None,
    };
    assert_eq!(asked(red, Pos::new(0, 0, 0)), Some(free));
    assert_eq!(asked(red, Pos::new(u16::MAX, 0, 0)), None);
    assert_eq!(asked(Actor::System, Pos::new(0, 0, 0)), None);
    assert_eq!(state.state_hash(), hash);
}
