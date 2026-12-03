//! The map generator's tables (E14 T2b; ADR-0029 point 5): `Rmg.txt`, `Objects.txt` and
//! `Rand_trn.txt` of AB's archive (`H3ab_bmp.lod`) into `packs/ab/rmg.toml`, SoD's
//! (`H3bitmap.lod`) additions into `packs/sod/rmg.toml` (format: `packs/README.md`, "The map
//! generator's tables"; parsed by `h3-pack-rmg`).
//!
//! The values are kept as the game reads them (survey `docs/rules/surveys/E14-generator.md`
//! §3.1, rules RMG-TPL-001, -002 and -006): `rmg.txt`'s rows from row 3, a template at
//! a row of two or more cells whose column 0 is set, a zone at 76 or more with column 3 set, a
//! connection at 85 or more with column 76 set and 77 not empty (a row may be all three); *set*
//! is not empty and not beginning with a space; numbers as `c_atoi` (0x617F09) reads them;
//! `objects.txt`'s count line, then that many lines of nine fields; `rand_trn.txt`'s rows from 3
//! to the first whose column 0 is not set, one Adjacent and one Overlap score per row. SoD's
//! pack holds what SoD's tables add to AB's: the templates after AB's (AB's must be a prefix), the
//! `objects.txt` lines inserted or changed (a changed line keeps its picture, class and subclass),
//! the obstacles if they differ. A data quirk's fix is an override gated by its flag, from the
//! gap-fill (8XM8's ids, RMG-QUIRK-22). Each `objects.txt` line carries its picture's `.msk` as
//! `msk_load` 0x514610 finds it (E14 T4b): the footprint and the colour mask.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_formats::text::TextTable;

use crate::gapfill::{GapFill, RmgZoneIdsFix};
use crate::quote;

/// One archive's three tables.
#[derive(Debug, Clone, Default)]
pub struct Files {
    /// `Rmg.txt`.
    pub rmg: TextTable,
    /// `Objects.txt` (one field per record: the line).
    pub objects: TextTable,
    /// `Rand_trn.txt`.
    pub rand_trn: TextTable,
}

/// The executable's constants the generator's constructor reads (`rmg_generator_create`
/// 0x537B10; E14 T2c): they go into SoD's pack as `[generator]`.
#[derive(Debug, Clone, Default)]
pub struct Constants {
    /// Per hero id, its record's (the hero table 0x679DD0) bytes +0x38 (RoE's), +0x39 (the
    /// expansions') and +0x3A (a campaign hero) set.
    pub heroes: Vec<[bool; 3]>,
    /// The per-map limit pairs (0x640718): object type and limit, in the table's order.
    pub map_limits: Vec<(u8, i32)>,
    /// The per-zone limit pairs (0x640808).
    pub zone_limits: Vec<(u8, i32)>,
    /// Step 1's cosines and sines (0x682500, 0x682600) in ten-thousandths (E14 T3c).
    pub layout_cos: Vec<i32>,
    /// The sines.
    pub layout_sin: Vec<i32>,
    /// Per terrain its four town types (0x682450).
    pub terrain_towns: Vec<[i32; 4]>,
    /// Per town type its native terrain (0x6408C8).
    pub native_terrains: Vec<i32>,
    /// The terrain painter's picture sets, dirt to water (`terrain_picture_sets` 0x642BD8; E14
    /// T3e).
    pub picture_sets: Vec<h3_formats::exe::PictureSetData>,
    /// Rock's pictures: shape and variant bytes (`rock_picture_shapes` 0x6424A8).
    pub rock_pictures: Vec<(u8, [bool; 2])>,
    /// The object settings by class (`object_settings_init` 0x41B500; E14 T4b).
    pub object_settings: Vec<h3_formats::exe::ObjectSettingsData>,
    /// The connections' guard tables by monster strength 0 to 5 (0x6823F0, 0x682408, 0x682420,
    /// 0x682438: the low and high thresholds, the low and high factors; E14 T4d2).
    pub guard_tables:
        [[i32; h3_formats::exe::RMG_GUARD_STRENGTHS]; h3_formats::exe::RMG_GUARD_TABLES],
    /// The object generators and their methods' constants (`rmg_object_generators_create`
    /// 0x538B10; E14 T5c).
    pub generators: h3_formats::exe::RmgGeneratorData,
    /// The writer's texts, a generated map's name and description's (`rmg_write_header`
    /// 0x549CB0; E14 T7c1).
    pub texts: h3_formats::exe::RmgTextData,
}

