//! The readers against the original data (E35 T2a2's acceptance), run by `examples/original_data.rs`
//! under `cargo xtask verify --with-original-data` when ERA's copy is staged in
//! `original-data/wog/era-2.304/` (`docs/lanes/wog/TRAPS.md`, "The PC and staging").
//!
//! What is checked, each against a committed source: the oracle's mods in `Mods/list.txt`'s order
//! (survey `docs/rules/surveys/E35-wog.md` §1.3); each of their archives' size (the catalogue
//! `E35-wog-era-2.304-files.tsv`) and entries by kind (§1.4); no loose table at the top of their
//! `Data/` (the readers resolve archives only); the tables each layer serves (§1.5: WoG's 78 but
//! `zsetup01.txt`, which WoG Scripts hides, WoG Scripts' 2, SoD's 18 that WoG lacks; AB's
//! `H3ab_bmp.lod` adds no table name, checked at T2a2); every table of the mods parses by CRLF;
//! the record counts T1c's own reader gave (§3.1, §1.5). Then the harvest (T2b): the pinned
//! edition, and the committed `packs/wog/` byte for byte what [`pack::harvest`] writes.

use std::collections::BTreeMap;
use std::path::Path;

use super::{ORACLE_MODS, Resources, SOD, pack, parse_table};

/// An archive as the catalogue and the survey list it.
#[derive(Debug, Clone, Copy)]
pub struct Catalogued {
    /// Its mod.
    pub mod_name: &'static str,
    /// Its file in the mod's `Data/`.
    pub file: &'static str,
    /// Its size (the catalogue, `E35-wog-era-2.304-files.tsv`).
    pub bytes: u64,
    /// Its entries by kind (survey §1.4).
    pub kinds: &'static [(&'static str, usize)],
}

const fn archive(
    mod_name: &'static str,
    file: &'static str,
    bytes: u64,
    kinds: &'static [(&'static str, usize)],
) -> Catalogued {
    Catalogued {
        mod_name,
        file,
        bytes,
        kinds,
    }
}

/// The oracle mods' archives.
pub const ARCHIVES: [Catalogued; 6] = [
    archive("WoG Scripts", "wog scripts.pac", 12_335, &[("TXT", 2)]),
    archive(
        "WoG",
        "campaigns_data.pac",
        1_364_788,
        &[("H3C", 7), ("PCX", 18)],
    ),
    archive(
        "WoG",
        "era_InterfaceAssets.pac",
        447_191,
        &[("BMP", 8), ("DEF", 65), ("PCX", 6)],
    ),
    archive(
        "WoG",
        "hmm35wog.pac",
        23_122_056,
        &[
            ("DEF", 474),
            ("FNT", 12),
            ("MSK", 336),
            ("PCX", 25),
            ("TXT", 78),
        ],
    ),
    archive(
        "WoG",
        "wog_HotaCreatureBanks.pac",
        183_549,
        &[("DEF", 17), ("MSK", 17)],
    ),
    archive(
        "WoG",
        "wog_HotaObjects.pac",
        55_524,
        &[("DEF", 10), ("MSK", 10)],
    ),
];

/// The tables each layer serves (survey §1.5).
pub const TABLES_BY_LAYER: [(&str, usize); 3] = [("WoG Scripts", 2), ("WoG", 77), (SOD, 18)];

/// Records by CRLF that T1c's reader gave (survey §3.1: the multi-line texts; §1.5: `zcrtrait`'s
/// 232 rows; `artraits`' two header rows and artifacts 0 to 170, where the engine's reader splits
/// the Bow of Seeking's description).
pub const RECORDS: [(&str, usize); 5] = [
    ("artraits.txt", 173),
    ("zcrexp.txt", 457),
    ("zcrtrait.txt", 232),
    ("zmess00.txt", 242),
    ("znpc00.txt", 258),
];

