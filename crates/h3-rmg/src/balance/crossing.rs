//! A map that changes while its travels are kept up to date: what a search over obstacles or
//! guards asks after every move. Only the times a change reaches are found anew
//! ([`Land::refresh`]); near a teleporter, a Border Guard, its tent or a shipyard the start floods
//! the whole map again. Either way the travels are [`Travels::new`]'s of the changed map.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::travel::{Heroes, Land, Pace};
use super::{NEVER, Prize, TravelFrame, Travels};
use crate::cells::Cells;
use crate::objects::Objects;

/// A cell's last site.
const NONE: u32 = u32::MAX;

/// What was there before a change, for [`Crossing::undo`].
#[derive(Debug, Clone)]
enum Old {
    /// A cell's marks and its guard's time.
    Cell(usize, (u8, u32)),
    /// When a guard is beaten, by its index.
    Guard(usize, u32),
    /// A start's time at a cell.
    Time(usize, usize, u32),
    /// All of a start's times.
    Flood(usize, Vec<u32>),
    /// A start's time at a site.
    Site(usize, usize, u32),
    /// What a site gives.
    Prize(usize, Prize),
}

/// A map under change and its travels.
#[derive(Debug, Clone)]
pub struct Crossing<'a> {
    land: Land<'a>,
    travels: Travels,
    /// Per site the start whose own town it is.
    owners: Vec<Option<usize>>,
    /// The sites a cell's time may tell the visit of: per cell its first in `beside`.
    first: Vec<u32>,
    /// Each site beside a cell and the cell's next.
    beside: Vec<[u32; 2]>,
    /// Each guard's object, its cell and when it is beaten.
    guards: Vec<(usize, usize, u32)>,
    /// The cells changed since the travels were up to date.
    changed: Vec<usize>,
    /// What to undo, the last last.
    old: Vec<Old>,
    /// Whether a refresh not told of yet moved the balance.
    told: bool,
    /// Whether a site gives something else since the last refresh.
    prized: bool,
}

impl<'a> Crossing<'a> {
    /// The map of `cells` and `objects` as it is, crossed at `pace`; what changes later is told
    /// ([`Crossing::close`], [`Crossing::guard`]).
    pub fn new(frame: &TravelFrame, cells: &'a Cells, objects: &Objects, pace: &'a Pace) -> Self {
        let land = Land::new(cells, objects, frame.beaten(pace), pace);
        let travels = frame.travels(&land, objects);
        let owners = travels.sites.iter().map(|s| frame.owner(s.object));
        let guards = frame.beaten(pace).filter_map(|(object, opens)| {
            let cell = land.entrance(objects, object);
            cell.map(|cell| (object, cell, opens))
        });
        let mut first = alloc::vec![NONE; cells.cells().len()];
        let mut beside = Vec::new();
        for (k, site) in travels.sites.iter().enumerate() {
            for cell in land.round(site.cell) {
                beside.push([k as u32, first[cell]]);
                first[cell] = beside.len() as u32 - 1;
            }
        }
        Self {
            first,
            beside,
            owners: owners.collect(),
            guards: guards.collect(),
            land,
            travels,
            changed: Vec::new(),
            old: Vec::new(),
            told: false,
            prized: false,
        }
    }

    /// The travels as of the last [`Crossing::refresh`].
    pub fn travels(&self) -> &Travels {
        &self.travels
    }

    /// Whether the start `s` of the travels gets to an object with the entrance `cell`, a site or
    /// not, as of the last [`Crossing::refresh`].
    pub fn gets_to(&self, s: usize, cell: usize) -> bool {
        let home = self.travels.starts[s].home;
        self.land.visited(&self.travels.times[s], cell, home) != NEVER
    }

    /// The cell of index `cell` closed by an obstacle, or opened: one no other object stands on.
    pub fn close(&mut self, cell: usize, closed: bool) {
        self.note(cell);
        self.land.close(cell, closed);
    }

    /// The monster `object` made as strong as `beaten` says when it is beaten ([`Pace::beaten`]; 0,
    /// at once).
    pub fn guard(&mut self, object: usize, beaten: u32) {
        let Some(k) = self.guards.iter().position(|g| g.0 == object) else {
            return;
        };
        self.old.push(Old::Guard(k, self.guards[k].2));
        self.guards[k].2 = beaten;
        let round: Vec<usize> = self.land.round(self.guards[k].1).collect();
        for &cell in &round {
            self.note(cell);
            self.land.unguard(cell);
        }
        // The guards beside it guard some of its cells too.
        let near = |g: &&(usize, usize, u32)| self.land.round(g.1).any(|i| round.contains(&i));
        let near: Vec<_> = self.guards.iter().filter(near).copied().collect();
        for (_, own, opens) in near {
            self.land.guard(own, opens);
        }
    }

