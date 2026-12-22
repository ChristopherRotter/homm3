//! The regions on small levels, drawn as rows of letters: `a` zone generator 0 and so on, a dot no
//! zone.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::Rng;

use super::*;

/// The level `rows` draws, of `zones` zones.
fn drawn(zones: usize, rows: &[&str]) -> Regions {
    let byte = |letter: u8| match letter {
        b'.' => Cell::NO_ZONE,
        letter => letter - b'a',
    };
    let bytes = rows.iter().flat_map(|row| row.bytes().map(byte));
    Regions::new(rows.len() as i32, zones, bytes, 7)
}

/// `regions` as rows of letters.
fn rows(regions: &Regions) -> Vec<String> {
    let letter = |byte: u8| match byte {
        Cell::NO_ZONE => '.',
        byte => char::from(b'a' + byte),
    };
    let cells: Vec<char> = regions.bytes().map(letter).collect();
    let rows = cells.chunks(regions.side as usize);
    rows.map(|row| row.iter().collect()).collect()
}

/// What the regions count, against a fresh count of their cells.
fn counted(regions: &Regions) {
    let fresh = Regions::new(regions.side, regions.nowhere(), regions.bytes(), 0);
    assert_eq!(regions.size, fresh.size);
    assert_eq!(regions.border, fresh.border);
}

/// A level of `side` halved, `a` left and `b` right.
fn halves(side: usize) -> Regions {
    let row = "a".repeat(side / 2) + &"b".repeat(side / 2);
    drawn(2, &vec![row.as_str(); side])
}

#[test]
fn a_level_is_counted_by_its_zone_bytes() {
    let r = drawn(3, &["aab", "a.b", "..b"]);
    assert_eq!((r.sizes(), r.nowhere()), (&[3, 3, 0, 3][..], 3));
    let borders = [(0, 1), (1, 0), (0, 3), (1, 3), (0, 2)].map(|(a, b)| r.common(a, b));
    assert_eq!(borders, [1, 1, 3, 2, 0]);
    assert_eq!(rows(&r), ["aab", "a.b", "..b"]);
}

/// The land moved crosses the zones between: `a` gives `b` what `b` and `c` lack. A border neither of
/// whose regions is free stays shut.
#[test]
fn the_flow_goes_through_the_zones_between() {
    let r = drawn(3, &["aabbcc"; 6]);
    let all = [true; 4];
    assert_eq!(r.flow(&[6, 12, 18, 0], &all), [(0, 1, 6), (1, 2, 6)]);
    assert_eq!(r.flow(&[12, 12, 12, 0], &all), []);
    let first = [true, false, false, false];
    let ends: Vec<_> = (r.flow(&[6, 18, 12, 0], &first).iter())
        .map(|e| (e.0, e.1))
        .collect();
    assert_eq!(ends, [(0, 1)]);
    // Two borders of one length side by side share it.
    let r = drawn(3, &["aabb", "aabb", "aacc", "aacc"]);
    assert_eq!(r.flow(&[4, 6, 6, 0], &all), [(0, 1, 2), (0, 2, 2)]);
}

// covers: RMG-ZON-015
/// The zones come to within a hundredth of their targets, each in one piece, over a border that is
/// no line; another seed draws another.
#[test]
fn a_balance_brings_the_zones_to_their_targets() {
    let balanced = |seed: u64, target: [i64; 3]| {
        let mut r = Regions { seed, ..halves(20) };
        r.balance(&target, &[true, true, false]);
        counted(&r);
        r
    };
    let r = balanced(7, [120, 280, 0]);
    assert!((119..=121).contains(&r.size[0]), "{:?}", r.size);
    assert_eq!([r.pieces(0).len(), r.pieces(1).len()], [1, 1]);
    let width = |row: &String| row.bytes().filter(|&c| c == b'a').count();
    let widths: Vec<usize> = rows(&r).iter().map(width).collect();
    assert!(widths.iter().min() < widths.iter().max(), "{widths:?}");
    assert_eq!(rows(&balanced(7, [120, 280, 0])), rows(&r));
    assert_ne!(rows(&balanced(8, [120, 280, 0])), rows(&r));
    // Near enough: nothing moves.
    assert_eq!(rows(&balanced(7, [201, 199, 0])), rows(&halves(20)));
    // No target takes a zone's last cell.
    let r = balanced(7, [0, 400, 0]);
    assert!((1..8).contains(&r.size[0]), "{:?}", r.size);
}

