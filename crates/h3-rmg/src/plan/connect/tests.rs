//! Step 6's connections on small maps (RMG-CON-013 to -020): the crossings, the boat reach,
//! the two passes' bookkeeping, a land passage's candidates, carves and guard, the shipyards,
//! gates and monoliths, and the Border Guards (RMG-QUIRK-7 and -27 both ways; a shipyard's tent in
//! the far zone, RMG-QUIRK-8 retired). The corpus's against the phase oracle are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::cells::OBSTACLES;
use crate::guards::{GuardCreature, GuardInput, SITE_GUARD_CREATURE};
use crate::layout::ZoneGenerator;
use crate::objects::Objects;
use crate::objects::tests::{line, settings};
use crate::painter::Pictures;
use crate::painter::tests::tables;
use crate::part::{ObjectTemplate, Zone};
use crate::plan::tests::{Log, bits, connection, drawn, generator, zone};
use crate::settings::MapFormat;
use crate::template::KeptConnection;

/// What the connections run on.
struct World {
    zones: Vec<Zone>,
    connections: Vec<KeptConnection>,
    gens: Vec<ZoneGenerator>,
    objects: Objects,
    creatures: Vec<GuardCreature>,
    cells: Cells,
    road_targets: Vec<[i32; 3]>,
    /// RMG-QUIRK-19's flag.
    repeated: bool,
    /// RMG-QUIRK-26's flag.
    shared: bool,
    /// RMG-QUIRK-7's flag.
    both_sides: bool,
    /// RMG-QUIRK-27's flag.
    unset: bool,
}

impl World {
    /// Zones 0 to `n − 1` (neutral monsters allowed), a land zone generator each on level 0,
    /// `connections`, a monster line of creature 0 (its anchor its entrance) and a neutral
    /// creature 0 of AI value 100 and counts 10 to 30, on `cells`.
    fn new(n: usize, connections: Vec<KeptConnection>, cells: Cells) -> Self {
        let monster = ObjectTemplate {
            actions: 1,
            ..line(54, 0)
        };
        let mut creatures = vec![GuardCreature::UNUSED; 145];
        creatures[0] = GuardCreature {
            faction: -1,
            level: 0,
            ai_value: 100,
            growth: 0,
            counts: [10, 30],
        };
        Self {
            zones: (0..n as i32)
                .map(|k| Zone {
                    neutral_monsters: true,
                    ..zone(k)
                })
                .collect(),
            connections,
            gens: (0..n).map(generator).collect(),
            objects: Objects::new(&[monster, line(5, 0)], &settings(), MapFormat::SoD, n),
            creatures,
            cells,
            road_targets: Vec::new(),
            repeated: true,
            shared: true,
            both_sides: true,
            unset: false,
        }
    }

