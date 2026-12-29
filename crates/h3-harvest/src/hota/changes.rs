//! What HotA changes of the game's content, as the overrides of the `hota` pack (E34 M2 T2d;
//! survey `E34-hota.md` §2): the creatures ([`super::creatures`]), and here the spells (HT-37), the
//! hero classes (HT-43), the heroes (HT-42) and the artifacts (HT-41).
//!
//! The numbers are those of `HotA_lng.lod`'s tables of the game's names (and `HotA.lod`'s
//! `movement.txt`), each compared with what the packs below give ([`super::game`]): only a
//! difference is written. What code changes is in the gap-fill file: starting skills, a specialty,
//! the classes on the short offer intervals. A difference no override can express is an error.

use std::fmt::Write as _;

use h3_formats::text::TextTable;

use super::content::specs;
use super::creatures;
use super::game::{Game, fit, list, override_text};
use super::gapfill::{GapFill, Used};
use super::lod::HashedLod;
use super::numbers::Numbers;
use super::pack::ID;
use super::sources::{Lng, number};
use crate::quote;

/// The game's spells, creature abilities among them.
const SPELLS: usize = 81;
/// `SPTRAITS.TXT`'s rows that name a group.
const SPELL_GROUPS: [&str; 3] = ["Adventure Spells", "Combat Spells", "Creature Abilities"];
/// The game's hero classes.
const CLASSES: usize = 18;
/// `HCTRAITS.TXT`'s first skill weight.
const FIRST_WEIGHT: usize = 14;
/// The game's heroes.
const HEROES: usize = 156;
/// The stacks of a hero's row in `HOTRAITS.TXT`.
const STACKS: usize = 3;
/// The stack that is a war machine where the hero has one.
const MACHINE_STACK: usize = 1;
/// The game's artifacts.
const ARTIFACTS: usize = 141;
/// Gold's number.
const GOLD: i32 = 6;

/// What the changes are read from.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// `HotA_lng.lod`.
    pub lng: &'a Lng<'a>,
    /// `HotA.lod`, for `movement.txt`.
    pub lod: &'a HashedLod<'a>,
    /// The gap-fill file.
    pub gap: &'a GapFill,
    /// The packs' numbers.
    pub numbers: &'a Numbers,
    /// The packs below.
    pub game: &'a Game,
    /// The magic classes' offer intervals (HER-LVL-004).
    pub short_intervals: [u8; 2],
}

/// Every override of the game's content, core and battle fields as one text.
///
/// # Errors
/// A table or pack not as expected, a change of the gap-fill file that changes nothing, or a
/// difference that no override can express.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<String, String> {
    let mut out = creatures::write(s, used)?;
    spells(s, used, &mut out)?;
    classes(s, used, &mut out)?;
    heroes(s, used, &mut out)?;
    artifacts(s, &mut out)?;
    Ok(out)
}

/// The full key of the game's `number` of a pack table.
fn key_of<'a>(s: &Sources<'a>, table: &'static str, number: usize) -> Result<&'a str, String> {
    let key = s.numbers.list(table).get(number).and_then(Option::as_deref);
    key.ok_or_else(|| format!("{table} {number} is in no pack"))
}

/// A table's rows with a name after its two header rows, by that name.
fn named_rows(table: &TextTable) -> impl Iterator<Item = (&str, &[String])> {
    let rows = table.records.iter().skip(2);
    rows.map(|r| (r.first().map_or("", |n| n.trim()), r.as_slice()))
        .filter(|(name, _)| !name.is_empty())
}

/// The numbers from the column `first` on.
fn cells<T: std::str::FromStr, const N: usize>(
    row: &[String],
    first: usize,
    what: &str,
) -> Result<[T; N], String> {
    let cells = (first..first + N).map(|c| number(row, c, what));
    let cells = cells.collect::<Result<Vec<T>, String>>()?;
    cells
        .try_into()
        .map_err(|_| format!("{what}: fewer than {N} numbers"))
}

