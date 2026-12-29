//! The puzzle map's arithmetic (TWN-PUZ-001, -002; E09 T81a, the town epic's design note §147,
//! decisions 278, 284 and 304; survey `E09-travel-grail.md` §5, the original's
//! `puzzle_pieces_revealed` 0x4BAF00 and `puzzle_origin` 0x4CEA70 read whole): how many pieces a
//! player's obelisk marks uncover, which ones, where the view lies round the Grail and which of
//! its tiles the covered pieces leave in sight. Pure functions of the part and their inputs:
//! the game composes them with the map into a viewer's projection (`h3_game`'s puzzle view),
//! which is never stored and never draws from a stream of the game.
//!
//! The original reseeds its one generator at each look (`TWN-QUIRK-28`, fixed in every profile,
//! decision 278): here the C runtime's generator is ported for local use ([`Crt`]), seeded from
//! the colour for the pieces' walk and from the Grail's tile for the view's shift, as the
//! original seeds it, so a look changes nothing and the same look gives the same picture.

use alloc::vec::Vec;

use h3_kernel::arith::{SINGLE_BITS, SignedX87, X87};

use crate::ruleset::{Puzzle, PuzzleParams};

/// The walk's seed of a colour: `colour × 424909 + 423869` (`puzzle_pieces_reseed` 0x4BB072).
const WALK_SEED: (u32, u32) = (424_909, 423_869);

/// The view's seed of the Grail's tile: `column × 67843 + row × 81901 + 79451`
/// (`puzzle_origin_reseed` 0x4CEAEF).
const VIEW_SEED: (u32, u32, u32) = (67_843, 81_901, 79_451);

/// The walk's step over an uncovered rank: `random_between(1, 5)` (0x4BB0BC).
const STEP: (i32, i32) = (1, 5);

/// The view's shift on each axis: `random_between(−2, 2)` (0x4CEAFE, 0x4CEB26).
const SHIFT: (i32, i32) = (-2, 2);

/// The C runtime's random generator as the original runs it (`crt_rand` 0x617E5C seeded by
/// `set_random_seed` 0x50C5F0, drawn through `random_between` 0x50B230), ported for the
/// puzzle's local use (decision 278, call 7): never one of the game's streams.
struct Crt(u32);

impl Crt {
    /// The generator after `srand(seed)`.
    const fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// `rand()`: the seed times 0x343FD plus 0x269EC3, its bits 16 to 30.
    const fn rand(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x0003_43FD).wrapping_add(0x0026_9EC3);
        (self.0 >> 16) & 0x7FFF
    }

    /// `random_between(low, high)`: `low + rand() mod (high − low + 1)`; `low` without a draw
    /// when `high` is not above it.
    fn between(&mut self, (low, high): (i32, i32)) -> i32 {
        if high <= low {
            return low;
        }
        // rand() is below 2^15, so the sum stays inside `i32` for every caller's bounds.
        let span = high.abs_diff(low) + 1;
        low.saturating_add_unsigned(self.rand() % span)
    }
}

