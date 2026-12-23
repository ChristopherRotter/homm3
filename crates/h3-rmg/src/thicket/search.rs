//! The search over the obstacles (RMG-AIM-061): on the finished map obstacles near guards are taken
//! away, put up and grown again, one move at a time, and a move stays only if the strategic balance
//! is fairer for it. How soon each start gets to a mine, a treasure or an enemy hangs on few gaps
//! (`docs/epics/E30-log-thicket.md`).
//!
//! Only cells the plan leaves to chance ([`super::Thicket::marks`]) are opened or closed, so a
//! passage that holds ([`super::hold`]) still does and no place is cut off. Roads and rivers are
//! drawn by now: what they cross stays open, and an obstacle a river comes out of stays.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::Rng;

use crate::balance::{BalanceMeasure, Crossing, Fairness, TravelFrame, Travels, entrance};
use crate::cells::Cells;
use crate::generate::GeneratedMap;
use crate::objectives::Objectives;
use crate::objects::{MONSTERS, Objects};
use crate::obstacles::{ObstacleInput, PlanMark, Refill};
use crate::painter::{ROCK, WATER};
use crate::rivers::DELTA;

/// What the search goes by.
#[derive(Debug, Clone)]
struct Search<'a> {
    pub frame: &'a TravelFrame,
    pub fairness: &'a Fairness,
    /// The plan ([`super::Thicket::marks`]).
    pub marks: &'a [Option<PlanMark>],
    /// The objects placed before the first obstacle.
    pub placed: usize,
    /// How many moves it makes.
    pub moves: u16,
}

/// What a search did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sought {
    /// The moves it made.
    pub moves: u16,
    /// Those that stayed.
    pub taken: u16,
    /// The cells closed on the map as it came and open now.
    pub opened: u32,
    /// The cells open then and closed now.
    pub closed: u32,
    /// The balance's total before it ([`crate::BalanceReport::total`]).
    pub before: u32,
}

/// Of ten moves those at a guard: all the cells two steps from it.
const AT_GUARDS: u32 = 6;
/// Of ten moves those that open, those that close; the others grow anew what stands there.
const OPEN: u32 = 4;
const CLOSE: u32 = 4;
/// How far a guard's own cells reach, and how far from them a cell is near it.
const REACH: i32 = 1;
const NEAR: i32 = 2;

/// How unfair a map is: how far its balance is above its bounds, then its total.
type Unfair = (u32, u32);

/// A map under the search.
struct Board<'a> {
    refill: Refill<'a>,
    /// The balance's travels on it.
    crossing: Crossing<'a>,
    /// The entrances each start got to on the map as it came: of the balance's places and of all
    /// else placed before the first obstacle, a teleporter, a Border Guard's tent.
    reached: Vec<(usize, usize)>,
    now: Unfair,
}

/// Where the moves are made. Every cell is on land and left to chance by the plan.
#[derive(Debug, Default)]
struct Spots {
    /// Per guard on one of the plan's ways its cell and those two steps from it.
    rings: Vec<(usize, Vec<usize>)>,
    /// The cells near a guard that heroes wait for.
    near: Vec<usize>,
    /// All of them.
    all: Vec<usize>,
}

/// The cells up to `reach` steps from `cell`, row by row.
fn around(cells: &Cells, cell: usize, reach: i32) -> Vec<usize> {
    let (width, height, _) = cells.size();
    let i = cell as i32;
    let [x, y, z] = [i % width, i / width % height, i / (width * height)];
    let steps = (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| [dx, dy]));
    let near = steps.filter_map(|[dx, dy]| cells.index(x + dx, y + dy, z));
    near.collect()
}

/// One of `of`, which are some.
fn pick<'a, T>(rng: &mut Rng, of: &'a [T]) -> &'a T {
    &of[rng.below(of.len() as u32) as usize]
}

/// Moves the obstacles of the finished map `map` until it is fairer, [`Objectives::moves`] times at
/// most, with the draws of `rng`. Its reports are those of the map before.
pub(crate) fn seek(
    map: &mut GeneratedMap,
    objectives: &Objectives,
    input: &ObstacleInput<'_>,
    rng: &mut Rng,
) {
    let frame = TravelFrame::new(map, &objectives.fairness.pace);
    if let Some(thicket) = &mut map.thicket {
        let search = Search {
            frame: &frame,
            fairness: &objectives.fairness,
            marks: &thicket.marks,
            placed: thicket.placed,
            moves: objectives.moves,
        };
        thicket.sought = Some(search.run(input, (&mut map.cells, &mut map.objects), rng));
    }
}

