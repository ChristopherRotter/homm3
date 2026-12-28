//! Step 2's parts on small maps (RMG-ZON-010 to -013): the clip, the two line drawers, the
//! fits test's units (RMG-QUIRK-14), the memory model's choice (RMG-QUIRK-1), the whole frame, the
//! edge walk's shortcut (RMG-QUIRK-33) and the faults. The corpus's step 2 against the phase oracle
//! is `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::part::GeneratorTables;

#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
    memory: Option<ZoneMemory>,
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: crate::generate::StepState<'_>) {}

    fn zone_memory(&mut self, _kind: MemoryZone, _index: usize) -> Option<ZoneMemory> {
        self.memory
    }
}

fn tables() -> GeneratorTables {
    GeneratorTables {
        heroes_roe: vec![],
        heroes_expansions: vec![],
        heroes_campaign: vec![],
        map_limits: vec![],
        zone_limits: vec![],
        layout_cos: vec![10_000; 32],
        layout_sin: vec![0; 32],
        terrain_towns: vec![],
        native_terrains: vec![],
        picture_sets: Vec::new(),
        rock_pictures: Vec::new(),
        object_settings: Vec::new(),
        guards: crate::guards::tests::TABLES,
        objects: crate::part::ObjectGeneratorTables::default(),
        texts: crate::part::WriterTexts::default(),
    }
}

/// What a level works on.
struct World {
    zones: Vec<Zone>,
    connections: Vec<KeptConnection>,
    gens: Vec<ZoneGenerator>,
    cells: Cells,
    out: Partition,
}

impl World {
    fn new(side: i32) -> Self {
        Self {
            zones: Vec::new(),
            connections: Vec::new(),
            gens: Vec::new(),
            cells: Cells::new(side, 1),
            out: Partition::default(),
        }
    }

    /// A zone of template base `base` and scaled size `size` at `p` on level 0.
    fn zone(&mut self, base: i32, size: i32, p: [i32; 2]) -> usize {
        let id = self.zones.len();
        self.zones.push(water_zone(id, base, ZoneMemory::ZEROED));
        self.gens.push(ZoneGenerator {
            zone: id,
            town_type: -1,
            town_type_2: -1,
            terrain: 0,
            position: [p[0], p[1], 0],
            size,
            bounds: ZoneGenerator::NO_BOUNDS,
            town: None,
        });
        self.out.polygons.push(Vec::new());
        id
    }
}

macro_rules! level {
    ($world:ident, $stream:ident, $input:ident) => {
        Level {
            stream: &mut $stream,
            input: &$input,
            zones: &mut $world.zones,
            connections: &mut $world.connections,
            gens: &mut $world.gens,
            cells: &mut $world.cells,
            out: &mut $world.out,
            z: 0,
            tri: Triangulation::new(),
            regions: None,
            fault: None,
        }
    };
}

fn input(tables: &GeneratorTables, water: Water, flags: bool) -> PartitionInput<'_> {
    PartitionInput {
        levels: 1,
        water,
        tables,
        memory_model: flags,
        partition_units: flags,
        fill_start_on_border: flags,
        edge_walk_chord: flags,
        connects_water: true,
    }
}

fn marked(c: &Cells, x: i32, y: i32) -> (u8, bool) {
    let cell = c.get(x, y, 0).expect("on the map");
    (cell.zone_byte(), cell.is_land())
}

// covers: RMG-ZON-012
#[test]
fn the_clip_moves_onto_the_maps_lines_in_order() {
    // Inside: the point itself.
    assert_eq!(clip([3, 3], [50, 50], 10, 10), [3, 3]);
    // Left, onto x = 0.
    assert_eq!(clip([-5, 5], [5, 5], 10, 10), [0, 5]);
    // Top, then right (x1 − 1): two moves.
    assert_eq!(clip([15, -5], [5, 5], 10, 10), [9, 1]);
    // Bottom (y1 − 1).
    assert_eq!(clip([4, 14], [4, 0], 10, 10), [4, 9]);
    // The left move leaves y's range from inside it: a miss gives the point itself.
    assert_eq!(clip([-5, 5], [5, 30], 10, 10), [-5, 5]);
    // A top move leaving x's range: a miss too.
    assert_eq!(clip([5, -5], [30, 5], 10, 10), [5, -5]);
    // A divisor 0 skips the move: the result stays outside.
    assert_eq!(clip([-5, 5], [-5, 8], 10, 10), [-5, 5]);
    // The line, not the segment: q is never tested.
    assert_eq!(clip([-5, 5], [-4, 5], 10, 10), [0, 5]);
}

