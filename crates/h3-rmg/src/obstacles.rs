//! Step 13, the obstacles (survey `docs/rules/surveys/E14-generator.md` §2.4, "Step 13,
//! obstacles", "The depth grid (T6a)", "The score as read whole (T6a)"): from every cell marked
//! for obstacles (+0x28 bit 26), a fill of `rand_trn.txt`'s obstacles chosen by score and weight
//! (`rmg_obstacles_fill` 0x537970, `rmg_obstacle_fill_from` 0x5373A0, `rmg_obstacle_score`
//! 0x536BC0, `rmg_prototype_depth_grid` 0x532E40), each prototype linked to its row as
//! `rmg_rand_trn_read` 0x536560 links it; then every cell left passable made kept free.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use around::{Around, Land, Scores, Values, stands};

#[cfg(feature = "lab")]
use crate::cells::ENTRANCE;
use crate::cells::{Cells, FREE, KEPT, OBSTACLES};
use crate::generate::{GenerateError, Stream, Trace};
#[cfg(feature = "lab")]
use crate::objects::{Object, Shape};
use crate::objects::{ObjectFault, Objects};
use crate::painter::ROCK;
use crate::part::{OBJECT_TYPES, ObjectTemplate, Obstacle};

mod around;

/// The call site of step 13's weighted choice (`rmg_obstacle_weight_draw`): `rand() %` the
/// positive scores summed (signed), per cell popped that has a candidate.
pub const SITE_OBSTACLE_WEIGHT: u32 = 0x0053_76AA;

/// `rmg_obstacle_types` 0x6408EC: the 45 class groups (the generator's +0x34 vectors) step 13
/// takes its obstacles from, in order. Code, not data: the rows' own types need not name them
/// (a row's prototypes are found through their group, whatever the row's type).
pub(crate) const OBSTACLE_TYPES: [usize; 45] = [
    114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 125, 126, 127, 128, 129, 130, 131, 132, 133,
    134, 135, 136, 137, 138, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160,
    161, 206, 207, 208, 209, 210, 211,
];

/// The score that refuses (`rmg_obstacle_score`'s −5000), also the modifiers' tenth (rock's,
/// which the reader adds).
const REFUSED: i32 = -5000;

/// The masks' 48 bits.
const MASK48: u64 = (1 << 48) - 1;

/// The footprint the score's arrays hold: its flags 10 × 8 (the footprint widened by one), the
/// depth grid 8 columns of 6 rows.
const COLUMNS: i32 = 8;
const ROWS: i32 = 6;

/// An object's marks during one score (its +0x14 to +0x18, cleared at the score's end): its
/// depth at most the candidate's (+0x14), greater (+0x15), beside (+0x16), under a blocking cell
/// (+0x18). +0x17 (a depth compared) only lists the object, as every mark does.
const UNDER: u8 = 1;
const OVER: u8 = 2;
const ADJACENT: u8 = 4;
const OVERLAP: u8 = 8;

/// What the steps before 11 leave a cell to steps 11 and 13 (feature `lab`: [`ObstaclePlan`]).
#[cfg(feature = "lab")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanMark {
    /// +0x28 bit 26: an obstacle is grown from it.
    Obstacle,
    /// Neither: an obstacle grown from a cell beside may cover it.
    Loose,
    /// +0x28 bit 27: kept free.
    Kept,
}

/// The obstacle plan as step 10 leaves it, for the lab to change (feature `lab`;
/// [`Trace::plan_obstacles`]).
#[cfg(feature = "lab")]
#[derive(Debug)]
pub struct ObstaclePlan<'a> {
    cells: &'a mut Cells,
    objects: &'a [Object],
}

#[cfg(feature = "lab")]
impl<'a> ObstaclePlan<'a> {
    pub(crate) const fn new(cells: &'a mut Cells, objects: &'a [Object]) -> Self {
        Self { cells, objects }
    }

    /// The map as step 10 left it.
    pub const fn cells(&self) -> &Cells {
        self.cells
    }

    /// The objects placed so far.
    pub const fn objects(&self) -> &[Object] {
        self.objects
    }

    /// The mark of the cell of index `i` in the map's order; none where nothing may be built: an
    /// object's cell, rock, a pending Border Guard's.
    pub fn mark(&self, i: usize) -> Option<PlanMark> {
        Self::mark_of(&self.cells.cells()[i])
    }

