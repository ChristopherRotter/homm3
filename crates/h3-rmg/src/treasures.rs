//! Step 10, the treasures (survey `docs/rules/surveys/E14-generator.md` §1.5's step 10, §2.4,
//! "The guard", "Placing it", "The pile ring (T5a)", "The placed hooks"; §3.2.10, RMG-TRS-001,
//! -006 to -011; E14 T5d, T5e): per zone generator its bands ([`treasures`],
//! `rmg_zone_treasures_place` 0x547360) and their piles built, guarded, placed and committed:
//! `rmg_pile_build` 0x5466E0 as a whole ([`Pile::build`]: the pile emptied, its target, its fill,
//! its guard, its ring marked), the guard (`rmg_pile_guard_place` 0x535110, [`Pile::guard`]),
//! the placing in a zone (`rmg_pile_place_in_zone` 0x5470D0 and `rmg_pile_fits_at` 0x546C70,
//! [`Pile::place_in_zone`]) and the commit (`rmg_pile_commit` 0x5469B0): the objects placed on
//! the map through the generator's slot 1, the marks under the pile, then each object's placed
//! hook (its vtable's slot 2) in order. A pile that cannot be placed is released
//! ([`Pile::release`]).
//!
//! The placed hooks that do something are the Keymaster's Tent's (`rmg_keymaster_object_placed`
//! 0x5338E0) and the quest artifact's (`rmg_quest_artifact_object_placed` 0x533A50); every other
//! object's slot 2 (0x484620, the monsters' too) returns true and does nothing. The commit lists
//! them in order ([`Placement::hooks`]) and the step runs them right after it
//! (`Treasuring::committed`, [`crate::hooks`]): each places a pile of its own in a near zone,
//! committed in turn, so the hooks chain depth first as the original's calls nest.
//!
//! Where the quirks act (decisions 21 and 22; their flags in [`PileInput`], E14 T5e): RMG-QUIRK-15
//! in [`Pile::build`] (a guard value without a monster: unguarded; off, the pile not placed),
//! RMG-QUIRK-29 in [`Pile::guard`] (the freed cells round the guard's cell less the last
//! treasure's offsets; off, round its own cell), RMG-QUIRK-30 in [`Pile::fits_at`] (the way in's
//! zone not tested; off, the pile's zone). Considered, not quirks
//! (decision 22): the ring's repeats weighing the guard's draw ([`Pile::guard`]) and walked by
//! `rmg_map_outline_clear` ([`Pile::fits_at`]), the offsets' ends ([`Pile::place_in_zone`],
//! RMG-QUIRK-20 retired).
use alloc::vec::Vec;

use crate::cells::{Cells, ENTRANCE, FREE, KEPT, OBSTACLES, RING};
use crate::choose::{ChoiceZone, ChooseInput};
use crate::generate::{GenerateError, Stream, Trace};
use crate::generators::Content;
use crate::guards::{GuardInput, Monster, create, guard_value};
use crate::layout::{ZoneGenerator, trunc_sqrt};
use crate::objects::{
    BORDER_GUARDS, MONSTERS, NEIGHBOURS, ObjectFault, Objects, PlaceZone, footprint_blocked,
    outline_clear,
};
use crate::painter::{ROCK, WATER};
use crate::part::{GUARD_STRENGTHS, Zone};
use crate::pile::{Goal, Item, Pile, free, from_above, target};
use crate::template::KeptConnection;

/// The call site of a guard's cell (`rmg_pile_guard_place`, `rmg_pile_guard_cell_draw`): `rand()
/// %` the ring's cells kept, repeats counted (unsigned), per pile whose guard finds one.
pub const SITE_PILE_GUARD_CELL: u32 = 0x0053_53B9;

/// The call site of a pile's offset (`rmg_pile_place_in_zone`, `rmg_pile_offset_draw`): `rand()
/// %` the farthest offsets kept (unsigned), per pile placed.
pub const SITE_PILE_OFFSET: u32 = 0x0054_72F0;

/// A zone's treasure bands (`rmg.txt` columns 67 to 75; the template zone's +0xA0, 12 bytes
/// each: low, high, density).
pub(crate) const BANDS: usize = 3;

/// The least high value of a band that counts (`rmg_zone_treasures_place` 0x5473F0: 0x64).
pub(crate) const BAND_LEAST_HIGH: i32 = 100;

/// The spacing's numerator, r = trunc(sqrt(800 / S)) (0x5474A1: 0x320), a water zone's
/// (0x547486: 0x640).
pub(crate) const SPACING: i32 = 800;
pub(crate) const WATER_SPACING: i32 = 1_600;

/// A pick's tries per filter: three without the density filter, then three with it (0x547656,
/// 0x547748).
const TRIES: usize = 3;

/// What step 10 reads besides the map, the objects and the banned heroes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TreasureInput<'a> {
    /// The template's zones (step 2's water zones appended).
    pub zones: &'a [Zone],
    /// The template's connections (step 2's appended): each zone's list (+0xC4), which the near
    /// zones' hops walk.
    pub connections: &'a [KeptConnection],
    /// The zone generators.
    pub gens: &'a [ZoneGenerator],
    /// What every pile's build reads.
    pub pile: PileInput<'a>,
    /// Per artifact id 0 to 143, whether a seer hut may ask for it ([`crate::quest_artifacts`]:
    /// the treasure artifacts not disabled).
    pub quests: &'a [bool],
}