    /// `f` on the connections' work drawn from `seed`: its result and the draws.
    fn run<R>(
        &mut self,
        seed: u32,
        f: impl FnOnce(&mut Connect<'_, '_, '_, Log>) -> R,
    ) -> (R, Vec<(u32, u32)>) {
        let pictures = Pictures::new(&tables());
        let mut input = PlanInput {
            zones: &self.zones,
            connections: &self.connections,
            gens: &self.gens,
            objects: &mut self.objects,
            road_targets: &mut self.road_targets,
            pictures: &pictures,
            cosmetic: true,
            guards: GuardInput {
                creatures: &self.creatures,
                format: MapFormat::SoD,
                strength: 3,
                values: &crate::guards::tests::TABLES,
                roe_guard_walk: true,
            },
            shipyard_sites_repeated: self.repeated,
            underground_wide_walled: true,
            monolith_channels_shared: self.shared,
            border_guard_both_sides: self.both_sides,
            keymaster_colour_unset: self.unset,
            walled_sea_unkept: true,
        };
        let mut log = Log::default();
        let r = f(&mut Connect::new(
            &mut Stream::new(seed, &mut log),
            &mut input,
            &mut self.cells,
        ));
        (r, log.draws)
    }

    /// The whole connections drawn from `seed`.
    fn connect(&mut self, seed: u32) -> (Connected, Vec<(u32, u32)>) {
        self.run(seed, |c| {
            c.pass_1();
            c.pass_2();
            core::mem::take(&mut c.out)
        })
    }

    /// A monster of the first line on (x, y, 0): its cell holds an object and stays passable.
    fn occupy(&mut self, x: i32, y: i32) {
        self.objects.add(&mut self.cells, 0, [x, y, 0]);
    }
}

/// A shipyard line: three blocked cells on its anchor's row, the middle one its entrance.
fn shipyard() -> ObjectTemplate {
    ObjectTemplate {
        passability: line(87, 0).passability & !0b110,
        actions: 0b010,
        width: 3,
        ..line(87, 0)
    }
}

/// The first connection by land between zone generators 0 and 1.
fn land(c: &mut Connect<'_, '_, '_, Log>) -> [bool; 2] {
    let connections = c.input.connections;
    c.by_land(0, 1, &connections[0].row)
}

/// (x, y, 0) entered by zone `zone`'s flood at `cost` from its neighbour `step`.
fn cross(cells: &mut Cells, [x, y]: [i32; 2], cost: u32, step: u32, zone: i32) {
    cells.get_mut(x, y, 0).unwrap().enter_from(cost, step, zone);
}

/// (x, y, 0)'s own zone's cost `cost`, entered from `from`.
fn near(cells: &mut Cells, [x, y]: [i32; 2], cost: u32, from: [i32; 2]) {
    let c = cells.get_mut(x, y, 0).unwrap();
    c.movement = (c.movement & 0xFFFF_0000) | cost;
    c.previous = [from[0], from[1], 0];
}

/// Every cell of level 0 with `bit`.
fn mark_all(cells: &mut Cells, bit: u32) {
    let (w, h, _) = cells.size();
    for y in 0..h {
        for x in 0..w {
            cells.get_mut(x, y, 0).unwrap().tile_data |= bit;
        }
    }
}

/// A connection with value `value`, wide or not, a Border Guard or not.
fn row(a: usize, b: usize, value: i32, wide: bool, border_guard: bool) -> KeptConnection {
    let mut c = connection(a, b, wide);
    c.row.value = value;
    c.row.border_guard = border_guard;
    c
}

/// Zones 0 (columns 0 to 2) and 1 (3 to 5) on 6 × 6, the cells of column 2 in rows 0 to 2
/// entered by zone 1's flood from the east (costs 12, 11, 11), those of column 3 by zone 0's
/// from the west; rows 1 and 2 walk back to cost 0 in one step on both sides; every cell an
/// obstacle.
fn two_zones() -> Cells {
    let mut cells = drawn(&[&["000111"; 6]]);
    mark_all(&mut cells, OBSTACLES);
    for (y, cost) in [(0, 12), (1, 11), (2, 11)] {
        cross(&mut cells, [2, y], cost, 0, 1);
        cross(&mut cells, [3, y], cost, 4, 0);
    }
    for y in [1, 2] {
        near(&mut cells, [2, y], 1, [1, y]);
        near(&mut cells, [1, y], 0, [-1, -1]);
        near(&mut cells, [3, y], 1, [4, y]);
        near(&mut cells, [4, y], 0, [-1, -1]);
    }
    cells
}

// covers: RMG-CON-013
/// The crossings: a cell a flood entered from another zone, neither water nor rock, passable,
/// whose cell back is not water and of another zone; level by level, row by row.
#[test]
fn the_crossings_are_cells_entered_from_another_zones_land() {
    let mut cells = drawn(&[&["0011", "0011", "0~1r", "00w1"]]);
    // (1, 0) and (1, 1) entered from (2, ·) of zone 1; (2, 1) from (1, 1) of zone 0.
    cross(&mut cells, [1, 0], 11, 0, 1);
    cross(&mut cells, [1, 1], 11, 0, 1);
    cross(&mut cells, [2, 1], 11, 4, 0);
    // Not passable; water; rock; back in its own zone; back on water (of zone 0).
    cross(&mut cells, [0, 0], 11, 0, 1);
    cells.get_mut(0, 0, 0).unwrap().tile_data &= !FREE;
    cross(&mut cells, [1, 2], 11, 0, 1);
    cross(&mut cells, [3, 2], 11, 4, 0);
    cross(&mut cells, [3, 1], 11, 4, 1);
    cross(&mut cells, [1, 3], 11, 0, 1);
    assert_eq!(crossings(&cells), [[1, 0, 0], [1, 1, 0], [2, 1, 0]]);
}

// covers: RMG-CON-013
/// The boat reach: from the seed over the four orthogonal steps, kept-free water entered,
/// land and kept-free cells marked, water not kept free left; a cell marked is not entered
/// again.
#[test]
fn the_boat_reach_floods_kept_free_water_and_marks_its_shore() {
    let mut cells = drawn(&[&["~~.~", "~.~~", "~~~~", "...."]]);
    for [x, y] in [[0, 0], [1, 0], [0, 1], [0, 2], [1, 2], [2, 2]] {
        cells.get_mut(x, y, 0).unwrap().tile_data |= KEPT;
    }
    boat_reach(&mut cells, [0, 0, 0]);
    assert_eq!(bits(&cells, 0, BOAT), ["###.", "##..", "###.", "###."]);
}

// covers: RMG-CON-014, RMG-CON-018, RMG-CON-020
/// A land connection: its candidates the crossings of least cost (11 of 12, 11, 11), one passage
/// for 3 crossings, P drawn among them and Q its cell back, both carved back to cost 0 with
/// their 3 × 3s in their zones cleared, P into zone 0's passages and Q into zone 1's; a value of
/// 3000 guards it with 2000 at normal strength, the side drawn puts the monster at P (0) or Q
/// (1). Both ends are made: zone 1 makes none, pass 2 nothing.
#[test]
fn a_land_connection_carves_a_passage_and_guards_it() {
    let mut sides = [false; 2];
    for seed in 0..8 {
        let mut world = World::new(2, vec![row(0, 1, 3_000, false, false)], two_zones());
        let (out, draws) = world.connect(seed);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        assert_eq!(
            sites,
            [
                SITE_PASSAGE_CELL,
                SITE_PASSAGE_GUARD_SIDE,
                SITE_GUARD_CREATURE,
                crate::guards::SITE_GUARD_COUNT_PLUS,
                crate::guards::SITE_GUARD_COUNT_MINUS
            ]
        );
        let y = 1 + draws[0].1 as i32 % 2;
        assert_eq!(out.passages, [vec![[2, y]], vec![[3, y]]]);
        let side = draws[1].1 & 1;
        sides[side as usize] = true;
        let at = [2 + side as i32, y, 0];
        let count = 20 + draws[3].1 as i32 % 6 - draws[4].1 as i32 % 6;
        assert_eq!(
            out.monsters,
            [Monster {
                object: 0,
                serial: 1,
                count,
                value: 2_000,
            }]
        );
        assert_eq!(world.objects.placed()[0].position, at);
        assert_eq!(world.cells.objects_at(at[0], at[1], 0), [0]);
        let mut kept = vec![alloc::string::String::from("......"); 6];
        kept[y as usize] = alloc::string::String::from("..##..");
        assert_eq!(bits(&world.cells, 0, KEPT), kept);
        let cleared = |r: i32| {
            if (y - 1..=y + 1).contains(&r) {
                "#....#"
            } else {
                "######"
            }
        };
        assert_eq!(
            bits(&world.cells, 0, OBSTACLES),
            (0..6).map(cleared).collect::<Vec<_>>()
        );
    }
    assert_eq!(sides, [true, true]);
}

// covers: RMG-CON-014, RMG-CON-018
/// A wide connection is not guarded (no side drawn); with the Border Guard flag (none placed: no
/// Keymaster's Tent prototype) the carves keep their 3 × 3s and a guard monster still stands; a
/// value under the guard's least stands none.
#[test]
fn a_wide_or_flagged_connection_carves_as_its_flags_say() {
    let mut world = World::new(2, vec![row(0, 1, 3_000, true, false)], two_zones());
    let (out, draws) = world.connect(1);
    assert_eq!(draws.len(), 1);
    assert!(out.monsters.is_empty());
    let mut world = World::new(2, vec![row(0, 1, 1_500, false, false)], two_zones());
    assert_eq!(world.connect(1).1.len(), 1);
    let mut world = World::new(2, vec![row(0, 1, 3_000, false, true)], two_zones());
    let (out, draws) = world.connect(1);
    assert_eq!(draws.len(), 5);
    assert_eq!(out.monsters.len(), 1);
    let y = 1 + draws[0].1 as i32 % 2;
    let mut obstacles = vec![alloc::string::String::from("######"); 6];
    obstacles[y as usize] = alloc::string::String::from("##..##");
    assert_eq!(bits(&world.cells, 0, OBSTACLES), obstacles);
}

// covers: RMG-CON-014
/// The candidates: crossings of this zone the other's flood entered with P and Q empty, counted
/// at any cost; costs above 100 or the least so far left out, a lower one emptying them. A least
/// cost of 1 with no guard and no Border Guard makes the connection without a passage, a guard
/// value or a Border Guard carves it; 41 crossings make two passages.
#[test]
fn a_land_passage_takes_the_least_cost_crossings() {
    let mut cells = drawn(&[&["0001111"; 7]]);
    for (y, cost) in [
        (0, 101),
        (1, 20),
        (2, 30),
        (3, 15),
        (4, 15),
        (5, 15),
        (6, 15),
    ] {
        cross(&mut cells, [2, y], cost, 0, 1);
    }
    // Zone 2's flood entered (2, 6); zone 0's entered (3, 3).
    cross(&mut cells, [2, 6], 15, 0, 2);
    cross(&mut cells, [3, 3], 15, 4, 0);
    let mut world = World::new(3, vec![row(0, 1, 0, true, false)], cells);
    world.occupy(2, 4);
    world.occupy(3, 5);
    let ((ends, crossed), draws) = world.run(4, |c| (land(c), c.crossings.len()));
    assert_eq!((ends, crossed), ([true, true], 8));
    assert_eq!(draws.len(), 1);
    assert_eq!(
        world
            .run(4, |c| core::mem::take(&mut c.out))
            .0
            .passages
            .len(),
        3
    );
    let (out, _) = world.connect(4);
    assert_eq!(out.passages[0], [[2, 3]]);
    // A least cost of 1: made at once without a guard; carved with one or a Border Guard.
    for (value, flag, draws) in [(0, false, 0), (3_000, false, 5), (0, true, 1)] {
        let mut cells = drawn(&[&["01", "01"]]);
        cross(&mut cells, [0, 0], 1, 0, 1);
        let mut world = World::new(2, vec![row(0, 1, value, value == 0, flag)], cells);
        let (out, log) = world.connect(2);
        assert_eq!(
            (log.len(), out.passages[0].len()),
            (draws, usize::from(draws > 0))
        );
    }
    // 41 crossings: two passages, the second among the 40 left.
    let row41 = alloc::format!("01{}", ".".repeat(39));
    let rows = vec![row41.as_str(); 41];
    let mut cells = drawn(&[rows.as_slice()]);
    for y in 0..41 {
        cross(&mut cells, [0, y], 10, 0, 1);
    }
    let mut world = World::new(2, vec![row(0, 1, 0, true, false)], cells);
    let (out, draws) = world.connect(3);
    let first = draws[0].1 as i32 % 41;
    let mut left: Vec<i32> = (0..41).filter(|&y| y != first).collect();
    let second = left.remove(draws[1].1 as usize % 40);
    assert_eq!(out.passages[0], [[0, first], [0, second]]);
    assert_eq!(out.passages[1], [[1, first], [1, second]]);
}

// covers: RMG-CON-014
/// Refused by land: zone generators on two levels, one of water, or no crossing between them.
/// The guard: none on a cell holding an object, the zone generator by the cell's zone byte (one
/// past them its owner's), none when no creature fits.
#[test]
fn a_land_connection_is_refused_off_one_level_and_the_guard_needs_room() {
    let mut world = World::new(2, vec![row(0, 1, 3_000, false, false)], two_zones());
    world.gens[1].position[2] = 1;
    assert_eq!(world.run(0, land).0, [false; 2]);
    world.gens[1].position[2] = 0;
    world.gens[1].terrain = i32::from(WATER);
    assert_eq!(world.run(0, land).0, [false; 2]);
    world.gens[1].terrain = 0;
    world.gens[0].terrain = i32::from(WATER);
    assert_eq!(world.run(0, land).0, [false; 2]);
    let mut world = World::new(
        2,
        vec![row(0, 1, 3_000, false, false)],
        drawn(&[&["01", "01"]]),
    );
    assert_eq!(world.run(0, land).0, [false; 2]);
    // The guard.
    let mut world = World::new(2, Vec::new(), drawn(&[&["0145", "....", "....", "...."]]));
    world.occupy(0, 0);
    let (_, draws) = world.run(0, |c| c.guard([0, 0, 0], 0, 2_000));
    assert!(draws.is_empty());
    let (_, draws) = world.run(0, |c| c.guard([2, 0, 0], 1, 2_000));
    assert_eq!(draws.len(), 3);
    assert_eq!(world.objects.placed()[1].position, [2, 0, 0]);
    let (_, draws) = world.run(0, |c| c.guard([3, 0, 0], 1, 50_000));
    assert!(draws.is_empty());
}

// covers: RMG-CON-013
/// The passes: pass 1 skips water zone generators and the entries made (both ends of a
/// connection created), a zone whose id is past the zone generators (its entries left) and an
/// end whose other has no entry back (nothing marked there); pass 2 per zone with an entry
/// left from the first: monoliths for a land end (both ends made, a zone's connection to itself
/// twice), nothing for a water end; a zone with every entry made skipped. Every way tried on one
/// level but by land draws a shipyard prototype and finds no site (11 draws).
#[test]
fn the_passes_make_each_connection_once_from_either_end() {
    let connections = vec![
        connection(0, 1, false),
        connection(0, 0, false),
        connection(0, 2, false),
        connection(0, 3, false),
        KeptConnection {
            created: true,
            ..connection(1, 0, false)
        },
    ];
    let mut world = World::new(4, connections, drawn(&[&["0123", "....", "....", "...."]]));
    world.zones[3].id = 9;
    world.gens[2].terrain = i32::from(WATER);
    let monolith = |class| ObjectTemplate {
        actions: 1,
        ..line(class, 0)
    };
    world.objects = Objects::new(
        &[
            monolith(45),
            monolith(45),
            monolith(43),
            monolith(44),
            shipyard(),
        ],
        &settings(),
        MapFormat::SoD,
        4,
    );
    let ((first, second, ways), draws) = world.run(0, |c| {
        c.pass_1();
        let first = c.made.clone();
        c.pass_2();
        (first, c.made.clone(), c.out.ways.clone())
    });
    assert_eq!(draws.len(), 11);
    assert!(draws.iter().all(|d| d.0 == SITE_SHIPYARD_PROTOTYPE));
    assert_eq!(
        first,
        [
            vec![false, false, false, false, false, true],
            vec![false, true],
            vec![false],
            vec![false]
        ]
    );
    assert_eq!(
        second,
        [
            vec![true, true, true, false, false, true],
            vec![true, true],
            vec![false],
            vec![true]
        ]
    );
    // No land to cross and no box to place a monolith in: made, but by none that stands.
    let broken = vec![Way::BrokenMonoliths];
    assert_eq!(ways[0], broken);
    assert_eq!(world.objects.take_fault(), None);
}

// covers: RMG-CON-013
/// Pass 2's boat reach: the level's marks cleared, then from each shipyard of the zone the first
/// side cell on the map that is water floods; another zone's shipyard is passed, one without
/// water beside floods nothing. The shipyard tried in each pass draws its prototype and finds no
/// site. Without monolith prototypes the index is taken `mod 0` (a fault; the zones on two
/// levels, nothing drawn).
#[test]
fn pass_2_floods_the_boat_reach_from_the_zones_shipyards() {
    let mut cells = drawn(&[&[
        "~0000001", "~0000000", "~0000000", "00000000", "00000000", "00000000", "00000000",
        "00000000",
    ]]);
    for y in 0..3 {
        cells.get_mut(0, y, 0).unwrap().tile_data |= KEPT;
    }
    cells.get_mut(7, 3, 0).unwrap().tile_data |= BOAT;
    let mut world = World::new(2, vec![connection(0, 1, false)], cells);
    world.objects = Objects::new(&[line(87, 0)], &settings(), MapFormat::SoD, 2);
    for at in [[4, 1, 0], [2, 2, 0], [3, 0, 0], [6, 7, 0], [7, 0, 0]] {
        world.objects.add(&mut world.cells, 0, at);
    }
    let (out, draws) = world.connect(0);
    assert!(out.monsters.is_empty());
    assert_eq!(draws.len(), 3);
    assert!(draws.iter().all(|d| d.0 == SITE_SHIPYARD_PROTOTYPE));
    let mut boat = vec!["##......", "##......", "##......", "#......."];
    boat.extend(["........"; 4]);
    assert_eq!(bits(&world.cells, 0, BOAT), boat);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::NoMonolith));
    let mut world = World::new(
        2,
        vec![connection(0, 1, false)],
        drawn(&[&["01", "01"], &["01", "01"]]),
    );
    world.gens[1].position[2] = 1;
    let (_, draws) = world.connect(0);
    assert!(draws.is_empty());
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::NoMonolith));
}

