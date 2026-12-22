//! The model's cells kept from move to move ([`crate::model::Cutter`] cuts them all anew): a move
//! changes a cell only when a site it had a border with has gone or a new site cuts it. The score
//! is [`crate::refine`]'s, its connections' part kept likewise. `--variants drawn` searches on it.

use crate::model::{Cell, Layout, Point, Problem, Rng};
use crate::symmetry::Symmetry;
use h3_rmg::Water;

const EDGE: u32 = u32::MAX;
const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Step 2's eight directions.
const AROUND: [Point; 8] = [
    [1.0, 0.0],
    [HALF, HALF],
    [0.0, 1.0],
    [-HALF, HALF],
    [-1.0, 0.0],
    [-HALF, -HALF],
    [0.0, -1.0],
    [HALF, -HALF],
];

/// The work, in site pairs, fitted to the instructions (about
/// 130 a pair): a cell finished, a cut tried, a site looked
/// at, a corner tested.
const CELL: f64 = 12.0;
const CUT: f64 = 2.5;
const LOOK: f64 = 0.25;
const CORNER: f64 = 0.25;
const GROUND: f64 = 30.0;
const SCORE: f64 = 6.0;
const ZONE: f64 = 0.8;

fn squared(a: Point, b: Point) -> f64 {
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dy * dy
}

type Polygon = Vec<(Point, u32)>;

/// The polygon's part nearer to `p` than to `q`, the site `key`; whether anything was cut.
fn cut(polygon: &mut Polygon, spare: &mut Polygon, p: Point, q: Point, key: u32) -> bool {
    let (nx, ny) = (q[0] - p[0], q[1] - p[1]);
    let limit = (q[0] * q[0] + q[1] * q[1] - p[0] * p[0] - p[1] * p[1]) / 2.0;
    let beyond = |v: Point| v[0] * nx + v[1] * ny - limit;
    // A site that has cut already leaves corners on its line, within the rounding.
    if polygon.iter().all(|&(v, _)| beyond(v) <= 1e-7) {
        return false;
    }
    spare.clear();
    let n = polygon.len();
    for k in 0..n {
        let (a, across) = polygon[k];
        let (b, _) = polygon[(k + 1) % n];
        let (fa, fb) = (beyond(a), beyond(b));
        let between = || {
            let t = fa / (fa - fb);
            [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
        };
        if fa <= 0.0 {
            spare.push((a, across));
            if fb > 0.0 {
                spare.push((between(), key));
            }
        } else if fb <= 0.0 {
            spare.push((between(), across));
        }
    }
    std::mem::swap(polygon, spare);
    true
}

/// The area two convex polygons share.
fn shared(a: &Polygon, b: &Polygon, left: &mut Polygon, spare: &mut Polygon) -> f64 {
    left.clone_from(a);
    let n = b.len();
    for k in 0..n {
        let (p, q) = (b[k].0, b[(k + 1) % n].0);
        let inside = |v: Point| (q[0] - p[0]) * (v[1] - p[1]) - (q[1] - p[1]) * (v[0] - p[0]);
        spare.clear();
        for i in 0..left.len() {
            let (u, v) = (left[i].0, left[(i + 1) % left.len()].0);
            let (fu, fv) = (inside(u), inside(v));
            if fu >= 0.0 {
                spare.push((u, 0));
            }
            if (fu >= 0.0) != (fv >= 0.0) {
                let t = fu / (fu - fv);
                spare.push(([u[0] + t * (v[0] - u[0]), u[1] + t * (v[1] - u[1])], 0));
            }
        }
        std::mem::swap(left, spare);
    }
    let n = left.len();
    let cross = |k: usize| {
        let (u, v) = (left[k].0, left[(k + 1) % n].0);
        u[0] * v[1] - v[0] * u[1]
    };
    (0..n).map(cross).sum::<f64>() / 2.0
}

/// A zone's cell before the last move.
type Undo = (usize, Polygon, Cell);
/// The layout before it, each level's points, where the sites stood, whether they did.
type Before = (Layout, [Vec<u32>; 2], Vec<Point>, Vec<bool>);

/// A layout with its cells.
pub struct Faces<'a> {
    p: &'a Problem,
    pub now: Layout,
    /// A site is a zone (its index) or a point of step 2 (the zones' number + 8 × its zone + its
    /// direction): where it stands, whether it does.
    at: Vec<Point>,
    on: Vec<bool>,
    /// Per point the site that kept it away last.
    blocker: Vec<u32>,
    /// Per level its points.
    points: [Vec<u32>; 2],
    polygons: Vec<Polygon>,
    pub cells: Vec<Cell>,
    /// Per zone its connections; per connection what it misses of a common border or ground, 0
    /// nothing, 1 all of it, and more the farther its zones are apart.
    of: Vec<Vec<usize>>,
    misses: Vec<f64>,
    undo: Vec<Undo>,
    undone: Vec<(usize, f64)>,
    before: Option<Before>,
    spare: [Polygon; 2],
    pub work: f64,
}

