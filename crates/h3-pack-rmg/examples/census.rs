//! E14 T7e's census of the port's generator (`h3-rmg`, port-only: no oracle): many cases, each
//! in the three map formats (RoE, AB, SoD) and both profiles (`base:faithful`,
//! `base:strict-fixed`), each map taken through the whole pipeline as `h3 rmg generate` and a
//! game take it: the tab's Random choices resolved (`resolve_random`), the map generated, written
//! (`h3_map::generated::write`), gzipped, read back, imported and a game set up on it with the
//! original packs' rules in the same profile. Every case runs under `catch_unwind`; its outcome is
//! classified (ok, settings refused, generate error, panic, write refused by the `WriteError`'s
//! `what`, read, import or setup failure).
//!
//! Beside the outcomes it measures, per written map: (1) extension content in an older format
//! (RoE holding what AB or SoD added, AB what SoD added), from the generated map directly and
//! from what the writer did with the map holding it; (2) step 6's shipyards' kept row (the cells
//! `rmg_connection_by_shipyard` 0x541E15 keeps free below the footprint) at the end, and the
//! passage ends (+0x404) that end in another zone's cell with bit 27 clear, that zone a junction
//! zone or not (step 7's reset, `rmg_junction_zone_paths` 0x5446A0); the quirk ledger's open
//! candidates (`docs/rules/quirks-rmg.md`, "Open"): T4c's free pockets (a zone's kept-free cells
//! its seed's cost flood never reaches, at step 9's joining, whose end the trace sees: step 6's
//! is seen only after its connections; and the objects later steps place there, with a rough
//! hero walk on the final map), T3b's edge-walk chords, the whole frame and the dropped points
//! (from step 2's polygons and the zone generators' points); (3) the time per map by size.
//!
//! Case `k`'s choices come from `k` alone (the same in every pair, so formats and profiles
//! compare): size, levels, the humans, each colour's town, the counts, water, monsters, the
//! draws' seed for `resolve_random` and the generator's seed.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example census -- --per 200 [--start 0]
//!     [--format roe|ab|sod] [--profile faithful|strict-fixed] [--dump 1]
//! ```
//!
//! `--dump 1` prints each case's zone generators, polygons, pockets and findings (a reproducer:
//! `--start <k> --per 1 --format <f> --profile <p> --dump 1`); `--dump 2` also the cells around
//! the first object no hero reaches (`X` its entrance, `*` reached, `E` another entrance, `#`
//! blocked, `R` rock, `~` water).
// An adapter's tool: the wall-clock time of each map (`Instant`), reported, never fed back.
#![allow(clippy::disallowed_types)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use h3_content::Ruleset;
use h3_game::{GameRuleset, GameState};
use h3_map::generated::GeneratedError;
use h3_map::writer::WriteError;
use h3_pack_rmg::{ORIGINAL_PACKS, compile, compile_with_core};
use h3_rmg::{
    Cells, Choices, Content, CrtRand, GeneratedMap, MapFormat, MapSize, Monsters, Object, Reward,
    RmgRuleset, Shape, StepState, Trace, Water, ZoneGenerator, ZoneKind, generate, resolve_random,
};

/// The formats, in the pairs' order.
const FORMATS: [(MapFormat, &str); 3] = [
    (MapFormat::RoE, "roe"),
    (MapFormat::AB, "ab"),
    (MapFormat::SoD, "sod"),
];
/// The profiles, in the pairs' order.
const PROFILES: [(&str, &str); 2] = [("base:faithful", "f"), ("base:strict-fixed", "x")];
/// (format, profile) pairs.
const PAIRS: usize = 6;
/// The sizes' names.
const SIZES: [&str; 4] = ["S", "M", "L", "XL"];

/// +0x28 bit 22: an object's entrance.
const ENTRANCE: u32 = 1 << 22;
/// +0x28 bit 25: free (not under an object's blocked cell).
const FREE: u32 = 1 << 25;
/// +0x28 bit 27: kept free.
const KEPT: u32 = 1 << 27;
/// Land types: water and rock.
const WATER: u32 = 8;
const ROCK: u32 = 9;
/// `rmg_neighbours`: E, SE, S, SW, W, NW, N, NE.
const NEIGHBOURS: [[i32; 2]; 8] = [
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
];
/// Class 17's subclasses AB added (`h3_map`'s import table `DWELLINGS`: the `ab:` entries, 59 to
/// 67 and 69 to 79; 68 is `base:unicorn_glade_2`).
const AB_DWELLINGS: [u32; 20] = [
    59, 60, 61, 62, 63, 64, 65, 66, 67, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
];
/// Spells every format names (0 to 69).
const SPELLS: i32 = 70;

/// splitmix64: case `k`'s stream.
struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn small(&mut self, n: u64) -> u8 {
        u8::try_from(self.below(n)).unwrap_or(0)
    }
}

/// Case `k`: the tab's choices in `format`, the draws' seed and the generator's seed.
fn case(k: u64, format: MapFormat) -> (Choices, u32, u32) {
    let mut r = Mix(k.wrapping_mul(0xA076_1D64_78BD_642F) ^ 0xE703_7ED1_A0B4_28DB);
    let size = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ][r.small(4) as usize];
    let two_levels = r.below(2) == 1;
    let humans: [bool; 8] = std::array::from_fn(|_| r.below(4) == 0);
    let towns: [Option<u8>; 8] = std::array::from_fn(|_| (r.below(2) == 1).then(|| r.small(9)));
    let mut count = || (r.below(2) == 1).then(|| r.small(10));
    let (players, teams, computers, computer_teams) = (count(), count(), count(), count());
    let water = [Water::None, Water::Normal, Water::Islands, Water::Random][r.small(4) as usize];
    let monsters = [
        None,
        Some(Monsters::Weak),
        Some(Monsters::Normal),
        Some(Monsters::Strong),
    ][r.small(4) as usize];
    let draws = r.next() as u32;
    let seed = (r.next() as u32) & 0x7FFF_FFFF;
    let choices = Choices {
        size,
        two_levels,
        humans,
        towns,
        players,
        teams,
        computers,
        computer_teams,
        water,
        monsters,
        format,
    };
    (choices, draws, seed)
}

/// A profile's rules: the generator's core and part, the game's rules.
struct Rules {
    core: Ruleset,
    part: RmgRuleset,
    game: GameRuleset,
}

