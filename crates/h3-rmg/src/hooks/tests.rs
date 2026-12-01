//! Step 10's placed hooks on small tables (RMG-TRS-009 to -011): a seer hut placed in the
//! nearest zone by key, its artifact drawn among those left (the seer huts blocked under 20),
//! none left, no prototype; a hut no zone takes, its artifact replaced; a Keymaster's Tent's
//! guarded pile (`strict-fixed`: its colour marked, the next taken), without a Border Guard,
//! without a fill, without a zone; a pile's two hooks, the first removing its object; the hops
//! and the near zones' order. The corpus's hooks against the phase oracle are `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::cells::{Cells, KEPT};
use crate::choose::Chosen;
use crate::choose::tests::{generators, limits, of, plain, reads};
use crate::generate::Stream;
use crate::generators::{Content, NewObject, ObjectGenerators, Reward};
use crate::guards::{GuardCreature, GuardInput};
use crate::layout::ZoneGenerator;
use crate::objects::tests::{line, settings};
use crate::objects::{Objects, SITE_PROTOTYPE_CHOICE};
use crate::part::{GeneratorKind, ObjectTemplate, Zone};
use crate::plan::tests::{Log, connection, generator, zone};
use crate::settings::MapFormat;
use crate::template::KeptConnection;
use crate::treasures::{
    Committed, PileInput, Placement, SITE_PILE_GUARD_CELL, SITE_PILE_OFFSET, Treasured,
};

/// The draws' sites: a quest, a neighbour's key, another key, a prototype, the weight, a guard's
/// cell, a pile's offset.
const QUEST: u32 = SITE_QUEST_ARTIFACT;
const NEAR: u32 = SITE_NEAR_ZONE_NEIGHBOUR;
const KEY: u32 = SITE_NEAR_ZONE_ORDER;
const P: u32 = SITE_PROTOTYPE_CHOICE;
const W: u32 = crate::choose::SITE_OBJECT_WEIGHT;
const CELL: u32 = SITE_PILE_GUARD_CELL;
const OFFSET: u32 = SITE_PILE_OFFSET;

/// Grass, a land type.
const GRASS: u32 = 2;

/// The classes: a pickup (entered from any side, removable), the artifacts, a building, a Border
/// Guard, a Keymaster's Tent, a random artifact, a seer hut.
const PICKUP: u32 = 4;
const ARTIFACT: u32 = 5;
const BUILDING: u32 = 7;
const GUARD: u32 = 9;
const TENT: u32 = 10;
const RANDOM: u32 = 65;
const SEER: u32 = 83;

/// The artifacts with a prototype, ids 0 to 19 (prototypes 1 to 20).
const ARTS: u32 = 20;

/// The prototypes of [`lines`]: a pickup, the artifacts 0 to 19, a building (21), a Border Guard
/// of colour 0, Keymaster's Tents of colours 0 and 1, a random artifact, two seer huts.
const PICK: usize = 0;
const BG: usize = 22;
const TENT_0: usize = 23;
const TENT_1: usize = 24;
const QUESTED: usize = 25;
const HUT: usize = 26;

/// The generators of [`World::new`]: a pickup worth 1000, a seer hut's experience worth 2000
/// (one per hut prototype), a building worth 2500.
const SEER_GEN: usize = 1;
const BUILD_GEN: usize = 3;

/// A 1 × 1 line of `class` and `subclass` whose anchor is its entrance.
fn door(class: u32, subclass: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, subclass)
    }
}

fn lines() -> Vec<ObjectTemplate> {
    let mut lines = vec![door(PICKUP, 0)];
    lines.extend((0..ARTS).map(|a| door(ARTIFACT, a)));
    lines.extend([
        door(BUILDING, 0),
        door(GUARD, 0),
        door(TENT, 0),
        door(TENT, 1),
        door(RANDOM, 0),
        door(SEER, 0),
        door(SEER, 1),
    ]);
    lines
}