impl<'a> TreasureInput<'a> {
    /// Zone generator `index` as a pile's zone (its index is its zone's id: the template zones'
    /// ids are their indices, `KeptTemplate::new`).
    pub(crate) fn zone(&self, index: usize) -> PileZone<'a> {
        let generator = &self.gens[index];
        PileZone {
            index,
            generator,
            zone: &self.zones[generator.zone],
        }
    }
}

/// A treasure step 10 placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Treasure {
    /// Its object, by its index among the placed objects (a seer hut's: its quest artifact's).
    pub object: usize,
    /// Its object generator, by its index among [`crate::ObjectGenerators::generators`].
    pub generator: usize,
    /// What it holds.
    pub content: Content,
}

/// A seer hut step 10 placed for a quest artifact (RMG-TRS-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeerHut {
    /// The hut, by its index among the placed objects.
    pub hut: usize,
    /// Its quest artifact's object (a [`Treasure`]'s, whose content is the reward).
    pub artifact: usize,
    /// The quest: the artifact's id (the hut's +0x1C), the artifact object's subclass.
    pub quest: u32,
}

/// Step 10's treasures and their guards.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Treasured {
    /// The treasures placed, in placing order (pile by pile, each pile's in its order; a failed
    /// hook's replacement after the piles its object's pile placed before it), less those a
    /// failed hook removed.
    pub treasures: Vec<Treasure>,
    /// The piles' guard monsters, in placing order.
    pub monsters: Vec<Monster>,
    /// The seer huts placed for quest artifacts, in placing order.
    pub seers: Vec<SeerHut>,
    /// The Keymaster's Tents' Border Guards, by their index among the placed objects, in placing
    /// order (none in `faithful`, RMG-QUIRK-27).
    pub border_guards: Vec<usize>,
    /// The piles the bands placed (the hooks' piles not counted).
    pub piles: usize,
    /// The piles' treasures and guards (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) groups: crate::lab::Groups,
}

impl Treasured {
    /// The placed object `index` removed (a failed hook's, [`Objects::remove`]): its treasure
    /// dropped, every later object's index less 1.
    pub(crate) fn removed(&mut self, index: usize) {
        self.treasures.retain(|t| t.object != index);
        let less = |o: &mut usize| *o -= usize::from(*o > index);
        self.treasures.iter_mut().for_each(|t| less(&mut t.object));
        self.monsters.iter_mut().for_each(|m| less(&mut m.object));
        for s in &mut self.seers {
            less(&mut s.hut);
            less(&mut s.artifact);
        }
        self.border_guards.iter_mut().for_each(less);
        #[cfg(feature = "lab")]
        self.groups.removed(index);
    }
}

/// Step 10 (`rmg_zone_treasures_place` 0x547360 per zone generator in order, water zones
/// included; RMG-TRS-001): per zone generator its bands ([`zone_treasures`]), a pile of its own
/// (`rmg_map_init` 16, 16, 1). The step's first object fault ([`Objects::take_fault`]) at its
/// end is its error.
///
/// # Errors
///
/// [`GenerateError::Objects`] at step 10: what the piles' choices, guards and placing met that
/// the original does not survive (RMG-QUIRK-3, -4).
// rule: RMG-TRS-001
pub(crate) fn treasures<T: Trace>(
    stream: &mut Stream<'_, T>,
    input: &TreasureInput<'_>,
    cells: &mut Cells,
    objects: &mut Objects,
    banned: &mut [bool],
) -> Result<Treasured, GenerateError> {
    let mut step = Treasuring {
        stream,
        input: *input,
        cells,
        objects,
        banned,
        out: Treasured::default(),
    };
    for index in 0..input.gens.len() {
        step.zone_treasures(&input.zone(index), &mut Pile::new());
    }
    let out = step.out;
    objects.take_fault().map_or(Ok(out), |fault| {
        Err(GenerateError::Objects { step: 10, fault })
    })
}

/// Step 10's work: the stream, what it reads, the map, the objects and the heroes it changes,
/// what it placed.
pub(crate) struct Treasuring<'s, 'a, 't, T: Trace> {
    pub stream: &'s mut Stream<'t, T>,
    pub input: TreasureInput<'a>,
    pub cells: &'s mut Cells,
    pub objects: &'s mut Objects,
    pub banned: &'s mut [bool],
    pub out: Treasured,
}

