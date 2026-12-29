//! The texts the panels show, in the adapters (E24 M3 T5a, *provisional*;
//! `docs/epics/E24-design.md` §4.7): the keys the viewer uses ([`h3_map_view::panels::KEYS`],
//! since T5b1 [`h3_map_view::status::KEYS`] and the families [`FAMILIES`], §4.8) taken from the
//! client's key catalogue (`clients/text/keys.toml`, common with the battle client; its other
//! families, the battle's, left out), their original forms read from the installation copy's text
//! tables (the archives as the game searches a name) and from its `Heroes3.exe` (the table
//! `EXE`), as the battle client's `h3-view text` reads them.
//!
//! Since E24 M5 T4c (*provisional*, design §5.28) the map client's own texts ([`own_pack`]: the
//! screens' notices, [`h3_map_view::notice::KEYS`]): keys with no original form and their messages
//! in the client's words, beside the common catalogue in a folder of their own
//! (`clients/text/map/`: the common one's own keys the battle client's tests pin, MCL-Q68).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use h3_formats::lod::LodArchive;
use h3_formats::text::TextTable;
use h3_map_view::asks::Traits;
use h3_map_view::{
    adventure_options, altar, army, asks, book, casts, clock, creature, ending, finds, garrison,
    hero, hill_fort, hover, levels, market, meeting, notice, overview, panels, popup, puzzle,
    quest_log, quest_visit, recruit, scenario_information, scholar, shipyard, split, status,
    tavern, town, turn, university, world,
};
use h3_ui::text::Catalogue;
use h3_ui::text::keys::{EXECUTABLE, Entry, Keys, KeysFile, Row, address_field};
use h3_ui::text::pack::{Pack, Tables};

use crate::files;

/// The families the viewer names by (E24 M3 T5b1, design §4.8): a hero type's name and a town's,
/// each keyed by its original id (`hero.12`, `town-name.37`: [`status::hero_key`],
/// [`status::town_key`]); since T6a1 the hints' (design §4.10): a panel item's, an object class's,
/// a hero class's, a town type's and a creature's names (`map-hint.7`, `object.54`,
/// `hero-class.2`, `town-type.0`, `creature.13`); since T6a2a an object's bonus (`map-bonus.3`,
/// design §4.11); since T6a2b the owners' and contents' names (design §4.12: a colour's, a
/// dwelling's, a resource's, a mine's, a bank's, a spell's, a Tree's price, a skill's, a seer's,
/// an artifact's); since E24 M4 T1a a normal month's and week's names (`month-name.6`,
/// `week-name.4`, design §5.1); since E24 M4 T2a2 a secondary skill's level's name, a default
/// sign's text and an artifact's pickup text (`skill-level.0`, `sign.5`, `artifact-event.7`,
/// design §5.3); since E24 M4 T2d1 a mine's box when taken (`mine-event.0`, design §5.6); since
/// E24 M6 T1b1 a creature's ability text (`creature-ability.13`, the creature dialog's,
/// `docs/epics/E24-design-m6.md` §6.1); since E24 M6 T3b1 a hero type's specialty and the hero
/// screen's labels (`hero-specialty.5`, `hero-screen.0`, §6.6); since E24 M6 T3b2b1 a specialty's
/// and a secondary skill's descriptions (`hero-specialty-text.5`, `secondary-skill-text.7`, §6.8);
/// since E24 M6 T3b2b2 a hero type's biography and an artifact's description (`hero-biography.5`,
/// `artifact-text.7`, §6.9); since E24 L3 the panels' items' right-click texts and the terrains'
/// names (`map-help.7`, `terrain-name.2`, `docs/epics/E24-design-last.md` §9.30).
pub const FAMILIES: [&str; 42] = [
    "map-help",
    "terrain-name",
    "artifact-slot",
    "hero",
    "town-name",
    "map-hint",
    "object",
    "hero-class",
    "town-type",
    "creature",
    "map-bonus",
    "keymaster",
    "player-owned",
    "dwelling1",
    "dwelling4",
    "resource",
    "mine",
    "bank",
    "spell",
    "tree-price",
    "secondary-skill",
    "seer-name",
    "primary-skill",
    "artifact",
    "player-colour",
    "month-name",
    "week-name",
    "skill-level",
    "sign",
    "artifact-event",
    "mine-event",
    "creature-ability",
    "hero-specialty",
    "hero-screen",
    "hero-specialty-text",
    "secondary-skill-text",
    "hero-biography",
    "artifact-text",
    "spell-text",
    "tavern-rumour",
    "rumour-region",
    "rumour-terrain",
];