/// A gate line: one blocked cell, its anchor, the entrance.
fn gate() -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(103, 0)
    }
}

/// The objects of a world of `n` zones: its monster (0), a shipyard (1) and a gate (2).
fn ways(n: usize) -> Objects {
    let monster = ObjectTemplate {
        actions: 1,
        ..line(54, 0)
    };
    Objects::new(
        &[monster, shipyard(), gate()],
        &settings(),
        MapFormat::SoD,
        n,
    )
}

/// The cells (x, y, 0) made water and kept free.
fn sea(cells: &mut Cells, at: &[[i32; 2]]) {
    for &[x, y] in at {
        let c = cells.get_mut(x, y, 0).unwrap();
        c.tile = u32::from(WATER);
        c.tile_data |= KEPT;
    }
}

/// The first connection by a shipyard (gates) between zone generators 0 and 1.
fn yard(c: &mut Connect<'_, '_, '_, Log>) -> [bool; 2] {
    let connections = c.input.connections;
    c.by_shipyard(0, 1, &connections[0].row)
}

fn gates(c: &mut Connect<'_, '_, '_, Log>) -> [bool; 2] {
    let connections = c.input.connections;
    c.by_gate(0, 1, &connections[0].row)
}

// covers: RMG-CON-015
/// A shipyard's site: the row below on the map; the 3 × 2 block land, without an entrance, free,
/// not rock; the first of the four sides that is water and kept free (a water side not kept
/// passed); the cell beyond on the anchor's row on the map and not water. A block cell off the
/// map is read unchecked (a fault).
#[test]
fn a_shipyard_site_is_a_land_block_beside_kept_water() {
    let mut cells = drawn(&[&[
        "~0000~..", "~0000~..", "00000000", "00000000", "........", "........", "........",
        "........",
    ]]);
    for [x, y] in [[0, 0], [0, 1], [5, 1]] {
        cells.get_mut(x, y, 0).unwrap().tile_data |= KEPT;
    }
    let fits = |cells: &Cells, x, y| site_fits(cells, [x, y, 0]);
    // Water on the left, (4, 0) beyond; on the right below, (1, 0) beyond.
    assert_eq!(fits(&cells, 3, 0), Ok(true));
    assert_eq!(fits(&cells, 4, 0), Ok(true));
    // No water beside; water in the block; the row below off the map; the block off the map.
    assert_eq!(fits(&cells, 4, 2), Ok(false));
    assert_eq!(fits(&cells, 2, 1), Ok(false));
    assert_eq!(fits(&cells, 3, 7), Ok(false));
    assert_eq!(fits(&cells, 1, 2), Err(ObjectFault::Outside));
    // A block cell an entrance, not free, rock.
    for (bit, rock) in [(ENTRANCE, false), (0, false), (0, true)] {
        let mut cells = cells.clone();
        let c = cells.get_mut(2, 1, 0).unwrap();
        c.tile_data = (c.tile_data | bit) & if bit == 0 && !rock { !FREE } else { !0 };
        if rock {
            c.tile = u32::from(ROCK);
        }
        assert_eq!(fits(&cells, 3, 0), Ok(false));
    }
    // Water beyond; beyond off the map.
    cells.get_mut(1, 0, 0).unwrap().tile = u32::from(WATER);
    assert_eq!(fits(&cells, 4, 0), Ok(false));
    sea(&mut cells, &[[3, 2]]);
    assert_eq!(fits(&cells, 2, 2), Ok(false));
}

// covers: RMG-CON-015
/// A shipyard is refused off one level (nothing drawn); its prototype is drawn first, `mod 0`
/// without one (a fault); then over the zone's box only cells the other's flood entered count: a
/// water cell and one on the last row are passed, a land cell where none fits gives no site
/// (refused); a cell already reached by boat makes it at once, at this end. A block read off the
/// map (a shipyard narrower than 3) is a fault.
#[test]
fn a_shipyard_is_refused_without_a_site_and_made_by_boat() {
    let rows: &[&str] = &["0w11", "0011", "0011", "0011"];
    let mut world = World::new(2, vec![connection(0, 1, false)], drawn(&[rows, rows]));
    world.gens[0].bounds = [0, 0, 4, 4];
    world.gens[1].position[2] = 1;
    assert_eq!(world.run(0, yard), ([false, false], vec![]));
    world.gens[1].position[2] = 0;
    let (made, draws) = world.run(0, yard);
    assert_eq!(made, [false, false]);
    assert_eq!(draws.len(), 1);
    assert_eq!(draws[0].0, SITE_SHIPYARD_PROTOTYPE);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::NoShipyard));
    world.objects = ways(2);
    for at in [[1, 0], [1, 3], [0, 1]] {
        cross(&mut world.cells, at, 11, 4, 1);
    }
    let (made, draws) = world.run(0, yard);
    assert_eq!((made, draws.len()), ([false, false], 1));
    cross(&mut world.cells, [0, 2], 11, 4, 1);
    world.cells.get_mut(0, 2, 0).unwrap().tile_data |= BOAT;
    let (made, draws) = world.run(0, yard);
    assert_eq!((made, draws.len()), ([true, false], 1));
    assert!(world.objects.placed().is_empty());
    assert_eq!(world.objects.take_fault(), None);
    let mut world = World::new(2, vec![connection(0, 1, false)], drawn(&[&["0000"; 4]]));
    world.gens[0].bounds = [0, 0, 4, 4];
    world.objects = Objects::new(&[line(87, 0)], &settings(), MapFormat::SoD, 2);
    cross(&mut world.cells, [0, 0], 11, 4, 1);
    assert_eq!(world.run(0, yard).0, [false, false]);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::Outside));
}

