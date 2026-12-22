//! Counts on a square grid of cells: distances, squares, components, a skeleton, outlines.

/// A square level's side; a cell is its index by row and column.
#[derive(Clone, Copy)]
pub struct Grid(pub i32);

/// The eight around a cell, in turn.
const RING: [[i32; 2]; 8] = [
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
];

impl Grid {
    pub fn at(self, x: i32, y: i32) -> Option<usize> {
        let on = |v: i32| (0..self.0).contains(&v);
        (on(x) && on(y)).then(|| (y * self.0 + x) as usize)
    }

    pub fn step(self, i: usize, [dx, dy]: [i32; 2]) -> Option<usize> {
        let i = i as i32;
        self.at(i % self.0 + dx, i / self.0 + dy)
    }

    /// The cells around `i` in turn, those off the grid none.
    pub fn ring(self, i: usize) -> [Option<usize>; 8] {
        RING.map(|d| self.step(i, d))
    }

    /// The cells beside `i`.
    pub fn around4(self, i: usize) -> impl Iterator<Item = usize> {
        (0..4).filter_map(move |k| self.step(i, RING[2 * k]))
    }

    fn cells(self) -> usize {
        (self.0 * self.0) as usize
    }
}

/// Per cell the king's moves to the nearest cell `of` (`i32::MAX` without one).
pub fn distances(grid: Grid, of: impl Fn(usize) -> bool) -> Vec<i32> {
    let mut far = vec![i32::MAX; grid.cells()];
    let mut now: Vec<usize> = (0..far.len()).filter(|&i| of(i)).collect();
    for &i in &now {
        far[i] = 0;
    }
    let mut d = 0;
    while !now.is_empty() {
        d += 1;
        let mut next = Vec::new();
        for i in now {
            for k in grid.ring(i).into_iter().flatten() {
                if far[k] == i32::MAX {
                    far[k] = d;
                    next.push(k);
                }
            }
        }
        now = next;
    }
    far
}

/// Per cell of `mask` the side of the largest square of its cells that holds it (0 outside).
pub fn largest_squares(grid: Grid, mask: &[bool]) -> Vec<i32> {
    // The largest square whose lower right corner the cell is.
    let mut corner = vec![0; mask.len()];
    for i in (0..mask.len()).filter(|&i| mask[i]) {
        let at = |d| grid.step(i, d).map_or(0, |k| corner[k]);
        corner[i] = 1 + at([-1, 0]).min(at([0, -1])).min(at([-1, -1]));
    }
    let mut out = corner.clone();
    for i in (0..mask.len()).filter(|&i| corner[i] > 1) {
        let n = corner[i];
        // A larger square down and right holds this one whole.
        if grid.step(i, [1, 1]).is_some_and(|k| corner[k] > n) {
            continue;
        }
        for (dx, dy) in (0..n).flat_map(|dy| (0..n).map(move |dx| (dx, dy))) {
            let k = grid.step(i, [-dx, -dy]).expect("inside the square");
            out[k] = out[k].max(n);
        }
    }
    out
}

/// The parts of the cells `of` that touch by a side or a corner: per cell its part, per part its cells.
pub fn components(grid: Grid, of: impl Fn(usize) -> bool) -> (Vec<Option<usize>>, Vec<usize>) {
    let mut labels = vec![None; grid.cells()];
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for first in 0..labels.len() {
        if labels[first].is_some() || !of(first) {
            continue;
        }
        let label = sizes.len();
        sizes.push(0);
        labels[first] = Some(label);
        stack.push(first);
        while let Some(i) = stack.pop() {
            sizes[label] += 1;
            for k in grid.ring(i).into_iter().flatten() {
                if labels[k].is_none() && of(k) {
                    labels[k] = Some(label);
                    stack.push(k);
                }
            }
        }
    }
    (labels, sizes)
}

/// The mask thinned to lines a cell wide (Zhang and Suen's two passes).
pub fn thinned(grid: Grid, mask: &[bool]) -> Vec<bool> {
    let mut out = mask.to_vec();
    loop {
        let mut gone = false;
        for pass in 0..2 {
            let go: Vec<usize> = (0..out.len())
                .filter(|&i| out[i])
                .filter(|&i| {
                    let r = grid.ring(i).map(|k| k.is_some_and(|k| out[k]));
                    let near = r.iter().filter(|&&b| b).count();
                    let arms = (0..8).filter(|&k| !r[k] && r[(k + 1) % 8]).count();
                    let clear = if pass == 0 {
                        !(r[0] && r[2] && r[4]) && !(r[2] && r[4] && r[6])
                    } else {
                        !(r[0] && r[2] && r[6]) && !(r[0] && r[4] && r[6])
                    };
                    (2..=6).contains(&near) && arms == 1 && clear
                })
                .collect();
            gone |= !go.is_empty();
            for i in go {
                out[i] = false;
            }
        }
        if !gone {
            return out;
        }
    }
}

