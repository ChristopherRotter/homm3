//! The passages hold (RMG-AIM-060). Step 6 puts a guard into every passage between two zones and
//! leaves the cells beside its ways to chance. Where step 13 happens to leave those open, a hero
//! walks round the guard: on four of the original's maps in five there is such a way
//! (`docs/epics/E30-log-thicket.md`). Two things are settled here, before it draws:
//!
//! 1. **What is reached.** A place the plan's own ways do not lead to from a start, but could over
//!    cells left to chance or ways of the plan that no start gets to, gets the best such way kept
//!    free: one that leads round as few guards as can be, then the shortest. So no draw cuts it
//!    off, and what follows may close every other cell.
//! 2. **Who is passed.** The plan's ways fall into realms: within one, all is reached past no
//!    guard. A cell left to chance belongs to the realm it is nearest to. A step from one realm
//!    into another is allowed if the plan's own ways lead there too, past no guard but one that
//!    this very step passes; otherwise one of its two cells is given an obstacle.
//!
//! Whoever then walks over cells still left to chance could at each step stand in that cell's realm
//! by the plan's own ways, past no guard but those passed: every way passes at least the guards of
//! one of the plan's.
//!
//! What still leads round one, on few maps: the way kept free to a place that has no other. So where
//! boats carry one start to the other's land and never back, and the way back is left to chance.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec;
use alloc::vec::Vec;

use crate::balance::{NEVER, Pace, Passages};
use crate::cells::{Cells, ENTRANCE, FREE, KEPT, OBSTACLES};
use crate::objects::Objects;
use crate::obstacles::PlanMark;

mod spared;

use spared::{Came, Guards, Spared};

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
    /// A way of the plan that no start gets to by the plan's ways, though it leads on to where one
    /// does ([`leaky`]): as good as left to chance, but kept free already.
    Idle,
    /// Left to chance.
    Chance,
}

/// Makes the passages of the map `cells` hold: marks some of the cells left to chance for obstacles
/// and some to be kept free, and says how many of each.
// rule: RMG-AIM-060
pub(crate) fn hold(cells: &mut Cells, held: &Held<'_>) -> [u32; 2] {
    let pace = Passages::pace(held.boats);
    let mut plan = Plan::new(cells, held, &pace);
    plan.keep_ways(held.starts);
    let Plan {
        open,
        plan,
        ground,
        places,
        kept,
        ..
    } = plan;
    let reached = reached(&fronts(&plan, held.starts, &vec![0; held.starts.len()]));
    // A way of the plan that no start gets to even now leads to no place: it may be closed too.
    let free: Vec<bool> = (cells.cells().iter().zip(&ground).zip(&reached))
        .map(|((c, &g), reached)| (g != Ground::Way || !reached) && PlanMark::of(c).is_some())
        .collect();
    let mut realms = Realms::new(&plan, &reached, held.starts);
    realms.spread(&open);
    let mut shut = realms.part(&open, &free);
    realms.see(&open, &places, &reached, (&free, &mut shut));
    let walled: Vec<usize> = (0..shut.len()).filter(|&i| shut[i]).collect();
    drop((open, plan));
    let kept: Vec<usize> = kept.into_iter().collect();
    [(walled, PlanMark::Obstacle), (kept, PlanMark::Kept)].map(|(list, mark)| {
        let mut changed = 0;
        for i in list {
            let cell = &mut cells.cells_mut()[i];
            changed += u32::from(PlanMark::of(cell) != Some(mark));
            mark.set(cell);
        }
        changed
    })
}

/// The plan of a map's obstacles while its ways are settled.
struct Plan<'a> {
    /// The map with every cell left to chance open, and with them closed.
    open: Passages<'a>,
    plan: Passages<'a>,
    ground: Vec<Ground>,
    /// Per placed object the cells it is visited from, but for those without.
    places: Vec<Vec<usize>>,
    /// The bits of as many guards as there are, and more.
    all: Guards,
    /// Per start the cells he gets to before any way is kept.
    first: Vec<Vec<bool>>,
    /// Per start the colours of the tents he gets to once every way is kept.
    keys: Vec<u8>,
    /// The cells to keep free.
    kept: BTreeSet<usize>,
    /// The ways among them that lead round a guard: whose, and to where.
    round: Vec<(usize, usize)>,
}

