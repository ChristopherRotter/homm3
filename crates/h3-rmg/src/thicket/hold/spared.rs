//! Whom the plan's ways ask of a hero, and what a way over cells opened changes about that. Each
//! guard is asked alone: so of all ways to a cell together one keeps the guards some way leads there
//! without, and never which way passed whom.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use super::{Ground, NONE, Realms};
use crate::balance::Passages;

/// Per start guards, a bit each: as [`Passages::posts`] has them, one start's after the other's.
pub(super) type Guards = Vec<u64>;

/// Which guards the plan's ways ask of the starts.
#[derive(Debug)]
pub(super) struct Spared {
    /// Per realm the guards each start gets there without; no bit at all where he does not get.
    pub of: Vec<Guards>,
    /// Per realm those nobody may come there without: some start then gets there, or on from there,
    /// without one asked of him, to where the plan led him before any way was kept.
    pub asks: Vec<Guards>,
    /// Per post of the map its guards.
    posts: Vec<Guards>,
    /// Per colour the guards each start has been in one of its tents without: whoever passes its Border
    /// Guards has.
    keys: [Guards; 8],
}

impl Spared {
    /// Those of the plan whose ways fall into `realms`, for the `starts`, the keys `given` to each per
    /// colour, by the guards he has it without, beside those the plan's ways lead him to, and the cells
    /// each got to at `first`, before any way was kept.
    pub fn new(
        realms: &Realms,
        open: &Passages<'_>,
        (starts, given): (&[usize], &[[Guards; 8]]),
        first: &[Vec<bool>],
    ) -> Self {
        let posts = open.posts();
        let words = posts[0].len();
        let none = vec![0; words * starts.len()];
        let mut out = Self {
            of: vec![none.clone(); realms.posts.len()],
            asks: Vec::new(),
            posts: posts.iter().map(|post| post.repeat(starts.len())).collect(),
            keys: [(); 8].map(|()| none.clone()),
        };
        for (s, (&start, given)) in starts.iter().zip(given).enumerate() {
            out.of[realms.of[start]][s * words..][..words].fill(u64::MAX);
            for (keys, given) in out.keys.iter_mut().zip(given) {
                adds(&mut keys[s * words..][..words], given);
            }
        }
        // Who came to a landing otherwise than by a step, and stays, need not step onto it.
        let stays = realms.onto.iter().filter(|&(&cell, _)| !open.carries(cell));
        let stays: Vec<[usize; 2]> = stays
            .map(|(&cell, &onto)| [realms.of[cell], onto])
            .collect();
        let tents = open.tents().filter(|&(cell, _)| realms.of[cell] != NONE);
        let tents: Vec<(usize, usize)> = tents
            .map(|(cell, colour)| (realms.entered(cell), colour))
            .collect();
        let mut more = true;
        while more {
            more = false;
            for realm in 0..out.of.len() {
                for &next in &realms.onward[realm] {
                    let past = out.enters(realms, &out.of[realm], next);
                    more |= adds(&mut out.of[next], &past);
                }
            }
            for &[realm, onto] in &stays {
                let own = out.of[realm].clone();
                more |= adds(&mut out.of[onto], &own);
            }
            for &(realm, colour) in &tents {
                more |= adds(&mut out.keys[colour], &out.of[realm]);
            }
        }
        out.asks = out.asked(realms, first);
        out
    }