/// A picture's `.msk` as `msk_load` 0x514610 keeps it for a template: the width and height in
/// cells (bytes 0 and 1) and the colour mask (bytes 2 to 7; the shadow mask after it is not
/// kept).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Msk {
    /// Byte 0.
    pub width: u8,
    /// Byte 1.
    pub height: u8,
    /// Bytes 2 to 7: bit `i` of the game's 48-bit set is bit `i % 8` of byte `i / 8`.
    pub colour: [u8; 6],
}

/// The bytes `msk_load` reads of a `.msk`: width, height and two masks of six.
const MSK_BYTES: usize = 14;

impl Msk {
    /// Reads a `.msk`.
    ///
    /// # Errors
    ///
    /// A file shorter than the 14 bytes the game reads.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        match bytes {
            [width, height, c0, c1, c2, c3, c4, c5, ..] if bytes.len() >= MSK_BYTES => Ok(Self {
                width: *width,
                height: *height,
                colour: [*c0, *c1, *c2, *c3, *c4, *c5],
            }),
            _ => Err(format!(
                "{} bytes, not the {MSK_BYTES} msk_load reads",
                bytes.len()
            )),
        }
    }

    /// Whether mark `k` of the colour mask is set: the cell `k % 8` columns left of and `k / 8`
    /// rows above the anchor, the game's bit 47 − `k` (the passability text's character `k` is
    /// bit 47 − `k` of its set too, survey §2.1).
    fn coloured(&self, k: usize) -> bool {
        let bit = 47 - k;
        self.colour[bit / 8] >> (bit % 8) & 1 == 1
    }

    /// The colour mask as 48 marks in the passability's order.
    fn marks(&self) -> String {
        (0..48)
            .map(|k| if self.coloured(k) { '1' } else { '0' })
            .collect()
    }
}

/// The name `msk_load` asks the archives for: the picture's name from its last `.` replaced by
/// `.msk` (`.msk` appended without one), lower case (the archives compare names ignoring case).
fn msk_name(picture: &str) -> String {
    let stem = picture.rfind('.').map_or(picture, |dot| &picture[..dot]);
    format!("{stem}.msk").to_ascii_lowercase()
}

/// A table as runs of equal entries, each with its count, in order.
fn runs<T: PartialEq + Copy>(items: &[T]) -> Vec<(T, usize)> {
    let mut out: Vec<(T, usize)> = Vec::new();
    for &item in items {
        match out.last_mut() {
            Some((last, count)) if *last == item => *count += 1,
            _ => out.push((item, 1)),
        }
    }
    out
}

/// The painter's `picture_sets` and `rock_pictures` lines.
fn picture_lines(c: &Constants) -> String {
    let sets = c
        .picture_sets
        .iter()
        .map(|set| {
            let pictures = runs(&set.pictures)
                .iter()
                .map(|((shape, flag), n)| format!("[{shape}, {}, {n}]", u8::from(*flag)))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "  {{ through_dirt = {}, land = {}, share = {}, pictures = [{pictures}] }},\n",
                set.through_dirt, set.land, set.share
            )
        })
        .collect::<String>();
    let rock = runs(&c.rock_pictures)
        .iter()
        .map(|((shape, [a, b]), n)| format!("[{shape}, {}, {}, {n}]", u8::from(*a), u8::from(*b)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "# The terrain painter's picture sets (terrain_picture_sets 0x642BD8, their initializers' \
         arguments\n# and tables; E14 T3e), dirt to lava and water: byte +4 (meets the others \
         through dirt), byte +5\n# (land), the flagged pictures' share in percent, the pictures \
         in their table's order as runs of\n# shape, flag and count; rock's pictures \
         (rock_picture_shapes 0x6424A8) as runs of shape, its two\n# variant bytes and count.\n\
         picture_sets = [\n{sets}]\nrock_pictures = [{rock}]\n"
    )
}

/// The tables of both archives and the executable's constants.
#[derive(Debug, Clone, Default)]
pub struct Tables {
    /// `H3ab_bmp.lod`'s.
    pub ab: Files,
    /// `H3bitmap.lod`'s (the ones the game reads).
    pub sod: Files,
    /// `Heroes3.exe`'s.
    pub constants: Constants,
    /// The sprite archives' `.msk` files by lower-case name, each from the first archive of the
    /// game's sprite search list that holds it: `H3sprite.lod`, then `H3ab_spr.lod`
    /// (`sprite_archive_find` 0x55CF50, which `msk_load` calls; `docs/epics/E17-design.md` §3.1).
    pub masks: BTreeMap<String, Msk>,
}

