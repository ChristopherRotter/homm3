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

fn starts(all: &[(ZoneKind, i32, i32)], connections: &[[usize; 2]]) -> Starts {
    let connections: Vec<KeptConnection> = (connections.iter())
        .map(|&[a, b]| connection(a, b, false))
        .collect();
    let mut positions = [None; COLOURS];
    (positions[0], positions[1], positions[7]) = (Some(4), Some(0), Some(1));
    Starts::new(&zones(all), &connections, &positions)
}

/// A zone of `area` around `at`, in cells.
fn plot(area: u64, at: [u64; 2]) -> Plot {
    Plot::new(area, area, at.map(|v| v * area))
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
    let map = [
        plot(50, [0, 0]),
        plot(160, [6, 8]),
        plot(45, [30, 0]),
        plot(9, [0, 0]),
    ];
    // Land 50, 40 and 45 for one demand; ways 5 (of 0 and 10), 10 and 30.
    let unequal = all.unequal(WHOLE, |k| map[k]);
    assert_eq!(unequal, [Some(2_000), Some(8_333)]);
    // As exact as it is asked for.
    assert_eq!(all.unequal(1 << 20, |k| map[k])[0], Some(209_715));
    // Without the middle of zone 3, one way alone is left, zone 0's and 1's.
    let one_way = |k: usize| if k == 3 { Plot::default() } else { map[k] };
    assert_eq!(all.unequal(WHOLE, one_way), [Some(2_000), Some(0)]);
    // A start without land is served nothing; nor has it a way.
    let no_land = |k: usize| if k == 1 { Plot::default() } else { map[k] };
    assert_eq!(all.unequal(WHOLE, no_land), [Some(WHOLE), Some(WHOLE)]);
    assert_eq!(all.unequal(WHOLE, |_| Plot::default()), [Some(0), None]);
}

// covers: RMG-AIM-013
/// Nothing to compare with one player; no ways where fewer than two starts have a connection.
#[test]
fn one_start_is_equal_to_itself() {
    let map = |k: usize| plot(10 + k as u64, [k as u64, 0]);
    let one = starts(&[(HumanStart, 0, 10), (Treasure, 0, 10)], &[[0, 1]]);
    assert_eq!(one.unequal(WHOLE, map), [None, None]);
    assert_eq!(Starts::default().unequal(WHOLE, map), [None, None]);
    let two = [(HumanStart, 0, 10), (HumanStart, 1, 10), (Treasure, 0, 10)];
    let unequal = |ends: &[[usize; 2]]| starts(&two, ends).unequal(WHOLE, map);
    assert_eq!(unequal(&[]), [Some(909), None]);
    assert_eq!(unequal(&[[0, 2]]), [Some(909), None]);
    assert_eq!(unequal(&[[0, 2], [1, 2]]), [Some(909), Some(5_000)]);
}

/// The greatest land and demands there can be keep their room.
#[test]
fn the_greatest_numbers_fit() {
    let all = [(HumanStart, 0, i32::MAX), (HumanStart, 1, 1)];
    let both = starts(&all, &[[0, 1]]);
    let most = Plot::new((1 << 40) - 1, 144 * 144, [143 * 144 * 144; 2]);
    let map = |k: usize| {
        if k == 0 {
            Plot::new(1, 1, [0; 2])
        } else {
            most
        }
    };
    assert_eq!(both.unequal(1 << 20, map), [Some(1 << 20), Some(0)]);
    assert_eq!(most.middle, Some([143 * 256; 2]));
}