// covers: RMG-ZON-012
#[test]
fn straight_lines_are_bresenhams_from_the_lower_x() {
    let t = tables();
    let i = input(&t, Water::Normal, true);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let mut w = World::new(10);
    let mut level = level!(w, stream, i);
    // From (1, 4), the end of lower x, to (5, 2): x-major, the far end the index only.
    level.line([5, 2], [1, 4], 7);
    for p in [[1, 4], [2, 3], [3, 3], [4, 2]] {
        assert_eq!(marked(level.cells, p[0], p[1]), (7, true), "{p:?}");
    }
    assert_eq!(marked(level.cells, 5, 2), (7, false));
    assert_eq!(marked(level.cells, 2, 4), (0xFF, false));
    // y-major, straight down; a point line marks its end only.
    level.line([7, 0], [7, 3], 3);
    assert_eq!(
        [0, 1, 2, 3].map(|y| marked(level.cells, 7, y)),
        [(3, true), (3, true), (3, true), (3, false)]
    );
    level.line([8, 8], [8, 8], 4);
    assert_eq!(marked(level.cells, 8, 8), (4, false));
    assert_eq!(level.fault, None);
    // Off the map the original's index is unchecked: a fault, the cells on the map drawn.
    level.line([-1, 5], [3, 5], 1);
    assert_eq!(level.fault, Some(PartitionFault::Outside));
    assert_eq!(marked(level.cells, 0, 5), (1, true));
}

// covers: RMG-ZON-012
#[test]
fn jagged_lines_split_with_the_borders_draw_and_clamp_their_cells() {
    let t = tables();
    let i = input(&t, Water::Islands, true);
    let mut log = Log::default();
    let mut stream = Stream::new(7, &mut log);
    let mut w = World::new(10);
    let mut level = level!(w, stream, i);
    // From off the map: its first cell clamped to (0, 5); on the islands' level 0 no land bit.
    level.jagged([-3, 5], [9, 5], 2, 4);
    assert_eq!(marked(level.cells, 0, 5), (2, false));
    assert_eq!(level.fault, None);
    // A limit of 0 is `rand() % 0` (RMG-QUIRK-3): a fault; the first one stays.
    level.jagged([0, 0], [9, 9], 2, 0);
    level.fail(PartitionFault::Outside);
    assert_eq!(level.fault, Some(PartitionFault::Limit));
    drop(level);
    assert!(log.draws.iter().all(|&(s, _)| s == SITE_BORDER_JITTER));
    assert!(!log.draws.is_empty());
}

// covers: RMG-ZON-010
#[test]
fn the_fit_compares_template_units_by_the_flag() {
    let t = tables();
    for (units, fits) in [(true, true), (false, false)] {
        let i = input(&t, Water::Normal, units);
        let mut log = Log::default();
        let mut stream = Stream::new(1, &mut log);
        let mut w = World::new(72);
        // Base 10 in template units, 40 on the map; the temporary zone of 5 at 20 cells.
        w.zone(10, 40, [10, 10]);
        let level = level!(w, stream, i);
        // 10 × 20 against 8 × (10 + 5) = 120 (RMG-QUIRK-14), or 8 × (40 + 5) = 360.
        assert_eq!(level.fits([30, 10], 5), fits);
    }
}

// covers: RMG-ZON-010, RMG-ZON-011
#[test]
fn the_unwritten_bytes_follow_the_flag_and_the_trace() {
    let t = tables();
    let measured = ZoneMemory {
        town_types: 0x080,
        ..ZoneMemory::ZEROED
    };
    for (flag, given, kind, expected) in [
        (false, Some(measured), MemoryZone::Water, ZoneMemory::ZEROED),
        (true, Some(measured), MemoryZone::Water, measured),
        (true, None, MemoryZone::Water, ZoneMemory::WATER),
        (true, None, MemoryZone::Temporary, ZoneMemory::TEMPORARY),
    ] {
        let i = input(&t, Water::Normal, flag);
        let mut log = Log {
            memory: given,
            ..Log::default()
        };
        let mut stream = Stream::new(1, &mut log);
        let mut w = World::new(36);
        let mut level = level!(w, stream, i);
        assert_eq!(level.memory(kind, 0), expected);
    }
}