impl PuzzleParams {
    /// How many pieces a player's puzzle shows uncovered (TWN-PUZ-001; E09 T81a, TD-43): with
    /// `obelisks` (n) numbered on the map and `visited` (v) of them marked by the player's team,
    /// none without obelisks, every piece at v = n, else `trunc((P − n)·t + v)` with P the
    /// parameters' pieces (the original's 48), `r = f32(v / n)` and `t = f32((r + 1)·r / 2)`,
    /// in the original's x87 steps (each operation rounded to 53 bits, each store to `f32` to
    /// 24: [`X87`]); at most P. At n = 5 the counts 6, 14, 23, 34, 48 (batch row TWN-8-1: 14 at
    /// v = 2, where the wiki says 13). The typed code's bonus byte (the player's `+0x38`) is a
    /// cheat's: always 0 here.
    // rule: TWN-PUZ-001
    pub fn uncovered(&self, obelisks: u8, visited: u8) -> u8 {
        if obelisks == 0 {
            return 0;
        }
        if visited >= obelisks {
            return self.pieces;
        }
        let (n, v) = (u64::from(obelisks), u64::from(visited));
        // `fild v; fstp f32; fld; fild n; fstp f32; fdiv; fstp f32`: both integers exact in f32.
        let r = X87::int(v)
            .over(X87::int(n))
            .unwrap_or(X87::ZERO)
            .round(SINGLE_BITS);
        // `fld r; fadd 1.0; fmul r; fdiv 2.0; fstp f32`.
        let t = r
            .plus(X87::ONE)
            .times(r)
            .over(X87::int(2))
            .unwrap_or(X87::ZERO)
            .round(SINGLE_BITS);
        // `fld f32(P − n); fmul t; fadd f32(v); call _ftol`: P − n is below 0 only on a part with
        // fewer pieces than the map's obelisks (the original's 48 and 48).
        let count = SignedX87::int(i64::from(self.pieces) - i64::from(obelisks))
            .times(SignedX87::new(false, t))
            .plus(SignedX87::int(i64::from(visited)))
            .trunc();
        u8::try_from(count.clamp(0, i64::from(self.pieces))).unwrap_or(self.pieces)
    }

    /// The ranks a player of colour `colour` (the original's 0 red to 7 pink) sees uncovered when
    /// its puzzle shows `count` pieces (TWN-PUZ-001; E09 T81a, TD-44): bit k for rank k. Every
    /// rank from the parameters' pieces on; else the walk of `puzzle_pieces_revealed` after
    /// seeding the colour's generator: each piece from rank 0, stepping `random_between(1, 5)`
    /// over the ranks already uncovered, falling back, when a step reaches the last rank, to the
    /// k-th covered rank below it with k `random_between(1, covered ranks below the last)`. So
    /// rank 0 comes first, the last rank only with every piece, and each count's ranks hold the
    /// smaller counts' (an order per colour; batch rows TWN-8-1 and TWN-8-2).
    // rule: TWN-PUZ-001
    pub fn ranks(&self, colour: u8, count: u8) -> u64 {
        if count >= self.pieces {
            return u64::MAX >> (64 - u32::from(self.pieces.clamp(1, 64)));
        }
        let mut shown = 0_u64;
        if count == 0 {
            return shown;
        }
        // Here 1 ≤ count < pieces, so the last rank is at least 1 and stays covered.
        let last = i32::from(self.pieces) - 1;
        let seed = u32::from(colour)
            .wrapping_mul(WALK_SEED.0)
            .wrapping_add(WALK_SEED.1);
        let mut crt = Crt::new(seed);
        // The covered ranks below the last (the original's `ebx`, 47 at the start).
        let mut below = last;
        let covered = |shown: u64, rank: i32| shown >> rank & 1 == 0;
        for _ in 0..count {
            let mut rank = 0;
            while !covered(shown, rank) {
                rank += crt.between(STEP);
                if rank >= last {
                    // The k-th covered rank below the last, from rank 0 (k ≤ `below`, which
                    // counts them, so one is always found).
                    let k = crt.between((1, below));
                    rank = (0..last)
                        .filter(|&r| covered(shown, r))
                        .nth(usize::try_from(k - 1).unwrap_or(0))
                        .unwrap_or(last);
                    break;
                }
            }
            shown |= 1 << rank;
            below -= 1;
        }
        shown
    }

    /// The view's top-left tile, by column and row on the Grail's level, for the Grail at
    /// `grail` (TWN-PUZ-002; E09 T81a, TD-45; `puzzle_origin` 0x4CEA70): the Grail's tile less
    /// the parameters' `grail` (the original's (9, 8)), then shifted by `random_between(−2, 2)`
    /// on the column and then on the row after seeding the generator from the Grail's tile; not
    /// clamped, so it may lie off the map (the original keeps 10 bits of each; its tiles off the
    /// map show nothing). Never sent: the projection gives the view's tiles by their place in it.
    // rule: TWN-PUZ-002
    pub fn origin(&self, grail: (u16, u16)) -> (i32, i32) {
        let (x, y) = grail;
        let seed = u32::from(x)
            .wrapping_mul(VIEW_SEED.0)
            .wrapping_add(u32::from(y).wrapping_mul(VIEW_SEED.1))
            .wrapping_add(VIEW_SEED.2);
        let mut crt = Crt::new(seed);
        let column = i32::from(x) - i32::from(self.grail[0]) + crt.between(SHIFT);
        let row = i32::from(y) - i32::from(self.grail[1]) + crt.between(SHIFT);
        (column, row)
    }

