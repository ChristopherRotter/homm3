//! Why a map keeps a way round a guard though its passages are made to hold ([`super::hold`]): shown
//! for each start and place such a way was kept free for, whatever else is opened or closed. For the
//! tests and the measuring tool alone.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec;
use alloc::vec::Vec;

use super::spared::adds;
use super::{Came, Ground, Guards, Held, Plan, gained};
use crate::balance::Passages;
use crate::cells::Cells;

/// A way kept free that leads round a guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayRound {
    /// The cell its hero sets out from.
    pub start: usize,
    /// The cell from which it visits its place.
    pub to: usize,
    /// Whether every way there leads round a guard, on whatever cells the plan leaves to chance: only
    /// cutting that place or another off from a start would hold them.
    pub forced: bool,
    /// Whether it is the way to a Keymaster's Tent, whose Border Guards let him pass then: always
    /// forced. `to` is the start itself.
    pub tent: bool,
}

/// The ways of [`super::hold`] on the map `cells` that lead round a guard; and how many guards are
/// walked round, summed over the starts, though none of the ways kept says so.
pub(crate) fn why(cells: &Cells, held: &Held<'_>) -> (Vec<WayRound>, u32) {
    let pace = Passages::pace(held.boats);
    let before = Plan::new(cells, held, &pace);
    let mut after = Plan::new(cells, held, &pace);
    after.keep_ways(held.starts);
    let of = held.starts.len();
    let starts = 0..of;
    // The plan with those of the cells kept without which some start gets to fewer places, whatever
    // else is opened: no other choice does without them.
    let mut needed = Plan::new(cells, held, &pace);
    for &cell in after.kept.iter().filter(|&&i| before.cuts(i, held.starts)) {
        needed.ground[cell] = Ground::Way;
        needed.plan.close(&[cell], false);
    }
    // What the plan's ways ask without any key but theirs, with those cells as well, and once each
    // start has every key he gets on ways that lead round none.
    let clean: Vec<Clean> = (starts.clone())
        .map(|s| needed.clean(s, held.starts))
        .collect();
    let none = vec![[(); 8].map(|()| Guards::new()); of];
    let given: Vec<[Guards; 8]> = clean.iter().map(|clean| clean.given.clone()).collect();
    let plan = before.spared_by(held.starts, &none);
    let [least, keyed] = [&none, &given].map(|given| needed.spared_by(held.starts, given));
    let round = starts.clone().any(|s| gained(&plan, &least, (s, of)) > 0);
    let forced = |start: usize, to: usize| {
        let s = held.starts.iter().position(|&s| s == start);
        round || s.is_some_and(|s| needed.forced(&after, (start, to), &clean[s]))
    };
    let mut ways: Vec<WayRound> = (after.round.iter())
        .map(|&(start, to)| WayRound {
            start,
            to,
            forced: forced(start, to),
            tent: false,
        })
        .collect();
    // Where no way kept is one, the key of a tent that one leads to is.
    let told = if ways.is_empty() { &plan } else { &least };
    ways.extend(starts.clone().filter_map(|s| {
        let forced = !clean[s].tents || gained(told, &keyed, (s, of)) > 0;
        forced.then_some(WayRound {
            start: held.starts[s],
            to: held.starts[s],
            forced,
            tent: true,
        })
    }));
    let other = if ways.is_empty() {
        let after = after.spared(held.starts);
        starts.map(|s| gained(&plan, &after, (s, of))).sum()
    } else {
        0
    };
    (ways, other)
}

/// Where ways lead that lead round no guard.
struct Clean {
    /// The cells one start gets to.
    cells: Vec<bool>,
    /// Whether that is so of all the tents he gets to at all.
    tents: bool,
    /// Per colour the guards he gets to its tent without on every such way.
    given: [Guards; 8],
}

