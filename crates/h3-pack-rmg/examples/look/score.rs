//! The distance: a map's statistics against the originals' of the same size, levels and water, as one
//! score, 0 an ordinary original, with each family's and each statistic's part in it.
//!
//! A statistic becomes its place among the group's originals (its normal score by seven quantiles, the
//! bell curve's scale gone on beyond them). The places are weighed against each other by how the
//! originals' go together (the inverse of their correlations): two statistics that always move together
//! and now do not are as telling as one far out. That distance is taken over each family of statistics
//! by itself and over all of them; each is measured from the originals' median in ways to their 95th
//! percentile, averaged over the map's levels, and the farthest one counts. So a map without its roads
//! is not excused by its good walls, and what no family sees alone the whole may.
//!
//! Beside it the *short* form, without a matrix: how far out the five farthest statistics are, or the
//! three farthest of a family, each in units of what one original in a hundred reaches. The five alone
//! hardly see the roads and the objects, the families alone find less of the walls' damages.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::record::Record;
use crate::stats::{Family, Features, HISTOGRAMS};

/// The quantiles kept per group, level and statistic, and a normal variable's own.
const QUANTILES: [f64; 7] = [0.025, 0.1, 0.25, 0.5, 0.75, 0.9, 0.975];
const NORMAL: [f64; 7] = [-1.96, -1.2816, -0.6745, 0.0, 0.6745, 1.2816, 1.96];
/// The farthest a statistic counts, in standard deviations: among others in a distance, and alone.
const FARTHEST: f64 = 12.0;
const FARTHEST_ALONE: f64 = 40.0;
/// How far the correlations are drawn towards none: the matrix is of a sample.
const SHRUNK: f64 = 0.05;
/// The least variance of a statistic's places to be weighed.
const LEAST_VARIANCE: f64 = 0.04;
/// The score of the originals' 95th percentile, and the greatest.
pub const ORDINARY: f64 = 1000.0;
pub const WORST: f64 = 10_000.0;

type Group = [usize; 3];

/// What a missing statistic adds to its family's square distance where the whole group has it: a map
/// without roads has no bends to be far out.
const MISSING: f64 = 9.0;

/// A statistic's quantiles in a group, and whether all of the group has it.
type Row = ([f64; 7], bool);
/// Per statistic; none where most of the group has none.
type Rows = Vec<Option<Row>>;

/// What the originals' levels of one kind, the surface's or the underground's, look like.
#[derive(Default)]
struct Level {
    /// The statistics by name, the histograms' distances last.
    names: Vec<String>,
    /// Per histogram the originals' mean one.
    pools: Vec<BTreeMap<u32, f64>>,
    rows: BTreeMap<Group, Rows>,
    /// Per statistic the least scale it is measured by.
    floor: Vec<f64>,
    /// The families' and the whole's.
    blocks: Vec<Block>,
    /// The short form: per statistic how far out one original in a hundred is.
    limits: Vec<f64>,
}

/// Statistics weighed together: a family's, or all.
#[derive(Default)]
struct Block {
    columns: Vec<usize>,
    /// What a missing statistic adds: [`MISSING`], nothing to the whole.
    missing: f64,
    /// The inverse of the correlations.
    weights: Vec<Vec<f64>>,
    /// By the map's levels less 1 the originals' median distance and its way to the 95th percentile.
    usual: [(f64, f64); 2],
    /// The same of the short form.
    short: [(f64, f64); 2],
}

pub struct Reference {
    levels: [Level; 2],
    /// By the map's levels less 1 the originals' median farthest block and its way to the 95th
    /// percentile; the same of the short form, of its whole, its families and the farther of the two.
    usual: [(f64, f64); 2],
    short: [[(f64, f64); 3]; 2],
}

/// A map's score and what it is made of.
pub struct Score {
    /// 0 to 10 000.
    #[allow(dead_code)] // Read once the optimisers take it.
    pub score: f64,
    /// Before the cuts at 0 and 10 000: for ranks.
    pub raw: f64,
    /// The short form's, before the cuts.
    pub short: f64,
    /// By [`BLOCKS`] each block's own, on the same scale.
    pub blocks: [f64; BLOCKS],
    /// Per statistic (`s.` the surface's, `u.` the underground's) its part of its family's and its
    /// place in standard deviations.
    pub parts: Vec<(String, f64, f64)>,
}

