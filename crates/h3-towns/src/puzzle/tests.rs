//! Tests of the puzzle map's arithmetic (TWN-PUZ-001, -002; E09 T81a): the count against an
//! IEEE double model of the original's x87 steps and batch row TWN-8-1, the walk against rows
//! TWN-8-1 and TWN-8-2's recorded ranks, the view's shift against a model of the C runtime, the
//! shown tiles on a small view. The original packs' puzzles are `h3-pack-towns`' test's.
#![allow(clippy::float_arithmetic)]

use alloc::vec;
use alloc::vec::Vec;

use super::Crt;
use crate::ruleset::{Puzzle, PuzzleParams, PuzzlePiece};

/// The original's parameters (48 pieces, tiles of 32, the view 592 × 544, the Grail at (9, 8)).
const ORIGINAL: PuzzleParams = PuzzleParams {
    pieces: 48,
    tile: 32,
    view: [592, 544],
    grail: [9, 8],
};

/// The ranks of a bit set, from rank 0.
fn ranks_of(set: u64) -> Vec<u8> {
    (0..64).filter(|&r| set >> r & 1 == 1).collect()
}

/// The set of the ranks `from..=to` and the others listed.
fn set(runs: &[(u8, u8)]) -> u64 {
    runs.iter()
        .flat_map(|&(from, to)| from..=to)
        .fold(0, |set, rank| set | 1 << rank)
}

#[test]
fn the_generator_is_the_c_runtime_s() {
    // MSVC's rand() after srand(1): 41, 18467, 6334, 26500, 19169.
    let mut crt = Crt::new(1);
    let drawn: Vec<u32> = (0..5).map(|_| crt.rand()).collect();
    assert_eq!(drawn, [41, 18_467, 6_334, 26_500, 19_169]);
    // random_between: equal bounds, or a high below the low, give the low without a draw.
    let mut crt = Crt::new(1);
    assert_eq!(crt.between((3, 3)), 3);
    assert_eq!(crt.between((5, 2)), 5);
    assert_eq!(crt.0, 1);
    // Else low + rand() mod (high − low + 1): 41 mod 5 = 1, so −2 + 1.
    assert_eq!(crt.between((-2, 2)), -1);
    assert_eq!(crt.between((1, 5)), 1 + 18_467 % 5);
}

// covers: TWN-PUZ-001
#[test]
fn the_count_is_the_original_s_x87_arithmetic() {
    // Batch row TWN-8-1 (five obelisks: 14 at v = 2, the wiki's 13 refuted) and the survey's n = 4.
    let counts = |n: u8| -> Vec<u8> { (0..=n).map(|v| ORIGINAL.uncovered(n, v)).collect() };
    assert_eq!(counts(5), [0, 6, 14, 23, 34, 48]);
    assert_eq!(counts(4), [0, 7, 18, 31, 48]);
    assert_eq!(counts(1), [0, 48]);
    // No obelisk: nothing uncovered, whatever the marks say.
    assert_eq!(ORIGINAL.uncovered(0, 0), 0);
    assert_eq!(ORIGINAL.uncovered(0, 3), 0);
    // Every cell as an IEEE double model of the x87 steps at 53 bits with the f32 stores: the
    // same table, not decreasing in v, below 48 but at v = n.
    for n in 1..=48_u8 {
        let mut before = 0;
        for v in 0..=n {
            let r = (f64::from(v) / f64::from(n)) as f32;
            let t = ((f64::from(r) + 1.0) * f64::from(r) / 2.0) as f32;
            let model = if v == n {
                48
            } else {
                (f64::from(48 - n) * f64::from(t) + f64::from(v)) as u8
            };
            let count = ORIGINAL.uncovered(n, v);
            assert_eq!(count, model, "n = {n}, v = {v}");
            assert!(count >= before && (count < 48 || v == n));
            before = count;
        }
    }
    // A part of fewer pieces than the map's obelisks: (P − n) below 0, the count still inside
    // 0..=P (r = 0.5, t = 0.375: −2 · 0.375 + 3 = 2.25).
    let four = PuzzleParams {
        pieces: 4,
        ..ORIGINAL
    };
    assert_eq!(four.uncovered(6, 3), 2);
    assert_eq!(four.uncovered(6, 6), 4);
}