    /// The marks step 6's lanes would leave drawn again from `seed` round the objects as placed: no
    /// zone's walls, nothing joined.
    pub fn lanes(&self, seed: u32) -> Vec<Option<PlanMark>> {
        let cells = crate::plan::lanes_again(self.cells, seed);
        cells.cells().iter().map(Self::mark_of).collect()
    }

    fn mark_of(c: &crate::cells::Cell) -> Option<PlanMark> {
        let bit = |b| c.tile_data & b != 0;
        if !bit(FREE) || bit(ENTRANCE) || c.land() == u32::from(ROCK) || c.pending_guard & 1 != 0 {
            None
        } else if bit(OBSTACLES) {
            Some(PlanMark::Obstacle)
        } else if bit(KEPT) {
            Some(PlanMark::Kept)
        } else {
            Some(PlanMark::Loose)
        }
    }

    /// Marks the cell of index `i`; nothing where [`ObstaclePlan::mark`] is none.
    pub fn set(&mut self, i: usize, mark: PlanMark) {
        if self.mark(i).is_none() {
            return;
        }
        let bits = match mark {
            PlanMark::Obstacle => OBSTACLES,
            PlanMark::Loose => 0,
            PlanMark::Kept => KEPT,
        };
        let c = &mut self.cells.cells_mut()[i];
        c.tile_data = (c.tile_data & !(OBSTACLES | KEPT)) | bits;
    }
}

/// The obstacles of a map with its roads laid, for the lab to change (feature `lab`;
/// [`Trace::refine_obstacles`]): taken away, and grown again as step 13 grows them.
#[cfg(feature = "lab")]
#[derive(Debug)]
pub struct ObstacleFill<'a> {
    fill: Fill<'a>,
    /// The objects taken off the map, still among the placed ones.
    gone: Vec<usize>,
    /// What was done since [`ObstacleFill::mark`], the last last.
    log: Vec<Done>,
}

#[cfg(feature = "lab")]
#[derive(Debug, Clone, Copy)]
enum Done {
    /// The object lifted, and its place among the gone.
    Lifted(usize),
    /// The last of the placed objects added.
    Added,
    /// A cell's marks changed, and what they were.
    Marked(usize, u32),
}

#[cfg(feature = "lab")]
impl<'a> ObstacleFill<'a> {
    pub(crate) fn new(
        input: &ObstacleInput<'a>,
        cells: &'a mut Cells,
        objects: &'a mut Objects,
    ) -> Self {
        Self {
            fill: Fill::new(input, cells, objects),
            gone: Vec::new(),
            log: Vec::new(),
        }
    }

    /// The map.
    pub const fn cells(&self) -> &Cells {
        self.fill.cells
    }

    /// The objects, the obstacles last in the order they were grown; those lifted still among them, on
    /// no cell.
    pub const fn objects(&self) -> &Objects {
        self.fill.objects
    }

    /// The objects on the cell of index `i` in the map's order, by their index among the placed.
    pub fn on(&self, i: usize) -> &[u32] {
        self.fill.cells.objects_of(i)
    }

    /// Takes the obstacle `object` off the map; its cells are left kept free.
    pub fn lift(&mut self, object: usize) {
        let o = self.fill.objects.placed()[object];
        let shape = self.fill.objects.prototypes()[o.prototype].shape;
        let lifted = self.fill.cells.lift(object as u32, &shape, o.position);
        self.note(lifted);
        self.gone.push(object);
        self.log.push(Done::Lifted(object));
        let [x, y, z] = o.position;
        for (c, r) in (0..shape.height).flat_map(|r| (0..shape.width).map(move |c| (c, r))) {
            if let Some(i) = self.fill.cells.index(x - c, y - r, z)
                && self.fill.cells.cells()[i].tile_data & FREE != 0
            {
                self.set(i, KEPT);
            }
        }
    }

    /// An object placed once is lifted and one lifted placed again without a fault; were there one, the
    /// generation ends with it ([`Objects::fail`]).
    fn note(&mut self, done: Result<(), ObjectFault>) {
        if let Err(fault) = done {
            self.fill.objects.fail(fault);
        }
    }

    /// The cell's marks set to `bits`.
    fn set(&mut self, i: usize, bits: u32) {
        let c = &mut self.fill.cells.cells_mut()[i];
        let old = c.tile_data & (OBSTACLES | KEPT);
        c.tile_data = (c.tile_data & !(OBSTACLES | KEPT)) | bits;
        self.fill.around.again(self.fill.cells, i);
        self.log.push(Done::Marked(i, old));
    }

