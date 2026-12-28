//! Step 15 on small maps (RMG-RDR-005 to -009): the sources, the ends (the border, the delta
//! sites, RMG-QUIRK-2's bound both ways), the floods against the original's sorted vectors, the
//! courses painted back per Water Wheel, the delta, the floods run dry, the cosmetic flag's
//! fourth item (RMG-QUIRK-21) both ways and the faults. The corpus's step 15 against the phase
//! oracle is `h3-pack-rmg`'s.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use super::*;
use crate::cells::{Cell, FREE};
use crate::generate::StepState;
use crate::objects::ObjectFault;
use crate::objects::tests::{line, settings};
use crate::part::ObjectTemplate;
use crate::settings::MapFormat;
use crate::strokes::SITE_ROAD_RIVER_PICTURE;

#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
}

const DIRT: u32 = 0;
const GRASS: u32 = 2;

/// A `side` × `side` map of `levels` levels of `land`, every cell free, nothing marked.
fn map(side: i32, levels: i32, land: u32) -> Cells {
    let mut cells = Cells::new(side, levels);
    for c in cells.cells_mut() {
        c.tile = land;
        c.tile_data = FREE;
    }
    cells
}

fn cell(cells: &mut Cells, [x, y, z]: [i32; 3]) -> &mut Cell {
    cells.get_mut(x, y, z).unwrap()
}

/// The cell at `at` made `land`.
fn land(cells: &mut Cells, at: [i32; 3], land: u32) {
    let c = cell(cells, at);
    c.tile = (c.tile & !0x3F) | land;
}

/// A cell's river type (+0x24 bits 14-17).
const fn river(c: &Cell) -> u32 {
    (c.tile >> 14) & 0xF
}

/// Level z's rivers row by row: '~' clear, '*' icy, '.' none.
fn rivers_on(cells: &Cells, z: i32) -> Vec<String> {
    let (w, h, _) = cells.size();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| match river(cells.get(x, y, z).unwrap()) {
                    0 => '.',
                    1 => '~',
                    2 => '*',
                    _ => '?',
                })
                .collect()
        })
        .collect()
}

/// The cells' points whose +0x28 has `bits`, level by level, row by row.
fn points_with(cells: &Cells, bits: u32) -> Vec<[i32; 3]> {
    let (w, h, levels) = cells.size();
    let mut out = Vec::new();
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                if cells.get(x, y, z).unwrap().tile_data & bits != 0 {
                    out.push([x, y, z]);
                }
            }
        }
    }
    out
}

/// A line of `class` and `subclass`, `width` × `height`, its anchor's cell blocked and, with
/// `entrance`, its entrance.
fn object(class: u32, subclass: u32, size: [u8; 2], entrance: bool) -> ObjectTemplate {
    ObjectTemplate {
        actions: u64::from(entrance),
        width: size[0],
        height: size[1],
        ..line(class, subclass)
    }
}

/// `objects` with prototype `p` placed at each `(p, at)` on `cells`, in order.
fn place(objects: &mut Objects, cells: &mut Cells, at: &[(usize, [i32; 3])]) {
    for &(p, point) in at {
        objects.created(p);
        objects.add(cells, p, point);
    }
}

fn input(cosmetic: bool) -> RiverInput {
    RiverInput {
        delta_bound: true,
        cosmetic,
        leaves_out: false,
    }
}

// covers: RMG-RDR-005
/// A lake (126), a mountain (134) and a Gem Pond (53, subclass 5) mark one cell each with bit
/// 29: the entrance when the template has one, else the cell half the footprint up and left of
/// the position; another mine's subclass marks nothing, nor a cell off the map.
#[test]
fn the_sources_take_their_entrance_or_half_their_footprint() {
    let mut cells = map(8, 1, GRASS);
    let mut objects = Objects::new(
        &[
            object(LAKE, 0, [4, 2], false),
            object(MOUNTAIN, 0, [3, 3], false),
            object(MINE, GEM_POND, [2, 1], true),
            object(MINE, 4, [1, 1], true),
        ],
        &settings(),
        MapFormat::SoD,
        1,
    );
    place(
        &mut objects,
        &mut cells,
        &[
            (0, [5, 4, 0]),
            (1, [1, 1, 0]),
            (2, [6, 6, 0]),
            (3, [2, 6, 0]),
            (0, [1, 7, 0]),
        ],
    );
    sources(&mut cells, &objects);
    assert_eq!(
        points_with(&cells, RIVER),
        [[0, 0, 0], [3, 3, 0], [6, 6, 0]]
    );
}

