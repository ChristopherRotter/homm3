//! A finished map as the look's measure reads it ([`LookScene`], RMG-AIM-040), and one level's
//! statistics from it ([`Ground`], RMG-AIM-041 to -046).

use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec;
use alloc::vec::Vec;

use super::course::{Course, part};
use super::{LOOK_STATISTICS, LookStatistic, LookValues};
use crate::cells::{Cell, Cells};
use crate::objects::Objects;
use crate::settings::{MapSize, Settings, Water};

/// Water's and rock's land types; below them the lands.
const WATER: u8 = 8;
const ROCK: u8 = 9;

/// A part of the open ground of fewer cells is a pocket.
const POCKET: u32 = 40;
/// The side of a window, and the land a window needs to count: half of it.
const WINDOW: usize = 12;
const WINDOW_LAND: u32 = 72;
/// A level whose water is at most a hundredth has a pond, whose coast says nothing.
const POND: u32 = 100;

/// What an object is to the eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookKind {
    /// Trees, mountains, lakes, reefs: step 13's.
    Obstacle,
    /// A wandering monster.
    Guard,
    /// What a hero goes for: treasures, artifacts, the buildings visited.
    Goal,
    /// Towns, mines, dwellings, and the ways between zones.
    Other,
}

impl LookKind {
    /// The kind of an object class (`objects.txt`).
    // rule: RMG-AIM-040
    pub const fn of(class: u32) -> Self {
        match class {
            // Step 13's classes and the editor's other scenery.
            114..=161 | 165..=211 => Self::Obstacle,
            54 | 71..=75 | 162..=164 => Self::Guard,
            8..=10 | 17..=20 | 43..=45 | 53 | 77 | 87 | 98 | 103 | 212 | 216..=218 | 220 => {
                Self::Other
            }
            _ => Self::Goal,
        }
    }
}

/// An object of a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookThing {
    /// What it is.
    pub kind: LookKind,
    /// Its picture: any number that two objects share only when they look the same.
    pub picture: u32,
    /// The cell it is entered at, by its index on its level.
    pub entrance: Option<u32>,
}

/// One level of a scene, row by row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookLevel {
    /// The land types: 8 water, 9 rock, below 8 the lands.
    pub land: Vec<u8>,
    /// The zones; one number everywhere where they are not known.
    pub zone: Vec<u8>,
    /// The roads.
    pub road: Vec<bool>,
    /// The objects.
    pub things: Vec<LookThing>,
    /// Every cell an object blocks or is entered at, with the object, each pair once.
    pub on: Vec<(u32, u32)>,
}

/// What the look is measured on: a map's ground and objects, whoever made it: the generator, or
/// the lab, which spoils maps and reads map files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookScene {
    /// The map's size: each level's lists hold its square of cells.
    pub size: MapSize,
    /// Its water, drawn.
    pub water: Water,
    /// The surface, then the underground.
    pub levels: Vec<LookLevel>,
}

impl LookScene {
    /// The scene of a map of `settings` finished: its `cells`, and the `objects` on them.
    // rule: RMG-AIM-040
    pub(crate) fn new(settings: &Settings, cells: &Cells, objects: &Objects) -> Self {
        let Settings { size, water, .. } = *settings;
        let area = size.side().pow(2).cast_unsigned() as usize;
        let level = |(z, level): (usize, &[Cell])| {
            // Per placed object its number on this level.
            let mut number = BTreeMap::new();
            let (mut things, mut on) = (Vec::new(), Vec::new());
            for i in 0..level.len() {
                let here = cells.objects_of(z * area + i).iter();
                let placed = |&k: &u32| objects.placed().get(k as usize).map(|o| (k, o));
                for (object, o) in here.filter_map(placed) {
                    let thing = *number.entry(object).or_insert_with(|| {
                        things.push(LookThing {
                            kind: LookKind::of(o.class),
                            picture: o.template as u32,
                            entrance: None,
                        });
                        things.len() - 1
                    });
                    let [x, y, _] = o.position;
                    let shape = objects.prototypes().get(o.prototype).map(|p| &p.shape);
                    let [left, up] = shape.map_or([0, 0], |s| s.entrance);
                    if cells.index(x - left, y - up, z as i32) == Some(z * area + i) {
                        things[thing].entrance = Some(i as u32);
                    }
                    on.push((i as u32, thing as u32));
                }
            }
            LookLevel {
                land: level.iter().map(|c| c.land() as u8).collect(),
                zone: level.iter().map(Cell::zone_byte).collect(),
                road: level.iter().map(|c| c.road() > 0).collect(),
                things,
                on,
            }
        };
        let levels = cells.cells().chunks(area).enumerate().map(level);
        Self {
            size,
            water,
            levels: levels.collect(),
        }
    }
}

