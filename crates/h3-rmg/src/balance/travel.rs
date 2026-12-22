//! How soon each start's heroes stand on every cell of a finished map (RMG-AIM-020): one
//! least-time flood per start over the cells the game lets a hero walk or sail, priced as the
//! game prices steps, a guarded cell opening only once the armies have grown to its guard.
//!
//! Time is one number, movement points since the start's first day ([`Pace::day`] a day), so a
//! long way and a strong guard weigh against each other in days. The model is a player's best
//! case: every place is walked to straight, by whichever hero, the army at full strength. It is
//! the same best case for every start, and the starts are only ever compared.

#[cfg(feature = "lab")]
use alloc::collections::BTreeSet;
use alloc::collections::{BTreeMap, BinaryHeap};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

use crate::cells::{Cell, Cells, ENTRANCE};
use crate::objects::{BORDER_GUARDS, MONSTERS, NEIGHBOURS, Objects, TENTS};
use crate::painter::{ROCK, WATER};
use crate::plan::around;

/// The time of a place no hero ever reaches.
pub const NEVER: u32 = u32::MAX;

/// The days of a week.
pub(super) const WEEK: u32 = 7;

/// The Keymaster colours.
const COLOURS: usize = 8;

/// The classes a hero is carried away from: a one-way monolith's entrance and exit, a two-way
/// monolith, a subterranean gate.
const ENTRY: u32 = 43;
const EXIT: u32 = 44;
const TWO_WAY: u32 = 45;
const GATE: u32 = 103;

/// The shipyards' class.
const SHIPYARD: u32 = 87;

/// Where a shipyard's boat lies: the first of these from its entrance that is open water
/// (ADV-SHY-001).
const BOATS: [[i32; 2]; 12] = [
    [-2, 0],
    [2, 0],
    [-2, 1],
    [2, 1],
    [-1, 1],
    [1, 1],
    [0, 1],
    [-2, -1],
    [2, -1],
    [-1, -1],
    [1, -1],
    [0, -1],
];

/// How heroes travel and how armies grow: what a preset may set of the travel model. The default
/// is the game's prices (ADV-MOV-001, -003, -004) and E30's estimate of the armies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// The movement points of a day, on land and at sea.
    pub day: u32,
    /// A straight step's price from each land terrain, dirt 0 to lava 7.
    pub land: [u32; 8],
    /// The same from water, by boat.
    pub water: u32,
    /// The same from a road onto a road, by the road's type: dirt, gravel, cobblestone.
    pub roads: [u32; 3],
    /// The same from the terrain the start's town is at home on.
    pub native: u32,
    /// The steps an object picked up on the way costs: the visit from beside it and the step onto
    /// its cell (ADV-OBJ-003).
    pub pickup: u32,
    /// Whether heroes buy boats at shipyards; without them the water parts the land.
    pub boats: bool,
    /// Each town type's home terrain, Castle to Conflux.
    pub homes: [u32; 9],
    /// The strongest guard (its count times its AI value) an army beats at a fair loss on the
    /// first day and after one, two, three and four weeks. Between them it grows evenly, after
    /// the fourth as in the fourth.
    pub beats: [u32; 5],
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            day: 1_560,
            land: [100, 150, 100, 150, 175, 125, 100, 100],
            water: 100,
            roads: [75, 65, 50],
            native: 100,
            pickup: 2,
            boats: true,
            homes: [2, 2, 3, 7, 0, 6, 5, 4, 2],
            beats: [1_500, 6_000, 15_000, 30_000, 50_000],
        }
    }
}

impl Pace {
    /// `days` in movement points.
    pub const fn days(&self, days: u32) -> u32 {
        self.day.saturating_mul(days)
    }

    /// The time an army beats a guard of `strength` ([`Pace::beats`]); [`NEVER`] when the armies
    /// stop growing before.
    // rule: RMG-AIM-020
    pub fn beaten(&self, strength: u32) -> u32 {
        let [first, _, _, third, last] = self.beats;
        if strength <= first {
            return 0;
        }
        let spans = self.beats.windows(2).map(|w| (w[0], w[1])).zip(0u64..);
        let after = (last, last.saturating_add(last.saturating_sub(third)));
        let ((from, to), weeks) = spans
            .into_iter()
            .find(|&((_, to), _)| strength <= to)
            .unwrap_or((after, 4));
        let week = u64::from(self.days(WEEK));
        let grown = u64::from(strength.saturating_sub(from));
        (grown * week)
            .checked_div(u64::from(to.saturating_sub(from)))
            .and_then(|time| u32::try_from(weeks * week + time).ok())
            .unwrap_or(NEVER)
    }

