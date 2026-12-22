//! The generator's objects (survey `docs/rules/surveys/E14-generator.md` §2.1, "Placing an
//! object", "The template's masks as read" and "The objects as ported (T4b)"; §2.2, "The placing
//! tests as read"): the prototypes (`rmg_objects_read` 0x536200), the placed objects and their
//! counts with the entrance's distance flood (`rmg_generator_add_object` 0x5402A0, the cells'
//! lists by `rmg_map_place_object` 0x531EA0, [`Cells`]), and the placing test (`rmg_map_can_place`
//! 0x531CF0: `rmg_map_footprint_blocked` 0x5318B0, `rmg_prototype_outline` 0x532C80,
//! `rmg_map_outline_clear` 0x531170). Steps 4 on test a place with [`Objects::can_place`] and
//! place there through [`Objects::add`] (the generator's slot 1), checking [`Objects::take_fault`]
//! once at their end. The Keymaster colours (+0xF5C, +0x1100) live here too: step 6's Border
//! Guards hand them out ([`Objects::keymaster`]), step 10's tents read them.
//!
//! An object template's masks use [`ObjectTemplate`]'s bits: bit `k` is the cell `k % 8` columns
//! left of and `k / 8` rows above the anchor, the original's bit 47 − `k`.

use alloc::vec::Vec;

use crate::cells::{Cells, ENTRANCE, FREE, KEPT, OBSTACLES};
use crate::generate::{Stream, Trace};
use crate::painter::{ROCK, WATER};
use crate::part::{OBJECT_TYPES, ObjectSettings, ObjectTemplate};
use crate::settings::MapFormat;

/// The masks' 48 bits.
const MASK48: u64 = (1 << 48) - 1;

/// The entrance offsets of a template without one (`object_template_no_entrance` 0x640278).
pub const NO_ENTRANCE: [i32; 2] = [8, 6];

/// The monsters' class (54), whose prototypes are sorted by subtype.
pub(crate) const MONSTERS: usize = 54;

/// The Keymaster's Tents' class group (10, the generator's +0xD4): one Keymaster colour per
/// prototype in +0x1100.
pub(crate) const TENTS: usize = 10;

/// The artifacts' class group (5, the generator's +0x84): a seer hut's quest artifact takes the
/// first prototype of its artifact's subclass.
pub(crate) const ARTIFACTS: usize = 5;

/// The Border Guards' class (9; class group 9, the generator's +0xC4): with the monsters' (54)
/// a pile's guard, its colour its subclass.
pub(crate) const BORDER_GUARDS: u32 = 9;

/// The seer huts' class group (83, the generator's +0x564): one set of seer hut generators per
/// prototype, +0xF58 the one valued.
pub(crate) const SEER_HUTS: usize = 83;

/// The artifact ids `rmg_seer_hut_place` reads, 0 to 143 (0x90; the generator's +0x1024, one
/// byte each).
pub const ARTIFACT_IDS: usize = 144;

/// The call site of `rmg_prototype_draw`'s choice (`rmg_prototype_choice_draw`): `rand() %` the
/// candidate prototypes (unsigned), per call that finds one (step 6: a carve crossing a pending
/// Border Guard, `rmg_path_carve`).
pub const SITE_PROTOTYPE_CHOICE: u32 = 0x0054_6154;

/// `rmg_neighbours` 0x69CDC0 (`rmg_neighbours_init` 0x530DA0): E, SE, S, SW, W, NW, N, NE, y
/// down; the odd ones diagonal.
pub(crate) const NEIGHBOURS: [[i32; 2]; 8] = [
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
    [0, -1],
    [1, -1],
];

