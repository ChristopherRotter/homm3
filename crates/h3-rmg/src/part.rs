//! The rmg part (ADR-0029 point 5): the generator's three tables as the game reads them, compiled
//! from the enabled packs' `rmg.toml` in the core's load order, immutable, with its own hash.
//!
//! - `rmg.txt`'s templates, zones and connections in row order with the ids as read (survey
//!   `docs/rules/surveys/E14-generator.md` §3.1): the draw is over the kept templates in row order
//!   and a zone's index comes from its row, so nothing is sorted or keyed. Each pack appends its
//!   templates; a connection override changes a connection's zones, gated by a data quirk's flag
//!   when it fixes one (8XM8's ids, RMG-QUIRK-22).
//! - `objects.txt`'s template lines in file order: a pack inserts lines before a line of the
//!   table the earlier packs left (or appends them) and replaces lines of it (SoD's 105 added and
//!   two changed lines; the file's count line is the lines' number, not data).
//! - `rand_trn.txt`'s rows (the obstacles): a pack that gives them gives the whole table, each
//!   row's Adjacent and Overlap one score per row.
//!
//! The values are kept as read (`c_atoi`'s numbers, a mark's set-ness as a bit); the generator
//! applies the original's narrowing where it does. The part refers to no core content: the
//! tables index the game's town types, terrains and object classes by position, as the
//! original's code does (ADR-0029 point 5: the algorithm and those positions stay code). They
//! are SoD's, so the compile refuses what they have no row for (ADR-0031 O1; E18's counts audit,
//! CT-86 to CT-96): a core of more factions than [`TOWN_TYPES`] or more terrains than
//! [`MAX_TERRAINS`], an `objects.txt` line of a class past [`OBJECT_TYPES`] or a monster past the
//! creatures the guards read, a template of more than [`MAX_ZONES`] zones.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_content::{PackManifest, REGISTRY, Ruleset, override_applies};
use h3_kernel::hash::hash_of;
use h3_kernel::{CanonicalHash, StateHasher};

use crate::RMG_RULESET_HASH_VERSION;
use crate::guards::GUARD_CREATURES;
use crate::look::LookTable;
use crate::objects::MONSTERS;
use crate::settings::{COLOURS, MapFormat, TOWN_TYPES};

/// A zone's kind: the last of `rmg.txt`'s columns 4 to 7 set, a treasure zone when none is
/// (RMG-TPL-002; the original's type 0 to 3, [`ZoneKind::value`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ZoneKind {
    /// A human start (column 4), type 0.
    HumanStart,
    /// A computer start (column 5), type 1.
    ComputerStart,
    /// A treasure zone (column 6, or none set), type 2.
    Treasure,
    /// A junction (column 7), type 3.
    Junction,
}

impl ZoneKind {
    /// The original's type number (`rmg_zone` +0x4).
    pub const fn value(self) -> i32 {
        match self {
            Self::HumanStart => 0,
            Self::ComputerStart => 1,
            Self::Treasure => 2,
            Self::Junction => 3,
        }
    }
}

/// A zone's monster strength: column 55's first letter in either case, `n` none, `w` weak, `s`
/// strong, anything else (an empty cell too) average (RMG-TPL-002; [`Strength::value`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Strength {
    /// No monsters, 0.
    None,
    /// Weak, 2.
    Weak,
    /// Average, 3.
    Average,
    /// Strong, 4.
    Strong,
}

impl Strength {
    /// The original's number (`rmg_zone` +0x90).
    pub const fn value(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Weak => 2,
            Self::Average => 3,
            Self::Strong => 4,
        }
    }
}

/// A template zone, one zone row of `rmg.txt` (record `rmg_zone`, `docs/exe/structs.toml`). The
/// marks are bit sets: bit `k` is the group's `k`-th column set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    /// Column 3: the id the connections name it by.
    pub id: i32,
    /// Columns 4 to 7.
    pub kind: ZoneKind,
    /// Column 8.
    pub base_size: i32,
    /// Columns 9 and 10: the least and most human players the zone is kept for.
    pub humans: [i32; 2],
    /// Columns 11 and 12: the least and most players, humans and computers.
    pub players: [i32; 2],
    /// Column 13, Ownership as read (the start position is the value less 1).
    pub ownership: i32,
    /// Columns 14 to 17: the zone colour's least towns, least castles, town and castle density.
    pub player_towns: [i32; 4],
    /// Columns 18 to 21: the same for neutral towns.
    pub neutral_towns: [i32; 4],
    /// Column 22: towns of the same type.
    pub same_type: bool,
    /// Columns 23 to 31: the town types, Castle to Conflux (9 bits).
    pub town_types: u16,
    /// Columns 32 to 38: the least mines, wood, mercury, ore, sulfur, crystal, gems, gold.
    pub mines: [i32; 7],
    /// Columns 39 to 45: the mines' densities in the same order.
    pub mine_density: [i32; 7],
    /// Column 46: the terrain matches the town.
    pub terrain_match: bool,
    /// Columns 47 to 54: the terrains, dirt to lava (8 bits).
    pub terrains: u8,
    /// Column 55.
    pub strength: Strength,
    /// Column 56: the monsters match the town.
    pub monster_match: bool,
    /// Column 57: neutral monsters.
    pub neutral_monsters: bool,
    /// Columns 58 to 66: the monsters' town types, Castle to the ninth (9 bits).
    pub monster_towns: u16,
    /// Columns 67 to 75: three treasure bands, each its low value, high value and density.
    pub treasure: [[i32; 3]; 3],
}

/// A template connection, one connection row of `rmg.txt` (record `rmg_zone_connection`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Columns 76 and 77: the two zones' ids as `c_atoi` reads them.
    pub zones: [i32; 2],
    /// Column 78: the guard's value.
    pub value: i32,
    /// Column 79 set.
    pub wide: bool,
    /// Column 80 set: a Border Guard.
    pub border_guard: bool,
    /// Columns 81 and 82: the least and most human players it is kept for.
    pub humans: [i32; 2],
    /// Columns 83 and 84: the least and most players, humans and computers.
    pub players: [i32; 2],
}

/// A template of `rmg.txt` (record `rmg_template`): its zones and connections in row order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// Column 0 of its first row, line breaks as read.
    pub name: String,
    /// Columns 1 and 2: the least and greatest map size (width × height × levels / 1296).
    pub sizes: [i32; 2],
    /// Its zone rows.
    pub zones: Vec<Zone>,
    /// Its connection rows, one per row (a pair given twice is two connections).
    pub connections: Vec<Connection>,
}