impl<'a> Plan<'a> {
    /// That of the map `cells`, `pace` being [`Passages::pace`].
    fn new(cells: &'a Cells, held: &Held<'_>, pace: &'a Pace) -> Self {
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
        let mut open = Passages::new(cells, held.objects, held.guards, pace);
        open.close(&of(&ground, Ground::Shut), true);
        // A shipyard's boat needs its cell, be it kept free already.
        let landings = open.landings();
        let chance = |i: &usize| ground[*i] == Ground::Chance;
        let kept: BTreeSet<usize> = landings.iter().copied().filter(chance).collect();
        kept.iter().for_each(|&i| ground[i] = Ground::Way);
        let mut plan = open.clone();
        plan.close(&of(&ground, Ground::Chance), true);
        let first = fronts(&plan, held.starts, &vec![0; held.starts.len()]);
        let idle: Vec<usize> = (leaky(&plan, &reached(&first), &ground).into_iter())
            .filter(|i| PlanMark::of(&cells.cells()[*i]).is_some() && !landings.contains(i))
            .collect();
        idle.iter().for_each(|&i| ground[i] = Ground::Idle);
        plan.close(&idle, true);
        let places = (0..held.objects.placed().len())
            .map(|object| open.visitors(held.objects, object))
            .filter(|visitors| !visitors.is_empty())
            .collect();
        let keys = held.starts.iter().map(|&start| open.keys(start));
        Self {
            all: vec![u64::MAX; held.guards.len() / 64 + 2],
            first: fronts(&plan, held.starts, &vec![0; held.starts.len()]),
            keys: keys.collect(),
            open,
            plan,
            ground,
            places,
            kept,
            round: Vec::new(),
        }
    }

    /// Keeps the best way free for each of the `starts` to each place he could get to: first those
    /// that lead round no guard, as what they open may spare another start one that does.
    fn keep_ways(&mut self, starts: &[usize]) {
        let mut left = starts.to_vec();
        let mut round = false;
        while !left.is_empty() {
            let before = self.kept.len();
            left.retain(|&start| self.keep(start, starts, round));
            round = self.kept.len() == before;
        }
    }

    /// Keeps those of `start` free, one after another, but for any that lead `round` a guard;
    /// whether there are such left.
    fn keep(&mut self, start: usize, starts: &[usize], round: bool) -> bool {
        while let Some(way) = self.way(start, starts) {
            if way.round && !round {
                return true;
            }
            way.cells.iter().for_each(|&i| self.ground[i] = Ground::Way);
            self.plan.close(&way.cells, false);
            if way.round {
                self.round.push((start, way.to));
            }
            self.kept.extend(way.cells);
        }
        false
    }
}

/// A way to a place.
struct Way {
    /// The cells of it the plan's ways lack.
    cells: Vec<usize>,
    /// The cell from which the place is visited.
    to: usize,
    /// Whether it leads round a guard.
    round: bool,
}

/// Per start the cells of the map `plan` he gets to once he has been in the tents of his `keys`.
fn fronts(plan: &Passages<'_>, starts: &[usize], keys: &[u8]) -> Vec<Vec<bool>> {
    let starts = starts.iter().zip(keys);
    let front = |(&start, &keys): (&usize, &u8)| {
        let past = plan.keyed(start, keys).into_iter();
        past.map(|past| past != NEVER).collect()
    };
    starts.map(front).collect()
}

/// The cells one of the starts with the `fronts` gets to.
fn reached(fronts: &[Vec<bool>]) -> Vec<bool> {
    let mut out = fronts.first().cloned().unwrap_or_default();
    for front in fronts {
        out.iter_mut().zip(front).for_each(|(o, &f)| *o |= f);
    }
    out
}

/// The ways of the map `plan` no start gets to, but joined to one that leads to where some does,
/// the cells `reached`: a sea whose boats land there. Whoever gets there walks round what guards
/// that.
fn leaky(plan: &Passages<'_>, reached: &[bool], ground: &[Ground]) -> BTreeSet<usize> {
    let mut joined: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut stack = Vec::new();
    for i in (0..reached.len()).filter(|&i| ground[i] == Ground::Way && !reached[i]) {
        let mut next = plan.leads(i);
        plan.onward(i, |to| next.push(to));
        for to in next {
            if reached[to] {
                stack.push(i);
            } else {
                joined.entry(i).or_default().push(to);
                joined.entry(to).or_default().push(i);
            }
        }
    }
    let mut out = BTreeSet::new();
    while let Some(i) = stack.pop() {
        if out.insert(i) {
            stack.extend(joined.get(&i).into_iter().flatten());
        }
    }
    out
}

