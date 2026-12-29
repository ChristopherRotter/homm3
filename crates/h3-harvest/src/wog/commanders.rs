//! WoG's Commanders for the `wog` pack (E35 T2c3): the nine classes, what each skill gives, the
//! combined skills, the artifacts' effects, the computer's choices and the 156 names.
//!
//! - **Where the numbers are** (survey `docs/rules/surveys/E35-wog.md` §5.6): in the executable. Its
//!   tables of a skill's five levels, of the experience and of the computer's choices are read
//!   ([`numbers`]); what is a number inside its code is a constant here, with the address of the
//!   instruction ([`START`], [`CLASSES`], [`COMBINED`], [`ARTIFACTS`]). A script of its own checked
//!   each constant at its address, and most against `znpc00.txt`'s popup texts.
//! - **The names** are the tables': `znpc00.txt`'s ([`TEXTS`]: classes, skills, combined skills, spells)
//!   and `znpc01.txt`'s ([`NAMES`], one for each hero; the biographies are not harvested, Q13).
//! - **Not creatures:** the creatures 174 to 182 (183 to 191 for the defender) are where WoG's code
//!   puts a Commander's numbers at a battle's start; their rows are nine times the same placeholder.
//!   Their flags are the class's own, their fight and AI values the ones a Commander has.
//! - **Nothing plays them yet** (`WOG-STUB-3`): `wog.toml` is the file of the context `wog`, which
//!   E35's increments 4 and 5 read.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_formats::exe::{CreatureRecord, PeImage};
use h3_formats::text::TextTable;

use super::creatures::{COMMANDER_COPIES, COMMANDERS, FACTIONS, Tables as Creatures, WOG_COUNT};
use crate::{Row, creature_rows_of, flags, key_of, quote};

/// The texts of the Commanders: a section for each thing, 258 records by CRLF.
pub const TEXTS: &str = "znpc00.txt";
/// The Commanders' names, one record for each hero.
pub const NAMES: &str = "znpc01.txt";

/// The six skills, in the order of every table; magic resistance, the seventh row, rises with power.
pub const SKILLS: usize = 6;
/// A skill's levels above none: Basic to Grandmaster.
pub const GRADES: usize = 5;
/// What a skill gives by its level (`h3era.exe`): seven rows of five, the hit points and the damage
/// in percent.
pub const GRADES_VA: u32 = 0x007A_1B88;
/// The experience of each level (0 to 74).
pub const LEVELS_VA: u32 = 0x007A_1CA8;
/// A Commander's levels: 0 to 74 in the code (0x7696D5), 1 to 75 on the screen.
pub const LEVELS: usize = 75;
/// The computer's choice of the next skill: 18 hero classes by six skills, in percent.
pub const CHOICES_VA: u32 = 0x007A_1E38;

/// The hero classes in the original's order.
pub const HERO_CLASSES: [&str; 18] = [
    "base:knight",
    "base:cleric",
    "base:ranger",
    "base:druid",
    "base:alchemist",
    "base:wizard",
    "base:demoniac",
    "base:heretic",
    "base:death_knight",
    "base:necromancer",
    "base:overlord",
    "base:warlock",
    "base:barbarian",
    "base:battle_mage",
    "base:beastmaster",
    "base:witch",
    "ab:planeswalker",
    "ab:elementalist",
];

/// A new Commander, before any skill: the code that makes one (0x769AFE to 0x769B3A), what each
/// further level adds (0x76970E, 0x769723), the casts (one, and one for each level of magic power:
/// 0x76C19C), the skills it can learn (0x769361) and hiring one (0x76DE4F).
pub const START: [(&str, u32); 13] = [
    ("attack", 5),
    ("defense", 5),
    ("hit_points", 40),
    ("hit_points_per_level", 20),
    ("damage", 12),
    ("damage_per_level", 4),
    ("magic_power", 1),
    ("speed", 4),
    ("magic_resistance", 5),
    ("casts", 1),
    ("casts_per_grade", 1),
    ("skills", 4),
    // From this grade (Master) in both, two skills give their combined one (0x769008).
    ("combined_from_grade", 4),
];
/// What hiring a Commander costs, in gold (0x76DE4F).
pub const HIRE_COST: u32 = 1_000;