impl<T: Trace> Treasuring<'_, '_, '_, T> {
    /// `rmg_zone_treasures_place` 0x547360 for `zone` with its `pile` (RMG-TRS-001): the zone's
    /// bands that count (high 100 or more, density d positive), their sum S (none: done, no
    /// pile) and product P (32-bit); the spacing r = trunc(sqrt(800 / S)) (1600 for a water
    /// zone, terrain +0xC 8; the division integer, `crt_sqrt` and `crt_ftol` exact:
    /// [`trunc_sqrt`]); per band its step P / d and its key 0. Repeatedly the band not exhausted
    /// with the least key (the first on ties) adds its step to its key and tries a pile
    /// ([`Treasuring::pile`]) three times without the density filter, then three times with it,
    /// up to the first placed; none placed: the band is exhausted. Ends when every band is.
    // rule: RMG-TRS-001
    pub(crate) fn zone_treasures(&mut self, zone: &PileZone<'_>, pile: &mut Pile) {
        let bands = zone.zone.treasure;
        let mut exhausted = [true; BANDS];
        let (mut sum, mut product) = (0i32, 1i32);
        for (k, &[_, high, density]) in bands.iter().enumerate() {
            if high >= BAND_LEAST_HIGH && density > 0 {
                sum = sum.wrapping_add(density);
                product = density.wrapping_mul(product);
                exhausted[k] = false;
            }
        }
        if sum == 0 {
            return;
        }
        let numerator = if zone.generator.terrain == i32::from(WATER) {
            WATER_SPACING
        } else {
            SPACING
        };
        let spacing = trunc_sqrt(numerator.wrapping_div(sum));
        let mut step = [0i32; BANDS];
        for k in 0..BANDS {
            if !exhausted[k] {
                step[k] = product.wrapping_div(bands[k][2]);
            }
        }
        let mut key = [0i32; BANDS];
        // Each pile placed covers free cells of the zone no later pile may cover, so every band
        // fails within the zone's cells.
        while let Some(k) = (0..BANDS)
            .filter(|&k| !exhausted[k])
            .reduce(|a, b| if key[b] < key[a] { b } else { a })
        {
            key[k] = key[k].wrapping_add(step[k]);
            let [low, high, _] = bands[k];
            let placed = [false, true].into_iter().any(|density| {
                (0..TRIES).any(|_| self.pile(zone, pile, Band { low, high, density }, spacing))
            });
            if !placed {
                exhausted[k] = true;
            }
        }
    }

    /// One try of [`Treasuring::zone_treasures`] (0x547574 to 0x547655, 0x54766C to 0x547747):
    /// a pile built for `band` ([`Pile::build`]; not built: false) and placed at `spacing`
    /// ([`Pile::place_in_zone`]); not placed: released ([`Pile::release`]), false. Placed: kept
    /// and its hooks run ([`Treasuring::committed`]), true.
    // rule: RMG-TRS-001
    fn pile(&mut self, zone: &PileZone<'_>, pile: &mut Pile, band: Band, spacing: i32) -> bool {
        let input = self.input.pile;
        if !pile.build(self.stream, &input, zone, band, self.objects, self.banned) {
            return false;
        }
        let Some(placement) = pile.place_in_zone(
            self.stream,
            self.cells,
            self.objects,
            zone,
            spacing,
            input.pile_way_in_other_zone,
        ) else {
            pile.release(self.objects, self.banned);
            return false;
        };
        self.out.piles += 1;
        self.committed(placement);
        true
    }

    /// A pile committed (`rmg_pile_commit`'s end): its treasures, guard monster and Border Guard
    /// kept in its order (a seer hut is its hook's), then each placed hook run in order
    /// ([`Treasuring::hook`], `rmg_pile_commit` 0x546C3B to 0x546C59, the results not read): a
    /// hook that removed its object moves the later hooks' objects down by one.
    // rule: RMG-TRS-008, RMG-TRS-009, RMG-TRS-010
    pub(crate) fn committed(&mut self, placement: Placement) {
        #[cfg(feature = "lab")]
        self.out.groups.committed(&placement);
        for c in placement.objects {
            match c.item {
                Item::Treasure(chosen) => self.out.treasures.push(Treasure {
                    object: c.object,
                    generator: chosen.generator,
                    content: chosen.object.content,
                }),
                Item::Guard(m) => self.out.monsters.push(Monster {
                    object: c.object,
                    serial: m.serial,
                    count: m.count,
                }),
                Item::BorderGuard(_) => self.out.border_guards.push(c.object),
                Item::Hut(_) => {}
            }
        }
        let mut removed = 0;
        for (object, hook) in placement.hooks {
            removed += usize::from(self.hook(object - removed, hook));
        }
    }
}

/// What a pile's build reads besides its zone generator: its fill's choices and its guard's
/// monsters; what its guard and its placing read: the three flags of the piles' quirks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PileInput<'a> {
    /// What every choice reads ([`crate::choose::choose`]).
    pub choose: ChooseInput<'a>,
    /// What the guard monster reads (the guard tables, the map's strength +0x10BC).
    pub guards: GuardInput<'a>,
    /// RMG-QUIRK-15 (`quirk.rmg.pile_unguarded`): a guard value without a monster leaves the pile
    /// unguarded; off, the pile is not placed ([`Pile::build`]).
    pub pile_unguarded: bool,
    /// RMG-QUIRK-29 (`quirk.rmg.pile_guard_shift`): the guard's freed cells round its cell less
    /// the last treasure's entrance offsets; off, round its own cell ([`Pile::guard`]).
    pub pile_guard_shift: bool,
    /// RMG-QUIRK-30 (`quirk.rmg.pile_way_in_other_zone`): the way in's zone not tested; off, it
    /// must be the zone the pile is placed in ([`Pile::fits_at`]).
    pub pile_way_in_other_zone: bool,
}

/// The zone generator a pile is built for and placed in (`rmg_pile_build`'s and
/// `rmg_pile_place_in_zone`'s argument).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PileZone<'a> {
    /// Its index among the zone generators.
    pub index: usize,
    /// The zone generator: its town type (+0x4, the guard's), its terrain (+0xC), position's
    /// level (+0x18) and box (+0x20 to +0x2C).
    pub generator: &'a ZoneGenerator,
    /// Its template zone: its id, its monster strength (+0x90) and the guard's towns.
    pub zone: &'a Zone,
}

