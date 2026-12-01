//! Step 10's treasure pile (`rmg_treasure_pile`, `docs/exe/structs.toml`; survey
//! `docs/rules/surveys/E14-generator.md` §2.4, "A pile" and "The pile ring (T5a)", §3.2.10,
//! RMG-TRS-002, -003, -006 and -012; E14 T5d): a 16 × 16 one-level map of its own (+0x0), the box
//! of its cells that are not free (+0x18), its objects in order (+0x28) and its ring (+0x38). A
//! pile's target is drawn ([`target`], `rmg_pile_build` 0x546771), it is filled to it
//! ([`Pile::fill`], `rmg_pile_fill` 0x546520: the objects chosen by [`crate::choose`], the later
//! ones beside the earlier entrances, `rmg_pile_object_add` 0x535970 and `rmg_pile_site_fits`
//! 0x5355E0), its box computed ([`Pile::compute_box`], `rmg_pile_bounds_compute` 0x535DF0) and
//! its ring walked ([`Pile::trace`], `rmg_pile_outline_trace` 0x535EE0) and marked
//! ([`Pile::mark_ring`], bit 23).
//!
//! The guard (`rmg_pile_guard_place`: the marks, the ring filtered and drawn, the ring traced
//! again with [`Pile::retrace`]), the build as a whole, the placing in a zone and the commit are
//! [`crate::treasures`]': the pile's fields are open to them, its objects released and deleted by
//! [`Pile::discard_objects`].
use alloc::vec::Vec;

use crate::cells::{Cell, Cells, ENTRANCE, FREE, KEPT, OBSTACLES, RING};
use crate::choose::{Ask, ChoiceZone, ChooseInput, Chosen, choose};
use crate::generate::{Stream, Trace};
use crate::generators::Content;
use crate::guards::NewMonster;
use crate::objects::{
    BORDER_GUARDS, MONSTERS, NEIGHBOURS, ObjectFault, Objects, footprint_blocked,
};
use crate::painter::ROCK;

/// The call site of a pile's target (`rmg_pile_build`, `rmg_pile_target_draw`): `rand() %`
/// (high − low) (signed), added to low, per pile built when the band's high exceeds its low.
pub const SITE_PILE_TARGET: u32 = 0x0054_6771;

/// The call site of a later object's position (`rmg_pile_object_add`,
/// `rmg_pile_object_cell_draw`): `rand() %` the positions listed beside the pile's entrances
/// (unsigned, repeats counted), per object added after the first that has one.
pub const SITE_PILE_OBJECT_CELL: u32 = 0x0053_5B31;

/// The pile's map side (`rmg_zone_treasures_place` 0x547360: `rmg_map_init` 16, 16, 1).
pub(crate) const PILE_SIDE: i32 = 16;

/// The box without a cell that is not free (`rmg_pile_bounds_compute` 0x535DF6 to 0x535E0D: min
/// x and y 32000, max x + 1 and y + 1 −32000).
pub(crate) const NO_BOX: [i32; 4] = [32_000, 32_000, -32_000, -32_000];

/// The zone byte `rmg_pile_site_fits` tests the footprint with: none (a pile cell's, −1).
const NO_ZONE: i32 = -1;

/// The first object's tries (`rmg_pile_fill` 0x54657B to 0x546585).
const FIRST_TRIES: usize = 3;

/// A later object's null choices (0x54666E to 0x546678) and failed additions (0x546698 to
/// 0x5466A2) that end the fill.
const NULL_CHOICES: usize = 3;
const FAILED_ADDITIONS: usize = 3;

/// The rest that always asks for one more object (0x5465F8), whatever the total.
const REST_FLOOR: i32 = 1_500;

/// One of a pile's objects (+0x28's entries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PileObject {
    /// +0x8 to +0x10: its anchor on the pile's map (`rmg_map_place_object`'s position).
    pub position: [i32; 3],
    /// What it is.
    pub item: Item,
}

/// What a pile's object is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Item {
    /// A treasure the fill chose (`rmg_object_choose`): its generator, object and value.
    Treasure(Chosen),
    /// The guard monster (`rmg_pile_guard_place`, the last object).
    Guard(NewMonster),
    /// A seer hut of this prototype, alone in its pile (`rmg_seer_hut_place`, RMG-TRS-010).
    Hut(usize),
    /// A Keymaster's Tent's Border Guard of this prototype, its pile's guard
    /// (`rmg_keymaster_guard_pile_place`, RMG-TRS-009).
    BorderGuard(usize),
}

