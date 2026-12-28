//! The original's maps as a table ([`LookTable`], pack data) and what it says of another map
//! ([`LookScore`]).
//!
//! A statistic becomes its *place* among the maps of its size and water: a normal variable's value
//! by seven quantiles, gone on beyond them in the group's own scale, in thousandths of a standard
//! deviation (RMG-AIM-047). How *far* it is counts in what one of the original's maps in a hundred
//! reaches. Of a level the five farthest statistics count, and each family's three farthest by
//! themselves; each of these from the originals' median, in ways from there to what one in twenty
//! reaches, a map's levels together; and then the farther of the whole and the farthest family, from
//! the median of the original's maps of the same size (RMG-AIM-048).

use alloc::vec::Vec;
use core::fmt;

use h3_kernel::hash::{CanonicalHash, StateHasher, hash_of};

use super::{LOOK_STATISTICS, LOOK_VERSION, LookFamily, LookMeasure, LookStatistic};
use crate::objective::WORST;
use crate::settings::Water;

/// The families and, the last, the whole.
pub const LOOK_BLOCKS: usize = LookFamily::ALL.len() + 1;
/// The whole's place among them.
const WHOLE: usize = LookFamily::ALL.len();

/// The quantiles' places, in thousandths of a standard deviation: a normal variable's of 2.5, 10,
/// 25, 50, 75, 90 and 97.5 per cent.
const NORMAL: [i64; 7] = [-1_960, -1_282, -674, 0, 674, 1_282, 1_960];
/// The farthest a place counts.
const FARTHEST: i64 = 40_000;
/// The way between the second and the last but one of [`NORMAL`].
const SPREAD: i64 = 2_563;
/// One, in thousandths.
const ONE: i64 = 1_000;
/// How far a statistic is that the map lacks and every original has.
const MISSING: i64 = 1_500;
/// How many of the farthest statistics count, of a family and of the whole.
const FEW: usize = 3;
const FEW_OF_ALL: usize = 5;
/// The greatest of a table's numbers: a hundred wholes. What is computed of them stays far within
/// 64 bits.
const GREATEST: u32 = 1_000_000;

/// The rows of a level's columns: the surface's by size, S to XL, and water, none to islands; the
/// underground's by size.
const ROWS: [usize; 2] = [12, 4];

/// A statistic over a group of the original's maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookRow {
    /// The values of 2.5, 10, 25, 50, 75, 90 and 97.5 per cent of them, none less than the one
    /// before.
    pub quantiles: [u32; 7],
    /// Whether all of them have it, but one in a hundred at most: then a map without it is far
    /// out.
    pub always: bool,
}

/// A statistic of one level over all groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookColumn {
    /// The least standard deviation it is measured by, in its own unit: a group of maps that
    /// agree by chance makes no other map strange.
    pub floor: u32,
    /// The place, in thousandths, that one of the original's maps in a hundred is beyond.
    pub limit: u32,
    /// Per group its row, the surface's by size and water, the underground's by size; none where
    /// most of the group lacks the statistic: there it says nothing.
    pub rows: Vec<Option<LookRow>>,
}

/// What of a number is ordinary, in thousandths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookScale {
    /// The original's maps' median.
    pub median: i32,
    /// The way from there to what one of them in twenty is beyond.
    pub way: u32,
}

impl LookScale {
    /// A number that is taken as it is.
    pub const PLAIN: Self = Self {
        median: 0,
        way: ONE as u32,
    };

    /// `value` by this scale.
    fn of(self, value: i64) -> i64 {
        (value - i64::from(self.median)) * ONE / i64::from(self.way)
    }
}

/// The scales of the maps with one number of levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookScales {
    /// Per level and block (each family, the whole) how far its farthest few are; a map of one
    /// level has no underground's.
    pub blocks: [[LookScale; LOOK_BLOCKS]; 2],
    /// The levels' mean of the whole and of the farthest family.
    pub parts: [LookScale; 2],
    /// The farther of the two by the map's size, S to XL: the score. By size, since the maps of a
    /// small size differ more from each other, and one in twenty is meant of every size.
    pub sizes: [LookScale; 4],
}

/// The original's maps, as many numbers as tell another one from them: pack data
/// (`packs/sod/rmg-look.toml`), no part of the rmg part's hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookTable {
    /// Per level each statistic's column; none for one the table says nothing of (the coast's
    /// underground).
    columns: [[Option<LookColumn>; LOOK_STATISTICS]; 2],
    /// Of the maps of one level and of two.
    scales: [LookScales; 2],
    hash: u64,
}

/// Why a table is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookFault {
    /// It was written for another version of the measure than [`LOOK_VERSION`]: this one.
    Version(u32),
    /// A column has other rows than its level's groups.
    Rows {
        /// The level, 0 the surface.
        level: usize,
        /// The statistic.
        statistic: LookStatistic,
    },
    /// A row's quantiles fall, or a number of the column is above a million, or its floor or its
    /// limit is 0.
    Numbers {
        /// The level, 0 the surface.
        level: usize,
        /// The statistic.
        statistic: LookStatistic,
    },
    /// A scale's way is 0, or a number of it above a million.
    Scale,
}