/// Zone 1 in columns 0 and 1 of rows 0 to 2, zone 0 beside it, on 8 × 8.
const SHORE: [&str; 8] = [
    "11000000", "11000000", "11000000", "........", "........", "........", "........", "........",
];

// covers: RMG-CON-015, RMG-CON-018, RMG-CON-020
/// A shipyard on the shore of zone 1's water: the sites of the cells zone 1's flood entered,
/// (4, 0) found from (2, 0) and from (3, 0), (4, 1) from (2, 1): one drawn among three (each
/// once with RMG-QUIRK-19 off: among two). Placed there, its entrance a road target, the row below
/// kept free (but a pending Border Guard's cell) and into zone 0's passages, the boat reach
/// flooded from the water on its left; worth 2000, the guard monster below its entrance (with
/// the flag too: no Keymaster's Tent prototype, no Border Guard); wide, none. Made at this end.
#[test]
fn a_shipyard_takes_a_shore_site_and_guards_its_entrance() {
    let mut differ = false;
    for seed in 0..8 {
        let mut ys = [0; 2];
        for (i, repeated) in [true, false].into_iter().enumerate() {
            let mut cells = drawn(&[&SHORE]);
            sea(
                &mut cells,
                &[[0, 0], [1, 0], [0, 1], [1, 1], [0, 2], [1, 2]],
            );
            for at in [[2, 0], [3, 0], [2, 1]] {
                cross(&mut cells, at, 11, 4, 1);
            }
            cells.get_mut(2, 1, 0).unwrap().pending_guard = 1;
            let mut world = World::new(2, vec![row(0, 1, 3_000, false, i == 0)], cells);
            world.gens[0].bounds = [2, 0, 8, 3];
            world.gens[1].terrain = i32::from(WATER);
            world.objects = ways(2);
            world.repeated = repeated;
            let ((made, out), draws) = world.run(seed, |c| (yard(c), core::mem::take(&mut c.out)));
            assert_eq!(made, [true, false]);
            let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
            assert_eq!(
                sites,
                [
                    SITE_SHIPYARD_PROTOTYPE,
                    SITE_SHIPYARD_SITE,
                    SITE_GUARD_CREATURE,
                    crate::guards::SITE_GUARD_COUNT_PLUS,
                    crate::guards::SITE_GUARD_COUNT_MINUS
                ]
            );
            let r = draws[1].1 as usize;
            let y = if repeated {
                [0, 0, 1][r % 3]
            } else {
                [0, 1][r % 2]
            };
            ys[i] = y;
            let placed = world.objects.placed();
            assert_eq!((placed[0].class, placed[0].position), (87, [4, y, 0]));
            assert_eq!(placed[1].position, [3, y + 1, 0]);
            assert_eq!(out.monsters.len(), 1);
            assert_eq!(world.road_targets, [[3, y, 0]]);
            assert_eq!(
                out.passages,
                [vec![[2, y + 1], [3, y + 1], [4, y + 1]], vec![]]
            );
            let mut kept = vec![alloc::string::String::from("##......"); 3];
            kept.resize(8, "........".into());
            kept[y as usize].replace_range(3..4, "#");
            let below = if y == 0 { "##.##..." } else { "#####..." };
            kept[y as usize + 1] = below.into();
            assert_eq!(bits(&world.cells, 0, KEPT), kept);
            let mut boat = vec!["###....."; 3];
            boat.extend(["##......", "........", "........", "........", "........"]);
            assert_eq!(bits(&world.cells, 0, BOAT), boat);
            assert_eq!(world.objects.take_fault(), None);
        }
        differ |= ys[0] != ys[1];
    }
    assert!(differ);
    let mut cells = drawn(&[&SHORE]);
    sea(
        &mut cells,
        &[[0, 0], [1, 0], [0, 1], [1, 1], [0, 2], [1, 2]],
    );
    cross(&mut cells, [2, 0], 11, 4, 1);
    let mut world = World::new(2, vec![row(0, 1, 3_000, true, false)], cells);
    world.gens[0].bounds = [2, 0, 8, 3];
    world.objects = ways(2);
    let (made, draws) = world.run(0, yard);
    assert_eq!((made, draws.len()), ([true, false], 2));
    assert_eq!(world.objects.placed().len(), 1);
}

// covers: RMG-CON-016
/// Gates are refused on one level, from water or for boxes apart (nothing drawn); their
/// prototype is drawn first, `mod 0` without one (a fault); no position fitting on both levels:
/// refused.
#[test]
fn gates_are_refused_without_two_levels_or_a_common_position() {
    let rows: &[&str] = &["000", "000", "000"];
    let mut world = World::new(2, vec![connection(0, 1, false)], drawn(&[rows, rows]));
    world.gens[0].bounds = [0, 0, 3, 3];
    world.gens[1].bounds = [0, 0, 3, 3];
    assert_eq!(world.run(0, gates), ([false, false], vec![]));
    world.gens[1].position[2] = 1;
    world.gens[0].terrain = i32::from(WATER);
    assert_eq!(world.run(0, gates), ([false, false], vec![]));
    world.gens[0].terrain = 0;
    for bounds in [[3, 0, 5, 3], [0, 3, 3, 5]] {
        world.gens[1].bounds = bounds;
        assert_eq!(world.run(0, gates), ([false, false], vec![]));
    }
    world.gens[1].bounds = [0, 0, 3, 3];
    let (made, draws) = world.run(0, gates);
    assert_eq!((made, draws.len()), ([false, false], 1));
    assert_eq!(draws[0].0, SITE_GATE_PROTOTYPE);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::NoGate));
    world.objects = ways(2);
    let (made, draws) = world.run(0, gates);
    assert_eq!((made, draws.len()), ([false, false], 1));
    assert_eq!(world.objects.take_fault(), None);
}

/// Zone 0 on level 0 and zone 1 on level 1 of 5 × 5, both boxes overlapping in x 1..4; every
/// object distance 0 but (2, 1) and (3, 2), summing 7, and (1, 3) and (2, 3), summing 20 and 60,
/// where no gate fits (not free on level 1, rock on level 0); (3, 0) on level 0 and (1, 2) on
/// level 1 of zone 2.
fn two_levels() -> Cells {
    let mut cells = drawn(&[&["00000"; 5], &["11111"; 5]]);
    for z in 0..2 {
        for y in 0..5 {
            for x in 0..5 {
                cells.get_mut(x, y, z).unwrap().zone &= 0xFFFF_0000;
            }
        }
    }
    for (x, y, z, d) in [
        (2, 1, 0, 3),
        (2, 1, 1, 4),
        (3, 2, 0, 5),
        (3, 2, 1, 2),
        (1, 3, 0, 20),
        (2, 3, 0, 30),
        (2, 3, 1, 30),
    ] {
        cells.get_mut(x, y, z).unwrap().zone |= d;
    }
    cells.get_mut(1, 3, 1).unwrap().tile_data &= !FREE;
    cells.get_mut(2, 3, 0).unwrap().tile = u32::from(ROCK);
    for (x, y, z) in [(3, 0, 0), (1, 2, 1)] {
        let c = cells.get_mut(x, y, z).unwrap();
        c.zone = (c.zone & 0xFF00_FFFF) | (2 << 16);
    }
    cells.get_mut(3, 3, 1).unwrap().pending_guard = 1;
    cells
}

// covers: RMG-CON-016, RMG-CON-018, RMG-CON-020
/// Gates: the positions of the overlap in both zones fitting on both levels of greatest distance
/// sum, (2, 1) and (3, 2) (ties kept, a greater sum emptying them); one drawn, a gate there on
/// each level, its entrance into both zones' passages, the cell below it kept free on each level
/// (but a pending Border Guard's), worth 2000 a guard monster below each (with the flag too: no
/// Keymaster's Tent prototype), zone 0's first. Made at both ends. A gate line without an entrance writes
/// below its offsets off the map (a fault).
#[test]
fn gates_take_the_farthest_common_position_and_guard_both_levels() {
    let mut picked = [false; 2];
    for seed in 0..8 {
        let mut world = World::new(
            2,
            vec![row(0, 1, 3_000, false, seed % 2 == 0)],
            two_levels(),
        );
        world.gens[0].bounds = [0, 0, 4, 5];
        world.gens[1].bounds = [1, 0, 5, 5];
        world.gens[1].position[2] = 1;
        world.objects = ways(3);
        let ((made, out), draws) = world.run(seed, |c| (gates(c), core::mem::take(&mut c.out)));
        assert_eq!(made, [true, true]);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        let monster = [
            SITE_GUARD_CREATURE,
            crate::guards::SITE_GUARD_COUNT_PLUS,
            crate::guards::SITE_GUARD_COUNT_MINUS,
        ];
        let mut expected = vec![SITE_GATE_PROTOTYPE, SITE_GATE_SITE];
        expected.extend(monster);
        expected.extend(monster);
        assert_eq!(sites, expected);
        let i = draws[1].1 as usize % 2;
        picked[i] = true;
        let [x, y] = [[2, 1], [3, 2]][i];
        let placed = world.objects.placed();
        let at: Vec<[i32; 3]> = placed.iter().map(|o| o.position).collect();
        assert_eq!(at, [[x, y, 0], [x, y, 1], [x, y + 1, 0], [x, y + 1, 1]]);
        assert_eq!((placed[0].class, placed[1].class), (103, 103));
        assert_eq!(out.passages, [vec![[x, y]], vec![[x, y]]]);
        assert_eq!(out.monsters.len(), 2);
        for z in 0..2 {
            let kept = world.cells.get(x, y + 1, z).unwrap().tile_data & KEPT != 0;
            assert_eq!(kept, (x, z) != (3, 1));
        }
        assert_eq!(world.objects.take_fault(), None);
    }
    assert_eq!(picked, [true, true]);
    let mut world = World::new(2, vec![connection(0, 1, false)], two_levels());
    world.gens[0].bounds = [0, 0, 4, 5];
    world.gens[1].bounds = [1, 0, 5, 5];
    world.gens[1].position[2] = 1;
    world.objects = Objects::new(&[line(103, 0)], &settings(), MapFormat::SoD, 3);
    let ((made, out), _) = world.run(0, |c| (gates(c), core::mem::take(&mut c.out)));
    assert_eq!(made, [true, true]);
    assert_eq!(out.monsters, []);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::Outside));
}