/// A template line of `objects.txt` with its picture's `.msk` (survey §2.1, "The template's masks
/// as read"). The masks are bit sets: bit `k` is the line's `k`-th character `1`, as the file
/// gives them, the cell `k % 8` columns left of and `k / 8` rows above the anchor (the game's bit
/// 47 − `k`; `docs/formats/h3m.md`, "Template masks").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTemplate {
    /// The picture's name (`.def`).
    pub picture: String,
    /// The passability mask (48 bits).
    pub passability: u64,
    /// The actions mask (48 bits).
    pub actions: u64,
    /// The third column's terrains (9 bits; the template's +0x14): the editor's, which only step
    /// 13's score tests (a blocking cell's land, `rmg_obstacle_score` 0x536D06).
    pub editor_terrains: u16,
    /// The fourth column's terrains (9 bits; +0x18): the ones it may stand on, which every
    /// terrain test of the generator reads (VCMI 1.7.5 `ObjectTemplate::readTxt` reads them as
    /// the allowed terrains too).
    pub terrains: u16,
    /// The object class.
    pub class: u32,
    /// The subclass.
    pub subclass: u32,
    /// The editor's group.
    pub group: u8,
    /// The overlay field.
    pub overlay: u8,
    /// The footprint's width in cells: the picture's `.msk` byte 0 (`msk_load` 0x514610; the
    /// sprite archives searched in the game's order, `default.msk`'s 1 without one; +0x34).
    pub width: u8,
    /// Its height: the `.msk`'s byte 1 (+0x38).
    pub height: u8,
    /// The colour mask (48 bits, bit `k` as the masks' above): the cells with body pixels, the
    /// `.msk`'s byte (47 − `k`) / 8, bit (47 − `k`) % 8 (+0x3C). A cell without one is passable
    /// whatever the passability mask says (0x515510).
    pub colour: u64,
}

/// An obstacle, one row of `rand_trn.txt` (record `rmg_obstacle`, RMG-TPL-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obstacle {
    /// Column 3: the object type.
    pub object_type: i32,
    /// Column 4: the subtype.
    pub subtype: i32,
    /// Column 6: the terrain.
    pub terrain: i32,
    /// Columns 7 to 15: the modifiers by terrain, dirt to water (the reader adds a tenth, -5000:
    /// code, not data).
    pub modifiers: [i32; 9],
    /// The Adjacent scores, one per obstacle row in order.
    pub adjacent: Vec<i32>,
    /// The Overlap scores, one per obstacle row in order.
    pub overlap: Vec<i32>,
}

/// An `objects.txt` line a pack adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTemplateLine {
    /// Inserted before this line of the table the earlier packs left (from 0); `None` (or the
    /// table's length) appends it. Lines before the same line keep the pack's order.
    pub before: Option<usize>,
    /// The line.
    pub template: ObjectTemplate,
}

/// An `objects.txt` line a pack replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTemplateOverride {
    /// The line of the table the earlier packs left (from 0).
    pub line: usize,
    /// Its new content.
    pub template: ObjectTemplate,
}

/// A change to a connection of a template of the pack's dependency closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionOverride {
    /// The template, by its index in the table as it stands after the pack's own templates.
    pub template: usize,
    /// The connection, by its index in the template's connections.
    pub connection: usize,
    /// The data quirk it fixes (`quirk.content.<name>`): applied only in profiles that turn the
    /// flag off (ADR-0007, amendment E04b T8e); `None` always applies.
    pub fixes: Option<String>,
    /// The connection's new zone ids.
    pub zones: [i32; 2],
}

/// The number of object types the generator's limits cover (`rmg_type_limit_map` 0x69CE4C and
/// `rmg_type_limit_zone` 0x69D1F4, 232 entries each).
pub const OBJECT_TYPES: usize = 232;

/// The limit an object type has before the pairs (`rmg_generator_create` 0x537D42).
pub const NO_LIMIT: i32 = 32_000;

/// The points around a zone step 1 tries (`rmg_layout_cos` 0x682500 and `rmg_layout_sin`
/// 0x682600, 32 entries each, one per 11.25°).
pub const LAYOUT_POINTS: usize = 32;

/// The terrains the generator's tables cover (dirt to lava, then water).
pub const TERRAINS: usize = 9;

/// The most terrains a core the part compiles on has: the [`TERRAINS`] the tables cover and rock
/// (9), SoD's ten. The zones' terrain marks, the tables and the painter's numbers are SoD's (E18's
/// CT-91, CT-92): a core of more is refused, not resized.
pub const MAX_TERRAINS: usize = TERRAINS + 1;

/// The most zones a template has: a cell keeps its zone's index in a signed byte (+0x20 bits 16
/// to 23, -1 none; E18's CT-95).
pub const MAX_ZONES: usize = 127;

/// The town types of a terrain's row in `rmg_terrain_towns` 0x682450 (four entries a terrain).
pub const TERRAIN_TOWNS: usize = 4;

/// The most pictures a terrain's picture set holds: the painter's cell word keeps a picture in 7
/// bits (`terrain_painter_cell_word` 0x5B48D0; survey §2.7.2).
pub const MAX_PICTURES: usize = 127;

/// The highest shape a terrain picture has: 0 the plain inside, 2 to 28 the transitions (the
/// sets' 58 ranges by shape and flag, rock's 116 by shape and variants; survey §2.7.1).
pub const MAX_SHAPE: u8 = 28;

/// The monster strengths the guard tables cover (0 to 5; RMG-SET-005 clamps the generator's to
/// 1 to 5).
pub const GUARD_STRENGTHS: usize = 6;

/// A connection's guard value tables by monster strength (RMG-CON-018; `rmg_connection_by_land`
/// 0x54138A and the other ways read them; E14 T4d2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardTables {
    /// The low threshold (`rmg_guard_threshold_low` 0x6823F0).
    pub threshold_low: [i32; GUARD_STRENGTHS],
    /// The high threshold (`rmg_guard_threshold_high` 0x682408).
    pub threshold_high: [i32; GUARD_STRENGTHS],
    /// The factor above the low threshold (`rmg_guard_factor_low` 0x682420).
    pub factor_low: [i32; GUARD_STRENGTHS],
    /// The factor above the high threshold (`rmg_guard_factor_high` 0x682438).
    pub factor_high: [i32; GUARD_STRENGTHS],
}

/// The creature levels a creature reward's budget covers (0 to 6, `rmg_creature_reward_budget`
/// 0x6824E0).
pub const CREATURE_LEVELS: usize = 7;

/// An object generator's kind: the vtable its record ends with (`rmg_object_generators_create`
/// 0x538B10; survey §2.1, "The object generators"), which names its methods (create, value, the
/// constant test).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GeneratorKind {
    /// 0x640B64: a plain object of its type and subtype, valued its value.
    Plain,
    /// 0x640B70: a random artifact (types 66 to 69).
    RandomArtifact,
    /// 0x640B7C: a Pandora's Box of a creature, one per creature (+0x14, its count +0x18).
    Creature,
    /// 0x640B88: a Pandora's Box of experience (+0x14).
    Experience,
    /// 0x640B94: a Pandora's Box of gold (+0x14).
    Gold,
    /// 0x640BA0: a Pandora's Box of every spell of the levels +0x14 to +0x18 and schools +0x1C.
    Spells,
    /// 0x640C30: a Keymaster's Tent, one per tent prototype (its subtype).
    Tent,
    /// 0x640BB8: a creature dwelling, one per subtype.
    Dwelling,
    /// 0x640BC4: a resource (types 76 and 79).
    Resource,
    /// 0x640BD0: a prison, its hero's experience +0x14.
    Prison,
    /// 0x640BDC: the Scholar.
    Scholar,
    /// 0x640BE8: a shrine (types 88 to 90).
    Shrine,
    /// 0x640BF4: the Witch Hut.
    WitchHut,
    /// 0x640C00: a seer hut rewarding a creature, one per seer hut prototype (its subtype) and
    /// creature (+0x14, its count +0x18).
    SeerCreature,
    /// 0x640C0C: a seer hut rewarding experience (+0x14), one per seer hut prototype.
    SeerExperience,
    /// 0x640C18: a seer hut rewarding gold (+0x14), one per seer hut prototype.
    SeerGold,
    /// 0x640C24: a spell scroll of the level +0x14.
    Scroll,
}

