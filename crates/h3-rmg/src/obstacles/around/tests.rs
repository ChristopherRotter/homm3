//! The scores of a popped cell at once against [`Fill::score`], which is ported as read, position
//! by position: the candidates, the draw's choice and the whole step on random maps (each seed
//! fixed, so what they reach does not change), and the paths the original's data never take.

use alloc::string::String;
use alloc::vec;

use super::*;
use crate::cells::OBSTACLES;
use crate::generate::{StepState, Stream, Trace};
use crate::objects::ObjectFault;
use crate::objects::tests::{line, settings};
use crate::obstacles::{
    MASK48, OBSTACLE_TYPES, ObstacleInput, SITE_OBSTACLE_WEIGHT, allows, modifier, obstacles,
};
use crate::part::ObjectTemplate;
use crate::settings::MapFormat;

impl Land {
    /// The candidates in order, prototypes with their rows.
    pub(in crate::obstacles) fn list(&self) -> Vec<(usize, usize)> {
        let row = |[p, form, choice]: [usize; 3]| (p, self.forms[form].choices[choice].row);
        self.order.iter().copied().map(row).collect()
    }
}

#[cfg(feature = "lab")]
impl crate::ObstacleFill<'_> {
    fn lines(&self) -> &[[Line; LINES]] {
        &self.fill.around.lines
    }
}

/// Splitmix64: the tests' own numbers.
struct Numbers(u64);

impl Numbers {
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

    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }

    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.below(list.len() as u64) as usize]
    }
}

#[derive(Debug, Default)]
struct Log(Vec<(u32, u32)>);

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.0.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
}

/// A step's input and map.
struct Case {
    templates: Vec<ObjectTemplate>,
    rows: Vec<Obstacle>,
    cells: Cells,
    objects: Objects,
    cosmetic: bool,
}

impl Case {
    fn input(&self) -> ObstacleInput<'_> {
        ObstacleInput {
            templates: &self.templates,
            rows: &self.rows,
            cosmetic: self.cosmetic,
        }
    }

    /// `side` × `side` cells and two levels: two thirds of the obstacles' templates in twos of one
    /// look, the rest of the templates no obstacle (without a row); values as the original's and,
    /// with `odd`, others.
    fn random(n: &mut Numbers, side: i32, odd: bool) -> Self {
        let kinds = 4 + n.below(5) as usize;
        let mut templates: Vec<ObjectTemplate> = Vec::new();
        for k in 0..kinds {
            let (width, height) = (1 + n.below(8) as u8, 1 + n.below(6) as u8);
            let drawn = ObjectTemplate {
                passability: MASK48 & (n.next() | n.next() & n.next()),
                width: if n.one_in(3) { width } else { 1 + width % 3 },
                height: if n.one_in(3) { height } else { 1 + height % 3 },
                colour: MASK48 & !(n.next() & n.next()),
                overlay: u8::from(n.one_in(6)),
                editor_terrains: if n.one_in(2) {
                    0x1FF
                } else {
                    n.below(0x200) as u16
                },
                terrains: 0x100 >> n.below(2),
                ..line(OBSTACLE_TYPES[k % 5] as u32, 0)
            };
            if k > 0 && n.one_in(2) {
                let class = OBSTACLE_TYPES[k % 5] as u32;
                templates.push(ObjectTemplate {
                    class,
                    picture: String::from("other.def"),
                    ..templates[k - 1].clone()
                });
            } else {
                templates.push(drawn);
            }
        }
        // An entrance beside its body, and a body alone.
        templates.push(ObjectTemplate {
            passability: MASK48 & !1,
            actions: 2,
            width: 2,
            ..line(5, 0)
        });
        templates.push(line(6, 0));
        // A row for most of the obstacles' types and first terrains.
        let mut rows: Vec<Obstacle> = Vec::new();
        for (class, terrain) in
            (0..5).flat_map(|k| [(OBSTACLE_TYPES[k], 0), (OBSTACLE_TYPES[k], 1)])
        {
            if n.one_in(8) {
                continue;
            }
            let values = if odd {
                [5, 30, 6000, -5000, 1 << 25, i32::MIN]
            } else {
                [5, 10, 30, -5000, -10, 100]
            };
            rows.push(Obstacle {
                object_type: class as i32,
                subtype: 0,
                terrain,
                modifiers: core::array::from_fn(|_| n.of(&[-5000, -2000, -10, 0, 5, 5, 10, 10])),
                adjacent: (0..10).map(|_| n.of(&values)).collect(),
                overlap: (0..10).map(|_| n.of(&values)).collect(),
            });
        }
        for row in &mut rows {
            // The part gives one value per row.
            row.adjacent.truncate(10);
        }
        let count = rows.len();
        for row in &mut rows {
            row.adjacent.truncate(count);
            row.overlap.truncate(count);
        }
        let mut cells = Cells::new(side, 2);
        let mixed = n.one_in(2);
        for c in cells.cells_mut() {
            let land = if mixed && n.one_in(5) {
                n.below(10) as u32
            } else {
                2
            };
            c.tile = (c.tile & !0x3F) | land;
            c.tile_data &= !KEPT;
            c.tile_data |= if n.one_in(3) { OBSTACLES } else { 0 };
            c.tile_data |= if n.one_in(30) { KEPT } else { 0 };
            c.tile_data &= if n.one_in(40) { !FREE } else { !0 };
            c.pending_guard = u32::from(n.one_in(50));
        }
        let mut objects = Objects::new(&templates, &settings(), MapFormat::SoD, 1);
        for _ in 0..n.below(4 * side as u64) {
            let p = n.below(templates.len() as u64) as usize;
            let at = [
                n.below(side as u64) as i32,
                n.below(side as u64) as i32,
                n.below(2) as i32,
            ];
            // An entrance off the map is a fault: such an object is not placed.
            if p != templates.len() - 2 || at[0] > 0 {
                objects.add(&mut cells, p, at);
            }
        }
        Self {
            templates,
            rows,
            cells,
            objects,
            cosmetic: n.one_in(2),
        }
    }
}