    /// Which of the view's tiles the covered pieces leave in sight (TWN-PUZ-002; E09 T81a,
    /// decisions 284 and 304): by place in the view, row by row ([`PuzzleParams::tiles`]), each
    /// `true` when the centre of its shown part lies in a piece of `puzzle` and in no covered one
    /// (`uncovered` the pieces uncovered, bit p for piece p). A tile half under a covered piece
    /// stays hidden, so nothing shows at a piece's tabs; the original's last column, half shown
    /// (576 to 592 of 608), is tested at its shown half's centre, 584 (decision 304: what a
    /// player of the original sees of it). A centre in no piece at all stays hidden (the original
    /// packs' pieces cover the view whole).
    // rule: TWN-PUZ-002
    pub fn shown(&self, puzzle: &Puzzle, uncovered: u64) -> Vec<bool> {
        let [columns, rows] = self.tiles().map(usize::from);
        // Each tile's shown part's centre, doubled to stay in integers: its two edges' sum.
        let centres = |count: usize, side: u16| -> Vec<u32> {
            (0..count)
                .map(|i| {
                    let tile = u32::from(self.tile);
                    let left = u32::try_from(i).unwrap_or(u32::MAX).saturating_mul(tile);
                    left + (left + tile).min(u32::from(side))
                })
                .collect()
        };
        let (xs, ys) = (centres(columns, self.view[0]), centres(rows, self.view[1]));
        // 0 in no piece, 1 in uncovered pieces only, 2 under a covered piece.
        let mut seen = alloc::vec![0_u8; columns * rows];
        // The tiles whose centre lies in `from..from + length`: the centres rise, so a span.
        let span = |centres: &[u32], from: u16, length: u16| {
            let from = 2 * u32::from(from);
            let to = from + 2 * u32::from(length);
            centres.partition_point(|&c| c < from)..centres.partition_point(|&c| c < to)
        };
        for (p, piece) in puzzle.pieces.iter().enumerate() {
            let mark = if uncovered >> p & 1 == 1 { 1 } else { 2 };
            let columns_in = span(&xs, piece.x, piece.width);
            for row in span(&ys, piece.y, piece.height) {
                for tile in &mut seen[row * columns..][columns_in.clone()] {
                    *tile = (*tile).max(mark);
                }
            }
        }
        seen.into_iter().map(|tile| tile == 1).collect()
    }

    /// The view's tiles whose centre lies in `piece`'s rectangle, a mask a row of the view's
    /// rows (TWN-HBL-002; E31 T5h): what an opaque picture of the rectangle covers under the
    /// original's `puzzle_mask_piece` 0x52C8B0, each whole tile's centre `tile` × column +
    /// `tile` / 2 (likewise the row), over [`PuzzleParams::tiles`] (the columns past the 64th
    /// left out: at most [`crate::MAX_PUZZLE_TILES`] a side compile). A record's covered tiles
    /// without the harvested ones ([`Puzzle::covers`]).
    // rule: TWN-HBL-002
    pub fn covered(&self, piece: &crate::PuzzlePiece) -> Vec<u64> {
        let tile = u32::from(self.tile);
        let [columns, rows] = self.tiles().map(u32::from);
        // Whether tile `i`'s centre lies in `from..from + length` (below 2^32: `i` × `tile` is
        // below the view's side plus a tile).
        let inside = |i: u32, from: u16, length: u16| {
            let from = u32::from(from);
            (from..from + u32::from(length)).contains(&(i * tile + tile / 2))
        };
        let mask = (0..columns.min(64))
            .filter(|&c| inside(c, piece.x, piece.width))
            .fold(0_u64, |mask, c| mask | 1 << c);
        (0..rows)
            .map(|r| {
                if inside(r, piece.y, piece.height) {
                    mask
                } else {
                    0
                }
            })
            .collect()
    }

