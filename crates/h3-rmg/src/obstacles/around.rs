//! Step 13's scores of one popped cell at once: what [`Fill::score`] gives position by position,
//! for every position of every candidate prototype over the cell. Why the scores are the same:
//!
//! - Prototypes alike in what the score reads of them (the lands, the blocking and the visible
//!   cells, the depths) are one [`Form`], and those of one row one [`Choice`]: they score alike.
//! - A score reads the map under and beside its blocking cells. The cells around the popped one
//!   are read once ([`Around::look`]): of each the land, the kept mark and the objects on and
//!   beside it, as one bit set. A position's are its blocking cells' sets joined.
//! - The score adds a value per object, wrapping, so the objects' order does not matter unless one
//!   sets it to −5000. Then a bound on what can follow says it stays refused, or [`Fill::score`]
//!   is asked.
//!
//! No score is kept from one popped cell to the next: a cell with a candidate ends blocked, and it
//! lies under every position scored for it, so none of them would be the same again.

use alloc::vec::Vec;

use super::{Fill, Kind, REFUSED, cells_of};
use crate::cells::{Cells, FREE, KEPT};
use crate::objects::Objects;
use crate::painter::ROCK;
use crate::part::Obstacle;

/// The cells a position over the popped cell reads: its footprint, 8 × 6 at most, widened by one,
/// so 8 columns and 6 rows each way. A cell's place among them is 17 × its row + its column.
const WIDE: usize = 17;
const HIGH: usize = 13;
/// The popped cell's column and row among them.
const MIDDLE: [i32; 2] = [8, 6];
/// Its place.
const CENTRE: u8 = 110;
/// Room for every place: a `u8` is always one.
const PLACES: usize = 256;

/// The positions over the popped cell, by its cell of the footprint, 8 r + c.
const POSITIONS: usize = 48;

/// The objects a set holds.
const NEAR: usize = 64;

/// The lines of a row of the map: 0 to 8 its cells of each land but rock,
const LANDS: usize = 9;
/// then those kept free or rock, where nothing may stand,
const CLOSED: usize = 9;
/// and those with an object, blocked or rock.
const TAKEN: usize = 10;
const LINES: usize = 11;

/// What is taken off an anchor's place for its footprint's cell [c, r].
const fn back([c, r]: [i32; 2]) -> u8 {
    (17 * r + c) as u8
}

/// The anchor `right` past the place of the popped cell at [x, y, z].
pub(super) fn stands([x, y, z]: [i32; 3], right: u8) -> [i32; 3] {
    let right = i32::from(right);
    [x + right % 17, y + right / 17, z]
}

/// The cells of `set`, 8 r + c, as runs in a row leftward: each its length's power of 2, up to 2,
/// and its first cell's [`back`]. They may overlap: what is read of them is joined.
fn runs_of(set: u64) -> Vec<[u8; 2]> {
    let cell = |k: u32| [(k % 8) as i32, (k / 8) as i32];
    let mut out = Vec::new();
    let mut left = set;
    while left != 0 {
        let first = left.trailing_zeros();
        let length = (left >> first).trailing_ones().min(8 - first % 8);
        left &= !(((1 << length) - 1) << first);
        let power = length.ilog2().min(2);
        out.push([power as u8, back(cell(first))]);
        if length > 1 << power {
            out.push([power as u8, back(cell(first + length - (1 << power)))]);
        }
    }
    out
}

/// The prototypes alike in what the score reads of them but the row ([`Kind::alike`]).
#[derive(Debug)]
struct Form {
    /// The first of them.
    prototype: usize,
    /// The lands its blocking cells may not stand on.
    refused: u16,
    /// Its blocking cells, bit 8 r + c.
    blocking: u64,
    /// The same in order, each by its bit and its [`back`]; also the positions over the popped
    /// cell, the anchor as far right of and below it,
    positions: Vec<[u8; 2]>,
    /// and as runs of 1, 2 or 4 cells leftward, two of them for a row's 3 or 5 to 7: where each is
    /// in [`Around::beside`] less the anchor's place.
    runs: Vec<[u8; 2]>,
    /// The visible cells whose depth is compared with that of the objects there: with
    /// RMG-QUIRK-21's flag those not blocking.
    compared: u64,
    /// Its depths, at most a footprint's 6 rows.
    depths: [u8; POSITIONS],
    /// A row's modifier for the land is positive.
    thrives: bool,
    choices: Vec<Choice>,
}