impl PileObject {
    /// Its prototype (+0x4; a seer hut's: its quest artifact's).
    pub(crate) const fn prototype(&self) -> usize {
        self.item.prototype()
    }

    /// Its entrance on the pile: its position less its template's +0x2C and +0x30 (the offsets of
    /// a template without one, [`crate::objects::NO_ENTRANCE`], too).
    pub(crate) fn entrance(&self, objects: &Objects) -> [i32; 2] {
        let shape = objects.prototypes()[self.prototype()].shape;
        [
            self.position[0].wrapping_sub(shape.entrance[0]),
            self.position[1].wrapping_sub(shape.entrance[1]),
        ]
    }
}

impl Item {
    /// Its prototype.
    pub(crate) const fn prototype(&self) -> usize {
        match self {
            Self::Treasure(chosen) => chosen.object.prototype,
            Self::Guard(monster) => monster.prototype,
            Self::Hut(prototype) | Self::BorderGuard(prototype) => *prototype,
        }
    }
}

/// What a fill asks (`rmg_pile_fill`'s arguments after the pile).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Goal {
    /// The target value t ([`target`]).
    pub target: i32,
    /// The density filter of every choice (the pick's second three tries).
    pub density: bool,
}

/// A treasure pile (`rmg_treasure_pile`, 0x64 bytes) as `rmg_pile_build` and its callees use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pile {
    /// +0x0: its map, 16 × 16, one level; each cell's objects are indices among
    /// [`Pile::objects`].
    pub cells: Cells,
    /// +0x18 to +0x24: min x, min y, max x + 1, max y + 1 of the cells not free
    /// ([`Pile::compute_box`]; [`NO_BOX`] without one).
    pub bounds: [i32; 4],
    /// +0x28: its objects in order, the guard last.
    pub objects: Vec<PileObject>,
    /// +0x38: the ring ([`Pile::trace`]), (x, y) on the pile, repeats kept.
    pub ring: Vec<[i32; 2]>,
    /// +0x48 set and +0x4C, +0x50: the guard's entrance as `rmg_pile_guard_place` records it
    /// (the guard's cell less the last treasure's entrance offsets, RMG-TRS-006); none while the
    /// pile is unguarded (`rmg_pile_build` clears +0x48).
    pub guard: Option<[i32; 2]>,
}

impl Pile {
    /// A pile as `rmg_pile_build` starts it ([`Pile::clear`]); its box [`NO_BOX`] (the original
    /// computes it before any read).
    pub(crate) fn new() -> Self {
        Self {
            cells: blank(),
            bounds: NO_BOX,
            objects: Vec::new(),
            ring: Vec::new(),
            guard: None,
        }
    }

    /// `rmg_pile_build`'s opening (0x5466E0 to 0x546761; `rmg_pile_reset` 0x535040 alike): its
    /// objects (not released nor deleted) and its ring emptied, every cell reset
    /// (`rmg_map_cell_reset`, [`Cell::RESET`]: bits 25 and 27, its object list emptied), then
    /// given land 0 with picture 0 and +0x28 bits 15 and 16 cleared (`rmg_map_cell_set_land`
    /// 0x546940 with zeros); unguarded (+0x48 cleared). The box is kept.
    pub(crate) fn clear(&mut self) {
        self.objects.clear();
        self.ring.clear();
        self.cells = blank();
        self.guard = None;
    }

    /// `rmg_map_place_object` 0x531EA0 on the pile: `item` listed last (+0x28) and put on the
    /// pile's map at `at` ([`Cells::place`]: its entrances bit 22, 26 cleared and 27 set, its other
    /// blocked cells without bit 25, both listing it). Its index among the pile's objects. A
    /// footprint past the masks' bits records [`ObjectFault::MaskBit`] in `objects`.
    pub(crate) fn place(&mut self, objects: &mut Objects, item: Item, at: [i32; 3]) -> usize {
        let index = self.objects.len();
        let shape = objects.prototypes()[item.prototype()].shape;
        if let Err(fault) = self.cells.place(index as u32, &shape, at) {
            objects.fail(fault);
        }
        self.objects.push(PileObject { position: at, item });
        index
    }