impl fmt::Display for LookFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let on = |level: usize| match level {
            0 => "surface",
            _ => "underground",
        };
        match *self {
            Self::Version(v) => write!(f, "for version {v} of the measure, not {LOOK_VERSION}"),
            Self::Rows { level, statistic } => write!(
                f,
                "the {}'s `{}` has not a row per group",
                on(level),
                statistic.name()
            ),
            Self::Numbers { level, statistic } => write!(
                f,
                "the {}'s `{}` has quantiles that fall or a number out of range",
                on(level),
                statistic.name()
            ),
            Self::Scale => write!(f, "a scale has a number out of range"),
        }
    }
}

/// A statistic that is far out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookPlace {
    /// The level, 0 the surface.
    pub level: usize,
    /// The statistic.
    pub statistic: LookStatistic,
    /// Its place among the original's maps, in thousandths of a standard deviation; none where
    /// the map lacks it.
    pub place: Option<i32>,
    /// How far that is, in thousandths of what one of them in a hundred reaches.
    pub far: u32,
}

/// What the table says of a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookScore {
    /// 0 an ordinary map of the original's or a more ordinary one, 1 000 what one in twenty of
    /// them of the map's size and levels is beyond, 10 000 the worst.
    pub score: u32,
    /// The statistics farthest out, the farthest first, for the reader of a bad score.
    pub farthest: [Option<LookPlace>; FEW],
}

/// The `N` greatest of `values`, the greatest first, the earlier one where two agree.
fn greatest<T: Copy, const N: usize>(
    values: impl Iterator<Item = T>,
    key: impl Fn(T) -> i64,
) -> [Option<T>; N] {
    let mut out = [None; N];
    for value in values {
        let mut next = Some(value);
        for place in &mut out {
            if place.is_none_or(|p| next.is_some_and(|n| key(n) > key(p))) {
                core::mem::swap(place, &mut next);
            }
        }
    }
    out
}

impl LookRow {
    /// The place of `value` in this row, its group's scale at least `floor`.
    // rule: RMG-AIM-047
    fn place(&self, value: u32, floor: u32) -> i64 {
        let q = self.quantiles.map(i64::from);
        let value = i64::from(value);
        let scale = ((q[5] - q[1]) * ONE / SPREAD).max(floor.into());
        // The quantiles not below the value, and those not above it.
        let from = q.iter().filter(|&&k| k < value).count();
        let to = q.iter().filter(|&&k| k <= value).count();
        let place = if to == 0 {
            // From the last of the least ones on.
            let last = q.iter().filter(|&&k| k == q[0]).count() - 1;
            NORMAL[last].min(0) + (value - q[0]) * ONE / scale
        } else if from == q.len() {
            let first = q.iter().filter(|&&k| k < q[6]).count();
            NORMAL[first].max(0) + (value - q[6]) * ONE / scale
        } else if from < to {
            // On one quantile, or on several that agree.
            i64::midpoint(NORMAL[from], NORMAL[to - 1])
        } else {
            let (low, high) = (from - 1, from);
            NORMAL[low] + (value - q[low]) * (NORMAL[high] - NORMAL[low]) / (q[high] - q[low])
        };
        place.clamp(-FARTHEST, FARTHEST)
    }
}

impl LookTable {
    /// The table of `columns`, the surface's and the underground's by [`LookStatistic::ALL`], and
    /// the `scales` of maps of one level and of two, written for the measure's `version`.
    ///
    /// # Errors
    ///
    /// The first [`LookFault`].
    pub fn new(
        version: u32,
        columns: [[Option<LookColumn>; LOOK_STATISTICS]; 2],
        scales: [LookScales; 2],
    ) -> Result<Self, LookFault> {
        if version != LOOK_VERSION {
            return Err(LookFault::Version(version));
        }
        for (level, of) in columns.iter().enumerate() {
            for (statistic, column) in LookStatistic::ALL.into_iter().zip(of) {
                let Some(column) = column else { continue };
                if column.rows.len() != ROWS[level] {
                    return Err(LookFault::Rows { level, statistic });
                }
                let fits = |n: u32| (1..=GREATEST).contains(&n);
                let rises = |r: &LookRow| r.quantiles.is_sorted() && r.quantiles[6] <= GREATEST;
                if !fits(column.floor)
                    || !fits(column.limit)
                    || !column.rows.iter().flatten().all(rises)
                {
                    return Err(LookFault::Numbers { level, statistic });
                }
            }
        }
        let fits =
            |s: &LookScale| s.median.unsigned_abs() <= GREATEST && (1..=GREATEST).contains(&s.way);
        let all = scales
            .iter()
            .flat_map(|s| s.blocks.iter().flatten().chain(&s.parts).chain(&s.sizes));
        if !all.into_iter().all(fits) {
            return Err(LookFault::Scale);
        }
        let mut table = Self {
            columns,
            scales,
            hash: 0,
        };
        table.hash = hash_of(&table);
        Ok(table)
    }

