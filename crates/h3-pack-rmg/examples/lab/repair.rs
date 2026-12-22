//! Increment 3's repair: a level's zone borders moved after step 2's fills, cell by cell, until
//! each zone has the land its base size asks for. The land to move is a flow over the zones that
//! touch, each border giving its cells in layers from the line it has, so its jags stay. No zone is
//! cut in two and no border a connection needs is lost. Integers only, as the port would have it.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use crate::cases::mix;

/// What the repair tunes.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The least common border, in cell sides, a connection by land needs: made where missing, kept
    /// where there.
    pub contact: i64,
    /// The widest gap between two zones to be joined, in cells.
    pub gap: i64,
    /// The least common ground of two zones a gate joins, in cells, and the widest gap.
    pub ground: i64,
    pub shift: i64,
    /// The noise on the layers, in sixteenths of a layer, and the side of its lattice.
    pub noise: i64,
    pub lattice: i64,
    /// Each cell's own noise beside it, in sixteenths of a layer: the borders' teeth.
    pub grain: i64,
    /// What a taker's cell around counts, in sixteenths of a layer: it keeps the line whole.
    pub tension: i64,
    pub rounds: i64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            contact: 6,
            gap: 10,
            ground: 60,
            shift: 8,
            noise: 80,
            lattice: 5,
            grain: 16,
            tension: 2,
            rounds: 4,
        }
    }
}

const AROUND: [[i64; 2]; 8] = [
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
];

/// One level's regions: its zones by zone generator, the last one the cells of no zone.
pub struct Regions {
    pub side: i64,
    pub n: usize,
    pub owner: Vec<u8>,
    /// Per region its cells.
    pub size: Vec<i64>,
    /// Per pair of regions their common border, in cell sides.
    pub contact: Vec<i64>,
    /// The part of it that has to stay.
    pub need: Vec<i64>,
    /// The cells that stay their zone's: a gate's common ground.
    pub locked: Vec<bool>,
    /// The one zone whose land a cell may become (none: any's): an island keeps to its own zone.
    pub fence: Option<Vec<u8>>,
    seed: u64,
    /// Per cell the layer the shift of that number reached it in.
    depth: Vec<(u32, u32)>,
    shifts: u32,
    /// The cells looked at, the work.
    pub looked: u64,
    /// The cells moved.
    pub moved: u64,
}

/// `a / b`, half up, `b` above 0.
fn round_div(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}

impl Regions {
    pub fn new(side: i64, zones: usize, owner: Vec<u8>, seed: u64) -> Self {
        let n = zones + 1;
        let mut out = Self {
            side,
            n,
            size: vec![0; n],
            contact: vec![0; n * n],
            need: vec![0; n * n],
            locked: vec![false; owner.len()],
            fence: None,
            depth: vec![(0, 0); owner.len()],
            shifts: 0,
            owner,
            seed,
            looked: 0,
            moved: 0,
        };
        for y in 0..side {
            for x in 0..side {
                let a = out.at(x, y).unwrap();
                out.size[a] += 1;
                for near in [out.at(x + 1, y), out.at(x, y + 1)] {
                    if let Some(b) = near.filter(|&b| b != a) {
                        out.touch(a, b, 1);
                    }
                }
            }
        }
        out
    }

    fn cell(&self, x: i64, y: i64) -> Option<usize> {
        let on = (0..self.side).contains(&x) && (0..self.side).contains(&y);
        on.then_some((y * self.side + x) as usize)
    }

    /// The region at (x, y), none off the map.
    pub fn at(&self, x: i64, y: i64) -> Option<usize> {
        let o = usize::from(self.owner[self.cell(x, y)?]);
        Some(o.min(self.n - 1))
    }

    fn place(&self, cell: usize) -> [i64; 2] {
        let k = cell as i64;
        [k % self.side, k / self.side]
    }

    fn touch(&mut self, a: usize, b: usize, by: i64) {
        self.contact[a * self.n + b] += by;
        self.contact[b * self.n + a] += by;
    }

    pub fn common(&self, a: usize, b: usize) -> i64 {
        self.contact[a * self.n + b]
    }

    pub fn ask(&mut self, a: usize, b: usize, need: i64) {
        self.need[a * self.n + b] = need;
        self.need[b * self.n + a] = need;
    }

    /// The regions of the four cells beside `cell`.
    fn beside(&self, cell: usize) -> [Option<usize>; 4] {
        let [x, y] = self.place(cell);
        [[1, 0], [0, 1], [-1, 0], [0, -1]].map(|[dx, dy]| self.at(x + dx, y + dy))
    }