impl GeneratorKind {
    /// Its number in the part's hash: its place in this list.
    pub const fn value(self) -> u8 {
        self as u8
    }

    /// The subtype is a loop's: a dwelling's subtype, a tent's or seer hut's prototype (the
    /// part's entry holds 0).
    pub const fn looped_subtype(self) -> bool {
        matches!(
            self,
            Self::Tent
                | Self::Dwelling
                | Self::SeerCreature
                | Self::SeerExperience
                | Self::SeerGold
        )
    }
}

/// An object generator (`rmg_object_generator`, 0x14 to 0x20 bytes). In the part's table an entry
/// of a looped kind stands for its loop (a creature reward for every creature, a dwelling for
/// every subtype, a tent's or seer hut's entries for every prototype), its looped fields 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectGenerator {
    /// The vtable's kind.
    pub kind: GeneratorKind,
    /// +0x4: the object type.
    pub object_type: i32,
    /// +0x8: the subtype.
    pub subtype: i32,
    /// +0xC: the value (-1 for the kinds that compute theirs).
    pub value: i32,
    /// +0x10: the density, its weight in the choice.
    pub density: i32,
    /// +0x14 to +0x1C: a creature reward's creature and count; the amount (experience, gold, a
    /// prison's hero's experience, a seer hut's reward); a scroll's level; the spells' least and
    /// greatest level and their schools (air 1, fire 2, water 4, earth 8). Zeros past them.
    pub extra: [i32; 3],
}

/// The object generators' table and the constants their methods read, from SoD's executable
/// (`rmg_object_generators_create` 0x538B10 and the methods; E14 T5c).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjectGeneratorTables {
    /// The generators in their order, each looped kind's entry once.
    pub generators: Vec<ObjectGenerator>,
    /// A creature reward's budget by creature level (`rmg_creature_reward_budget` 0x6824E0).
    pub reward_budget: [i32; CREATURE_LEVELS],
    /// A creature reward's count's rounding thresholds (`rmg_creature_generator_init` 0x534250):
    /// over the first to tens, over the second to fives, over the third up to even.
    pub reward_rounding: [i32; 3],
    /// What a seer hut's creature reward's value loses before its two thirds are taken
    /// (`rmg_seer_creature_value` 0x534AF0: (2v − 4000) / 3).
    pub seer_reward_offset: i32,
    /// The creature ids the creature rewards walk down from: RoE's (118), the expansions' (145).
    pub reward_creatures: [i32; 2],
    /// The dwelling subtypes walked down from: RoE's (58), the expansions' (80).
    pub dwelling_subtypes: [i32; 2],
    /// The heroes a prison draws among (`rmg_hero_draw` 0x54B100): RoE's (128), the expansions'
    /// (145).
    pub prison_heroes: [i32; 2],
    /// The creature of each class 17 dwelling by subtype (`dwelling_creatures` 0x63D570).
    pub dwelling_creatures: Vec<i32>,
}

impl ObjectGeneratorTables {
    /// The per-format count of `pair` (RoE's, the expansions'): the code's `version < 1` test.
    pub fn by_format(pair: [i32; 2], format: MapFormat) -> i32 {
        pair[usize::from(format.version() >= 1)]
    }
}

/// One terrain's picture set of the game's terrain painter (`terrain_picture_set_init` 0x5B3780
/// with its static initializer's arguments; survey §2.7.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureSet {
    /// Byte +4: the terrain meets the others through dirt (the transitions' classes).
    pub through_dirt: bool,
    /// Byte +5: land; clear for water, whose pinches include a split ring of neighbours.
    pub land: bool,
    /// The flagged plain pictures' share in percent: at the painter's weight 4, half of it.
    pub share: u8,
    /// Per picture in the table's order its shape and flag (the decorated plain pictures).
    pub pictures: Vec<(u8, bool)>,
}

/// One class's object settings the generator reads (`object_settings_init` 0x41B500 fills them
/// at start-up; E14 T4b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectSettings {
    /// +0x0: a hero visits it from a neighbouring tile without entering it.
    pub not_entered: bool,
    /// +0x1: it may be entered from or left toward the three tiles above its entrance.
    pub from_above: bool,
    /// +0x2: removable.
    pub removable: bool,
    /// +0xC: a decoration (`object_classes_decoration` 0x63A854: classes 114 to 161 and 165 to
    /// 211): the writer writes the objects whose template's own class has it first (RMG-WRT-007;
    /// E14 T7c1).
    pub decoration: bool,
    /// +0x8: the class whose prototypes the generator files this class's templates among
    /// (`rmg_objects_read` 0x536200): its own unless the executable's pairs give another (AB's
    /// and SoD's decorations 165 to 205 as RoE's 114 to 161, 219 as 33, 220 as 53, 221 as 99,
    /// 223 as 21, 230 as 46).
    pub class_group: u8,
}

/// The texts the generator's writer puts into a generated map's name and description
/// (`rmg_write_header` 0x549CB0; RMG-WRT-001, RMG-WRT-010; E14 T7c1): read from SoD's executable
/// with their addresses (`packs/sod/rmg.toml`'s `[generator]`; the user, 2026-12-03, E14 decision
/// 34), none in the code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WriterTexts {
    /// The map's name (0x682900).
    pub map_name: String,
    /// The description's `c_sprintf` format (0x68286C), its conversions [`DESCRIPTION_CONVERSIONS`]
    /// in this order: the template's name, the seed, the width, the levels, the players (humans
    /// and computers), the computers, the water's name, the monster strength.
    pub description: String,
    /// The suffix appended after it for the format, RoE's, AB's, SoD's (0x68282C, 0x68283C,
    /// 0x682854).
    pub versions: [String; 3],
    /// Before a colour's name (0x66032C).
    pub separator: String,
    /// After a human colour's name (0x682820).
    pub human: String,
    /// Between a colour's name and its town choice's (0x68280C).
    pub town_choice: String,
    /// The colours' names, red first (`rmg_colour_names` 0x68270C), [`COLOURS`] of them.
    pub colours: Vec<String>,
    /// The town types' names, Castle's first (`rmg_town_names` 0x68272C), [`TOWN_TYPES`] of them.
    pub towns: Vec<String>,
    /// The water settings' names, none, normal and islands (`rmg_water_names` 0x682700).
    pub waters: Vec<String>,
}