// covers: RMG-ZON-012
#[test]
fn a_cell_with_no_side_on_the_map_draws_the_whole_frame() {
    let t = tables();
    let i = input(&t, Water::Normal, true);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    // A map of one cell: every side's two clips are that cell.
    let mut w = World::new(1);
    let g = w.zone(5, 5, [0, 0]);
    let mut level = level!(w, stream, i);
    let v = |x, y, data| Vertex { x, y, data };
    assert!(level.tri.insert(v(0, 0, Some(g))));
    level.tri.finish();
    let r = level.tri.find([0, 0]);
    level.borders(r, g, true);
    assert_eq!(level.out.polygons[g], [[0, 0]; 4]);
    assert_eq!(marked(level.cells, 0, 0), (0, false));
    drop(level);
    assert!(log.draws.is_empty());
}

// covers: RMG-ZON-013
#[test]
fn a_fills_start_clipped_off_the_map_is_a_fault() {
    let t = tables();
    let i = input(&t, Water::Normal, true);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let mut w = World::new(10);
    let g = w.zone(5, 5, [100_000, 5]);
    let o = w.zone(5, 5, [5, 5]);
    let mut level = level!(w, stream, i);
    assert!(level.tri.insert(Vertex {
        x: 5,
        y: 5,
        data: Some(o)
    }));
    // The ring around (5, 5) holds no vertex inside [1, 8]: no start, no fill.
    let r = level.tri.find([5, 5]);
    level.fill(g, r, &[]);
    assert_eq!(level.fault, None);
    assert_eq!(marked(level.cells, 5, 5), (0xFF, false));
    // From a corner's record (5, 5) is the deepest destination; the clip from 100 000 toward
    // it overflows its 32-bit products and leaves the map.
    let corner = level.tri.find([-200, -200]);
    level.fill(g, corner, &[]);
    assert_eq!(level.fault, Some(PartitionFault::Outside));
}

// covers: RMG-ZON-014
#[test]
fn water_zones_whose_side_lies_off_the_map_are_not_connected() {
    let t = tables();
    let i = input(&t, Water::Normal, true);
    let mut log = Log::default();
    let mut stream = Stream::new(1, &mut log);
    let mut w = World::new(10);
    // Two new zones above the map: their side is the line y = -40, whose clip (dy 0) stays
    // off it.
    let a = w.zone(5, 5, [-50, -50]);
    let b = w.zone(5, 5, [-50, -30]);
    let mut level = level!(w, stream, i);
    for (g, y) in [(a, -50), (b, -30)] {
        assert!(level.tri.insert(Vertex {
            x: -50,
            y,
            data: Some(g)
        }));
    }
    level.tri.finish();
    level.connect_water(0);
    assert!(level.connections.is_empty());
    assert_eq!(level.out.distances, [Vec::<i16>::new(), Vec::new()]);
}

// covers: RMG-ZON-013
/// RMG-QUIRK-25: a zone whose centre and the cell left of it lie on borders fills nothing with
/// `quirk.rmg.fill_start_on_border`; without it its fill starts at the free cell nearest its
/// centre outside the regions the later zones' fills start in (none: nothing).
#[test]
fn a_fill_whose_start_lies_on_borders_starts_from_a_free_cell_by_the_flag() {
    let t = tables();
    for (on_border, claim_all) in [(true, false), (false, false), (false, true)] {
        let i = PartitionInput {
            fill_start_on_border: on_border,
            ..input(&t, Water::Normal, true)
        };
        let mut log = Log::default();
        let mut stream = Stream::new(1, &mut log);
        let mut w = World::new(10);
        let g = w.zone(5, 5, [5, 5]);
        let o = w.zone(5, 5, [2, 8]);
        // A border of zone 1 along row 5 splits the map; with `claim_all` only the centre and
        // the cell left of it lie on it.
        for x in 0..10 {
            if !claim_all || (4..=5).contains(&x) {
                w.cells.clamped_mut(x, 5, 0).mark(1, true);
            }
        }
        let mut level = level!(w, stream, i);
        for (k, [x, y]) in [(g, [5, 5]), (o, [2, 8])] {
            assert!(level.tri.insert(Vertex {
                x,
                y,
                data: Some(k)
            }));
        }
        let r = level.tri.find([5, 5]);
        level.fill(g, r, &[(o, [2, 8])]);
        let above = (0..5).flat_map(|y| (0..10).map(move |x| (x, y)));
        let filled = above
            .clone()
            .filter(|&(x, y)| marked(level.cells, x, y).0 == 0)
            .count();
        let expected = if on_border || claim_all { 0 } else { 50 };
        assert_eq!(filled, expected, "{on_border} {claim_all}");
        // The later zone's region below stays free.
        assert_eq!(marked(level.cells, 2, 8).0, 0xFF);
        assert_eq!(level.fault, None);
    }
}