/// A monolith line of class `class` and subclass `subclass`, `width` × `height`, its anchor
/// blocked and its entrance.
fn monolith(class: u32, subclass: u32, width: u8, height: u8) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        width,
        height,
        ..line(class, subclass)
    }
}

/// The objects of a world of `n` zones: its monster (0), then `lines`.
fn with(n: usize, lines: &[ObjectTemplate]) -> Objects {
    let monster = ObjectTemplate {
        actions: 1,
        ..line(54, 0)
    };
    let mut all = vec![monster];
    all.extend_from_slice(lines);
    Objects::new(&all, &settings(), MapFormat::SoD, n)
}

/// The first connection by monoliths between zone generators 0 and 1 with the index `index`.
fn monoliths(c: &mut Connect<'_, '_, '_, Log>, index: usize) -> usize {
    let connections = c.input.connections;
    c.by_monoliths(0, 1, &connections[0].row, index)
}

/// Each placed object of the classes 43 to 45 as (class, subclass, its anchor's zone byte).
fn placed_monoliths(world: &World) -> Vec<(u32, u32, i32)> {
    world
        .objects
        .placed()
        .iter()
        .filter(|o| (43..=45).contains(&o.class))
        .map(|o| {
            let [x, y, z] = o.position;
            let zone = world.cells.get(x, y, z).unwrap().zone_index();
            (o.class, o.subclass, zone)
        })
        .collect()
}

// covers: RMG-CON-017
/// An object placed at random in a zone: the anchors of its zone generator's box (columns 1 to
/// 3) from its least x + width − 1 (a 2 × 2: from column 2, so not (1, 1), where it would fit)
/// and y + height − 1, of its zone (not (3, 2), zone 1's) and fitting (not (3, 1), its entrance's
/// cell below zone 1's, nor row 3, the map's last): (2, 1) and (2, 2). One drawn (0x542A8F), the
/// object created and placed. A box too narrow for the footprint draws nothing.
#[test]
fn an_object_is_placed_at_random_where_it_fits_in_its_zone() {
    let map = || drawn(&[&["1000", "1000", "1001", "1000"]]);
    let mut picked = [false; 2];
    for seed in 0..8 {
        let mut world = World::new(2, Vec::new(), map());
        world.objects = with(2, &[monolith(45, 0, 2, 2)]);
        world.gens[0].bounds = [1, 0, 4, 4];
        let (found, draws) = world.run(seed, |c| c.place_in_zone(1, 0));
        assert_eq!(draws.len(), 1);
        assert_eq!(draws[0].0, SITE_ZONE_OBJECT_CELL);
        let i = draws[0].1 as usize % 2;
        picked[i] = true;
        let at = [[2, 1, 0], [2, 2, 0]][i];
        assert_eq!(found, Some((0, at)));
        assert_eq!(world.objects.placed()[0].position, at);
        assert_eq!(world.objects.prototypes()[1].used, 1);
    }
    assert_eq!(picked, [true, true]);
    let mut world = World::new(2, Vec::new(), map());
    world.objects = with(2, &[monolith(45, 0, 2, 2)]);
    world.gens[1].bounds = [0, 0, 1, 4];
    let (found, draws) = world.run(0, |c| c.place_in_zone(1, 1));
    assert_eq!((found, draws), (None, Vec::new()));
    assert_eq!(world.objects.prototypes()[1].used, 0);
}

/// Zones 0 (columns 0 to 2) and 1 (3 to 5) on 6 × 6, each zone generator's box its columns.
fn two_boxes(connection: KeptConnection) -> World {
    let mut world = World::new(2, vec![connection], drawn(&[&["000111"; 6]]));
    world.gens[0].bounds = [0, 0, 3, 6];
    world.gens[1].bounds = [3, 0, 6, 6];
    world
}

// covers: RMG-CON-017, RMG-CON-018, RMG-CON-020
/// Two-way monoliths: index 0 below the two-way prototypes' count takes the first for both ends,
/// index 1 the second; an entrance in zone 0, worth 2000 a guard monster below it (with the flag
/// too: no Keymaster's Tent prototype), then one in zone 1 with its own; both listed in +0x14D0 and
/// each anchor into its zone generator's passages; one index taken. Unguarded without a guard
/// value; a zone without room gets none, the other its own.
#[test]
fn two_way_monoliths_join_the_zones_and_guard_their_entrances() {
    let lines = [monolith(45, 0, 1, 1), monolith(45, 1, 1, 1)];
    for (index, flag) in [(0, false), (1, true)] {
        let mut world = two_boxes(row(0, 1, 3_000, false, flag));
        world.objects = with(2, &lines);
        let ((used, out), draws) = world.run(u32::from(flag), |c| {
            (monoliths(c, index), core::mem::take(&mut c.out))
        });
        assert_eq!(used, 1);
        let monster = [
            SITE_GUARD_CREATURE,
            crate::guards::SITE_GUARD_COUNT_PLUS,
            crate::guards::SITE_GUARD_COUNT_MINUS,
        ];
        let mut expected = vec![SITE_ZONE_OBJECT_CELL];
        expected.extend(monster);
        expected.push(SITE_ZONE_OBJECT_CELL);
        expected.extend(monster);
        assert_eq!(draws.iter().map(|d| d.0).collect::<Vec<_>>(), expected);
        let placed = world.objects.placed();
        assert_eq!(out.two_way, [0, 2]);
        assert_eq!(out.one_way, []);
        let [a, b] = [placed[0].position, placed[2].position];
        assert_eq!(
            (placed[0].subclass, placed[2].subclass),
            (index as u32, index as u32)
        );
        assert_eq!(placed[1].position, [a[0], a[1] + 1, 0]);
        assert_eq!(placed[3].position, [b[0], b[1] + 1, 0]);
        assert_eq!(out.passages, [vec![[a[0], a[1]]], vec![[b[0], b[1]]]]);
        assert_eq!(out.monsters.len(), 2);
        assert_eq!(placed_monoliths(&world)[1].2, 1);
        assert_eq!(world.objects.prototypes()[1 + index].used, 2);
    }
    let mut world = two_boxes(connection(0, 1, false));
    world.objects = with(2, &lines);
    world.gens[1].bounds = ZoneGenerator::NO_BOUNDS;
    let ((used, out), draws) = world.run(0, |c| (monoliths(c, 0), core::mem::take(&mut c.out)));
    assert_eq!(used, 1);
    assert_eq!(draws.len(), 1);
    assert_eq!(out.two_way, [0]);
    assert_eq!(out.monsters, []);
    assert!(out.passages[1].is_empty());
    assert_eq!(world.objects.take_fault(), None);
}

/// One two-way line, then the one-way entrances and exits of subclasses 0 and 1, all 1 × 1.
fn channels() -> [ObjectTemplate; 5] {
    [
        monolith(45, 0, 1, 1),
        monolith(43, 0, 1, 1),
        monolith(43, 1, 1, 1),
        monolith(44, 0, 1, 1),
        monolith(44, 1, 1, 1),
    ]
}

