//! Step 13 on small maps (RMG-OBS-004 to -007): the rows linked, the depth grid, the score's two
//! passes and marks (RMG-QUIRK-21's sixth item both ways), the fill's choice by weight, its
//! pushes and the final pass, the faults. The corpus's step 13 against the phase oracle is
//! `h3-pack-rmg`'s.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::cells::Cell;
use crate::generate::StepState;
use crate::objects::tests::{line, settings};
use crate::part::ObjectSettings;
use crate::settings::MapFormat;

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
const SIDE: i32 = 8;

/// The masks' bits of the cells `[c, r]` (c columns left of, r rows above the anchor).
fn bits(cells: &[[i32; 2]]) -> u64 {
    cells.iter().fold(0, |b, &[c, r]| b | 1 << (8 * r + c))
}

/// An obstacle line of `class`, `width` × `height`, blocked on `blocked`, every cell visible,
/// dirt its first terrain (`line`'s), every land of the third column allowed.
fn obstacle(class: u32, width: u8, height: u8, blocked: &[[i32; 2]]) -> ObjectTemplate {
    ObjectTemplate {
        passability: MASK48 & !bits(blocked),
        width,
        height,
        ..line(class, 0)
    }
}

/// A row of `object_type` (subtype 0, dirt) whose grass modifier is `grass`, the others 0, with
/// `n` Adjacent and Overlap scores of 0.
fn row(object_type: i32, grass: i32, n: usize) -> Obstacle {
    let mut modifiers = [0; 9];
    modifiers[GRASS as usize] = grass;
    Obstacle {
        object_type,
        subtype: 0,
        terrain: 0,
        modifiers,
        adjacent: vec![0; n],
        overlap: vec![0; n],
    }
}

/// A `SIDE` × `SIDE` grass map, every cell free, none kept free, none marked.
fn grass() -> Cells {
    let mut cells = Cells::new(SIDE, 1);
    for c in cells.cells_mut() {
        c.tile = (c.tile & !0x3F) | GRASS;
        c.tile_data &= !KEPT;
    }
    cells
}

fn cell(cells: &mut Cells, x: i32, y: i32) -> &mut Cell {
    cells.get_mut(x, y, 0).unwrap()
}

/// The objects of `lines` in SoD, one zone generator.
fn objects_of(lines: &[ObjectTemplate]) -> Objects {
    Objects::new(lines, &settings(), MapFormat::SoD, 1)
}

/// Step 13 on `cells` and `objects` with seed `seed`: its result and draws.
fn run(
    lines: &[ObjectTemplate],
    rows: &[Obstacle],
    seed: u32,
    cells: &mut Cells,
    objects: &mut Objects,
) -> (Result<(), GenerateError>, Vec<(u32, u32)>) {
    let mut log = Log::default();
    let mut stream = Stream::new(seed, &mut log);
    let input = ObstacleInput {
        templates: lines,
        rows,
        cosmetic: true,
    };
    let result = obstacles(&mut stream, &input, cells, objects);
    (result, log.draws)
}

fn positions(objects: &Objects) -> Vec<[i32; 3]> {
    objects.placed().iter().map(|o| o.position).collect()
}