/// The families, in their order, and the whole.
pub const BLOCKS: usize = Family::ALL.len() + 1;

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let at = q * (sorted.len() - 1) as f64;
    let (i, part) = (at as usize, at.fract());
    let next = sorted[(i + 1).min(sorted.len() - 1)];
    sorted[i] + part * (next - sorted[i])
}

/// The distance of a histogram from the pooled one: half the sum of the shares' differences; of the
/// obstacles' mix land by land.
fn distance(k: usize, h: &BTreeMap<u32, u32>, pool: &BTreeMap<u32, f64>) -> Option<f64> {
    let land = |key: u32| if k == 3 { key / 256 } else { 0 };
    let mut of: BTreeMap<u32, f64> = BTreeMap::new();
    for (&key, &n) in h {
        *of.entry(land(key)).or_default() += f64::from(n);
    }
    let all: f64 = of.values().sum();
    let mut sum = 0.0;
    for (&key, &p) in pool {
        let n = of.get(&land(key)).copied().unwrap_or(0.0);
        sum += (h.get(&key).map_or(0.0, |&v| f64::from(v)) - p * n).abs();
    }
    for (key, &n) in h {
        if !pool.contains_key(key) {
            sum += f64::from(n);
        }
    }
    (all >= 30.0).then_some(sum / (2.0 * all))
}

impl Level {
    fn value(&self, f: &Features, name: usize) -> Option<f64> {
        let name = &self.names[name];
        let histogram = HISTOGRAMS.iter().position(|(h, family)| {
            name.split_once('.')
                .is_some_and(|(a, b)| a == family.name() && b == *h)
        });
        match histogram {
            Some(k) => distance(k, &f.histograms[k], &self.pools[k]),
            None => f.stats.get(name).copied(),
        }
    }

    /// The level's statistics as their places among the group's; none for one that is missing and
    /// should not be.
    fn places(&self, group: Group, f: &Features) -> Vec<Option<f64>> {
        let rows = &self.rows[&group];
        (0..self.names.len())
            .map(|k| match (&rows[k], self.value(f, k)) {
                (Some((q, _)), Some(v)) => Some(place(v, q, self.floor[k])),
                (Some((_, true)), None) => None,
                _ => Some(0.0),
            })
            .collect()
    }
}

impl Level {
    /// The mean of a block's statistics farthest out, five of the whole's or three of a family's, in
    /// units of their limits; a missing one is half as far again as its limit.
    fn farthest_few(&self, block: usize, places: &[Option<f64>]) -> f64 {
        let few = if block == BLOCKS - 1 { 5 } else { 3 };
        let mut of: Vec<f64> = (self.blocks[block].columns.iter())
            .map(|&k| places[k].map_or(1.5, |z| z.abs() / self.limits[k]))
            .collect();
        of.sort_by(|a, b| b.total_cmp(a));
        of.truncate(few);
        of.iter().sum::<f64>() / of.len().max(1) as f64
    }
}

impl Block {
    /// The parts of the sum of the squares.
    fn parts(&self, places: &[Option<f64>]) -> Vec<f64> {
        let near = |z: f64| z.clamp(-FARTHEST, FARTHEST);
        let of = || self.columns.iter().map(|&k| places[k].map(near));
        let z: Vec<f64> = of().map(Option::unwrap_or_default).collect();
        (of().zip(&self.weights))
            .map(|(place, row)| match place {
                Some(a) => a * row.iter().zip(&z).map(|(w, b)| w * b).sum::<f64>(),
                None => self.missing,
            })
            .collect()
    }

    fn distance(&self, places: &[Option<f64>]) -> f64 {
        self.parts(places).iter().sum::<f64>().max(0.0).sqrt()
    }
}

/// The median of `values` and the way from there to the 95th percentile.
fn usual(mut values: Vec<f64>) -> (f64, f64) {
    values.sort_by(f64::total_cmp);
    let median = quantile(&values, 0.5);
    (median, quantile(&values, 0.95) - median)
}

