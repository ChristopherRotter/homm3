//! WoG's artifacts for the `wog` pack (E35 T2c2): the artifacts 141 to 143 and 146 to 160.
//!
//! - **Slot, class and cost** are `artraits.txt`'s (survey `docs/rules/surveys/E35-wog.md` §5.5), in
//!   `ARTRAITS.TXT`'s layout with 171 rows; 0 to 140 are SoD's, unchanged (checked). An artifact
//!   without a slot is carried in the backpack: a Commander's (146 to 155) goes from there to the
//!   Commander, the Warlord's Banner to a stack.
//! - **The random draws hand them out** as any artifact of their class (E35 decision 24, the user):
//!   ERA's draw ends at 143 with 141 to 143 disabled, and its WoGify script swaps WoG's artifacts in
//!   for some of the map's; that is how WoG got around SoD's executable, not a rule to copy. For it
//!   some have a class or a cost the table has not ([`IN_THE_DRAWS`]).
//! - **The primary skills and the parts** are WoG's code ([`PRIMARY`], [`COMBINATION`]).
//! - **What else they do** is WoG's code and scripts, not built yet (`WOG-STUB-2`).
//! - **Not written:** 144 and 145 (placeholders without a name) and 161 to 170 (blank ones for a
//!   map's own scripts, [`PLACEHOLDERS`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::RangeInclusive;

use h3_formats::text::TextTable;

use crate::artifacts::SLOT_KINDS;
use crate::{key_of, quote};

/// The artifact table WoG plays.
pub const TABLE: &str = "artraits.txt";
/// The artifacts WoG has: the numbers 0 to 170.
pub const COUNT: usize = 171;
/// The first number that is WoG's: SoD's unused 141 to 143 are WoG's too.
pub const FIRST: usize = 141;
/// The numbers without an artifact.
pub const PLACEHOLDERS: [RangeInclusive<usize>; 2] = [144..=145, 161..=170];
/// What the draws and the merchants need of the artifacts ERA never draws or sells, over the table's
/// class and blank cost (E35 decision 24): by number, the class if another, the cost in gold.
///
/// - **A Commander's artifacts:** the table has every one a relic; `78 wog - wogify.erm` (option 143,
///   on by default) makes one a minor artifact when it places it, Slava's Ring of Power a major one.
///   `62 wog - battle academy.erm` sells one for 15 000, where it asks three times the cost of any
///   other artifact: 5 000.
/// - **The other four** have no price anywhere in WoG: the middle cost of SoD's artifacts of their
///   class (25 relics, 37 treasures; no combination), this project's choice.
pub const IN_THE_DRAWS: [(RangeInclusive<usize>, Option<&str>, u32); 4] = [
    (141..=143, None, 16_000),
    (146..=154, Some("minor"), 5_000),
    (155..=155, Some("major"), 5_000),
    (156..=156, None, 1_500),
];
/// The one primary skill bonus of WoG's artifacts, the Crimson Shield's, as the pack writes it:
/// `h3era.exe` copies SoD's 145 rows and 26 empty ones into its own table 0x7B8358 (the copy
/// table's entries 0x78C11C and 0x78C128) and then sets this artifact's defense (0x706C2B).
pub const PRIMARY: (usize, &str) = (157, "defense = 2");
/// WoG's combination: the Barbarian Lord's Axe of Ferocity and its parts by number (`h3era.exe`
/// 0x706BEE to 0x706C23: the thirteenth record of its combination table 0x788BF8). Its cost is the
/// table's: SoD's code sums the parts of its own twelve alone.
pub const COMBINATION: (usize, [u16; 4]) = (158, [10, 16, 22, 28]);

/// What the artifacts are harvested from.
#[derive(Debug, Clone)]
pub struct Tables {
    /// `artraits.txt`.
    pub wog: TextTable,
    /// SoD's `ARTRAITS.TXT`.
    pub sod: TextTable,
}

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    name: String,
    /// The gold it costs (a blank is 0).
    cost: u32,
    /// The kind of the positions it is worn at.
    slot: Option<&'static str>,
    class: &'static str,
}

/// The harvested artifacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifacts {
    /// Their tables.
    pub text: String,
    /// What was not harvested.
    pub report: Vec<String>,
}

