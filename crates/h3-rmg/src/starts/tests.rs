//! Which zones the players start in, and what is unequal of them.

use alloc::vec::Vec;

use super::*;
use crate::plan::tests::{connection, zone};

const WHOLE: u32 = 10_000;

/// Zones of (kind, position, base size).
fn zones(all: &[(ZoneKind, i32, i32)]) -> Vec<Zone> {
    (0..)
        .zip(all)
        .map(|(id, &(kind, position, base_size))| Zone {
            kind,
            ownership: position + 1,
            base_size,
            ..zone(id)
        })
        .collect()
}

/// Players at the positions 0, 1 and 7.
fn starts(all: &[(ZoneKind, i32, i32)], connections: &[[usize; 2]]) -> Starts {
    let connections: Vec<KeptConnection> = (connections.iter())
        .map(|&[a, b]| connection(a, b, false))
        .collect();
    let mut positions = [None; COLOURS];
    (positions[0], positions[1], positions[7]) = (Some(4), Some(0), Some(1));
    Starts::new(&zones(all), &connections, &positions)
}

/// The first three of zones joined by `links` as three players' starts, of one base size.
pub(crate) fn first_three(links: &[[u8; 2]]) -> Starts {
    let links: Vec<[usize; 2]> = links.iter().map(|l| l.map(usize::from)).collect();
    starts(&[0, 1, 7].map(|p| (HumanStart, p, 10)), &links)
}

/// The land and the ways of zones of (cells, middle in cells), without cells no land.
fn unequal(starts: &Starts, whole: u32, map: &[(u64, [u64; 2])]) -> [Option<u32>; 2] {
    let middle = |k: usize| centroid(map[k].0, map[k].1.map(|v| v * map[k].0));
    [starts.land(whole, |k| map[k].0), starts.ways(whole, middle)]
}

use ZoneKind::{ComputerStart, HumanStart, Junction, Treasure};

// covers: RMG-AIM-013
/// The start zones, human or computer, whose position has a colour; the zones beside each once.
#[test]
fn a_player_starts_where_a_position_has_a_colour() {
    let all = [
        (HumanStart, 0, 5),
        (Treasure, 1, 5),
        (ComputerStart, 1, 7),
        (HumanStart, 2, 5),
        (HumanStart, -1, 5),
        (Junction, 7, 5),
        (HumanStart, 8, 5),
        (HumanStart, 7, 0),
    ];
    let ends = [[0, 1], [5, 0], [1, 0], [2, 2], [7, 3], [1, 2], [3, 4]];
    let Starts(found) = starts(&all, &ends);
    let expected = [(0, 25, &[1, 5][..]), (2, 49, &[1]), (7, 1, &[3])];
    let expected = expected.map(|(zone, demand, beside)| Start {
        zone,
        demand,
        beside: beside.to_vec(),
    });
    assert_eq!(found, expected);
}

// covers: RMG-AIM-013
/// The land counts for its demand, a way from middle to middle; the least and the greatest of all.
#[test]
fn the_best_and_the_worst_served_are_compared() {
    let three = [
        (HumanStart, 0, 10),
        (HumanStart, 1, 20),
        (HumanStart, 7, 10),
        (Treasure, 0, 10),
    ];
    let all = starts(&three, &[[0, 3], [3, 1], [2, 3], [0, 1]]);
    let map = [(50, [0, 0]), (160, [6, 8]), (45, [30, 0]), (9, [0, 0])];
    // Land 50, 40 and 45 for one demand; ways 5 (of 0 and 10), 10 and 30.
    assert_eq!(unequal(&all, WHOLE, &map), [Some(2_000), Some(8_333)]);
    // As exact as it is asked for.
    assert_eq!(unequal(&all, 1 << 20, &map)[0], Some(209_715));
    // Without the middle of zone 3, one way alone is left, zone 0's and 1's.
    let without = |k: usize| {
        let mut map = map;
        map[k].0 = 0;
        unequal(&all, WHOLE, &map)
    };
    assert_eq!(without(3), [Some(2_000), Some(0)]);
    // A start without land is served nothing; nor has it a way.
    assert_eq!(without(1), [Some(WHOLE), Some(WHOLE)]);
    assert_eq!(unequal(&all, WHOLE, &[(0, [0; 2]); 4]), [Some(0), None]);
}

// covers: RMG-AIM-013
/// Nothing to compare with one player; no ways where fewer than two starts have a connection.
#[test]
fn one_start_is_equal_to_itself() {
    let map = [0, 1, 2].map(|k| (10 + k, [k, 0]));
    let one = starts(&[(HumanStart, 0, 10), (Treasure, 0, 10)], &[[0, 1]]);
    assert_eq!(unequal(&one, WHOLE, &map), [None, None]);
    assert_eq!(unequal(&Starts::default(), WHOLE, &map), [None, None]);
    let two = [(HumanStart, 0, 10), (HumanStart, 1, 10), (Treasure, 0, 10)];
    let of = |ends: &[[usize; 2]]| unequal(&starts(&two, ends), WHOLE, &map);
    assert_eq!(of(&[]), [Some(909), None]);
    assert_eq!(of(&[[0, 2]]), [Some(909), None]);
    assert_eq!(of(&[[0, 2], [1, 2]]), [Some(909), Some(5_000)]);
}

/// The greatest land and demands there can be keep their room.
#[test]
fn the_greatest_numbers_fit() {
    let all = [(HumanStart, 0, i32::MAX), (HumanStart, 1, 1)];
    let both = starts(&all, &[[0, 1]]);
    let area = |k: usize| [1, (1 << 40) - 1][k];
    assert_eq!(both.land(1 << 20, area), Some(1 << 20));
    let corner = centroid(144 * 144, [143 * 144 * 144; 2]);
    assert_eq!(corner, Some([143 * 256; 2]));
    let middle = |k: usize| [Some([0; 2]), corner][k];
    assert_eq!(both.ways(1 << 20, middle), Some(0));
}