// covers: RMG-OBS-005
/// `rmg_rand_trn_read`'s link: the last row of the group's type, the template's first terrain of
/// its fourth column and its subclass; none without a terrain 0 to 8; by the key type × 10 +
/// terrain alone. Through the step's setup the type is the class group's own object settings +8
/// (the vector's, not the template's class), the group itself past the settings.
#[test]
fn a_prototype_takes_the_last_row_of_its_groups_type_terrain_and_subtype() {
    let rows = vec![
        row(114, 0, 5),
        Obstacle {
            subtype: 1,
            ..row(114, 0, 5)
        },
        row(114, 0, 5),
        Obstacle {
            terrain: 1,
            ..row(114, 0, 5)
        },
        row(120, 0, 5),
    ];
    let dirt = line(114, 0);
    assert_eq!(row_of(&rows, 114, &dirt), Some(2));
    assert_eq!(row_of(&rows, 114, &line(114, 1)), Some(1));
    assert_eq!(row_of(&rows, 114, &line(114, 2)), None);
    assert_eq!(row_of(&rows, 115, &dirt), None);
    // Sand (1) first: the fourth column's character 7 alone.
    let sand = ObjectTemplate {
        terrains: 1 << 7,
        ..dirt.clone()
    };
    assert_eq!(row_of(&rows, 114, &sand), Some(3));
    let none = ObjectTemplate {
        terrains: 0,
        ..dirt.clone()
    };
    assert_eq!(row_of(&rows, 114, &none), None);
    let mut alias = rows.clone();
    alias.push(Obstacle {
        object_type: 113,
        terrain: 10,
        ..row(114, 0, 5)
    });
    assert_eq!(row_of(&alias, 114, &dirt), Some(5));

    // Class 114 filed in group 120, whose settings name type 120.
    let mut filed = settings();
    filed[114] = ObjectSettings {
        class_group: 120,
        ..filed[114]
    };
    let lines = [dirt.clone()];
    let mut objects = Objects::new(&lines, &filed, MapFormat::SoD, 1);
    assert_eq!(objects.group(120), [0]);
    let mut cells = grass();
    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: true,
    };
    let fill = Fill::new(&input, &mut cells, &mut objects);
    assert_eq!(fill.kinds[0].row, Some(4));
    assert_eq!(fill.candidates(GRASS as usize).list(), [(0, 4)]);
    // No settings: every class its own group and type.
    let mut objects = Objects::new(&lines, &[], MapFormat::SoD, 1);
    let fill = Fill::new(&input, &mut cells, &mut objects);
    assert_eq!(fill.kinds[0].row, Some(2));
}

// covers: RMG-OBS-006
/// `rmg_prototype_depth_grid`: per column from the anchor leftward 1 at the foot, +1 upward, 1
/// on a blocked cell over a passable one, a passable cell beside a blocked one on its right takes
/// that one's value; a cell not visible keeps 0; with the overlay byte every cell 0.
#[test]
fn the_depth_grid_counts_up_each_column_from_its_foot() {
    let blocked = bits(&[[0, 1], [1, 1], [2, 1], [0, 2], [2, 2], [1, 0]]);
    let passable = MASK48 & !blocked;
    let visible = MASK48 & !bits(&[[2, 3]]);
    let grid = depth_grid(passable, visible, false, 3, 4);
    let mut expected = [[0; 6]; 8];
    expected[0] = [1, 1, 2, 3, 0, 0];
    expected[1] = [1, 2, 2, 3, 0, 0];
    expected[2] = [1, 1, 2, 0, 0, 0];
    assert_eq!(grid, expected);
    assert_eq!(depth_grid(passable, visible, true, 3, 4), [[0; 6]; 8]);
    // A footprint past 8 × 6 fills the grid's 8 columns and 6 rows only.
    assert_eq!(
        depth_grid(MASK48, MASK48, false, 9, 7)[7],
        [1, 2, 3, 4, 5, 6]
    );
}

// covers: RMG-OBS-004
/// No cell marked for obstacles: nothing drawn, placed or changed (the final pass too).
#[test]
fn a_map_without_obstacle_cells_is_left_alone() {
    let lines = [obstacle(114, 1, 1, &[[0, 0]])];
    let rows = [row(114, 10, 1)];
    let mut cells = grass();
    let before = cells.clone();
    let mut objects = objects_of(&lines);
    let (result, draws) = run(&lines, &rows, 7, &mut cells, &mut objects);
    assert_eq!(result, Ok(()));
    assert!(draws.is_empty());
    assert_eq!(cells, before);
    assert!(objects.placed().is_empty());
}

