//! Static tables inside `Heroes3.exe` (`docs/formats/installation.md` §5, §7).
//!
//! Only builds listed in [`KNOWN_BUILDS`] are read: the table location is build-specific, so an
//! unknown executable is rejected instead of being read at a guessed offset.

use crate::{FormatError, le};

pub mod rmg_generators;
pub mod towns;

pub use rmg_generators::{
    CodeValue, RMG_CREATURE_LEVELS, RmgGeneratorData, RmgGeneratorKind, RmgGeneratorRecord,
    RmgGeneratorTables, rmg_generators, rmg_generators_at,
};
pub use towns::{TownTables, town_data};

/// A build of the executable whose static tables are located.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownBuild {
    /// Human-readable name.
    pub name: &'static str,
    /// COFF header `TimeDateStamp`.
    pub timestamp: u32,
    /// File length in bytes.
    pub file_len: usize,
    /// Virtual address of the static creature table.
    pub creature_table_va: u32,
    /// Number of creature records.
    pub creature_count: usize,
    /// Hero, specialty, skill-value and spell tables (E04a T3).
    pub heroes: HeroTables,
    /// The battlefield's obstacle tables (E04c T2b).
    pub obstacles: ObstacleTables,
    /// The siege's tables and constants (E04c T5).
    pub siege: SiegeTables,
    /// The wall shots' tables and constants (E04c T6).
    pub wall_shots: WallShotTables,
    /// The towns' tables (E09 T5b2b1).
    pub towns: TownTables,
    /// Virtual address of a creature bank's battle hexes, `i32` × [`BANK_STACKS`] per side, the
    /// attacker first (`bank_battle_hexes`, E08 T124a).
    pub bank_hexes_va: u32,
    /// The map generator's limit tables (E14 T2c) and step 1's tables (E14 T3c).
    pub rmg: RmgTables,
    /// The map generator's object generators (E14 T5c).
    pub rmg_generators: RmgGeneratorTables,
    /// The map generator's writer's texts (E14 T7c1).
    pub rmg_texts: RmgTextTables,
}

/// Where a build keeps the map generator's limits by object type (`rmg_generator_create`
/// 0x537D5A to 0x537D95; survey `docs/rules/surveys/E14-generator.md` §1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RmgTables {
    /// Virtual address of the per-map pairs (`rmg_type_limits_a`): object type and limit, `i32`
    /// each.
    pub map_limits_va: u32,
    /// Number of those pairs.
    pub map_limits: usize,
    /// Virtual address of the per-zone pairs (`rmg_type_limits_b`).
    pub zone_limits_va: u32,
    /// Number of those pairs.
    pub zone_limits: usize,
    /// Virtual address of step 1's cosines (`rmg_layout_cos`, `f64` each; survey §2.2).
    pub layout_cos_va: u32,
    /// Virtual address of its sines (`rmg_layout_sin`).
    pub layout_sin_va: u32,
    /// Number of entries of each.
    pub layout_points: usize,
    /// Virtual address of the terrains' town types (`rmg_terrain_towns`, four `i32` a terrain).
    pub terrain_towns_va: u32,
    /// Number of terrains (rows).
    pub terrains: usize,
    /// Virtual address of the towns' native terrains (`rmg_town_native_terrain`, `i32` each).
    pub native_terrains_va: u32,
    /// Number of town types.
    pub town_types: usize,
    /// Virtual address of the terrain painter's picture sets by terrain (`terrain_picture_sets`,
    /// a set's address per terrain; survey §2.7.1).
    pub picture_sets_va: u32,
    /// Per terrain from dirt, the virtual address of its picture set's static initializer
    /// (`<terrain>_picture_set_static_init`): `push table`, `push count`, `push share`,
    /// `push byte +5`, `push byte +4`, `mov ecx, set`, its constructor's call.
    pub picture_set_inits: &'static [u32],
    /// Virtual address of rock's pictures (`rock_picture_shapes`, 8 bytes each: the shape as a
    /// `u32`, two variant bytes).
    pub rock_pictures_va: u32,
    /// Number of rock's pictures.
    pub rock_pictures: usize,
    /// Virtual address of the (class, value) pairs `object_settings_init` 0x41B500 copies to the
    /// object settings' +0x8 (`object_class_values`, two `i32` each; E14 T4b).
    pub class_groups_va: u32,
    /// Number of those pairs.
    pub class_groups: usize,
    /// Virtual address of the classes (`i32` each) whose settings get +0x0 set
    /// (`object_classes_not_entered`).
    pub not_entered_va: u32,
    /// Number of those classes.
    pub not_entered: usize,
    /// Virtual address of the classes whose settings get +0x1 set (`object_classes_from_above`).
    pub from_above_va: u32,
    /// Number of those classes.
    pub from_above: usize,
    /// Virtual address of the classes whose settings get +0x2 set (`object_classes_removable`).
    pub removable_va: u32,
    /// Number of those classes.
    pub removable: usize,
    /// Virtual address of the classes whose settings get the decoration flag +0xC
    /// (`object_classes_decoration`; E14 T7c1): the generator's writer writes their objects first.
    pub decoration_va: u32,
    /// Number of those classes.
    pub decoration: usize,
    /// Virtual address of the connections' guard tables, [`RMG_GUARD_TABLES`] of
    /// [`RMG_GUARD_STRENGTHS`] `i32` each in a row (`rmg_guard_threshold_low`, then `_high`,
    /// `rmg_guard_factor_low`, `_high`; survey §2.3; E14 T4d2).
    pub guard_tables_va: u32,
}

/// The connections' guard tables (the two thresholds and their factors).
pub const RMG_GUARD_TABLES: usize = 4;

/// The monster strengths each guard table covers (0 to 5).
pub const RMG_GUARD_STRENGTHS: usize = 6;

/// The terrain painter's picture set of one terrain (`terrain_picture_set_init` 0x5B3780's
/// arguments and table; survey §2.7.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureSetData {
    /// Byte +4: the terrain meets the others through dirt (the transitions' classes).
    pub through_dirt: bool,
    /// Byte +5: land (the painter's pinches without the ring).
    pub land: bool,
    /// The flagged plain pictures' share in percent.
    pub share: u8,
    /// Per picture its shape (0 to 28) and flag.
    pub pictures: Vec<(u8, bool)>,
}

/// One class's object settings as `object_settings_init` 0x41B500 fills them: the bytes the map
/// generator reads (E14 T4b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectSettingsData {
    /// +0x0: visited from a neighbouring tile, not entered.
    pub not_entered: bool,
    /// +0x1: entered from or left toward the three tiles above its entrance.
    pub from_above: bool,
    /// +0x2: removable.
    pub removable: bool,
    /// +0xC: a decoration (E14 T7c1): `rmg_write_map` writes the objects whose template's own class
    /// has it before the others.
    pub decoration: bool,
    /// +0x8: the class whose prototypes the generator files this class's among
    /// (`rmg_objects_read` 0x536200): the class itself unless a pair gives another.
    pub class_group: u8,
}

/// The map generator's limit pairs of a build, in the tables' order, and step 1's tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmgData {
    /// Per map: object type and limit.
    pub map_limits: Vec<(u8, i32)>,
    /// Per zone.
    pub zone_limits: Vec<(u8, i32)>,
    /// Step 1's cosines in ten-thousandths: each double is the one nearest its decimal (the
    /// table's are written with four decimals, 0.9807), which [`rmg_data`] checks.
    pub layout_cos: Vec<i32>,
    /// Its sines, likewise.
    pub layout_sin: Vec<i32>,
    /// Per terrain, its four town types.
    pub terrain_towns: Vec<[i32; 4]>,
    /// Per town type, its native terrain.
    pub native_terrains: Vec<i32>,
    /// The terrain painter's picture sets, per terrain from dirt.
    pub picture_sets: Vec<PictureSetData>,
    /// Rock's pictures: per picture its shape (0 to 28) and two variant bytes.
    pub rock_pictures: Vec<RockPictureData>,
    /// The object settings by class, [`RMG_OBJECT_TYPES`] of them.
    pub object_settings: Vec<ObjectSettingsData>,
    /// The connections' guard tables by monster strength, in the executable's order: the low
    /// threshold, the high threshold, the low factor, the high factor.
    pub guard_tables: [[i32; RMG_GUARD_STRENGTHS]; RMG_GUARD_TABLES],
}

/// Rock's pictures: per picture its shape and two variant bytes.
pub type RockPictureData = (u8, [bool; 2]);

/// The highest shape a terrain picture has (the sets' 58 and rock's 116 ranges).
const PICTURE_SHAPES: u32 = 28;

/// A byte that is 0 or 1 as a flag.
fn flag_byte(byte: u8, what: &'static str) -> Result<bool, FormatError> {
    match byte {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(FormatError::OutOfRange {
            what,
            value: u64::from(byte),
        }),
    }
}

/// A shape word at most [`PICTURE_SHAPES`].
fn shape_word(word: u32) -> Result<u8, FormatError> {
    u8::try_from(word)
        .ok()
        .filter(|&s| u32::from(s) <= PICTURE_SHAPES)
        .ok_or(FormatError::OutOfRange {
            what: "rmg picture's shape",
            value: u64::from(word),
        })
}

/// The picture sets and rock's pictures of `t` (survey §2.7.1): each initializer's pushes, its
/// set the one `terrain_picture_sets` gives for its terrain, each picture's shape and flag bytes.
fn picture_data(
    image: &PeImage<'_>,
    t: &RmgTables,
) -> Result<(Vec<PictureSetData>, Vec<RockPictureData>), FormatError> {
    let bytes = |va: u32, len: usize, what: &'static str| -> Result<&[u8], FormatError> {
        let off = image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })?;
        image
            .data
            .get(off..off + len)
            .ok_or(FormatError::Truncated { what, offset: off })
    };
    let pictures =
        |va: u32, count: usize, what: &'static str| -> Result<Vec<[u8; 8]>, FormatError> {
            let table = bytes(va, 8 * count, what)?;
            Ok(table
                .chunks(8)
                .map(|c| [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])
                .collect())
        };
    let sets = bytes(
        t.picture_sets_va,
        4 * t.picture_set_inits.len(),
        "rmg picture sets",
    )?;
    let mut out = Vec::new();
    for (terrain, &init) in t.picture_set_inits.iter().enumerate() {
        // 68 table, 6A count, 6A share, 6A +5, 6A +4, B9 set.
        let code = bytes(init, 18, "rmg picture set's initializer")?;
        let opcodes = [
            (0, 0x68),
            (5, 0x6A),
            (7, 0x6A),
            (9, 0x6A),
            (11, 0x6A),
            (13, 0xB9),
        ];
        if opcodes.iter().any(|&(at, op)| code[at] != op) {
            return Err(FormatError::BadMagic("rmg picture set's initializer"));
        }
        let set = le::u32_at(code, 14, "rmg picture set's initializer")?;
        if set != le::u32_at(sets, 4 * terrain, "rmg picture sets")? {
            return Err(FormatError::OutOfRange {
                what: "rmg picture set's address",
                value: u64::from(set),
            });
        }
        let share = code[8];
        if share > 100 {
            return Err(FormatError::OutOfRange {
                what: "rmg picture set's share",
                value: u64::from(share),
            });
        }
        let table = le::u32_at(code, 1, "rmg picture set's initializer")?;
        out.push(PictureSetData {
            through_dirt: flag_byte(code[12], "rmg picture set's byte +4")?,
            land: flag_byte(code[10], "rmg picture set's byte +5")?,
            share,
            pictures: pictures(table, usize::from(code[6]), "rmg picture table")?
                .iter()
                .map(|p| {
                    Ok((
                        shape_word(u32::from_le_bytes([p[0], p[1], p[2], p[3]]))?,
                        flag_byte(p[4], "rmg picture's flag")?,
                    ))
                })
                .collect::<Result<_, FormatError>>()?,
        });
    }
    let rock = pictures(t.rock_pictures_va, t.rock_pictures, "rmg rock pictures")?
        .iter()
        .map(|p| {
            Ok((
                shape_word(u32::from_le_bytes([p[0], p[1], p[2], p[3]]))?,
                [
                    flag_byte(p[4], "rmg rock picture's variant")?,
                    flag_byte(p[5], "rmg rock picture's variant")?,
                ],
            ))
        })
        .collect::<Result<_, FormatError>>()?;
    Ok((out, rock))
}

/// `count` little-endian `i32` at `va`.
fn words_at(
    image: &PeImage<'_>,
    va: u32,
    count: usize,
    what: &'static str,
) -> Result<Vec<i32>, FormatError> {
    let base = image.file_offset(va).ok_or(FormatError::OutOfRange {
        what,
        value: u64::from(va),
    })?;
    (0..count)
        .map(|i| le::i32_at(image.data, base + 4 * i, what))
        .collect()
}