/// The cells around `i` on a level of side `n`, in turn from the one above; none off the level.
fn ring(n: usize, i: usize) -> [Option<usize>; 8] {
    let (x, y) = (i % n, i / n);
    let (left, right, up, down) = (x > 0, x + 1 < n, y > 0, y + 1 < n);
    [
        up.then(|| i - n),
        (up && right).then(|| i - n + 1),
        right.then(|| i + 1),
        (down && right).then(|| i + n + 1),
        down.then(|| i + n),
        (down && left).then(|| i + n - 1),
        left.then(|| i - 1),
        (up && left).then(|| i - n - 1),
    ]
}

/// Those beside it.
fn beside(n: usize, i: usize) -> impl Iterator<Item = usize> {
    ring(n, i).into_iter().step_by(2).flatten()
}

/// How many of `mask` are set.
fn count(mask: &[bool]) -> u32 {
    mask.iter().map(|&m| u32::from(m)).sum()
}

/// `value` for ten thousand of `of`, half up; none of nothing.
fn rate(value: u32, of: u32) -> Option<u32> {
    let value = u64::from(value) * 10_000 + u64::from(of / 2);
    let rate = value.checked_div(of.into())?;
    Some(u32::try_from(rate).unwrap_or(u32::MAX))
}

/// A level under the measure.
pub(super) struct Ground<'a> {
    n: usize,
    level: &'a LookLevel,
    /// Land: neither water nor rock.
    land: Vec<bool>,
    /// The cells of land.
    lands: u32,
    /// Blocked by an obstacle and nothing else, or rock.
    wall: Vec<bool>,
    /// Land without a wall, the objects' cells among it.
    open: Vec<bool>,
    /// Per cell another object on it.
    object: Vec<Option<u32>>,
    values: LookValues,
}

impl<'a> Ground<'a> {
    // rule: RMG-AIM-040
    fn new(n: usize, level: &'a LookLevel) -> Self {
        let mut wall: Vec<bool> = level.land.iter().map(|&l| l == ROCK).collect();
        let mut object = vec![None; wall.len()];
        for &(cell, thing) in &level.on {
            let i = cell as usize;
            match level.things[thing as usize].kind {
                LookKind::Obstacle => wall[i] |= level.land[i] != WATER,
                _ => object[i] = Some(thing),
            }
        }
        for (wall, object) in wall.iter_mut().zip(&object) {
            *wall &= object.is_none();
        }
        let land: Vec<bool> = level.land.iter().map(|&l| l < WATER).collect();
        let open = land.iter().zip(&wall).map(|(&l, &w)| l && !w).collect();
        Self {
            n,
            level,
            lands: count(&land),
            land,
            wall,
            open,
            object,
            values: [None; LOOK_STATISTICS],
        }
    }

    /// The statistics of the level, the surface's or the underground's.
    pub(super) fn measure(n: usize, level: &'a LookLevel, surface: bool) -> LookValues {
        let mut ground = Self::new(n, level);
        ground.widths();
        ground.pockets();
        ground.windows();
        ground.borders();
        ground.obstacles();
        ground.objects();
        ground.roads();
        if surface {
            ground.sea();
        }
        ground.values
    }

    const fn put(&mut self, statistic: LookStatistic, value: Option<u32>) {
        self.values[statistic as usize] = value;
    }

    /// How dense the walls are, and how wide the ground between them: the open squares of two,
    /// three and seven cells, by their lower right corners, and the greatest.
    // rule: RMG-AIM-041
    fn widths(&mut self) {
        let n = self.n;
        let walls = (0..self.wall.len()).filter(|&i| self.wall[i] && self.land[i]);
        let walls = walls.count() as u32;
        self.put(LookStatistic::Density, part(walls, self.lands));
        // Per cell the greatest open square whose lower right corner it is; a row and a column of
        // none before the first.
        let m = n + 1;
        let mut squares = vec![0_u32; m * m];
        let (mut of, mut most) = ([0; 3], 0);
        for i in (0..self.open.len()).filter(|&i| self.open[i]) {
            let k = (i / n + 1) * m + i % n + 1;
            let square = 1 + squares[k - 1].min(squares[k - m]).min(squares[k - m - 1]);
            squares[k] = square;
            most = most.max(square);
            for (count, least) in of.iter_mut().zip([2, 3, 7]) {
                *count += u32::from(square >= least);
            }
        }
        let opens = count(&self.open);
        self.put(LookStatistic::Width2, part(of[0], opens));
        self.put(LookStatistic::Width3, part(of[1], opens));
        self.put(LookStatistic::Width7, part(of[2], opens));
        self.put(LookStatistic::Widest, (opens > 0).then_some(most));
    }