/// Two zones of one y on a map of `side` with their borders drawn (`jagged` with seed 2) and,
/// when `fill`, filled: each cell's one side on the map runs from top to bottom at x = side / 2.
fn two_zones_of_one_y(chord: bool, side: i32, jagged: bool, fill: bool) -> (World, usize) {
    let t = tables();
    let i = PartitionInput {
        edge_walk_chord: chord,
        ..input(&t, Water::Normal, true)
    };
    let mut log = Log::default();
    let mut stream = Stream::new(2, &mut log);
    let mut w = World::new(side);
    let points = [[side * 3 / 10, side / 2], [side * 7 / 10, side / 2]];
    let zones = points.map(|p| w.zone(5, 8, p));
    let mut level = level!(w, stream, i);
    for (g, [x, y]) in zones.into_iter().zip(points) {
        assert!(level.tri.insert(Vertex {
            x,
            y,
            data: Some(g)
        }));
    }
    level.tri.finish();
    for (g, p) in zones.into_iter().zip(points) {
        let r = level.tri.find(p);
        level.borders(r, g, jagged);
    }
    for (g, p) in zones.into_iter().zip(points).filter(|_| fill) {
        let r = level.tri.find(p);
        level.fill(g, r, &[]);
    }
    assert_eq!(level.fault, None);
    drop(level);
    (w, log.draws.len())
}

// covers: RMG-ZON-012
/// RMG-QUIRK-33: a cell that leaves the map on one edge and re-enters on the opposite one at the
/// same x. With `quirk.rmg.edge_walk_chord` the walk draws straight across the map at once (over
/// the cell's own side); without it the walk goes round the map's corners.
#[test]
fn the_edge_walk_crosses_the_map_at_a_shared_x_by_the_flag() {
    // Straight sides: zone 0's cell, the map's left half, leaves at (5, 9) and re-enters at
    // (5, 0).
    let (on, _) = two_zones_of_one_y(true, 10, false, false);
    let (off, _) = two_zones_of_one_y(false, 10, false, false);
    assert_eq!(on.out.polygons[0], [[5, 0], [5, 9]]);
    assert_eq!(off.out.polygons[0], [[5, 0], [5, 9], [0, 9], [0, 0]]);
    assert_eq!(on.out.polygons[1], [[5, 9], [5, 0]]);
    assert_eq!(off.out.polygons[1], [[5, 9], [5, 0], [9, 0], [9, 9]]);
    // The map's left edge: no border with the chord; zone 0's walk without it.
    for y in 0..10 {
        assert_eq!(marked(&on.cells, 0, y).0, 0xFF);
        assert_eq!(marked(&off.cells, 0, y).0, 0);
    }
    assert_eq!(marked(&off.cells, 4, 0).0, 0);
    assert_eq!(marked(&off.cells, 4, 9).0, 0);
    // Jagged sides, both zones filled: with the chord each zone's straight line (zone 1's last)
    // lies beside zone 0's jagged side, and the cells between them are reached by no fill.
    let unfilled = |w: &World| {
        (0..20)
            .flat_map(|y| (0..20).map(move |x| (x, y)))
            .filter(|&(x, y)| marked(&w.cells, x, y).0 == 0xFF)
            .count()
    };
    let (on, on_draws) = two_zones_of_one_y(true, 20, true, true);
    let (off, off_draws) = two_zones_of_one_y(false, 20, true, true);
    assert_eq!(on_draws, off_draws);
    assert!((1..20).all(|y| marked(&on.cells, 10, y).0 == 1));
    assert_eq!(unfilled(&on), 23);
    assert_eq!(unfilled(&off), 0);
}

