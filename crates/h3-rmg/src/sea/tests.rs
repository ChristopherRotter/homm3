use alloc::vec::Vec;

use h3_kernel::StreamId;

use super::*;
use crate::objective::SEA_TARGETS;
use crate::objectives::AIMS;
use crate::part::{Zone, ZoneKind};
use crate::tests::zone;

fn objectives(sea_chance: u16) -> Objectives {
    Objectives {
        template: None,
        weights: [1; AIMS],
        bounds: [None; AIMS],
        sea_chance,
        sea: SEA_TARGETS,
        gate_room: 0,
        work: 0,
        tries: 1,
        attempts: 1,
        redraws: 0,
        recounts: 0,
        fairness: crate::Fairness::default(),
        look: None,
    }
}

fn zones(base: i32, n: usize) -> Vec<Zone> {
    let one = Zone {
        base_size: base,
        ..zone(1, ZoneKind::Treasure, [0, 8], [0, 8], 0)
    };
    alloc::vec![one; n]
}

fn map(zones: &[Zone], levels: i32, water: Water) -> PlacementInput<'_> {
    PlacementInput {
        zones,
        connections: &[],
        positions: &[None; 8],
        town_types: &[],
        side: 36,
        levels,
        water,
        partition_units: true,
    }
}

/// The map's layout stream before its first try.
fn layouts(seed: u64) -> Rng {
    Rng::for_stream(seed, StreamId::MAP_LAYOUT)
}

// covers: RMG-AIM-012
/// With normal water the chance decides; without water, with islands and where the chance is sure
/// nothing is drawn, so the tries draw as they would without it.
#[test]
fn a_map_with_normal_water_draws_its_kind() {
    let zones = zones(5, 4);
    let kinds = |chance: u16| {
        let o = objectives(chance);
        let targets = (0..2_000).map(|seed| {
            let one = o.meant(&map(&zones, 1, Water::Normal), &mut layouts(seed));
            // Once drawn, the kind stays.
            assert_eq!(one.sea_chance, 10_000);
            assert_eq!(one.sea[1], SEA_TARGETS[1]);
            one.sea[0]
        });
        let targets: Vec<u16> = targets.collect();
        assert!(targets.iter().all(|&t| t == 0 || t == SEA_TARGETS[0]));
        targets.iter().filter(|&&t| t > 0).count()
    };
    assert_eq!(kinds(0), 0);
    assert!((1_130..1_270).contains(&kinds(6_000)));
    assert!(kinds(9_999) >= 1_998);
    for (water, chance) in [
        (Water::None, 0),
        (Water::Islands, 0),
        (Water::Normal, 10_000),
    ] {
        let mut stream = layouts(3);
        let o = objectives(chance);
        assert_eq!(o.meant(&map(&zones, 1, water), &mut stream), o);
        assert_eq!(stream.next_u64(), layouts(3).next_u64());
    }
}

// covers: RMG-AIM-012
/// A map has room for a sea when its zones' discs are at least four fifths of their bases: 4 zones
/// on 36 × 36 have discs of 10.16 cells, on two levels of 14.36. A sure chance asks for none.
#[test]
fn a_map_without_room_for_a_sea_is_meant_dry() {
    let meant = |base: i32, levels: i32, chance: u16| {
        let zones = zones(base, 4);
        let map = map(&zones, levels, Water::Normal);
        let seas = (0..200).filter(|&seed| {
            let o = objectives(chance).meant(&map, &mut layouts(seed));
            o.sea[0] > 0
        });
        seas.count() > 0
    };
    assert_eq!([12, 13].map(|base| meant(base, 1, 6_000)), [true, false]);
    assert_eq!([17, 18].map(|base| meant(base, 2, 6_000)), [true, false]);
    assert!(meant(13, 1, 10_000));
    // Bases of any size.
    assert!(meant(i32::MIN, 1, 6_000) && !meant(i32::MAX, 2, 6_000));
}

// covers: RMG-ZON-010
/// At the bare size step 2's own comparison refuses each of a zone's points, in whole cells; one
/// cell more keeps one.
#[test]
fn a_bare_zone_keeps_its_own_points_off() {
    let kept = |base: i32, size: i32| {
        // A size of 5 stands 7.07 off along each axis: 8 cells, 11.3 off.
        let diagonal = f64::from(size) * core::f64::consts::SQRT_2;
        let along = diagonal as i32 + 1;
        let far = (f64::from(2 * along * along)).sqrt() as i32;
        10 * far.max(2 * size) >= 8 * (base + size)
    };
    for base in 2..=1_024 {
        let bare = bare_size(base);
        assert!(!kept(base, bare) && kept(base, bare + 1), "{base}");
    }
    assert_eq!([1, 2, 8, 10, 20].map(bare_size), [1, 1, 4, 6, 13]);
}
