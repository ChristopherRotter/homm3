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
        sea_chance: [sea_chance; 2],
        sea_least: SEA_TARGETS,
        sea: SEA_TARGETS,
        gate_room: 0,
        work: 0,
        tries: 1,
        attempts: 1,
        redraws: 0,
        recounts: 0,
        passages_hold: false,
        moves: 0,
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

/// The two waters, each at its place in the objectives.
const WATERS: [Water; 2] = [Water::Normal, Water::Islands];

// covers: RMG-AIM-012
/// The water's own chance decides, with normal water and with islands; without water and where the
/// chance is sure nothing is drawn, so the tries draw as they would without it.
#[test]
fn a_map_with_water_draws_its_kind() {
    let zones = zones(5, 4);
    let kinds = |water: usize, chance: u16| {
        let mut o = objectives(10_000);
        o.sea_chance[water] = chance;
        let targets = (0..2_000).map(|seed| {
            let one = o.meant(&map(&zones, 1, WATERS[water]), &mut layouts(seed));
            // Once drawn, the kind stays.
            assert_eq!(one.sea_chance, [10_000; 2]);
            assert_eq!(one.sea[1 - water], SEA_TARGETS[1 - water]);
            one.sea[water]
        });
        let targets: Vec<u16> = targets.collect();
        assert!(targets.iter().all(|&t| t == 0 || t == SEA_TARGETS[water]));
        targets.iter().filter(|&&t| t > 0).count()
    };
    for water in [0, 1] {
        assert_eq!(kinds(water, 0), 0);
        assert!((1_130..1_270).contains(&kinds(water, 6_000)));
        assert!(kinds(water, 9_999) >= 1_998);
    }
    for (water, chance) in [
        (Water::None, 0),
        (Water::Normal, 10_000),
        (Water::Islands, 10_000),
    ] {
        let mut stream = layouts(3);
        let o = objectives(chance);
        assert_eq!(o.meant(&map(&zones, 1, water), &mut stream), o);
        assert_eq!(stream.next_u64(), layouts(3).next_u64());
    }
}

// covers: RMG-AIM-012
/// A map meant to have a sea draws how much, evenly from its water's least target to the greatest, both
/// met; a dry one draws nothing more, and a least one at or over the target is none.
#[test]
fn a_sea_is_drawn_from_its_range() {
    let zones = &zones(5, 4);
    let drawn = |water: usize, chance: u16, least: u16| {
        let mut o = objectives(chance);
        o.sea_least[water] = least;
        (0..2_000).map(move |seed| {
            let mut stream = layouts(seed);
            let one = o.meant(&map(zones, 1, WATERS[water]), &mut stream);
            assert_eq!(one.sea[1 - water], SEA_TARGETS[1 - water]);
            (one.sea[water], stream.next_u64(), layouts(seed))
        })
    };
    for water in [0, 1] {
        let most = SEA_TARGETS[water];
        let mut met = [0; 10];
        for (target, ..) in drawn(water, 10_000, most - 9) {
            met[usize::from(target - (most - 9))] += 1;
        }
        assert!(met.iter().all(|n| (150..250).contains(n)), "{met:?}");
        let seas = drawn(water, 6_000, most - 9).filter(|drawn| drawn.0 > 0);
        let seas = seas.count();
        assert!((1_130..1_270).contains(&seas), "{seas}");
        for (chance, least, draws) in [(10_000, most, 0), (10_000, most + 1, 0), (0, 1, 1)] {
            for (target, next, mut fresh) in drawn(water, chance, least).take(5) {
                for _ in 0..draws {
                    fresh.below(WORST);
                }
                assert_eq!(next, fresh.next_u64());
                assert_eq!(target, if chance == 0 { 0 } else { most });
            }
        }
    }
}

