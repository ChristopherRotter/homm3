//! The stub's uniform positions (RMG-STUB-5) keep the seam's promises.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::objectives::AIMS;
use crate::tests::zone;

const OBJECTIVES: Objectives = Objectives {
    template: None,
    weights: [1; AIMS],
    bounds: [None; AIMS],
    sea: [2_000, 5_000],
    work: 0,
    tries: 1,
};

/// A probe that draws no layout.
struct Refusing;

impl Probe for Refusing {
    fn draw(&mut self, _layout: &[Placement]) -> Option<Drawn<'_>> {
        None
    }
}

fn placed(zones: &[Zone], town_types: &[i32], side: i32, levels: i32, seed: u64) -> Vec<Placement> {
    let input = PlacementInput {
        zones,
        connections: &[],
        town_types,
        side,
        levels,
        water: Water::Normal,
    };
    place(
        &input,
        &OBJECTIVES,
        0,
        &mut Refusing,
        &mut Rng::from_seed(seed),
    )
}

// covers: RMG-ZON-004
/// Each zone stands on a cell of its own off the map's edge; a start zone goes underground only
/// with a town of the underground, another zone whatever its town; one level has no other.
#[test]
fn zones_stand_apart_on_the_levels_they_may() {
    let kinds = [
        (ZoneKind::HumanStart, 0),
        (ZoneKind::ComputerStart, 8),
        (ZoneKind::HumanStart, 4),
        (ZoneKind::Treasure, -1),
        (ZoneKind::Junction, 0),
    ];
    let row = |k: usize| zone(k as i32, kinds[k % 5].0, [0, 8], [0, 8], 0);
    // As many zones as the inner cells of a tiny map.
    let zones: Vec<Zone> = (0..100).map(row).collect();
    let towns: Vec<i32> = (0..100).map(|k| kinds[k % 5].1).collect();
    for seed in 0..8 {
        let one = placed(&zones, &towns, 18, 1, seed);
        let two = placed(&zones, &towns, 18, 2, seed);
        for (out, levels) in [(&one, 1), (&two, 2)] {
            assert_eq!(out.len(), zones.len());
            let mut at: Vec<[i32; 3]> = out.iter().map(|p| p.position).collect();
            at.sort_unstable();
            at.dedup();
            assert_eq!(at.len(), zones.len());
            for [x, y, z] in at {
                assert!((4..14).contains(&x) && (4..14).contains(&y) && (0..levels).contains(&z));
            }
        }
        let below = |k: usize| two.iter().skip(k).step_by(5).filter(|p| p.position[2] == 1);
        assert_eq!([below(0).count(), below(1).count()], [0, 0]);
        for k in 2..5 {
            assert!((1..20).contains(&below(k).count()));
        }
        assert_eq!(placed(&zones, &towns, 18, 2, seed), two);
    }
    assert_ne!(
        placed(&zones, &towns, 18, 1, 0),
        placed(&zones, &towns, 18, 1, 1)
    );
}

/// A size is the radius of the zone's share of its level: one zone alone has the disc of the whole
/// level's area (36 cells: 20.3), a zone of a tenth of its base next to none.
#[test]
fn sizes_are_the_shares_radii() {
    let sized = |bases: &[i32]| -> Vec<i32> {
        let zones: Vec<Zone> = (0..)
            .zip(bases)
            .map(|(k, &base_size)| Zone {
                base_size,
                ..zone(k, ZoneKind::Treasure, [0, 8], [0, 8], 0)
            })
            .collect();
        let towns = vec![-1; bases.len()];
        let out = placed(&zones, &towns, 36, 1, 7);
        out.iter().map(|p| p.size).collect()
    };
    assert_eq!(sized(&[10]), [20]);
    assert_eq!(sized(&[10, 10]), [14, 14]);
    assert_eq!(sized(&[20, 10]), [18, 9]);
    assert_eq!(sized(&[100, 1, 0]), [20, 1, 1]);
    assert_eq!(sized(&[0]), [1]);
    assert_eq!(sized(&[i32::MIN, i32::MAX]), [14, 14]);
    assert_eq!(sized(&[]), []);
}

/// Nothing of the input makes it panic or run on: no side, more zones than cells.
#[test]
fn a_map_without_room_still_ends() {
    let zones = [0, 1].map(|k| zone(k, ZoneKind::Treasure, [0, 8], [0, 8], 0));
    for side in [0, 1, -1] {
        let out = placed(&zones, &[-1, -1], side, 1, 3);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|p| p.position == [4, 4, 0] && p.size == 1));
    }
    let far = placed(&zones, &[-1, -1], i32::MAX, 1, 3);
    assert!(far.iter().all(|p| p.size > 0));
}
