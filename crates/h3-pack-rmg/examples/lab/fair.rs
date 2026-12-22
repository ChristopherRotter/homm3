//! How alike the players of a map are served, by the zones as step 2 draws them: each measure the
//! spread between the players, 1 − least / greatest, 0 for equal ones.

use std::collections::BTreeMap;

use crate::drawn::Drawn;
use crate::model::Problem;

#[derive(Clone, Copy, Default, Debug)]
pub struct Fair {
    /// Of their start zones' land.
    pub land: f64,
    /// Of the land of the start zone and those it is connected with.
    pub around: f64,
    /// Of the way, middle to middle, from the start zone to those it is connected with, the mean.
    pub near: f64,
    /// Of the way to the other players' start zones, the mean (two players have the same).
    pub apart: f64,
    /// That way itself, all pairs' mean, a share of the map's side.
    pub distance: f64,
}

impl Fair {
    /// The four spreads' mean, the one number a search can take.
    pub fn mean(&self) -> f64 {
        (self.land + self.around + self.near + self.apart) / 4.0
    }
}

/// None with fewer than two players' zones.
pub fn fair(p: &Problem, drawn: &Drawn) -> Option<Fair> {
    let players: Vec<usize> = (0..p.zones()).filter(|&k| p.player[k]).collect();
    if players.len() < 2 {
        return None;
    }
    let land = |k: usize| drawn.land[k][0] as f64;
    let middle = |k: usize| {
        let [a, x, y, _] = drawn.land[k].map(|v| v as f64);
        [x / a.max(1.0), y / a.max(1.0)]
    };
    let way = |a: usize, b: usize| {
        let (p, q) = (middle(a), middle(b));
        (p[0] - q[0]).hypot(p[1] - q[1])
    };
    let beside = |k: usize| {
        let mut out: Vec<usize> = (p.links.iter())
            .filter(|l| l.contains(&k))
            .map(|&[a, b]| if a == k { b } else { a })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    };
    let mean = |k: usize, to: &[usize]| {
        let ways = to.iter().filter(|&&o| o != k).map(|&o| way(k, o));
        let n = to.iter().filter(|&&o| o != k).count();
        ways.sum::<f64>() / n.max(1) as f64
    };
    let spread = |of: &dyn Fn(usize) -> f64| {
        let all: Vec<f64> = players.iter().map(|&k| of(k)).collect();
        let most = all.iter().copied().fold(0.0, f64::max);
        1.0 - all.iter().copied().fold(f64::MAX, f64::min) / most.max(1e-9)
    };
    let every: f64 = players.iter().map(|&k| mean(k, &players)).sum();
    Some(Fair {
        land: spread(&land),
        around: spread(&|k| land(k) + beside(k).into_iter().map(land).sum::<f64>()),
        near: spread(&|k| mean(k, &beside(k))),
        apart: spread(&|k| mean(k, &players)),
        distance: every / players.len() as f64 / p.side,
    })
}

/// The measures' means by the motion of the map the case's symmetric layout keeps ("none" where it
/// has none), and by variant.
#[derive(Default)]
pub struct Table(BTreeMap<(String, usize), [f64; 8]>);

impl Table {
    pub fn add(&mut self, motion: &str, variant: usize, cost: f64, refused: bool, f: Option<Fair>) {
        for motion in [motion, "all"] {
            let row = self.0.entry((motion.to_owned(), variant)).or_default();
            if refused {
                row[1] += 1.0;
                continue;
            }
            let f = f.unwrap_or_default();
            let shares = [f.land, f.around, f.near, f.apart, f.distance].map(|v| 100.0 * v);
            let new = [1.0, 0.0, cost].into_iter().chain(shares);
            row.iter_mut().zip(new).for_each(|(sum, v)| *sum += v);
        }
    }

    pub fn print(&self, name: impl Fn(&usize) -> &'static str) {
        println!(
            "\n| the symmetric layout's motion | variant | maps | refused | cost | spread between the players: start zone's land % | with its neighbours' | way to them | way to the players | that way, % of the side |"
        );
        println!("|---|---|{}", "---:|".repeat(8));
        for ((motion, v), row) in &self.0 {
            let means: Vec<String> = (row[2..].iter())
                .map(|s| format!("{:.1}", s / row[0].max(1.0)))
                .collect();
            println!(
                "| {motion} | {} | {} | {} | {} |",
                name(v),
                row[0],
                row[1],
                means.join(" | ")
            );
        }
    }
}