    /// The first moment of the day after `time`, a day's end being it already: boarding and
    /// landing take the day's rest (ADV-SEA-002, -003).
    fn morning(&self, time: u32) -> u32 {
        time.div_ceil(self.day.max(1)).saturating_mul(self.day)
    }
}

/// ⌊a straight step's price × √2⌋ (ADV-MOV-005): exact for every price under 100 000.
const fn diagonal(straight: u32) -> u32 {
    (straight as u64 * 141_421 / 100_000) as u32
}

/// A cell a hero may stand on.
const WALK: u8 = 1;
/// It is water: a boat's.
const SEA: u8 = 1 << 1;
/// Its object is not entered from above nor left upward (ADV-OBJ-004).
const NARROW: u8 = 1 << 2;
/// Its object is picked up from beside it, then the cell entered: two steps (ADV-OBJ-003).
const TWICE: u8 = 1 << 3;
/// An object is visited from it: no boat lands on it (ADV-SEA-003).
const HELD: u8 = 1 << 4;

/// What a cell's object does to a hero besides being visited.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Door {
    /// A teleporter: the exits (their indices in [`Land::exits`]) it leads to; none, and the hero
    /// walks on.
    Jump(Vec<usize>),
    /// A shipyard: its boat's cell.
    Boat(usize),
    /// A Keymaster's Tent, by its colour.
    Tent(usize),
    /// A Border Guard, by its colour.
    Guard(usize),
}

/// A finished map as heroes cross it, the same for every start.
#[derive(Debug, Clone)]
pub(super) struct Land<'a> {
    cells: &'a Cells,
    pace: &'a Pace,
    marks: Vec<u8>,
    /// Per cell the time its guard is beaten; 0 unguarded.
    opens: Vec<u32>,
    doors: BTreeMap<usize, Door>,
    /// The cells a teleporter leads to. A hero carried to one stands there and walks on, where a
    /// hero who walks onto it is carried away: two places, the second after the cells.
    exits: Vec<usize>,
}

/// The road on a cell, by its type (+0x24 bits 26-29): dirt 0, gravel 1, cobblestone 2.
fn road(c: &Cell) -> Option<usize> {
    (c.tile >> 26 & 0xF).checked_sub(1).map(|r| r as usize % 3)
}

/// The cell of `object`'s entrance.
fn entrance(cells: &Cells, objects: &Objects, object: usize) -> Option<usize> {
    let o = objects.placed().get(object)?;
    let shape = objects.prototypes()[o.prototype].shape;
    let [x, y, z] = o.position;
    cells
        .index(x - shape.entrance[0], y - shape.entrance[1], z)
        .filter(|_| shape.has_entrance)
}

