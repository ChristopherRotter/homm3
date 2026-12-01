//! Step 8 on small maps (RMG-MIN-001 to -006): the least mines in resource order to each
//! resource's first failure and near a start zone's town, the densities' loop, the prototypes on
//! the terrain, the site's running best, the guard's value and cell, the resources' row and
//! coins, the class's last template read for the drawn one's, and the faults. The corpus's step 8
//! against the phase oracle is `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::guards::tests::TABLES;
use crate::guards::{GuardCreature, SITE_GUARD_CREATURE};
use crate::objects::SITE_PROTOTYPE_CHOICE;
use crate::objects::tests::{line, settings};
use crate::part::{ObjectTemplate, Strength};
use crate::plan::tests::{Log, drawn, generator, object, zone};
use crate::settings::MapFormat;

/// The masks' 48 bits.
const MASK48: u64 = (1 << 48) - 1;
/// The fourth column's bit of dirt (terrain 0, the character 8) and of grass (2).
const ON_DIRT: u16 = 1 << 8;
const ON_GRASS: u16 = 1 << 6;

/// A mine of `subclass` on `terrains`, `width` × 1, every cell blocked, its entrance `entrance`
/// columns left of the anchor.
fn mine(subclass: u32, terrains: u16, width: u8, entrance: u32) -> ObjectTemplate {
    ObjectTemplate {
        passability: MASK48 & !((1 << width) - 1),
        actions: 1 << entrance,
        terrains,
        width,
        ..line(53, subclass)
    }
}

/// A 1 × 1 mine of `subclass` on dirt, its entrance its anchor.
fn small(subclass: u32) -> ObjectTemplate {
    mine(subclass, ON_DIRT, 1, 0)
}

/// A resource of `subclass` on `terrains`, its anchor blocked and its entrance.
fn resource(subclass: u32, terrains: u16) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        terrains,
        ..line(79, subclass)
    }
}

/// A monster line of `subclass`.
fn monster(subclass: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(54, subclass)
    }
}

/// A treasure zone of id 0 asking for `least` mines.
fn mine_zone(least: [i32; RESOURCE_KINDS]) -> Zone {
    Zone {
        mines: least,
        ..zone(0)
    }
}

/// `rows` of the map's level 0 (`plan::tests::drawn`: dirt, a digit its zone), one zone
/// generator of `zone` on dirt over the whole map, the objects of `lines`, no creature.
struct World {
    zones: Vec<Zone>,
    gens: Vec<ZoneGenerator>,
    cells: Cells,
    objects: Objects,
    creatures: Vec<GuardCreature>,
    strength: i32,
    log: Log,
}

impl World {
    fn new(rows: &[&str], zone: Zone, lines: &[ObjectTemplate]) -> Self {
        let cells = drawn(&[rows]);
        let side = cells.size().0;
        Self {
            zones: vec![zone],
            gens: vec![ZoneGenerator {
                bounds: [0, 0, side, side],
                ..generator(0)
            }],
            cells,
            objects: Objects::new(lines, &settings(), MapFormat::SoD, 1),
            creatures: Vec::new(),
            strength: 3,
            log: Log::default(),
        }
    }

    /// A `side` × `side` level of zone 0.
    fn open(side: usize, zone: Zone, lines: &[ObjectTemplate]) -> Self {
        let row = "0".repeat(side);
        let rows: Vec<&str> = (0..side).map(|_| row.as_str()).collect();
        Self::new(&rows, zone, lines)
    }

    /// Step 8 from `seed`.
    fn run(&mut self, seed: u32) -> Result<Mined, GenerateError> {
        let input = MineInput {
            zones: &self.zones,
            gens: &self.gens,
            guards: GuardInput {
                creatures: &self.creatures,
                format: MapFormat::SoD,
                strength: self.strength,
                values: &TABLES,
                roe_guard_walk: false,
            },
        };
        let mut stream = Stream::new(seed, &mut self.log);
        mines(&mut stream, &input, &mut self.cells, &mut self.objects)
    }

    /// The draws' sites in order.
    fn sites(&self) -> Vec<u32> {
        self.log.draws.iter().map(|d| d.0).collect()
    }

    /// The values drawn at `site`.
    fn at(&self, site: u32) -> Vec<u32> {
        self.log
            .draws
            .iter()
            .filter(|d| d.0 == site)
            .map(|d| d.1)
            .collect()
    }