/// Three zones of 16 columns side by side on a 48 × 48 grass map (zone k's columns 16k to
/// 16k + 15), zone 0 joined to 1 and 1 to 2; the generators and the quests of the artifacts 0 to
/// 19 (and 30, without a prototype, when `phantom`).
struct World {
    o: Objects,
    gens: ObjectGenerators,
    cells: Cells,
    zones: Vec<Zone>,
    zgs: Vec<ZoneGenerator>,
    connections: Vec<KeptConnection>,
    quests: Vec<bool>,
}

impl World {
    fn new() -> Self {
        let mut set = settings();
        set[PICKUP as usize].from_above = true;
        set[PICKUP as usize].removable = true;
        let mut o = Objects::new(&lines(), &set, MapFormat::SoD, 3);
        let gens = generators(
            vec![
                plain(PICKUP as i32, 1_000, 1),
                of(GeneratorKind::SeerExperience, SEER as i32, 2_000, 1),
                plain(BUILDING as i32, 2_500, 1),
            ],
            &mut o,
        );
        let mut cells = Cells::new(48, 1);
        for y in 0..48 {
            for x in 0..48 {
                let c = cells.get_mut(x, y, 0).unwrap();
                c.mark((x / 16) as u8, true);
                c.tile = (c.tile & !0x3F) | GRASS;
            }
        }
        let mut quests = vec![false; ARTIFACT_IDS];
        quests[..ARTS as usize].fill(true);
        Self {
            o,
            gens,
            cells,
            zones: (0..3).map(zone).collect(),
            zgs: (0..3)
                .map(|k| ZoneGenerator {
                    terrain: GRASS as i32,
                    bounds: [16 * k as i32, 0, 16 * k as i32 + 16, 48],
                    ..generator(k)
                })
                .collect(),
            connections: vec![connection(0, 1, false), connection(1, 2, false)],
            quests,
        }
    }

    /// Zone `k`'s cells without bit 27: no pile's way in opens there.
    fn close(&mut self, k: i32) {
        for c in self.cells.cells_mut() {
            if c.zone_index() == k {
                c.tile_data &= !KEPT;
            }
        }
    }

    /// An object of `prototype` created and placed at (x, y).
    fn put(&mut self, prototype: usize, x: i32, y: i32) -> usize {
        self.o.created(prototype);
        self.o.add(&mut self.cells, prototype, [x, y, 0])
    }

