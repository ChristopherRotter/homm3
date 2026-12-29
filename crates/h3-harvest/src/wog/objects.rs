//! WoG's adventure map for the `wog` pack (E35 T2c5): the dwellings of its creatures, its creature
//! banks, the monoliths past SoD's channels, its own objects, and what goes with them in `wog.toml`.
//!
//! - **Where the data are** (survey `docs/rules/surveys/E35-wog.md` §5.8): the names in
//!   `zcrgn1.txt` and `zcrbank.txt`, a bank's counts and rewards in `zcrbank.txt`, its creatures and
//!   a dwelling's in the executable ([`numbers`]), the footprints in `zobjcts.txt`, the guards of the
//!   8th level's dwellings in `zdwell8.txt`.
//! - **`adventure.toml`** is the hand-written part ([`HAND`]), then what this module writes: every
//!   object as an object type of `h3-pack-adventure`'s, as SoD's packs write theirs. A bank of SoD's
//!   whose row WoG changed is an override.
//! - **`wog.toml`** has what the adventure part has no term for: the 8th level's dwellings, the two
//!   specialties, the footprints of the objects WoG's own code and scripts play.
//! - **Not built yet:** what the dwellings and the Emissaries' banks do beyond SoD's (`WOG-STUB-5`),
//!   WoG's own objects, each as it is without its option (`WOG-STUB-6`): nothing happens on one of
//!   class 63, a chest is SoD's; the specialties (`WOG-STUB-7`).
//! - **Not written:** another look of an object of SoD's (its class with a further subclass: 33, 38,
//!   41, 49, 90, 95, 100, 103, 113), the decorations and what no script plays: the import's (E35
//!   increment 8), which the survey lists.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_formats::exe::PeImage;
use h3_formats::text::TextTable;

use super::commanders::words;
use crate::{key_of, quote};

/// The hand-written part of `adventure.toml`.
pub const HAND: &str = include_str!("adventure.toml");

/// The creature banks: two rows of heads, then four levels a bank.
pub const BANKS: &str = "zcrbank.txt";
/// SoD's.
pub const SOD_BANKS: &str = "CRBANKS.TXT";
/// The names of the dwellings of class 17, by subclass.
pub const DWELLINGS: &str = "zcrgn1.txt";
/// The guards of the 8th level's dwellings: a head, then two rows a town (creatures, counts).
pub const GUARDS: &str = "zdwell8.txt";
/// The templates of the map's objects, in `Objects.txt`'s format.
pub const TEMPLATES: &str = "zobjcts.txt";

/// The first dwelling of WoG's: a subclass of class 17.
pub const FIRST_DWELLING: usize = 80;
/// WoG's dwellings.
pub const DWELLING_COUNT: usize = 21;
/// The creature of each dwelling, number and length of the write beside its address: entries of
/// WoG's table of data patches.
pub const DWELLINGS_VA: u32 = 0x0078_B0FC;
/// Where the first of them is written: the entry 80 of WoG's own table at 0x803088.
pub const DWELLING_TARGET: u32 = 0x0080_31C8;

/// SoD's creature banks; those before [`SOD_BANKS_BY_SUBCLASS`] are the subclasses of class 16.
pub const SOD_BANK_COUNT: usize = 11;
/// SoD's banks of class 16, by subclass.
pub const SOD_BANKS_BY_SUBCLASS: [&str; 7] = [
    "base:cyclops_stockpile",
    "base:dwarven_treasury",
    "base:griffin_conservatory",
    "base:imp_cache",
    "base:medusa_stores",
    "base:naga_bank",
    "base:dragon_fly_hive",
];
/// All of WoG's banks: SoD's, then its own, the subclasses 11 to 20 of class 16.
pub const BANK_COUNT: usize = 21;
/// The stacks of a bank's guards.
pub const GUARD_STACKS: usize = 5;
/// The guards' creatures of SoD's banks, five a bank up to a −1 (SoD's own table, where WoG's copy
/// table takes it from), and the creature each gives, −1 for none.
pub const SOD_BANK_GUARDS_VA: u32 = 0x0067_02A0;
/// See [`SOD_BANK_GUARDS_VA`].
pub const SOD_BANK_REWARDS_VA: u32 = 0x0067_037C;
/// WoG's code that writes its own banks' into the two tables below, a `mov` a number.
pub const BANK_CODE_VA: u32 = 0x0070_13E7;
/// WoG's tables of all its banks, empty in the file.
pub const BANK_GUARDS_VA: u32 = 0x0080_2ED0;
/// See [`BANK_GUARDS_VA`].
pub const BANK_REWARDS_VA: u32 = 0x007B_8300;
/// The levels of a bank.
const BANK_LEVELS: usize = 4;