    /// The placed objects of `class`: (subclass, template, x, y).
    fn of(&self, class: u32) -> Vec<(u32, usize, [i32; 2])> {
        self.objects
            .placed()
            .iter()
            .filter(|o| o.class == class)
            .map(|o| (o.subclass, o.template, [o.position[0], o.position[1]]))
            .collect()
    }

    fn tile_data(&self, x: i32, y: i32) -> u32 {
        self.cells.get(x, y, 0).unwrap().tile_data
    }
}

const PROTOTYPE: u32 = SITE_MINE_PROTOTYPE;
const SITE: u32 = SITE_MINE_SITE;

// covers: RMG-MIN-001
/// Per resource in order its least mines at spacing 0, each resource to its first failure: the
/// zone holds room for one 1 × 1 mine (its cell and the one below), so of three wood mines the
/// second fails and no third is tried; the ore mine after it is tried (a prototype drawn) and
/// fails. A treasure zone's first mines are not tied to a town.
#[test]
fn least_mines_go_in_resource_order_to_each_ones_first_failure() {
    let rows = ["......", "......", "..0...", "..0...", "......", "......"];
    let mut least = [0; RESOURCE_KINDS];
    least[0] = 3;
    least[2] = 1;
    let mut w = World::new(&rows, mine_zone(least), &[small(0), small(2)]);
    let mined = w.run(5).unwrap();
    assert_eq!(w.sites(), [PROTOTYPE, SITE, PROTOTYPE, PROTOTYPE]);
    assert_eq!(w.of(53), [(0, 0, [2, 2])]);
    assert_eq!(mined.mines, [0]);
    assert!(mined.monsters.is_empty());
    // The cell below its entrance kept free.
    assert_ne!(w.tile_data(2, 3) & KEPT, 0);
}

/// Rows 0 and 1 of a `side` × `side` map in zone 0, the others of none: the 1 × 1 mines fit on
/// row 0 only.
fn strip(side: usize, zone: Zone, lines: &[ObjectTemplate]) -> World {
    let (row, none) = ("0".repeat(side), ".".repeat(side));
    let rows: Vec<&str> = (0..side)
        .map(|y| if y < 2 { row.as_str() } else { none.as_str() })
        .collect();
    World::new(&rows, zone, lines)
}

// covers: RMG-MIN-001, RMG-MIN-004
/// A start zone's first wood and first ore mine go near its town (its first town's entrance,
/// here (20, 0)): of the positions 4 to 200 from it, those of the least squared distance, every
/// one up to 144 counted as 144 (x 8 to 16 on row 0, nearer ones reset the list as the scan
/// comes closer); the ore mine then among those the farthest from the wood mine. Another
/// resource, a treasure zone, a start zone without a town: no town.
#[test]
fn a_start_zones_first_wood_and_ore_go_near_its_town() {
    let mut least = [0; RESOURCE_KINDS];
    least[0] = 1;
    least[2] = 1;
    let start = Zone {
        kind: ZoneKind::ComputerStart,
        ..mine_zone(least)
    };
    let lines = [small(0), small(2)];
    let mut w = strip(21, start, &lines);
    w.gens[0].town = Some([20, 0, 0]);
    w.run(7).unwrap();
    let drawn = w.at(SITE);
    let placed = w.of(53);
    let wood = placed[0].2;
    assert_eq!(wood, [8 + drawn[0] as i32 % 9, 0]);
    let ore = placed[1].2;
    let far = (wood[0] - 8).max(16 - wood[0]);
    let farthest: Vec<i32> = [8, 16]
        .into_iter()
        .filter(|x| (x - wood[0]).abs() == far)
        .collect();
    assert!(
        farthest.contains(&ore[0]) && ore[1] == 0,
        "{wood:?} {ore:?}"
    );

    // A treasure zone (and mercury in a start zone): any row-0 position, all as far from
    // every object.
    let mut least = [0; RESOURCE_KINDS];
    least[1] = 1;
    for (kind, least, town) in [
        (ZoneKind::Treasure, [1, 0, 0, 0, 0, 0, 0], Some([20, 0, 0])),
        (ZoneKind::HumanStart, least, Some([20, 0, 0])),
        (ZoneKind::HumanStart, [1, 0, 0, 0, 0, 0, 0], None),
    ] {
        let z = Zone {
            kind,
            ..mine_zone(least)
        };
        let mut w = strip(21, z, &[small(0), small(1)]);
        w.gens[0].town = town;
        w.run(7).unwrap();
        assert_eq!(w.of(53)[0].2, [w.at(SITE)[0] as i32 % 21, 0], "{kind:?}");
    }
}