// covers: RMG-CON-017
/// One-way monoliths (RMG-QUIRK-26), index i past the n45 = 1 two-way prototype: channel j =
/// i − 1 for an entrance in each zone, then an exit in zone 0 and one in zone 1, all four in
/// +0x14C0, each into its zone's passages. On, one channel: each entrance leads to both exits,
/// its own zone's among them; one index taken. Off, channel 0 with a next one free: zone 1's
/// entrance and zone 0's exit take channel 1, so each entrance's only exit is in the other zone;
/// two indices taken. At the last channel (j = 1) off keeps one.
#[test]
fn one_way_monoliths_share_a_channel_or_take_two_by_the_flag() {
    for (shared, index, used, subclasses) in [
        (true, 1, 1, [0, 0, 0, 0]),
        (false, 1, 2, [0, 1, 1, 0]),
        (false, 2, 1, [1, 1, 1, 1]),
    ] {
        let mut world = two_boxes(connection(0, 1, false));
        world.objects = with(2, &channels());
        world.shared = shared;
        let ((taken, out), draws) =
            world.run(0, |c| (monoliths(c, index), core::mem::take(&mut c.out)));
        assert_eq!(taken, used);
        assert_eq!(draws.len(), 4);
        assert!(draws.iter().all(|d| d.0 == SITE_ZONE_OBJECT_CELL));
        assert_eq!(out.one_way, [0, 1, 2, 3]);
        assert_eq!(out.two_way, []);
        let found = placed_monoliths(&world);
        let expected: Vec<(u32, u32, i32)> = [43, 43, 44, 44]
            .into_iter()
            .zip(subclasses)
            .zip([0, 1, 0, 1])
            .map(|((class, subclass), zone)| (class, subclass, zone))
            .collect();
        assert_eq!(found, expected);
        assert_eq!(
            out.passages.iter().map(Vec::len).collect::<Vec<_>>(),
            [2, 2]
        );
        // Where each entrance leads: its channel's exits' zones.
        for &(_, channel, from) in &found[..2] {
            let to: Vec<i32> = found[2..]
                .iter()
                .filter(|e| e.1 == channel)
                .map(|e| e.2)
                .collect();
            if used == 1 {
                assert_eq!(to, [0, 1]);
            } else {
                assert_eq!(to, [1 - from]);
            }
        }
    }
}

// covers: RMG-CON-013, RMG-CON-017
/// Pass 2's monolith index by RMG-QUIRK-26's flag: three one-way channels and no two-way, zone
/// 0's two connections by monoliths (each way tried before draws a shipyard prototype and finds
/// no site). On: channels 0 then 1. Off: the first takes channels 0 and 1 (the index moves by
/// 2), the second the last, 2, alone.
#[test]
fn pass_2_moves_the_monolith_index_by_the_channels_taken() {
    for (shared, first, second) in [(true, [0, 0, 0, 0], [1; 4]), (false, [0, 1, 1, 0], [2; 4])] {
        let connections = vec![connection(0, 1, false), connection(0, 2, false)];
        let mut world = World::new(3, connections, drawn(&[&["000111222"; 9]]));
        for (k, g) in world.gens.iter_mut().enumerate() {
            let x = 3 * k as i32;
            g.bounds = [x, 0, x + 3, 9];
        }
        let mut lines = vec![shipyard()];
        lines.extend((0..3).map(|s| monolith(43, s, 1, 1)));
        lines.extend((0..3).map(|s| monolith(44, s, 1, 1)));
        world.objects = with(3, &lines);
        world.shared = shared;
        let (out, draws) = world.connect(0);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        let mut expected = vec![SITE_SHIPYARD_PROTOTYPE; 4];
        for _ in 0..2 {
            expected.push(SITE_SHIPYARD_PROTOTYPE);
            expected.extend([SITE_ZONE_OBJECT_CELL; 4]);
        }
        assert_eq!(sites, expected);
        let channels: Vec<u32> = placed_monoliths(&world).iter().map(|m| m.1).collect();
        assert_eq!(channels[..4], first);
        assert_eq!(channels[4..], second);
        assert_eq!(out.one_way.len(), 8);
        assert_eq!(out.ways, vec![vec![Way::Monoliths]; 2]);
        assert_eq!(world.objects.take_fault(), None);
    }
}

// covers: RMG-CON-017
/// The faults: without any monolith prototype the original reads class 43's empty vector, with
/// fewer exits than entrances past the exits' vector; nothing placed, one index taken.
#[test]
fn monoliths_without_their_lines_are_faults() {
    for (lines, fault) in [
        (Vec::new(), ObjectFault::NoMonolith),
        (vec![monolith(43, 0, 1, 1)], ObjectFault::Prototype),
    ] {
        let mut world = two_boxes(connection(0, 1, false));
        world.objects = with(2, &lines);
        let ((used, out), draws) = world.run(0, |c| (monoliths(c, 0), core::mem::take(&mut c.out)));
        assert_eq!(used, 1);
        assert_eq!(draws, []);
        assert_eq!(
            out,
            Connected {
                passages: vec![Vec::new(); 2],
                ways: vec![Vec::new()],
                ..Connected::default()
            }
        );
        assert_eq!(world.objects.take_fault(), Some(fault));
    }
}

/// A Keymaster's Tent (class 10) or Border Guard (class 9) line of colour `colour`: 1 × 1, its
/// anchor its entrance.
fn key(class: u32, colour: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, colour)
    }
}

/// The Keymaster's Tents of colours 0 and 1, then their Border Guards.
fn keys() -> [ObjectTemplate; 4] {
    [key(10, 0), key(10, 1), key(9, 0), key(9, 1)]
}

/// Level `z`'s pending Border Guards (+0x2C bit 0) as rows of their colours (bits 1-4), the
/// others `.`.
fn pending_colours(cells: &Cells, z: i32) -> Vec<alloc::string::String> {
    let (w, h, _) = cells.size();
    let colour = |x, y| {
        let g = cells.get(x, y, z).unwrap().pending_guard;
        if g & 1 == 0 {
            '.'
        } else {
            char::from_digit(g >> 1 & 0xF, 16).unwrap()
        }
    };
    (0..h)
        .map(|y| (0..w).map(|x| colour(x, y)).collect())
        .collect()
}

/// The placed objects of class `class`: their anchors.
fn anchors(world: &World, class: u32) -> Vec<[i32; 3]> {
    let placed = world.objects.placed();
    placed
        .iter()
        .filter(|o| o.class == class)
        .map(|o| o.position)
        .collect()
}

/// The land world with the Border Guard flag: the tents' room zone 0's column 0 and zone 1's
/// column 5, apart from the rings; the objects its monster (0), then [`keys`] (1 to 4).
fn keyed_land() -> World {
    let mut world = World::new(2, vec![row(0, 1, 3_000, false, true)], two_zones());
    world.gens[0].bounds = [0, 0, 1, 6];
    world.gens[1].bounds = [5, 0, 6, 6];
    world.objects = with(2, &keys());
    world
}

// covers: RMG-CON-014, RMG-CON-019
/// RMG-QUIRK-27 off, a flagged land passage: a Border Guard of colour 0 at P, its tent at random
/// in zone 1 (0x542A8F), P's 3 × 3 marked with colour 0 (obstacles) but P's cell back (1, y),
/// kept free; RMG-QUIRK-7 on, one of colour 1 at Q, its tent in zone 0, Q's ring over P's (Q's
/// own mark cleared under its guard, its cell back (4, y) kept free); colours 0 and 1 handed out,
/// the next 2. One placed, the guard value is 0: no side drawn, no monster. Off, Q's is not
/// tried: Q keeps P's mark, the next colour 1.
#[test]
fn a_land_passages_border_guards_take_the_next_colours_and_ring_themselves() {
    for both in [true, false] {
        let mut world = keyed_land();
        world.both_sides = both;
        let (out, draws) = world.connect(3);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        let tents = if both { 2 } else { 1 };
        let mut expected = vec![SITE_PASSAGE_CELL];
        expected.extend(vec![SITE_ZONE_OBJECT_CELL; tents]);
        assert_eq!(sites, expected);
        assert!(out.monsters.is_empty());
        let y = 1 + draws[0].1 as i32 % 2;
        let kinds: Vec<(u32, u32)> = world
            .objects
            .placed()
            .iter()
            .map(|o| (o.class, o.subclass))
            .collect();
        let tent_columns: Vec<i32> = anchors(&world, 10).iter().map(|a| a[0]).collect();
        let (rings, kept) = if both {
            assert_eq!(kinds, [(10, 0), (9, 0), (10, 1), (9, 1)]);
            assert_eq!(anchors(&world, 9), [[2, y, 0], [3, y, 0]]);
            assert_eq!(tent_columns, [5, 0]);
            assert_eq!(world.objects.keymasters(), [true, true]);
            ([".0111.", "......", ".0111."], "####")
        } else {
            assert_eq!(kinds, [(10, 0), (9, 0)]);
            assert_eq!(anchors(&world, 9), [[2, y, 0]]);
            assert_eq!(tent_columns, [5]);
            assert_eq!(world.objects.keymasters(), [true, false]);
            ([".000..", "...0..", ".000.."], "##..")
        };
        assert_eq!(world.objects.keymaster(), Some(tents as u32));
        let colours = pending_colours(&world.cells, 0);
        let y = y as usize;
        assert_eq!(colours[y - 1..=y + 1], rings);
        assert!(
            colours
                .iter()
                .enumerate()
                .all(|(r, row)| r.abs_diff(y) <= 1 || row == "......")
        );
        assert_eq!(bits(&world.cells, 0, KEPT)[y][1..5], *kept);
        assert_eq!(world.objects.take_fault(), None);
    }
}

