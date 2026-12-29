//! What HotA changes of the game's towns and map objects, as overrides of the `hota` pack's town
//! and adventure parts (E34 M2 T2d3; survey `E34-hota.md` §2: HT-45, HT-46's data, HT-48).
//!
//! - **Buildings:** the costs of `HotA.lod`'s `building.txt` and the dwellings' names of
//!   `HotA_lng.lod`'s `Dwelling.txt` where they are not the packs'; the requirements that code
//!   changes (the gap-fill file's `[[requirement]]` rows), written as the direct ones.
//! - **Objects:** the dwellings' names (`CrGen1.txt`), the banks' levels (`CrBanks.txt`) and the
//!   Stables' points (`movement.txt`).
//!
//! Each is compared with what the packs below give; a difference no override here can express is an
//! error.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use h3_formats::text::TextTable;

use super::changes::MOVEMENT_TABLE;
use super::gapfill::GapFill;
use super::lod::HashedLod;
use super::numbers::Numbers;
use super::sources::{Lng, number};
use super::towns::direct;
use crate::towns::{DWELLING_ROWS, cost, cost_row};
use crate::{key_of, quote};

/// The first dwelling.
const FIRST_DWELLING: u8 = 30;
/// The levels of a bank in `CrBanks.txt`.
const BANK_LEVELS: usize = 4;
/// The resources of the cost and reward columns.
const RESOURCES: usize = 7;
/// The Stables' line of `movement.txt`, and their object.
const STABLES: (&str, &str) = ("Stables", "base:stables");
/// The line that says which dwelling of the map an object type is, before its table.
const DWELLING_LINE: &str = "# original class 17 subclass ";

/// What the changes are read from.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// `HotA.lod`.
    pub lod: &'a HashedLod<'a>,
    /// The gap-fill file.
    pub gap: &'a GapFill,
    /// The packs' numbers.
    pub numbers: &'a Numbers,
    /// The `towns.toml` texts of the packs below, as (id, text) in load order.
    pub towns: &'a [(&'a str, &'a str)],
    /// Their `adventure.toml` texts.
    pub adventure: &'a [(&'a str, &'a str)],
}

/// A key with its pack.
fn full(pack: &str, key: &str) -> String {
    if key.contains(':') {
        key.to_owned()
    } else {
        format!("{pack}:{key}")
    }
}

/// The tables of a list in a pack's file.
fn tables<'a>(file: &'a toml::Table, name: &str) -> impl Iterator<Item = &'a toml::Table> {
    let list = file.get(name).and_then(toml::Value::as_array);
    (list.into_iter().flatten()).filter_map(toml::Value::as_table)
}

fn parse(pack: &str, text: &str) -> Result<toml::Table, String> {
    text.parse().map_err(|e| format!("{pack}: {e}"))
}

fn text<'a>(table: &'a toml::Table, field: &str) -> &'a str {
    let value = table.get(field).and_then(toml::Value::as_str);
    value.unwrap_or_default()
}

/// The resources' full keys, in the tables' column order.
fn resources(s: &Sources<'_>) -> Vec<String> {
    let list = s.numbers.list("resource").iter().take(RESOURCES);
    list.flatten().cloned().collect()
}

/// A table of `HotA.lod`.
fn lod_table(s: &Sources<'_>, name: &str) -> Result<TextTable, String> {
    let error = |e: String| format!("HotA.lod/{name}: {e}");
    let entry = s
        .lod
        .find(name)
        .ok_or_else(|| error("not there".to_owned()))?;
    let bytes = s.lod.read(entry).map_err(|e| error(e.to_string()))?;
    TextTable::parse(&bytes).map_err(|e| error(e.to_string()))
}

/// A building of a record: its key, its name, its cost, what it requires directly and in all.
struct Building<'a> {
    key: &'a str,
    name: &'a str,
    cost: BTreeMap<String, u32>,
    direct: BTreeSet<&'a str>,
    requires: BTreeSet<u8>,
}