/// What a class has of its own: the spell it casts (its number, 0x76C377 to 0x76C47C) and its
/// ability as the pack writes it, with the address it was read at.
pub const CLASSES: [(u16, &str, &str); 9] = [
    (
        37,
        "{ kind = \"hero_experience\", percent = 150 }",
        "0x76968B",
    ),
    (
        27,
        "{ kind = \"first_aid_tents\", count = 1, more = 1, from_level = 2, every = 1 }",
        "0x76B87C",
    ),
    (
        44,
        "{ kind = \"spell_points_returned\", percent = 25, more = 5, from_level = 2, every = 1, most = 90 }",
        "0x76D79A to 0x76D7EC",
    ),
    (
        29,
        "{ kind = \"neutrals_join\", percent = 5, more = 1, from_level = 3, every = 2, most = 20 }",
        "0x76CBD0 to 0x76CBDE",
    ),
    // Undead by its flags; its magic power counts a quarter, at least 1.
    (39, "{ kind = \"magic_power_divided\", by = 4 }", "0x76BF91"),
    (43, "{ kind = \"battle_gold\", percent = 50 }", "0x769A40"),
    (
        46,
        "{ kind = \"ballistas\", count = 1, more = 1, from_level = 4, every = 4 }",
        "0x76B963 to 0x76B96E",
    ),
    (
        53,
        "{ kind = \"hero_primary_skills\", percent = 150 }",
        "0x76C40D, 0x76C449",
    ),
    (
        58,
        "{ kind = \"enemies_leave\", percent = 5, more = 1, from_level = 3, every = 2, most = 20 }",
        "0x76CED8",
    ),
];

/// The combined skills in the order of `znpc00.txt`'s pairs (the code's bits 0 to 14): what each
/// does, and the address it was read at.
pub const COMBINED: [(&str, &str); 15] = [
    ("{ kind = \"defense_reduction\", percent = 50 }", "0x76DAF0"),
    ("{ kind = \"fear\" }", "0x76DA40"),
    ("{ kind = \"highest_damage\" }", "0x76C170"),
    (
        "{ kind = \"flag\", flag = \"no_enemy_retaliation\" }",
        "0x76C239",
    ),
    (
        "{ kind = \"flag\", flag = \"shooter\", without_melee_penalty = true }",
        "0x76C1CB",
    ),
    ("{ kind = \"retaliations\", set = 1000 }", "0x76D667"),
    ("{ kind = \"flag\", flag = \"multi_headed\" }", "0x76C2A8"),
    (
        "{ kind = \"enchanted\", spell = \"base:fire_shield\", mastery = \"expert\" }",
        "0x76D63D",
    ),
    ("{ kind = \"block\", chance = 30 }", "0x76E7CE"),
    ("{ kind = \"flag\", flag = \"strikes_twice\" }", "0x76C272"),
    ("{ kind = \"paralyze\", chance = 50 }", "0x76D996"),
    // The higher of the two; the second is of the average of the nine towns' upgraded creatures of
    // level 7 (100 hit points with SoD's).
    (
        "{ kind = \"regeneration\", percent = 20, percent_of_level_7 = 40 }",
        "era.dll +0x7D948",
    ),
    // Its level divided by the target creature's.
    ("{ kind = \"death_stare\" }", "0x76DBE9 to 0x76DC1F"),
    ("{ kind = \"charge\" }", "0x76DCFA"),
    ("{ kind = \"flag\", flag = \"flying\" }", "0x76C2DE"),
];

