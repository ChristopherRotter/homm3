//! WoG's creatures for the `wog` pack (E35 T2c1, T2d1): the creatures 150 to 196 and WoG's changed
//! numbers of SoD's.
//!
//! - **The numbers** are `ZCrTrait.txt`'s, never `crtraits.txt`'s: the table the game plays (survey
//!   `docs/rules/surveys/E35-wog.md` §3.1), in `CRTRAITS.TXT`'s layout with 197 rows.
//! - **Town, level and flags** are the executable's creature records, as in SoD (§5.4): WoG copies
//!   SoD's 150 records (`S:6703B8`) and its own 47 ([`RECORDS_VA`]) into one table of 197 when it
//!   starts, and ERA's fixes plugin then changes eight records' flags ([`PLUGIN_FLAGS`]).
//! - **An 8th-level creature is of level 7**: every record's level is at most 7, WoG's per-level
//!   tables end there and its scripts can set no higher one (§5.4). "8th level" names its dwelling above the 7th's.
//! - **The Commanders** (174 to 182 and their copies 183 to 191, the defender's) are not written:
//!   their rows are placeholders that WoG's code fills at a battle's start from the Commander's
//!   own tables (E35 increment 5 with `znpc00.txt`).
//! - **The Emissaries** (160 to 163) are not written either: they do no damage, which the battle part
//!   refuses for a creature (increment 6, `WOG-STUB-1`).
//! - **Abilities** are not in these tables. Two follow from a flag for any creature, by SoD's own
//!   code ([`FLAG_ABILITIES`]); every other is WoG's code (increment 6, `WOG-STUB-1`), what an
//!   area shot does among them ([`AREA_ATTACK`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::RangeInclusive;

use h3_formats::exe::{CreatureRecord, PeImage, creature_table_at};
use h3_formats::text::TextTable;

use crate::{Creature, Row, creature_rows_of, flags, key_of, write_creature, write_row_diff};

/// The creature table WoG plays.
pub const TABLE: &str = "ZCrTrait.txt";
/// SoD's creatures: the numbers 0 to 149.
pub const SOD_COUNT: usize = crate::CREATURE_COUNT;
/// WoG's own creatures: the numbers 150 to 196.
pub const WOG_COUNT: usize = 47;
/// SoD's records in `h3era.exe` (SoD 3.2's address).
pub const SOD_RECORDS_VA: u32 = 0x0067_03B8;
/// WoG's own records in `h3era.exe`, after SoD's from creature 150 on.
pub const RECORDS_VA: u32 = 0x0078_7620;
/// The Commanders by town, the attacker's.
pub const COMMANDERS: RangeInclusive<usize> = 174..=182;
/// Their copies, the defender's.
pub const COMMANDER_COPIES: RangeInclusive<usize> = 183..=191;
/// The town of each town number of a record.
pub const FACTIONS: [&str; 9] = [
    "base:castle",
    "base:rampart",
    "base:tower",
    "base:inferno",
    "base:necropolis",
    "base:dungeon",
    "base:stronghold",
    "base:fortress",
    "ab:conflux",
];

/// A creature's flag bits that ERA's fixes plugin sets and clears when it loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagChange {
    /// The creature's number.
    pub creature: u16,
    /// The bits it sets.
    pub set: u32,
    /// The bits it clears.
    pub clear: u32,
}

/// `game bug fixes extended.dll`'s changes to the records' flags (its code at 0x10004260 to
/// 0x100042C8 and 0x1000BAF9; ERA's `CHANGELOG.md` names each): the War Zealot shoots twice, the
/// Gorynych is a king for Slayer, the Ghost and the four Messengers lose their immunity to fire,
/// the Dracolich's shot has its area. The pack holds the oracle's values; WoG 3.58f's are bugs
/// ERA fixed, flags of the WoG ledger when the creatures are built (E35 decision 13, increment 6).
pub const PLUGIN_FLAGS: [FlagChange; 8] = [
    change(169, 0x8000, 0),
    change(168, 0x80, 0),
    change(159, 0, 0x4000),
    change(164, 0, 0x4000),
    change(165, 0, 0x4000),
    change(166, 0, 0x4000),
    change(167, 0, 0x4000),
    change(196, 0x10_0000, 0),
];