    /// Where a pile's first object of `prototype` stands, untested (`rmg_pile_fill` 0x546592 to
    /// 0x5465BC, `rmg_seer_hut_place` 0x54B632 to 0x54B664): ((W + width) / 2, (H + height) / 2,
    /// 0), its template's +0x34 and +0x38, halved unsigned.
    pub(crate) fn centre(&self, objects: &Objects, prototype: usize) -> [i32; 3] {
        let shape = objects.prototypes()[prototype].shape;
        let (w, h, _) = self.cells.size();
        let half =
            |side: i32, size: i32| (side.wrapping_add(size).cast_unsigned() >> 1).cast_signed();
        [half(w, shape.width), half(h, shape.height), 0]
    }

    /// Whether the pile's cell (x, y) is free for the box and the ring: off the pile's map, or
    /// with +0x28 bit 22 clear, bits 25 and 27 set and not rock ([`free`]).
    pub(crate) fn free_at(&self, x: i32, y: i32) -> bool {
        self.cells.get(x, y, 0).is_none_or(free)
    }

    /// `rmg_pile_fill` 0x546520 to `goal` (RMG-TRS-003): the first object, of value t / 4 to t,
    /// any type ([`choose`]; the constant generators allowed, the goal's density filter, no
    /// point), up to three tries; none: 0, the box not computed. It is placed without a test at
    /// ((W + width) / 2, (H + height) / 2) (an unsigned halving). Then while the total is below t
    /// and the rest r = t − total is 1500 or more or not below total / 2: an object of value r / 4
    /// to 5 r / 4 (no type whose object settings +0 is set and +2 clear), three null choices in a
    /// row ending the fill; one chosen is added beside the others (`rmg_pile_object_add`,
    /// [`Pile::add`]) and its value added to the total; one that cannot be is released and
    /// deleted ([`discard`]) and another chosen (the null choices counted again), the third
    /// failure for this object ending the fill. Then the box ([`Pile::compute_box`]). Returns the
    /// total (a value-0 first object gives 0 too). Every division signed, truncated.
    ///
    /// An object with no blocked and no entrance cell takes no room on the pile: chosen again and
    /// again (of value 0, or of values below the rest) the original's loop would not end (its
    /// vectors grow until memory runs out, RMG-QUIRK-4's class). The port ends the fill when the
    /// pile already holds as many objects as its map has cells ([`ObjectFault::PileFull`]); an
    /// object that takes a cell never gets there.
    // rule: RMG-TRS-003
    pub(crate) fn fill<T: Trace>(
        &mut self,
        stream: &mut Stream<'_, T>,
        input: &ChooseInput<'_>,
        zone: &ChoiceZone,
        goal: Goal,
        objects: &mut Objects,
        banned: &mut [bool],
    ) -> i32 {
        let t = goal.target;
        let first = Ask {
            min: t / 4,
            max: t,
            any_type: true,
            constant: true,
            density: goal.density,
            at: None,
        };
        let Some(chosen) = (0..FIRST_TRIES)
            .find_map(|_| choose(stream, input, zone, &first, &self.cells, objects, banned))
        else {
            return 0;
        };
        let at = self.centre(objects, chosen.object.prototype);
        let mut total = chosen.value;
        self.place(objects, Item::Treasure(chosen), at);
        let room = self.cells.cells().len();
        'objects: while total < t {
            let rest = t.wrapping_sub(total);
            if rest < REST_FLOOR && rest < total / 2 {
                break;
            }
            if self.objects.len() >= room {
                objects.fail(ObjectFault::PileFull);
                break;
            }
            let ask = Ask {
                min: rest / 4,
                max: rest.wrapping_mul(5) / 4,
                any_type: false,
                constant: true,
                density: goal.density,
                at: None,
            };
            let mut failed = 0;
            loop {
                let Some(chosen) = (0..NULL_CHOICES)
                    .find_map(|_| choose(stream, input, zone, &ask, &self.cells, objects, banned))
                else {
                    break 'objects;
                };
                let value = chosen.value;
                match self.add(stream, objects, Item::Treasure(chosen)) {
                    Ok(_) => {
                        total = total.wrapping_add(value);
                        break;
                    }
                    Err(item) => {
                        discard(&item, objects, banned);
                        failed += 1;
                        if failed == FAILED_ADDITIONS {
                            break 'objects;
                        }
                    }
                }
            }
        }
        self.compute_box();
        total
    }

    /// `rmg_pile_object_add` 0x535970 (RMG-TRS-003): the positions for `item` beside the pile's
    /// objects, listed per object in order, per neighbour of its entrance (`rmg_neighbours`) from
    /// the last down: all eight (NE, N, NW, W, SW, S, SE, E) when its type's object settings +1
    /// is set, else SW, S, SE; the position puts the new object's entrance on that neighbour (the
    /// neighbour plus its template's +0x2C and +0x30) and is kept when its x is in width + 2 to
    /// W − 4 and its y in height + 2 to H − 4 (so every body in 3 to 12) and
    /// [`Pile::site_fits`] takes it there (repeats kept). None: `Err(item)`, no draw. Else
    /// `rand() %` them (0x535B31, unsigned) and the object placed there ([`Pile::place`]); its
    /// index.
    // rule: RMG-TRS-003
    pub(crate) fn add<T: Trace>(
        &mut self,
        stream: &mut Stream<'_, T>,
        objects: &mut Objects,
        item: Item,
    ) -> Result<usize, Item> {
        let prototype = item.prototype();
        let shape = objects.prototypes()[prototype].shape;
        let (w, h, _) = self.cells.size();
        let xs = shape.width.wrapping_add(2)..w.wrapping_sub(3);
        let ys = shape.height.wrapping_add(2)..h.wrapping_sub(3);
        let mut sites: Vec<[i32; 3]> = Vec::new();
        for o in &self.objects {
            let [ex, ey] = o.entrance(objects);
            let class = objects.prototypes()[o.prototype()].shape.class;
            let ways = if from_above(objects, class) {
                0..8
            } else {
                1..4
            };
            for k in ways.rev() {
                let [dx, dy] = NEIGHBOURS[k];
                let at = [
                    ex.wrapping_add(dx).wrapping_add(shape.entrance[0]),
                    ey.wrapping_add(dy).wrapping_add(shape.entrance[1]),
                    o.position[2],
                ];
                if xs.contains(&at[0])
                    && ys.contains(&at[1])
                    && self.site_fits(objects, prototype, at)
                {
                    sites.push(at);
                }
            }
        }
        if sites.is_empty() {
            return Err(item);
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        let [x, y, _] = sites[stream.draw(SITE_PILE_OBJECT_CELL) as usize % sites.len()];
        Ok(self.place(objects, item, [x, y, 0]))
    }

    /// `rmg_pile_site_fits` 0x5355E0: whether `prototype` fits at (x, y, z) on the pile, its
    /// entrance e = (x − +0x2C, y − +0x30): with its type's object settings +1 clear, no
    /// entrance (bit 22) on e's NW, N and NE cells; on e's E, SE, S, SW and W cells an entrance
    /// only of an object (the cell's first) whose type has settings +1 and +2 set; then a monster
    /// (54) or a Border Guard (9) needs its footprint not blocked (`rmg_map_footprint_blocked`,
    /// zone −1, flag clear) and one of e's eight neighbours open (no bit 22, bit 25, not rock, no
    /// bit 26); any other its footprint not blocked with the flag set (bit 26 refuses an entrance
    /// cell; [`footprint_blocked`]).
    ///
    /// The original reads e's neighbours unchecked (row-major: a column off the pile reads the
    /// next row's cell, a row off reads outside the cells, RMG-QUIRK-4), and the first object of a
    /// cell with bit 22 without one: the port refuses there with [`ObjectFault::Outside`] or
    /// [`ObjectFault::NoObject`], recorded in `objects` (never on a pile: its bodies stay in 3 to
    /// 12, the guard's marks in 1 to 14, every entrance lists its object), as a footprint test's
    /// fault.
    // rule: RMG-TRS-003
    pub(crate) fn site_fits(&self, objects: &mut Objects, prototype: usize, at: [i32; 3]) -> bool {
        match self.test_site(objects, prototype, at) {
            Ok(fits) => fits,
            Err(fault) => {
                objects.fail(fault);
                false
            }
        }
    }

    fn test_site(
        &self,
        objects: &Objects,
        prototype: usize,
        [x, y, z]: [i32; 3],
    ) -> Result<bool, ObjectFault> {
        let shape = objects.prototypes()[prototype].shape;
        let e = [
            x.wrapping_sub(shape.entrance[0]),
            y.wrapping_sub(shape.entrance[1]),
        ];
        let near = |k: usize| {
            let [dx, dy] = NEIGHBOURS[k];
            let (u, v) = (e[0].wrapping_add(dx), e[1].wrapping_add(dy));
            self.cells
                .get(u, v, 0)
                .map(|c| (c, u, v))
                .ok_or(ObjectFault::Outside)
        };
        if !from_above(objects, shape.class) {
            for k in 5..8 {
                if near(k)?.0.tile_data & ENTRANCE != 0 {
                    return Ok(false);
                }
            }
        }
        for k in 0..5 {
            let (c, u, v) = near(k)?;
            if c.tile_data & ENTRANCE == 0 {
                continue;
            }
            let first = self
                .cells
                .objects_at(u, v, 0)
                .first()
                .and_then(|&i| self.objects.get(i as usize))
                .ok_or(ObjectFault::NoObject)?;
            let class = objects.prototypes()[first.prototype()].shape.class;
            let both = objects
                .settings_of(class as usize)
                .is_some_and(|s| s.from_above && s.removable);
            if !both {
                return Ok(false);
            }
        }
        let guard = shape.class == MONSTERS as u32 || shape.class == BORDER_GUARDS;
        if footprint_blocked(&self.cells, &shape, [x, y, z], NO_ZONE, !guard)? {
            return Ok(false);
        }
        if !guard {
            return Ok(true);
        }
        for k in 0..8 {
            if open(near(k)?.0) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `rmg_pile_bounds_compute` 0x535DF0 (RMG-TRS-003): the box from [`NO_BOX`] over the pile's
    /// cells not free, row by row: min x, min y, max x + 1, max y + 1 (none: [`NO_BOX`]).
    // rule: RMG-TRS-003
    pub(crate) fn compute_box(&mut self) {
        let (w, h, _) = self.cells.size();
        let mut b = NO_BOX;
        for y in 0..h {
            for x in 0..w {
                if !self.free_at(x, y) {
                    b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                }
            }
        }
        self.bounds = b;
    }

    /// `rmg_pile_outline_trace` 0x535EE0 (RMG-TRS-006), only while the ring is empty: the first
    /// cell not free, rows from 0, each from x = 0 (none: the ring stays empty); from the cell
    /// above it, as if just come from below (the way back south), repeatedly: the cell appended
    /// (`point_vector_insert` 0x54D330), then up to four tries, each turning a quarter left of the
    /// last (`rmg_neighbours`' even ways: from the way back a right turn, straight on, a left
    /// turn, back), taking a cell off the pile's map or free ([`Pile::free_at`]), after four
    /// refusals the last; the step, until it is back at the start (the start listed once).
    ///
    /// So a right-hand walk clockwise (on the screen) round the 8-connected group of cells not
    /// free that holds the first: the free cells joined to the outside (off the map counting
    /// free) that touch the group, each once per pass, a cell beside a one-cell notch twice, the
    /// mouth of three dead ends four times; enclosed pockets and other groups not listed. Every
    /// state (a cell within one of the map and its way back) comes at most once before the walk
    /// is back (a walk among free cells is reversible), which the port caps the steps at.
    // rule: RMG-TRS-006
    pub(crate) fn trace(&mut self) {
        if !self.ring.is_empty() {
            return;
        }
        let (w, h, _) = self.cells.size();
        let Some([x, y]) = (0..h)
            .flat_map(|y| (0..w).map(move |x| [x, y]))
            .find(|&[x, y]| !self.free_at(x, y))
        else {
            return;
        };
        let start = [x, y - 1];
        let mut at = start;
        let mut way = 2;
        let states = w
            .saturating_add(2)
            .saturating_mul(h.saturating_add(2))
            .saturating_mul(4);
        for _ in 0..states {
            self.ring.push(at);
            for _ in 0..4 {
                way = (way + 6) & 7;
                let [dx, dy] = NEIGHBOURS[way];
                if self.free_at(at[0] + dx, at[1] + dy) {
                    break;
                }
            }
            let [dx, dy] = NEIGHBOURS[way];
            at = [at[0] + dx, at[1] + dy];
            way = (way + 4) & 7;
            if at == start {
                break;
            }
        }
    }

    /// The guard's tail (`rmg_pile_guard_place` 0x535579 to 0x5355AB): the ring emptied, the box
    /// computed again and the ring traced again, round the objects and the cells the guard left
    /// not free.
    // rule: RMG-TRS-006
    pub(crate) fn retrace(&mut self) {
        self.ring.clear();
        self.compute_box();
        self.trace();
    }

    /// `rmg_pile_build` 0x5468F3 to 0x546926 (RMG-TRS-006): every ring cell, in order, given
    /// +0x28 bit 23 (`rmg_map_cell_at` 0x546990, unchecked: a cell off the pile's map records
    /// [`ObjectFault::Outside`] in `objects`, RMG-QUIRK-4; never on a pile, whose ring stays in 0
    /// to 15).
    // rule: RMG-TRS-006
    pub(crate) fn mark_ring(&mut self, objects: &mut Objects) {
        for &[x, y] in &self.ring {
            match self.cells.get_mut(x, y, 0) {
                Some(c) => c.tile_data |= RING,
                None => objects.fail(ObjectFault::Outside),
            }
        }
    }

    /// Every object of the pile, in order, released and deleted ([`discard`]; `rmg_pile_build`
    /// 0x546850 to 0x546884, `rmg_zone_treasures_place`'s pile not placed); the list emptied.
    // rule: RMG-TRS-012
    pub(crate) fn discard_objects(&mut self, objects: &mut Objects, banned: &mut [bool]) {
        for o in self.objects.drain(..) {
            discard(&o.item, objects, banned);
        }
    }
}

/// `rmg_pile_build`'s target (0x546763 to 0x54677B; RMG-TRS-002): low + `rand() %` (high − low)
/// (0x546771, signed, 32-bit) when high > low, else high (no draw).
// rule: RMG-TRS-002
pub(crate) fn target<T: Trace>(stream: &mut Stream<'_, T>, low: i32, high: i32) -> i32 {
    if high <= low {
        return high;
    }
    // high − low is never 0; `rand()` is not negative.
    let r = stream.draw(SITE_PILE_TARGET).cast_signed();
    low.wrapping_add(r.wrapping_rem(high.wrapping_sub(low)))
}

/// An object released and deleted (its vtable's slots 1 and 0): a prison's hero may be drawn
/// again (`rmg_prison_object_release` 0x533C70: +0xF88's byte cleared, unchecked; a hero past
/// `banned` left alone), the other kinds' slot 1 empty; then its prototype's use count less 1
/// (`rmg_object_destroy` 0x5338D0), a quest artifact's seer hut's too
/// (`rmg_quest_artifact_object_destroy` 0x5339F0 deletes it); a seer hut's and a Border Guard's
/// slot 1 is empty too.
// rule: RMG-TRS-012
pub(crate) fn discard(item: &Item, objects: &mut Objects, banned: &mut [bool]) {
    match item {
        Item::Treasure(chosen) => {
            match chosen.object.content {
                Content::Prison { hero, .. } => {
                    if let Some(b) = usize::try_from(hero).ok().and_then(|h| banned.get_mut(h)) {
                        *b = false;
                    }
                }
                Content::Seer { hut, .. } => objects.deleted(hut),
                _ => {}
            }
            objects.deleted(chosen.object.prototype);
        }
        Item::Guard(monster) => objects.deleted(monster.prototype),
        Item::Hut(prototype) | Item::BorderGuard(prototype) => objects.deleted(*prototype),
    }
}

/// A pile's map as `rmg_pile_build` leaves it before its fill: 16 × 16, one level, every cell
/// [`Cell::RESET`] with land 0, picture 0 and +0x28 bits 15 and 16 clear.
fn blank() -> Cells {
    let mut cells = Cells::new(PILE_SIDE, 1);
    for c in cells.cells_mut() {
        c.tile &= !0x3FFF;
        c.tile_data &= !(3 << 15);
    }
    cells
}

/// The pile's free test (`rmg_pile_bounds_compute`, `rmg_pile_outline_trace`, the way in of
/// `rmg_pile_fits_at`): +0x28 bit 22 clear, bits 25 and 27 set, not rock; the cell's object list
/// not read.
pub(crate) fn free(c: &Cell) -> bool {
    c.tile_data & ENTRANCE == 0
        && c.tile_data & FREE != 0
        && c.land() != u32::from(ROCK)
        && c.tile_data & KEPT != 0
}

/// `rmg_pile_site_fits`' open neighbour of a guard's entrance (0x535784 to 0x5357A9): no bit 22,
/// bit 25, not rock, no bit 26.
fn open(c: &Cell) -> bool {
    c.tile_data & ENTRANCE == 0
        && c.tile_data & FREE != 0
        && c.land() != u32::from(ROCK)
        && c.tile_data & OBSTACLES == 0
}

/// Whether `class`'s object settings +1 is set (`object_settings_pointer` 0x660428; none past
/// the table).
pub(crate) fn from_above(objects: &Objects, class: u32) -> bool {
    objects
        .settings_of(class as usize)
        .is_some_and(|s| s.from_above)
}

#[cfg(test)]
mod tests;
