//! How soon each start's heroes stand on every cell of a finished map (RMG-AIM-020): one
//! least-time flood per start over the cells the game lets a hero walk or sail, priced as the
//! game prices steps, a guarded cell opening only once the armies have grown to its guard.
//!
//! Time is one number, movement points since the start's first day ([`Pace::day`] a day), so a
//! long way and a strong guard weigh against each other in days. The model is a player's best
//! case: every place is walked to straight, by whichever hero, the army at full strength. It is
//! the same best case for every start, and the starts are only ever compared.

use alloc::collections::{BTreeMap, BTreeSet, BinaryHeap};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

use super::queue::Queue;
use super::ways::{ASKS, DOOR, GATED, HELD, NARROW, ROAD, SEA, Sheet, TWICE, WALK, WATCHED, Ways};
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
    /// A shipyard: its boat's cell, where one is built.
    Boat(Option<usize>),
    /// A Keymaster's Tent, by its colour.
    Tent(usize),
    /// The Border Guards on the cell, the colours of all of them, a bit each: where two ways cross
    /// there may be two, and a hero passes both.
    Guard(u8),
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
    /// The marks once more, as the steps are read from them.
    sheet: Sheet,
}

/// The cell of `object`'s entrance.
pub(crate) fn entrance(cells: &Cells, objects: &Objects, object: usize) -> Option<usize> {
    let o = objects.placed().get(object)?;
    let shape = objects.prototypes()[o.prototype].shape;
    let [x, y, z] = o.position;
    cells
        .index(x - shape.entrance[0], y - shape.entrance[1], z)
        .filter(|_| shape.has_entrance)
}

/// A cell's `mark` with what the first of the objects `on` it, visited from it, adds.
fn visited_from(mark: u8, objects: &Objects, on: &[u32]) -> u8 {
    let object = on.first().and_then(|&o| objects.placed().get(o as usize));
    let settings = object.and_then(|o| objects.settings_of(o.class as usize));
    object.zip(settings).map_or(mark, |(o, s)| {
        let narrow = if s.from_above { 0 } else { NARROW };
        let entered = match (s.not_entered, s.removable) {
            (true, false) => !WALK,
            _ => u8::MAX,
        };
        let taken = s.not_entered && s.removable && o.class != MONSTERS as u32;
        mark & entered | HELD | narrow | if taken { TWICE } else { 0 }
    })
}