/// A value's normal score by its group's quantiles.
fn place(v: f64, q: &[f64; 7], floor: f64) -> f64 {
    let scale = ((q[5] - q[1]) / (NORMAL[5] - NORMAL[1])).max(floor);
    let z = if v < q[0] {
        // From the nearest quantile that is not the same.
        NORMAL[q.iter().rposition(|&k| k == q[0]).expect("itself")].min(0.0) + (v - q[0]) / scale
    } else if v > q[6] {
        NORMAL[q.iter().position(|&k| k == q[6]).expect("itself")].max(0.0) + (v - q[6]) / scale
    } else {
        let least = q.iter().position(|&k| k >= v).expect("at most the last");
        let most = q.iter().rposition(|&k| k <= v).expect("at least the first");
        if least <= most {
            // On one quantile, or on several that are the same.
            f64::midpoint(NORMAL[least], NORMAL[most])
        } else {
            let part = (v - q[most]) / (q[least] - q[most]);
            NORMAL[most] + part * (NORMAL[least] - NORMAL[most])
        }
    };
    z.clamp(-FARTHEST_ALONE, FARTHEST_ALONE)
}

/// The inverse of a symmetric positive matrix (Gauss and Jordan).
pub fn inverse(mut a: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = a.len();
    for (i, row) in a.iter_mut().enumerate() {
        row.extend((0..n).map(|k| f64::from(u8::from(k == i))));
    }
    for i in 0..n {
        let best = (i..n).max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs()));
        a.swap(i, best.expect("a row"));
        let pivot = a[i][i];
        a[i].iter_mut().for_each(|v| *v /= pivot);
        let row = a[i].clone();
        for (k, other) in a.iter_mut().enumerate() {
            if k != i && other[i] != 0.0 {
                let f = other[i];
                other.iter_mut().zip(&row).for_each(|(v, r)| *v -= f * r);
            }
        }
    }
    a.into_iter().map(|row| row[n..].to_vec()).collect()
}

impl Reference {
    /// From the originals `maps`, the score's scale from the originals `others`.
    pub fn new(maps: &[Record], others: &[Record]) -> Self {
        let mut out = Self {
            levels: [Level::default(), Level::default()],
            usual: [(0.0, 1.0); 2],
            short: [[(0.0, 1.0); 3]; 2],
        };
        for (z, level) in out.levels.iter_mut().enumerate() {
            let of: Vec<(Group, &Features)> = (maps.iter())
                .filter_map(|r| Some((r.group(), r.levels.get(z)?)))
                .collect();
            level.learn(&of);
            for two in z..2 {
                let places: Vec<_> = (others.iter())
                    .filter(|r| r.levels.len() == two + 1)
                    .map(|r| level.places(r.group(), &r.levels[z]))
                    .collect();
                for b in 0..BLOCKS {
                    let few = usual(places.iter().map(|p| level.farthest_few(b, p)).collect());
                    let block = &mut level.blocks[b];
                    block.usual[two] = usual(places.iter().map(|p| block.distance(p)).collect());
                    block.short[two] = few;
                }
            }
        }
        for two in 0..2 {
            let of = others.iter().filter(|r| r.levels.len() == two + 1);
            let of: Vec<_> = of.collect();
            out.usual[two] = usual(of.iter().map(|r| farthest(&out.blocks(r))).collect());
            for part in 0..3 {
                out.short[two][part] = usual(of.iter().map(|r| out.short(r)[part]).collect());
            }
        }
        out
    }

    /// Each block's distance in ways from the originals' median to their 95th percentile, the mean of
    /// the map's levels.
    fn blocks(&self, map: &Record) -> [f64; BLOCKS] {
        self.by_block(map, |level, b, places, n| {
            let block = &level.blocks[b];
            (block.distance(places), block.usual[n])
        })
    }

    fn by_block(
        &self,
        map: &Record,
        value: impl Fn(&Level, usize, &[Option<f64>], usize) -> (f64, (f64, f64)),
    ) -> [f64; BLOCKS] {
        let mut out = [(0.0, 0.0); BLOCKS];
        for (level, f) in self.levels.iter().zip(&map.levels) {
            let places = level.places(map.group(), f);
            for (b, (sum, of)) in out.iter_mut().enumerate() {
                // The underground has no sea.
                if !level.blocks[b].columns.is_empty() {
                    let (v, (median, way)) = value(level, b, &places, map.levels.len() - 1);
                    *sum += (v - median) / way;
                    *of += 1.0;
                }
            }
        }
        out.map(|(sum, of)| sum / of)
    }

