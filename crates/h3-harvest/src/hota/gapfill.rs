//! The `hota` pack's gap-fill file (`gapfill.toml` beside this module; E34 M2 T2b): facts HotA's
//! data files do not hold, each with a labelled source, as the game's own ([`crate::gapfill`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::gapfill::{AbilitySpec, Source};

/// The gap-fill file shipped with the harvester.
pub const GAPFILL: &str = include_str!("gapfill.toml");

/// The names of the file that an entry took, as (pack table, name).
pub type Used = BTreeSet<(&'static str, String)>;

/// The parsed file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapFill {
    /// Labelled sources.
    pub source: Vec<Source>,
    /// HotA's factions in town order, from the first number after the game's.
    pub faction: Vec<Faction>,
    /// The factions' towns and what HotA adds to the game's.
    #[serde(default)]
    pub towns: Option<Towns>,
    /// What the creatures do beyond their numbers and flags, in the packs' terms.
    #[serde(default)]
    pub creature_abilities: Vec<Given>,
    /// What HotA's code changes of the game's creatures ([`super::creatures`]).
    #[serde(default)]
    pub creature_change: Vec<CreatureChange>,
    /// What HotA's code changes of the game's heroes ([`super::changes`]).
    #[serde(default)]
    pub hero_change: Vec<HeroChange>,
    /// The starting skill HotA's code gives the game's heroes for another.
    #[serde(default)]
    pub skill_change: Option<SkillChange>,
    /// The game's artifacts whose land movement is in `movement.txt`.
    #[serde(default)]
    pub artifact_movement: Vec<ArtifactMovement>,
    /// What HotA's code changes of the game's buildings' requirements ([`super::parts`]).
    #[serde(default)]
    pub requirement: Vec<Requirement>,
    /// What the artifacts do beyond their primary skills, in the packs' terms.
    #[serde(default)]
    pub artifact_effects: Vec<Given>,
    /// The classes offered Wisdom and a magic school on the short intervals (HER-LVL-004).
    #[serde(default)]
    pub magic_classes: MagicClasses,
    /// What the engine cannot express yet.
    #[serde(default)]
    pub unbuilt: Vec<Unbuilt>,
    /// The rules of the game HotA changes, each a switch its lane builds.
    #[serde(default)]
    pub rule_change: Vec<RuleChange>,
    /// The map's objects that no table of HotA's lists with what they do ([`super::objects`]).
    #[serde(default)]
    pub object: Vec<Object>,
}

/// A rule of the game HotA changes: the switch proposed for it (ADR-0031 point 4) and HotA's
/// variant, for the lane that builds it (E34's M4 and M7).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleChange {
    /// The switch's name, `<context>.<aspect>`.
    pub switch: String,
    /// The survey's items (`E34-hota.md` §6).
    pub items: Vec<String>,
    /// HotA's variant.
    pub what: String,
    /// The sources.
    pub sources: Vec<String>,
}

/// A map object: what its visit does, read in code (HT-22).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    /// Its name in HotA's data.
    pub name: String,
    /// Its original class and subclass.
    pub class: [u32; 2],
    /// Its id, where it is not its name's.
    pub id: Option<String>,
    /// The numbers of the map editor's line on it, in order.
    #[serde(default)]
    pub numbers: Vec<u32>,
    /// Whether its visit marks it for the visitor's team (`kind_mark`).
    #[serde(default)]
    pub kind_mark: bool,
    /// Its kind table as the pack writes it; none for one an `[[unbuilt]]` row names.
    pub kind: Option<String>,
    /// Where it is read.
    pub sources: Vec<String>,
}