/// The object settings' lines: four mark strings by class, the class groups that are not their
/// own class as pairs in class order.
fn settings_lines(c: &Constants) -> String {
    let marks = |flag: fn(&h3_formats::exe::ObjectSettingsData) -> bool| -> String {
        c.object_settings
            .iter()
            .map(|o| if flag(o) { '1' } else { '0' })
            .collect()
    };
    let groups = c
        .object_settings
        .iter()
        .enumerate()
        .filter(|(class, o)| usize::from(o.class_group) != *class)
        .map(|(class, o)| format!("[{class}, {}]", o.class_group))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "# The object settings by class (object_settings_init 0x41B500; E14 T4b), one mark per \
         class from 0:
# +0x0 (visited from a neighbouring tile, not entered), +0x1 (entered from \
         above), +0x2
# (removable), +0xC (a decoration: the writer writes its objects first, \
         E14 T7c1); the classes
# whose +0x8, the class their templates are filed among (rmg_objects_read \
         0x536200), is not
# their own, as class and group.
\
         object_not_entered = \"{}\"\nobject_from_above = \"{}\"\nobject_removable = \"{}\"\n\
         object_decoration = \"{}\"\nobject_class_groups = [{groups}]\n",
        marks(|o| o.not_entered),
        marks(|o| o.from_above),
        marks(|o| o.removable),
        marks(|o| o.decoration),
    )
}

/// The connections' guard tables' lines, each named with its address.
fn guard_lines(c: &Constants) -> String {
    let [low, high, factor_low, factor_high] = c
        .guard_tables
        .map(|t| t.iter().map(i32::to_string).collect::<Vec<_>>().join(", "));
    format!(
        "# The connections' guard value tables by monster strength 0 to 5 (RMG-CON-018; E14 T4d2): \
         the low\n# and high thresholds (rmg_guard_threshold_low 0x6823F0, rmg_guard_threshold_high \
         0x682408) and\n# their factors (rmg_guard_factor_low 0x682420, rmg_guard_factor_high \
         0x682438).\nguard_threshold_low = [{low}]\nguard_threshold_high = [{high}]\n\
         guard_factor_low = [{factor_low}]\nguard_factor_high = [{factor_high}]\n"
    )
}

/// The object generators' lines (E14 T5c): one per generator in order, its kind's own fields
/// named; then their methods' constants, each named with its address.
fn object_generator_lines(c: &Constants) -> String {
    use h3_formats::exe::RmgGeneratorKind as K;
    let g = &c.generators;
    let list =
        |v: &[i32]| -> String { v.iter().map(i32::to_string).collect::<Vec<_>>().join(", ") };
    let mut out = String::from(
        "# The object generators in their order (rmg_object_generators_create 0x538B10 and its \
         constructors,\n# read by running their code; E14 T5c): the kind (its vtable), the \
         object type, the subtype\n# (none: per tent or seer hut prototype or dwelling \
         subtype), the value (-1: computed), the density\n# and the kind's own: the amount, the \
         scroll's level, the spells' levels and schools. A creature\n# reward stands for one per \
         creature.\nobject_generators = [\n",
    );
    for r in &g.generators {
        let subtype = r
            .subtype
            .map(|s| format!(", subtype = {s}"))
            .unwrap_or_default();
        let own = match r.kind {
            K::Experience | K::Gold | K::Prison | K::SeerExperience | K::SeerGold => {
                format!(", amount = {}", r.extra[0])
            }
            K::Scroll => format!(", level = {}", r.extra[0]),
            K::Spells => format!(
                ", levels = [{}, {}], schools = {}",
                r.extra[0], r.extra[1], r.extra[2]
            ),
            _ => String::new(),
        };
        let _ = writeln!(
            out,
            "  {{ kind = \"{}\", type = {}{subtype}, value = {}, density = {}{own} }},",
            r.kind.name(),
            r.object_type,
            r.value,
            r.density,
        );
    }
    let _ = write!(
        out,
        "]\n# A creature reward's budget by creature level (rmg_creature_reward_budget 0x6824E0), \
         its count's\n# rounding thresholds (rmg_creature_generator_init 0x5342A1, 0x5342CB, \
         0x5342EF), the seer huts'\n# creature reward offset (rmg_seer_creature_value 0x534B70); \
         RoE's and the expansions' creature\n# ids the creature rewards walk (0x538BBC, \
         0x53A4CE), dwelling subtypes (0x539786) and heroes a\n# prison draws among \
         (rmg_hero_draw 0x54B112); the creature of each dwelling subtype\n# \
         (dwelling_creatures 0x63D570).\nreward_budget = [{}]\nreward_rounding = [{}]\n\
         seer_reward_offset = {}\nreward_creatures = [{}]\ndwelling_subtypes = [{}]\n\
         prison_heroes = [{}]\ndwelling_creatures = [{}]\n",
        list(&g.budget),
        list(&g.rounding),
        g.seer_offset,
        list(&g.reward_creatures),
        list(&g.dwelling_subtypes),
        list(&g.prison_heroes),
        list(&g.dwelling_creatures),
    );
    out
}

