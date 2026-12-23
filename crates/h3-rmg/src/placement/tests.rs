//! The seam's promises (ADR-0032 points 2 and 4), whatever the search is asked for.

use alloc::vec;
use alloc::vec::Vec;

use super::estimate::tests::objectives;
use super::*;
use crate::objective::LayoutObjective::{Levels, Size, Spread, Teleports};
use crate::part::{Connection, ZoneKind};
use crate::tests::zone;

/// A zone generator with nothing but its box.
fn generator(zone: usize, bounds: [i32; 4]) -> ZoneGenerator {
    ZoneGenerator {
        zone,
        town_type: -1,
        town_type_2: -1,
        terrain: 0,
        position: [0; 3],
        size: 0,
        bounds,
        town: None,
    }
}

/// The boxes of `n` zones on `cells`.
fn boxed(cells: &Cells, n: usize) -> Vec<ZoneGenerator> {
    let (side, _, _) = cells.size();
    let mut boxes = vec![ZoneGenerator::NO_BOUNDS; n];
    for (i, c) in (0..).zip(cells.cells()) {
        if let Some(b) = boxes.get_mut(usize::from(c.zone_byte())) {
            let [x, y] = [i % side, i / side % side];
            *b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
        }
    }
    (0..).zip(boxes).map(|(k, b)| generator(k, b)).collect()
}

/// A probe that draws one picture whatever the layout: per cell a capital for a zone's land, its
/// small letter for its water, `~` for water zone 200, a dot for no zone; without rows none.
pub(crate) struct Picture {
    cells: Option<Cells>,
    zones: Vec<ZoneGenerator>,
}

impl Picture {
    pub(crate) fn new(zones: usize, levels: usize, rows: &[&str]) -> Self {
        let cells = rows.first().map(|row| {
            let mut cells = Cells::new(row.len() as i32, levels as i32);
            let letters = rows.iter().flat_map(|row| row.bytes());
            for (cell, letter) in cells.cells_mut().iter_mut().zip(letters) {
                if letter == b'~' {
                    cell.mark(200, false);
                } else if letter != b'.' {
                    let land = letter.is_ascii_uppercase();
                    cell.mark(letter.to_ascii_lowercase() - b'a', land);
                }
            }
            cells
        });
        let zones = cells.as_ref().map_or_else(Vec::new, |c| boxed(c, zones));
        Self { cells, zones }
    }
}

impl Probe for Picture {
    fn draw(&mut self, _layout: &[Placement]) -> Option<Drawn<'_>> {
        let cells = self.cells.as_ref()?;
        let zones = &self.zones;
        Some(Drawn { cells, zones })
    }

    fn above(&mut self, _layout: &[Placement]) -> Option<&Cells> {
        self.cells.as_ref()
    }

    fn below(&mut self, _layout: &[Placement]) -> Option<&Cells> {
        self.cells.as_ref()
    }
}

/// A probe that gives each cell to the nearest zone of its level, the first of those as near; it
/// refuses the first `refused` layouts.
struct Nearest {
    cells: Cells,
    zones: Vec<ZoneGenerator>,
    refused: u32,
    /// The levels drawn, refused ones too.
    draws: u32,
    /// Level 0's zones as the last whole map had them.
    above: Option<Vec<Placement>>,
}

impl Nearest {
    fn new(side: i32, levels: i32, refused: u32) -> Self {
        Self {
            cells: Cells::new(side, levels),
            zones: Vec::new(),
            refused,
            draws: 0,
            above: None,
        }
    }