/// The object settings by class as `object_settings_init` 0x41B500 fills them (E14 T4b): every
/// class first its own class as +0x8 and the flags clear (0x41B55E to 0x41B57D), then the pairs'
/// values in the table's order (a class given twice keeps its last), then the classes of the
/// four flag tables (the decoration flag's since E14 T7c1); a class or value outside `0..232` is
/// refused (the code would write past the settings).
fn object_settings(
    image: &PeImage<'_>,
    t: &RmgTables,
) -> Result<Vec<ObjectSettingsData>, FormatError> {
    let class = |value: i32, what: &'static str| {
        u8::try_from(value)
            .ok()
            .filter(|&k| i32::from(k) < RMG_OBJECT_TYPES)
            .ok_or(FormatError::OutOfRange {
                what,
                value: u64::from(value.unsigned_abs()),
            })
    };
    let mut out: Vec<ObjectSettingsData> = (0..u8::MAX)
        .filter(|&k| i32::from(k) < RMG_OBJECT_TYPES)
        .map(|class_group| ObjectSettingsData {
            not_entered: false,
            from_above: false,
            removable: false,
            decoration: false,
            class_group,
        })
        .collect();
    let pairs = words_at(
        image,
        t.class_groups_va,
        2 * t.class_groups,
        "rmg class groups",
    )?;
    for pair in pairs.chunks(2) {
        let k = class(pair[0], "rmg class group's class")?;
        out[usize::from(k)].class_group = class(pair[1], "rmg class group")?;
    }
    for (field, va, count) in [
        (0, t.not_entered_va, t.not_entered),
        (1, t.from_above_va, t.from_above),
        (2, t.removable_va, t.removable),
        (3, t.decoration_va, t.decoration),
    ] {
        for value in words_at(image, va, count, "rmg object settings' classes")? {
            let s = &mut out[usize::from(class(value, "rmg object settings' class")?)];
            match field {
                0 => s.not_entered = true,
                1 => s.from_above = true,
                2 => s.removable = true,
                _ => s.decoration = true,
            }
        }
    }
    Ok(out)
}

/// A double as ten-thousandths when it is the one nearest a decimal of at most four places (its
/// shortest decimal form, which reads back to it, has at most four).
fn ten_thousandths(value: f64) -> Option<i32> {
    let text = format!("{value}");
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if fraction.len() > 4
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let mut scaled: i64 = format!("{whole}{fraction:0<4}").parse().ok()?;
    if negative {
        scaled = -scaled;
    }
    i32::try_from(scaled).ok()
}

/// The number of object types the generator's limit arrays hold (232).
pub const RMG_OBJECT_TYPES: i32 = 232;

/// Reads the map generator's limit pairs of a known build.
///
/// # Errors
/// Unknown build, an unmapped table, an object type outside `0..232`.
pub fn rmg_data(data: &[u8]) -> Result<RmgData, FormatError> {
    let (build, image) = identify(data)?;
    rmg_data_at(&image, &build.rmg)
}

/// Reads the tables described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`rmg_data`], without the build check.
pub fn rmg_data_at(image: &PeImage<'_>, t: &RmgTables) -> Result<RmgData, FormatError> {
    let pairs = |va: u32, count: usize| -> Result<Vec<(u8, i32)>, FormatError> {
        let base = image.file_offset(va).ok_or(FormatError::OutOfRange {
            what: "rmg limit table address",
            value: u64::from(va),
        })?;
        (0..count)
            .map(|i| {
                let at = base + 8 * i;
                let object_type = le::i32_at(image.data, at, "rmg limit table")?;
                let limit = le::i32_at(image.data, at + 4, "rmg limit table")?;
                let object_type = u8::try_from(object_type)
                    .ok()
                    .filter(|&k| i32::from(k) < RMG_OBJECT_TYPES)
                    .ok_or(FormatError::OutOfRange {
                        what: "rmg limit's object type",
                        value: u64::from(object_type.unsigned_abs()),
                    })?;
                Ok((object_type, limit))
            })
            .collect()
    };
    let words = |va: u32, count: usize, what: &'static str| -> Result<Vec<i32>, FormatError> {
        let base = image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })?;
        (0..count)
            .map(|i| le::i32_at(image.data, base + 4 * i, what))
            .collect()
    };
    let decimals = |va: u32| -> Result<Vec<i32>, FormatError> {
        let halves = words(va, 2 * t.layout_points, "rmg layout table")?;
        halves
            .chunks(2)
            .map(|half| {
                let bits =
                    u64::from(half[0].cast_unsigned()) | (u64::from(half[1].cast_unsigned()) << 32);
                ten_thousandths(f64::from_bits(bits)).ok_or(FormatError::OutOfRange {
                    what: "rmg layout value (not four decimals)",
                    value: bits,
                })
            })
            .collect()
    };
    let in_range =
        |values: Vec<i32>, range: core::ops::RangeInclusive<i32>, what: &'static str| match values
            .iter()
            .find(|v| !range.contains(v))
        {
            Some(&bad) => Err(FormatError::OutOfRange {
                what,
                value: u64::from(bad.unsigned_abs()),
            }),
            None => Ok(values),
        };
    let towns = in_range(
        words(t.terrain_towns_va, 4 * t.terrains, "rmg terrain towns")?,
        -1..=8,
        "rmg terrain's town type",
    )?;
    let (picture_sets, rock_pictures) = picture_data(image, t)?;
    let guards = words(
        t.guard_tables_va,
        RMG_GUARD_TABLES * RMG_GUARD_STRENGTHS,
        "rmg guard tables",
    )?;
    let mut guard_tables = [[0; RMG_GUARD_STRENGTHS]; RMG_GUARD_TABLES];
    for (table, values) in guard_tables
        .iter_mut()
        .zip(guards.chunks(RMG_GUARD_STRENGTHS))
    {
        table.copy_from_slice(values);
    }
    Ok(RmgData {
        map_limits: pairs(t.map_limits_va, t.map_limits)?,
        zone_limits: pairs(t.zone_limits_va, t.zone_limits)?,
        layout_cos: decimals(t.layout_cos_va)?,
        layout_sin: decimals(t.layout_sin_va)?,
        terrain_towns: towns
            .chunks(4)
            .map(|row| [row[0], row[1], row[2], row[3]])
            .collect(),
        native_terrains: in_range(
            words(t.native_terrains_va, t.town_types, "rmg native terrains")?,
            0..=8,
            "rmg town's native terrain",
        )?,
        picture_sets,
        rock_pictures,
        object_settings: object_settings(image, t)?,
        guard_tables,
    })
}

/// Where a build keeps the texts the map generator's writer puts into a map's name and description
/// (`rmg_write_header` 0x549CB0; survey `docs/rules/surveys/E14-generator.md` §2.5; E14 T7c1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RmgTextTables {
    /// Virtual address of the map's name.
    pub name_va: u32,
    /// Virtual address of the description's `c_sprintf` format (its `%s` and `%i`).
    pub description_va: u32,
    /// Virtual addresses of the suffixes the format's version appends: RoE's, AB's, SoD's.
    pub versions_va: [u32; 3],
    /// Virtual address of the text before a colour's name (`string_comma_space`).
    pub separator_va: u32,
    /// Virtual address of the text after a human colour's name.
    pub human_va: u32,
    /// Virtual address of the text between a colour's name and its town choice's.
    pub town_choice_va: u32,
    /// Virtual address of the colours' names, a pointer each (`rmg_colour_names`).
    pub colours_va: u32,
    /// Number of colours.
    pub colours: usize,
    /// Virtual address of the town types' names, a pointer each (`rmg_town_names`).
    pub towns_va: u32,
    /// Number of town types.
    pub towns: usize,
    /// Virtual address of the water settings' names, a pointer each (`rmg_water_names`).
    pub waters_va: u32,
    /// Number of water settings.
    pub waters: usize,
}

/// The map generator's writer's texts (E14 T7c1), as [`RmgTextTables`] locates them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RmgTextData {
    /// The map's name.
    pub name: String,
    /// The description's format.
    pub description: String,
    /// The version suffixes, RoE's, AB's, SoD's.
    pub versions: [String; 3],
    /// Before a colour's name.
    pub separator: String,
    /// After a human colour's name.
    pub human: String,
    /// Between a colour's name and its town choice's.
    pub town_choice: String,
    /// The colours' names, red first.
    pub colours: Vec<String>,
    /// The town types' names, Castle's first.
    pub towns: Vec<String>,
    /// The water settings' names: none, normal, islands.
    pub waters: Vec<String>,
}

/// Reads the map generator's writer's texts of a known build (E14 T7c1).
///
/// # Errors
/// [`FormatError`] if the build is unknown or a text is not a printable string.
pub fn rmg_texts(data: &[u8]) -> Result<RmgTextData, FormatError> {
    let (build, image) = identify(data)?;
    rmg_texts_at(&image, &build.rmg_texts)
}

/// Reads the texts described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`rmg_texts`], without the build check; a pointer table not mapped.
pub fn rmg_texts_at(image: &PeImage<'_>, t: &RmgTextTables) -> Result<RmgTextData, FormatError> {
    let names = |va: u32, count: usize| -> Result<Vec<String>, FormatError> {
        words_at(image, va, count, "rmg text table")?
            .into_iter()
            .map(|p| image.c_string(p.cast_unsigned()))
            .collect()
    };
    let [roe, ab, sod] = t.versions_va;
    Ok(RmgTextData {
        name: image.c_string(t.name_va)?,
        description: image.c_string(t.description_va)?,
        versions: [
            image.c_string(roe)?,
            image.c_string(ab)?,
            image.c_string(sod)?,
        ],
        separator: image.c_string(t.separator_va)?,
        human: image.c_string(t.human_va)?,
        town_choice: image.c_string(t.town_choice_va)?,
        colours: names(t.colours_va, t.colours)?,
        towns: names(t.towns_va, t.towns)?,
        waters: names(t.waters_va, t.waters)?,
    })
}

/// A one-byte immediate operand of an instruction: the instruction's address and its bytes before
/// the operand, which the reader checks (a moved or different instruction is rejected).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Immediate {
    /// Virtual address of the instruction.
    pub va: u32,
    /// Its bytes before the operand (opcode and operand bytes).
    pub opcode: &'static [u8],
}

/// Where a build keeps the siege's tables and constants (`docs/formats/installation.md` §7.27,
/// §7.28).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiegeTables {
    /// Virtual address of the wall hexes, one byte per row.
    pub walls_va: u32,
    /// Virtual address of the moat hexes, one byte per row.
    pub moat_va: u32,
    /// Virtual address of the Fortress's second moat row, one byte per row.
    pub second_moat_va: u32,
    /// Rows of the battlefield (entries of the three tables).
    pub rows: usize,
    /// Virtual address of the moat's damage by town type (`i32` each).
    pub moat_damage_va: u32,
    /// Number of town types.
    pub towns: usize,
    /// The gate's hex (`cmp eax, 96` in the passage test, 0x469A10).
    pub gate: Immediate,
    /// The moat's defense penalty (`sub ebx, 3` in the defense, 0x442590).
    pub moat_defense_penalty: Immediate,
    /// The mines' power without a hero before SoD (`push 3`, 0x466290).
    pub mine_power: Immediate,
    /// The town type with the second moat row (`cmp al, 7`, 0x4639F0).
    pub second_moat_town: Immediate,
    /// The town type whose land mines take the moat's place (`cmp byte [eax + 4], 2`, 0x466290).
    pub mines_town: Immediate,
    /// The mines' spell (`push 11`, 0x466290).
    pub mines_spell: Immediate,
    /// The Teleport mastery from which a move may cross the moat in a siege (`cmp ecx, 2`,
    /// 0x5A3700; E04c T8).
    pub teleport_moat: Immediate,
    /// The Teleport mastery from which a move may pass the walls in a siege (`cmp ecx, 3`,
    /// 0x5A3700; E04c T8).
    pub teleport_walls: Immediate,
}

/// Where a build keeps the wall shots' tables (`docs/formats/installation.md` §7.29).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallShotTables {
    /// Virtual address of the targets: records of [`WALL_TARGET_SIZE`] bytes (aim hex `i16`, index
    /// into the wall hexes or −1 `i16`, screen x and y `i16`, wall part `i32`).
    pub targets_va: u32,
    /// Number of targets.
    pub targets: usize,
    /// Virtual address of the shot's jump table by target (`u32` each, one per target): each case
    /// reads the hit chance of the target's kind from the Ballistics record (`movsx ebx, byte
    /// [ecx + k]`, 0x445EFF).
    pub kind_cases_va: u32,
    /// Virtual address of the walls a missed shot may land on (`i32` each).
    pub missed_va: u32,
    /// Virtual address of the walls the automatic Catapult aims at (`i32` each).
    pub auto_walls_va: u32,
    /// Virtual address of the automatic Catapult's other targets, in order (`i32` each).
    pub auto_others_va: u32,
    /// Entries of each of the three lists.
    pub list: usize,
    /// The Catapult's position (`push 119`, 0x463600).
    pub catapult: Immediate,
    /// Virtual address of the part damage's jump table by target (`u32` each, one per target,
    /// 0x465990, E04c T7): a turret's case reads the stack index of its turret record (`mov edx,
    /// [ecx + o]`, `8B 91` and the 32-bit offset `o`).
    pub part_cases_va: u32,
    /// The offset of the first turret record's stack index in the battle (+0x13D98) and the
    /// records' size (0x24).
    pub turret_records: (u32, u32),
    /// Each turret record's position (`push 254`, `push 251`, `push 255` with 32-bit operands,
    /// 0x463600), by record.
    pub turret_positions: [Immediate; 3],
    /// The keep's least creature count (`mov dword [ebp + 0xC], 4` with a 32-bit operand,
    /// 0x5BF4F0).
    pub turret_count: Immediate,
}