// covers: RMG-ZON-015
/// A border held keeps its need, or what there was of it; a cell locked or beyond its fence stays.
#[test]
fn what_is_held_locked_or_fenced_stays() {
    let start = || drawn(3, &["aaabbccc"; 8]);
    let (target, free) = ([28, 1, 35, 0], [true, true, true, false]);
    let mut open = start();
    open.balance(&target, &free);
    assert!(open.common(0, 1) < 6, "{:?}", rows(&open));
    let mut held = start();
    held.hold(0, 1, 6);
    held.hold(1, 2, 100);
    held.balance(&target, &free);
    counted(&held);
    let borders = [held.common(0, 1), held.common(1, 2)];
    assert!(borders[0] >= 6 && borders[1] >= 8, "{:?}", rows(&held));
    let (target, free) = ([8, 56, 0], [true, true, false]);
    let mut locked = halves(8);
    let column: Vec<usize> = (0..8).map(|y| 8 * y + 3).collect();
    locked.lock(&column);
    locked.balance(&target, &free);
    assert_eq!(rows(&locked), rows(&halves(8)));
    let mut fenced = halves(8);
    fenced.keep_within((0..64).map(|k| u8::from(k % 8 > 2)).collect());
    fenced.balance(&target, &free);
    assert_eq!(rows(&fenced), ["aaabbbbb"; 8]);
}

/// A cell that joins two parts of its zone stays; what lies beside it corner to corner does not join.
#[test]
fn no_zone_is_cut_in_two() {
    let r = drawn(2, &["aabaa", "aabaa", "aaaaa", "aabaa", "aabaa"]);
    // The bridge, a cell beside it, one of a wide part, a corner of the level.
    let joined = [12, 11, 1, 0].map(|cell| r.joined_without(cell, 0));
    assert_eq!(joined, [false, false, true, true]);
    assert!(!r.free_to_go(12, 1) && r.free_to_go(1, 1));
    // The cells of no zone may fall apart.
    let r = drawn(1, &["aaa", "...", "aaa"]);
    assert!(r.free_to_go(4, 0) && !r.joined_without(4, 1));
}

// covers: RMG-ZON-015
/// Every zone keeps its largest piece, one in the rock becomes rock; a pocket of no zone goes to the
/// zone around it, but for the underground's rock, and first to a zone without a cell.
#[test]
fn a_level_is_made_whole() {
    let mut r = drawn(3, &["aab..", "aabbb", "cbb.b", "cc...", "a.c.."]);
    // The rock's point at the lower right; one off the map says nothing.
    r.tidy(&[[4, 4], [9, 9]], &[(0, [0, 0]), (1, [2, 1])]);
    counted(&r);
    assert_eq!(rows(&r), ["aabbb", "aabbb", "cbb.b", "cc...", "c...."]);
    // Zones c and d are without a cell: each takes the pocket nearest to its centre.
    let mut r = drawn(4, &["aaaa", "a..a", "aaaa", "bb.."]);
    r.tidy(&[], &[(2, [3, 3]), (0, [0, 0]), (3, [1, 1]), (1, [0, 3])]);
    assert_eq!(rows(&r), ["aaaa", "adda", "aaaa", "bbcc"]);
    // No pocket but the rock's.
    let mut r = drawn(2, &["aaa", "a.a", "aaa"]);
    r.tidy(&[[1, 1]], &[(1, [1, 1])]);
    assert_eq!((rows(&r)[1].as_str(), r.size[1]), ("a.a", 0));
    // A level of no zone alone has nobody to hand it to.
    let mut r = drawn(1, &["..", ".."]);
    r.tidy(&[], &[]);
    assert_eq!(rows(&r), ["..", ".."]);
}

// covers: RMG-ZON-016
/// An island keeps its largest piece and takes its share from the sea or gives it back, never from
/// another island.
#[test]
fn the_islands_move_their_coasts_alone() {
    let level = [
        "a.......", "..aaa...", "..aaa...", "..aaa...", "........", "bb......", "bb......",
        "........",
    ];
    let mut r = drawn(2, &level);
    r.drown_islets();
    assert_eq!((r.size[0], rows(&r)[0].as_str()), (9, "........"));
    r.balance_coasts(&[14, 2, 48], &[true, true, false]);
    counted(&r);
    assert_eq!(r.sizes(), [14, 2, 48]);
    // A zone not free stays.
    r.balance_coasts(&[20, 8, 36], &[false, true, false]);
    assert_eq!(r.sizes(), [14, 8, 42]);
}