// covers: RMG-AIM-012
/// A map has room for a sea when its zones' discs are at least four fifths of their bases: 4 zones
/// on 36 × 36 have discs of 10.16 cells, on two levels of 14.36. A sure chance asks for none, and
/// islands never do.
#[test]
fn a_map_without_room_for_a_sea_is_meant_dry() {
    let seas = |base: i32, levels: i32, chance: u16, water: usize| {
        let zones = zones(base, 4);
        let map = map(&zones, levels, WATERS[water]);
        let seas = (0..200).filter(|&seed| {
            let o = objectives(chance).meant(&map, &mut layouts(seed));
            o.sea[water] > 0
        });
        seas.count() > 0
    };
    let meant = |base, levels, chance| seas(base, levels, chance, 0);
    assert_eq!([12, 13].map(|base| meant(base, 1, 6_000)), [true, false]);
    assert_eq!([17, 18].map(|base| meant(base, 2, 6_000)), [true, false]);
    assert!(meant(13, 1, 10_000));
    assert!(seas(13, 1, 6_000, 1));
    // Bases of any size.
    assert!(meant(i32::MIN, 1, 6_000) && !meant(i32::MAX, 2, 6_000));
}

// covers: RMG-AIM-012
/// The sea leaves the smallest zone a player starts in 84 cells, with islands 48: of 1 296 cells a start
/// of base 10 beside another and a zone of 20 gets a sixth, 216, of 2 592 twice as many. A target under
/// that stays as drawn, and the draws stay what they were.
#[test]
fn a_sea_leaves_the_starts_their_land() {
    let start = |base: i32, ownership: i32| Zone {
        base_size: base,
        ..zone(1, ZoneKind::HumanStart, [0, 8], [0, 8], ownership)
    };
    let positions = [Some(0), Some(1), None, None, None, None, None, None];
    let meant = |water: usize, starts: [i32; 3], levels: i32, [least, target]: [u16; 2], seed| {
        let [first, second, unused] = starts;
        let mut zones = zones(20, 1);
        zones.extend([start(first, 1), start(second, 2), start(unused, 3)]);
        let map = PlacementInput {
            positions: &positions,
            ..map(&zones, levels, WATERS[water])
        };
        let mut o = objectives(10_000);
        (o.sea_least[water], o.sea[water]) = (least, target);
        let mut stream = layouts(seed);
        let one = o.meant(&map, &mut stream);
        assert_eq!(one.sea_least[water], one.sea[water]);
        assert_eq!(one.sea[1 - water], SEA_TARGETS[1 - water]);
        (one.sea[water], stream.next_u64())
    };
    let all = [10_000; 2];
    let most = |starts: [i32; 3], levels: i32| meant(0, starts, levels, all, 1).0;
    // The third start, of base 1, is no player's: it takes a six hundredth, no more.
    assert_eq!(most([10, 10, 1], 1), 10_000 - 3_896);
    assert_eq!(most([10, 10, 1], 2), 10_000 - 1_948);
    let islands = [1, 2].map(|levels| meant(1, [10, 10, 1], levels, all, 1).0);
    assert_eq!(islands, [10_000 - 2_226, 10_000 - 1_113]);
    // The smaller of the players' two, whichever it is.
    assert_eq!(most([8, 10, 1], 1), most([10, 8, 1], 1));
    assert!(most([8, 10, 1], 1) < most([10, 10, 1], 1));
    // No room for any sea, for bases of any size.
    assert_eq!(most([1, 10, 1], 1), 0);
    assert_eq!(most([i32::MIN, i32::MAX, i32::MAX], 2), 0);
    for water in [0, 1] {
        let cap = meant(water, [10, 10, 1], 1, all, 1).0;
        let range = [cap - 1_000, cap + 1_000];
        let mut held = 0;
        for seed in 0..200 {
            // A start of base 100 has room for any sea drawn here.
            let (free, next) = meant(water, [100, 100, 1], 1, range, seed);
            assert!((range[0]..=range[1]).contains(&free));
            let kept = (free.min(cap), next);
            assert_eq!(meant(water, [10, 10, 1], 1, range, seed), kept);
            held += usize::from(free > cap);
        }
        assert!((60..140).contains(&held), "{held}");
    }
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
