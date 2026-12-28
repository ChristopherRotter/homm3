//! One level's zones as sets of cells, and what moves cells between them ([`crate::repair`]). The
//! land to move is a flow over the zones that touch ([`Regions::flow`]); each border gives its cells
//! in layers from the line it has, so its jags stay ([`Regions::shift`]). No zone is cut in two and no
//! border a connection needs falls below its need ([`Regions::free_to_go`]).
//!
//! A level has at most 144 x 144 = 20 736 cells and 256 regions (a zone byte holds no more). A
//! [`Regions::flow`]'s potentials so stay below 200 sweeps x 256 regions x 256 x 20 736 = 2.8e11, times a
//! border of at most 41 472 sides 1.2e16: `i64` holds every sum.

use alloc::collections::{BTreeMap, BinaryHeap, VecDeque};
use alloc::vec::Vec;
use core::cmp::Reverse;

use h3_kernel::order::sort_by_unique_key;
use h3_kernel::rng::SplitMix64;

use crate::cells::Cell;

/// The noise on the layers, in sixteenths of a layer, and the side of the lattice it is drawn on: a
/// border's bays.
const BAYS: i64 = 80;
const LATTICE: i32 = 5;
/// Each cell's own noise beside it, in sixteenths of a layer: a border's teeth. With 16 they are fewer
/// than the original's maps have, with 32 more.
const TEETH: i64 = 24;
/// What each of the taker's cells around a cell counts, in sixteenths of a layer: the taker fills
/// its notches before it goes on, which keeps the line whole.
const TENSION: i64 = 2;
/// The rounds of a balance, each from the borders the one before left.
const ROUNDS: u8 = 4;
/// The most sweeps over the regions a flow's potentials settle in.
const SWEEPS: u8 = 200;
/// The widest gap [`share_ground`] closes, in steps to both zones together, and how many wider steps
/// it then takes to find the room.
const GAP: u32 = 8;
const WIDER: u32 = 8;

/// The cells around a cell, in turn.
const AROUND: [[i32; 2]; 8] = [
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
];

/// A cell no step reaches.
const FAR: u32 = u32::MAX;

/// One level's regions: its zones by zone generator (those of the other level without a cell), then
/// the cells of no zone.
#[derive(Debug, Clone)]
pub(super) struct Regions {
    side: i32,
    /// The regions, that of no zone included.
    count: usize,
    /// Per cell its region.
    owner: Vec<u8>,
    /// Per region its cells.
    size: Vec<i64>,
    /// Per pair of regions, both ways, their common border in cell sides.
    border: Vec<i64>,
    /// The part of it that has to stay.
    need: Vec<i64>,
    /// The cells that stay their region's: the ground two zones share for a gate.
    locked: Vec<bool>,
    /// Per cell the one zone whose land it may become; none: any's. An island keeps to its own.
    fence: Option<Vec<u8>>,
    /// The noise's seed.
    seed: u64,
    /// Per cell the last shift that reached it, and in which layer.
    reached: Vec<(u32, u32)>,
    shifts: u32,
}

/// A state a refused change goes back to: the cells' regions, the sizes, the borders.
struct Kept(Vec<u8>, Vec<i64>, Vec<i64>);

/// `a / b`, half up, `b` above 0.
const fn rounded(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}

impl Regions {
    /// The regions of a level of `side` x `side` cells whose zone bytes are `bytes`, among `zones`
    /// zone generators.
    pub fn new(side: i32, zones: usize, bytes: impl Iterator<Item = u8>, seed: u64) -> Self {
        let owner: Vec<u8> = bytes.map(|b| b.min(zones as u8)).collect();
        let count = zones + 1;
        let mut out = Self {
            side,
            count,
            size: alloc::vec![0; count],
            border: alloc::vec![0; count * count],
            need: alloc::vec![0; count * count],
            locked: alloc::vec![false; owner.len()],
            fence: None,
            seed,
            reached: alloc::vec![(0, 0); owner.len()],
            shifts: 0,
            owner,
        };
        for cell in 0..out.owner.len() {
            let a = usize::from(out.owner[cell]);
            out.size[a] += 1;
            let [right, below, ..] = out.beside(cell);
            for b in [right, below].into_iter().flatten() {
                if b != a {
                    out.touch(a, b, 1);
                }
            }
        }
        out
    }