fn rules(profile: &str) -> Result<Rules, String> {
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, profile).map_err(|e| e.to_string())?;
    let (game_core, adventure) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile)
            .map_err(|e| format!("adventure: {e:?}"))?;
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .map_err(|e| format!("battle: {e:?}"))?;
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile)
        .map_err(|e| format!("towns: {e:?}"))?;
    let game = GameRuleset::new(
        Arc::new(game_core),
        Arc::new(adventure),
        Arc::new(battle),
        Arc::new(towns),
    )
    .map_err(|e| format!("game: {e:?}"))?;
    Ok(Rules { core, part, game })
}

/// AB's `objects.txt` (the `ab` pack's table alone): its (class, subclass) pairs and pictures.
struct AbTable {
    pairs: BTreeSet<(u32, u32)>,
    pictures: BTreeSet<String>,
}

/// Replaces every run of digits by `#` (one class per kind, not per value).
fn norm(text: &str) -> String {
    let mut out = String::new();
    let mut digits = false;
    for c in text.chars() {
        if c.is_ascii_digit() {
            if !digits {
                out.push('#');
            }
            digits = true;
        } else {
            out.push(c);
            digits = false;
        }
    }
    out
}

thread_local! {
    /// The last panic's first line and place (the hook's).
    static PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Pockets of step 9's joining (T4c): per cell its pocket (0 none) and whether the zone seed's
/// flood reaches it. Step 9's end is the joining's (exact: the port's floods agree); step 6's
/// joining is seen only after its connections, which place objects and carve.
struct Pockets {
    /// The objects placed when the step ended.
    objects: usize,
    pocket: Vec<u32>,
    main: Vec<bool>,
    count: usize,
    cells: usize,
    /// Cells where this reach and the port's floods (own cost not 32000) disagree.
    mismatch: usize,
    /// Each pocket's zone generator, first cell and cells.
    starts: Vec<(usize, [i32; 3], usize)>,
}

/// The trace: step 2's unfilled cells, the objects step 6 left, step 9's pockets.
struct Probe<'a> {
    part: &'a RmgRuleset,
    unfilled: usize,
    step6: usize,
    pockets: Option<Pockets>,
}

impl Trace for Probe<'_> {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        match step {
            2 => {
                self.unfilled = state
                    .cells
                    .cells()
                    .iter()
                    .filter(|c| c.zone_byte() == 0xFF)
                    .count();
            }
            6 => self.step6 = state.objects.len(),
            9 => self.pockets = Some(pockets(self.part, &state)),
            _ => {}
        }
    }
}

fn zone_index(c: &h3_rmg::Cell) -> i32 {
    i32::from(c.zone_byte() as i8)
}

fn cell_index(cells: &Cells, x: i32, y: i32, z: i32) -> usize {
    let (w, h, _) = cells.size();
    ((z * h + y) * w + x) as usize
}

/// The first object's class settings at a cell: (not entered, from above, removable).
fn settings_at(
    part: &RmgRuleset,
    cells: &Cells,
    objects: &[Object],
    [x, y, z]: [i32; 3],
) -> Option<(bool, bool, bool)> {
    let first = cells.objects_at(x, y, z).first()?;
    let object = objects.get(*first as usize)?;
    part.generator()?
        .object_settings_of(object.class)
        .map(|s| (s.not_entered, s.from_above, s.removable))
}

/// The cells of zone generator `id`'s zone a cost flood from `start` reaches (its moves as
/// `rmg_zone_cost_flood` 0x531460 makes them: 8 steps, 5 out of an entrance not entered from
/// above, into a cell of the zone, passable, not rock, an entrance only as its settings allow),
/// those not reached before marked `mark`.
fn reach(
    part: &RmgRuleset,
    cells: &Cells,
    objects: &[Object],
    start: [i32; 3],
    id: i32,
    reached: &mut [bool],
    mut mark: impl FnMut(usize),
) {
    let z = start[2];
    let first = cell_index(cells, start[0], start[1], z);
    if reached[first] {
        return;
    }
    reached[first] = true;
    mark(first);
    let mut stack = vec![[start[0], start[1]]];
    while let Some([x, y]) = stack.pop() {
        let Some(c) = cells.get(x, y, z) else {
            continue;
        };
        let above = |at| settings_at(part, cells, objects, at).is_some_and(|s| s.1);
        let ways = if c.tile_data & ENTRANCE != 0 && !above([x, y, z]) {
            5
        } else {
            8
        };
        for (k, [dx, dy]) in NEIGHBOURS.iter().enumerate().take(ways) {
            let (u, v) = (x + dx, y + dy);
            let Some(n) = cells.get(u, v, z) else {
                continue;
            };
            if zone_index(n) != id || n.tile_data & FREE == 0 || n.land() == ROCK {
                continue;
            }
            if n.tile_data & ENTRANCE != 0 {
                let s = settings_at(part, cells, objects, [u, v, z]);
                if s.is_some_and(|s| s.0 && !s.2)
                    || (!s.is_some_and(|s| s.1) && (1..4).contains(&k))
                {
                    continue;
                }
            }
            let i = cell_index(cells, u, v, z);
            if !reached[i] {
                reached[i] = true;
                mark(i);
                stack.push([u, v]);
            }
        }
    }
}

/// The pockets a joining (`rmg_zone_paths_connect` 0x5405D0) makes on `state`: per zone generator
/// its seed's reach, then each kept-free, passable land cell of its box (row by row) that no flood
/// reached starts one (its carve finds no way: it becomes a joined region of its own).
fn pockets(part: &RmgRuleset, state: &StepState<'_>) -> Pockets {
    let cells = state.cells;
    let n = cells.cells().len();
    let mut out = Pockets {
        objects: state.objects.len(),
        pocket: vec![0; n],
        main: vec![false; n],
        count: 0,
        cells: 0,
        mismatch: 0,
        starts: Vec::new(),
    };
    let mut reached = vec![false; n];
    for (k, g) in state.zones.iter().enumerate() {
        let id = k as i32;
        let water = g.terrain == WATER as i32;
        let [x0, y0, x1, y1] = g.bounds;
        let z = g.position[2];
        let mut tried = None;
        'rows: for y in y0..y1 {
            for x in x0..x1 {
                let Some(c) = cells.get(x, y, z) else {
                    continue;
                };
                if zone_index(c) != id
                    || (c.land() == WATER && !water)
                    || !cells.objects_at(x, y, z).is_empty()
                {
                    continue;
                }
                tried = Some([x, y, z]);
                if c.tile_data & KEPT != 0 && c.tile_data & FREE != 0 && c.land() != ROCK {
                    break 'rows;
                }
            }
        }
        if let Some(seed) = tried {
            let main = &mut out.main;
            reach(part, cells, state.objects, seed, id, &mut reached, |i| {
                main[i] = true;
            });
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let Some(c) = cells.get(x, y, z) else {
                    continue;
                };
                let land = c.land();
                if zone_index(c) != id
                    || c.tile_data & KEPT == 0
                    || c.tile_data & FREE == 0
                    || land == ROCK
                    || land == WATER
                    || reached[cell_index(cells, x, y, z)]
                {
                    continue;
                }
                out.count += 1;
                let id_here = out.count as u32;
                let (pocket, mut size) = (&mut out.pocket, 0);
                reach(
                    part,
                    cells,
                    state.objects,
                    [x, y, z],
                    id,
                    &mut reached,
                    |i| {
                        pocket[i] = id_here;
                        size += 1;
                    },
                );
                out.cells += size;
                out.starts.push((k, [x, y, z], size));
            }
        }
    }
    out.mismatch = cells
        .cells()
        .iter()
        .zip(&reached)
        .filter(|(c, r)| **r != (c.movement & 0xFFFF != 32_000))
        .count();
    out
}