impl<'a> Faces<'a> {
    pub fn new(p: &'a Problem, layout: Layout) -> Self {
        let n = p.zones();
        let mut of = vec![Vec::new(); n];
        for (i, &[a, b]) in p.links.iter().enumerate() {
            of[a].push(i);
            of[b].push(i);
        }
        let mut out = Self {
            p,
            at: vec![[0.0; 2]; 9 * n],
            on: vec![false; 9 * n],
            blocker: vec![EDGE; 9 * n],
            points: [Vec::new(), Vec::new()],
            polygons: vec![Vec::new(); n],
            cells: vec![Cell::default(); n],
            of,
            misses: vec![0.0; p.links.len()],
            undo: Vec::new(),
            undone: Vec::new(),
            before: None,
            spare: [Vec::new(), Vec::new()],
            work: 0.0,
            now: layout.clone(),
        };
        // Every zone's cell is new.
        out.now.level.fill(usize::MAX);
        out.change(layout);
        out.settle();
        out
    }

    /// The level's points of step 2 for the layout as it stands (RMG-ZON-010, -011).
    fn points(&mut self, level: usize) {
        let mut kept = std::mem::take(&mut self.points[level]);
        kept.clear();
        if level == 0 && self.p.water == Water::None {
            self.points[level] = kept;
            return;
        }
        let (n, side) = (self.p.zones(), self.p.side);
        let zones: Vec<usize> = (0..n).filter(|&k| self.now.level[k] == level).collect();
        for &k in &zones {
            let [x, y] = self.at[k];
            let s = self.now.size(self.p, k);
            for (d, [c, e]) in AROUND.into_iter().enumerate() {
                let key = n + 8 * k + d;
                let (half, q) = ([x + s * c, y + s * e], [x + 2.0 * s * c, y + 2.0 * s * e]);
                let on = |v: f64, h: f64| (v >= 0.0 || h >= 0.0) && (v < side || h < side);
                self.work += ZONE;
                if !on(q[0], half[0]) || !on(q[1], half[1]) {
                    continue;
                }
                // A zone's base is in template units (RMG-QUIRK-14), a point's its zone's size.
                let blocks = |s_: &Self, o: usize| {
                    let base = if o < n {
                        s_.p.base[o]
                    } else {
                        s_.now.size(s_.p, (o - n) / 8)
                    };
                    let apart = 0.8 * (base + s);
                    squared(s_.at[o], q) < apart * apart
                };
                let last = self.blocker[key] as usize;
                let stands = |s_: &Self, o: usize| {
                    if o < n {
                        s_.now.level[o] == level
                    } else {
                        level == 0 && s_.on[o] && s_.now.level[(o - n) / 8] == 0
                    }
                };
                if last < self.at.len() && stands(self, last) && blocks(self, last) {
                    continue;
                }
                let found = (zones.iter().copied())
                    .chain(
                        if level == 0 { &kept[..] } else { &[] }
                            .iter()
                            .map(|&o| o as usize),
                    )
                    .find(|&o| blocks(self, o));
                self.work += LOOK * (zones.len() + kept.len()) as f64;
                if let Some(o) = found {
                    self.blocker[key] = o as u32;
                    continue;
                }
                self.at[key] = q;
                self.on[key] = true;
                kept.push(key as u32);
            }
        }
        self.points[level] = kept;
    }

    /// The layout `next` in place of the one before, which [`Faces::undo`] brings back until
    /// [`Faces::settle`].
    pub fn change(&mut self, next: Layout) {
        let n = self.p.zones();
        let mut levels = [false; 2];
        for k in 0..n {
            let (a, b) = (self.now.level[k], next.level[k]);
            if a != b || self.now.at[k] != next.at[k] || self.now.factor != next.factor {
                for l in [a, b] {
                    if l < 2 {
                        levels[l] = true;
                    }
                }
            }
        }
        let old = std::mem::replace(&mut self.now, next);
        let (points, at, on) = (self.points.clone(), self.at.clone(), self.on.clone());
        self.work += (9 * n) as f64 * 0.12;
        for k in 0..n {
            self.at[k] = self.now.at[k];
            self.on[k] = true;
        }
        // Both levels' points off before either's new ones: a zone may take its to the other.
        let touched: Vec<usize> = (0..2).filter(|&l| levels[l]).collect();
        for &key in touched.iter().flat_map(|&l| &self.points[l]) {
            self.on[key as usize] = false;
        }
        for &level in &touched {
            self.points(level);
        }
        for level in touched {
            self.recut(level, &old, &points[level], &at, &on);
        }
        self.before = Some((old, points, at, on));
        self.links();
    }