/// The creatures of the 8th level, each with the creature of level 7 whose town dwelling offers it.
pub const EIGHTH_VA: u32 = 0x0079_0F58;
/// The 8th level's creatures: one a town of SoD's.
pub const EIGHTH_COUNT: usize = 9;
/// The places of a dwelling's guards.
const PLACES: usize = 7;

/// WoG's two specialties: a record of 31 numbers each, the hero first, the kind and its number at
/// [`SPECIALTY_KIND`].
pub const SPECIALTIES_VA: u32 = 0x0079_C3D8;
/// The length of a record.
pub const SPECIALTY_WORDS: usize = 31;
/// The place of the kind; the number follows it.
pub const SPECIALTY_KIND: usize = 11;
/// The kind of WoG's own specialties, and their numbers' names from 1 on.
const OWN_SPECIALTY: (u32, [&str; 2]) = (8, ["darkness", "any_town"]);

/// The two-way monoliths past SoD's channels: class 45, the subclass its channel.
const MONOLITHS: std::ops::RangeInclusive<usize> = 8..=15;

/// An object of WoG's own: its class and subclasses, its name, the WoGify option that plays it.
#[derive(Debug, Clone, Copy)]
pub struct Own {
    /// The class: WoG's "new objects" 63 or the treasure chests 101.
    pub class: u32,
    /// The subclasses, equal but for the ground they are drawn for.
    pub subclasses: &'static [usize],
    /// The name.
    pub name: &'static str,
    /// The WoGify option it comes with. The Sphinx is only placed by it: WoG's code asks its riddle
    /// always (0x7058A7).
    pub option: u16,
}

const fn own(class: u32, subclasses: &'static [usize], name: &'static str, option: u16) -> Own {
    Own {
        class,
        subclasses,
        name,
        option,
    }
}

/// WoG's own objects: those a script of the oracle's plays (its `!?OB` triggers), the Sphinx and the
/// Power Stones, which WoG's code does. The names are the options' and ERA's
/// (`wog_RMG_CustomizeObjectProperties.json`), the stones' `78 wog - wogify.erm`'s.
pub const OWN: [Own; 30] = [
    own(63, &[2], "Venus' Blessing", 17),
    own(63, &[3], "Mysterious Creature Dwelling", 15),
    own(63, &[8], "Junk Merchant", 108),
    own(63, &[9], "Arcane Tower", 104),
    own(63, &[10, 11, 12, 13], "Sphinx", 141),
    own(63, &[14], "Magic Air Mushroom", 110),
    own(63, &[15], "Death Chamber", 70),
    own(63, &[18], "Magic Water Mushroom", 110),
    own(63, &[20], "Altar of Transformation", 14),
    own(63, &[21], "Summoning Stones", 32),
    own(63, &[22], "Forgotten Shrine", 60),
    own(63, &[23], "Magic Earth Mushroom", 110),
    own(63, &[24], "Alms House", 18),
    own(63, &[29], "Magic Fire Mushroom", 110),
    own(63, &[32], "Battle Academy", 16),
    own(63, &[33], "Palace of Dreams", 11),
    own(63, &[48], "Valhalla's Fountain", 17),
    own(63, &[50], "Living Skull", 12),
    own(63, &[51], "Market of Time", 109),
    own(63, &[52], "Artificer", 26),
    own(63, &[57], "Adventure Cave", 30),
    own(63, &[62], "School of Wizardry", 28),
    own(63, &[65], "Emerald Tower", 44),
    own(63, &[66], "Mirror of the Home-Way", 52),
    own(CHESTS, &[1], "New Treasure Chest", 29),
    own(CHESTS, &[5], "New Treasure Chest 2", 31),
    own(CHESTS, &[7], "Opal of Magic", 196),
    own(CHESTS, &[8], "Ruby of Offense", 196),
    own(CHESTS, &[9], "Sapphire of Defense", 196),
    own(CHESTS, &[10], "Emerald of Speed", 196),
];
/// The class of the treasure chests, whatever the subclass.
const CHESTS: u32 = 101;
/// SoD's treasure chest as the `base` pack has it: how it is visited and what it holds. WoG's code
/// leaves a chest to SoD's until its option switches its number on (0x705BB6).
pub const CHEST: &str = "visit = \"neighbour\"\nfrom_above = true\n\
    chest = { resource = \"base:gold\", gold = [[32, 1000], [32, 1500], [31, 2000]], \
    artifact = [\"treasure\"], full_backpack = 1000, experience_offset = 500 }";