    /// Per realm [`Spared::asks`], where each start got to the cells `first`.
    fn asked(&self, realms: &Realms, first: &[Vec<bool>]) -> Vec<Guards> {
        let mut out = vec![vec![0; self.posts[0].len()]; self.of.len()];
        let words = self.posts[0].len() / first.len().max(1);
        for (s, first) in first.iter().enumerate() {
            // Once a boat lies elsewhere, its shipyard's ways may lead there no more.
            for i in (0..first.len()).filter(|&i| first[i] && realms.of[i] != NONE) {
                for realm in [realms.of[i], realms.entered(i)] {
                    let of = self.of[realm][s * words..][..words].iter();
                    let asks = out[realm][s * words..][..words].iter_mut();
                    asks.zip(of).for_each(|(asks, of)| *asks = !of);
                }
            }
        }
        // A landing itself one may have stepped onto before.
        for (&cell, &onto) in &realms.onto {
            let stands = realms.of[cell];
            out[stands] = without(&out[stands], &self.of[onto]);
            out[onto] = without(&out[onto], &self.of[stands]);
        }
        let mut more = true;
        while more {
            more = false;
            for realm in 0..out.len() {
                for &next in &realms.onward[realm] {
                    let on = self.enters(realms, &out[next], next);
                    more |= adds(&mut out[realm], &without(&on, &self.of[realm]));
                }
            }
        }
        out
    }

    /// Those of `guards` one gets into the realm `realm` without.
    fn enters(&self, realms: &Realms, guards: &[u64], realm: usize) -> Guards {
        self.by(guards, realms.posts[realm], realms.bars[realm])
    }

    /// Those of `guards` one gets onto the cell `cell` of the map `open` without.
    fn onto(&self, open: &Passages<'_>, guards: &[u64], cell: usize) -> Guards {
        self.by(guards, open.post(cell), open.bars(cell))
    }

    /// Those of `guards` one passes the post `post` and Border Guards of the colours `bars` without.
    fn by(&self, guards: &[u64], post: usize, bars: u8) -> Guards {
        let mut out = without(guards, &self.posts[post]);
        for (colour, keys) in self.keys.iter().enumerate() {
            if bars >> colour & 1 != 0 {
                out.iter_mut().zip(keys).for_each(|(o, k)| *o &= k);
            }
        }
        out
    }

    /// What the plan's ways no start gets to lead on to: per cell of them, and again for who came out
    /// of a teleporter there, those guards nobody may be there without.
    pub fn beyond(&self, realms: &Realms, open: &Passages<'_>, ground: &[Ground]) -> Beyond {
        let mut out = Beyond::new();
        let mut before: BTreeMap<Place, Vec<Place>> = BTreeMap::new();
        let mut new: Vec<Place> = Vec::new();
        for (i, &ground) in ground.iter().enumerate() {
            let exits = open.leads(i).into_iter().map(|to| (to, true));
            let way = (ground == Ground::Way).then_some((i, false));
            new.extend(exits.chain(way).filter(|&(i, _)| realms.of[i] == NONE));
        }
        let mut queue = Vec::new();
        while let Some(place) = new.pop() {
            if out.contains_key(&place) {
                continue;
            }
            out.insert(place, self.leads(realms, open, place, &Beyond::new()));
            for next in onward(open, place) {
                if realms.of[next.0] == NONE && (next.1 || ground[next.0] == Ground::Way) {
                    before.entry(next).or_default().push(place);
                }
            }
            queue.push(place);
        }
        while let Some(next) = queue.pop() {
            let past = self.past(open, next, &out[&next]);
            for &place in before.get(&next).into_iter().flatten() {
                if out.get_mut(&place).is_some_and(|asks| adds(asks, &past)) {
                    queue.push(place);
                }
            }
        }
        out
    }

    /// Those nobody may be in the place `place` without, as it leads on into a realm or to one that
    /// `beyond` tells of.
    fn leads(&self, realms: &Realms, open: &Passages<'_>, place: Place, beyond: &Beyond) -> Guards {
        let mut asks = vec![0; self.posts[0].len()];
        for next in onward(open, place) {
            let realm = if next.1 {
                realms.of[next.0]
            } else {
                realms.entered(next.0)
            };
            let there = if realm == NONE {
                beyond.get(&next)
            } else {
                Some(&self.asks[realm])
            };
            if let Some(there) = there {
                adds(&mut asks, &self.past(open, next, there));
            }
        }
        asks
    }