impl Form {
    /// The form of `kind`, with no row yet.
    fn new(kind: &Kind, cosmetic: bool) -> Self {
        Self {
            prototype: kind.alike,
            refused: !kind.allowed(),
            blocking: kind.blocking,
            positions: (cells_of(kind.blocking))
                .map(|[c, r]| [(8 * r + c) as u8, back([c, r])])
                .collect(),
            runs: runs_of(kind.blocking),
            compared: kind.visible & if cosmetic { !kind.blocking } else { u64::MAX },
            depths: core::array::from_fn(|k| kind.depth[k % 8][k / 8] as u8),
            thrives: false,
            choices: Vec::new(),
        }
    }
}

/// A form with a row.
#[derive(Debug, Clone, Copy)]
struct Choice {
    /// Its number, for its total.
    number: usize,
    /// Its first score: one per blocking cell.
    first: usize,
    row: usize,
    /// The row's modifier for the land.
    modifier: i32,
    /// Its prototypes.
    count: i32,
}

/// The candidates of a popped cell of one land.
#[derive(Debug, Default)]
pub(super) struct Land {
    land: usize,
    forms: Vec<Form>,
    /// The prototypes in `rmg_obstacle_fill_from`'s order, each with its form and its choice of it.
    order: Vec<[usize; 3]>,
    choices: usize,
    scores: usize,
    /// A prototype past the arrays' 8 × 6 was left out.
    pub(super) oversized: bool,
}

impl Land {
    /// The candidates `list`, prototypes with their rows, for a cell of `land`.
    pub(super) fn new(
        list: impl Iterator<Item = (usize, usize)>,
        land: usize,
        rows: &[Obstacle],
        kinds: &[Kind],
        cosmetic: bool,
    ) -> Self {
        let mut out = Self {
            land,
            ..Self::default()
        };
        // Per prototype the form it is the first of.
        let mut forms = alloc::vec![usize::MAX; kinds.len()];
        for (p, row) in list {
            let kind = &kinds[p];
            if kind.oversized {
                out.oversized = true;
                continue;
            }
            let number = &mut forms[kind.alike];
            if *number == usize::MAX {
                *number = out.forms.len();
                out.forms.push(Form::new(kind, cosmetic));
            }
            let form = &mut out.forms[*number];
            let known = form.choices.iter().position(|c| c.row == row);
            let at = known.unwrap_or(form.choices.len());
            if at == form.choices.len() {
                let modifier = super::modifier(&rows[row], land);
                form.thrives |= modifier > 0;
                form.choices.push(Choice {
                    number: out.choices,
                    first: out.scores,
                    row,
                    modifier,
                    count: 0,
                });
                out.choices += 1;
                out.scores += form.positions.len();
            }
            form.choices[at].count += 1;
            out.order.push([p, *number, at]);
        }
        out
    }
}

/// The rows' values as the scores add them.
#[derive(Debug)]
pub(super) struct Values {
    /// The rows and one more column, 0: the objects' without a row.
    width: usize,
    /// Per row the Adjacent values by the object's row.
    adjacent: Vec<i32>,
    /// The Overlap values likewise.
    overlap: Vec<i32>,
    /// Per row the most an object can add; past any bound where the values could wrap.
    most: Vec<i64>,
}