    /// The levels up to `last`, after the call's count and refusal.
    fn levels(&mut self, layout: &[Placement], draws: u32, last: i32) -> Option<&Cells> {
        self.draws += draws;
        if self.draws <= self.refused {
            return None;
        }
        self.cells.reset();
        let (side, _, _) = self.cells.size();
        for (i, cell) in (0..).zip(self.cells.cells_mut()) {
            let [x, y, z] = [i % side, i / side % side, i / (side * side)];
            if z > last {
                break;
            }
            let on = (layout.iter().enumerate()).filter(|(_, p)| p.position[2] == z);
            let far = |p: &Placement| (p.position[0] - x).pow(2) + (p.position[1] - y).pow(2);
            if let Some((k, _)) = on.min_by_key(|(k, p)| (far(p), *k)) {
                cell.mark(k as u8, true);
            }
        }
        Some(&self.cells)
    }
}

impl Probe for Nearest {
    fn draw(&mut self, layout: &[Placement]) -> Option<Drawn<'_>> {
        self.above = None;
        let (_, _, levels) = self.cells.size();
        self.levels(layout, levels as u32, 1)?;
        self.above = Some(layout.to_vec());
        self.zones = boxed(&self.cells, layout.len());
        Some(Drawn {
            cells: &self.cells,
            zones: &self.zones,
        })
    }

    fn above(&mut self, layout: &[Placement]) -> Option<&Cells> {
        self.levels(layout, 1, 0)
    }

    fn below(&mut self, layout: &[Placement]) -> Option<&Cells> {
        let mut whole = self.above.clone()?;
        for (to, from) in whole.iter_mut().zip(layout) {
            if to.position[2] == 1 {
                *to = *from;
            }
        }
        self.levels(&whole, 1, 1)
    }
}

/// A template of zones with these base sizes, every second a start zone, each connected to the
/// next.
struct Template {
    zones: Vec<Zone>,
    connections: Vec<KeptConnection>,
    towns: Vec<i32>,
}

impl Template {
    fn new(bases: &[i32]) -> Self {
        let row = |(k, &base_size): (i32, &i32)| {
            let kind = [ZoneKind::HumanStart, ZoneKind::Treasure][k as usize % 2];
            Zone {
                base_size,
                ..zone(k, kind, [0, 8], [0, 8], 0)
            }
        };
        let zones: Vec<Zone> = (0..).zip(bases).map(row).collect();
        let next = (1..bases.len()).map(|k| KeptConnection {
            zones: [k - 1, k],
            row: Connection {
                zones: [k as i32 - 1, k as i32],
                value: 0,
                wide: false,
                border_guard: false,
                humans: [0, 8],
                players: [0, 8],
            },
            created: false,
        });
        Self {
            connections: next.collect(),
            // The first start zone's town may stand underground, the second's not.
            towns: (0..bases.len() as i32)
                .map(|k| [4, -1, 0, -1][k as usize % 4])
                .collect(),
            zones,
        }
    }

    fn input(&self, side: i32, levels: i32, water: Water) -> PlacementInput<'_> {
        PlacementInput {
            zones: &self.zones,
            connections: &self.connections,
            positions: &[Some(0); 8],
            town_types: &self.towns,
            side,
            levels,
            water,
            partition_units: true,
        }
    }
}

// covers: RMG-ZON-004
/// Whatever the work, the map, the weights and the probe: a placement for each zone, on a cell of
/// its own on the map, on a level it may stand on, with a size above 0; the same for the same
/// seed.
#[test]
fn every_zone_is_placed_whatever_is_asked() {
    let many: Vec<i32> = (1..=127).collect();
    let bases = [&[][..], &[10], &[10, 20], &[20, 10, 5, 1_000], &many];
    let few = objectives(&[(Teleports, 4), (Size, 2)], &[(Levels, 0), (Spread, 500)]);
    for bases in bases {
        let template = Template::new(bases);
        for water in [Water::None, Water::Normal, Water::Islands] {
            for levels in [1, 2] {
                for (work, refused) in [(0, 0), (1, 0), (40_000, 0), (200_000, u32::MAX)] {
                    let input = template.input(36, levels, water);
                    let made = |seed: u64| {
                        let mut probe = Nearest::new(36, levels, refused);
                        let mut rng = Rng::from_seed(seed);
                        let out = place(&input, &few, work, &mut probe, &mut rng);
                        // The least a level costs is 2.3 site pairs a cell.
                        assert!(u64::from(probe.draws) * 1_296 * 2 <= work);
                        out
                    };
                    let out = made(5);
                    assert_eq!(out.len(), bases.len());
                    let mut seen: Vec<[i32; 3]> = Vec::new();
                    for (k, p) in out.iter().enumerate() {
                        let [x, y, z] = p.position;
                        assert!((0..36).contains(&x) && (0..36).contains(&y));
                        assert!((0..levels).contains(&z) && (z == 0 || k % 4 != 2));
                        assert!(p.size > 0 && !seen.contains(&p.position));
                        seen.push(p.position);
                    }
                    assert_eq!(made(5), out);
                    if bases.len() > 1 {
                        assert_ne!(made(6), out);
                    }
                }
            }
        }
    }
}

