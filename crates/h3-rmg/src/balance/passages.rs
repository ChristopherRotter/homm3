//! A map as its guards part it: who has to be beaten to get from one cell to the next, whatever the
//! way there costs or takes.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::travel::{Land, NEVER, Pace};
use crate::cells::Cells;
use crate::objects::{BORDER_GUARDS, Objects};

/// A map and some of its guards: monsters, which hold their 3 × 3, and Border Guards, which hold
/// their own cell whether or not their tents have been visited.
#[derive(Debug, Clone)]
pub(crate) struct Passages<'a> {
    land: Land<'a>,
    /// Per cell held by one of the guards its place in `posts`, 0 for the others.
    held: Vec<usize>,
    /// Who holds a cell: each set of guards that holds one, by their places among those given,
    /// ascending.
    posts: Vec<Vec<usize>>,
    steps: [usize; 8],
}

impl<'a> Passages<'a> {
    /// The pace of heroes who walk, sail and wait for nothing, with `boats` or without. Days of one
    /// point have no rest that a landing takes.
    pub(crate) const fn pace(boats: bool) -> Pace {
        Pace {
            day: 1,
            land: [0; 8],
            water: 0,
            roads: [0; 3],
            native: 0,
            pickup: 1,
            boats,
            homes: [0; 9],
            beats: [0; 5],
        }
    }

    /// The map of `cells` and `objects` with `guards`, by their objects; `pace` is
    /// [`Passages::pace`].
    pub(crate) fn new(
        cells: &'a Cells,
        objects: &Objects,
        guards: &[usize],
        pace: &'a Pace,
    ) -> Self {
        let border = |object: usize| objects.placed()[object].class == BORDER_GUARDS;
        let monsters = guards.iter().filter(|&&object| !border(object));
        let mut land = Land::new(cells, objects, monsters.map(|&object| (object, 1)), pace);
        let mut held = alloc::vec![0; cells.cells().len()];
        let mut posts = alloc::vec![Vec::new()];
        for (k, &object) in guards.iter().enumerate() {
            let mut cells: Vec<usize> = land.entrance(objects, object).into_iter().collect();
            if border(object) {
                cells.iter().for_each(|&own| land.bar(own, 1));
            } else {
                cells = cells.iter().flat_map(|&own| land.guarded(own)).collect();
            }
            for cell in cells {
                let mut post: Vec<usize> = posts[held[cell]].clone();
                post.push(k);
                let known = posts.iter().position(|p| *p == post);
                held[cell] = known.unwrap_or(posts.len());
                if known.is_none() {
                    posts.push(post);
                }
            }
        }
        Self {
            held,
            posts,
            steps: land.steps(),
            land,
        }
    }

    /// The cells `cells` closed as obstacles do, or opened.
    pub(crate) fn close(&mut self, cells: &[usize], closed: bool) {
        cells.iter().for_each(|&i| self.land.close(i, closed));
        self.land.mend(cells);
    }

    /// Per cell how one gets there from the cell `start`: 0 past no guard, 1 past one or more of
    /// them, [`NEVER`] not at all.
    pub(crate) fn flood(&self, start: usize) -> Vec<u32> {
        self.land.flood(start, 0)
    }

    /// Which cells a hero from one of the `starts` gets to who has been in the tents of the colours
    /// `keys` has for him, a bit each, before: none without a start.
    pub(crate) fn reached(&self, starts: &[usize], keys: &[u8]) -> Vec<bool> {
        // Who has a key passes where another does not. Without a tent they flood as one.
        let keyed = self.tents().next().is_some();
        let many = if keyed { 1 } else { starts.len().max(1) };
        let mut out = alloc::vec![false; self.held.len()];
        for (starts, keys) in starts.chunks(many).zip(keys.chunks(many)) {
            let front = self.land.keyed(starts, 0, keys[0]);
            let front = front.into_iter().map(|past| past != NEVER);
            out.iter_mut().zip(front).for_each(|(o, f)| *o |= f);
        }
        out
    }

