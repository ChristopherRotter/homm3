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

/// The guards still walked round on a map whose passages are made to hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    /// The ways kept free that lead round one: from the cell a hero sets out from to the cell from
    /// which he visits his place.
    pub ways: Vec<(usize, usize)>,
    /// How many guards, and one more where one gets past nobody at all, summed over the starts.
    pub guards: u32,
    /// Whether it is forced: whatever of the cells the plan leaves to chance is opened or closed, a
    /// start is cut off from a place or a guard is walked round.
    pub forced: bool,
}

/// What is still walked round once [`super::hold`] has done the map `cells`.
pub(crate) fn why(cells: &Cells, held: &Held<'_>) -> Round {
    let pace = Passages::pace(held.boats);
    let before = Plan::new(cells, held, &pace);
    let mut after = before.clone();
    after.keep_ways(held.starts);
    let guards = after.past(&before, held.starts);
    let forced = guards > 0 && before.proved(&before, held.starts, &mut BOATS.clone());
    Round {
        ways: after.round,
        guards,
        forced,
    }
}

/// How many cells of boats [`Plan::proved`] opens and closes, one after another.
const BOATS: u32 = 200;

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
    /// Whether no choice of the cells left to chance brings the `starts` everywhere they get to on the
    /// map of the plan `first`, all of them open, past no guard less than its ways: shown with each
    /// boat where it may lie, up to `left` such cells.
    fn proved(&self, first: &Self, starts: &[usize], left: &mut u32) -> bool {
        if let Some(cell) = self.boat() {
            let Some(rest) = left.checked_sub(1) else {
                return false;
            };
            *left = rest;
            let [mut with, mut without] = [self.clone(), self.clone()];
            with.keep_boat(cell);
            without.wall(cell);
            return with.proved(first, starts, left) && without.proved(first, starts, left);
        }
        // Only now: a boat closed out of one cell may lie worse on the next and better on a third.
        let all = |plan: &Self, start: &usize| plan.gets(&plan.open, *start);
        if starts
            .iter()
            .any(|start| all(self, start) != all(first, start))
        {
            return true;
        }
        let mut after = self.clone();
        after.keep_all(starts, starts);
        // Those of the cells kept without which some start gets to fewer places, whatever else is
        // opened: no other choice does without them.
        let mut needed = self.clone();
        for &cell in after.kept.iter().filter(|&&i| self.cuts(i, starts)) {
            needed.ground[cell] = Ground::Way;
            needed.plan.close(&[cell], false);
        }
        if needed.past(first, starts) > 0 {
            return true;
        }
        let clean: Vec<Clean> = (0..starts.len()).map(|s| needed.clean(s, starts)).collect();
        // Once each start has every key he gets on ways that lead round none.
        let given: Vec<[Guards; 8]> = clean.iter().map(|clean| clean.given.clone()).collect();
        let none = vec![[(); 8].map(|()| Guards::new()); starts.len()];
        let [least, keyed] = [&none, &given].map(|given| needed.spared_by(starts, given));
        let of = starts.len();
        clean.iter().enumerate().any(|(s, clean)| {
            let there = |visitors: &Vec<usize>| visitors.iter().any(|&i| clean.cells[i]);
            let all = all(first, &starts[s]);
            let mut places = self.places.iter().zip(all);
            !clean.tents
                || gained(&least, &keyed, (s, of)) > 0
                || places.any(|(visitors, all)| all && !there(visitors))
        })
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
        let mut out: Vec<bool> = (stepped.iter().zip(&stands))
            .map(|(&stepped, &stands)| stepped || stands)
            .collect();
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