    /// `f` on the step over this world seeded with `seed`: its result, what the step placed and
    /// the draws.
    fn run<R>(
        &mut self,
        seed: u32,
        out: Treasured,
        f: impl FnOnce(&mut Treasuring<'_, '_, '_, Log>) -> R,
    ) -> (R, Treasured, Vec<(u32, u32)>) {
        let lim = limits();
        let creatures = vec![GuardCreature::UNUSED; 145];
        let input = TreasureInput {
            zones: &self.zones,
            connections: &self.connections,
            gens: &self.zgs,
            pile: PileInput {
                choose: reads(&self.gens, &lim),
                guards: GuardInput {
                    creatures: &creatures,
                    format: MapFormat::SoD,
                    strength: 3,
                    values: &crate::guards::tests::TABLES,
                    roe_guard_walk: true,
                },
                pile_unguarded: true,
                pile_guard_shift: true,
                pile_way_in_other_zone: true,
            },
            quests: &self.quests,
        };
        let mut log = Log::default();
        let mut stream = Stream::new(seed, &mut log);
        let mut step = Treasuring {
            stream: &mut stream,
            input,
            cells: &mut self.cells,
            objects: &mut self.o,
            banned: &mut [],
            out,
        };
        let r = f(&mut step);
        let out = step.out;
        (r, out, log.draws)
    }
}

/// The sites of `draws`.
fn sites(draws: &[(u32, u32)]) -> Vec<u32> {
    draws.iter().map(|&(site, _)| site).collect()
}

/// The keys' draws from zone 0: its own, its neighbour 1's, zone 2's (two hops).
const KEYS: [u32; 3] = [KEY, NEAR, KEY];

/// A seer hut's quest artifact's hook.
const SEER_HOOK: Hook = Hook::QuestArtifact {
    hut: HUT,
    generator: SEER_GEN,
};

/// The quest artifact's treasure as its pile's commit keeps it.
fn quest_treasure(object: usize) -> Treasure {
    Treasure {
        object,
        generator: SEER_GEN,
        content: Content::Seer {
            hut: HUT,
            reward: Reward::Experience(2_000),
        },
    }
}

// covers: RMG-TRS-010, RMG-TRS-011
/// A quest artifact in zone 0: its artifact drawn among the 20 left (not blocked), the artifact
/// object retyped to it (the counts moved), the keys drawn per zone generator (zone 1 one hop
/// away), the hut alone in a pile placed in zone 2 first (key 20s before the neighbour's
/// 1000s), the artifact asked for and +0xF58 moved to the second hut prototype.
#[test]
fn a_seer_hut_goes_to_the_first_zone_by_key() {
    let mut w = World::new();
    let artifact = w.put(QUESTED, 4, 4);
    w.o.created(HUT);
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(artifact, SEER_HOOK));
    assert!(!removed);
    assert_eq!(sites(&draws), [&[QUEST][..], &KEYS, &[OFFSET]].concat());
    let quest = draws[0].1 as usize % 20;
    let placed = w.o.placed();
    assert_eq!(
        (placed[0].class, placed[0].subclass),
        (ARTIFACT, quest as u32)
    );
    assert_eq!(placed[0].prototype, 1 + quest);
    assert_eq!(placed[1].class, SEER);
    assert!(placed[1].position[0] >= 32);
    assert_eq!(
        out.seers,
        [SeerHut {
            hut: 1,
            artifact: 0,
            quest: quest as u32
        }]
    );
    assert!(w.o.quests()[quest]);
    assert_eq!(w.o.seer_prototype(), 1);
    assert!(!w.o.seers_blocked());
    let used = |p: usize| w.o.prototypes()[p].used;
    assert_eq!((used(QUESTED), used(1 + quest), used(HUT)), (0, 1, 1));
    assert_eq!(w.o.take_fault(), None);
}

// covers: RMG-TRS-010
/// Fewer than 20 artifacts left block the seer huts (+0x10B4) before the draw; none left: the hut
/// deleted, the artifact left as it is, no draw; an artifact without a prototype (the original
/// reads past its vector): a fault, the hut deleted.
#[test]
fn a_seer_hut_needs_an_artifact_left() {
    let mut w = World::new();
    for a in 1..ARTS as usize {
        w.o.seer_placed(a);
    }
    let artifact = w.put(QUESTED, 4, 4);
    w.o.created(HUT);
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(artifact, SEER_HOOK));
    assert!(!removed);
    assert_eq!(sites(&draws), [&[QUEST][..], &KEYS, &[OFFSET]].concat());
    assert_eq!(out.seers[0].quest, 0);
    assert!(w.o.seers_blocked());
    let second = w.put(QUESTED, 6, 6);
    w.o.created(HUT);
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(second, SEER_HOOK));
    assert!(!removed);
    assert_eq!((out.seers.len(), draws.len()), (0, 0));
    assert_eq!(w.o.placed()[second].class, RANDOM);
    assert_eq!(w.o.prototypes()[HUT].used, 1);
    w.quests[30] = true;
    let (removed, _, draws) = w.run(1, Treasured::default(), |s| s.hook(second, SEER_HOOK));
    assert!(!removed);
    assert_eq!(sites(&draws), [QUEST]);
    assert_eq!(w.o.take_fault(), Some(ObjectFault::Prototype));
    assert_eq!(w.o.prototypes()[HUT].used, 0);
}