/// What the object functions meet that the original does not survive: it divides by zero
/// (RMG-QUIRK-3), throws `std::bitset`'s range error (its code 1) or reads and writes outside
/// its arrays (RMG-QUIRK-4). None is reached with the shipped tables: the first is kept until
/// the step that met it ends ([`Objects::take_fault`]), the call falling back as documented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectFault {
    /// `rmg_map_outline_clear`'s ring index `i mod 0`: a prototype without an outline (no blocked
    /// cell on its anchor's row) tested by `rmg_map_can_place`, or step 10's pile without a ring
    /// (no cell not free) placed (RMG-QUIRK-3); it is refused.
    EmptyOutline,
    /// A footprint cell past the masks' 48 bits (a footprint past 8 × 6): `std::bitset`'s range
    /// error 0x41B410, which the original throws; the placing stops there, the test refuses.
    /// Also step 13's candidate prototype past 8 × 6, whose score writes past its 10 × 8 flags
    /// and its depth grid (RMG-QUIRK-4): the prototype is skipped.
    MaskBit,
    /// A cell read or written without a test off the map: a footprint on a level the map has not,
    /// an entrance (or the cell below it) off the map (RMG-QUIRK-4); the flood and the count are
    /// skipped, the test refuses.
    Outside,
    /// An entrance whose zone byte is past the zone generators (RMG-QUIRK-4): not counted.
    Zone,
    /// The cell below an entrance marked as an object's (bit 22) with none on it: the original
    /// reads its list's first from nowhere (RMG-QUIRK-4); the test refuses. Also step 10's pile
    /// without an object tested at an offset (`rmg_pile_fits_at` reads its last past its vector).
    NoObject,
    /// A prototype taken by its index in a class group's vector past its end (steps 4 and 5's
    /// town of a type without its line: `rmg_town_place_central`'s +0x658 vector; step 6's
    /// one-way monolith exit with fewer exits than entrances: `rmg_connection_by_monoliths`'
    /// +0x2F8; RMG-QUIRK-4): nothing placed.
    Prototype,
    /// A town's owner read from the colours by a zone's position (Ownership less 1) outside -1 to
    /// 7: the original reads the generator's next fields (RMG-QUIRK-4); the town is neutral.
    Colour,
    /// A guard monster's creature (`rmg_guard_monster_create` 0x540B20) the original does not
    /// survive: a monster prototype of a subclass past 144 (it writes past its array), the walk
    /// past the creatures with a prototype (a counted creature without one: it reads the word
    /// below its array; RMG-QUIRK-4), or a creature of AI value 0 (its count divides by zero,
    /// RMG-QUIRK-3): no monster.
    Creature,
    /// Step 6's monoliths without any two-way or one-way monolith prototype: the original reads
    /// class 43's empty vector (`rmg_connection_by_monoliths` 0x542D62, RMG-QUIRK-4), then takes
    /// the index `mod 0` (`rmg_zone_connections_make` 0x543957, RMG-QUIRK-3); nothing placed, the
    /// index kept.
    NoMonolith,
    /// Step 6's shipyard prototype drawn `mod 0` (`rmg_connection_by_shipyard` 0x541B85): no
    /// prototype of class 87 (RMG-QUIRK-3); no shipyard, the connection not made that way.
    NoShipyard,
    /// Step 6's gate prototype drawn `mod 0` (`rmg_connection_by_gate` 0x5421C3): no prototype
    /// of class 103 (RMG-QUIRK-3); no gates, the connection not made that way.
    NoGate,
    /// `rmg_prototype_draw` 0x546040 finding no prototype where its caller uses the null
    /// unchecked (`rmg_path_carve` 0x540954: a pending Border Guard whose colour has no Border
    /// Guard prototype for dirt, as after `rmg_border_guard_place`'s colour 0 without its guard;
    /// RMG-QUIRK-4): nothing placed, the cell's mark cleared.
    NoPrototype,
    /// A spell scroll's level without a spell of a school but Titan's Lightning Bolt: the original
    /// divides by their count after its draw (`rmg_scroll_generator_create` 0x534F0C,
    /// RMG-QUIRK-3); no scroll.
    NoSpell,
    /// A Keymaster colour (a placed tent's subtype) past the generator's +0x1100 bytes, one per
    /// Keymaster's Tent prototype (`rmg_border_guard_place` 0x540F68 writes past them,
    /// RMG-QUIRK-4; never from the colours handed out from 0): nothing marked.
    Keymaster,
    /// `rmg_zone_paths_connect` 0x5405D0 run again by `rmg_monolith_border_guard` 0x542B00
    /// meeting zone generator `zone` without an empty cell of its zone before any had one
    /// (RMG-QUIRK-5's case, which the first joining passed): the original seeds it from the
    /// stack's bytes; the joining stops there.
    NoEmptyCell {
        /// The zone generator's index.
        zone: usize,
    },
    /// Step 10's density filter for a template without a cell that is not passable or is an
    /// entrance: the original divides the value by their count 0 (`rmg_object_choose` 0x546398,
    /// RMG-QUIRK-3); the candidate refused.
    Density,
    /// Step 10's weighted choice over generators whose densities sum to 0: `rand() % 0` after
    /// its draw (`rmg_object_choose` 0x546492, RMG-QUIRK-3); or whose walk passes the last (a
    /// negative density: the original reads past its vector, RMG-QUIRK-4); no object. Also step
    /// 13's choice over obstacles whose scores sum to 0 in 32 bits (`rmg_obstacle_fill_from`
    /// 0x5376B9 after its draw, RMG-QUIRK-3): nothing placed from that cell.
    Weight,
    /// Step 10's fill of a pile already holding as many objects as its map has cells: objects
    /// without a blocked or entrance cell take no room, and the original's loop (`rmg_pile_fill`
    /// 0x5465F4 to 0x5466BA) would add them until memory runs out (RMG-QUIRK-4); the fill ends.
    PileFull,
}

/// An object template as the generator's copy (`rmg_object_template`, 0x4C bytes) holds what the
/// placing reads, from its `objects.txt` line and its picture's `.msk` (`object_template_text_read`
/// 0x514B80, `object_template_entrances_set` 0x514A60; RMG-OBJ-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// +0x4, the passable cells: the passability text OR NOT the colour mask (a cell without
    /// body pixels is passable).
    pub passable: u64,
    /// +0xC, the entrances: the actions text AND NOT +0x4.
    pub entrances: u64,
    /// +0x29: +0xC has a cell.
    pub has_entrance: bool,
    /// +0x2C and +0x30: the first entrance's columns left of and rows above the anchor, rows from
    /// the anchor's upward and each from the anchor's column leftward ([`NO_ENTRANCE`] without
    /// one).
    pub entrance: [i32; 2],
    /// +0x34 and +0x38: the footprint's columns and rows.
    pub width: i32,
    /// The footprint's rows.
    pub height: i32,
    /// +0x24 (the group) is 0 and +0x18 (the fourth column's terrains) holds water: the
    /// footprint's blocked cells go on water, never on land (the sea objects); clear, on land
    /// only.
    pub sea: bool,
    /// +0x1C, the class (the object type).
    pub class: u32,
    /// +0x20, the subclass (the subtype).
    pub subclass: u32,
    /// +0x24, the editor's group (the page): 4 and 5 stand on any land for
    /// [`draw_prototype`].
    pub page: u8,
    /// +0x18, the fourth column's terrains ([`ObjectTemplate::terrains`]: the character `k` is
    /// the original's bit 8 − `k`, terrain 8 − `k`).
    pub terrains: u16,
}

