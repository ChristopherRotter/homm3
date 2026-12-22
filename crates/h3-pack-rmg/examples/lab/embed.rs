//! A start for the search: the template's graph laid out by an annealing over an energy of the
//! zones' discs alone, no cell cut. Every template's graph is planar, so each can stand on the map
//! with every connection's zones beside each other; what keeps the forces of [`crate::input`]
//! from it are connections that cross, which this energy counts. It needs products and
//! comparisons only: no root, no logarithm.

use crate::model::{Layout, Point, Problem, Rng};
use crate::symmetry::Symmetry;

/// What a step costs, in site pairs: a zone looked at, a pair of connections looked at.
const ZONE_PAIRS: f64 = 0.5;
const CROSS_PAIRS: f64 = 0.4;

struct Embed<'a> {
    p: &'a Problem,
    links: Vec<[usize; 2]>,
    /// Per zone its connections.
    of: Vec<Vec<usize>>,
    /// Per zone its part of the demand for land.
    part: Vec<f64>,
}

fn squared(a: Point, b: Point) -> f64 {
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dy * dy
}

/// On which side of the line from a to b c stands.
fn side(a: Point, b: Point, c: Point) -> bool {
    (b[0] - a[0]) * (c[1] - a[1]) > (b[1] - a[1]) * (c[0] - a[0])
}

impl Embed<'_> {
    /// The energy's part that hangs on the zones of `moved`.
    fn at(&self, l: &Layout, moved: &[usize]) -> f64 {
        let p = self.p;
        let o = p.tuning.search;
        let mut sum = 0.0;
        for (i, &z) in moved.iter().enumerate() {
            // A pair of two moved zones counts at its first.
            let before = &moved[..i];
            for k in 0..p.zones() {
                if k == z || l.level[k] != l.level[z] || before.contains(&k) {
                    continue;
                }
                // Two discs into each other: from 0 touching to 1 one on the other.
                let r = o.shrink * (p.radius[k] + p.radius[z]);
                let deep = 1.0 - squared(l.at[k], l.at[z]) / (r * r);
                if deep > 0.0 {
                    sum += deep * deep;
                }
            }
            // A disc over the map's edge.
            let r = o.edge * p.radius[z];
            for v in l.at[z] {
                let over = 1.0 - v.min(p.side - v) / r;
                if over > 0.0 {
                    sum += over * over;
                }
            }
            for &i in &self.of[z] {
                let link = self.links[i];
                if before.iter().any(|b| link.contains(b)) {
                    continue;
                }
                sum += self.pull(l, link) + self.crossings(l, i, moved);
            }
        }
        sum
    }

    /// Two connected zones apart: from 0 where their discs touch (or, on two levels, overlap well).
    fn pull(&self, l: &Layout, [a, b]: [usize; 2]) -> f64 {
        let o = self.p.tuning.search;
        let near = if l.level[a] == l.level[b] {
            o.touch
        } else {
            o.over
        };
        let r = near * (self.p.radius[a] + self.p.radius[b]);
        o.pull * (squared(l.at[a], l.at[b]) / (r * r) - 1.0).max(0.0)
    }

    /// The connections of its level that cross the connection i; a pair of two connections that
    /// both hang on moved zones counts half each time.
    fn crossings(&self, l: &Layout, i: usize, moved: &[usize]) -> f64 {
        let [a, b] = self.links[i];
        if l.level[a] != l.level[b] {
            return 0.0;
        }
        let (p, q) = (l.at[a], l.at[b]);
        let mut n = 0.0;
        for (k, &[c, d]) in self.links.iter().enumerate() {
            if k == i || c == a || c == b || d == a || d == b {
                continue;
            }
            if l.level[c] != l.level[a] || l.level[d] != l.level[a] {
                continue;
            }
            let (r, s) = (l.at[c], l.at[d]);
            if side(p, q, r) != side(p, q, s) && side(r, s, p) != side(r, s, q) {
                let both = moved.contains(&c) || moved.contains(&d);
                n += if both { 0.5 } else { 1.0 };
            }
        }
        self.p.tuning.search.cross * n
    }

    /// The levels' balance, `demand` level 1's part.
    fn balance(&self, demand: f64) -> f64 {
        if self.p.levels < 2 {
            return 0.0;
        }
        let off = 2.0 * demand - 1.0;
        self.p.tuning.search.balance * off * off
    }
}

