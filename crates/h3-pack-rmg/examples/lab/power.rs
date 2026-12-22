//! A weighted diagram (a power diagram): each site a weight that moves its borders, so a level's
//! cells take the areas asked for whatever the sites' places. The weights by a damped Newton step on
//! the cells' areas: an area grows with its site's weight by its borders' lengths over twice the
//! sites' distances.

use crate::model::Point;

/// A site's cell: its area and its borders, by the site across and their length.
#[derive(Clone, Default)]
pub struct Cell {
    pub area: f64,
    pub borders: Vec<(usize, f64)>,
}

const EDGE: usize = usize::MAX;

/// The cells of `sites` on a square of `side`.
pub fn cells(side: f64, sites: &[Point], weights: &[f64], pairs: &mut u64) -> Vec<Cell> {
    let mut polygon: Vec<(Point, usize)> = Vec::new();
    let mut cut: Vec<(Point, usize)> = Vec::new();
    let mut out = Vec::with_capacity(sites.len());
    for (i, p) in sites.iter().enumerate() {
        *pairs += sites.len() as u64;
        polygon.clear();
        polygon.extend([[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]].map(|v| (v, EDGE)));
        for (j, q) in sites.iter().enumerate() {
            if i == j || polygon.is_empty() {
                continue;
            }
            let lift = |s: &Point, w: f64| s[0] * s[0] + s[1] * s[1] - w;
            let limit = (lift(q, weights[j]) - lift(p, weights[i])) / 2.0;
            let beyond = |v: Point| v[0] * (q[0] - p[0]) + v[1] * (q[1] - p[1]) - limit;
            cut.clear();
            for k in 0..polygon.len() {
                let (a, across) = polygon[k];
                let (b, _) = polygon[(k + 1) % polygon.len()];
                let (fa, fb) = (beyond(a), beyond(b));
                let t = fa / (fa - fb);
                let between = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
                if fa <= 0.0 {
                    cut.push((a, across));
                    if fb > 0.0 {
                        cut.push((between, j));
                    }
                } else if fb <= 0.0 {
                    cut.push((between, across));
                }
            }
            std::mem::swap(&mut polygon, &mut cut);
        }
        let mut cell = Cell::default();
        for k in 0..polygon.len() {
            let (a, across) = polygon[k];
            let (b, _) = polygon[(k + 1) % polygon.len()];
            cell.area += (a[0] * b[1] - b[0] * a[1]) / 2.0;
            let length = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
            if across != EDGE && length > 1e-6 {
                cell.borders.push((across, length));
            }
        }
        out.push(cell);
    }
    out
}

/// The weights that give each site its `target`, from `weights`, in at most `rounds` Newton steps.
/// The targets sum to the square's area. Sites off the square keep their weight when their cell
/// is empty.
pub fn solve(
    side: f64,
    sites: &[Point],
    target: &[f64],
    weights: &mut Vec<f64>,
    rounds: usize,
    pairs: &mut u64,
) {
    let n = sites.len();
    let mut now = cells(side, sites, weights, pairs);
    // Half of the least area met or asked for: no cell may fall under it.
    let live = |c: &[Cell]| -> Vec<bool> { c.iter().map(|c| c.area > 0.0).collect() };
    let alive = live(&now);
    let floor = |k: usize| 0.5 * now[k].area.min(target[k]);
    let floors: Vec<f64> = (0..n).map(floor).collect();
    let off = |c: &[Cell]| -> f64 {
        (0..n)
            .filter(|&k| alive[k])
            .map(|k| (c[k].area - target[k]).abs())
            .fold(0.0, f64::max)
    };
    for _ in 0..rounds {
        let worst = off(&now);
        if worst < 0.5 {
            return;
        }
        // The Laplacian's system by Gauss–Seidel.
        let mut step = vec![0.0; n];
        let far = |a: usize, b: usize| {
            ((sites[a][0] - sites[b][0]).powi(2) + (sites[a][1] - sites[b][1]).powi(2)).sqrt()
        };
        for _ in 0..100 {
            let mut change: f64 = 0.0;
            for k in (0..n).filter(|&k| alive[k]) {
                let (mut sum, mut of) = (target[k] - now[k].area, 0.0);
                for &(b, length) in &now[k].borders {
                    let c = length / (2.0 * far(k, b));
                    sum += c * step[b];
                    of += c;
                }
                if of > 0.0 {
                    let new = sum / of;
                    change = change.max((new - step[k]).abs());
                    step[k] = new;
                }
            }
            if change < 1e-3 {
                break;
            }
        }
        let mut part = 1.0;
        loop {
            let next: Vec<f64> = (weights.iter().zip(&step))
                .map(|(w, s)| w + part * s)
                .collect();
            let then = cells(side, sites, &next, pairs);
            let holds = (0..n).all(|k| !alive[k] || then[k].area >= floors[k].min(now[k].area));
            if holds && off(&then) <= (1.0 - part / 4.0) * worst {
                (*weights, now) = (next, then);
                break;
            }
            part /= 2.0;
            if part < 0.01 {
                return;
            }
        }
    }
}