// covers: RMG-CON-014, RMG-CON-019, RMG-CON-020
/// A flagged land passage without its Border Guard. RMG-QUIRK-27 on (no colour) or no tent of
/// the colour: none placed and nothing drawn, the guard monster stands as without the flag. A
/// tent without room (zone 1's box empty) is deleted, its use count unchanged; with RMG-QUIRK-7
/// off Q's is tried then: colour 0 at Q, its tent in zone 0. A tent of the colour without its
/// Border Guard gives colour 0 with nothing placed: P's and Q's 3 × 3s marked with it, P and Q
/// themselves too, no monster, the colour kept.
#[test]
fn a_land_passage_without_its_border_guard_falls_back_as_read() {
    let mut world = keyed_land();
    world.unset = true;
    let (out, draws) = world.connect(3);
    assert_eq!((draws.len(), out.monsters.len()), (5, 1));
    assert_eq!(world.objects.placed().len(), 1);
    assert_eq!(world.objects.keymaster(), None);
    let mut world = keyed_land();
    world.objects = with(2, &[key(10, 1), key(9, 0)]);
    let (out, draws) = world.connect(3);
    assert_eq!((draws.len(), out.monsters.len()), (5, 1));
    assert_eq!(world.objects.keymaster(), Some(0));
    let mut world = keyed_land();
    world.gens[1].bounds = ZoneGenerator::NO_BOUNDS;
    world.both_sides = false;
    let (out, draws) = world.connect(3);
    let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
    assert_eq!(sites, [SITE_PASSAGE_CELL, SITE_ZONE_OBJECT_CELL]);
    let y = 1 + draws[0].1 as i32 % 2;
    assert!(out.monsters.is_empty());
    assert_eq!(anchors(&world, 9), [[3, y, 0]]);
    assert_eq!(anchors(&world, 10)[0][0], 0);
    assert_eq!(world.objects.prototypes()[1].used, 1);
    assert_eq!(world.objects.keymaster(), Some(1));
    let mut world = keyed_land();
    world.objects = with(2, &[key(10, 0)]);
    let (out, draws) = world.connect(3);
    assert_eq!(draws.len(), 1);
    assert!(out.monsters.is_empty());
    assert!(world.objects.placed().is_empty());
    let y = 1 + draws[0].1 as usize % 2;
    let colours = pending_colours(&world.cells, 0);
    assert_eq!(colours[y - 1..=y + 1], [".0000.", "..00..", ".0000."]);
    assert_eq!(world.objects.keymaster(), Some(0));
}