/// Checks the readers on ERA's copy at `era` over SoD's `Data/H3bitmap.lod` in `sod_install`:
/// a one-line summary, a note when the copy or SoD's archive is not staged, or every mismatch.
///
/// # Errors
/// Each mismatch, or the reason the data could not be read.
pub fn check(era: &Path, sod_install: &Path) -> Result<String, Vec<String>> {
    for needed in [
        era.join("Mods").join("list.txt"),
        sod_install.join("Data").join("H3bitmap.lod"),
        sod_install.join("Heroes3.exe"),
    ] {
        if !needed.is_file() {
            return Ok(format!(
                "WoG's readers skipped ({} is not there)",
                needed.display()
            ));
        }
    }
    let resources = Resources::load(era, sod_install).map_err(|e| vec![e])?;
    let mut out = Vec::new();
    let order: Vec<&str> = resources
        .layers()
        .iter()
        .rev()
        .skip(1)
        .map(|l| l.name.as_str())
        .collect();
    if order != ORACLE_MODS {
        out.push(format!("the mods' order is {order:?}, not {ORACLE_MODS:?}"));
    }
    out.extend(archives(era, &resources));
    out.extend(loose_tables(era));
    match tables(&resources) {
        Ok(more) => out.extend(more),
        Err(e) => out.push(e),
    }
    match pack::Inputs::read(era, sod_install).and_then(|inputs| pack::harvest(&inputs)) {
        Ok(fresh) => out.extend(committed(&fresh)),
        Err(e) => out.push(e),
    }
    if out.is_empty() {
        let tables: usize = TABLES_BY_LAYER.iter().map(|(_, n)| n).sum();
        Ok(format!(
            "WoG's readers: the oracle's mods in order, {} archives as catalogued, {tables} tables \
             served by their layers and WoG's parsed by CRLF; the committed pack is their harvest",
            ARCHIVES.len()
        ))
    } else {
        Err(out)
    }
}

/// The committed files of the pack that a fresh harvest writes otherwise.
fn committed(fresh: &pack::Pack) -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs")
        .join(pack::ID);
    [("core.toml", &fresh.core), ("battle.toml", &fresh.battle)]
        .into_iter()
        .filter(|(file, text)| {
            let found = std::fs::read_to_string(folder.join(file)).unwrap_or_default();
            found.replace("\r\n", "\n") != **text
        })
        .map(|(file, _)| format!("packs/{}/{file} is not what the harvest writes", pack::ID))
        .collect()
}

/// The archives' sizes and entries by kind.
fn archives(era: &Path, resources: &Resources) -> Vec<String> {
    let mut out = Vec::new();
    let mods = resources.layers().iter().filter(|l| l.name != SOD);
    let loaded: usize = mods.clone().map(|l| l.archives.len()).sum();
    if loaded != ARCHIVES.len() {
        out.push(format!(
            "{loaded} archives in the mods, not {}",
            ARCHIVES.len()
        ));
    }
    for Catalogued {
        mod_name: name,
        file,
        bytes,
        kinds,
    } in ARCHIVES
    {
        let path = era.join("Mods").join(name).join("Data").join(file);
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if size != bytes {
            out.push(format!("{}: {size} bytes, not {bytes}", path.display()));
        }
        let archive = mods
            .clone()
            .filter(|l| l.name == name)
            .flat_map(|l| &l.archives)
            .find(|a| a.file == file);
        let Some(archive) = archive else {
            out.push(format!("{name}: {file} not loaded"));
            continue;
        };
        let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
        for entry in archive.entries() {
            let kind = entry
                .name
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_uppercase();
            *by_kind.entry(kind).or_default() += 1;
        }
        let want: BTreeMap<String, usize> =
            kinds.iter().map(|(k, n)| ((*k).to_owned(), *n)).collect();
        if by_kind != want {
            out.push(format!("{file}: entries {by_kind:?}, not {want:?}"));
        }
    }
    out
}

/// A `.txt` file at the top of an oracle mod's `Data/`, which the readers would not resolve.
fn loose_tables(era: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for name in ORACLE_MODS {
        let data = era.join("Mods").join(name).join("Data");
        for entry in std::fs::read_dir(&data).into_iter().flatten().flatten() {
            let path = entry.path();
            let txt = path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("txt"));
            if txt && path.is_file() {
                out.push(format!("{}: a loose table", path.display()));
            }
        }
    }
    out
}

/// The tables each layer serves, and the mods' tables by CRLF.
fn tables(resources: &Resources) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let names = resources.names_with_extension("txt")?;
    for (layer, want) in TABLES_BY_LAYER {
        let got = names.values().filter(|(l, _)| l == layer).count();
        if got != want {
            out.push(format!("{layer} serves {got} tables, not {want}"));
        }
    }
    for (name, (layer, _)) in &names {
        if layer == SOD {
            continue;
        }
        let bytes = resources.find(name)?.map(|f| f.bytes).unwrap_or_default();
        let records = match parse_table(&bytes) {
            Ok(table) => table.records.len(),
            Err(e) => {
                out.push(format!("{name}: {e}"));
                continue;
            }
        };
        if let Some((_, want)) = RECORDS.iter().find(|(n, _)| n == name)
            && records != *want
        {
            out.push(format!("{name}: {records} records by CRLF, not {want}"));
        }
    }
    for (name, _) in RECORDS {
        if !names.contains_key(name) {
            out.push(format!("{name}: not found"));
        }
    }
    Ok(out)
}