/// The outlines between cells of different labels, as chains of the cells' corners: cut where three
/// labels meet; a cell without a label has none.
pub fn chains(grid: Grid, label: impl Fn(usize) -> Option<i32>) -> Vec<Vec<[i32; 2]>> {
    let n = grid.0;
    let of = |x: i32, y: i32| grid.at(x, y).and_then(&label);
    let differ = |a: Option<i32>, b: Option<i32>| matches!((a, b), (Some(a), Some(b)) if a != b);
    // Per corner (x, y), the cell (x, y)'s upper left: whether the outline goes on east or south.
    let at = |x: i32, y: i32| (y * (n + 1) + x) as usize;
    let mut east = vec![false; ((n + 1) * (n + 1)) as usize];
    let mut south = east.clone();
    for y in 0..=n {
        for x in 0..=n {
            east[at(x, y)] = differ(of(x, y - 1), of(x, y));
            south[at(x, y)] = differ(of(x - 1, y), of(x, y));
        }
    }
    let ways = |[x, y]: [i32; 2]| -> Vec<[i32; 2]> {
        let mut out = Vec::new();
        if east[at(x, y)] {
            out.push([x + 1, y]);
        }
        if south[at(x, y)] {
            out.push([x, y + 1]);
        }
        if x > 0 && east[at(x - 1, y)] {
            out.push([x - 1, y]);
        }
        if y > 0 && south[at(x, y - 1)] {
            out.push([x, y - 1]);
        }
        out
    };
    let mut seen = vec![[false; 2]; east.len()];
    let mut out = Vec::new();
    // An edge by its upper left corner and whether it goes south.
    let edge = |a: [i32; 2], b: [i32; 2]| {
        let from = [a[0].min(b[0]), a[1].min(b[1])];
        (at(from[0], from[1]), usize::from(a[0] == b[0]))
    };
    // First from the chains' ends and forks, then the closed ones.
    for closed in [false, true] {
        for y in 0..=n {
            for x in 0..=n {
                let start = [x, y];
                let from = ways(start);
                if from.is_empty() || (from.len() == 2) != closed {
                    continue;
                }
                for next in from {
                    let (mut last, mut now) = (start, next);
                    let (e, k) = edge(last, now);
                    if seen[e][k] {
                        continue;
                    }
                    let mut chain = vec![start];
                    loop {
                        let (e, k) = edge(last, now);
                        seen[e][k] = true;
                        chain.push(now);
                        let on = ways(now);
                        let forth = on.iter().find(|&&w| w != last);
                        match forth {
                            Some(&w) if on.len() == 2 && now != start => {
                                (last, now) = (now, w);
                            }
                            _ => break,
                        }
                    }
                    out.push(chain);
                }
            }
        }
    }
    out
}

/// The chains' corners turned at, per edge.
pub fn turns(chains: &[Vec<[i32; 2]>]) -> Option<f64> {
    let (mut turned, mut of) = (0, 0);
    for chain in chains {
        of += chain.len().saturating_sub(2);
        turned += (chain.windows(3))
            .filter(|w| w[0][0] != w[2][0] && w[0][1] != w[2][1])
            .count();
    }
    (of > 0).then(|| f64::from(turned as u32) / f64::from(of as u32))
}

/// Of the chains' corners turned at, the share followed within two edges by one the same way round: a
/// notch or a tooth, which a drawn-out or smoothed line has not.
pub fn teeth(chains: &[Vec<[i32; 2]>]) -> Option<f64> {
    let (mut notched, mut of) = (0_u32, 0_u32);
    for chain in chains {
        let mut last: Option<(usize, i32)> = None;
        for (i, w) in chain.windows(3).enumerate() {
            let [ax, ay] = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let way = ax * (w[2][1] - w[1][1]) - ay * (w[2][0] - w[1][0]);
            if way == 0 {
                continue;
            }
            of += 1;
            notched += u32::from(last.is_some_and(|(k, other)| other == way && i - k <= 2));
            last = Some((i, way));
        }
    }
    (of > 0).then(|| f64::from(notched) / f64::from(of))
}

/// The share of the chains' edges in runs of at least `least` without a turn.
pub fn straight(chains: &[Vec<[i32; 2]>], least: usize) -> Option<f64> {
    let (mut long, mut of) = (0, 0);
    for chain in chains {
        let mut run = 1;
        for w in chain.windows(3) {
            if w[0][0] == w[2][0] || w[0][1] == w[2][1] {
                run += 1;
            } else {
                long += if run >= least { run } else { 0 };
                run = 1;
            }
        }
        long += if run >= least { run } else { 0 };
        of += chain.len() - 1;
    }
    (of > 0).then(|| long as f64 / of as f64)
}

/// How far the chains stand off their chords over stretches of `window` edges, in cells: a stretch's
/// farthest corner from the line between its ends, the mean over all.
pub fn deviation(chains: &[Vec<[i32; 2]>], window: usize) -> Option<f64> {
    let (mut sum, mut of) = (0.0, 0);
    for chain in chains {
        for w in chain.windows(window + 1).step_by(window / 4) {
            let (a, b) = (w[0], w[window]);
            let [dx, dy] = [f64::from(b[0] - a[0]), f64::from(b[1] - a[1])];
            let length = (dx * dx + dy * dy).sqrt();
            let far = |p: &[i32; 2]| {
                let [px, py] = [f64::from(p[0] - a[0]), f64::from(p[1] - a[1])];
                if length < 1.0 {
                    (px * px + py * py).sqrt()
                } else {
                    (px * dy - py * dx).abs() / length
                }
            };
            sum += w.iter().map(far).fold(0.0, f64::max);
            of += 1;
        }
    }
    (of > 0).then(|| sum / f64::from(of))
}
