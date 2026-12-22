//! Step 8, the mines (`rmg_mines_place` 0x545F60; survey `docs/rules/surveys/E14-generator.md`
//! §2.4, "Step 8, mines", §3.2.9, RMG-MIN-001 to -006): per zone generator in order, each
//! resource's least mines (a start zone's first wood and ore near its town), then the mines its
//! densities ask for (`rmg_zone_mines_by_density` 0x545E60). A mine (`rmg_mine_place` 0x545990)
//! is a type-53 prototype of its resource drawn, placed where `rmg_mine_site_place` 0x545580
//! finds room, the cell below its entrance kept free, guarded (`rmg_guard_monster_create`
//! 0x540B20, [`crate::guards`]) and given up to three resources on the row below it.
//!
//! What step 8 creates is ported as the original's code creates it, inline: the mine (a
//! dwelling object, `rmg_dwelling_object_vtable`), the resources (`rmg_resource_object_vtable`)
//! and the guard monster; nothing of the object generators (RMG-OBJ-001 to -008, step 10's).

use alloc::vec::Vec;

use crate::cells::{Cells, FREE, KEPT, OBSTACLES};
use crate::generate::{GenerateError, Stream, Trace};
use crate::guards::{GuardInput, Monster, create, guard_value};
use crate::layout::{ZoneGenerator, trunc_sqrt};
use crate::objects::{ObjectFault, Objects, PlaceZone, draw_prototype};
use crate::painter::{ROCK, WATER};
use crate::part::{GUARD_STRENGTHS, Zone, ZoneKind};
use crate::plan::pending;

/// The call site of a mine's prototype draw (`rmg_mine_place`, `rmg_mine_prototype_draw`):
/// `rand() %` the candidate mine prototypes (unsigned).
pub const SITE_MINE_PROTOTYPE: u32 = 0x0054_5AA8;

/// The call site of a mine's position draw (`rmg_mine_site_place`, `rmg_mine_site_draw`):
/// `rand() %` the positions kept (unsigned).
pub const SITE_MINE_SITE: u32 = 0x0054_591A;

/// The call site of a resource's coin beside a mine (`rmg_mine_place`,
/// `rmg_mine_resource_cell_draw`): `rand() & 1` per cell of the row below while at most two are
/// placed.
pub const SITE_MINE_RESOURCE_CELL: u32 = 0x0054_5D0C;

/// The resources, wood 0, mercury, ore, sulfur, crystal, gems, gold 6: a mine's and a
/// resource's subclass, the zone's least mines and densities by index.
pub const RESOURCE_KINDS: usize = 7;

/// The mines' class (53; the generator's +0x388 is its vector).
const MINES: usize = 53;
/// The resources' class (79).
const RESOURCES: usize = 79;
/// Wood, ore and gold.
const WOOD: u32 = 0;
const ORE: u32 = 2;
const GOLD: u32 = 6;

/// The value a mine's guard is valued at (`rmg_mine_place` 0x545B24 to 0x545B44, immediates):
/// wood and ore 1500, gold 7000, the others 3500.
const GUARD_WOOD_ORE: i32 = 1_500;
const GUARD_GOLD: i32 = 7_000;
const GUARD_OTHER: i32 = 3_500;

/// The densities' spacing numerator: trunc(sqrt(82944 / S)), as steps 4 and 5's.
const SPACING: i32 = 82_944;

/// Near the town: the greatest squared distance from the town's entrance (200²), the least (4²)
/// and the one every nearer distance counts as (12²).
const NEAR_FARTHEST: i32 = 40_000;
const NEAR_LEAST: i32 = 16;
const NEAR_FLOOR: i32 = 144;

/// The outline's obstacle cells a position counts at most.
const MOST_OBSTACLES: i32 = 5;

/// The resources beside a mine: a coin is drawn while at most this many are placed (so three at
/// most).
const MOST_RESOURCES: i32 = 2;