/// The candidates over a popped cell of `land` as `rmg_obstacle_fill_from` meets them, one by one:
/// the prototype, its position and the positive score.
fn one_by_one(f: &Fill<'_>, land: usize, [x, y, z]: [i32; 3]) -> Vec<(usize, [i32; 3], i32)> {
    let mut out = Vec::new();
    for &p in OBSTACLE_TYPES.iter().flat_map(|&ty| f.objects.group(ty)) {
        let kind = &f.kinds[p];
        let Some(row) = kind.row else { continue };
        if modifier(&f.rows[row], land) <= REFUSED || !allows(kind.lands, land as u32) {
            continue;
        }
        for [c, r] in cells_of(kind.blocking) {
            let at = [x + c, y + r, z];
            let score = f.score(p, row, at);
            if score > 0 {
                out.push((p, at, score));
            }
        }
    }
    out
}

/// The candidate `left` falls on, walked as the original does.
fn walked(candidates: &[(usize, [i32; 3], i32)], mut left: i32) -> (usize, [i32; 3]) {
    let mut i = 0;
    while i + 1 < candidates.len() {
        left = left.wrapping_sub(candidates[i].2);
        if left < 0 {
            break;
        }
        i += 1;
    }
    (candidates[i].0, candidates[i].1)
}