/// A record's buildings by original id.
fn buildings<'a>(pack: &str, town: &'a toml::Table) -> Result<BTreeMap<u8, Building<'a>>, String> {
    let mut ids = BTreeMap::new();
    let mut direct: BTreeMap<u8, Vec<&str>> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for b in tables(town, "building") {
        let key = text(b, "key");
        let id = b.get("original_id").and_then(toml::Value::as_integer);
        let id = id.and_then(|n| u8::try_from(n).ok());
        let id = id.ok_or_else(|| format!("{pack}: building `{key}` has no original id"))?;
        ids.insert(key, id);
        let requires = b.get("requires").and_then(toml::Value::as_array);
        let requires = requires.into_iter().flatten();
        let requires: Vec<&str> = requires.filter_map(toml::Value::as_str).collect();
        direct.insert(id, requires.clone());
        let mut cost = BTreeMap::new();
        let given = b.get("cost").and_then(toml::Value::as_table);
        for (resource, n) in given.into_iter().flatten() {
            let n = n.as_integer().and_then(|n| u32::try_from(n).ok());
            let n = n.ok_or_else(|| format!("{pack}: `{key}`: no number of `{resource}`"))?;
            cost.insert(full(pack, resource), n);
        }
        let building = Building {
            key,
            name: text(b, "name"),
            cost,
            direct: requires.into_iter().collect(),
            requires: BTreeSet::new(),
        };
        out.insert(id, building);
    }
    for (id, building) in &mut out {
        let mut open = vec![*id];
        while let Some(at) = open.pop() {
            for key in direct.get(&at).into_iter().flatten() {
                let next = ids.get(key);
                let next = *next.ok_or_else(|| format!("{pack}: no building `{key}`"))?;
                if building.requires.insert(next) {
                    open.push(next);
                }
            }
        }
    }
    Ok(out)
}

/// The overrides of the game's town records.
///
/// # Errors
/// A table or pack not as expected, or a requirement of the gap-fill file that changes nothing.
pub fn towns(s: &Sources<'_>) -> Result<String, String> {
    let costs = lod_table(s, "building.txt")?;
    let names = s.lng.table("Dwelling.txt")?;
    let resources = resources(s);
    let mut left = s.gap.requirement.len();
    let mut out = String::new();
    for (pack, file) in s.towns {
        for town in tables(&parse(pack, file)?, "town") {
            let faction = full(pack, text(town, "faction"));
            let list = s.numbers.list("faction").iter();
            let number = list.flatten().position(|f| *f == faction);
            let number = number.ok_or_else(|| format!("{pack}: no faction `{faction}`"))?;
            let old = buildings(pack, town)?;
            // What each requires with the changes: every one behind it, as the game's masks.
            let mut requires: BTreeMap<u8, BTreeSet<u8>> = (old.iter())
                .map(|(id, b)| (*id, b.requires.clone()))
                .collect();
            let mut changed = BTreeSet::new();
            for r in s.gap.requirement.iter().filter(|r| r.faction == faction) {
                left -= 1;
                for id in &r.buildings {
                    let list = requires.get_mut(id);
                    let list = list.ok_or_else(|| format!("{faction}: no building {id}"))?;
                    if !r.without.iter().all(|b| list.remove(b))
                        || !r.with.iter().all(|b| list.insert(*b))
                    {
                        return Err(format!("{faction}: building {id} requires {list:?}"));
                    }
                    changed.insert(*id);
                }
            }
            let mut text = String::new();
            for (id, b) in &old {
                let mut fields = String::new();
                let dwelling = id.checked_sub(FIRST_DWELLING).map(usize::from);
                if let Some(row) = dwelling.filter(|d| *d < DWELLING_ROWS) {
                    let name = (names.records.get(number * DWELLING_ROWS + row))
                        .and_then(|r| r.first())
                        .map_or("", |n| n.trim());
                    if name != b.name {
                        let _ = writeln!(fields, "  name = {}", quote(name));
                    }
                }
                if cost_row(number, *id).is_some() {
                    let new: BTreeMap<String, u32> =
                        cost(&costs, &resources, number, *id)?.into_iter().collect();
                    if new != b.cost {
                        let cells = new.iter().map(|(r, n)| format!("{} = {n}", quote(r)));
                        let cells: Vec<String> = cells.collect();
                        let _ = writeln!(fields, "  cost = {{ {} }}", cells.join(", "));
                    }
                }
                if changed.contains(id) {
                    let behind = |b: u8| requires.get(&b).cloned().unwrap_or_default();
                    let direct = direct(&behind(*id), behind);
                    let keys = direct.iter().filter_map(|b| old.get(b)).map(|b| b.key);
                    // A change that another building of the list brings along is none.
                    if keys.clone().collect::<BTreeSet<_>>() != b.direct {
                        let keys: Vec<String> = keys.map(quote).collect();
                        let _ = writeln!(fields, "  requires = [{}]", keys.join(", "));
                    }
                }
                if !fields.is_empty() {
                    let _ = write!(
                        text,
                        "\n  [[town_override.building_change]]\n  key = {}\n{fields}",
                        quote(b.key)
                    );
                }
            }
            if !text.is_empty() {
                let _ = write!(
                    out,
                    "\n[[town_override]]\nfaction = {}\n{text}",
                    quote(&faction)
                );
            }
        }
    }
    if left != 0 {
        return Err("hota gapfill: a requirement of a faction without a record".to_owned());
    }
    Ok(out)
}