/// An object of class 63 without its option: a visit without effect.
const NOTHING: &str = "visit = \"enter\"\nfrom_above = false\nempty = {}";

/// A creature bank's creatures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    /// Its guards, stack by stack.
    pub guards: Vec<u16>,
    /// The creature it gives.
    pub reward: Option<u16>,
}

/// The map's numbers in the executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbers {
    /// The creature of each of WoG's dwellings.
    pub dwellings: Vec<u16>,
    /// The banks: SoD's, then WoG's.
    pub banks: Vec<Bank>,
    /// The 8th level: its creature and the one of level 7 it is offered with.
    pub eighth: Vec<[u16; 2]>,
    /// The specialties: the hero and the kind.
    pub specialties: Vec<(u16, &'static str)>,
}

/// What the map's part is harvested from.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `zcrbank.txt`.
    pub banks: TextTable,
    /// SoD's `CRBANKS.TXT`.
    pub sod_banks: TextTable,
    /// `zcrgn1.txt`.
    pub dwellings: TextTable,
    /// `zdwell8.txt`.
    pub guards: TextTable,
    /// `zobjcts.txt`, a template a record.
    pub templates: TextTable,
    /// The executable's.
    pub numbers: Numbers,
}

/// The content the map's part names, by original number.
#[derive(Debug, Clone, Copy)]
pub struct Keys<'a> {
    /// SoD's creatures and WoG's.
    pub creatures: &'a BTreeMap<u16, String>,
    /// SoD's heroes.
    pub heroes: &'a BTreeMap<u16, String>,
    /// The resources' names, in the columns' order.
    pub resources: &'a [String],
}

/// The harvested map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objects {
    /// `adventure.toml` below its head: the hand-written part and the object types.
    pub adventure: String,
    /// The map's part of `wog.toml`.
    pub wog: String,
    /// What was not harvested.
    pub report: Vec<String>,
}

