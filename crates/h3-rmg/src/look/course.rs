//! The course of a level's outlines ([`Course`], RMG-AIM-042): how often they turn, how often they
//! turn right back, how far they run straight. Counted along the lines between the cells, corner by
//! corner, without following an outline from end to end.

use alloc::vec;

use crate::objective::share;

/// The edges a run needs to count as straight.
const STRAIGHT: u32 = 6;
/// The most edges between a tooth's two turns.
const TOOTH: u32 = 2;

/// What a level's outlines of one kind do, in edges between two cells and in the corners where
/// exactly two edges meet: where three outlines meet, or one ends, nothing turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Course {
    /// The edges.
    pub edges: u32,
    /// The corners passed straight on.
    pub straight: u32,
    /// The corners turned at.
    pub turns: u32,
    /// The pairs of turns to the same side at most [`TOOTH`] edges apart.
    pub teeth: u32,
    /// The edges in straight runs of [`STRAIGHT`] or more.
    pub long: u32,
}

impl Course {
    /// The outlines between the cells of a level, `n` in a row and in a column, whose labels
    /// differ; a cell without a label has none.
    // rule: RMG-AIM-042
    pub(super) fn new(n: usize, label: impl Fn(usize) -> Option<u8>) -> Self {
        let m = n + 1;
        let differ = |a: usize, b: usize| {
            let pair = label(a).zip(label(b));
            pair.is_some_and(|(a, b)| a != b)
        };
        // The edges along the rows' lines and along the columns': `line × m + step`.
        let mut edges = [vec![false; m * m], vec![false; m * m]];
        for i in 0..n * n {
            let (x, y) = (i % n, i / n);
            edges[0][y * m + x] = y > 0 && differ(i - n, i);
            edges[1][x * m + y] = x > 0 && differ(i - 1, i);
        }
        let mut out = Self::default();
        for (rows, (along, aside)) in [(true, (0, 1)), (false, (1, 0))] {
            for line in 1..n {
                out.follow(&edges[along][line * m..][..m], &edges[aside], line, rows);
            }
        }
        out
    }

    /// One line's runs: `line`'s edges, and `aside` those across. A turn has one edge along a row
    /// and one along a column, so only the `rows` count it.
    fn follow(&mut self, along: &[bool], aside: &[bool], line: usize, rows: bool) {
        let m = along.len();
        // The run's edges so far, and to which side the outline turned where it began.
        let (mut run, mut from) = (0, None);
        for (step, &on) in along.iter().enumerate() {
            let (before, after) = (aside[step * m + line - 1], aside[step * m + line]);
            self.edges += u32::from(on);
            if run > 0 && on && !before && !after {
                self.straight += 1;
                run += 1;
                continue;
            }
            // Where a run begins or ends with one edge across, the outline turns.
            let side = (before != after && (run > 0) != on).then_some(after);
            self.turns += u32::from(rows && side.is_some());
            if run >= STRAIGHT {
                self.long += run;
            }
            self.teeth += u32::from((1..=TOOTH).contains(&run) && side.is_some() && side == from);
            (run, from) = (u32::from(on), side.filter(|_| on));
        }
    }

    /// The turns' share of the corners; none without a corner.
    pub(super) fn turning(&self) -> Option<u32> {
        part(self.turns, self.straight + self.turns)
    }

    /// The teeth's share of the turns; none without one.
    pub(super) fn toothed(&self) -> Option<u32> {
        part(self.teeth, self.turns)
    }

    /// The long straight runs' share of the edges; none without one.
    pub(super) fn drawn_out(&self) -> Option<u32> {
        part(self.long, self.edges)
    }
}

/// `value` of `of` in ten-thousandths, half up; none of nothing.
pub(super) fn part(value: u32, of: u32) -> Option<u32> {
    (of > 0).then(|| share(value.into(), of.into()))
}

#[cfg(test)]
mod tests;
