//! The passages hold (RMG-AIM-060). Step 6 puts a guard into every passage between two zones and
//! leaves the cells beside its ways to chance. Where step 13 happens to leave those open, a hero
//! walks round the guard: on four of the original's maps in five there is such a way
//! (`docs/epics/E30-log-thicket.md`). Two things are settled here, before it draws:
//!
//! 1. **What is reached.** A place the plan's own ways do not lead to from a start, but could over
//!    cells left to chance or ways of the plan that no start gets to, gets the best such way kept
//!    free: one that leads round as few guards as can be, then the shortest. So no draw cuts it
//!    off, and what follows may close every other cell. A way leads round one too where it opens
//!    an entrance or a gate the plan's own ways never reached, and behind it lies what he holds;
//!    and so does a shipyard's boat on a cell the plan's ways did not have.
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
//! `why` shows of each such way that whatever else is opened cuts a place off or leads round a guard
//! as well: on all of the 619 and 746 maps counted, and on all but a few in ten thousand of the
//! tests' small ones, on which every choice is tried.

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
        walled,
        ..
    } = plan;
    let reached = reached(
        &fronts(&plan, held.starts, &vec![0; held.starts.len()]),
        ground.len(),
    );
    // A way of the plan that no start gets to even now leads to no place: it may be closed too.
    let free: Vec<bool> = (cells.cells().iter().zip(&ground).zip(&reached))
        .map(|((c, &g), reached)| (g != Ground::Way || !reached) && PlanMark::of(c).is_some())
        .collect();
    let mut realms = Realms::new(&plan, &reached, held.starts);
    realms.spread(&open);
    let mut shut = realms.part(&open, &free);
    realms.see(&open, &places, &reached, (&free, &mut shut));
    let shut = (0..shut.len()).filter(|&i| shut[i]);
    let walled: Vec<usize> = walled.into_iter().chain(shut).collect();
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
#[derive(Clone)]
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
    /// The cells of boats closed, as they led round a guard.
    walled: Vec<usize>,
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
        let mut plan = open.clone();
        plan.close(&of(&ground, Ground::Chance), true);
        let first = fronts(&plan, held.starts, &vec![0; held.starts.len()]);
        // A shipyard's boat needs its cell.
        let landings = open.landings();
        let idle: Vec<usize> = (leaky(&plan, &reached(&first, ground.len()), &ground).into_iter())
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
            first,
            keys: keys.collect(),
            open,
            plan,
            ground,
            places,
            kept: BTreeSet::new(),
            walled: Vec::new(),
            round: Vec::new(),
        }
    }

    /// Keeps the best way free for each of the `starts` to each place he could get to. The ways kept
    /// for the first of them may leave a later one none but round a guard: he comes first then, each
    /// once at most, and the ways that lead round the fewest stay.
    fn keep_ways(&mut self, starts: &[usize]) {
        self.keep_boats(starts);
        let mut order = starts.to_vec();
        let (mut ways, mut fewest) = self.kept_in(&order, starts);
        let mut last = ways.round.clone();
        let mut first = BTreeSet::new();
        while fewest > 0
            && let Some(&(start, _)) = last.get(self.round.len())
            && first.insert(start)
        {
            order.retain(|&other| other != start);
            order.insert(0, start);
            let (other, past) = self.kept_in(&order, starts);
            last.clone_from(&other.round);
            if past < fewest {
                (ways, fewest) = (other, past);
            }
        }
        *self = ways;
    }

    /// The plan with those ways kept for the `starts` in the `order` given, and how many guards are
    /// walked round for them.
    fn kept_in(&self, order: &[usize], starts: &[usize]) -> (Self, u32) {
        let mut ways = self.clone();
        let kept = ways.keep_all(order, starts);
        let mut past = 0;
        if !kept.is_empty() {
            past = ways.past(self, starts);
        }
        if past > 0 {
            // What one way opened a later one may have made needless.
            let all: Vec<(usize, Vec<bool>)> = (starts.iter())
                .map(|&start| (start, ways.gets(&ways.plan, start)))
                .collect();
            for (of, cells) in kept {
                ways.plan.close(&cells, true);
                // The start it was kept for tells soonest.
                let (own, others) = all
                    .iter()
                    .partition::<Vec<_>, _>(|&&(start, _)| start == of);
                let mut each = own.into_iter().chain(others);
                if each.all(|(start, all)| ways.gets(&ways.plan, *start) == *all) {
                    for i in cells {
                        ways.ground[i] = self.ground[i];
                        ways.kept.remove(&i);
                    }
                } else {
                    ways.plan.close(&cells, false);
                }
            }
            past = ways.past(self, starts);
        }
        if past == 0 {
            ways.round.truncate(self.round.len());
        }
        (ways, past)
    }

    /// How many guards the `starts` get somewhere without that they have to pass by the ways of the
    /// plan `before`, summed over them.
    fn past(&self, before: &Self, starts: &[usize]) -> u32 {
        let none = vec![[(); 8].map(|()| Guards::new()); starts.len()];
        let [before, after] = [before, self].map(|plan| plan.spared_by(starts, &none));
        let of = starts.len();
        (0..of).map(|s| gained(&before, &after, (s, of))).sum()
    }

    /// Which places the heroes of `start` get to on the map `on`.
    fn gets(&self, on: &Passages<'_>, start: usize) -> Vec<bool> {
        let [stepped, stands] = on.fronts(start);
        let there = |visitors: &Vec<usize>| visitors.iter().any(|&i| stepped[i] || stands[i]);
        self.places.iter().map(there).collect()
    }

    /// Keeps those ways for the `starts` in the `order` given: first those that lead round no guard,
    /// as what they open may spare another start one that does. Says for whom each was kept, and its
    /// cells.
    fn keep_all(&mut self, order: &[usize], starts: &[usize]) -> Vec<(usize, Vec<usize>)> {
        // Each with the places he could get to, as for no other is a way to be sought; and with the way
        // found for him that leads round a guard, which stands until another way is kept.
        let could = |&start: &usize| (start, self.gets(&self.open, start), None);
        let mut left: Vec<(usize, Vec<bool>, Option<(usize, Way)>)> =
            order.iter().map(could).collect();
        let mut round = false;
        let mut kept = Vec::new();
        while !left.is_empty() {
            let before = kept.len();
            left.retain_mut(|(start, could, found)| {
                loop {
                    let known = found.take().filter(|&(at, _)| at == kept.len());
                    let way = known.map(|(_, way)| way);
                    let Some(way) = way.or_else(|| self.way((*start, could), starts)) else {
                        return false;
                    };
                    if way.round && !round {
                        *found = Some((kept.len(), way));
                        return true;
                    }
                    kept.push((*start, self.keep(*start, way)));
                }
            });
            round = kept.len() == before;
        }
        kept
    }

    /// Keeps the cells of the shipyards' boats free, which lie elsewhere or nowhere without them; but
    /// closes one from which a start gets round a guard, if all still get everywhere they could.
    fn keep_boats(&mut self, starts: &[usize]) {
        while let Some(cell) = self.boat() {
            let mut with = self.clone();
            with.keep_boat(cell);
            if with.past(self, starts) > 0 {
                if !self.cuts(cell, starts) {
                    self.wall(cell);
                    self.walled.push(cell);
                    continue;
                }
                with.round.push((starts[0], cell));
            }
            *self = with;
            self.kept.insert(cell);
        }
    }

    /// The cell of a shipyard's boat that is not yet settled.
    fn boat(&self) -> Option<usize> {
        let mut landings = self.open.landings().into_iter();
        landings.find(|&i| matches!(self.ground[i], Ground::Chance | Ground::Idle))
    }

    /// Keeps the cell `cell` free, on which a boat lies.
    fn keep_boat(&mut self, cell: usize) {
        self.plan.close(&[cell], false);
        self.ground[cell] = Ground::Way;
    }

    /// Closes the cell `cell`.
    fn wall(&mut self, cell: usize) {
        self.open.close(&[cell], true);
        self.ground[cell] = Ground::Shut;
    }

    /// Whether one of the `starts` gets to fewer places if the cell `cell` is closed, though every other
    /// one left to chance is open.
    fn cuts(&self, cell: usize, starts: &[usize]) -> bool {
        let mut without = self.open.clone();
        without.close(&[cell], true);
        (starts.iter()).any(|&start| self.gets(&self.open, start) != self.gets(&without, start))
    }

    /// Keeps the `way` of `start` free; its cells.
    fn keep(&mut self, start: usize, way: Way) -> Vec<usize> {
        way.cells.iter().for_each(|&i| self.ground[i] = Ground::Way);
        self.plan.close(&way.cells, false);
        if way.round {
            self.round.push((start, way.to));
        }
        self.kept.extend(&way.cells);
        way.cells
    }
}

