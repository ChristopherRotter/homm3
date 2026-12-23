use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::part::Connection;
use crate::template::KeptConnection;
use crate::tests::zone;

fn zones(kinds: &[(ZoneKind, i32)]) -> Vec<Zone> {
    (0..)
        .zip(kinds)
        .map(|(k, &(kind, base_size))| Zone {
            base_size,
            ..zone(k, kind, [0, 8], [0, 8], 0)
        })
        .collect()
}

fn input<'a>(zones: &'a [Zone], town_types: &'a [i32], levels: i32) -> PlacementInput<'a> {
    PlacementInput {
        zones,
        connections: &[],
        positions: &[None; 8],
        town_types,
        side: 36,
        levels,
        water: Water::None,
        partition_units: true,
    }
}

const TREASURE: ZoneKind = ZoneKind::Treasure;

// covers: RMG-AIM-006, RMG-ZON-006
/// The demands go with the bases' squares, the discs cover the map: with 10 beside 20 on 36 × 36 a
/// fifth of it is a disc of radius 9.08. A size is the radius times the factor, one cell at least.
#[test]
fn a_zone_asks_for_its_base_squared() {
    let all = zones(&[(TREASURE, 10), (TREASURE, 20)]);
    let problem = Problem::new(&input(&all, &[], 1), None);
    assert_eq!((problem.zones(), problem.levels), (2, 1));
    assert_eq!((problem.cells, problem.side), (36, 9_216));
    assert_eq!(problem.demand, [100, 400]);
    assert_eq!(problem.radius, [2_325, 4_650]);
    let sizes = |factor| [0, 1].map(|k| problem.size(k, 0, factor));
    assert_eq!(sizes(UNIT), [9, 18]);
    assert_eq!(sizes(UNIT / 2), [5, 9]);
    assert_eq!(sizes(0), [1, 1]);
    assert_eq!(sizes(-5), [1, 1]);
    assert_eq!(sizes(i32::MAX), [36, 73]);
    // Two levels have twice the land.
    let two = Problem::new(&input(&all, &[], 2), None);
    assert_eq!(two.radius, [3_288, 6_576]);
}

// covers: RMG-ZON-006, RMG-ZON-010
/// A map meant dry has sizes on level 0 that keep its zones' own points off, whatever the factor:
/// under two thirds of the bases where step 2 compares with those, else four times the discs. The
/// underground's stay as they are, and there is no factor to move.
#[test]
fn a_dry_maps_sizes_keep_the_sea_off() {
    let all = zones(&[(TREASURE, 10), (TREASURE, 20)]);
    let made = |sea, partition_units| {
        let mut input = input(&all, &[], 2);
        (input.water, input.partition_units) = (Water::Normal, partition_units);
        Problem::new(&input, sea)
    };
    let sizes = |p: &Problem, level, factor| [0, 1].map(|k| p.size(k, level, factor));
    for units in [true, false] {
        let sea = made(Some(4_500), units);
        assert!(sea.scales() && !sea.dry());
        assert_eq!(sizes(&sea, 0, UNIT), [13, 26]);
        let dry = made(Some(0), units);
        assert!(dry.dry() && !dry.scales());
        assert_eq!(sizes(&dry, 1, UNIT), [13, 26]);
        assert_eq!(sizes(&dry, 1, UNIT / 2), [6, 13]);
        assert_eq!(
            [UNIT, UNIT / 4].map(|f| sizes(&dry, 0, f)),
            match units {
                true => [[6, 13], [3, 6]],
                false => [[51, 103]; 2],
            }
        );
    }
    let none = made(None, true);
    assert!(!none.dry() && !none.scales());
    // Islands have a sea whatever is asked for: its size is searched, to none too.
    let mut islands = input(&all, &[], 2);
    islands.water = Water::Islands;
    let least = Problem::new(&islands, Some(0));
    assert!(!least.dry() && least.scales());
    assert_eq!(sizes(&least, 0, UNIT), [13, 26]);
}

// covers: RMG-ZON-010
/// With normal water the factor stays where some zone's size still passes its bare one: at half a
/// cell over 6 for a disc of 12.84, or over 13 for one of 25.69. It is the size asked for at most,
/// and where nothing hangs on the bases a quarter.
#[test]
fn the_factor_stays_where_there_is_a_sea() {
    let least = |bases: [i32; 2], water, partition_units| {
        let all = zones(&bases.map(|b| (TREASURE, b)));
        let mut input = input(&all, &[], 2);
        (input.water, input.partition_units) = (water, partition_units);
        let p = Problem::new(&input, Some(4_500));
        let least = p.least_factor();
        let passes = |factor| (0..2).any(|k| p.size(k, 0, factor) > bare_size(p.base[k]));
        assert!(least <= FACTORS[0] || least == UNIT || passes(least) && !passes(least - 1));
        least
    };
    assert_eq!(least([10, 20], Water::Normal, true), 130);
    assert_eq!(least([1, 2], Water::Normal, true), FACTORS[0]);
    // No size asked for passes: as at the start.
    assert_eq!(least([100, 200], Water::Normal, true), UNIT);
    assert_eq!(least([10, 20], Water::Normal, false), FACTORS[0]);
    assert_eq!(least([10, 20], Water::Islands, true), FACTORS[0]);
    let none = Problem::new(
        &PlacementInput {
            water: Water::Normal,
            ..input(&[], &[], 1)
        },
        Some(1),
    );
    assert_eq!(none.least_factor(), UNIT);
}

