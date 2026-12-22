//! The finished maps judged by phase 2's two measures at once (`--judge REFERENCE,SCALE`): how far a
//! map is from the original's look (the example `look`, its files of originals) and how fair it is to
//! the players ([`BalanceMeasure`]), beside its layout's cost. Two tools on two samples cannot show
//! whether one measure's gain is the other's loss; here both see the same map, and each variant's map
//! stands beside the first variant's of the same case.

use h3_rmg::{BalanceMeasure, BalanceObjective, Fairness, GeneratedMap};

use crate::canvas::Canvas;
use crate::cases::{Case, WATERS};
use crate::record::{self, Record};
use crate::score::{BLOCKS, ORDINARY, Reference, WORST};
use crate::stats::{self, Family};

const AIMS: usize = BalanceObjective::ALL.len();

/// What makes a case's map: its template, settings, players and seed.
type Key = (usize, [usize; 3], (u8, u8), u32);

/// What the finished maps are judged by.
pub struct Judge {
    look: Reference,
    /// The reference's originals: a case among them would be compared with itself.
    known: Vec<Key>,
    fairness: Fairness,
}

fn key(case: &Case) -> Key {
    let settings = [case.size, case.levels, case.water];
    (case.template, settings, case.players, case.seed)
}

/// A finished map's judgement.
#[derive(Clone, Copy)]
pub struct Judged {
    /// The look's score, 0 the originals' median, [`ORDINARY`] their 95th percentile; under 0 kept,
    /// over [`WORST`] cut. Then its families' and the whole's.
    pub look: f64,
    pub blocks: [f64; BLOCKS],
    /// The balance's total and its objectives, in per cent.
    pub balance: f64,
    pub aims: [f64; AIMS],
}

impl Judge {
    /// From two files of `look measure`, `REFERENCE,SCALE`.
    pub fn new(files: &str) -> Option<Self> {
        let (maps, scale) = files.split_once(',')?;
        let [maps, scale] = [maps, scale].map(|path| record::load(path).ok());
        let maps = maps?;
        let known = maps.iter().map(|r| key(&r.case)).collect();
        Some(Self {
            look: Reference::new(&maps, &scale?),
            known,
            fairness: Fairness::default(),
        })
    }

    /// How many of the `cases` have their original's map in the reference.
    pub fn known<'a>(&self, cases: impl Iterator<Item = &'a Case>) -> usize {
        cases.filter(|c| self.known.contains(&key(c))).count()
    }

    pub fn judge(&self, case: &Case, map: &GeneratedMap) -> Judged {
        let canvas = Canvas::generated(map);
        let levels = (0..canvas.levels).map(|z| stats::features(&canvas, z));
        let score = self.look.score(&Record {
            way: String::new(),
            case: *case,
            levels: levels.collect(),
        });
        let measure = BalanceMeasure::new(map, &self.fairness);
        let percent = |score: u32| f64::from(score) / 100.0;
        Judged {
            look: score.raw.min(WORST),
            blocks: score.blocks,
            balance: percent(measure.total(&self.fairness.weights)),
            aims: measure.scores.map(percent),
        }
    }
}

/// A judged map of the table: its layout's cost, its judgement.
type Map = (f64, Judged);

fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len().max(1) as f64
}

/// The mean and its standard error.
pub fn sure(of: &[f64]) -> String {
    let (m, n) = (mean(of), of.len() as f64);
    let squares: f64 = of.iter().map(|v| (v - m).powi(2)).sum();
    format!("{m:+.1} ± {:.1}", (squares / (n - 1.0).max(1.0) / n).sqrt())
}

/// Spearman's rank correlation, equal values at their mean rank.
fn together(a: &[f64], b: &[f64]) -> f64 {
    let ranks = |of: &[f64]| -> Vec<f64> {
        let count = |by: &dyn Fn(&f64) -> bool| of.iter().filter(|w| by(w)).count() as f64;
        let rank = |v: &f64| count(&|w| w < v) + count(&|w| w == v) / 2.0;
        let ranks: Vec<f64> = of.iter().map(rank).collect();
        let middle = mean(&ranks);
        ranks.iter().map(|r| r - middle).collect()
    };
    let (a, b) = (ranks(a), ranks(b));
    let sum = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    sum(&a, &b) / (sum(&a, &a) * sum(&b, &b)).sqrt().max(1e-9)
}