impl Shape {
    /// The shape of `template` (`object_template_text_read` 0x514B80 and
    /// `object_template_entrances_set` 0x514A60).
    // rule: RMG-OBJ-009
    pub fn of(template: &ObjectTemplate) -> Self {
        let passable = (template.passability | !template.colour) & MASK48;
        let entrances = template.actions & !passable & MASK48;
        let has_entrance = entrances != 0;
        // The rows from the anchor's upward, each from its column leftward: the lowest bit.
        let entrance = if has_entrance {
            let k = entrances.trailing_zeros() as i32;
            [k % 8, k / 8]
        } else {
            NO_ENTRANCE
        };
        Self {
            passable,
            entrances,
            has_entrance,
            entrance,
            width: i32::from(template.width),
            height: i32::from(template.height),
            // The fourth column's character 0 (the original's bit 8) is water.
            sea: template.group == 0 && template.terrains & 1 != 0,
            class: template.class,
            subclass: template.subclass,
            page: template.group,
            terrains: template.terrains,
        }
    }

    /// The footprint cell `c` columns left of and `r` rows above the anchor: whether it is
    /// passable (+0x4) and an entrance (+0xC), the masks' bit 8r + c (the original's
    /// 47 − 8r − c); `None` past bit 47, `std::bitset`'s range error 0x41B410.
    pub fn cell(&self, c: i32, r: i32) -> Option<(bool, bool)> {
        let k = r.wrapping_mul(8).wrapping_add(c);
        (0..48)
            .contains(&k)
            .then(|| (self.passable >> k & 1 != 0, self.entrances >> k & 1 != 0))
    }

    /// Whether +0x18 holds `terrain` (`std::bitset<10>::test` 0x5166E0 on the original's bit
    /// `terrain`, the fourth column's character 8 − `terrain`): none for rock (9), past the nine
    /// characters; the original throws the bitset's range error past 9, which no caller passes.
    pub fn on_terrain(&self, terrain: u32) -> bool {
        8u32.checked_sub(terrain)
            .is_some_and(|k| self.terrains >> k & 1 != 0)
    }
}

/// A prototype (`rmg_prototype`, 0xE8 bytes): an object template the generator may place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prototype {
    /// +0x0: its template, by its index in the part's object table.
    pub template: usize,
    /// What the placing reads of the template.
    pub shape: Shape,
    /// +0x8: the objects created from it ([`Objects::created`]).
    pub used: i32,
    /// +0x14: the ring of (dx, dy) cells around its footprint's blocked cells, computed when first
    /// tested (`rmg_prototype_outline` 0x532C80); empty before, and after for a template without
    /// a blocked cell on its anchor's row.
    pub outline: Vec<[i32; 2]>,
}

/// A placed object (`rmg_object`), one of the generator's +0xEC4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    /// +0x4: its prototype, by its index among [`Objects::prototypes`].
    pub prototype: usize,
    /// Its prototype's template, by its index in the part's object table.
    pub template: usize,
    /// The template's class.
    pub class: u32,
    /// The template's subclass.
    pub subclass: u32,
    /// +0x8 to +0x10: x, y, z.
    pub position: [i32; 3],
}

/// What `rmg_map_can_place` reads of a zone generator: its zone's id (+0x0's +0x0, the zone's
/// index once its template is kept) and whether its terrain (+0xC) is water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceZone {
    /// The zone's id, which a cell's zone byte must equal.
    pub id: i32,
    /// The zone generator's terrain is water (8).
    pub water: bool,
}

/// The generator's objects: its prototypes (+0x34, by class group), its placed objects (+0xEC4,
/// in placing order), the counts by type (+0x1110) and each zone generator's (+0x44); the next
/// Keymaster colour (+0xF5C) and the colours handed out (+0x1100); the seer hut prototype valued
/// (+0xF58), the seer huts blocked (+0x10B4) and the artifacts seer huts ask for (+0x1024).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objects {
    prototypes: Vec<Prototype>,
    groups: Vec<Vec<usize>>,
    settings: Vec<ObjectSettings>,
    placed: Vec<Object>,
    count_by_type: Vec<i32>,
    zone_counts: Vec<Vec<i32>>,
    serial: i32,
    keymaster: Option<u32>,
    keymasters: Vec<bool>,
    seer: u32,
    seers_blocked: bool,
    quests: Vec<bool>,
    fault: Option<ObjectFault>,
    /// The guard monsters' serials and the values they were made for (feature `lab`).
    #[cfg(feature = "lab")]
    values: Vec<(i32, i32)>,
}

impl Objects {
    /// The prototypes as `rmg_objects_read` 0x536200 files them for `format`: per line of the
    /// part's object table `templates`, in order, whose class the format allows (RoE below 165,
    /// AB below 222, SoD below 232; before SoD classes 43 to 45 only subclasses 0 to 2), a
    /// prototype appended to its class group's vector (the class's object settings +8); then the
    /// monsters' vector (54) sorted by subclass with the original's exchange sort. Nothing placed,
    /// every count 0, `zones` zone generators. As `rmg_object_generators_create` 0x5391E7 to
    /// 0x539282 then makes them, +0x1100 holds one cleared byte per Keymaster's Tent prototype
    /// (class group 10); the next colour +0xF5C is 0 (RMG-QUIRK-27's fix: the original never
    /// writes it, [`Objects::unset_keymaster`]). The constructor's 0s: +0xF58 (0x537CD3), +0x10B4
    /// (0x537C51) and the 144 bytes of +0x1024 (0x537CD9).
    // rule: RMG-OBJ-009, RMG-CON-019
    pub fn new(
        templates: &[ObjectTemplate],
        settings: &[ObjectSettings],
        format: MapFormat,
        zones: usize,
    ) -> Self {
        let version = format.version();
        let mut prototypes = Vec::new();
        let mut groups = alloc::vec![Vec::new(); OBJECT_TYPES];
        for (index, t) in templates.iter().enumerate() {
            // `c_atoi`'s numbers, compared signed.
            let (class, subclass) = (t.class.cast_signed(), t.subclass.cast_signed());
            let allowed = (version >= 2 || class < 222)
                && (version >= 1 || class < 165)
                && (version >= 2 || !(43..=45).contains(&class) || subclass < 3)
                && (0..OBJECT_TYPES as i32).contains(&class);
            if !allowed {
                continue;
            }
            let group = settings
                .get(t.class as usize)
                .map_or(t.class as usize, |s| usize::from(s.class_group));
            if let Some(vector) = groups.get_mut(group) {
                vector.push(prototypes.len());
                prototypes.push(Prototype {
                    template: index,
                    shape: Shape::of(t),
                    used: 0,
                    outline: Vec::new(),
                });
            }
        }
        let mut objects = Self {
            prototypes,
            groups,
            settings: settings.to_vec(),
            placed: Vec::new(),
            count_by_type: alloc::vec![0; OBJECT_TYPES],
            zone_counts: alloc::vec![alloc::vec![0; OBJECT_TYPES]; zones],
            serial: 1,
            keymaster: Some(0),
            keymasters: Vec::new(),
            seer: 0,
            seers_blocked: false,
            quests: alloc::vec![false; ARTIFACT_IDS],
            fault: None,
            #[cfg(feature = "lab")]
            values: Vec::new(),
        };
        objects.keymasters = alloc::vec![false; objects.groups[TENTS].len()];
        let mut monsters = core::mem::take(&mut objects.groups[MONSTERS]);
        exchange_sort(&mut monsters, |p| {
            objects.prototypes[p].shape.subclass.cast_signed()
        });
        objects.groups[MONSTERS] = monsters;
        objects
    }