impl PileZone<'_> {
    /// What the fill's choices read of it.
    pub(crate) fn choice(&self) -> ChoiceZone {
        ChoiceZone::new(self.index, self.generator, self.zone)
    }

    /// What the placing tests read of it: its zone's id, its terrain water.
    pub(crate) fn place(&self) -> PlaceZone {
        PlaceZone {
            id: self.zone.id,
            water: self.generator.terrain == i32::from(WATER),
        }
    }
}

/// A band's try (`rmg_pile_build`'s arguments after the pile): its low and high value, the
/// density filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Band {
    /// The least target.
    pub low: i32,
    /// The target's bound (drawn below it when above `low`).
    pub high: i32,
    /// The density filter of every choice (the pick's second three tries).
    pub density: bool,
}

/// A placed hook that does something (an object's vtable slot 2) and what it reads of its
/// object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hook {
    /// A Keymaster's Tent's (`rmg_keymaster_object_placed` 0x5338E0, RMG-TRS-009).
    Keymaster {
        /// The tent's value (+0x20, its generator's).
        value: i32,
    },
    /// A seer hut's quest artifact's (`rmg_quest_artifact_object_placed` 0x533A50 →
    /// `rmg_seer_hut_place`, RMG-TRS-010).
    QuestArtifact {
        /// The seer hut's prototype (+0x20's).
        hut: usize,
        /// The seer hut's object generator (+0x24), by its index.
        generator: usize,
    },
}

/// One of a committed pile's objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Committed {
    /// Its index among the generator's placed objects ([`Objects::placed`]).
    pub object: usize,
    /// What it is (a guard monster's serial and count, a treasure's content).
    pub item: Item,
}

/// What a pile's commit did (`rmg_pile_commit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placement {
    /// The offset (+0x54 to +0x5C): a pile cell (x, y) is the map cell (x, y) plus it, on its
    /// level.
    pub offset: [i32; 3],
    /// The pile's objects in its order (the guard last), placed.
    pub objects: Vec<Committed>,
    /// Per object whose placed hook does something, in order: its index among the placed
    /// objects and the hook ([`Treasuring::committed`] runs them).
    pub hooks: Vec<(usize, Hook)>,
}

impl Pile {
    /// `rmg_pile_build` 0x5466E0 for zone generator `zone` and `band` (RMG-TRS-002, -003,
    /// -006): the pile emptied ([`Pile::clear`]), its target drawn ([`target`]), its fill
    /// ([`Pile::fill`]); a total of 0 is no pile (false; its objects left, RMG-TRS-012's T5d
    /// candidate). Then, unless the zone's monster strength (+0x90) is 0, the guard value of the
    /// total ([`guard_value`] at MIN-005's index: zone strength + the map's (+0x10BC) − 3,
    /// clamped to 0..5); when not 0 (so 2000 or more) a guard monster
    /// (`rmg_guard_monster_create`, [`create`], for the zone generator's town type +0x4): none
    /// leaves the pile unguarded (RMG-QUIRK-15, `pile_unguarded` on; off, the pile released
    /// ([`Pile::release`]): false); one that [`Pile::guard`] cannot place is deleted after the
    /// pile is released: false. Last the ring traced ([`Pile::trace`]; an unguarded pile's only,
    /// a guard's is traced already) and marked ([`Pile::mark_ring`]). True.
    // rule: RMG-TRS-002, RMG-TRS-006
    pub(crate) fn build<T: Trace>(
        &mut self,
        stream: &mut Stream<'_, T>,
        input: &PileInput<'_>,
        zone: &PileZone<'_>,
        band: Band,
        objects: &mut Objects,
        banned: &mut [bool],
    ) -> bool {
        self.clear();
        let goal = Goal {
            target: target(stream, band.low, band.high),
            density: band.density,
        };
        let total = self.fill(stream, &input.choose, &zone.choice(), goal, objects, banned);
        if total == 0 {
            return false;
        }
        let strength = zone.zone.strength.value();
        if strength != 0 {
            let guards = &input.guards;
            let index = strength
                .wrapping_add(guards.strength)
                .wrapping_sub(3)
                .clamp(0, GUARD_STRENGTHS as i32 - 1);
            let value = guard_value(total, index, guards.values);
            if value > 0 {
                let monster = create(
                    stream,
                    guards,
                    objects,
                    value,
                    zone.zone,
                    zone.generator.town_type,
                );
                match monster {
                    Some(monster)
                        if !self.guard(
                            stream,
                            objects,
                            Item::Guard(monster),
                            input.pile_guard_shift,
                        ) =>
                    {
                        self.release(objects, banned);
                        objects.deleted(monster.prototype);
                        return false;
                    }
                    // RMG-QUIRK-15: no monster fits the value; on, the pile stays unguarded.
                    None if !input.pile_unguarded => {
                        self.release(objects, banned);
                        return false;
                    }
                    _ => {}
                }
            }
        }
        self.trace();
        self.mark_ring(objects);
        true
    }