// covers: RMG-TRS-009, RMG-TRS-010
/// A hut no near zone takes (zones 1 and 2 closed): the keys drawn, then the artifact removed
/// (its treasure dropped, the later object's index less 1) and, worth the hut generator's 2000
/// in zone 0, a building of 2000 to 3000 chosen at its position (its prototype and weight drawn)
/// and placed last; the hut deleted. The artifact's prototype keeps its use (removed, not
/// deleted).
#[test]
fn a_seer_hut_no_zone_takes_is_replaced() {
    let mut w = World::new();
    w.close(1);
    w.close(2);
    let artifact = w.put(QUESTED, 4, 4);
    let later = w.put(PICK, 8, 8);
    w.o.created(HUT);
    let before = Treasured {
        treasures: vec![
            quest_treasure(artifact),
            Treasure {
                object: later,
                generator: 0,
                content: Content::Plain(GeneratorKind::Plain),
            },
        ],
        ..Treasured::default()
    };
    let (removed, out, draws) = w.run(1, before, |s| s.hook(artifact, SEER_HOOK));
    assert!(removed);
    assert_eq!(sites(&draws), [&[QUEST][..], &KEYS, &[P, W]].concat());
    let placed = w.o.placed();
    assert_eq!(placed.len(), 2);
    assert_eq!((placed[0].class, placed[1].class), (PICKUP, BUILDING));
    assert_eq!(placed[1].position, [4, 4, 0]);
    let objects: Vec<(usize, usize)> = out
        .treasures
        .iter()
        .map(|t| (t.object, t.generator))
        .collect();
    assert_eq!(objects, [(0, 0), (1, BUILD_GEN)]);
    assert_eq!(w.cells.objects_at(8, 8, 0), [0]);
    assert_eq!(w.cells.objects_at(4, 4, 0), [1]);
    let quest = draws[0].1 as usize % 20;
    assert_eq!(w.o.prototypes()[1 + quest].used, 1);
    assert_eq!(w.o.prototypes()[HUT].used, 0);
    assert!(!w.o.quests()[quest]);
    assert_eq!(w.o.take_fault(), None);
}

// covers: RMG-TRS-008, RMG-TRS-010
/// A pile's two quest artifacts, in zones 0 and 2, zones 1 and 2 closed: the first's hut finds no
/// zone and its artifact is replaced (the second moved to index 0, the building placed after
/// it); the second's hook runs on its new index and its hut goes to zone 0 (two hops, before its
/// neighbour 1).
#[test]
fn a_hook_that_removes_its_object_moves_the_next_ones() {
    let mut w = World::new();
    w.close(1);
    w.close(2);
    let first = w.put(QUESTED, 4, 4);
    let second = w.put(QUESTED, 36, 4);
    w.o.created(HUT);
    w.o.created(HUT);
    let seer = |object: usize| Committed {
        object,
        item: Item::Treasure(Chosen {
            generator: SEER_GEN,
            object: NewObject {
                prototype: QUESTED,
                content: quest_treasure(object).content,
            },
            value: 2_000,
        }),
    };
    let placement = Placement {
        offset: [0, 0, 0],
        objects: vec![seer(first), seer(second)],
        hooks: vec![(first, SEER_HOOK), (second, SEER_HOOK)],
    };
    let ((), out, draws) = w.run(1, Treasured::default(), |s| s.committed(placement));
    let second_keys = [KEY, NEAR, KEY];
    assert_eq!(
        sites(&draws),
        [&[QUEST][..], &KEYS, &[P, W, QUEST], &second_keys, &[OFFSET]].concat()
    );
    let classes: Vec<u32> = w.o.placed().iter().map(|o| o.class).collect();
    assert_eq!(classes, [ARTIFACT, BUILDING, SEER]);
    assert!(w.o.placed()[2].position[0] < 16);
    let treasures: Vec<usize> = out.treasures.iter().map(|t| t.object).collect();
    assert_eq!(treasures, [0, 1]);
    assert_eq!(out.seers.len(), 1);
    assert_eq!((out.seers[0].hut, out.seers[0].artifact), (2, 0));
}

