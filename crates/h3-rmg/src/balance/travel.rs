//! How soon each start's heroes stand on every cell of a finished map (RMG-AIM-020): one
//! least-time flood per start over the cells the game lets a hero walk or sail, priced as the
//! game prices steps, a guarded cell opening only once the armies have grown to its guard.
//!
//! Time is one number, movement points since the start's first day ([`Pace::day`] a day), so a
//! long way and a strong guard weigh against each other in days. The model is a player's best
//! case: every place is walked to straight, by whichever hero, the army at full strength. It is
//! the same best case for every start, and the starts are only ever compared.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use super::queue::Queue;
use super::ways::{ASKS, DOOR, GATED, HELD, NARROW, ROAD, SEA, Sheet, TWICE, WALK, Ways};
use crate::cells::{Cells, ENTRANCE, FREE};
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

    /// A straight step's price from `land` off the roads, for heroes at home on `home`.
    fn off_road(&self, land: usize, home: u32) -> u32 {
        if land == usize::from(WATER) {
            self.water
        } else if land as u32 == home {
            self.native
        } else {
            self.land[land % self.land.len()]
        }
    }

    /// The first moment of the day after `time`, a day's end being it already: boarding and
    /// landing take the day's rest (ADV-SEA-002, -003). Days of no length take none: no flood goes
    /// back in time.
    fn morning(&self, time: u32) -> u32 {
        let day = self.day.max(1);
        time.div_ceil(day).saturating_mul(day)
    }
}

/// ⌊a straight step's price × √2⌋ (ADV-MOV-005): exact for every price under 100 000.
const fn diagonal(straight: u32) -> u32 {
    (straight as u64 * 141_421 / 100_000) as u32
}

/// What a cell's object does to a hero besides being visited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Door {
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
    /// Per cell its marks ([`WALK`] and on).
    marks: Vec<u8>,
    /// Per cell the steps from it.
    ways: Vec<Ways>,
    /// Per cell the time its guard is beaten; 0 unguarded.
    opens: Vec<u32>,
    doors: BTreeMap<usize, Door>,
    /// The cells a teleporter leads to. A hero carried to one stands there and walks on, where a
    /// hero who walks onto it is carried away: two places, the second after the cells.
    exits: Vec<usize>,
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

/// A cell's `mark` with what the first of the objects `on` it, visited from it, adds.
fn visited_from(mut mark: u8, objects: &Objects, on: &[u32]) -> u8 {
    let object = on.first().and_then(|&o| objects.placed().get(o as usize));
    let settings = object.and_then(|o| objects.settings_of(o.class as usize));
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
}

