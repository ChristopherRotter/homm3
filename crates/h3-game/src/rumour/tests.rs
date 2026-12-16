//! Unit tests of the tavern's rumour's draws (E24 M6 T6c1a, design note `E24-design-m6.md` §6.33):
//! a pick's rounds over the used flags (GAM-RUM-002, MCL-Q222), the leaders' tries (GAM-RUM-003)
//! and the map's regions (GAM-RUM-004, MCL-Q223 (2)). The draws in a game are the hire tests'
//! (`town/tests/hire/rumour.rs`).

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::hash::hash_of;
use proptest::prelude::{prop_assert, prop_assert_eq, proptest};

use super::*;

const RED: PlayerId = PlayerId::new(0);

// covers: GAM-RUM-002
#[test]
fn a_pick_tells_the_row_it_marks_each_once_a_round_then_clears_the_flags() {
    let mut used = vec![false; 5];
    let mut draws = Rng::from_seed(3);
    let round: BTreeSet<u16> = (0..5).filter_map(|_| pick(&mut used, &mut draws)).collect();
    // Each row once, row 0 too (MCL-Q222: the original never shows it), every flag set.
    assert_eq!(round, (0..5).collect());
    assert!(used.iter().all(|&set| set));
    // With none unused the flags are cleared first: the next round's first is the one set.
    let next = pick(&mut used, &mut draws).unwrap();
    let set: Vec<usize> = (used.iter().enumerate())
        .filter_map(|(at, &set)| set.then_some(at))
        .collect();
    assert_eq!(set, [usize::from(next)]);
    // A table without entries tells none.
    assert_eq!(pick(&mut [], &mut draws), None);
}

proptest! {
    // covers: GAM-RUM-002
    #[test]
    fn every_row_comes_once_in_each_round(seed: u64, rows in 1usize..=300) {
        let mut used = vec![false; rows];
        let mut draws = Rng::from_seed(seed);
        for _ in 0..2 {
            let round: BTreeSet<u16> =
                (0..rows).filter_map(|_| pick(&mut used, &mut draws)).collect();
            prop_assert_eq!(round.len(), rows);
            prop_assert!(round.iter().all(|&row| usize::from(row) < rows));
        }
    }
}

// covers: GAM-RUM-003
#[test]
fn the_tries_tell_the_first_drawn_statistic_with_a_single_leader() {
    // Only the army has a leader: the tries draw until it comes, each statistic read once.
    let mut read = Vec::new();
    let mut draws = Rng::from_seed(11);
    let told = try_leaders(200, &mut draws, |statistic| {
        read.push(statistic);
        (statistic == LeaderStatistic::Army).then_some(RED)
    });
    assert_eq!(
        told,
        Some(Rumour::Leader {
            statistic: LeaderStatistic::Army,
            player: RED,
        })
    );
    assert_eq!(read.last(), Some(&LeaderStatistic::Army));
    let distinct: BTreeSet<u8> = read.iter().map(|&s| s as u8).collect();
    assert_eq!(distinct.len(), read.len());
    // Every statistic tied: none after the tries, one draw each.
    let (mut draws, mut counted) = (Rng::from_seed(11), Rng::from_seed(11));
    assert_eq!(try_leaders(7, &mut draws, |_| None), None);
    (0..7).for_each(|_| {
        counted.below(4);
    });
    assert_eq!(draws, counted);
}

// covers: GAM-RUM-004
#[test]
fn a_region_is_the_places_third_by_column_and_by_row() {
    let bounds = [33, 66];
    // The original's sizes: a column below 0.33 of the size lies west, above 0.66 east.
    for (size, west, east) in [(36, 11, 24), (72, 23, 48), (108, 35, 72), (144, 47, 96)] {
        let at = |x: u16, y: u16| region(Pos::new(x, y, 0), (size, size), bounds);
        let (middle, last) = (size / 2, size - 1);
        assert_eq!(at(west, west), Region::NorthWest);
        assert_eq!(at(west + 1, 0), Region::North);
        assert_eq!(at(east - 1, 0), Region::North);
        assert_eq!(at(east, 0), Region::NorthEast);
        assert_eq!(at(0, middle), Region::West);
        assert_eq!(at(middle, west + 1), Region::Centre);
        assert_eq!(at(middle, east - 1), Region::Centre);
        assert_eq!(at(last, middle), Region::East);
        assert_eq!(at(0, east), Region::SouthWest);
        assert_eq!(at(middle, last), Region::South);
        assert_eq!(at(last, last), Region::SouthEast);
    }
    // A map's width and height apart: columns by the width, rows by the height.
    assert_eq!(
        region(Pos::new(30, 5, 1), (36, 72), bounds),
        Region::NorthEast
    );
    // The names' order (ArrayTxt's records 148 to 156).
    let order = [
        Region::North,
        Region::NorthEast,
        Region::East,
        Region::SouthEast,
        Region::South,
        Region::SouthWest,
        Region::West,
        Region::NorthWest,
        Region::Centre,
    ];
    assert_eq!(order.map(Region::index), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
}

// covers: GAM-RUM-001
#[test]
fn each_kind_hashes_apart() {
    let kinds = [
        Rumour::Text { row: 1 },
        Rumour::Map { index: 1 },
        Rumour::Leader {
            statistic: LeaderStatistic::Obelisks,
            player: RED,
        },
        Rumour::GrailRegion {
            region: Region::North,
            underground: true,
        },
        Rumour::GrailTerrain {
            terrain: TerrainId::from_raw(1),
        },
    ];
    let hashes: BTreeSet<u64> = kinds.iter().map(hash_of).collect();
    assert_eq!(hashes.len(), kinds.len());
}