// covers: RMG-MIN-002
/// The densities (+0x68) d of wood 3000 and ore 6000: S = 9000, P = 18 000 000, spacing
/// trunc(sqrt(82944 / 9000)) = 3, steps 6000 and 3000, keys from 0 (no least mine): the least
/// key, the first on ties, adds its step and places one more, so wood, ore, ore, wood, ...
/// until both fail. A zone without a positive density places none.
#[test]
fn densities_place_the_least_keys_resource_at_their_spacing() {
    let z = Zone {
        mine_density: [3000, 0, 6000, -5, 0, 0, 0],
        ..mine_zone([0; RESOURCE_KINDS])
    };
    let mut w = World::open(16, z, &[small(0), small(2), small(3)]);
    w.run(3).unwrap();
    let order: Vec<u32> = w.of(53).iter().map(|m| m.0).collect();
    assert!(order.len() >= 6, "{order:?}");
    for (k, &s) in order.iter().enumerate() {
        assert_eq!(s, if k % 3 == 0 { 0 } else { 2 }, "{order:?}");
    }
    // Each resource's last try fails: two prototype draws without a site.
    assert_eq!(w.at(PROTOTYPE).len(), order.len() + 2);
    assert_eq!(w.at(SITE).len(), order.len());
    // Every mine's anchor at least 3 (a flood step of 2 or 3) from the earlier entrances: no two
    // side by side.
    let at: Vec<[i32; 2]> = w.of(53).iter().map(|m| m.2).collect();
    for (k, a) in at.iter().enumerate() {
        for b in &at[..k] {
            assert!(
                (a[0] - b[0]).abs() > 1 || (a[1] - b[1]).abs() > 1,
                "{a:?} {b:?}"
            );
        }
    }

    let none = Zone {
        mine_density: [0, -1, 0, 0, 0, 0, 0],
        ..mine_zone([0; RESOURCE_KINDS])
    };
    let mut w = World::open(8, none, &[small(0)]);
    assert_eq!(w.run(3).unwrap(), Mined::default());
    assert!(w.log.draws.is_empty());
}

// covers: RMG-MIN-003
/// A mine's prototype: among the class's prototypes of its resource those standing on the zone
/// generator's terrain (dirt: the second and third wood lines), `rand() %` them; none on it
/// (sulfur's only line is grass's): all of the resource; none of the resource (mercury): no mine,
/// no draw.
#[test]
fn a_mines_prototype_is_drawn_among_its_resources_on_the_terrain() {
    let mut least = [0; RESOURCE_KINDS];
    least[0] = 1;
    least[1] = 1;
    least[3] = 1;
    let lines = [
        mine(0, ON_GRASS, 1, 0),
        small(0),
        small(0),
        mine(3, ON_GRASS, 1, 0),
    ];
    let mut w = World::open(8, mine_zone(least), &lines);
    w.run(11).unwrap();
    assert_eq!(w.sites(), [PROTOTYPE, SITE, PROTOTYPE, SITE]);
    let drawn = w.at(PROTOTYPE);
    let templates: Vec<usize> = w.of(53).iter().map(|m| m.1).collect();
    assert_eq!(templates, [1 + drawn[0] as usize % 2, 3]);
}

// covers: RMG-MIN-004
/// The site's running best over row 0 (the anchors' object distances 4 but x 1 and 7 (9) and x 9
/// and 10 (12); obstacles, bit 26, around x 4 twice, x 7 and x 10 once, and on row 1 below x 7
/// to 9, which no count reads): x 1 is kept (9); x 4, of two obstacles, is skipped below 9; x 7,
/// of one, empties the list; x 9, farther but of none, is skipped below one; x 10 (12, one)
/// empties it again and is the only one.
#[test]
fn a_mine_site_keeps_the_farthest_and_most_enclosed_so_far() {
    for seed in [1, 2, 3] {
        let mut w = strip(12, mine_zone([1, 0, 0, 0, 0, 0, 0]), &[small(0)]);
        for x in 0..12 {
            let d = match x {
                1 | 7 => 9,
                9 | 10 => 12,
                _ => 4,
            };
            let c = w.cells.get_mut(x, 0, 0).unwrap();
            c.zone = (c.zone & 0xFFFF_0000) | d;
        }
        for [x, y] in [[3, 0], [5, 0], [6, 0], [11, 0], [8, 1]] {
            w.cells.get_mut(x, y, 0).unwrap().tile_data |= OBSTACLES;
        }
        w.run(seed).unwrap();
        assert_eq!(w.of(53), [(0, 0, [10, 0])], "{seed}");
    }
}