    /// The site of `object` gives `prize`. No way changes.
    pub fn prize(&mut self, object: usize, prize: Prize) {
        let mut sites = self.travels.sites.iter_mut().enumerate();
        if let Some((k, site)) = sites.find(|(_, s)| s.object == object) {
            self.old.push(Old::Prize(k, site.prize));
            self.prized |= site.prize != prize;
            site.prize = prize;
        }
    }

    /// The cell `cell` is about to change.
    fn note(&mut self, cell: usize) {
        self.old.push(Old::Cell(cell, self.land.cell(cell)));
        self.changed.push(cell);
    }

    /// The travels brought up to date with what changed. Whether the balance may be another: a
    /// start's time at a site or at a start is, or a site's prize.
    // rule: RMG-AIM-020
    pub fn refresh(&mut self) -> bool {
        self.follow() | core::mem::take(&mut self.told)
    }

    /// [`Crossing::refresh`] with what changed since the last.
    fn follow(&mut self) -> bool {
        let mut told = core::mem::take(&mut self.prized);
        if self.changed.is_empty() {
            return told;
        }
        let changed: BTreeSet<usize> = core::mem::take(&mut self.changed).into_iter().collect();
        let changed: Vec<usize> = changed.into_iter().collect();
        self.land.mend(&changed);
        let light = self.land.advances() && !changed.iter().any(|&i| self.land.watched(i));
        for s in 0..self.travels.starts.len() {
            told |= self.reflood(s, &changed, light);
        }
        told
    }

    /// The start `s`'s times brought up to date with the cells `changed`, `light` where the whole
    /// flood may be spared; whether one is another that the balance reads.
    fn reflood(&mut self, s: usize, changed: &[usize], light: bool) -> bool {
        let start = self.travels.starts[s];
        let gates = |travels: &Travels| -> Vec<u32> {
            (travels.starts.iter())
                .map(|o| travels.times[s][o.cell])
                .collect()
        };
        let before = gates(&self.travels);
        let heroes = Heroes {
            start: start.cell,
            home: start.home,
        };
        let times = &mut self.travels.times[s];
        let mut old = Vec::new();
        let sites: Vec<usize> = if light && self.land.refresh(times, heroes, changed, &mut old) {
            // Those a time was found anew beside.
            let mut sites = BTreeSet::new();
            for (i, time) in old {
                let mut at = self.first[i] as usize;
                while let Some(&[site, next]) = self.beside.get(at) {
                    sites.insert(site as usize);
                    at = next as usize;
                }
                self.old.push(Old::Time(s, i, time));
            }
            sites.into_iter().collect()
        } else {
            old.into_iter().rev().for_each(|(i, t)| times[i] = t);
            let new = self.land.flood(start.cell, start.home);
            let was = core::mem::replace(times, new);
            self.old.push(Old::Flood(s, was));
            (0..self.travels.sites.len()).collect()
        };
        let mut told = before != gates(&self.travels);
        for k in sites.into_iter().filter(|&k| self.owners[k] != Some(s)) {
            let site = &mut self.travels.sites[k];
            let time = self
                .land
                .visited(&self.travels.times[s], site.cell, start.home);
            if time != site.times[s] {
                self.old.push(Old::Site(k, s, site.times[s]));
                site.times[s] = time;
                told = true;
            }
        }
        told
    }

    /// From here on [`Crossing::undo`] comes back to the map as it is now. What changed and was not
    /// refreshed yet is, and the next [`Crossing::refresh`] tells of it.
    pub fn mark(&mut self) {
        self.told |= self.follow();
        self.old.clear();
    }

    /// Everything as it was at the last [`Crossing::mark`], or at first.
    pub fn undo(&mut self) {
        let mut changed = Vec::new();
        for old in core::mem::take(&mut self.old).into_iter().rev() {
            match old {
                Old::Cell(i, cell) => {
                    self.land.set(i, cell);
                    changed.push(i);
                }
                Old::Guard(k, beaten) => self.guards[k].2 = beaten,
                Old::Time(s, i, time) => self.travels.times[s][i] = time,
                Old::Flood(s, times) => self.travels.times[s] = times,
                Old::Site(k, s, time) => self.travels.sites[k].times[s] = time,
                Old::Prize(k, prize) => self.travels.sites[k].prize = prize,
            }
        }
        self.land.mend(&changed);
        self.changed.clear();
        self.prized = false;
    }
}
