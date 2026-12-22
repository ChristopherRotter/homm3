//! The passages hold (RMG-AIM-060). Step 6 puts a guard into every passage between two zones and leaves
//! the cells beside its ways to chance. Where step 13 happens to leave those open, a hero walks round the
//! guard: on three of the original's maps in four there is such a way (`docs/epics/E30-log-thicket.md`).
//! Two things are settled here, before it draws:
//!
//! 1. **What is reached.** A place the plan's own ways do not lead to from a start, but could over cells
//!    left to chance, gets the shortest such way kept free. So no draw cuts it off, and what follows may
//!    close every other cell.
//! 2. **Who is passed.** The plan's ways fall into realms: within one, all is reached past no guard. A
//!    cell left to chance belongs to the realm it is nearest to. A step from one realm into another is
//!    allowed if the plan's own ways lead there too, past no guard but one that this very step passes;
//!    otherwise one of its two cells is given an obstacle.
//!
//! Whoever then walks over cells still left to chance could at each step stand in that cell's realm by the
//! plan's own ways, past no guard but those passed: every way passes at least the guards of one of the
//! plan's.
//!
//! What still leads round one, on two maps in a hundred: a teleporter is taken to join what lies on its
//! sides; a cell kept free for a place may lie between two
//! realms; an object visited from beside it may be seen from another one's cell; an obstacle on the water
//! may move a shipyard's boat; and no obstacle may fit where the plan asks for one.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec;
use alloc::vec::Vec;

use crate::balance::{NEVER, Passages};
use crate::cells::{Cells, ENTRANCE, FREE, KEPT, OBSTACLES};
use crate::objects::Objects;
use crate::obstacles::PlanMark;

/// What the passages are held for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Held<'a> {
    pub objects: &'a Objects,
    /// The passages' guards, by their objects.
    pub guards: &'a [usize],
    /// The cells the starts' heroes set out from.
    pub starts: &'a [usize],
    /// Whether heroes buy boats: then a landing may lead round a guard too.
    pub boats: bool,
}

/// What a cell is before step 13.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ground {
    /// Closed: under an object, rock, or marked for an obstacle.
    Shut,
    /// The plan's own way: kept free, or an object's entrance.
    Way,
    /// Left to chance.
    Chance,
}

/// Makes the passages of the map `cells` hold: marks some of the cells left to chance for obstacles and
/// some to be kept free, and says how many of each.
// rule: RMG-AIM-060
pub(crate) fn hold(cells: &mut Cells, held: &Held<'_>) -> [u32; 2] {
    let pace = Passages::pace(held.boats);
    let mut ground: Vec<Ground> = (cells.cells().iter())
        .map(|c| match c.tile_data {
            d if d & FREE == 0 || d & OBSTACLES != 0 => Ground::Shut,
            d if d & (KEPT | ENTRANCE) != 0 || c.pending_guard & 1 != 0 => Ground::Way,
            _ => Ground::Chance,
        })
        .collect();
    let of = |ground: &[Ground], kind| -> Vec<usize> {
        let all = ground.iter().enumerate().filter(|&(_, &g)| g == kind);
        all.map(|(i, _)| i).collect()
    };
    // Every cell left to chance open, then closed.
    let mut open = Passages::new(cells, held.objects, held.guards, &pace);
    open.close(&of(&ground, Ground::Shut), true);
    let mut plan = open.clone();
    plan.close(&of(&ground, Ground::Chance), true);

    let places: Vec<Vec<usize>> = (0..held.objects.placed().len())
        .map(|object| open.visitors(held.objects, object))
        .filter(|visitors| !visitors.is_empty())
        .collect();
    let mut kept = Vec::new();
    for &start in held.starts {
        loop {
            let freed = shortest(&open, &plan.flood(start), &places, &mut ground);
            if freed.is_empty() {
                break;
            }
            plan.close(&freed, false);
            kept.extend(freed);
        }
    }
    let mut reached = vec![false; ground.len()];
    for &start in held.starts {
        for (reached, front) in reached.iter_mut().zip(plan.flood(start)) {
            *reached |= front != NEVER;
        }
    }
    let free: Vec<bool> = (cells.cells().iter().enumerate())
        .map(|(i, c)| (ground[i] == Ground::Chance || !reached[i]) && PlanMark::of(c).is_some())
        .collect();
    let mut realms = Realms::new(&plan, &reached);
    realms.spread(&open);
    let walled = realms.part(&open, &free);
    for (list, mark) in [(&walled, PlanMark::Obstacle), (&kept, PlanMark::Kept)] {
        list.iter()
            .for_each(|&i| mark.set(&mut cells.cells_mut()[i]));
    }
    [walled, kept].map(|list| list.len() as u32)
}

