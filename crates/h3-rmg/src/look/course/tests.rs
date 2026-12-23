//! The outlines' course on small levels drawn in letters (RMG-AIM-042), each number counted by hand.

use alloc::vec::Vec;

use super::*;

/// The course of the outlines between the letters of `rows`; a dot has none.
fn course(rows: &[&str]) -> Course {
    let cells: Vec<u8> = rows.iter().flat_map(|r| r.bytes()).collect();
    Course::new(rows.len(), |i| Some(cells[i]).filter(|&c| c != b'.'))
}

// covers: RMG-AIM-042
/// A straight border has corners passed and none turned at; its edges count as long from six on.
#[test]
fn a_straight_border_is_one_run() {
    let across = course(&["aaaaaa", "aaaaaa", "bbbbbb", "bbbbbb", "bbbbbb", "bbbbbb"]);
    let expected = Course {
        edges: 6,
        straight: 5,
        turns: 0,
        teeth: 0,
        long: 6,
    };
    assert_eq!(across, expected);
    assert_eq!(across.turning(), Some(0));
    assert_eq!(across.toothed(), None, "nothing turns");
    assert_eq!(across.drawn_out(), Some(10_000));
    let down = course(&["abbbbb"; 6]);
    assert_eq!(down, expected, "along a column as along a row");
    let short = course(&["aaabb"; 5]);
    assert_eq!((short.edges, short.long), (5, 0));
    assert_eq!(short.drawn_out(), Some(0));
}

// covers: RMG-AIM-042
/// Two turns to the same side one or two edges apart are a tooth; a step's two turns, to one side and
/// the other, are none, nor are two turns three edges apart.
#[test]
fn a_tooth_turns_right_back() {
    // One cell of b in a: a square of four edges, each side a pair of turns.
    let dot = course(&["aaaa", "abaa", "aaaa", "aaaa"]);
    assert_eq!(
        (dot.edges, dot.straight, dot.turns, dot.teeth),
        (4, 0, 4, 4)
    );
    // Two by three: the sides of two are teeth, those of three are not.
    let block = course(&["aaaaaa", "abbbaa", "abbbaa", "aaaaaa", "aaaaaa", "aaaaaa"]);
    assert_eq!((block.edges, block.straight), (10, 6));
    assert_eq!((block.turns, block.teeth), (4, 2));
    assert_eq!(block.turning(), Some(4_000));
    assert_eq!(block.toothed(), Some(5_000));
    // A step down in a border across.
    let step = course(&["aaaa", "aabb", "bbbb", "bbbb"]);
    assert_eq!((step.edges, step.straight, step.turns), (5, 2, 2));
    assert_eq!(step.teeth, 0);
}

// covers: RMG-AIM-042
/// Where three outlines meet nothing turns and every run ends; the level's edge and cells
/// without a label have no outline.
#[test]
fn outlines_end_where_three_meet() {
    let three = course(&["aabb", "aabb", "cccc", "cccc"]);
    // Along the row four edges in two runs, down two in one.
    assert_eq!((three.edges, three.straight, three.turns), (6, 3, 0));
    // The corner of b beside cells without a label: the outline ends there.
    let bare = course(&["a.b", "aab", "aab"]);
    assert_eq!((bare.edges, bare.straight, bare.turns), (2, 1, 0));
    assert_eq!(course(&["...", "...", "..."]), Course::default());
    assert_eq!(Course::default().turning(), None);
    assert_eq!(Course::default().drawn_out(), None);
}