    /// The cells under the footprint `shape` at `position` read again for the scores: one of its
    /// objects came or went.
    fn again(&mut self, shape: &Shape, [x, y, z]: [i32; 3]) {
        for (c, r) in (0..shape.height).flat_map(|r| (0..shape.width).map(move |c| (c, r))) {
            if let Some(i) = self.fill.cells.index(x - c, y - r, z) {
                self.fill.around.again(self.fill.cells, i);
            }
        }
    }

    /// Grows obstacles from the cells `from`, in their order, as step 13 does from those marked for
    /// them, over `from` and `loose` alone, with the draws of `seed`. Every other cell is kept free.
    pub fn grow(&mut self, from: &[usize], loose: &[usize], seed: u32) {
        let (w, h, _) = self.fill.cells.size();
        from.iter().for_each(|&i| self.set(i, OBSTACLES));
        loose.iter().for_each(|&i| self.set(i, 0));
        let mut trace = crate::generate::NoTrace;
        let mut stream = Stream::from(h3_kernel::rng::CrtRand::new(seed), &mut trace);
        let before = self.fill.objects.placed().len();
        for &i in from {
            let c = &self.fill.cells.cells()[i];
            if c.tile_data & (OBSTACLES | FREE) == OBSTACLES | FREE && c.land() != u32::from(ROCK) {
                let i = i as i32;
                let at = [i % w, i / w % h, i / (w * h)];
                self.fill.fill_from(&mut stream, at);
            }
        }
        let after = self.fill.objects.placed().len();
        (before..after).for_each(|_| self.log.push(Done::Added));
        for &i in from.iter().chain(loose) {
            let free = self.fill.cells.cells()[i].tile_data & FREE != 0;
            self.set(i, if free { KEPT } else { 0 });
        }
    }

    /// What is done from here on [`ObstacleFill::undo`] takes back.
    pub fn mark(&mut self) {
        self.log.clear();
    }

    /// Back to the last [`ObstacleFill::mark`].
    pub fn undo(&mut self) {
        while let Some(done) = self.log.pop() {
            match done {
                Done::Added => {
                    let last = self.fill.objects.placed().len() - 1;
                    let o = self.fill.objects.placed()[last];
                    let shape = self.fill.objects.prototypes()[o.prototype].shape;
                    let lifted = self.fill.cells.lift(last as u32, &shape, o.position);
                    self.note(lifted);
                    self.again(&shape, o.position);
                    self.fill.objects.drop_last();
                    // An object lifted after it was added goes with it.
                    self.gone.retain(|&g| g != last);
                }
                Done::Lifted(object) => {
                    let o = self.fill.objects.placed()[object];
                    let shape = self.fill.objects.prototypes()[o.prototype].shape;
                    let placed = self.fill.cells.place(object as u32, &shape, o.position);
                    self.note(placed);
                    self.again(&shape, o.position);
                    self.gone.retain(|&g| g != object);
                }
                Done::Marked(i, old) => {
                    let c = &mut self.fill.cells.cells_mut()[i];
                    c.tile_data = (c.tile_data & !(OBSTACLES | KEPT)) | old;
                    self.fill.around.again(self.fill.cells, i);
                }
            }
        }
    }

    /// The lifted objects forgotten: every index among the placed ones counts them no more.
    pub(crate) fn finish(mut self) {
        let gone: alloc::collections::BTreeSet<usize> = self.gone.drain(..).collect();
        for object in gone.into_iter().rev() {
            self.fill.objects.forget(self.fill.cells, object);
        }
    }
}

/// What step 13 reads of a prototype besides its shape (`rmg_prototype` +0x10 and +0x24; its
/// template's +0x14, +0x3C); a set of its footprint's cells has bit 8r + c for the cell [c, r], as
/// the masks.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Kind {
    /// +0x10: its `rand_trn.txt` row, by its index (the row's +0x0); none without one.
    row: Option<usize>,
    /// The template's +0x14, the third column's terrains (the editor's; the character `k` is
    /// the original's bit 8 − `k`): the lands a blocking cell may stand on.
    lands: u16,
    /// +0x24: `depth[c][r]` ([`depth_grid`]).
    depth: [[i32; ROWS as usize]; COLUMNS as usize],
    /// The footprint's visible cells (the template's +0x3C, the colour mask) within the masks'
    /// 8 × 6.
    visible: u64,
    /// Those that are blocking (+0x4 clear; a blocking cell is visible: +0x4 holds NOT the colour
    /// mask).
    blocking: u64,
    /// The first candidate the score reads the same of, but for the row.
    alike: usize,
    /// Its footprint is past the arrays' 8 × 6.
    oversized: bool,
}

