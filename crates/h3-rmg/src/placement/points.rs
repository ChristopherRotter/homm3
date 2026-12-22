//! Step 2's added points as the model takes them: eight around each zone on level 1 and, with
//! water, on level 0, each kept unless it lies off the map or too near a zone; those of level 0
//! are water zones and keep off each other too (RMG-ZON-010, -011).

use alloc::vec::Vec;

use super::cut::Site;
use super::problem::{Layout, Problem, UNIT};

/// The points a zone gets at most.
pub const AROUND: usize = 8;

/// One of the points around a zone, from the right one on, counterclockwise as step 2 adds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    at: [i32; 2],
    /// A zone it is too near to: [`FREE`] when there is none, [`OFF`] when it lies off the map.
    blocker: u8,
    /// Whether step 2 keeps it.
    kept: bool,
}

/// No zone's index: a template has at most 127.
const FREE: u8 = u8::MAX;
const OFF: u8 = u8::MAX - 1;

/// Whether a point of a zone of `size` cells at `p` is too near to a zone at `o` of base `base`
/// (template units, RMG-QUIRK-14; a water zone's its size): nearer than 0.8 of both.
// rule: RMG-ZON-010
fn blocks(o: [i32; 2], base: i32, p: [i32; 2], size: i32) -> bool {
    let [dx, dy] = [0, 1].map(|k| i64::from(o[k] - p[k]));
    // At most 25 × 2^34.4 and (2^10.6)² × 2^20.
    let apart = i64::from((base + size) * UNIT);
    25 * (dx * dx + dy * dy) < 16 * apart * apart
}

/// Puts the eight points around a zone at `at` of `size` cells, two sizes off: a point off the map
/// stays when the one half-way does not lie off it. A blocker stays for now: a zone moved a little
/// often keeps it.
// rule: RMG-ZON-010
fn put_around(points: &mut [Point], at: [i32; 2], size: i32, side: i32) {
    // Half the way straight, and half the way on a diagonal: 256 / √2 is 11 585 / 64.
    let (straight, diagonal) = (size * UNIT, (size * 11_585 + 32) / 64);
    let ways = [
        [straight, 0],
        [diagonal, diagonal],
        [0, straight],
        [-diagonal, diagonal],
        [-straight, 0],
        [-diagonal, -diagonal],
        [0, -straight],
        [diagonal, -diagonal],
    ];
    let on = |half: i32, p: i32| (p >= 0 || half >= 0) && (p < side || half < side);
    for (point, [dx, dy]) in points.iter_mut().zip(ways) {
        let half = [at[0] + dx, at[1] + dy];
        point.at = [half[0] + dx, half[1] + dy];
        if !on(half[0], point.at[0]) || !on(half[1], point.at[1]) {
            point.blocker = OFF;
        } else if point.blocker == OFF {
            point.blocker = FREE;
        }
        point.kept = false;
    }
}

/// Zones as the points see them: where each stands and its size.
#[derive(Debug, Clone, Copy)]
pub struct Zones<'a> {
    /// Their positions and levels.
    pub layout: &'a Layout,
    /// Their sizes, in cells.
    pub sizes: &'a [i32],
}

/// A zone that keeps points off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Guard {
    at: [i32; 2],
    base: i32,
    id: u8,
}

/// The points of a layout.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Points {
    /// Eight a zone, also where step 2 adds none (none kept there).
    all: Vec<Point>,
    /// A level's zones, and those of them that moved.
    zones: Vec<Guard>,
    moved: Vec<Guard>,
    /// Level 0's kept points and their sizes, while they are chosen.
    waters: Vec<([i32; 2], i32)>,
}

impl Points {
    /// None yet, for `zones` zones.
    pub fn new(zones: usize) -> Self {
        Self {
            all: alloc::vec![Point { at: [0; 2], blocker: OFF, kept: false }; zones * AROUND],
            zones: Vec::new(),
            moved: Vec::new(),
            waters: Vec::new(),
        }
    }

    /// Takes `other` without a new allocation.
    pub fn copy_from(&mut self, other: &Self) {
        self.all.clone_from(&other.all);
    }

    /// The kept point of site `id`, `zones` the number of zones, whose ids come first.
    pub fn get(&self, id: u16, zones: usize) -> Option<Site> {
        let point = self.all[usize::from(id) - zones];
        point.kept.then_some(Site { id, at: point.at })
    }

    /// Zone `k`'s kept points.
    pub fn of(&self, k: usize, zones: usize) -> impl Iterator<Item = Site> + '_ {
        (k * AROUND..(k + 1) * AROUND).filter_map(move |i| self.get((zones + i) as u16, zones))
    }

    /// The points once the zones in `moved` (a bit each) stand where `now` has them. `levels`: those
    /// a moved zone left or came to.
    // rule: RMG-ZON-010, RMG-ZON-011
    pub fn update(&mut self, problem: &Problem, now: Zones<'_>, moved: u128, levels: [bool; 2]) {
        let is_moved = |k: usize| moved >> k & 1 != 0;
        for level in [0, 1].into_iter().filter(|&l| levels[usize::from(l)]) {
            let on = || (0..problem.zones()).filter(|&k| now.layout.level[k] == level);
            let zone = |k: usize| Guard {
                at: now.layout.at[k],
                base: problem.base[k],
                id: k as u8,
            };
            self.zones.clear();
            self.zones.extend(on().map(zone));
            self.moved.clear();
            self.moved.extend(on().filter(|&k| is_moved(k)).map(zone));
            for k in on() {
                let (at, size) = (now.layout.at[k], now.sizes[k]);
                let points = &mut self.all[k * AROUND..(k + 1) * AROUND];
                let own = is_moved(k);
                if own {
                    put_around(points, at, size, problem.side);
                }
                if !problem.has_points(level) {
                    continue;
                }
                for p in points {
                    let last = p.blocker;
                    let held = last < OFF;
                    if last == OFF || (!own && held && !is_moved(usize::from(last))) {
                        continue;
                    }
                    let near = |z: &&Guard| blocks(z.at, z.base, p.at, size);
                    // A blocker that still blocks stays; without one, only a moved zone can be one.
                    let still = self
                        .zones
                        .iter()
                        .find(|z| held && z.id == last)
                        .filter(near);
                    let among = if own || held {
                        &self.zones
                    } else {
                        &self.moved
                    };
                    let found = still.or_else(|| among.iter().find(near));
                    p.blocker = found.map_or(FREE, |z| z.id);
                }
            }
            if problem.has_points(level) {
                self.keep(now, level);
            }
        }
    }

    /// Which of `level`'s points step 2 keeps, in its order.
    // rule: RMG-ZON-011
    fn keep(&mut self, zones: Zones<'_>, level: u8) {
        self.waters.clear();
        let own = self.all.chunks_exact_mut(AROUND).zip(&zones.layout.level);
        for ((points, _), &size) in own.zip(zones.sizes).filter(|((_, l), _)| **l == level) {
            for p in points {
                let free = |&(o, other): &([i32; 2], i32)| !blocks(o, other, p.at, size);
                p.kept = p.blocker == FREE && self.waters.iter().all(free);
                // The underground's points are no zones: the next ones do not keep off them.
                if p.kept && level == 0 {
                    self.waters.push((p.at, size));
                }
            }
        }
    }
}