    /// Every prototype, in the order filed.
    pub fn prototypes(&self) -> &[Prototype] {
        &self.prototypes
    }

    /// The prototypes of class group `class` (+0x34's vector of that index), as indices among
    /// [`Objects::prototypes`] in the vector's order; none past [`OBJECT_TYPES`].
    pub fn group(&self, class: usize) -> &[usize] {
        self.groups.get(class).map_or(&[], Vec::as_slice)
    }

    /// The prototypes of class group `class` whose template's subclass is `subclass`, in the
    /// vector's order.
    pub fn with_subclass(&self, class: usize, subclass: u32) -> impl Iterator<Item = usize> + '_ {
        self.group(class)
            .iter()
            .copied()
            .filter(move |&p| self.prototypes[p].shape.subclass == subclass)
    }

    /// The placed objects (+0xEC4) in placing order.
    pub fn placed(&self) -> &[Object] {
        &self.placed
    }

    /// The object settings (`object_settings_pointer` 0x660428) of the class of the first object
    /// on the cell (x, y, z) (its template's +0x1C); none without one, past the placed objects
    /// or past the table.
    pub(crate) fn first_settings(
        &self,
        cells: &Cells,
        [x, y, z]: [i32; 3],
    ) -> Option<&ObjectSettings> {
        cells
            .objects_at(x, y, z)
            .first()
            .and_then(|&i| self.placed.get(i as usize))
            .and_then(|o| self.settings.get(o.class as usize))
    }

    /// The object settings (`object_settings_pointer` 0x660428's 16-byte records) of `class`;
    /// none past the table.
    pub(crate) fn settings_of(&self, class: usize) -> Option<&ObjectSettings> {
        self.settings.get(class)
    }

    /// The placed objects by type (+0x1110).
    pub fn count_by_type(&self) -> &[i32] {
        &self.count_by_type
    }

    /// Zone generator `zone`'s objects by type whose entrance lies in its zone (+0x44); none past
    /// the zone generators.
    pub fn zone_count(&self, zone: usize) -> &[i32] {
        self.zone_counts.get(zone).map_or(&[], Vec::as_slice)
    }

    /// The first fault met since the last call, cleared: a step ends with it as its error.
    pub fn take_fault(&mut self) -> Option<ObjectFault> {
        self.fault.take()
    }

    /// Records `fault` unless one is kept already.
    pub(crate) fn fail(&mut self, fault: ObjectFault) {
        self.fault = self.fault.or(Some(fault));
    }

    /// The generator's +0xF44, the serial the next town, prison or guard monster takes (1 from
    /// the constructor).
    pub fn serial(&self) -> i32 {
        self.serial
    }

    /// The serial taken by a town, prison or guard monster created (+0xF44, raised by 1).
    pub(crate) fn take_serial(&mut self) -> i32 {
        let serial = self.serial;
        self.serial = serial.wrapping_add(1);
        serial
    }

    /// The guard monster `serial` made for `value` (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) fn guards_value(&mut self, serial: i32, value: i32) {
        self.values.push((serial, value));
    }

    /// The value the guard monster `serial` was made for (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) fn guard_value(&self, serial: i32) -> Option<i32> {
        let made = self.values.iter().rev();
        made.copied().find(|v| v.0 == serial).map(|v| v.1)
    }

    /// The generator's +0xF5C, the Keymaster colour the next Border Guard takes (step 6's
    /// `rmg_border_guard_place`; step 10 offers a tent only of it): none while unset
    /// (RMG-QUIRK-27), past the colours once every tent's is handed out.
    pub fn keymaster(&self) -> Option<u32> {
        self.keymaster
    }

    /// The generator's +0x1100: per Keymaster's Tent prototype (by its index in class group
    /// 10), whether its colour (the index) is handed out.
    pub fn keymasters(&self) -> &[bool] {
        &self.keymasters
    }

    /// RMG-QUIRK-27 (`quirk.rmg.keymaster_colour_unset`, faithful): +0xF5C as the original
    /// leaves it, the stack's word, which no tent's subtype equals: no colour.
    pub(crate) fn unset_keymaster(&mut self) {
        self.keymaster = None;
    }

    /// A Border Guard of `colour` placed (`rmg_border_guard_place` 0x540F5F to 0x540FA9; a
    /// Keymaster's Tent's, `rmg_keymaster_guard_pile_place` 0x54BA15 to 0x54BA5A): the colour
    /// marked in +0x1100 (unchecked: past its bytes a fault, [`ObjectFault::Keymaster`]), then
    /// +0xF5C set to 0 and moved to the first colour not marked (their count when all are).
    // rule: RMG-CON-019, RMG-TRS-009
    pub(crate) fn keymaster_placed(&mut self, colour: u32) {
        self.keymaster_mark(colour, true);
    }

    /// A Keymaster's Tent's Border Guard not placed after all (`rmg_keymaster_guard_pile_place`
    /// 0x54BB83 to 0x54BBC7) or a Border Guard removed (`rmg_generator_remove_object` 0x54BD3A
    /// to 0x54BD84): the colour unmarked (past the bytes a fault), +0xF5C moved as when marked.
    // rule: RMG-TRS-009
    pub(crate) fn keymaster_unmarked(&mut self, colour: u32) {
        self.keymaster_mark(colour, false);
    }

    fn keymaster_mark(&mut self, colour: u32, mark: bool) {
        match self.keymasters.get_mut(colour as usize) {
            Some(marked) => *marked = mark,
            None => self.fail(ObjectFault::Keymaster),
        }
        let next = self.keymasters.iter().position(|&m| !m);
        self.keymaster = Some(next.unwrap_or(self.keymasters.len()) as u32);
    }

    /// The generator's +0xF58: the seer hut prototype (by its index in class group 83) whose
    /// generators are valued (0 from the constructor; each seer hut placed moves it).
    pub fn seer_prototype(&self) -> u32 {
        self.seer
    }

    /// The generator's +0x10B4: the seer huts blocked (a quest artifact drawn among fewer than 20
    /// artifacts left), never cleared.
    pub fn seers_blocked(&self) -> bool {
        self.seers_blocked
    }

    /// The generator's +0x1024: per artifact id 0 to 143, whether a placed seer hut asks for it.
    pub fn quests(&self) -> &[bool] {
        &self.quests
    }

    /// The seer huts blocked (`rmg_seer_hut_place` 0x54B4F1).
    // rule: RMG-TRS-010
    pub(crate) fn block_seers(&mut self) {
        self.seers_blocked = true;
    }

    /// A seer hut placed asking for `artifact` (`rmg_seer_hut_place` 0x54B80E to 0x54B83F): the
    /// artifact marked (+0x1024; ids past them left alone: the draw's are below 144), +0xF58
    /// moved to the next seer hut prototype modulo their count (unsigned; a placed seer hut's
    /// prototype counts, so never 0).
    // rule: RMG-TRS-010
    pub(crate) fn seer_placed(&mut self, artifact: usize) {
        if let Some(asked) = self.quests.get_mut(artifact) {
            *asked = true;
        }
        let huts = self.group(SEER_HUTS).len() as u32;
        self.seer = self.seer.wrapping_add(1).checked_rem(huts).unwrap_or(0);
    }

    /// The placed object `index` given `prototype` (`rmg_seer_hut_place` 0x54B586 to 0x54B5A6, a
    /// quest artifact its artifact's): its former prototype's use count less 1, the new one's
    /// raised. Its counts by type and its cells on the map are left as they were.
    // rule: RMG-TRS-010
    pub(crate) fn retype(&mut self, index: usize, prototype: usize) {
        let o = &mut self.placed[index];
        self.prototypes[o.prototype].used -= 1;
        let p = &mut self.prototypes[prototype];
        p.used += 1;
        o.prototype = prototype;
        o.template = p.template;
        o.class = p.shape.class;
        o.subclass = p.shape.subclass;
    }

    /// `rmg_generator_remove_object` 0x54BC50 on the placed object `index` (a failed hook's tent or
    /// quest artifact), the inverse of [`Objects::add`] but the flood: taken out of the placed
    /// objects (the later ones' indices less 1, in the cells' lists too); its template's class
    /// counted one less (+0x1110: the class it has now) and, at its entrance (its position less
    /// the template's +0x2C and +0x30, whether it has one; off the map a fault,
    /// [`ObjectFault::Outside`]), in the zone generator its zone byte names when not negative
    /// (+0x44; past them [`ObjectFault::Zone`]); a Border Guard's colour unmarked
    /// ([`Objects::keymaster_unmarked`]); its cells taken off ([`Cells::lift`]). Not deleted: its
    /// prototype's use count is kept.
    // rule: RMG-TRS-009, RMG-TRS-010
    pub(crate) fn remove(&mut self, cells: &mut Cells, index: usize) {
        let o = self.placed.remove(index);
        let shape = self.prototypes[o.prototype].shape;
        // A prototype's class is below the types (`Objects::new`).
        let class = shape.class as usize;
        self.count_by_type[class] -= 1;
        let [x, y, z] = o.position;
        match cells.get(
            x.wrapping_sub(shape.entrance[0]),
            y.wrapping_sub(shape.entrance[1]),
            z,
        ) {
            None => self.fail(ObjectFault::Outside),
            Some(c) => {
                if let Ok(zone) = usize::try_from(c.zone_index()) {
                    match self.zone_counts.get_mut(zone) {
                        Some(counts) => counts[class] -= 1,
                        None => self.fail(ObjectFault::Zone),
                    }
                }
            }
        }
        if shape.class == BORDER_GUARDS {
            self.keymaster_unmarked(shape.subclass);
        }
        if let Err(fault) = cells.lift(index as u32, &shape, o.position) {
            self.fail(fault);
        }
        cells.renumber(index as u32);
    }

    /// The placed objects `a` and `b`, of one footprint, in each other's place (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) fn exchange(&mut self, cells: &mut Cells, a: usize, b: usize) {
        let (at, to) = (self.placed[a].position, self.placed[b].position);
        let shape = self.prototypes[self.placed[a].prototype].shape;
        for (from, was, now) in [(at, a, b), (to, b, a)] {
            cells.relist(&shape, from, was as u32, now as u32 | RELISTED);
        }
        for from in [at, to] {
            for now in [a, b] {
                cells.relist(&shape, from, now as u32 | RELISTED, now as u32);
            }
        }
        (self.placed[a].position, self.placed[b].position) = (to, at);
    }

    /// The last placed object forgotten, off the map already (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) fn drop_last(&mut self) {
        if let Some(o) = self.placed.pop() {
            self.count_by_type[o.class as usize] -= 1;
            self.prototypes[o.prototype].used -= 1;
        }
    }

    /// The placed object `index` forgotten, off the map already, the later ones' indices less 1
    /// (feature `lab`).
    #[cfg(feature = "lab")]
    pub(crate) fn forget(&mut self, cells: &mut Cells, index: usize) {
        let o = self.placed.remove(index);
        self.count_by_type[o.class as usize] -= 1;
        self.prototypes[o.prototype].used -= 1;
        cells.renumber(index as u32);
    }

    /// `rmg_prototype_outline` 0x532C80 on `prototype`: its outline ([`outline`]), computed while
    /// it is empty. A footprint past the masks' bits leaves it empty, the fault recorded
    /// ([`ObjectFault::MaskBit`]: the original throws `std::bitset`'s range error; only
    /// `rmg_mine_site_place` computes it before any footprint test).
    pub(crate) fn outline_of(&mut self, prototype: usize) -> &[[i32; 2]] {
        if self.prototypes[prototype].outline.is_empty() {
            match outline(&self.prototypes[prototype].shape) {
                Ok(ring) => self.prototypes[prototype].outline = ring,
                Err(fault) => self.fail(fault),
            }
        }
        &self.prototypes[prototype].outline
    }

    /// An object created from `prototype` (the object generators' create methods): its use
    /// count (+0x8) raised.
    pub fn created(&mut self, prototype: usize) {
        self.prototypes[prototype].used += 1;
    }

    /// An object of `prototype` deleted unplaced (`rmg_object_destroy` 0x5338D0, the steps'
    /// cleanups): its use count (+0x8) less 1.
    pub(crate) fn deleted(&mut self, prototype: usize) {
        self.prototypes[prototype].used -= 1;
    }

    /// The generator's slot 1, `rmg_generator_add_object` 0x5402A0, how every step places an
    /// object: an object of `prototype` at (x, y, z) put on the map (`rmg_map_place_object`,
    /// [`Cells`]), appended to the placed objects, its type counted; with an entrance, at
    /// (x − +0x2C, y − +0x30, z), the type counted in the zone generator its cell's zone byte
    /// names (when not negative), then the entrance's distance flood (RMG-OBJ-010). Returns the
    /// object's index among the placed objects.
    // rule: RMG-OBJ-009
    pub fn add(&mut self, cells: &mut Cells, prototype: usize, at: [i32; 3]) -> usize {
        let p = &self.prototypes[prototype];
        let (shape, template) = (p.shape, p.template);
        let index = self.placed.len();
        if let Err(fault) = cells.place(index as u32, &shape, at) {
            self.fail(fault);
        }
        self.placed.push(Object {
            prototype,
            template,
            class: shape.class,
            subclass: shape.subclass,
            position: at,
        });
        // A prototype's class is below the types (`Objects::new`).
        let class = shape.class as usize;
        self.count_by_type[class] += 1;
        if shape.has_entrance {
            let [x, y, z] = at;
            let e = [
                x.wrapping_sub(shape.entrance[0]),
                y.wrapping_sub(shape.entrance[1]),
            ];
            match cells.get_mut(e[0], e[1], z) {
                None => self.fail(ObjectFault::Outside),
                Some(c) => {
                    let zone = c.zone_index();
                    // The flood's start: the entrance's distance 0.
                    c.zone &= 0xFFFF_0000;
                    if let Ok(zone) = usize::try_from(zone) {
                        match self.zone_counts.get_mut(zone) {
                            Some(counts) => counts[class] += 1,
                            None => self.fail(ObjectFault::Zone),
                        }
                    }
                    flood(cells, e, z);
                }
            }
        }
        index
    }

    /// `rmg_map_can_place` 0x531CF0: whether `prototype` fits at (x, y, z) in `zone`, in order:
    /// its footprint not blocked (`rmg_map_footprint_blocked`, flag clear); its outline (computed
    /// once, `rmg_prototype_outline`) clear (`rmg_map_outline_clear`, its object flag the class's
    /// object settings +1 and +2 both set, kept flag clear); without an entrance, yes; else the
    /// cell below it, (x − +0x2C, y − +0x30 + 1), on the map's rows (its column untested), free,
    /// not rock, of the zone (its zone byte not negative and the id), without an entrance unless
    /// the first object on it is of a class with settings +2, and water exactly when the zone is
    /// (RMG-OBJ-011). A fault refuses ([`ObjectFault`]).
    // rule: RMG-OBJ-011
    pub fn can_place(
        &mut self,
        cells: &Cells,
        prototype: usize,
        at: [i32; 3],
        zone: PlaceZone,
    ) -> bool {
        match self.test(cells, prototype, at, zone) {
            Ok(fits) => fits,
            Err(fault) => {
                self.fail(fault);
                false
            }
        }
    }

    fn test(
        &mut self,
        cells: &Cells,
        prototype: usize,
        [x, y, z]: [i32; 3],
        zone: PlaceZone,
    ) -> Result<bool, ObjectFault> {
        let shape = self.prototypes[prototype].shape;
        if footprint_blocked(cells, &shape, [x, y, z], zone.id, false)? {
            return Ok(false);
        }
        let object = self
            .settings
            .get(shape.class as usize)
            .is_some_and(|s| s.from_above && s.removable);
        // The footprint test read every footprint cell: the outline's are within the bits.
        let ring = self.outline_of(prototype);
        if !outline_clear(cells, ring, [x, y, z], object, zone, false)? {
            return Ok(false);
        }
        if !shape.has_entrance {
            return Ok(true);
        }
        let (u, v) = (
            x.wrapping_sub(shape.entrance[0]),
            y.wrapping_sub(shape.entrance[1]).wrapping_add(1),
        );
        if v >= cells.size().1 {
            return Ok(false);
        }
        let cell = cells.get(u, v, z).ok_or(ObjectFault::Outside)?;
        if cell.tile_data & FREE == 0 || cell.land() == u32::from(ROCK) {
            return Ok(false);
        }
        let index = cell.zone_index();
        if index < 0 || index != zone.id {
            return Ok(false);
        }
        if cell.tile_data & ENTRANCE != 0 {
            let first = cells.objects_at(u, v, z).first();
            let object = first
                .and_then(|&i| self.placed.get(i as usize))
                .ok_or(ObjectFault::NoObject)?;
            let removable = self
                .settings
                .get(object.class as usize)
                .is_some_and(|s| s.removable);
            if !removable {
                return Ok(false);
            }
        }
        Ok(zone.water == (cell.land() == u32::from(WATER)))
    }
}