/// The committed key catalogue (`clients/text/keys.toml`).
#[cfg(test)]
pub fn default_keys() -> PathBuf {
    keys_beside(&files::default_map())
}

/// The key catalogue beside the map client's data folder `map` (`<map>/../text/keys.toml`, as
/// `clients/map` and `clients/text` lie in a checkout): a build run elsewhere, such as a Windows
/// build on the user's machine with `--map out\win\map`, reads the catalogue copied beside it
/// (E24 M3 T7c1, *provisional*; the build's own folder is not on that machine).
pub fn keys_beside(map: &Path) -> PathBuf {
    map.join("../text/keys.toml")
}

/// The map client's own catalogue beside the common one (E24 M5 T4c): its keys, the pack of their
/// messages beside them ([`OWN_PACK`]).
pub const OWN_KEYS: &str = "map/keys.toml";

/// The map client's own pack beside its own keys ([`OWN_KEYS`]).
pub const OWN_PACK: &str = "map/en.json";

/// The map client's own texts beside the common catalogue at `catalogue` (E24 M5 T4c, design
/// §5.28, *provisional*; the module's documentation): its own keys ([`OWN_KEYS`], each of
/// [`notice::KEYS`] and, since E24 M8 T6b2, [`clock::OWN_KEYS`], since E24 L9b
/// [`quest_visit::OWN_KEYS`] among them) and their pack
/// ([`OWN_PACK`]), checked as the battle client checks
/// its own pack: an entry no key names, a placeholder its key lacks or a key it gives no message is
/// an error.
pub fn own_pack(catalogue: &Path) -> Result<Pack, String> {
    let keys_path = catalogue.with_file_name(OWN_KEYS);
    let text =
        fs::read_to_string(&keys_path).map_err(|e| format!("{}: {e}", keys_path.display()))?;
    let keys = Keys::parse(&text, &BTreeMap::new())
        .map_err(|e| format!("{}: {e}", keys_path.display()))?;
    let ours = notice::KEYS.iter().chain(&clock::OWN_KEYS);
    let ours = ours.chain(&quest_visit::OWN_KEYS);
    if let Some(id) = ours.into_iter().find(|&&id| !keys.keys.contains_key(id)) {
        return Err(format!("{}: no key `{id}`", keys_path.display()));
    }
    let path = catalogue.with_file_name(OWN_PACK);
    let json = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let pack = Pack::from_json("en", &json).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut wrong: Vec<String> = pack.check(&keys).iter().map(ToString::to_string).collect();
    wrong.extend(
        pack.lacks(&keys)
            .iter()
            .map(|id| format!("`{id}`: not given")),
    );
    if wrong.is_empty() {
        Ok(pack)
    } else {
        Err(format!("{}: {}", path.display(), wrong.join("; ")))
    }
}