/// Every free cell's scores at once against those one by one: the sum and the choice of the
/// `lefts`. The cells with a candidate.
fn compare(case: &mut Case, lefts: &[i32]) -> usize {
    let (width, height, levels) = case.cells.size();
    let (mut cells, mut objects) = (case.cells.clone(), case.objects.clone());
    let input = case.input();
    let mut f = Fill::new(&input, &mut cells, &mut objects);
    let mut scores = Scores::default();
    let mut found = 0;
    for z in 0..levels {
        for [y, x] in (0..height).flat_map(|y| (0..width).map(move |x| [y, x])) {
            let cell = f.cells.clamped(x, y, z);
            if cell.tile_data & FREE == 0 || cell.land() == u32::from(ROCK) {
                continue;
            }
            let land = cell.land() as usize;
            let expected = one_by_one(&f, land, [x, y, z]);
            let candidates = f.candidates(land);
            f.weigh(&candidates, [x, y, z], &mut scores);
            let sum = (expected.iter()).fold(0i32, |sum, c| sum.wrapping_add(c.2));
            assert_eq!(
                scores.sum,
                (!expected.is_empty()).then_some(sum),
                "{x} {y} {z}"
            );
            let all: i64 = expected.iter().map(|c| i64::from(c.2)).sum();
            for &left in lefts.iter().filter(|&&left| i64::from(left) < all) {
                let (p, right) = scores.walk(&candidates, left);
                assert_eq!((p, stands([x, y, z], right)), walked(&expected, left));
            }
            found += usize::from(!expected.is_empty());
        }
    }
    found
}

/// Step 13 as it was before the scores were joined: every prototype and position by
/// [`Fill::score`].
fn step_one_by_one(case: &mut Case, stream: &mut Stream<'_, Log>) -> Option<ObjectFault> {
    let (templates, rows) = (case.templates.clone(), case.rows.clone());
    let input = ObstacleInput {
        templates: &templates,
        rows: &rows,
        cosmetic: case.cosmetic,
    };
    let (width, height, levels) = case.cells.size();
    let marked = |c: &crate::cells::Cell| {
        c.tile_data & (OBSTACLES | FREE) == OBSTACLES | FREE && c.land() != u32::from(ROCK)
    };
    let mut fault = None;
    for z in 0..levels {
        for [y, x] in (0..height).flat_map(|y| (0..width).map(move |x| [y, x])) {
            if !marked(case.cells.clamped(x, y, z)) {
                continue;
            }
            let mut stack = vec![[x, y, z]];
            while let Some([x, y, z]) = stack.pop() {
                let cell = *case.cells.clamped(x, y, z);
                if cell.tile_data & FREE == 0 || cell.land() == u32::from(ROCK) {
                    continue;
                }
                // Made anew for every cell: nothing is kept from the one before.
                let f = Fill::new(&input, &mut case.cells, &mut case.objects);
                let found = one_by_one(&f, cell.land() as usize, [x, y, z]);
                if found.is_empty() {
                    continue;
                }
                let sum = found.iter().fold(0i32, |sum, c| sum.wrapping_add(c.2));
                let drawn = stream.draw(SITE_OBSTACLE_WEIGHT).cast_signed();
                if sum == 0 {
                    fault = fault.or(Some(ObjectFault::Weight));
                    continue;
                }
                let (p, [ax, ay, az]) = walked(&found, drawn % sum);
                case.objects.created(p);
                case.objects.add(&mut case.cells, p, [ax, ay, az]);
                let shape = case.objects.prototypes()[p].shape;
                for v in (ay - shape.height).max(0)..(ay + 2).min(height) {
                    for u in (ax - shape.width).max(0)..(ax + 2).min(width) {
                        let c = case.cells.clamped_mut(u, v, az);
                        if marked(c) {
                            if c.pending_guard & 1 == 0 {
                                c.tile_data &= !OBSTACLES;
                            }
                            stack.push([u, v, az]);
                        }
                    }
                }
            }
        }
    }
    for c in case.cells.cells_mut() {
        if c.tile_data & (KEPT | FREE) == FREE
            && c.land() != u32::from(ROCK)
            && c.pending_guard & 1 == 0
        {
            c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
        }
    }
    fault.or(case.objects.take_fault())
}

// covers: RMG-OBS-006
/// On random maps the scores at once are those of [`Fill::score`], at every free cell, with
/// RMG-QUIRK-21's flag on and off, and the draw picks the same prototype and position.
#[test]
fn the_scores_at_once_are_those_of_each_position() {
    let mut n = Numbers(1);
    let mut found = 0;
    for k in 0..48 {
        let mut case = Case::random(&mut n, 12, k % 3 == 0);
        let lefts: [i32; 6] = core::array::from_fn(|k| n.below(1 << (3 * k)) as i32);
        found += compare(&mut case, &lefts);
    }
    assert!(found > 5000, "{found}");
}