/// The cells [c, r] of `set`, by rows then columns.
fn cells_of(mut set: u64) -> impl Iterator<Item = [i32; 2]> {
    core::iter::from_fn(move || {
        let k = set.trailing_zeros() as i32;
        let more = set != 0;
        set &= set.wrapping_sub(1);
        more.then_some([k & 7, k >> 3])
    })
}

impl Kind {
    /// The lands a blocking cell may stand on, bit = land ([`allows`]).
    fn allowed(&self) -> u16 {
        (0..9)
            .filter(|&land| allows(self.lands, land))
            .fold(0, |set, land| set | 1 << land)
    }
}

/// What step 13 reads besides the map and the objects: the part's object table (the prototypes'
/// templates), `rand_trn.txt`'s rows, and RMG-QUIRK-21's flag.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ObstacleInput<'a> {
    /// The part's object table, which the prototypes' `template` index.
    pub templates: &'a [ObjectTemplate],
    /// `rand_trn.txt`'s rows in order.
    pub rows: &'a [Obstacle],
    /// `quirk.rmg.cosmetic` (RMG-QUIRK-21's sixth item): a blocking cell's flag set to 1 as read
    /// (0x536D34), so the score never reads the Overlap column; clear, the flags kept.
    pub cosmetic: bool,
}

/// `rmg_rand_trn_read` 0x5368DD to 0x536A96: the row of a prototype filed in a class group whose
/// object settings +8 is `group_type`, of template `t`: its first terrain k (the least of 0 to 8
/// in +0x18, the fourth column; none: no row), then the last row whose type × 10 + terrain is
/// `group_type` × 10 + k (the original's two tables of 2 320 vectors by that key; a row past
/// them is written outside, RMG-QUIRK-4, the port linking by the key alone) and whose subtype is
/// the template's subclass.
// rule: RMG-OBS-005
fn row_of(rows: &[Obstacle], group_type: i32, t: &ObjectTemplate) -> Option<usize> {
    let k = (0..9).find(|&k| t.terrains >> (8 - k) & 1 != 0)?;
    let key = group_type.wrapping_mul(10).wrapping_add(k);
    rows.iter().rposition(|o| {
        o.object_type.wrapping_mul(10).wrapping_add(o.terrain) == key
            && o.subtype.cast_unsigned() == t.subclass
    })
}

/// Whether a row's key, its type × 10 + terrain, is one [`row_of`] looks for with `group_type`: of
/// a terrain 0 to 8.
fn of_type(row: &Obstacle, group_type: i32) -> bool {
    let key = row.object_type.wrapping_mul(10).wrapping_add(row.terrain);
    (0..9).contains(&key.wrapping_sub(group_type.wrapping_mul(10)))
}

/// `rmg_prototype_depth_grid` 0x532E40 for a footprint `width` × `height` (its first 8 columns
/// and 6 rows: the grid's) with the passable cells `passable` (+0x4), the visible ones `visible`
/// (+0x3C) and the overlay byte (+0x28) `overlay`, bit 8r + c the cell c columns left of and r
/// rows above the anchor: per column from the anchor leftward v starts at 1 (0 with the overlay,
/// unchanged then); per row above the first, a passable cell takes `depth[c − 1][r]` when c > 0
/// and that cell is not passable, else v + 1; a blocked one 1 when the cell below it is
/// passable, else v + 1; a visible cell keeps v. A blocked cell is visible (+0x4 holds NOT the
/// colour mask), so the value read to its right was written; the others stay 0 (the original's
/// memory, never read).
// rule: RMG-OBS-006
fn depth_grid(
    passable: u64,
    visible: u64,
    overlay: bool,
    width: i32,
    height: i32,
) -> [[i32; ROWS as usize]; COLUMNS as usize] {
    let mut depth = [[0; ROWS as usize]; COLUMNS as usize];
    let open = |r: i32, c: i32| passable >> (8 * r + c) & 1 != 0;
    for c in 0..width.min(COLUMNS) {
        let mut v = i32::from(!overlay);
        for r in 0..height.min(ROWS) {
            if r > 0 && !overlay {
                v = if open(r, c) {
                    if c > 0 && !open(r, c - 1) {
                        depth[(c - 1) as usize][r as usize]
                    } else {
                        v + 1
                    }
                } else if open(r - 1, c) {
                    1
                } else {
                    v + 1
                };
            }
            if visible >> (8 * r + c) & 1 != 0 {
                depth[c as usize][r as usize] = v;
            }
        }
    }
    depth
}