/// How many guards the start of the place `start` of so many `starts` gets somewhere without by the
/// ways `new` that he has to pass by the ways `old`.
fn gained(old: &(Realms, Spared), new: &(Realms, Spared), (start, starts): (usize, usize)) -> u32 {
    let mut gained: Vec<u64> = Vec::new();
    let mut seen = BTreeSet::new();
    for i in 0..old.0.of.len() {
        let realms = [old, new].map(|(realms, _)| [realms.of[i], realms.entered(i)]);
        if realms.as_flattened().contains(&NONE) || !seen.insert(realms) {
            continue;
        }
        let [old, new] = [(old, realms[0]), (new, realms[1])].map(|((_, spared), realms)| {
            let [a, b] = realms.map(|realm| &spared.of[realm]);
            let words = a.len() / starts;
            let both = a.iter().zip(b).map(|(a, b)| a | b);
            both.skip(start * words).take(words).collect::<Vec<u64>>()
        });
        if old.iter().any(|&old| old != 0) {
            gained.resize(old.len(), 0);
            let more = old.iter().zip(new).map(|(old, new)| new & !old);
            gained.iter_mut().zip(more).for_each(|(g, m)| *g |= m);
        }
    }
    gained.iter().map(|g| g.count_ones()).sum()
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

/// Which of the `cells` cells one of the starts with the `fronts` gets to: none where no player has a
/// start.
fn reached(fronts: &[Vec<bool>], cells: usize) -> Vec<bool> {
    let mut out = vec![false; cells];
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
        let realms = Realms::new(&self.plan, &reached(&fronts, self.ground.len()), starts);
        let spared = Spared::new(&realms, &self.open, (starts, given), &self.first);
        (realms, spared)
    }

    /// The cells the plan's ways lack on the best way from where the heroes of `start`, one of the
    /// `starts`, stand to one of the places they `could` get to but do not: that which leads round the fewest
    /// guards, then joins the fewest realms no way of the plan joins past the same guards, then
    /// has the fewest cells left to chance. None if there is none left.
    fn way(&self, (start, could): (usize, &[bool]), starts: &[usize]) -> Option<Way> {
        let Self {
            open,
            plan,
            ground,
            places,
            ..
        } = self;
        let [stepped, stands] = plan.fronts(start);
        let lost = |&(visitors, &could): &(&Vec<usize>, &bool)| {
            could && !visitors.iter().any(|&i| stepped[i] || stands[i])
        };
        let lost = places.iter().zip(could).filter(lost);
        let lost: BTreeSet<usize> = lost.flat_map(|(visitors, _)| visitors).copied().collect();
        if lost.is_empty() {
            return None;
        }
        let (mut realms, spared) = self.spared(starts);
        let beyond = spared.beyond(&realms, open, ground);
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
                    &*joins.get_or_insert_with(|| spared.joins(&realms, open, &beyond, to))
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