/// The map's numbers of `h3era.exe`.
///
/// # Errors
/// No PE image, a table outside it, or a number that is not where the oracle has it.
pub fn numbers(exe: &[u8]) -> Result<Numbers, String> {
    let image = PeImage::parse(exe).map_err(|e| format!("h3era.exe: {e}"))?;
    let read = |va: u32, count: usize, what: &str| {
        words(&image, exe, va, count).ok_or_else(|| format!("h3era.exe: {what} are not there"))
    };
    let mut dwellings = Vec::new();
    let patches = read(DWELLINGS_VA, DWELLING_COUNT * 3, "the dwellings' creatures")?;
    for (target, patch) in (DWELLING_TARGET..).step_by(4).zip(patches.chunks_exact(3)) {
        if patch[0] != target || patch[2] != 4 {
            return Err(format!("h3era.exe: no dwelling is written at {target:#x}"));
        }
        dwellings.push(number(patch[1], "a dwelling's creature")?);
    }
    let guards = read(
        SOD_BANK_GUARDS_VA,
        SOD_BANK_COUNT * GUARD_STACKS,
        "SoD's banks' guards",
    )?;
    let rewards = read(SOD_BANK_REWARDS_VA, SOD_BANK_COUNT, "SoD's banks' rewards")?;
    let mut banks = Vec::new();
    for (guards, reward) in guards.chunks_exact(GUARD_STACKS).zip(&rewards) {
        banks.push(bank(guards, *reward)?);
    }
    let written = stores(&image, exe, BANK_CODE_VA);
    for (guards, reward) in (BANK_GUARDS_VA..)
        .step_by(GUARD_STACKS * 4)
        .zip((BANK_REWARDS_VA..).step_by(4))
        .take(BANK_COUNT)
        .skip(SOD_BANK_COUNT)
    {
        // The code writes the guards up to their −1, and a reward where there is one.
        let guards: Vec<u32> = (guards..)
            .step_by(4)
            .take(GUARD_STACKS)
            .map_while(|va| written.get(&va).copied())
            .collect();
        if !guards.contains(&NONE) {
            return Err(format!(
                "h3era.exe: no guards of a bank are written at {BANK_CODE_VA:#x}"
            ));
        }
        let reward = written.get(&reward).copied().unwrap_or(NONE);
        banks.push(bank(&guards, reward)?);
    }
    let eighth = read(EIGHTH_VA, EIGHTH_COUNT * 2 + 1, "the 8th level's creatures")?;
    if eighth.last() != Some(&NONE) {
        return Err(format!(
            "h3era.exe: more than {EIGHTH_COUNT} creatures of the 8th level"
        ));
    }
    let eighth: Result<Vec<[u16; 2]>, String> = (eighth.chunks_exact(2))
        .map(|pair| {
            let what = "a creature of the 8th level";
            Ok([number(pair[0], what)?, number(pair[1], what)?])
        })
        .collect();
    let (own, names) = OWN_SPECIALTY;
    let records = read(
        SPECIALTIES_VA,
        SPECIALTY_WORDS * names.len(),
        "the specialties",
    )?;
    let mut specialties = Vec::new();
    for record in records.chunks_exact(SPECIALTY_WORDS) {
        let [kind, id] = [record[SPECIALTY_KIND], record[SPECIALTY_KIND + 1]];
        let name = (kind == own).then(|| (1..).zip(names).find(|(n, _)| *n == id));
        let (_, name) =
            (name.flatten()).ok_or_else(|| format!("h3era.exe: a specialty {kind}, {id}"))?;
        specialties.push((number(record[0], "a specialty's hero")?, name));
    }
    Ok(Numbers {
        dwellings,
        banks,
        eighth: eighth?,
        specialties,
    })
}

/// The number of no creature: −1.
const NONE: u32 = u32::MAX;

fn number(word: u32, what: &str) -> Result<u16, String> {
    u16::try_from(word).map_err(|_| format!("h3era.exe: {what} is {word:#x}"))
}

/// A bank of its guards' creatures up to a −1 and of the creature it gives.
fn bank(guards: &[u32], reward: u32) -> Result<Bank, String> {
    let guards: Result<Vec<u16>, String> = (guards.iter().take_while(|g| **g != NONE))
        .map(|g| number(*g, "a bank's guard"))
        .collect();
    Ok(Bank {
        guards: guards?,
        reward: match reward {
            NONE => None,
            creature => Some(number(creature, "a bank's reward")?),
        },
    })
}

/// The numbers a run of `mov dword ptr [address], number` from `va` on writes, by address.
fn stores(image: &PeImage<'_>, exe: &[u8], va: u32) -> BTreeMap<u32, u32> {
    let start = image.file_offset(va).unwrap_or(exe.len());
    let (code, _) = exe.get(start..).unwrap_or_default().as_chunks::<10>();
    code.iter()
        .map_while(|instruction| match *instruction {
            [0xC7, 0x05, a, b, c, d, e, f, g, h] => Some((
                u32::from_le_bytes([a, b, c, d]),
                u32::from_le_bytes([e, f, g, h]),
            )),
            _ => None,
        })
        .collect()
}

