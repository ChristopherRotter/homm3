//! Step 14 on small maps (RMG-RDR-001 to -004): the type's draw, the flood's costs and refusals,
//! the entrances' ways in and out, the monoliths' and gates' jumps (RMG-QUIRK-17 as read), the
//! walks back (the stretch of the type skipped, a new painter after a diagonal step or a level
//! change), the later roads following the earlier ones and the faults. The corpus's step 14
//! against the phase oracle is `h3-pack-rmg`'s.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use super::*;
use crate::generate::StepState;
use crate::objects::tests::{line, settings};
use crate::part::{ObjectSettings, ObjectTemplate};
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

const GRASS: u32 = 2;
/// Gravel, the type the walks lay.
const KIND: u32 = 2;
const TOWN: u32 = 98;

/// A `side` × `side` grass map of `levels` levels, every cell free, none kept free.
fn grass(side: i32, levels: i32) -> Cells {
    let mut cells = Cells::new(side, levels);
    for c in cells.cells_mut() {
        c.tile = GRASS;
        c.tile_data = FREE;
    }
    cells
}

fn cell(cells: &mut Cells, [x, y, z]: [i32; 3]) -> &mut Cell {
    cells.get_mut(x, y, z).unwrap()
}

/// The cell at `at` made `land` (8 water, 9 rock).
fn land(cells: &mut Cells, at: [i32; 3], land: u8) {
    let c = cell(cells, at);
    c.tile = (c.tile & !0x3F) | u32::from(land);
}

/// Level z's costs (+0x1C bits 0-15) row by row, "-" unreached.
fn costs(cells: &Cells, z: i32) -> Vec<String> {
    let (w, h, _) = cells.size();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| match cells.get(x, y, z).unwrap().near_cost() {
                    UNREACHED => String::from("-"),
                    c => format!("{c}"),
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// Level z's roads row by row: '#' a road of [`KIND`], '.' none.
fn roads_on(cells: &Cells, z: i32) -> Vec<String> {
    let (w, h, _) = cells.size();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| match road_kind(cells.get(x, y, z).unwrap()) {
                    0 => '.',
                    k if k == KIND as i32 => '#',
                    _ => '?',
                })
                .collect()
        })
        .collect()
}

/// A 1 × 1 line of `class` and `subclass` whose cell is its entrance.
fn visited(class: u32, subclass: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, subclass)
    }
}

/// Every class's settings clear but those of `classes`: not entered, from above, removable.
fn with(classes: &[(u32, [bool; 3])]) -> Vec<ObjectSettings> {
    let mut all = settings();
    for &(class, [not_entered, from_above, removable]) in classes {
        all[class as usize] = ObjectSettings {
            not_entered,
            from_above,
            removable,
            decoration: false,
            class_group: class as u8,
        };
    }
    all
}

/// `objects` with prototype `p` placed at each `(p, at)` on `cells`, in order.
fn place(objects: &mut Objects, cells: &mut Cells, at: &[(usize, [i32; 3])]) {
    for &(p, point) in at {
        objects.created(p);
        objects.add(cells, p, point);
    }
}

fn flood_of<'a>(
    cells: &Cells,
    objects: &'a Objects,
    one_way: &'a [usize],
    two_way: &'a [usize],
) -> Flood<'a> {
    Flood::new(cells, objects, one_way, two_way)
}

fn input<'a>(targets: &'a [[i32; 3]], one_way: &'a [usize], two_way: &'a [usize]) -> RoadInput<'a> {
    RoadInput {
        targets,
        one_way,
        two_way,
        cosmetic: true,
        one_way_monoliths: true,
    }
}

/// A seed whose first draw gives road type `kind`.
fn seed_of(kind: u32) -> u32 {
    (0u32..)
        .find(|&s| CrtRand::new(s).rand() % 3 + 1 == kind)
        .unwrap()
}

/// A chain of cells walked back: each the previous of the one before, the costs falling to 0 at
/// the last (its previous -1); every other cell unreached.
fn chain(cells: &mut Cells, points: &[[i32; 3]]) {
    for c in cells.cells_mut() {
        c.movement = UNREACHED;
        c.previous = [-1; 3];
    }
    for (k, &at) in points.iter().enumerate() {
        let c = cell(cells, at);
        c.movement = (points.len() - 1 - k) as u32;
        c.previous = points.get(k + 1).copied().unwrap_or([-1; 3]);
    }
}

