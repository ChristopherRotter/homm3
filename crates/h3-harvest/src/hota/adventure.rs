//! HotA's adventure-map data (E34 M2; survey `E34-hota.md` §1.6): `packs/hota/adventure.toml` is the
//! hand-written part (`adventure.toml` beside this module: the terrains, the starting bonus, the
//! Altars; its numbers checked by [`super::pack::check_adventure`]) and, harvested, the creature
//! dwellings, the creature banks, the warehouses, the towns' random dwellings, the hero classes'
//! aggression and the other objects ([`super::objects`]).
//!
//! `HotA.dat`'s `newdwellings0` lists the dwellings (class 17) by subclass with their creature,
//! `crbank21` to `-32` the banks (class 16) with their levels as the game's bank record holds them
//! (seven stacks of guards), `store0` to `-6` the warehouses (class 142) with their resource; the
//! footprints are `HotA.lod`'s `objects.txt`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::gapfill::{GapFill, Used};
use super::lod::HashedLod;
use super::numbers::Numbers;
use super::pack::ID;
use super::sources::{Dat, Lng, fit};
use crate::{RESOURCE_COUNT, key_of, quote};
use h3_formats::text::decode_windows_1252;

/// The hand-written part.
pub const HAND: &str = include_str!("adventure.toml");

/// The object class of the creature dwellings and the first subclass of `newdwellings0`.
const DWELLINGS: (u32, usize) = (17, 88);
/// HotA's creature banks: subclasses of class 16.
const BANKS: std::ops::RangeInclusive<usize> = 21..=32;
/// The warehouses, one a resource: subclasses of class 142.
const WAREHOUSES: usize = RESOURCE_COUNT;
/// The gold a warehouse's number stands for (`store6`'s comment: "gold *= 500").
const GOLD: u32 = 500;
/// The stacks of a bank's guards.
const GUARDS: usize = 7;
/// The levels of a town that a random dwelling draws from.
const LEVELS: usize = 7;

/// What the part is written from.
#[derive(Debug)]
pub struct Sources<'a> {
    /// `HotA.dat`.
    pub dat: &'a Dat<'a>,
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// `HotA.lod`, for `objects.txt`.
    pub lod: &'a HashedLod<'a>,
    /// HotA's gap-fill file.
    pub gap: &'a GapFill,
    /// Every pack's content by number.
    pub numbers: &'a Numbers,
    /// HotA's hero classes, by number.
    pub classes: &'a BTreeMap<usize, String>,
    /// The first creature of each new town's lines with its level from 1, by faction.
    pub lines: &'a [(String, Vec<(usize, usize)>)],
}

/// A dwelling: its key and its creature.
struct Dwelling {
    key: String,
    creature: i32,
}

/// The harvested part's text.
///
/// # Errors
/// A table not as expected, or a reference to a number without content.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<String, String> {
    let mut out = String::new();
    let dwellings = dwellings(s, &mut out)?;
    random_dwellings(s, &dwellings, &mut out)?;
    banks(s, used, &mut out)?;
    warehouses(s, &mut out)?;
    out += &super::objects::write(s, used)?;
    aggression(s, &mut out)?;
    Ok(out)
}

/// The passable and visitable masks of a class's subclasses in `objects.txt`, the last template's
/// of each: cells as [columns left, rows up] of the anchor, the blocked and the visitable ones.
fn footprints(text: &str, class: u32) -> BTreeMap<usize, [Vec<[usize; 2]>; 2]> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let columns: Vec<&str> = line.split_whitespace().collect();
        let [_, passable, visitable, _, _, c, subclass, ..] = columns.as_slice() else {
            continue;
        };
        let Some(subclass) = subclass.parse().ok().filter(|_| c.parse() == Ok(class)) else {
            continue;
        };
        let cells = |mask: &str, bit: char| -> Vec<[usize; 2]> {
            let set = mask.chars().enumerate().filter(|(_, c)| *c == bit);
            set.map(|(i, _)| [i % 8, i / 8]).collect()
        };
        out.insert(subclass, [cells(passable, '0'), cells(visitable, '1')]);
    }
    out
}