/// The conversions of [`WriterTexts::description`], in order: `s` a text, `i` a number.
pub const DESCRIPTION_CONVERSIONS: [u8; 8] = *b"siiiiisi";

impl WriterTexts {
    /// Whether the texts fit the writer: a name per colour, town type and water setting, and a
    /// description whose conversions are [`DESCRIPTION_CONVERSIONS`] (`%` followed by `s` or
    /// `i`, `%%` a percent sign, no other).
    #[must_use]
    pub fn fit(&self) -> bool {
        let mut conversions = Vec::new();
        let mut bytes = self.description.bytes();
        while let Some(b) = bytes.next() {
            if b == b'%' {
                match bytes.next() {
                    Some(b'%') => {}
                    Some(c @ (b's' | b'i')) => conversions.push(c),
                    _ => return false,
                }
            }
        }
        conversions == DESCRIPTION_CONVERSIONS
            && self.colours.len() == COLOURS
            && self.towns.len() == usize::from(TOWN_TYPES)
            && self.waters.len() == 3
    }
}

/// One of rock's pictures (`rock_picture_shapes` 0x6424A8): its shape and two variant bytes,
/// which a transition's mirroring picks (rock has no mirrored pictures).
pub type RockPicture = (u8, [bool; 2]);

/// The generator's constants read from SoD's executable (ADR-0029 point 5; `packs/sod/rmg.toml`'s
/// `[generator]`, harvested with their addresses): what the generator's constructor
/// (`rmg_generator_create` 0x537B10) sets up besides the three tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratorTables {
    /// Per hero id, the hero table's (0x679DD0, 0x5C bytes a hero) byte +0x38 set: one of RoE's.
    pub heroes_roe: Vec<bool>,
    /// Its byte +0x39 set: one of the expansions'.
    pub heroes_expansions: Vec<bool>,
    /// Its byte +0x3A set: a campaign hero.
    pub heroes_campaign: Vec<bool>,
    /// The per-map limits by object type (`rmg_type_limits_a` 0x640718): object type and limit,
    /// in the table's order.
    pub map_limits: Vec<(u8, i32)>,
    /// The per-zone limits (`rmg_type_limits_b` 0x640808), in the table's order.
    pub zone_limits: Vec<(u8, i32)>,
    /// Step 1's cosines (`rmg_layout_cos` 0x682500), [`LAYOUT_POINTS`] of them, in
    /// ten-thousandths: the table's doubles are the ones nearest these decimals (0.9807 for
    /// cos 11.25°).
    pub layout_cos: Vec<i32>,
    /// Its sines (`rmg_layout_sin` 0x682600), likewise.
    pub layout_sin: Vec<i32>,
    /// Per terrain (dirt to lava, water), the four town types step 1 draws a zone's second town
    /// type among (`rmg_terrain_towns` 0x682450), -1 ending a row's own (RMG-QUIRK-12).
    pub terrain_towns: Vec<[i32; TERRAIN_TOWNS]>,
    /// Per town type (Castle to Conflux), its native terrain (`rmg_town_native_terrain`
    /// 0x6408C8).
    pub native_terrains: Vec<i32>,
    /// The terrain painter's picture sets, dirt to lava and water (`terrain_picture_sets`
    /// 0x642BD8), [`TERRAINS`] of them.
    pub picture_sets: Vec<PictureSet>,
    /// Rock's pictures (terrain 9's set, the second kind).
    pub rock_pictures: Vec<RockPicture>,
    /// The object settings by class, [`OBJECT_TYPES`] of them (`object_settings` 0x691698;
    /// E14 T4b).
    pub object_settings: Vec<ObjectSettings>,
    /// The connections' guard value tables (E14 T4d2).
    pub guards: GuardTables,
    /// The object generators (E14 T5c).
    pub objects: ObjectGeneratorTables,
    /// The writer's texts (E14 T7c1).
    pub texts: WriterTexts,
}

/// The limits by object type the generator places under, per map and per zone (RMG-SET-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeLimits {
    /// Per map.
    pub map: [i32; OBJECT_TYPES],
    /// Per zone.
    pub zone: [i32; OBJECT_TYPES],
}

impl GeneratorTables {
    /// Each hero's ban for `format`, by id (RMG-SET-008, `rmg_generator_create` 0x537D0B): banned
    /// when a campaign hero, or when not one of the format's heroes (RoE's for RoE, the
    /// expansions' for AB and SoD).
    // rule: RMG-SET-008
    pub fn banned_heroes(&self, format: MapFormat) -> Vec<bool> {
        let available = if format == MapFormat::RoE {
            &self.heroes_roe
        } else {
            &self.heroes_expansions
        };
        self.heroes_campaign
            .iter()
            .zip(available)
            .map(|(&campaign, &available)| campaign || !available)
            .collect()
    }

    /// The object settings of `class`; `None` past [`OBJECT_TYPES`] (the generator files no
    /// template of such a class, `rmg_objects_read` 0x536200; the compiler refuses one).
    pub fn object_settings_of(&self, class: u32) -> Option<&ObjectSettings> {
        self.object_settings.get(class as usize)
    }

    /// The limits by object type (RMG-SET-009, `rmg_generator_create` 0x537D3D to 0x537D95):
    /// every type [`NO_LIMIT`], then each table's pairs from its last to its first (a type given
    /// twice keeps its first pair's limit); a type past [`OBJECT_TYPES`] (which the compiler
    /// refuses) sets nothing.
    // rule: RMG-SET-009
    pub fn type_limits(&self) -> TypeLimits {
        let fill = |pairs: &[(u8, i32)]| {
            let mut limits = [NO_LIMIT; OBJECT_TYPES];
            for &(object_type, limit) in pairs.iter().rev() {
                if let Some(slot) = limits.get_mut(usize::from(object_type)) {
                    *slot = limit;
                }
            }
            limits
        };
        TypeLimits {
            map: fill(&self.map_limits),
            zone: fill(&self.zone_limits),
        }
    }
}

/// One pack's `rmg.toml`, as `h3-pack-rmg` parses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmgPack {
    /// The core pack's manifest (identity and dependencies).
    pub manifest: PackManifest,
    /// The templates it appends.
    pub templates: Vec<Template>,
    /// Its changes to connections.
    pub connection_overrides: Vec<ConnectionOverride>,
    /// The `objects.txt` lines it adds.
    pub object_templates: Vec<ObjectTemplateLine>,
    /// The `objects.txt` lines it replaces.
    pub object_template_overrides: Vec<ObjectTemplateOverride>,
    /// The whole obstacle table, if it gives one (it replaces an earlier pack's).
    pub obstacles: Option<Vec<Obstacle>>,
    /// The generator's tables, if it gives them (they replace an earlier pack's).
    pub generator: Option<GeneratorTables>,
}