/// The abilities SoD's code gives a creature by its flag alone, as the pack writes them: a
/// multi-headed attack strikes every neighbour (`installation.md` §7.65; three hexes for the
/// Cerberi alone, by their number), the immunity to fire is that of the school's spells (§7.8).
pub const FLAG_ABILITIES: [(u32, &str); 2] = [
    (0x8_0000, "{ kind = \"attacks_all_adjacent\" }"),
    (
        0x4000,
        "{ kind = \"school_immunity\", school = \"base:fire\" }",
    ),
];
/// The flag of a shot with an area. The pack wants the shot's kind beside it (a fireball, a death
/// cloud), which the code decides by the creature: left out until WoG's is read (increment 6).
pub const AREA_ATTACK: u32 = 0x10_0000;

const fn change(creature: u16, set: u32, clear: u32) -> FlagChange {
    FlagChange {
        creature,
        set,
        clear,
    }
}

/// What the creatures are harvested from.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `ZCrTrait.txt`.
    pub wog: TextTable,
    /// SoD's `CRTRAITS.TXT`.
    pub sod: TextTable,
    /// The records of the creatures 0 to 196 in `h3era.exe`, before the plugin's changes.
    pub records: Vec<CreatureRecord>,
    /// SoD's records in Complete's `Heroes3.exe`.
    pub sod_records: Vec<CreatureRecord>,
}

/// The creature records of `h3era.exe`: SoD's, then WoG's, numbered as WoG numbers them.
///
/// # Errors
/// No PE image, or a record outside it or with a town or level no creature has.
pub fn records(exe: &[u8]) -> Result<Vec<CreatureRecord>, String> {
    let wrong = |e| format!("h3era.exe: {e}");
    let image = PeImage::parse(exe).map_err(wrong)?;
    let mut all = creature_table_at(&image, SOD_RECORDS_VA, SOD_COUNT).map_err(wrong)?;
    let own = creature_table_at(&image, RECORDS_VA, WOG_COUNT).map_err(wrong)?;
    all.extend(
        own.into_iter()
            .zip(150..)
            .map(|(r, id)| CreatureRecord { id, ..r }),
    );
    Ok(all)
}

/// The harvested creatures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creatures {
    /// Their tables, WoG's creatures then the changes to SoD's.
    pub text: String,
    /// The key of each creature number of WoG's own, for the harvest and the map import (ADR-0031
    /// point 9); a number that is not harvested has none.
    pub numbers: BTreeMap<u16, String>,
    /// What was not harvested.
    pub report: Vec<String>,
}

/// Writes WoG's creatures and its changes to SoD's. `sod_keys` are SoD's creatures by number,
/// `resources` the resource names of the tables' columns.
///
/// # Errors
/// A table or record that is not as the oracle's: the row count, a SoD record that differs from
/// Complete's, an unknown flag, a key used twice, a changed SoD creature without a key.
pub fn harvest(
    tables: &Tables,
    sod_keys: &BTreeMap<u16, String>,
    resources: &[String],
) -> Result<Creatures, String> {
    let named = |e: String| format!("{TABLE}: {e}");
    let rows = creature_rows_of(&tables.wog, SOD_COUNT + WOG_COUNT).map_err(named)?;
    let sod_rows = creature_rows_of(&tables.sod, SOD_COUNT)?;
    let records = with_plugin(&tables.records)?;
    let mut out = Creatures {
        text: String::new(),
        numbers: BTreeMap::new(),
        report: Vec::new(),
    };
    for (id, (record, row)) in records.iter().zip(&rows).enumerate().skip(SOD_COUNT) {
        if COMMANDERS.contains(&id) {
            commander(id, &records, &rows)?;
            out.report.push(format!(
                "creatures {id} and {} ({}): a Commander, not harvested (E35 increment 5)",
                id + COMMANDERS.count(),
                row.name
            ));
        } else if row.damage == [0, 0] {
            // stub: WOG-STUB-1
            // The four Emissaries. The battle part takes a creature without damage only as a war
            // machine; what a blow of theirs does is the battle's to read (increment 6).
            out.report.push(format!(
                "creature {id} ({}): no damage, not harvested (WOG-STUB-1)",
                row.name
            ));
        } else if !COMMANDER_COPIES.contains(&id) {
            creature(&mut out, id, record, row, resources)?;
        }
    }
    changes(&mut out, tables, [&sod_rows, &rows], sod_keys, resources)?;
    Ok(out)
}

