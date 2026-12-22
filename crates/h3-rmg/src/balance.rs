//! Strategic balance (E30 increment 4), exploring.

use alloc::vec::Vec;

use crate::generate::GeneratedMap;
use crate::generators::{Content, Reward};
use crate::part::GeneratorKind;
use crate::settings::COLOURS;

mod travel;

pub use travel::{NEVER, Pace};
use travel::Land;

/// A start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    /// Its colour.
    pub colour: usize,
    /// Its team.
    pub team: usize,
    /// Its zone.
    pub zone: usize,
    /// Its main town's cell.
    pub cell: usize,
}

/// What a place gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prize {
    /// A mine of a kind.
    Mine(u32),
    /// A treasure.
    Treasure,
    /// A town (its owner's colour, -1 none).
    Town(i32),
}

/// A place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// Its object.
    pub object: usize,
    /// Prize.
    pub prize: Prize,
    /// Value.
    pub value: u32,
    /// Its cell and zone byte.
    pub cell: usize,
    /// Zone.
    pub zone: u8,
    /// Per start the time.
    pub when: Vec<u32>,
}

/// The travels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Travels {
    /// The starts.
    pub starts: Vec<Start>,
    /// Per start and cell.
    pub times: Vec<Vec<u32>>,
    /// The sites.
    pub sites: Vec<Site>,
    /// Land.
    pub walked: Vec<bool>,
}

/// The guards.
pub fn guards(map: &GeneratedMap) -> Vec<(usize, u32)> {
    let all = [
        &map.connected.monsters,
        &map.mined.monsters,
        &map.treasured.monsters,
    ];
    all.into_iter()
        .flatten()
        .map(|m| {
            let creature = map.objects.placed().get(m.object).map_or(0, |o| o.subclass);
            (m.object, map.generators.worth(creature, m.count))
        })
        .collect()
}

impl Travels {
    /// Of a map.
    pub fn new(map: &GeneratedMap, pace: &Pace) -> Self {
        let land = Land::new(&map.cells, &map.objects, &guards(map), pace);
        let mut starts = Vec::new();
        for colour in 0..COLOURS {
            let c = &map.colours;
            let Some([x, y, z]) = c.main_towns[colour].filter(|_| c.human[colour] || c.computer[colour]) else {
                continue;
            };
            let Some(cell) = map.cells.index(x, y, z) else { continue };
            starts.push(Start {
                colour,
                team: if map.teams.count > 0 { usize::from(map.teams.of[colour]) } else { colour },
                zone: usize::from(map.cells.cells()[cell].zone_byte()),
                cell,
            });
        }
        let home = |s: &Start| {
            let o = map.cells.objects_of(s.cell).first();
            let town = o.and_then(|&o| map.objects.placed().get(o as usize)).map_or(0, |o| o.subclass);
            pace.homes[town as usize % 9]
        };
        let times: Vec<Vec<u32>> = starts.iter().map(|s| land.flood(s.cell, home(s))).collect();
        let mut sites = Vec::new();
        let mut add = |object: usize, prize, value| {
            if let Some(cell) = land.entrance(&map.objects, object) {
                sites.push(Site {
                    object, prize, value, cell,
                    zone: map.cells.cells()[cell].zone_byte(),
                    when: starts.iter().zip(&times).map(|(s, t)| land.visited(t, cell, home(s))).collect(),
                });
            }
        };
        for &m in &map.mined.mines {
            let kind = map.objects.placed()[m].subclass;
            add(m, Prize::Mine(kind), if kind == 6 { 1000 } else { 500 });
        }
        for t in &map.treasured.treasures {
            add(t.object, Prize::Treasure, worth(map, &t.content, t.generator, map.objects.placed()[t.object].subclass));
        }
        for t in &map.placed.towns {
            add(t.object, Prize::Town(t.owner), 1);
        }
        let walked = (0..map.cells.cells().len()).map(|i| land.walked(i)).collect();
        Self { starts, times, sites, walked }
    }
}

fn worth(map: &GeneratedMap, content: &Content, generator: usize, subclass: u32) -> u32 {
    let g = &map.generators;
    let table = g.generators()[generator].value.max(0) as u32;
    match content {
        Content::Tent { .. } => 0,
        Content::Plain(GeneratorKind::Dwelling) => g.dwelling_worth(subclass),
        Content::Pandora(Reward::Creature { creature, count }) => g.worth(*creature as u32, *count),
        Content::Seer { reward: Reward::Creature { creature, count }, .. } => g.worth(*creature as u32, *count) * 2 / 3,
        _ => table,
    }
}