/// Writes WoG's artifacts. `sod_keys` are SoD's artifacts by number.
///
/// # Errors
/// A table that is not as the oracle's: too few rows, an artifact of SoD's that differs from
/// Complete's, a cost, class or slot the pack cannot hold, a key used twice, a part without a key.
pub fn harvest(tables: &Tables, sod_keys: &BTreeMap<u16, String>) -> Result<Artifacts, String> {
    let wog = rows(&tables.wog, COUNT).map_err(|e| format!("{TABLE}: {e}"))?;
    let sod = rows(&tables.sod, FIRST).map_err(|e| format!("ARTRAITS.TXT: {e}"))?;
    if let Some((id, (row, _))) = (wog.iter().zip(&sod).enumerate()).find(|(_, (w, s))| w != s) {
        return Err(format!(
            "{TABLE}: artifact {id} `{}` is not Complete's",
            row.name
        ));
    }
    let mut out = Artifacts {
        text: String::new(),
        report: Vec::new(),
    };
    let mut keys = BTreeSet::new();
    for (id, row) in wog.iter().enumerate().skip(FIRST) {
        if PLACEHOLDERS.iter().any(|range| range.contains(&id)) {
            out.report.push(format!(
                "artifact {id} ({}): a placeholder, not harvested",
                row.name
            ));
            continue;
        }
        let key = key_of(&row.name);
        if !keys.insert(key.clone()) {
            return Err(format!("artifact {id}: the key `{key}` is another's"));
        }
        // stub: WOG-STUB-2
        out.report.push(format!(
            "artifact `{key}`: its effects, not harvested (WOG-STUB-2)"
        ));
        artifact(&mut out.text, id, &key, row, sod_keys)?;
    }
    Ok(out)
}

/// Writes one of WoG's artifacts.
fn artifact(
    out: &mut String,
    id: usize,
    key: &str,
    row: &Row,
    sod_keys: &BTreeMap<u16, String>,
) -> Result<(), String> {
    let drawn = (IN_THE_DRAWS.iter()).find(|(range, ..)| range.contains(&id));
    let (class, cost, note) = match drawn {
        Some((_, class, cost)) if row.cost == 0 => (
            class.unwrap_or(row.class),
            *cost,
            "# its class or cost is not the table's (E35 decision 24)\n",
        ),
        Some(_) => return Err(format!("artifact {id}: the table has its cost")),
        None => (row.class, row.cost, ""),
    };
    let _ = write!(
        out,
        "\n[[artifact]]\nid = \"{key}\"  # original id {id}\n# not built yet (WOG-STUB-2): \
         what it does beyond these lines\n{note}name = {}\nclass = \"{class}\"\n\
         cost = {{ \"base:gold\" = {cost} }}\n",
        quote(&row.name)
    );
    if let Some(slot) = row.slot {
        let _ = writeln!(out, "slot = \"base:{slot}\"");
    }
    if id == PRIMARY.0 {
        let _ = writeln!(
            out,
            "effects = [{{ kind = \"primary_skills\", {} }}]",
            PRIMARY.1
        );
    }
    if id == COMBINATION.0 {
        let parts = (COMBINATION.1.iter())
            .map(|part| {
                (sod_keys.get(part).map(|k| quote(k)))
                    .ok_or_else(|| format!("artifact {id}: its part {part} is in no pack"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let _ = writeln!(out, "parts = [{}]", parts.join(", "));
    }
    Ok(())
}

/// The first `count` artifacts of an `ARTRAITS.TXT`: two header rows, the second naming the columns.
fn rows(table: &TextTable, count: usize) -> Result<Vec<Row>, String> {
    let header = table.records.get(1).map_or(&[][..], Vec::as_slice);
    let column = |name: &str| header.iter().position(|h| h.trim().starts_with(name));
    let (Some(cost), Some(class)) = (column("Cost"), column("Class")) else {
        return Err("no cost or class column".into());
    };
    // The columns of the equipment positions, each with its kind.
    let positions: Vec<(usize, &'static str)> = (header.iter().enumerate())
        .filter_map(|(c, name)| {
            let kind = SLOT_KINDS.iter().find(|(p, _, _)| *p == name.trim())?;
            Some((c, kind.1))
        })
        .collect();
    let found: Vec<Row> = (table.records.iter().skip(2).take(count).enumerate())
        .map(|(id, record)| {
            row(record, [cost, class], &positions).map_err(|e| format!("artifact {id}: {e}"))
        })
        .collect::<Result<_, _>>()?;
    if found.len() < count {
        return Err(format!("{} artifacts, expected {count}", found.len()));
    }
    Ok(found)
}

fn row(
    record: &[String],
    [cost, class]: [usize; 2],
    positions: &[(usize, &'static str)],
) -> Result<Row, String> {
    let cell = |c: usize| record.get(c).map_or("", |v| v.trim());
    let cost = match cell(cost) {
        "" => 0,
        text => text.parse().map_err(|_| format!("cost `{text}`"))?,
    };
    let class = match cell(class) {
        "S" => "special",
        "T" => "treasure",
        "N" => "minor",
        "J" => "major",
        "R" => "relic",
        other => return Err(format!("class `{other}`")),
    };
    let flagged = |(c, _): &&(usize, &'static str)| cell(*c) == "x";
    let slot = positions.iter().find(flagged).map(|(_, kind)| *kind);
    // Every position of one kind, or none: a slot of the pack is a kind.
    if positions.iter().any(|p| flagged(&p) != (Some(p.1) == slot)) {
        return Err("worn at other positions than one kind's".into());
    }
    Ok(Row {
        name: cell(0).to_owned(),
        cost,
        slot,
        class,
    })
}