/// The viewer's keys of the catalogue `text`: the panels' and the status window's
/// ([`panels::KEYS`], [`status::KEYS`]; since E24 M6 T1b1 the creature dialog's,
/// [`creature::KEYS`], since T1b2 the split dialog's, [`split::KEYS`]; since E24 M7 T2b the
/// garrison bars' and the town panel's, [`garrison::KEYS`], [`town::panel::KEYS`]; since E24 M6
/// T1c1 the army dialog's, [`army::KEYS`]; since E24 M7 T2c2a the town screen's boxes',
/// [`town::growth::KEYS`], [`town::sequence::KEYS`]; since T2c2b the description box's and the
/// dwelling's popup's, [`town::describe::KEYS`], [`town::dwelling::KEYS`]; since E24 M6 T2a the
/// recruit dialog's, [`recruit::KEYS`]; since E24 M7 T3a2 the visit's boxes',
/// [`town::visit::KEYS`]; since E24 M6 T3b1 the hero screen's, [`hero::KEYS`]; since E24 M7 T4c1
/// the hall's and the build dialog's, [`town::hall::KEYS`], [`town::build::KEYS`]; since T5c1 the
/// fort's and the guild's windows', [`town::fort::KEYS`], [`town::guild::KEYS`]; since T5c2 the
/// spell book's offer's, [`town::sequence::BOOK_KEYS`]; since T6a3 the Blacksmith's,
/// [`town::smith::KEYS`], and the Transformer's, [`town::transformer::KEYS`]; since T6b3 the
/// Thieves' Guild's, [`town::thieves::KEYS`]; since T6e4 the Castle Gate's,
/// [`town::gate::KEYS`]; since T6c3 the town events' boxes',
/// [`town::events::KEYS`]; since E24 M6 T5c1 the spell book's, [`book::KEYS`]; since E24 M6 T5d1
/// the casts' boxes', [`casts::KEYS`]; since E24 M6 T6a the Shipyard's dialog's and boxes',
/// [`shipyard::KEYS`]; since E24 M6 T6b the University's dialog's, [`university::KEYS`]; since
/// E24 M6 T6c1b the tavern dialog's, [`tavern::KEYS`]; since E24 M6 T6d1 the market window's,
/// [`market::KEYS`]; since E24 M6 T6e a Hill Fort's, [`hill_fort::KEYS`]; since E24 L10 the Kingdom
/// Overview's, [`overview::KEYS`]; since E24 M6 T6f the
/// Altar of Sacrifice's, [`altar::KEYS`]; since E24 M6 T6g the view of the world's,
/// [`world::TEXTS`]; since E24 M8 T8b the eliminations' and the end's, [`ending::KEYS`]), each
/// one it must
/// hold, and its families' ([`FAMILIES`]) over as many
/// ids as `ids` gives each.
pub fn keys(text: &str, ids: &BTreeMap<String, usize>) -> Result<Keys, String> {
    let file: KeysFile = toml::from_str(text).map_err(|e| e.to_string())?;
    // The other families' entries are the battle client's asset tables: none here.
    let entries = file
        .family
        .iter()
        .map(|f| {
            let list = f.list.clone().unwrap_or_else(|| f.id.clone());
            let count = ids.get(&list).copied().unwrap_or_default();
            let named = (0..count)
                .map(|id| Entry {
                    key: id.to_string(),
                    id,
                })
                .collect();
            (list, named)
        })
        .collect();
    let mut all = Keys::parse(text, &entries).map_err(|e| e.to_string())?;
    let mut keys = Keys::default();
    for id in panels::KEYS
        .into_iter()
        .chain(status::KEYS)
        .chain(hover::KEYS)
        .chain(hover::contents::KEYS)
        .chain(turn::KEYS)
        .chain(clock::KEYS)
        .chain(clock::CHAT_KEYS)
        .chain(ending::KEYS)
        .chain(finds::KEYS)
        .chain(finds::gifts::KEYS)
        .chain(finds::plain::KEYS)
        .chain(finds::spoils::KEYS)
        .chain(asks::KEYS)
        .chain(levels::KEYS)
        .chain(creature::KEYS)
        .chain(split::KEYS)
        .chain(town::panel::KEYS)
        .chain(town::hover::KEYS)
        .chain(town::growth::KEYS)
        .chain(town::sequence::KEYS)
        .chain(town::describe::KEYS)
        .chain(town::dwelling::KEYS)
        .chain(town::visit::KEYS)
        .chain(town::events::KEYS)
        .chain(town::hall::KEYS)
        .chain(town::build::KEYS)
        .chain(town::fort::KEYS)
        .chain(town::guild::KEYS)
        .chain(town::sequence::BOOK_KEYS)
        .chain(town::smith::KEYS)
        .chain(town::transformer::KEYS)
        .chain(town::thieves::KEYS)
        .chain(town::gate::KEYS)
        .chain(crate::town_play::REFUSALS)
        .chain(garrison::KEYS)
        .chain(army::KEYS)
        .chain(recruit::KEYS)
        .chain(hero::KEYS)
        .chain(meeting::KEYS)
        .chain(scholar::KEYS)
        .chain(book::KEYS)
        .chain(casts::KEYS)
        .chain(shipyard::KEYS)
        .chain(university::KEYS)
        .chain(tavern::KEYS)
        .chain(market::KEYS)
        .chain(hill_fort::KEYS)
        .chain(overview::KEYS)
        .chain(altar::KEYS)
        .chain(popup::KEYS)
        .chain(popup::text::KEYS)
        .chain(popup::pictures::KEYS)
        .chain(quest_log::KEYS)
        .chain(scenario_information::KEYS)
        .chain(quest_visit::KEYS)
        .chain(world::TEXTS.map(|(_, key)| key))
        .chain(
            adventure_options::TEXTS
                .into_iter()
                .flat_map(|(_, hint, help)| [hint, help]),
        )
        .chain(adventure_options::DIG)
        .chain([puzzle::TITLE])
    {
        let key = all
            .keys
            .remove(id)
            .ok_or_else(|| format!("no key `{id}`"))?;
        keys.keys.insert(id.to_string(), key);
    }
    for family in FAMILIES {
        let prefix = format!("{family}.");
        keys.keys
            .extend(all.keys.extract_if(.., |id, _| id.starts_with(&prefix)));
    }
    Ok(keys)
}