/// Writes the map's part.
///
/// # Errors
/// A table that is not as the oracle's: a row or template missing, a number that does not read, a
/// creature or hero in no pack, a bank of SoD's changed that has no class of its own.
pub fn harvest(tables: &Tables, keys: Keys<'_>) -> Result<Objects, String> {
    let mut out = Objects {
        adventure: HAND.to_owned(),
        wog: String::new(),
        report: Vec::new(),
    };
    let templates = Templates::of(&tables.templates);
    changed_banks(tables, keys, &mut out)?;
    dwellings(tables, keys, &templates, &mut out)?;
    banks(tables, keys, &mut out)?;
    monoliths(&templates, &mut out)?;
    own_objects(&templates, &mut out)?;
    eighth_level(tables, keys, &mut out)?;
    specialties(tables, keys, &mut out)?;
    Ok(out)
}

/// The key of a creature.
fn creature(keys: Keys<'_>, id: u16) -> Result<&String, String> {
    (keys.creatures.get(&id)).ok_or_else(|| format!("the creature {id} is in no pack"))
}

/// A mask of a template: the cells with `bit`, as [columns left, rows up] of the anchor.
type Cells = Vec<[usize; 2]>;

/// The blocked and the visitable cells by class and subclass, the last template's of each.
struct Templates(BTreeMap<(u32, usize), [Cells; 2]>);

impl Templates {
    fn of(table: &TextTable) -> Self {
        let mut out = BTreeMap::new();
        for line in table.records.iter().filter_map(|r| r.first()) {
            let columns: Vec<&str> = line.split_whitespace().collect();
            let [_, passable, visitable, _, _, class, subclass, ..] = columns.as_slice() else {
                continue;
            };
            let (Ok(class), Ok(subclass)) = (class.parse(), subclass.parse()) else {
                continue;
            };
            let cells = |mask: &str, bit: char| -> Cells {
                let set = mask.chars().enumerate().filter(|(_, c)| *c == bit);
                set.map(|(i, _)| [i % 8, i / 8]).collect()
            };
            out.insert(
                (class, subclass),
                [cells(passable, '0'), cells(visitable, '1')],
            );
        }
        Self(out)
    }

    fn get(&self, class: u32, subclass: usize) -> Result<&[Cells; 2], String> {
        (self.0.get(&(class, subclass)))
            .ok_or_else(|| format!("{TEMPLATES}: no template of class {class}, {subclass}"))
    }
}

/// The dwellings (ADV-DWL-001), as SoD's packs write theirs.
fn dwellings(
    tables: &Tables,
    keys: Keys<'_>,
    templates: &Templates,
    out: &mut Objects,
) -> Result<(), String> {
    out.adventure.push_str(
        "\n# ADV-DWL-001: the dwellings of WoG's creatures. Names: zcrgn1.txt; creatures: h3era.exe\n\
         # 0x78B0FC (written into its table at 0x803088); footprints: zobjcts.txt, the last template.\n",
    );
    for (subclass, id) in (FIRST_DWELLING..).zip(&tables.numbers.dwellings) {
        let name = (tables
            .dwellings
            .records
            .get(subclass)
            .and_then(|r| r.first()))
        .map(|n| n.trim())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| format!("{DWELLINGS}: no dwelling {subclass}"))?;
        let what = |e: String| format!("the dwelling {subclass} `{name}`: {e}");
        let [blocked, visitable] = templates.get(17, subclass).map_err(what)?;
        let creature = quote(creature(keys, *id).map_err(what)?);
        let _ = writeln!(
            out.adventure,
            "\n# original class 17 subclass {subclass}\n[[object_type]]"
        );
        // stub: WOG-STUB-5
        let missing = match *id {
            150..=158 => Some("its guards and its creature a week for the town (wog.toml)"),
            164 => Some("its creature goes round the four Messengers day by day, ten guard it"),
            173 => Some("it grows every day, not every week"),
            _ => None,
        };
        if let Some(missing) = missing {
            let _ = writeln!(out.adventure, "# not built yet (WOG-STUB-5): {missing}");
            out.report.push(format!(
                "dwelling `{}`: {missing} (WOG-STUB-5)",
                key_of(name)
            ));
        }
        let _ = writeln!(
            out.adventure,
            "id = \"{}\"\nname = {}\nvisit = \"enter\"\nfrom_above = false\n\
             dwelling = {{ creatures = [{creature}], blocked = {blocked:?}, visitable = {visitable:?} }}",
            key_of(name),
            quote(name),
        );
    }
    Ok(())
}