/// The artifacts' effects from number 146 on; `more` after each `battles` won battles.
pub const ARTIFACTS: [(&str, &str); 10] = [
    (
        "{ kind = \"skill\", skill = \"attack\", add = 5, more = 1, battles = 6 }",
        "0x769D12",
    ),
    (
        "{ kind = \"skill\", skill = \"hit_points\", percent = 12, more = 1, battles = 1 }",
        "0x769D3D",
    ),
    (
        "{ kind = \"skill\", skill = \"damage\", percent = 12, more = 1, battles = 1 }",
        "0x769D61",
    ),
    ("{ kind = \"survives\" }", "0x76C7E9"),
    (
        "{ kind = \"skill\", skill = \"magic_power\", add = 1, more = 1, battles = 10 }",
        "0x769D80",
    ),
    (
        "{ kind = \"skill\", skill = \"speed\", add = 1, more = 1, battles = 10 }",
        "0x769DA6",
    ),
    // A shot after so many won battles, its penalties gone after so many more; `shooter`: for one
    // who shoots already.
    (
        "{ kind = \"bow\", shooter_after = 5, no_obstacle_penalty_after = 25, no_range_penalty_after = 50, \
         shooter = { no_obstacle_penalty_after = 0, no_range_penalty_after = 25 } }",
        "0x76C20D, 0x76E69F to 0x76E704",
    ),
    (
        "{ kind = \"flags\", flags = [\"breath_attack\", \"dragon\"] }",
        "0x76C30F",
    ),
    (
        "{ kind = \"skill\", skill = \"defense\", add = 5, more = 1, battles = 6 }",
        "0x769DCC",
    ),
    // A skill below this grade counts as if it had it (3.58f adds the two; ERA's fixes plugin).
    (
        "{ kind = \"skills_at_least\", grade = 2 }",
        "game bug fixes extended.dll 0x100031B0",
    ),
];
/// The first of the Commanders' artifacts.
pub const FIRST_ARTIFACT: u16 = 146;

/// The records of `znpc00.txt` that name things: the classes' spells, the pairs of skills (six by
/// six), the skills' lowest level and the classes.
const SPELL_ROWS: usize = 1;
const PAIR_ROWS: usize = 28;
const SKILL_ROWS: usize = 100;
const CLASS_ROWS: usize = 216;

/// The Commanders' tables in the executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbers {
    /// What each skill gives by its grade; the last row is the magic resistance's.
    pub grades: [[u32; GRADES]; SKILLS + 1],
    /// The experience of each level.
    pub levels: Vec<u32>,
    /// The computer's choices by hero class.
    pub choices: [[u32; SKILLS]; HERO_CLASSES.len()],
}

/// `count` numbers of the image from `va` on.
pub(super) fn words(image: &PeImage<'_>, exe: &[u8], va: u32, count: usize) -> Option<Vec<u32>> {
    let start = image.file_offset(va)?;
    let bytes = exe.get(start..start + count * 4)?;
    let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    Some(bytes.chunks_exact(4).map(word).collect())
}

/// The Commanders' tables of `h3era.exe`.
///
/// # Errors
/// No PE image, or a table outside it.
pub fn numbers(exe: &[u8]) -> Result<Numbers, String> {
    let image = PeImage::parse(exe).map_err(|e| format!("h3era.exe: {e}"))?;
    let read = |va: u32, count: usize| {
        words(&image, exe, va, count)
            .ok_or_else(|| format!("h3era.exe: no Commanders' table at {va:#x}"))
    };
    let mut out = Numbers {
        grades: [[0; GRADES]; SKILLS + 1],
        levels: read(LEVELS_VA, LEVELS)?,
        choices: [[0; SKILLS]; HERO_CLASSES.len()],
    };
    let grades = read(GRADES_VA, GRADES * (SKILLS + 1))?;
    for (to, from) in out.grades.iter_mut().zip(grades.chunks_exact(GRADES)) {
        to.copy_from_slice(from);
    }
    let choices = read(CHOICES_VA, SKILLS * HERO_CLASSES.len())?;
    for (to, from) in out.choices.iter_mut().zip(choices.chunks_exact(SKILLS)) {
        to.copy_from_slice(from);
    }
    Ok(out)
}

/// What the Commanders are harvested from.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `znpc00.txt`.
    pub texts: TextTable,
    /// `znpc01.txt`.
    pub names: TextTable,
    /// The executable's tables.
    pub numbers: Numbers,
}