/// A value of an object type of `pack` as another pack writes it: its references with their pack.
fn qualified(value: &toml::Value, field: &str, pack: &str) -> toml::Value {
    match value {
        toml::Value::String(key) if ["creature", "from", "to"].contains(&field) => {
            full(pack, key).into()
        }
        toml::Value::Array(items) => {
            let items = items.iter().map(|v| qualified(v, field, pack));
            toml::Value::Array(items.collect())
        }
        toml::Value::Table(fields) => {
            let fields = fields.iter().map(|(name, v)| {
                let key = match field {
                    "resources" => full(pack, name),
                    _ => name.clone(),
                };
                (key, qualified(v, name, pack))
            });
            toml::Value::Table(fields.collect())
        }
        other => other.clone(),
    }
}

/// The overrides of the game's object types.
///
/// # Errors
/// A table or pack not as expected, or a bank that differs in more than its upgrade and resources.
pub fn objects(s: &Sources<'_>) -> Result<String, String> {
    let mut types: BTreeMap<String, (&str, toml::Table)> = BTreeMap::new();
    let mut dwellings: BTreeMap<usize, String> = BTreeMap::new();
    for (pack, file) in s.adventure {
        for ty in tables(&parse(pack, file)?, "object_type") {
            types.insert(full(pack, text(ty, "id")), (pack, ty.clone()));
        }
        let mut subclass = None;
        for line in file.lines() {
            if let Some(rest) = line.strip_prefix(DWELLING_LINE) {
                let digits = rest.split(|c: char| !c.is_ascii_digit()).next();
                subclass = digits.and_then(|n| n.parse().ok());
            } else if let Some(id) = line.strip_prefix("id = \"")
                && let Some(number) = subclass.take()
            {
                dwellings.insert(number, full(pack, id.trim_end_matches('"')));
            }
        }
    }
    let of = |key: &str| types.get(key).ok_or_else(|| format!("no object `{key}`"));
    let mut out = String::new();
    let names = s.lng.table("CrGen1.txt")?;
    for (number, key) in &dwellings {
        let name = names.records.get(*number).and_then(|r| r.first());
        let name = name.map_or("", |n| n.trim());
        if name.is_empty() {
            return Err(format!("CrGen1.txt: no name {number}"));
        }
        if name != text(&of(key)?.1, "name") {
            let _ = write!(
                out,
                "\n[[object_type_override]]\ntarget = {}\nname = {}\n",
                quote(key),
                quote(name)
            );
        }
    }
    let table = s.lng.table("CrBanks.txt")?;
    let rows: Vec<&[String]> = table.records.iter().skip(2).map(Vec::as_slice).collect();
    let (banks, _) = rows.as_chunks::<BANK_LEVELS>();
    for rows in banks {
        let key = full("base", &key_of(rows[0].first().map_or("", String::as_str)));
        let (pack, ty) = of(&key)?;
        let bank = ty.get("bank").and_then(toml::Value::as_table);
        let bank = bank.ok_or_else(|| format!("`{key}` is no bank"))?;
        out += &self::bank(s, &key, pack, bank, rows).map_err(|e| format!("{key}: {e}"))?;
    }
    let movement = lod_table(s, MOVEMENT_TABLE)?;
    let (item, key) = STABLES;
    let line = (movement.records.iter()).find(|r| r.get(4).is_some_and(|c| c.trim() == item));
    let line = line.ok_or_else(|| format!("{MOVEMENT_TABLE}: no `{item}`"))?;
    let points: i64 = number(line, 5, MOVEMENT_TABLE)?;
    let (pack, ty) = of(key)?;
    let stables = ty.get("stables").and_then(toml::Value::as_table);
    let mut stables = stables
        .ok_or_else(|| format!("`{key}` is no stables"))?
        .clone();
    if stables.insert("points".to_owned(), points.into()) != Some(points.into()) {
        let _ = write!(
            out,
            "\n[[object_type_override]]\ntarget = {}\nstables = {}\n",
            quote(key),
            qualified(&toml::Value::Table(stables), "stables", pack)
        );
    }
    Ok(out)
}