// covers: RMG-OBS-004, RMG-OBS-007
/// A marked block filled by one 1 × 1 obstacle per cell, one draw each: the first at the block's
/// first cell, then the last cell pushed (the start's widened footprint's marked cells, row by
/// row, lose bit 26); the start keeps its bit 26 under its obstacle. The final pass makes every
/// cell left free kept free.
#[test]
fn a_marked_block_is_filled_from_its_first_cell_by_the_stack() {
    let lines = [obstacle(114, 1, 1, &[[0, 0]])];
    let rows = [row(114, 10, 1)];
    let mut cells = grass();
    for y in 2..5 {
        for x in 2..5 {
            cell(&mut cells, x, y).tile_data |= OBSTACLES;
        }
    }
    let mut objects = objects_of(&lines);
    let (result, draws) = run(&lines, &rows, 7, &mut cells, &mut objects);
    assert_eq!(result, Ok(()));
    assert_eq!(draws.len(), 9);
    assert!(draws.iter().all(|d| d.0 == SITE_OBSTACLE_WEIGHT));
    let placed = positions(&objects);
    assert_eq!(placed[..2], [[2, 2, 0], [3, 3, 0]]);
    let mut sorted = placed.clone();
    sorted.sort_by_key(|&[x, y, _]| (y, x));
    let block: Vec<[i32; 3]> = (2..5)
        .flat_map(|y| (2..5).map(move |x| [x, y, 0]))
        .collect();
    assert_eq!(sorted, block);
    assert_eq!(objects.prototypes()[0].used, 9);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let c = *cell(&mut cells, x, y);
            let inside = (2..5).contains(&x) && (2..5).contains(&y);
            assert_eq!(c.tile_data & FREE == 0, inside, "({x}, {y})");
            assert_eq!(c.tile_data & KEPT != 0, !inside, "({x}, {y})");
            let start = [x, y] == [2, 2];
            assert_eq!(c.tile_data & OBSTACLES != 0, start, "({x}, {y})");
        }
    }
}

// covers: RMG-OBS-005, RMG-OBS-007
/// Two candidates of scores 10 and 30 on one cell (the second's passable cell no position, a
/// third's score −1 none): `rand() % 40` below 10 takes the first, else the second; both happen
/// over the seeds.
#[test]
fn the_candidates_are_drawn_by_their_scores_weight() {
    let lines = [
        obstacle(114, 1, 1, &[[0, 0]]),
        obstacle(115, 2, 1, &[[0, 0]]),
        obstacle(116, 1, 1, &[[0, 0]]),
    ];
    let rows = [row(114, 10, 3), row(115, 30, 3), row(116, 0, 3)];
    let mut seen = [false; 2];
    for seed in 0..24 {
        let mut cells = grass();
        cell(&mut cells, 4, 4).tile_data |= OBSTACLES;
        let mut objects = objects_of(&lines);
        let (result, draws) = run(&lines, &rows, seed, &mut cells, &mut objects);
        assert_eq!(result, Ok(()));
        assert_eq!(draws.len(), 1);
        let first = draws[0].1 % 40 < 10;
        let class = objects.placed()[0].class;
        assert_eq!(class, if first { 114 } else { 115 }, "{seed}");
        seen[usize::from(!first)] = true;
    }
    assert_eq!(seen, [true, true]);
}