/// The dwellings of class 17, by subclass (ADV-DWL-001), as the game's own packs write them.
fn dwellings(s: &Sources<'_>, out: &mut String) -> Result<BTreeMap<usize, Dwelling>, String> {
    let (class, first) = DWELLINGS;
    let entry = (s.lod.find("objects.txt")).ok_or("HotA.lod: no objects.txt")?;
    let objects = s.lod.read(entry).map_err(|e| format!("objects.txt: {e}"))?;
    let footprints = footprints(&decode_windows_1252(&objects), class);
    let names = s.dat.text("newdwellings0", 7)?;
    let rows = s.dat.text("newdwellings0", 8)?;
    let mut dwellings = BTreeMap::new();
    for (subclass, (name, row)) in (first..).zip(names.lines().zip(rows.lines())) {
        // A creature, a sound, then `# subclass name`: two dwellings of one name differ there.
        let what = format!("newdwellings0: dwelling {subclass}");
        let (numbers, comment) = (row.split_once('#')).ok_or_else(|| format!("{what}: {row}"))?;
        let creature: i32 = (numbers.split_whitespace().next())
            .and_then(|n| n.parse().ok())
            .ok_or_else(|| format!("{what}: no creature"))?;
        let label = (comment.trim().strip_prefix(&subclass.to_string()))
            .ok_or_else(|| format!("{what}: its comment is `{comment}`"))?;
        if creature < 0 {
            continue;
        }
        let key = key_of(label);
        let [blocked, visitable] = (footprints.get(&subclass))
            .ok_or_else(|| format!("{what}: no template in objects.txt"))?;
        let _ = write!(
            out,
            "\n# original class {class} subclass {subclass}\n[[object_type]]\nid = \"{key}\"\n\
             name = {}\nvisit = \"enter\"\nfrom_above = false\n\
             dwelling = {{ creatures = [{}], blocked = {blocked:?}, visitable = {visitable:?} }}\n",
            quote(name.trim()),
            quote(&s.numbers.reference("creature", creature, ID)?)
        );
        dwellings.insert(subclass, Dwelling { key, creature });
    }
    Ok(dwellings)
}

/// The new towns' random dwellings by level (ADV-DWL-005): the game's rule, which HotA keeps, takes
/// the last subclass that lists the town's creature. A level's second line is left out.
fn random_dwellings(
    s: &Sources<'_>,
    dwellings: &BTreeMap<usize, Dwelling>,
    out: &mut String,
) -> Result<(), String> {
    out.push_str(
        "\n# ADV-DWL-005: the last class-17 subclass that lists the town's creature of the level, as\n\
         # the game has it (random_dwellings_resolve 0x502B60, whose tables HotA enlarges). Half of\n\
         # Factory's level-7 ones are Gantries (HotA.dll 0x1010D050): not built yet (HTA-STUB-7).\n",
    );
    for (faction, lines) in s.lines {
        let mut keys = Vec::new();
        for level in 1..=LEVELS {
            let (_, creature) = (lines.iter().find(|(l, _)| *l == level))
                .ok_or_else(|| format!("`{faction}` has no creature of level {level}"))?;
            let last = dwellings.values().rev();
            let last = last
                .into_iter()
                .find(|d| usize::try_from(d.creature) == Ok(*creature));
            let last = last.ok_or_else(|| format!("no dwelling of creature {creature}"))?;
            keys.push(quote(&last.key));
        }
        let _ = write!(
            out,
            "[[random_dwelling]]\nfaction = {}\ndwellings = [{}]\n\n",
            quote(&key_of(faction)),
            keys.join(", ")
        );
    }
    Ok(())
}

/// The creature banks (ADV-BNK-001): their levels from string 7 of `crbank21` to `-32`, a level
/// eight rows after the first (whether its guards stand as listed): the chance, the guards'
/// creatures and counts, the upgrade's chance, the resources, the artifacts by class, the
/// reward's creature and count.
fn banks(s: &Sources<'_>, used: &mut Used, out: &mut String) -> Result<(), String> {
    out.push_str(
        "# ADV-BNK-001 (HT-20): HotA's creature banks. A level without a chance is left out.\n",
    );
    for number in BANKS {
        let entry = format!("crbank{number}");
        let name = s.dat.name(&entry, 1)?;
        let rows = s.dat.rows(&entry, 7)?;
        let (_, levels) = (rows.split_first()).ok_or_else(|| format!("{entry}: no numbers"))?;
        let (levels, rest) = levels.as_chunks::<8>();
        if !rest.is_empty() {
            return Err(format!("{entry}: {} numbers' rows", rows.len()));
        }
        let _ = writeln!(
            out,
            "\n# original class 16 subclass {number}\n[[object_type]]"
        );
        for line in s.gap.unbuilt_of("object_type", &name, used) {
            let _ = writeln!(out, "{line}");
        }
        let _ = write!(
            out,
            "id = \"{}\"\nname = {}\nvisit = \"enter\"\nfrom_above = false\n\n\
             [object_type.bank]\nquestion = \"attack\"\nlevels = [\n",
            key_of(&name),
            quote(&name)
        );
        for level in levels {
            let text = bank_level(s, level).map_err(|e| format!("{entry}: {e}"))?;
            if let Some(text) = text {
                let _ = writeln!(out, "    {text},");
            }
        }
        out.push_str("]\n");
    }
    Ok(())
}

