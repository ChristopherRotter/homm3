//! The `wog` pack (`packs/wog/`; E35 increment 2, ADR-0031): what WoG adds to SoD and changes of
//! it, harvested from the pinned edition ([`super::edition`]). `h3-harvest --wog <ERA's copy>`
//! writes it with SoD's packs.

use std::collections::BTreeMap;
use std::path::Path;

use h3_formats::exe::creature_table;
use h3_formats::text::TextTable;

use super::creatures::{self, Tables};
use super::{Resources, artifacts, commanders, edition, experience, objects, parse_table};
use crate::split::split;

/// The pack's id and folder.
pub const ID: &str = "wog";
/// The packs below it, in load order.
pub const BELOW: [(&str, (&str, &str)); 3] = [
    ("base", h3_pack_battle::BASE_PACK),
    ("ab", h3_pack_battle::AB_PACK),
    ("sod", h3_pack_battle::SOD_PACK),
];

/// What the pack is harvested from.
#[derive(Debug, Clone)]
pub struct Inputs {
    /// The creatures' tables.
    pub creatures: Tables,
    /// The artifacts' tables.
    pub artifacts: artifacts::Tables,
    /// The Commanders' tables.
    pub commanders: commanders::Tables,
    /// The stack experience's tables.
    pub experience: experience::Tables,
    /// The map's tables.
    pub objects: objects::Tables,
    /// `RESTYPES.TXT` of SoD: the tables' resource columns.
    pub resources: TextTable,
}

impl Inputs {
    /// Reads ERA's installation (or its copy) at `era` over SoD's at `sod_install`.
    ///
    /// # Errors
    /// Another edition than the pinned one, a missing file, a table or record that does not read.
    pub fn read(era: &Path, sod_install: &Path) -> Result<Self, String> {
        edition::check(era, &edition::PINNED)?;
        let read =
            |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
        let resources = Resources::load(era, sod_install)?;
        let table = |name: &str| -> Result<TextTable, String> {
            let found = resources
                .find(name)?
                .ok_or_else(|| format!("{name}: in no archive"))?;
            parse_table(&found.bytes).map_err(|e| format!("{name}: {e}"))
        };
        let sod_table = |name: &str| -> Result<TextTable, String> {
            let sod = resources.layers().last().and_then(|l| l.archives.first());
            let bytes = match sod {
                Some(archive) => archive.read(name)?,
                None => None,
            };
            TextTable::parse(&bytes.ok_or_else(|| format!("SoD's {name}: not found"))?)
                .map_err(|e| format!("SoD's {name}: {e}"))
        };
        let executable = read(&era.join(edition::EXECUTABLE))?;
        Ok(Self {
            creatures: Tables {
                wog: table(creatures::TABLE)?,
                sod: sod_table("CRTRAITS.TXT")?,
                records: creatures::records(&executable)?,
                sod_records: creature_table(&read(&sod_install.join("Heroes3.exe"))?)
                    .map_err(|e| format!("Heroes3.exe: {e}"))?,
            },
            artifacts: artifacts::Tables {
                wog: table(artifacts::TABLE)?,
                sod: sod_table("ARTRAITS.TXT")?,
            },
            commanders: commanders::Tables {
                texts: table(commanders::TEXTS)?,
                names: table(commanders::NAMES)?,
                numbers: commanders::numbers(&executable)?,
            },
            experience: experience::Tables {
                bonuses: table(experience::BONUSES)?,
                scales: table(experience::SCALES)?,
                texts: table(experience::TEXTS)?,
                steps: experience::steps(&executable)?,
            },
            objects: objects::Tables {
                banks: table(objects::BANKS)?,
                sod_banks: sod_table(objects::SOD_BANKS)?,
                dwellings: table(objects::DWELLINGS)?,
                guards: table(objects::GUARDS)?,
                templates: table(objects::TEMPLATES)?,
                numbers: objects::numbers(&executable)?,
            },
            resources: sod_table("RESTYPES.TXT")?,
        })
    }
}

/// The harvested pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    /// `core.toml`.
    pub core: String,
    /// `battle.toml`.
    pub battle: String,
    /// `adventure.toml`.
    pub adventure: String,
    /// `wog.toml`, the file of WoG's own context (the Commanders, the stack experience, what the
    /// adventure part has no term for), which no part of the engine reads yet (`WOG-STUB-3` to
    /// `WOG-STUB-7`).
    pub wog: String,
    /// Notes: what was not harvested.
    pub report: Vec<String>,
}