/// The entrance cells of a placed object (its template's entrances mask).
fn entrances(part: &RmgRuleset, o: &Object) -> Vec<[i32; 3]> {
    let shape = Shape::of(&part.object_templates()[o.template]);
    let [x, y, z] = o.position;
    (0..48)
        .filter(|k| shape.entrances >> k & 1 != 0)
        .map(|k| [x - k % 8, y - k / 8, z])
        .collect()
}

/// Classes a hero passes after a visit (guards, garrisons, gates; besides every removable class,
/// the pickups) and the teleporters.
const PASSED: [u32; 6] = [54, 9, 33, 219, 215, 212];
const TELEPORTS: [u32; 5] = [43, 44, 45, 103, 111];

/// What a hero could reach on the final map, generously: from every town's entrance, over
/// passable cells not rock (water too, as with a boat), 8 ways, an entrance only of a class
/// passed after a visit or removable (its object settings), every teleporter joined to every
/// other.
fn hero_reach(map: &GeneratedMap, part: &RmgRuleset) -> Vec<bool> {
    let cells = &map.cells;
    let placed = map.objects.placed();
    let mut reached = vec![false; cells.cells().len()];
    let mut stack: Vec<[i32; 3]> = Vec::new();
    let mut teleported = false;
    let walkable = |at: [i32; 3]| {
        cells.get(at[0], at[1], at[2]).is_some_and(|c| {
            c.tile_data & FREE != 0
                && c.land() != ROCK
                && (c.tile_data & ENTRANCE == 0
                    || cells
                        .objects_at(at[0], at[1], at[2])
                        .first()
                        .and_then(|&i| placed.get(i as usize))
                        .is_some_and(|o| {
                            PASSED.contains(&o.class)
                                || part
                                    .generator()
                                    .and_then(|g| g.object_settings_of(o.class))
                                    .is_some_and(|s| s.removable)
                        }))
        })
    };
    let around = |at: [i32; 3]| NEIGHBOURS.map(|[dx, dy]| [at[0] + dx, at[1] + dy, at[2]]);
    for o in placed.iter().filter(|o| o.class == 98) {
        for e in entrances(part, o) {
            stack.extend(around(e).into_iter().filter(|&a| walkable(a)));
        }
    }
    while let Some(at) = stack.pop() {
        let i = cell_index(cells, at[0], at[1], at[2]);
        if reached[i] {
            continue;
        }
        reached[i] = true;
        for n in around(at) {
            if walkable(n) && !reached[cell_index(cells, n[0], n[1], n[2])] {
                stack.push(n);
            }
            let teleport = cells
                .objects_at(n[0], n[1], n[2])
                .iter()
                .filter_map(|&k| placed.get(k as usize))
                .any(|o| TELEPORTS.contains(&o.class));
            if teleport
                && !teleported
                && cells
                    .get(n[0], n[1], n[2])
                    .is_some_and(|c| c.tile_data & ENTRANCE != 0)
            {
                teleported = true;
                for t in placed.iter().filter(|o| TELEPORTS.contains(&o.class)) {
                    for e in entrances(part, t) {
                        stack.extend(around(e).into_iter().filter(|&a| walkable(a)));
                    }
                }
            }
        }
    }
    reached
}

/// Step 2's and the borders' corner cases (T3b) on the polygons and the points.
#[derive(Default, Clone, Copy)]
struct PartitionCounts {
    /// A zone with one side on the map whose ends share a coordinate across the map: the walk's
    /// straight chord over its side.
    own_chord: u32,
    /// A border-to-border pair sharing a coordinate across the map that no other zone's polygon
    /// holds reversed: a chord (or a side shared with a rock point on level 1).
    chord: u32,
    /// Such a pair another zone holds reversed: a straight Voronoi side across the map.
    shared_side: u32,
    /// The whole frame for a zone alone on its level among the zone generators (meant: its cell
    /// holds the whole map, no step 2 point beside it).
    whole_frame_sole: u32,
    /// The whole frame for a zone with other zone generators on its level (the candidate).
    whole_frame_land: u32,
    whole_frame_water: u32,
    /// Two zone generators of a level at one point (the later one's point dropped).
    dropped: u32,
    /// Zone generators with no polygon.
    empty: u32,
    /// Cells of no zone after step 2 on a map with any of the above.
    unfilled: u32,
}

fn partition_scan(map: &GeneratedMap) -> PartitionCounts {
    let (w, h, _) = map.cells.size();
    let corners = [[w - 1, h - 1], [w - 1, 0], [0, 0], [0, h - 1]];
    let polygons = &map.partition.polygons;
    let border = |p: [i32; 2]| p[0] == 0 || p[0] == w - 1 || p[1] == 0 || p[1] == h - 1;
    let across = |p: [i32; 2], q: [i32; 2]| {
        p != q
            && border(p)
            && border(q)
            && ((p[0] == q[0] && p[0] > 0 && p[0] < w - 1)
                || (p[1] == q[1] && p[1] > 0 && p[1] < h - 1))
    };
    let level = |g: usize| map.zones.get(g).map_or(-1, |z| z.position[2]);
    let holds = |g: usize, p: [i32; 2], q: [i32; 2]| {
        let poly = &polygons[g];
        let n = poly.len();
        (0..n).any(|i| poly[i] == p && poly[(i + 1) % n] == q)
    };
    let mut out = PartitionCounts::default();
    for (g, poly) in polygons.iter().enumerate() {
        let n = poly.len();
        if n == 0 {
            out.empty += 1;
            continue;
        }
        if n % 4 == 0 && poly.chunks(4).all(|c| c == corners) {
            if map
                .zones
                .iter()
                .filter(|z| z.position[2] == level(g))
                .count()
                == 1
            {
                out.whole_frame_sole += 1;
            } else if map.zones.get(g).is_some_and(|z| z.terrain == WATER as i32) {
                out.whole_frame_water += 1;
            } else {
                out.whole_frame_land += 1;
            }
        }
        if n == 2 && across(poly[0], poly[1]) {
            out.own_chord += 1;
            continue;
        }
        for i in 0..n {
            let (p, q) = (poly[i], poly[(i + 1) % n]);
            if n < 2 || !across(p, q) {
                continue;
            }
            let shared =
                (0..polygons.len()).any(|o| o != g && level(o) == level(g) && holds(o, q, p));
            if shared {
                out.shared_side += 1;
            } else {
                out.chord += 1;
            }
        }
    }
    for (i, a) in map.zones.iter().enumerate() {
        if map.zones[..i].iter().any(|b| b.position == a.position) {
            out.dropped += 1;
        }
    }
    out
}