/// A 16 × 16 level of zone 0 with a wood, a sulfur and a gold mine (1 × 1) and the creatures 0,
/// 1 and 2 fitting the guard values 2250, 5250 and 13 500 alone (AI 25, 55 and 140, counts 90).
fn guarded(strength: Strength, map: i32) -> World {
    let z = Zone {
        strength,
        neutral_monsters: true,
        ..mine_zone([1, 0, 0, 1, 0, 0, 1])
    };
    let lines = [
        small(0),
        small(3),
        small(6),
        monster(0),
        monster(1),
        monster(2),
    ];
    let mut w = World::open(16, z, &lines);
    w.creatures = vec![GuardCreature::UNUSED; 145];
    for (id, ai) in [(0, 25), (1, 55), (2, 140)] {
        w.creatures[id] = GuardCreature {
            faction: -1,
            level: 0,
            ai_value: ai,
            growth: 0,
            counts: [90, 90],
        };
    }
    w.strength = map;
    w
}

// covers: RMG-MIN-005
/// A mine's guard: wood 1500, sulfur 3500, gold 7000 at the index zone strength + the map's − 3
/// clamped to 0..5 (strong 4 + 4 or + 9: 5, where 1500 is worth 2250, 3500 5250 and 7000
/// 13 500), a monster of the creature fitting it on the cell below the entrance, its serial the
/// next. Weak 2 + 0 − 3 clamps to 0, whose values are 0: none; a zone of strength none: none; no
/// creature fitting: none; no guard draws for them.
#[test]
fn a_mine_is_guarded_by_its_resources_value_at_the_strengths() {
    for map in [4, 9] {
        let mut w = guarded(Strength::Strong, map);
        let mined = w.run(2).unwrap();
        let mines = w.of(53);
        let guards: Vec<(u32, [i32; 2])> = w.of(54).iter().map(|m| (m.0, m.2)).collect();
        let below: Vec<(u32, [i32; 2])> = mines
            .iter()
            .enumerate()
            .map(|(k, m)| (k as u32, [m.2[0], m.2[1] + 1]))
            .collect();
        assert_eq!(guards, below, "{map}");
        let serials: Vec<i32> = mined.monsters.iter().map(|m| m.serial).collect();
        assert_eq!(serials, [1, 2, 3]);
        assert_eq!(w.at(SITE_GUARD_CREATURE).len(), 3);
    }
    for (strength, map, creatures) in [
        (Strength::Weak, 0, true),
        (Strength::None, 4, true),
        (Strength::Strong, 4, false),
    ] {
        let mut w = guarded(strength, map);
        if !creatures {
            w.creatures.clear();
        }
        let mined = w.run(2).unwrap();
        assert_eq!(w.of(53).len(), 3);
        assert!(mined.monsters.is_empty() && w.of(54).is_empty());
        assert!(w.at(SITE_GUARD_CREATURE).is_empty());
    }
}

// covers: RMG-MIN-006
/// A mine's resources: one prototype of its resource on the terrain drawn (class 79, entered
/// from above and removable as the original's settings have it), then per cell of the row below
/// from x − 3 to x + 1 a coin while at most two are placed, 0 placing one where it fits: at
/// most three, on that row, each where the coin was 0. Without a resource prototype on the
/// terrain, no draw and no coin.
#[test]
fn resources_go_on_the_row_below_by_coin_three_at_most() {
    let mut three = 0;
    let mut kinds = settings();
    kinds[79].from_above = true;
    kinds[79].removable = true;
    for seed in 0..40 {
        let lines = [
            mine(0, ON_DIRT, 3, 1),
            resource(0, ON_GRASS),
            resource(0, ON_DIRT),
        ];
        let mut w = World::open(12, mine_zone([1, 0, 0, 0, 0, 0, 0]), &lines);
        w.objects = Objects::new(&lines, &kinds, MapFormat::SoD, 1);
        w.run(seed).unwrap();
        let [x, y] = w.of(53)[0].2;
        assert_eq!(w.at(SITE_PROTOTYPE_CHOICE).len(), 1);
        let coins = w.at(SITE_MINE_RESOURCE_CELL);
        let placed = w.of(79);
        assert!(placed.len() <= 3 && coins.len() <= 5, "{seed}");
        let columns: Vec<i32> = (x - 3..=x + 1).filter(|&u| (0..12).contains(&u)).collect();
        if placed.len() < 3 {
            assert_eq!(coins.len(), columns.len(), "{seed}");
        } else {
            three += 1;
        }
        for (_, template, [u, v]) in placed {
            assert_eq!((template, v), (2, y + 1));
            let k = columns.iter().position(|&c| c == u).unwrap();
            assert_eq!(coins[k] & 1, 0);
        }
    }
    assert!(three > 0);

    let lines = [small(0), resource(0, ON_GRASS)];
    let mut w = World::open(8, mine_zone([1, 0, 0, 0, 0, 0, 0]), &lines);
    w.run(1).unwrap();
    assert_eq!(w.sites(), [PROTOTYPE, SITE]);
}