    /// The level's cells the change touches.
    fn recut(&mut self, level: usize, old: &Layout, points: &[u32], at: &[Point], on: &[bool]) {
        let n = self.p.zones();
        let water = if level == 0 {
            self.p.water
        } else {
            Water::None
        };
        // The sites gone from where they stood, those that stand anew.
        let mut gone = vec![false; at.len()];
        let mut fresh: Vec<u32> = Vec::new();
        for k in 0..n {
            let (was, is) = (old.level[k] == level, self.now.level[k] == level);
            if was && is && at[k] == self.at[k] {
                continue;
            }
            gone[k] = was;
            if is {
                fresh.push(k as u32);
            }
        }
        for &key in points {
            let k = key as usize;
            gone[k] = !self.on[k] || self.now.level[(k - n) / 8] != level || at[k] != self.at[k];
        }
        for &key in &self.points[level] {
            let k = key as usize;
            if !on[k] || old.level[(k - n) / 8] != level || at[k] != self.at[k] {
                fresh.push(key);
            }
        }
        self.work += LOOK * (n + points.len()) as f64;
        let sites: Vec<u32> = (0..n)
            .filter(|&k| self.now.level[k] == level)
            .map(|k| k as u32)
            .chain(self.points[level].iter().copied())
            .collect();
        for (z, &stood_at) in at[..n].iter().enumerate() {
            if self.now.level[z] != level {
                continue;
            }
            let p = self.at[z];
            let stood = old.level[z] == level && stood_at == p && !self.polygons[z].is_empty();
            let whole =
                stood && (self.polygons[z].iter()).all(|&(_, k)| k == EDGE || !gone[k as usize]);
            let corners = self.polygons[z].len() as f64;
            let cuts = |polygon: &Polygon, q: Point| {
                polygon.iter().any(|&(v, _)| squared(v, q) < squared(v, p))
            };
            if whole {
                self.work += CORNER * corners * fresh.len() as f64;
                if !fresh
                    .iter()
                    .any(|&k| cuts(&self.polygons[z], self.at[k as usize]))
                {
                    // A new factor changes its risk and nothing else.
                    if old.factor == self.now.factor {
                        continue;
                    }
                }
            }
            let mut polygon = self.polygons[z].clone();
            let mut spare = std::mem::take(&mut self.spare[0]);
            if whole {
                for &k in &fresh {
                    if cut(&mut polygon, &mut spare, p, self.at[k as usize], k) {
                        self.work += CUT;
                    }
                }
            } else {
                // Its old neighbours first: they leave little for the others to cut.
                let side = self.p.side;
                let near: Vec<u32> = polygon.iter().map(|&(_, k)| k).collect();
                polygon.clear();
                for v in [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]] {
                    polygon.push((v, EDGE));
                }
                let mut reach = 2.0 * side * side;
                let here = |s: &Self, k: u32| {
                    let k = k as usize;
                    if k < n {
                        s.now.level[k] == level
                    } else {
                        s.on[k] && s.now.level[(k - n) / 8] == level
                    }
                };
                let near = (near.into_iter()).filter(|&k| k != EDGE && here(self, k));
                let near: Vec<u32> = near.collect();
                for &k in near.iter().chain(&sites) {
                    let q = self.at[k as usize];
                    let d2 = squared(p, q);
                    if k as usize == z || d2 >= 4.0 * reach || d2 < 1e-9 {
                        continue;
                    }
                    self.work += CUT;
                    if cut(&mut polygon, &mut spare, p, q, k) {
                        reach = (polygon.iter())
                            .map(|(v, _)| squared(p, *v))
                            .fold(0.0, f64::max);
                    }
                }
                self.work += LOOK * sites.len() as f64;
            }
            self.spare[0] = spare;
            self.work += CELL;
            let cell = self.finish(z, &polygon, water);
            let polygon = std::mem::replace(&mut self.polygons[z], polygon);
            let cell = std::mem::replace(&mut self.cells[z], cell);
            self.undo.push((z, polygon, cell));
        }
    }

    /// What [`crate::model::Cutter`] reads off a cell.
    fn finish(&self, z: usize, polygon: &Polygon, water: Water) -> Cell {
        let (p, side) = (self.at[z], self.p.side);
        let n = self.p.zones();
        let mut cell = Cell {
            bounds: [side, side, 0.0, 0.0],
            ..Cell::default()
        };
        let (mut cx, mut cy, mut moment, mut coast) = (0.0, 0.0, 0.0, 0.0);
        let own = self.now.size(self.p, z);
        for k in 0..polygon.len() {
            let (a, across) = polygon[k];
            let (b, _) = polygon[(k + 1) % polygon.len()];
            let length = squared(a, b).sqrt();
            cell.perimeter += length;
            if across != EDGE {
                let o = across as usize;
                let size = if o < n {
                    self.now.size(self.p, o)
                } else {
                    f64::MAX
                };
                let jag = length.min(own).min(size) / 2.0;
                if o >= n {
                    coast += length;
                }
                let off = squared(p, self.at[o]).sqrt() / 2.0;
                cell.risk = cell.risk.max(jag / off.max(0.5));
            }
            let [x0, y0, x1, y1] = cell.bounds;
            cell.bounds = [x0.min(a[0]), y0.min(a[1]), x1.max(a[0]), y1.max(a[1])];
            let (ax, ay) = (a[0] - p[0], a[1] - p[1]);
            let (bx, by) = (b[0] - p[0], b[1] - p[1]);
            let cross = ax * by - bx * ay;
            cell.area += cross / 2.0;
            cx += (ax + bx) * cross / 6.0;
            cy += (ay + by) * cross / 6.0;
            moment += cross * (ax * ax + ax * bx + bx * bx + ay * ay + ay * by + by * by) / 12.0;
        }
        cell.close(cx, cy, moment, coast, water);
        cell
    }

    /// The connections of the cells cut anew.
    fn links(&mut self) {
        let mut spare = std::mem::take(&mut self.spare);
        for u in 0..self.undo.len() {
            for i in 0..self.of[self.undo[u].0].len() {
                let i = self.of[self.undo[u].0][i];
                if self.undone.iter().any(|&(k, _)| k == i) {
                    continue;
                }
                self.undone.push((i, self.misses[i]));
                let t = &self.p.tuning;
                let [a, b] = self.p.links[i];
                let part = if self.now.level[a] == self.now.level[b] {
                    let polygon = &self.polygons[a];
                    let along = (0..polygon.len())
                        .filter(|&k| polygon[k].1 == b as u32)
                        .map(|k| squared(polygon[k].0, polygon[(k + 1) % polygon.len()].0))
                        .fold(0.0, f64::max);
                    along.sqrt() / t.search.border
                } else {
                    let (p, q) = (self.cells[a].bounds, self.cells[b].bounds);
                    let room = |k: usize| p[k + 2].min(q[k + 2]) - p[k].max(q[k]);
                    if room(0) > 0.0 && room(1) > 0.0 {
                        self.work += GROUND;
                        let [left, more] = &mut spare;
                        shared(&self.polygons[a], &self.polygons[b], left, more) / t.search.ground
                    } else {
                        0.0
                    }
                };
                self.misses[i] = if t.search.soft > 0.0 {
                    let lack = (1.0 - part).max(0.0);
                    let far = if part > 0.0 {
                        0.0
                    } else {
                        squared(self.now.at[a], self.now.at[b]).sqrt()
                    };
                    lack * lack + 0.5 * far / self.p.side
                } else if part >= 1.0 {
                    0.0
                } else {
                    1.0 + 0.5 * squared(self.now.at[a], self.now.at[b]).sqrt() / self.p.side
                };
            }
        }
        self.spare = spare;
    }

    /// The change kept.
    pub fn settle(&mut self) {
        self.undo.clear();
        self.undone.clear();
        self.before = None;
    }

    /// The change taken back.
    pub fn undo(&mut self) {
        while let Some((z, polygon, cell)) = self.undo.pop() {
            self.polygons[z] = polygon;
            self.cells[z] = cell;
        }
        while let Some((i, miss)) = self.undone.pop() {
            self.misses[i] = miss;
        }
        if let Some((now, points, at, on)) = self.before.take() {
            (self.now, self.points, self.at, self.on) = (now, points, at, on);
        }
    }

    /// [`crate::refine`]'s score.
    pub fn score(&mut self) -> f64 {
        let p = self.p;
        let n = p.zones() as f64;
        self.work += SCORE + ZONE * n;
        let links = p.links.len().max(1) as f64;
        let (mut land, mut area, mut demand) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for (k, cell) in self.cells.iter().enumerate() {
            land[self.now.level[k]] += cell.land;
            area[self.now.level[k]] += cell.area;
            demand[self.now.level[k]] += p.share[k];
        }
        let (mut size, mut worst, mut spread, mut risk) = (0.0, 0.0f64, 0.0, 0.0);
        for (k, cell) in self.cells.iter().enumerate() {
            let level = self.now.level[k];
            let target = area[level] * p.share[k] / demand[level];
            let error = 1.0 - cell.area.min(target) / cell.area.max(target).max(1e-9);
            size += error / n;
            worst = worst.max(error);
            spread += cell.spread / n;
            risk += (2.0 * cell.risk - 1.0).clamp(0.0, 1.0) / n;
        }
        let level = p.side * p.side;
        let mut sum = 4.0 * self.misses.iter().sum::<f64>() / links
            + 2.0 * size * p.tuning.search.sized
            + worst * p.tuning.search.sized
            + spread
            + p.tuning.risk * risk;
        if let Some(target) = p.sea {
            let water = (1.0 - land[0] / level).max(0.0);
            sum += p.tuning.sea * p.tuning.sea_error(water, target);
        }
        if p.levels > 1 {
            let per = [0, 1].map(|l| {
                if demand[l] > 0.0 {
                    land[l] / demand[l]
                } else {
                    0.0
                }
            });
            sum += 1.0 - per[0].min(per[1]) / per[0].max(per[1]).max(1e-9);
            sum += (1.0 - area[1] / level) / 2.0;
        }
        sum
    }
}