    /// Those of `guards` one gets into the place `place` without: whoever comes out of a teleporter
    /// passes nobody.
    fn past(&self, open: &Passages<'_>, (cell, out_of): Place, guards: &[u64]) -> Guards {
        if out_of {
            guards.to_vec()
        } else {
            self.onto(open, guards, cell)
        }
    }

    /// What the cell `cell` joins once it is open: the guards one gets there without from the plan's
    /// ways around it; and those nobody may be there without, as it leads into the plan's ways around
    /// it, those no start gets to counted by where they lead on to ([`Spared::beyond`]).
    pub fn joins(
        &self,
        realms: &Realms,
        open: &Passages<'_>,
        beyond: &Beyond,
        cell: usize,
    ) -> [Guards; 2] {
        let mut own = vec![0; self.posts[0].len()];
        for near in open.round(cell) {
            if realms.of[near] != NONE && open.goes(near, cell) {
                adds(&mut own, &self.of[realms.of[near]]);
            }
        }
        own = self.onto(open, &own, cell);
        [own, self.leads(realms, open, (cell, false), beyond)]
    }
}

/// A cell, and whether one came out of a teleporter there: then the next step may lead onto it.
type Place = (usize, bool);

/// What [`Spared::beyond`] found.
pub(super) type Beyond = BTreeMap<Place, Guards>;

/// Where one gets from the place `place` by a step or a teleporter.
fn onward(open: &Passages<'_>, (cell, out_of): Place) -> Vec<Place> {
    let mut out: Vec<Place> = open.leads(cell).into_iter().map(|to| (to, true)).collect();
    if out_of || !open.carries(cell) {
        open.onward(cell, |to| out.push((to, false)));
    }
    out
}

/// How a way got to a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Came {
    /// The realm it set out from.
    pub realm: usize,
    /// The guards one gets to the cell without, from where it set out or whatever it joined since.
    pub own: Guards,
    /// Those nobody may be there without, as it leads back as well.
    pub asks: Guards,
    /// Those it leads round.
    pub round: Guards,
}

impl Came {
    /// One that sets out from the cell `cell` of the plan's ways.
    pub fn out_of(realms: &Realms, spared: &Spared, cell: usize) -> Self {
        let own = spared.of[realms.of[cell]].clone();
        Self {
            realm: realms.of[cell],
            asks: spared.asks[realms.entered(cell)].clone(),
            round: vec![0; own.len()],
            own,
        }
    }

    /// The same a step on, from the cell `i` onto the cell `to`, which `joins` what lies around it if
    /// the way opens it.
    pub fn onto(
        &self,
        spared: &Spared,
        open: &Passages<'_>,
        [i, to]: [usize; 2],
        joins: Option<&[Guards; 2]>,
    ) -> Self {
        let mut out = Self {
            realm: self.realm,
            own: spared.onto(open, &self.own, to),
            asks: vec![0; self.asks.len()],
            round: self.round.clone(),
        };
        if open.goes(to, i) {
            out.asks = spared.onto(open, &self.asks, i);
        }
        if let Some([own, asks]) = joins {
            adds(&mut out.own, own);
            adds(&mut out.asks, asks);
            let round = out.own.iter().zip(&out.asks).map(|(own, asks)| own & asks);
            adds(&mut out.round, &round.collect::<Guards>());
        }
        out
    }

    /// How many guards it leads round, summed over the starts.
    pub fn rounds(&self) -> u32 {
        self.round.iter().map(|guards| guards.count_ones()).sum()
    }
}

/// Adds the guards `more` to `known`; whether one was missing.
pub(super) fn adds(known: &mut [u64], more: &[u64]) -> bool {
    let mut any = false;
    for (known, more) in known.iter_mut().zip(more) {
        any |= more & !*known != 0;
        *known |= more;
    }
    any
}

/// The guards `all` but for `those`.
fn without(all: &[u64], those: &[u64]) -> Guards {
    all.iter().zip(those).map(|(a, t)| a & !t).collect()
}