// covers: RMG-ZON-012
/// RMG-QUIRK-33's kept shortcut: a cell that leaves the map and re-enters it on the same edge goes
/// straight along that edge with the flag and without it, on each of the four edges.
#[test]
fn the_edge_walk_goes_straight_along_one_edge_either_way() {
    let t = tables();
    // The zones' points, zone 0's polygon, and where its cell leaves the map and re-enters it.
    for (points, polygon, [b, c]) in [
        (
            [[1, 5], [4, 2], [4, 8]],
            [[0, 1], [4, 5], [0, 9]],
            [[0, 9], [0, 1]],
        ),
        (
            [[8, 5], [5, 2], [5, 8]],
            [[5, 5], [9, 1], [9, 9]],
            [[9, 1], [9, 9]],
        ),
        (
            [[5, 1], [2, 4], [8, 4]],
            [[5, 4], [1, 0], [9, 0]],
            [[1, 0], [9, 0]],
        ),
        (
            [[5, 8], [2, 5], [8, 5]],
            [[5, 5], [9, 9], [1, 9]],
            [[9, 9], [1, 9]],
        ),
    ] {
        let cells = [true, false].map(|chord| {
            let i = PartitionInput {
                edge_walk_chord: chord,
                ..input(&t, Water::Normal, true)
            };
            let mut log = Log::default();
            let mut stream = Stream::new(1, &mut log);
            let mut w = World::new(10);
            let zones = points.map(|p| w.zone(5, 5, p));
            let mut level = level!(w, stream, i);
            for (g, [x, y]) in zones.into_iter().zip(points) {
                assert!(level.tri.insert(Vertex {
                    x,
                    y,
                    data: Some(g)
                }));
            }
            level.tri.finish();
            let r = level.tri.find(points[0]);
            level.borders(r, zones[0], false);
            assert_eq!(level.fault, None);
            assert_eq!(level.out.polygons[0], polygon, "{points:?} {chord}");
            // The edge between the exit and the re-entry is drawn, nothing beyond it.
            let along = (0..10).map(|k| if b[0] == c[0] { [b[0], k] } else { [k, b[1]] });
            for [x, y] in along {
                let between = (b[0].min(c[0])..=b[0].max(c[0])).contains(&x)
                    && (b[1].min(c[1])..=b[1].max(c[1])).contains(&y);
                assert_eq!(
                    marked(level.cells, x, y).0 == 0,
                    between,
                    "{points:?} {x} {y}"
                );
            }
            level.cells.clone()
        });
        assert!(cells[0] == cells[1]);
    }
}

/// The sines of the original's tables, of 10 000.
fn round_tables() -> GeneratorTables {
    let eighths = [0, 7_071, 10_000, 7_071, 0, -7_071, -10_000, -7_071];
    let mut t = tables();
    for d in 0..8 {
        t.layout_sin[4 * d] = eighths[d];
        t.layout_cos[4 * d] = eighths[(d + 2) % 8];
    }
    t
}

/// A zone's number goes into a cell as a byte, and 255 there means free: the 256th zone's fill
/// would never end (RMG-QUIRK-4). 52 zones 16 cells apart get at least four water zones each.
#[test]
fn a_level_of_256_zones_is_refused() {
    let t = round_tables();
    for (zones, crowded) in [(40, false), (52, true)] {
        let i = input(&t, Water::Normal, false);
        let mut log = Log::default();
        let mut stream = Stream::new(1, &mut log);
        let mut w = World::new(144);
        for k in 0..zones {
            w.zone(10, 2, [8 + 16 * (k % 8), 8 + 16 * (k / 8)]);
        }
        let done = partition(
            &mut stream,
            &i,
            &mut w.zones,
            &mut w.connections,
            &mut w.gens,
            &mut w.cells,
        );
        assert_eq!(w.gens.len() > 255, crowded, "{}", w.gens.len());
        let fault = PartitionFault::Crowded;
        let refused = GenerateError::Partition { level: 0, fault };
        assert_eq!(done.err(), crowded.then_some(refused));
    }
}