impl Values {
    pub(super) fn new(rows: &[Obstacle]) -> Self {
        let width = rows.len() + 1;
        let table = |of: fn(&Obstacle) -> &[i32]| {
            let mut out = Vec::with_capacity(rows.len() * width);
            for (k, row) in rows.iter().enumerate() {
                // The part gives one value per row.
                out.extend_from_slice(&of(row)[..of(row).len().min(rows.len())]);
                out.resize((k + 1) * width, 0);
            }
            out
        };
        let most = |row: &Obstacle| {
            // NEAR objects of at most 2²⁴ each stay below 2³¹.
            let mut values = row.adjacent.iter().chain(&row.overlap).copied();
            let mut greatest = 0;
            match values.all(|v| {
                greatest = greatest.max(i64::from(v));
                v.unsigned_abs() <= 1 << 24
            }) {
                true => greatest,
                false => i64::from(i32::MAX),
            }
        };
        Self {
            width,
            adjacent: table(|row| &row.adjacent),
            overlap: table(|row| &row.overlap),
            most: rows.iter().map(most).collect(),
        }
    }

    fn adjacent(&self, row: usize) -> &[i32] {
        &self.adjacent[row * self.width..][..self.width]
    }

    fn overlap(&self, row: usize) -> &[i32] {
        &self.overlap[row * self.width..][..self.width]
    }
}

/// A line of a row: its cells from the right, 8 columns past the map's last one the first bit (the
/// widest map's 144 columns and 8 on both sides are 160 bits).
type Line = [u64; 4];

/// Per position a bit per cell of its footprint, 8 r + c.
type Windows = [u64; POSITIONS];

/// The map as the scores read it: by lines, and around the popped cell by objects.
#[derive(Debug)]
pub(super) struct Around {
    /// Per level and row its [`LINES`], 6 empty rows above and below each level.
    lines: Vec<[Line; LINES]>,
    /// The objects on the cells around that are blocked or rock, by their index among those placed.
    near: Vec<u32>,
    /// Their rows, [`Values::width`] − 1 for none.
    rows: [usize; NEAR],
    /// Those without a row.
    rowless: u64,
    /// Per place the objects on it, where it is blocked or rock.
    on: [u64; PLACES],
    /// Per place the objects whose depth there is greater than each depth, 0 to 7; kept from
    /// earlier cells where nothing is on it.
    deeper: [[u64; 8]; PLACES],
    /// Per place the objects a blocking cell there flags beside it; then those of the 2 and of the
    /// 4 cells from it leftward.
    beside: [[u64; PLACES]; 3],
    /// The positions' cells kept free or rock,
    closed: Windows,
    /// those with an object, blocked or rock,
    taken: Windows,
    /// and, per land around but the popped cell's, those of it.
    others: Vec<(u16, Windows)>,
    /// The lands on the map but rock, a bit each.
    known: u16,
    /// Per placed object its number in `near`, if that has it.
    number: Vec<u32>,
}

/// The windows of the rows around a popped cell, each its 17 cells from the right.
fn windows(rows: &[u32; HIGH], out: &mut Windows) {
    for c in 0..8 {
        let mut window = 0u64;
        for (row, line) in rows[1..12].iter().enumerate() {
            window = window << 8 | u64::from(line >> (8 - c) & 0xFF);
            if row >= 5 {
                out[(row - 5) * 8 + c] = window & super::MASK48;
            }
        }
    }
}

impl Around {
    /// The lines of `cells`.
    pub(super) fn new(cells: &Cells) -> Self {
        let (width, height, levels) = cells.size();
        let mut out = Self {
            lines: alloc::vec![[[0; 4]; LINES]; ((height + 12) * levels) as usize],
            near: Vec::new(),
            rows: [0; NEAR],
            rowless: 0,
            on: [0; PLACES],
            deeper: [[0; 8]; PLACES],
            beside: [[0; PLACES]; 3],
            closed: [0; POSITIONS],
            taken: [0; POSITIONS],
            others: Vec::new(),
            known: 0,
            number: Vec::new(),
        };
        for z in 0..levels {
            for y in 0..height {
                for x in 0..width {
                    out.note(cells, [x, y, z]);
                }
            }
        }
        out
    }