    /// The region of the cells of no zone.
    pub const fn nowhere(&self) -> usize {
        self.count - 1
    }

    /// Per region its cells.
    pub fn sizes(&self) -> &[i64] {
        &self.size
    }

    /// Per cell the byte of its zone.
    pub fn bytes(&self) -> impl Iterator<Item = u8> {
        let nowhere = self.nowhere();
        (self.owner.iter()).map(move |&o| {
            if usize::from(o) == nowhere {
                Cell::NO_ZONE
            } else {
                o
            }
        })
    }

    /// The common border of `a` and `b`, in cell sides.
    pub fn common(&self, a: usize, b: usize) -> i64 {
        self.border[a * self.count + b]
    }

    /// Asks for `need` sides of the border between `a` and `b` to stay, or for all there are.
    pub fn hold(&mut self, a: usize, b: usize, need: i64) {
        let need = need.min(self.common(a, b));
        self.need[a * self.count + b] = need;
        self.need[b * self.count + a] = need;
    }

    /// Lets each cell become the land of one zone alone, `fence`'s.
    pub fn keep_within(&mut self, fence: Vec<u8>) {
        self.fence = Some(fence);
    }

    /// The cell at (x, y), none off the map.
    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        let on = (0..self.side).contains(&x) && (0..self.side).contains(&y);
        on.then_some((y * self.side + x).cast_unsigned() as usize)
    }

    fn place(&self, cell: usize) -> [i32; 2] {
        let k = cell as i32;
        [k % self.side, k / self.side]
    }

    /// The region at (x, y), none off the map.
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        Some(usize::from(self.owner[self.cell(x, y)?]))
    }

    /// The regions of the four cells beside `cell`: right, below, left, above.
    fn beside(&self, cell: usize) -> [Option<usize>; 4] {
        let [x, y] = self.place(cell);
        [[1, 0], [0, 1], [-1, 0], [0, -1]].map(|[dx, dy]| self.at(x + dx, y + dy))
    }

    /// The cells beside `cell` on the map.
    fn next_to(&self, cell: usize) -> impl Iterator<Item = usize> {
        let [x, y] = self.place(cell);
        let near = [[1, 0], [0, 1], [-1, 0], [0, -1]].map(|[dx, dy]| self.cell(x + dx, y + dy));
        near.into_iter().flatten()
    }

    fn touch(&mut self, a: usize, b: usize, by: i64) {
        self.border[a * self.count + b] += by;
        self.border[b * self.count + a] += by;
    }

    /// Gives `cell` to region `to`.
    fn give(&mut self, cell: usize, to: usize) {
        let from = usize::from(self.owner[cell]);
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
        self.owner[cell] = to as u8;
    }

    /// Whether `cell` can leave its zone for `to`: it is not locked, the fence lets it, no border
    /// falls below its need, and its zone holds together without it. The cells of no zone may fall
    /// apart.
    fn free_to_go(&self, cell: usize, to: usize) -> bool {
        let from = usize::from(self.owner[cell]);
        if self.locked[cell] {
            return false;
        }
        if let Some(fence) = &self.fence
            && to != self.nowhere()
            && usize::from(fence[cell]) != to
        {
            return false;
        }
        let beside = self.beside(cell);
        // The sides the border with `c` loses, and with the taker those it wins.
        let holds = |c: usize| {
            let sides = |r: usize| beside.iter().filter(|&&d| d == Some(r)).count() as i64;
            let left = self.common(from, c) - sides(c) + if c == to { sides(from) } else { 0 };
            let need = self.need[from * self.count + c];
            left >= need.min(self.common(from, c))
        };
        beside.iter().flatten().all(|&c| c == from || holds(c))
            && (from == self.nowhere() || self.joined_without(cell, from))
    }

    /// Whether the cells of region `r` beside `cell` hold together around it: in one run of the cells
    /// around it, so that no way from one to another leads through `cell` alone.
    fn joined_without(&self, cell: usize, r: usize) -> bool {
        let [x, y] = self.place(cell);
        let ring = AROUND.map(|[dx, dy]| self.at(x + dx, y + dy) == Some(r));
        // A cell beside starts a run unless the one beside before it reaches it.
        let starts = |k: &usize| ring[*k] && !(ring[(k + 7) % 8] && ring[(k + 6) % 8]);
        // A whole ring has no start; the taker's cell beside breaks it.
        [0, 2, 4, 6].iter().filter(|k| starts(k)).count() == 1
    }

    /// What `cell`'s place in a border's order adds to its layer, in sixteenths of one: a smooth
    /// noise, drawn at a lattice's points and linear between them, and the cell's own.
    fn noise(&self, cell: usize) -> i64 {
        let [x, y] = self.place(cell);
        let [i, j] = [x / LATTICE, y / LATTICE];
        let [u, v] = [x % LATTICE, y % LATTICE].map(i64::from);
        let l = i64::from(LATTICE);
        let point = |i: i32, j: i32| self.drawn((j << 16 | i).cast_unsigned().into());
        let sum = (l - u) * (l - v) * point(i, j)
            + u * (l - v) * point(i + 1, j)
            + (l - u) * v * point(i, j + 1)
            + u * v * point(i + 1, j + 1);
        ((sum / (l * l) * BAYS) >> 24) + ((self.own(cell) * TEETH) >> 24)
    }

    /// The noise's draw number `k`, of 24 bits.
    fn drawn(&self, k: u64) -> i64 {
        (SplitMix64::new(self.seed ^ k).next_u64() >> 40) as i64
    }

    /// A cell's own draw.
    fn own(&self, cell: usize) -> i64 {
        self.drawn((cell as u64) << 32)
    }

    /// Whether `cell`'s own draw is odd: every second one's is.
    pub fn odd(&self, cell: usize) -> bool {
        self.own(cell) & 1 == 1
    }

    /// The flow over the borders that brings each region to `target`: per pair (a, b), a < b, one of
    /// them `free`, the cells a gives b, none 0. Of all such flows the one of the least squares, each
    /// border's depth weighed by its length, so that the land moves over as many borders as it can.
    fn flow(&self, target: &[i64], free: &[bool]) -> Vec<(usize, usize, i64)> {
        let mut edges = Vec::new();
        let mut near = alloc::vec![Vec::new(); self.count];
        for a in 0..self.count {
            for b in a + 1..self.count {
                let sides = self.common(a, b);
                if sides > 0 && (free[a] || free[b]) {
                    edges.push((a, b, sides));
                    near[a].push((b, sides));
                    near[b].push((a, sides));
                }
            }
        }
        // Each region's height, in 1/256 of a layer: a border is taken as deep as they differ.
        let mut height = alloc::vec![0i64; self.count];
        for _ in 0..SWEEPS {
            let mut change = 0;
            for (r, near) in near.iter().enumerate().filter(|(_, near)| !near.is_empty()) {
                let start = (256 * (self.size[r] - target[r]), 0);
                let (sum, of) = (near.iter()).fold(start, |(sum, of), &(b, sides)| {
                    (sum + sides * height[b], of + sides)
                });
                let new = rounded(sum, of);
                change = change.max((new - height[r]).abs());
                height[r] = new;
            }
            if change < 2 {
                break;
            }
        }
        (edges.into_iter())
            .map(|(a, b, sides)| (a, b, rounded(sides * (height[a] - height[b]), 256)))
            .filter(|&(_, _, cells)| cells != 0)
            .collect()
    }

    /// The cells of each region beside each other one, by (from, to).
    fn lines(&self) -> BTreeMap<(usize, usize), Vec<usize>> {
        let mut out: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        for (cell, &from) in self.owner.iter().enumerate() {
            let from = usize::from(from);
            let beside = self.beside(cell);
            for (k, &to) in beside.iter().enumerate() {
                if let Some(to) = to
                    && to != from
                    && !beside[..k].contains(&Some(to))
                {
                    out.entry((from, to)).or_default().push(cell);
                }
            }
        }
        out
    }

    /// A cell's place in the order a shift to `to` takes cells in.
    fn turn(&self, cell: usize, to: usize) -> Reverse<(i64, usize)> {
        let [x, y] = self.place(cell);
        let around = AROUND.iter().map(|[dx, dy]| self.at(x + dx, y + dy));
        let taken = around.filter(|&r| r == Some(to)).count() as i64;
        let layer = i64::from(self.reached[cell].1);
        Reverse((16 * layer + self.noise(cell) - TENSION * taken, cell))
    }

    /// Moves up to `count` cells of `from` to `to`, layer by layer from the `line` where they meet.
    fn shift(&mut self, (from, to): (usize, usize), count: i64, line: &[usize]) {
        self.shifts += 1;
        let mut heap = BinaryHeap::with_capacity(line.len());
        for &cell in line {
            self.reached[cell] = (self.shifts, 1);
            heap.push(self.turn(cell, to));
        }
        let mut left = count;
        while left > 0
            && let Some(Reverse((_, cell))) = heap.pop()
        {
            if usize::from(self.owner[cell]) != from
                || !self.beside(cell).contains(&Some(to))
                || !self.free_to_go(cell, to)
            {
                continue;
            }
            self.give(cell, to);
            left -= 1;
            let layer = self.reached[cell].1 + 1;
            let [x, y] = self.place(cell);
            for [dx, dy] in AROUND {
                let Some(next) = self.cell(x + dx, y + dy) else {
                    continue;
                };
                if usize::from(self.owner[next]) == from && self.beside(next).contains(&Some(to)) {
                    if self.reached[next].0 != self.shifts {
                        self.reached[next] = (self.shifts, layer);
                    }
                    heap.push(self.turn(next, to));
                }
            }
        }
    }

    /// Brings the regions to `target`, whose sum is their own, over the borders of the `free` ones:
    /// until each is within a hundredth of it, in [`ROUNDS`] rounds at most.
    // rule: RMG-ZON-015
    pub fn balance(&mut self, target: &[i64], free: &[bool]) {
        for _ in 0..ROUNDS {
            let mut both = self.size.iter().zip(target);
            if both.all(|(size, target)| 100 * (size - target).abs() <= *target) {
                return;
            }
            let mut flow = self.flow(target, free);
            // A border is in the flow once.
            let _ = sort_by_unique_key(&mut flow, |&(a, b, cells)| (Reverse(cells.abs()), a, b));
            let lines = self.lines();
            for (a, b, cells) in flow {
                let pair = if cells > 0 { (a, b) } else { (b, a) };
                self.shift(
                    pair,
                    cells.abs(),
                    lines.get(&pair).map_or(&[], Vec::as_slice),
                );
            }
        }
    }

    /// Brings each of the `free` zones to its `target` over its border with the cells of no zone alone,
    /// in two rounds.
    // rule: RMG-ZON-016
    pub fn balance_coasts(&mut self, target: &[i64], free: &[bool]) {
        let sea = self.nowhere();
        for _ in 0..2 {
            let lines = self.lines();
            for k in (0..sea).filter(|&k| free[k]) {
                let more = target[k] - self.size[k];
                let pair = if more > 0 { (sea, k) } else { (k, sea) };
                self.shift(
                    pair,
                    more.abs(),
                    lines.get(&pair).map_or(&[], Vec::as_slice),
                );
            }
        }
    }

    /// The pieces (cells beside each other) of region `r`, the largest first.
    fn pieces(&self, r: usize) -> Vec<Vec<usize>> {
        let mut seen = alloc::vec![false; self.owner.len()];
        let mut out: Vec<Vec<usize>> = Vec::new();
        for start in 0..self.owner.len() {
            if seen[start] || usize::from(self.owner[start]) != r {
                continue;
            }
            seen[start] = true;
            let mut piece = alloc::vec![start];
            let mut k = 0;
            while k < piece.len() {
                for next in self.next_to(piece[k]) {
                    if !seen[next] && usize::from(self.owner[next]) == r {
                        seen[next] = true;
                        piece.push(next);
                    }
                }
                k += 1;
            }
            out.push(piece);
        }
        // A cell is in one piece.
        let _ = sort_by_unique_key(&mut out, |p| (Reverse(p.len()), p[0]));
        out
    }

    /// Makes every region whole: each piece of a zone but its largest, and each piece of the cells of
    /// no zone without one of the `rock` points, goes to the region it has its longest border with.
    /// First a zone without a cell takes the nearest such piece of no zone to its centre (`centres`:
    /// the level's template zones).
    // rule: RMG-ZON-015
    pub fn tidy(&mut self, rock: &[[i32; 2]], centres: &[(usize, [i32; 2])]) {
        let nowhere = self.nowhere();
        for r in 0..nowhere {
            for piece in self.pieces(r).into_iter().skip(1) {
                self.hand_on(piece, r);
            }
        }
        let mut is_rock = alloc::vec![false; self.owner.len()];
        for cell in rock.iter().filter_map(|&[x, y]| self.cell(x, y)) {
            is_rock[cell] = true;
        }
        let mut pockets = self.pieces(nowhere);
        pockets.retain(|p| !p.iter().any(|&c| is_rock[c]));
        for &(zone, [x, y]) in centres {
            if self.size[zone] > 0 {
                continue;
            }
            let far = |cell: &usize| {
                let [u, v] = self.place(*cell);
                (u - x).pow(2) + (v - y).pow(2)
            };
            let nearest = (pockets.iter().enumerate()).min_by_key(|(_, p)| p.iter().map(far).min());
            if let Some((k, _)) = nearest {
                for cell in pockets.remove(k) {
                    self.give(cell, zone);
                }
            }
        }
        for piece in pockets {
            self.hand_on(piece, nowhere);
        }
    }

    /// Gives the cells of `piece`, of region `r`, to the region beside them with the longest border.
    fn hand_on(&mut self, piece: Vec<usize>, r: usize) {
        let mut sides = alloc::vec![0u32; self.count];
        for &cell in &piece {
            for near in self.beside(cell).into_iter().flatten().filter(|&b| b != r) {
                sides[near] += 1;
            }
        }
        let most = (0..self.count).max_by_key(|&k| (sides[k], Reverse(k)));
        if let Some(to) = most.filter(|&k| sides[k] > 0) {
            for cell in piece {
                self.give(cell, to);
            }
        }
    }

    /// Leaves each zone its largest piece alone, the others to the cells of no zone.
    // rule: RMG-ZON-016
    pub fn drown_islets(&mut self) {
        let nowhere = self.nowhere();
        for zone in 0..nowhere {
            for cell in self.pieces(zone).into_iter().skip(1).flatten() {
                self.give(cell, nowhere);
            }
        }
    }

    /// Per cell its steps from cell to cell beside it to region `from`'s cells, [`FAR`] beyond
    /// [`GAP`] + [`WIDER`].
    fn steps(&self, from: usize) -> Vec<u32> {
        let mut out = alloc::vec![FAR; self.owner.len()];
        let mut queue = VecDeque::new();
        for (cell, &owner) in self.owner.iter().enumerate() {
            if usize::from(owner) == from {
                out[cell] = 0;
                queue.push_back(cell);
            }
        }
        while let Some(cell) = queue.pop_front() {
            let next = out[cell] + 1;
            if next > GAP + WIDER {
                break;
            }
            for near in self.next_to(cell) {
                if out[near] == FAR {
                    out[near] = next;
                    queue.push_back(near);
                }
            }
        }
        out
    }

    fn kept(&self) -> Kept {
        Kept(self.owner.clone(), self.size.clone(), self.border.clone())
    }

    fn back(&mut self, kept: Kept) {
        Kept(self.owner, self.size, self.border) = kept;
    }

    /// After cells went to `taker`: what that cut off another zone goes to its neighbours. Whether the
    /// change may stand: it left the taker whole, took no zone's last cell nor cut an eighth of one
    /// or ground kept for a gate off, and no border is short of what `kept` had of its need.
    fn settled(&mut self, taker: usize, kept: &Kept) -> bool {
        // By the cells, not the sizes: a zone can win from another's piece as much as it lost.
        let mut lost = alloc::vec![false; self.count];
        for (&was, &is) in kept.0.iter().zip(&self.owner) {
            lost[usize::from(was)] |= was != is;
        }
        for r in (0..self.nowhere()).filter(|&r| lost[r]) {
            let mut pieces = self.pieces(r).into_iter();
            let Some(main) = pieces.next() else {
                return false;
            };
            if 8 * pieces.as_slice().iter().map(Vec::len).sum::<usize>() > main.len() {
                return false;
            }
            for piece in pieces {
                if piece.iter().any(|&cell| self.locked[cell]) {
                    return false;
                }
                self.hand_on(piece, r);
            }
        }
        let mut borders = self.border.iter().zip(&self.need).zip(&kept.2);
        borders.all(|((now, need), before)| now >= need.min(before))
            && self.pieces(taker).len() == 1
    }

    /// Keeps `cells` their regions'.
    fn lock(&mut self, cells: &[usize]) {
        for &cell in cells {
            self.locked[cell] = true;
        }
    }
}