    /// Canonical hash of the table: which one a map was judged by.
    pub const fn content_hash(&self) -> u64 {
        self.hash
    }

    /// How far each statistic of `map`'s level `level` is; 0 for one that says nothing here.
    // rule: RMG-AIM-047
    pub fn places(&self, map: &LookMeasure, level: usize) -> [LookPlace; LOOK_STATISTICS] {
        let water = match map.water {
            Water::Islands => 2,
            Water::Normal => 1,
            Water::None | Water::Random => 0,
        };
        let row = [map.size as usize * 3 + water, map.size as usize][level];
        core::array::from_fn(|k| {
            let column = self.columns[level][k].as_ref();
            let found = column.and_then(|c| Some((c, c.rows[row]?)));
            let value = map.levels[level][k];
            let place = value
                .zip(found)
                .map(|(v, (c, r))| r.place(v, c.floor) as i32);
            let far = match (place, found) {
                (Some(place), Some((c, _))) => i64::from(place).abs() * ONE / i64::from(c.limit),
                (None, Some((_, r))) if r.always => MISSING,
                _ => 0,
            };
            LookPlace {
                level,
                statistic: LookStatistic::ALL[k],
                place,
                far: far as u32,
            }
        })
    }

    /// Per level of `map` and block how far its farthest few are, in thousandths: the mean of a
    /// family's three, or of the whole's five. None where the level has none of the family.
    // rule: RMG-AIM-048
    pub fn far(&self, map: &LookMeasure) -> Vec<[Option<i64>; LOOK_BLOCKS]> {
        (0..map.levels.len().min(2))
            .map(|level| {
                let places = self.places(map, level);
                let has = |p: &&LookPlace| self.columns[level][p.statistic as usize].is_some();
                core::array::from_fn(|block| {
                    let mut few: [Option<i64>; FEW_OF_ALL] = greatest(
                        (places.iter().filter(has))
                            .filter(|p| block == WHOLE || p.statistic.family() as usize == block)
                            .map(|p| i64::from(p.far)),
                        |far| far,
                    );
                    if block != WHOLE {
                        few[FEW..].fill(None);
                    }
                    let sum: i64 = few.iter().flatten().sum();
                    sum.checked_div(few.iter().flatten().count() as i64)
                })
            })
            .collect()
    }

    /// The whole of `map` and its farthest family, each its levels' mean by their scales.
    // rule: RMG-AIM-048
    pub fn parts(&self, map: &LookMeasure) -> [i64; 2] {
        let far = self.far(map);
        let scales = &self.scales[usize::from(far.len() > 1)].blocks;
        let blocks: [Option<i64>; LOOK_BLOCKS] = core::array::from_fn(|block| {
            let levels = far.iter().zip(scales);
            let levels = levels.filter_map(|(far, scales)| Some(scales[block].of(far[block]?)));
            let (sum, of) = levels.fold((0, 0), |(sum, of), far| (sum + far, of + 1));
            i64::checked_div(sum, of)
        });
        let family = blocks[..WHOLE].iter().flatten().max();
        [blocks[WHOLE].unwrap_or(0), family.copied().unwrap_or(0)]
    }

    /// The farther of the whole and the farthest family, in ways of its own.
    // rule: RMG-AIM-048
    pub fn farther(&self, map: &LookMeasure) -> i64 {
        let [whole, family] = self.parts(map);
        let [a, b] = self.scales[usize::from(map.levels.len() > 1)].parts;
        a.of(whole).max(b.of(family))
    }

    /// Judges `map`.
    // rule: RMG-AIM-048
    pub fn score(&self, map: &LookMeasure) -> LookScore {
        let scale = self.scales[usize::from(map.levels.len() > 1)].sizes[map.size as usize];
        let levels = 0..map.levels.len().min(2);
        let places = levels.flat_map(|level| self.places(map, level));
        LookScore {
            score: scale.of(self.farther(map)).clamp(0, WORST.into()) as u32,
            farthest: greatest(places.filter(|p| p.far > 0), |p| p.far.into()),
        }
    }
}

impl CanonicalHash for LookTable {
    /// [`LOOK_VERSION`]; per level each statistic's column (whether given, then its floor, its
    /// limit and its rows, each whether given, its quantiles and whether all have it); per number
    /// of levels the scales, each its median and its way.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(LOOK_VERSION);
        for column in self.columns.iter().flatten() {
            h.write_bool(column.is_some());
            let Some(column) = column else { continue };
            h.write_u32(column.floor);
            h.write_u32(column.limit);
            for row in &column.rows {
                h.write_bool(row.is_some());
                if let Some(row) = row {
                    row.quantiles.iter().for_each(|&q| h.write_u32(q));
                    h.write_bool(row.always);
                }
            }
        }
        for scales in &self.scales {
            let of = scales.blocks.iter().flatten();
            for scale in of.chain(&scales.parts).chain(&scales.sizes) {
                h.write_i32(scale.median);
                h.write_u32(scale.way);
            }
        }
    }
}

#[cfg(test)]
mod tests;
