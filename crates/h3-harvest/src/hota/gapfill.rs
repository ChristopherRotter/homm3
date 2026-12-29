//! The `hota` pack's gap-fill file (`gapfill.toml` beside this module; E34 M2 T2b): facts HotA's
//! data files do not hold, each with a labelled source, as the game's own ([`crate::gapfill`]).

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::gapfill::{AbilitySpec, Source};

/// The gap-fill file shipped with the harvester.
pub const GAPFILL: &str = include_str!("gapfill.toml");

/// The parsed file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapFill {
    /// Labelled sources.
    pub source: Vec<Source>,
    /// HotA's factions in town order, from the first number after the game's.
    pub faction: Vec<Faction>,
    /// What the creatures do beyond their numbers and flags, in the packs' terms.
    #[serde(default)]
    pub creature_abilities: Vec<Given>,
    /// What the artifacts do beyond their primary skills, in the packs' terms.
    #[serde(default)]
    pub artifact_effects: Vec<Given>,
    /// The classes offered Wisdom and a magic school on the short intervals (HER-LVL-004).
    #[serde(default)]
    pub magic_classes: MagicClasses,
    /// What the engine cannot express yet.
    #[serde(default)]
    pub unbuilt: Vec<Unbuilt>,
}

/// The hero classes of [`GapFill::magic_classes`].
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MagicClasses {
    /// Their names.
    pub names: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Abilities of creatures or effects of artifacts, the same for each name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Given {
    /// The entries' names, as `HotA.dat` has them.
    pub names: Vec<String>,
    /// The abilities or effects; a reference is a key as the `hota` pack writes it.
    #[serde(alias = "effects")]
    pub abilities: Vec<AbilitySpec>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// Something of HotA's content that no term of the engine expresses yet: a comment in the pack, a
/// row of `docs/stubs.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unbuilt {
    /// The stub's id.
    pub stub: String,
    /// The pack table of the entries (`creature`, `artifact`, …).
    pub table: String,
    /// The entries' names, as `HotA.dat` has them.
    pub names: Vec<String>,
    /// What is missing, in our words.
    pub what: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A faction's facts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faction {
    /// Its name, as `HotA.dat` has it.
    pub name: String,
    /// The key of its native terrain, the game's or HotA's (BAT-TER-001).
    pub native_terrain: String,
    /// Source ids.
    pub sources: Vec<String>,
}

impl GapFill {
    /// Parses the file and checks its sources: unique, with a URL (an `original-data` source may
    /// name a `docs/` file) and a date, each used, each used one known.
    ///
    /// # Errors
    /// Syntax errors, or a source that breaks one of these.
    pub fn parse(text: &str) -> Result<Self, String> {
        let gap: Self = toml::from_str(text).map_err(|e| format!("hota gapfill: {e}"))?;
        let mut unused = BTreeSet::new();
        for s in &gap.source {
            let url = s.url.starts_with("https://")
                || (s.kind == "original-data" && s.url.starts_with("docs/"));
            if !url || s.retrieved.len() != 10 {
                return Err(format!(
                    "hota gapfill: source `{}` needs an https URL and a YYYY-MM-DD date",
                    s.id
                ));
            }
            if !unused.insert(s.id.as_str()) {
                return Err(format!("hota gapfill: source `{}` twice", s.id));
            }
        }
        let known = unused.clone();
        let given = gap.creature_abilities.iter().chain(&gap.artifact_effects);
        let cited = (gap.faction.iter().flat_map(|f| &f.sources))
            .chain(given.flat_map(|g| &g.sources))
            .chain(&gap.magic_classes.sources)
            .chain(gap.unbuilt.iter().flat_map(|u| &u.sources));
        for id in cited {
            if !known.contains(id.as_str()) {
                return Err(format!("hota gapfill: unknown source `{id}`"));
            }
            unused.remove(id.as_str());
        }
        match unused.first() {
            Some(id) => Err(format!("hota gapfill: source `{id}` is not used")),
            None => Ok(gap),
        }
    }

    /// Checks that every name of the file is an entry's that took it, as (pack table, name).
    ///
    /// # Errors
    /// The first name that none has.
    pub fn check_used(&self, used: &BTreeSet<(&'static str, String)>) -> Result<(), String> {
        let named = |table: &'static str, names: &[String]| {
            let known = |n: &&String| used.contains(&(table, (*n).clone()));
            names.iter().find(|n| !known(n)).cloned()
        };
        let creatures = self
            .creature_abilities
            .iter()
            .map(|g| ("creature", &g.names));
        let artifacts = self.artifact_effects.iter().map(|g| ("artifact", &g.names));
        let classes = std::iter::once(("hero_class", &self.magic_classes.names));
        for (table, names) in creatures.chain(artifacts).chain(classes) {
            if let Some(name) = named(table, names) {
                return Err(format!("hota gapfill: no {table} `{name}`"));
            }
        }
        for u in &self.unbuilt {
            let missing = |n: &&String| !used.iter().any(|(t, name)| *t == u.table && name == *n);
            if let Some(name) = u.names.iter().find(missing) {
                return Err(format!("hota gapfill: no {} `{name}`", u.table));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "[[source]]\nid = \"a\"\nkind = \"wiki\"\nref = \"r\"\n\
                          url = \"https://x.org\"\nretrieved = \"2026-12-29\"\n";

    fn faction(source: &str) -> String {
        format!(
            "[[faction]]\nname = \"Cove\"\nnative_terrain = \"swamp\"\nsources = [\"{source}\"]\n"
        )
    }

    fn err(text: &str) -> String {
        GapFill::parse(text).unwrap_err()
    }

    #[test]
    fn the_shipped_file_parses() {
        let gap = GapFill::parse(GAPFILL).unwrap();
        let names: Vec<&str> = gap.faction.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Cove", "Factory", "Bulwark"]);
    }

    #[test]
    fn a_source_is_labelled_and_used_once() {
        let good = SOURCE.to_owned() + &faction("a");
        assert!(GapFill::parse(&good).is_ok());
        assert!(err("nonsense").starts_with("hota gapfill: TOML"));
        assert_eq!(
            err(&(good.clone() + SOURCE)),
            "hota gapfill: source `a` twice"
        );
        assert_eq!(
            err(&(SOURCE.to_owned() + &faction("b"))),
            "hota gapfill: unknown source `b`"
        );
        let second = SOURCE.replace("\"a\"", "\"b\"");
        assert_eq!(
            err(&(good.clone() + &second)),
            "hota gapfill: source `b` is not used"
        );
        for bad in [
            good.replace("https://x.org", "docs/x.md"),
            good.replace("2026-12-29", "2026"),
        ] {
            assert!(err(&bad).contains("needs an https URL"), "{bad}");
        }
        let code = good
            .replace("https://x.org", "docs/x.md")
            .replace("\"wiki\"", "\"original-data\"");
        assert!(GapFill::parse(&code).is_ok());
    }
}