/// What step 8 reads besides the stream and what it writes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MineInput<'a> {
    /// The kept template's zones (step 2's water zones appended).
    pub zones: &'a [Zone],
    /// The zone generators.
    pub gens: &'a [ZoneGenerator],
    /// What the guard monsters read (the guard tables, the map's strength +0x10BC).
    pub guards: GuardInput<'a>,
}

/// What step 8 writes besides the cells and the objects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mined {
    /// The mines placed, by their index among the placed objects, in placing order.
    pub mines: Vec<usize>,
    /// Their guard monsters, in placing order.
    pub monsters: Vec<Monster>,
}

/// The step's work.
pub(crate) struct Mining<'s, 'a, 't, T: Trace> {
    pub(crate) stream: &'s mut Stream<'t, T>,
    pub(crate) input: &'s MineInput<'a>,
    pub(crate) cells: &'s mut Cells,
    pub(crate) objects: &'s mut Objects,
    pub(crate) out: Mined,
}

impl<T: Trace> Mining<'_, '_, '_, T> {
    /// Zone generator `g`'s template zone.
    fn zone(&self, g: usize) -> &Zone {
        &self.input.zones[self.input.gens[g].zone]
    }

    /// What `rmg_map_can_place` reads of zone generator `g`.
    fn place_zone(&self, g: usize) -> PlaceZone {
        PlaceZone {
            id: self.zone(g).id,
            water: self.input.gens[g].terrain == i32::from(WATER),
        }
    }

    /// `rmg_mines_place` 0x545F60 for zone generator `g`: per resource 0 to 6, its least mines
    /// (zone +0x4C) at spacing 0, until the resource's first failure; the first wood and the
    /// first ore of a start zone (type 0 or 1) with a town (+0x3C) are tried near the town (a
    /// failure there ends the resource too); then [`Mining::by_density`].
    // rule: RMG-MIN-001
    pub(crate) fn zone_mines(&mut self, g: usize) {
        let zone = self.zone(g);
        let (kind, least) = (zone.kind, zone.mines);
        let start = matches!(kind, ZoneKind::HumanStart | ZoneKind::ComputerStart);
        for (resource, count) in (0..).zip(least) {
            let mut near = if start && (resource == WOOD || resource == ORE) {
                self.input.gens[g].town
            } else {
                None
            };
            for _ in 0..count {
                if !self.mine(g, resource, near, 0) {
                    break;
                }
                near = None;
            }
        }
        self.by_density(g);
    }

    /// `rmg_zone_mines_by_density` 0x545E60 for zone generator `g`: the resources of positive
    /// density d (+0x68), their sum S (none: done) and product P (32-bit), the spacing
    /// r = trunc(sqrt(82944 / S)), per such resource its step P / d and key step × its least
    /// count; repeatedly the resource not exhausted with the least key (the first on ties) adds
    /// its step to its key and places one more mine at spacing r, exhausted at its first failure,
    /// until every resource is.
    // rule: RMG-MIN-002
    fn by_density(&mut self, g: usize) {
        let zone = self.zone(g);
        let (least, density) = (zone.mines, zone.mine_density);
        let mut exhausted = [true; RESOURCE_KINDS];
        let (mut sum, mut product) = (0i32, 1i32);
        for (k, &d) in density.iter().enumerate() {
            if d > 0 {
                sum = sum.wrapping_add(d);
                product = d.wrapping_mul(product);
                exhausted[k] = false;
            }
        }
        if sum == 0 {
            return;
        }
        let spacing = trunc_sqrt(SPACING.wrapping_div(sum));
        let mut step = [0i32; RESOURCE_KINDS];
        let mut key = [0i32; RESOURCE_KINDS];
        for k in 0..RESOURCE_KINDS {
            if !exhausted[k] {
                step[k] = product.wrapping_div(density[k]);
                key[k] = step[k].wrapping_mul(least[k]);
            }
        }
        // Each mine placed takes a free cell no later mine may take, so a resource fails within
        // the map's cells.
        while let Some(k) = (0..RESOURCE_KINDS)
            .filter(|&k| !exhausted[k])
            .reduce(|a, b| if key[b] < key[a] { b } else { a })
        {
            key[k] = key[k].wrapping_add(step[k]);
            if !self.mine(g, k as u32, None, spacing) {
                exhausted[k] = true;
            }
        }
    }

    /// `rmg_mine_place` 0x545990: a mine of `resource` in zone generator `g`, near the town
    /// entrance `near` or at `spacing`. The candidates: the mine prototypes (class 53) of that
    /// subclass whose +0x18 holds the zone generator's terrain, else all of that subclass; none:
    /// false, no draw. One `rand() %` them (0x545AA8, unsigned); its site ([`Mining::site`]):
    /// none, false (the object created is deleted, its prototype's use count back). Placed
    /// through the generator's slot 1. The template the rest reads is the class's last
    /// prototype's, not the drawn one's (the original's stale `[ebp-0x14]`): the cell below its
    /// entrance (x − +0x2C, y − +0x30 + 1) kept free (bit 27 set, 26 cleared) unless its +0x2C
    /// bit 0; the guard there ([`Mining::guard`]); the resources along its width
    /// ([`Mining::resources`]). True.
    // rule: RMG-MIN-003
    fn mine(&mut self, g: usize, resource: u32, near: Option<[i32; 3]>, spacing: i32) -> bool {
        let terrain = self.input.gens[g].terrain.cast_unsigned();
        let all: Vec<usize> = self.objects.with_subclass(MINES, resource).collect();
        let prototypes = self.objects.prototypes();
        let on: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&p| prototypes[p].shape.on_terrain(terrain))
            .collect();
        let candidates = if on.is_empty() { all } else { on };
        if candidates.is_empty() {
            return false;
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        let prototype =
            candidates[self.stream.draw(SITE_MINE_PROTOTYPE) as usize % candidates.len()];
        let Some(at) = self.site(g, prototype, near, spacing) else {
            return false;
        };
        self.objects.created(prototype);
        let object = self.objects.add(self.cells, prototype, at);
        self.out.mines.push(object);
        // The template the candidate loops read last (0x5459F5, 0x545A5D: `[ebp-0x14]`, never set
        // to the drawn one's): the class's last prototype's, whose entrance offsets and width the
        // rest reads (survey §2.4's quirk candidate; SoD's is a sulfur mine, 3 wide, its
        // entrance at (1, 0) as every mine's). The candidates are of the class: it has one.
        let last = self
            .objects
            .group(MINES)
            .last()
            .copied()
            .unwrap_or(prototype);
        let shape = self.objects.prototypes()[last].shape;
        let below = [
            at[0].wrapping_sub(shape.entrance[0]),
            at[1].wrapping_sub(shape.entrance[1]).wrapping_add(1),
            at[2],
        ];
        // `rmg_map_can_place` tested it on the map for a line with an entrance; a line without
        // one (offsets 8, 6) reaches off the map, which the original writes unchecked
        // (RMG-QUIRK-4).
        match self.cells.get_mut(below[0], below[1], below[2]) {
            Some(c) => {
                if !pending(c.pending_guard) {
                    c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
                }
                self.guard(g, resource, below);
            }
            None => self.objects.fail(ObjectFault::Outside),
        }
        self.resources(g, resource, at, shape.width);
        true
    }

    /// `rmg_mine_site_place` 0x545580: where the mine of `prototype` goes in zone generator `g`.
    /// Its outline computed first (`rmg_prototype_outline`). Over its box from the least corner
    /// plus the footprint's width and height less 1 to its far edges, row by row, on its level:
    /// a position whose cell is of the zone (its signed zone byte the zone's id) and where
    /// `rmg_map_can_place` allows the prototype. Near the town (`near`, its entrance): only one
    /// whose entrance is 4 to 200 from the town's (squared 16 to the least so far, from 40000),
    /// every squared distance under 144 counted as 144; a smaller one than the least so far
    /// empties the list and resets the greatest count and distance so far to 0. Then skipped
    /// when the position's own object distance (+0x20 bits 0-15, at the anchor) is below the
    /// greatest so far (from `spacing`), or its count of outline cells on the map, on or above
    /// its row, free (bit 25), not rock and with bit 26 (at most 5) is below the greatest so
    /// far; a greater count, then a greater distance, empties the list. `rand() %` the list
    /// (0x54591A, unsigned); none: no draw.
    // rule: RMG-MIN-004
    fn site(
        &mut self,
        g: usize,
        prototype: usize,
        near: Option<[i32; 3]>,
        spacing: i32,
    ) -> Option<[i32; 3]> {
        let ring = self.objects.outline_of(prototype).to_vec();
        let shape = self.objects.prototypes()[prototype].shape;
        let place = self.place_zone(g);
        let zg = &self.input.gens[g];
        let z = zg.position[2];
        let [x0, y0, x1, y1] = zg.bounds;
        // The town's entrance plus the mine's offsets: a position less it is the entrances'
        // difference.
        let town = near.map(|[x, y, _]| {
            [
                x.wrapping_add(shape.entrance[0]),
                y.wrapping_add(shape.entrance[1]),
            ]
        });
        let (mut nearest, mut most, mut farthest) = (NEAR_FARTHEST, 0, spacing);
        let mut list = Vec::new();
        for y in y0.wrapping_add(shape.height).wrapping_sub(1)..y1 {
            for x in x0.wrapping_add(shape.width).wrapping_sub(1)..x1 {
                let Some(c) = self
                    .cells
                    .get(x, y, z)
                    .filter(|c| c.zone_index() == place.id)
                else {
                    continue;
                };
                let d = (c.zone & 0xFFFF) as i32;
                if !self
                    .objects
                    .can_place(self.cells, prototype, [x, y, z], place)
                {
                    continue;
                }
                if let Some([tx, ty]) = town {
                    let (dx, dy) = (x.wrapping_sub(tx), y.wrapping_sub(ty));
                    let d2 = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
                    if d2 > nearest || d2 < NEAR_LEAST {
                        continue;
                    }
                    let d2 = d2.max(NEAR_FLOOR);
                    if d2 < nearest {
                        (nearest, most, farthest) = (d2, 0, 0);
                        list.clear();
                    }
                }
                if d < farthest {
                    continue;
                }
                // The original tests the map's bounds, then reads the cell on the zone's level.
                let count = ring
                    .iter()
                    .filter(|&&[dx, dy]| {
                        let (u, v) = (x.wrapping_add(dx), y.wrapping_add(dy));
                        v <= y
                            && self.cells.get(u, v, z).is_some_and(|n| {
                                n.tile_data & FREE != 0
                                    && n.land() != u32::from(ROCK)
                                    && n.tile_data & OBSTACLES != 0
                            })
                    })
                    .count();
                let count = (count as i32).min(MOST_OBSTACLES);
                if count < most {
                    continue;
                }
                if count > most {
                    most = count;
                    list.clear();
                }
                if d > farthest {
                    farthest = d;
                    list.clear();
                }
                list.push([x, y, z]);
            }
        }
        if list.is_empty() {
            return None;
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        Some(list[self.stream.draw(SITE_MINE_SITE) as usize % list.len()])
    }

    /// A mine's guard (`rmg_mine_place` 0x545B24 to 0x545C3B) on the cell `below` its entrance:
    /// the value 1500 for wood and ore, 7000 for gold, 3500 for the others, its guard value at
    /// the index zone strength (+0x90) + the map's (+0x10BC) − 3 clamped to 0..5
    /// ([`guard_value`]); none when the zone's strength is 0 or the guard value is. Then, when
    /// the cell holds no object, a guard monster for the zone generator of its zone byte
    /// (unchecked: this one's, which `rmg_map_can_place` tested), created
    /// ([`crate::guards::create`]) and placed there through the generator's slot 1.
    // rule: RMG-MIN-005
    fn guard(&mut self, g: usize, resource: u32, below: [i32; 3]) {
        let strength = self.zone(g).strength.value();
        if strength == 0 {
            return;
        }
        let value = match resource {
            WOOD | ORE => GUARD_WOOD_ORE,
            GOLD => GUARD_GOLD,
            _ => GUARD_OTHER,
        };
        let guards = self.input.guards;
        let index = strength
            .wrapping_add(guards.strength)
            .wrapping_sub(3)
            .clamp(0, GUARD_STRENGTHS as i32 - 1);
        let value = guard_value(value, index, guards.values);
        let [x, y, z] = below;
        if value <= 0 || !self.cells.objects_at(x, y, z).is_empty() {
            return;
        }
        let gens = self.input.gens;
        let owner = usize::try_from(self.cells.clamped(x, y, z).zone_index())
            .ok()
            .and_then(|i| gens.get(i))
            .unwrap_or(&gens[g]);
        let zone = &self.input.zones[owner.zone];
        if let Some(m) = create(
            self.stream,
            &guards,
            self.objects,
            value,
            zone,
            owner.town_type,
        ) {
            let object = self.objects.add(self.cells, m.prototype, below);
            self.out.monsters.push(Monster {
                object,
                serial: m.serial,
                count: m.count,
            });
        }
    }

    /// A mine's resources (`rmg_mine_place` 0x545C3E to 0x545DCF): a resource prototype (class
    /// 79) of its subclass for the zone generator's terrain (`rmg_prototype_draw`, 0x546154);
    /// none, no resource. Per cell of the row below the mine (y + 1, on the map) from
    /// x − `width` (the class's last template's, [`Mining::mine`]) to x + 1 (on the map), while
    /// at most two are placed: `rand() & 1`
    /// (0x545D0C); 0 places one there (created, the generator's slot 1) where
    /// `rmg_map_can_place` allows it.
    // rule: RMG-MIN-006
    fn resources(&mut self, g: usize, resource: u32, [x, y, z]: [i32; 3], width: i32) {
        let terrain = self.input.gens[g].terrain.cast_unsigned();
        let Some(p) = draw_prototype(self.stream, self.objects, terrain, RESOURCES, resource)
        else {
            return;
        };
        let place = self.place_zone(g);
        let (w, h, _) = self.cells.size();
        let mut placed = 0;
        for v in y.wrapping_add(1).max(0)..y.wrapping_add(2).min(h) {
            for u in x.wrapping_sub(width).max(0)..x.wrapping_add(2).min(w) {
                if placed > MOST_RESOURCES {
                    break;
                }
                if self.stream.draw(SITE_MINE_RESOURCE_CELL) & 1 != 0
                    || !self.objects.can_place(self.cells, p, [u, v, z], place)
                {
                    continue;
                }
                placed += 1;
                self.objects.created(p);
                self.objects.add(self.cells, p, [u, v, z]);
            }
        }
    }
}

/// Step 8 (`rmg_mines_place` 0x545F60): per zone generator in order, its mines
/// ([`Mining::zone_mines`]); the progress window's +3900 is the UI's.
///
/// # Errors
///
/// [`GenerateError::Objects`]: the object functions' first fault of the step.
pub(crate) fn mines<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &MineInput<'_>,
    cells: &mut Cells,
    objects: &mut Objects,
) -> Result<Mined, GenerateError> {
    let mut mining = Mining {
        stream,
        input,
        cells,
        objects,
        out: Mined::default(),
    };
    for g in 0..input.gens.len() {
        mining.zone_mines(g);
    }
    let out = mining.out;
    objects.take_fault().map_or(Ok(out), |fault| {
        Err(GenerateError::Objects { step: 8, fault })
    })
}

#[cfg(test)]
mod tests;