/// The ids of [`FAMILIES`] in the catalogue `text`: each family's non-blank records of its table
/// in `archives` from its first (with `by`, those whose column `by` is filled), as the original's
/// pack finds a family's record.
pub fn family_ids(
    text: &str,
    archives: &[LodArchive<'_>],
) -> Result<BTreeMap<String, usize>, String> {
    let file: KeysFile = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut ids = BTreeMap::new();
    for family in file
        .family
        .iter()
        .filter(|f| FAMILIES.contains(&f.id.as_str()))
    {
        if let Some(count) = family.count {
            // A family of records one by one (E24 M3 T6a1): its count.
            ids.insert(family.id.clone(), count);
            continue;
        }
        let name = format!("{}.TXT", family.table);
        let (_, bytes) = files::find(archives, &name)?.ok_or_else(|| format!("no {name}"))?;
        let table = TextTable::parse(&bytes).map_err(|e| format!("{name}: {e:?}"))?;
        let count = table
            .records
            .iter()
            .skip(family.first)
            .filter(|r| match family.by {
                Some(column) => r.get(column).is_some_and(|f| !f.trim().is_empty()),
                None => !r.iter().all(|f| f.trim().is_empty()),
            })
            .count();
        ids.insert(family.id.clone(), count);
    }
    Ok(ids)
}

/// The text tables `keys` name: a table's records from its `.TXT` in `archives` (where the game
/// searches it: `H3bitmap`, then `H3ab_bmp`), the executable's strings from `exe` (the table
/// [`EXECUTABLE`]: each string's address and text).
pub fn tables(keys: &Keys, archives: &[LodArchive<'_>], exe: &[u8]) -> Result<Tables, String> {
    let sources = || {
        keys.keys
            .values()
            .flat_map(|k| k.original.iter().map(|(_, source, _)| source))
    };
    let names: BTreeSet<&str> = sources().map(|s| s.table.as_str()).collect();
    let mut tables = BTreeMap::new();
    for name in names {
        if name == EXECUTABLE {
            let (_, image) =
                h3_formats::exe::identify(exe).map_err(|e| format!("Heroes3.exe: {e:?}"))?;
            let mut records = Vec::new();
            for source in sources() {
                if let Row::Address(va) = source.row {
                    let text = exe_string(exe, image.file_offset(va))
                        .ok_or_else(|| format!("Heroes3.exe: 0x{va:X}: not a string"))?;
                    records.push(vec![address_field(va), text]);
                }
            }
            tables.insert(name.to_string(), records);
            continue;
        }
        let file = format!("{name}.TXT");
        let (_, bytes) = files::find(archives, &file)?.ok_or_else(|| format!("no {file}"))?;
        let table = TextTable::parse(&bytes).map_err(|e| format!("{file}: {e:?}"))?;
        tables.insert(name.to_string(), table.records);
    }
    Ok(tables)
}

/// The growth of the creature `creature` (its record's +0x44: `CRTRAITS.TXT`'s Growth, column 11
/// of its non-blank record from record 2, as the `creature` family's records; E24 M4 T1a, the week
/// of the Deity's message, design §5.1) from `archives`. Test tooling's alone since E24 M5 T4c
/// (design §5.29): a recording's Deity's week and a situation's dwelling (`Painter::asked`); play's
/// week names the engine's growth (`Calendar::Deity`).
pub fn growth(archives: &[LodArchive<'_>], creature: u16) -> Result<i32, String> {
    let name = "CRTRAITS.TXT";
    let (_, bytes) = files::find(archives, name)?.ok_or_else(|| format!("no {name}"))?;
    let table = TextTable::parse(&bytes).map_err(|e| format!("{name}: {e:?}"))?;
    table
        .records
        .iter()
        .skip(2)
        .filter(|r| !r.iter().all(|f| f.trim().is_empty()))
        .nth(usize::from(creature))
        .and_then(|r| r.get(11)?.trim().parse().ok())
        .ok_or_else(|| format!("{name}: no growth of creature {creature}"))
}

/// Every creature's gold cost and AI value (its record's +0x38 and +0x40: `CRTRAITS.TXT`'s Gold
/// and AI Value, columns 8 and 10 of its non-blank record from record 2, as [`growth`]'s; E24 M4
/// T2b2 part A2, a monster's offer) from `archives`, by its number; a field that is no number 0.
pub fn traits(archives: &[LodArchive<'_>]) -> Result<Vec<Traits>, String> {
    let name = "CRTRAITS.TXT";
    let (_, bytes) = files::find(archives, name)?.ok_or_else(|| format!("no {name}"))?;
    let table = TextTable::parse(&bytes).map_err(|e| format!("{name}: {e:?}"))?;
    let number = |r: &[String], at: usize| r.get(at).and_then(|f| f.trim().parse().ok());
    Ok(table
        .records
        .iter()
        .skip(2)
        .filter(|r| !r.iter().all(|f| f.trim().is_empty()))
        .map(|r| Traits {
            gold: number(r, 8).unwrap_or(0),
            value: number(r, 10).unwrap_or(0),
        })
        .collect())
}

/// Every creature's hit points (its record's +0x4C: `CRTRAITS.TXT`'s Hit Points, column 13 of its
/// non-blank record from record 2, as [`traits`]'; E24 M5 T9c3, the Sirens' experience) from
/// `archives`, by its number; a field that is no number 0.
pub fn health(archives: &[LodArchive<'_>]) -> Result<Vec<i32>, String> {
    let name = "CRTRAITS.TXT";
    let (_, bytes) = files::find(archives, name)?.ok_or_else(|| format!("no {name}"))?;
    let table = TextTable::parse(&bytes).map_err(|e| format!("{name}: {e:?}"))?;
    Ok(table
        .records
        .iter()
        .skip(2)
        .filter(|r| !r.iter().all(|f| f.trim().is_empty()))
        .map(|r| r.get(13).and_then(|f| f.trim().parse().ok()).unwrap_or(0))
        .collect())
}

/// The executable's string at file offset `at`: at most 256 bytes to a NUL, each printable ASCII,
/// a space or (E24 M4 T2c: a level-up's caption, `%s\n%s` at 0x67FA38) a line break; none for any
/// other or without the NUL.
fn exe_string(exe: &[u8], at: Option<usize>) -> Option<String> {
    let tail = exe.get(at?..)?;
    let len = tail.iter().take(256).position(|&b| b == 0)?;
    let bytes = &tail[..len];
    bytes
        .iter()
        .all(|b| b.is_ascii_graphic() || matches!(b, b' ' | b'\n'))
        .then(|| bytes.iter().map(|&b| char::from(b)).collect())
}

/// The panels' texts for the installation copy `install` (its `Heroes3.exe`) and its `archives`:
/// the original's pack of the viewer's [`keys`] of the catalogue beside the data folder `map`
/// ([`keys_beside`]); a form that cannot be read is an error. Since E24 M5 T4c the map client's
/// own pack ([`own_pack`]) before it.
pub fn catalogue(
    install: &Path,
    map: &Path,
    archives: &[LodArchive<'_>],
) -> Result<Catalogue, String> {
    let path = keys_beside(map);
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let ids = family_ids(&text, archives).map_err(|e| format!("{}: {e}", path.display()))?;
    let keys = keys(&text, &ids).map_err(|e| format!("{}: {e}", path.display()))?;
    let exe_path = crate::sounds::find_ci(install, "Heroes3.exe")
        .map_err(|e| format!("{}: Heroes3.exe: {e}", install.display()))?;
    let exe = fs::read(&exe_path).map_err(|e| format!("{}: {e}", exe_path.display()))?;
    let own = own_pack(&path)?;
    let (pack, problems) = Pack::original(&keys, &tables(&keys, archives, &exe)?);
    match problems.first() {
        Some(p) => Err(format!("the original's texts: {p}")),
        None => Ok(Catalogue {
            packs: vec![own, pack],
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_viewers_keys_and_its_families_alone() {
        let text = fs::read_to_string(default_keys()).unwrap();
        let ids = BTreeMap::from([("hero".to_string(), 2), ("town-name".to_string(), 1)]);
        let keys = keys(&text, &ids).unwrap();
        assert_eq!(keys.keys.keys().map(String::as_str).collect::<Vec<_>>(), {
            let mut ids: Vec<&str> = panels::KEYS
                .into_iter()
                .chain(status::KEYS)
                .chain(hover::KEYS)
                .chain(hover::contents::KEYS)
                .chain(turn::KEYS)
                .chain(clock::KEYS)
                .chain(clock::CHAT_KEYS)
                .chain(ending::KEYS)
                .chain(finds::KEYS)
                .chain(finds::gifts::KEYS)
                .chain(finds::plain::KEYS)
                .chain(finds::spoils::KEYS)
                .chain(asks::KEYS)
                .chain(levels::KEYS)
                .chain(creature::KEYS)
                .chain(split::KEYS)
                .chain(town::panel::KEYS)
                .chain(town::hover::KEYS)
                .chain(town::growth::KEYS)
                .chain(town::sequence::KEYS)
                .chain(town::describe::KEYS)
                .chain(town::dwelling::KEYS)
                .chain(town::visit::KEYS)
                .chain(town::events::KEYS)
                .chain(town::hall::KEYS)
                .chain(town::build::KEYS)
                .chain(town::fort::KEYS)
                .chain(town::guild::KEYS)
                .chain(town::sequence::BOOK_KEYS)
                .chain(town::smith::KEYS)
                .chain(town::transformer::KEYS)
                .chain(town::thieves::KEYS)
                .chain(town::gate::KEYS)
                .chain(crate::town_play::REFUSALS)
                .chain(garrison::KEYS)
                .chain(army::KEYS)
                .chain(recruit::KEYS)
                .chain(hero::KEYS)
                .chain(meeting::KEYS)
                .chain(scholar::KEYS)
                .chain(book::KEYS)
                .chain(casts::KEYS)
                .chain(shipyard::KEYS)
                .chain(university::KEYS)
                .chain(tavern::KEYS)
                .chain(market::KEYS)
                .chain(hill_fort::KEYS)
                .chain(overview::KEYS)
                .chain(altar::KEYS)
                .chain(popup::KEYS)
                .chain(popup::text::KEYS)
                .chain(popup::pictures::KEYS)
                .chain(quest_log::KEYS)
                .chain(scenario_information::KEYS)
                .chain(quest_visit::KEYS)
                .chain(world::TEXTS.map(|(_, key)| key))
                .chain(
                    adventure_options::TEXTS
                        .into_iter()
                        .flat_map(|(_, hint, help)| [hint, help]),
                )
                .chain(adventure_options::DIG)
                .chain([puzzle::TITLE])
                .collect();
            // E24 M6 T3b1: the hero screen's specialties, listed by the heroes' ids; T3b2b1
            // their descriptions.
            ids.extend([
                "hero.0",
                "hero.1",
                "hero-specialty.0",
                "hero-specialty.1",
                "hero-specialty-text.0",
                "hero-specialty-text.1",
                "town-name.0",
            ]);
            ids.sort_unstable();
            ids
        });
        // Without ids a family has no keys; the battle's families none whatever `ids` says.
        let few = super::keys(&text, &BTreeMap::new()).unwrap();
        assert!(!few.keys.keys().any(|k| k.starts_with("hero.")));
        let missing = "[[key]]\nid = \"map.other\"\n";
        assert_eq!(keys_err(missing), "no key `map.resources.amount`");
        assert!(keys_err("[[key]]\nnot = 1\n").contains("unknown field"));
        assert!(keys_err("[[key]]\nid = \"Bad\"\n").contains("is not a key id"));
    }

    fn keys_err(text: &str) -> String {
        keys(text, &BTreeMap::new()).err().unwrap()
    }

    #[test]
    fn an_executables_string() {
        let exe = b"ab\0c\x01\0d e\0";
        assert_eq!(exe_string(exe, Some(0)).as_deref(), Some("ab"));
        assert_eq!(exe_string(exe, Some(6)).as_deref(), Some("d e"));
        assert_eq!(exe_string(exe, Some(3)), None);
        assert_eq!(exe_string(exe, None), None);
        assert_eq!(exe_string(exe, Some(99)), None);
        assert_eq!(exe_string(b"no end", Some(0)), None);
        assert_eq!(exe_string(b"%s\n%s\0", Some(0)).as_deref(), Some("%s\n%s"));
    }

    #[test]
    fn the_map_client_s_own_texts_give_its_notices() {
        // E24 M5 T4c: each notice's key, its message in the client's words.
        let own = own_pack(&default_keys()).unwrap();
        let ids: Vec<&str> = own.messages.keys().map(String::as_str).collect();
        let mut want = notice::KEYS.to_vec();
        want.extend(clock::OWN_KEYS);
        want.extend(quest_visit::OWN_KEYS);
        want.sort_unstable();
        assert_eq!(ids, want);
        let catalogue = Catalogue { packs: vec![own] };
        let text = catalogue.text("map.stub.hero", &h3_ui::text::Args::new());
        assert_eq!(text, "{Hero}\n\nThe hero screen is not available yet.");
        // Beside another catalogue: its own files checked.
        let dir = std::env::temp_dir().join(format!("h3-map-own-{}", std::process::id()));
        fs::create_dir_all(dir.join("map")).unwrap();
        let catalogue = dir.join("keys.toml");
        let own = |keys: &str, pack: &str| {
            fs::write(dir.join(OWN_KEYS), keys).unwrap();
            fs::write(dir.join(OWN_PACK), pack).unwrap();
            own_pack(&catalogue)
        };
        let all: String = notice::KEYS
            .iter()
            .chain(&clock::OWN_KEYS)
            .chain(&quest_visit::OWN_KEYS)
            .map(|id| format!("[[key]]\nid = \"{id}\"\n"))
            .collect();
        let given = |extra: &str| {
            let entries: Vec<String> = notice::KEYS
                .iter()
                .chain(&clock::OWN_KEYS)
                .chain(&quest_visit::OWN_KEYS)
                .map(|id| format!("\"{id}\": \"x\""))
                .chain((!extra.is_empty()).then(|| extra.to_string()))
                .collect();
            format!("{{ {} }}", entries.join(", "))
        };
        assert!(own(&all, &given("")).is_ok());
        let wrong = own(&all, &given("\"map.other\": \"y\"")).unwrap_err();
        assert!(
            wrong.ends_with("`map.other`: no key has this name"),
            "{wrong}"
        );
        let lacking = own(&format!("{all}[[key]]\nid = \"map.more\"\n"), &given(""));
        assert!(lacking.unwrap_err().ends_with("`map.more`: not given"));
        let short = own("[[key]]\nid = \"map.stub.hero\"\n", "{}").unwrap_err();
        assert!(short.ends_with("no key `map.stub.town`"), "{short}");
        assert!(own("[[key]]\nnot = 1\n", "{}").is_err());
        assert!(own(&all, "not json").is_err());
        fs::remove_file(dir.join(OWN_PACK)).unwrap();
        assert!(own_pack(&catalogue).is_err());
        fs::remove_dir_all(&dir).unwrap();
        assert!(own_pack(&dir.join("keys.toml")).is_err());
    }

    #[test]
    fn the_catalogue_beside_the_data_folder_given() {
        // A Windows build run in the user's checkout reads its copy beside `--map` (T7c1).
        let path = keys_beside(Path::new("out/win/map"));
        assert_eq!(path, Path::new("out/win/map/../text/keys.toml"));
        assert!(default_keys().is_file());
    }
}