    /// `rmg_pile_guard_place` 0x535110 with `guard`, a guard monster or a Keymaster's Tent's
    /// Border Guard (RMG-TRS-006): the ring traced round the
    /// objects ([`Pile::trace`]). The marks: per object in order, per neighbour of its entrance
    /// from the last down (all eight, NE to E, when its type's object settings +1 is set, else W,
    /// SW, S, SE, E) that is passable (bit 25), not rock and no entrance (bit 22): bit 26 set and
    /// 27 cleared, and every passable cell of its 3 × 3 that is not rock and no entrance loses bit
    /// 27. The ring filtered in place from its last cell to its first: a cell stays when it now
    /// has bit 26 and [`Pile::site_fits`] takes the guard there (the cell as its position),
    /// **its order and repeats kept**; none: false, no draw. Else `rand() %` them (0x5353B9,
    /// unsigned) and the guard placed there ([`Pile::place`], listed last). Then round e, that
    /// cell **less the last treasure's template's entrance offsets** (+0x2C, +0x30: the marks'
    /// loop's template register, never set to the guard's; RMG-QUIRK-29, `shift` on; off, the
    /// offsets (0, 0): e the guard's own cell): per neighbour of e in order (E to NE) that is
    /// passable and not rock (for a Border Guard (9) without bit 26 too): bit 26 cleared and 27
    /// set, and beyond it (the same way when orthogonal, the way and its two neighbours when
    /// diagonal) a cell on the pile, passable, not rock, without bits 26 and 27 gets bit 27. The
    /// pile's guard (+0x48 to +0x50) is e; the ring emptied, the box computed and the ring traced
    /// again ([`Pile::retrace`]). True.
    ///
    /// The pile's cells hold +0x2C bit 0 clear (`rmg_map_cell_reset`; nothing on a pile sets it):
    /// the original's tests of it are not ported. Its cells are indexed unchecked (the marks, their
    /// 3 × 3, the ring, e's neighbours): off the pile a fault ([`ObjectFault::Outside`],
    /// RMG-QUIRK-4), the cell skipped (never on a pile: the bodies stay in 3 to 12).
    // rule: RMG-TRS-006
    pub(crate) fn guard<T: Trace>(
        &mut self,
        stream: &mut Stream<'_, T>,
        objects: &mut Objects,
        guard: Item,
        shift: bool,
    ) -> bool {
        self.trace();
        for i in 0..self.objects.len() {
            let class = objects.prototypes()[self.objects[i].prototype()]
                .shape
                .class;
            let [ex, ey] = self.objects[i].entrance(objects);
            let ways = if from_above(objects, class) { 8 } else { 5 };
            for k in (0..ways).rev() {
                let [dx, dy] = NEIGHBOURS[k];
                let (u, v) = (ex.wrapping_add(dx), ey.wrapping_add(dy));
                self.mark(objects, u, v);
            }
        }
        let prototype = guard.prototype();
        // From the last cell down: the first fault met is the original's.
        let mut i = self.ring.len();
        while i > 0 {
            i -= 1;
            let [x, y] = self.ring[i];
            let marked = match self.cells.get(x, y, 0) {
                Some(c) => c.tile_data & OBSTACLES != 0,
                None => {
                    objects.fail(ObjectFault::Outside);
                    false
                }
            };
            if !(marked && self.site_fits(objects, prototype, [x, y, 0])) {
                self.ring.remove(i);
            }
        }
        if self.ring.is_empty() {
            return false;
        }
        // Considered, not a quirk (decision 22): a cell the walk passed twice or more is listed
        // as often, so it weighs as often in this draw and the modulus counts the repeats.
        // `rand()` is at most 0x7FFF: an unsigned division.
        let [x, y] = self.ring[stream.draw(SITE_PILE_GUARD_CELL) as usize % self.ring.len()];
        // RMG-QUIRK-29, `shift` on: the marks' loop left the last treasure's template in the
        // register (0x535405); off, the guard's own cell.
        let offsets = self.objects.last().filter(|_| shift).map_or([0, 0], |o| {
            objects.prototypes()[o.prototype()].shape.entrance
        });
        let class = objects.prototypes()[prototype].shape.class;
        self.place(objects, guard, [x, y, 0]);
        let e = [x.wrapping_sub(offsets[0]), y.wrapping_sub(offsets[1])];
        for (k, [dx, dy]) in NEIGHBOURS.into_iter().enumerate() {
            let (u, v) = (e[0].wrapping_add(dx), e[1].wrapping_add(dy));
            let Some(c) = self.cells.get_mut(u, v, 0) else {
                objects.fail(ObjectFault::Outside);
                continue;
            };
            if c.tile_data & FREE == 0
                || c.land() == u32::from(ROCK)
                || (class == BORDER_GUARDS && c.tile_data & OBSTACLES != 0)
            {
                continue;
            }
            c.tile_data = (c.tile_data & !OBSTACLES) | KEPT;
            let (first, count) = if k & 1 == 1 { (k + 7, 3) } else { (k, 1) };
            for j in 0..count {
                let [bx, by] = NEIGHBOURS[(first + j) & 7];
                if let Some(c) = self
                    .cells
                    .get_mut(u.wrapping_add(bx), v.wrapping_add(by), 0)
                    && c.tile_data & (OBSTACLES | KEPT) == 0
                    && c.tile_data & FREE != 0
                    && c.land() != u32::from(ROCK)
                {
                    c.tile_data |= KEPT;
                }
            }
        }
        self.guard = Some(e);
        self.retrace();
        true
    }

