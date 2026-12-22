//! The distance: a map's statistics against the originals' of the same size, levels and water, as one
//! score, 0 an ordinary original, with each statistic's part in it.
//!
//! A statistic becomes its place among the originals' (its normal score by seven quantiles, the
//! original's bell curve gone on beyond them), the places are weighed against each other by how the
//! originals' go together (the inverse of their correlations): two statistics that always move together
//! and now do not are as telling as one far out. The sum of the squares, per level, less what an
//! ordinary original has, over the way from there to the 95th percentile, times 1 000.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::record::Record;
use crate::stats::{Features, HISTOGRAMS};

/// The quantiles kept per group, level and statistic, and a normal variable's own.
const QUANTILES: [f64; 7] = [0.025, 0.1, 0.25, 0.5, 0.75, 0.9, 0.975];
const NORMAL: [f64; 7] = [-1.96, -1.2816, -0.6745, 0.0, 0.6745, 1.2816, 1.96];
/// The farthest a statistic counts, in standard deviations.
const FARTHEST: f64 = 6.0;
/// How far the correlations are drawn towards none: the matrix is of a sample.
const SHRUNK: f64 = 0.2;
/// The score of the originals' 95th percentile, and the greatest.
pub const ORDINARY: f64 = 1000.0;
pub const WORST: f64 = 10_000.0;

type Group = [usize; 3];

/// Per statistic its quantiles; none where most of the group has none.
type Rows = Vec<Option<[f64; 7]>>;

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
    /// The inverse of the correlations.
    weights: Vec<Vec<f64>>,
    /// By the map's levels less 1 the originals' median sum and its way to the 95th percentile.
    usual: [(f64, f64); 2],
}

pub struct Reference {
    levels: [Level; 2],
}

/// A map's score and what it is made of.
pub struct Score {
    /// 0 to 10 000.
    #[allow(dead_code)] // Read once the optimisers take it.
    pub score: f64,
    /// Before the cuts at 0 and 10 000: for ranks.
    pub raw: f64,
    /// Per statistic (`s.` the surface's, `u.` the underground's) its part of the score and its
    /// place in standard deviations.
    pub parts: Vec<(String, f64, f64)>,
}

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

    /// The level's statistics as their places among the group's.
    fn places(&self, group: Group, f: &Features) -> Vec<f64> {
        let rows = &self.rows[&group];
        (0..self.names.len())
            .map(|k| match (&rows[k], self.value(f, k)) {
                (Some(q), Some(v)) => place(v, q, self.floor[k]),
                _ => 0.0,
            })
            .collect()
    }

    /// The parts of the sum of the squares.
    fn parts(&self, places: &[f64]) -> Vec<f64> {
        (places.iter().zip(&self.weights))
            .map(|(z, row)| z * row.iter().zip(places).map(|(w, y)| w * y).sum::<f64>())
            .collect()
    }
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
    z.clamp(-FARTHEST, FARTHEST)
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
        };
        for (z, level) in out.levels.iter_mut().enumerate() {
            let of = |maps: &[Record]| -> Vec<(Group, usize, Features)> {
                (maps.iter())
                    .filter_map(|r| Some((r.group(), r.levels.len() - 1, r.levels.get(z)?.clone())))
                    .collect()
            };
            let (maps, others) = (of(maps), of(others));
            level.learn(&maps);
            for two in z..2 {
                let mut sums: Vec<f64> = (others.iter())
                    .filter(|o| o.1 == two)
                    .map(|o| level.parts(&level.places(o.0, &o.2)).iter().sum())
                    .collect();
                sums.sort_by(f64::total_cmp);
                let median = quantile(&sums, 0.5);
                level.usual[two] = (median, quantile(&sums, 0.95) - median);
            }
        }
        out
    }

    pub fn score(&self, map: &Record) -> Score {
        let n = map.levels.len();
        let (mut raw, mut parts) = (0.0, Vec::new());
        for ((level, f), prefix) in self.levels.iter().zip(&map.levels).zip(["s", "u"]) {
            let places = level.places(map.group(), f);
            let (median, way) = level.usual[n - 1];
            let scale = ORDINARY / way / n as f64;
            let of = level.parts(&places);
            raw += (of.iter().sum::<f64>() - median) * scale;
            for ((name, part), z) in level.names.iter().zip(of).zip(places) {
                parts.push((format!("{prefix}.{name}"), part * scale, z));
            }
        }
        Score {
            score: raw.clamp(0.0, WORST),
            raw,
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
                if let Some(q) = row {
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
                Some(f) => level.places(map.group(), f),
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
    fn learn(&mut self, maps: &[(Group, usize, Features)]) {
        // The pooled histograms, each map the same weight; the mix by its obstacles.
        for k in 0..HISTOGRAMS.len() {
            let mut pool: BTreeMap<u32, f64> = BTreeMap::new();
            for (_, _, f) in maps {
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
            .flat_map(|m| m.2.stats.keys().cloned())
            .collect();
        names.sort();
        names.dedup();
        names.extend(HISTOGRAMS.map(|(n, family)| format!("{}.{n}", family.name())));
        self.names = names;
        let mut groups: BTreeMap<Group, Vec<&Features>> = BTreeMap::new();
        for (group, _, f) in maps {
            groups.entry(*group).or_default().push(f);
        }
        let values: BTreeMap<Group, Vec<Vec<f64>>> = (groups.into_iter())
            .map(|(group, of)| {
                let column = |k: usize| {
                    let mut v: Vec<f64> = of.iter().filter_map(|f| self.value(f, k)).collect();
                    v.sort_by(f64::total_cmp);
                    if 2 * v.len() > of.len() {
                        v
                    } else {
                        Vec::new()
                    }
                };
                (group, (0..self.names.len()).map(column).collect())
            })
            .collect();
        // A statistic that hardly varies within a group is measured by a share of its spread over all.
        let spread = |k: usize| {
            let all: Vec<f64> = values.values().flat_map(|v| v[k].iter().copied()).collect();
            let n = all.len().max(1) as f64;
            let mean = all.iter().sum::<f64>() / n;
            let square = all.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n;
            (0.3 * square.sqrt()).max(1e-6)
        };
        self.floor = (0..self.names.len()).map(spread).collect();
        self.rows = (values.into_iter())
            .map(|(group, columns)| {
                let row = |v: Vec<f64>| (!v.is_empty()).then(|| QUANTILES.map(|q| quantile(&v, q)));
                (group, columns.into_iter().map(row).collect())
            })
            .collect();
        let places: Vec<Vec<f64>> = maps.iter().map(|(g, _, f)| self.places(*g, f)).collect();
        let (n, m) = (self.names.len(), places.len() as f64);
        let mut together = vec![vec![0.0; n]; n];
        for z in &places {
            for (a, row) in z.iter().zip(&mut together) {
                for (b, sum) in z.iter().zip(row) {
                    *sum += a * b / m;
                }
            }
        }
        for (i, row) in together.iter_mut().enumerate() {
            for (k, v) in row.iter_mut().enumerate() {
                if i == k {
                    // A statistic that never varies stays out of the others' way.
                    *v = v.max(0.05);
                } else {
                    *v *= 1.0 - SHRUNK;
                }
            }
        }
        self.weights = inverse(together);
    }
}
