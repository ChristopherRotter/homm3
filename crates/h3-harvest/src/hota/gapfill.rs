//! The `hota` pack's gap-fill file (`gapfill.toml` beside this module; E34 M2 T2b): facts HotA's
//! data files do not hold, each with a labelled source, as the game's own ([`crate::gapfill`]).

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::gapfill::Source;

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
        for id in gap.faction.iter().flat_map(|f| &f.sources) {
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
