//! The steps a map allows, per cell and once for all starts: which of the eight a hero may take,
//! and which of them ask more than their price.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::objects::NEIGHBOURS;

/// A cell a hero may stand on.
pub(super) const WALK: u8 = 1;
/// It is water: a boat's.
pub(super) const SEA: u8 = 1 << 1;
/// Its object is not entered from above nor left upward (ADV-OBJ-004).
pub(super) const NARROW: u8 = 1 << 2;
/// Its object is picked up from beside it, then the cell entered: two steps (ADV-OBJ-003).
pub(super) const TWICE: u8 = 1 << 3;
/// An object is visited from it: no boat lands on it (ADV-SEA-003).
pub(super) const HELD: u8 = 1 << 4;
/// A step onto it asks more than its price: a guard is beaten first, a Border Guard opened.
pub(super) const ASKS: u8 = 1 << 5;
/// It has a road.
pub(super) const ROAD: u8 = 1 << 6;
/// Its object is a [`Door`](super::travel::Door).
pub(super) const DOOR: u8 = 1 << 7;

/// Among [`Ways::ground`]: the cell is a [`DOOR`].
pub(super) const GATED: u8 = 1 << 6;
/// Among [`Ways::ground`]: a door, what it leads to or a boat may be on the cell or beside it.
pub(super) const WATCHED: u8 = 1 << 7;

/// The steps from a cell, each set a bit per direction ([`NEIGHBOURS`](crate::objects)), and what
/// its price goes by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Ways {
    /// Those that cost their price and no more.
    pub(super) plain: u8,
    /// Those that ask more: a guard, two steps, the rest of the day.
    pub(super) asking: u8,
    /// Those from a road onto a road; of all directions, possible or not.
    pub(super) road: u8,
    /// Its land (0 to 9), the road's type (0 to 2) from bit 4 on, [`GATED`], [`WATCHED`].
    pub(super) ground: u8,
}

/// The cells worked on at a time, bits alone and no branch: the compiler's sixteen bytes.
const LANE: usize = 16;
/// A byte for each of them.
type Lane = [u8; LANE];

/// The map's marks with an empty edge around each level, so that no step leads off it, each row
/// filled up to whole lanes.
#[derive(Debug, Clone, Default)]
pub(super) struct Sheet {
    width: usize,
    height: usize,
    /// From a row's cell to the next row's.
    line: usize,
    marks: Vec<u8>,
}

impl Sheet {
    /// The sheet of `marks`, `levels` of `height` rows of `width` cells.
    pub(super) fn new(marks: &[u8], [width, height, levels]: [usize; 3]) -> Self {
        let line = width.next_multiple_of(LANE) + 2;
        let mut sheet = Self {
            width,
            height,
            line,
            // A lane more: one may start at a row's last cell.
            marks: alloc::vec![0; line * (height + 2) * levels + LANE],
        };
        for (row, marks) in marks.chunks_exact(width.max(1)).enumerate() {
            let first = sheet.first(row);
            sheet.marks[first..first + width].copy_from_slice(marks);
        }
        sheet
    }

    /// Where the map's row `row` starts, the levels' rows counted on.
    fn first(&self, row: usize) -> usize {
        self.line * (row + 1 + 2 * (row / self.height.max(1))) + 1
    }

    /// The map's cell `cell` marked `mark`.
    pub(super) fn set(&mut self, cell: usize, mark: u8) {
        let first = self.first(cell / self.width);
        self.marks[first + cell % self.width] = mark;
    }

    /// The steps from every cell set in `out`, the map's.
    pub(super) fn ways(&self, out: &mut [Ways]) {
        for (row, out) in out.chunks_exact_mut(self.width.max(1)).enumerate() {
            self.mend(row, 0, out);
        }
    }

    /// The steps from the row's cells from the column `from` on set in `out`, theirs.
    fn mend(&self, row: usize, from: usize, out: &mut [Ways]) {
        let first = self.first(row) + from;
        for (lane, out) in out.chunks_mut(LANE).enumerate() {
            let [plain, asking, road] = self.steps(first + lane * LANE);
            for (i, way) in out.iter_mut().enumerate() {
                way.plain = plain[i % LANE];
                way.asking = asking[i % LANE];
                way.road = road[i % LANE];
            }
        }
    }

    /// The steps from and to the cells `changed` set anew in `out`, the map's.
    pub(super) fn around(&self, changed: &[usize], out: &mut [Ways]) {
        // Per row touched its columns.
        let mut rows: BTreeMap<usize, [usize; 2]> = BTreeMap::new();
        for &cell in changed {
            let (x, row) = (cell % self.width, cell / self.width);
            let y = row % self.height;
            for near in row - usize::from(y > 0)..=row + usize::from(y + 1 < self.height) {
                let [from, to] = rows.entry(near).or_insert([x, x]);
                *from = (*from).min(x.saturating_sub(1));
                *to = (*to).max((x + 1).min(self.width - 1));
            }
        }
        for (row, [from, to]) in rows {
            let first = row * self.width;
            self.mend(row, from, &mut out[first + from..=first + to]);
        }
    }

    /// The marks of the lane at `at`.
    fn lane(&self, at: usize) -> Lane {
        let mut out = [0; LANE];
        out.copy_from_slice(&self.marks[at..at + LANE]);
        out
    }

    /// The steps from the lane at `at`: per cell the three sets of [`Ways`].
    fn steps(&self, at: usize) -> [Lane; 3] {
        let from = self.lane(at);
        let [mut up, mut dry, mut roads] = [[0; LANE]; 3];
        let mut sea = 0;
        for i in 0..LANE {
            // What was picked up to stand on a cell no longer closes its way up.
            up[i] = all(from[i] & (NARROW | TWICE) != NARROW);
            dry[i] = all(from[i] & SEA == 0);
            roads[i] = from[i] & ROAD & dry[i];
            sea |= from[i] & SEA;
        }
        let [mut plain, mut asking, mut road] = [[0; LANE]; 3];
        for (k, [dx, dy]) in NEIGHBOURS.into_iter().enumerate() {
            let to = (at as i32 + dy * self.line as i32 + dx) as usize;
            let into = self.lane(to);
            let bit = 1 << k;
            let level = all(dy >= 0);
            // The marks that shut a cell on this side, and the free cell's.
            let shut = WALK | SEA | if dy > 0 { NARROW } else { 0 };
            for i in 0..LANE {
                let goes = all(into[i] & shut == WALK) & dry[i] & (up[i] | level) & bit;
                let asks = all(into[i] & (ASKS | TWICE) != 0);
                plain[i] |= goes & !asks;
                asking[i] |= goes & asks;
                road[i] |= all(into[i] & roads[i] != 0) & bit;
            }
            if sea == 0 {
                continue;
            }
            // By sea past no corner of land; ashore onto no object, for the rest of the day.
            let beside = self.lane((at as i32 + dx) as usize);
            let over = self.lane((at as i32 + dy * self.line as i32) as usize);
            let straight = all(k % 2 == 0);
            for i in 0..LANE {
                let goes = !dry[i] & (up[i] | level) & bit;
                let round = straight | all(beside[i] & over[i] & SEA != 0);
                let sails = all(into[i] & shut == WALK | SEA) & round & goes;
                let lands = all(into[i] & (shut | HELD) == WALK) & goes;
                let asks = all(into[i] & (ASKS | TWICE) != 0);
                plain[i] |= sails & !asks;
                asking[i] |= sails & asks | lands;
            }
        }
        [plain, asking, road]
    }
}

/// All bits when `set`, else none.
const fn all(set: bool) -> u8 {
    if set { u8::MAX } else { 0 }
}