    /// One mark of [`Pile::guard`]: the pile's cell (u, v), passable, not rock and no entrance,
    /// gets bit 26 and loses bit 27, and so does bit 27 of every cell of its 3 × 3 (columns
    /// outer) that is passable, not rock and no entrance.
    fn mark(&mut self, objects: &mut Objects, u: i32, v: i32) {
        let Some(c) = self.cells.get_mut(u, v, 0) else {
            objects.fail(ObjectFault::Outside);
            return;
        };
        if !empty(c.tile_data, c.land()) {
            return;
        }
        c.tile_data = (c.tile_data & !KEPT) | OBSTACLES;
        for x in u.wrapping_sub(1)..=u.wrapping_add(1) {
            for y in v.wrapping_sub(1)..=v.wrapping_add(1) {
                match self.cells.get_mut(x, y, 0) {
                    Some(c) => {
                        if empty(c.tile_data, c.land()) {
                            c.tile_data &= !KEPT;
                        }
                    }
                    None => objects.fail(ObjectFault::Outside),
                }
            }
        }
    }

    /// `rmg_pile_fits_at` 0x546C70 (RMG-TRS-007): whether the pile fits on `cells` at the offset
    /// (x, y, z) in `zone`, in order: every object's footprint, at its position plus the offset on
    /// level z, not blocked (`rmg_map_footprint_blocked`, the zone, flag set: [`footprint_blocked`]);
    /// with a guard, its entrance plus the offset in 1 to W − 2 and 1 to H − 2 and no cell of its
    /// 3 × 3 an entrance (bit 22) whose first object is a monster (54); the way in: the first
    /// neighbour of the last object's entrance (its own template's offsets; all eight from E when
    /// its type's object settings +1 is set, else SE, S, SW) that on the pile is free and on the
    /// ring (bit 23) and whose map cell (offset added) is on the map, water exactly when the zone
    /// is, passable, not rock, no entrance and kept free (bit 27), **its zone not tested**
    /// (RMG-QUIRK-30, `other_zone` on; off, its zone byte `zone`'s id too); none: false. Then
    /// `rmg_map_outline_clear` over the ring ([`outline_clear`]: the offset as the position, kept
    /// flag set, object flag set only when every object's type has settings +2 and the pile is
    /// unguarded). Last no cell of the pile's box without bit 27 over a map entrance (cells past
    /// the map's width or height skipped).
    ///
    /// The original indexes the way in's pile cells, the box's and the map cells left of or above
    /// the map unchecked, and reads a pile without objects past its vector: faults
    /// ([`ObjectFault::Outside`], [`ObjectFault::NoObject`], RMG-QUIRK-4; an empty ring
    /// [`ObjectFault::EmptyOutline`], RMG-QUIRK-3), recorded in `objects`, the offset refused;
    /// none occurs with a built pile on a zone's offsets.
    // rule: RMG-TRS-007
    pub(crate) fn fits_at(
        &self,
        cells: &Cells,
        objects: &mut Objects,
        at: [i32; 3],
        zone: PlaceZone,
        other_zone: bool,
    ) -> bool {
        match self.test_at(cells, objects, at, zone, other_zone) {
            Ok(fits) => fits,
            Err(fault) => {
                objects.fail(fault);
                false
            }
        }
    }