/// The numbers of a level's row of a banks' table.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Level {
    chance: u32,
    /// The guards' counts by the table's four columns.
    counts: [u32; 4],
    upgrade: u32,
    resources: [u32; crate::RESOURCE_COUNT],
    /// How many of the reward's creature.
    creatures: u32,
    /// Treasures, minor and major artifacts, relics.
    artifacts: [u32; 4],
}

/// A bank of a table: its name and its levels.
fn bank_rows(table: &TextTable, bank: usize) -> Result<(&str, Vec<Level>), String> {
    let first = 2 + bank * BANK_LEVELS;
    let rows = (table.records.get(first..first + BANK_LEVELS))
        .ok_or_else(|| format!("no creature bank {bank}"))?;
    let name = rows[0].first().map_or("", |n| n.trim());
    let levels: Result<Vec<Level>, String> = rows.iter().map(|row| level(row)).collect();
    let levels = levels.map_err(|e| format!("creature bank {bank} `{name}`: {e}"))?;
    Ok((name, levels))
}

/// A level's row. A blank is 0, as the game reads it.
fn level(row: &[String]) -> Result<Level, String> {
    let at = |column: usize| -> Result<u32, String> {
        let cell = row.get(column).map_or("", |c| c.trim());
        match cell.trim_end_matches('%') {
            "" => Ok(0),
            digits => digits
                .parse()
                .map_err(|_| format!("column {column} is `{cell}`")),
        }
    };
    Ok(Level {
        chance: at(2)?,
        counts: [at(3)?, at(6)?, at(8)?, at(10)?],
        upgrade: at(5)?,
        resources: [
            at(13)?,
            at(14)?,
            at(15)?,
            at(16)?,
            at(17)?,
            at(18)?,
            at(19)?,
        ],
        creatures: at(20)?,
        artifacts: [at(22)?, at(23)?, at(24)?, at(25)?],
    })
}

/// Writes a bank's kind (ADV-BNK-001) under `table`; whether the creature it gives is in no pack.
fn bank_kind(
    out: &mut String,
    table: &str,
    levels: &[Level],
    bank: &Bank,
    keys: Keys<'_>,
) -> Result<bool, String> {
    let _ = writeln!(out, "\n[{table}.bank]\nquestion = \"attack\"\nlevels = [");
    let reward = bank.reward.map(|id| keys.creatures.get(&id));
    for level in levels {
        let mut guards = Vec::new();
        for (stack, count) in level.counts.iter().enumerate().filter(|(_, n)| **n != 0) {
            let id =
                (bank.guards.get(stack)).ok_or_else(|| format!("{count} guards of no creature"))?;
            guards.push(format!(
                "{{ creature = {}, count = {count} }}",
                quote(creature(keys, *id)?)
            ));
        }
        let _ = write!(
            out,
            "    {{ chance = {}, guards = [{}]",
            level.chance,
            guards.join(", ")
        );
        if level.upgrade != 0 {
            let _ = write!(out, ", upgrade = {}", level.upgrade);
        }
        let list = |out: &mut String, key: &str, given: Vec<String>| {
            if !given.is_empty() {
                let _ = write!(out, ", {key} = {{ {} }}", given.join(", "));
            }
        };
        let resources = level.resources.iter().zip(keys.resources);
        let resources = resources.filter(|(n, _)| **n != 0);
        let resources = resources.map(|(n, name)| format!("\"base:{}\" = {n}", key_of(name)));
        list(out, "resources", resources.collect());
        match (level.creatures, reward) {
            (0, _) | (_, Some(None)) => {}
            (n, None) => return Err(format!("{n} of no creature to give")),
            (n, Some(Some(key))) => {
                let given = format!("creature = {}, count = {n}", quote(key));
                list(out, "creature", vec![given]);
            }
        }
        let classes = ["treasure", "minor", "major", "relic"];
        let artifacts = level.artifacts.iter().zip(classes);
        let artifacts = artifacts.filter(|(n, _)| **n != 0);
        let artifacts = artifacts.map(|(n, class)| format!("{class} = {n}"));
        list(out, "artifacts", artifacts.collect());
        out.push_str(" },\n");
    }
    out.push_str("]\n");
    Ok(reward == Some(None))
}