    /// Whether `cell` can leave its region for `to` without cutting it or a border needed.
    fn free_to_go(&self, cell: usize, to: usize) -> bool {
        let from = usize::from(self.owner[cell]).min(self.n - 1);
        if self.locked[cell] || from == to {
            return false;
        }
        let fenced = |f: &Vec<u8>| to != self.n - 1 && usize::from(f[cell]) != to;
        if self.fence.as_ref().is_some_and(fenced) {
            return false;
        }
        let beside = self.beside(cell);
        // The borders it takes along: only those of its region fall.
        for (k, c) in beside.iter().enumerate() {
            let Some(c) = c.filter(|&c| c != from && c != to) else {
                continue;
            };
            if beside[..k].contains(&Some(c)) {
                continue;
            }
            let falls = beside.iter().filter(|&&d| d == Some(c)).count() as i64;
            let need = self.need[from * self.n + c];
            if need > 0 && self.common(from, c) - falls < need {
                return false;
            }
        }
        let need = self.need[from * self.n + to];
        if need > 0 {
            let gains = beside.iter().filter(|&&d| d == Some(from)).count() as i64;
            let falls = beside.iter().filter(|&&d| d == Some(to)).count() as i64;
            if gains < falls && self.common(from, to) + gains - falls < need {
                return false;
            }
        }
        // The cells of no zone may fall apart.
        from == self.n - 1 || self.joined_without(cell, from)
    }

    /// Whether the cells of region `r` beside `cell` hold together around it.
    fn joined_without(&self, cell: usize, r: usize) -> bool {
        let [x, y] = self.place(cell);
        let ring = AROUND.map(|[dx, dy]| self.at(x + dx, y + dy) == Some(r));
        // The runs of the ring that hold a cell beside it.
        let mut runs = 0;
        for k in (0..8).step_by(2) {
            // A cell beside starts a run unless the one beside before it reaches it.
            if ring[k] && !(ring[(k + 7) % 8] && ring[(k + 6) % 8]) {
                runs += 1;
            }
        }
        let whole = (0..8).step_by(2).all(|k| ring[k]);
        runs == 1 || whole && ring.iter().filter(|&&r| r).count() >= 7
    }

    /// `cell` to region `to`.
    pub fn give(&mut self, cell: usize, to: usize) {
        let from = usize::from(self.owner[cell]).min(self.n - 1);
        for near in self.beside(cell).into_iter().flatten() {
            if near != from {
                self.touch(from, near, -1);
            }
            if near != to {
                self.touch(to, near, 1);
            }
        }
        self.size[from] -= 1;
        self.size[to] += 1;
        self.owner[cell] = if to == self.n - 1 { 0xFF } else { to as u8 };
        self.moved += 1;
    }

    /// A smooth noise, 0 to `noise` sixteenths of a layer: drawn at a lattice's points, linear
    /// between them.
    fn noise(&self, tuning: &Tuning, cell: usize) -> i64 {
        let own = (mix(self.seed ^ (cell as u64) << 32) >> 40) as i64;
        let grain = (own * tuning.grain) >> 24;
        if tuning.noise == 0 {
            return grain;
        }
        let l = tuning.lattice;
        let [x, y] = self.place(cell);
        let (i, j, u, v) = (x / l, y / l, x % l, y % l);
        let at = |i: i64, j: i64| (mix(self.seed ^ (j << 16 | i) as u64) >> 40) as i64;
        let sum = (l - u) * (l - v) * at(i, j)
            + u * (l - v) * at(i + 1, j)
            + (l - u) * v * at(i, j + 1)
            + u * v * at(i + 1, j + 1);
        ((sum / (l * l) * tuning.noise) >> 24) + grain
    }

    /// The flow over the borders that brings each region to `target`: per pair (a, b), a < b, the
    /// cells a gives b. Least squares: the depth taken along each border, weighed by its length.
    pub fn flow(
        &self,
        target: &[i64],
        open: impl Fn(usize, usize) -> bool,
    ) -> Vec<(usize, usize, i64)> {
        let n = self.n;
        let edges: Vec<(usize, usize, i64)> = (0..n)
            .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
            .map(|(a, b)| (a, b, self.common(a, b)))
            .filter(|&(a, b, c)| c > 0 && open(a, b))
            .collect();
        // Potentials in 1/256 of a layer, by Gauss–Seidel.
        let mut high = vec![0i64; n];
        for _ in 0..200 {
            let mut change = 0;
            for r in 0..n {
                let (mut sum, mut of) = (256 * (self.size[r] - target[r]), 0);
                for &(a, b, c) in &edges {
                    if a == r || b == r {
                        sum += c * high[a + b - r];
                        of += c;
                    }
                }
                if of > 0 {
                    let new = round_div(sum, of);
                    change = change.max((new - high[r]).abs());
                    high[r] = new;
                }
            }
            if change < 2 {
                break;
            }
        }
        edges
            .into_iter()
            .map(|(a, b, c)| (a, b, round_div(c * (high[a] - high[b]), 256)))
            .filter(|e| e.2 != 0)
            .collect()
    }