    /// The open ground cut off from the rest: its parts, cells that touch by a side or a corner,
    /// of fewer than [`POCKET`] cells.
    // rule: RMG-AIM-041
    fn pockets(&mut self) {
        let (mut seen, mut stack) = (vec![false; self.open.len()], Vec::new());
        let (mut small, mut opens) = (0, 0);
        for first in 0..self.open.len() {
            if !self.open[first] || seen[first] {
                continue;
            }
            seen[first] = true;
            stack.push(first);
            let mut size = 0;
            while let Some(i) = stack.pop() {
                size += 1;
                for k in ring(self.n, i).into_iter().flatten() {
                    if self.open[k] && !seen[k] {
                        seen[k] = true;
                        stack.push(k);
                    }
                }
            }
            opens += size;
            small += if size < POCKET { size } else { 0 };
        }
        self.put(LookStatistic::Pockets, part(small, opens));
    }

    /// How unevenly the walls lie: over windows of [`WINDOW`] cells square, at least half land,
    /// the least dense one, the least broken and the most broken one, by the walls' sides
    /// against open ground. A map spoiled in one place shows here.
    // rule: RMG-AIM-041
    fn windows(&mut self) {
        let across = self.n.div_ceil(WINDOW);
        let mut windows = vec![[0_u32; 3]; across * across];
        for i in 0..self.wall.len() {
            let window = i / self.n / WINDOW * across + i % self.n / WINDOW;
            let [lands, walls, sides] = &mut windows[window];
            *lands += u32::from(self.land[i]);
            if self.wall[i] {
                *walls += u32::from(self.land[i]);
                *sides += beside(self.n, i).filter(|&k| self.open[k]).count() as u32;
            }
        }
        let kept = || windows.iter().filter(|w| w[0] >= WINDOW_LAND);
        let sparsest = kept().filter_map(|w| part(w[1], w[0])).min();
        let broken = || kept().filter_map(|w| rate(w[2], w[0]));
        let (least, most) = (broken().min(), broken().max());
        self.put(LookStatistic::Sparsest, sparsest);
        self.put(LookStatistic::LeastBroken, least);
        self.put(LookStatistic::MostBroken, most);
    }

    /// The zones' borders and those between two lands.
    // rule: RMG-AIM-042
    fn borders(&mut self) {
        let level = self.level;
        let zones = Course::new(self.n, |i| Some(level.zone[i]));
        let lands = Course::new(self.n, |i| Some(level.land[i]).filter(|&l| l != WATER));
        self.put(LookStatistic::ZonesTeeth, zones.toothed());
        self.put(LookStatistic::LandsTurns, lands.turning());
        self.put(LookStatistic::LandsTeeth, lands.toothed());
    }

    /// The obstacles on land: how many there are, how much of them is of one cell, and how often
    /// two on one land have the same picture.
    // rule: RMG-AIM-043
    fn obstacles(&mut self) {
        let things = &self.level.things;
        // Per object its cells, and the land under the first of them.
        let mut of = vec![(0_u32, 0_u8); things.len()];
        for &(cell, thing) in &self.level.on {
            let (cells, land) = &mut of[thing as usize];
            if *cells == 0 {
                *land = self.level.land[cell as usize];
            }
            *cells += 1;
        }
        let (mut all, mut covered, mut small) = (0, 0, 0);
        let mut lands: BTreeMap<u8, u64> = BTreeMap::new();
        let mut pictures: BTreeMap<(u8, u32), u64> = BTreeMap::new();
        for (thing, &(cells, land)) in things.iter().zip(&of) {
            if thing.kind == LookKind::Obstacle && cells > 0 && land != WATER {
                all += 1;
                covered += cells;
                small += u32::from(cells == 1);
                *lands.entry(land).or_default() += 1;
                *pictures.entry((land, thing.picture)).or_default() += 1;
            }
        }
        let pairs = |n: &u64| u128::from(n * (n - 1));
        let same: u128 = pictures.values().map(pairs).sum();
        let of: u128 = lands.values().map(pairs).sum();
        let same = (of > 0).then(|| crate::objective::share(same, of));
        self.put(LookStatistic::Obstacles, rate(all, self.lands));
        self.put(LookStatistic::SmallObstacles, part(small, covered));
        self.put(LookStatistic::SamePicture, same);
    }