// covers: RMG-TRS-009, RMG-TRS-011
/// A Keymaster's Tent of colour 0 worth 1000 (`strict-fixed`: +0xF5C set): its Border Guard
/// created and colour 0 marked (+0xF5C moved to 1) before the fill of 1500 in its zone (a pickup
/// of 1000; the rest 500 asks 125 to 625: none), the Border Guard on a ring cell, the keys, the
/// pile placed in zone 2; its pickup and Border Guard kept.
#[test]
fn a_tents_guarded_pile_goes_to_a_near_zone() {
    let mut w = World::new();
    let tent = w.put(TENT_0, 4, 4);
    let hook = Hook::Keymaster { value: 1_000 };
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(tent, hook));
    assert!(!removed);
    assert_eq!(
        sites(&draws),
        [&[P, W, CELL][..], &KEYS, &[OFFSET]].concat()
    );
    let classes: Vec<u32> = w.o.placed().iter().map(|o| o.class).collect();
    assert_eq!(classes, [TENT, PICKUP, GUARD]);
    assert!(w.o.placed()[1..].iter().all(|o| o.position[0] >= 32));
    assert_eq!(out.border_guards, [2]);
    assert_eq!(out.treasures.len(), 1);
    assert_eq!(w.o.keymasters(), [true, false]);
    assert_eq!(w.o.keymaster(), Some(1));
    assert_eq!(w.o.prototypes()[BG].used, 1);
    assert_eq!(w.o.take_fault(), None);
}

// covers: RMG-TRS-009
/// A tent that cannot get its pile is removed and replaced by an object worth v to 1.5 v: of a
/// colour without a Border Guard (1; nothing drawn for it) by the building; worth 100 (the
/// fill's 150 finds nothing; the Border Guard deleted) by nothing; worth 1000 with zones 1 and 2
/// closed (the pile built and guarded, then released, the Border Guard among it) by a pickup.
/// Each time colour 0 is unmarked again. A tent on a cell of no zone: a fault, nothing done.
#[test]
fn a_tent_without_its_pile_is_replaced() {
    let mut w = World::new();
    let tent = w.put(TENT_1, 4, 4);
    let hook = Hook::Keymaster { value: 2_000 };
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(tent, hook));
    assert!(removed);
    assert_eq!(sites(&draws), [P, W]);
    assert_eq!(w.o.placed()[0].class, BUILDING);
    assert_eq!(out.treasures.len(), 1);
    let mut w = World::new();
    let tent = w.put(TENT_0, 4, 4);
    let hook = Hook::Keymaster { value: 100 };
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(tent, hook));
    assert!(removed);
    assert_eq!((draws.len(), out.treasures.len()), (0, 0));
    assert_eq!(w.o.placed().len(), 0);
    assert_eq!(
        (w.o.keymasters(), w.o.keymaster()),
        (&[false, false][..], Some(0))
    );
    assert_eq!(w.o.prototypes()[BG].used, 0);
    let mut w = World::new();
    w.close(1);
    w.close(2);
    let tent = w.put(TENT_0, 4, 4);
    let hook = Hook::Keymaster { value: 1_000 };
    let (removed, out, draws) = w.run(1, Treasured::default(), |s| s.hook(tent, hook));
    assert!(removed);
    assert_eq!(sites(&draws), [&[P, W, CELL][..], &KEYS, &[P, W]].concat());
    let classes: Vec<u32> = w.o.placed().iter().map(|o| o.class).collect();
    assert_eq!(classes, [PICKUP]);
    assert_eq!(w.o.placed()[0].position, [4, 4, 0]);
    assert_eq!((out.treasures.len(), out.border_guards.len()), (1, 0));
    assert_eq!(
        (w.o.keymasters(), w.o.keymaster()),
        (&[false, false][..], Some(0))
    );
    let used: Vec<i32> = [PICK, BG]
        .iter()
        .map(|&p| w.o.prototypes()[p].used)
        .collect();
    assert_eq!(used, [1, 0]);
    assert_eq!(w.o.take_fault(), None);
    let mut w = World::new();
    w.cells.get_mut(4, 4, 0).unwrap().mark(0xFF, true);
    let tent = w.put(TENT_0, 4, 4);
    let (removed, _, draws) = w.run(1, Treasured::default(), |s| s.hook(tent, hook));
    assert!(!removed);
    assert_eq!(draws, []);
    assert_eq!(w.o.take_fault(), Some(ObjectFault::Zone));
}

