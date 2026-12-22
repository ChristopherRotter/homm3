//! What the travels of a map ask besides its cells and objects: who starts where, who guards, what
//! is worth going to. A search that changes the cells keeps it and floods again.

use alloc::vec::Vec;

use super::travel::{Land, Pace};
use super::{Prize, Site, Start, Travels, guards, starts, worth};
use crate::cells::Cells;
use crate::generate::GeneratedMap;
use crate::objects::Objects;

/// The starts, guards and places of a map.
#[derive(Debug, Clone)]
pub struct TravelFrame {
    players: usize,
    pub(super) starts: Vec<Start>,
    /// Each guard's object and strength.
    pub(super) guards: Vec<(usize, u32)>,
    /// Each site's object and prize and, a town's, its owner's colour.
    sites: Vec<(usize, Prize, Option<usize>)>,
}

impl TravelFrame {
    /// `map`'s, its starts at home as `pace` has it.
    pub fn new(map: &GeneratedMap, pace: &Pace) -> Self {
        let class = |object: usize| map.objects.placed().get(object).map_or(0, |o| o.subclass);
        let mines = map.mined.mines.iter();
        let mines = mines.map(|&m| (m, Prize::Mine(class(m)), None));
        let treasures = map.treasured.treasures.iter().map(|t| {
            let value = worth(map, &t.content, t.generator, class(t.object));
            (t.object, Prize::Treasure(value), None)
        });
        let towns = map.placed.towns.iter();
        let towns = towns.map(|t| (t.object, Prize::Town, usize::try_from(t.owner).ok()));
        Self {
            players: usize::from(map.settings.players) + usize::from(map.settings.computers),
            starts: starts(map, pace),
            guards: guards(map),
            sites: mines.chain(treasures).chain(towns).collect(),
        }
    }

    /// The same with those guards alone whose object `stays`.
    pub fn guarded_by(mut self, mut stays: impl FnMut(usize) -> bool) -> Self {
        self.guards.retain(|g| stays(g.0));
        self
    }

    /// The same with the guards of `map`'s passages between zones alone (feature `lab`).
    #[cfg(feature = "lab")]
    pub fn passages(self, map: &GeneratedMap) -> Self {
        self.guarded_by(|o| map.connected.monsters.iter().any(|m| m.object == o))
    }

    /// Per cell the time its guards are beaten at `pace`, 0 unguarded (feature `lab`).
    #[cfg(feature = "lab")]
    pub fn opens(&self, cells: &Cells, objects: &Objects, pace: &Pace) -> Vec<u32> {
        let land = Land::new(cells, objects, &self.guards, pace);
        (0..cells.cells().len()).map(|i| land.cell(i).1).collect()
    }

    /// Floods the map of `cells` and `objects` from every start at `pace`.
    // rule: RMG-AIM-020
    pub fn flood(&self, cells: &Cells, objects: &Objects, pace: &Pace) -> Travels {
        self.travels(&Land::new(cells, objects, &self.guards, pace), objects)
    }

    /// The floods over `land`.
    pub(super) fn travels(&self, land: &Land<'_>, objects: &Objects) -> Travels {
        let starts = &self.starts;
        let times: Vec<Vec<u32>> = starts.iter().map(|s| land.flood(s.cell, s.home)).collect();
        let site = |&(object, prize, owner): &(usize, Prize, Option<usize>)| {
            let cell = land.entrance(objects, object)?;
            let time = |(s, times): (&Start, &Vec<u32>)| {
                if owner == Some(s.colour) {
                    0
                } else {
                    land.visited(times, cell, s.home)
                }
            };
            Some(Site {
                object,
                prize,
                cell,
                times: starts.iter().zip(&times).map(time).collect(),
            })
        };
        Travels {
            players: self.players,
            starts: starts.clone(),
            sites: self.sites.iter().filter_map(site).collect(),
            times,
        }
    }

    /// The start whose own town the site of `object` is.
    pub(super) fn owner(&self, object: usize) -> Option<usize> {
        let site = self.sites.iter().find(|s| s.0 == object);
        let colour = site.and_then(|s| s.2)?;
        self.starts.iter().position(|s| s.colour == colour)
    }
}