// covers: RMG-OBS-004, RMG-OBS-005, RMG-OBS-006, RMG-OBS-007
/// On random maps the whole step draws, places and marks as the step that scores each position by
/// itself on the map as it then stands.
#[test]
fn the_step_is_the_one_that_scores_each_position_by_itself() {
    let mut n = Numbers(2);
    let mut placed = 0;
    for k in 0..40 {
        let mut case = Case::random(&mut n, 14, k % 4 == 0);
        let seed = n.next() as u32;
        let (mut cells, mut objects) = (case.cells.clone(), case.objects.clone());
        let (mut log, mut expected) = (Log::default(), Log::default());
        let result = obstacles(
            &mut Stream::new(seed, &mut log),
            &case.input(),
            &mut cells,
            &mut objects,
        );
        let fault = step_one_by_one(&mut case, &mut Stream::new(seed, &mut expected));
        assert_eq!(result.is_err(), fault.is_some());
        assert_eq!(log.0, expected.0);
        assert_eq!(cells, case.cells);
        assert_eq!(objects.placed(), case.objects.placed());
        placed += log.0.len();
    }
    assert!(placed > 1000, "{placed}");
}

/// A `width` × `height` obstacle of `class` blocked on `blocked`, every cell visible.
fn obstacle(class: usize, width: u8, height: u8, blocked: &[[i32; 2]]) -> ObjectTemplate {
    let blocked = blocked
        .iter()
        .fold(0, |set, &[c, r]| set | 1 << (8 * r + c));
    ObjectTemplate {
        passability: MASK48 & !blocked,
        width,
        height,
        ..line(class as u32, 0)
    }
}

/// `templates` on grass, a row each with the Adjacent values `adjacent` for the objects of the
/// others.
fn grass(templates: Vec<ObjectTemplate>, adjacent: &[i32], cosmetic: bool) -> Case {
    let rows = (templates.iter())
        .map(|t| Obstacle {
            object_type: t.class as i32,
            subtype: 0,
            terrain: 0,
            modifiers: [10; 9],
            adjacent: adjacent.to_vec(),
            overlap: vec![1; adjacent.len()],
        })
        .collect();
    let mut cells = Cells::new(20, 1);
    for c in cells.cells_mut() {
        c.tile = (c.tile & !0x3F) | 2;
        c.tile_data &= !KEPT;
    }
    Case {
        objects: Objects::new(&templates, &settings(), MapFormat::SoD, 1),
        templates,
        rows,
        cells,
        cosmetic,
    }
}

// covers: RMG-OBS-006
/// More objects around a cell than a set holds: each position is scored by itself.
#[test]
fn a_crowd_of_objects_is_scored_position_by_position() {
    let templates = vec![
        obstacle(114, 1, 1, &[[0, 0]]),
        obstacle(115, 2, 1, &[[0, 0], [1, 0]]),
    ];
    let mut case = grass(templates, &[5, -3], true);
    for [x, y] in (0..20).flat_map(|y| (0..20).map(move |x| [x, y])) {
        if (x + 2 * y) % 5 > 1 {
            case.objects.add(&mut case.cells, 0, [x, y, 0]);
        }
    }
    let (mut cells, mut objects) = (case.cells.clone(), case.objects.clone());
    let input = case.input();
    let mut f = Fill::new(&input, &mut cells, &mut objects);
    let land = f.candidates(2);
    f.weigh(&land, [10, 10, 0], &mut Scores::default());
    assert_eq!(f.around.near.len(), NEAR);
    assert_eq!(compare(&mut case, &[0, 7, 100]), 160);
}