impl Search<'_> {
    /// Moves the obstacles of the map of `cells` and `objects` with the draws of `rng`.
    // rule: RMG-AIM-061
    fn run(
        &self,
        input: &ObstacleInput<'_>,
        (cells, objects): (&mut Cells, &mut Objects),
        rng: &mut Rng,
    ) -> Sought {
        let (first, placed) = (cells.clone(), objects.clone());
        let crossing = Crossing::new(self.frame, &first, &placed, &self.fairness.pace);
        let mut board = Board {
            now: self.unfair(crossing.travels()),
            reached: self.reached(&crossing, &first, &placed),
            crossing,
            refill: Refill::new(input, cells, objects),
        };
        let mut out = Sought {
            before: board.now.1,
            ..Sought::default()
        };
        let spots = self.spots(&first, &placed);
        while !spots.all.is_empty() && out.moves < self.moves && board.now > (0, 0) {
            out.moves += 1;
            out.taken += u16::from(self.step(&mut board, &spots, rng));
        }
        let now = board.refill.cells();
        for cell in 0..self.marks.len() {
            let (was, is) = (first.shut(cell), now.shut(cell));
            out.opened += u32::from(was && !is);
            out.closed += u32::from(is && !was);
        }
        board.refill.finish();
        out
    }

    /// Each start and an entrance it gets to of the objects placed before the first obstacle.
    fn reached(
        &self,
        crossing: &Crossing<'_>,
        cells: &Cells,
        objects: &Objects,
    ) -> Vec<(usize, usize)> {
        let doors: BTreeSet<usize> = (0..self.placed)
            .filter_map(|object| entrance(cells, objects, object))
            .collect();
        let pairs = (0..crossing.travels().starts.len())
            .flat_map(|start| doors.iter().map(move |&door| (start, door)));
        pairs
            .filter(|&(start, door)| crossing.gets_to(start, door))
            .collect()
    }

    fn unfair(&self, travels: &Travels) -> Unfair {
        let measure = BalanceMeasure::of(travels, self.fairness);
        let each = measure.scores.iter().zip(self.fairness.bounds);
        let above =
            each.map(|(&score, bound)| score.saturating_sub(bound.map_or(score, u32::from)));
        (above.sum(), measure.total(&self.fairness.weights))
    }

    fn spots(&self, cells: &Cells, objects: &Objects) -> Spots {
        let loose = |&i: &usize| {
            let land = cells.cells()[i].land();
            self.marks[i] == Some(PlanMark::Loose) && ![WATER, ROCK].map(u32::from).contains(&land)
        };
        let stands = |object: usize| entrance(cells, objects, object);
        let monsters = (0..self.placed)
            .filter(|&object| objects.placed()[object].class == MONSTERS as u32)
            .filter_map(stands);
        let ring = |own: usize| {
            let held = around(cells, own, REACH);
            let way = held.iter().any(|&i| self.marks[i] == Some(PlanMark::Kept));
            let ring = around(cells, own, NEAR).into_iter();
            let ring = ring.filter(|i| way && !held.contains(i)).filter(loose);
            (own, ring.collect::<Vec<_>>())
        };
        let near: BTreeSet<usize> = (self.frame.beaten(&self.fairness.pace))
            .filter(|&(_, opens)| opens > 0)
            .filter_map(|(object, _)| stands(object))
            .flat_map(|own| around(cells, own, REACH + NEAR))
            .filter(loose)
            .collect();
        Spots {
            rings: monsters
                .map(ring)
                .filter(|(_, ring)| !ring.is_empty())
                .collect(),
            near: near.into_iter().collect(),
            all: (0..self.marks.len()).filter(loose).collect(),
        }
    }

    /// Whether `object` is an obstacle that may be taken away: no river comes out of it or runs
    /// past.
    fn lifts(&self, board: &Board<'_>, object: usize) -> bool {
        let river = |cell: usize| board.refill.cells().cells()[cell].river() != 0;
        let class = board.refill.objects().placed()[object].class;
        object >= self.placed
            && class != DELTA as u32
            && !board.refill.under(object, false).into_iter().any(river)
    }

    /// Whether an obstacle may be put up on the cell `cell`.
    fn closes(&self, cells: &Cells, cell: usize) -> bool {
        let c = &cells.cells()[cell];
        self.marks[cell] == Some(PlanMark::Loose)
            && !cells.shut(cell)
            && cells.objects_of(cell).is_empty()
            && c.land() != u32::from(WATER)
            && c.road() == 0
            && c.river() == 0
    }

    /// One move, which stays if the map is fairer for it and every place is reached by those who
    /// got there; else the map is as it was. Whether it stays.
    fn step(&self, board: &mut Board<'_>, spots: &Spots, rng: &mut Rng) -> bool {
        board.refill.mark();
        board.crossing.mark();
        if self.moved(board, spots, rng) {
            let unfair = self.unfair(board.crossing.travels());
            let still = |&(start, door): &(usize, usize)| board.crossing.gets_to(start, door);
            if unfair < board.now && board.reached.iter().all(still) {
                board.now = unfair;
                return true;
            }
        }
        board.refill.undo();
        board.crossing.undo();
        false
    }

    /// Makes a move. False where it is not to be made or changes no time the balance reads.
    fn moved(&self, board: &mut Board<'_>, spots: &Spots, rng: &mut Rng) -> bool {
        let cells = board.refill.cells();
        // The cells meant, and all those that may change with them.
        let at_guard = !spots.rings.is_empty() && rng.below(10) < AT_GUARDS;
        let (meant, field) = if at_guard {
            let (own, ring) = pick(rng, &spots.rings);
            (ring.clone(), around(cells, *own, NEAR))
        } else {
            let near = !spots.near.is_empty() && rng.below(2) == 0;
            let middle = *pick(rng, if near { &spots.near } else { &spots.all });
            (vec![middle], around(cells, middle, 1 + rng.below(2) as i32))
        };
        let on = |cell: usize| cells.objects_of(cell).iter().map(|&o| o as usize);
        // What is taken away, the cells that stay open for it, those an obstacle grows from.
        let [mut lift, mut clear, mut from] = [const { BTreeSet::new() }; 3];
        let kind = rng.below(10);
        let (open, close) = (kind < OPEN, (OPEN..OPEN + CLOSE).contains(&kind));
        if open {
            for cell in meant {
                if cells.shut(cell) && on(cell).all(|o| self.lifts(board, o)) {
                    clear.insert(cell);
                    lift.extend(on(cell));
                }
            }
        } else if close {
            from.extend(meant.into_iter().filter(|&cell| self.closes(cells, cell)));
        } else {
            let there = field.iter().flat_map(|&cell| on(cell));
            lift.extend(there.filter(|&o| self.lifts(board, o)));
        }
        let mut bared = BTreeSet::new();
        for object in lift {
            bared.extend(board.refill.lift(object));
        }
        // Told before anything grows, which costs more: whether what is opened, or would be closed,
        // changes any time.
        for &cell in &bared {
            board.crossing.close(cell, false);
        }
        for &cell in &from {
            board.crossing.close(cell, true);
        }
        let told = board.crossing.refresh();
        board.crossing.undo();
        if !told {
            return false;
        }
        let mut loose = BTreeSet::new();
        for &cell in bared.difference(&clear) {
            match self.marks[cell] {
                Some(PlanMark::Obstacle) => from.insert(cell),
                _ => loose.insert(cell),
            };
        }
        // Ring by ring a guard's surroundings are walled whole; elsewhere what grows may spread.
        if !(open || close && at_guard) {
            let cells = board.refill.cells();
            let spread = field.into_iter().filter(|&cell| self.closes(cells, cell));
            loose.extend(spread.filter(|cell| !from.contains(cell)));
        }
        let [from, loose] = [from, loose].map(|of| of.into_iter().collect::<Vec<_>>());
        board.refill.grow(&from, &loose, rng.next_u32() >> 1);
        for &cell in from.iter().chain(&loose).chain(&clear) {
            let (was, is) = (bared.contains(&cell), board.refill.cells().shut(cell));
            // Where the plan asks for an obstacle one has to fit again.
            if was && !is && self.marks[cell] == Some(PlanMark::Obstacle) {
                return false;
            }
            if was != is {
                board.crossing.close(cell, is);
            }
        }
        board.crossing.refresh()
    }
}

#[cfg(test)]
mod tests;
