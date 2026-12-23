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
        sea_least: SEA_TARGETS[0],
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
/// A map meant to have a sea draws how much, evenly from the least target to the greatest, both met; a
/// dry one and one with islands draw nothing more, and a least one at or over the target is none.
#[test]
fn a_sea_is_drawn_from_its_range() {
    let zones = &zones(5, 4);
    let drawn = |chance: u16, least: u16, water| {
        let o = Objectives {
            sea_least: least,
            ..objectives(chance)
        };
        (0..2_000).map(move |seed| {
            let mut stream = layouts(seed);
            let one = o.meant(&map(zones, 1, water), &mut stream);
            (one, stream.next_u64(), layouts(seed))
        })
    };
    let [normal, islands] = SEA_TARGETS;
    let targets = |chance| drawn(chance, normal - 9, Water::Normal).map(|(one, ..)| one.sea[0]);
    let mut met = [0; 10];
    for target in targets(10_000) {
        met[usize::from(target - (normal - 9))] += 1;
    }
    assert!(met.iter().all(|n| (150..250).contains(n)), "{met:?}");
    let seas = targets(6_000).filter(|&target| target > 0).count();
    assert!((1_130..1_270).contains(&seas), "{seas}");
    for (chance, least, water, draws) in [
        (10_000, normal, Water::Normal, 0),
        (10_000, normal + 1, Water::Normal, 0),
        (0, 1, Water::Normal, 1),
        (10_000, 1, Water::Islands, 0),
    ] {
        for (one, next, mut fresh) in drawn(chance, least, water).take(5) {
            for _ in 0..draws {
                fresh.below(WORST);
            }
            assert_eq!(next, fresh.next_u64());
            let target = if chance == 0 { 0 } else { normal };
            assert_eq!(one.sea, [target, islands]);
        }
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

// covers: RMG-AIM-012
/// The sea leaves the smallest zone a player starts in 84 cells: of 1 296 cells a start of base 10
/// beside another and a zone of 20 gets a sixth, 216, of 2 592 twice as many. A target under that stays
/// as drawn, and the draws stay what they were.
#[test]
fn a_sea_leaves_the_starts_their_land() {
    let start = |base: i32, ownership: i32| Zone {
        base_size: base,
        ..zone(1, ZoneKind::HumanStart, [0, 8], [0, 8], ownership)
    };
    let positions = [Some(0), Some(1), None, None, None, None, None, None];
    let meant = |starts: [i32; 3], levels: i32, least: u16, target: u16, seed: u64| {
        let [first, second, unused] = starts;
        let mut zones = zones(20, 1);
        zones.extend([start(first, 1), start(second, 2), start(unused, 3)]);
        let map = PlacementInput {
            positions: &positions,
            ..map(&zones, levels, Water::Normal)
        };
        let o = Objectives {
            sea_least: least,
            sea: [target, SEA_TARGETS[1]],
            ..objectives(10_000)
        };
        let mut stream = layouts(seed);
        let one = o.meant(&map, &mut stream);
        assert_eq!((one.sea_least, one.sea[1]), (one.sea[0], SEA_TARGETS[1]));
        (one.sea[0], stream.next_u64())
    };
    let most = |starts: [i32; 3], levels: i32| meant(starts, levels, 10_000, 10_000, 1).0;
    // The third start, of base 1, is no player's: it takes a six hundredth, no more.
    assert_eq!(most([10, 10, 1], 1), 10_000 - 3_896);
    assert_eq!(most([10, 10, 1], 2), 10_000 - 1_948);
    // The smaller of the players' two, whichever it is.
    assert_eq!(most([8, 10, 1], 1), most([10, 8, 1], 1));
    assert!(most([8, 10, 1], 1) < most([10, 10, 1], 1));
    // No room for any sea, for bases of any size.
    assert_eq!(most([1, 10, 1], 1), 0);
    assert_eq!(most([i32::MIN, i32::MAX, i32::MAX], 2), 0);
    let mut held = 0;
    for seed in 0..200 {
        // A start of base 100 has room for any sea drawn here.
        let (free, next) = meant([100, 100, 1], 1, 5_000, 7_000, seed);
        assert!((5_000..=7_000).contains(&free));
        let cap = most([10, 10, 1], 1);
        assert_eq!(
            meant([10, 10, 1], 1, 5_000, 7_000, seed),
            (free.min(cap), next)
        );
        held += usize::from(free > cap);
    }
    assert!((60..120).contains(&held), "{held}");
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