/// The model's points are those step 2 keeps, whatever `quirk.rmg.partition_units` says: three
/// zones of base 60 keep every point off by their bases, some by their sizes. The sizes are large:
/// the points around a zone stand 1.53 of them apart, 1.6 are asked for, and with small ones the
/// whole cells step 2 counts in decide, which the model does not know.
#[test]
fn the_models_points_are_step_2s_by_the_flag() {
    use crate::placement::PlacementInput;
    use crate::placement::model::Model;
    use crate::placement::problem::{Layout, Problem, UNIT};
    let t = round_tables();
    for (size, flags) in [11, 18, 22, 26]
        .into_iter()
        .flat_map(|s| [(s, true), (s, false)])
    {
        let mut w = World::new(144);
        let at = [[36, 36], [108, 36], [72, 108]];
        for p in at {
            w.zone(60, size, p);
        }
        let (zones, connections) = (w.zones.clone(), w.connections.clone());
        let i = input(&t, Water::Normal, flags);
        let mut log = Log::default();
        let mut stream = Stream::new(1, &mut log);
        partition(
            &mut stream,
            &i,
            &mut w.zones,
            &mut w.connections,
            &mut w.gens,
            &mut w.cells,
        )
        .expect("drawn");
        let problem = Problem::new(
            &PlacementInput {
                zones: &zones,
                connections: &connections,
                positions: &[None; 8],
                town_types: &[-1; 3],
                side: 144,
                levels: 1,
                water: Water::Normal,
                partition_units: flags,
            },
            Some(2_000),
        );
        // The factor that makes the sizes these.
        let factor = (size * UNIT * UNIT + problem.radius[0] / 2) / problem.radius[0];
        assert_eq!(problem.size(0, 0, factor), size);
        let layout = Layout {
            at: at.iter().map(|p| p.map(|v| v * UNIT)).collect(),
            level: vec![0; 3],
            factor,
        };
        let sites = Model::new(&problem, &layout).sites(0).count();
        assert_eq!(sites, w.gens.len(), "{size} {flags}");
        assert_eq!(sites == 3, flags);
    }
}

// covers: RMG-ZON-010, RMG-ZON-011
/// The sizes of a map meant dry leave step 2 no point to keep, so no water zone, wherever the zones
/// stand: always where it compares with the bases, nearly always by its strict comparison (a small
/// zone far from the great ones may keep one).
#[test]
fn a_dry_maps_sizes_leave_no_water_zone() {
    use crate::placement::PlacementInput;
    use crate::placement::problem::{Problem, UNIT};
    let t = round_tables();
    let bases = [10, 14, 20, 27, 8, 20];
    let mut rng = h3_kernel::Rng::from_seed(23);
    let mut wet = [0; 2];
    for (flags, side) in (0..200).map(|k| (k % 2 == 0, [36, 72, 108][k / 2 % 3])) {
        let mut w = World::new(side);
        for &base in &bases {
            let at = [0, 1].map(|_| 3 + rng.below(side as u32 - 6) as i32);
            w.zone(base, 1, at);
        }
        let zones = w.zones.clone();
        let map = PlacementInput {
            zones: &zones,
            connections: &[],
            positions: &[None; 8],
            town_types: &[-1; 6],
            side,
            levels: 1,
            water: Water::Normal,
            partition_units: flags,
        };
        let problem = Problem::new(&map, Some(0));
        for (k, g) in w.gens.iter_mut().enumerate() {
            g.size = problem.size(k, 0, UNIT);
        }
        let mut log = Log::default();
        let mut stream = Stream::new(1, &mut log);
        let drawn = partition(
            &mut stream,
            &input(&t, Water::Normal, flags),
            &mut w.zones,
            &mut w.connections,
            &mut w.gens,
            &mut w.cells,
        );
        drawn.expect("drawn");
        wet[usize::from(!flags)] += usize::from(w.gens.len() > bases.len());
    }
    assert_eq!(wet[0], 0);
    assert!(wet[1] < 10, "{wet:?}");
}