// covers: RMG-RDR-006
/// The ends: bit 30 on every border cell of each level, and the delta sites: from a water cell,
/// toward E, S, W, N, its three cells across water, the three beyond land and the four inland
/// land, none with an entrance: the fourth gets bit 30 and its direction's bit (E 10, S 11, W 8,
/// N 9). A 3 × 3 sea has one site each way, from its sides' middles.
#[test]
fn the_ends_are_the_border_and_the_delta_sites() {
    let mut cells = map(16, 2, GRASS);
    for y in 5..8 {
        for x in 5..8 {
            land(&mut cells, [x, y, 1], u32::from(WATER));
        }
    }
    mouths(&mut cells, true);
    let border: Vec<[i32; 3]> = points_with(&cells, RIVER_END)
        .into_iter()
        .filter(|&[x, y, _]| x == 0 || y == 0 || x == 15 || y == 15)
        .collect();
    assert_eq!(border.len(), 2 * 60);
    let sites: Vec<([i32; 3], u32)> = points_with(&cells, RIVER_END)
        .into_iter()
        .filter(|&[x, y, _]| !(x == 0 || y == 0 || x == 15 || y == 15))
        .map(|at| (at, (cell(&mut cells, at).tile_data >> 8) & 0xF))
        .collect();
    assert_eq!(
        sites,
        [
            ([6, 1, 1], 1 << 1),
            ([1, 6, 1], 1 << 0),
            ([11, 6, 1], 1 << 2),
            ([6, 11, 1], 1 << 3)
        ]
    );
    assert_eq!([0, 2, 4, 6].map(direction), [2, 3, 0, 1], "E, S, W, N");
}

// covers: RMG-RDR-006
/// A site is refused when a cell beyond the water is water or has an entrance, when a cell
/// inland is water or has an entrance, and when the cells run off the map.
#[test]
fn a_delta_site_needs_its_land_free_of_water_and_entrances() {
    let mut objects = Objects::new(
        &[object(1, 0, [1, 1], true)],
        &settings(),
        MapFormat::SoD,
        1,
    );
    let mut cells = map(16, 1, GRASS);
    // The sea at 5 to 7: E's inland cell (10, 6) water, W's beyond cell (4, 6) an entrance, S's
    // inland cell (6, 10) an entrance; N's site kept.
    for y in 5..8 {
        for x in 5..8 {
            land(&mut cells, [x, y, 0], u32::from(WATER));
        }
    }
    land(&mut cells, [10, 6, 0], u32::from(WATER));
    place(&mut objects, &mut cells, &[(0, [4, 6, 0]), (0, [6, 10, 0])]);
    mouths(&mut cells, true);
    assert_eq!(points_with(&cells, 0xF << 8), [[6, 1, 0]]);
    // A sea at the left side of a 6 × 6 map: the cells across, beyond and inland run off it.
    let mut cells = map(6, 1, GRASS);
    for y in 1..4 {
        for x in 0..3 {
            land(&mut cells, [x, y, 0], u32::from(WATER));
        }
    }
    mouths(&mut cells, true);
    assert_eq!(points_with(&cells, 0xF << 8), Vec::<[i32; 3]>::new());
}

// covers: RMG-RDR-006
/// RMG-QUIRK-2 both ways: with the bound as read a site's x may be the width, which reads the
/// next row's first cell: a site toward N from the last column is kept when that cell is water,
/// and a site toward E whose fourth cell is past the last column marks the next row's first
/// cell; fixed, both are refused. At the map's last cell the read is past the cells, whose
/// words the oracle model gives (land 0, no entrance: not water).
#[test]
fn the_delta_bound_reads_the_next_row_only_as_read() {
    for bound in [true, false] {
        let mut cells = map(8, 1, GRASS);
        // Toward N from (7, 5): across (8, 5) = (0, 6), (7, 5), (6, 5); beyond (8, 4) = (0, 5),
        // (7, 4), (6, 4); inland (7, 4) to (7, 1).
        for at in [[0, 6, 0], [7, 5, 0], [6, 5, 0]] {
            land(&mut cells, at, u32::from(WATER));
        }
        // Toward E from (4, 2): inland (5, 2) to (8, 2) = (0, 3); toward W from it a site at (0,
        // 2) either way.
        for at in [[4, 3, 0], [4, 2, 0], [4, 1, 0]] {
            land(&mut cells, at, u32::from(WATER));
        }
        mouths(&mut cells, bound);
        let sites = points_with(&cells, 0xF << 8);
        let direction = |cells: &mut Cells, at| cell(cells, at).tile_data >> 8 & 0xF;
        assert_eq!(direction(&mut cells, [0, 2, 0]), 1 << 0);
        if bound {
            assert_eq!(sites, [[7, 1, 0], [0, 2, 0], [0, 3, 0]]);
            assert_eq!(direction(&mut cells, [7, 1, 0]), 1 << 1);
            assert_eq!(direction(&mut cells, [0, 3, 0]), 1 << 2);
        } else {
            assert_eq!(sites, [[0, 2, 0]]);
        }
    }
    // The last cell's site toward N reads past the cells: the model's land 0 is not water.
    let mut cells = map(8, 2, GRASS);
    for at in [[7, 7, 1], [6, 7, 1], [7, 6, 1]] {
        land(&mut cells, at, u32::from(WATER));
    }
    let len = cells.cells().len();
    assert_eq!(site_index(&cells, [8, 7, 1], true), Some(len));
    assert_eq!(site_index(&cells, [8, 7, 1], false), None);
    assert_eq!(site_words(&cells, len), PAST);
    assert_eq!(PAST, [0, 0]);
    mouths(&mut cells, true);
    assert_eq!(points_with(&cells, 0xF << 8), Vec::<[i32; 3]>::new());
}