/// An index already exchanged ([`Objects::exchange`]).
#[cfg(feature = "lab")]
const RELISTED: u32 = 1 << 31;

/// `rmg_prototype_draw` 0x546040 for `terrain` (0 to 9, a cell's land): the prototypes of class
/// group `class` in its vector's order whose template's subclass is `subclass` and whose page
/// (+0x24) is 4 or 5 with a terrain other than water, or else whose +0x18 holds the terrain
/// (none for rock, past the 9 characters; the original throws `std::bitset`'s range error past
/// 9, which no caller passes); one `rand() %` them (0x546154, unsigned), none without a
/// candidate (no draw).
// rule: RMG-CON-011, RMG-OBJ-008
pub(crate) fn draw_prototype<T: Trace>(
    stream: &mut Stream<'_, T>,
    objects: &Objects,
    terrain: u32,
    class: usize,
    subclass: u32,
) -> Option<usize> {
    let fits = |shape: &Shape| {
        if matches!(shape.page, 4 | 5) {
            terrain != u32::from(WATER)
        } else {
            shape.on_terrain(terrain)
        }
    };
    let candidates: Vec<usize> = objects
        .with_subclass(class, subclass)
        .filter(|&p| fits(&objects.prototypes[p].shape))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    // `rand()` is at most 0x7FFF: an unsigned division.
    Some(candidates[stream.draw(SITE_PROTOTYPE_CHOICE) as usize % candidates.len()])
}