    /// The cells of each region beside each other one, by (from, to).
    pub fn lines(&mut self) -> BTreeMap<(usize, usize), Vec<usize>> {
        let mut out: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        self.looked += self.owner.len() as u64;
        for cell in 0..self.owner.len() {
            let from = usize::from(self.owner[cell]).min(self.n - 1);
            let beside = self.beside(cell);
            for (k, to) in beside.iter().enumerate() {
                if let Some(to) = to.filter(|&t| t != from)
                    && !beside[..k].contains(&Some(to))
                {
                    out.entry((from, to)).or_default().push(cell);
                }
            }
        }
        out
    }

    /// `count` cells of `from` to `to`, layer by layer from the `line` where they meet. How many
    /// went.
    pub fn shift(
        &mut self,
        tuning: &Tuning,
        (from, to): (usize, usize),
        count: i64,
        line: &[usize],
    ) -> i64 {
        self.shifts += 1;
        let mut heap = BinaryHeap::new();
        let push = |this: &mut Self,
                    heap: &mut BinaryHeap<Reverse<(i64, usize)>>,
                    cell: usize,
                    layer: u32| {
            if this.depth[cell].0 != this.shifts {
                this.depth[cell] = (this.shifts, layer);
            }
            let layer = this.depth[cell].1;
            let [x, y] = this.place(cell);
            let near = (AROUND.iter())
                .filter(|[dx, dy]| this.at(x + dx, y + dy) == Some(to))
                .count() as i64;
            let key = 16 * i64::from(layer) + this.noise(tuning, cell) - tuning.tension * near;
            heap.push(Reverse((key, cell)));
        };
        for &cell in line {
            push(self, &mut heap, cell, 1);
        }
        let mut went = 0;
        while went < count {
            let Some(Reverse((_, cell))) = heap.pop() else {
                break;
            };
            self.looked += 1;
            if usize::from(self.owner[cell]).min(self.n - 1) != from
                || !self.beside(cell).contains(&Some(to))
                || !self.free_to_go(cell, to)
            {
                continue;
            }
            self.give(cell, to);
            went += 1;
            let layer = self.depth[cell].1 + 1;
            let [x, y] = self.place(cell);
            for [dx, dy] in AROUND {
                if let Some(next) = self.cell(x + dx, y + dy)
                    && usize::from(self.owner[next]).min(self.n - 1) == from
                    && self.beside(next).contains(&Some(to))
                {
                    push(self, &mut heap, next, layer);
                }
            }
        }
        went
    }

    /// The regions brought to `target`, their sums equal, over the pairs `open`.
    pub fn balance(
        &mut self,
        tuning: &Tuning,
        target: &[i64],
        open: impl Fn(usize, usize) -> bool,
    ) {
        for _ in 0..tuning.rounds {
            let off = |k: usize| (self.size[k] - target[k]).abs();
            if (0..self.n).all(|k| 100 * off(k) <= target[k]) {
                return;
            }
            let mut flow = self.flow(target, &open);
            flow.sort_by_key(|&(a, b, f)| (Reverse(f.abs()), a, b));
            let lines = self.lines();
            for (a, b, f) in flow {
                let pair = if f > 0 { (a, b) } else { (b, a) };
                if let Some(line) = lines.get(&pair) {
                    self.shift(tuning, pair, f.abs(), line);
                }
            }
        }
    }