/// Two levels of `side`: `a` in the upper one's left columns, `c` the rest; `b` in the lower one's
/// right columns, `d` the rest.
fn levels(side: usize, a: usize, b: usize) -> [Regions; 2] {
    let above = "a".repeat(a) + &"c".repeat(side - a);
    let below = "d".repeat(side - b) + &"b".repeat(b);
    [above, below].map(|row| drawn(4, &vec![row.as_str(); side]))
}

/// The cells of `a` above ones of `b`.
fn shared(p: &Regions, q: &Regions) -> usize {
    let both = p.bytes().zip(q.bytes());
    both.filter(|&cells| cells == (0, 1)).count()
}

fn locked(r: &Regions) -> usize {
    r.locked.iter().filter(|&&l| l).count()
}

// covers: RMG-ZON-017
/// Two zones a few cells apart by their columns get the ground between them, and keep its middle
/// whatever is asked of their sizes; where they share enough already only the keeping is new.
#[test]
fn a_gates_two_zones_share_ground() {
    let [mut p, mut q] = levels(16, 6, 6);
    assert_eq!(shared(&p, &q), 0);
    assert!(share_ground((&mut p, 0), (&mut q, 1), 40));
    counted(&p);
    counted(&q);
    // A whole sum of steps at a time: columns 5 to 10 are all five steps from both together.
    assert_eq!(shared(&p, &q), 96);
    assert_eq!((locked(&p), &p.locked), (40, &q.locked));
    p.balance(&[20, 0, 236, 0, 0], &[true; 5]);
    q.balance(&[0, 20, 0, 236, 0], &[true; 5]);
    assert!(
        p.size[0] < 90 && q.size[1] < 90,
        "{:?} {:?}",
        p.size,
        q.size
    );
    assert!(shared(&p, &q) >= 40);
    let [mut p, mut q] = levels(16, 12, 12);
    let before = [rows(&p), rows(&q)];
    assert!(share_ground((&mut p, 0), (&mut q, 1), 40));
    assert_eq!(([rows(&p), rows(&q)], locked(&p)), (before, 40));
    // The ground cuts `c`'s first row off, under an eighth of `c`: it goes to its neighbour.
    let mut p = drawn(4, &["aaaaccccccccdddd"; 16]);
    let mut below = ["dddddddddddddddd"; 16];
    below[1..3].fill("dddddddddddbbbbb");
    let mut q = drawn(4, &below);
    assert!(share_ground((&mut p, 0), (&mut q, 1), 16));
    counted(&p);
    assert_eq!(
        (rows(&p)[0].as_str(), p.pieces(2).len()),
        ("aaaaaaaaaaaadddd", 1)
    );
    // A second gate leaves the first one's ground alone: `c` would take a column beyond it.
    let [mut p, mut q] = levels(16, 10, 10);
    assert!(share_ground((&mut p, 0), (&mut q, 1), 60));
    let before = [rows(&p), rows(&q)];
    assert!(!share_ground((&mut p, 2), (&mut q, 3), 10));
    assert_eq!([rows(&p), rows(&q)], before);
}

// covers: RMG-ZON-017
/// Nothing changes where the zones lie too far apart, the room is not found, or a third zone would
/// be cut up, lose its last cell or a border it needs, or a taker its unity.
#[test]
fn a_gates_ground_is_refused_where_it_costs_too_much() {
    let refused = |mut p: Regions, mut q: Regions, room: usize, why: &str| {
        let before = [rows(&p), rows(&q)];
        assert!(!share_ground((&mut p, 0), (&mut q, 1), room), "{why}");
        assert_eq!([rows(&p), rows(&q)], before, "{why}");
        counted(&p);
        counted(&q);
    };
    let [p, q] = levels(24, 5, 5);
    refused(p, q, 10, "14 columns apart");
    let [p, _] = levels(8, 4, 4);
    refused(p, drawn(4, &["dddddddd"; 8]), 10, "no zone b");
    let [p, q] = levels(8, 3, 3);
    refused(p, q, 65, "more room than cells");
    let [_, q] = levels(8, 4, 4);
    refused(drawn(4, &["aaacdddd"; 8]), q, 20, "all of zone c");
    // `a`'s strip and the ground beside it reach across the level.
    let strip = |around: &'static str, strip: &'static str| {
        let row = |y: usize| if y == 3 || y == 4 { strip } else { around };
        drawn(4, &[0, 1, 2, 3, 4, 5, 6, 7].map(row))
    };
    let p = strip("cccccccc", "aaaaaacc");
    refused(p, strip("dddddddd", "ddddddbb"), 8, "zone c in two halves");
    // `b` takes the ground beyond a wall it may not take: two pieces.
    let [p, mut q] = levels(16, 6, 6);
    let wall: Vec<usize> = (0..16).map(|y| 16 * y + 9).collect();
    q.lock(&wall);
    refused(p, q, 40, "zone b in two pieces");
    // `c` and `d` need the border the ground lies on.
    let ends = |upper: &'static str, lower: &'static str| {
        drawn(
            4,
            &[0, 1, 2, 3, 4, 5, 6, 7].map(|y| if y < 6 { upper } else { lower }),
        )
    };
    let mut p = ends("aaaccddd", "ccccccdd");
    p.hold(2, 3, 8);
    refused(p, ends("dddddbbb", "dddddddd"), 12, "the border of c and d");
}