/// Where a build keeps its battlefield obstacle tables (`docs/formats/installation.md` §7.26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObstacleTables {
    /// Virtual address of the usual obstacle types (0x14 bytes each).
    pub types_va: u32,
    /// Number of usual obstacle types.
    pub type_count: usize,
    /// Virtual address of the absolute obstacles (0x44 bytes each).
    pub absolute_va: u32,
    /// Number of absolute obstacles.
    pub absolute_count: usize,
    /// Virtual address of the hexes blocked when both heroes are in boats (`i32` each).
    pub boats_va: u32,
    /// Number of those hexes.
    pub boats_count: usize,
}

/// Where a build keeps its hero-related static tables (`docs/formats/installation.md` §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroTables {
    /// Virtual address of the hero table (§7.1).
    pub hero_va: u32,
    /// Number of hero records.
    pub hero_count: usize,
    /// Virtual address of the specialty table (§7.2), one record per hero.
    pub specialty_va: u32,
    /// Virtual address of the spell table (§7.6).
    pub spell_va: u32,
    /// Number of spell records.
    pub spell_count: usize,
    /// The secondary-skill value tables (§7.4).
    pub skill_values: &'static [SkillValueTable],
    /// Virtual address of the `f32` per-level growth of skill specialties (§7.4).
    pub specialty_growth_va: u32,
    /// Virtual address of the artifact primary-skill table (§7.3): four signed bytes per
    /// artifact (E04a T3b).
    pub artifact_primary_va: u32,
    /// Number of artifacts in that table.
    pub artifact_count: usize,
}

/// One secondary skill's four values (levels 0–3) in the executable (§7.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillValueTable {
    /// Secondary skill id (`SSTRAITS.TXT` row).
    pub skill: u8,
    /// Virtual address of the four values.
    pub va: u32,
    /// The values are `f32` (else `i32`).
    pub float: bool,
}

/// Skill value tables of the Complete 4.0 build whose getters were identified (§7.4).
const COMPLETE_SKILL_VALUES: &[SkillValueTable] = &[
    SkillValueTable {
        skill: 9,
        va: 0x0063_E998,
        float: false,
    }, // Luck
    SkillValueTable {
        skill: 6,
        va: 0x0063_E9A8,
        float: false,
    }, // Leadership
    SkillValueTable {
        skill: 12,
        va: 0x0063_E9B8,
        float: true,
    }, // Necromancy
    SkillValueTable {
        skill: 8,
        va: 0x0063_E9C8,
        float: false,
    }, // Mysticism
    SkillValueTable {
        skill: 3,
        va: 0x0063_E9D8,
        float: false,
    }, // Scouting
    SkillValueTable {
        skill: 1,
        va: 0x0063_E9E8,
        float: true,
    }, // Archery
    SkillValueTable {
        skill: 22,
        va: 0x0063_E9F8,
        float: true,
    }, // Offense
    SkillValueTable {
        skill: 23,
        va: 0x0063_EA08,
        float: true,
    }, // Armorer
    SkillValueTable {
        skill: 13,
        va: 0x0063_EA18,
        float: false,
    }, // Estates
    SkillValueTable {
        skill: 11,
        va: 0x0063_EA28,
        float: true,
    }, // Eagle Eye
    SkillValueTable {
        skill: 4,
        va: 0x0063_EA38,
        float: true,
    }, // Diplomacy
    SkillValueTable {
        skill: 26,
        va: 0x0063_EA48,
        float: true,
    }, // Resistance
    SkillValueTable {
        skill: 21,
        va: 0x0063_EA58,
        float: true,
    }, // Learning
    SkillValueTable {
        skill: 25,
        va: 0x0063_EA78,
        float: true,
    }, // Sorcery
    SkillValueTable {
        skill: 24,
        va: 0x0063_EA88,
        float: true,
    }, // Intelligence
    SkillValueTable {
        skill: 27,
        va: 0x0063_EA98,
        float: true,
    }, // First Aid
];

/// Builds known to this reader.
pub const KNOWN_BUILDS: &[KnownBuild] = &[KnownBuild {
    name: "Complete 4.0 (GOG, English), SHA-256 aac39e8c…3d7d",
    timestamp: 0x39B8_3835, // 2000-09-08 00:52:05 UTC
    file_len: 2_732_032,
    creature_table_va: 0x0067_03B8,
    creature_count: 150,
    heroes: HeroTables {
        hero_va: 0x0067_9DD0,
        hero_count: 156,
        specialty_va: 0x0067_8420,
        spell_va: 0x0068_5450,
        spell_count: 81,
        skill_values: COMPLETE_SKILL_VALUES,
        specialty_growth_va: 0x0063_EAE4,
        artifact_primary_va: 0x0063_E758,
        artifact_count: 144,
    },
    obstacles: ObstacleTables {
        types_va: 0x0063_C7C8,
        type_count: 91,
        absolute_va: 0x0063_BEC0,
        absolute_count: 34,
        boats_va: 0x0063_D368,
        boats_count: 32,
    },
    siege: SiegeTables {
        walls_va: 0x0063_BD00,
        moat_va: 0x0063_BCE8,
        second_moat_va: 0x0063_BCF4,
        rows: 11,
        moat_damage_va: 0x0063_BD18,
        towns: 9,
        gate: Immediate {
            va: 0x0046_9A20,
            opcode: &[0x83, 0xF8],
        },
        moat_defense_penalty: Immediate {
            va: 0x0044_2646,
            opcode: &[0x83, 0xEB],
        },
        mine_power: Immediate {
            va: 0x0046_6460,
            opcode: &[0x6A],
        },
        second_moat_town: Immediate {
            va: 0x0046_3BAE,
            opcode: &[0x3C],
        },
        mines_town: Immediate {
            va: 0x0046_63C4,
            opcode: &[0x80, 0x78, 0x04],
        },
        mines_spell: Immediate {
            va: 0x0046_6462,
            opcode: &[0x6A],
        },
        teleport_moat: Immediate {
            va: 0x005A_3793,
            opcode: &[0x83, 0xF9],
        },
        teleport_walls: Immediate {
            va: 0x005A_37A5,
            opcode: &[0x83, 0xF9],
        },
    },
    wall_shots: WallShotTables {
        targets_va: 0x0063_BE60,
        targets: 8,
        kind_cases_va: 0x0044_5FAC,
        missed_va: 0x0063_B840,
        auto_walls_va: 0x0063_D54C,
        auto_others_va: 0x0067_0198,
        list: 4,
        catapult: Immediate {
            va: 0x0046_377C,
            opcode: &[0x6A],
        },
        part_cases_va: 0x0046_5AB0,
        turret_records: (0x0001_3D98, 0x24),
        turret_positions: [
            Immediate {
                va: 0x0046_3905,
                opcode: &[0x68],
            },
            Immediate {
                va: 0x0046_398E,
                opcode: &[0x68],
            },
            Immediate {
                va: 0x0046_3948,
                opcode: &[0x68],
            },
        ],
        turret_count: Immediate {
            va: 0x005B_F511,
            opcode: &[0xC7, 0x45, 0x0C],
        },
    },
    towns: TownTables {
        building_lists: &[
            0x0063_EC80,
            0x0063_EE24,
            0x0063_EFE4,
            0x0063_F1A0,
            0x0063_F364,
            0x0063_F51C,
            0x0063_F6D0,
            0x0063_F870,
            0x0063_FA14,
        ],
        common_supersedes: 0x0063_FBC4,
        supersede_lists: &[
            0x0063_FCA0,
            0x0063_FCCC,
            0x0063_FD14,
            0x0063_FD34,
            0x0063_FD70,
            0x0063_FD90,
            0x0063_FDB0,
            0x0063_FDD0,
            0x0063_FDF0,
        ],
        map_building_ids: 0x0068_88C0,
        creatures: 0x0067_47B4,
        hordes: 0x0068_87A0,
        horde_buildings: 0x0064_2E20,
        silo: 0x0068_8EB4,
        garrison: [0x0068_8E84, 0x0068_8E94, 0x0068_8EA4],
        dwelling_2_chance: Immediate {
            va: 0x005C_0C60,
            opcode: &[0x83, 0xF8],
        },
        blacksmith_machines: 0x0064_2E90,
        transformer_targets: 0x0064_12FC,
        puzzle_codes: 0x0068_1880,
        puzzle_order: 0x0068_1F64,
        puzzle_positions: 0x0068_18A4,
    },
    bank_hexes_va: 0x0063_D0E0,
    rmg: RmgTables {
        map_limits_va: 0x0064_0718,
        map_limits: 30,
        zone_limits_va: 0x0064_0808,
        zone_limits: 24,
        layout_cos_va: 0x0068_2500,
        layout_sin_va: 0x0068_2600,
        layout_points: 32,
        terrain_towns_va: 0x0068_2450,
        terrains: 9,
        native_terrains_va: 0x0064_08C8,
        town_types: 9,
        picture_sets_va: 0x0064_2BD8,
        picture_set_inits: &[
            0x005B_3B60,
            0x005B_3BA0,
            0x005B_3BE0,
            0x005B_3C20,
            0x005B_3C60,
            0x005B_3CA0,
            0x005B_3CE0,
            0x005B_3D20,
            0x005B_3D60,
        ],
        rock_pictures_va: 0x0064_24A8,
        rock_pictures: 48,
        class_groups_va: 0x0063_A6E4,
        class_groups: 46,
        not_entered_va: 0x0063_AA58,
        not_entered: 42,
        from_above_va: 0x0063_AB00,
        from_above: 42,
        removable_va: 0x0063_A9D0,
        removable: 34,
        decoration_va: 0x0063_A854,
        decoration: 95,
        guard_tables_va: 0x0068_23F0,
    },
    rmg_texts: RmgTextTables {
        name_va: 0x0068_2900,
        description_va: 0x0068_286C,
        versions_va: [0x0068_282C, 0x0068_283C, 0x0068_2854],
        separator_va: 0x0066_032C,
        human_va: 0x0068_2820,
        town_choice_va: 0x0068_280C,
        colours_va: 0x0068_270C,
        colours: 8,
        towns_va: 0x0068_272C,
        towns: 9,
        waters_va: 0x0068_2700,
        waters: 3,
    },
    rmg_generators: RmgGeneratorTables {
        create_va: 0x0053_8B10,
        create_len: 0x2241,
        operator_new_va: 0x0061_6ED2,
        appends: &[0x0042_2F50, 0x0054_D120, 0x004E_6500],
        others: &[0x0054_CDF0, 0x0054_CFD0],
        constructors: &[
            0x0053_4160,
            0x0053_4250,
            0x0053_49D0,
            0x0053_4EA0,
            0x0053_4A60,
        ],
        kinds: &[
            (0x0064_0B64, RmgGeneratorKind::Plain),
            (0x0064_0B70, RmgGeneratorKind::RandomArtifact),
            (0x0064_0B7C, RmgGeneratorKind::Creature),
            (0x0064_0B88, RmgGeneratorKind::Experience),
            (0x0064_0B94, RmgGeneratorKind::Gold),
            (0x0064_0BA0, RmgGeneratorKind::Spells),
            (0x0064_0BB8, RmgGeneratorKind::Dwelling),
            (0x0064_0BC4, RmgGeneratorKind::Resource),
            (0x0064_0BD0, RmgGeneratorKind::Prison),
            (0x0064_0BDC, RmgGeneratorKind::Scholar),
            (0x0064_0BE8, RmgGeneratorKind::Shrine),
            (0x0064_0BF4, RmgGeneratorKind::WitchHut),
            (0x0064_0C00, RmgGeneratorKind::SeerCreature),
            (0x0064_0C0C, RmgGeneratorKind::SeerExperience),
            (0x0064_0C18, RmgGeneratorKind::SeerGold),
            (0x0064_0C24, RmgGeneratorKind::Scroll),
            (0x0064_0C30, RmgGeneratorKind::Tent),
        ],
        budget_va: 0x0068_24E0,
        rounding: [
            CodeValue {
                va: 0x0053_42A1,
                opcode: &[0x83, 0xF8],
                wide: false,
            },
            CodeValue {
                va: 0x0053_42CB,
                opcode: &[0x83, 0xF8],
                wide: false,
            },
            CodeValue {
                va: 0x0053_42EF,
                opcode: &[0x83, 0xF8],
                wide: false,
            },
        ],
        seer_offset: CodeValue {
            va: 0x0053_4B70,
            opcode: &[0x8D, 0x8C, 0x36],
            wide: true,
        },
        reward_creatures: [
            [
                CodeValue {
                    va: 0x0053_8BBC,
                    opcode: &[0x83, 0xE3],
                    wide: false,
                },
                CodeValue {
                    va: 0x0053_8BBF,
                    opcode: &[0x83, 0xC3],
                    wide: false,
                },
            ],
            [
                CodeValue {
                    va: 0x0053_A4CE,
                    opcode: &[0x83, 0xE0],
                    wide: false,
                },
                CodeValue {
                    va: 0x0053_A4D1,
                    opcode: &[0x83, 0xC0],
                    wide: false,
                },
            ],
        ],
        dwelling_subtypes: [
            CodeValue {
                va: 0x0053_9786,
                opcode: &[0xBF],
                wide: true,
            },
            CodeValue {
                va: 0x0053_9790,
                opcode: &[0xBF],
                wide: true,
            },
        ],
        prison_heroes: [
            [
                CodeValue {
                    va: 0x0054_B112,
                    opcode: &[0x83, 0xE0],
                    wide: false,
                },
                CodeValue {
                    va: 0x0054_B115,
                    opcode: &[0x05],
                    wide: true,
                },
            ],
            [
                CodeValue {
                    va: 0x0054_B14A,
                    opcode: &[0x83, 0xE0],
                    wide: false,
                },
                CodeValue {
                    va: 0x0054_B14D,
                    opcode: &[0x05],
                    wide: true,
                },
            ],
        ],
        dwelling_creatures_va: 0x0063_D570,
        dwelling_creatures: 80,
    },
}];