impl Plan<'_> {
    /// Whether a place the heroes of `start` get to on the plan `after` over the way kept to the cell
    /// `to` is one no way leads to without leading round a guard, over whatever is left to chance:
    /// they get to the cells of `clean` alone, or some of their tents is such a place.
    fn forced(&self, after: &Self, (start, to): (usize, usize), clean: &Clean) -> bool {
        let seen_by = |[stepped, stands]: [Vec<bool>; 2]| {
            move |visitors: &Vec<usize>| visitors.iter().any(|&i| stepped[i] || stands[i])
        };
        let [had, has] = [self, after].map(|plan| seen_by(plan.plan.fronts(start)));
        let gained = |visitors: &&Vec<usize>| !had(visitors) && has(visitors);
        let gained: Vec<&Vec<usize>> = self.places.iter().filter(gained).collect();
        // A way back onto a teleporter is kept for what lies behind it.
        let there = |visitors: &&&Vec<usize>| visitors.contains(&to);
        let behind = !gained.iter().any(|visitors| there(&visitors));
        let mut own = (gained.iter()).filter(|visitors| behind || there(visitors));
        own.any(|visitors| !clean.tents || !visitors.iter().any(|&i| clean.cells[i]))
    }

    /// Where the ways of the heroes of the start `s`, one of the `starts`, lead no step of which leads
    /// round a guard: into where the plan's own lead past him alone.
    fn clean(&self, s: usize, starts: &[usize]) -> Clean {
        let had = self.plan.keys(starts[s]);
        let colours = |keys: u8| (0..8).filter(move |&colour| keys >> colour & 1 != 0);
        // Of a tent the plan's ways do not lead to it is known at first only that he gets there.
        let words = self.open.posts()[0].len();
        let mut at_all = vec![0; words];
        at_all[words - 1] = 1 << 63;
        let mut given = vec![[(); 8].map(|()| Guards::new()); starts.len()];
        for colour in colours(self.keys[s] & !had) {
            given[s][colour] = at_all.clone();
        }
        loop {
            // A Border Guard lets him pass once such a way led to his tent.
            let mut keys = had;
            let cells = loop {
                let (cells, _) = self.led(s, starts, keys, &given);
                let tents = self.open.tents().filter(|&(cell, _)| cells[cell]);
                let more = tents.fold(had, |keys, (_, colour)| keys | 1 << colour);
                if more == keys {
                    break cells;
                }
                keys = more;
            };
            let tents = self.keys[s] & !keys == 0;
            let mut more = false;
            for colour in colours(keys & !had) {
                // The first of its tents he gets to past none of its own Border Guards.
                let (_, own) = self.led(s, starts, keys & !(1 << colour), &given);
                more |= adds(&mut given[s][colour], &own[colour]);
            }
            if !more {
                let given = given.swap_remove(s);
                return Clean {
                    cells,
                    tents,
                    given,
                };
            }
        }
    }

    /// The cells he gets to so past the Border Guards of the colours `keys`, and per colour the guards
    /// he gets to its tents without on every such way, if each start has the keys `given` beside those
    /// the plan's ways lead him to.
    fn led(
        &self,
        s: usize,
        starts: &[usize],
        keys: u8,
        given: &[[Guards; 8]],
    ) -> (Vec<bool>, [Guards; 8]) {
        let (realms, spared) = self.spared_by(starts, given);
        let beyond = spared.beyond(&realms, &self.open, &self.ground);
        let [stepped, stands] = self.plan.fronts(starts[s]);
        let all = (0..stands.len()).filter(|&i| stands[i]);
        let mut queue: VecDeque<(usize, Came)> = all
            .map(|i| (i, Came::out_of(&realms, &spared, i)))
            .collect();
        let mut joins: Vec<Option<[Guards; 2]>> = vec![None; self.ground.len()];
        // Per cell, whether one came there by a step, and realm set out from, those alike taken as one,
        // the guards every way there asks: as
        // if one way got by with the best of them all. So a way may seem to lead round fewer than it
        // does, never more.
        let mut alike = BTreeMap::new();
        let alike: Vec<usize> = (spared.of.iter().zip(&spared.asks).enumerate())
            .map(|(realm, both)| *alike.entry(both).or_insert(realm))
            .collect();
        let mut seen: BTreeMap<([usize; 2], bool), [Guards; 2]> = BTreeMap::new();
        let mut better = |cell: usize, step: bool, mut came: Came| {
            let key = ([cell, alike[came.realm]], step);
            let Some(known) = seen.get_mut(&key) else {
                seen.insert(key, [came.own.clone(), came.asks.clone()]);
                return Some(came);
            };
            let fewer = |a: &Guards, b: &Guards| a.iter().zip(b).map(|(a, b)| a & b).collect();
            let both = [fewer(&came.own, &known[0]), fewer(&came.asks, &known[1])];
            if both == *known {
                return None;
            }
            *known = both.clone();
            [came.own, came.asks] = both;
            Some(came)
        };
        let mut out = stepped.clone();
        while let Some((i, came)) = queue.pop_front() {
            let mut next = Vec::new();
            self.open.onward(i, |to| next.push(to));
            for to in next {
                let opened = self.ground[to] != Ground::Way;
                if stepped[to] && !opened {
                    continue;
                }
                let opened = opened.then(|| {
                    let joins = &mut joins[to];
                    &*joins.get_or_insert_with(|| spared.joins(&realms, &self.open, &beyond, to))
                });
                let own = came.onto(&spared, &self.open, [i, to], opened);
                if own.rounds() > 0 {
                    continue;
                }
                let Some(own) = better(to, true, own) else {
                    continue;
                };
                out[to] = true;
                // Who steps onto a teleporter comes out of the others.
                for exit in self
                    .open
                    .leads(to)
                    .into_iter()
                    .filter(|&exit| !stands[exit])
                {
                    let own = Came {
                        asks: vec![0; own.asks.len()],
                        ..own.clone()
                    };
                    if let Some(own) = better(exit, false, own) {
                        out[exit] = true;
                        queue.push_back((exit, own));
                    }
                }
                // Who comes out of one on a Border Guard's cell is not asked for his key.
                if !self.open.carries(to) && self.open.bars(to) & !keys == 0 {
                    queue.push_back((to, own));
                }
            }
        }
        let words = spared.of[0].len() / starts.len();
        let mut own = [(); 8].map(|()| vec![u64::MAX; words]);
        let tents: Vec<(usize, usize)> = self.open.tents().collect();
        for (&([cell, _], _), [there, _]) in &seen {
            for &(_, colour) in tents.iter().filter(|&&(tent, _)| tent == cell) {
                let there = there[s * words..].iter();
                own[colour].iter_mut().zip(there).for_each(|(o, t)| *o &= t);
            }
        }
        (out, own)
    }
}