/// Measurement (2): step 6's shipyards' kept row and the passage ends.
#[derive(Default, Clone, Copy)]
struct ShipCounts {
    shipyards: u32,
    later_shipyards: u32,
    row: u32,
    lost: u32,
    lost_clear: u32,
    /// Row cells holding an object step 6 placed (the shipyard's own guard): not counted lost.
    guard_object: u32,
    lost_object: u32,
    lost_rock: u32,
    lost_all: u32,
    lost_any: u32,
    ends: u32,
    ends_other: u32,
    ends_other_clear: u32,
    ends_other_clear_junction: u32,
}

fn ships(map: &GeneratedMap, part: &RmgRuleset, step6: usize) -> ShipCounts {
    let cells = &map.cells;
    let mut out = ShipCounts::default();
    for (i, o) in map.objects.placed().iter().enumerate() {
        if o.class != 87 {
            continue;
        }
        if i >= step6 {
            out.later_shipyards += 1;
            continue;
        }
        out.shipyards += 1;
        let shape = Shape::of(&part.object_templates()[o.template]);
        let [x, y, z] = o.position;
        let (mut row, mut lost) = (0, 0);
        for u in x - shape.width + 1..=x {
            let Some(c) = cells.get(u, y + 1, z) else {
                continue;
            };
            row += 1;
            let clear = c.tile_data & KEPT == 0;
            let on = cells.objects_at(u, y + 1, z);
            let object = on.iter().any(|&o| o as usize >= step6);
            out.guard_object += u32::from(!object && !on.is_empty());
            let rock = c.land() == ROCK;
            out.lost_clear += u32::from(clear);
            out.lost_object += u32::from(object);
            out.lost_rock += u32::from(rock);
            if clear || object || rock {
                lost += 1;
            }
        }
        out.row += row;
        out.lost += lost;
        out.lost_any += u32::from(lost > 0);
        out.lost_all += u32::from(row > 0 && lost == row);
    }
    let id = |g: &ZoneGenerator| map.template.zones.get(g.zone).map_or(-1, |z| z.id);
    for (k, list) in map.connected.passages.iter().enumerate() {
        let Some(g) = map.zones.get(k) else {
            continue;
        };
        let z = g.position[2];
        for &[x, y] in list {
            out.ends += 1;
            let Some(c) = cells.get(x, y, z) else {
                continue;
            };
            let b = i32::from(c.zone_byte());
            if b == id(g) {
                continue;
            }
            out.ends_other += 1;
            if c.tile_data & KEPT != 0 {
                continue;
            }
            out.ends_other_clear += 1;
            let junction = map.zones.iter().any(|o| {
                id(o) == b
                    && o.terrain != WATER as i32
                    && map
                        .template
                        .zones
                        .get(o.zone)
                        .is_some_and(|zone| zone.kind == ZoneKind::Junction)
            });
            out.ends_other_clear_junction += u32::from(junction);
        }
    }
    out
}

/// T4c's pockets on a map (step 9's joining) and the objects of later steps whose entrances
/// lie only in one; the objects with an entrance no hero reaches on the final map.
#[derive(Default, Clone, Copy)]
struct PocketCounts {
    pockets: u32,
    cells: u32,
    /// Cells this census's reach and the port's floods disagree on (0: the pockets are exact).
    mismatch: u32,
    /// The objects in a pocket, placed in steps 7 and 8, in steps 10 to 15.
    objects: [u32; 2],
    /// Of those objects, the ones no hero reaches on the final map ([`hero_reach`]).
    unreachable: [u32; 2],
    /// Objects with an entrance (any step) no hero reaches on the final map.
    stranded: u32,
}

/// Whether a hero visits an object with entrances `list` on `reached` (an entrance reached or
/// beside a reached cell).
fn visited(cells: &Cells, reached: &[bool], list: &[[i32; 3]]) -> bool {
    let on = |e: &[i32; 3]| cells.get(e[0], e[1], e[2]).is_some();
    list.iter().filter(|e| on(e)).any(|e| {
        reached[cell_index(cells, e[0], e[1], e[2])]
            || NEIGHBOURS.iter().any(|[dx, dy]| {
                let n = [e[0] + dx, e[1] + dy, e[2]];
                on(&n) && reached[cell_index(cells, n[0], n[1], n[2])]
            })
    })
}

fn pocket_objects(
    map: &GeneratedMap,
    part: &RmgRuleset,
    probe: &Probe<'_>,
) -> (PocketCounts, [String; 2]) {
    let cells = &map.cells;
    let mut out = PocketCounts::default();
    let mut detail = [String::new(), String::new()];
    let reached = hero_reach(map, part);
    for (i, o) in map.objects.placed().iter().enumerate() {
        let list = entrances(part, o);
        if !list.is_empty() && !visited(cells, &reached, &list) {
            out.stranded += 1;
            if detail[1].is_empty() {
                detail[1] = format!("object {i} {}/{} at {:?}", o.class, o.subclass, o.position);
            }
        }
    }
    let Some(p) = &probe.pockets else {
        return (out, detail);
    };
    out.pockets = p.count as u32;
    out.cells = p.cells as u32;
    out.mismatch = p.mismatch as u32;
    if p.count == 0 {
        return (out, detail);
    }
    for (i, o) in map.objects.placed().iter().enumerate().skip(probe.step6) {
        let slot = usize::from(i >= p.objects);
        let list = entrances(part, o);
        let on = |e: &[i32; 3]| cells.get(e[0], e[1], e[2]).is_some();
        let index = |e: [i32; 3]| cell_index(cells, e[0], e[1], e[2]);
        let inside = list
            .iter()
            .filter(|e| on(e))
            .any(|&e| p.pocket[index(e)] != 0);
        let touches_main = list.iter().filter(|e| on(e)).any(|&e| {
            p.main[index(e)]
                || NEIGHBOURS.iter().any(|[dx, dy]| {
                    let n = [e[0] + dx, e[1] + dy, e[2]];
                    on(&n) && p.main[index(n)]
                })
        });
        if !inside || touches_main {
            continue;
        }
        out.objects[slot] += 1;
        let seen = visited(cells, &reached, &list);
        out.unreachable[slot] += u32::from(!seen);
        if detail[0].is_empty() || (!seen && !detail[0].ends_with("reach)")) {
            detail[0] = format!(
                "object {i} {}/{} at {:?}{}",
                o.class,
                o.subclass,
                o.position,
                if seen { "" } else { " (no hero reach)" }
            );
        }
    }
    (out, detail)
}