/// WoG's banks.
fn banks(tables: &Tables, keys: Keys<'_>, out: &mut Objects) -> Result<(), String> {
    out.adventure.push_str(
        "\n# ADV-BNK-001: WoG's creature banks. Levels: zcrbank.txt; the creatures: h3era.exe's code at\n\
         # 0x7013E7 (the table's names of them are placeholders).\n",
    );
    let own = tables.numbers.banks.iter().enumerate().skip(SOD_BANK_COUNT);
    for (subclass, bank) in own {
        let (name, levels) =
            bank_rows(&tables.banks, subclass).map_err(|e| format!("{BANKS}: {e}"))?;
        let key = key_of(name);
        let mut kind = String::new();
        let unknown = bank_kind(&mut kind, "object_type", &levels, bank, keys)
            .map_err(|e| format!("{BANKS}: creature bank {subclass} `{name}`: {e}"))?;
        let _ = writeln!(
            out.adventure,
            "\n# original class 16 subclass {subclass}\n[[object_type]]"
        );
        if unknown {
            // stub: WOG-STUB-5
            out.adventure.push_str(
                "# not built yet (WOG-STUB-5): it gives an Emissary, which no pack has, to a hero without one\n",
            );
            out.report.push(format!(
                "creature bank `{key}`: the Emissary it gives, not harvested (WOG-STUB-5)"
            ));
        }
        let _ = write!(
            out.adventure,
            "id = \"{key}\"\nname = {}\nvisit = \"enter\"\nfrom_above = false\n{kind}",
            quote(name)
        );
    }
    Ok(())
}

/// What WoG changes of SoD's banks.
fn changed_banks(tables: &Tables, keys: Keys<'_>, out: &mut Objects) -> Result<(), String> {
    for (number, bank) in tables.numbers.banks.iter().take(SOD_BANK_COUNT).enumerate() {
        let (_, sod) =
            bank_rows(&tables.sod_banks, number).map_err(|e| format!("{SOD_BANKS}: {e}"))?;
        let (name, wog) = bank_rows(&tables.banks, number).map_err(|e| format!("{BANKS}: {e}"))?;
        if wog == sod {
            continue;
        }
        let what = |e: String| format!("{BANKS}: SoD's creature bank {number} `{name}`: {e}");
        let target = (SOD_BANKS_BY_SUBCLASS.get(number))
            .ok_or_else(|| what("changed, but of a class of its own".into()))?;
        let _ = write!(
            out.adventure,
            "\n# ADV-BNK-001: zcrbank.txt's row of a bank of SoD's that is not CrBanks.txt's.\n\
             [[object_type_override]]\ntarget = \"{target}\"\n"
        );
        bank_kind(&mut out.adventure, "object_type_override", &wog, bank, keys).map_err(what)?;
    }
    Ok(())
}

/// The two-way monoliths past SoD's channels.
fn monoliths(templates: &Templates, out: &mut Objects) -> Result<(), String> {
    out.adventure.push_str(
        "\n# ADV-TEL-001: the two-way monoliths' channels past SoD's eight (zobjcts.txt).\n",
    );
    for channel in MONOLITHS {
        templates.get(45, channel)?;
        let _ = write!(
            out.adventure,
            "\n# original class 45 subclass {channel}\n[[object_type]]\n\
             id = \"monolith_two_way_{channel}\"\nname = \"Monolith Two Way {channel}\"\n\
             visit = \"enter\"\nfrom_above = false\n\
             monolith = {{ channel = {channel}, way = \"two_way\" }}\n"
        );
    }
    Ok(())
}