impl RmgPack {
    /// A pack folder without an `rmg.toml`.
    pub const fn empty(manifest: PackManifest) -> Self {
        Self {
            manifest,
            templates: Vec::new(),
            connection_overrides: Vec::new(),
            object_templates: Vec::new(),
            object_template_overrides: Vec::new(),
            obstacles: None,
            generator: None,
        }
    }
}

/// Why the rmg part does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RmgCompileError {
    /// A pack (`id@version`) that is not one of the core's.
    UnknownPack(String),
    /// Two `rmg.toml` for one pack.
    DuplicatePack(String),
    /// A core pack without its `rmg.toml` definitions (an empty [`RmgPack`] stands for none).
    MissingPack(String),
    /// A pack's dependency loads after it or is not enabled.
    UnknownDependency {
        /// The pack.
        pack: String,
        /// The dependency.
        dependency: String,
    },
    /// An `objects.txt` line a pack names is past the table or not of its dependency closure.
    ObjectLine {
        /// The pack.
        pack: String,
        /// The line.
        line: usize,
    },
    /// A pack replaces one `objects.txt` line twice.
    DuplicateObjectOverride {
        /// The pack.
        pack: String,
        /// The line.
        line: usize,
    },
    /// A connection override names a template past the table or not of the pack's closure.
    Template {
        /// The pack.
        pack: String,
        /// The template.
        template: usize,
    },
    /// A connection override names a connection past its template's.
    Connection {
        /// The pack.
        pack: String,
        /// The template.
        template: usize,
        /// The connection.
        connection: usize,
    },
    /// An override fixes a flag that is not a registered data quirk.
    NotADataQuirk(String),
    /// An obstacle's Adjacent or Overlap scores are not one per obstacle row.
    ObstacleScores {
        /// The pack.
        pack: String,
        /// The obstacle row.
        obstacle: usize,
    },
    /// The generator's hero bytes are not one each per hero, a limit's or an object generator's
    /// object type is past [`OBJECT_TYPES`], an object generators' walk is past what it indexes,
    /// or another of its tables is not of its shape.
    GeneratorTables(String),
    /// The core has more factions (this many) than the generator's town types ([`TOWN_TYPES`]:
    /// the zones' town marks, the draws `% 9` and the tables are SoD's; E18's CT-86, CT-87).
    Factions(usize),
    /// The core has more terrains (this many) than [`MAX_TERRAINS`] (E18's CT-91, CT-92).
    Terrains(usize),
    /// An `objects.txt` line of a class past [`OBJECT_TYPES`] (the limits, the settings and the
    /// counts are by class; E18's CT-96).
    ObjectClass {
        /// The pack that gave the line.
        pack: String,
        /// The line's picture.
        picture: String,
        /// Its class.
        class: u32,
    },
    /// An `objects.txt` line the generator files among the monsters (class group 54) of a
    /// subclass past the creatures the guards read ([`GUARD_CREATURES`]; E18's CT-89).
    Monster {
        /// The pack that gave the line.
        pack: String,
        /// The line's picture.
        picture: String,
        /// Its subclass.
        subclass: u32,
    },
    /// A template of more than [`MAX_ZONES`] zones (E18's CT-95).
    Zones {
        /// The pack.
        pack: String,
        /// The template's name.
        template: String,
    },
}

impl fmt::Display for RmgCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPack(pack) => write!(f, "rmg.toml of `{pack}`, which the core has not"),
            Self::DuplicatePack(pack) => write!(f, "two rmg.toml for pack `{pack}`"),
            Self::MissingPack(pack) => write!(f, "no rmg.toml definitions for pack `{pack}`"),
            Self::UnknownDependency { pack, dependency } => {
                write!(
                    f,
                    "pack `{pack}` depends on `{dependency}`, not loaded before it"
                )
            }
            Self::ObjectLine { pack, line } => write!(
                f,
                "pack `{pack}` names objects.txt line {line}, past the table or outside its closure"
            ),
            Self::DuplicateObjectOverride { pack, line } => {
                write!(f, "pack `{pack}` replaces objects.txt line {line} twice")
            }
            Self::Template { pack, template } => write!(
                f,
                "pack `{pack}` names template {template}, past the table or outside its closure"
            ),
            Self::Connection {
                pack,
                template,
                connection,
            } => write!(
                f,
                "pack `{pack}` names connection {connection} of template {template}, which has not \
                 as many"
            ),
            Self::NotADataQuirk(flag) => {
                write!(
                    f,
                    "an override fixes `{flag}`, which is no registered data quirk flag"
                )
            }
            Self::ObstacleScores { pack, obstacle } => write!(
                f,
                "pack `{pack}`: obstacle row {obstacle}'s Adjacent and Overlap need one score per \
                 obstacle row"
            ),
            Self::GeneratorTables(pack) => write!(
                f,
                "pack `{pack}`: the generator's hero bytes need one each per hero, its limits \
                 object types below {OBJECT_TYPES}, its layout {LAYOUT_POINTS} cosines and sines, \
                 its terrain towns {TERRAINS} rows of town types (-1 to 8), its native terrains \
                 one terrain (0 to 8) per town type, its object settings one per class below \
                 {OBJECT_TYPES} and its object generators' types below {OBJECT_TYPES} and walks \
                 within the creatures, dwellings and heroes they index"
            ),
            Self::Factions(n) => write!(
                f,
                "the core has {n} factions, the generator's tables {TOWN_TYPES} town types"
            ),
            Self::Terrains(n) => write!(
                f,
                "the core has {n} terrains, the generator's tables at most {MAX_TERRAINS}"
            ),
            Self::ObjectClass {
                pack,
                picture,
                class,
            } => write!(
                f,
                "pack `{pack}`: object template `{picture}`'s class {class} is past the \
                 generator's {OBJECT_TYPES}"
            ),
            Self::Monster {
                pack,
                picture,
                subclass,
            } => write!(
                f,
                "pack `{pack}`: monster `{picture}`'s subclass {subclass} is past the \
                 {GUARD_CREATURES} creatures the guards read"
            ),
            Self::Zones { pack, template } => write!(
                f,
                "pack `{pack}`: template `{template}` has more than {MAX_ZONES} zones"
            ),
        }
    }
}

/// The compiled rmg part: the three tables for the core's profile, with its hash (ADR-0029
/// point 5). It is not part of the core `Ruleset`: a game reads the map, not the generator's data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmgRuleset {
    core_hash: u64,
    templates: Vec<Template>,
    object_templates: Vec<ObjectTemplate>,
    obstacles: Vec<Obstacle>,
    generator: Option<GeneratorTables>,
    hash: u64,
    /// No part of the hash ([`RmgRuleset::with_look`]).
    look: Option<LookTable>,
}

impl RmgRuleset {
    /// The part without tables on `core` (what packs without an `rmg.toml` compile to).
    pub fn empty(core: &Ruleset) -> Self {
        Self::new(core, Tables::default())
    }