impl<'a> Land<'a> {
    /// The map of `cells` and `objects` with the guards `guards`, each its object and the time it
    /// is beaten.
    pub(super) fn new(
        cells: &'a Cells,
        objects: &Objects,
        guards: impl IntoIterator<Item = (usize, u32)>,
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
            sheet: Sheet::default(),
        };
        for (object, opens) in guards {
            if let Some(own) = land.entrance(objects, object) {
                land.guard(own, opens);
            }
        }
        land.open_doors(objects);
        let (w, h, l) = cells.size();
        land.sheet = Sheet::new(&land.marks, [w as usize, h as usize, l as usize]);
        land.sheet.ways(&mut land.ways);
        land
    }

    /// The column, row and level of cell `i`.
    fn at(&self, i: usize) -> [i32; 3] {
        let (w, h, _) = self.cells.size();
        let i = i as i32;
        [i % w, i / w % h, i / (w * h)]
    }

    /// The cells the monster on the cell `own` holds: its 3 × 3 (ADV-MON-005), on land the land, on
    /// water the water, and not the cell below it whose object is not visited from above.
    pub(super) fn guarded(&self, own: usize) -> impl Iterator<Item = usize> {
        let (w, h, _) = self.cells.size();
        let [x, y, z] = self.at(own);
        around(w, h, x, y).filter_map(move |(u, v)| {
            let i = ((z * h + v) * w + u) as usize;
            let held = (self.marks[i] ^ self.marks[own]) & SEA == 0
                && !(v > y && self.marks[i] & NARROW != 0);
            held.then_some(i)
        })
    }

    /// The Border Guard on the cell `own`, which asks for its tent, lets no one pass before
    /// `opens` either.
    pub(super) fn bar(&mut self, own: usize, opens: u32) {
        self.opens[own] = self.opens[own].max(opens);
    }

    /// The monster on the cell `own` is beaten from `opens` on. A cell two hold waits for the
    /// stronger.
    pub(super) fn guard(&mut self, own: usize, opens: u32) {
        let held: Vec<usize> = self.guarded(own).collect();
        for i in held {
            self.opens[i] = self.opens[i].max(opens);
            self.marks[i] |= if opens > 0 { ASKS } else { 0 };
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
                entrance(self.cells, objects, k).map(|cell| (cell, o.class, o.subclass))
            })
            .collect();
        let exits: Vec<(usize, u32, u32)> = all
            .iter()
            .copied()
            .filter(|&(_, class, _)| matches!(class, EXIT | TWO_WAY | GATE))
            .collect();
        for &(cell, class, subclass) in &all {
            let colour = subclass as usize % COLOURS;
            let mut door = match class {
                ENTRY | TWO_WAY => {
                    let to = if class == ENTRY { EXIT } else { TWO_WAY };
                    let leads = |e: &(usize, u32, u32)| e.1 == to && e.2 == subclass && e.0 != cell;
                    Door::Jump((0..exits.len()).filter(|&e| leads(&exits[e])).collect())
                }
                GATE => Door::Jump(self.gate(cell, &exits).into_iter().collect()),
                SHIPYARD => Door::Boat(self.boat(cell)),
                _ if class == TENTS as u32 => Door::Tent(colour),
                BORDER_GUARDS => Door::Guard(1 << colour),
                _ => continue,
            };
            if let (Door::Guard(own), Some(Door::Guard(other))) = (&mut door, self.doors.get(&cell))
            {
                *own |= other;
            }
            let asks = matches!(door, Door::Guard(_));
            self.marks[cell] |= DOOR | if asks { ASKS } else { 0 };
            self.ways[cell].ground |= GATED;
            self.doors.insert(cell, door);
        }
        self.exits = exits.into_iter().map(|e| e.0).collect();
        for (cell, class, _) in all {
            // A boat lies up to two cells off.
            let reach = if class == SHIPYARD { 3 } else { 1 };
            self.watch(cell, reach);
        }
    }

    /// The cells up to `reach` from `cell` are watched.
    fn watch(&mut self, cell: usize, reach: i32) {
        let [x, y, z] = self.at(cell);
        for v in y - reach..=y + reach {
            for u in x - reach..=x + reach {
                if let Some(i) = self.cells.index(u, v, z) {
                    self.ways[i].ground |= WATCHED;
                }
            }
        }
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

    /// Where the boat of the shipyard with the entrance `cell` lies, if boats are built.
    fn boat(&self, cell: usize) -> Option<usize> {
        let [x, y, z] = self.at(cell);
        BOATS
            .iter()
            .filter_map(|[dx, dy]| self.cells.index(x + dx, y + dy, z))
            .find(|&i| self.marks[i] & (WALK | SEA | HELD) == WALK | SEA)
            .filter(|_| self.pace.boats)
    }

    /// The flood from `start` for heroes at home on `home`: per cell the time a hero first stands
    /// there.
    // rule: RMG-AIM-020
    pub(super) fn flood(&self, start: usize, home: u32) -> Vec<u32> {
        self.keyed(&[start], home, 0)
    }

    /// That from the `starts`, whichever is nearest, for heroes who have been in the tents of the
    /// colours `keys`, a bit each, before.
    pub(super) fn keyed(&self, starts: &[usize], home: u32, keys: u8) -> Vec<u32> {
        let mut times = self.arrivals(starts, home, keys);
        let out = times.split_off(self.marks.len());
        for (&cell, out) in self.exits.iter().zip(out) {
            times[cell] = times[cell].min(out);
        }
        times
    }

    /// The flood from the `starts` for heroes at home on `home`: per cell the time a hero first steps
    /// onto it, then per one of the exits ([`Land::exits`]) the time he first comes out of it.
    fn arrivals(&self, starts: &[usize], home: u32, keys: u8) -> Vec<u32> {
        let n = self.marks.len();
        let prices = Prices::new(self.pace, home);
        let steps = self.steps();
        let mut flood = Flood {
            times: vec![NEVER; n + self.exits.len()],
            queue: Queue::new(n),
            keys,
            waiting: Default::default(),
        };
        starts.iter().for_each(|&start| flood.reach(start, 0));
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
                let to = at.wrapping_add(steps[k]);
                self.asked(at, to, (time, prices.of(ways, k)), &mut flood);
            }
        }
        flood.times
    }

    /// Whether a hero from `start` gets to each cell: by a step, and so that he stands there. Who
    /// steps onto a teleporter does not, who comes out of it does.
    pub(super) fn fronts(&self, start: usize) -> [Vec<bool>; 2] {
        let mut stepped: Vec<bool> = (self.arrivals(&[start], 0, 0).into_iter())
            .map(|time| time != NEVER)
            .collect();
        let out = stepped.split_off(self.marks.len());
        let of = stepped.iter().enumerate();
        let mut stands: Vec<bool> = of.map(|(i, &on)| on && !self.carries(i)).collect();
        for (&cell, out) in self.exits.iter().zip(out) {
            stands[cell] |= out;
        }
        [stepped, stands]
    }

    /// Per direction from a cell's index to the next one's, back by wrapping round.
    pub(super) fn steps(&self) -> [usize; 8] {
        let width = self.cells.size().0;
        NEIGHBOURS.map(|[dx, dy]| (dy * width + dx) as isize as usize)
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
            Some(&Door::Boat(Some(boat))) => flood.reach(boat, self.pace.morning(time)),
            Some(&Door::Tent(colour)) => {
                flood.keys |= 1 << colour;
                for (guard, colours, came) in core::mem::take(&mut flood.waiting[colour]) {
                    flood.pass(guard, colours, came.max(time));
                }
            }
            _ => {}
        }
        false
    }

    /// The colours of the Border Guards on the cell `at`, a bit each.
    pub(super) fn bars(&self, at: usize) -> u8 {
        match self.doors.get(&at) {
            Some(&Door::Guard(colours)) => colours,
            _ => 0,
        }
    }

    /// The tents' cells, each with its colour.
    pub(super) fn tents(&self) -> impl Iterator<Item = (usize, usize)> {
        self.doors.iter().filter_map(|(&cell, door)| match door {
            &Door::Tent(colour) => Some((cell, colour)),
            _ => None,
        })
    }

    /// Whether a teleporter on the cell `at` carries who steps onto it away.
    pub(super) fn carries(&self, at: usize) -> bool {
        matches!(self.doors.get(&at), Some(Door::Jump(to)) if !to.is_empty())
    }

    /// The cells a hero comes to otherwise than by a step, or is carried away from: a teleporter's
    /// two sides and where a shipyard's boat lies.
    pub(super) fn landings(&self) -> BTreeSet<usize> {
        let doors = self.doors.iter().filter_map(|(&at, door)| match door {
            Door::Jump(_) => self.carries(at).then_some(at),
            Door::Boat(boat) => *boat,
            _ => None,
        });
        doors.chain(self.exits.iter().copied()).collect()
    }

    /// Whether nobody ever stands on the cell `at`: a teleporter on it leads away and none back.
    pub(super) fn leaves(&self, at: usize) -> bool {
        self.ways[at].ground & GATED != 0 && self.carries(at) && !self.exits.contains(&at)
    }

    /// The cells the door on the cell `at` leads to.
    pub(super) fn leads(&self, at: usize) -> Vec<usize> {
        match self.doors.get(&at) {
            Some(Door::Jump(to)) => to.iter().map(|&e| self.exits[e]).collect(),
            Some(Door::Boat(boat)) => boat.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    /// When the step at `time` for `price` from the cell `from`, which may ask more, brings a hero
    /// onto `to`.
    fn came(&self, from: usize, to: usize, (time, price): (u32, u32)) -> u32 {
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
        came.max(self.opens[to])
    }

    /// The step at `time` for `price` from the cell `from` onto `to`, which may ask more.
    fn asked(&self, from: usize, to: usize, cost: (u32, u32), flood: &mut Flood) {
        let came = self.came(from, to, cost);
        let door = if self.marks[to] & DOOR != 0 {
            self.doors.get(&to)
        } else {
            None
        };
        match door {
            Some(&Door::Guard(colours)) => flood.pass(to, colours, came),
            _ => flood.reach(to, came),
        }
    }

    /// The time a hero of the flood `times` visits the object with the entrance `cell`: when it
    /// stands there or, visited from beside (ADV-OBJ-003), after the step toward it from a
    /// neighbour, which asks no guard of the entrance's own cell (ADV-MON-006).
    // rule: RMG-AIM-020
    pub(super) fn visited(&self, times: &[u32], cell: usize, home: u32) -> u32 {
        if self.entered(cell) {
            return times[cell];
        }
        let marks = self.marks[cell];
        let mut first = NEVER;
        for (k, near) in self.beside(cell) {
            if times[near] == NEVER {
                continue;
            }
            let ground = usize::from(self.ways[near].ground);
            let straight = if self.marks[near] & marks & ROAD != 0 && marks & SEA == 0 {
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

    /// Whether the object with the entrance `cell` is visited from the cell itself, not from beside
    /// it.
    pub(super) fn entered(&self, cell: usize) -> bool {
        self.marks[cell] & (TWICE | WALK) == WALK
    }

    /// The cells from which the object with the entrance `cell` is visited where it is not
    /// [`Land::entered`], each with the direction of the step toward it.
    pub(super) fn beside(&self, cell: usize) -> impl Iterator<Item = (usize, usize)> {
        let (marks, [x, y, z]) = (self.marks[cell], self.at(cell));
        let sea = |i: Option<usize>| i.is_some_and(|i| self.marks[i] & SEA != 0);
        (NEIGHBOURS.into_iter().enumerate()).filter_map(move |(k, [dx, dy])| {
            let near = self.cells.index(x - dx, y - dy, z)?;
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
            ((from ^ marks) & SEA == 0 && !shut && !corner).then_some((k, near))
        })
    }

    /// Closes the cell `i` as an obstacle does, or opens it. The steps are told by
    /// [`Land::mend`].
    pub(super) fn close(&mut self, i: usize, closed: bool) {
        self.marks[i] = if closed {
            self.marks[i] & !WALK
        } else {
            self.marks[i] | WALK
        };
    }

    /// The marks of the cell `i` and when its guard is beaten.
    pub(super) fn cell(&self, i: usize) -> (u8, u32) {
        (self.marks[i], self.opens[i])
    }

    /// The cell `i` as [`Land::cell`] had it.
    pub(super) fn set(&mut self, i: usize, (marks, opens): (u8, u32)) {
        (self.marks[i], self.opens[i]) = (marks, opens);
    }

    /// The cell and those around it.
    pub(super) fn round(&self, cell: usize) -> impl Iterator<Item = usize> + use<> {
        let ((w, h, _), [x, y, z]) = (self.cells.size(), self.at(cell));
        around(w, h, x, y).map(move |(u, v)| ((z * h + v) * w + u) as usize)
    }

    /// The cell `i` guarded by nobody.
    pub(super) fn unguard(&mut self, i: usize) {
        self.opens[i] = 0;
        if !matches!(self.doors.get(&i), Some(Door::Guard(_))) {
            self.marks[i] &= !ASKS;
        }
    }

    /// The steps from and to the cells `changed` as these are now, and the boats' places.
    pub(super) fn mend(&mut self, changed: &[usize]) {
        for &i in changed {
            self.sheet.set(i, self.marks[i]);
        }
        self.sheet.around(changed, &mut self.ways);
        if changed
            .iter()
            .any(|&i| self.marks[i] & SEA != 0 && self.watched(i))
        {
            let mut doors = core::mem::take(&mut self.doors);
            for (&cell, door) in &mut doors {
                if let Door::Boat(boat) = door {
                    *boat = self.boat(cell);
                }
            }
            self.doors = doors;
        }
    }

    /// Whether a door, what it leads to or a boat may be on the cell `i` or beside it.
    pub(super) fn watched(&self, i: usize) -> bool {
        self.ways[i].ground & WATCHED != 0
    }

    /// Whether every step takes time, so that no two cells are reached from each other at once.
    pub(super) fn advances(&self) -> bool {
        let Pace {
            land,
            water,
            roads,
            native,
            pickup,
            ..
        } = *self.pace;
        ![water, native, pickup]
            .iter()
            .chain(&land)
            .chain(&roads)
            .any(|&p| p == 0)
    }

    /// The flood `times` of `heroes` brought up to date once the cells `changed` are others
    /// ([`Land::mend`]), only the times that change found anew: first those that hung on a changed cell
    /// are given up, in their order, then they and the changed cells are flooded from what is left.
    /// Every time overwritten goes to `old`. False where a door may be touched, or two cells hang on
    /// each other: `times` is half done, and a flood from the start alone tells.
    // rule: RMG-AIM-020
    pub(super) fn refresh(
        &self,
        times: &mut [u32],
        heroes: Heroes,
        changed: &[usize],
        old: &mut Vec<(usize, u32)>,
    ) -> bool {
        let (prices, steps) = (Prices::new(self.pace, heroes.home), self.steps());
        let first = old.len();
        let mut queue = BinaryHeap::new();
        queue.extend(changed.iter().map(|&i| Reverse((times[i], i))));
        while let Some(Reverse((time, i))) = queue.pop() {
            if time == NEVER || times[i] != time || i == heroes.start {
                continue;
            }
            if self.watched(i) {
                return false;
            }
            if self.best(times, i, (&prices, &steps)) == time {
                continue;
            }
            old.push((i, time));
            times[i] = NEVER;
            self.onward(i, time, (&prices, &steps), |to, came| {
                if times[to] == came {
                    queue.push(Reverse((came, to)));
                }
            });
        }
        let given_up = first..old.len();
        let again: Vec<usize> = (old[given_up].iter().map(|o| o.0))
            .chain(changed.iter().copied())
            .collect();
        for i in again {
            let time = self.best(times, i, (&prices, &steps));
            if time < times[i] {
                old.push((i, times[i]));
                times[i] = time;
                queue.push(Reverse((time, i)));
            }
        }
        while let Some(Reverse((time, i))) = queue.pop() {
            if times[i] != time {
                continue;
            }
            if self.watched(i) {
                return false;
            }
            self.onward(i, time, (&prices, &steps), |to, came| {
                if came < times[to] {
                    old.push((to, times[to]));
                    times[to] = came;
                    queue.push(Reverse((came, to)));
                }
            });
        }
        true
    }

    /// The cells the steps from the cell `i` lead to; `steps` is [`Land::steps`].
    pub(super) fn next(&self, i: usize, steps: &[usize; 8]) -> impl Iterator<Item = usize> {
        let ways = self.ways[i];
        let mut to = ways.plain | ways.asking;
        core::iter::from_fn(move || {
            let k = (to != 0).then(|| to.trailing_zeros() as usize % 8)?;
            to &= to.wrapping_sub(1);
            Some(i.wrapping_add(steps[k]))
        })
    }

    /// Every step from the cell `i`, stood on at `time`: the cell it leads to and when.
    pub(super) fn onward(
        &self,
        i: usize,
        time: u32,
        (prices, steps): (&Prices, &[usize; 8]),
        mut each: impl FnMut(usize, u32),
    ) {
        let ways = self.ways[i];
        let mut to = ways.plain | ways.asking;
        while to != 0 {
            let k = to.trailing_zeros() as usize % 8;
            to &= to.wrapping_sub(1);
            let next = i.wrapping_add(steps[k]);
            each(next, self.came(i, next, (time, prices.of(ways, k))));
        }
    }

    /// The soonest the cells around the cell `i` lead to it.
    fn best(&self, times: &[u32], i: usize, (prices, steps): (&Prices, &[usize; 8])) -> u32 {
        let mut best = NEVER;
        for (k, step) in steps.iter().enumerate() {
            let from = i.wrapping_sub(*step);
            let Some((&ways, &time)) = self.ways.get(from).zip(times.get(from)) else {
                continue;
            };
            if (ways.plain | ways.asking) >> k & 1 != 0 && time != NEVER {
                best = best.min(self.came(from, i, (time, prices.of(ways, k))));
            }
        }
        best
    }

    /// The cell of `object`'s entrance.
    pub(super) fn entrance(&self, objects: &Objects, object: usize) -> Option<usize> {
        entrance(self.cells, objects, object)
    }
}

/// What a step costs heroes at home on one land, straight and diagonal.
#[derive(Debug, Clone)]
pub(super) struct Prices {
    /// From each land.
    land: [[u32; 2]; 16],
    /// From each road onto a road.
    roads: [[u32; 2]; 4],
}

/// The heroes a flood is for: its start and their home.
#[derive(Debug, Clone, Copy)]
pub(super) struct Heroes {
    pub(super) start: usize,
    pub(super) home: u32,
}

impl Prices {
    pub(super) fn new(pace: &Pace, home: u32) -> Self {
        let both = |straight: u32| [straight, diagonal(straight)];
        Self {
            land: core::array::from_fn(|land| both(pace.off_road(land, home))),
            roads: core::array::from_fn(|road| both(pace.roads[road % 3])),
        }
    }

    /// What the step in direction `k` from a cell of these `ways` costs.
    fn of(&self, ways: Ways, k: usize) -> u32 {
        let both = if ways.road >> k & 1 != 0 {
            self.roads[usize::from(ways.ground >> 4) % 4]
        } else {
            self.land[usize::from(ways.ground % 16)]
        };
        both[k % 2]
    }
}

/// A flood under way.
struct Flood {
    /// The least time found per place.
    times: Vec<u32>,
    queue: Queue,
    /// The Keymasters' colours whose tent was reached, a bit each.
    keys: u8,
    /// Per colour the cells whose Border Guards wait for its tent, the colours of all of them and since
    /// when.
    waiting: [Vec<(usize, u8, u32)>; COLOURS],
}

impl Flood {
    /// The cell `node` with Border Guards of `colours` come to at `time`: reached, or waited at until
    /// the first of their tents still unvisited is.
    fn pass(&mut self, node: usize, colours: u8, time: u32) {
        let missing = (colours & !self.keys).trailing_zeros();
        match self.waiting.get_mut(missing as usize) {
            Some(waiting) => waiting.push((node, colours, time)),
            None => self.reach(node, time),
        }
    }

    /// The place `node` reached at `time`, kept when it is sooner.
    #[inline]
    fn reach(&mut self, node: usize, time: u32) {
        if time < self.times[node] {
            self.times[node] = time;
            self.queue.push(time, node as u32);
        }
    }
}