// covers: RMG-TRS-011
/// The hops over each zone's connections: zone 0 joined to itself and to 1, 1 to 2; zone 3
/// alone (20 000); a connection to a zone whose id has no zone generator skipped.
#[test]
fn the_hops_count_the_connections() {
    let mut w = World::new();
    w.zones.push(zone(3));
    w.zones.push(zone(9));
    w.zgs.push(generator(3));
    w.connections
        .extend([connection(0, 0, false), connection(2, 4, false)]);
    let (h, _, _) = w.run(1, Treasured::default(), |s| {
        (hops(&s.input, 0), hops(&s.input, 2))
    });
    assert_eq!(h, (vec![0, 1, 2, NO_HOPS], vec![2, 1, 0, NO_HOPS]));
}

// covers: RMG-TRS-011
/// The near zones from zone 0, zones 0 to 2 on the rows above 32: per zone generator a key drawn
/// (the neighbour's site for one hop, the other's for the rest, zone 0's and an unreachable
/// one's too); a junction (zone 3, two hops, below zones 0 and 1), a water zone (4, no cell) and
/// an unreachable zone (5, below zone 2) never taken though open: zone 2 closed, the neighbour 1
/// takes the pile; zone 1 closed too, none.
#[test]
fn the_near_zones_skip_junctions_water_and_the_unreachable() {
    let mut w = World::new();
    for y in 32..48 {
        for x in 0..48 {
            w.cells
                .get_mut(x, y, 0)
                .unwrap()
                .mark(if x < 24 { 3 } else { 5 }, true);
        }
    }
    for g in &mut w.zgs {
        g.bounds[3] = 32;
    }
    for (k, kind, terrain, bounds) in [
        (3, ZoneKind::Junction, GRASS as i32, [0, 32, 24, 48]),
        (4, ZoneKind::Treasure, 8, [24, 32, 48, 48]),
        (5, ZoneKind::Treasure, GRASS as i32, [24, 32, 48, 48]),
    ] {
        w.zones.push(Zone { kind, ..zone(k) });
        w.zgs.push(ZoneGenerator {
            terrain,
            bounds,
            ..generator(k as usize)
        });
    }
    w.connections
        .extend([connection(3, 1, false), connection(4, 1, false)]);
    w.close(2);
    let mut pile = Pile::new();
    let pickup = Chosen {
        generator: 0,
        object: NewObject {
            prototype: PICK,
            content: Content::Plain(GeneratorKind::Plain),
        },
        value: 1_000,
    };
    pile.place(&mut w.o, Item::Treasure(pickup), [8, 8, 0]);
    pile.compute_box();
    pile.trace();
    pile.mark_ring(&mut w.o);
    let keep = pile.clone();
    let (placed, _, draws) = w.run(1, Treasured::default(), |s| s.near_zone(&mut pile, 0));
    assert!(placed);
    assert_eq!(sites(&draws), [KEY, NEAR, KEY, KEY, KEY, KEY, OFFSET]);
    let [x, y, _] = w.o.placed()[0].position;
    assert_eq!((x / 16, y < 32), (1, true));
    w.close(1);
    let mut pile = keep;
    let (placed, _, draws) = w.run(1, Treasured::default(), |s| s.near_zone(&mut pile, 0));
    assert!(!placed);
    assert_eq!(draws.len(), 6);
    assert_eq!(pile.objects.len(), 1);
}