/// `work` site pairs' worth of moves from random positions: the last layout, cold.
/// With a symmetry a zone moves with its images.
pub fn embed(p: &Problem, work: f64, symmetry: Option<&Symmetry>, rng: &mut Rng) -> Layout {
    let n = p.zones();
    let mut links = p.links.clone();
    links.iter_mut().for_each(|l| l.sort_unstable());
    links.sort_unstable();
    links.dedup();
    let mut of = vec![Vec::new(); n];
    for (i, &[a, b]) in links.iter().enumerate() {
        of[a].push(i);
        of[b].push(i);
    }
    let all: f64 = p.share.iter().sum();
    let e = Embed {
        part: p.share.iter().map(|s| s / all).collect(),
        p,
        links,
        of,
    };
    let o = p.tuning.search;
    let mut l = match symmetry {
        Some(s) => s.random(p, rng),
        None => Layout::random(p, rng),
    };
    let orbits: Vec<Vec<usize>> = (0..n)
        .map(|k| symmetry.map_or(vec![k], |s| s.orbit(k)))
        .collect();
    let mut moved: Vec<usize> = Vec::new();
    let mut was: Vec<(Point, usize)> = Vec::new();
    let under =
        |l: &Layout| -> f64 { (0..n).filter(|&k| l.level[k] == 1).map(|k| e.part[k]).sum() };
    let mut demand = under(&l);
    let mut spent = 0.0;
    while spent < work {
        let left = 1.0 - spent / work;
        let t = o.cool * (o.heat / o.cool).powf(left);
        let a = rng.below(n);
        let draw = rng.unit();
        let mut b = a;
        let mut next = l.at[a];
        let (mut flip, mut swap) = (false, false);
        if draw < 0.15 && n > 1 {
            b = (a + 1 + rng.below(n - 1)) % n;
            swap = (l.level[a] == l.level[b] || p.anywhere[a] && p.anywhere[b])
                && !orbits[a].contains(&b);
            if !swap {
                spent += 1.0;
                continue;
            }
        } else if draw < 0.3 && p.anywhere[a] {
            flip = true;
        } else if draw < 0.45 && !e.of[a].is_empty() {
            // Beside a zone it is connected with.
            let link = e.links[e.of[a][rng.below(e.of[a].len())]];
            let other = if link[0] == a { link[1] } else { link[0] };
            let r = p.radius[a] + p.radius[other];
            next = l.at[other].map(|v| v + (2.0 * rng.unit() - 1.0) * r);
        } else {
            let step = p.side * (0.03 + 0.4 * left * left);
            next = next.map(|v| v + (rng.unit() + rng.unit() - 1.0) * step);
        }
        moved.clone_from(&orbits[a]);
        if swap {
            moved.extend(&orbits[b]);
        }
        // Of two levels half of the zones and connections are passed over.
        let looked = if p.levels > 1 { 0.6 } else { 1.0 };
        let degree: usize = moved.iter().map(|&k| e.of[k].len()).sum();
        spent += ((moved.len() * n) as f64 * ZONE_PAIRS
            + (degree * e.links.len()) as f64 * CROSS_PAIRS)
            * 2.0
            * looked
            + 4.0;
        let before = e.at(&l, &moved) + e.balance(demand);
        was.clear();
        was.extend(moved.iter().map(|&k| (l.at[k], l.level[k])));
        let levels = swap && l.level[a] != l.level[b] || flip;
        if swap {
            l.at.swap(a, b);
            l.level.swap(a, b);
        } else {
            l.at[a] = next.map(|v| v.clamp(3.0, p.side - 4.0));
            if flip {
                l.level[a] = 1 - l.level[a];
            }
        }
        if let Some(s) = symmetry {
            s.settle(p, &mut l, a);
            if swap {
                s.settle(p, &mut l, b);
            }
        }
        let back = |l: &mut Layout| {
            for (&k, &(at, level)) in moved.iter().zip(&was) {
                (l.at[k], l.level[k]) = (at, level);
            }
        };
        if levels && symmetry.is_some() && !Symmetry::allows(p, &l) {
            back(&mut l);
            continue;
        }
        let now = if levels { under(&l) } else { demand };
        let rise = e.at(&l, &moved) + e.balance(now) - before;
        if rise <= 0.0 || rng.unit() < (-rise / t).exp() {
            demand = now;
        } else {
            back(&mut l);
        }
    }
    l
}