/// A bank's level as the pack writes it; none for a level that is never drawn.
fn bank_level(s: &Sources<'_>, level: &[Vec<i32>; 8]) -> Result<Option<String>, String> {
    let [
        chance,
        types,
        counts,
        upgrade,
        resources,
        artifacts,
        creature,
        count,
    ] = level;
    let one = |row: &[i32], what: &str| match row {
        [value] => Ok(*value),
        _ => Err(format!("{what}: {row:?}")),
    };
    let chance = one(chance, "the chance")?;
    if chance == 0 {
        return Ok(None);
    }
    let creature_of = |number: i32| s.numbers.reference("creature", number, ID);
    let sizes = [types.len(), counts.len(), resources.len(), artifacts.len()];
    if sizes != [GUARDS, GUARDS, RESOURCE_COUNT, 4] {
        return Err(format!("a level's rows hold {sizes:?} numbers"));
    }
    let mut guards = Vec::new();
    for (creature, count) in types.iter().zip(counts).filter(|(t, _)| **t >= 0) {
        guards.push(format!(
            "{{ creature = {}, count = {count} }}",
            quote(&creature_of(*creature)?)
        ));
    }
    let mut out = format!("{{ chance = {chance}, guards = [{}]", guards.join(", "));
    let upgrade = one(upgrade, "the upgrade's chance")?;
    if upgrade != 0 {
        let _ = write!(out, ", upgrade = {upgrade}");
    }
    let mut won = Vec::new();
    for (resource, n) in (0..).zip(resources).filter(|(_, n)| **n != 0) {
        let key = s.numbers.reference("resource", resource, ID)?;
        won.push(format!("{} = {n}", quote(&key)));
    }
    if !won.is_empty() {
        let _ = write!(out, ", resources = {{ {} }}", won.join(", "));
    }
    let count = one(count, "the reward's count")?;
    if count != 0 {
        let key = quote(&creature_of(one(creature, "the reward's creature")?)?);
        let _ = write!(out, ", creature = {{ creature = {key}, count = {count} }}");
    }
    let classes = ["treasure", "minor", "major", "relic"]
        .iter()
        .zip(artifacts);
    let classes: Vec<String> = classes
        .filter(|(_, n)| **n != 0)
        .map(|(class, n)| format!("{class} = {n}"))
        .collect();
    if !classes.is_empty() {
        let _ = write!(out, ", artifacts = {{ {} }}", classes.join(", "));
    }
    Ok(Some(out + " }"))
}

/// The warehouses (ADV-WEK-002): each gives its resource once a week, the same every week.
fn warehouses(s: &Sources<'_>, out: &mut String) -> Result<(), String> {
    out.push_str(
        "\n# ADV-WEK-002 (HT-21): the warehouses give their resource to the week's first visitor, as the\n\
         # game's Water Wheel its gold.\n",
    );
    for number in 0..WAREHOUSES {
        let entry = format!("store{number}");
        let name = s.dat.name(&entry, 1)?;
        let rows = s.dat.rows(&entry, 7)?;
        let given: Vec<(usize, &[i32])> = (rows.iter().map(Vec::as_slice).enumerate())
            .filter(|(_, row)| *row != [0, 0])
            .collect();
        let [(resource, [least, most])] = given.as_slice() else {
            return Err(format!("{entry}: {rows:?}"));
        };
        if least != most || *resource != number {
            return Err(format!("{entry}: {least} to {most} of resource {resource}"));
        }
        let gold = if number + 1 == RESOURCE_COUNT {
            GOLD
        } else {
            1
        };
        let amount = fit::<u32>(*least, &entry)? * gold;
        let resource = i32::try_from(*resource).map_err(|e| e.to_string())?;
        let _ = write!(
            out,
            "\n# original class 142 subclass {number}\n[[object_type]]\nid = \"{}\"\nname = {}\n\
             visit = \"enter\"\nfrom_above = false\n\
             water_wheel = {{ resource = {}, first = {amount}, later = {amount} }}\n",
            key_of(&name),
            quote(&name),
            quote(&s.numbers.reference("resource", resource, ID)?)
        );
    }
    Ok(())
}

/// The hero classes' aggression in percent (CPU-SIM-014), column 1 of `HCTRAITS.TXT`.
fn aggression(s: &Sources<'_>, out: &mut String) -> Result<(), String> {
    let table = s.lng.table("HCTRAITS.TXT")?;
    out.push_str(
        "\n# CPU-SIM-014: the hero classes' aggression (HCTRAITS.TXT).\n[class_aggression]\n",
    );
    for (number, name) in s.classes {
        // Two header rows, whose quoted cell is one record.
        let cell = (table.records.get(2 + number).and_then(|r| r.get(1))).map(|c| c.trim());
        let percent = cell.and_then(percent);
        let percent = percent.ok_or_else(|| format!("HCTRAITS.TXT: `{name}`: {cell:?}"))?;
        let _ = writeln!(out, "{} = {percent}", key_of(name));
    }
    Ok(())
}

/// A number of at most two decimals (`0.9`, `1.25`) in hundredths.
fn percent(cell: &str) -> Option<u32> {
    let (whole, part) = cell.split_once('.').unwrap_or((cell, ""));
    let part = format!("{part:0<2}");
    if part.len() > 2 {
        return None;
    }
    Some(whole.parse::<u32>().ok()? * 100 + part.parse::<u32>().ok()?)
}

#[cfg(test)]
mod tests;