/// The records with the plugin's flag changes.
fn with_plugin(records: &[CreatureRecord]) -> Result<Vec<CreatureRecord>, String> {
    let mut records = records.to_vec();
    if records.len() != SOD_COUNT + WOG_COUNT {
        return Err(format!("h3era.exe: {} creature records", records.len()));
    }
    for change in PLUGIN_FLAGS {
        for record in records.iter_mut().filter(|r| r.id == change.creature) {
            record.flags = (record.flags | change.set) & !change.clear;
        }
    }
    Ok(records)
}

/// A Commander's copy is the same creature.
fn commander(id: usize, records: &[CreatureRecord], rows: &[Row]) -> Result<(), String> {
    let copy = id + COMMANDERS.count();
    let facts = |i: usize| {
        let r = &records[i];
        (r.town, r.level, &r.def_name, r.flags)
    };
    if facts(id) != facts(copy) || rows[id].name != rows[copy].name {
        return Err(format!(
            "creature {copy} is not the Commander {id} `{}` again",
            rows[id].name
        ));
    }
    Ok(())
}

/// Writes one of WoG's creatures.
fn creature(
    out: &mut Creatures,
    id: usize,
    record: &CreatureRecord,
    row: &Row,
    resources: &[String],
) -> Result<(), String> {
    let key = key_of(&row.name);
    let wrong = |e: String| format!("creature {id} `{}`: {e}", row.name);
    let faction = usize::try_from(record.town).ok();
    let mut row = row.clone();
    if row.casts > u16::from(u8::MAX) {
        // A battle counts a creature's casts to 255 at most; what this many stand for is code.
        out.report.push(format!(
            "creature `{key}`: {} casts, not harvested (WOG-STUB-1)",
            row.casts
        ));
        row.casts = 0;
    }
    if record.flags & AREA_ATTACK != 0 {
        out.report.push(format!(
            "creature `{key}`: its shot's area, not harvested (WOG-STUB-1)"
        ));
    }
    let abilities: Vec<&str> = FLAG_ABILITIES
        .iter()
        .filter(|(bit, _)| record.flags & bit != 0)
        .map(|(_, ability)| *ability)
        .collect();
    let abilities =
        (!abilities.is_empty()).then(|| format!("abilities = [{}]", abilities.join(", ")));
    let creature = Creature {
        id,
        key: key.clone(),
        row: &row,
        faction,
        level: u8::try_from(record.level + 1).map_err(|_| wrong("no level".into()))?,
        flags: flags(record.flags & !AREA_ATTACK).map_err(wrong)?,
    };
    write_creature(
        &mut out.text,
        &creature,
        &row,
        faction.map(|town| FACTIONS[town]),
        creature.level,
        resources,
        "wog",
        [abilities.as_deref(), None],
        &[],
    );
    if out.numbers.values().any(|k| *k == format!("wog:{key}")) {
        return Err(format!("creature {id}: the key `{key}` is another's"));
    }
    out.numbers.insert(record.id, format!("wog:{key}"));
    Ok(())
}

/// Writes WoG's changes to SoD's creatures: the numbers of the two tables' rows. The records must
/// be Complete's (WoG changes none).
fn changes(
    out: &mut Creatures,
    tables: &Tables,
    [sod, wog]: [&[Row]; 2],
    keys: &BTreeMap<u16, String>,
    resources: &[String],
) -> Result<(), String> {
    for (record, complete) in tables.records.iter().zip(&tables.sod_records) {
        let facts = |r: &CreatureRecord| (r.town, r.level, r.flags);
        if facts(record) != facts(complete) {
            return Err(format!(
                "creature {}: h3era.exe's record is not Complete's",
                record.id
            ));
        }
    }
    for ((id, old), new) in (0_u16..).zip(sod).zip(wog) {
        let mut diff = String::new();
        write_row_diff(&mut diff, old, new, resources);
        if diff.is_empty() {
            continue;
        }
        let key = keys
            .get(&id)
            .ok_or_else(|| format!("creature {id} `{}` changed, but is in no pack", old.name))?;
        let _ = write!(
            out.text,
            "\n[[creature_override]]\ntarget = \"{key}\"\n{diff}"
        );
    }
    Ok(())
}