impl<'a> Land<'a> {
    /// The map of `cells` and `objects` with the guards `guards`, each its object and its
    /// strength. A cell is walked that has all of `open`: [`FREE`] on a finished map.
    pub(super) fn new(
        cells: &'a Cells,
        objects: &Objects,
        guards: &[(usize, u32)],
        pace: &'a Pace,
        open: u32,
    ) -> Self {
        let marks: Vec<u8> = cells
            .cells()
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let first = cells.objects_of(i).first().map(|&o| o as usize);
                let held = c.tile_data & ENTRANCE != 0;
                let object = first.and_then(|o| objects.placed().get(o)).filter(|_| held);
                let settings = object.and_then(|o| objects.settings_of(o.class as usize));
                let mut mark = 0;
                if c.tile_data & open == open && c.land() != u32::from(ROCK) {
                    mark |= WALK;
                }
                if c.land() == u32::from(WATER) {
                    mark |= SEA;
                }
                if let Some((o, s)) = object.zip(settings) {
                    mark |= HELD;
                    if !s.from_above {
                        mark |= NARROW;
                    }
                    if s.not_entered && !s.removable {
                        mark &= !WALK;
                    }
                    if s.not_entered && s.removable && o.class != MONSTERS as u32 {
                        mark |= TWICE;
                    }
                }
                mark
            })
            .collect();
        let mut land = Self {
            cells,
            pace,
            opens: vec![0; marks.len()],
            marks,
            doors: BTreeMap::new(),
            exits: Vec::new(),
        };
        for &(object, strength) in guards {
            land.guard(objects, object, pace.beaten(strength));
        }
        land.open_doors(objects);
        land
    }

    /// The column, row and level of cell `i`.
    fn at(&self, i: usize) -> [i32; 3] {
        let (w, h, _) = self.cells.size();
        let i = i as i32;
        [i % w, i / w % h, i / (w * h)]
    }

    /// The monster `object`, beaten from `opens` on, guards its 3 × 3 (ADV-MON-005): on land
    /// the land, on water the water, and not the cell below it whose object is not visited from
    /// above. A cell two monsters guard waits for the stronger.
    fn guard(&mut self, objects: &Objects, object: usize, opens: u32) {
        let Some(own) = entrance(self.cells, objects, object) else {
            return;
        };
        let (w, h, _) = self.cells.size();
        let [x, y, z] = self.at(own);
        let sea = self.marks[own] & SEA;
        for (u, v) in around(w, h, x, y) {
            let i = ((z * h + v) * w + u) as usize;
            if self.marks[i] & SEA == sea && !(v > y && self.marks[i] & NARROW != 0) {
                self.opens[i] = self.opens[i].max(opens);
            }
        }
    }

    /// The teleporters, shipyards, Keymaster's Tents and Border Guards.
    fn open_doors(&mut self, objects: &Objects) {
        let all: Vec<(usize, u32, u32)> = objects
            .placed()
            .iter()
            .enumerate()
            .filter_map(|(k, o)| {
                let cell = entrance(self.cells, objects, k)?;
                Some((cell, o.class, o.subclass))
            })
            .collect();
        let exits: Vec<(usize, u32, u32)> = all
            .iter()
            .copied()
            .filter(|&(_, class, _)| matches!(class, EXIT | TWO_WAY | GATE))
            .collect();
        for &(cell, class, subclass) in &all {
            let colour = subclass as usize % COLOURS;
            let door = match class {
                ENTRY | TWO_WAY => {
                    let to = if class == ENTRY { EXIT } else { TWO_WAY };
                    let leads = |e: &(usize, u32, u32)| e.1 == to && e.2 == subclass && e.0 != cell;
                    Door::Jump((0..exits.len()).filter(|&e| leads(&exits[e])).collect())
                }
                GATE => Door::Jump(self.gate(cell, &exits).into_iter().collect()),
                SHIPYARD => match self.boat(cell).filter(|_| self.pace.boats) {
                    Some(boat) => Door::Boat(boat),
                    None => continue,
                },
                _ if class == TENTS as u32 => Door::Tent(colour),
                BORDER_GUARDS => Door::Guard(colour),
                _ => continue,
            };
            self.doors.insert(cell, door);
        }
        self.exits = exits.into_iter().map(|e| e.0).collect();
    }

    /// The gate at `cell` leads to the nearest on the other level (ADV-TEL-002; the generator
    /// places its two at one column and row).
    fn gate(&self, cell: usize, exits: &[(usize, u32, u32)]) -> Option<usize> {
        let [x, y, z] = self.at(cell);
        let gates = exits.iter().enumerate().filter(|(_, e)| e.1 == GATE);
        gates
            .map(|(k, e)| (k, self.at(e.0)))
            .filter(|(_, at)| at[2] != z)
            .min_by_key(|(k, [u, v, _])| ((u - x) * (u - x) + (v - y) * (v - y), *k))
            .map(|(k, _)| k)
    }

    /// Where the boat of the shipyard with the entrance `cell` lies.
    fn boat(&self, cell: usize) -> Option<usize> {
        let [x, y, z] = self.at(cell);
        BOATS
            .iter()
            .filter_map(|[dx, dy]| self.cells.index(x + dx, y + dy, z))
            .find(|&i| self.marks[i] & (WALK | SEA | HELD) == WALK | SEA)
    }

    /// The step from cell `i` in direction `k` ([`NEIGHBOURS`]): the cell it leads to and its
    /// price for heroes at home on `home`. None off the map, across the top of an object not
    /// visited from above, or by sea past a corner of land (ADV-SEA-004).
    fn step(&self, i: usize, k: usize, home: u32) -> Option<(usize, u32)> {
        let [x, y, z] = self.at(i);
        let [dx, dy] = NEIGHBOURS[k];
        let to = self.cells.index(x + dx, y + dy, z)?;
        let (from, into) = (self.marks[i], self.marks[to]);
        // What was picked up to stand here no longer closes the way up.
        let closed = from & (NARROW | TWICE) == NARROW;
        if (closed && k > 4) || (into & NARROW != 0 && (1..4).contains(&k)) {
            return None;
        }
        let (a, b) = (&self.cells.cells()[i], &self.cells.cells()[to]);
        let straight = if from & SEA != 0 {
            let wet = |i: Option<usize>| i.is_some_and(|i| self.marks[i] & SEA != 0);
            let corner =
                !wet(self.cells.index(x + dx, y, z)) || !wet(self.cells.index(x, y + dy, z));
            if into & SEA != 0 && corner {
                return None;
            }
            self.pace.water
        } else if let (Some(kind), true) = (road(a), road(b).is_some()) {
            self.pace.roads[kind]
        } else if a.land() == home {
            self.pace.native
        } else {
            self.pace.land[a.land() as usize % self.pace.land.len()]
        };
        let price = if k % 2 == 1 {
            diagonal(straight)
        } else {
            straight
        };
        Some((to, price))
    }

    /// Where the step in the direction `k` leads a hero who stands on the cell `at` at `time`, and when
    /// the hero stands there; none where no hero may.
    fn arrive(&self, at: usize, k: usize, time: u32, home: u32) -> Option<(usize, u32)> {
        let (to, price) = self.step(at, k, home)?;
        let (from, into) = (self.marks[at], self.marks[to]);
        if into & WALK == 0 {
            return None;
        }
        let steps = if into & TWICE != 0 {
            self.pace.pickup
        } else {
            1
        };
        let mut came = time.saturating_add(price.saturating_mul(steps));
        if (from ^ into) & SEA != 0 {
            // A boat lands on a free shore; none is boarded but a shipyard's.
            if into & (SEA | HELD) != 0 {
                return None;
            }
            came = self.pace.morning(came);
        }
        Some((to, came.max(self.opens[to])))
    }

    /// The flood from `start` for heroes at home on `home`: per cell the time a hero first stands
    /// there.
    // rule: RMG-AIM-020
    pub(super) fn flood(&self, start: usize, home: u32) -> Vec<u32> {
        let n = self.marks.len();
        let mut flood = Flood {
            times: vec![NEVER; n + self.exits.len()],
            queue: BinaryHeap::new(),
        };
        flood.reach(start, 0);
        let mut keys = [false; COLOURS];
        let mut waiting: [Vec<(usize, u32)>; COLOURS] = Default::default();
        while let Some(Reverse((time, node))) = flood.queue.pop() {
            if flood.times[node] != time {
                continue;
            }
            let at = node.checked_sub(n).map_or(node, |e| self.exits[e]);
            match self.doors.get(&at).filter(|_| node < n) {
                Some(Door::Jump(to)) if !to.is_empty() => {
                    for &e in to {
                        flood.reach(n + e, time);
                    }
                    continue;
                }
                Some(&Door::Boat(boat)) => flood.reach(boat, self.pace.morning(time)),
                Some(&Door::Tent(colour)) => {
                    keys[colour] = true;
                    for (guard, came) in core::mem::take(&mut waiting[colour]) {
                        flood.reach(guard, came.max(time));
                    }
                }
                _ => {}
            }
            for k in 0..NEIGHBOURS.len() {
                let Some((to, came)) = self.arrive(at, k, time, home) else {
                    continue;
                };
                match self.doors.get(&to) {
                    Some(&Door::Guard(colour)) if !keys[colour] => {
                        waiting[colour].push((to, came));
                    }
                    _ => flood.reach(to, came),
                }
            }
        }
        let mut times = flood.times;
        for (e, &cell) in self.exits.iter().enumerate() {
            times[cell] = times[cell].min(times[n + e]);
        }
        times.truncate(n);
        times
    }

    /// The time a hero of the flood `times` visits the object with the entrance `cell`: when it
    /// stands there or, visited from beside (ADV-OBJ-003), after the step toward it from a
    /// neighbour, which asks no guard of the entrance's own cell (ADV-MON-006).
    // rule: RMG-AIM-020
    pub(super) fn visited(&self, times: &[u32], cell: usize, home: u32) -> u32 {
        let marks = self.marks[cell];
        if marks & TWICE == 0 && marks & WALK != 0 {
            return times[cell];
        }
        let [x, y, z] = self.at(cell);
        let from = |k: usize| {
            let [dx, dy] = NEIGHBOURS[k];
            let near = self.cells.index(x - dx, y - dy, z)?;
            let (_, price) = self.step(near, k, home)?;
            (times[near] != NEVER && (self.marks[near] ^ marks) & SEA == 0)
                .then(|| times[near].saturating_add(price))
        };
        (0..NEIGHBOURS.len())
            .filter_map(from)
            .min()
            .unwrap_or(NEVER)
    }

    /// Closes the cell `i` as an obstacle does, or opens it.
    #[cfg(feature = "lab")]
    pub(super) fn close(&mut self, i: usize, closed: bool) {
        self.marks[i] = if closed {
            self.marks[i] & !WALK
        } else {
            self.marks[i] | WALK
        };
    }

    /// Whether the cells `changed`, closed or opened since the flood `times`, may change any time but
    /// their own: an opened one when a way over it is shorter, a closed one when some neighbour's only
    /// shortest way led over it. Told without a flood; true where it cannot tell (at sea, by a door).
    #[cfg(feature = "lab")]
    pub(super) fn stirs(&self, times: &[u32], home: u32, changed: &[usize]) -> bool {
        let near = |i: usize, k: usize, sign: i32| {
            let ([x, y, z], [dx, dy]) = (self.at(i), NEIGHBOURS[k]);
            self.cells.index(x + sign * dx, y + sign * dy, z)
        };
        let all = 0..NEIGHBOURS.len();
        let by_door = |i: usize| {
            let mut to = all.clone().filter_map(|k| near(i, k, 1));
            self.marks[i] & SEA != 0 || to.any(|j| self.doors.contains_key(&j))
        };
        if changed.iter().any(|&i| by_door(i)) {
            return true;
        }
        let open = |i: usize| self.marks[i] & WALK != 0;
        // The opened cells' own times first, over one another too.
        let mut own: Vec<(usize, u32)> = Vec::new();
        own.extend(changed.iter().filter(|&&i| open(i)).map(|&i| (i, NEVER)));
        let time = |own: &[(usize, u32)], i: usize| match own.iter().find(|o| o.0 == i) {
            Some(o) => o.1,
            None if changed.contains(&i) => NEVER,
            None => times[i],
        };
        let best = |own: &[(usize, u32)], i: usize| {
            let from = |k: usize| {
                let n = near(i, k, -1)?;
                let t = time(own, n);
                (t != NEVER).then(|| self.arrive(n, k, t, home)).flatten()
            };
            all.clone()
                .filter_map(from)
                .map(|a| a.1)
                .min()
                .unwrap_or(NEVER)
        };
        loop {
            let mut still = true;
            for o in 0..own.len() {
                let now = best(&own, own[o].0);
                if now < own[o].1 {
                    own[o].1 = now;
                    still = false;
                }
            }
            if still {
                break;
            }
        }
        // Every neighbour as it was and as it is.
        let round: BTreeSet<usize> = changed
            .iter()
            .flat_map(|&i| all.clone().filter_map(move |k| near(i, k, 1)))
            .filter(|i| !changed.contains(i))
            .collect();
        round.into_iter().any(|m| {
            let mark = self.marks[m];
            let walks = open(m) && {
                let now = best(&own, m);
                // A place no neighbour leads to at its time is the flood's start or an exit's.
                now < times[m] || (now > times[m] && self.led(times, m, home))
            };
            walks || {
                mark & HELD != 0 && (mark & TWICE != 0 || !open(m)) && {
                    let visit = |t: &dyn Fn(usize) -> u32| {
                        let from = |k: usize| {
                            let n = near(m, k, -1)?;
                            let (_, price) = self.step(n, k, home)?;
                            let dry = (self.marks[n] ^ mark) & SEA == 0;
                            (t(n) != NEVER && dry).then(|| t(n).saturating_add(price))
                        };
                        all.clone().filter_map(from).min()
                    };
                    visit(&|n| times[n]) != visit(&|n| time(&own, n))
                }
            }
        })
    }

    /// The flood `times` brought up to date once the cells `changed` are closed or opened, only the times
    /// that change found anew: first those that hung on a closed cell, in their order, are given up, then
    /// they and the opened cells are flooded from what is left. Returns the cells touched, some twice; none, and
    /// `times` is spoilt, where a door is touched: a flood from the start alone tells then.
    #[cfg(feature = "lab")]
    pub(super) fn update(
        &self,
        times: &mut [u32],
        home: u32,
        changed: &[usize],
    ) -> Option<Vec<usize>> {
        let near = |i: usize, k: usize, sign: i32| {
            let ([x, y, z], [dx, dy]) = (self.at(i), NEIGHBOURS[k]);
            self.cells.index(x + sign * dx, y + sign * dy, z)
        };
        let all = 0..NEIGHBOURS.len();
        let door = |i: usize| {
            let mut to = all.clone().filter_map(|k| near(i, k, 1));
            self.doors.contains_key(&i) || to.any(|j| self.doors.contains_key(&j))
        };
        // The best a cell's neighbours lead to it.
        let best = |times: &[u32], i: usize| {
            let from = |k: usize| {
                let n = near(i, k, -1)?;
                let walks = times[n] != NEVER && self.marks[n] & WALK != 0;
                walks.then(|| self.arrive(n, k, times[n], home)).flatten()
            };
            all.clone().filter_map(from).map(|a| a.1).min()
        };
        let mut touched: Vec<usize> = Vec::new();
        let mut queue: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
        let closed = changed.iter().filter(|&&i| self.marks[i] & WALK == 0);
        queue.extend(closed.map(|&i| Reverse((times[i], i))));
        while let Some(Reverse((time, i))) = queue.pop() {
            if time == NEVER || times[i] != time {
                continue;
            }
            // Its own neighbours before it, already settled, may hold it up.
            if best(times, i) == Some(time) {
                continue;
            }
            if door(i) {
                return None;
            }
            times[i] = NEVER;
            touched.push(i);
            for k in all.clone() {
                if let Some(m) = near(i, k, 1).filter(|&m| times[m] != NEVER && times[m] > time) {
                    queue.push(Reverse((times[m], m)));
                }
            }
        }
        let opened = changed.iter().filter(|&&i| self.marks[i] & WALK != 0);
        let anew: Vec<usize> = touched.iter().chain(opened).copied().collect();
        for i in anew {
            if let Some(time) = best(times, i).filter(|&t| t < times[i]) {
                times[i] = time;
                queue.push(Reverse((time, i)));
            }
        }
        while let Some(Reverse((time, i))) = queue.pop() {
            if times[i] != time {
                continue;
            }
            if door(i) {
                return None;
            }
            touched.push(i);
            for k in all.clone() {
                if let Some((m, came)) = self.arrive(i, k, time, home)
                    && came < times[m]
                {
                    times[m] = came;
                    queue.push(Reverse((came, m)));
                }
            }
        }
        Some(touched)
    }

    /// The cell and its neighbours.
    #[cfg(feature = "lab")]
    pub(super) fn round(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let [x, y, z] = self.at(i);
        let to = NEIGHBOURS
            .iter()
            .filter_map(move |[dx, dy]| self.cells.index(x + dx, y + dy, z));
        to.chain([i])
    }

    /// Whether a neighbour leads to the cell `m` at its time in `times`, whatever is closed now.
    #[cfg(feature = "lab")]
    fn led(&self, times: &[u32], m: usize, home: u32) -> bool {
        let [x, y, z] = self.at(m);
        (0..NEIGHBOURS.len()).any(|k| {
            let [dx, dy] = NEIGHBOURS[k];
            let near = self.cells.index(x - dx, y - dy, z);
            near.is_some_and(|n| {
                let came = (times[n] != NEVER).then(|| self.arrive(n, k, times[n], home));
                came.flatten().is_some_and(|a| a.1 == times[m])
            })
        })
    }

    /// Per cell the time its guards are beaten.
    #[cfg(feature = "lab")]
    pub(super) fn opens(self) -> Vec<u32> {
        self.opens
    }

    /// The cell of `object`'s entrance.
    pub(super) fn entrance(&self, objects: &Objects, object: usize) -> Option<usize> {
        entrance(self.cells, objects, object)
    }
}

/// A flood under way: the least time found per place, the places by time (then by index, the
/// tie-breaker).
struct Flood {
    times: Vec<u32>,
    queue: BinaryHeap<Reverse<(u32, usize)>>,
}

impl Flood {
    /// The place `node` reached at `time`, kept when it is sooner.
    fn reach(&mut self, node: usize, time: u32) {
        if time < self.times[node] {
            self.times[node] = time;
            self.queue.push(Reverse((time, node)));
        }
    }
}