/// Measurement (1): the extension content `map` holds for its format, one detail each.
fn extension(
    map: &GeneratedMap,
    part: &RmgRuleset,
    ab: &AbTable,
    format: MapFormat,
) -> Vec<(&'static str, String)> {
    let roe = match format {
        MapFormat::SoD => return Vec::new(),
        MapFormat::RoE => true,
        MapFormat::AB => false,
    };
    let (creatures, artifacts, heroes): (u32, u32, i32) = if roe {
        (118, 127, 128)
    } else {
        (145, 129, 156)
    };
    let creature_past = |c: i32| u32::try_from(c).map_or(true, |c| c >= creatures);
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut note = |kind: &'static str, detail: String| {
        if !out.iter().any(|(k, _)| *k == kind) {
            out.push((kind, detail));
        }
    };
    for (i, o) in map.objects.placed().iter().enumerate() {
        let at = || format!("object {i} {}/{} at {:?}", o.class, o.subclass, o.position);
        match o.class {
            98 if roe && o.subclass == 8 => note("Conflux town (98/8)", at()),
            54 if o.subclass >= creatures => note("monster creature past the format (54/s)", at()),
            5 if o.subclass >= artifacts => note("artifact object past the format (5/s)", at()),
            17 if roe && AB_DWELLINGS.contains(&o.subclass) => note("AB dwelling (17/59-79)", at()),
            162..=164 if roe => note("random monster 5-7 (162-164)", at()),
            43..=45 if o.subclass >= 3 => note("monolith channel past 2 (43-45)", at()),
            c if c >= (if roe { 165 } else { 222 }) => note("class past the format", at()),
            _ => {}
        }
        let t = &part.object_templates()[o.template];
        if !ab.pairs.contains(&(t.class, t.subclass)) {
            note("SoD's class/subclass (not in AB's objects.txt)", at());
        } else if !ab.pictures.contains(&t.picture) {
            note(
                "SoD's picture (not in AB's objects.txt)",
                format!("{} {}", at(), t.picture),
            );
        }
    }
    for t in &map.treasured.treasures {
        let at = || format!("object {} {:?}", t.object, t.content);
        match &t.content {
            Content::Prison { hero, .. } if *hero >= heroes => {
                note("prison hero past the format", at())
            }
            Content::Pandora(Reward::Creature { creature, .. }) if creature_past(*creature) => {
                note("Pandora creature past the format", at());
            }
            Content::Pandora(Reward::Spells(spells)) if spells.iter().any(|&s| s >= SPELLS) => {
                note("Pandora spell past 69", at());
            }
            Content::Scroll { spell } if *spell >= SPELLS => note("scroll spell past 69", at()),
            Content::Seer {
                reward: Reward::Creature { creature, .. },
                ..
            } if creature_past(*creature) => note("seer reward creature past the format", at()),
            _ => {}
        }
    }
    for s in &map.treasured.seers {
        if s.quest >= artifacts {
            note(
                "seer quest artifact past the format",
                format!("hut {} quest {}", s.hut, s.quest),
            );
        }
    }
    if roe {
        let colours = &map.colours;
        for c in 0..8 {
            if colours.towns[c] & 0x100 != 0 && (colours.human[c] || colours.computer[c]) {
                note(
                    "Conflux in a player's allowed towns (header)",
                    format!("colour {c} towns {:#x}", colours.towns[c]),
                );
            }
        }
    }
    out
}