/// A change of the game's creatures that no table of HotA's holds, the same for each name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureChange {
    /// The creatures' names, as `CRTRAITS.TXT` has them.
    pub names: Vec<String>,
    /// The new level, from 1.
    pub level: Option<u8>,
    /// The flags it loses, by their pack names.
    #[serde(default)]
    pub clear_flags: Vec<String>,
    /// All its abilities in battle, in the packs' terms; none for the ones it has.
    pub abilities: Option<Vec<AbilitySpec>>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A change of the game's heroes that no table of HotA's holds, the same for each name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroChange {
    /// The heroes' names, as `HOTRAITS.TXT` has them.
    pub names: Vec<String>,
    /// The new levels of starting skills, by full key.
    #[serde(default)]
    pub skill_levels: BTreeMap<String, u8>,
    /// The new specialty, in the packs' terms.
    pub specialty: Option<Vec<AbilitySpec>>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// [`GapFill::skill_change`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillChange {
    /// The skill's full key.
    pub from: String,
    /// The one the heroes have for it, as the pack refers to it.
    pub to: String,
    /// The heroes that keep the first, by name.
    pub except: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// An artifact whose land movement is a line of `movement.txt`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactMovement {
    /// The line's item.
    pub item: String,
    /// The artifact's full key.
    pub artifact: String,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A change of what buildings of a game's town require, each a set of every building behind it (the
/// game's masks); the buildings are original ids.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    /// The faction's full key.
    pub faction: String,
    /// The buildings.
    pub buildings: Vec<u8>,
    /// What they no longer require.
    #[serde(default)]
    pub without: Vec<u8>,
    /// What they require besides.
    #[serde(default)]
    pub with: Vec<u8>,
    /// Source ids.
    pub sources: Vec<String>,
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

/// The town part's facts (T2c2). A building is its original id (0 to 43).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Towns {
    /// Castle's row of the map's building slots, which the new towns' rows start from.
    pub castle_slots: SlotRow,
    /// The factions' towns.
    pub town: Vec<Town>,
    /// The Skeleton Transformer's new dragons.
    pub transformer: Transformer,
    /// Conflux's Vault of Ashes.
    pub vault: Vault,
}

/// A faction's town.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Town {
    /// The faction's name, as `HotA.dat` has it.
    pub name: String,
    /// What the Resource Silo gives a day.
    pub silo: BTreeMap<String, u32>,
    /// The moat's damage (BAT-SIE-005).
    pub moat_damage: u16,
    /// The hit points each part of the walls has beyond its record's.
    #[serde(default)]
    pub wall_bonus: u8,
    /// The artifact the Blacksmith sells, as the pack refers to it.
    pub war_machine: String,
    /// The part of the puzzle's picture names after `puz`.
    pub puzzle: String,
    /// The slots of the map whose building is not Castle's ([`Towns::castle_slots`]), as
    /// [slot, building], -1 for none.
    pub slots: Vec<[i8; 2]>,
    /// Building 6's cost, when it is no Shipyard.
    #[serde(default)]
    pub special_6: Option<BTreeMap<String, u32>>,
    /// Dwellings beside the fourteen, by creature line (from 1) and step (from 0).
    #[serde(default)]
    pub dwellings: Vec<Dwelling>,
    /// What the town's own buildings do, in the packs' terms.
    pub roles: Vec<Role>,
    /// The game's creature that is the town's first, when HotA's data name none.
    #[serde(default)]
    pub first_creature: Option<usize>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// A dwelling of [`Town::dwellings`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dwelling {
    /// The building.
    pub building: u8,
    /// The creature line, from 1.
    pub line: u8,
    /// Its step, from 0.
    pub step: u8,
}

/// Roles of [`Town::roles`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    /// The building.
    pub building: u8,
    /// The fields of its pack record.
    pub role: toml::Table,
}

/// [`Towns::castle_slots`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotRow {
    /// The building of each slot, -1 for none.
    pub row: Vec<i8>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// [`Towns::transformer`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transformer {
    /// The names of the creatures that become Bone Dragons (TWN-TRF-001).
    pub dragons: Vec<String>,
    /// Source ids.
    pub sources: Vec<String>,
}

/// [`Towns::vault`]: a horde building onto a game's town.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vault {
    /// The town, as the pack refers to it.
    pub faction: String,
    /// The entry of `HotA.dat` that names the building.
    pub entry: String,
    /// The creature line it adds to, from 1.
    pub line: u8,
    /// The creatures of the line's steps, as the pack refers to them.
    pub creatures: [String; 2],
    /// The more creatures a week.
    pub growth: u16,
    /// The building and its upgrade's.
    pub buildings: [u8; 2],
    /// Their dwellings' keys, which each requires.
    pub requires: [String; 2],
    /// The map's slot of the first.
    pub slot: u8,
    /// Each one's cost.
    pub cost: BTreeMap<String, u32>,
    /// Source ids.
    pub sources: Vec<String>,
}

impl Towns {
    /// Every source id cited.
    fn sources(&self) -> impl Iterator<Item = &String> {
        (self.castle_slots.sources.iter())
            .chain(self.town.iter().flat_map(|t| &t.sources))
            .chain(&self.transformer.sources)
            .chain(&self.vault.sources)
    }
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
            .chain(gap.towns.iter().flat_map(Towns::sources))
            .chain(given.flat_map(|g| &g.sources))
            .chain(gap.creature_change.iter().flat_map(|c| &c.sources))
            .chain(gap.hero_change.iter().flat_map(|c| &c.sources))
            .chain(gap.skill_change.iter().flat_map(|c| &c.sources))
            .chain(gap.artifact_movement.iter().flat_map(|m| &m.sources))
            .chain(gap.requirement.iter().flat_map(|r| &r.sources))
            .chain(&gap.magic_classes.sources)
            .chain(gap.unbuilt.iter().flat_map(|u| &u.sources))
            .chain(gap.rule_change.iter().flat_map(|r| &r.sources))
            .chain(gap.object.iter().flat_map(|o| &o.sources));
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