/// Base sizes past what the model holds keep their proportion, those of no size ask for next to
/// nothing.
#[test]
fn any_base_size_is_held() {
    let all = zones(&[
        (TREASURE, i32::MAX),
        (TREASURE, i32::MAX / 2),
        (TREASURE, 0),
    ]);
    let problem = Problem::new(&input(&all, &[], 3), None);
    assert_eq!(problem.levels, 2);
    assert_eq!(problem.demand, [4_095 * 4_095, 2_047 * 2_047, 1]);
    assert_eq!(problem.base, [FAR_BASE, FAR_BASE, 1]);
    assert_eq!(problem.radius[2], 1);
    let none = Problem::new(&input(&[], &[], 1), None);
    assert_eq!(none.zones(), 0);
}

// covers: RMG-ZON-004
/// Only a start zone without an underground town is bound to level 0.
#[test]
fn a_start_zone_goes_underground_with_its_town() {
    let all = zones(&[
        (ZoneKind::HumanStart, 10),
        (ZoneKind::ComputerStart, 10),
        (TREASURE, 10),
        (ZoneKind::HumanStart, 10),
    ]);
    let anywhere = |levels| Problem::new(&input(&all, &[2, 4, 0], levels), None).anywhere;
    assert_eq!(anywhere(2), [false, true, true, false]);
    assert_eq!(anywhere(1), [false; 4]);
}

/// The connections between two different zones are the links; a level has step 2's points with
/// water or underground.
#[test]
fn links_join_two_zones() {
    let link = |zones| KeptConnection {
        zones,
        row: Connection {
            value: 0,
            wide: false,
            border_guard: false,
            players: [0, 8],
            humans: [0, 8],
            zones: [0, 0],
        },
        created: false,
    };
    let all = zones(&[(TREASURE, 10), (TREASURE, 10)]);
    let connections = [link([0, 1]), link([1, 1]), link([1, 0]), link([0, 2])];
    let mut input = input(&all, &[], 1);
    input.connections = &connections;
    let problem = Problem::new(&input, None);
    assert_eq!(problem.links, [[0, 1], [1, 0]]);
    assert_eq!([0, 1].map(|l| problem.has_points(l)), [false, true]);
    input.water = Water::Islands;
    assert!(Problem::new(&input, None).has_points(0));
}

/// Positions are written as whole cells on the map, the later of two zones on one cell to the
/// nearest free one, on another level where it is; the centres keep off the map's edge.
#[test]
fn a_layout_is_written_in_whole_cells() {
    let all = zones(&[(TREASURE, 10); 5]);
    let problem = Problem::new(&input(&all, &[], 2), None);
    let mut layout = Layout {
        at: vec![
            [2_559, 2_688],
            [2_560, 2_700],
            [2_560, 2_700],
            [2_560, 2_700],
            [-9, 9_999],
        ],
        level: vec![0, 0, 1, 0, 0],
        factor: UNIT,
    };
    let positions = |l: &Layout, p: &Problem| -> Vec<[i32; 3]> {
        l.write(p).iter().map(|p| p.position).collect()
    };
    assert_eq!(
        positions(&layout, &problem),
        [
            [10, 11, 0],
            [9, 10, 0],
            [10, 11, 1],
            [10, 10, 0],
            [0, 35, 0]
        ]
    );
    assert!(layout.write(&problem).iter().all(|p| p.size == 13));
    layout.clamp(&problem);
    assert_eq!(layout.at[4], [3 * UNIT, 32 * UNIT]);
    assert_eq!(layout.at[0], [2_559, 2_688]);
    let mut other = layout.clone();
    other.at[0] = [0, 0];
    other.copy_from(&layout);
    assert_eq!(other, layout);
    // No room at all: the zones share the only cell.
    let tiny = Problem {
        cells: 1,
        side: UNIT,
        ..problem
    };
    layout.clamp(&tiny);
    assert_eq!(layout.at, [[0, 0]; 5]);
    let all = positions(&layout, &tiny);
    assert_eq!(all, [[0, 0, 0], [0, 0, 0], [0, 0, 1], [0, 0, 0], [0, 0, 0]]);
}