    /// Takes the cell at `[x, y, z]`, on the map, into the lines again.
    pub(super) fn note(&mut self, cells: &Cells, [x, y, z]: [i32; 3]) {
        let (width, height, _) = cells.size();
        let i = ((z * height + y) * width + x) as usize;
        let cell = &cells.cells()[i];
        let (land, rock) = (cell.land(), u32::from(ROCK));
        let k = (width + 7 - x) as usize;
        let row = &mut self.lines[(z * (height + 12) + y + MIDDLE[1]) as usize];
        let mut set = |line: usize| row[line][k / 64] |= 1 << (k % 64);
        if land < rock {
            set(land as usize);
            self.known |= 1 << land;
        }
        if land >= rock || cell.tile_data & KEPT != 0 {
            set(CLOSED);
        }
        if (land == rock || cell.tile_data & FREE == 0) && !cells.objects_of(i).is_empty() {
            set(TAKEN);
        }
    }

    /// [`Around::note`] for the cell of index `i` in the map's order where an object or a mark may
    /// have gone (feature `lab`: step 13 only adds).
    #[cfg(feature = "lab")]
    pub(super) fn again(&mut self, cells: &Cells, i: usize) {
        let (width, height, _) = cells.size();
        let i = i as i32;
        let [x, y, z] = [i % width, i / width % height, i / (width * height)];
        let k = (width + 7 - x) as usize;
        for line in &mut self.lines[(z * (height + 12) + y + MIDDLE[1]) as usize] {
            line[k / 64] &= !(1 << (k % 64));
        }
        self.note(cells, [x, y, z]);
    }

    /// The object `o`'s bit; none when there are too many.
    fn bit(&mut self, o: u32, objects: &Objects, kinds: &[Kind], rowless: usize) -> Option<u64> {
        let known = self.number[o as usize] as usize;
        if self.near.get(known) == Some(&o) {
            return Some(1 << known);
        }
        let k = self.near.len();
        if k == NEAR {
            return None;
        }
        let row = kinds[objects.placed()[o as usize].prototype].row;
        self.rows[k] = row.unwrap_or(rowless);
        self.rowless |= u64::from(row.is_none()) << k;
        self.near.push(o);
        self.number[o as usize] = k as u32;
        Some(1 << k)
    }

    /// `score` with a row's value `values` for the row of each object of `set` added.
    fn add(&self, values: &[i32], mut set: u64, mut score: i32) -> i32 {
        while set != 0 {
            let row = self.rows[set.trailing_zeros() as usize % NEAR];
            score = score.wrapping_add(values[row]);
            set &= set - 1;
        }
        score
    }

    /// Whether an object is deeper than the form at the place `anchor` on one of the visible cells
    /// `compared` and not on another.
    fn interleaved(&self, form: &Form, mut compared: u64, anchor: u8) -> bool {
        let (mut under, mut over) = (0u64, 0u64);
        while compared != 0 {
            let cell = compared.trailing_zeros() as usize;
            compared &= compared - 1;
            let place = usize::from(anchor.wrapping_sub((17 * (cell / 8) + cell % 8) as u8));
            let deeper = self.deeper[place][usize::from(form.depths[cell % POSITIONS] % 8)];
            over |= deeper;
            under |= self.on[place] & !deeper;
        }
        under & over != 0
    }