/// A road of [`KIND`] on the cell at `at`.
fn road(cells: &mut Cells, at: [i32; 3]) {
    let c = cell(cells, at);
    c.tile = (c.tile & !ROAD) | KIND << 26;
}

// covers: RMG-RDR-001
/// The road type is drawn once, `rand() % 3 + 1`, before the targets are read: without any the
/// step fails (the original reads the first of none), with one nothing more happens, with one
/// off the map it fails, the map untouched.
#[test]
fn the_type_is_drawn_once_before_the_targets_are_read() {
    let objects = Objects::new(&[], &settings(), MapFormat::SoD, 1);
    let mut cells = grass(4, 1);
    let before = cells.clone();
    let off = [[1, 1, 0], [4, 0, 0]];
    for (targets, result) in [
        (&[][..], Err(RoadFault::NoTarget)),
        (&[[1, 1, 0]][..], Ok(())),
        (&off[..], Err(RoadFault::Outside { at: [4, 0, 0] })),
    ] {
        let mut log = Log::default();
        let r = roads(
            &mut Stream::new(7, &mut log),
            &input(targets, &[], &[]),
            &objects,
            &mut cells,
        );
        assert_eq!(r, result.map_err(GenerateError::Roads));
        assert_eq!(log.draws, [(SITE_ROAD_TYPE, CrtRand::new(7).rand())]);
        assert_eq!(cells, before);
    }
    assert_eq!(
        format!("{}", GenerateError::Roads(RoadFault::NoTarget)),
        "step 14, the roads: NoTarget"
    );
}