/// The depth of placed object `o` on (u, v), one of its footprint cells: within its grid while it
/// is 8 × 6 at most (past it the original reads past its grid; 0 here).
fn depth_at(objects: &Objects, kinds: &[Kind], o: u32, [u, v]: [i32; 2]) -> i32 {
    objects.placed().get(o as usize).map_or(0, |obj| {
        let grid = &kinds[obj.prototype].depth;
        let (c, r) = (obj.position[0] - u, obj.position[1] - v);
        grid.get(c as usize)
            .and_then(|column| column.get(r as usize))
            .copied()
            .unwrap_or(0)
    })
}

/// A row's modifier for `land` (its +0x4 + 4 × land): the nine read, rock's tenth −5000; a land
/// past rock, never on the map (the painters write 0 to 9), as rock's (the original reads past
/// the modifiers).
fn modifier(row: &Obstacle, land: usize) -> i32 {
    row.modifiers.get(land).copied().unwrap_or(REFUSED)
}

/// `bitset10_test` 0x5166E0 on a template's +0x14 for `land`: the character 8 − land; none for
/// rock (9) and past it (the original throws past 9, which no land reaches).
fn allows(lands: u16, land: u32) -> bool {
    8u32.checked_sub(land).is_some_and(|k| lands >> k & 1 != 0)
}

/// Step 13's state: the map, the objects, the rows and per prototype its [`Kind`]; per land 0 to
/// 9 the candidate prototypes with their rows in the order `rmg_obstacle_fill_from` meets them
/// ([`Fill::candidates`]); what the scores of a popped cell read of the map and the rows.
#[cfg_attr(feature = "lab", derive(Debug))]
struct Fill<'a> {
    cells: &'a mut Cells,
    objects: &'a mut Objects,
    rows: &'a [Obstacle],
    kinds: Vec<Kind>,
    /// Made when the first cell of the land is popped.
    lands: [Option<Land>; 10],
    values: Values,
    around: Around,
    cosmetic: bool,
}

impl<'a> Fill<'a> {
    /// The step's state for `input` on `cells` and `objects`: every prototype linked to its row
    /// ([`row_of`]: per class group its object settings +8, its own past the settings) and its
    /// depth grid computed ([`depth_grid`]; the original's once per prototype when first scored).
    // rule: RMG-OBS-005, RMG-OBS-006
    fn new(input: &ObstacleInput<'a>, cells: &'a mut Cells, objects: &'a mut Objects) -> Self {
        let mut kinds: Vec<Kind> = (objects.prototypes().iter().enumerate())
            .map(|(k, p)| {
                let t = &input.templates[p.template];
                let shape = &p.shape;
                let mask = t.colour & MASK48;
                let line = (1u64 << shape.width.clamp(0, COLUMNS)) - 1;
                let visible = (0..shape.height.min(ROWS)).fold(0, |set, r| set | line << (8 * r));
                let visible = visible & mask;
                Kind {
                    row: None,
                    lands: t.editor_terrains,
                    depth: depth_grid(
                        shape.passable,
                        mask,
                        t.overlay != 0,
                        shape.width,
                        shape.height,
                    ),
                    visible,
                    blocking: visible & !shape.passable,
                    alike: k,
                    oversized: shape.width > COLUMNS || shape.height > ROWS,
                }
            })
            .collect();
        for group in 0..OBJECT_TYPES {
            let group_type = objects
                .settings_of(group)
                .map_or(group as i32, |s| i32::from(s.class_group));
            // Most groups have no row to be linked to.
            if !input.rows.iter().any(|o| of_type(o, group_type)) {
                continue;
            }
            for &p in objects.group(group) {
                let t = &input.templates[objects.prototypes()[p].template];
                kinds[p].row = row_of(input.rows, group_type, t);
            }
        }
        // The depths come from the cells and the overlay byte.
        let mut alike = BTreeMap::new();
        for &p in OBSTACLE_TYPES.iter().flat_map(|&ty| objects.group(ty)) {
            let overlay = input.templates[objects.prototypes()[p].template].overlay != 0;
            let kind = &mut kinds[p];
            let read = (kind.lands, kind.visible, kind.blocking, overlay);
            kind.alike = *alike.entry(read).or_insert(p);
        }
        let around = Around::new(cells);
        Self {
            cells,
            objects,
            rows: input.rows,
            kinds,
            lands: Default::default(),
            values: Values::new(input.rows),
            around,
            cosmetic: input.cosmetic,
        }
    }
}