/// The keys the Commanders name, by original number.
#[derive(Debug, Clone, Copy)]
pub struct Keys<'a> {
    /// SoD's heroes.
    pub heroes: &'a BTreeMap<u16, String>,
    /// SoD's spells.
    pub spells: &'a BTreeMap<u16, String>,
    /// WoG's artifacts.
    pub artifacts: &'a BTreeMap<u16, String>,
}

/// Writes the Commanders' tables of `wog.toml`.
///
/// # Errors
/// A table that is not as the oracle's: a missing or differently named text, a creature row or
/// record of a Commander that differs from the others', a number without a key.
pub fn harvest(tables: &Tables, creatures: &Creatures, keys: Keys<'_>) -> Result<String, String> {
    // stub: WOG-STUB-3
    let text = |row: usize, field: usize| -> Result<&str, String> {
        (tables.texts.records.get(row).and_then(|r| r.get(field)))
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .ok_or_else(|| format!("{TEXTS}: no text in record {row}"))
    };
    let key = |of: &BTreeMap<u16, String>, kind: &str, id: u16| {
        of.get(&id)
            .cloned()
            .ok_or_else(|| format!("the Commanders' {kind} {id} is in no pack"))
    };
    let count = creatures.sod_records.len() + WOG_COUNT;
    let rows = creature_rows_of(&creatures.wog, count)
        .map_err(|e| format!("{}: {e}", super::creatures::TABLE))?;
    let mut out = String::new();
    let skills = skills(&text)?;
    start(&mut out, tables, &rows)?;
    for (i, (skill, name)) in skills.iter().enumerate() {
        // The hit points and the damage grow by a share, the others by a number.
        let by = if matches!(i, 2 | 3) { "percent" } else { "add" };
        let _ = write!(
            out,
            "\n[[commander_skill]]\nid = \"{skill}\"\nname = {}\n{by} = {:?}\n",
            quote(name),
            tables.numbers.grades[i]
        );
        if i == 4 {
            let _ = writeln!(
                out,
                "magic_resistance = {:?}",
                tables.numbers.grades[SKILLS]
            );
        }
    }
    let mut pairs = (0..SKILLS).flat_map(|i| (i + 1..SKILLS).map(move |j| (i, j)));
    for ((effect, at), (i, j)) in COMBINED.iter().zip(&mut pairs) {
        let row = PAIR_ROWS + SKILLS * i + j;
        let of = format!(" ({} + {})", skills[i].1, skills[j].1);
        let name = text(row, 1)?
            .strip_suffix(&of)
            .ok_or_else(|| format!("{TEXTS}: record {row} is not the skill of{of}"))?;
        let _ = write!(
            out,
            "\n[[commander_combined_skill]]\nid = \"{}\"\nname = {}\nskills = [\"{}\", \"{}\"]\n\
             effect = {effect}  # {at}\n",
            key_of(name),
            quote(name),
            skills[i].0,
            skills[j].0
        );
    }
    classes(&mut out, &rows, &creatures.records, &text, &|id| {
        key(keys.spells, "spell", id)
    })?;
    for (id, (effect, at)) in (FIRST_ARTIFACT..).zip(ARTIFACTS) {
        let _ = write!(
            out,
            "\n[[commander_artifact]]\nartifact = \"{}\"  # original id {id}\neffect = {effect}  # {at}\n",
            key(keys.artifacts, "artifact", id)?
        );
    }
    for (class, weights) in HERO_CLASSES.iter().zip(&tables.numbers.choices) {
        let _ = write!(
            out,
            "\n[[commander_choice]]\nhero_class = \"{class}\"\nweights = {weights:?}\n"
        );
    }
    out.push_str("\n[commander_names]\n");
    if tables.names.records.len() != keys.heroes.len() {
        return Err(format!(
            "{NAMES}: {} names for {} heroes",
            tables.names.records.len(),
            keys.heroes.len()
        ));
    }
    for (id, record) in (0_u16..).zip(&tables.names.records) {
        let name = record.first().map_or("", |n| n.trim());
        if name.is_empty() {
            return Err(format!("{NAMES}: no name for the hero {id}"));
        }
        let hero = key(keys.heroes, "hero", id)?;
        let _ = writeln!(out, "\"{hero}\" = {}", quote(name));
    }
    Ok(out)
}