// covers: RMG-CON-019
/// The guards' cells are written unchecked: three from x = −1, the first off the map (a fault;
/// its guard placed there all the same, its entrance off the map), the others losing their marks
/// (bits above 4 kept) and kept free; each guard created.
#[test]
fn a_border_guards_cell_off_the_map_is_a_fault() {
    let mut world = keyed_land();
    world.cells.get_mut(0, 0, 0).unwrap().pending_guard = 0b10_0111;
    let (colour, draws) = world.run(0, |c| c.border_guard([-1, 0, 0], 3, 1));
    assert_eq!((colour, draws.len()), (Some(0), 1));
    assert_eq!(anchors(&world, 9), [[-1, 0, 0], [0, 0, 0], [1, 0, 0]]);
    assert_eq!(world.cells.get(0, 0, 0).unwrap().pending_guard, 0b10_0000);
    assert_eq!(bits(&world.cells, 0, KEPT)[0][..2], *"##");
    assert_eq!(world.objects.prototypes()[3].used, 3);
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-CON-019
/// The ring around a guard at (1, 1): the cells of its 3 × 3 holding no object become obstacles
/// marked with the colour's low four bits (one marked already keeps its bits 26 and 27, its
/// colour replaced); then its cell back (0, 0) loses its mark and is kept free; a cell back off
/// the map is passed. Beside a gate's guard a cell holding an object is passed, around a
/// monolith's marked; off the map a fault.
#[test]
fn the_rings_and_marks_pend_the_guards_colour() {
    let mut cells = drawn(&[&["000", "000", "000"]]);
    mark_all(&mut cells, KEPT);
    let mut objects = with(1, &[]);
    objects.add(&mut cells, 0, [2, 0, 0]);
    cells.get_mut(0, 1, 0).unwrap().pending_guard = 1 | 3 << 1;
    cells.get_mut(1, 1, 0).unwrap().previous = [0, 0, 0];
    ring(&mut cells, [1, 1, 0], 0x12);
    assert_eq!(pending_colours(&cells, 0), [".2.", "222", "222"]);
    assert_eq!(bits(&cells, 0, KEPT), ["#.#", "#..", "..."]);
    assert_eq!(bits(&cells, 0, OBSTACLES), [".#.", ".##", "###"]);
    cells.get_mut(1, 1, 0).unwrap().previous = [-1; 3];
    ring(&mut cells, [1, 1, 0], 2);
    assert_eq!(pending_colours(&cells, 0), ["22.", "222", "222"]);
    pend_at(&mut cells, &mut objects, [2, 0, 0], 5, true);
    assert_eq!(cells.get(2, 0, 0).unwrap().pending_guard, 0);
    pend_at(&mut cells, &mut objects, [2, 0, 0], 5, false);
    assert_eq!(cells.get(2, 0, 0).unwrap().pending_guard, 1 | 5 << 1);
    assert_eq!(objects.take_fault(), None);
    pend_at(&mut cells, &mut objects, [3, 0, 0], 5, false);
    assert_eq!(objects.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-CON-015, RMG-CON-019
/// A flagged shipyard: three Border Guards of colour 0 from its entrance's column less 1 on the
/// row below its anchor, their tent sought in the far zone generator's zone as the original
/// passes it (0x541FA1; RMG-QUIRK-8 retired, E14 decision 18). Its box holding only the sea, a
/// land object finds no room: none placed, the monster below the entrance as without the flag.
/// With land of zone 1 in it (column 0, rows 3 and 4): the tent at (0, 3), the only site whose
/// cell below is of its zone, the guards placed, no monster.
#[test]
fn a_shipyards_border_guards_take_their_tent_in_the_far_zone() {
    for room in [false, true] {
        let mut cells = drawn(&[&SHORE]);
        sea(
            &mut cells,
            &[[0, 0], [1, 0], [0, 1], [1, 1], [0, 2], [1, 2]],
        );
        for at in [[2, 0], [3, 0], [2, 1]] {
            cross(&mut cells, at, 11, 4, 1);
        }
        if room {
            for y in [3, 4] {
                let c = cells.get_mut(0, y, 0).unwrap();
                c.zone = (c.zone & 0xFF00_FFFF) | 1 << 16;
            }
        }
        let mut world = World::new(2, vec![row(0, 1, 3_000, false, true)], cells);
        world.gens[0].bounds = [2, 0, 8, 3];
        world.gens[1].bounds = [0, 0, 2, 5];
        let mut lines = vec![shipyard()];
        lines.extend(keys());
        world.objects = with(2, &lines);
        let ((made, out), draws) = world.run(0, |c| (yard(c), core::mem::take(&mut c.out)));
        assert_eq!(made, [true, false]);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        let [x, y, _] = world.objects.placed()[0].position;
        if room {
            assert_eq!(anchors(&world, 10), [[0, 3, 0]]);
            assert_eq!(
                sites,
                [
                    SITE_SHIPYARD_PROTOTYPE,
                    SITE_SHIPYARD_SITE,
                    SITE_ZONE_OBJECT_CELL
                ]
            );
            assert!(out.monsters.is_empty());
            let below = y + 1;
            assert_eq!(
                anchors(&world, 9),
                [[x - 2, below, 0], [x - 1, below, 0], [x, below, 0]]
            );
            assert_eq!(world.objects.keymaster(), Some(1));
        } else {
            assert_eq!(
                sites,
                [
                    SITE_SHIPYARD_PROTOTYPE,
                    SITE_SHIPYARD_SITE,
                    SITE_GUARD_CREATURE,
                    crate::guards::SITE_GUARD_COUNT_PLUS,
                    crate::guards::SITE_GUARD_COUNT_MINUS
                ]
            );
            assert_eq!(out.monsters.len(), 1);
            assert!(anchors(&world, 9).is_empty());
            assert_eq!(world.objects.keymaster(), Some(0));
        }
        assert_eq!(world.objects.take_fault(), None);
    }
}

// covers: RMG-CON-016, RMG-CON-019
/// Flagged gates: a Border Guard of colour 0 below the entrance on level 0, its tent in zone 1
/// (level 1), the cells left and right of it marked with its colour; RMG-QUIRK-7 on, one of
/// colour 1 below it on level 1, its tent in zone 0, the cells beside it holding no object
/// marked; no monster. Off, level 1's is not tried.
#[test]
fn gates_border_guards_mark_the_cells_beside_them() {
    for both in [true, false] {
        let mut world = World::new(3, vec![row(0, 1, 3_000, false, true)], two_levels());
        world.gens[0].bounds = [0, 0, 4, 5];
        world.gens[1].bounds = [1, 0, 5, 5];
        world.gens[1].position[2] = 1;
        let mut lines = vec![gate()];
        lines.extend(keys());
        world.objects = with(3, &lines);
        world.both_sides = both;
        let ((made, out), draws) = world.run(0, |c| (gates(c), core::mem::take(&mut c.out)));
        assert_eq!(made, [true, true]);
        let sites: Vec<u32> = draws.iter().map(|d| d.0).collect();
        let tents = if both { 2 } else { 1 };
        let mut expected = vec![SITE_GATE_PROTOTYPE, SITE_GATE_SITE];
        expected.extend(vec![SITE_ZONE_OBJECT_CELL; tents]);
        assert_eq!(sites, expected);
        assert!(out.monsters.is_empty());
        let [x, y, _] = world.objects.placed()[0].position;
        let below = y + 1;
        let mut guards = vec![[x, below, 0]];
        if both {
            guards.push([x, below, 1]);
        }
        assert_eq!(anchors(&world, 9), guards);
        for (z, colour) in guards.iter().map(|g| g[2]).zip([1, 3]) {
            for u in [x - 1, x + 1] {
                let c = world.cells.get(u, below, z).unwrap();
                if world.cells.objects_at(u, below, z).is_empty() {
                    assert_eq!(c.pending_guard, colour);
                }
            }
        }
        assert_eq!(world.objects.keymaster(), Some(tents as u32));
        assert_eq!(world.objects.take_fault(), None);
    }
}

/// The monolith world flagged ([`two_boxes`]): the objects its monster (0), then [`keys`] (1 to
/// 4), zone 0's cells `kept` kept free.
fn keyed_boxes(kept: &[[i32; 2]]) -> World {
    let mut world = two_boxes(row(0, 1, 3_000, false, true));
    world.objects = with(2, &keys());
    for &[x, y] in kept {
        world.cells.get_mut(x, y, 0).unwrap().tile_data |= KEPT;
    }
    world
}

// covers: RMG-CON-019
/// A monolith's Border Guard at (x, y) after the joining again: by its own cost, from 30000 (a
/// cell no flood enters, not passable): none and nothing drawn; 0 (kept free, joined at 0): at
/// the first of (x, y + 1), (x + 1, y), (x − 1, y), (x + 1, y + 1), (x − 1, y + 1) of its zone and
/// kept free ((2, 1) is zone 1's), else at (x, y + 1); above 0: at its cell back. Placed, colour
/// 0, its tent in zone 1, the five cells marked: as read whatever they hold, the guard's own among
/// them; with RMG-QUIRK-27 fixed only those holding no object (E14 T7e).
/// Off the map the five are faults; a zone generator without an empty cell before any had one
/// in the joining again too (and the floods reset then: none).
#[test]
fn a_monoliths_border_guard_stands_by_its_cost() {
    let guard_at = |kept: &[[i32; 2]], at: [i32; 2]| {
        let mut world = keyed_boxes(kept);
        let (placed, draws) = world.run(0, |c| c.monolith_border_guard([at[0], at[1], 0], 1));
        let guards = anchors(&world, 9);
        (world, placed, draws.len(), guards)
    };
    // Not passable: no flood enters it.
    let mut world = keyed_boxes(&[]);
    world.cells.get_mut(1, 1, 0).unwrap().tile_data &= !FREE;
    let (placed, draws) = world.run(0, |c| c.monolith_border_guard([1, 1, 0], 1));
    assert_eq!((placed, draws.len()), (false, 0));
    // The joining ran: zone 0's last empty cell kept free, its seed.
    assert_ne!(world.cells.get(2, 5, 0).unwrap().tile_data & KEPT, 0);
    let (world, placed, draws, guards) = guard_at(&[[0, 1], [1, 1]], [1, 1]);
    assert_eq!((placed, draws, guards), (true, 1, vec![[0, 1, 0]]));
    // RMG-QUIRK-27 fixed (the colour set, E14 T7e): the marks skip the guard's own cell.
    assert_eq!(
        pending_colours(&world.cells, 0)[..3],
        ["......", "..0...", "000..."]
    );
    assert_eq!(world.objects.keymaster(), Some(1));
    // As read (the flag on, its stack word a colour: never measured), whatever they hold.
    let mut world = keyed_boxes(&[[0, 1], [1, 1]]);
    world.unset = true;
    let (placed, _) = world.run(0, |c| {
        c.input.objects.keymaster_unmarked(0);
        c.monolith_border_guard([1, 1, 0], 1)
    });
    assert!(placed);
    assert_eq!(
        pending_colours(&world.cells, 0)[..3],
        ["......", "0.0...", "000..."]
    );
    let (_, placed, draws, guards) = guard_at(&[[1, 1]], [1, 1]);
    assert_eq!((placed, draws, guards), (true, 1, vec![[1, 2, 0]]));
    let (world, placed, draws, guards) = guard_at(&[[0, 0]], [1, 1]);
    let c = world.cells.get(1, 1, 0).unwrap();
    assert!(c.near_cost() > 0);
    assert_eq!((placed, draws, guards), (true, 1, vec![c.previous]));
    let (mut world, placed, _, guards) = guard_at(&[[0, 5]], [0, 5]);
    assert_eq!((placed, guards), (true, vec![[0, 6, 0]]));
    assert_eq!(pending_colours(&world.cells, 0)[5], ".0....");
    assert_eq!(world.objects.take_fault(), Some(ObjectFault::Outside));
    let mut world = keyed_boxes(&[[1, 1]]);
    world.gens[0].bounds = ZoneGenerator::NO_BOUNDS;
    let (placed, draws) = world.run(0, |c| c.monolith_border_guard([1, 1, 0], 1));
    assert_eq!((placed, draws.len()), (false, 0));
    assert_eq!(
        world.objects.take_fault(),
        Some(ObjectFault::NoEmptyCell { zone: 0 })
    );
}

// covers: RMG-CON-017, RMG-CON-019
/// Flagged two-way monoliths (drawn from seed 0): zone 0's at (2, 2), the zones joined again,
/// its Border Guard of colour 0 at its cell back (2, 3), the tent in zone 1, the five cells
/// around it holding no object marked (RMG-QUIRK-27 fixed, E14 T7e: not the guard's own); RMG-QUIRK-7 on, zone 1's at (4, 4), the joining again carving through that
/// ring places its pending guard on (1, 3) (a prototype of colour 0 drawn, 0x546154), then
/// colour 1's at (5, 4) with its tent in zone 0; no monster. Off, zone 1's is not tried. With
/// RMG-QUIRK-27 on, the joining runs but no guard stands: the monsters do.
#[test]
fn monoliths_border_guards_join_the_zones_again_first() {
    let z = SITE_ZONE_OBJECT_CELL;
    let monster = [
        SITE_GUARD_CREATURE,
        crate::guards::SITE_GUARD_COUNT_PLUS,
        crate::guards::SITE_GUARD_COUNT_MINUS,
    ];
    let mut unset_sites = vec![z];
    unset_sites.extend(monster);
    unset_sites.push(z);
    unset_sites.extend(monster);
    for (both, unset, sites, placed, colour) in [
        (
            true,
            false,
            vec![z, z, z, crate::objects::SITE_PROTOTYPE_CHOICE, z],
            vec![
                (45, 0, [2, 2, 0]),
                (10, 0, [4, 1, 0]),
                (9, 0, [2, 3, 0]),
                (45, 0, [4, 4, 0]),
                (9, 0, [1, 3, 0]),
                (10, 1, [0, 1, 0]),
                (9, 1, [5, 4, 0]),
            ],
            Some(2),
        ),
        (
            false,
            false,
            vec![z, z, z],
            vec![
                (45, 0, [2, 2, 0]),
                (10, 0, [4, 1, 0]),
                (9, 0, [2, 3, 0]),
                (45, 0, [4, 4, 0]),
            ],
            Some(1),
        ),
        (
            true,
            true,
            unset_sites,
            vec![
                (45, 0, [2, 2, 0]),
                (54, 0, [2, 3, 0]),
                (45, 0, [3, 0, 0]),
                (54, 0, [3, 1, 0]),
            ],
            None,
        ),
    ] {
        let mut world = two_boxes(row(0, 1, 3_000, false, true));
        let mut lines = vec![monolith(45, 0, 1, 1)];
        lines.extend(keys());
        world.objects = with(2, &lines);
        world.both_sides = both;
        world.unset = unset;
        let ((used, out), draws) = world.run(0, |c| (monoliths(c, 0), core::mem::take(&mut c.out)));
        assert_eq!(used, 1);
        assert_eq!(draws.iter().map(|d| d.0).collect::<Vec<_>>(), sites);
        let found: Vec<(u32, u32, [i32; 3])> = world
            .objects
            .placed()
            .iter()
            .map(|o| (o.class, o.subclass, o.position))
            .collect();
        assert_eq!(found, placed);
        assert_eq!(out.monsters.len(), if unset { 2 } else { 0 });
        assert_eq!(world.objects.keymaster(), colour);
        let rings = match (unset, both) {
            (true, _) => ["......"; 4],
            (false, true) => [".0.0..", "...0..", "...1..", "...111"],
            (false, false) => [".0.0..", ".0.0..", "......", "......"],
        };
        assert_eq!(pending_colours(&world.cells, 0)[2..], rings);
        assert_eq!(world.objects.take_fault(), None);
    }
}
