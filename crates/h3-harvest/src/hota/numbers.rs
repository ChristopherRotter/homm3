//! The original's numbers of the content, by kind (E34 M2 T2b; ADR-0031 point 9): which content
//! key a number of HotA's map format and tables stands for. The game's own numbers come from its
//! committed packs (`# original id <n>` beside each `id`, the order of the tables without one),
//! HotA's from the `hota` pack's own texts, so the lists cannot drift from the packs. Written into
//! `packs/hota/numbers.toml`, the table of the 0x20 format by sub-version that the import (E34 M3)
//! reads; the harvest itself looks HotA's references up in it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// HotA's map format (`docs/rules/surveys/E34-installation.md` §5).
pub const FORMAT: u32 = 0x20;
/// The sub-versions these numbers are for: 1.8.1's.
pub const SUB_VERSIONS: [u32; 1] = [10];

/// The kinds: a list's name in the file and the pack table whose entries it numbers.
pub const KINDS: [(&str, &str); 9] = [
    ("resources", "resource"),
    ("terrains", "terrain"),
    ("factions", "faction"),
    ("creatures", "creature"),
    ("hero_classes", "hero_class"),
    ("heroes", "hero"),
    ("secondary_skills", "secondary_skill"),
    ("spells", "spell"),
    ("artifacts", "artifact"),
];

/// The content keys by kind and number.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Numbers {
    /// Per pack table the full keys (`pack:id`) by number; `None` for a number no pack fills.
    lists: BTreeMap<&'static str, Vec<Option<String>>>,
}

impl Numbers {
    /// Reads the numbers of the packs' `core.toml` texts, given in load order as (id, text).
    ///
    /// # Errors
    /// A number given twice, or an entry whose first line is not its `id`.
    pub fn of(packs: &[(&str, &str)]) -> Result<Self, String> {
        let mut out = Self::default();
        for (pack, text) in packs {
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(table) = line
                    .strip_prefix("[[")
                    .and_then(|rest| rest.split_once("]]"))
                    .and_then(|(name, _)| KINDS.iter().find(|(_, t)| *t == name))
                    .map(|(_, table)| *table)
                else {
                    continue;
                };
                let id = lines.next().unwrap_or_default();
                let (key, rest) = id
                    .strip_prefix("id = \"")
                    .and_then(|rest| rest.split_once('"'))
                    .ok_or_else(|| format!("{pack}: `[[{table}]]` does not start with its id"))?;
                let given = rest
                    .split_once("# original id ")
                    .map(|(_, n)| n.split(|c: char| !c.is_ascii_digit()).next().unwrap_or(n))
                    .and_then(|n| n.parse::<usize>().ok());
                let number = given.unwrap_or(out.list(table).len());
                out.add(table, number, format!("{pack}:{key}"))?;
            }
        }
        Ok(out)
    }

    /// Gives `number` of a pack table its key (`pack:id`).
    ///
    /// # Errors
    /// A number that has one.
    pub fn add(&mut self, table: &'static str, number: usize, full: String) -> Result<(), String> {
        let list = self.lists.entry(table).or_default();
        if list.len() <= number {
            list.resize(number + 1, None);
        }
        if let Some(other) = &list[number] {
            return Err(format!("{table} {number} is both `{other}` and `{full}`"));
        }
        list[number] = Some(full);
        Ok(())
    }

    /// The keys of a pack table's entries by number.
    #[must_use]
    pub fn list(&self, table: &str) -> &[Option<String>] {
        self.lists.get(table).map_or(&[], Vec::as_slice)
    }

    /// The key of `number` as a pack's text refers to it: `id` for the pack's own, else `pack:id`.
    ///
    /// # Errors
    /// A number no pack fills.
    pub fn reference(&self, table: &str, number: i32, from: &str) -> Result<String, String> {
        let full = usize::try_from(number)
            .ok()
            .and_then(|n| self.list(table).get(n))
            .and_then(Option::as_deref)
            .ok_or_else(|| format!("{table} {number} is in no pack"))?;
        Ok(match full.split_once(':') {
            Some((pack, id)) if pack == from => id.to_owned(),
            _ => full.to_owned(),
        })
    }

    /// `numbers.toml`: the format, then per kind its keys in the order of their numbers, `""` for
    /// a number without content.
    #[must_use]
    pub fn to_toml(&self, header: &str) -> String {
        let mut out = header.to_owned();
        let versions: Vec<String> = SUB_VERSIONS.iter().map(u32::to_string).collect();
        let _ = writeln!(out, "\nformat = 0x{FORMAT:X}");
        let _ = writeln!(out, "sub_versions = [{}]", versions.join(", "));
        for (name, table) in KINDS {
            let _ = writeln!(out, "\n{name} = [");
            for (number, key) in self.list(table).iter().enumerate() {
                let key = key.as_deref().unwrap_or_default();
                let _ = writeln!(out, "    \"{key}\",  # {number}");
            }
            let _ = writeln!(out, "]");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "[pack]\nid = \"base\"\n\n[[terrain]]\nid = \"dirt\"\nname = \"Dirt\"\n\
                        \n[[creature]]\nid = \"imp\"  # original id 1; pending\n\
                        \n[[creature_override]]\ntarget = \"imp\"\n";
    const NEW: &str = "[[terrain]]\nid = \"moor\"\n[[creature]]\nid = \"newt\"  # original id 3\n";

    #[test]
    fn numbers_follow_the_comments_and_the_order() {
        let n = Numbers::of(&[("base", BASE), ("new", NEW)]).unwrap();
        let keys = |t| -> Vec<&str> {
            n.list(t)
                .iter()
                .map(|k| k.as_deref().unwrap_or("-"))
                .collect()
        };
        assert_eq!(keys("terrain"), ["base:dirt", "new:moor"]);
        assert_eq!(keys("creature"), ["-", "base:imp", "-", "new:newt"]);
        assert_eq!(keys("spell"), [""; 0]);
        assert_eq!(n.reference("creature", 3, "new"), Ok("newt".to_owned()));
        assert_eq!(n.reference("creature", 1, "new"), Ok("base:imp".to_owned()));
        for number in [-1, 0, 4] {
            assert_eq!(
                n.reference("creature", number, "new"),
                Err(format!("creature {number} is in no pack"))
            );
        }
    }

    #[test]
    fn the_file_lists_every_number() {
        let text = Numbers::of(&[("base", BASE), ("new", NEW)])
            .unwrap()
            .to_toml("# header\n");
        assert!(
            text.starts_with("# header\n\nformat = 0x20\nsub_versions = [10]\n\nresources = [\n")
        );
        let table: toml::Table = text.parse().unwrap();
        assert_eq!(table["format"].as_integer(), Some(32));
        let creatures: Vec<&str> = table["creatures"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect();
        assert_eq!(creatures, ["", "base:imp", "", "new:newt"]);
        assert!(text.contains("    \"new:newt\",  # 3\n"));
        for (name, _) in KINDS {
            assert!(table[name].is_array(), "{name}");
        }
    }

    #[test]
    fn a_number_twice_or_a_table_without_its_id_is_refused() {
        let twice = NEW.replace("original id 3", "original id 1");
        assert_eq!(
            Numbers::of(&[("base", BASE), ("new", &twice)]),
            Err("creature 1 is both `base:imp` and `new:newt`".to_owned())
        );
        assert_eq!(
            Numbers::of(&[("base", "[[hero]]\nname = \"X\"\n")]),
            Err("base: `[[hero]]` does not start with its id".to_owned())
        );
    }
}
