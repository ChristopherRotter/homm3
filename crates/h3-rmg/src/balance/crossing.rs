//! A map that changes while its travels are kept up to date: what a search over obstacles or
//! guards asks after every move. Only the times a change reaches are found anew
//! ([`Land::refresh`]); near a teleporter, a Border Guard, its tent or a shipyard the start floods
//! the whole map again. Either way the travels are [`Travels::new`]'s of the changed map.

use alloc::vec::Vec;

use super::travel::{Heroes, Land, Pace};
use super::{Prize, Travels, guards};
use crate::generate::GeneratedMap;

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
}

/// A map under change and its travels.
#[derive(Debug, Clone)]
pub struct Crossing<'a> {
    land: Land<'a>,
    travels: Travels,
    /// Per site the start whose own town it is.
    owners: Vec<Option<usize>>,
    /// Each guard's object, its cell and when it is beaten.
    guards: Vec<(usize, usize, u32)>,
    /// The cells changed since the travels were up to date.
    changed: Vec<usize>,
    /// What to undo, the last last.
    old: Vec<Old>,
}

impl<'a> Crossing<'a> {
    /// `map` as it is, crossed at `pace`.
    pub fn new(map: &'a GeneratedMap, pace: &'a Pace) -> Self {
        let guards = guards(map);
        let land = Land::new(&map.cells, &map.objects, &guards, pace);
        let travels = Travels::over(&land, map);
        let owner = |object: usize| {
            let town = map.placed.towns.iter().find(|t| t.object == object)?;
            let colour = usize::try_from(town.owner).ok()?;
            travels.starts.iter().position(|s| s.colour == colour)
        };
        let owners = travels.sites.iter();
        let owners = owners.map(|s| owner(s.object).filter(|_| s.prize == Prize::Town));
        let guards = guards.into_iter().filter_map(|(object, strength)| {
            let cell = land.entrance(&map.objects, object);
            cell.map(|cell| (object, cell, pace.beaten(strength)))
        });
        Self {
            owners: owners.collect(),
            guards: guards.collect(),
            land,
            travels,
            changed: Vec::new(),
            old: Vec::new(),
        }
    }

    /// The travels as of the last [`Crossing::refresh`].
    pub fn travels(&self) -> &Travels {
        &self.travels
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

    /// The cell `cell` is about to change.
    fn note(&mut self, cell: usize) {
        self.old.push(Old::Cell(cell, self.land.cell(cell)));
        self.changed.push(cell);
    }

    /// The travels brought up to date with what changed. Whether the balance may be another: a
    /// start's time at a site or at a start is.
    // rule: RMG-AIM-020
    pub fn refresh(&mut self) -> bool {
        let mut changed = core::mem::take(&mut self.changed);
        changed.sort();
        changed.dedup();
        self.land.mend(&changed);
        let light = self.land.advances() && !changed.iter().any(|&i| self.land.watched(i));
        let mut told = false;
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
        if light && self.land.refresh(times, heroes, changed, &mut old) {
            if old.is_empty() {
                return false;
            }
            self.old
                .extend(old.into_iter().map(|(i, t)| Old::Time(s, i, t)));
        } else {
            old.into_iter().rev().for_each(|(i, t)| times[i] = t);
            let new = self.land.flood(start.cell, start.home);
            let was = core::mem::replace(times, new);
            self.old.push(Old::Flood(s, was));
        }
        let mut told = before != gates(&self.travels);
        let sites = self.travels.sites.iter_mut().zip(&self.owners);
        for (k, (site, _)) in sites.enumerate().filter(|(_, o)| *o.1 != Some(s)) {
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

    /// From here on [`Crossing::undo`] comes back to the map as it is now.
    pub fn mark(&mut self) {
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
            }
        }
        self.land.mend(&changed);
        self.changed.clear();
    }
}