    /// Compiles one rmg pack per pack of `core`, in the core's load order, with the core's
    /// profile (its data quirk flags gate the overrides).
    ///
    /// # Errors
    ///
    /// An [`RmgCompileError`] for the first check that fails: the core's factions and terrains
    /// within SoD's rows first, then the packs in order, then the object lines' classes.
    pub fn compile(core: &Ruleset, packs: &[RmgPack]) -> Result<Self, RmgCompileError> {
        let factions = core.factions().len();
        if factions > usize::from(TOWN_TYPES) {
            return Err(RmgCompileError::Factions(factions));
        }
        let terrains = core.terrains().len();
        if terrains > MAX_TERRAINS {
            return Err(RmgCompileError::Terrains(terrains));
        }
        let order = load_order(core, packs)?;
        let mut tables = Tables::default();
        for (rank, (pack, closure)) in order.iter().enumerate() {
            let scope = Scope {
                id: &pack.manifest.id,
                rank,
                closure,
            };
            tables.objects(&scope, pack)?;
            if let Some(t) = pack.templates.iter().find(|t| t.zones.len() > MAX_ZONES) {
                return Err(RmgCompileError::Zones {
                    pack: String::from(scope.id),
                    template: t.name.clone(),
                });
            }
            tables
                .templates
                .extend(pack.templates.iter().map(|t| (rank, t.clone())));
            tables.overrides(&scope, core, pack)?;
            if let Some(obstacles) = &pack.obstacles {
                tables.obstacles(&scope, obstacles)?;
            }
            if let Some(generator) = &pack.generator {
                tables.generator(&scope, generator)?;
            }
        }
        tables.classes(&order)?;
        Ok(Self::new(core, tables))
    }

    fn new(core: &Ruleset, tables: Tables) -> Self {
        let mut part = Self {
            core_hash: core.content_hash(),
            templates: tables.templates.into_iter().map(|(_, t)| t).collect(),
            object_templates: tables.objects.into_iter().map(|(_, o)| o).collect(),
            obstacles: tables.obstacles,
            generator: tables.generator,
            hash: 0,
            look: None,
        };
        part.hash = hash_of(&part);
        part
    }

    /// The content hash of the core ruleset this part was compiled on.
    pub const fn core_hash(&self) -> u64 {
        self.core_hash
    }

    /// Canonical hash of the compiled part ([`RMG_RULESET_HASH_VERSION`]); with the generator's
    /// version, the profile, the settings and the seed it names a generated map's provenance
    /// (ADR-0029 point 7).
    pub const fn content_hash(&self) -> u64 {
        self.hash
    }

    /// The part with the table the look of finished maps is judged by. A map of the original's
    /// generator does not depend on it, so the part's hash does not either: the table has its own
    /// ([`LookTable::content_hash`]). It is of maps made by the part's own rules, as far as they move
    /// the look: who loads the packs picks it so.
    #[must_use]
    pub fn with_look(self, look: LookTable) -> Self {
        let look = Some(look);
        Self { look, ..self }
    }

    /// The table the look is judged by, if one was given.
    pub const fn look(&self) -> Option<&LookTable> {
        self.look.as_ref()
    }

    /// `rmg.txt`'s templates in row order.
    pub fn templates(&self) -> &[Template] {
        &self.templates
    }

    /// `objects.txt`'s template lines in file order.
    pub fn object_templates(&self) -> &[ObjectTemplate] {
        &self.object_templates
    }

    /// `rand_trn.txt`'s obstacle rows in order.
    pub fn obstacles(&self) -> &[Obstacle] {
        &self.obstacles
    }

    /// The generator's tables; `None` without them (a ruleset without `sod` has no generator,
    /// ADR-0029 point 5).
    pub const fn generator(&self) -> Option<&GeneratorTables> {
        self.generator.as_ref()
    }
}

impl CanonicalHash for RmgRuleset {
    /// The part's canonical bytes: [`RMG_RULESET_HASH_VERSION`]; the templates (their number,
    /// each its name, sizes, zones (their number, each its fields in [`Zone`]'s order, the kind
    /// and the strength as the original's numbers) and connections (their number, each its
    /// fields in [`Connection`]'s order)); the object templates (their number, each its fields
    /// in [`ObjectTemplate`]'s order); the obstacles (their number, each its fields in
    /// [`Obstacle`]'s order, the scores with their number); the generator's tables (whether given,
    /// then each list with its number in [`GeneratorTables`]' order, a pair its type and limit,
    /// a terrain's town types without their number, E14 T3c; an object settings' fields in
    /// [`ObjectSettings`]' order, E14 T4b; the guard tables in [`GuardTables`]' order without
    /// their number, E14 T4d2; the object generators in [`ObjectGeneratorTables`]' order, each
    /// generator its kind's number and its fields, the arrays without their number, E14 T5c; the
    /// writer's texts in [`WriterTexts`]' order, the lists without their number, E14 T7c1).
    /// The core's hash is not part of it.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(RMG_RULESET_HASH_VERSION);
        h.write_len(self.templates.len());
        for t in &self.templates {
            t.name.as_str().hash_into(h);
            write_i32s(h, &t.sizes);
            h.write_len(t.zones.len());
            t.zones.iter().for_each(|z| hash_zone(h, z));
            h.write_len(t.connections.len());
            for c in &t.connections {
                write_i32s(h, &c.zones);
                h.write_i32(c.value);
                h.write_bool(c.wide);
                h.write_bool(c.border_guard);
                write_i32s(h, &c.humans);
                write_i32s(h, &c.players);
            }
        }
        h.write_len(self.object_templates.len());
        for o in &self.object_templates {
            o.picture.as_str().hash_into(h);
            h.write_u64(o.passability);
            h.write_u64(o.actions);
            h.write_u16(o.editor_terrains);
            h.write_u16(o.terrains);
            h.write_u32(o.class);
            h.write_u32(o.subclass);
            h.write_u8(o.group);
            h.write_u8(o.overlay);
            h.write_u8(o.width);
            h.write_u8(o.height);
            h.write_u64(o.colour);
        }
        h.write_len(self.obstacles.len());
        for o in &self.obstacles {
            h.write_i32(o.object_type);
            h.write_i32(o.subtype);
            h.write_i32(o.terrain);
            write_i32s(h, &o.modifiers);
            h.write_len(o.adjacent.len());
            write_i32s(h, &o.adjacent);
            h.write_len(o.overlap.len());
            write_i32s(h, &o.overlap);
        }
        h.write_bool(self.generator.is_some());
        if let Some(g) = &self.generator {
            for bytes in [&g.heroes_roe, &g.heroes_expansions, &g.heroes_campaign] {
                h.write_len(bytes.len());
                bytes.iter().for_each(|&b| h.write_bool(b));
            }
            for pairs in [&g.map_limits, &g.zone_limits] {
                h.write_len(pairs.len());
                for &(object_type, limit) in pairs {
                    h.write_u8(object_type);
                    h.write_i32(limit);
                }
            }
            for values in [&g.layout_cos, &g.layout_sin] {
                h.write_len(values.len());
                write_i32s(h, values);
            }
            h.write_len(g.terrain_towns.len());
            for row in &g.terrain_towns {
                write_i32s(h, row);
            }
            h.write_len(g.native_terrains.len());
            write_i32s(h, &g.native_terrains);
            h.write_len(g.picture_sets.len());
            for set in &g.picture_sets {
                h.write_bool(set.through_dirt);
                h.write_bool(set.land);
                h.write_u8(set.share);
                h.write_len(set.pictures.len());
                for &(shape, flag) in &set.pictures {
                    h.write_u8(shape);
                    h.write_bool(flag);
                }
            }
            h.write_len(g.rock_pictures.len());
            for &(shape, [a, b]) in &g.rock_pictures {
                h.write_u8(shape);
                h.write_bool(a);
                h.write_bool(b);
            }
            h.write_len(g.object_settings.len());
            for o in &g.object_settings {
                h.write_bool(o.not_entered);
                h.write_bool(o.from_above);
                h.write_bool(o.removable);
                h.write_bool(o.decoration);
                h.write_u8(o.class_group);
            }
            let t = &g.guards;
            for table in [
                &t.threshold_low,
                &t.threshold_high,
                &t.factor_low,
                &t.factor_high,
            ] {
                write_i32s(h, table);
            }
            let o = &g.objects;
            h.write_len(o.generators.len());
            for g in &o.generators {
                h.write_u8(g.kind.value());
                write_i32s(h, &[g.object_type, g.subtype, g.value, g.density]);
                write_i32s(h, &g.extra);
            }
            write_i32s(h, &o.reward_budget);
            write_i32s(h, &o.reward_rounding);
            h.write_i32(o.seer_reward_offset);
            for pair in [o.reward_creatures, o.dwelling_subtypes, o.prison_heroes] {
                write_i32s(h, &pair);
            }
            h.write_len(o.dwelling_creatures.len());
            write_i32s(h, &o.dwelling_creatures);
            let t = &g.texts;
            let lists = [&t.colours, &t.towns, &t.waters];
            for text in [&t.map_name, &t.description]
                .into_iter()
                .chain(&t.versions)
                .chain([&t.separator, &t.human, &t.town_choice])
                .chain(lists.into_iter().flatten())
            {
                text.as_str().hash_into(h);
            }
        }
    }
}