/// The spells' costs, powers and effects (`SPTRAITS.TXT`: the level, four schools, four costs, the
/// power, four effects from column 2 on).
fn spells(s: &Sources<'_>, used: &mut Used, out: &mut String) -> Result<(), String> {
    let table = s.lng.table("SPTRAITS.TXT")?;
    let rows: Vec<(&str, &[String])> = named_rows(&table)
        .filter(|(name, _)| !SPELL_GROUPS.contains(name))
        .collect();
    if rows.len() != SPELLS {
        return Err(format!("SPTRAITS.TXT: {} spells", rows.len()));
    }
    for (id, (name, row)) in rows.into_iter().enumerate() {
        let what = format!("spell {id} `{name}`");
        let named = |e: String| format!("{what}: {e}");
        let key = key_of(s, "spell", id)?;
        let old = s.game.entry("spell", key).map_err(named)?;
        let level: u8 = number(row, 2, &what)?;
        if old.number::<u8>("level").map_err(named)? != level {
            return Err(named(format!("level {level}: no override has it")));
        }
        let cost: [u16; 4] = cells(row, 7, &what)?;
        let power: u16 = number(row, 11, &what)?;
        let effect: [u16; 4] = cells(row, 12, &what)?;
        let mut text = String::new();
        if old.numbers::<u16, 4>("cost").map_err(named)? != cost {
            let _ = writeln!(text, "cost = {cost:?}");
        }
        if old.number::<u16>("power").map_err(named)? != power {
            let _ = writeln!(text, "power = {power}");
        }
        // A creature's ability without an effect in the table has one in the game's code.
        let blank = old.text("category").map_err(named)? == "ability" && effect == [0; 4];
        if !blank && old.numbers::<u16, 4>("effect").map_err(named)? != effect {
            let _ = writeln!(text, "effect = {effect:?}");
        }
        let unbuilt = s.gap.unbuilt_of("spell", name, used);
        *out += &override_text("spell_override", key, &unbuilt, &text);
    }
    Ok(())
}

/// The game's classes: a weight for each skill (`HCTRAITS.TXT`, HotA's two behind the game's) and
/// the offer intervals (code). Their primary skills are the game's.
fn classes(s: &Sources<'_>, used: &mut Used, out: &mut String) -> Result<(), String> {
    let table = s.lng.table("HCTRAITS.TXT")?;
    let rows: Vec<(&str, &[String])> = named_rows(&table).take(CLASSES).collect();
    for (id, (name, row)) in rows.into_iter().enumerate() {
        let what = format!("hero class {id} `{name}`");
        let named = |e: String| format!("{what}: {e}");
        let key = key_of(s, "hero_class", id)?;
        let old = s.game.entry("hero_class", key).map_err(named)?;
        let mut gains = Vec::new();
        for gain in old.items("primary_gain") {
            gains.push(list::<u8, 4>(gain, "primary_gain").map_err(named)?);
        }
        let primary: [u8; 4] = old.numbers("primary").map_err(named)?;
        let ours: [[u8; 4]; 3] = [
            cells(row, 2, &what)?,
            cells(row, 6, &what)?,
            cells(row, 10, &what)?,
        ];
        if [&[primary], gains.as_slice()].concat() != ours {
            return Err(named(format!(
                "primary skills {ours:?}: no override has them"
            )));
        }
        let mut weights = Vec::new();
        let mut same = 0;
        let before = old.map::<u8>("skill_weights").map_err(named)?;
        for (skill, full) in (0..).zip(s.numbers.list("secondary_skill")) {
            let full = full.as_deref().unwrap_or_default();
            let weight: u8 = number(row, FIRST_WEIGHT + weights_column(skill)?, &what)?;
            if weight != 0 {
                let own = s.numbers.reference("secondary_skill", skill, ID)?;
                weights.push(format!("{} = {weight}", quote(&own)));
                same += usize::from(before.get(full) == Some(&weight));
            }
        }
        let mut text = String::new();
        if same != weights.len() || same != before.len() {
            let _ = writeln!(text, "skill_weights = {{ {} }}", weights.join(", "));
        }
        if s.gap.magic_classes.names.iter().any(|n| n == name) {
            used.insert(("hero_class", name.to_owned()));
            let short = s.short_intervals;
            if old.numbers::<u8, 2>("offer_intervals").map_err(named)? == short {
                return Err(named(format!("its intervals are {short:?} without HotA")));
            }
            let _ = writeln!(text, "offer_intervals = {short:?}");
        }
        *out += &override_text("hero_class_override", key, &[], &text);
    }
    Ok(())
}

