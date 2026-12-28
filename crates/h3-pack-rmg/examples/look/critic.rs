//! A learned critic: what a classifier trained on one way's maps against the originals tells apart by
//! the same statistics. Where it does much better than the score, the statistics know something the
//! score does not weigh. A linear discriminant, each map judged by one trained on the other templates.

use crate::record::Record;
use crate::score::{Reference, inverse};
use crate::{auc, by_way, load};

pub const FOLDS: usize = 5;
/// The share of the diagonal added to the covariance.
const RIDGE: f64 = 0.3;

fn mean(of: &[&Vec<f64>]) -> Vec<f64> {
    let mut out = vec![0.0; of[0].len()];
    for v in of {
        out.iter_mut()
            .zip(*v)
            .for_each(|(m, x)| *m += x / of.len() as f64);
    }
    out
}

/// The direction that parts `b` from `a`: the inverse of their common covariance times the means' way.
fn direction(a: &[&Vec<f64>], b: &[&Vec<f64>]) -> Vec<f64> {
    let (ma, mb) = (mean(a), mean(b));
    let n = ma.len();
    let mut together = vec![vec![0.0; n]; n];
    for (of, m) in [(a, &ma), (b, &mb)] {
        for v in of {
            for i in 0..n {
                let x = (v[i] - m[i]) / of.len() as f64;
                for (k, sum) in together[i].iter_mut().enumerate() {
                    *sum += x * (v[k] - m[k]) / 2.0;
                }
            }
        }
    }
    for (i, row) in together.iter_mut().enumerate() {
        row[i] = row[i] * (1.0 + RIDGE) + 1e-9;
    }
    let way: Vec<f64> = mb.iter().zip(&ma).map(|(b, a)| b - a).collect();
    (inverse(together).iter())
        .map(|row| row.iter().zip(&way).map(|(w, d)| w * d).sum())
        .collect()
}

/// By fold and by map what a classifier trained on the other folds makes of the maps of `a` and `b`,
/// and its mean weights.
pub fn judged(a: &[(usize, Vec<f64>)], b: &[(usize, Vec<f64>)]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut of_a, mut of_b) = (Vec::new(), Vec::new());
    let mut weight = vec![0.0; a[0].1.len()];
    for fold in 0..FOLDS {
        let pick = |of: &[(usize, Vec<f64>)], this: bool| -> Vec<Vec<f64>> {
            (of.iter().filter(|v| (v.0 == fold) == this))
                .map(|v| v.1.clone())
                .collect()
        };
        let (la, lb) = (pick(a, false), pick(b, false));
        let w = direction(
            &la.iter().collect::<Vec<_>>(),
            &lb.iter().collect::<Vec<_>>(),
        );
        let judge = |v: &Vec<f64>| v.iter().zip(&w).map(|(x, w)| x * w).sum::<f64>();
        of_a.extend(pick(a, true).iter().map(judge));
        of_b.extend(pick(b, true).iter().map(judge));
        (weight.iter_mut().zip(&w)).for_each(|(s, w)| *s += w / FOLDS as f64);
    }
    (of_a, of_b, weight)
}

pub fn fold(map: &Record) -> usize {
    map.case.template % FOLDS
}

pub fn critic(files: &[String]) {
    let [reference, scale, test, maps @ ..] = files else {
        panic!("REFERENCE SCALE TEST MAPS...")
    };
    let reference = Reference::new(&load(reference), &load(scale));
    let places = |maps: &[Record]| -> Vec<(usize, Vec<f64>)> {
        (maps.iter())
            .map(|r| (fold(r), reference.places(r)))
            .collect()
    };
    let raw =
        |maps: &[Record]| -> Vec<f64> { maps.iter().map(|r| reference.score(r).raw).collect() };
    let test = load(test);
    let (originals, base) = (places(&test), raw(&test));
    let names = reference.names();
    println!("| maps made | maps | the score's AUC | the critic's | what it looks at most |");
    println!("|---|---:|---:|---:|---|");
    for (way, maps) in maps.iter().flat_map(|f| by_way(load(f))) {
        let (a, b, weight) = judged(&originals, &places(&maps));
        let mut order: Vec<usize> = (0..names.len()).collect();
        order.sort_by(|&i, &k| weight[k].abs().total_cmp(&weight[i].abs()));
        let most: Vec<String> = (order.iter().take(4))
            .map(|&k| format!("{} {:+.1}", names[k], weight[k]))
            .collect();
        println!(
            "| {way} | {} | {:.3} | {:.3} | {} |",
            maps.len(),
            auc(&base, &raw(&maps)),
            auc(&a, &b),
            most.join(", ")
        );
    }
}