// covers: RMG-OBS-004, RMG-OBS-005, RMG-OBS-007
/// A marked cell with a pending guard beside an obstacle placed is pushed but keeps bit 26, and
/// the final pass leaves it; a marked cell whose land no row allows is popped and takes nothing,
/// then made kept free. A marked rock cell and a marked blocked one start no fill; a fill started
/// on them takes nothing.
#[test]
fn pending_guards_rock_and_blocked_cells_are_left_marked() {
    let lines = [obstacle(114, 1, 1, &[[0, 0]])];
    let mut rows = [row(114, 10, 1)];
    rows[0].modifiers[DIRT as usize] = REFUSED;
    let mut cells = grass();
    for x in 1..4 {
        cell(&mut cells, x, 2).tile_data |= OBSTACLES;
    }
    for x in [1, 3] {
        let c = cell(&mut cells, x, 2);
        c.tile = (c.tile & !0x3F) | DIRT;
    }
    cell(&mut cells, 3, 2).pending_guard = 1;
    let rock = cell(&mut cells, 6, 6);
    rock.tile = (rock.tile & !0x3F) | u32::from(ROCK);
    rock.tile_data |= OBSTACLES;
    let blocked = cell(&mut cells, 6, 1);
    blocked.tile_data = (blocked.tile_data | OBSTACLES) & !FREE;
    let mut objects = objects_of(&lines);
    let (result, draws) = run(&lines, &rows, 7, &mut cells, &mut objects);
    assert_eq!(result, Ok(()));
    assert_eq!(draws.len(), 1);
    assert_eq!(positions(&objects), [[2, 2, 0]]);
    let guard = *cell(&mut cells, 3, 2);
    assert_eq!(
        guard.tile_data & (OBSTACLES | FREE | KEPT),
        OBSTACLES | FREE
    );
    let dirt = *cell(&mut cells, 1, 2);
    assert_eq!(dirt.tile_data & (OBSTACLES | FREE | KEPT), FREE | KEPT);
    for [x, y] in [[6, 6], [6, 1]] {
        let c = *cell(&mut cells, x, y);
        assert_eq!(c.tile_data & (OBSTACLES | KEPT), OBSTACLES, "({x}, {y})");
    }

    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: true,
    };
    let mut fill = Fill::new(&input, &mut cells, &mut objects);
    let mut log = Log::default();
    let mut stream = Stream::new(7, &mut log);
    fill.fill_from(&mut stream, [6, 6, 0]);
    fill.fill_from(&mut stream, [6, 1, 0]);
    assert!(log.draws.is_empty());
}

/// The step's state on `cells` and `objects` with RMG-QUIRK-21's flag `cosmetic`.
fn fill<'a>(input: &ObstacleInput<'a>, cells: &'a mut Cells, objects: &'a mut Objects) -> Fill<'a> {
    Fill::new(input, cells, objects)
}

// covers: RMG-OBS-006
/// Pass 1: footprint cells off the map and cells not visible are skipped; a blocking cell on a
/// land its template's third column refuses, or kept free, refuses (−5000); the modifiers of the
/// lands under blocking cells summed once per land: below −1000 returned, −1 when none is
/// positive.
#[test]
fn the_first_pass_refuses_and_sums_the_lands_modifiers() {
    let corner = obstacle(114, 2, 2, &[[0, 0], [1, 0], [0, 1], [1, 1]]);
    let hidden = ObjectTemplate {
        colour: MASK48 & !bits(&[[1, 0]]),
        ..obstacle(115, 2, 1, &[[0, 0]])
    };
    let picky = ObjectTemplate {
        editor_terrains: 0x1FF & !(1 << (8 - GRASS)),
        ..obstacle(116, 1, 1, &[[0, 0]])
    };
    let wide = obstacle(117, 3, 1, &[[0, 0], [1, 0], [2, 0]]);
    let lines = [corner, hidden, picky, wide];
    let mut rows = vec![
        row(114, 10, 4),
        row(115, 10, 4),
        row(116, 10, 4),
        row(117, 10, 4),
    ];
    rows[3].modifiers[DIRT as usize] = -3;
    let mut cells = grass();
    for x in [3, 5] {
        let c = cell(&mut cells, x, 4);
        c.tile = (c.tile & !0x3F) | DIRT;
    }
    cell(&mut cells, 1, 1).tile_data |= KEPT;
    let mut objects = objects_of(&lines);
    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: true,
    };
    let f = fill(&input, &mut cells, &mut objects);
    // Only (SIDE − 1, SIDE − 1) of the corner's footprint lies on the map.
    assert_eq!(f.score(0, 0, [SIDE, SIDE, 0]), 10);
    assert_eq!(f.score(0, 0, [2, 2, 0]), REFUSED);
    assert_eq!(f.score(1, 1, [4, 4, 0]), 10);
    assert_eq!(f.score(2, 2, [4, 4, 0]), REFUSED);
    // Grass and dirt twice: 10 − 3.
    assert_eq!(f.score(3, 3, [5, 4, 0]), 7);
    for (grass_modifier, score) in [(-2000, -2000), (0, -1)] {
        let mut cells = grass();
        let mut rows = rows.clone();
        rows[3].modifiers[GRASS as usize] = grass_modifier;
        let input = ObstacleInput {
            templates: &lines,
            rows: &rows,
            cosmetic: true,
        };
        let f = fill(&input, &mut cells, &mut objects);
        assert_eq!(f.score(3, 3, [5, 4, 0]), score);
    }
}