/// Size of one usual obstacle type record (§7.26).
pub const OBSTACLE_TYPE_SIZE: usize = 0x14;
/// Size of one absolute obstacle record (§7.26).
pub const ABSOLUTE_OBSTACLE_SIZE: usize = 0x44;
/// Most hexes a usual obstacle type blocks (its offsets field holds eight).
const MAX_TYPE_HEXES: usize = 8;
/// Most hexes an absolute obstacle record holds (+0xC to its name pointer at +0x40).
const MAX_ABSOLUTE_HEXES: usize = 26;

/// One usual obstacle type (§7.26): where it may appear and the hexes it blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObstacleTypeRecord {
    /// Terrain bits (bit `t` for terrain `t` of `TERRNAME.txt`; bit 8 water, the ship's deck).
    pub terrains: u16,
    /// Special field bits (bit 0 the shore, 1–9 the magic fields, §7.26).
    pub fields: u16,
    /// Rows it needs above its anchor.
    pub height: u8,
    /// Columns it needs from its anchor.
    pub width: u8,
    /// The blocked hexes as offsets from the anchor on the 17-column field (the original's
    /// numbering: −17 is the hex above in the same column parity).
    pub blocked: Vec<i8>,
}

/// One absolute obstacle (§7.26): where it may appear and its fixed hexes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteObstacleRecord {
    /// Terrain bits, as [`ObstacleTypeRecord::terrains`].
    pub terrains: u16,
    /// Special field bits, as [`ObstacleTypeRecord::fields`].
    pub fields: u16,
    /// The hexes it blocks, by hex number.
    pub blocked: Vec<u16>,
}

/// The battlefield's obstacle tables of a build (§7.26).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObstacleData {
    /// The usual obstacle types, by type number.
    pub types: Vec<ObstacleTypeRecord>,
    /// The absolute obstacles, by record number.
    pub absolute: Vec<AbsoluteObstacleRecord>,
    /// The hexes blocked when both heroes are in boats.
    pub boats: Vec<u16>,
}

/// Reads the obstacle tables of a known build.
///
/// # Errors
/// Unknown build, unmapped tables, or values outside the ranges the tables use.
pub fn obstacle_data(data: &[u8]) -> Result<ObstacleData, FormatError> {
    let (build, image) = identify(data)?;
    obstacle_data_at(&image, &build.obstacles)
}

/// Reads the tables described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`obstacle_data`], without the build check.
pub fn obstacle_data_at(
    image: &PeImage<'_>,
    t: &ObstacleTables,
) -> Result<ObstacleData, FormatError> {
    let at = |va: u32, what: &'static str| {
        image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })
    };
    let byte = |off: usize, what: &'static str| {
        image
            .data
            .get(off)
            .copied()
            .ok_or(FormatError::Truncated { what, offset: off })
    };
    let base = at(t.types_va, "obstacle type table address")?;
    let mut types = Vec::with_capacity(t.type_count.min(1024));
    for i in 0..t.type_count {
        let r = base + i * OBSTACLE_TYPE_SIZE;
        let count = usize::from(byte(r + 6, "obstacle type")?);
        if count == 0 || count > MAX_TYPE_HEXES {
            return Err(FormatError::OutOfRange {
                what: "obstacle type hex count",
                value: count as u64,
            });
        }
        let blocked = (0..count)
            .map(|k| byte(r + 8 + k, "obstacle type").map(|b| i8::from_le_bytes([b])))
            .collect::<Result<_, _>>()?;
        types.push(ObstacleTypeRecord {
            terrains: le::u16_at(image.data, r, "obstacle type")?,
            fields: le::u16_at(image.data, r + 2, "obstacle type")?,
            height: byte(r + 4, "obstacle type")?,
            width: byte(r + 5, "obstacle type")?,
            blocked,
        });
    }
    let base = at(t.absolute_va, "absolute obstacle table address")?;
    let mut absolute = Vec::with_capacity(t.absolute_count.min(1024));
    for i in 0..t.absolute_count {
        let r = base + i * ABSOLUTE_OBSTACLE_SIZE;
        // The hexes end at 0xFFFF or where the record's name pointer begins (+0x40).
        let mut blocked = Vec::new();
        for k in 0..MAX_ABSOLUTE_HEXES {
            let hex = le::u16_at(image.data, r + 0xC + 2 * k, "absolute obstacle")?;
            if hex == u16::MAX {
                break;
            }
            blocked.push(hex);
        }
        absolute.push(AbsoluteObstacleRecord {
            terrains: le::u16_at(image.data, r, "absolute obstacle")?,
            fields: le::u16_at(image.data, r + 2, "absolute obstacle")?,
            blocked,
        });
    }
    let base = at(t.boats_va, "boats hex table address")?;
    let boats = (0..t.boats_count)
        .map(|i| {
            let hex = le::i32_at(image.data, base + 4 * i, "boats hex table")?;
            u16::try_from(hex).map_err(|_| FormatError::OutOfRange {
                what: "boats hex",
                value: u64::from(hex.unsigned_abs()),
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(ObstacleData {
        types,
        absolute,
        boats,
    })
}

/// The stacks a side places in a creature bank's battle, one hex each (`bank_battle_hexes`).
pub const BANK_STACKS: usize = 7;

/// Reads a creature bank's battle hexes of a known build (§7.62; E08 T124a): per side, the
/// attacker first, the hex of the stack whose ordinal among the side's filled slots is the index
/// (`bank_battle_hexes` 0x63D0E0, read by the battle's setup at 0x4636B7 when the battle's bank
/// flag is set).
///
/// # Errors
/// Unknown build, an unmapped table, a hex outside `0..=255`.
pub fn bank_hexes(data: &[u8]) -> Result<[[u8; BANK_STACKS]; 2], FormatError> {
    let (build, image) = identify(data)?;
    bank_hexes_at(&image, build.bank_hexes_va)
}

/// Reads the bank hex table at `va` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`bank_hexes`], without the build check.
pub fn bank_hexes_at(image: &PeImage<'_>, va: u32) -> Result<[[u8; BANK_STACKS]; 2], FormatError> {
    let base = image.file_offset(va).ok_or(FormatError::OutOfRange {
        what: "bank hex table address",
        value: u64::from(va),
    })?;
    let mut out = [[0; BANK_STACKS]; 2];
    for (i, hex) in out.iter_mut().flatten().enumerate() {
        let value = le::i32_at(image.data, base + 4 * i, "bank hex table")?;
        *hex = u8::try_from(value).map_err(|_| FormatError::OutOfRange {
            what: "bank hex",
            value: u64::from(value.unsigned_abs()),
        })?;
    }
    Ok(out)
}

/// The siege's tables and constants of a build (§7.27, §7.28).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiegeData {
    /// The wall hexes, row by row.
    pub walls: Vec<u8>,
    /// The moat hexes, row by row.
    pub moat: Vec<u8>,
    /// The second moat row's hexes, row by row.
    pub second_moat: Vec<u8>,
    /// The moat's damage by town type.
    pub moat_damage: Vec<u32>,
    /// The gate's hex.
    pub gate: u8,
    /// The moat's defense penalty.
    pub moat_defense_penalty: u8,
    /// The mines' power without a hero before SoD.
    pub mine_power: u8,
    /// The town type with the second moat row.
    pub second_moat_town: u8,
    /// The town type whose land mines take the moat's place.
    pub mines_town: u8,
    /// The mines' spell id.
    pub mines_spell: u8,
    /// The Teleport mastery from which a move may cross the moat in a siege.
    pub teleport_moat: u8,
    /// The Teleport mastery from which a move may pass the walls in a siege.
    pub teleport_walls: u8,
}

/// Reads the siege's tables and constants of a known build.
///
/// # Errors
/// Unknown build, unmapped tables, an instruction that is not the expected one, a negative or
/// too large damage.
pub fn siege_data(data: &[u8]) -> Result<SiegeData, FormatError> {
    let (build, image) = identify(data)?;
    siege_data_at(&image, &build.siege)
}

/// Reads the tables described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`siege_data`], without the build check.
pub fn siege_data_at(image: &PeImage<'_>, t: &SiegeTables) -> Result<SiegeData, FormatError> {
    let at = |va: u32, what: &'static str| {
        image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })
    };
    let bytes = |va: u32, len: usize, what: &'static str| {
        let off = at(va, what)?;
        image
            .data
            .get(off..off + len)
            .ok_or(FormatError::Truncated { what, offset: off })
    };
    let imm = |i: Immediate, what: &'static str| {
        let code = bytes(i.va, i.opcode.len() + 1, what)?;
        if code[..i.opcode.len()] != *i.opcode {
            return Err(FormatError::BadMagic(what));
        }
        Ok(code[i.opcode.len()])
    };
    let base = at(t.moat_damage_va, "moat damage table")?;
    let moat_damage = (0..t.towns)
        .map(|i| {
            let d = le::i32_at(image.data, base + 4 * i, "moat damage table")?;
            u32::try_from(d)
                .ok()
                .filter(|&d| d <= 10_000)
                .ok_or(FormatError::OutOfRange {
                    what: "moat damage",
                    value: u64::from(d.unsigned_abs()),
                })
        })
        .collect::<Result<_, _>>()?;
    Ok(SiegeData {
        walls: bytes(t.walls_va, t.rows, "siege wall hexes")?.to_vec(),
        moat: bytes(t.moat_va, t.rows, "moat hexes")?.to_vec(),
        second_moat: bytes(t.second_moat_va, t.rows, "second moat hexes")?.to_vec(),
        moat_damage,
        gate: imm(t.gate, "the gate's hex instruction")?,
        moat_defense_penalty: imm(t.moat_defense_penalty, "the moat's defense instruction")?,
        mine_power: imm(t.mine_power, "the mines' power instruction")?,
        second_moat_town: imm(t.second_moat_town, "the second moat's town instruction")?,
        mines_town: imm(t.mines_town, "the mines' town instruction")?,
        mines_spell: imm(t.mines_spell, "the mines' spell instruction")?,
        teleport_moat: imm(t.teleport_moat, "Teleport's moat instruction")?,
        teleport_walls: imm(t.teleport_walls, "Teleport's walls instruction")?,
    })
}

/// Size of one wall-shot target record (§7.29).
pub const WALL_TARGET_SIZE: usize = 12;

/// One wall-shot target of a build (§7.29).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallTarget {
    /// The hex a player aims at (off the field for the towers and the keep).
    pub aim: u8,
    /// The index of the wall hex its destruction opens, if any.
    pub wall: Option<u8>,
    /// Its wall part (`WALLS.TXT`'s row).
    pub part: u8,
    /// The column of its hit chance in a Ballistics record: 0 keep, 1 tower, 2 gate, 3 wall.
    pub kind: u8,
    /// The position of the turret whose stack its destruction kills (E04c T7), if any.
    pub turret: Option<u8>,
}

/// The wall shots' tables and constants of a build (§7.29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallShotData {
    /// The targets, by index.
    pub targets: Vec<WallTarget>,
    /// The walls a missed shot may land on, in order (target indices).
    pub missed: Vec<u8>,
    /// The walls the automatic Catapult aims at (target indices).
    pub auto_walls: Vec<u8>,
    /// The automatic Catapult's other targets, in order (target indices).
    pub auto_others: Vec<u8>,
    /// The Catapult's position.
    pub catapult: u8,
    /// The keep's least creature count (E04c T7).
    pub turret_count: u8,
}

/// Reads the wall shots' tables and constants of a known build.
///
/// # Errors
/// Unknown build, unmapped tables, an instruction or a jump case that is not the expected one, a
/// target index or wall part out of range.
pub fn wall_shot_data(data: &[u8]) -> Result<WallShotData, FormatError> {
    let (build, image) = identify(data)?;
    wall_shot_data_at(&image, &build.wall_shots)
}