/// A skill's place among the weights.
fn weights_column(skill: i32) -> Result<usize, String> {
    usize::try_from(skill).map_err(|e| e.to_string())
}

/// The game's heroes: names and the starting army's counts (`HOTRAITS.TXT`: low, high and a word
/// for the creature, three stacks), starting skills and a specialty (code).
fn heroes(s: &Sources<'_>, used: &mut Used, out: &mut String) -> Result<(), String> {
    let table = s.lng.table("HOTRAITS.TXT")?;
    let rows: Vec<(&str, &[String])> = named_rows(&table).collect();
    if rows.len() != HEROES {
        return Err(format!("HOTRAITS.TXT: {} heroes", rows.len()));
    }
    for (id, (name, row)) in rows.into_iter().enumerate() {
        let what = format!("hero {id} `{name}`");
        let named = |e: String| format!("{what}: {e}");
        let key = key_of(s, "hero", id)?;
        let old = s.game.entry("hero", key).map_err(named)?;
        let mut text = String::new();
        if old.text("name").map_err(named)? != name {
            let _ = writeln!(text, "name = {}", quote(name));
        }
        text += &skills(s, name, old, used).map_err(named)?;
        text += &army(row, old, &what)?;
        for change in s
            .gap
            .hero_change
            .iter()
            .filter(|c| c.names.iter().any(|n| n == name))
        {
            if let Some(specialty) = &change.specialty {
                let _ = writeln!(text, "specialty = [{}]", specs(specialty).join(", "));
            }
        }
        *out += &override_text("hero_override", key, &[], &text);
    }
    Ok(())
}

/// A hero's starting army where a count of its row is not the packs'.
fn army(row: &[String], old: &super::game::Entry, what: &str) -> Result<String, String> {
    let named = |e: String| format!("{what}: {e}");
    let machine = match old.items("war_machines").len() {
        0 => None,
        1 => Some(MACHINE_STACK),
        n => return Err(named(format!("{n} war machines"))),
    };
    let army = old.items("army");
    if army.len() + usize::from(machine.is_some()) != STACKS {
        return Err(named(format!("{} stacks", army.len())));
    }
    let mut army = army.iter();
    let (mut stacks, mut changed) = (Vec::new(), false);
    for place in 0..STACKS {
        let count: [u16; 2] = cells(row, 1 + 3 * place, what)?;
        if machine == Some(place) {
            if count != [1, 1] {
                return Err(named(format!("{count:?} war machines")));
            }
            continue;
        }
        let stack = army.next().and_then(toml::Value::as_table);
        let field = |name: &str| {
            let value = stack.and_then(|s| s.get(name));
            value.ok_or_else(|| named(format!("a stack without `{name}`")))
        };
        let creature = field("creature")?.as_str().unwrap_or_default();
        let creature = old.reference("army", creature).map_err(named)?;
        changed |= list::<u16, 2>(field("count")?, "count").map_err(named)? != count;
        stacks.push(format!(
            "{{ creature = {}, count = {count:?} }}",
            quote(&creature)
        ));
    }
    Ok(if changed {
        format!("army = [{}]\n", stacks.join(", "))
    } else {
        String::new()
    })
}