impl Plan<'_> {
    /// The realms of the plan's ways and the guards each of the `starts` is spared there. For the tents
    /// he does not get to yet his keys are taken as had past nobody.
    fn spared(&self, starts: &[usize]) -> (Realms, Spared) {
        let given = starts.iter().zip(&self.keys).map(|(&start, &keys)| {
            // Those he has by the plan's ways are asked for on the way.
            let had = if keys == 0 { 0 } else { self.plan.keys(start) };
            [0, 1, 2, 3, 4, 5, 6, 7].map(|colour| match (keys & !had) >> colour & 1 {
                1 => self.all.clone(),
                _ => Guards::new(),
            })
        });
        self.spared_by(starts, &given.collect::<Vec<_>>())
    }

    /// The same with the guards each start has a tent's key without, `given` per start and colour
    /// beside those the plan's ways tell.
    fn spared_by(&self, starts: &[usize], given: &[[Guards; 8]]) -> (Realms, Spared) {
        let fronts = fronts(&self.plan, starts, &self.keys);
        let realms = Realms::new(&self.plan, &reached(&fronts), starts);
        let spared = Spared::new(&realms, &self.open, (starts, given), &self.first);
        (realms, spared)
    }

    /// The cells the plan's ways lack on the best way from where the heroes of `start`, one of the
    /// `starts`, stand to one of the places they do not get to: that which leads round the fewest
    /// guards, then joins the fewest realms no way of the plan joins past the same guards, then
    /// has the fewest cells left to chance. None if there is none left.
    fn way(&self, start: usize, starts: &[usize]) -> Option<Way> {
        let Self {
            open,
            plan,
            ground,
            places,
            ..
        } = self;
        let [stepped, stands] = plan.fronts(start);
        let lost = |visitors: &&Vec<usize>| !visitors.iter().any(|&i| stepped[i] || stands[i]);
        let lost: BTreeSet<usize> = places.iter().filter(lost).flatten().copied().collect();
        if lost.is_empty() {
            return None;
        }
        let (mut realms, spared) = self.spared(starts);
        // Per cell what a way there costs: the guards it leads round, the realms it joins amiss and its
        // cells left to chance; then how it got there, the cell before it if no hero stands there yet,
        // and what the cell itself joins, amiss by the realm that came so last.
        let mut far: Vec<[u32; 3]> = (stepped.iter())
            .map(|&stepped| if stepped { [0; 3] } else { [NEVER; 3] })
            .collect();
        let mut from: Vec<Option<Came>> = vec![None; ground.len()];
        let mut before = vec![None; ground.len()];
        let mut joins: Vec<Option<[Guards; 2]>> = vec![None; ground.len()];
        let mut amiss_by = vec![None; ground.len()];
        let mut queue = BTreeSet::new();
        let mut door = None;
        let mut set_out = (0..ground.len()).filter(|&i| stands[i]);
        loop {
            let first = set_out.next();
            let Some((cost, i)) = first.map(|i| ([0; 3], i)).or_else(|| queue.pop_first()) else {
                break;
            };
            if first.is_none() {
                if cost != far[i] {
                    continue;
                }
                // What is left behind a teleporter whose other side is come out of asks for a step onto
                // it.
                let behind = door.is_none() && stands[i] && open.carries(i);
                if behind || lost.contains(&i) {
                    let cells = core::iter::successors(Some(i), |&i| before[i]);
                    let way = Way {
                        cells: cells.filter(|&i| ground[i] != Ground::Way).collect(),
                        to: i,
                        round: cost[0] > 0,
                    };
                    // The plan's ways may lead to a Border Guard that is never his to pass.
                    if !way.cells.is_empty() {
                        if !behind {
                            return Some(
                                door.filter(|door: &Way| way.round && !door.round)
                                    .unwrap_or(way),
                            );
                        }
                        door = Some(way);
                    }
                }
                // What lies behind a Border Guard is reached once his tent is, a place of its own.
                if stands[i] || open.bars(i) != 0 {
                    continue;
                }
            }
            let own = from[i].take();
            let own = own.unwrap_or_else(|| Came::out_of(&realms, &spared, i));
            open.onward(i, |to| {
                let [round, mut amiss, mut length] = cost;
                length += u32::from(ground[to] == Ground::Chance);
                if [round, amiss, length] >= far[to] {
                    return;
                }
                let opened = (ground[to] != Ground::Way).then(|| {
                    let known = amiss_by[to].filter(|&(by, _)| by == own.realm);
                    let (_, more) =
                        known.unwrap_or_else(|| (own.realm, realms.amiss(open, own.realm, to)));
                    amiss_by[to] = Some((own.realm, more));
                    amiss += more;
                    let joins = &mut joins[to];
                    &*joins.get_or_insert_with(|| spared.joins(&realms, open, ground, to))
                });
                let came = own.onto(&spared, open, [i, to], opened);
                let cost = [came.rounds(), amiss, length];
                if cost < far[to] {
                    if !stands[to] {
                        from[to] = Some(came);
                    }
                    far[to] = cost;
                    before[to] = (!stands[i]).then_some(i);
                    queue.insert((cost, to));
                }
            });
        }
        door
    }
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
    /// Per realm the colours of the Border Guards on its cells, a bit each.
    bars: Vec<u8>,
    /// Per realm those the plan's ways lead into directly.
    onward: Vec<BTreeSet<usize>>,
    /// What [`Realms::leads`] found.
    known: BTreeMap<([usize; 2], [usize; 3]), bool>,
}