fn write_i32s(h: &mut StateHasher, values: &[i32]) {
    values.iter().for_each(|&v| h.write_i32(v));
}

fn hash_zone(h: &mut StateHasher, z: &Zone) {
    h.write_i32(z.id);
    h.write_i32(z.kind.value());
    h.write_i32(z.base_size);
    write_i32s(h, &z.humans);
    write_i32s(h, &z.players);
    h.write_i32(z.ownership);
    write_i32s(h, &z.player_towns);
    write_i32s(h, &z.neutral_towns);
    h.write_bool(z.same_type);
    h.write_u16(z.town_types);
    write_i32s(h, &z.mines);
    write_i32s(h, &z.mine_density);
    h.write_bool(z.terrain_match);
    h.write_u8(z.terrains);
    h.write_i32(z.strength.value());
    h.write_bool(z.monster_match);
    h.write_bool(z.neutral_monsters);
    h.write_u16(z.monster_towns);
    z.treasure.iter().for_each(|band| write_i32s(h, band));
}

/// The pack being compiled: its id, its place in the load order and its dependency closure (as
/// places in the load order, itself included).
struct Scope<'a> {
    id: &'a str,
    rank: usize,
    closure: &'a BTreeSet<usize>,
}

impl Scope<'_> {
    fn sees(&self, rank: usize) -> bool {
        self.closure.contains(&rank)
    }
}

/// The tables so far, each entry with the load-order place of the pack that gave it.
#[derive(Default)]
struct Tables {
    templates: Vec<(usize, Template)>,
    objects: Vec<(usize, ObjectTemplate)>,
    obstacles: Vec<Obstacle>,
    generator: Option<GeneratorTables>,
}

impl Tables {
    /// Applies a pack's `objects.txt` lines: every line it names is of the table the earlier
    /// packs left and of its closure (`before` may also be the table's length).
    fn objects(&mut self, scope: &Scope<'_>, pack: &RmgPack) -> Result<(), RmgCompileError> {
        let len = self.objects.len();
        let line_error = |line| RmgCompileError::ObjectLine {
            pack: String::from(scope.id),
            line,
        };
        let seen = |line: usize| {
            self.objects
                .get(line)
                .is_some_and(|(rank, _)| scope.sees(*rank))
        };
        let mut replaced: Vec<Option<&ObjectTemplate>> = alloc::vec![None; len];
        for o in &pack.object_template_overrides {
            if !seen(o.line) {
                return Err(line_error(o.line));
            }
            match replaced.get_mut(o.line) {
                Some(slot @ None) => *slot = Some(&o.template),
                _ => {
                    return Err(RmgCompileError::DuplicateObjectOverride {
                        pack: String::from(scope.id),
                        line: o.line,
                    });
                }
            }
        }
        // The added lines by the line they go before (`len`: appended), in the pack's order.
        let mut before: Vec<Vec<&ObjectTemplate>> = alloc::vec![Vec::new(); len + 1];
        for o in &pack.object_templates {
            let at = o.before.unwrap_or(len);
            match before.get_mut(at) {
                Some(slot) if at == len || seen(at) => slot.push(&o.template),
                _ => return Err(line_error(at)),
            }
        }
        let old = core::mem::take(&mut self.objects);
        let mut lines = Vec::with_capacity(len + pack.object_templates.len());
        let mut added = before.into_iter();
        for ((rank, template), new) in old.into_iter().zip(replaced) {
            let inserted = added.next().unwrap_or_default();
            lines.extend(inserted.into_iter().map(|t| (scope.rank, t.clone())));
            lines.push(new.map_or((rank, template), |t| (scope.rank, t.clone())));
        }
        lines.extend(added.flatten().map(|t| (scope.rank, t.clone())));
        self.objects = lines;
        Ok(())
    }

    /// Applies a pack's connection overrides, each checked in every profile and applied when its
    /// flag (if any) is off.
    fn overrides(
        &mut self,
        scope: &Scope<'_>,
        core: &Ruleset,
        pack: &RmgPack,
    ) -> Result<(), RmgCompileError> {
        for o in &pack.connection_overrides {
            let template = self
                .templates
                .get_mut(o.template)
                .filter(|(rank, _)| scope.sees(*rank))
                .map(|(_, t)| t)
                .ok_or_else(|| RmgCompileError::Template {
                    pack: String::from(scope.id),
                    template: o.template,
                })?;
            let connection = template.connections.get_mut(o.connection).ok_or_else(|| {
                RmgCompileError::Connection {
                    pack: String::from(scope.id),
                    template: o.template,
                    connection: o.connection,
                }
            })?;
            let applies = override_applies(o.fixes.as_deref(), &REGISTRY, core.quirks())
                .map_err(|_| RmgCompileError::NotADataQuirk(o.fixes.clone().unwrap_or_default()))?;
            if applies {
                connection.zones = o.zones;
            }
        }
        Ok(())
    }