/// The skills' keys and names, from the texts of their lowest level ("No Attack Skill […]").
fn skills<'a>(
    text: &impl Fn(usize, usize) -> Result<&'a str, String>,
) -> Result<Vec<(String, String)>, String> {
    (0..SKILLS)
        .map(|i| {
            let row = SKILL_ROWS + SKILLS * i;
            let name = text(row, 1)?
                .strip_prefix("No ")
                .and_then(|t| t.split_once(" Skill"))
                .map(|(name, _)| name)
                .ok_or_else(|| format!("{TEXTS}: record {row} is not a skill's lowest level"))?;
            Ok((key_of(name), name.to_owned()))
        })
        .collect()
}

/// Writes what every Commander has.
fn start(out: &mut String, tables: &Tables, rows: &[Row]) -> Result<(), String> {
    out.push_str("\n[commander]\n");
    for (name, value) in START {
        let _ = writeln!(out, "{name} = {value}");
    }
    let _ = writeln!(out, "hire_cost = {{ \"base:gold\" = {HIRE_COST} }}");
    // The rows of the nine and of the defender's nine are one placeholder but for the name.
    let values = |row: &Row| (row.fight_value, row.ai_value, row.shots);
    let placeholders = &rows[*COMMANDERS.start()..=*COMMANDER_COPIES.end()];
    let first = &placeholders[0];
    if let Some(i) = (placeholders.iter()).position(|row| values(row) != values(first)) {
        return Err(format!(
            "creature {} `{}` has other values than the Commanders before it",
            COMMANDERS.start() + i,
            placeholders[i].name
        ));
    }
    let _ = write!(
        out,
        "fight_value = {}\nai_value = {}\nshots = {}\nlevels = [\n",
        first.fight_value, first.ai_value, first.shots
    );
    for line in tables.numbers.levels.chunks(10) {
        let line: Vec<String> = line.iter().map(u32::to_string).collect();
        let _ = writeln!(out, "    {},", line.join(", "));
    }
    out.push_str("]\n");
    Ok(())
}

/// Writes the nine classes.
fn classes<'a>(
    out: &mut String,
    rows: &[Row],
    records: &[CreatureRecord],
    text: &impl Fn(usize, usize) -> Result<&'a str, String>,
    spell_key: &impl Fn(u16) -> Result<String, String>,
) -> Result<(), String> {
    for (i, id) in COMMANDERS.enumerate() {
        let (spell, ability, at) = CLASSES[i];
        let name = text(CLASS_ROWS + i, 1)?;
        if rows[id].name != name {
            return Err(format!("creature {id} is not the Commander `{name}`"));
        }
        let record = (records.get(id))
            .filter(|r| usize::try_from(r.town) == Ok(i))
            .ok_or_else(|| format!("the Commander `{name}` is of another town than its place"))?;
        let casts = spell_key(spell)?;
        let cast_name = text(SPELL_ROWS + i, 1)?;
        if casts.split_once(':').map(|(_, k)| k) != Some(key_of(cast_name).as_str()) {
            return Err(format!(
                "the Commander `{name}` casts `{cast_name}`, not `{casts}`"
            ));
        }
        // Flying and shooting are its skills' (its record's bits 2 and 4 are cleared at the start).
        let own = flags(record.flags & !6).map_err(|e| format!("creature {id}: {e}"))?;
        let own: Vec<String> = own.iter().map(|f| quote(f)).collect();
        let _ = write!(
            out,
            "\n[[commander_class]]\nid = \"{}\"  # original ids {id} and {}\nname = {}\n\
             faction = \"{}\"\nflags = [{}]\nspell = \"{casts}\"\nability = {ability}  # {at}\n",
            key_of(name),
            id + COMMANDERS.count(),
            quote(name),
            FACTIONS[i],
            own.join(", ")
        );
    }
    Ok(())
}