/// Reads the tables described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`wall_shot_data`], without the build check.
pub fn wall_shot_data_at(
    image: &PeImage<'_>,
    t: &WallShotTables,
) -> Result<WallShotData, FormatError> {
    let at = |va: u32, what: &'static str| {
        image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })
    };
    let byte = |value: i64, limit: i64, what: &'static str| {
        u8::try_from(value)
            .ok()
            .filter(|&v| i64::from(v) < limit)
            .ok_or(FormatError::OutOfRange {
                what,
                value: value.unsigned_abs(),
            })
    };
    let count = i64::try_from(t.targets).unwrap_or(i64::MAX);
    let list = |va: u32, what: &'static str| -> Result<Vec<u8>, FormatError> {
        let base = at(va, what)?;
        (0..t.list)
            .map(|i| {
                byte(
                    i64::from(le::i32_at(image.data, base + 4 * i, what)?),
                    count,
                    what,
                )
            })
            .collect()
    };
    // A 32-bit operand that fits a byte, after the instruction's opcode bytes.
    let wide = |i: &Immediate, what: &'static str| -> Result<u8, FormatError> {
        image
            .data
            .get(at(i.va, what)?..)
            .and_then(|code| code.get(..i.opcode.len() + 4))
            .filter(|code| code[..i.opcode.len()] == *i.opcode)
            .ok_or(FormatError::BadMagic(what))
            .and_then(|code| {
                let v = le::u32_at(code, i.opcode.len(), what)?;
                byte(i64::from(v), 256, what)
            })
    };
    let positions = t
        .turret_positions
        .iter()
        .map(|i| wide(i, "a turret's position instruction"))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = at(t.part_cases_va, "part damage jump table")?;
    let base = at(t.targets_va, "wall-shot targets")?;
    let cases = at(t.kind_cases_va, "wall-shot jump table")?;
    let targets = (0..t.targets)
        .map(|i| {
            let r = base + WALL_TARGET_SIZE * i;
            let what = "wall-shot targets";
            let aim = le::u16_at(image.data, r, what)?;
            let wall = i16::from_le_bytes(le::u16_at(image.data, r + 2, what)?.to_le_bytes());
            let part = le::i32_at(image.data, r + 8, what)?;
            // The case reads `movsx ebx, byte [ecx]` (0F BE 19) or `[ecx + k]` (0F BE 59 k).
            let case = le::u32_at(image.data, cases + 4 * i, "wall-shot jump table")?;
            let code = at(case, "wall-shot case")?;
            let kind = match image.data.get(code..code + 4) {
                Some([0x0F, 0xBE, 0x19, _]) => 0,
                Some([0x0F, 0xBE, 0x59, k]) if *k < 4 => *k,
                _ => return Err(FormatError::BadMagic("the wall shot's hit chance case")),
            };
            // A turret's case names its record's stack index (`mov edx, [ecx + o]`).
            let case = le::u32_at(image.data, parts + 4 * i, "part damage jump table")?;
            let code = at(case, "part damage case")?;
            let turret = match image.data.get(code..code + 6) {
                Some([0x8B, 0x91, o @ ..]) => {
                    let o = u32::from_le_bytes([o[0], o[1], o[2], o[3]]);
                    let (first, size) = t.turret_records;
                    let record = o
                        .checked_sub(first)
                        .filter(|d| size > 0 && d % size == 0)
                        .and_then(|d| usize::try_from(d / size).ok())
                        .and_then(|r| positions.get(r))
                        .ok_or(FormatError::BadMagic("a turret's record"))?;
                    Some(*record)
                }
                _ => None,
            };
            Ok(WallTarget {
                aim: byte(i64::from(aim), 256, "wall-shot aim hex")?,
                wall: (wall >= 0)
                    .then(|| byte(i64::from(wall), 256, "wall-shot wall index"))
                    .transpose()?,
                part: byte(i64::from(part), 18, "wall-shot part")?,
                kind,
                turret,
            })
        })
        .collect::<Result<_, _>>()?;
    let imm = image
        .data
        .get(at(t.catapult.va, "the Catapult's hex instruction")?..)
        .and_then(|code| code.get(..=t.catapult.opcode.len()))
        .filter(|code| code[..t.catapult.opcode.len()] == *t.catapult.opcode)
        .ok_or(FormatError::BadMagic("the Catapult's hex instruction"))?;
    Ok(WallShotData {
        targets,
        missed: list(t.missed_va, "wall-shot miss list")?,
        auto_walls: list(t.auto_walls_va, "automatic Catapult's walls")?,
        auto_others: list(t.auto_others_va, "automatic Catapult's other targets")?,
        catapult: imm[t.catapult.opcode.len()],
        turret_count: wide(&t.turret_count, "the keep's count instruction")?,
    })
}

/// Size of one hero record (§7.1).
pub const HERO_RECORD_SIZE: usize = 92;
/// Size of one specialty record (§7.2).
pub const SPECIALTY_RECORD_SIZE: usize = 40;
/// Size of one spell record (§7.6).
pub const SPELL_RECORD_SIZE: usize = 0x88;

/// The static part of a hero record (§7.1); names and army sizes are filled from the text
/// tables at start-up and are zero in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroRecord {
    /// Hero class (`HCTRAITS.TXT` row).
    pub class: i32,
    /// Starting secondary skills as (skill id, level 1–3); skill `-1` = none.
    pub skills: [(i32, i32); 2],
    /// Starts with a spell book.
    pub spell_book: bool,
    /// Starting spell id, `-1` = none.
    pub spell: i32,
    /// Starting creature types of the three army entries.
    pub creatures: [i32; 3],
    /// Flag byte 0: a hero of The Restoration of Erathia.
    pub roe: bool,
    /// Flag byte 1: available with the expansions.
    pub expansions: bool,
    /// Flag byte 2: a campaign hero.
    pub campaign: bool,
}

/// A specialty record (§7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialtyRecord {
    /// Kind: −1 none, 0 skill, 1 creature, 2 resource, 3 spell, 4 creature stats, 5 speed,
    /// 6 upgrade, 7 dragons.
    pub kind: i32,
    /// Skill, creature, resource or spell id (kind 5: the speed bonus).
    pub id: i32,
    /// Attack bonus (kinds 4 and 7).
    pub attack: i32,
    /// Defense bonus (kinds 4 and 7).
    pub defense: i32,
    /// Damage bonus (kind 4).
    pub damage: i32,
    /// Upgrade targets (kind 6).
    pub upgrades: [i32; 2],
}

/// A skill table value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SkillValue {
    /// An integer value (levels, points).
    Integer(i32),
    /// A fraction (0.25 = 25 %).
    Float(f32),
}

/// The hero-related static tables of an executable.
#[derive(Debug, Clone, PartialEq)]
pub struct HeroData {
    /// Hero records by hero id.
    pub heroes: Vec<HeroRecord>,
    /// Specialty records by hero id.
    pub specialties: Vec<SpecialtyRecord>,
    /// Spell type by spell id: −1 negative, 0 neutral, 1 positive.
    pub spell_types: Vec<i32>,
    /// Spell flag word by spell id (§7.6, decoded in E04b T1).
    pub spell_flags: Vec<u32>,
    /// Values of levels 0–3 per identified skill table, in table order.
    pub skill_values: Vec<(u8, [SkillValue; 4])>,
    /// Growth of a skill specialty per hero level (0.05).
    pub specialty_growth: f32,
    /// Attack, defense, power and knowledge per artifact id (§7.3).
    pub artifact_primary: Vec<[i8; 4]>,
}

/// Size of one creature record.
pub const CREATURE_RECORD_SIZE: usize = 116;

/// One record of the static creature table. The numeric fields of the record are zero in the file
/// (the game fills them from `CRTRAITS.TXT`), so only the static part is returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureRecord {
    /// Creature id (index in the table).
    pub id: u16,
    /// Town index, `-1` for neutral.
    pub town: i32,
    /// Level, 0-based; `-1` for unused ids.
    pub level: i32,
    /// Sound-file prefix.
    pub sound: String,
    /// Battle sprite (DEF) name.
    pub def_name: String,
    /// Ability flag bits (meanings in the format catalogue).
    pub flags: u32,
}

/// A section of the PE image.
#[derive(Debug, Clone, Copy)]
struct Section {
    virtual_address: u32,
    raw_size: u32,
    raw_offset: u32,
}

/// Minimal PE32 view: image base, sections and link timestamp.
#[derive(Debug)]
pub struct PeImage<'a> {
    data: &'a [u8],
    timestamp: u32,
    image_base: u32,
    sections: Vec<Section>,
}

/// Upper bound for the section count (the COFF field is 16 bits; real images have a handful).
const MAX_SECTIONS: u16 = 96;

impl<'a> PeImage<'a> {
    /// Parses the DOS/PE headers and the section table.
    ///
    /// # Errors
    /// Missing signatures, a non-PE32 optional header, too many sections, or truncation.
    pub fn parse(data: &'a [u8]) -> Result<Self, FormatError> {
        if data.get(..2) != Some(b"MZ".as_slice()) {
            return Err(FormatError::BadMagic("DOS executable"));
        }
        let pe = le::u32_at(data, 0x3C, "DOS header")? as usize;
        let sig_end = pe.checked_add(4).ok_or(FormatError::Truncated {
            what: "PE header",
            offset: pe,
        })?;
        if data.get(pe..sig_end) != Some(b"PE\0\0".as_slice()) {
            return Err(FormatError::BadMagic("PE image"));
        }
        let coff = sig_end;
        let sections = le::u16_at(data, coff + 2, "COFF header")?;
        if sections > MAX_SECTIONS {
            return Err(FormatError::OutOfRange {
                what: "PE section count",
                value: u64::from(sections),
            });
        }
        let timestamp = le::u32_at(data, coff + 4, "COFF header")?;
        let optional_size = le::u16_at(data, coff + 16, "COFF header")? as usize;
        let optional = coff + 20;
        if le::u16_at(data, optional, "optional header")? != 0x10B {
            return Err(FormatError::BadMagic("PE32 optional header"));
        }
        let image_base = le::u32_at(data, optional + 28, "optional header")?;
        let table = optional + optional_size;
        let mut out = Vec::with_capacity(usize::from(sections));
        for i in 0..usize::from(sections) {
            let at = table + i * 40;
            out.push(Section {
                virtual_address: le::u32_at(data, at + 12, "section header")?,
                raw_size: le::u32_at(data, at + 16, "section header")?,
                raw_offset: le::u32_at(data, at + 20, "section header")?,
            });
        }
        Ok(Self {
            data,
            timestamp,
            image_base,
            sections: out,
        })
    }

    /// COFF link timestamp.
    #[must_use]
    pub fn timestamp(&self) -> u32 {
        self.timestamp
    }

    /// Maps a virtual address to a file offset inside a section's raw data.
    #[must_use]
    pub fn file_offset(&self, va: u32) -> Option<usize> {
        let rva = va.checked_sub(self.image_base)?;
        self.sections.iter().find_map(|s| {
            let delta = rva.checked_sub(s.virtual_address)?;
            (delta < s.raw_size).then(|| s.raw_offset as usize + delta as usize)
        })
    }

    /// Reads a NUL-terminated string at a virtual address (at most 256 bytes, printable ASCII).
    ///
    /// # Errors
    /// The address is not mapped, the string is unterminated, too long or not printable.
    pub fn c_string(&self, va: u32) -> Result<String, FormatError> {
        let start = self.file_offset(va).ok_or(FormatError::OutOfRange {
            what: "string address",
            value: u64::from(va),
        })?;
        let tail = self.data.get(start..).unwrap_or_default();
        let len = tail
            .iter()
            .take(256)
            .position(|&b| b == 0)
            .ok_or(FormatError::OutOfRange {
                what: "string length",
                value: u64::from(va),
            })?;
        let bytes = &tail[..len];
        if !bytes.iter().all(|b| b.is_ascii_graphic() || *b == b' ') {
            return Err(FormatError::OutOfRange {
                what: "string contents",
                value: u64::from(va),
            });
        }
        Ok(bytes.iter().map(|&b| char::from(b)).collect())
    }
}