impl Pack {
    /// The harvested files, each with its name in the pack's folder.
    #[must_use]
    pub fn files(&self) -> [(&'static str, &str); 4] {
        [
            ("core.toml", &self.core),
            ("battle.toml", &self.battle),
            ("adventure.toml", &self.adventure),
            ("wog.toml", &self.wog),
        ]
    }
}

/// Harvests the pack.
///
/// # Errors
/// An input that is not as the oracle's, or a pack that does not compile on SoD's.
pub fn harvest(inputs: &Inputs) -> Result<Pack, String> {
    let resources: Vec<String> = inputs
        .resources
        .records
        .iter()
        .take(crate::RESOURCE_COUNT)
        .filter_map(|r| r.first())
        .map(|name| name.trim().to_owned())
        .collect();
    let creatures = creatures::harvest(&inputs.creatures, &sod_numbers("creature"), &resources)?;
    let artifacts = artifacts::harvest(&inputs.artifacts, &sod_numbers("artifact"))?;
    let text = format!("{}{}{}", header(), creatures.text, artifacts.text);
    let spells = sod_numbers("spell");
    let (core, battle) = split(&text);
    let pack = (core.as_str(), battle.as_str());
    for profile in ["base:faithful", "base:strict-fixed"] {
        let packs: Vec<(&str, &str)> = BELOW.iter().map(|(_, p)| *p).chain([pack]).collect();
        h3_pack_battle::compile(&packs, profile)
            .map_err(|e| format!("the wog pack does not compile ({profile}): {e}"))?;
    }
    let commanders = commanders::harvest(
        &inputs.commanders,
        &inputs.creatures,
        commanders::Keys {
            heroes: &sod_numbers("hero"),
            spells: &spells,
            artifacts: &numbers(ID, &core, "artifact"),
        },
    )?;
    let mut numbered = sod_numbers("creature");
    numbered.extend(creatures.numbers);
    let experience = experience::harvest(
        &inputs.experience,
        experience::Keys {
            creatures: &numbered,
            spells: &spells,
        },
    )?;
    let map = objects::harvest(
        &inputs.objects,
        objects::Keys {
            creatures: &numbered,
            heroes: &sod_numbers("hero"),
            resources: &resources,
        },
    )?;
    Ok(Pack {
        wog: format!("{WOG_HEAD}{commanders}{}{}", experience.text, map.wog),
        adventure: format!("{ADVENTURE_HEAD}{}", map.adventure),
        core,
        battle,
        report: [
            creatures.report,
            artifacts.report,
            experience.report,
            map.report,
        ]
        .concat(),
    })
}

/// The head of `adventure.toml`.
const ADVENTURE_HEAD: &str = "\
# GENERATED by h3-harvest (E35, docs/epics/E35-wog.md), as core.toml beside it says. WoG's
# adventure-map data (format: crates/h3-pack-adventure). Sources: docs/rules/surveys/E35-wog.md
# sections 5.4 and 5.8; an address is one of ERA's h3era.exe.
#
# ADV-MON-003: a random monster and a Refugee Camp's creature can be one of WoG's, as any creature of
# its level (E35 decision 27, a difference from ERA, whose draw knows SoD's 145 alone): no
# `not_random_monsters` here.
";

/// The head of `wog.toml`: what its tables mean.
const WOG_HEAD: &str = "\
# GENERATED by h3-harvest (E35, docs/epics/E35-wog.md), as core.toml beside it says. The data of
# the context `wog`: the Commanders, the stack experience and what is WoG's own on the map of In
# the Wake of Gods. NOTHING READS THIS FILE YET (WOG-STUB-3 to WOG-STUB-7): E35's increments 4 to
# 10 build what does. Sources: docs/rules/surveys/E35-wog.md sections 5.6 to 5.8; an address is one
# of ERA's h3era.exe.
#
# The Commanders. A level is counted from 1; `levels` is the experience each asks for, the first
# none. A skill has five grades (Basic 1 to Grandmaster 5); its row is what each adds to the
# number of the Commander's level, for the hit points and the damage a `percent` of it. The damage
# is the highest, the lowest half of it. An ability's or artifact's number grows by `more`: at
# `from_level` and every `every` levels after it, or after every so many `battles` won, to `most`.
# `commander_choice`: how likely the computer takes each skill, in the skills' order, by the
# hero's class.
#
# The stack experience. `steps`: each rank's share of the experience of rank 10. In a scale `gain`
# is the share of the battle's experience a stack takes, `upgrade_keeps` what an upgrade leaves of
# it, `most_per_battle` a share of `rank_10`, all in percent; `past_rank_10` is what a stack can
# gather beyond it. A list by rank goes from rank 0 to 10. `add` is added to the creature's own
# number, `percent` a share of it, `set` in its place. The bonuses with `levels` are for every
# creature of those levels; its own attack, defense, hit points, damage or speed takes the place
# of theirs, any other bonus is one more. A spell immunity lets beneficial spells through.
# `enchanted` by grade: 1 to 3 the spell at that mastery on the stack; 4 at expert on every stack
# of its side, 5 on those that do not resist it, 6 as 5 and on itself in any case.
#
# The map. `map_object`: the footprint of an object of WoG's own (adventure.toml), cells as
# [columns left, rows up] of its anchor, and the WoGify option it comes with (the Sphinx is only
# placed by it and asks its riddle without it too).
# `eighth_level`: whoever comes to such a dwelling and does not own it meets its `guards` (the places
# of an army, 1 to 7), the full number each time, and may recruit one creature that day. From the next
# first day of a week on it gives its owner one a week, to be recruited in any town of theirs with the
# upgraded dwelling of `offered_with`, beside that creature; one not taken is lost. `specialty`: a
# hero whose own is WoG's instead of SoD's. `darkness`: the shroud closes around the hero for every
# player but its allies as it moves. `any_town`: a town it rebuilds from its ashes is of any faction.
";

/// The files' head: where they come from, and the manifest.
fn header() -> String {
    format!(
        "# GENERATED by h3-harvest (E35, docs/epics/E35-wog.md) from the user's installation of\n\
         # In the Wake of Gods, {name}, on Complete's SoD tables. Do not edit by\n\
         # hand: change the harvester (crates/h3-harvest/src/wog/) and re-run it (`cargo run -p\n\
         # h3-harvest -- --install original-data/install --wog original-data/wog/era-2.304 --out packs`).\n\
         # Gameplay data and names only (OPEN-QUESTIONS Q13). The edition is pinned by its files'\n\
         # hashes (crates/h3-harvest/src/wog/edition.rs); sources: docs/rules/surveys/E35-wog.md\n\
         # sections 3.1, 5.4 and 5.5. Being built: no rule of WoG's is played yet, its creatures lack\n\
         # the abilities that are WoG's code (WOG-STUB-1) and its artifacts their effects (WOG-STUB-2).\n\n\
         [pack]\nid = \"{ID}\"\nversion = \"{version}\"\ndepends = [\"sod\"]\n",
        name = edition::NAME,
        version = edition::VERSION,
    )
}

/// SoD's `kind`s (`creature`, `artifact`, …) by original number, from what its packs record beside
/// each (`# original id N`).
#[must_use]
pub fn sod_numbers(kind: &str) -> BTreeMap<u16, String> {
    let mut out = BTreeMap::new();
    for (pack, (core, _)) in BELOW {
        out.extend(numbers(pack, core, kind));
    }
    out
}

/// The `kind`s of a pack's `core.toml` by original number, each with its key.
#[must_use]
pub fn numbers(pack: &str, core: &str, kind: &str) -> BTreeMap<u16, String> {
    let table = format!("[[{kind}]]");
    let entries = core
        .lines()
        .zip(core.lines().skip(1))
        .filter(|(head, _)| *head == table);
    entries
        .filter_map(|(_, entry)| {
            let (key, rest) = entry
                .strip_prefix("id = \"")?
                .split_once("\"  # original id ")?;
            let digits = rest.split(|c: char| !c.is_ascii_digit()).next()?;
            Some((digits.parse().ok()?, format!("{pack}:{key}")))
        })
        .collect()
}

#[cfg(test)]
mod tests;