impl Fill<'_> {
    /// What a popped cell of `land` chooses among: the prototypes of [`OBSTACLE_TYPES`] with a row
    /// whose modifier for the land is above −5000, those whose template's +0x14 refuses it left
    /// out (the popped cell lies under a blocking cell of every position: each would score −5000).
    // rule: RMG-OBS-005
    fn candidates(&self, land: usize) -> Land {
        let rows = self.rows;
        let list = OBSTACLE_TYPES
            .iter()
            .flat_map(|&ty| self.objects.group(ty))
            .filter_map(|&p| self.kinds[p].row.map(|row| (p, row)))
            .filter(|&(p, row)| {
                modifier(&rows[row], land) > REFUSED && allows(self.kinds[p].lands, land as u32)
            });
        Land::new(list, land, rows, &self.kinds, self.cosmetic)
    }

    /// `rmg_obstacle_fill_from` 0x5373A0 from (x, y, z): a stack of cells, the given one first
    /// (its bit 26 kept). Per cell popped (the last pushed) that is free (bit 25) and not rock:
    /// per type of [`OBSTACLE_TYPES`] in order, per prototype of its class group in the vector's
    /// order with a row whose modifier for the cell's land is above −5000 (the format's tests,
    /// types 222 on below SoD and 165 on in RoE, refuse none: `Objects::new` filed none; those
    /// whose +0x14 refuses the land left out, [`Fill::candidates`]), per position with the cell
    /// under a blocking cell of its footprint (+0x4 clear; rows, then columns, the anchor at most a
    /// footprint right of and below the cell, on the map or not): [`Fill::score`], kept when
    /// positive (all at once: [`Fill::weigh`]). With a candidate, `rand() %` the scores summed
    /// (0x5376AA, signed, 32-bit) walked down them picks one; an object of it is created and
    /// placed through slot 1 ([`Objects::add`]); every cell of its footprint widened by one
    /// (clamped to the map) with bit 26, free and not rock loses bit 26 (unless +0x2C bit 0) and
    /// is pushed. A prototype past the arrays' 8 × 6 is skipped ([`ObjectFault::MaskBit`]: the
    /// original writes past its flags and its depth grid); the scores summing to 0 (32-bit) place
    /// nothing ([`ObjectFault::Weight`]: the original's `rand() % 0`).
    // rule: RMG-OBS-005, RMG-OBS-007
    fn fill_from<T: Trace>(&mut self, stream: &mut Stream<'_, T>, at: [i32; 3]) {
        let mut stack = alloc::vec![at];
        let mut scores = Scores::default();
        while let Some([x, y, z]) = stack.pop() {
            let cell = self.cells.clamped(x, y, z);
            if cell.tile_data & FREE == 0 || cell.land() == u32::from(ROCK) {
                continue;
            }
            // A land past rock, never on the map, has no candidates, as rock.
            let land = cell.land().min(u32::from(ROCK)) as usize;
            let candidates = match self.lands[land].take() {
                Some(known) => known,
                None => self.candidates(land),
            };
            if candidates.oversized {
                self.objects.fail(ObjectFault::MaskBit);
            }
            self.weigh(&candidates, [x, y, z], &mut scores);
            // `rand()` is at most 0x7FFF: the remainder is not negative.
            let drawn = (scores.sum)
                .map(|sum| (stream.draw(SITE_OBSTACLE_WEIGHT).cast_signed()).checked_rem(sum));
            if drawn == Some(None) {
                self.objects.fail(ObjectFault::Weight);
            }
            let chosen = (drawn.flatten()).map(|left| scores.walk(&candidates, left));
            self.lands[land] = Some(candidates);
            let Some((p, right)) = chosen else { continue };
            let [ax, ay, az] = stands([x, y, z], right);
            self.objects.created(p);
            self.objects.add(self.cells, p, [ax, ay, az]);
            let shape = self.objects.prototypes()[p].shape;
            let (width, height, _) = self.cells.size();
            for v in (ay - shape.height + 1).max(0)..(ay + 1).min(height) {
                for u in (ax - shape.width + 1).max(0)..(ax + 1).min(width) {
                    self.around.note(self.cells, [u, v, az]);
                }
            }
            for v in (ay - shape.height).max(0)..(ay + 2).min(height) {
                for u in (ax - shape.width).max(0)..(ax + 2).min(width) {
                    let c = self.cells.clamped_mut(u, v, az);
                    if c.tile_data & (OBSTACLES | FREE) == OBSTACLES | FREE
                        && c.land() != u32::from(ROCK)
                    {
                        if c.pending_guard & 1 == 0 {
                            c.tile_data &= !OBSTACLES;
                        }
                        stack.push([u, v, az]);
                    }
                }
            }
        }
    }

    /// `rmg_obstacle_score` 0x536BC0 for prototype `p` of row `row` at (x, y, z), its footprint
    /// at most 8 × 6. Pass 1, footprint rows then columns, cells on the map: a visible cell (+0x3C)
    /// flagged 2; a blocking one (+0x4 clear) also 4, then −5000 when its land is not in the
    /// template's +0x14 or it is kept free (bit 27), else, with RMG-QUIRK-21's flag
    /// (`faithful`), its flag set to 1 (0x536D34: its 2 and 4 lost), its land noted, and the 3 × 3
    /// around it flagged 1 within map columns 1 to the width and rows 1 to the height (row and
    /// column 0 never, one past the map's last may). The row's modifiers for the lands noted
    /// summed (32-bit): returned below −1000, −1 when none is positive. Pass 2, map rows y + 1
    /// down to y − height, columns x + 1 down to x − width, cells on the map with a flag that are
    /// blocked (bit 25 clear) or rock: per object on the cell in order, flag 2 its depth at its
    /// own footprint cell compared with the candidate's (greater: +0x15, else +0x14), flag 1
    /// +0x16, flag 4 +0x18; once an object has both +0x14 and +0x15 the cell's later objects are
    /// skipped. Per object marked, in the order first marked: +0x18 adds the row's Overlap value
    /// for its row (none: the score set to −5000), else +0x16 the row's Adjacent value (none:
    /// nothing); both +0x14 and +0x15 set the score to −5000 (later objects still add).
    ///
    /// The port tests pass 1's refusals and sums its lands before its flags (the flags are its
    /// own, so the result is the same), keeps the flags as three bit sets and walks pass 2 over
    /// the flagged cells in its order. The step asks it only where [`Fill::weigh`] cannot tell.
    // rule: RMG-OBS-006
    fn score(&self, p: usize, row: usize, [x, y, z]: [i32; 3]) -> i32 {
        let kind = &self.kinds[p];
        let (width, height, _) = self.cells.size();
        // The popped cell's level is on the map.
        let level = &self.cells.cells()[(width * height * z) as usize..];
        // Pass 1's refusals and lands first: its flags are its own, so a refusal anywhere in it
        // is its result, and the sum reads the lands alone (a set, bit = land).
        let mut noted = 0u16;
        for [c, r] in cells_of(kind.blocking) {
            let (u, v) = (x - c, y - r);
            if u < 0 || u >= width || v < 0 || v >= height {
                continue;
            }
            let cell = &level[(v * width + u) as usize];
            let land = cell.land();
            if !allows(kind.lands, land) || cell.tile_data & KEPT != 0 {
                return REFUSED;
            }
            // An allowed land is 0 to 8.
            noted |= 1 << land;
        }
        let own = &self.rows[row];
        let (mut score, mut positive) = (0i32, false);
        while noted != 0 {
            let m = modifier(own, noted.trailing_zeros() as usize);
            noted &= noted - 1;
            score = score.wrapping_add(m);
            positive |= m > 0;
        }
        if score < -1000 {
            return score;
        }
        if !positive {
            return -1;
        }
        // The flags as three sets of the widened footprint's cells, bit 10 i + j the cell j
        // columns left of and i rows above (x + 1, y + 1): set bits ascending are pass 2's order.
        let (mut visible, mut blocked, mut beside) = (0u128, 0u128, 0u128);
        for [c, r] in cells_of(kind.visible) {
            let (u, v) = (x - c, y - r);
            if u < 0 || u >= width || v < 0 || v >= height {
                continue;
            }
            let own_bit = 1u128 << (10 * (r + 1) + c + 1);
            visible |= own_bit;
            if kind.blocking >> (8 * r + c) & 1 == 0 {
                continue;
            }
            if self.cosmetic {
                visible &= !own_bit;
                beside |= own_bit;
            } else {
                blocked |= own_bit;
            }
            // The 3 × 3 within map columns 1 to the width and rows 1 to the height: per row a
            // run of columns x − u1 + 1 to x − u0 + 1.
            let (u0, u1) = ((u - 1).max(1), (u + 1).min(width));
            let (v0, v1) = ((v - 1).max(1), (v + 1).min(height));
            let mut run = ((1u128 << (u1 - u0 + 1)) - 1) << (10 * (y - v1 + 1) + x - u1 + 1);
            for _ in v0..=v1 {
                beside |= run;
                run <<= 10;
            }
        }
        let placed = self.objects.placed();
        let lists = (width * height * z) as usize;
        let mut marked: Vec<(u32, u8)> = Vec::new();
        let mut flagged = visible | blocked | beside;
        while flagged != 0 {
            let k = flagged.trailing_zeros() as i32;
            flagged &= flagged - 1;
            let (i, j) = (k / 10, k % 10);
            let (u, v) = (x + 1 - j, y + 1 - i);
            if u < 0 || u >= width || v < 0 || v >= height {
                continue;
            }
            let cell = &level[(v * width + u) as usize];
            if cell.tile_data & FREE != 0 && cell.land() != u32::from(ROCK) {
                continue;
            }
            let one = 1u128 << k;
            for &o in self.cells.objects_of(lists + (v * width + u) as usize) {
                let mut m = 0;
                while m < marked.len() && marked[m].0 != o {
                    m += 1;
                }
                if m == marked.len() {
                    marked.push((o, 0));
                }
                let marks = &mut marked[m].1;
                if visible & one != 0 {
                    // A visible flag lies on the footprint: within the grid.
                    let ours = kind.depth[(j - 1) as usize][(i - 1) as usize];
                    let theirs = depth_at(self.objects, &self.kinds, o, [u, v]);
                    *marks |= if theirs > ours { OVER } else { UNDER };
                }
                if beside & one != 0 {
                    *marks |= ADJACENT;
                }
                if blocked & one != 0 {
                    *marks |= OVERLAP;
                }
                if *marks & (UNDER | OVER) == UNDER | OVER {
                    break;
                }
            }
        }
        for (o, marks) in marked {
            let other = placed
                .get(o as usize)
                .and_then(|obj| self.kinds[obj.prototype].row);
            if marks & OVERLAP != 0 {
                // The part gives one score per row.
                score = other.map_or(REFUSED, |k| {
                    score.wrapping_add(own.overlap.get(k).copied().unwrap_or(0))
                });
            } else if marks & ADJACENT != 0
                && let Some(k) = other
            {
                score = score.wrapping_add(own.adjacent.get(k).copied().unwrap_or(0));
            }
            if marks & (UNDER | OVER) == UNDER | OVER {
                score = REFUSED;
            }
        }
        score
    }
}