/// Identifies the build of an executable.
///
/// # Errors
/// [`FormatError::UnknownBuild`] if the image is valid but not in [`KNOWN_BUILDS`], or a PE error.
pub fn identify(data: &[u8]) -> Result<(&'static KnownBuild, PeImage<'_>), FormatError> {
    let image = PeImage::parse(data)?;
    KNOWN_BUILDS
        .iter()
        .find(|b| b.timestamp == image.timestamp() && b.file_len == data.len())
        .map(|b| (b, image))
        .ok_or_else(|| {
            FormatError::UnknownBuild(format!(
                "timestamp {:#010x}, {} bytes; known: {}",
                PeImage::parse(data)
                    .map(|i| i.timestamp())
                    .unwrap_or_default(),
                data.len(),
                KNOWN_BUILDS
                    .iter()
                    .map(|b| b.name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })
}

/// Reads the static creature table of a known build.
///
/// # Errors
/// Unknown build, unmapped table or strings, or values outside the ranges seen in the table
/// (town `-1..=8`, level `-1..=6`).
pub fn creature_table(data: &[u8]) -> Result<Vec<CreatureRecord>, FormatError> {
    let (build, image) = identify(data)?;
    creature_table_at(&image, build.creature_table_va, build.creature_count)
}

/// Reads `count` creature records at virtual address `va` (exposed for tests with synthetic
/// images).
///
/// # Errors
/// As [`creature_table`], without the build check.
pub fn creature_table_at(
    image: &PeImage<'_>,
    va: u32,
    count: usize,
) -> Result<Vec<CreatureRecord>, FormatError> {
    let base = image.file_offset(va).ok_or(FormatError::OutOfRange {
        what: "creature table address",
        value: u64::from(va),
    })?;
    let mut out = Vec::with_capacity(count.min(1024));
    for i in 0..count {
        let at = base + i * CREATURE_RECORD_SIZE;
        let town = le::i32_at(image.data, at, "creature record")?;
        let level = le::i32_at(image.data, at + 4, "creature record")?;
        if !(-1..=8).contains(&town) {
            return Err(FormatError::OutOfRange {
                what: "creature town",
                value: u64::from(town.unsigned_abs()),
            });
        }
        if !(-1..=6).contains(&level) {
            return Err(FormatError::OutOfRange {
                what: "creature level",
                value: u64::from(level.unsigned_abs()),
            });
        }
        // Make sure the whole record is present even though only the static part is decoded.
        if image.data.len() < at + CREATURE_RECORD_SIZE {
            return Err(FormatError::Truncated {
                what: "creature record",
                offset: at,
            });
        }
        out.push(CreatureRecord {
            id: u16::try_from(i).map_err(|_| FormatError::OutOfRange {
                what: "creature id",
                value: i as u64,
            })?,
            town,
            level,
            sound: image.c_string(le::u32_at(image.data, at + 8, "creature record")?)?,
            def_name: image.c_string(le::u32_at(image.data, at + 12, "creature record")?)?,
            flags: le::u32_at(image.data, at + 16, "creature record")?,
        });
    }
    Ok(out)
}

/// Reads the hero-related static tables of a known build.
///
/// # Errors
/// Unknown build, unmapped tables, or values outside the ranges the tables use.
pub fn hero_data(data: &[u8]) -> Result<HeroData, FormatError> {
    let (build, image) = identify(data)?;
    hero_data_at(&image, &build.heroes)
}

fn range(what: &'static str, v: i32, lo: i32, hi: i32) -> Result<i32, FormatError> {
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else {
        Err(FormatError::OutOfRange {
            what,
            value: u64::from(v.unsigned_abs()),
        })
    }
}

/// Reads the tables described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// As [`hero_data`], without the build check.
pub fn hero_data_at(image: &PeImage<'_>, t: &HeroTables) -> Result<HeroData, FormatError> {
    let at = |va: u32, what: &'static str| {
        image.file_offset(va).ok_or(FormatError::OutOfRange {
            what,
            value: u64::from(va),
        })
    };
    let i32_at = |off: usize| le::i32_at(image.data, off, "hero table");
    let base = at(t.hero_va, "hero table address")?;
    let mut heroes = Vec::with_capacity(t.hero_count.min(1024));
    for i in 0..t.hero_count {
        let r = base + i * HERO_RECORD_SIZE;
        let byte = |o: usize| {
            image
                .data
                .get(r + o)
                .copied()
                .ok_or(FormatError::Truncated {
                    what: "hero record",
                    offset: r,
                })
        };
        let skill = |o: usize| -> Result<(i32, i32), FormatError> {
            Ok((
                range("hero skill", i32_at(r + o)?, -1, 63)?,
                range("hero skill level", i32_at(r + o + 4)?, 0, 3)?,
            ))
        };
        let creature = |o: usize| range("hero creature", i32_at(r + o)?, -1, 1023);
        heroes.push(HeroRecord {
            class: range("hero class", i32_at(r + 8)?, 0, 63)?,
            skills: [skill(0x0C)?, skill(0x14)?],
            spell_book: byte(0x1C)? != 0,
            spell: range("hero spell", i32_at(r + 0x20)?, -1, 1023)?,
            creatures: [creature(0x24)?, creature(0x28)?, creature(0x2C)?],
            roe: byte(0x38)? != 0,
            expansions: byte(0x39)? != 0,
            campaign: byte(0x3A)? != 0,
        });
        // The whole record must be present.
        byte(HERO_RECORD_SIZE - 1)?;
    }
    let base = at(t.specialty_va, "specialty table address")?;
    let mut specialties = Vec::with_capacity(t.hero_count.min(1024));
    for i in 0..t.hero_count {
        let r = base + i * SPECIALTY_RECORD_SIZE;
        let v = |k: usize| le::i32_at(image.data, r + 4 * k, "specialty record");
        specialties.push(SpecialtyRecord {
            kind: range("specialty kind", v(0)?, -1, 7)?,
            id: v(1)?,
            attack: v(2)?,
            defense: v(3)?,
            damage: v(4)?,
            upgrades: [v(5)?, v(6)?],
        });
    }
    let base = at(t.spell_va, "spell table address")?;
    let mut spell_types = Vec::with_capacity(t.spell_count.min(1024));
    let mut spell_flags = Vec::with_capacity(t.spell_count.min(1024));
    for i in 0..t.spell_count {
        let r = base + i * SPELL_RECORD_SIZE;
        spell_types.push(range(
            "spell type",
            le::i32_at(image.data, r, "spell record")?,
            -1,
            1,
        )?);
        spell_flags.push(le::u32_at(image.data, r + 0xC, "spell record")?);
    }
    let mut skill_values = Vec::with_capacity(t.skill_values.len());
    for table in t.skill_values {
        let base = at(table.va, "skill table address")?;
        let mut values = [SkillValue::Integer(0); 4];
        for (k, v) in values.iter_mut().enumerate() {
            let bits = le::u32_at(image.data, base + 4 * k, "skill table")?;
            *v = if table.float {
                SkillValue::Float(f32::from_bits(bits))
            } else {
                SkillValue::Integer(i32::from_le_bytes(bits.to_le_bytes()))
            };
        }
        skill_values.push((table.skill, values));
    }
    let growth = le::u32_at(
        image.data,
        at(t.specialty_growth_va, "specialty growth address")?,
        "specialty growth",
    )?;
    let base = at(t.artifact_primary_va, "artifact table address")?;
    let mut artifact_primary = Vec::with_capacity(t.artifact_count.min(1024));
    for i in 0..t.artifact_count {
        let r = base + 4 * i;
        let bytes = image.data.get(r..r + 4).ok_or(FormatError::Truncated {
            what: "artifact primary skills",
            offset: r,
        })?;
        artifact_primary.push([0, 1, 2, 3].map(|k| i8::from_le_bytes([bytes[k]])));
    }
    Ok(HeroData {
        heroes,
        specialties,
        spell_types,
        spell_flags,
        skill_values,
        specialty_growth: f32::from_bits(growth),
        artifact_primary,
    })
}

/// Builds a minimal PE32 image with one section that holds `payload` at RVA `0x1000`, image base
/// `0x400000` (tests only; the layout is the standard PE layout, not game data).
#[must_use]
pub fn build_test_image(timestamp: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x200];
    out[0..2].copy_from_slice(b"MZ");
    out[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
    out[0x80..0x84].copy_from_slice(b"PE\0\0");
    let coff = 0x84;
    out[coff..coff + 2].copy_from_slice(&0x14Cu16.to_le_bytes());
    out[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
    out[coff + 4..coff + 8].copy_from_slice(&timestamp.to_le_bytes());
    out[coff + 16..coff + 18].copy_from_slice(&0xE0u16.to_le_bytes());
    let opt = coff + 20;
    out[opt..opt + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
    out[opt + 28..opt + 32].copy_from_slice(&0x0040_0000u32.to_le_bytes());
    let sec = opt + 0xE0;
    out[sec..sec + 5].copy_from_slice(b".data");
    let raw_size = u32::try_from(payload.len()).unwrap_or(u32::MAX);
    out[sec + 8..sec + 12].copy_from_slice(&raw_size.to_le_bytes());
    out[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes());
    out[sec + 16..sec + 20].copy_from_slice(&raw_size.to_le_bytes());
    out[sec + 20..sec + 24].copy_from_slice(&0x200u32.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A payload with strings at the start and two creature records after them.
    fn payload() -> (Vec<u8>, u32) {
        let mut p = Vec::new();
        p.extend_from_slice(b"snd\0");
        p.extend_from_slice(b"unit.def\0\0\0\0");
        let table_rva = 0x1000 + u32::try_from(p.len()).unwrap();
        for (town, level, flags) in [(0i32, 0i32, 0x10u32), (-1, 6, 0x8000_0003)] {
            let mut r = vec![0u8; CREATURE_RECORD_SIZE];
            r[0..4].copy_from_slice(&town.to_le_bytes());
            r[4..8].copy_from_slice(&level.to_le_bytes());
            r[8..12].copy_from_slice(&0x0040_1000u32.to_le_bytes());
            r[12..16].copy_from_slice(&0x0040_1004u32.to_le_bytes());
            r[16..20].copy_from_slice(&flags.to_le_bytes());
            p.extend_from_slice(&r);
        }
        (p, 0x0040_0000 + table_rva)
    }

    #[test]
    fn reads_records_from_a_synthetic_image() {
        let (p, va) = payload();
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert_eq!(pe.timestamp(), 1);
        let recs = creature_table_at(&pe, va, 2).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(
            recs[0],
            CreatureRecord {
                id: 0,
                town: 0,
                level: 0,
                sound: "snd".into(),
                def_name: "unit.def".into(),
                flags: 0x10
            }
        );
        assert_eq!(
            (recs[1].town, recs[1].level, recs[1].flags),
            (-1, 6, 0x8000_0003)
        );
        // Reading past the section is an error, not a panic.
        assert!(creature_table_at(&pe, va, 3).is_err());
        assert!(creature_table_at(&pe, 0x10, 1).is_err());
    }

    /// A payload with two usual obstacle types, two absolute obstacles (one with a full hex
    /// list) and three boats' hexes, from RVA 0x1000.
    fn obstacle_payload() -> (Vec<u8>, ObstacleTables) {
        let mut p = Vec::new();
        for (terrains, fields, height, width, hexes) in [
            (0x63u16, 1u16, 2u8, 3u8, &[0i8, 1, 2][..]),
            (0, 0x200, 2, 4, &[0, 1, -14, -15]),
        ] {
            let mut r = vec![0u8; OBSTACLE_TYPE_SIZE];
            r[0..2].copy_from_slice(&terrains.to_le_bytes());
            r[2..4].copy_from_slice(&fields.to_le_bytes());
            r[4] = height;
            r[5] = width;
            r[6] = u8::try_from(hexes.len()).unwrap();
            for (k, h) in hexes.iter().enumerate() {
                r[8 + k] = h.to_le_bytes()[0];
            }
            p.extend_from_slice(&r);
        }
        let absolute_va = 0x0040_1000 + u32::try_from(p.len()).unwrap();
        for (terrains, fields, hexes) in [
            (1u16, 0u16, vec![80u16, 94, 95, 0xFFFF]),
            (0, 0x20, (100..126).collect::<Vec<_>>()),
        ] {
            let mut r = vec![0u8; ABSOLUTE_OBSTACLE_SIZE];
            r[0..2].copy_from_slice(&terrains.to_le_bytes());
            r[2..4].copy_from_slice(&fields.to_le_bytes());
            for (k, h) in hexes.iter().enumerate() {
                r[0xC + 2 * k..0xE + 2 * k].copy_from_slice(&h.to_le_bytes());
            }
            p.extend_from_slice(&r);
        }
        let boats_va = 0x0040_1000 + u32::try_from(p.len()).unwrap();
        for hex in [6i32, 7, 180] {
            p.extend_from_slice(&hex.to_le_bytes());
        }
        let tables = ObstacleTables {
            types_va: 0x0040_1000,
            type_count: 2,
            absolute_va,
            absolute_count: 2,
            boats_va,
            boats_count: 3,
        };
        (p, tables)
    }

    #[test]
    fn reads_the_obstacle_tables_from_a_synthetic_image() {
        let (p, t) = obstacle_payload();
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        let data = obstacle_data_at(&pe, &t).unwrap();
        assert_eq!(
            data.types[1],
            ObstacleTypeRecord {
                terrains: 0,
                fields: 0x200,
                height: 2,
                width: 4,
                blocked: vec![0, 1, -14, -15],
            }
        );
        assert_eq!((data.types[0].terrains, data.types[0].fields), (0x63, 1));
        assert_eq!(data.absolute[0].blocked, [80, 94, 95]);
        assert_eq!(data.absolute[1].blocked.len(), 26);
        assert_eq!(data.absolute[1].fields, 0x20);
        assert_eq!(data.boats, [6, 7, 180]);
        // Out of range: a hex count of 0 or 9, a negative boats hex, an unmapped table.
        for (at, value) in [(6, 0u8), (6, 9)] {
            let mut bad = p.clone();
            bad[at] = value;
            let img = build_test_image(1, &bad);
            let pe = PeImage::parse(&img).unwrap();
            assert!(obstacle_data_at(&pe, &t).is_err());
        }
        let mut bad = p.clone();
        let at = usize::try_from(t.boats_va - 0x0040_1000).unwrap();
        bad[at..at + 4].copy_from_slice(&(-1i32).to_le_bytes());
        let img = build_test_image(1, &bad);
        assert!(obstacle_data_at(&PeImage::parse(&img).unwrap(), &t).is_err());
        for t in [
            ObstacleTables {
                types_va: 0x10,
                ..t
            },
            ObstacleTables {
                absolute_va: 0x10,
                ..t
            },
            ObstacleTables {
                boats_va: 0x10,
                ..t
            },
            ObstacleTables {
                type_count: 99,
                ..t
            },
        ] {
            assert!(obstacle_data_at(&pe, &t).is_err());
        }
    }

    #[test]
    fn reads_the_bank_hexes_from_a_synthetic_image() {
        let hexes: [i32; 2 * BANK_STACKS] =
            [57, 61, 90, 93, 96, 125, 129, 15, 185, 172, 2, 100, 87, 8];
        let p: Vec<u8> = hexes.iter().flat_map(|h| h.to_le_bytes()).collect();
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert_eq!(
            bank_hexes_at(&pe, 0x0040_1000).unwrap(),
            [
                [57, 61, 90, 93, 96, 125, 129],
                [15, 185, 172, 2, 100, 87, 8]
            ]
        );
        // A hex outside a byte, a table cut short, an unmapped table.
        for bad in [-1i32, 256] {
            let mut q = p.clone();
            q[52..56].copy_from_slice(&bad.to_le_bytes());
            let img = build_test_image(1, &q);
            assert!(bank_hexes_at(&PeImage::parse(&img).unwrap(), 0x0040_1000).is_err());
        }
        assert!(bank_hexes_at(&pe, 0x0040_1004).is_err());
        assert!(bank_hexes_at(&pe, 0x10).is_err());
    }

    #[test]
    fn reads_the_rmg_texts_from_a_synthetic_image() {
        // Strings at 0x00 to 0x7F, sixteen bytes each; the three pointer tables after them.
        let texts = [
            "Random Map",
            "Made %s %i",
            ", RoE",
            ", AB",
            ", SoD",
            ", ",
            " is human",
            " picks ",
        ];
        let mut p = Vec::new();
        for t in texts {
            let mut b = t.as_bytes().to_vec();
            b.resize(16, 0);
            p.extend_from_slice(&b);
        }
        // Two colours (the separator's and the clause's texts), one town, one water.
        for at in [0x50u32, 0x60, 0x70, 0x10] {
            p.extend_from_slice(&(0x0040_1000 + at).to_le_bytes());
        }
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        let va = |k: u32| 0x0040_1000 + 16 * k;
        let t = RmgTextTables {
            name_va: va(0),
            description_va: va(1),
            versions_va: [va(2), va(3), va(4)],
            separator_va: va(5),
            human_va: va(6),
            town_choice_va: va(7),
            colours_va: 0x0040_1080,
            colours: 2,
            towns_va: 0x0040_1088,
            towns: 1,
            waters_va: 0x0040_108C,
            waters: 1,
        };
        assert_eq!(
            rmg_texts_at(&pe, &t).unwrap(),
            RmgTextData {
                name: "Random Map".into(),
                description: "Made %s %i".into(),
                versions: [", RoE".into(), ", AB".into(), ", SoD".into()],
                separator: ", ".into(),
                human: " is human".into(),
                town_choice: " picks ".into(),
                colours: vec![", ".into(), " is human".into()],
                towns: vec![" picks ".into()],
                waters: vec!["Made %s %i".into()],
            }
        );
        // An unmapped text, a version's, a table past the image, a pointer to nowhere.
        for t in [
            RmgTextTables { name_va: 0x10, ..t },
            RmgTextTables {
                versions_va: [va(2), 0x10, va(4)],
                ..t
            },
            RmgTextTables {
                waters_va: 0x0040_1090,
                waters: 9999,
                ..t
            },
            RmgTextTables {
                towns_va: 0x0040_1000,
                ..t
            },
        ] {
            assert!(rmg_texts_at(&pe, &t).is_err());
        }
        // The plain build's are not this image's.
        assert!(rmg_texts(&img).is_err());
    }

    #[test]
    fn reads_the_rmg_limits_from_a_synthetic_image() {
        // At the image's start two map pairs and one zone pair; then two cosines, two sines
        // (f64), one terrain's four town types and two native terrains.
        let pairs: [i32; 6] = [26, 200, 6, 200, 113, 3];
        let mut p: Vec<u8> = pairs.iter().flat_map(|v| v.to_le_bytes()).collect();
        for v in [1.0f64, 0.9807, 0.0, -0.1951] {
            p.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        for v in [0i32, 1, 4, -1, 2, 7] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        // At 0x50 one terrain's set address; at 0x54 its initializer (a table of two pictures at
        // 0x68, share 50, land, not through dirt); at 0x78 one rock picture.
        p.extend_from_slice(&0x00AB_CDEFu32.to_le_bytes());
        p.push(0x68);
        p.extend_from_slice(&0x0040_1068u32.to_le_bytes());
        p.extend_from_slice(&[0x6A, 2, 0x6A, 50, 0x6A, 1, 0x6A, 0, 0xB9]);
        p.extend_from_slice(&0x00AB_CDEFu32.to_le_bytes());
        p.extend_from_slice(&[0, 0]);
        p.extend_from_slice(&[8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
        p.extend_from_slice(&[13, 0, 0, 0, 1, 0, 0, 0]);
        // At 0x80 two class groups (class 3 given twice, the last kept), at 0x90 one class not
        // entered, at 0x94 one entered from above, at 0x98 one removable.
        for v in [3i32, 1, 3, 2, 0, 5, 231] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        // At 0x9C the four guard tables of six strengths.
        for v in 0..24i32 {
            p.extend_from_slice(&(100 * v - 50).to_le_bytes());
        }
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        let t = RmgTables {
            map_limits_va: 0x0040_1000,
            map_limits: 2,
            zone_limits_va: 0x0040_1010,
            zone_limits: 1,
            layout_cos_va: 0x0040_1018,
            layout_sin_va: 0x0040_1028,
            layout_points: 2,
            terrain_towns_va: 0x0040_1038,
            terrains: 1,
            native_terrains_va: 0x0040_1048,
            town_types: 2,
            picture_sets_va: 0x0040_1050,
            picture_set_inits: &[0x0040_1054],
            rock_pictures_va: 0x0040_1078,
            rock_pictures: 1,
            class_groups_va: 0x0040_1080,
            class_groups: 2,
            not_entered_va: 0x0040_1090,
            not_entered: 1,
            from_above_va: 0x0040_1094,
            from_above: 1,
            removable_va: 0x0040_1098,
            removable: 1,
            decoration_va: 0x0040_1094,
            decoration: 1,
            guard_tables_va: 0x0040_109C,
        };
        let mut settings: Vec<ObjectSettingsData> = (0..232u8)
            .map(|class_group| ObjectSettingsData {
                not_entered: false,
                from_above: false,
                removable: false,
                decoration: false,
                class_group,
            })
            .collect();
        settings[3].class_group = 2;
        settings[0].not_entered = true;
        settings[5].from_above = true;
        settings[5].decoration = true;
        settings[231].removable = true;
        assert_eq!(
            rmg_data_at(&pe, &t).unwrap(),
            RmgData {
                map_limits: vec![(26, 200), (6, 200)],
                zone_limits: vec![(113, 3)],
                layout_cos: vec![10_000, 9807],
                layout_sin: vec![0, -1951],
                terrain_towns: vec![[0, 1, 4, -1]],
                native_terrains: vec![2, 7],
                picture_sets: vec![PictureSetData {
                    through_dirt: false,
                    land: true,
                    share: 50,
                    pictures: vec![(8, false), (0, true)],
                }],
                rock_pictures: vec![(13, [true, false])],
                object_settings: settings,
                guard_tables: [
                    [-50, 50, 150, 250, 350, 450],
                    [550, 650, 750, 850, 950, 1050],
                    [1150, 1250, 1350, 1450, 1550, 1650],
                    [1750, 1850, 1950, 2050, 2150, 2250],
                ],
            }
        );
        // An object type outside 0..232, a table cut short, an unmapped table.
        for bad in [-1i32, 232, 256] {
            let mut q = p.clone();
            q[16..20].copy_from_slice(&bad.to_le_bytes());
            let img = build_test_image(1, &q);
            assert!(rmg_data_at(&PeImage::parse(&img).unwrap(), &t).is_err());
        }
        // A layout value of more than four decimals, out of `i32` in ten-thousandths, past
        // `i64` or not a number; a town type or a native terrain out of range.
        for (at, bytes) in [
            (0x18, 0.980_71f64.to_bits().to_le_bytes().to_vec()),
            (0x28, 1e6f64.to_bits().to_le_bytes().to_vec()),
            (0x28, 1e300f64.to_bits().to_le_bytes().to_vec()),
            (0x20, f64::NAN.to_bits().to_le_bytes().to_vec()),
            (0x38, 9i32.to_le_bytes().to_vec()),
            (0x4C, (-1i32).to_le_bytes().to_vec()),
            // The picture sets: another instruction, another set's address, a share past 100,
            // a byte +4 of 2, a table past the image, a shape of 29 or past a byte, a flag of 2,
            // a rock shape of 29, a rock variant of 2.
            (0x5D, vec![0x90]),
            (0x50, vec![0xEE]),
            (0x5C, vec![101]),
            (0x60, vec![2]),
            (0x5A, vec![0xFF]),
            (0x68, vec![29]),
            (0x69, vec![1]),
            (0x74, vec![2]),
            (0x78, vec![29]),
            (0x7D, vec![2]),
            // The object settings: a pair's class or value outside 0..232, a flag table's class.
            (0x80, 232i32.to_le_bytes().to_vec()),
            (0x84, (-1i32).to_le_bytes().to_vec()),
            (0x98, 232i32.to_le_bytes().to_vec()),
        ] {
            let mut q = p.clone();
            q[at..at + bytes.len()].copy_from_slice(&bytes);
            let img = build_test_image(1, &q);
            assert!(
                rmg_data_at(&PeImage::parse(&img).unwrap(), &t).is_err(),
                "{at:#x}"
            );
        }
        for t in [
            RmgTables {
                zone_limits: 99,
                ..t
            },
            RmgTables {
                map_limits_va: 0x10,
                ..t
            },
            RmgTables {
                layout_sin_va: 0x10,
                ..t
            },
            RmgTables {
                town_types: 99,
                ..t
            },
            RmgTables {
                picture_sets_va: 0x10,
                ..t
            },
            RmgTables {
                picture_set_inits: &[0x10],
                ..t
            },
            RmgTables {
                rock_pictures_va: 0x10,
                ..t
            },
            RmgTables {
                class_groups_va: 0x10,
                ..t
            },
            RmgTables {
                removable_va: 0x10,
                ..t
            },
            RmgTables {
                guard_tables_va: 0x10,
                ..t
            },
        ] {
            assert!(rmg_data_at(&pe, &t).is_err());
        }
    }

    #[test]
    fn reads_the_siege_tables_from_a_synthetic_image() {
        // Three rows of hexes, two towns' damages, then the eight instructions.
        let mut p = vec![12u8, 29, 45, 11, 28, 44, 10, 27, 43];
        for d in [70i32, 150] {
            p.extend_from_slice(&d.to_le_bytes());
        }
        p.extend_from_slice(&[
            0x83, 0xF8, 29, 0x83, 0xEB, 3, 0x6A, 3, 0x3C, 7, 0x80, 0x78, 4, 2, 0x6A, 11, 0x83,
            0xF9, 2, 0x83, 0xF9, 3,
        ]);
        let va = |off: u32| 0x0040_1000 + off;
        let imm = |off: u32, opcode: &'static [u8]| Immediate {
            va: va(off),
            opcode,
        };
        let t = SiegeTables {
            walls_va: va(0),
            moat_va: va(3),
            second_moat_va: va(6),
            rows: 3,
            moat_damage_va: va(9),
            towns: 2,
            gate: imm(17, &[0x83, 0xF8]),
            moat_defense_penalty: imm(20, &[0x83, 0xEB]),
            mine_power: imm(23, &[0x6A]),
            second_moat_town: imm(25, &[0x3C]),
            mines_town: imm(27, &[0x80, 0x78, 0x04]),
            mines_spell: imm(31, &[0x6A]),
            teleport_moat: imm(33, &[0x83, 0xF9]),
            teleport_walls: imm(36, &[0x83, 0xF9]),
        };
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert_eq!(
            siege_data_at(&pe, &t).unwrap(),
            SiegeData {
                walls: vec![12, 29, 45],
                moat: vec![11, 28, 44],
                second_moat: vec![10, 27, 43],
                moat_damage: vec![70, 150],
                gate: 29,
                moat_defense_penalty: 3,
                mine_power: 3,
                second_moat_town: 7,
                mines_town: 2,
                mines_spell: 11,
                teleport_moat: 2,
                teleport_walls: 3,
            }
        );
        // Another instruction, a negative or too large damage, an unmapped or truncated table.
        let refused = |bad: &[u8], t: &SiegeTables| {
            let img = build_test_image(1, bad);
            siege_data_at(&PeImage::parse(&img).unwrap(), t).unwrap_err()
        };
        let mut bad = p.clone();
        bad[17] = 0x3D;
        assert_eq!(
            refused(&bad, &t),
            FormatError::BadMagic("the gate's hex instruction")
        );
        let mut bad = p.clone();
        bad[37] = 0xF8;
        assert_eq!(
            refused(&bad, &t),
            FormatError::BadMagic("Teleport's walls instruction")
        );
        for d in [-1i32, 10_001] {
            let mut bad = p.clone();
            bad[13..17].copy_from_slice(&d.to_le_bytes());
            assert!(matches!(
                refused(&bad, &t),
                FormatError::OutOfRange {
                    what: "moat damage",
                    ..
                }
            ));
        }
        for t in [
            SiegeTables {
                walls_va: 0x10,
                ..t
            },
            SiegeTables { rows: 99, ..t },
            SiegeTables {
                moat_damage_va: 0x10,
                ..t
            },
        ] {
            assert!(siege_data_at(&pe, &t).is_err());
        }
        // The known build's addresses: an image of another build is refused before them.
        assert!(siege_data(&img).is_err());
    }

    #[test]
    fn reads_the_wall_shot_tables_from_a_synthetic_image() {
        // Two targets (12 bytes each, 0..24), two jump cases (24..32), three lists of two
        // (32..56), the cases' code (56..64), the Catapult's instruction (64..66), the part
        // damage's two cases (66..74) and their code (74..86: a turret record's, another), the
        // three turret positions (86..101), the keep's count (101..108).
        let va = |off: u32| 0x0040_1000 + off;
        let mut p = Vec::new();
        for (aim, wall, part) in [(255u16, -1i16, 5i32), (29, 1, 6)] {
            p.extend_from_slice(&aim.to_le_bytes());
            p.extend_from_slice(&wall.to_le_bytes());
            p.extend_from_slice(&[0; 4]);
            p.extend_from_slice(&part.to_le_bytes());
        }
        for case in [va(56), va(60)] {
            p.extend_from_slice(&case.to_le_bytes());
        }
        for v in [1i32, 0, 1, 1, 0, 1] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        p.extend_from_slice(&[0x0F, 0xBE, 0x59, 1, 0x0F, 0xBE, 0x19, 0x90, 0x6A, 119]);
        for case in [va(74), va(80)] {
            p.extend_from_slice(&case.to_le_bytes());
        }
        p.extend_from_slice(&[0x8B, 0x91]);
        p.extend_from_slice(&0x0001_3DE0u32.to_le_bytes());
        p.extend_from_slice(&[0x90; 6]);
        for at in [254u32, 251, 255] {
            p.push(0x68);
            p.extend_from_slice(&at.to_le_bytes());
        }
        p.extend_from_slice(&[0xC7, 0x45, 0x0C, 4, 0, 0, 0]);
        let t = WallShotTables {
            targets_va: va(0),
            targets: 2,
            kind_cases_va: va(24),
            missed_va: va(32),
            auto_walls_va: va(40),
            auto_others_va: va(48),
            list: 2,
            catapult: Immediate {
                va: va(64),
                opcode: &[0x6A],
            },
            part_cases_va: va(66),
            turret_records: (0x0001_3D98, 0x24),
            turret_positions: [86, 91, 96].map(|o| Immediate {
                va: va(o),
                opcode: &[0x68],
            }),
            turret_count: Immediate {
                va: va(101),
                opcode: &[0xC7, 0x45, 0x0C],
            },
        };
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert_eq!(
            wall_shot_data_at(&pe, &t).unwrap(),
            WallShotData {
                targets: vec![
                    WallTarget {
                        aim: 255,
                        wall: None,
                        part: 5,
                        kind: 1,
                        turret: Some(255),
                    },
                    WallTarget {
                        aim: 29,
                        wall: Some(1),
                        part: 6,
                        kind: 0,
                        turret: None,
                    },
                ],
                missed: vec![1, 0],
                auto_walls: vec![1, 1],
                auto_others: vec![0, 1],
                catapult: 119,
                turret_count: 4,
            }
        );
        // Another case's code, another instruction, an index or a part out of range.
        let refused = |bad: &[u8]| {
            let img = build_test_image(1, bad);
            wall_shot_data_at(&PeImage::parse(&img).unwrap(), &t).unwrap_err()
        };
        let mut bad = p.clone();
        bad[58] = 0x5A;
        assert_eq!(
            refused(&bad),
            FormatError::BadMagic("the wall shot's hit chance case")
        );
        let mut bad = p.clone();
        bad[64] = 0x68;
        assert_eq!(
            refused(&bad),
            FormatError::BadMagic("the Catapult's hex instruction")
        );
        let mut bad = p.clone();
        bad[32..36].copy_from_slice(&2i32.to_le_bytes());
        assert!(matches!(refused(&bad), FormatError::OutOfRange { .. }));
        let mut bad = p.clone();
        bad[8..12].copy_from_slice(&18i32.to_le_bytes());
        assert!(matches!(refused(&bad), FormatError::OutOfRange { .. }));
        // A turret record between two records or past the third, a position's instruction or
        // operand, the keep's count's instruction.
        for o in [0x0001_3DA0u32, 0x0001_3E04, 0x0001_3D00] {
            let mut bad = p.clone();
            bad[76..80].copy_from_slice(&o.to_le_bytes());
            assert_eq!(refused(&bad), FormatError::BadMagic("a turret's record"));
        }
        let mut bad = p.clone();
        bad[91] = 0x6A;
        assert_eq!(
            refused(&bad),
            FormatError::BadMagic("a turret's position instruction")
        );
        let mut bad = p.clone();
        bad[93] = 1;
        assert!(matches!(refused(&bad), FormatError::OutOfRange { .. }));
        let mut bad = p.clone();
        bad[102] = 0x4D;
        assert_eq!(
            refused(&bad),
            FormatError::BadMagic("the keep's count instruction")
        );
        assert!(
            wall_shot_data_at(
                &pe,
                &WallShotTables {
                    targets_va: 0x10,
                    ..t
                }
            )
            .is_err()
        );
        assert!(wall_shot_data(&img).is_err());
    }

    /// A payload with one hero record, one specialty record, two spell records, two skill
    /// tables and the growth constant, at known offsets from RVA 0x1000.
    fn hero_payload() -> (Vec<u8>, HeroTables) {
        const SKILLS: &[SkillValueTable] = &[
            SkillValueTable {
                skill: 9,
                va: 0x0040_1000 + 92 + 40 + 2 * 0x88,
                float: false,
            },
            SkillValueTable {
                skill: 1,
                va: 0x0040_1000 + 92 + 40 + 2 * 0x88 + 16,
                float: true,
            },
        ];
        let mut p = vec![0u8; HERO_RECORD_SIZE];
        let put = |p: &mut Vec<u8>, at: usize, v: i32| {
            p[at..at + 4].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut p, 8, 3); // class
        put(&mut p, 0x0C, 6);
        put(&mut p, 0x10, 1);
        put(&mut p, 0x14, -1);
        p[0x1C] = 1;
        put(&mut p, 0x20, 46);
        put(&mut p, 0x24, 0);
        put(&mut p, 0x28, 2);
        put(&mut p, 0x2C, 146);
        p[0x38] = 1;
        p[0x39] = 1;
        let mut spec = vec![0u8; SPECIALTY_RECORD_SIZE];
        for (k, v) in [4i32, 96, 5, 5, 10, 0, 0].into_iter().enumerate() {
            put(&mut spec, 4 * k, v);
        }
        p.extend_from_slice(&spec);
        for (t, flags) in [(-1i32, 0x8211), (1, 0x4_4845)] {
            let mut r = vec![0u8; SPELL_RECORD_SIZE];
            put(&mut r, 0, t);
            put(&mut r, 0xC, flags);
            p.extend_from_slice(&r);
        }
        for v in [0i32, 1, 2, 3] {
            p.extend_from_slice(&v.to_le_bytes());
        }
        for v in [0.0f32, 0.1, 0.25, 0.5] {
            p.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        p.extend_from_slice(&0.05f32.to_bits().to_le_bytes());
        p.extend_from_slice(&[2, 0, 0, 0, 0xFD, 12, 0, 0]);
        let tables = HeroTables {
            hero_va: 0x0040_1000,
            hero_count: 1,
            specialty_va: 0x0040_1000 + 92,
            spell_va: 0x0040_1000 + 92 + 40,
            spell_count: 2,
            skill_values: SKILLS,
            specialty_growth_va: 0x0040_1000 + 92 + 40 + 2 * 0x88 + 32,
            artifact_primary_va: 0x0040_1000 + 92 + 40 + 2 * 0x88 + 36,
            artifact_count: 2,
        };
        (p, tables)
    }

    #[test]
    fn reads_hero_tables_from_a_synthetic_image() {
        let (p, t) = hero_payload();
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        let d = hero_data_at(&pe, &t).unwrap();
        assert_eq!(
            d.heroes,
            vec![HeroRecord {
                class: 3,
                skills: [(6, 1), (-1, 0)],
                spell_book: true,
                spell: 46,
                creatures: [0, 2, 146],
                roe: true,
                expansions: true,
                campaign: false,
            }]
        );
        assert_eq!(
            d.specialties[0],
            SpecialtyRecord {
                kind: 4,
                id: 96,
                attack: 5,
                defense: 5,
                damage: 10,
                upgrades: [0, 0]
            }
        );
        assert_eq!(d.spell_types, vec![-1, 1]);
        assert_eq!(d.spell_flags, vec![0x8211, 0x4_4845]);
        assert_eq!(
            d.skill_values[0],
            (9, [0, 1, 2, 3].map(SkillValue::Integer))
        );
        assert_eq!(
            d.skill_values[1],
            (1, [0.0, 0.1, 0.25, 0.5].map(SkillValue::Float))
        );
        assert_eq!(d.specialty_growth, 0.05);
        assert_eq!(d.artifact_primary, vec![[2, 0, 0, 0], [-3, 12, 0, 0]]);
        assert!(matches!(hero_data(&img), Err(FormatError::UnknownBuild(_))));
    }

    #[test]
    fn hero_table_errors() {
        let (p, t) = hero_payload();
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        // Unmapped addresses and truncated tables.
        for bad in [
            HeroTables { hero_va: 0x10, ..t },
            HeroTables {
                specialty_va: 0x10,
                ..t
            },
            HeroTables {
                spell_va: 0x10,
                ..t
            },
            HeroTables {
                specialty_growth_va: 0x10,
                ..t
            },
            HeroTables { hero_count: 9, ..t },
            HeroTables {
                artifact_primary_va: 0x10,
                ..t
            },
            HeroTables {
                artifact_count: 3,
                ..t
            },
            HeroTables {
                spell_count: 9,
                ..t
            },
            HeroTables {
                specialty_growth_va: t.artifact_primary_va + 6,
                ..t
            },
            HeroTables {
                skill_values: &[SkillValueTable {
                    skill: 0,
                    va: 0x10,
                    float: false,
                }],
                ..t
            },
            HeroTables {
                skill_values: &[SkillValueTable {
                    skill: 0,
                    va: 0x0040_1000 + 92 + 40 + 2 * 0x88 + 36,
                    float: false,
                }],
                ..t
            },
        ] {
            assert!(hero_data_at(&pe, &bad).is_err(), "{bad:?}");
        }
        // Out-of-range values.
        let at_spec = HERO_RECORD_SIZE;
        let at_spell = HERO_RECORD_SIZE + SPECIALTY_RECORD_SIZE;
        for (offset, value) in [
            (8, 64),
            (0x0C, 64),
            (0x10, 4),
            (0x14, -2),
            (0x18, -1),
            (0x20, 1024),
            (0x24, -2),
            (0x28, 1024),
            (0x2C, -5),
            (at_spec, 8),
            (at_spell, 2),
        ] {
            let mut q = p.clone();
            q[offset..offset + 4].copy_from_slice(&i32::to_le_bytes(value));
            let img = build_test_image(1, &q);
            let pe = PeImage::parse(&img).unwrap();
            assert!(
                matches!(hero_data_at(&pe, &t), Err(FormatError::OutOfRange { .. })),
                "{offset:#x} = {value}"
            );
        }
        // A hero record cut short by the end of the section.
        let img = build_test_image(1, &p[..60]);
        let pe = PeImage::parse(&img).unwrap();
        assert!(hero_data_at(&pe, &t).is_err());
        let img = build_test_image(1, &p[..80]);
        let pe = PeImage::parse(&img).unwrap();
        assert!(hero_data_at(&pe, &t).is_err());
    }

    #[test]
    fn unknown_builds_are_rejected() {
        let (p, _) = payload();
        let img = build_test_image(1, &p);
        assert!(matches!(identify(&img), Err(FormatError::UnknownBuild(_))));
        assert!(matches!(
            creature_table(&img),
            Err(FormatError::UnknownBuild(_))
        ));
    }

    #[test]
    fn out_of_range_values_and_bad_strings() {
        let (mut p, va) = payload();
        let rec = p.len() - 2 * CREATURE_RECORD_SIZE;
        p[rec..rec + 4].copy_from_slice(&9i32.to_le_bytes());
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert!(matches!(
            creature_table_at(&pe, va, 1),
            Err(FormatError::OutOfRange {
                what: "creature town",
                ..
            })
        ));

        let (mut p, va) = payload();
        p[rec + 4..rec + 8].copy_from_slice(&7i32.to_le_bytes());
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert!(creature_table_at(&pe, va, 1).is_err());

        let (mut p, _) = payload();
        p[0] = 0x01; // unprintable string
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert!(pe.c_string(0x0040_1000).is_err());
        let (mut p, _) = payload();
        p[3] = b'x'; // no NUL until the next string: still terminated, so check a long run
        p.splice(0..0, std::iter::repeat_n(b'a', 300));
        let img = build_test_image(1, &p);
        let pe = PeImage::parse(&img).unwrap();
        assert!(pe.c_string(0x0040_1000).is_err());
    }

    #[test]
    fn header_errors() {
        assert!(matches!(
            PeImage::parse(b"ZZ"),
            Err(FormatError::BadMagic(_))
        ));
        let (p, _) = payload();
        let mut img = build_test_image(1, &p);
        img[0x80] = b'X';
        assert!(matches!(
            PeImage::parse(&img),
            Err(FormatError::BadMagic(_))
        ));
        let mut img = build_test_image(1, &p);
        img[0x84 + 20] = 0x0B;
        img[0x84 + 21] = 0x02; // PE32+ magic
        assert!(matches!(
            PeImage::parse(&img),
            Err(FormatError::BadMagic(_))
        ));
        let mut img = build_test_image(1, &p);
        img[0x86..0x88].copy_from_slice(&200u16.to_le_bytes());
        assert!(matches!(
            PeImage::parse(&img),
            Err(FormatError::OutOfRange { .. })
        ));
        let img = build_test_image(1, &p);
        assert!(PeImage::parse(&img[..0x90]).is_err());
    }
}