/// The writer's texts' lines (E14 T7c1), each a TOML basic string (the texts are printable ASCII,
/// [`h3_formats::exe::PeImage::c_string`]).
fn text_lines(t: &h3_formats::exe::RmgTextData) -> String {
    let list =
        |v: &[String]| -> String { v.iter().map(|t| quote(t)).collect::<Vec<_>>().join(", ") };
    format!(
        "# The writer's texts (rmg_write_header 0x549CB0; E14 T7c1): the map's name (0x682900);\n\
         # the description's c_sprintf format (0x68286C) and the suffixes its version appends \
         (0x68282C,\n# 0x68283C, 0x682854); per colour the text before its name (0x66032C), \
         after a human colour's\n# (0x682820) and before its town choice's (0x68280C); the \
         colours' (rmg_colour_names 0x68270C),\n# town types' (rmg_town_names 0x68272C) and \
         water settings' names (rmg_water_names 0x682700).\nmap_name = {}\n\
         description = {}\ndescription_versions = [{}]\ndescription_separator = {}\n\
         description_human = {}\ndescription_town_choice = {}\ncolour_names = [{}]\n\
         town_names = [{}]\nwater_names = [{}]\n",
        quote(&t.name),
        quote(&t.description),
        list(&t.versions),
        quote(&t.separator),
        quote(&t.human),
        quote(&t.town_choice),
        list(&t.colours),
        list(&t.towns),
        list(&t.waters),
    )
}