    /// The colours of the tents a hero from the cell `start` gets to, a bit each.
    pub(crate) fn keys(&self, start: usize) -> u8 {
        if self.tents().next().is_none() {
            return 0;
        }
        let front = self.flood(start);
        let got = self.tents().filter(|&(cell, _)| front[cell] != NEVER);
        got.fold(0, |keys, (_, colour)| keys | 1 << colour)
    }

    /// The tents' cells, each with its colour.
    pub(crate) fn tents(&self) -> impl Iterator<Item = (usize, usize)> {
        self.land.tents()
    }

    /// Whether a hero from the cell `start` gets to each cell, past whomever: by a step, and so
    /// that he stands there ([`Land::fronts`]).
    pub(crate) fn fronts(&self, start: usize) -> [Vec<bool>; 2] {
        self.land.fronts(start)
    }

    /// The post that holds the cell `cell`: who is passed to stand there. 0: nobody.
    pub(crate) fn post(&self, cell: usize) -> usize {
        self.held[cell]
    }

    /// Per post its guards, a bit each by their places among those given; the next bit is set in all
    /// but that of nobody, and one more or some after it in none.
    pub(crate) fn posts(&self) -> Vec<Vec<u64>> {
        let guards = self.posts.iter().flatten().max().map_or(0, |last| last + 1);
        let bits = |post: &Vec<usize>| {
            let mut out = alloc::vec![0; (guards + 1) / 64 + 1];
            let all = (!post.is_empty()).then_some(guards);
            post.iter()
                .chain(&all)
                .for_each(|&g| out[g / 64] |= 1 << (g % 64));
            out
        };
        self.posts.iter().map(bits).collect()
    }

    /// Whether who has passed the posts `passed` stands in the post `post` past no other guard.
    pub(crate) fn passed(&self, post: usize, passed: &[usize]) -> bool {
        let by = |guard: &usize| passed.iter().any(|&p| self.posts[p].contains(guard));
        self.posts[post].iter().all(by)
    }

    /// Every step from the cell `cell`, once a hero stands there: the cell it leads to. On a
    /// teleporter one stands who came out of it; on one that only leads away nobody does.
    pub(crate) fn onward(&self, cell: usize, each: impl FnMut(usize)) {
        if !self.land.leaves(cell) {
            self.land.next(cell, &self.steps).for_each(each);
        }
    }

    /// Whether one of them leads to the cell `to`.
    pub(crate) fn goes(&self, cell: usize, to: usize) -> bool {
        self.land.next(cell, &self.steps).any(|next| next == to) && !self.land.leaves(cell)
    }

    /// The cells around the cell `cell`, and it.
    pub(crate) fn round(&self, cell: usize) -> impl Iterator<Item = usize> + use<> {
        self.land.round(cell)
    }

    /// The colours of the Border Guards on the cell `cell`, a bit each: past them one asks for a tent of
    /// each.
    pub(crate) fn bars(&self, cell: usize) -> u8 {
        self.land.bars(cell)
    }

    /// The cells a hero comes to otherwise than by a step, past none of the guards that hold them,
    /// or is carried away from.
    pub(crate) fn landings(&self) -> BTreeSet<usize> {
        self.land.landings()
    }

    /// Whether a teleporter on the cell `cell` carries who steps onto it away.
    pub(crate) fn carries(&self, cell: usize) -> bool {
        self.land.carries(cell)
    }

    /// The cells the teleporter or shipyard on the cell `cell` leads to; none without one.
    pub(crate) fn leads(&self, cell: usize) -> Vec<usize> {
        self.land.leads(cell)
    }

    /// The cells from which the placed object `object` is visited: its entrance, or those beside
    /// it; none without one.
    pub(crate) fn visitors(&self, objects: &Objects, object: usize) -> Vec<usize> {
        let entrance = self.land.entrance(objects, object);
        entrance.map_or(Vec::new(), |cell| {
            if self.land.entered(cell) {
                alloc::vec![cell]
            } else {
                self.land.beside(cell).map(|(_, near)| near).collect()
            }
        })
    }

    /// The least of `front`, a [`Passages::flood`], on the cells `visitors`.
    pub(crate) fn least(front: &[u32], visitors: &[usize]) -> u32 {
        let each = visitors.iter().map(|&i| front[i]);
        each.min().unwrap_or(NEVER)
    }
}