    /// The other objects: which stand against a wall, and which guards stand alone, no other
    /// object beside them.
    // rule: RMG-AIM-044
    fn objects(&mut self) {
        let things = &self.level.things;
        let mut backed = vec![false; things.len()];
        let mut beset = backed.clone();
        for &(cell, thing) in &self.level.on {
            if things[thing as usize].kind == LookKind::Obstacle {
                continue;
            }
            for k in ring(self.n, cell as usize).into_iter().flatten() {
                backed[thing as usize] |= self.wall[k];
                beset[thing as usize] |= self.object[k].is_some_and(|o| o != thing);
            }
        }
        let (mut objects, mut against, mut guards, mut alone) = (0, 0, 0, 0);
        for ((thing, &backed), &beset) in things.iter().zip(&backed).zip(&beset) {
            if thing.kind != LookKind::Obstacle {
                objects += 1;
                against += u32::from(backed);
                let guard = thing.kind == LookKind::Guard;
                guards += u32::from(guard);
                alone += u32::from(guard && !beset);
            }
        }
        self.put(LookStatistic::Backed, part(against, objects));
        self.put(LookStatistic::LoneGuards, part(alone, guards));
    }

    /// The roads: how many there are, how much of them is an end or a bend, and how far from one
    /// the median goal lies, in cells.
    // rule: RMG-AIM-045
    fn roads(&mut self) {
        let road = &self.level.road;
        let (mut cells, mut ends, mut bends) = (0, 0, 0);
        let mut far = vec![u32::MAX; road.len()];
        let mut queue = VecDeque::new();
        for i in (0..road.len()).filter(|&i| road[i]) {
            // The cells around, a bit each in turn: how many roads leave this cell, and whether
            // two of them lie opposite each other.
            let around = ring(self.n, i).into_iter().enumerate();
            let around = around.filter(|&(_, k)| k.is_some_and(|k| road[k]));
            let around = around.fold(0_u8, |bits, (k, _)| bits | 1 << k);
            let arms = (around & !around.rotate_left(1)).count_ones();
            cells += 1;
            ends += u32::from(around.count_ones() <= 1);
            bends += u32::from(arms == 2 && around & around.rotate_left(4) == 0);
            far[i] = 0;
            queue.push_back(i);
        }
        while let Some(i) = queue.pop_front() {
            for k in ring(self.n, i).into_iter().flatten() {
                if far[k] == u32::MAX {
                    far[k] = far[i] + 1;
                    queue.push_back(k);
                }
            }
        }
        let goals = self.level.things.iter();
        let goals = goals.filter(|t| t.kind == LookKind::Goal);
        let goals = goals.filter_map(|t| t.entrance);
        let goals = goals.filter_map(|entrance| far.get(entrance as usize));
        let mut at: BTreeMap<u32, u32> = BTreeMap::new();
        goals.for_each(|&d| *at.entry(d).or_default() += 1);
        let half = at.values().sum::<u32>() / 2;
        let mut passed = 0;
        let median = at.iter().find(|&(_, &goals)| {
            passed += goals;
            passed > half
        });
        let median = median.map(|(&d, _)| d).filter(|_| cells > 0);
        self.put(LookStatistic::Roads, rate(cells, self.lands));
        self.put(LookStatistic::RoadEnds, part(ends, cells));
        self.put(LookStatistic::RoadBends, part(bends, cells));
        self.put(LookStatistic::GoalsToRoad, median);
    }

    /// The sea: its share of the level and, for more than a pond, its coast's course and its
    /// *rim*, how much of the map's edge is water with land right behind it.
    // rule: RMG-AIM-046
    fn sea(&mut self) {
        let (n, land) = (self.n, &self.level.land);
        let area = land.len() as u32;
        let sea = land.iter().filter(|&&l| l == WATER).count() as u32;
        self.put(LookStatistic::Sea, part(sea, area));
        if sea <= area / POND {
            return;
        }
        let coast = Course::new(n, |i| {
            (land[i] != ROCK).then_some(u8::from(land[i] == WATER))
        });
        let last = n - 1;
        // The next cell inwards from one on the edge.
        let inwards = |v: usize| v.clamp(1, last - 1);
        let edge = (0..n * n).filter(|i| i % n % last == 0 || i / n % last == 0);
        let rim = edge.filter(|&i| {
            let behind = inwards(i / n) * n + inwards(i % n);
            land[i] == WATER && land[behind] != WATER
        });
        let rim = rim.count() as u32;
        self.put(LookStatistic::CoastTeeth, coast.toothed());
        self.put(LookStatistic::CoastStraight, coast.drawn_out());
        self.put(LookStatistic::Rim, part(rim, 4 * last as u32));
    }
}

#[cfg(test)]
mod tests;