/// [`crate::refine::refine`] on [`Faces`]: `work` site pairs from `start`, the best met.
/// With a symmetry a zone moves with its images.
pub fn refine(
    p: &Problem,
    start: Layout,
    work: f64,
    symmetry: Option<&Symmetry>,
    seed: u64,
) -> (Layout, f64) {
    let (hot, cold) = (p.tuning.hot, p.tuning.cold);
    let mut rng = Rng(seed);
    let n = p.zones();
    let mut faces = Faces::new(p, start);
    let mut cost = faces.score();
    let (mut best, mut least) = (faces.now.clone(), cost);
    while faces.work < work {
        let left = 1.0 - faces.work / work;
        let t = cold * (hot / cold).powf(left);
        let mut next = faces.now.clone();
        let a = rng.below(n);
        let draw = rng.unit();
        let mut other = a;
        if draw < 0.1 && n > 1 {
            let b = (a + 1 + rng.below(n - 1)) % n;
            other = b;
            if next.level[a] != next.level[b] && !(p.anywhere[a] && p.anywhere[b]) {
                faces.work += 1.0;
                continue;
            }
            next.at.swap(a, b);
            next.level.swap(a, b);
        } else if draw < 0.2 && p.anywhere[a] {
            next.level[a] = 1 - next.level[a];
        } else if draw < 0.3 {
            // To the middle of its neighbours in the template, or anywhere.
            let mut sum = [0.0; 3];
            for &i in &faces.of[a] {
                let [x, y] = p.links[i];
                let other = if x == a { y } else { x };
                if rng.unit() < 0.7 {
                    let at = next.at[other];
                    sum = [sum[0] + at[0], sum[1] + at[1], sum[2] + 1.0];
                }
            }
            for k in 0..2 {
                let jitter = (rng.unit() - 0.5) * p.side * 0.3;
                next.at[a][k] = if sum[2] > 0.0 {
                    sum[k] / sum[2] + jitter
                } else {
                    rng.unit() * p.side
                };
            }
        } else if draw < 0.3 + p.tuning.scale && p.sea.is_some() && !p.bare() {
            let step = 0.02 + 0.3 * left * left;
            next.factor = (next.factor + (rng.unit() + rng.unit() - 1.0) * step)
                .clamp(p.tuning.least, p.tuning.most);
        } else {
            let step = p.side * (0.02 + 0.2 * left * left);
            for v in &mut next.at[a] {
                *v += (rng.unit() + rng.unit() - 1.0) * step;
            }
        }
        next.clamp(p);
        if let Some(s) = symmetry {
            s.settle(p, &mut next, a);
            if other != a && !s.orbit(a).contains(&other) {
                s.settle(p, &mut next, other);
            }
            if !Symmetry::allows(p, &next) {
                faces.work += 1.0;
                continue;
            }
        }
        faces.change(next);
        let new = faces.score();
        if new <= cost || rng.unit() < ((cost - new) / t).exp() {
            faces.settle();
            cost = new;
            if cost < least {
                (best, least) = (faces.now.clone(), cost);
            }
        } else {
            faces.undo();
        }
    }
    (best, least)
}