// covers: RMG-OBS-006
/// An object interleaved with the candidate sets its score to −5000: refused, unless those after
/// it add more. Values that wrap can do that with none of them positive.
#[test]
fn an_interleaved_object_refuses_unless_those_after_it_add_more() {
    for (value, score) in [(11, 0), (6000, 1000), (i32::MIN, i32::MAX - 4999)] {
        let templates = vec![
            obstacle(114, 2, 2, &[[0, 1]]),
            obstacle(115, 1, 2, &[[0, 0], [0, 1]]),
            obstacle(116, 1, 1, &[[0, 0]]),
        ];
        let mut case = grass(templates, &[0, 7, value], true);
        case.objects.add(&mut case.cells, 1, [4, 5, 0]);
        case.objects.add(&mut case.cells, 2, [5, 3, 0]);
        let (mut cells, mut objects) = (case.cells.clone(), case.objects.clone());
        let input = case.input();
        let mut f = Fill::new(&input, &mut cells, &mut objects);
        let land = f.candidates(2);
        let mut scores = Scores::default();
        f.weigh(&land, [5, 4, 0], &mut scores);
        // The first choice's only position.
        assert_eq!(scores.each[0], score);
        assert_eq!(f.score(0, 0, [5, 5, 0]).max(0), score);
        compare(&mut case, &[0]);
    }
}

/// The lab's obstacles lifted, grown and taken back: the lines are those of the map as it then
/// stands (feature `lab`).
#[cfg(feature = "lab")]
#[test]
fn the_labs_changes_leave_the_lines_as_the_map_is() {
    let mut n = Numbers(3);
    let mut done = [0; 3];
    for k in 0..30 {
        let mut case = Case::random(&mut n, 14, k % 3 == 0);
        let (mut cells, mut objects) = (case.cells.clone(), case.objects.clone());
        let input = case.input();
        // As the lab gets a map: no cell blocked without an object, step 13 done, whatever it
        // refused.
        for i in 0..2 * 14 * 14 {
            if cells.objects_of(i).is_empty() {
                cells.cells_mut()[i].tile_data |= FREE;
            }
        }
        let mut log = Log::default();
        let mut stream = Stream::new(k, &mut log);
        let _ = obstacles(&mut stream, &input, &mut cells, &mut objects);
        let mut fill = crate::ObstacleFill::new(&input, &mut cells, &mut objects);
        let mut gone = Vec::new();
        for _ in 0..12 {
            fill.mark();
            let before = (gone.clone(), fill.cells().clone());
            for _ in 0..n.below(4) {
                let placed = fill.objects().placed().len() as u64;
                let object = n.below(placed) as usize;
                // The last two templates are no obstacles.
                let obstacle =
                    fill.objects().placed()[object].prototype < input.templates.len() - 2;
                if obstacle && !gone.contains(&object) {
                    fill.lift(object);
                    gone.push(object);
                    done[0] += 1;
                }
            }
            // Never over a cell without room or the entrances' marks.
            let free = |fill: &crate::ObstacleFill<'_>, i: usize| {
                fill.cells().cells()[i].tile_data & FREE != 0 && fill.on(i).is_empty()
            };
            let some: Vec<usize> = (0..24)
                .map(|_| n.below(2 * 14 * 14) as usize)
                .filter(|&i| free(&fill, i))
                .collect();
            let count = fill.objects().placed().len();
            fill.grow(
                &some[..some.len() / 2],
                &some[some.len() / 2..],
                n.next() as u32,
            );
            done[1] += fill.objects().placed().len() - count;
            assert_eq!(fill.lines(), Around::new(fill.cells()).lines);
            if n.one_in(2) {
                fill.undo();
                gone = before.0;
                done[2] += 1;
                assert_eq!(fill.lines(), Around::new(fill.cells()).lines);
                let marks = |c: &Cells| -> Vec<u32> {
                    let kept = |c: &crate::cells::Cell| c.tile_data & (FREE | KEPT);
                    c.cells().iter().map(kept).collect()
                };
                assert_eq!(marks(fill.cells()), marks(&before.1));
            }
        }
        let (cells, objects) = (fill.cells().clone(), fill.objects().clone());
        (case.cells, case.objects) = (cells, objects);
        compare(&mut case, &[0, 9]);
    }
    assert!(done.iter().all(|&d| d > 100), "{done:?}");
}