    /// A pack's whole obstacle table, each row with one Adjacent and one Overlap score per row.
    fn obstacles(
        &mut self,
        scope: &Scope<'_>,
        obstacles: &[Obstacle],
    ) -> Result<(), RmgCompileError> {
        let n = obstacles.len();
        if let Some(obstacle) = obstacles
            .iter()
            .position(|o| o.adjacent.len() != n || o.overlap.len() != n)
        {
            return Err(RmgCompileError::ObstacleScores {
                pack: String::from(scope.id),
                obstacle,
            });
        }
        self.obstacles = obstacles.to_vec();
        Ok(())
    }

    /// A pack's generator's tables: the three hero lists of one length, the limits' types below
    /// [`OBJECT_TYPES`], [`LAYOUT_POINTS`] cosines and sines, [`TERRAINS`] rows of town types
    /// (-1 to 8), a terrain (0 to 8) per town type, [`TERRAINS`] picture sets and rock's
    /// pictures, at most [`MAX_PICTURES`] each, their shapes at most [`MAX_SHAPE`], the shares
    /// at most 100, and [`OBJECT_TYPES`] object settings whose class groups are below it.
    fn generator(
        &mut self,
        scope: &Scope<'_>,
        generator: &GeneratorTables,
    ) -> Result<(), RmgCompileError> {
        let heroes = generator.heroes_roe.len();
        let fits = generator.heroes_expansions.len() == heroes
            && generator.heroes_campaign.len() == heroes
            && generator
                .map_limits
                .iter()
                .chain(&generator.zone_limits)
                .all(|&(object_type, _)| usize::from(object_type) < OBJECT_TYPES)
            && generator.layout_cos.len() == LAYOUT_POINTS
            && generator.layout_sin.len() == LAYOUT_POINTS
            && generator.terrain_towns.len() == TERRAINS
            && generator
                .terrain_towns
                .iter()
                .flatten()
                .all(|town| (-1..=8).contains(town))
            && generator.native_terrains.len() == usize::from(TOWN_TYPES)
            && generator
                .native_terrains
                .iter()
                .all(|terrain| (0..=8).contains(terrain))
            && generator.picture_sets.len() == TERRAINS
            && generator.picture_sets.iter().all(|set| {
                set.share <= 100
                    && set.pictures.len() <= MAX_PICTURES
                    && set.pictures.iter().all(|&(shape, _)| shape <= MAX_SHAPE)
            })
            && generator.rock_pictures.len() <= MAX_PICTURES
            && generator
                .rock_pictures
                .iter()
                .all(|&(shape, _)| shape <= MAX_SHAPE)
            && generator.object_settings.len() == OBJECT_TYPES
            && generator
                .object_settings
                .iter()
                .all(|o| usize::from(o.class_group) < OBJECT_TYPES)
            && objects_fit(&generator.objects, heroes)
            && generator.texts.fit();
        if !fits {
            return Err(RmgCompileError::GeneratorTables(String::from(scope.id)));
        }
        self.generator = Some(generator.clone());
        Ok(())
    }

    /// The object lines within SoD's rows (E18's CT-96, CT-89): each line's class below
    /// [`OBJECT_TYPES`] (the original files no line past it, `rmg_objects_read` 0x536200: the port
    /// refuses it instead), and a line the generator files among the monsters (its class's group,
    /// 54) of a creature the guards read (`rmg_guard_monster_create` faults on one past them). The
    /// error names the pack that gave the line.
    fn classes(&self, order: &[(&RmgPack, BTreeSet<usize>)]) -> Result<(), RmgCompileError> {
        let settings = self
            .generator
            .as_ref()
            .map_or(&[][..], |g| g.object_settings.as_slice());
        for (rank, o) in &self.objects {
            let pack = || order.get(*rank).map_or("", |(p, _)| &p.manifest.id).into();
            let class = o.class as usize;
            if class >= OBJECT_TYPES {
                return Err(RmgCompileError::ObjectClass {
                    pack: pack(),
                    picture: o.picture.clone(),
                    class: o.class,
                });
            }
            let group = settings
                .get(class)
                .map_or(class, |s| usize::from(s.class_group));
            if group == MONSTERS && o.subclass as usize >= GUARD_CREATURES {
                return Err(RmgCompileError::Monster {
                    pack: pack(),
                    picture: o.picture.clone(),
                    subclass: o.subclass,
                });
            }
        }
        Ok(())
    }
}

/// The object generators' counts within what they index: the creature rewards' walk within the
/// creature table the generator reads ([`GUARD_CREATURES`]), the dwellings' within their
/// creatures, each a creature of that table, the prisons' heroes within the heroes; each
/// generator's type below [`OBJECT_TYPES`] (step 10 indexes the counts and limits by it).
fn objects_fit(o: &ObjectGeneratorTables, heroes: usize) -> bool {
    let within = |pair: [i32; 2], n: usize| pair.iter().all(|&k| (0..=n as i32).contains(&k));
    o.generators
        .iter()
        .all(|g| (0..OBJECT_TYPES as i32).contains(&g.object_type))
        && within(o.reward_creatures, GUARD_CREATURES)
        && within(o.dwelling_subtypes, o.dwelling_creatures.len())
        && within(o.prison_heroes, heroes)
        && o.dwelling_creatures
            .iter()
            .all(|&c| (0..GUARD_CREATURES as i32).contains(&c))
}

/// The packs in the core's load order, each with its closure as places in that order.
fn load_order<'a>(
    core: &Ruleset,
    packs: &'a [RmgPack],
) -> Result<Vec<(&'a RmgPack, BTreeSet<usize>)>, RmgCompileError> {
    let mut by_id: Vec<(&str, &RmgPack)> = Vec::new();
    for pack in packs {
        let id = pack.manifest.id.as_str();
        let known = core
            .packs()
            .iter()
            .any(|(core_id, version)| core_id == id && *version == pack.manifest.version);
        if !known {
            let mut text = String::from(id);
            text.push('@');
            text.push_str(&pack.manifest.version);
            return Err(RmgCompileError::UnknownPack(text));
        }
        if by_id.iter().any(|(seen, _)| *seen == id) {
            return Err(RmgCompileError::DuplicatePack(String::from(id)));
        }
        by_id.push((id, pack));
    }
    let mut order: Vec<(&RmgPack, BTreeSet<usize>)> = Vec::new();
    for (rank, (id, _)) in core.packs().iter().enumerate() {
        let pack = by_id
            .iter()
            .find(|(seen, _)| seen == id)
            .map(|(_, p)| *p)
            .ok_or_else(|| RmgCompileError::MissingPack(id.clone()))?;
        let mut closure = BTreeSet::from([rank]);
        for dependency in &pack.manifest.depends {
            let inner = order
                .iter()
                .find(|(p, _)| p.manifest.id == *dependency)
                .map(|(_, c)| c)
                .ok_or_else(|| RmgCompileError::UnknownDependency {
                    pack: id.clone(),
                    dependency: dependency.clone(),
                })?;
            closure.extend(inner.iter().copied());
        }
        order.push((pack, closure));
    }
    Ok(order)
}