impl<'a> Land<'a> {
    /// The map of `cells` and `objects` with the guards `guards`, each its object and its
    /// strength.
    pub(super) fn new(
        cells: &'a Cells,
        objects: &Objects,
        guards: &[(usize, u32)],
        pace: &'a Pace,
    ) -> Self {
        let count = cells.cells().len();
        let mut marks = vec![0; count];
        let mut ways = vec![Ways::default(); count];
        for (i, (c, (mark, way))) in (cells.cells().iter())
            .zip(marks.iter_mut().zip(&mut ways))
            .enumerate()
        {
            let (land, roads) = (c.land(), c.tile >> 26 & 0xF);
            let when = |mark: u8, set: bool| mark * u8::from(set);
            *mark = when(WALK, c.tile_data & FREE != 0 && land != u32::from(ROCK))
                | when(SEA, land == u32::from(WATER))
                | when(ROAD, roads != 0);
            way.ground = (land as u8 & 0xF) | ((roads as u8).wrapping_sub(1) % 3) << 4;
            if c.tile_data & ENTRANCE != 0 {
                *mark = visited_from(*mark, objects, cells.objects_of(i));
            }
        }
        let mut land = Self {
            cells,
            pace,
            opens: vec![0; count],
            marks,
            ways,
            doors: BTreeMap::new(),
            exits: Vec::new(),
        };
        for &(object, strength) in guards {
            land.guard(objects, object, pace.beaten(strength));
        }
        land.open_doors(objects);
        let (w, h, l) = cells.size();
        let sheet = Sheet::new(&land.marks, [w as usize, h as usize, l as usize]);
        sheet.ways(&mut land.ways);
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
                self.marks[i] |= if opens > 0 { ASKS } else { 0 };
            }
        }
    }

    /// The teleporters, shipyards, Keymaster's Tents and Border Guards.
    fn open_doors(&mut self, objects: &Objects) {
        let all: Vec<(usize, u32, u32)> = objects
            .placed()
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                let class = o.class;
                matches!(
                    class,
                    ENTRY | EXIT | TWO_WAY | GATE | SHIPYARD | BORDER_GUARDS
                ) || class == TENTS as u32
            })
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
            let asks = matches!(door, Door::Guard(_));
            self.marks[cell] |= DOOR | if asks { ASKS } else { 0 };
            self.ways[cell].ground |= GATED;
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

    /// The flood from `start` for heroes at home on `home`: per cell the time a hero first stands
    /// there.
    // rule: RMG-AIM-020
    pub(super) fn flood(&self, start: usize, home: u32) -> Vec<u32> {
        let n = self.marks.len();
        let prices = Prices::new(self.pace, home);
        let width = self.cells.size().0;
        // On to the next cell, or back by wrapping round.
        let steps = NEIGHBOURS.map(|[dx, dy]| (dy * width + dx) as isize as usize);
        let mut flood = Flood {
            times: vec![NEVER; n + self.exits.len()],
            queue: Queue::new(n),
            keys: [false; COLOURS],
            waiting: Default::default(),
        };
        flood.reach(start, 0);
        while let Some((time, node)) = flood.queue.pop() {
            let node = node as usize;
            if flood.times[node] != time {
                continue;
            }
            let at = node.checked_sub(n).map_or(node, |e| self.exits[e]);
            let ways = self.ways[at];
            if ways.ground & GATED != 0 && node < n && self.through(at, time, &mut flood) {
                continue;
            }
            let [straight, aslant] = prices.land[usize::from(ways.ground % 16)];
            let came = [straight, aslant].map(|price| time.saturating_add(price));
            let mut plain = ways.plain & !ways.road;
            while plain != 0 {
                let k = plain.trailing_zeros() as usize % 8;
                plain &= plain.wrapping_sub(1);
                flood.reach(at.wrapping_add(steps[k]), came[k % 2]);
            }
            let mut rest = ways.asking | ways.plain & ways.road;
            while rest != 0 {
                let k = rest.trailing_zeros() as usize % 8;
                rest &= rest.wrapping_sub(1);
                let price = if ways.road >> k & 1 != 0 {
                    prices.roads[usize::from(ways.ground >> 4) % 4]
                } else {
                    [straight, aslant]
                };
                let to = at.wrapping_add(steps[k]);
                self.asked(at, to, (time, price[k % 2]), &mut flood);
            }
        }
        let mut times = flood.times;
        for (e, &cell) in self.exits.iter().enumerate() {
            times[cell] = times[cell].min(times[n + e]);
        }
        times.truncate(n);
        times
    }

    /// What the door on the cell `at`, reached at `time`, does; whether the hero is carried away.
    fn through(&self, at: usize, time: u32, flood: &mut Flood) -> bool {
        match self.doors.get(&at) {
            Some(Door::Jump(to)) => {
                for &e in to {
                    flood.reach(self.marks.len() + e, time);
                }
                return !to.is_empty();
            }
            Some(&Door::Boat(boat)) => flood.reach(boat, self.pace.morning(time)),
            Some(&Door::Tent(colour)) => {
                flood.keys[colour] = true;
                for (guard, came) in core::mem::take(&mut flood.waiting[colour]) {
                    flood.reach(guard, came.max(time));
                }
            }
            _ => {}
        }
        false
    }

    /// The step at `time` for `price` from the cell `from` onto `to`, which may ask more.
    fn asked(&self, from: usize, to: usize, (time, price): (u32, u32), flood: &mut Flood) {
        let steps = if self.marks[to] & TWICE != 0 {
            self.pace.pickup
        } else {
            1
        };
        let mut came = time.saturating_add(price.saturating_mul(steps));
        // A boat lands on a free shore; none is boarded but a shipyard's.
        if (self.marks[from] ^ self.marks[to]) & SEA != 0 {
            came = self.pace.morning(came);
        }
        let came = came.max(self.opens[to]);
        let door = if self.marks[to] & DOOR != 0 {
            self.doors.get(&to)
        } else {
            None
        };
        match door {
            Some(&Door::Guard(colour)) if !flood.keys[colour] => {
                flood.waiting[colour].push((to, came));
            }
            _ => flood.reach(to, came),
        }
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
        let sea = |i: Option<usize>| i.is_some_and(|i| self.marks[i] & SEA != 0);
        let mut first = NEVER;
        for (k, [dx, dy]) in NEIGHBOURS.into_iter().enumerate() {
            let Some(near) = self.cells.index(x - dx, y - dy, z) else {
                continue;
            };
            let from = self.marks[near];
            // Onto the object's cell from above, or up from an object that closes the way.
            let shut = match dy {
                1 => marks & NARROW != 0,
                0 => false,
                _ => from & (NARROW | TWICE) == NARROW,
            };
            // By sea past a corner of land.
            let corner = marks & SEA != 0
                && !(sea(self.cells.index(x - dx, y, z)) && sea(self.cells.index(x, y - dy, z)));
            if times[near] == NEVER || (from ^ marks) & SEA != 0 || shut || corner {
                continue;
            }
            let ground = usize::from(self.ways[near].ground);
            let straight = if from & marks & ROAD != 0 && from & SEA == 0 {
                self.pace.roads[(ground >> 4 & 3) % 3]
            } else {
                self.pace.off_road(ground % 16, home)
            };
            let price = if k % 2 == 1 {
                diagonal(straight)
            } else {
                straight
            };
            first = first.min(times[near].saturating_add(price));
        }
        first
    }

    /// The cell of `object`'s entrance.
    pub(super) fn entrance(&self, objects: &Objects, object: usize) -> Option<usize> {
        entrance(self.cells, objects, object)
    }
}

/// What a step costs heroes at home on one land, straight and diagonal.
struct Prices {
    /// From each land.
    land: [[u32; 2]; 16],
    /// From each road onto a road.
    roads: [[u32; 2]; 4],
}

impl Prices {
    fn new(pace: &Pace, home: u32) -> Self {
        let both = |straight: u32| [straight, diagonal(straight)];
        Self {
            land: core::array::from_fn(|land| both(pace.off_road(land, home))),
            roads: core::array::from_fn(|road| both(pace.roads[road % 3])),
        }
    }
}

/// A flood under way.
struct Flood {
    /// The least time found per place.
    times: Vec<u32>,
    queue: Queue,
    /// The Keymasters' colours whose tent was reached.
    keys: [bool; COLOURS],
    /// Per colour the Border Guards that wait for its tent, and since when.
    waiting: [Vec<(usize, u32)>; COLOURS],
}

impl Flood {
    /// The place `node` reached at `time`, kept when it is sooner.
    #[inline]
    fn reach(&mut self, node: usize, time: u32) {
        if time < self.times[node] {
            self.times[node] = time;
            self.queue.push(time, node as u32);
        }
    }
}