/// WoG's own objects, as each is without its option.
fn own_objects(templates: &Templates, out: &mut Objects) -> Result<(), String> {
    out.adventure.push_str(
        "\n# WoG's own objects: what a visit does is WoG's code and scripts, each behind its WoGify\n\
         # option, none built yet (WOG-STUB-6). Without its option nothing happens on one of class 63,\n\
         # and a chest is SoD's. Footprints: wog.toml.\n",
    );
    for own in &OWN {
        let (key, class) = (key_of(own.name), own.class);
        let [first, rest @ ..] = own.subclasses else {
            continue;
        };
        let footprint = templates.get(class, *first)?;
        for other in rest {
            if templates.get(class, *other)? != footprint {
                return Err(format!(
                    "{TEMPLATES}: `{}`: {first} and {other} have two footprints",
                    own.name
                ));
            }
        }
        let numbers = match own.subclasses {
            [one] => format!("subclass {one}"),
            [first, .., last] => format!("subclasses {first} to {last}"),
            [] => String::new(),
        };
        let kind = if class == CHESTS { CHEST } else { NOTHING };
        // stub: WOG-STUB-6
        let _ = write!(
            out.adventure,
            "\n# original class {class} {numbers}; WoGify option {}\n[[object_type]]\n\
             id = \"{key}\"\nname = {}\n{kind}\n",
            own.option,
            quote(own.name)
        );
        out.report.push(format!(
            "object `{key}`: what its option makes of it, not harvested (WOG-STUB-6)"
        ));
        let [blocked, visitable] = footprint;
        let _ = write!(
            out.wog,
            "\n[[map_object]]\nobject = \"{key}\"  # original class {class} {numbers}\n\
             option = {}\nblocked = {blocked:?}\nvisitable = {visitable:?}\n",
            own.option
        );
    }
    Ok(())
}

/// The 8th level's dwellings: their guards, and the town dwelling that offers their creature.
fn eighth_level(tables: &Tables, keys: Keys<'_>, out: &mut Objects) -> Result<(), String> {
    for (town, [top, below]) in tables.numbers.eighth.iter().enumerate() {
        let (dwelling, _) = (FIRST_DWELLING..)
            .zip(&tables.numbers.dwellings)
            .find(|(_, creature)| *creature == top)
            .ok_or_else(|| format!("h3era.exe: no dwelling of the creature {top}"))?;
        let name = (tables
            .dwellings
            .records
            .get(dwelling)
            .and_then(|r| r.first()))
        .map_or("", String::as_str);
        let row = |row: usize| -> Result<Vec<i32>, String> {
            let cells = tables.guards.records.get(1 + town * 2 + row);
            let cells = cells.and_then(|r| r.get(1..=PLACES)).unwrap_or_default();
            let numbers = cells.iter().map(|c| c.trim().parse());
            match numbers.collect() {
                Ok(numbers) if cells.len() == PLACES => Ok(numbers),
                _ => Err(format!("{GUARDS}: town {town}: {cells:?}")),
            }
        };
        let mut guards = Vec::new();
        for (place, guard) in (1..).zip(row(0)?.iter().zip(row(1)?)) {
            match guard {
                (-1, 0) => {}
                (id, count) => {
                    let id = u16::try_from(*id).ok().filter(|_| count > 0);
                    let id = id.ok_or_else(|| format!("{GUARDS}: town {town}: {guard:?}"))?;
                    guards.push(format!(
                        "{{ place = {place}, creature = {}, count = {count} }}",
                        quote(creature(keys, id)?)
                    ));
                }
            }
        }
        let _ = write!(
            out.wog,
            "\n[[eighth_level]]\ncreature = {}  # original id {top}\ndwelling = \"{}\"\n\
             offered_with = {}\nguards = [\n    {},\n]\n",
            quote(creature(keys, *top)?),
            key_of(name),
            quote(creature(keys, *below)?),
            guards.join(",\n    ")
        );
    }
    Ok(())
}

/// The two heroes with a specialty of WoG's.
fn specialties(tables: &Tables, keys: Keys<'_>, out: &mut Objects) -> Result<(), String> {
    for (id, kind) in &tables.numbers.specialties {
        let hero = (keys.heroes.get(id)).ok_or_else(|| format!("the hero {id} is in no pack"))?;
        // stub: WOG-STUB-7
        let _ = write!(
            out.wog,
            "\n[[specialty]]\nhero = {}  # original id {id}\nkind = \"{kind}\"\n",
            quote(hero)
        );
        out.report.push(format!(
            "hero `{hero}`: the specialty `{kind}`, not played (WOG-STUB-7)"
        ));
    }
    Ok(())
}