/// Per case, with its water, each variant's map, if it was finished.
#[derive(Default)]
pub struct Table(Vec<(usize, Vec<Option<Map>>)>);

impl Table {
    pub fn add(&mut self, case: &Case, maps: Vec<Option<Map>>) {
        self.0.push((case.water, maps));
    }

    /// The cases every variant finished, all of them and by water.
    fn groups(&self) -> Vec<(&'static str, Vec<Vec<Map>>)> {
        let of = |water: Option<usize>| -> Vec<Vec<Map>> {
            (self.0.iter())
                .filter(|(w, _)| water.is_none_or(|water| water == *w))
                .filter_map(|(_, maps)| maps.iter().copied().collect())
                .collect()
        };
        let waters = (WATERS.iter().enumerate()).map(|(w, (_, name))| (*name, of(Some(w))));
        let all = std::iter::once(("all", of(None))).chain(waters);
        all.filter(|(_, rows)| !rows.is_empty()).collect()
    }

    pub fn print(&self, names: &[&str]) {
        let groups = self.groups();
        let aims = BalanceObjective::ALL
            .map(BalanceObjective::name)
            .join(" | ");
        println!(
            "\n| water | variant | maps | cost | look: median | 90 % | above {ORDINARY} | balance | {aims} |"
        );
        println!("|---|---|{}", "---:|".repeat(6 + AIMS));
        for (water, rows) in &groups {
            for (v, name) in names.iter().enumerate() {
                let of = |value: &dyn Fn(&Map) -> f64| -> Vec<f64> {
                    rows.iter().map(|maps| value(&maps[v])).collect()
                };
                let mut looks = of(&|m| m.1.look);
                looks.sort_by(f64::total_cmp);
                let at = |q: f64| looks[((looks.len() - 1) as f64 * q) as usize].max(0.0);
                let above = mean(&of(&|m| f64::from(u8::from(m.1.look > ORDINARY))));
                let aims: [String; AIMS] =
                    std::array::from_fn(|k| format!("{:.0}", mean(&of(&|m| m.1.aims[k]))));
                println!(
                    "| {water} | {name} | {} | {:.1} | {:.0} | {:.0} | {:.0} % | {:.1} | {} |",
                    rows.len(),
                    mean(&of(&|m| m.0)),
                    at(0.5),
                    at(0.9),
                    100.0 * above,
                    mean(&of(&|m| m.1.balance)),
                    aims.join(" | ")
                );
            }
        }
        let families = Family::ALL.map(Family::name).join(" | ");
        println!(
            "\n| the look, maps above {ORDINARY} by | variant | {families} | all together |\n|---|---|{}",
            "---:|".repeat(BLOCKS)
        );
        for (water, rows) in &groups {
            for (v, name) in names.iter().enumerate() {
                let above: [String; BLOCKS] = std::array::from_fn(|k| {
                    let above =
                        |maps: &Vec<Map>| f64::from(u8::from(maps[v].1.blocks[k] > ORDINARY));
                    let above: Vec<f64> = rows.iter().map(above).collect();
                    format!("{:.0} %", 100.0 * mean(&above))
                });
                println!("| {water} | {name} | {} |", above.join(" | "));
            }
        }
        // Map by map against the first variant's: a rank correlation under 0 is a gain of the one that
        // goes with a loss of the other.
        println!(
            "\n| water | less {} | maps | cost | look | balance | go together: cost, look | cost, balance | look, balance |",
            names[0]
        );
        println!("|---|---|{}", "---:|".repeat(7));
        for (water, rows) in &groups {
            for (v, name) in names.iter().enumerate().skip(1) {
                let less = |value: &dyn Fn(&Map) -> f64| -> Vec<f64> {
                    (rows.iter().map(|maps| value(&maps[v]) - value(&maps[0]))).collect()
                };
                let [cost, look, balance] =
                    [less(&|m| m.0), less(&|m| m.1.look), less(&|m| m.1.balance)];
                println!(
                    "| {water} | {name} | {} | {} | {} | {} | {:+.2} | {:+.2} | {:+.2} |",
                    rows.len(),
                    sure(&cost),
                    sure(&look),
                    sure(&balance),
                    together(&cost, &look),
                    together(&cost, &balance),
                    together(&look, &balance)
                );
            }
        }
    }
}