/// The original's flood as read (`rmg_river_to_source` 0x548500, `rmg_river_to_mouth`
/// 0x548DF0): a vector of points and one of costs kept sorted from the highest cost by a binary
/// search (`jge`: a new entry before its equals), the last taken; the seeds after the first
/// appended at the end.
fn reference(
    cells: &mut Cells,
    starts: &[[i32; 3]],
    course: Course,
    snow: bool,
    cosmetic: bool,
    rand: &mut CrtRand,
) -> (Vec<u32>, End) {
    for c in cells.cells_mut() {
        c.movement = (c.movement & 0xFFFF_0000) | UNREACHED;
        c.previous = [-1; 3];
    }
    let mut points: Vec<[i32; 3]> = Vec::new();
    let mut costs: Vec<u32> = Vec::new();
    for (k, &[x, y, z]) in starts.iter().enumerate() {
        let i = cells.index(x, y, z).unwrap();
        cells.cells_mut()[i].movement &= 0xFFFF_0000;
        if k == 0 {
            points.insert(0, [x, y, z]);
            costs.insert(0, 0);
        } else {
            points.push([x, y, z]);
            costs.push(0);
        }
    }
    let [x, y, z] = starts[starts.len() - 1];
    let mut end = End {
        last: cells.index(x, y, z).unwrap(),
        point: [-1; 3],
    };
    let mut draws = Vec::new();
    while let Some(at) = points.pop() {
        costs.pop();
        end.last = cells.index(at[0], at[1], at[2]).unwrap();
        let cost = cells.cells()[end.last].near_cost();
        for k in [0usize, 2, 4, 6] {
            let [dx, dy] = NEIGHBOURS[k];
            end.point = [at[0] + dx, at[1] + dy, at[2]];
            let Some(n) = cells.index(end.point[0], end.point[1], end.point[2]) else {
                continue;
            };
            end.last = n;
            let c = cells.cells()[n];
            let l = c.land();
            if l == 8 || l == 9 {
                continue;
            }
            if course == Course::Lower && c.tile_data >> 31 & 1 != 0 {
                continue;
            }
            if u32::from(l == 3) != u32::from(snow) {
                continue;
            }
            if !cosmetic && c.tile_data & course.target() == 0 && !cells.objects_of(n).is_empty() {
                continue;
            }
            let value = rand.rand();
            draws.push(value);
            let mut next = (value & 0x1F) + cost + 1;
            if c.tile & 0x3C00_0000 != 0 {
                next += 0x1E;
            }
            if next >= c.movement & 0xFFFF {
                continue;
            }
            if course == Course::Lower {
                let mask = 1u32 << ((((k as i32) - 4) >> 1) & 3);
                if mask & (c.tile_data >> 8) & 0xF != 0 {
                    continue;
                }
            }
            let cell = &mut cells.cells_mut()[n];
            cell.movement = (cell.movement & 0xFFFF_0000) | next;
            cell.previous = at;
            let (mut lo, mut hi) = (0, points.len());
            while lo < hi {
                let mid = (lo + hi) >> 1;
                if (next as i32) < costs[mid] as i32 {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            points.insert(lo, end.point);
            costs.insert(lo, next);
            if c.tile_data & course.target() != 0 {
                return (draws, end);
            }
        }
    }
    (draws, end)
}

/// A random map for the floods: lands of grass, dirt, snow, water and rock, roads, bit 31,
/// sources, ends, delta directions and objects at random.
fn random_map(rand: &mut CrtRand) -> (Cells, Objects) {
    let side = 6 + (rand.rand() % 8).cast_signed();
    let levels = 1 + (rand.rand() % 2).cast_signed();
    let mut cells = map(side, levels, GRASS);
    let mut objects = Objects::new(
        &[object(1, 0, [1, 1], false)],
        &settings(),
        MapFormat::SoD,
        1,
    );
    let mut at = Vec::new();
    for z in 0..levels {
        for y in 0..side {
            for x in 0..side {
                let roll = rand.rand() % 100;
                let l = match roll {
                    0..50 => GRASS,
                    50..62 => DIRT,
                    62..77 => SNOW,
                    77..90 => u32::from(WATER),
                    _ => u32::from(ROCK),
                };
                let c = cell(&mut cells, [x, y, z]);
                c.tile = l;
                if rand.rand().is_multiple_of(10) {
                    c.tile |= 1 << 26;
                }
                if rand.rand().is_multiple_of(12) {
                    c.tile_data |= RIVER_BAND;
                }
                if rand.rand().is_multiple_of(40) {
                    c.tile_data |= RIVER;
                }
                if rand.rand().is_multiple_of(40) {
                    c.tile_data |= RIVER_END;
                }
                if rand.rand().is_multiple_of(15) {
                    c.tile_data |= (rand.rand() % 16) << 8;
                }
                if rand.rand().is_multiple_of(10) {
                    at.push((0, [x, y, z]));
                }
            }
        }
    }
    place(&mut objects, &mut cells, &at);
    (cells, objects)
}

// covers: RMG-RDR-008, RMG-RDR-009
/// The floods equal the original's sorted vectors over 300 random maps, each course from random
/// starts (the lower course's three seeds in their pattern) in either snowness and with the
/// cosmetic flag either way (58 upper and 47 lower floods end on a cell with their bit): the
/// same draws (one per neighbour examined, every entry taken
/// expanded, stale ones too), the same costs and previous cells on every cell, the same last
/// cell examined and last point computed.
#[test]
fn the_floods_take_the_original_vectors_order() {
    let mut rand = CrtRand::new(15);
    let mut found = [0; 2];
    for case in 0..300u32 {
        let (cells, _) = random_map(&mut rand);
        let (w, h, levels) = cells.size();
        let z = (rand.rand() % levels.cast_unsigned()).cast_signed();
        let course = if case.is_multiple_of(2) {
            Course::Upper
        } else {
            Course::Lower
        };
        let starts: Vec<[i32; 3]> = if course == Course::Upper {
            let x = (rand.rand() % w.cast_unsigned()).cast_signed();
            let y = (rand.rand() % h.cast_unsigned()).cast_signed();
            vec![[x, y, z]]
        } else {
            let x = 2 + (rand.rand() % (w - 2).cast_unsigned()).cast_signed();
            let y = 1 + (rand.rand() % (h - 1).cast_unsigned()).cast_signed();
            vec![[x - 2, y, z], [x - 2, y - 1, z], [x - 1, y - 1, z]]
        };
        let snow = rand.rand().is_multiple_of(4);
        let cosmetic = rand.rand().is_multiple_of(2);
        let mut expected = cells.clone();
        let seed = rand.rand();
        let (draws, end) = reference(
            &mut expected,
            &starts,
            course,
            snow,
            cosmetic,
            &mut CrtRand::new(seed),
        );
        let mut ported = cells.clone();
        let mut log = Log::default();
        let indices: Vec<usize> = starts
            .iter()
            .map(|&[x, y, z]| ported.index(x, y, z).unwrap())
            .collect();
        let got = flood(
            &mut Stream::new(seed, &mut log),
            &mut ported,
            &indices,
            course,
            snow,
            cosmetic,
        );
        assert_eq!(got, end, "{case}");
        assert_eq!(ported, expected, "{case}");
        let site = course.site();
        assert_eq!(
            log.draws,
            draws.iter().map(|&v| (site, v)).collect::<Vec<_>>(),
            "{case}"
        );
        if ported.cells()[end.last].tile_data & course.target() != 0 {
            found[case as usize % 2] += 1;
        }
    }
    assert_eq!(found, [58, 47]);
}

/// A 10 × 10 rock map with grass corridors for one Water Wheel's courses: the wheel's entrance
/// at (5, 5), its upper corridor east to a Gem Pond's entrance at (8, 5), its lower seeds (3, 5),
/// (3, 4) and (4, 4) and their corridor down to the border at (3, 9); a lake at (0, 0) and an
/// obstacle at each of `obstacles`.
fn wheel(corridor: u32, obstacles: &[[i32; 3]]) -> (Cells, Objects) {
    let mut cells = map(10, 1, u32::from(ROCK));
    for at in [
        [5, 5, 0],
        [6, 5, 0],
        [7, 5, 0],
        [8, 5, 0],
        [3, 5, 0],
        [3, 4, 0],
        [4, 4, 0],
        [3, 6, 0],
        [3, 7, 0],
        [3, 8, 0],
        [3, 9, 0],
    ] {
        land(&mut cells, at, corridor);
    }
    let mut objects = Objects::new(
        &[
            object(WATER_WHEEL, 0, [1, 1], true),
            object(MINE, GEM_POND, [1, 1], true),
            object(LAKE, 0, [1, 1], false),
            object(1, 0, [1, 1], false),
        ],
        &settings(),
        MapFormat::SoD,
        1,
    );
    place(
        &mut objects,
        &mut cells,
        &[(2, [0, 0, 0]), (0, [5, 5, 0]), (1, [8, 5, 0])],
    );
    for &at in obstacles {
        place(&mut objects, &mut cells, &[(3, at)]);
    }
    (cells, objects)
}

// covers: RMG-RDR-007, RMG-RDR-008, RMG-RDR-009
/// Per Water Wheel, its upper course from its entrance to the nearest source (bit 29), then its
/// lower course from the three cells beside it to the nearest end (bit 30): each flood's draws
/// (one per neighbour examined: 4 up, 9 down along the corridors, the upper river's band refusing
/// the seed (4, 4)) before its painter's, each
/// river painted from its end back to its start (the seed it came from), the lower one's cells
/// given bit 30, the upper one's not; clear on grass, icy on snow; other objects skipped.
#[test]
fn a_wheel_lays_a_course_up_then_one_down() {
    for (land, kind) in [(GRASS, '~'), (SNOW, '*')] {
        let (mut cells, mut objects) = wheel(land, &[]);
        let mut log = Log::default();
        let r = rivers(
            &mut Stream::new(5, &mut log),
            &input(true),
            &mut objects,
            &mut cells,
        );
        assert_eq!(r, Ok(()));
        let row = |s: &str| String::from(s).replace('~', &format!("{kind}"));
        let mut expected = vec![String::from(".........."); 10];
        expected[5] = row("...~.~~~~.");
        for line in &mut expected[6..] {
            *line = row("...~......");
        }
        assert_eq!(rivers_on(&cells, 0), expected);
        let sites: Vec<u32> = log.draws.iter().map(|&(s, _)| s).collect();
        let up = sites
            .iter()
            .position(|&s| s != SITE_RIVER_SOURCE_COST)
            .unwrap();
        assert_eq!(up, 4);
        let down = sites
            .iter()
            .position(|&s| s == SITE_RIVER_MOUTH_COST)
            .unwrap();
        assert!(
            sites[up..down]
                .iter()
                .all(|&s| s == SITE_ROAD_RIVER_PICTURE)
        );
        assert_eq!(
            sites[down..]
                .iter()
                .filter(|&&s| s == SITE_RIVER_MOUTH_COST)
                .count(),
            9
        );
        assert!(
            sites[down + 9..]
                .iter()
                .all(|&s| s == SITE_ROAD_RIVER_PICTURE)
        );
        for y in 5..10 {
            assert_ne!(cell(&mut cells, [3, y, 0]).tile_data & RIVER_END, 0, "{y}");
        }
        for x in 5..8 {
            assert_eq!(cell(&mut cells, [x, 5, 0]).tile_data & RIVER_END, 0, "{x}");
        }
    }
}

/// A lower course painted back from the end (5, 5) along (6, 5) to the seed (7, 5) on a 10 × 10
/// grass map, the end a delta site of `bits` (+0x28 bits 8-11), with the delta prototypes
/// `deltas`.
fn delta_end(bits: u32, at: [i32; 3], deltas: &[ObjectTemplate]) -> (Cells, Objects, End) {
    let mut cells = map(10, 1, GRASS);
    let [x, y, z] = at;
    let chain = [[x, y, z], [x + 1, y, z], [x + 2, y, z]];
    for c in cells.cells_mut() {
        c.movement = UNREACHED;
        c.previous = [-1; 3];
    }
    for (k, &p) in chain.iter().enumerate() {
        let c = cell(&mut cells, p);
        c.movement = (2 - k) as u32;
        c.previous = chain.get(k + 1).copied().unwrap_or([-1; 3]);
    }
    cell(&mut cells, at).tile_data |= RIVER_END | bits << 8;
    let objects = Objects::new(deltas, &settings(), MapFormat::SoD, 1);
    let end = End {
        last: cells.index(x, y, z).unwrap(),
        point: at,
    };
    (cells, objects, end)
}

/// A delta of subclass `subclass` standing on the lands of `terrains` (the fourth column's
/// characters as `ObjectTemplate::terrains`), without an entrance.
fn delta_of(subclass: u32, terrains: u16) -> ObjectTemplate {
    ObjectTemplate {
        terrains,
        passability: (1 << 48) - 1,
        ..line(DELTA as u32, subclass)
    }
}

// covers: RMG-RDR-009
/// A lower course ending at a delta site (bits 8-11, the lowest k): the n-th of class 143's
/// prototypes allowed on the end's land (n by k, clear 2, 0, 3, 1, icy 7, 5, 4, 6) created and
/// placed at the end + the offset of k, one cell more toward the water painted and given bit
/// 30, then the course back to its seed, its cells given bit 30.
#[test]
fn a_delta_site_places_the_delta_and_reaches_the_water() {
    // Five deltas on any land but the second (on snow only): the clear river's fourth allowed
    // (n = 3 for k = 2, toward E) is the fifth prototype.
    let deltas: Vec<ObjectTemplate> = (0..9)
        .map(|k| delta_of(k, if k == 1 { 1 << 5 } else { 0x1FE }))
        .collect();
    let (mut cells, mut objects, end) = delta_end(1 << 2 | 1 << 3, [5, 5, 0], &deltas);
    let mut log = Log::default();
    let r = paint(
        &mut Stream::new(3, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
        Course::Lower,
        false,
        end,
    );
    assert_eq!(r, Ok(()));
    let mut expected = vec![String::from(".........."); 10];
    expected[5] = String::from("....~~~~..");
    assert_eq!(rivers_on(&cells, 0), expected);
    for x in 4..8 {
        assert_ne!(cell(&mut cells, [x, 5, 0]).tile_data & RIVER_END, 0, "{x}");
    }
    let placed = objects.placed();
    assert_eq!(placed.len(), 1);
    assert_eq!((placed[0].subclass, placed[0].position), (4, [3, 6, 0]));
    assert_eq!(objects.prototypes()[placed[0].prototype].used, 1);
    // Icy, toward N (k = 1): the fifth allowed on snow (n = 5) is the sixth prototype, at the
    // end + (1, 4), the water below.
    let (mut cells, mut objects, end) = delta_end(1 << 1, [5, 2, 0], &deltas);
    for c in cells.cells_mut() {
        c.tile = SNOW;
    }
    let r = paint(
        &mut Stream::new(3, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
        Course::Lower,
        true,
        end,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(
        (objects.placed()[0].subclass, objects.placed()[0].position),
        (5, [6, 6, 0])
    );
    assert_eq!(river(cell(&mut cells, [5, 3, 0])), 2);
}

// covers: RMG-RDR-009
/// Without the n-th delta allowed on the end's land the painter is dropped: only the end is
/// painted, nothing placed; a delta whose stroke toward the water leaves the map is a fault (the
/// original's line runs about 2³² cells), and one whose entrance lies off the map is an object
/// fault at the step's end.
#[test]
fn a_delta_without_a_prototype_or_off_the_map() {
    let few: Vec<ObjectTemplate> = (0..3).map(|k| delta_of(k, 0x1FE)).collect();
    let (mut cells, mut objects, end) = delta_end(1 << 2, [5, 5, 0], &few);
    let mut log = Log::default();
    let r = paint(
        &mut Stream::new(3, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
        Course::Lower,
        false,
        end,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(rivers_on(&cells, 0)[5], ".....~....");
    assert_eq!(objects.placed(), []);
    // Toward W (k = 0) from the last column: the stroke to (10, 5).
    let deltas: Vec<ObjectTemplate> = (0..9).map(|k| delta_of(k, 0x1FE)).collect();
    let (mut cells, mut objects, _) = delta_end(1 << 0, [7, 5, 0], &deltas);
    let at = [9, 5, 0];
    cell(&mut cells, at).tile_data |= RIVER_END | 1 << 8;
    let end = End {
        last: cells.index(9, 5, 0).unwrap(),
        point: at,
    };
    let r = paint(
        &mut Stream::new(3, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
        Course::Lower,
        false,
        end,
    );
    assert_eq!(
        r,
        Err(RiverFault::Stroke(StrokeFault::OffMap { x: 10, y: 5 }))
    );
}

/// A 10 × 10 rock map whose Water Wheel's entrance is at `wheel`, with the grass cells `grass`,
/// `rivers` of them marked as a river or source (bit 29) and `ends` as an end (bit 30, with the
/// directions of +0x28 bits 8-11 given), the lake, the wheel and the deltas as prototypes.
fn walled(
    wheel: [i32; 3],
    grass: &[[i32; 3]],
    rivers: &[[i32; 3]],
    ends: &[([i32; 3], u32)],
    deltas: &[ObjectTemplate],
) -> (Cells, Objects) {
    let mut cells = map(10, 1, u32::from(ROCK));
    for &at in grass {
        land(&mut cells, at, GRASS);
    }
    for &at in rivers {
        cell(&mut cells, at).tile_data |= RIVER;
    }
    for &(at, bits) in ends {
        cell(&mut cells, at).tile_data |= RIVER_END | bits << 8;
    }
    let mut lines = vec![object(WATER_WHEEL, 0, [1, 1], true)];
    lines.extend_from_slice(deltas);
    let mut objects = Objects::new(&lines, &settings(), MapFormat::SoD, 1);
    place(&mut objects, &mut cells, &[(0, wheel)]);
    (cells, objects)
}

// covers: RMG-RDR-008, RMG-RDR-009
/// A flood run dry paints nothing unless the last neighbour it examined (N of the last cell
/// taken, the last on the map) carries the target bit: the course's start is then painted alone
/// (a wheel's entrance on an earlier river: its cost 0); a refused cell (cost 32 000, previous
/// (-1, -1, -1)) sends the walk before the cells (the original reads, for a lower course writes,
/// there and strokes about 2³² cells); the last cell taken on the first row puts the painter
/// off the map (its N point).
#[test]
fn a_flood_run_dry_paints_from_its_last_neighbour_with_the_bit() {
    let run = |cells: &mut Cells, objects: &mut Objects| {
        let mut log = Log::default();
        rivers(&mut Stream::new(9, &mut log), &input(true), objects, cells)
    };
    // Nothing reached, nothing with a bit: no river, no fault.
    let (mut cells, mut objects) = walled([5, 3, 0], &[[5, 3, 0], [5, 4, 0]], &[], &[], &[]);
    let before = rivers_on(&cells, 0);
    assert_eq!(run(&mut cells, &mut objects), Ok(()));
    assert_eq!(rivers_on(&cells, 0), before);
    // The entrance on an earlier river, its only way south: the last cell taken, (5, 4), has
    // the entrance as its N.
    let (mut cells, mut objects) =
        walled([5, 3, 0], &[[5, 3, 0], [5, 4, 0]], &[[5, 3, 0]], &[], &[]);
    assert_eq!(run(&mut cells, &mut objects), Ok(()));
    assert_eq!(rivers_on(&cells, 0)[3], ".....~....");
    assert_eq!(rivers_on(&cells, 0)[4], "..........");
    // A refused source north of the entrance: the walk from it goes before the cells.
    let (mut cells, mut objects) = walled([5, 3, 0], &[[5, 3, 0]], &[[5, 2, 0]], &[], &[]);
    assert_eq!(
        run(&mut cells, &mut objects),
        Err(GenerateError::Rivers(RiverFault::Outside { at: [-1; 3] }))
    );
    // The entrance on the first row: its N point is off the map, its W neighbour a refused
    // source.
    let (mut cells, mut objects) = walled([5, 0, 0], &[[5, 0, 0]], &[[4, 0, 0]], &[], &[]);
    assert_eq!(
        run(&mut cells, &mut objects),
        Err(GenerateError::Rivers(RiverFault::Stroke(
            StrokeFault::OffMap { x: 5, y: -1 }
        )))
    );
    // A lower course run dry whose last seed taken has the second seed, an end, as its N: the
    // seed painted alone.
    let (mut cells, mut objects) = walled(
        [5, 3, 0],
        &[[5, 3, 0], [3, 3, 0], [3, 2, 0], [4, 2, 0]],
        &[],
        &[([3, 2, 0], 0)],
        &[],
    );
    assert_eq!(run(&mut cells, &mut objects), Ok(()));
    assert_eq!(rivers_on(&cells, 0)[2], "...~......");
    assert_eq!(rivers_on(&cells, 0)[3], "..........");
}

// covers: RMG-RDR-015
/// An objective map leaves out the course the original's run ends at: nothing of it is painted,
/// marked or placed, and the next wheel's courses are laid. A course that can be finished is.
#[test]
fn an_objective_map_leaves_out_what_cannot_be_finished() {
    let leaves_out = RiverInput {
        leaves_out: true,
        ..input(true)
    };
    let run = |input: &RiverInput, cells: &mut Cells, objects: &mut Objects| {
        let mut log = Log::default();
        rivers(&mut Stream::new(9, &mut log), input, objects, cells)
    };
    // A refused source north of the entrance; the entrance on the first row, a refused source its
    // west; a lower seed off the map; the entrance off the map.
    for (wheel, grass, sources) in [
        ([5, 3, 0], vec![[5, 3, 0]], vec![[5, 2, 0]]),
        ([5, 0, 0], vec![[5, 0, 0]], vec![[4, 0, 0]]),
        ([1, 3, 0], vec![[1, 3, 0]], vec![]),
        ([-1, 3, 0], vec![], vec![]),
    ] {
        let (mut cells, mut objects) = walled(wheel, &grass, &sources, &[], &[]);
        objects.take_fault();
        let (mut marked, mut kept) = (cells.clone(), objects.clone());
        assert!(run(&input(true), &mut cells.clone(), &mut objects.clone()).is_err());
        assert_eq!(run(&leaves_out, &mut cells, &mut objects), Ok(()));
        // Beside the floods' costs the marks alone: as on a map without a wheel.
        mouths(&mut marked, true);
        for (now, before) in cells.cells().iter().zip(marked.cells()) {
            assert_eq!((now.tile, now.tile_data), (before.tile, before.tile_data));
        }
        assert_eq!((objects.placed(), kept.take_fault()), (kept.placed(), None));
        // The next wheel, on a source of its own: its upper course is its entrance's cell, as in the
        // original.
        let next = [7, 6, 0];
        for at in [next, [7, 7, 0]] {
            land(&mut cells, at, GRASS);
        }
        cell(&mut cells, next).tile_data |= RIVER;
        place(&mut objects, &mut cells, &[(0, next)]);
        assert_eq!(run(&leaves_out, &mut cells, &mut objects), Ok(()));
        assert_eq!(rivers_on(&cells, 0)[6], ".......~..", "{wheel:?}");
    }
    // A delta: placed where its water is on the map, the course left out where it is not.
    let deltas: Vec<ObjectTemplate> = (0..9).map(|k| delta_of(k, 0x1FE)).collect();
    for (at, bits, row) in [
        ([5, 5, 0], 1 << 2, "....~~~~.."),
        ([7, 9, 0], 1 << 1, ".........."),
    ] {
        let (mut cells, mut objects, end) = delta_end(bits, at, &deltas);
        let mut log = Log::default();
        let r = paint(
            &mut Stream::new(3, &mut log),
            &leaves_out,
            &mut objects,
            &mut cells,
            Course::Lower,
            false,
            end,
        );
        assert_eq!(r, Ok(()));
        assert_eq!(rivers_on(&cells, 0)[at[1] as usize], row);
        let placed = usize::from(row.contains('~'));
        assert_eq!(
            (objects.placed().len(), log.draws.is_empty()),
            (placed, placed == 0)
        );
    }
}

// covers: RMG-RDR-007, RMG-RDR-009
/// The step's faults: a wheel's entrance off the map, a lower seed off the map (the original
/// sets the cell its index names), a delta whose entrance is off the map (an object fault at the
/// step's end); and their messages.
#[test]
fn the_steps_faults() {
    let run = |cells: &mut Cells, objects: &mut Objects| {
        let mut log = Log::default();
        rivers(&mut Stream::new(9, &mut log), &input(true), objects, cells)
    };
    let (mut cells, mut objects) = walled([1, 3, 0], &[[1, 3, 0]], &[], &[], &[]);
    assert_eq!(
        run(&mut cells, &mut objects),
        Err(GenerateError::Rivers(RiverFault::Outside {
            at: [-1, 3, 0]
        }))
    );
    let (mut cells, mut objects) = walled([-1, 3, 0], &[], &[], &[], &[]);
    assert_eq!(objects.take_fault(), Some(ObjectFault::Outside));
    assert_eq!(
        run(&mut cells, &mut objects),
        Err(GenerateError::Rivers(RiverFault::Outside {
            at: [-1, 3, 0]
        }))
    );
    // The lower course west from its seed (3, 3) to the delta site (1, 3) toward E: the delta's
    // anchor and entrance at (-1, 4).
    let deltas: Vec<ObjectTemplate> = (0..9)
        .map(|k| ObjectTemplate {
            actions: 1,
            passability: (1 << 48) - 2,
            ..delta_of(k, 0x1FE)
        })
        .collect();
    let (mut cells, mut objects) = walled(
        [5, 3, 0],
        &[[5, 3, 0], [3, 3, 0], [2, 3, 0], [1, 3, 0], [0, 3, 0]],
        &[],
        &[([1, 3, 0], 1 << 2)],
        &deltas,
    );
    let error = GenerateError::Objects {
        step: 15,
        fault: ObjectFault::Outside,
    };
    assert_eq!(run(&mut cells, &mut objects), Err(error.clone()));
    assert_eq!(rivers_on(&cells, 0)[3], "~~~~......");
    assert_eq!(format!("{error}"), "step 15, an object: Outside");
    assert_eq!(
        format!(
            "{}",
            GenerateError::Rivers(RiverFault::Outside { at: [-1; 3] })
        ),
        "step 15, the rivers: Outside { at: [-1, -1, -1] }"
    );
}

// covers: RMG-RDR-008, RMG-RDR-009
/// A lower course refuses a cell beside an earlier river (bit 31) and enters a delta site only
/// against its direction: here the site (6, 6) toward E is entered moving W, never moving E.
#[test]
fn a_lower_course_keeps_off_rivers_and_enters_deltas_from_inland() {
    let deltas: Vec<ObjectTemplate> = (0..9).map(|k| delta_of(k, 0x1FE)).collect();
    // Seeds (3, 6), (3, 5), (4, 5); the corridor east along row 6 to the site at (6, 6) toward
    // E: entered moving E, refused (after its draw); the flood runs dry.
    let row = [
        [3, 6, 0],
        [3, 5, 0],
        [4, 5, 0],
        [4, 6, 0],
        [5, 6, 0],
        [6, 6, 0],
    ];
    let (mut cells, mut objects) = walled([5, 6, 0], &row, &[], &[([6, 6, 0], 1 << 2)], &deltas);
    land(&mut cells, [5, 6, 0], GRASS);
    let mut log = Log::default();
    let r = rivers(
        &mut Stream::new(1, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(objects.placed().len(), 1);
    // The same site toward W: entered moving E, its delta placed at (6, 6) + (4, 1).
    let (mut cells, mut objects) = walled([5, 6, 0], &row, &[], &[([6, 6, 0], 1 << 0)], &deltas);
    let r = rivers(
        &mut Stream::new(1, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(objects.placed()[1].position, [10, 7, 0]);
    // A river's band across the corridor: the course refused at (5, 6).
    let (mut cells, mut objects) = walled([5, 6, 0], &row, &[], &[([6, 6, 0], 1 << 0)], &deltas);
    cell(&mut cells, [5, 6, 0]).tile_data |= RIVER_BAND;
    let r = rivers(
        &mut Stream::new(1, &mut log),
        &input(true),
        &mut objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(objects.placed().len(), 1);
}

// covers: RMG-RDR-008
/// RMG-QUIRK-21's fourth item both ways: as read (`cosmetic`) a course runs under an object (an
/// obstacle on its corridor); fixed it refuses a cell holding an object, the course runs dry,
/// but still ends on its source's cell under the source's own object.
#[test]
fn rivers_run_under_objects_only_with_the_cosmetic_flag_on() {
    for cosmetic in [true, false] {
        for (obstacles, row) in [
            (
                &[[7, 5, 0]][..],
                if cosmetic { "...~.~~~~." } else { "...~......" },
            ),
            (&[][..], "...~.~~~~."),
        ] {
            let (mut cells, mut objects) = wheel(GRASS, obstacles);
            let mut log = Log::default();
            let r = rivers(
                &mut Stream::new(5, &mut log),
                &input(cosmetic),
                &mut objects,
                &mut cells,
            );
            assert_eq!(r, Ok(()));
            assert_eq!(rivers_on(&cells, 0)[5], row, "{cosmetic} {obstacles:?}");
        }
    }
}