// covers: TWN-PUZ-001
#[test]
fn the_walk_gives_the_recorded_ranks() {
    // Batch rows TWN-8-1 (red, colour 0) and TWN-8-2 (blue, colour 1).
    let red = |count| ORIGINAL.ranks(0, count);
    assert_eq!(ranks_of(red(6)), [0, 1, 2, 4, 5, 6]);
    assert_eq!(red(14), set(&[(0, 2), (4, 12), (14, 15)]));
    assert_eq!(red(23), set(&[(0, 20), (22, 22), (24, 24)]));
    assert_eq!(red(34), set(&[(0, 32), (35, 35)]));
    assert_eq!(red(48), set(&[(0, 47)]));
    assert_eq!(ranks_of(ORIGINAL.ranks(1, 6)), [0, 1, 3, 4, 5, 10]);
    assert_eq!(
        ORIGINAL.ranks(1, 14),
        set(&[(0, 1), (3, 12), (14, 14), (16, 16)])
    );
    assert_eq!(red(0), 0);
    // Each colour's walk: the count's ranks, rank 0 first, the last only with every piece, each
    // count's ranks holding the smaller counts' (an order per colour).
    for colour in 0..8 {
        let mut before = 0;
        for count in 1..=48 {
            let ranks = ORIGINAL.ranks(colour, count);
            assert_eq!(ranks.count_ones(), u32::from(count));
            assert_eq!(ranks & 1, 1);
            assert_eq!(ranks >> 47 & 1 == 1, count == 48, "colour {colour}");
            assert_eq!(ranks & before, before);
            before = ranks;
        }
    }
    // Every piece of a part of 64, or more than its pieces: all of them.
    let all = PuzzleParams {
        pieces: 64,
        ..ORIGINAL
    };
    assert_eq!(all.ranks(3, 64), u64::MAX);
    assert_eq!(ORIGINAL.ranks(3, 60), set(&[(0, 47)]));
}

// covers: TWN-PUZ-001
#[test]
fn a_rank_uncovers_the_piece_the_order_gives_it() {
    let puzzle = Puzzle {
        order: vec![2, 0, 1],
        pieces: vec![piece(0, 0, 1, 1); 3],
        covers: vec![],
        touches: vec![],
    };
    assert_eq!(puzzle.pieces(0b011), 0b101);
    assert_eq!(puzzle.pieces(0b100), 0b010);
    assert_eq!(puzzle.pieces(0), 0);
}

// covers: TWN-PUZ-002
#[test]
fn the_view_lies_round_the_grail_shifted_by_its_tile_s_draws() {
    // A model of the C runtime seeded with column × 67843 + row × 81901 + 79451: two draws of
    // random_between(−2, 2), the column's then the row's, after the Grail's tile less (9, 8).
    assert_eq!(ORIGINAL.origin((18, 22)), (10, 12));
    assert_eq!(ORIGINAL.origin((13, 23)), (3, 16));
    assert_eq!(ORIGINAL.origin((30, 30)), (23, 24));
    assert_eq!(ORIGINAL.origin((71, 71)), (64, 65));
    // The box's first tile: the origin may reach −1; a Grail object at the corner far off it.
    assert_eq!(ORIGINAL.origin((10, 9)), (1, 1));
    assert_eq!(ORIGINAL.origin((0, 0)), (-10, -8));
    // The same tile, the same view: no state, no stream.
    assert_eq!(ORIGINAL.origin((18, 22)), ORIGINAL.origin((18, 22)));
    // The shift stays within 2 of the Grail's tile less (9, 8).
    for x in 0..40_u16 {
        for y in 0..40_u16 {
            let (column, row) = ORIGINAL.origin((x, y));
            assert!((column - i32::from(x) + 9).abs() <= 2);
            assert!((row - i32::from(y) + 8).abs() <= 2);
        }
    }
}

fn piece(x: u16, y: u16, width: u16, height: u16) -> PuzzlePiece {
    PuzzlePiece {
        x,
        y,
        width,
        height,
    }
}

// covers: TWN-PUZ-002
#[test]
fn a_tile_shows_where_its_shown_part_s_centre_lies_under_no_covered_piece() {
    // A view of 80 × 64 in tiles of 32: 3 × 2 tiles, the last column half shown (64 to 80, its
    // shown half's centre 72, not 80). Pieces: a over (0, 0) to (50, 32), its tab over the
    // second column's centre (48); b over (40, 0) to (80, 32); c the whole second row; d a sliver
    // over the last column's shown centre alone.
    let params = PuzzleParams {
        pieces: 4,
        tile: 32,
        view: [80, 64],
        grail: [1, 1],
    };
    let puzzle = |pieces| Puzzle {
        order: vec![0, 1, 2, 3],
        pieces,
        covers: vec![],
        touches: vec![],
    };
    let full = puzzle(vec![
        piece(0, 0, 50, 32),
        piece(40, 0, 40, 32),
        piece(0, 32, 80, 32),
        piece(70, 32, 3, 32),
    ]);
    let shown = |uncovered: u64| -> Vec<u8> {
        let tiles = params.shown(&full, uncovered);
        assert_eq!(tiles.len(), 9);
        (0..9).filter(|&t| tiles[usize::from(t)]).collect()
    };
    assert_eq!(shown(0), []);
    // a alone: its own tile; the second column also lies under b, covered.
    assert_eq!(shown(0b0001), [0]);
    assert_eq!(shown(0b0010), [2]);
    assert_eq!(shown(0b0011), [0, 1, 2]);
    // c alone: the second row but its last tile, whose centre also lies under d.
    assert_eq!(shown(0b0100), [3, 4]);
    assert_eq!(shown(0b1100), [3, 4, 5]);
    assert_eq!(shown(0b1111), [0, 1, 2, 3, 4, 5]);
    // A centre in no piece stays hidden with every piece uncovered.
    let gap = puzzle(vec![piece(0, 0, 80, 32), piece(0, 32, 40, 32)]);
    let tiles = params.shown(&gap, 0b11);
    assert_eq!(tiles, [true, true, true, true, false, false]);
    // The last column is tested at 72, inside a piece ending at 73 and not at 80.
    let sliver = puzzle(vec![piece(0, 0, 73, 64)]);
    assert_eq!(params.shown(&sliver, 1), [true; 6]);
    let short = puzzle(vec![piece(0, 0, 72, 64)]);
    assert_eq!(
        params.shown(&short, 1),
        [true, true, false, true, true, false]
    );
}