    /// Reads the map around `[x, y, z]`, a cell of `land`; false when more objects lie there than
    /// a set holds.
    fn look(
        &mut self,
        cells: &Cells,
        objects: &Objects,
        kinds: &[Kind],
        rowless: usize,
        (land, cosmetic): (usize, bool),
        [x, y, z]: [i32; 3],
    ) -> bool {
        let (width, height, _) = cells.size();
        let first = (z * (height + 12) + y) as usize;
        let (word, shift) = ((width - 1 - x) as usize / 64, (width - 1 - x) as usize % 64);
        let lines = &self.lines[first..first + HIGH];
        let line = |k: usize| -> [u32; HIGH] {
            core::array::from_fn(|row| {
                let line = &lines[row][k];
                let both = u128::from(line[word + 1]) << 64 | u128::from(line[word]);
                (both >> shift) as u32 & ((1 << WIDE) - 1)
            })
        };
        windows(&line(CLOSED), &mut self.closed);
        let taken = line(TAKEN);
        windows(&taken, &mut self.taken);
        self.others.clear();
        for other in (0..LANDS).filter(|&k| k != land && self.known >> k & 1 != 0) {
            let line = line(other);
            if line != [0; HIGH] {
                let mut cells = [0; POSITIONS];
                windows(&line, &mut cells);
                self.others.push((1 << other, cells));
            }
        }
        self.near.clear();
        self.rowless = 0;
        self.number.resize(objects.placed().len(), 0);
        self.on[..WIDE * HIGH].fill(0);
        // The objects a blocking cell flags beside it: none in the map's column and row 0.
        let mut flagged = [0u64; WIDE * HIGH];
        for (row, &line) in taken.iter().enumerate() {
            let mut left = line;
            while left != 0 {
                let column = WIDE - 1 - left.trailing_zeros() as usize;
                left &= left - 1;
                let place = row * WIDE + column;
                let u = x - MIDDLE[0] + column as i32;
                let v = y - MIDDLE[1] + row as i32;
                self.deeper[place] = [0; 8];
                for &o in cells.objects_of(((z * height + v) * width + u) as usize) {
                    let Some(bit) = self.bit(o, objects, kinds, rowless) else {
                        return false;
                    };
                    self.on[place] |= bit;
                    // At most a footprint's 6 rows.
                    let depth = super::depth_at(objects, kinds, o, [u, v]);
                    for deeper in &mut self.deeper[place][..(depth as usize).min(8)] {
                        *deeper |= bit;
                    }
                }
                if u > 0 && v > 0 {
                    flagged[place] = self.on[place];
                }
            }
        }
        let mut across = [0u64; WIDE * HIGH];
        for k in 1..WIDE * HIGH - 1 {
            across[k] = flagged[k - 1] | flagged[k] | flagged[k + 1];
        }
        for k in WIDE..WIDE * (HIGH - 1) {
            let own = if cosmetic { self.on[k] } else { 0 };
            self.beside[0][k] = across[k - WIDE] | across[k] | across[k + WIDE] | own;
        }
        // A blocking cell off the map, right of it or below, flags nothing.
        let (column, row) = (
            (width - x + MIDDLE[0]) as usize,
            (height - y + MIDDLE[1]) as usize,
        );
        if column < WIDE {
            (0..HIGH).for_each(|row| self.beside[0][row * WIDE + column] = 0);
        }
        if row < HIGH {
            self.beside[0][row * WIDE..][..WIDE].fill(0);
        }
        let [one, two, four] = &mut self.beside;
        for k in WIDE..WIDE * (HIGH - 1) {
            two[k] = one[k] | one[k - 1];
        }
        for k in WIDE + 2..WIDE * (HIGH - 1) {
            four[k] = two[k] | two[k - 2];
        }
        true
    }
}

/// One popped cell's scores.
#[derive(Debug, Default)]
pub(super) struct Scores {
    /// Per choice ([`Choice::first`]) and position the score, 0 where it is no candidate.
    each: Vec<i32>,
    /// Per choice the positive scores' sum.
    totals: Vec<i64>,
    /// The candidates' scores summed (32-bit); none without a candidate.
    pub(super) sum: Option<i32>,
}

impl Scores {
    fn clear(&mut self, land: &Land) {
        self.each.clear();
        self.each.resize(land.scores, 0);
        self.totals.clear();
        self.totals.resize(land.choices, 0);
        self.sum = None;
    }

    /// The score of `choice` at its form's `k`-th position: a candidate when positive.
    fn put(&mut self, choice: &Choice, k: usize, score: i32) {
        if score > 0 {
            self.each[choice.first + k] = score;
            self.totals[choice.number] += i64::from(score);
            let all = score.wrapping_mul(choice.count);
            self.sum = Some(self.sum.unwrap_or(0).wrapping_add(all));
        }
    }

    /// The candidate that `left`, below their scores' true sum, falls on, walked in
    /// `rmg_obstacle_fill_from`'s order: its prototype and how far its anchor stands past the
    /// popped cell's place.
    pub(super) fn walk(&self, land: &Land, left: i32) -> (usize, u8) {
        let mut left = i64::from(left);
        let choice = |i: usize| {
            let [_, form, choice] = land.order[i];
            &land.forms[form].choices[choice]
        };
        let mut i = 0;
        while self.totals[choice(i).number] <= left {
            left -= self.totals[choice(i).number];
            i += 1;
        }
        let [p, form, _] = land.order[i];
        let each = &self.each[choice(i).first..];
        let mut k = 0;
        while i64::from(each[k]) <= left {
            left -= i64::from(each[k]);
            k += 1;
        }
        (p, land.forms[form].positions[k][1])
    }
}