    fn test_at(
        &self,
        cells: &Cells,
        objects: &Objects,
        [x, y, z]: [i32; 3],
        zone: PlaceZone,
        other_zone: bool,
    ) -> Result<bool, ObjectFault> {
        let prototypes = objects.prototypes();
        for o in &self.objects {
            let at = [
                o.position[0].wrapping_add(x),
                o.position[1].wrapping_add(y),
                z,
            ];
            if footprint_blocked(cells, &prototypes[o.prototype()].shape, at, zone.id, true)? {
                return Ok(false);
            }
        }
        let (w, h, _) = cells.size();
        if let Some([gx, gy]) = self.guard {
            let (gx, gy) = (gx.wrapping_add(x), gy.wrapping_add(y));
            if gx < 1 || gx.wrapping_add(1) >= w || gy < 1 || gy.wrapping_add(1) >= h {
                return Ok(false);
            }
            for u in gx - 1..=gx + 1 {
                for v in gy - 1..=gy + 1 {
                    if cells.get(u, v, z).ok_or(ObjectFault::Outside)?.tile_data & ENTRANCE == 0 {
                        continue;
                    }
                    let first = cells
                        .objects_at(u, v, z)
                        .first()
                        .and_then(|&i| objects.placed().get(i as usize))
                        .ok_or(ObjectFault::NoObject)?;
                    if first.class == MONSTERS as u32 {
                        return Ok(false);
                    }
                }
            }
        }
        let last = self.objects.last().ok_or(ObjectFault::NoObject)?;
        let class = prototypes[last.prototype()].shape.class;
        let [ex, ey] = last.entrance(objects);
        let ways = if from_above(objects, class) {
            0..8
        } else {
            1..4
        };
        let mut way_in = false;
        for k in ways {
            let [dx, dy] = NEIGHBOURS[k];
            let (u, v) = (ex.wrapping_add(dx), ey.wrapping_add(dy));
            let p = self.cells.get(u, v, 0).ok_or(ObjectFault::Outside)?;
            if !free(p) || p.tile_data & RING == 0 {
                continue;
            }
            // The level is the footprints' (tested above).
            let Some(m) = cells.get(u.wrapping_add(x), v.wrapping_add(y), z) else {
                continue;
            };
            // RMG-QUIRK-30, `other_zone` on: the map cell's zone is not tested, so the way in may
            // open into a neighbouring zone.
            if (m.land() == u32::from(WATER)) == zone.water
                && m.tile_data & FREE != 0
                && m.land() != u32::from(ROCK)
                && m.tile_data & ENTRANCE == 0
                && m.tile_data & KEPT != 0
                && (other_zone || m.zone_index() == zone.id)
            {
                way_in = true;
                break;
            }
        }
        if !way_in {
            return Ok(false);
        }
        let object = self.guard.is_none()
            && self.objects.iter().all(|o| {
                objects
                    .settings_of(prototypes[o.prototype()].shape.class as usize)
                    .is_some_and(|s| s.removable)
            });
        // Considered, not a quirk (decision 22): the ring is walked with its repeats, so a closed
        // cell at a one-cell notch's end adds an open-to-closed change and may refuse.
        if !outline_clear(cells, &self.ring, [x, y, z], object, zone, true)? {
            return Ok(false);
        }
        let [x0, y0, x1, y1] = self.bounds;
        for py in y0..y1 {
            for px in x0..x1 {
                let p = self.cells.get(px, py, 0).ok_or(ObjectFault::Outside)?;
                let (mx, my) = (px.wrapping_add(x), py.wrapping_add(y));
                if p.tile_data & KEPT != 0 || mx >= w || my >= h {
                    continue;
                }
                let m = cells.get(mx, my, z).ok_or(ObjectFault::Outside)?;
                if m.tile_data & ENTRANCE != 0 {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// `rmg_pile_place_in_zone` 0x5470D0 in zone generator `zone` at `spacing` (RMG-TRS-007): per
    /// offset (x, y) keeping the pile's box in the zone generator's (+0x20 to +0x2C), rows outer:
    /// x from the zone's least x less the box's to below its greatest x + 1 plus 1 less the box's
    /// (the box's greatest x + 1; y alike); the map cell under the box's centre (the box's least
    /// plus its greatest + 1, halved, signed, plus the offset; on the zone generator's level)
    /// must be of the zone (its signed zone byte the zone's id) with an object distance (+0x20
    /// bits 0-15, unsigned) at least the greatest so far (from `spacing`) and the pile fit there
    /// ([`Pile::fits_at`], `other_zone` its RMG-QUIRK-30 flag); a greater distance empties the
    /// list and becomes the greatest. None
    /// kept: none, no draw. Else `rand() %` them (0x5472F0, unsigned) and the pile committed
    /// there ([`Pile::commit`]).
    ///
    /// A pile without a ring (no cell not free: its box from 32000 to −32000) is a fault
    /// ([`ObjectFault::EmptyOutline`], RMG-QUIRK-3: `rmg_map_outline_clear` over it divides by 0,
    /// and its offsets run over the whole range of the box's sentinels); never with a built pile
    /// of the shipped objects.
    // rule: RMG-TRS-007
    pub(crate) fn place_in_zone<T: Trace>(
        &mut self,
        stream: &mut Stream<'_, T>,
        cells: &mut Cells,
        objects: &mut Objects,
        zone: &PileZone<'_>,
        spacing: i32,
        other_zone: bool,
    ) -> Option<Placement> {
        if self.ring.is_empty() {
            objects.fail(ObjectFault::EmptyOutline);
            return None;
        }
        let place = zone.place();
        let [zx0, zy0, zx1, zy1] = zone.generator.bounds;
        let [bx0, by0, bx1, by1] = self.bounds;
        let z = zone.generator.position[2];
        let centre = [bx0.wrapping_add(bx1) / 2, by0.wrapping_add(by1) / 2];
        let mut farthest = spacing.cast_unsigned();
        let mut kept: Vec<[i32; 3]> = Vec::new();
        // The offsets run to the zone's greatest x + 1, plus 1, less the box's greatest x + 1 (y
        // alike). Both greatests are + 1 (`rmg_zone_bounds_compute` 0x53BC40,
        // `rmg_pile_bounds_compute`): the box ends at the zone's greatest cell at most (E14 T5d;
        // RMG-QUIRK-20 retired, decision 22).
        let xs = zx0.wrapping_sub(bx0)..zx1.wrapping_add(1).wrapping_sub(bx1);
        let ys = zy0.wrapping_sub(by0)..zy1.wrapping_add(1).wrapping_sub(by1);
        for y in ys {
            for x in xs.clone() {
                let (cx, cy) = (x.wrapping_add(centre[0]), y.wrapping_add(centre[1]));
                let Some(c) = cells.get(cx, cy, z) else {
                    // Read unchecked (RMG-QUIRK-4); the centre lies in the zone's box.
                    objects.fail(ObjectFault::Outside);
                    continue;
                };
                let distance = c.zone & 0xFFFF;
                if c.zone_index() != place.id
                    || distance < farthest
                    || !self.fits_at(cells, objects, [x, y, z], place, other_zone)
                {
                    continue;
                }
                if distance > farthest {
                    farthest = distance;
                    kept.clear();
                }
                kept.push([x, y, z]);
            }
        }
        if kept.is_empty() {
            return None;
        }
        // `rand()` is at most 0x7FFF: an unsigned division.
        let at = kept[stream.draw(SITE_PILE_OFFSET) as usize % kept.len()];
        Some(self.commit(cells, objects, at))
    }

    /// `rmg_pile_commit` 0x5469B0 at the offset (x, y, z) (RMG-TRS-008): every object in order
    /// placed through the generator's slot 1 ([`Objects::add`]) at its position plus (x, y) on
    /// level z (the pile's objects move to the [`Placement`]). Then per pile cell (rows outer)
    /// whose map cell (offset added) is on the map: when that map cell is not water, the pile
    /// cell passable, not rock, no entrance and not kept free (bit 27 clear: the guard's marks,
    /// their 3 × 3, a passable footprint cell among them), and the map cell passable, not rock
    /// and no entrance (the objects just placed counted) and without a pending guard (+0x2C bit
    /// 0): the map cell loses bit 27 and, when the pile cell has bit 26 (a mark the guard did not
    /// free), becomes an obstacle cell (bit 26). **A guarded pile's ways in are so closed but
    /// the guard's.** The pile cell then takes the map cell's former bit 27, and its former bit
    /// 26 unless that had bit 27 too (nothing reads the pile after: the next build resets it).
    /// Last each object's placed hook (its vtable's slot 2) in order ([`Placement::hooks`], run
    /// by the caller: [`Treasuring::committed`]).
    // rule: RMG-TRS-008
    pub(crate) fn commit(
        &mut self,
        cells: &mut Cells,
        objects: &mut Objects,
        offset: [i32; 3],
    ) -> Placement {
        let [x, y, z] = offset;
        let placed: Vec<Committed> = self
            .objects
            .drain(..)
            .map(|o| {
                let at = [
                    o.position[0].wrapping_add(x),
                    o.position[1].wrapping_add(y),
                    z,
                ];
                let object = objects.add(cells, o.item.prototype(), at);
                Committed {
                    object,
                    item: o.item,
                }
            })
            .collect();
        let (w, h, _) = cells.size();
        let (pw, ph, _) = self.cells.size();
        for py in y.wrapping_neg().max(0)..ph.min(h.wrapping_sub(y)) {
            for px in x.wrapping_neg().max(0)..pw.min(w.wrapping_sub(x)) {
                let Some(m) = cells.get_mut(px.wrapping_add(x), py.wrapping_add(y), z) else {
                    // A level the map has not: the objects' placing met it first.
                    objects.fail(ObjectFault::Outside);
                    continue;
                };
                // On the pile's map by the loops' bounds.
                let p = &mut self.cells.cells_mut()[(py * pw + px) as usize];
                let before = m.tile_data;
                if m.land() != u32::from(WATER)
                    && p.tile_data & KEPT == 0
                    && empty(p.tile_data, p.land())
                    && empty(m.tile_data, m.land())
                    && m.pending_guard & 1 == 0
                {
                    m.tile_data &= !KEPT;
                    if p.tile_data & OBSTACLES != 0 {
                        m.tile_data |= OBSTACLES;
                    }
                }
                // Bit 26 kept only without bit 27 (`rmg_pile_commit` 0x546BBD to 0x546C09).
                let marks = (before & KEPT) | (before & OBSTACLES & !((before & KEPT) >> 1));
                p.tile_data = (p.tile_data & !(OBSTACLES | KEPT)) | marks;
            }
        }
        let hooks = placed
            .iter()
            .filter_map(|c| hook(&c.item).map(|h| (c.object, h)))
            .collect();
        Placement {
            offset,
            objects: placed,
            hooks,
        }
    }

    /// A pile that cannot be placed (`rmg_zone_treasures_place` 0x5475BF to 0x547655) or whose
    /// guard finds no cell (`rmg_pile_build` 0x546850 to 0x5468DB): every object released and
    /// deleted in order ([`Pile::discard_objects`], RMG-TRS-012), the pile cleared
    /// ([`Pile::clear`]: its ring, its cells, unguarded).
    // rule: RMG-TRS-012
    pub(crate) fn release(&mut self, objects: &mut Objects, banned: &mut [bool]) {
        self.discard_objects(objects, banned);
        self.clear();
    }
}

/// The placed hook of `item` (its object's vtable slot 2): a Keymaster's Tent's
/// (`rmg_keymaster_object_vtable` 0x640AEC) or a quest artifact's
/// (`rmg_quest_artifact_object_vtable` 0x640AFC); every other slot 2 is 0x484620 (true, nothing
/// done).
// rule: RMG-TRS-008
fn hook(item: &Item) -> Option<Hook> {
    match item {
        Item::Treasure(chosen) => match chosen.object.content {
            Content::Tent { value } => Some(Hook::Keymaster { value }),
            Content::Seer { hut, .. } => Some(Hook::QuestArtifact {
                hut,
                generator: chosen.generator,
            }),
            _ => None,
        },
        _ => None,
    }
}

/// A cell's +0x28 `data` and land `land`: passable (bit 25), not rock, no entrance (bit 22).
fn empty(data: u32, land: u32) -> bool {
    data & FREE != 0 && land != u32::from(ROCK) && data & ENTRANCE == 0
}

#[cfg(test)]
mod tests;