// covers: TWN-HBL-002
#[test]
fn a_piece_s_own_covered_tiles_are_those_whose_whole_tile_s_centre_its_rectangle_holds() {
    // A view of 80 × 64 in tiles of 32: 3 × 2 tiles, each tested at its whole tile's centre (16,
    // 48, 80 across: the last column's 80 lies past the view's 80, unlike the shown half's 72).
    let params = PuzzleParams {
        pieces: 1,
        tile: 32,
        view: [80, 64],
        grail: [0, 0],
    };
    assert_eq!(params.covered(&piece(0, 0, 80, 64)), [0b011, 0b011]);
    assert_eq!(params.covered(&piece(0, 0, 81, 49)), [0b111, 0b111]);
    assert_eq!(params.covered(&piece(16, 17, 33, 32)), [0, 0b011]);
    assert_eq!(params.covered(&piece(17, 0, 31, 16)), [0, 0]);
    // The original's: 19 × 17 masks; the Castle's piece 0 (178 × 179 from the view's corner)
    // over the columns 0 to 5 (centres 16 to 176) of the rows 0 to 5.
    let castle = ORIGINAL.covered(&piece(0, 0, 178, 179));
    assert_eq!(castle.len(), 17);
    assert_eq!(castle[..7], [0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0x3F, 0]);
    // Past 64 columns the columns from the 65th are left out.
    let wide = PuzzleParams {
        tile: 1,
        view: [100, 1],
        ..params
    };
    assert_eq!(wide.covered(&piece(0, 0, 100, 1)), [u64::MAX]);
}

// covers: TWN-PUZ-002
#[test]
fn an_uncovered_piece_lays_open_every_tile_it_touches_in_part_or_whole() {
    // The original's view: its columns drawn from 8 pixels left of the rectangle, the rows from its
    // top, the first and the last column 24 pixels each (the Grail's tile in the middle).
    let column = |x| ORIGINAL.touched(&piece(x, 0, 1, 1))[0];
    assert_eq!([column(0), column(23), column(24)], [1, 1, 1 << 1]);
    assert_eq!([column(567), column(568)], [1 << 17, 1 << 18]);
    assert_eq!([column(591), column(592)], [1 << 18, 0]);
    let row = |y| (ORIGINAL.touched(&piece(0, y, 1, 1)).iter()).position(|&mask| mask == 1);
    assert_eq!([row(31), row(32), row(543)], [Some(0), Some(1), Some(16)]);
    assert_eq!(row(544), None);
    // 80 × 96 in tiles of 32, the Grail in the middle: the columns from −8, the last cut at 80.
    let params = PuzzleParams {
        pieces: 2,
        tile: 32,
        view: [80, 96],
        grail: [1, 1],
    };
    // A rectangle touches each tile its pixels meet: from 23 to 25 two columns, 32 rows down one.
    assert_eq!(params.touched(&piece(23, 0, 2, 32)), [0b011, 0, 0]);
    assert_eq!(params.touched(&piece(24, 31, 32, 2)), [0b010, 0b010, 0]);
    // The last column's shown part ends at 80.
    assert_eq!(params.touched(&piece(79, 0, 9, 1)), [0b100, 0, 0]);
    assert_eq!(params.touched(&piece(80, 0, 9, 1)), [0, 0, 0]);
    let puzzle = Puzzle {
        order: vec![0, 1],
        pieces: vec![piece(0, 0, 50, 64), piece(40, 0, 40, 64)],
        covers: vec![],
        touches: vec![vec![0b011, 0b001], vec![0b110, 0b111]],
    };
    let opened = |uncovered: u64| -> Vec<u8> {
        let tiles = params.opened(&puzzle, uncovered);
        assert_eq!(tiles.len(), 9);
        (0..9).filter(|&t| tiles[usize::from(t)]).collect()
    };
    assert_eq!(opened(0), []);
    // The second column shows in part under either piece alone.
    assert_eq!(opened(0b01), [0, 1, 3]);
    assert_eq!(opened(0b10), [1, 2, 3, 4, 5]);
    assert_eq!(opened(0b11), [0, 1, 2, 3, 4, 5]);
    // Past 64 columns nothing is kept.
    let wide = PuzzleParams {
        tile: 1,
        view: [66, 1],
        grail: [33, 0],
        ..params
    };
    let all = Puzzle {
        touches: vec![wide.touched(&piece(0, 0, 66, 1))],
        ..puzzle
    };
    let tiles = wide.opened(&all, 1);
    assert_eq!(tiles.iter().filter(|&&t| t).count(), 64);
    assert_eq!((tiles.len(), tiles[63], tiles[64]), (66, true, false));
}
