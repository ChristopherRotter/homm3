//! The passages hold (RMG-AIM-060). Step 6 puts a guard into every passage between two zones and
//! leaves the cells beside its ways to chance. Where step 13 happens to leave those open, a hero
//! walks round the guard: on four of the original's maps in five there is such a way
//! (`docs/epics/E30-log-thicket.md`). Two things are settled here, before it draws:
//!
//! 1. **What is reached.** A place the plan's own ways do not lead to from a start, but could over
//!    cells left to chance, gets the shortest such way kept free. So no draw cuts it off, and what
//!    follows may close every other cell.
//! 2. **Who is passed.** The plan's ways fall into realms: within one, all is reached past no
//!    guard. A cell left to chance belongs to the realm it is nearest to. A step from one realm
//!    into another is allowed if the plan's own ways lead there too, past no guard but one that
//!    this very step passes; otherwise one of its two cells is given an obstacle.
//!
//! Whoever then walks over cells still left to chance could at each step stand in that cell's realm
//! by the plan's own ways, past no guard but those passed: every way passes at least the guards of
//! one of the plan's.
//!
//! What still leads round one, on one map in some three hundred: where the plan itself leaves a part
//! of the map to chance, the way kept free to it may join two realms.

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

/// Makes the passages of the map `cells` hold: marks some of the cells left to chance for obstacles
/// and some to be kept free, and says how many of each.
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
    // A shipyard's boat needs its cell.
    let mut kept: Vec<usize> = (open.landings().into_iter())
        .filter(|&i| ground[i] == Ground::Chance)
        .collect();
    kept.iter().for_each(|&i| ground[i] = Ground::Way);
    let mut plan = open.clone();
    plan.close(&of(&ground, Ground::Chance), true);

    let places: Vec<Vec<usize>> = (0..held.objects.placed().len())
        .map(|object| open.visitors(held.objects, object))
        .filter(|visitors| !visitors.is_empty())
        .collect();
    for &start in held.starts {
        loop {
            let freed = shortest(&open, &plan.fronts(start), &places, &mut ground);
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
    let mut shut = realms.part(&open, &free);
    realms.see(&open, &places, &reached, (&free, &mut shut));
    let walled: Vec<usize> = (0..shut.len()).filter(|&i| shut[i]).collect();
    for (list, mark) in [(&walled, PlanMark::Obstacle), (&kept, PlanMark::Kept)] {
        list.iter()
            .for_each(|&i| mark.set(&mut cells.cells_mut()[i]));
    }
    [walled, kept].map(|list| list.len() as u32)
}

/// The cells left to chance on the shortest ways, on the map `open`, from where a start's heroes
/// stand, its `fronts` ([`Passages::fronts`]), to the `places` they do not get to; from here on
/// they are ways.
fn shortest(
    open: &Passages<'_>,
    [stepped, stands]: &[Vec<bool>; 2],
    places: &[Vec<usize>],
    ground: &mut [Ground],
) -> Vec<usize> {
    let cells = stepped.len();
    let lost = |visitors: &&Vec<usize>| !visitors.iter().any(|&i| stepped[i] || stands[i]);
    let mut lost: Vec<Vec<usize>> = places.iter().filter(lost).cloned().collect();
    let mut out = Vec::new();
    if lost.is_empty() {
        return out;
    }
    // One may lie behind a teleporter whose other side is come out of, but not stepped onto.
    lost.extend(
        (0..cells)
            .filter(|&i| stands[i] && !stepped[i] && open.carries(i))
            .map(|i| vec![i]),
    );
    // Per cell how many left to chance lead to it at least, and the cell before it on that way if
    // no hero stands there yet.
    let mut far = vec![NEVER; cells];
    let mut before = vec![None; cells];
    let mut queue: VecDeque<usize> = (0..cells).filter(|&i| stands[i]).collect();
    let there = queue.iter().filter(|&&i| stepped[i]);
    there.for_each(|&i| far[i] = 0);
    while let Some(i) = queue.pop_front() {
        // A teleporter on the way is a place of its own and so is a Border Guard's tent: what lies
        // behind is reached once they are.
        if !stands[i] && open.stops(i) {
            continue;
        }
        open.onward(i, |to| {
            if far[to] != NEVER {
                return;
            }
            let (near, way) = if stands[i] {
                (0, None)
            } else {
                (far[i], Some(i))
            };
            before[to] = way;
            // A part of the plan no start reaches is entered once and walked through whole.
            if ground[to] == Ground::Chance {
                far[to] = near + 1;
                queue.push_back(to);
            } else {
                far[to] = near;
                queue.push_front(to);
            }
        });
    }
    for visitors in lost {
        // Where nothing stops him first: a Border Guard's cell may never be his.
        let found = visitors.iter().copied().filter(|&i| far[i] != NEVER);
        let mut at = found.min_by_key(|&i| (open.stops(i), far[i], i));
        while let Some(i) = at {
            if ground[i] == Ground::Chance {
                ground[i] = Ground::Way;
                out.push(i);
            }
            at = before[i];
        }
    }
    out
}

/// No realm's number.
const NONE: usize = usize::MAX;

/// The realms of a plan's ways: cells of one post, or of none, joined by steps both ways.
#[derive(Debug)]
struct Realms {
    /// Per cell its realm; [`NONE`]: no start gets there. That of a landing
    /// ([`Passages::landings`]) is of who came there otherwise than by a step.
    of: Vec<usize>,
    /// Per landing the realm of who steps onto it: its guard asks him, and a teleporter carries him
    /// away.
    onto: BTreeMap<usize, usize>,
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
            onto: BTreeMap::new(),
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
        let landings = plan.landings();
        for first in (0..reached.len()).filter(|&i| reached[i]) {
            if out.of[first] != NONE {
                continue;
            }
            let (realm, post) = (out.posts.len(), plan.post(first));
            out.of[first] = realm;
            if landings.contains(&first) {
                out.onto.insert(first, realm + 1);
                out.posts.extend([0, post]);
                continue;
            }
            out.posts.push(post);
            let mut stack = vec![first];
            while let Some(i) = stack.pop() {
                plan.onward(i, |to| {
                    let alike = plan.post(to) == post && !landings.contains(&to);
                    if out.of[to] == NONE && alike && back(to, i) {
                        out.of[to] = realm;
                        stack.push(to);
                    }
                });
            }
        }
        out.onward = vec![BTreeSet::new(); out.posts.len()];
        for i in (0..reached.len()).filter(|&i| reached[i]) {
            let mut next = Vec::new();
            plan.onward(i, |to| next.push(out.entered(to)));
            let stays = (!plan.carries(i)).then_some(i);
            let ends = plan.leads(i).into_iter().chain(stays).map(|to| out.of[to]);
            // Who comes out of a teleporter without room to step back onto it does not see its
            // other side.
            let (next, ends) = (next.into_iter(), ends.collect::<Vec<_>>().into_iter());
            out.onward[out.of[i]].extend(next.filter(|&realm| realm != NONE));
            let onto = out.entered(i);
            out.onward[onto].extend(ends.filter(|&realm| realm != NONE));
        }
        out
    }

    /// The realm of who steps onto the cell `to`.
    fn entered(&self, to: usize) -> usize {
        self.onto.get(&to).copied().unwrap_or(self.of[to])
    }

    /// Every other cell of the map `open` that the starts could get to belongs to the realm nearest
    /// to it: to one whose post it is past too, as far as those lead, then to any.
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

    /// Whether the plan's ways lead from the realm `from` to the realm `to` past no guards but
    /// those of the posts `passed` of the map `open`.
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

    /// The cells to close so that every step on the map `open` from one realm into another is one
    /// the plan's ways could take: of its two cells the one it leads to if that is `free` to be
    /// closed, else the other.
    fn part(&mut self, open: &Passages<'_>, free: &[bool]) -> Vec<bool> {
        let mut closed = vec![false; free.len()];
        for i in 0..free.len() {
            if self.of[i] == NONE {
                continue;
            }
            let mut away = Vec::new();
            open.onward(i, |to| {
                if self.entered(to) != self.of[i] {
                    away.push(to);
                }
            });
            // Who came to a landing otherwise than by a step has passed nobody there.
            let own = if self.onto.contains_key(&i) {
                0
            } else {
                open.post(i)
            };
            for to in away {
                let passed = [own, open.post(to)];
                let realms = [self.of[i], self.entered(to)];
                if !closed[i] && !closed[to] && !self.leads(open, realms, passed) {
                    let shut = if free[to] { to } else { i };
                    closed[shut] = free[shut];
                }
            }
        }
        closed
    }

    /// Closes the cells from which one of the `places`, each its visitors' cells, is visited from
    /// beside it though the plan's ways, which lead to the cells `reached`, do not lead from there
    /// to where they visit it.
    fn see(
        &mut self,
        open: &Passages<'_>,
        places: &[Vec<usize>],
        reached: &[bool],
        (free, closed): (&[bool], &mut [bool]),
    ) {
        for visitors in places {
            let from: Vec<usize> = (visitors.iter())
                .filter(|&&i| reached[i])
                .map(|&i| self.of[i])
                .collect();
            for &i in visitors.iter().filter(|&&i| free[i] && !from.is_empty()) {
                let (post, realm) = ([open.post(i); 2], self.of[i]);
                let mut leads = |&to: &usize| self.leads(open, [realm, to], post);
                closed[i] |= realm != NONE && !from.iter().any(&mut leads);
            }
        }
    }
}

#[cfg(test)]
mod tests;