    /// Where the view's first tile is drawn, x and y from the view's corner (E24 L8): the view's
    /// middle is the middle of the Grail's tile before its shift ([`Self::grail`]). The original's
    /// adventure view: its columns from 8 pixels left of the puzzle's rectangle, its rows from its
    /// top (0x40F3F0; the tile (9, 8) in the middle of 592 x 544), so the first and the last column
    /// show 24 pixels each. The covered tiles' centres ([`Self::covered`]) are the original's
    /// computer's, 8 pixels right of the drawn ones (`puzzle_mask_piece` 0x52C8B0).
    // rule: TWN-PUZ-002
    fn drawn_from(&self) -> [i32; 2] {
        let tile = i32::from(self.tile);
        [0, 1].map(|axis| {
            i32::from(self.view[axis]) / 2 - (i32::from(self.grail[axis]) * tile + tile / 2)
        })
    }

    /// The view's tiles whose shown part meets `piece`'s rectangle, a mask a row of the view's rows
    /// (E24 L8): what an opaque picture of the rectangle touches, a record's touched tiles without
    /// the harvested ones ([`Puzzle::touches`]).
    // rule: TWN-PUZ-002
    pub fn touched(&self, piece: &crate::PuzzlePiece) -> Vec<u64> {
        let tile = i32::from(self.tile);
        let [columns, rows] = self.tiles().map(i32::from);
        let first = self.drawn_from();
        // Whether tile `i`'s shown part, cut at the view's sides, meets `from..from + length`.
        let meets = |axis: usize, i: i32, from: u16, length: u16| {
            let from = i32::from(from);
            let start = first[axis] + i * tile;
            let end = (start + tile).min(i32::from(self.view[axis]));
            start < from + i32::from(length) && from < end
        };
        let mask = (0..columns.min(64))
            .filter(|&c| meets(0, c, piece.x, piece.width))
            .fold(0_u64, |mask, c| mask | 1 << c);
        (0..rows)
            .map(|r| {
                if meets(1, r, piece.y, piece.height) {
                    mask
                } else {
                    0
                }
            })
            .collect()
    }

    /// Which of the view's tiles the uncovered pieces of `puzzle` lay open in part or whole (E24
    /// L8; TWN-PUZ-002): by place in the view, row by row, each `true` where a piece of `uncovered`
    /// (bit p for piece p) has a drawn pixel on the tile's shown part. The original draws the map
    /// under every pixel no covered piece's picture draws, the pieces' pictures fitting one
    /// another, so a tile at an opening's edge shows as far as the opening goes: more tiles than
    /// [`Self::shown`]'s, whose centres alone it tests.
    // rule: TWN-PUZ-002
    pub fn opened(&self, puzzle: &Puzzle, uncovered: u64) -> Vec<bool> {
        let [columns, rows] = self.tiles().map(usize::from);
        let open = puzzle
            .touches
            .iter()
            .enumerate()
            .filter(|&(p, _)| uncovered >> p & 1 == 1);
        let mut masks = alloc::vec![0_u64; rows];
        for (_, piece) in open {
            for (mask, row) in masks.iter_mut().zip(piece) {
                *mask |= row;
            }
        }
        masks
            .into_iter()
            .flat_map(|mask| (0..columns).map(move |c| c < 64 && mask >> c & 1 == 1))
            .collect()
    }
}

impl Puzzle {
    /// The pieces at the ranks `ranks` (bit k for rank k; [`PuzzleParams::ranks`]), bit p for
    /// piece p: rank k uncovers the piece the order gives it (TWN-PUZ-001; the original's
    /// `puzzle_piece_order` 0x681F64 of the player's chosen faction).
    // rule: TWN-PUZ-001
    pub fn pieces(&self, ranks: u64) -> u64 {
        self.order
            .iter()
            .enumerate()
            .filter(|&(rank, _)| ranks >> rank & 1 == 1)
            .fold(0, |pieces, (_, &piece)| pieces | 1 << piece)
    }
}

#[cfg(test)]
mod tests;