/// The original's exchange sort (`rmg_objects_read` 0x536321 to 0x536386): for each place from
/// the first, each later place whose key is less is exchanged into it (`jle`: equal keys stay),
/// which need not keep equal keys in their order.
fn exchange_sort(v: &mut [usize], key: impl Fn(usize) -> i32) {
    for i in 0..v.len().saturating_sub(1) {
        for j in i + 1..v.len() {
            if key(v[i]) > key(v[j]) {
                v.swap(i, j);
            }
        }
    }
}

/// The entrance's distance flood (`rmg_generator_add_object` 0x540321 to 0x540594; RMG-OBJ-010):
/// from the entrance (its distance, +0x20 bits 0-15, made 0 by the caller), a queue of cells by
/// distance, the nearest last;
/// the last cell taken, its distance d (as the cell holds it), each neighbour of
/// [`NEIGHBOURS`] on the map (on level `z`, whatever it holds) whose distance is above d + 2
/// (orthogonal) or d + 3 (diagonal) gets that distance and goes into the queue before the first
/// cell of a distance at most its own (a binary search: the equal ones taken first in, first
/// out), until the queue is empty.
// rule: RMG-OBJ-010
fn flood(cells: &mut Cells, [x, y]: [i32; 2], z: i32) {
    // The cells and their distances, falling.
    let mut queue: Vec<([i32; 2], u32)> = alloc::vec![([x, y], 0)];
    while let Some(([x, y], _)) = queue.pop() {
        let d = cells.get(x, y, z).map_or(0, |c| c.zone & 0xFFFF) + 2;
        for (i, [dx, dy]) in NEIGHBOURS.into_iter().enumerate() {
            let near = d + (i as u32 & 1);
            let (u, v) = (x.wrapping_add(dx), y.wrapping_add(dy));
            let Some(c) = cells.get_mut(u, v, z) else {
                continue;
            };
            if near >= c.zone & 0xFFFF {
                continue;
            }
            c.zone = (c.zone & 0xFFFF_0000) | (near & 0xFFFF);
            enqueue(&mut queue, [u, v], near);
        }
    }
}