/// No side the settings do not know makes it panic or run on.
#[test]
fn a_side_out_of_range_still_ends() {
    let template = Template::new(&[10, 20, i32::MAX, i32::MIN]);
    let all = objectives(&[(Size, 1)], &[]);
    for side in [0, 1, -1, 7, i32::MAX, i32::MIN] {
        for levels in [i32::MIN, 1, 2, i32::MAX] {
            let input = template.input(side, levels, Water::Normal);
            let mut rng = Rng::from_seed(3);
            let out = place(&input, &all, 20_000, &mut Picture::new(0, 1, &[]), &mut rng);
            assert_eq!(out.len(), 4);
            assert!(out.iter().all(|p| p.size > 0));
        }
    }
}

/// The mean error of the zones' sizes on the map the probe draws of `out`, in ten-thousandths.
fn size_error(template: &Template, out: &[Placement], side: i32, levels: i32) -> u64 {
    let mut probe = Nearest::new(side, levels, 0);
    let drawn = probe.draw(out).expect("a map");
    let asked: Vec<u64> = (template.zones.iter())
        .map(|z| u64::from(z.base_size.unsigned_abs()).pow(2))
        .collect();
    let (cells, all) = (drawn.cells.cells(), asked.iter().sum::<u64>());
    let error = |(k, asked): (usize, &u64)| {
        let land = cells.iter().filter(|c| usize::from(c.zone_byte()) == k);
        let (land, target) = (land.count() as u64 * all, cells.len() as u64 * asked);
        10_000 - 10_000 * land.min(target) / land.max(target)
    };
    asked.iter().enumerate().map(error).sum::<u64>() / asked.len() as u64
}

// covers: RMG-AIM-006
/// The last part follows the drawn maps: with it the zones get the land they ask for on them, much
/// nearer than the layouts it starts from, on two levels too, where it draws one at a time; maps
/// refused at first do not stop it.
#[test]
fn the_search_follows_the_drawn_maps() {
    let sizes = objectives(&[(Size, 1)], &[]);
    // On two levels zones of one size: the model leaves room for the rock, which this probe has not.
    let templates = [&[10, 20, 14, 20, 10][..], &[10; 4]].map(Template::new);
    let made = |levels: i32, work: u64, refused: u32| {
        let template = &templates[levels as usize - 1];
        let mut sum = 0;
        for seed in 0..4 {
            let mut rng = Rng::from_seed(seed);
            let input = template.input(36, levels, Water::None);
            let mut probe = Nearest::new(36, levels, refused);
            let out = place(&input, &sizes, work, &mut probe, &mut rng);
            sum += size_error(template, &out, 36, levels);
        }
        sum / 4
    };
    for levels in [1, 2] {
        let work = 1_500_000 * levels as u64;
        let made = |work: u64, refused: u32| made(levels, work, refused);
        let (none, some, late) = (made(0, 0), made(work, 0), made(work, 20));
        assert!(
            none > 2_000 && some < 300 && late < 300,
            "{levels}: {none} {some} {late}"
        );
    }
}