/// Step 13 (`rmg_obstacles_fill` 0x537970): n the cells with bit 26; none: nothing. Else the
/// prototypes' rows and depth grids ([`Fill::new`]); per cell, level by level, row by row, that
/// has bit 26, is free (bit 25) and not rock when its turn comes, a fill from it
/// ([`Fill::fill_from`]); then every cell not kept free (bit 27), free, not rock and without a
/// pending guard (+0x2C bit 0) is made kept free (bit 27 set, 26 cleared). The progress
/// (276300 / n per cell) draws nothing.
///
/// # Errors
///
/// [`GenerateError::Objects`]: the step's first object fault.
// rule: RMG-OBS-004
pub(crate) fn obstacles<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &ObstacleInput<'_>,
    cells: &mut Cells,
    objects: &mut Objects,
) -> Result<(), GenerateError> {
    if cells.cells().iter().all(|c| c.tile_data & OBSTACLES == 0) {
        return Ok(());
    }
    let mut fill = Fill::new(input, cells, objects);
    let (width, height, levels) = fill.cells.size();
    for z in 0..levels {
        for y in 0..height {
            for x in 0..width {
                let c = fill.cells.clamped(x, y, z);
                if c.tile_data & (OBSTACLES | FREE) == OBSTACLES | FREE
                    && c.land() != u32::from(ROCK)
                {
                    fill.fill_from(stream, [x, y, z]);
                }
            }
        }
    }
    for c in fill.cells.cells_mut() {
        if c.tile_data & (KEPT | FREE) == FREE
            && c.land() != u32::from(ROCK)
            && c.pending_guard & 1 == 0
        {
            c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
        }
    }
    fill.objects.take_fault().map_or(Ok(()), |fault| {
        Err(GenerateError::Objects { step: 13, fault })
    })
}

#[cfg(test)]
mod tests;