/// Gives zone `a` of the level `p` and zone `b` of the level `q` `room` cells one above the other,
/// where a gate can join them: both take the ground between them, by the steps to both. Nothing
/// changes where they lie more than [`GAP`] apart, the room is not found within [`WIDER`] steps more,
/// or it would cost another zone or an earlier gate too much ([`Regions::settled`]). The ground's
/// middle, `room` cells of it, is then kept theirs. Whether they have it.
// rule: RMG-ZON-017
pub(super) fn share_ground(
    (p, a): (&mut Regions, usize),
    (q, b): (&mut Regions, usize),
    room: usize,
) -> bool {
    let (from_a, from_b) = (p.steps(a), q.steps(b));
    let steps: Vec<u32> = (from_a.iter().zip(&from_b))
        .map(|(a, b)| a.saturating_add(*b))
        .collect();
    let mut ground = steps.iter().filter(|&&s| s == 0).count();
    if ground < room {
        let least = steps.iter().copied().min().unwrap_or(FAR);
        if least > GAP {
            return false;
        }
        let kept = [p.kept(), q.kept()];
        for wide in least.max(1)..=GAP + WIDER {
            for cell in (0..steps.len()).filter(|&c| steps[c] == wide) {
                let (near_a, near_b) = (from_a[cell] == 0, from_b[cell] == 0);
                if (!near_a && p.locked[cell]) || (!near_b && q.locked[cell]) {
                    continue;
                }
                if !near_a {
                    p.give(cell, a);
                }
                if !near_b {
                    q.give(cell, b);
                }
                ground += 1;
            }
            if ground >= room {
                break;
            }
        }
        let [kept_p, kept_q] = kept;
        if ground < room || !p.settled(a, &kept_p) || !q.settled(b, &kept_q) {
            p.back(kept_p);
            q.back(kept_q);
            return false;
        }
    }
    let mut both: Vec<usize> = (0..steps.len())
        .filter(|&c| usize::from(p.owner[c]) == a && usize::from(q.owner[c]) == b)
        .collect();
    let n = both.len() as i64;
    let [x, y] = both.iter().fold([0; 2], |[x, y], &c| {
        let [u, v] = p.place(c).map(i64::from);
        [x + u, y + v]
    });
    let _ = sort_by_unique_key(&mut both, |&c| {
        let [u, v] = p.place(c).map(i64::from);
        ((n * u - x).pow(2) + (n * v - y).pow(2), c)
    });
    both.truncate(room);
    p.lock(&both);
    q.lock(&both);
    true
}

#[cfg(test)]
mod tests;