    /// The short form: of the whole, of the farthest family, and the farther of the two, the last not yet
    /// in its own scale.
    fn short(&self, map: &Record) -> [f64; 3] {
        let [families @ .., whole] = self.by_block(map, |level, b, places, n| {
            (level.farthest_few(b, places), level.blocks[b].short[n])
        });
        let families = families.into_iter().fold(f64::NEG_INFINITY, f64::max);
        let [(a, b), (c, d), _] = self.short[map.levels.len() - 1];
        [whole, families, ((whole - a) / b).max((families - c) / d)]
    }

    pub fn score(&self, map: &Record) -> Score {
        let n = map.levels.len();
        let (median, way) = self.usual[n - 1];
        let blocks = self.blocks(map).map(|b| (b - median) / way * ORDINARY);
        let raw = farthest(&blocks);
        let mut parts = Vec::new();
        for ((level, f), prefix) in self.levels.iter().zip(&map.levels).zip(["s", "u"]) {
            let places = level.places(map.group(), f);
            for (b, block) in level.blocks[..BLOCKS - 1].iter().enumerate() {
                let of = self.levels[..n].iter().map(|l| &l.blocks[b]);
                let of = of.filter(|b| !b.columns.is_empty()).count() as f64;
                let scale = ORDINARY / way / block.usual[n - 1].1 / of;
                let of = block.parts(&places);
                let scale = scale / block.distance(&places).max(1e-9);
                for (part, &k) in of.into_iter().zip(&block.columns) {
                    let name = format!("{prefix}.{}", level.names[k]);
                    parts.push((name, part * scale, places[k].unwrap_or(f64::NAN)));
                }
            }
        }
        Score {
            score: raw.clamp(0.0, WORST),
            raw,
            short: (self.short(map)[2] - self.short[n - 1][2].0) / self.short[n - 1][2].1
                * ORDINARY,
            blocks,
            parts,
        }
    }

    /// The statistics' names and, for `group`, their quantiles (the survey's table).
    pub fn table(&self, group: Group) -> String {
        let mut out = String::new();
        for (level, prefix) in self.levels.iter().zip(["s", "u"]) {
            let Some(rows) = level.rows.get(&group) else {
                continue;
            };
            for (name, row) in level.names.iter().zip(rows) {
                if let Some((q, _)) = row {
                    let _ = writeln!(
                        out,
                        "| {prefix}.{name} | {:.3} | {:.3} | {:.3} |",
                        q[1], q[3], q[5]
                    );
                }
            }
        }
        out
    }

    /// The statistics of a level's kind.
    pub fn size(&self, level: usize) -> usize {
        self.levels[level].names.len()
    }

    /// A map's places, level by level, those of a level it has not 0: the critic's input.
    pub fn places(&self, map: &Record) -> Vec<f64> {
        (self.levels.iter().enumerate())
            .flat_map(|(z, level)| match map.levels.get(z) {
                Some(f) => (level.places(map.group(), f).into_iter())
                    .map(Option::unwrap_or_default)
                    .collect(),
                None => vec![0.0; level.names.len()],
            })
            .collect()
    }

    pub fn names(&self) -> Vec<String> {
        (self.levels.iter().zip(["s", "u"]))
            .flat_map(|(level, p)| level.names.iter().map(move |n| format!("{p}.{n}")))
            .collect()
    }
}