impl Fill<'_> {
    /// The scores of the candidates of `land`, the popped cell's, over it at `at`
    /// ([`Fill::score`] for each prototype and position, those positive kept).
    // rule: RMG-OBS-006
    pub(super) fn weigh(&mut self, candidates: &Land, at: [i32; 3], scores: &mut Scores) {
        scores.clear(candidates);
        let few = self.around.look(
            self.cells,
            self.objects,
            &self.kinds,
            self.rows.len(),
            (candidates.land, self.cosmetic),
            at,
        );
        if !few {
            for form in &candidates.forms {
                for (k, &[_, right]) in form.positions.iter().enumerate() {
                    for choice in &form.choices {
                        let score = self.score(form.prototype, choice.row, stands(at, right));
                        scores.put(choice, k, score);
                    }
                }
            }
            return;
        }
        let around = &self.around;
        let own = 1u16 << candidates.land;
        for form in &candidates.forms {
            for (k, &[position, right]) in form.positions.iter().enumerate() {
                let p = usize::from(position);
                if form.blocking & around.closed[p] != 0 {
                    continue;
                }
                let anchor = CENTRE + right;
                // The popped cell's land is under every position.
                let mut ground = own;
                for (land, cells) in &around.others {
                    if form.blocking & cells[p] != 0 {
                        ground |= land;
                    }
                }
                let alone = ground == own;
                if ground & form.refused != 0 || alone && !form.thrives {
                    continue;
                }
                let under = if self.cosmetic {
                    0
                } else {
                    (form.positions.iter()).fold(0, |set, &[_, b]| {
                        set | around.on[usize::from(anchor.wrapping_sub(b))]
                    })
                };
                let compared = form.compared & around.taken[p];
                let reset = under & around.rowless != 0
                    || compared & compared.wrapping_sub(1) != 0
                        && around.interleaved(form, compared, anchor);
                let beside = (form.runs.iter()).fold(0, |set, &[power, b]| {
                    set | around.beside[usize::from(power)][usize::from(anchor.wrapping_sub(b))]
                }) & !under;
                for choice in &form.choices {
                    let lands = if alone {
                        (choice.modifier > 0).then_some(choice.modifier)
                    } else {
                        self.lands_value(choice.row, ground)
                    };
                    let Some(lands) = lands else { continue };
                    let score = if reset {
                        self.reset_score(form, choice, beside | under, stands(at, right))
                    } else if under == 0 {
                        around.add(self.values.adjacent(choice.row), beside, lands)
                    } else {
                        let score = around.add(self.values.adjacent(choice.row), beside, lands);
                        around.add(self.values.overlap(choice.row), under, score)
                    };
                    scores.put(choice, k, score);
                }
            }
        }
    }

    /// The score of a position where an object sets it to −5000: refused (0) unless the objects of
    /// `adding`, those that add a value, could make up for that.
    #[cold]
    fn reset_score(&self, form: &Form, choice: &Choice, adding: u64, at: [i32; 3]) -> i32 {
        let most = self.values.most[choice.row] * i64::from(adding.count_ones());
        if most + i64::from(REFUSED) <= 0 {
            return 0;
        }
        self.score(form.prototype, choice.row, at)
    }

    /// The modifiers of `row` for the set of lands `noted` (each allowed, so 0 to 8) summed; none
    /// below −1000 or when none is positive: refused.
    fn lands_value(&self, row: usize, mut noted: u16) -> Option<i32> {
        let (mut sum, mut positive) = (0i32, false);
        while noted != 0 {
            let m = super::modifier(&self.rows[row], noted.trailing_zeros() as usize);
            noted &= noted - 1;
            sum = sum.wrapping_add(m);
            positive |= m > 0;
        }
        (positive && sum >= -1000).then_some(sum)
    }
}

#[cfg(test)]
mod tests;