/// Object `line` placed at (x, y) through slot 1.
fn put(objects: &mut Objects, cells: &mut Cells, prototype: usize, x: i32, y: i32) {
    objects.created(prototype);
    objects.add(cells, prototype, [x, y, 0]);
}

// covers: RMG-OBS-006
/// Pass 2's Adjacent: an object with a row on a blocked cell beside a blocking cell adds the
/// candidate row's Adjacent value for its row, one without a row nothing; beside is clipped to
/// map columns and rows from 1, so at the map's corner only (1, 1) counts.
#[test]
fn objects_beside_a_blocking_cell_add_their_adjacent_value() {
    let lines = [
        obstacle(114, 1, 1, &[[0, 0]]),
        obstacle(115, 1, 1, &[[0, 0]]),
        line(5, 0),
    ];
    let mut rows = vec![row(114, 10, 2), row(115, 10, 2)];
    rows[0].adjacent = vec![3, 5];
    let mut cells = grass();
    let mut objects = objects_of(&lines);
    put(&mut objects, &mut cells, 1, 3, 3);
    put(&mut objects, &mut cells, 2, 5, 3);
    for [x, y] in [[1, 0], [0, 1], [1, 1]] {
        put(&mut objects, &mut cells, 1, x, y);
    }
    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: true,
    };
    let f = fill(&input, &mut cells, &mut objects);
    assert_eq!(f.score(0, 0, [4, 3, 0]), 15);
    assert_eq!(f.score(0, 0, [0, 0, 0]), 15);
}

// covers: RMG-OBS-006
/// Pass 2's depths: a visible passable cell over another object's blocked cell compares their
/// depths; one object both deeper and shallower than the candidate (interleaved) sets the score
/// to −5000 when its marks are read, the cell's later objects skipped, an object marked later
/// still adding its Adjacent value; an object under a visible cell not beside a blocking one adds
/// nothing.
#[test]
fn an_interleaved_object_refuses_but_later_ones_still_add() {
    // The candidate: (0, 1) blocked over three passable cells; column 1's depths 1 and 1.
    let candidate = obstacle(114, 2, 2, &[[0, 1]]);
    // The other: a 1 × 2 column, both blocked, depths 1 and 2.
    let column = obstacle(115, 1, 2, &[[0, 0], [0, 1]]);
    let lines = [
        candidate,
        column,
        obstacle(116, 1, 1, &[[0, 0]]),
        obstacle(117, 3, 1, &[[0, 0]]),
    ];
    let mut rows: Vec<Obstacle> = (114..118).map(|ty| row(ty, 10, 4)).collect();
    rows[0].adjacent = vec![0, 7, 11, 0];
    rows[3].adjacent = vec![0, 0, 11, 0];
    let mut cells = grass();
    let mut objects = objects_of(&lines);
    let (x, y) = (5, 5);
    put(&mut objects, &mut cells, 1, x - 1, y);
    // Skipped on the interleaved cell, marked on (x, y − 2) beside the blocking cell.
    put(&mut objects, &mut cells, 2, x - 1, y - 1);
    put(&mut objects, &mut cells, 2, x, y - 2);
    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: true,
    };
    let f = fill(&input, &mut cells, &mut objects);
    assert_eq!(f.kinds[0].depth[1][..2], [1, 1]);
    assert_eq!(f.kinds[1].depth[0][..2], [1, 2]);
    assert_eq!(f.score(0, 0, [x, y, 0]), REFUSED + 11);
    // Without the column the cell's other object counts beside, the one below too: 10 + 22.
    let mut cells = grass();
    let mut objects = objects_of(&lines);
    put(&mut objects, &mut cells, 2, x - 1, y - 1);
    put(&mut objects, &mut cells, 2, x, y - 2);
    let f = fill(&input, &mut cells, &mut objects);
    assert_eq!(f.score(0, 0, [x, y, 0]), 32);
    // A visible cell two columns from the blocking one: its object's depth compared, nothing
    // added.
    let mut cells = grass();
    let mut objects = objects_of(&lines);
    put(&mut objects, &mut cells, 2, x - 2, y);
    let f = fill(&input, &mut cells, &mut objects);
    assert_eq!(f.score(3, 3, [x, y, 0]), 10);
}