impl Level {
    fn learn(&mut self, maps: &[(Group, &Features)]) {
        // The pooled histograms, each map the same weight; the mix by its obstacles.
        for k in 0..HISTOGRAMS.len() {
            let mut pool: BTreeMap<u32, f64> = BTreeMap::new();
            for (_, f) in maps {
                let all: u32 = f.histograms[k].values().sum();
                let each = if k == 3 { 1.0 } else { f64::from(all.max(1)) };
                for (&key, &n) in &f.histograms[k] {
                    *pool.entry(key).or_default() += f64::from(n) / each;
                }
            }
            let mut of: BTreeMap<u32, f64> = BTreeMap::new();
            let land = |key: u32| if k == 3 { key / 256 } else { 0 };
            for (&key, &p) in &pool {
                *of.entry(land(key)).or_default() += p;
            }
            pool.iter_mut().for_each(|(&key, p)| *p /= of[&land(key)]);
            self.pools.push(pool);
        }
        let mut names: Vec<String> = maps
            .iter()
            .flat_map(|m| m.1.stats.keys().cloned())
            .filter(|name| !name.starts_with("aside."))
            .collect();
        names.sort();
        names.dedup();
        names.extend(HISTOGRAMS.map(|(n, family)| format!("{}.{n}", family.name())));
        self.names = names;
        let mut groups: BTreeMap<Group, Vec<&Features>> = BTreeMap::new();
        for (group, f) in maps {
            groups.entry(*group).or_default().push(f);
        }
        let values: BTreeMap<Group, Vec<(Vec<f64>, bool)>> = (groups.into_iter())
            .map(|(group, of)| {
                let column = |k: usize| {
                    let mut v: Vec<f64> = of.iter().filter_map(|f| self.value(f, k)).collect();
                    v.sort_by(f64::total_cmp);
                    let all = 100 * v.len() >= 99 * of.len();
                    if 2 * v.len() > of.len() {
                        (v, all)
                    } else {
                        (Vec::new(), false)
                    }
                };
                (group, (0..self.names.len()).map(column).collect())
            })
            .collect();
        // A statistic that hardly varies within a group is measured by a share of its spread over all.
        let spread = |k: usize| {
            let all: Vec<f64> = values
                .values()
                .flat_map(|v| v[k].0.iter().copied())
                .collect();
            let n = all.len().max(1) as f64;
            let mean = all.iter().sum::<f64>() / n;
            let square = all.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n;
            (0.3 * square.sqrt()).max(1e-6)
        };
        self.floor = (0..self.names.len()).map(spread).collect();
        self.rows = (values.into_iter())
            .map(|(group, columns)| {
                let row = |(v, all): (Vec<f64>, bool)| {
                    (!v.is_empty()).then(|| (QUANTILES.map(|q| quantile(&v, q)), all))
                };
                (group, columns.into_iter().map(row).collect())
            })
            .collect();
        let places: Vec<Vec<f64>> = (maps.iter())
            .map(|(g, f)| {
                let of = self.places(*g, f).into_iter();
                of.map(Option::unwrap_or_default).collect()
            })
            .collect();
        self.limits = (0..self.names.len())
            .map(|k| {
                let mut far: Vec<f64> = places.iter().map(|z| z[k].abs()).collect();
                far.sort_by(f64::total_cmp);
                quantile(&far, 0.99).max(2.0)
            })
            .collect();
        let near = |z: f64| z.clamp(-FARTHEST, FARTHEST);
        let (n, m) = (self.names.len(), places.len() as f64);
        let mut together = vec![vec![0.0; n]; n];
        for z in &places {
            for (a, row) in z.iter().zip(&mut together) {
                for (b, sum) in z.iter().zip(row) {
                    *sum += near(*a) * near(*b) / m;
                }
            }
        }
        let family = |k: usize| {
            let name = self.names[k].split_once('.').expect("a family").0;
            Family::ALL.iter().position(|f| f.name() == name)
        };
        self.blocks = (0..BLOCKS)
            .map(|b| {
                // One that hardly ever varies says nothing.
                let varies = (0..n).filter(|&k| together[k][k] > LEAST_VARIANCE);
                let columns: Vec<usize> = varies
                    .filter(|&k| b == BLOCKS - 1 || family(k) == Some(b))
                    .collect();
                let shrunk =
                    |i: usize, k: usize| together[i][k] * if i == k { 1.0 } else { 1.0 - SHRUNK };
                let matrix = (columns.iter())
                    .map(|&i| columns.iter().map(|&k| shrunk(i, k)).collect())
                    .collect();
                Block {
                    missing: if b == BLOCKS - 1 { 0.0 } else { MISSING },
                    weights: inverse(matrix),
                    columns,
                    ..Block::default()
                }
            })
            .collect();
    }
}

/// The farthest of the blocks.
fn farthest(blocks: &[f64; BLOCKS]) -> f64 {
    blocks.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
