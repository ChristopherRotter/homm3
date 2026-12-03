//! Tests of the Lookout's reveal at the build (E09 T69a, design note `E09-design.md` §128;
//! TWN-SGT-001): the build of a building with a `reveal` role reveals the building's own radius
//! around the town for its owner, told as the capture's reveal right after `TownBuilt`; a building
//! without one reveals nothing. On the town tests' game on a 48 × 48 map, both towns built by
//! nothing: red's town 0 on (1, 1), the fixture's lookout (`b11`, [`LOOKOUT_RADIUS`]) and silo
//! (`b10`, no reveal).

use alloc::vec::Vec;

use h3_adventure::{AdventureEventKind, Pos, Viewers};
use h3_contracts::{PlayerId, TownId};
use h3_towns::{BuildingsSetup, SlotSet};

use super::command::{build, run};
use super::{LOOKOUT_RADIUS, towns_rules_on, towns_setup};
use crate::{GameEvent, GameRuleset, GameSetup, GameState};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T0: TownId = TownId::new(0);
/// Red's town 0's entrance.
const GATE: Pos = Pos::new(1, 1, 0);
const SIDE: u16 = 48;
/// [`super::town_pack`]'s silo and lookout.
const SILO: usize = 10;
const LOOKOUT: usize = 11;

/// [`towns_setup`] on a 48 × 48 map with both towns built by nothing.
fn wide(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    let tile = setup.map.tiles[0];
    (setup.map.width, setup.map.height) = (SIDE, SIDE);
    setup.map.tiles = [tile; (SIDE as usize) * (SIDE as usize)].to_vec();
    for town in &mut setup.towns {
        town.buildings = BuildingsSetup::Custom {
            built: SlotSet::EMPTY,
            forbidden: SlotSet::EMPTY,
        };
    }
    setup
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(game: &GameState, player: PlayerId) -> Vec<bool> {
    (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| Pos::new(x, y, 0)))
        .map(|pos| game.adventure().is_explored(player, pos))
        .collect()
}

/// Whether `event` tells tiles revealed.
fn revealed(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::Adventure(e) if matches!(e.kind, AdventureEventKind::TilesRevealed { .. })
    )
}

// covers: TWN-SGT-001
#[test]
fn a_reveal_building_s_build_reveals_its_radius_for_the_owner_after_the_build() {
    let rules = towns_rules_on(false, SIDE);
    let fresh = GameState::new(&rules, &wide(&rules), 7).unwrap();
    // A building without a reveal role reveals nothing and tells none.
    let mut silo = fresh.clone();
    let events = run(&rules, &mut silo, RED, build(T0, SILO)).unwrap();
    assert!(!events.iter().any(revealed), "{events:?}");
    assert_eq!(explored(&silo, RED), explored(&fresh, RED));
    // The lookout: its radius's disc around the entrance (ADV-FOG-002's, within r² + r), past
    // the start's 5, for red alone.
    let mut lookout = fresh.clone();
    let events = run(&rules, &mut lookout, RED, build(T0, LOOKOUT)).unwrap();
    let radius = u32::from(LOOKOUT_RADIUS);
    let disc = |at: usize| {
        let pos = Pos::new(
            u16::try_from(at % usize::from(SIDE)).unwrap(),
            u16::try_from(at / usize::from(SIDE)).unwrap(),
            0,
        );
        let (dx, dy) = (pos.x.abs_diff(GATE.x), pos.y.abs_diff(GATE.y));
        u32::from(dx).pow(2) + u32::from(dy).pow(2) <= radius * radius + radius
    };
    let (before, after) = (explored(&fresh, RED), explored(&lookout, RED));
    for (at, (&was, &now)) in before.iter().zip(&after).enumerate() {
        assert_eq!(now, was || disc(at), "{at}");
    }
    let new = after
        .iter()
        .zip(&before)
        .filter(|&(&a, &b)| a && !b)
        .count();
    assert!(new > 0);
    assert_eq!(explored(&lookout, BLUE), explored(&fresh, BLUE));
    // Told right after the build, to red alone, with the count red had not explored.
    let built = events
        .iter()
        .position(|e| matches!(e, GameEvent::TownBuilt { .. }))
        .unwrap();
    let GameEvent::Adventure(told) = events[built + 1] else {
        panic!("{events:?}");
    };
    assert!(matches!(
        told.kind,
        AdventureEventKind::TilesRevealed { count, .. } if count == u32::try_from(new).unwrap()
    ));
    assert_eq!(told.seen_by, Viewers::NONE.with(RED));
    assert_eq!(events.iter().filter(|e| revealed(e)).count(), 1);
}