/// SoD's pack's `[generator]`: the constants as mark strings by hero id and pairs in order.
fn generator_section(c: &Constants) -> String {
    let marks = |k: usize| -> String {
        c.heroes
            .iter()
            .map(|h| if h[k] { '1' } else { '0' })
            .collect()
    };
    let pairs = |p: &[(u8, i32)]| -> String {
        p.iter()
            .map(|(t, l)| format!("[{t}, {l}]"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let list =
        |v: &[i32]| -> String { v.iter().map(i32::to_string).collect::<Vec<_>>().join(", ") };
    let rows = c
        .terrain_towns
        .iter()
        .map(|row| format!("[{}]", list(row)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "\n# The generator's constants, read from Heroes3.exe (rmg_generator_create 0x537B10; \
         ADR-0029 point 5):\n# the hero table 0x679DD0's bytes +0x38 (RoE's heroes), +0x39 (the \
         expansions') and +0x3A (campaign\n# heroes) by hero id; the limit pairs by object type \
         per map (0x640718) and per zone\n# (0x640808), object type and limit in the tables' \
         order;\n# step 1's layout points (rmg_layout_cos 0x682500, rmg_layout_sin 0x682600) in \
         ten-thousandths, the\n# doubles nearest them; per terrain, dirt to lava and water, its \
         four town types (rmg_terrain_towns\n# 0x682450); per town type its native terrain \
         (rmg_town_native_terrain 0x6408C8; E14 T3c).\n[generator]\nheroes_roe = \"{}\"\n\
         heroes_expansions = \"{}\"\nheroes_campaign = \"{}\"\nmap_limits = [{}]\n\
         zone_limits = [{}]\nlayout_cos = [{}]\nlayout_sin = [{}]\nterrain_towns = [{}]\n\
         native_terrains = [{}]\n{}{}{}{}{}",
        marks(0),
        marks(1),
        marks(2),
        pairs(&c.map_limits),
        pairs(&c.zone_limits),
        list(&c.layout_cos),
        list(&c.layout_sin),
        rows,
        list(&c.native_terrains),
        picture_lines(c),
        settings_lines(c),
        guard_lines(c),
        object_generator_lines(c),
        text_lines(&c.texts),
    )
}

/// The header rows of `rmg.txt` and `rand_trn.txt`, never read.
const HEADER_ROWS: usize = 3;
/// A zone row's least cell count and a connection row's (RMG-TPL-001).
const ZONE_CELLS: usize = 76;
const CONNECTION_CELLS: usize = 85;
/// A template line's fields in `objects.txt`.
const OBJECT_FIELDS: usize = 9;

/// Whether a cell is set: present, not empty, not beginning with a space.
fn set(row: &[String], col: usize) -> bool {
    row.get(col)
        .is_some_and(|c| !c.is_empty() && !c.starts_with(' '))
}

/// A cell as the C runtime's `atoi` reads it: leading white space, a sign, the digits up to the
/// first other character; an empty or missing cell 0. A number outside `i32` is refused (the
/// tables hold none; what `c_atoi` makes of one is not read).
fn atoi(row: &[String], col: usize) -> Result<i32, String> {
    let cell = row.get(col).map_or("", String::as_str);
    let text = cell.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let mut value = 0i64;
    for d in digits.bytes().take_while(u8::is_ascii_digit) {
        value = value * 10 + i64::from(d - b'0');
        if value > i64::from(i32::MAX) + 1 {
            return Err(format!("cell `{cell}` is outside i32"));
        }
    }
    let value = if negative { -value } else { value };
    i32::try_from(value).map_err(|_| format!("cell `{cell}` is outside i32"))
}

fn atois<const N: usize>(row: &[String], first: usize) -> Result<[i32; N], String> {
    let mut out = [0; N];
    for (k, v) in out.iter_mut().enumerate() {
        *v = atoi(row, first + k)?;
    }
    Ok(out)
}

fn list(values: &[i32]) -> String {
    let items: Vec<String> = values.iter().map(i32::to_string).collect();
    format!("[{}]", items.join(", "))
}

/// The set-ness of `n` cells from `first` as a mark string.
fn marks(row: &[String], first: usize, n: usize) -> String {
    (first..first + n)
        .map(|c| if set(row, c) { '1' } else { '0' })
        .collect()
}

/// A zone row as an inline table (RMG-TPL-002).
// rule: RMG-TPL-002
fn zone(row: &[String]) -> Result<String, String> {
    let kind = (4..=7)
        .rev()
        .find(|&c| set(row, c))
        .map_or("treasure", |c| {
            ["human_start", "computer_start", "treasure", "junction"][c - 4]
        });
    let strength = match row
        .get(55)
        .and_then(|c| c.chars().next())
        .map(|c| c.to_ascii_lowercase())
    {
        Some('n') => "none",
        Some('w') => "weak",
        Some('s') => "strong",
        _ => "average",
    };
    let bands: [[i32; 3]; 3] = [atois(row, 67)?, atois(row, 70)?, atois(row, 73)?];
    let bands: Vec<String> = bands.iter().map(|b| list(b)).collect();
    Ok(format!(
        "{{ id = {}, kind = \"{kind}\", base_size = {}, humans = {}, players = {}, ownership = {}, \
         player_towns = {}, neutral_towns = {}, same_type = {}, town_types = \"{}\", mines = {}, \
         mine_density = {}, terrain_match = {}, terrains = \"{}\", strength = \"{strength}\", \
         monster_match = {}, neutral_monsters = {}, monster_towns = \"{}\", treasure = [{}] }}",
        atoi(row, 3)?,
        atoi(row, 8)?,
        list(&atois::<2>(row, 9)?),
        list(&atois::<2>(row, 11)?),
        atoi(row, 13)?,
        list(&atois::<4>(row, 14)?),
        list(&atois::<4>(row, 18)?),
        set(row, 22),
        marks(row, 23, 9),
        list(&atois::<7>(row, 32)?),
        list(&atois::<7>(row, 39)?),
        set(row, 46),
        marks(row, 47, 8),
        set(row, 56),
        set(row, 57),
        marks(row, 58, 9),
        bands.join(", "),
    ))
}

/// A connection row as an inline table, with its first zone's id.
fn connection(row: &[String], first: i32) -> Result<String, String> {
    Ok(format!(
        "{{ zones = [{first}, {}], value = {}, wide = {}, border_guard = {}, humans = {}, players \
         = {} }}",
        atoi(row, 77)?,
        atoi(row, 78)?,
        set(row, 79),
        set(row, 80),
        list(&atois::<2>(row, 81)?),
        list(&atois::<2>(row, 83)?),
    ))
}

/// A template of `rmg.txt`: its `[[template]]` block and its connections whose first zone is a
/// decimal (`c_atoi` reads its integer part): each one's index and second zone.
struct Template {
    name: String,
    block: String,
    decimal_first_zones: Vec<(usize, i32)>,
}

/// `rmg.txt`'s templates in row order (RMG-TPL-001, -002).
// rule: RMG-TPL-001
fn templates(table: &TextTable) -> Result<Vec<Template>, String> {
    struct Building {
        name: String,
        head: String,
        zones: Vec<String>,
        connections: Vec<String>,
        decimals: Vec<(usize, i32)>,
    }
    let finish = |b: Building| {
        let mut block = b.head;
        for (key, rows) in [("zones", &b.zones), ("connections", &b.connections)] {
            let _ = writeln!(block, "{key} = [");
            for r in rows {
                let _ = writeln!(block, "  {r},");
            }
            block.push_str("]\n");
        }
        Template {
            name: b.name,
            block,
            decimal_first_zones: b.decimals,
        }
    };
    let mut out = Vec::new();
    let mut current: Option<Building> = None;
    for (n, row) in table.records.iter().enumerate().skip(HEADER_ROWS) {
        let line = n + 1;
        let err = |e: String| format!("Rmg.txt row {line}: {e}");
        if row.len() >= 2 && set(row, 0) {
            if let Some(done) = current.take() {
                out.push(finish(done));
            }
            current = Some(Building {
                name: row[0].clone(),
                head: format!(
                    "[[template]]\nname = {}\nsizes = {}\n",
                    quote(&row[0]),
                    list(&[atoi(row, 1).map_err(err)?, atoi(row, 2).map_err(err)?])
                ),
                zones: Vec::new(),
                connections: Vec::new(),
                decimals: Vec::new(),
            });
        }
        let is_zone = row.len() >= ZONE_CELLS && set(row, 3);
        let is_connection = row.len() >= CONNECTION_CELLS
            && set(row, 76)
            && row.get(77).is_some_and(|c| !c.is_empty());
        if !is_zone && !is_connection {
            continue;
        }
        let Some(b) = current.as_mut() else {
            return Err(err(String::from(
                "a zone or connection before any template",
            )));
        };
        if is_zone {
            b.zones.push(zone(row).map_err(err)?);
        }
        if is_connection {
            if row[77].contains('.') {
                return Err(err(String::from("a decimal second zone id")));
            }
            if row[76].contains('.') {
                b.decimals
                    .push((b.connections.len(), atoi(row, 77).map_err(err)?));
            }
            b.connections
                .push(connection(row, atoi(row, 76).map_err(err)?).map_err(err)?);
        }
    }
    out.extend(current.map(finish));
    Ok(out)
}

/// An `objects.txt` line: its identity (picture, class, subclass) and its fields as TOML.
#[derive(Clone, PartialEq, Eq)]
struct ObjectLine {
    identity: (String, String, String),
    fields: String,
}

/// What the `.msk` lookups of a table found: lines with their own, lines with `default.msk`, and
/// per class the lines whose passability text blocks a cell without a body pixel (which the
/// generator then treats as passable, survey §2.1).
#[derive(Default)]
struct MskCounts {
    own: usize,
    default: usize,
    unpainted: BTreeMap<u32, usize>,
}

impl MskCounts {
    fn report(&self) -> String {
        let unpainted = self
            .unpainted
            .iter()
            .map(|(class, n)| format!("{n} of class {class}"))
            .collect::<Vec<_>>();
        format!(
            "{} with their own .msk, {} with default.msk, {} blocking a cell without a body pixel{}",
            self.own,
            self.default,
            self.unpainted.values().sum::<usize>(),
            if unpainted.is_empty() {
                String::new()
            } else {
                format!(" ({})", unpainted.join(", "))
            }
        )
    }
}

/// `objects.txt`'s template lines in file order: the count line, then that many lines, each with
/// its picture's `.msk` from `masks` (`default.msk` when they lack it).
fn objects(
    table: &TextTable,
    masks: &BTreeMap<String, Msk>,
    counts: &mut MskCounts,
) -> Result<Vec<ObjectLine>, String> {
    let line = |n: usize| {
        table
            .records
            .get(n)
            .and_then(|r| r.first())
            .map(String::as_str)
    };
    let count: usize = line(0)
        .and_then(|c| c.trim().parse().ok())
        .ok_or("Objects.txt: no count line")?;
    (1..=count)
        .map(|n| {
            let text = line(n).ok_or_else(|| format!("Objects.txt: {count} lines expected"))?;
            let f: Vec<&str> = text.split(' ').collect();
            if f.len() != OBJECT_FIELDS {
                return Err(format!("Objects.txt line {}: `{text}`", n + 1));
            }
            let numbers: Result<Vec<u32>, _> = f[5..].iter().map(|x| x.parse::<u32>()).collect();
            let numbers = numbers.map_err(|e| format!("Objects.txt line {}: {e}", n + 1))?;
            let msk = match masks.get(&msk_name(f[0])) {
                Some(msk) => {
                    counts.own += 1;
                    msk
                }
                None => {
                    counts.default += 1;
                    masks
                        .get("default.msk")
                        .ok_or_else(|| format!("no {} and no default.msk", msk_name(f[0])))?
                }
            };
            let unpainted = f[1]
                .bytes()
                .take(48)
                .enumerate()
                .any(|(k, c)| c == b'0' && !msk.coloured(k));
            if unpainted {
                *counts.unpainted.entry(numbers[0]).or_default() += 1;
            }
            Ok(ObjectLine {
                identity: (f[0].to_owned(), f[5].to_owned(), f[6].to_owned()),
                fields: format!(
                    "picture = {}, passability = \"{}\", actions = \"{}\", editor_terrains = \
                     \"{}\", terrains = \"{}\", class = {}, subclass = {}, group = {}, overlay = {}, \
                     width = {}, height = {}, colour = \"{}\"",
                    quote(f[0]),
                    f[1],
                    f[2],
                    f[3],
                    f[4],
                    numbers[0],
                    numbers[1],
                    numbers[2],
                    numbers[3],
                    msk.width,
                    msk.height,
                    msk.marks()
                ),
            })
        })
        .collect()
}

/// `rand_trn.txt`'s obstacle rows (RMG-TPL-006) as `[[obstacle]]` blocks.
// rule: RMG-TPL-006
fn obstacles(table: &TextTable) -> Result<Vec<String>, String> {
    let rows: Vec<&Vec<String>> = table
        .records
        .iter()
        .skip(HEADER_ROWS)
        .take_while(|r| set(r, 0))
        .collect();
    let n = rows.len();
    rows.iter()
        .enumerate()
        .map(|(k, row)| {
            let err = |e: String| format!("Rand_trn.txt row {}: {e}", k + HEADER_ROWS + 1);
            let scores = |first: usize| -> Result<Vec<i32>, String> {
                (first..first + n)
                    .map(|c| atoi(row, c).map_err(err))
                    .collect()
            };
            Ok(format!(
                "[[obstacle]]\ntype = {}\nsubtype = {}\nterrain = {}\nmodifiers = {}\nadjacent = \
                 {}\noverlap = {}\n",
                atoi(row, 3).map_err(err)?,
                atoi(row, 4).map_err(err)?,
                atoi(row, 6).map_err(err)?,
                list(&atois::<9>(row, 7).map_err(err)?),
                list(&scores(16)?),
                list(&scores(16 + n)?),
            ))
        })
        .collect()
}

/// The gated overrides of a data quirk's zone ids (RMG-QUIRK-22): the template named once in
/// `templates`, its connections whose first zone is a decimal in row order, one fixed first zone
/// each.
fn zone_id_overrides(templates: &[Template], fix: &RmgZoneIdsFix) -> Result<String, String> {
    let mut found = templates
        .iter()
        .enumerate()
        .filter(|(_, t)| t.name == fix.template);
    let (Some((index, template)), None) = (found.next(), found.next()) else {
        return Err(format!(
            "gap-fill {}: template `{}` is not in the table once",
            fix.quirk, fix.template
        ));
    };
    if template.decimal_first_zones.len() != fix.first_zones.len() {
        return Err(format!(
            "gap-fill {}: template `{}` has {} decimal first zones, the fix {}",
            fix.quirk,
            fix.template,
            template.decimal_first_zones.len(),
            fix.first_zones.len()
        ));
    }
    let mut out = String::new();
    for (&(connection, second), &first) in template.decimal_first_zones.iter().zip(&fix.first_zones)
    {
        let _ = write!(
            out,
            "[[connection_override]]          # {}: {}'s first zone as the series continues\n\
             template = {index}\nconnection = {connection}\nfixes = {}\nzones = [{first}, \
             {second}]\n\n",
            fix.quirk,
            fix.template,
            quote(&fix.flag),
        );
    }
    Ok(out)
}

/// `objects.txt` lines, each at a line of AB's table (inserted before it, or replacing it).
type Edits = Vec<(usize, ObjectLine)>;

/// What SoD's `objects.txt` adds to AB's: each SoD line equal to the next AB line is kept; one
/// with that line's picture, class and subclass replaces it; any other is inserted before it.
/// Every AB line must be kept or replaced.
fn object_edits(ab: &[ObjectLine], sod: &[ObjectLine]) -> Result<(Edits, Edits), String> {
    let mut inserts = Vec::new();
    let mut changes = Vec::new();
    let mut i = 0;
    for line in sod {
        match ab.get(i) {
            Some(old) if old == line => i += 1,
            Some(old) if old.identity == line.identity => {
                changes.push((i, line.clone()));
                i += 1;
            }
            _ => inserts.push((i, line.clone())),
        }
    }
    if i != ab.len() {
        return Err(format!("SoD's Objects.txt drops AB's line {}", i + 2));
    }
    Ok((inserts, changes))
}

/// The header of a harvested `rmg.toml`: its archive and what it holds (one comment line each).
fn header(archive: &str, holds: &str) -> String {
    format!(
        "# Harvested by h3-harvest from {archive}'s Rmg.txt, Objects.txt and Rand_trn.txt:\n# {holds}.\n\
         # Do not edit by hand (packs/README.md). Format: packs/README.md, \"The map generator's\n\
         # tables\"; parsed by h3-pack-rmg (ADR-0029 point 5).\n\n"
    )
}

/// Harvests `ab/rmg.toml` and `sod/rmg.toml`; `report` gets two lines of counts.
///
/// # Errors
///
/// A table that does not read as survey §3.1 describes; SoD's tables not extending AB's (its
/// templates after AB's, every AB line of `objects.txt` kept or changed); a picture without its
/// `.msk` when the archives lack `default.msk`; a gap-fill fix that does not match its template.
pub fn harvest_rmg(
    tables: &Tables,
    gap: &GapFill,
    report: &mut Vec<String>,
) -> Result<Vec<(&'static str, String)>, String> {
    let ab_templates = templates(&tables.ab.rmg)?;
    let sod_templates = templates(&tables.sod.rmg)?;
    let mut ab_masks = MskCounts::default();
    let mut sod_masks = MskCounts::default();
    let ab_objects = objects(&tables.ab.objects, &tables.masks, &mut ab_masks)?;
    let sod_objects = objects(&tables.sod.objects, &tables.masks, &mut sod_masks)?;
    let ab_obstacles = obstacles(&tables.ab.rand_trn)?;
    let sod_obstacles = obstacles(&tables.sod.rand_trn)?;
    let extends = sod_templates.len() >= ab_templates.len()
        && ab_templates
            .iter()
            .zip(&sod_templates)
            .all(|(a, s)| a.block == s.block);
    if !extends {
        return Err(String::from(
            "SoD's Rmg.txt does not begin with AB's templates",
        ));
    }
    let (inserts, changes) = object_edits(&ab_objects, &sod_objects)?;

    let mut ab = header("H3ab_bmp.lod", "AB's three tables as the game reads them");
    ab.push_str("object_templates = [\n");
    for o in &ab_objects {
        let _ = writeln!(ab, "  {{ {} }},", o.fields);
    }
    ab.push_str("]\n");
    for t in &ab_templates {
        ab.push('\n');
        ab.push_str(&t.block);
    }
    ab.push('\n');
    for fix in &gap.data_quirks.rmg_zone_ids {
        ab.push_str(&zone_id_overrides(&ab_templates, fix)?);
    }
    for o in &ab_obstacles {
        ab.push_str(o);
        ab.push('\n');
    }

    let mut sod = header(
        "H3bitmap.lod",
        "what SoD's tables add to AB's (packs/ab/rmg.toml)",
    );
    sod.push_str(
        "# `before` and `line` count the lines of AB's objects.txt from 0 (the count line not \
         counted).\nobject_templates = [\n",
    );
    for (before, o) in &inserts {
        let _ = writeln!(sod, "  {{ before = {before}, {} }},", o.fields);
    }
    sod.push_str("]\nobject_template_overrides = [\n");
    for (line, o) in &changes {
        let _ = writeln!(sod, "  {{ line = {line}, {} }},", o.fields);
    }
    sod.push_str("]\n");
    for t in &sod_templates[ab_templates.len()..] {
        sod.push('\n');
        sod.push_str(&t.block);
    }
    if sod_obstacles != ab_obstacles {
        for o in &sod_obstacles {
            sod.push('\n');
            sod.push_str(o);
        }
    }
    sod.push_str(&generator_section(&tables.constants));
    report.push(format!(
        "rmg: ab {} templates, {} object templates, {} obstacles; sod {} templates more, {} object \
         templates added, {} changed{}",
        ab_templates.len(),
        ab_objects.len(),
        ab_obstacles.len(),
        sod_templates.len() - ab_templates.len(),
        inserts.len(),
        changes.len(),
        if sod_obstacles == ab_obstacles {
            ", the same obstacles"
        } else {
            ", its own obstacles"
        }
    ));
    report.push(format!(
        "rmg: ab's object templates {}; sod's {}",
        ab_masks.report(),
        sod_masks.report()
    ));
    Ok(vec![("ab", ab), ("sod", sod)])
}

#[cfg(test)]
mod tests;