/// The flood's insertion (0x54052D to 0x54056E): `cell` at distance `near` goes into `queue`
/// (distances falling) before the first entry of a distance at most `near`, found by a binary
/// search; taken from the end, equal distances go first in, first out.
fn enqueue(queue: &mut Vec<([i32; 2], u32)>, cell: [i32; 2], near: u32) {
    let (mut lo, mut hi) = (0, queue.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if near >= queue[mid].1 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    queue.insert(lo, (cell, near));
}

/// `rmg_map_footprint_blocked` 0x5318B0 (`flag` its sixth argument, clear from
/// `rmg_map_can_place`): blocked when x < width − 1, x ≥ the map's width, y < height − 1 or
/// y ≥ its height; else per footprint cell (x − c, y − r), rows r from 0, columns c from 0: an
/// entrance unless free (bit 25), not rock, without an entrance (bit 22), of the zone (its zone
/// byte `zone`) and, with `flag`, without bit 26; then any cell not passable (the entrances too)
/// unless free, not rock, without an entrance, of the zone and on water exactly when the shape
/// is a sea object's. Passable cells are not tested (RMG-OBJ-011).
// rule: RMG-OBJ-011
pub(crate) fn footprint_blocked(
    cells: &Cells,
    shape: &Shape,
    [x, y, z]: [i32; 3],
    zone: i32,
    flag: bool,
) -> Result<bool, ObjectFault> {
    let (width, height, _) = cells.size();
    if x < shape.width.wrapping_sub(1)
        || x >= width
        || y < shape.height.wrapping_sub(1)
        || y >= height
    {
        return Ok(true);
    }
    for r in 0..shape.height {
        for c in 0..shape.width {
            let (passable, entrance) = shape.cell(c, r).ok_or(ObjectFault::MaskBit)?;
            let cell = cells
                .get(x.wrapping_sub(c), y.wrapping_sub(r), z)
                .ok_or(ObjectFault::Outside)?;
            let free = cell.tile_data & FREE != 0
                && cell.land() != u32::from(ROCK)
                && cell.tile_data & ENTRANCE == 0
                && cell.zone_index() == zone;
            if entrance && !(free && !(flag && cell.tile_data & OBSTACLES != 0)) {
                return Ok(true);
            }
            if !passable && !(free && (cell.land() == u32::from(WATER)) == shape.sea) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// `rmg_prototype_outline` 0x532C80: on the anchor's row, from the anchor leftward, the first
/// cell not passable (or an entrance); none within the width: no outline. Else from the cell below
/// it, as if come from above, a walk of orthogonal steps ([`NEIGHBOURS`]' even entries): from the
/// way back it turns a quarter clockwise and tries that way (a right turn), straight on, a left
/// turn, back, entering a cell outside the footprint or passable and no entrance in it (after
/// four refusals it steps the last way tried), each cell recorded (dx, dy) before its step, until
/// it is back at the first: a clockwise ring on the screen around the blocked group the start
/// touches (RMG-OBJ-011). The walk stays within one cell past the footprint's box on each side
/// (outside the footprint every first try is taken), so a walk that has not returned after as
/// many steps as it has states (four ways in those cells) never would: it stops there (no
/// footprint's walk reaches that, the exhaustive check up to 18 cells).
///
/// # Errors
///
/// [`ObjectFault::MaskBit`] for a cell past the masks' bits.
// rule: RMG-OBJ-011
pub(crate) fn outline(shape: &Shape) -> Result<Vec<[i32; 2]>, ObjectFault> {
    let (w, h) = (shape.width, shape.height);
    let mut dx = 0i32;
    while dx.wrapping_neg() < w {
        let (passable, entrance) = shape.cell(-dx, 0).ok_or(ObjectFault::MaskBit)?;
        if !passable || entrance {
            break;
        }
        dx -= 1;
    }
    let mut ring = Vec::new();
    if dx == w.wrapping_neg() {
        return Ok(ring);
    }
    let start = [dx, 1];
    let mut at = start;
    let mut way = 6;
    let states = w
        .saturating_add(4)
        .saturating_mul(h.saturating_add(4))
        .saturating_mul(4);
    for _ in 0..states {
        ring.push(at);
        let mut refused = 0;
        loop {
            way = (way + 6) & 7;
            let [nx, ny] = [at[0] + NEIGHBOURS[way][0], at[1] + NEIGHBOURS[way][1]];
            if nx > 0 || -nx >= w || ny > 0 || -ny >= h {
                break;
            }
            let (passable, entrance) = shape.cell(-nx, -ny).ok_or(ObjectFault::MaskBit)?;
            refused += 1;
            if (passable && !entrance) || refused == 4 {
                break;
            }
        }
        at = [at[0] + NEIGHBOURS[way][0], at[1] + NEIGHBOURS[way][1]];
        way = (way + 4) & 7;
        if at == start {
            break;
        }
    }
    Ok(ring)
}

/// `rmg_map_outline_clear` 0x531170 over `outline` around (x, y, z) (`object` and `kept` its
/// flags): a cell is open when on the map, free, not rock, without an entrance, with `kept` also
/// with bit 27, water exactly when `zone` is, and of the zone; without `object` an entrance on the
/// ring refuses at once. The ring is walked cyclically from its first cell to it again (n + 1
/// cells), the state before the first counted closed: a second change from open to closed
/// refuses; at the end it is clear when the last cell (the first) is open or after one change,
/// not when all are closed. So the open cells form one unbroken arc or the whole ring
/// (RMG-OBJ-011).
///
/// # Errors
///
/// [`ObjectFault::EmptyOutline`] (the ring's index divides by its length, 0) and
/// [`ObjectFault::Outside`] on a level the map has not.
// rule: RMG-OBJ-011
pub(crate) fn outline_clear(
    cells: &Cells,
    outline: &[[i32; 2]],
    [x, y, z]: [i32; 3],
    object: bool,
    zone: PlaceZone,
    kept: bool,
) -> Result<bool, ObjectFault> {
    let n = outline.len();
    if n == 0 {
        return Err(ObjectFault::EmptyOutline);
    }
    let (width, height, _) = cells.size();
    let (mut closed, mut changed) = (true, false);
    for i in 0..=n {
        let was = closed;
        let [dx, dy] = outline[i % n];
        let (u, v) = (x.wrapping_add(dx), y.wrapping_add(dy));
        closed = true;
        if (0..width).contains(&u) && (0..height).contains(&v) {
            let c = cells.get(u, v, z).ok_or(ObjectFault::Outside)?;
            if !object && c.tile_data & ENTRANCE != 0 {
                return Ok(false);
            }
            closed = c.tile_data & FREE == 0
                || c.land() == u32::from(ROCK)
                || c.tile_data & ENTRANCE != 0
                || (kept && c.tile_data & KEPT == 0)
                || (c.land() == u32::from(WATER)) != zone.water
                || c.zone_index() != zone.id;
        }
        if closed && !was {
            if changed {
                return Ok(false);
            }
            changed = true;
        }
    }
    Ok(!closed || changed)
}

#[cfg(test)]
pub(crate) mod tests;
