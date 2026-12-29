//! HotA's map objects beside the dwellings, banks and warehouses (E34 M2 T2c3c; survey
//! `E34-hota.md` §1.6, HT-22 and HT-25): the rest of the harvested part of
//! `packs/hota/adventure.toml`.
//!
//! What a visit does is code: the gap-fill file's `[[object]]` rows say it in the pack's terms, by
//! the game's class and subclass. `HotA.dat` checks each row: the object's own entry (`actobj000`
//! to `captobj001`) names it, and the numbers of the map editor's line on it (`mapeddescr0`) are the
//! row's. An object whose visit the engine has no term for is an `empty` one and named by an
//! `[[unbuilt]]` row. The monoliths' new channels are `onewaymonol0`, `-1` and `twowaymonol0`.

use std::fmt::Write as _;

use super::adventure::Sources;
use super::gapfill::{Object, Used};
use crate::{key_of, quote};

/// The entries of `HotA.dat` that name an object each, by the object's subclass, and its class.
const NAMED: [(&str, u32); 4] = [
    ("actobj", 144),
    ("picobj", 145),
    ("impobj", 146),
    ("captobj", 87),
];
/// The classes a hero visits from the neighbouring tile: the game's Prison, and those HotA adds to
/// the game's list (0x1019D200; `object_classes_not_entered`).
const NOT_ENTERED: [u32; 3] = [62, 145, 146];
/// The classes visited from above: the game's border gates, and the one HotA adds to the game's list
/// (0x1019D2BB; `object_classes_from_above`).
const FROM_ABOVE: [u32; 2] = [145, 212];
/// The map editor's lines on the objects: each a quoted text, the object's name first.
const EDITOR: (&str, usize) = ("mapeddescr0", 7);
/// The monoliths' tables (a channel a row, text 8 their names), their class and way.
const MONOLITHS: [(&str, u32, &str); 3] = [
    ("onewaymonol0", 43, "entrance"),
    ("onewaymonol1", 44, "exit"),
    ("twowaymonol0", 45, "two_way"),
];
/// The channels the game's packs have, of each way.
const GAME_CHANNELS: usize = 8;

/// The objects' text.
///
/// # Errors
/// A row `HotA.dat` says otherwise of, an object of its without a row, or a table not as expected.
pub fn write(s: &Sources<'_>, used: &mut Used) -> Result<String, String> {
    let mut out =
        "\n# HT-22: HotA's other objects; what each visit does is gapfill.toml's [[object]].\n"
            .to_owned();
    let editor = described(&s.dat.text(EDITOR.0, EDITOR.1)?);
    for o in &s.gap.object {
        object(s, o, &editor, used, &mut out)?;
    }
    for (prefix, class) in NAMED {
        let row = |n: &u32| s.gap.object.iter().any(|o| o.class == [class, *n]);
        if let Some(n) = s.dat.numbered(prefix).iter().find(|n| !row(n)) {
            return Err(format!("{prefix}{n:03} has no row in the gap-fill file"));
        }
    }
    monoliths(s, used, &mut out)?;
    Ok(out)
}

/// The quoted texts of the map editor's table, as their first lines and the numbers in the rest.
fn described(text: &str) -> Vec<(String, Vec<u32>)> {
    let quoted = text.split('"').skip(1).step_by(2);
    quoted
        .map(|text| {
            let (name, words) = text.split_once('\n').unwrap_or((text, ""));
            let numbers = words.split(|c: char| !c.is_ascii_digit());
            let numbers = numbers.filter_map(|n| n.parse().ok()).collect();
            (name.trim().to_owned(), numbers)
        })
        .collect()
}

/// One object, checked against `HotA.dat`.
fn object(
    s: &Sources<'_>,
    o: &Object,
    editor: &[(String, Vec<u32>)],
    used: &mut Used,
    out: &mut String,
) -> Result<(), String> {
    let [class, subclass] = o.class;
    if let Some((prefix, _)) = NAMED.iter().find(|(_, c)| *c == class) {
        let entry = format!("{prefix}{subclass:03}");
        let name = s.dat.name(&entry, 1)?;
        if name != o.name {
            return Err(format!("{entry} is `{name}`, not `{}`", o.name));
        }
    }
    let says: Vec<&Vec<u32>> = (editor.iter())
        .filter(|(name, _)| *name == o.name)
        .map(|(_, numbers)| numbers)
        .collect();
    if !says.contains(&&o.numbers) {
        let (name, numbers) = (&o.name, &o.numbers);
        return Err(format!(
            "`{name}`: {numbers:?}, where the map editor says {says:?}"
        ));
    }
    let unbuilt = s.gap.unbuilt_of("object_type", &o.name, used);
    let kind = match (&o.kind, unbuilt.is_empty()) {
        (Some(kind), true) => kind,
        (None, false) => "empty = {}",
        (Some(_), false) => return Err(format!("`{}` has a kind and an [[unbuilt]] row", o.name)),
        (None, true) => return Err(format!("`{}` has no kind and no [[unbuilt]] row", o.name)),
    };
    let _ = writeln!(
        out,
        "\n# original class {class} subclass {subclass}\n[[object_type]]"
    );
    for line in unbuilt {
        let _ = writeln!(out, "{line}");
    }
    let id = o.id.clone().unwrap_or_else(|| key_of(&o.name));
    let visit = if NOT_ENTERED.contains(&class) {
        "neighbour"
    } else {
        "enter"
    };
    let above = FROM_ABOVE.contains(&class);
    let mark = if o.kind_mark {
        "kind_mark = true\n"
    } else {
        ""
    };
    let _ = write!(
        out,
        "id = \"{id}\"\nname = {}\nvisit = \"{visit}\"\nfrom_above = {above}\n{mark}{kind}\n",
        quote(&o.name)
    );
    Ok(())
}

/// The monoliths' channels past the game's (ADV-TEL-001; HT-25), as the game's packs write them.
fn monoliths(s: &Sources<'_>, used: &mut Used, out: &mut String) -> Result<(), String> {
    out.push_str(
        "\n# ADV-TEL-001 (HT-25): the monoliths' new channels; an original subclass is one.\n",
    );
    for (entry, class, way) in MONOLITHS {
        let names = s.dat.text(entry, 8)?;
        for (channel, name) in names.lines().map(str::trim).enumerate() {
            if channel < GAME_CHANNELS || name.is_empty() {
                continue;
            }
            let _ = writeln!(
                out,
                "\n# original class {class} subclass {channel}\n[[object_type]]"
            );
            for line in s.gap.unbuilt_of("object_type", name, used) {
                let _ = writeln!(out, "{line}");
            }
            let _ = write!(
                out,
                "id = \"monolith_{way}_{channel}\"\nname = {}\nvisit = \"enter\"\nfrom_above = false\n\
                 monolith = {{ channel = {channel}, way = \"{way}\" }}\n",
                quote(&format!("{name} {channel}"))
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