impl Realms {
    /// Those of the map `plan` with the plan's own ways alone, of which the `starts` get to the cells
    /// `reached`. A start a guard holds is a landing too: its hero set out past nobody.
    fn new(plan: &Passages<'_>, reached: &[bool], starts: &[usize]) -> Self {
        let mut out = Self {
            of: vec![NONE; reached.len()],
            onto: BTreeMap::new(),
            posts: Vec::new(),
            bars: Vec::new(),
            onward: Vec::new(),
            known: BTreeMap::new(),
        };
        let mut landing = vec![false; reached.len()];
        let held = starts.iter().filter(|&&start| plan.post(start) > 0);
        (plan.landings().iter().chain(held)).for_each(|&i| landing[i] = true);
        for first in (0..reached.len()).filter(|&i| reached[i]) {
            if out.of[first] != NONE {
                continue;
            }
            let (realm, post) = (out.posts.len(), plan.post(first));
            let bars = plan.bars(first);
            out.of[first] = realm;
            if landing[first] {
                out.onto.insert(first, realm + 1);
                out.posts.extend([0, post]);
                out.bars.extend([0, bars]);
                continue;
            }
            out.posts.push(post);
            out.bars.push(bars);
            let mut stack = vec![first];
            while let Some(i) = stack.pop() {
                plan.onward(i, |to| {
                    let joins = out.of[to] == NONE
                        && !landing[to]
                        && plan.post(to) == post
                        && plan.bars(to) == bars;
                    if joins && plan.goes(to, i) {
                        out.of[to] = realm;
                        stack.push(to);
                    }
                });
            }
        }
        out.onward = vec![BTreeSet::new(); out.posts.len()];
        for i in (0..reached.len()).filter(|&i| reached[i]) {
            // Who comes out of a teleporter without room to step back onto it does not see its
            // other side.
            let (realm, onto) = (out.of[i], out.entered(i));
            plan.onward(i, |to| {
                if out.of[to] != realm || landing[to] {
                    out.leading(realm, out.entered(to));
                }
            });
            let stays = (!plan.carries(i)).then_some(i);
            for to in plan.leads(i).into_iter().chain(stays) {
                out.leading(onto, out.of[to]);
            }
        }
        out
    }

    /// A way of the plan's leads from the realm `from` into the realm `to`, if there is one.
    fn leading(&mut self, from: usize, to: usize) {
        if to != from && to != NONE {
            self.onward[from].insert(to);
        }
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
                    let own = [open.post(to)];
                    if self.of[to] == NONE && (!past || open.passed(self.posts[realm], &own)) {
                        self.of[to] = realm;
                        queue.push_back(to);
                    }
                });
            }
        }
    }

    /// Whether the plan's ways lead from the realm `from` to the realm `to` past no guards but
    /// those of the posts `passed` of the map `open`.
    fn leads(&mut self, open: &Passages<'_>, [from, to]: [usize; 2], passed: [usize; 3]) -> bool {
        if let Some(&known) = self.known.get(&([from, to], passed)) {
            return known;
        }
        let mut seen = BTreeSet::from([from]);
        let mut stack = vec![from];
        while let Some(realm) = stack.pop() {
            for &next in &self.onward[realm] {
                if open.passed(self.posts[next], &passed) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        let leads = seen.contains(&to);
        self.known.insert(([from, to], passed), leads);
        leads
    }

    /// How many steps between the cell `cell`, opened on a way from the realm `from`, and the plan's
    /// ways around it join realms that these join past other guards alone.
    fn amiss(&mut self, open: &Passages<'_>, from: usize, cell: usize) -> u32 {
        let mut out = 0;
        let own = [self.posts[from], open.post(cell)];
        for near in open.round(cell) {
            // Who lands does not board again: a step may lead one way.
            let (there, back) = (self.entered(near), self.of[near]);
            if back == NONE || [there, back] == [from; 2] {
                continue;
            }
            let passed = [own[0], own[1], open.post(near)];
            let there = open.goes(cell, near) && !self.leads(open, [from, there], passed);
            let back = open.goes(near, cell) && !self.leads(open, [back, from], passed);
            out += u32::from(there) + u32::from(back);
        }
        out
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
                let passed = [own, open.post(to), 0];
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
                let (post, realm) = ([open.post(i), 0, 0], self.of[i]);
                let mut leads = |&to: &usize| self.leads(open, [realm, to], post);
                closed[i] |= realm != NONE && !from.iter().any(&mut leads);
            }
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(any(test, feature = "lab"))]
pub(crate) mod why;