/// A bank's override where its four levels' upgrade or resources are not the pack's
/// (`CrBanks.txt`: the level, the chance, the guards' counts at columns 3, 6, 8 and 10, the
/// upgrade's chance at 5, the resources from 13, the creatures' count at 20, the artifacts from 22).
fn bank(
    s: &Sources<'_>,
    key: &str,
    pack: &str,
    bank: &toml::Table,
    rows: &[&[String]; BANK_LEVELS],
) -> Result<String, String> {
    let levels = bank.get("levels").and_then(toml::Value::as_array);
    let levels = levels.map_or(&[][..], Vec::as_slice);
    if levels.len() != BANK_LEVELS {
        return Err(format!("{} levels", levels.len()));
    }
    let resources = resources(s);
    let mut new = Vec::new();
    for (row, level) in rows.iter().zip(levels) {
        let cell = |c: usize| -> Result<i64, String> {
            let text = row.get(c).map_or("", |v| v.trim());
            let text = text.trim_end_matches('%');
            text.parse().map_err(|_| format!("column {c}: `{text}`"))
        };
        let empty = toml::Table::new();
        let level = level.as_table().unwrap_or(&empty);
        let at = |t: &toml::Table, field: &str| {
            let value = t.get(field).and_then(toml::Value::as_integer);
            value.unwrap_or_default()
        };
        let inner = |field: &str| {
            let value = level.get(field).and_then(toml::Value::as_table);
            value.unwrap_or(&empty)
        };
        // What no override here changes: the chance, the guards, the creatures and artifacts won.
        let mut guards = tables(level, "guards").map(|g| at(g, "count"));
        let mut same = cell(2)? == at(level, "chance");
        for column in [3, 6, 8, 10] {
            same &= cell(column)? == guards.next().unwrap_or_default();
        }
        same &= cell(20)? == at(inner("creature"), "count");
        for (column, class) in (22..).zip(["treasure", "minor", "major", "relic"]) {
            same &= cell(column)? == at(inner("artifacts"), class);
        }
        if !same {
            return Err(format!("a level is {row:?}"));
        }
        let mut level = level.clone();
        level.remove("upgrade");
        level.remove("resources");
        let upgrade = cell(5)?;
        if upgrade != 0 {
            level.insert("upgrade".to_owned(), upgrade.into());
        }
        let mut won = toml::Table::new();
        for (column, resource) in (13..).zip(&resources) {
            let amount = cell(column)?;
            if amount != 0 {
                won.insert(resource.clone(), amount.into());
            }
        }
        if !won.is_empty() {
            level.insert("resources".to_owned(), won.into());
        }
        new.push(qualified(&toml::Value::Table(level), "level", pack));
    }
    let old: Vec<toml::Value> = levels.iter().map(|l| qualified(l, "level", pack)).collect();
    if new == old {
        return Ok(String::new());
    }
    let mut out = format!(
        "\n[[object_type_override]]\ntarget = {}\n\n[object_type_override.bank]\n",
        quote(key)
    );
    for (field, value) in bank.iter().filter(|(field, _)| *field != "levels") {
        let _ = writeln!(out, "{field} = {}", qualified(value, field, pack));
    }
    out += "levels = [\n";
    for level in new {
        let _ = writeln!(out, "    {level},");
    }
    out += "]\n";
    Ok(out)
}

#[cfg(test)]
mod tests;