    /// The pack's list of the rules HotA changes, by switch, as comments: a `[[switch]]` row of a
    /// switch the engine has not is an error (ADR-0031 point 4), so it comes with the rule.
    ///
    /// # Errors
    /// A switch named twice.
    // stub: HTA-STUB-12 the rules HotA changes
    pub fn rule_changes(&self) -> Result<String, String> {
        let mut out = "\n# The rules of the game HotA changes (E34 M2 T2e), each by the switch proposed for it and its\n\
             # items in the survey's section 6. None is built yet (HTA-STUB-12): the lane that builds one\n\
             # adds its `[[switch]]` row, variant `hota`, here.\n"
            .to_owned();
        let mut seen = BTreeSet::new();
        for r in &self.rule_change {
            if !seen.insert(r.switch.as_str()) {
                return Err(format!("hota gapfill: rule change `{}` twice", r.switch));
            }
            out += &format!("#   {} ({}): {}\n", r.switch, r.items.join(", "), r.what);
        }
        Ok(out)
    }

    /// The comment lines naming what the engine cannot express of `name` yet, by stub, noted in
    /// `used`:
    // stub: HTA-STUB-1 the creatures' own abilities
    // stub: HTA-STUB-2 the Cannon's shots at walls
    // stub: HTA-STUB-3 Interference, Runes and Freezing
    // stub: HTA-STUB-4 the artifacts' own effects
    // stub: HTA-STUB-5 Frederick's specialty
    // stub: HTA-STUB-6 the towns' own buildings
    // stub: HTA-STUB-7 the banks' places and the Churchyard
    // stub: HTA-STUB-9 the map objects' visits
    // stub: HTA-STUB-10 the game's creatures' changed abilities
    // stub: HTA-STUB-11 the game's spells' changed reach and rounding
    pub fn unbuilt_of(&self, table: &'static str, name: &str, used: &mut Used) -> Vec<String> {
        let mut out = Vec::new();
        for u in &self.unbuilt {
            if u.table == table && u.names.iter().any(|n| n == name) {
                out.push(format!("# not built yet ({}): {}", u.stub, u.what));
                used.insert((table, name.to_owned()));
            }
        }
        out
    }

    /// Checks that every name of the file is an entry's that took it, as (pack table, name).
    ///
    /// # Errors
    /// The first name that none has.
    pub fn check_used(&self, used: &Used) -> Result<(), String> {
        let named = |table: &'static str, names: &[String]| {
            let known = |n: &&String| used.contains(&(table, (*n).clone()));
            names.iter().find(|n| !known(n)).cloned()
        };
        let creatures = self
            .creature_abilities
            .iter()
            .map(|g| ("creature", &g.names));
        let changes = self
            .creature_change
            .iter()
            .map(|c| ("creature_change", &c.names));
        let heroes = self.hero_change.iter().map(|c| ("hero_change", &c.names));
        let except = self
            .skill_change
            .iter()
            .map(|c| ("skill_change", &c.except));
        let changes = changes.chain(heroes).chain(except);
        let artifacts = self.artifact_effects.iter().map(|g| ("artifact", &g.names));
        let classes = std::iter::once(("hero_class", &self.magic_classes.names));
        for (table, names) in creatures.chain(changes).chain(artifacts).chain(classes) {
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
    fn the_rule_changes_are_listed_by_switch_once() {
        let row = "[[rule_change]]\nswitch = \"battle.luck\"\nitems = [\"HT-1\", \"HT-2\"]\n\
                   what = \"w\"\nsources = [\"a\"]\n";
        let gap = |rows: &str| GapFill::parse(&format!("{SOURCE}{}{rows}", faction("a"))).unwrap();
        let text = gap(row).rule_changes().unwrap();
        assert!(
            text.ends_with("\n#   battle.luck (HT-1, HT-2): w\n"),
            "{text}"
        );
        assert!(text.lines().all(|l| l.is_empty() || l.starts_with('#')));
        let twice = gap(&format!("{row}{row}")).rule_changes().unwrap_err();
        assert!(twice.contains("`battle.luck` twice"), "{twice}");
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