// covers: RMG-MIN-003, RMG-MIN-005, RMG-MIN-006
/// The rest of a mine reads the class's last template, not the drawn one's (survey §2.4's quirk
/// candidate): a 1 × 1 wood mine with a 3-wide sulfur line last (its entrance 1 left of the
/// anchor) keeps free (unless a Border Guard is pending there), and guards, the cell below and
/// left of its own entrance's, and draws a coin for each cell of the row below from x − 3 (5, none
/// fitting); an object there: no guard.
#[test]
fn a_mine_reads_the_classs_last_template_for_the_drawn_ones() {
    let rows = ["......", "......", "...0..", "..00..", "......", "......"];
    let lines = [small(0), mine(3, ON_DIRT, 3, 1), resource(0, ON_DIRT)];
    for pending in [false, true] {
        let mut w = World::new(&rows, mine_zone([1, 0, 0, 0, 0, 0, 0]), &lines);
        // A pending Border Guard (+0x2C bit 0) keeps the cell's bits.
        w.cells.get_mut(2, 3, 0).unwrap().pending_guard = u32::from(pending);
        w.run(1).unwrap();
        assert_eq!(w.of(53), [(0, 0, [3, 2])]);
        assert_eq!(w.tile_data(2, 3) & KEPT != 0, !pending);
        assert_eq!(w.tile_data(3, 3) & KEPT, 0);
        assert_eq!(w.at(SITE_MINE_RESOURCE_CELL).len(), 5);
        assert!(w.of(79).is_empty());
    }

    let strong = Zone {
        strength: Strength::Strong,
        neutral_monsters: true,
        ..mine_zone([1, 0, 0, 0, 0, 0, 0])
    };
    let lines = [small(0), mine(3, ON_DIRT, 3, 1), monster(0)];
    for blocked in [false, true] {
        let mut w = World::new(&rows, strong.clone(), &lines);
        w.creatures = vec![GuardCreature {
            faction: -1,
            level: 0,
            ai_value: 25,
            growth: 0,
            counts: [90, 90],
        }];
        w.strength = 4;
        if blocked {
            object(&mut w.cells, [2, 3, 0], false);
        }
        let mined = w.run(1).unwrap();
        assert_eq!(w.of(53), [(0, 0, [3, 2])]);
        let guards: Vec<[i32; 2]> = w.of(54).iter().map(|m| m.2).collect();
        if blocked {
            assert!(guards.is_empty() && mined.monsters.is_empty());
        } else {
            assert_eq!(guards, [[2, 3]]);
        }
    }
}

/// Faults the original does not survive: a mine line without an entrance (offsets 8, 6) puts
/// the cell below it off a small map (RMG-QUIRK-4), a footprint past the masks' bits throws in
/// its outline (7 rows): step 8 fails with the first.
#[test]
fn step_8s_faults_are_refused() {
    let no_entrance = ObjectTemplate {
        actions: 0,
        ..small(0)
    };
    let mut w = World::open(6, mine_zone([1, 0, 0, 0, 0, 0, 0]), &[no_entrance]);
    assert_eq!(
        w.run(1),
        Err(GenerateError::Objects {
            step: 8,
            fault: ObjectFault::Outside
        })
    );
    assert_eq!(w.of(53).len(), 1);

    let column = (0..7).fold(0u64, |m, r| m | 1 << (8 * r));
    let tall = ObjectTemplate {
        passability: MASK48 & !column,
        height: 7,
        ..small(0)
    };
    let mut w = World::open(10, mine_zone([1, 0, 0, 0, 0, 0, 0]), &[tall]);
    assert_eq!(
        w.run(1),
        Err(GenerateError::Objects {
            step: 8,
            fault: ObjectFault::MaskBit
        })
    );
    assert!(w.objects.prototypes()[0].outline.is_empty());
    assert!(w.of(53).is_empty());
}