/// The cells left to chance on the shortest ways, on the map `open`, from what a start's `front` reaches to
/// the `places` it does not; from here on they are ways.
fn shortest(
    open: &Passages<'_>,
    front: &[u32],
    places: &[Vec<usize>],
    ground: &mut [Ground],
) -> Vec<usize> {
    let lost: Vec<&Vec<usize>> = (places.iter())
        .filter(|visitors| Passages::least(front, visitors) == NEVER)
        .collect();
    let mut out = Vec::new();
    if lost.is_empty() {
        return out;
    }
    // Per cell how many left to chance lead to it at least, and the cell before it on that way.
    let mut far = vec![NEVER; front.len()];
    let mut before = vec![0; front.len()];
    let mut queue: VecDeque<usize> = (0..front.len()).filter(|&i| front[i] != NEVER).collect();
    queue.iter().for_each(|&i| far[i] = 0);
    while let Some(i) = queue.pop_front() {
        // A teleporter on the way is a place of its own and so is a Border Guard's tent: what lies behind
        // is reached once they are.
        if front[i] == NEVER && open.stops(i) {
            continue;
        }
        open.onward(i, |to| {
            if far[to] != NEVER {
                return;
            }
            before[to] = i;
            // A part of the plan no start reaches is entered once and walked through whole.
            if ground[to] == Ground::Chance {
                far[to] = far[i] + 1;
                queue.push_back(to);
            } else {
                far[to] = far[i];
                queue.push_front(to);
            }
        });
    }
    for visitors in lost {
        let nearest = visitors.iter().copied().min_by_key(|&i| (far[i], i));
        let mut at = nearest.filter(|&i| far[i] != NEVER);
        while let Some(i) = at {
            if ground[i] == Ground::Chance {
                ground[i] = Ground::Way;
                out.push(i);
            }
            at = (front[i] == NEVER).then_some(before[i]);
        }
    }
    out
}

/// No realm's number.
const NONE: usize = usize::MAX;

/// The realms of a plan's ways: cells of one post, or of none, joined by steps both ways.
#[derive(Debug)]
struct Realms {
    /// Per cell its realm; [`NONE`]: no start gets there.
    of: Vec<usize>,
    /// Per realm the post that holds its cells, 0: nobody.
    posts: Vec<usize>,
    /// Per realm those the plan's ways lead into directly.
    onward: Vec<BTreeSet<usize>>,
    /// What [`Realms::leads`] found.
    known: BTreeMap<[[usize; 2]; 2], bool>,
}

impl Realms {
    /// Those of the map `plan` with the plan's own ways alone, of which the starts get to the cells
    /// `reached`.
    fn new(plan: &Passages<'_>, reached: &[bool]) -> Self {
        let mut out = Self {
            of: vec![NONE; reached.len()],
            posts: Vec::new(),
            onward: Vec::new(),
            known: BTreeMap::new(),
        };
        // The steps that may join: a cell's are few, its own way back is looked up among them.
        let back = |to: usize, from: usize| {
            let mut found = false;
            plan.onward(to, |back| found |= back == from);
            found
        };
        for first in (0..reached.len()).filter(|&i| reached[i]) {
            if out.of[first] != NONE {
                continue;
            }
            let (realm, post) = (out.posts.len(), plan.post(first));
            out.posts.push(post);
            out.of[first] = realm;
            let mut stack = vec![first];
            while let Some(i) = stack.pop() {
                plan.onward(i, |to| {
                    if out.of[to] == NONE && plan.post(to) == post && back(to, i) {
                        out.of[to] = realm;
                        stack.push(to);
                    }
                });
            }
        }
        out.onward = vec![BTreeSet::new(); out.posts.len()];
        for i in (0..reached.len()).filter(|&i| reached[i]) {
            let mut next = plan.leads(i);
            plan.onward(i, |to| next.push(to));
            // Who comes out of a teleporter without room to step back onto it does not see its other side.
            let next = next.into_iter().map(|to| out.of[to]);
            out.onward[out.of[i]].extend(next.filter(|&realm| realm != NONE));
        }
        out
    }

    /// Every other cell of the map `open` that the starts could get to belongs to the realm nearest to it:
    /// to one whose post it is past too, as far as those lead, then to any.
    fn spread(&mut self, open: &Passages<'_>) {
        for past in [true, false] {
            let known = (0..self.of.len()).filter(|&i| self.of[i] != NONE);
            let mut queue: VecDeque<usize> = known.collect();
            while let Some(i) = queue.pop_front() {
                let realm = self.of[i];
                open.onward(i, |to| {
                    let own = [open.post(to); 2];
                    if self.of[to] == NONE && (!past || open.passed(self.posts[realm], own)) {
                        self.of[to] = realm;
                        queue.push_back(to);
                    }
                });
            }
        }
    }

    /// Whether the plan's ways lead from the realm `from` to the realm `to` past no guards but those of the
    /// posts `passed` of the map `open`.
    fn leads(&mut self, open: &Passages<'_>, [from, to]: [usize; 2], passed: [usize; 2]) -> bool {
        if let Some(&known) = self.known.get(&[[from, to], passed]) {
            return known;
        }
        let mut seen = BTreeSet::from([from]);
        let mut stack = vec![from];
        while let Some(realm) = stack.pop() {
            for &next in &self.onward[realm] {
                if open.passed(self.posts[next], passed) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        let leads = seen.contains(&to);
        self.known.insert([[from, to], passed], leads);
        leads
    }

    /// The cells to close so that every step on the map `open` from one realm into another is one the
    /// plan's ways could take: of its two cells the one it leads to if that is `free` to be closed, else the
    /// other.
    fn part(&mut self, open: &Passages<'_>, free: &[bool]) -> Vec<usize> {
        let mut closed = vec![false; free.len()];
        for i in 0..free.len() {
            if self.of[i] == NONE {
                continue;
            }
            let mut away = Vec::new();
            open.onward(i, |to| {
                if self.of[to] != self.of[i] {
                    away.push(to);
                }
            });
            for to in away {
                let passed = [i, to].map(|cell| open.post(cell));
                let realms = [i, to].map(|cell| self.of[cell]);
                if !closed[i] && !closed[to] && !self.leads(open, realms, passed) {
                    let shut = if free[to] { to } else { i };
                    closed[shut] = free[shut];
                }
            }
        }
        (0..free.len()).filter(|&i| closed[i]).collect()
    }
}

#[cfg(test)]
mod tests;