/// A hero's starting skills where code changes them: a level ([`GapFill::hero_change`]), or one
/// skill for another in every hero but some ([`GapFill::skill_change`]).
fn skills(
    s: &Sources<'_>,
    name: &str,
    old: &super::game::Entry,
    used: &mut Used,
) -> Result<String, String> {
    let mut skills = Vec::new();
    for skill in old.items("skills") {
        let field = |name: &str| {
            let value = skill.get(name);
            value.ok_or_else(|| format!("a skill without `{name}`"))
        };
        let key = field("skill")?.as_str().unwrap_or_default();
        let level: u8 = fit(field("level")?, "level")?;
        skills.push((old.reference("skills", key)?, level));
    }
    let before = skills.clone();
    for change in s
        .gap
        .hero_change
        .iter()
        .filter(|c| c.names.iter().any(|n| n == name))
    {
        used.insert(("hero_change", name.to_owned()));
        for (skill, level) in &change.skill_levels {
            let place = skills.iter_mut().find(|(k, l)| k == skill && l != level);
            let place = place.ok_or_else(|| format!("no `{skill}` of another level"))?;
            place.1 = *level;
        }
    }
    if let Some(change) = &s.gap.skill_change {
        if change.except.iter().any(|n| n == name) {
            used.insert(("skill_change", name.to_owned()));
        } else {
            for (key, _) in skills.iter_mut().filter(|(k, _)| *k == change.from) {
                key.clone_from(&change.to);
            }
        }
    }
    if skills == before {
        return Ok(String::new());
    }
    let skills: Vec<String> = skills
        .iter()
        .map(|(key, level)| format!("{{ skill = {}, level = {level} }}", quote(key)))
        .collect();
    Ok(format!("skills = [{}]\n", skills.join(", ")))
}

/// The game's artifacts: names and costs (`artraits.txt`), and the movement of two
/// (`movement.txt`).
fn artifacts(s: &Sources<'_>, out: &mut String) -> Result<(), String> {
    let table = s.lng.table("artraits.txt")?;
    let entry = (s.lod.find(MOVEMENT_TABLE)).ok_or("HotA.lod: no movement.txt")?;
    let movement = s
        .lod
        .read(entry)
        .map_err(|e| format!("movement.txt: {e}"))?;
    let movement = TextTable::parse(&movement).map_err(|e| format!("movement.txt: {e}"))?;
    let gold = s.numbers.reference("resource", GOLD, ID)?;
    let mut items = s.gap.artifact_movement.len();
    for (id, (name, row)) in named_rows(&table).take(ARTIFACTS).enumerate() {
        let what = format!("artifact {id} `{name}`");
        let named = |e: String| format!("{what}: {e}");
        // The game has numbers without an artifact.
        let Ok(key) = key_of(s, "artifact", id) else {
            continue;
        };
        let old = s.game.entry("artifact", key).map_err(named)?;
        let mut text = String::new();
        if old.text("name").map_err(named)? != name {
            let _ = writeln!(text, "name = {}", quote(name));
        }
        // A combination's cell is blank: it costs its parts' sum.
        if !row.get(1).is_none_or(|c| c.trim().is_empty()) {
            let cost: u32 = number(row, 1, &what)?;
            let before = old.map::<u32>("cost").map_err(named)?;
            if before.values().sum::<u32>() != cost {
                let _ = writeln!(text, "cost = {{ {} = {cost} }}", quote(&gold));
            }
        }
        for m in s.gap.artifact_movement.iter().filter(|m| m.artifact == key) {
            items -= 1;
            let line = (movement.records.iter())
                .find(|r| r.get(4).is_some_and(|c| c.trim() == m.item))
                .ok_or_else(|| named(format!("movement.txt has no `{}`", m.item)))?;
            let points: u32 = number(line, 5, "movement.txt")?;
            let [effect] = old.items("effects") else {
                return Err(named("more than its movement".to_owned()));
            };
            if effect.get("kind").and_then(toml::Value::as_str) != Some(MOVEMENT) {
                return Err(named(format!("its effect is {effect}")));
            }
            let _ = writeln!(
                text,
                "effects = [{{ kind = {}, points = {points} }}]",
                quote(MOVEMENT)
            );
        }
        *out += &override_text("artifact_override", key, &[], &text);
    }
    if items != 0 {
        return Err("hota gapfill: an artifact_movement for no artifact".to_owned());
    }
    Ok(())
}

/// `HotA.lod`'s table of the movement that items and places give.
pub(super) const MOVEMENT_TABLE: &str = "movement.txt";
/// The effect of an artifact that gives land movement.
const MOVEMENT: &str = "land_movement_points";

#[cfg(test)]
mod tests;
