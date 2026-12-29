//! SoD's creatures as HotA changes them (E34 M2 T2d1; survey `E34-hota.md` §2: HT-35, HT-50 and the
//! data of HT-36), a `[[creature_override]]` each.
//!
//! - **The numbers** are those of `HotA_lng.lod`'s `CRTRAITS.TXT`, the table HotA plays, wherever
//!   they are not what the packs below give. HotA's start-up code writes over two of its cells
//!   only, the horde growth of the Firebird and the Phoenix (the Vault of Ashes, [`super::towns`]).
//! - **Levels, flags and abilities** are code: the gap-fill file's `[[creature_change]]` rows.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::content::specs;
use super::gapfill::{CreatureChange, GapFill, Used};
use super::numbers::Numbers;
use super::sources::Lng;
use crate::{RESOURCE_COUNT, Row, creature_rows, quote, write_row_diff};

/// The table of the creatures' numbers.
const TABLE: &str = "CRTRAITS.TXT";

/// What the changes are read from.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// The gap-fill file.
    pub gap: &'a GapFill,
    /// The packs' numbers.
    pub numbers: &'a Numbers,
    /// The packs below in load order: the id, the texts of `core.toml` and `battle.toml`.
    pub below: &'a [[&'a str; 3]],
}

/// The overrides of the game's creatures, core and battle fields as one text.
///
/// # Errors
/// A table or pack not as expected, a creature with numbers that is in no pack, or a change of the
/// gap-fill file that changes nothing.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<String, String> {
    let rows = creature_rows(&s.lng.table(TABLE)?)?;
    let game = game_creatures(s.below)?;
    let resources: Vec<String> = (s.numbers.list("resource").iter().flatten())
        .map(|key| own_name(key).to_owned())
        .collect();
    let keys = s.numbers.list("creature");
    let mut out = String::new();
    for (number, new) in rows.iter().enumerate() {
        let what = format!("creature {number} `{}`", new.name);
        let Some(key) = keys.get(number).and_then(Option::as_deref) else {
            // The game's four unused numbers.
            if new.hit_points == 0 {
                continue;
            }
            return Err(format!("{what}: in no pack"));
        };
        let old = game.get(key).ok_or_else(|| format!("{what}: no `{key}`"))?;
        let named = |e: String| format!("{what}: {e}");
        let mut text = String::new();
        write_row_diff(
            &mut text,
            &row(old, &resources).map_err(named)?,
            new,
            &resources,
        );
        let changes = s.gap.creature_change.iter();
        for change in changes.filter(|c| c.names.contains(&new.name)) {
            used.insert(("creature_change", new.name.clone()));
            text += &from_code(change, old).map_err(named)?;
        }
        if text.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n[[creature_override]]\ntarget = {}", quote(key));
        for line in s.gap.unbuilt_of("creature", &new.name, used) {
            let _ = writeln!(out, "{line}");
        }
        out += &text;
    }
    Ok(out)
}

/// A key without its pack.
fn own_name(key: &str) -> &str {
    key.split_once(':').map_or(key, |(_, name)| name)
}

/// The creatures of the packs below by full key, each with its fields of both files and with the
/// packs' changes to it but those a profile gates (`fixes`).
fn game_creatures(below: &[[&str; 3]]) -> Result<BTreeMap<String, toml::Table>, String> {
    let mut out: BTreeMap<String, toml::Table> = BTreeMap::new();
    for [pack, core, battle] in below {
        for text in [core, battle] {
            let parsed: toml::Table = text.parse().map_err(|e| format!("{pack}: {e}"))?;
            for (table, name) in [("creature", "id"), ("creature_override", "target")] {
                let entries = parsed.get(table).and_then(toml::Value::as_array);
                let entries = entries.into_iter().flatten();
                for entry in entries.filter_map(toml::Value::as_table) {
                    if entry.contains_key("fixes") {
                        continue;
                    }
                    let key = entry.get(name).and_then(toml::Value::as_str);
                    let key = key.ok_or_else(|| format!("{pack}: a {table} without `{name}`"))?;
                    let full = match key.contains(':') {
                        true => key.to_owned(),
                        false => format!("{pack}:{key}"),
                    };
                    out.entry(full).or_default().extend(entry.clone());
                }
            }
        }
    }
    Ok(out)
}

/// A creature's fields as a row of the table (its texts are not the packs').
fn row(creature: &toml::Table, resources: &[String]) -> Result<Row, String> {
    let text = |field: &str| {
        let text = creature.get(field).and_then(toml::Value::as_str);
        text.map(str::to_owned)
            .ok_or_else(|| format!("no `{field}`"))
    };
    let pair = |field: &str| {
        let list = creature.get(field).and_then(toml::Value::as_array);
        let [low, high] = list.map_or(&[][..], Vec::as_slice) else {
            return Err(format!("`{field}` is no pair"));
        };
        Ok([fit(low, field)?, fit(high, field)?])
    };
    let costs = creature.get("cost").and_then(toml::Value::as_table);
    let mut cost = [0; RESOURCE_COUNT];
    for (key, amount) in costs.ok_or("no `cost`")? {
        let place = resources.iter().position(|r| r == own_name(key));
        let place = place.and_then(|i| cost.get_mut(i));
        *place.ok_or_else(|| format!("an unknown resource `{key}`"))? = fit(amount, "cost")?;
    }
    Ok(Row {
        name: text("name")?,
        plural: text("plural")?,
        cost,
        fight_value: number(creature, "fight_value")?,
        ai_value: number(creature, "ai_value")?,
        growth: number(creature, "growth")?,
        horde_growth: number(creature, "horde_growth")?,
        hit_points: number(creature, "hit_points")?,
        speed: number(creature, "speed")?,
        attack: number(creature, "attack")?,
        defense: number(creature, "defense")?,
        damage: pair("damage")?,
        shots: number(creature, "shots")?,
        casts: number(creature, "casts")?,
        adventure_count: pair("adventure_count")?,
        ability_text: String::new(),
        attributes: String::new(),
    })
}

/// A field of a creature as a number.
fn number<T: TryFrom<i64>>(creature: &toml::Table, field: &str) -> Result<T, String> {
    let value = creature.get(field).ok_or_else(|| format!("no `{field}`"))?;
    fit(value, field)
}

/// A value as a number.
fn fit<T: TryFrom<i64>>(value: &toml::Value, field: &str) -> Result<T, String> {
    let number = value.as_integer().and_then(|n| T::try_from(n).ok());
    number.ok_or_else(|| format!("`{field}` is {value}"))
}

/// The fields that a change of the gap-fill file gives the creature `old`.
fn from_code(change: &CreatureChange, old: &toml::Table) -> Result<String, String> {
    let mut out = String::new();
    if let Some(level) = change.level {
        if number::<u8>(old, "level")? == level {
            return Err(format!("its level is {level} without the change"));
        }
        let _ = writeln!(out, "level = {level}");
    }
    if !change.clear_flags.is_empty() {
        let flags = old.get("flags").and_then(toml::Value::as_array);
        let mut flags: Vec<&str> = (flags.into_iter().flatten())
            .filter_map(toml::Value::as_str)
            .collect();
        for flag in &change.clear_flags {
            let place = flags.iter().position(|f| f == flag);
            flags.remove(place.ok_or_else(|| format!("it has no flag `{flag}`"))?);
        }
        let flags: Vec<String> = flags.into_iter().map(quote).collect();
        let _ = writeln!(out, "flags = [{}]", flags.join(", "));
    }
    if let Some(abilities) = &change.abilities {
        let _ = writeln!(out, "abilities = [{}]", specs(abilities).join(", "));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