// covers: RMG-RDR-001, RMG-RDR-002, RMG-RDR-004
/// Two targets: one flood from the first (20 an orthogonal step, two cheaper than a diagonal's
/// 60), its costs left on the map, and a road of the drawn type walked back from the second
/// along the cells it came from, one draw per picture fitted.
#[test]
fn a_road_joins_two_targets_along_the_flood() {
    let objects = Objects::new(&[], &settings(), MapFormat::SoD, 1);
    let mut cells = grass(8, 1);
    let mut log = Log::default();
    let seed = seed_of(KIND);
    let r = roads(
        &mut Stream::new(seed, &mut log),
        &input(&[[1, 1, 0], [5, 1, 0]], &[], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    let mut expected = vec![String::from("........"); 8];
    expected[1] = String::from(".#####..");
    assert_eq!(roads_on(&cells, 0), expected);
    assert_eq!(
        costs(&cells, 0),
        [
            "40 20 40 60 80 100 120 140",
            "20 0 20 40 60 80 100 120",
            "40 20 40 60 80 100 120 140",
            "60 40 60 80 100 120 140 160",
            "80 60 80 100 120 140 160 180",
            "100 80 100 120 140 160 180 200",
            "120 100 120 140 160 180 200 220",
            "140 120 140 160 180 200 220 240",
        ]
    );
    let previous = |cells: &Cells, x, y| cells.get(x, y, 0).unwrap().previous;
    assert_eq!(previous(&cells, 5, 1), [4, 1, 0]);
    // Of two cells of cost 20, the first queued expands first.
    assert_eq!(previous(&cells, 2, 0), [1, 0, 0]);
    assert_eq!(previous(&cells, 1, 1), [-1; 3]);
    // The end, then each cell joined and the one it joins.
    assert_eq!(log.draws.len(), 1 + 9);
    assert!(
        log.draws[1..]
            .iter()
            .all(|&(site, _)| site == SITE_ROAD_RIVER_PICTURE)
    );
}

// covers: RMG-RDR-002, RMG-RDR-004
/// After a road is laid toward a target that is not the last, the flood from the same origin
/// runs again: the next road follows it (2 a step from road to road) and leaves it where it
/// turns away; from the second target the third is all road back to it, so nothing is painted.
/// The last flood, from the second target, stays on the map.
#[test]
fn later_roads_follow_the_earlier_ones() {
    let objects = Objects::new(&[], &settings(), MapFormat::SoD, 1);
    let mut cells = grass(8, 1);
    let mut log = Log::default();
    let r = roads(
        &mut Stream::new(seed_of(KIND), &mut log),
        &input(&[[1, 1, 0], [6, 1, 0], [6, 6, 0]], &[], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(
        roads_on(&cells, 0),
        [
            "........", ".######.", "......#.", "......#.", "......#.", "......#.", "......#.",
            "........",
        ]
    );
    let cost = |x, y| cells.get(x, y, 0).unwrap().near_cost();
    assert_eq!([cost(6, 1), cost(1, 1), cost(6, 6)], [0, 10, 10]);
    // Off the road: 20 a step, 60 diagonally.
    assert_eq!([cost(5, 0), cost(7, 7)], [22, 50]);
}

// covers: RMG-RDR-002
/// The flood refuses water, rock and cells that are not free (and the map's outside); a reset
/// keeps each cost's high half and clears the previous cell.
#[test]
fn the_flood_refuses_water_rock_and_blocked_cells() {
    let objects = Objects::new(&[], &settings(), MapFormat::SoD, 1);
    let mut cells = grass(3, 1);
    land(&mut cells, [1, 0, 0], WATER);
    land(&mut cells, [0, 1, 0], ROCK);
    cell(&mut cells, [1, 1, 0]).tile_data &= !FREE;
    let c = cell(&mut cells, [2, 2, 0]);
    c.movement = 0x1234 << 16;
    c.previous = [5, 5, 5];
    flood_of(&cells, &objects, &[], &[]).run(&mut cells, [0, 0, 0]);
    assert_eq!(costs(&cells, 0), ["0 - -", "- - -", "- - -"]);
    let c = cells.get(2, 2, 0).unwrap();
    assert_eq!((c.movement, c.previous), (0x1234_7D00, [-1; 3]));
}

// covers: RMG-RDR-002
/// An entrance (bit 22) whose first object's settings +1 (from above) and +2 (removable) are
/// clear is left only toward E, SE, S, SW and W and entered only not moving SE, S or SW; with +0
/// (not entered) set and +2 clear it is never entered. An entrance bit without an object is a
/// plain cell. A stale entry (the cell improved since) changes nothing.
#[test]
fn an_entrance_is_left_and_entered_as_its_settings_say() {
    let free = [false; 3];
    let above = [false, true, false];
    let removable = [false, false, true];
    let shut = [true, false, false];
    let shut_removable = [true, false, true];
    // Left from the town's entrance at (1, 1): the row above only round its sides.
    for (flags, row) in [
        (Some(free), "40 60 40"),
        (Some(above), "40 20 40"),
        (Some(removable), "40 20 40"),
        (None, "40 20 40"),
    ] {
        let (objects, mut cells) = town(flags);
        flood_of(&cells, &objects, &[], &[]).run(&mut cells, [1, 1, 0]);
        assert_eq!(costs(&cells, 0), [row, "20 0 20", "40 20 40"], "{flags:?}");
    }
    // Entered from (1, 0): not moving S unless from above or removable; never when shut.
    for (flags, grid) in [
        (Some(free), ["20 0 20", "40 60 40", "60 80 60"]),
        (Some(above), ["20 0 20", "40 20 40", "60 40 60"]),
        (Some(shut), ["20 0 20", "40 - 40", "60 80 60"]),
        (Some(shut_removable), ["20 0 20", "40 20 40", "60 40 60"]),
        (None, ["20 0 20", "40 20 40", "60 40 60"]),
    ] {
        let (objects, mut cells) = town(flags);
        flood_of(&cells, &objects, &[], &[]).run(&mut cells, [1, 0, 0]);
        assert_eq!(costs(&cells, 0), grid, "{flags:?}");
        if flags == Some(free) {
            assert_eq!(cells.get(1, 1, 0).unwrap().previous, [0, 1, 0]);
        }
    }
}

/// A 3 × 3 grass map with a town's entrance at (1, 1) of the town settings `flags` (none: an
/// entrance bit without an object).
fn town(flags: Option<[bool; 3]>) -> (Objects, Cells) {
    let mut cells = grass(3, 1);
    let Some(flags) = flags else {
        cell(&mut cells, [1, 1, 0]).tile_data |= ENTRANCE;
        return (Objects::new(&[], &settings(), MapFormat::SoD, 1), cells);
    };
    let mut objects = Objects::new(
        &[visited(TOWN, 0)],
        &with(&[(TOWN, flags)]),
        MapFormat::SoD,
        1,
    );
    place(&mut objects, &mut cells, &[(0, [1, 1, 0])]);
    (objects, cells)
}

/// A 7 × 7 map, its rows 3 to 6 water, its column 3 blocked, with monoliths of `classes` (an
/// entrance class and an exit class, subclass 0, then the exit class's subclass 1) at (1, 1),
/// (5, 1) and (0, 2), every monolith class entered from any side.
fn monoliths(classes: [u32; 2]) -> (Objects, Cells) {
    let mut cells = grass(7, 1);
    for y in 0..7 {
        for x in 0..7 {
            if y >= 3 {
                land(&mut cells, [x, y, 0], WATER);
            } else if x == 3 {
                cell(&mut cells, [x, y, 0]).tile_data &= !FREE;
            }
        }
    }
    let lines = [
        visited(classes[0], 0),
        visited(classes[1], 0),
        visited(classes[1], 1),
    ];
    let above = [false, true, false];
    let mut objects = Objects::new(
        &lines,
        &with(&[(43, above), (44, above), (45, above)]),
        MapFormat::SoD,
        1,
    );
    place(
        &mut objects,
        &mut cells,
        &[(0, [1, 1, 0]), (1, [5, 1, 0]), (2, [0, 2, 0])],
    );
    (objects, cells)
}

// covers: RMG-RDR-003
/// A monolith reaches every monolith of its list (one-way: entrances and exits alike, +0x14C0;
/// two-way +0x14D0) and subclass at + 50: from the exit side the one-way exit at (5, 1) leads
/// to its entrance at (1, 1) (RMG-QUIRK-17 as read), not to the other subclass's (0, 2). The
/// road walked back strokes from monolith to monolith on their row, across the wall between.
#[test]
fn monoliths_reach_their_list_and_subclass_both_ways() {
    let grid = [
        "110 90 110 - 60 40 20",
        "90 70 90 - 40 20 0",
        "110 90 110 - 60 40 20",
        "- - - - - - -",
        "- - - - - - -",
        "- - - - - - -",
        "- - - - - - -",
    ];
    let lists: [&[usize]; 2] = [&[0, 1, 2], &[]];
    for (classes, one_way, two_way) in [
        ([43, 44], lists[0], lists[1]),
        ([45, 45], lists[1], lists[0]),
    ] {
        let (objects, mut cells) = monoliths(classes);
        flood_of(&cells, &objects, one_way, two_way).run(&mut cells, [6, 1, 0]);
        assert_eq!(costs(&cells, 0), grid, "{classes:?}");
        assert_eq!(cells.get(1, 1, 0).unwrap().previous, [5, 1, 0]);
    }
    // RMG-QUIRK-17 off: a two-way monolith still leads both ways, on the entrances (here the
    // anchors).
    let (objects, mut cells) = monoliths([45, 45]);
    let mut flood = flood_of(&cells, &objects, &[], lists[0]);
    flood.as_read = false;
    flood.run(&mut cells, [6, 1, 0]);
    assert_eq!(costs(&cells, 0), grid);
    let (objects, mut cells) = monoliths([43, 44]);
    let mut log = Log::default();
    let r = roads(
        &mut Stream::new(seed_of(KIND), &mut log),
        &input(&[[6, 1, 0], [0, 1, 0]], lists[0], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    let mut expected = vec![String::from("......."); 7];
    expected[1] = String::from("#######");
    assert_eq!(roads_on(&cells, 0), expected);
}

/// A 7 × 7 map, its rows 3 to 6 water, its column 3 blocked, with a one-way entrance (43) and
/// exit (44) of subclass 0 two cells wide, their anchors (blocked) at (2, 1) and (5, 1), their
/// entrances one cell left of them, each entered from any side.
fn wide_monoliths() -> (Objects, Cells) {
    let mut cells = grass(7, 1);
    for y in 0..7 {
        for x in 0..7 {
            if y >= 3 {
                land(&mut cells, [x, y, 0], WATER);
            } else if x == 3 {
                cell(&mut cells, [x, y, 0]).tile_data &= !FREE;
            }
        }
    }
    let wide = |class| ObjectTemplate {
        passability: ((1 << 48) - 1) & !0b11,
        actions: 0b10,
        width: 2,
        ..line(class, 0)
    };
    let above = [false, true, false];
    let mut objects = Objects::new(
        &[wide(43), wide(44)],
        &with(&[(43, above), (44, above)]),
        MapFormat::SoD,
        1,
    );
    place(&mut objects, &mut cells, &[(0, [2, 1, 0]), (1, [5, 1, 0])]);
    (objects, cells)
}

// covers: RMG-RDR-003, RMG-RDR-004
/// RMG-QUIRK-17 off (`one_way_monoliths`): a one-way entrance leads to the exits of its subclass
/// only, at their entrance, and an exit nowhere; the road walked back ends at each side's
/// entrance, nothing painted across the jump. As read: the exit leads back, every jump lands on
/// the far monolith's anchor and the road runs straight across the wall and both anchors.
#[test]
fn monoliths_off_lead_one_way_to_entrances_and_no_road_crosses_a_jump() {
    let list: &[usize] = &[0, 1];
    for as_read in [true, false] {
        let (objects, mut cells) = wide_monoliths();
        let mut flood = flood_of(&cells, &objects, list, &[]);
        flood.as_read = as_read;
        flood.run(&mut cells, [6, 1, 0]);
        // From the exit's side the entrance's side is reached only as read.
        assert_eq!(cells.get(0, 1, 0).unwrap().near_cost() < UNREACHED, as_read);
        flood.run(&mut cells, [0, 1, 0]);
        let landing = if as_read { [5, 1, 0] } else { [4, 1, 0] };
        let c = cells.get(landing[0], landing[1], 0).unwrap();
        assert_eq!((c.near_cost(), c.previous), (70, [1, 1, 0]), "{as_read}");
        let (objects, mut cells) = wide_monoliths();
        let r = roads(
            &mut Stream::new(seed_of(KIND), &mut Log::default()),
            &RoadInput {
                one_way_monoliths: as_read,
                ..input(&[[0, 1, 0], [6, 1, 0]], list, &[])
            },
            &objects,
            &mut cells,
        );
        assert_eq!(r, Ok(()));
        // Off: each side's road ends at its entrance, (1, 1) and (4, 1), the exit's side around
        // its anchor along row 0; nothing on the anchors or the wall.
        let mut expected = vec![String::from("......."); 7];
        if as_read {
            expected[1] = String::from("#######");
        } else {
            expected[0] = String::from("....###");
            expected[1] = String::from("##..#.#");
        }
        assert_eq!(roads_on(&cells, 0), expected, "{as_read}");
    }
}

// covers: RMG-RDR-003, RMG-RDR-004
/// A subterranean gate reaches the same x, y on the other level at + 1; the road walked back
/// changes painter with the level.
#[test]
fn a_gate_leads_to_the_other_level() {
    let gates = |levels| {
        let mut cells = grass(3, levels);
        let mut objects = Objects::new(
            &[visited(GATE, 0)],
            &with(&[(GATE, [false, true, false])]),
            MapFormat::SoD,
            1,
        );
        let at: Vec<(usize, [i32; 3])> = (0..levels).map(|z| (0, [1, 1, z])).collect();
        place(&mut objects, &mut cells, &at);
        (objects, cells)
    };
    let (objects, mut cells) = gates(2);
    flood_of(&cells, &objects, &[], &[]).run(&mut cells, [0, 1, 0]);
    assert_eq!(costs(&cells, 0), ["20 40 60", "0 20 40", "20 40 60"]);
    assert_eq!(costs(&cells, 1), ["61 41 61", "41 21 41", "61 41 61"]);
    assert_eq!(cells.get(1, 1, 1).unwrap().previous, [1, 1, 0]);
    let mut log = Log::default();
    let r = roads(
        &mut Stream::new(seed_of(KIND), &mut log),
        &input(&[[0, 1, 0], [2, 1, 1]], &[], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(roads_on(&cells, 0), ["...", "##.", "..."]);
    assert_eq!(roads_on(&cells, 1), ["...", ".##", "..."]);
    // On one level the gate leads off the map: the fault is kept to the step's end.
    let (objects, mut cells) = gates(1);
    let r = roads(
        &mut Stream::new(seed_of(KIND), &mut Log::default()),
        &input(&[[0, 1, 0], [2, 1, 0]], &[], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(
        r,
        Err(GenerateError::Roads(RoadFault::Outside { at: [1, 1, 1] }))
    );
}

// covers: RMG-RDR-003
/// A monolith whose position is off the map is a fault, kept to the step's end.
#[test]
fn a_monolith_off_the_map_is_a_fault() {
    let mut cells = grass(3, 1);
    let mut objects = Objects::new(
        &[visited(TWO_WAY, 0)],
        &with(&[(TWO_WAY, [false, true, false])]),
        MapFormat::SoD,
        1,
    );
    place(&mut objects, &mut cells, &[(0, [1, 1, 0]), (0, [9, 9, 0])]);
    let r = roads(
        &mut Stream::new(1, &mut Log::default()),
        &input(&[[0, 1, 0], [2, 1, 0]], &[], &[0, 1]),
        &objects,
        &mut cells,
    );
    assert_eq!(
        r,
        Err(GenerateError::Roads(RoadFault::Outside { at: [9, 9, 0] }))
    );
}

// covers: RMG-RDR-004
/// A target the flood reached at more than 30 000 (here not at all: 32 000) gets no road; the
/// others do.
#[test]
fn a_target_beyond_the_flood_gets_no_road() {
    let objects = Objects::new(&[], &settings(), MapFormat::SoD, 1);
    let mut cells = grass(5, 1);
    for y in 0..5 {
        land(&mut cells, [2, y, 0], WATER);
    }
    let r = roads(
        &mut Stream::new(seed_of(KIND), &mut Log::default()),
        &input(&[[0, 0, 0], [4, 0, 0], [1, 2, 0]], &[], &[]),
        &objects,
        &mut cells,
    );
    assert_eq!(r, Ok(()));
    assert_eq!(
        roads_on(&cells, 0),
        ["#....", "#....", "##...", ".....", "....."]
    );
    // The last flood, from the second target, never reached the first.
    assert_eq!(cells.get(0, 0, 0).unwrap().near_cost(), UNREACHED);
}

// covers: RMG-RDR-004
/// The walk back: the stretch at its end already of the type skipped (a cell of the type and
/// cost 0 ends it), a painter per straight run on one level, a new one after a diagonal step or
/// a level change, a level change while skipping starting again on the new level; a painter's
/// fault kept, the walk ended.
#[test]
fn the_walk_back_skips_its_type_and_restarts_after_a_diagonal_or_a_level() {
    let walk = |points: &[[i32; 3]], roads: &[[i32; 3]]| {
        let mut cells = grass(4, 2);
        chain(&mut cells, points);
        for &at in roads {
            road(&mut cells, at);
        }
        let mut log = Log::default();
        let mut fault = None;
        let painted = trace(
            &mut cells,
            &mut Stream::new(1, &mut log),
            points[0],
            KIND,
            true,
            true,
            &mut fault,
        );
        assert_eq!(fault, None);
        (painted, cells, log.draws.len())
    };
    let row = |y| [[3, y, 0], [2, y, 0], [1, y, 0], [0, y, 0]];
    // The stretch at the end skipped, the rest painted.
    let (painted, cells, _) = walk(&row(0), &row(0)[..2]);
    assert!(painted);
    assert_eq!(roads_on(&cells, 0), ["####", "....", "....", "...."]);
    // A diagonal step: two painters, nothing between.
    let diagonal = [[3, 2, 0], [2, 1, 0], [1, 1, 0], [0, 1, 0]];
    let (painted, cells, _) = walk(&diagonal, &[]);
    assert!(painted);
    assert_eq!(roads_on(&cells, 0), ["....", "###.", "...#", "...."]);
    // After it, a stretch of the type down to the origin: skipped.
    let (painted, cells, _) = walk(&diagonal, &diagonal[1..]);
    assert!(painted);
    assert_eq!(roads_on(&cells, 0), ["....", "###.", "...#", "...."]);
    // All of the type: nothing painted, nothing drawn.
    let (painted, _, draws) = walk(&row(0), &row(0));
    assert_eq!((painted, draws), (false, 0));
    // A level change while painting, then while skipping.
    let levels = [[2, 2, 1], [1, 2, 1], [1, 2, 0], [0, 2, 0]];
    let (painted, cells, _) = walk(&levels, &[]);
    assert!(painted);
    assert_eq!(roads_on(&cells, 1), ["....", "....", ".##.", "...."]);
    assert_eq!(roads_on(&cells, 0), ["....", "....", "##..", "...."]);
    let skipped = [[2, 2, 1], [2, 2, 0], [1, 2, 0], [0, 2, 0]];
    let (painted, cells, _) = walk(&skipped, &skipped[..1]);
    assert!(painted);
    assert_eq!(roads_on(&cells, 1), ["....", "....", "..#.", "...."]);
    assert_eq!(roads_on(&cells, 0), ["....", "....", "###.", "...."]);
    // A previous cell off the map (never on a flood's walk): the painter's fault kept.
    let mut cells = grass(4, 1);
    chain(&mut cells, &[[1, 0, 0], [0, 0, 0]]);
    cell(&mut cells, [1, 0, 0]).previous = [-1, 0, 0];
    let mut fault = None;
    let painted = trace(
        &mut cells,
        &mut Stream::new(1, &mut Log::default()),
        [1, 0, 0],
        KIND,
        true,
        true,
        &mut fault,
    );
    assert!(painted);
    assert_eq!(
        fault,
        Some(RoadFault::Stroke(StrokeFault::OffMap { x: -1, y: 0 }))
    );
}