/// Everything a case gives.
#[derive(Default)]
struct Report {
    outcome: String,
    value: Option<u64>,
    size: Option<usize>,
    generate_ms: f64,
    total_ms: f64,
    extension: Vec<(&'static str, String)>,
    /// The writer's verdict on a generated map: written, or refused (its `what`).
    written: Option<Result<(), String>>,
    partition: PartitionCounts,
    partition_detail: String,
    ships: ShipCounts,
    ships_detail: [String; 2],
    pockets: PocketCounts,
    /// The first object in a pocket, the first object no hero reaches.
    pockets_detail: [String; 2],
}

fn run(rules: &Rules, ab: &AbTable, k: u64, format: MapFormat, dump: u8) -> Report {
    let mut report = Report::default();
    let (choices, draws, seed) = case(k, format);
    let settings = match resolve_random(&choices, &mut CrtRand::new(draws)) {
        Ok(s) => s,
        Err(e) => {
            report.outcome = format!("settings refused: {}", norm(&format!("{e:?}")));
            return report;
        }
    };
    report.size = Some(settings.size as usize);
    let start = Instant::now();
    let mut probe = Probe {
        part: &rules.part,
        unfilled: 0,
        step6: 0,
        pockets: None,
    };
    let generated = generate(&rules.core, &rules.part, &settings, seed, &mut probe);
    report.generate_ms = start.elapsed().as_secs_f64() * 1e3;
    let map = match generated {
        Ok(map) => map,
        Err(e) => {
            report.outcome = format!("generate: {}", norm(&format!("{e:?}")));
            report.total_ms = report.generate_ms;
            return report;
        }
    };
    report.partition = partition_scan(&map);
    let p = report.partition;
    let flagged = p.own_chord + p.chord + p.whole_frame_sole + p.whole_frame_land;
    if flagged + p.whole_frame_water + p.dropped + p.empty > 0 {
        report.partition.unfilled = probe.unfilled as u32;
        report.partition_detail = format!(
            "own-chord {} chord {} frame sole {} land {} water {} dropped {} empty {} unfilled {}",
            p.own_chord,
            p.chord,
            p.whole_frame_sole,
            p.whole_frame_land,
            p.whole_frame_water,
            p.dropped,
            p.empty,
            probe.unfilled
        );
    }
    report.ships = ships(&map, &rules.part, probe.step6);
    if report.ships.lost_all > 0 {
        report.ships_detail[0] = format!(
            "{} of {} shipyards",
            report.ships.lost_all, report.ships.shipyards
        );
    }
    if report.ships.ends_other_clear > 0 {
        report.ships_detail[1] = format!(
            "{} ends ({} junction)",
            report.ships.ends_other_clear, report.ships.ends_other_clear_junction
        );
    }
    let (pockets, detail) = pocket_objects(&map, &rules.part, &probe);
    report.pockets = pockets;
    report.pockets_detail = detail;
    report.extension = extension(&map, &rules.part, ab, format);
    if dump > 0 {
        print_case(&map, &probe, &report, k, dump);
    }
    let bytes = match h3_map::generated::write(&map, &rules.core, &rules.part) {
        Ok(bytes) => {
            report.written = Some(Ok(()));
            bytes
        }
        Err(GeneratedError::Write(WriteError::OutOfRange { what, value })) => {
            report.written = Some(Err(what.to_owned()));
            report.outcome = format!("write refused: {what}");
            report.value = Some(value);
            report.total_ms = start.elapsed().as_secs_f64() * 1e3;
            return report;
        }
        Err(e) => {
            report.written = Some(Err(norm(&e.to_string())));
            report.outcome = format!("write: {}", norm(&e.to_string()));
            report.total_ms = start.elapsed().as_secs_f64() * 1e3;
            return report;
        }
    };
    let file = h3_map::writer::gzip(&bytes);
    let outcome = (|| {
        let raw = h3_map::read(&file, &h3_map::Limits::default())
            .map_err(|e| format!("read: {}", norm(&e.to_string())))?;
        let setup = h3_map::import(&raw, &rules.game)
            .map_err(|e| format!("import: {}", norm(&e.to_string())))?;
        GameState::new(&rules.game, &setup, u64::from(seed))
            .map_err(|e| format!("setup: {}", norm(&e.to_string())))?;
        Ok::<(), String>(())
    })();
    report.outcome = outcome.err().unwrap_or_else(|| "ok".to_owned());
    report.total_ms = start.elapsed().as_secs_f64() * 1e3;
    report
}

/// `--dump`: a case's zone generators, polygons, pockets and findings.
fn print_case(map: &GeneratedMap, probe: &Probe<'_>, report: &Report, k: u64, dump: u8) {
    let s = &map.settings;
    println!(
        "case {k}: {:?} levels {} water {:?} players {} computers {} seed {} template {:?}; \
         unfilled after step 2: {}",
        s.size,
        1 + u8::from(s.two_levels),
        s.water,
        s.players,
        s.computers,
        map.seed,
        map.template_name,
        probe.unfilled
    );
    for (g, z) in map.zones.iter().enumerate() {
        let zone = &map.template.zones[z.zone];
        let poly = &map.partition.polygons[g];
        let shown: Vec<String> = poly.iter().take(8).map(|p| format!("{p:?}")).collect();
        println!(
            "  g{g} id {} {:?} terrain {} at {:?} size {} box {:?} polygon {}: {}",
            zone.id,
            zone.kind,
            z.terrain,
            z.position,
            z.size,
            z.bounds,
            poly.len(),
            shown.join(" ")
        );
    }
    if let Some(p) = &probe.pockets {
        for (g, at, n) in &p.starts {
            println!("  step 9 pocket: g{g} from {at:?}, {n} cells");
        }
    }
    for (kind, detail) in &report.extension {
        println!("  extension: {kind} [{detail}]");
    }
    if dump > 1 {
        let reached = hero_reach(map, probe.part);
        let cells = &map.cells;
        for (i, o) in map.objects.placed().iter().enumerate() {
            let list = entrances(probe.part, o);
            if list.is_empty() || visited(cells, &reached, &list) {
                continue;
            }
            println!(
                "  stranded object {i} {}/{} at {:?}",
                o.class, o.subclass, o.position
            );
            let [x, y, z] = list[0];
            for v in y - 4..=y + 4 {
                let row: String = (x - 6..=x + 6)
                    .map(|u| match cells.get(u, v, z) {
                        None => ' ',
                        Some(_) if [u, v] == [x, y] => 'X',
                        Some(_) if reached[cell_index(cells, u, v, z)] => '*',
                        Some(c) if c.land() == ROCK => 'R',
                        Some(c) if c.tile_data & FREE == 0 => '#',
                        Some(c) if c.tile_data & ENTRANCE != 0 => 'E',
                        Some(c) if c.land() == WATER => '~',
                        Some(_) => '.',
                    })
                    .collect();
                println!("    {row}");
            }
            break;
        }
    }
    for d in report
        .ships_detail
        .iter()
        .chain(&report.pockets_detail)
        .chain([&report.partition_detail])
    {
        if !d.is_empty() {
            println!("  {d}");
        }
    }
}

/// A tally of one kind: per pair, the first case.
#[derive(Default)]
struct Tally {
    counts: [u32; PAIRS],
    first: Option<(u64, usize, String)>,
    values: Option<(u64, u64)>,
}

impl Tally {
    fn add(&mut self, pair: usize, k: u64, detail: &str) {
        self.counts[pair] += 1;
        if self.first.is_none() {
            self.first = Some((k, pair, detail.to_owned()));
        }
    }
}

/// Measurement (1)'s tally of a kind: per pair the maps holding it, written, refused.
#[derive(Default)]
struct KindTally {
    maps: [u32; PAIRS],
    written: [u32; PAIRS],
    refused: BTreeMap<String, u32>,
    first: Option<(u64, usize, String)>,
}

/// A printed row: its name and its count of a pair's tally.
type Row<T> = (&'static str, fn(&T) -> u32);

fn pair_name(pair: usize) -> String {
    format!("{}/{}", FORMATS[pair / 2].1, PROFILES[pair % 2].1)
}

fn counts(c: &[u32; PAIRS]) -> String {
    c.iter().map(|n| format!("{n:>6}")).collect()
}

fn first(f: &Option<(u64, usize, String)>) -> String {
    f.as_ref().map_or_else(String::new, |(k, p, d)| {
        if d.is_empty() {
            format!("k={k} {}", pair_name(*p))
        } else {
            format!("k={k} {} [{d}]", pair_name(*p))
        }
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut per = 10u64;
    let mut start = 0u64;
    let mut format_filter: Option<String> = None;
    let mut profile_filter: Option<String> = None;
    let mut dump = 0u8;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let value = it.next().cloned().unwrap_or_default();
        match a.as_str() {
            "--per" => per = value.parse().unwrap_or(per),
            "--start" => start = value.parse().unwrap_or(start),
            "--format" => format_filter = Some(value),
            "--profile" => profile_filter = Some(value),
            "--dump" => dump = value.parse().unwrap_or(1),
            other => {
                eprintln!("unknown argument {other}");
                return ExitCode::FAILURE;
            }
        }
    }
    panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let line = message.lines().next().unwrap_or("").to_owned();
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        PANIC.with(|p| *p.borrow_mut() = Some(format!("{line} @ {place}")));
    }));
    let ab = match compile(&ORIGINAL_PACKS[..2], "base:faithful") {
        Ok(part) => AbTable {
            pairs: part
                .object_templates()
                .iter()
                .map(|t| (t.class, t.subclass))
                .collect(),
            pictures: part
                .object_templates()
                .iter()
                .map(|t| t.picture.clone())
                .collect(),
        },
        Err(e) => {
            eprintln!("AB's table: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut profiles = Vec::new();
    for (key, _) in PROFILES {
        match rules(key) {
            Ok(r) => profiles.push(r),
            Err(e) => {
                eprintln!("{key}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    // What SoD's table adds to AB's, and how much of it the formats' class filters let through
    // (`Objects::new`: RoE below 165, AB below 222; monoliths 43 to 45 below subclass 3).
    let sod_lines = profiles[0].part.object_templates();
    let added: Vec<_> = sod_lines
        .iter()
        .filter(|t| !ab.pairs.contains(&(t.class, t.subclass)) || !ab.pictures.contains(&t.picture))
        .collect();
    let passes = |t: &&h3_rmg::ObjectTemplate, below: u32| {
        t.class < below && !((43..=45).contains(&t.class) && t.subclass >= 3)
    };
    let mut outcomes: BTreeMap<String, Tally> = BTreeMap::new();
    let mut kinds: BTreeMap<&'static str, KindTally> = BTreeMap::new();
    let mut part_tally = [PartitionCounts::default(); PAIRS];
    let mut part_first: BTreeMap<&'static str, (u64, usize, String)> = BTreeMap::new();
    let mut ship_tally = [ShipCounts::default(); PAIRS];
    let mut ship_first: [Option<(u64, usize, String)>; 2] = [None, None];
    let mut pocket_tally = [PocketCounts::default(); PAIRS];
    let mut pocket_maps = [0u32; PAIRS];
    let mut pocket_first: [Option<(u64, usize, String)>; 3] = [None, None, None];
    let mut generated = [0u32; PAIRS];
    // Per size: maps generated, generation ms (sum, max), whole case ms (sum).
    let mut times = [(0u32, 0f64, 0f64, 0f64); 4];
    let wall = Instant::now();
    for k in start..start + per {
        for pair in 0..PAIRS {
            let (format, fname) = FORMATS[pair / 2];
            let (profile, pname) = PROFILES[pair % 2];
            if format_filter.as_deref().is_some_and(|f| f != fname)
                || profile_filter
                    .as_deref()
                    .is_some_and(|f| !profile.ends_with(f) && f != pname)
            {
                continue;
            }
            let rules = &profiles[pair % 2];
            let report = panic::catch_unwind(AssertUnwindSafe(|| run(rules, &ab, k, format, dump)))
                .unwrap_or_else(|_| Report {
                    outcome: format!(
                        "panic: {}",
                        norm(&PANIC.with(|p| p.borrow_mut().take()).unwrap_or_default())
                    ),
                    ..Report::default()
                });
            let tally = outcomes.entry(report.outcome.clone()).or_default();
            tally.add(pair, k, "");
            if let Some(v) = report.value {
                let (lo, hi) = tally.values.get_or_insert((v, v));
                *lo = (*lo).min(v);
                *hi = (*hi).max(v);
            }
            if let Some(size) = report.size
                && report.generate_ms > 0.0
                && (report.written.is_some() || report.outcome.starts_with("generate"))
            {
                let t = &mut times[size];
                t.0 += 1;
                t.1 += report.generate_ms;
                t.2 = t.2.max(report.generate_ms);
                t.3 += report.total_ms;
            }
            if report.written.is_none() {
                continue;
            }
            generated[pair] += 1;
            for (kind, detail) in &report.extension {
                let t = kinds.entry(kind).or_default();
                t.maps[pair] += 1;
                match &report.written {
                    Some(Ok(())) => t.written[pair] += 1,
                    Some(Err(what)) => *t.refused.entry(what.clone()).or_default() += 1,
                    None => {}
                }
                if t.first.is_none() {
                    t.first = Some((k, pair, detail.clone()));
                }
            }
            let p = report.partition;
            let tp = &mut part_tally[pair];
            for (name, n, total) in [
                ("own-chord", p.own_chord, &mut tp.own_chord),
                ("chord", p.chord, &mut tp.chord),
                ("shared-side", p.shared_side, &mut tp.shared_side),
                ("frame-sole", p.whole_frame_sole, &mut tp.whole_frame_sole),
                ("frame-land", p.whole_frame_land, &mut tp.whole_frame_land),
                (
                    "frame-water",
                    p.whole_frame_water,
                    &mut tp.whole_frame_water,
                ),
                ("dropped", p.dropped, &mut tp.dropped),
                ("empty", p.empty, &mut tp.empty),
            ] {
                *total += n;
                if n > 0 {
                    part_first
                        .entry(name)
                        .or_insert_with(|| (k, pair, report.partition_detail.clone()));
                }
            }
            let s = report.ships;
            let ts = &mut ship_tally[pair];
            ts.shipyards += s.shipyards;
            ts.later_shipyards += s.later_shipyards;
            ts.row += s.row;
            ts.lost += s.lost;
            ts.lost_clear += s.lost_clear;
            ts.guard_object += s.guard_object;
            ts.lost_object += s.lost_object;
            ts.lost_rock += s.lost_rock;
            ts.lost_all += s.lost_all;
            ts.lost_any += s.lost_any;
            ts.ends += s.ends;
            ts.ends_other += s.ends_other;
            ts.ends_other_clear += s.ends_other_clear;
            ts.ends_other_clear_junction += s.ends_other_clear_junction;
            for (slot, detail) in ship_first.iter_mut().zip(&report.ships_detail) {
                if slot.is_none() && !detail.is_empty() {
                    *slot = Some((k, pair, detail.clone()));
                }
            }
            let q = report.pockets;
            let tq = &mut pocket_tally[pair];
            tq.pockets += q.pockets;
            tq.cells += q.cells;
            tq.mismatch += q.mismatch;
            tq.stranded += q.stranded;
            pocket_maps[pair] += u32::from(q.pockets > 0);
            for slot in 0..2 {
                tq.objects[slot] += q.objects[slot];
                tq.unreachable[slot] += q.unreachable[slot];
            }
            if q.pockets > 0 && pocket_first[0].is_none() {
                let detail = format!("{} pockets, {} cells", q.pockets, q.cells);
                pocket_first[0] = Some((k, pair, detail));
            }
            // An object no hero reaches first.
            let [object, stranded] = &report.pockets_detail;
            let rank = |d: &str| u8::from(!d.is_empty()) + u8::from(d.ends_with("reach)"));
            if rank(object) > pocket_first[1].as_ref().map_or(0, |(_, _, d)| rank(d)) {
                pocket_first[1] = Some((k, pair, object.clone()));
            }
            if !stranded.is_empty() && pocket_first[2].is_none() {
                pocket_first[2] = Some((k, pair, stranded.clone()));
            }
        }
        if (k + 1 - start).is_multiple_of(25) {
            eprintln!(
                "census: {} of {per} cases, {:.0} s",
                k + 1 - start,
                wall.elapsed().as_secs_f64()
            );
        }
    }
    let header: String = (0..PAIRS).map(|p| format!("{:>6}", pair_name(p))).collect();
    println!(
        "census: cases {start}..{} ({per} per pair), {:.0} s; columns {header}",
        start + per,
        wall.elapsed().as_secs_f64()
    );
    println!(
        "SoD's objects.txt lines not in AB's (class/subclass or picture): {} of {}; past the RoE \
         filter {}, the AB filter {}",
        added.len(),
        sod_lines.len(),
        added.iter().filter(|t| passes(t, 165)).count(),
        added.iter().filter(|t| passes(t, 222)).count()
    );
    println!("\n# outcomes: {header}  kind; first case");
    for (kind, t) in &outcomes {
        let values = t
            .values
            .map_or_else(String::new, |(lo, hi)| format!(" (values {lo}..={hi})"));
        println!("{}  {kind}{values}; {}", counts(&t.counts), first(&t.first));
    }
    println!("{}  maps generated", counts(&generated));
    println!("\n# (1) extension content in an older format: maps holding it; written / refused");
    for (kind, t) in &kinds {
        let refused: Vec<String> = t
            .refused
            .iter()
            .map(|(w, n)| format!("{n}x `{w}`"))
            .collect();
        println!(
            "{}  {kind}: written {}, refused [{}]; {}",
            counts(&t.maps),
            t.written.iter().sum::<u32>(),
            refused.join(", "),
            first(&t.first)
        );
    }
    println!("\n# (2) shipyards' kept row (step 6's shipyards, at the end)");
    let ship_rows: [Row<ShipCounts>; 14] = [
        ("shipyards (step 6)", |s| s.shipyards),
        ("shipyards placed later", |s| s.later_shipyards),
        ("row cells", |s| s.row),
        (
            "row cells holding a step-6 object (its guard; not lost)",
            |s| s.guard_object,
        ),
        ("row cells not free", |s| s.lost),
        ("  bit 27 clear", |s| s.lost_clear),
        ("  holding an object placed after step 6", |s| s.lost_object),
        ("  rock", |s| s.lost_rock),
        ("shipyards losing any", |s| s.lost_any),
        ("shipyards losing all", |s| s.lost_all),
        ("passage ends", |s| s.ends),
        ("  in another zone's cell", |s| s.ends_other),
        ("  ... with bit 27 clear", |s| s.ends_other_clear),
        ("  ... of a junction zone", |s| s.ends_other_clear_junction),
    ];
    for (name, f) in ship_rows {
        let c: [u32; PAIRS] = std::array::from_fn(|p| f(&ship_tally[p]));
        println!("{}  {name}", counts(&c));
    }
    println!("first losing all: {}", first(&ship_first[0]));
    println!("first end cleared: {}", first(&ship_first[1]));
    println!("\n# T4c: free pockets (step 9's joining: its own regions) and objects in them");
    let rows: [(&str, [u32; PAIRS]); 8] = [
        (
            "cells this reach and the port's floods disagree on",
            std::array::from_fn(|p| pocket_tally[p].mismatch),
        ),
        ("maps with pockets", pocket_maps),
        ("pockets", std::array::from_fn(|p| pocket_tally[p].pockets)),
        (
            "pocket cells",
            std::array::from_fn(|p| pocket_tally[p].cells),
        ),
        (
            "objects of steps 7-8 in them",
            std::array::from_fn(|p| pocket_tally[p].objects[0]),
        ),
        (
            "objects of steps 10-15 in them",
            std::array::from_fn(|p| pocket_tally[p].objects[1]),
        ),
        (
            "  of those no hero reaches",
            std::array::from_fn(|p| {
                pocket_tally[p].unreachable[0] + pocket_tally[p].unreachable[1]
            }),
        ),
        (
            "objects (any) no hero reaches on the final map (rough walk)",
            std::array::from_fn(|p| pocket_tally[p].stranded),
        ),
    ];
    for (name, c) in rows {
        println!("{}  {name}", counts(&c));
    }
    println!("first pocket: {}", first(&pocket_first[0]));
    println!("first object in a pocket: {}", first(&pocket_first[1]));
    println!("first object no hero reaches: {}", first(&pocket_first[2]));
    println!("\n# T3b: step 2's borders and points");
    let part_rows: [Row<PartitionCounts>; 8] = [
        ("own-chord (one side on the map, axis-aligned)", |p| {
            p.own_chord
        }),
        ("chord (across, not another zone's side)", |p| p.chord),
        ("shared-side (a straight side across)", |p| p.shared_side),
        ("frame-sole (alone on its level: the whole map)", |p| {
            p.whole_frame_sole
        }),
        ("frame-land (no side on the map, not alone)", |p| {
            p.whole_frame_land
        }),
        ("frame-water (no side on the map)", |p| p.whole_frame_water),
        ("dropped (two zone points at one place)", |p| p.dropped),
        ("empty (a zone without a polygon)", |p| p.empty),
    ];
    for (name, f) in part_rows {
        let c: [u32; PAIRS] = std::array::from_fn(|p| f(&part_tally[p]));
        let key = name.split(' ').next().unwrap_or("");
        let f = part_first.get(key).map(|(k, p, d)| (*k, *p, d.clone()));
        println!("{}  {name}; {}", counts(&c), first(&f));
    }
    println!("\n# (3) time per map by size (release; generate / whole case, ms)");
    for (size, (n, generate, max, total)) in SIZES.iter().zip(times) {
        if n == 0 {
            continue;
        }
        println!(
            "{size:<3} {n:>5} maps  generate mean {:>8.1} max {:>8.1}  whole mean {:>8.1}",
            generate / f64::from(n),
            max,
            total / f64::from(n)
        );
    }
    ExitCode::SUCCESS
}
