//! Tests of a player's world's sight and gates (E31 T6g, `world.rs`): the sight's planes and its
//! windows read a row of eight columns at a time give what the tile-by-tile reads gave before them
//! (the explored layer, the fringe of ADV-FOG-005, ADV-FOG-004's tiles seen whole under
//! `ADV-QUIRK-1`, E08 decision 40's monster on the fringe), on maps of every width around a word's
//! and anchors past every edge; a kept Subterranean Gate leads where the game's does or nowhere.

use proptest::prelude::*;

use super::teleporters::{at, teleporter_rules};
use super::world::{SHOWN, heroes, owned, setup_with, world_rules};
use super::*;
use crate::fog::{on_fringe, reveal};
use crate::persistent::BitGrid;
use crate::setup::{Holds, TileMask};
use crate::state::world::Sight;

/// Whether the tile-by-tile reads saw `pos` ([`Sight::sees`]'s model): explored, or on the
/// fringe where the fringe shows objects or the object is a monster.
fn model_sees(explored: &BitGrid, pos: Pos, shows_objects: bool, monster: bool) -> bool {
    explored.get(pos) || ((shows_objects || monster) && on_fringe(explored, pos))
}

/// The footprint's tiles `model_sees` holds, as a [`TileMask`]'s bits; a tile off the map is not.
fn model_window(explored: &BitGrid, object: &MapObject, shows_objects: bool, monster: bool) -> u64 {
    let footprint = object.blocked.bits() | object.visitable.bits() | object.drawn.bits();
    let anchor = object.anchor;
    let columns = TileMask::COLUMNS;
    (0..TileMask::ROWS)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .filter(|&(column, row)| {
            let at = u32::from(row) * u32::from(columns) + u32::from(column);
            let pos = anchor
                .x
                .checked_sub(u16::from(column))
                .zip(anchor.y.checked_sub(u16::from(row)))
                .map(|(x, y)| Pos::new(x, y, anchor.level));
            footprint >> at & 1 == 1
                && pos.is_some_and(|pos| {
                    pos.x < explored.width()
                        && pos.y < explored.height()
                        && model_sees(explored, pos, shows_objects, monster)
                })
        })
        .fold(0, |bits, (column, row)| {
            bits | 1 << (u32::from(row) * u32::from(columns) + u32::from(column))
        })
}

/// A map object of the world tests' map, every field but its anchor and masks.
fn template() -> MapObject {
    let rules = world_rules(true);
    let state = owned(&rules, &setup_with(&rules, &[], heroes(), vec![]));
    state.map.objects[0].clone()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// On random explored tiles of maps 1 to 140 wide (one to three words a row) and 1 to 12 high on
    /// two levels, every tile's sight and every footprint's window, anchored anywhere up to past
    /// the right and bottom edges, are the tile-by-tile reads', in either profile, a monster or
    /// not.
    #[test]
    fn the_worlds_sight_reads_what_the_tiles_read(
        width in 1u16..=140,
        height in 1u16..=12,
        seed in proptest::collection::vec((0u16..140, 0u16..12, 0u8..2), 0..40),
        objects in proptest::collection::vec(
            (0u16..=148, 0u16..=18, 0u8..2, any::<u64>(), any::<u64>(), any::<u64>()),
            1..24,
        ),
        shows_objects in any::<bool>(),
    ) {
        let mut explored = BitGrid::new(width, height, 2);
        for (x, y, level) in seed {
            explored.set(Pos::new(x % width, y % height, level), true);
        }
        let sight = Sight::new(Some(&explored), (width, height, 2), shows_objects);
        for level in 0..2 {
            for y in 0..height {
                for x in 0..width {
                    let pos = Pos::new(x, y, level);
                    prop_assert_eq!(
                        sight.shows(pos),
                        model_sees(&explored, pos, shows_objects, false)
                    );
                }
            }
        }
        let base = template();
        for (x, y, level, blocked, visitable, drawn) in objects {
            let object = MapObject {
                anchor: Pos::new(x, y, level),
                blocked: TileMask::from_bits(blocked),
                visitable: TileMask::from_bits(visitable >> 16),
                drawn: TileMask::from_bits(drawn >> 32),
                ..base.clone()
            };
            for monster in [false, true] {
                prop_assert_eq!(
                    sight.sees(&object, monster),
                    model_window(&explored, &object, shows_objects, monster),
                    "{:?} monster {}",
                    object.anchor,
                    monster
                );
            }
        }
    }
}

/// A viewer not of the game sees nothing, a footprint off the map's top and left edges neither.
#[test]
fn a_sight_without_explored_tiles_sees_nothing() {
    let sight = Sight::new(None, (70, 4, 1), true);
    let object = MapObject {
        anchor: Pos::new(66, 3, 0),
        blocked: TileMask::from_bits(u64::MAX),
        ..template()
    };
    assert!(!sight.shows(Pos::new(66, 3, 0)));
    assert_eq!(sight.sees(&object, true), 0);
}

// covers: ADV-TEL-002
#[test]
fn a_kept_gate_leads_where_the_games_does_or_nowhere() {
    // The game pairs A (0, 0) with B below it and C (5, 0) with D below it (the walk's order: A
    // takes the nearest on another level). Red sees A and D alone: paired anew they would lead to
    // each other; in red's world each leads nowhere. Seen with its pair, a gate keeps it.
    let rules = teleporter_rules();
    let mut setup = crate::testing::world(&["gggggggg"; 8], 2, vec![]);
    let gate = |anchor| ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.1.object_type_by_key("t:underground_gate"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    };
    let (a, b, c, d) = (at(0, 0, 0), at(0, 0, 1), at(5, 0, 0), at(5, 0, 1));
    setup
        .map
        .objects
        .extend([gate(a), gate(c), gate(b), gate(d)]);
    let red = PlayerId::new(0);
    let mut state = crate::testing::started(&rules, &setup).unwrap();
    let pairs = state.map.channels();
    assert_eq!((pairs.gate_pair(a), pairs.gate_pair(c)), (Some(b), Some(d)));
    let sees = |state: &mut AdventureState, tile| reveal(state.explored_mut(red).0, tile, 0);
    sees(&mut state, a);
    sees(&mut state, d);
    let world = state.world(&rules.0, &rules.1, red, &SHOWN);
    let kept = world.map.channels();
    assert_eq!(kept.gates().len(), 2);
    assert_eq!((kept.gate_pair(a), kept.gate_pair(d)), (None, None));
    sees(&mut state, b);
    let world = state.world(&rules.0, &rules.1, red, &SHOWN);
    let kept = world.map.channels();
    assert_eq!(
        (kept.gate_pair(a), kept.gate_pair(b), kept.gate_pair(d)),
        (Some(b), Some(a), None)
    );
}
