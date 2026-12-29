//! SoD's creatures as HotA changes them (E34 M2 T2d1; survey `E34-hota.md` §2: HT-35, HT-50 and the
//! data of HT-36), a `[[creature_override]]` each.
//!
//! - **The numbers** are those of `HotA_lng.lod`'s `CRTRAITS.TXT`, the table HotA plays, wherever
//!   they are not what the packs below give. HotA's start-up code writes over two of its cells
//!   only, the horde growth of the Firebird and the Phoenix (the Vault of Ashes, [`super::towns`]).
//! - **Levels, flags and abilities** are code: the gap-fill file's `[[creature_change]]` rows.

use std::fmt::Write as _;

use super::changes::Sources;
use super::content::specs;
use super::game::{Entry, override_text, own_name};
use super::gapfill::{CreatureChange, Used};
use crate::{RESOURCE_COUNT, Row, creature_rows, quote, write_row_diff};

/// The table of the creatures' numbers.
const TABLE: &str = "CRTRAITS.TXT";

/// The overrides of the game's creatures, core and battle fields as one text.
///
/// # Errors
/// A table or pack not as expected, a creature with numbers that is in no pack, or a change of the
/// gap-fill file that changes nothing.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<String, String> {
    let rows = creature_rows(&s.lng.table(TABLE)?)?;
    let resources: Vec<String> = (s.numbers.list("resource").iter().flatten())
        .map(|key| own_name(key).to_owned())
        .collect();
    let keys = s.numbers.list("creature");
    let mut out = String::new();
    for (number, new) in rows.iter().enumerate() {
        let what = format!("creature {number} `{}`", new.name);
        let named = |e: String| format!("{what}: {e}");
        let Some(key) = keys.get(number).and_then(Option::as_deref) else {
            // The game's four unused numbers.
            if new.hit_points == 0 {
                continue;
            }
            return Err(named("in no pack".to_owned()));
        };
        let old = s.game.entry("creature", key).map_err(named)?;
        let mut text = String::new();
        let old_row = row(old, &resources).map_err(named)?;
        write_row_diff(&mut text, &old_row, new, &resources);
        let changes = s.gap.creature_change.iter();
        for change in changes.filter(|c| c.names.contains(&new.name)) {
            used.insert(("creature_change", new.name.clone()));
            text += &from_code(change, old).map_err(named)?;
        }
        let unbuilt = s.gap.unbuilt_of("creature", &new.name, used);
        out += &override_text("creature_override", key, &unbuilt, &text);
    }
    Ok(out)
}

/// A creature's fields as a row of the table (its texts are not the packs').
fn row(creature: &Entry, resources: &[String]) -> Result<Row, String> {
    let mut cost = [0; RESOURCE_COUNT];
    for (key, amount) in creature.map("cost")? {
        let place = resources.iter().position(|r| r == own_name(&key));
        let place = place.and_then(|i| cost.get_mut(i));
        *place.ok_or_else(|| format!("an unknown resource `{key}`"))? = amount;
    }
    Ok(Row {
        name: creature.text("name")?.to_owned(),
        plural: creature.text("plural")?.to_owned(),
        cost,
        fight_value: creature.number("fight_value")?,
        ai_value: creature.number("ai_value")?,
        growth: creature.number("growth")?,
        horde_growth: creature.number("horde_growth")?,
        hit_points: creature.number("hit_points")?,
        speed: creature.number("speed")?,
        attack: creature.number("attack")?,
        defense: creature.number("defense")?,
        damage: creature.numbers("damage")?,
        shots: creature.number("shots")?,
        casts: creature.number("casts")?,
        adventure_count: creature.numbers("adventure_count")?,
        ability_text: String::new(),
        attributes: String::new(),
    })
}

/// The fields that a change of the gap-fill file gives the creature `old`.
fn from_code(change: &CreatureChange, old: &Entry) -> Result<String, String> {
    let mut out = String::new();
    if let Some(level) = change.level {
        if old.number::<u8>("level")? == level {
            return Err(format!("its level is {level} without the change"));
        }
        let _ = writeln!(out, "level = {level}");
    }
    if !change.clear_flags.is_empty() {
        let flags = old.items("flags").iter();
        let mut flags: Vec<&str> = flags.filter_map(toml::Value::as_str).collect();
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