    /// Per cell its steps (beside) from region `from`'s cells, through any region `through` allows,
    /// at most `most` (more: `i64::MAX`).
    fn steps(&mut self, from: usize, most: i64, through: impl Fn(usize) -> bool) -> Vec<i64> {
        let mut out = vec![i64::MAX; self.owner.len()];
        let mut queue = VecDeque::new();
        for (cell, &owner) in self.owner.iter().enumerate() {
            if usize::from(owner).min(self.n - 1) == from {
                out[cell] = 0;
                queue.push_back(cell);
            }
        }
        while let Some(cell) = queue.pop_front() {
            self.looked += 1;
            if out[cell] == most {
                continue;
            }
            let [x, y] = self.place(cell);
            for [dx, dy] in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
                let Some(next) = self.cell(x + dx, y + dy) else {
                    continue;
                };
                let o = usize::from(self.owner[next]).min(self.n - 1);
                if out[next] == i64::MAX && through(o) {
                    out[next] = out[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
        out
    }

    /// The pieces (cells beside each other) of region `r`, the largest first.
    fn pieces(&mut self, r: usize) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.owner.len()];
        let mut out: Vec<Vec<usize>> = Vec::new();
        for start in 0..self.owner.len() {
            if seen[start] || usize::from(self.owner[start]).min(self.n - 1) != r {
                continue;
            }
            seen[start] = true;
            let mut piece = vec![start];
            let mut k = 0;
            while k < piece.len() {
                let [x, y] = self.place(piece[k]);
                k += 1;
                for [dx, dy] in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
                    if let Some(next) = self.cell(x + dx, y + dy)
                        && !seen[next]
                        && usize::from(self.owner[next]).min(self.n - 1) == r
                    {
                        seen[next] = true;
                        piece.push(next);
                    }
                }
            }
            out.push(piece);
        }
        self.looked += out.iter().map(|p| p.len() as u64).sum::<u64>();
        out.sort_by_key(|p| (Reverse(p.len()), p[0]));
        out
    }

    /// What is no whole region made whole: every piece of a zone but its largest, and every piece
    /// of the cells of no zone that holds none of `points`, to the region it has its longest
    /// border with; such a piece goes to the zone without a cell whose `centres` it lies nearest,
    /// where there is one.
    pub fn tidy(&mut self, points: &[usize], centres: &[(usize, [i64; 2])]) {
        for r in 0..self.n {
            let none = r == self.n - 1;
            let mut pieces = self.pieces(r);
            if none {
                for &(k, [x, y]) in centres {
                    if self.size[k] > 0 {
                        continue;
                    }
                    let far = |piece: &Vec<usize>| {
                        let of = |&cell: &usize| {
                            let [u, v] = self.place(cell);
                            (u - x).pow(2) + (v - y).pow(2)
                        };
                        piece.iter().map(of).min()
                    };
                    let open = |p: &Vec<usize>| !points.iter().any(|c| p.contains(c));
                    let nearest = (pieces.iter().enumerate())
                        .filter(|(_, p)| open(p))
                        .min_by_key(|(i, p)| (far(p), *i))
                        .map(|(i, _)| i);
                    if let Some(i) = nearest {
                        let piece = pieces.remove(i);
                        piece.into_iter().for_each(|cell| self.give(cell, k));
                    }
                }
            }
            for (i, piece) in pieces.into_iter().enumerate() {
                if !none && i == 0 || none && points.iter().any(|c| piece.contains(c)) {
                    continue;
                }
                self.hand_on(piece, r);
            }
        }
    }

    /// Every zone's land but its largest piece to the cells of no zone, which are the sea's.
    pub fn drown(&mut self) {
        for r in 0..self.n - 1 {
            for piece in self.pieces(r).into_iter().skip(1) {
                piece
                    .into_iter()
                    .for_each(|cell| self.give(cell, self.n - 1));
            }
        }
    }

    /// The cells of `piece`, of region `r`, to the region beside them with the longest border.
    fn hand_on(&mut self, piece: Vec<usize>, r: usize) {
        let mut sides = vec![0; self.n];
        for &cell in &piece {
            for near in self.beside(cell).into_iter().flatten().filter(|&b| b != r) {
                sides[near] += 1;
            }
        }
        let most = (0..self.n).max_by_key(|&k| (sides[k], Reverse(k)));
        if let Some(to) = most.filter(|&k| sides[k] > 0) {
            piece.into_iter().for_each(|cell| self.give(cell, to));
        }
    }

    /// The state a refused change goes back to.
    fn kept(&self) -> Kept {
        (self.owner.clone(), self.size.clone(), self.contact.clone())
    }

    fn back(&mut self, kept: Kept) {
        (self.owner, self.size, self.contact) = kept;
    }

    /// After cells went to `takers`: what that cut off a third region goes to its neighbours.
    /// Refused where it takes an eighth of one or more, leaves a taker in pieces or a border
    /// needed too short.
    fn settled(&mut self, takers: &[usize], kept: &Kept) -> bool {
        for r in 0..self.n - 1 {
            if takers.contains(&r) || self.size[r] == kept.1[r] {
                continue;
            }
            let pieces = self.pieces(r);
            let Some(main) = pieces.first() else {
                return false;
            };
            let rest: usize = pieces[1..].iter().map(Vec::len).sum();
            if 8 * rest > main.len() {
                return false;
            }
            for piece in pieces.into_iter().skip(1) {
                self.hand_on(piece, r);
            }
        }
        takers.iter().all(|&t| self.pieces(t).len() == 1)
            && (0..self.n * self.n).all(|k| self.contact[k] >= self.need[k].min(kept.2[k]))
    }