// covers: RMG-OBS-006
/// RMG-QUIRK-21's sixth item: a blocking cell over another object's blocked cell. As read
/// (`faithful`, its flag set to 1 at 0x536D34) the object counts beside, the row's Adjacent value;
/// with the flag off the flags are kept, so it counts under a blocking cell, the row's Overlap
/// value, and −5000 for an object without a row (its depth compared too, the candidate's not
/// shallower here).
#[test]
fn the_overlap_column_is_read_only_with_the_cosmetic_flag_off() {
    let lines = [
        obstacle(114, 2, 1, &[[0, 0], [1, 0]]),
        obstacle(115, 1, 1, &[[0, 0]]),
        line(5, 0),
    ];
    let mut rows = vec![row(114, 10, 2), row(115, 10, 2)];
    rows[0].adjacent = vec![0, 4];
    rows[0].overlap = vec![0, -20];
    let (x, y) = (4, 4);
    for (other, cosmetic, score) in [
        (1, true, 14),
        (1, false, -10),
        (2, true, 10),
        (2, false, REFUSED),
    ] {
        let mut cells = grass();
        let mut objects = objects_of(&lines);
        put(&mut objects, &mut cells, other, x - 1, y);
        let input = ObstacleInput {
            templates: &lines,
            rows: &rows,
            cosmetic,
        };
        let f = fill(&input, &mut cells, &mut objects);
        assert_eq!(f.score(0, 0, [x, y, 0]), score, "{other} {cosmetic}");
    }
}

// covers: RMG-OBS-005
/// A prototype past the score's 8 × 6 is refused with the masks' fault; scores summing to 0 in
/// 32 bits (four of 2³⁰) draw, then place nothing (`rand() % 0`): both end the step with the
/// fault.
#[test]
fn an_oversized_prototype_and_scores_summing_to_zero_are_refused() {
    let lines = [obstacle(114, 9, 1, &[[0, 0]])];
    let rows = [row(114, 10, 1)];
    let mut cells = grass();
    cell(&mut cells, 4, 4).tile_data |= OBSTACLES;
    let mut objects = objects_of(&lines);
    let (result, draws) = run(&lines, &rows, 7, &mut cells, &mut objects);
    assert_eq!(
        result,
        Err(GenerateError::Objects {
            step: 13,
            fault: ObjectFault::MaskBit
        })
    );
    assert!(draws.is_empty());

    let lines: Vec<ObjectTemplate> = (114..118)
        .map(|class| obstacle(class, 1, 1, &[[0, 0]]))
        .collect();
    let rows: Vec<Obstacle> = (114..118).map(|ty| row(ty, 1 << 30, 4)).collect();
    let mut cells = grass();
    cell(&mut cells, 4, 4).tile_data |= OBSTACLES;
    let mut objects = objects_of(&lines);
    let (result, draws) = run(&lines, &rows, 7, &mut cells, &mut objects);
    assert_eq!(
        result,
        Err(GenerateError::Objects {
            step: 13,
            fault: ObjectFault::Weight
        })
    );
    assert_eq!(draws.len(), 1);
    assert!(objects.placed().is_empty());
}