/// Zone `b` with a tip of one cell on the third row, `c` with one on the last but one, each behind a
/// neck of one cell.
fn necks() -> Regions {
    let level = [
        "cccccccc", "cccccccc", "ccbbbbbb", "cccabbbb", "cccabbbb", "ccaabbbb", "cccabbbb",
        "aaaaaaaa",
    ];
    drawn(3, &level)
}

// covers: RMG-ZON-017
/// A zone that has won as many cells as it lost is looked at like any other: `a` cuts both necks, and
/// `c` gets `b`'s tip before it loses its own.
#[test]
fn a_zone_cut_in_two_is_made_whole_whatever_it_wins() {
    let mut r = necks();
    let (kept, size) = (r.kept(), r.size.clone());
    r.give(2 * 8 + 3, 0);
    r.give(6 * 8 + 1, 0);
    assert!(r.settled(0, &kept));
    counted(&r);
    assert_eq!([0, 1, 2].map(|k| r.pieces(k).len()), [1; 3]);
    assert_eq!(r.size, [size[0] + 3, size[1] - 2, size[2] - 1, 0]);
}

// covers: RMG-ZON-017
/// What a gate's ground cuts off is no other's when it is an earlier gate's ground: refused.
#[test]
fn an_earlier_gates_ground_is_not_handed_on() {
    let cut = |ground: &[usize]| {
        let mut r = necks();
        r.lock(ground);
        let kept = r.kept();
        r.give(2 * 8 + 3, 0);
        (r.settled(0, &kept), usize::from(r.owner[2 * 8 + 2]))
    };
    assert_eq!(cut(&[]), (true, 2));
    assert_eq!(cut(&[2 * 8 + 2]), (false, 1));
}

// covers: RMG-ZON-015
/// Levels of zones around random centres, random targets and needs: every zone stays in one piece,
/// cells and borders are counted right, and no border falls below its need.
#[test]
fn random_levels_keep_what_a_balance_promises() {
    for seed in 0..60 {
        let mut rng = Rng::from_seed(seed);
        let side = 12 + rng.below(25) as i32;
        let zones = 2 + rng.below(9) as usize;
        let mut point = || [0; 2].map(|_| rng.below(side as u32) as i32);
        let centres: Vec<[i32; 2]> = (0..zones).map(|_| point()).collect();
        let nearest = |cell: i32| {
            let far = |&k: &usize| {
                let [x, y] = centres[k];
                (cell % side - x).pow(2) + (cell / side - y).pow(2)
            };
            (0..zones).min_by_key(far).unwrap() as u8
        };
        let mut r = Regions::new(side, zones, (0..side * side).map(nearest), seed);
        // A zone of few cells may lie in two pieces.
        r.tidy(&[], &[]);
        let mut needs = Vec::new();
        for (a, b) in (0..zones).flat_map(|a| (0..a).map(move |b| (a, b))) {
            if r.common(a, b) > 0 && rng.below(2) == 0 {
                r.hold(a, b, 8);
                needs.push((a, b, r.common(a, b).min(8)));
            }
        }
        let all = i64::from(side * side);
        let parts: Vec<i64> = (0..zones).map(|_| 1 + i64::from(rng.below(9))).collect();
        let of: i64 = parts.iter().sum();
        let mut target: Vec<i64> = parts.iter().map(|p| all * p / of).collect();
        target[0] += all - target.iter().sum::<i64>();
        target.push(0);
        let pieces =
            |r: &Regions| -> Vec<usize> { (0..zones).map(|k| r.pieces(k).len()).collect() };
        let before = pieces(&r);
        r.balance(&target, &vec![true; zones + 1]);
        counted(&r);
        assert_eq!(pieces(&r), before);
        assert!(needs.iter().all(|&(a, b, need)| r.common(a, b) >= need));
        assert_eq!(r.size.iter().sum::<i64>(), all);
    }
}