    /// Zones `a` and `b` of one level given a common border of about `tuning.contact`, by the
    /// ground between them: each takes the half nearer to it. Refused (nothing changed) beyond
    /// `tuning.gap`, and as [`Regions::settled`] says. Whether they have it.
    pub fn join(&mut self, tuning: &Tuning, a: usize, b: usize) -> bool {
        if self.common(a, b) >= tuning.contact {
            return true;
        }
        let from_a = self.steps(a, tuning.gap, |o| o != b);
        let from_b = self.steps(b, tuning.gap, |o| o != a);
        let sum = |cell: usize| from_a[cell].saturating_add(from_b[cell]);
        // Steps to a and b from a cell between them: their gap + 1.
        let ways: Vec<usize> = (0..self.owner.len())
            .filter(|&c| from_a[c] > 0 && from_b[c] > 0 && sum(c) <= tuning.gap + 6)
            .collect();
        let least = ways.iter().map(|&c| sum(c)).min();
        let Some(least) = least.filter(|&l| l <= tuning.gap + 1) else {
            return false;
        };
        // Wider and wider lenses around the shortest way until the border is long enough.
        let kept = self.kept();
        for wider in least..=tuning.gap + 6 {
            for &cell in ways.iter().filter(|&&c| sum(c) == wider) {
                if !self.locked[cell] {
                    let near_a = (from_a[cell], a) <= (from_b[cell], b);
                    self.give(cell, if near_a { a } else { b });
                }
            }
            if self.common(a, b) >= tuning.contact {
                break;
            }
        }
        let done = self.common(a, b) >= tuning.contact && self.settled(&[a, b], &kept);
        if !done {
            self.back(kept);
        }
        done
    }
}

type Kept = (Vec<u8>, Vec<i64>, Vec<i64>);

/// Zones `a` of level `p` and `b` of level `q` given common ground of about `tuning.ground` cells,
/// where a gate can join them: both take the ground between them, wider and wider. Refused as
/// [`Regions::join`], beyond `tuning.shift`. The ground stays theirs.
pub fn overlap(p: &mut Regions, q: &mut Regions, tuning: &Tuning, a: usize, b: usize) -> bool {
    let from_a = p.steps(a, tuning.shift + 8, |_| true);
    let from_b = q.steps(b, tuning.shift + 8, |_| true);
    let sum = |cell: usize| from_a[cell].saturating_add(from_b[cell]);
    let cells = 0..p.owner.len();
    let common = cells.clone().filter(|&c| sum(c) == 0).count() as i64;
    let least = cells.clone().map(sum).min().unwrap_or(i64::MAX);
    if common < tuning.ground {
        if least > tuning.shift {
            return false;
        }
        let kept = (p.kept(), q.kept());
        let mut ground = common;
        let mut wide = least.max(1);
        while ground < tuning.ground && wide <= tuning.shift + 8 {
            for cell in cells.clone().filter(|&c| sum(c) == wide) {
                if (from_a[cell] == 0 || !p.locked[cell]) && (from_b[cell] == 0 || !q.locked[cell])
                {
                    if from_a[cell] > 0 {
                        p.give(cell, a);
                    }
                    if from_b[cell] > 0 {
                        q.give(cell, b);
                    }
                    ground += 1;
                }
            }
            wide += 1;
        }
        if ground < tuning.ground || !p.settled(&[a], &kept.0) || !q.settled(&[b], &kept.1) {
            p.back(kept.0);
            q.back(kept.1);
            return false;
        }
    }
    // The ground kept: of a wide one as much as is asked for, from its middle.
    let mut both: Vec<usize> = cells
        .filter(|&c| usize::from(p.owner[c]) == a && usize::from(q.owner[c]) == b)
        .collect();
    let n = both.len() as i64;
    let middle = both.iter().fold([0; 2], |m, &c| {
        let [x, y] = p.place(c);
        [m[0] + x, m[1] + y]
    });
    both.sort_by_key(|&c| {
        let [x, y] = p.place(c);
        ((n * x - middle[0]).pow(2) + (n * y - middle[1]).pow(2), c)
    });
    for &cell in both.iter().take(tuning.ground as usize) {
        p.locked[cell] = true;
        q.locked[cell] = true;
    }
    true
}
