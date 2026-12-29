//! WoG's harvest (E35 T2a2, T2b; the wog lane's module, E35 decision 15): ERA 2.304 + WoG 3.9.20's
//! data as the game finds it (this file), and the `wog` pack made of it: [`edition`] pins the
//! build, [`creatures`], [`artifacts`], [`commanders`], [`experience`] and [`objects`] read the
//! content, [`pack`] writes the pack.
//!
//! - **The mods' order** (survey `docs/rules/surveys/E35-wog.md` §1.3): ERA loads the mods named
//!   in `Mods/list.txt`, and **the lower a mod is in the list, the higher its priority**: an entry
//!   in a lower mod's archive hides the same name in a higher one. The oracle reads only the mods
//!   of [`ORACLE_MODS`] (decision 8), whatever else the list names.
//! - **The archives** (§1.4): each mod's `Data/*.pac` are LOD archives ([`h3_formats::lod`]); a
//!   name is looked up ignoring ASCII case, as the game does. Two archives of one mod holding the
//!   same name are refused for that name: their order inside a mod is not known, and the oracle's
//!   mods hold no such pair. Below the mods lies SoD's `Data/H3bitmap.lod`: the 18 SoD tables WoG
//!   does not carry (§1.5; AB's `H3ab_bmp.lod` holds no table name SoD's lacks).
//! - **Loose files** under a mod's `Data/` are not resolved: the oracle's mods keep no table loose
//!   at `Data/`'s top (the check against the original data asserts it); the lists ERA reads by
//!   path (`Data/objects/*.txt`, survey §1.4) are their tasks' (T2c).
//! - **The tables** ([`parse_table`]): WoG's records end at CRLF only; a bare LF belongs to the
//!   field (the multi-line texts of `zcrexp`, `znpc00`, `zmess00`: `TRAPS.md`, "The tables";
//!   survey §3.1). Otherwise the engine's rules ([`h3_formats::text`]): fields at TAB, a field that
//!   starts with `"` runs to the next `"` followed by TAB, CR, LF or the end, a run of quotes in it
//!   reads as one. T1c's reader (the survey's counts) reads the same way.
//!
//! [`original`] checks all of this against ERA's copy (`cargo xtask verify --with-original-data`).

use std::collections::BTreeMap;
use std::path::Path;

use h3_formats::lod::{LodEntry, LodTable, read_entry};
use h3_formats::text::{TextTable, decode_windows_1252};

pub mod artifacts;
pub mod commanders;
pub mod creatures;
pub mod edition;
pub mod experience;
pub mod objects;
pub mod original;
pub mod pack;

/// The mods the oracle reads (E35 decision 8), in no order of their own: their priority is their
/// place in `Mods/list.txt`. Era Erm Framework carries no archive; it stays for WoG Scripts'
/// dependency (survey §1.3).
pub const ORACLE_MODS: [&str; 3] = ["WoG", "Era Erm Framework", "WoG Scripts"];

/// The layer under the mods: SoD's archive of text tables, as named in a `Layer`.
pub const SOD: &str = "SoD";

/// Parses `Mods/list.txt`: one mod name per line (CRLF or LF), surrounding spaces ignored, empty
/// lines skipped; the first line is the lowest priority.
///
/// # Errors
/// A mod named twice (ignoring ASCII case, as Windows' folders).
pub fn parse_mod_list(text: &str) -> Result<Vec<String>, String> {
    let mut mods: Vec<String> = Vec::new();
    for line in text.lines() {
        let name = line.trim();
        if name.is_empty() {
            continue;
        }
        if mods.iter().any(|m| m.eq_ignore_ascii_case(name)) {
            return Err(format!("Mods/list.txt names `{name}` twice"));
        }
        mods.push(name.to_owned());
    }
    Ok(mods)
}

/// The `chosen` mods in `list`'s order, lowest priority first, with the list's spelling.
///
/// # Errors
/// A chosen mod the list does not name: ERA would not load it.
pub fn mods_in_order(list: &[String], chosen: &[&str]) -> Result<Vec<String>, String> {
    if let Some(missing) = chosen
        .iter()
        .find(|c| !list.iter().any(|m| m.eq_ignore_ascii_case(c)))
    {
        return Err(format!("Mods/list.txt does not name `{missing}`"));
    }
    Ok(list
        .iter()
        .filter(|m| chosen.iter().any(|c| c.eq_ignore_ascii_case(m)))
        .cloned()
        .collect())
}

/// One LOD archive held in memory with its parsed directory.
#[derive(Debug)]
pub struct Archive {
    /// The archive's file name (`hmm35wog.pac`).
    pub file: String,
    bytes: Vec<u8>,
    table: LodTable,
}

impl Archive {
    /// Parses an archive's directory; its entries are read on demand.
    ///
    /// # Errors
    /// The archive does not parse as a LOD.
    pub fn parse(file: &str, bytes: Vec<u8>) -> Result<Self, String> {
        let table =
            LodTable::parse(&bytes, bytes.len() as u64).map_err(|e| format!("{file}: {e}"))?;
        Ok(Self {
            file: file.to_owned(),
            bytes,
            table,
        })
    }

    /// The archive's entries in table order.
    #[must_use]
    pub fn entries(&self) -> &[LodEntry] {
        self.table.entries()
    }

    /// The entry named `name` (ignoring ASCII case), inflated.
    ///
    /// # Errors
    /// The entry's data does not inflate to its size.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(entry) = self.table.find(name) else {
            return Ok(None);
        };
        let range = entry.stored_range();
        let stored = usize::try_from(range.start)
            .ok()
            .zip(usize::try_from(range.end).ok())
            .and_then(|(start, end)| self.bytes.get(start..end))
            .ok_or_else(|| format!("{}: {} lies outside the archive", self.file, entry.name))?;
        read_entry(entry, stored)
            .map(Some)
            .map_err(|e| format!("{}: {}: {e}", self.file, entry.name))
    }
}

/// One layer of the game's search: a mod's archives, or SoD's under them.
#[derive(Debug)]
pub struct Layer {
    /// The mod's name as `Mods/list.txt` spells it, or [`SOD`].
    pub name: String,
    /// Its archives, sorted by file name.
    pub archives: Vec<Archive>,
}

impl Layer {
    /// A layer of the given archives, sorted by file name.
    #[must_use]
    pub fn new(name: &str, mut archives: Vec<Archive>) -> Self {
        archives.sort_by(|a, b| a.file.cmp(&b.file));
        Self {
            name: name.to_owned(),
            archives,
        }
    }

    /// Reads a mod's archives: every `*.pac` directly in `<mod dir>/Data/` (ignoring case).
    ///
    /// # Errors
    /// A folder or archive that cannot be read or parsed.
    pub fn load_mod(name: &str, mod_dir: &Path) -> Result<Self, String> {
        let data = mod_dir.join("Data");
        let mut archives = Vec::new();
        if data.is_dir() {
            let entries =
                std::fs::read_dir(&data).map_err(|e| format!("{}: {e}", data.display()))?;
            for entry in entries {
                let path = entry
                    .map_err(|e| format!("{}: {e}", data.display()))?
                    .path();
                let is_pac = path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("pac"));
                if !is_pac || !path.is_file() {
                    continue;
                }
                let file = path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                archives.push(Archive::parse(&file, bytes)?);
            }
        }
        Ok(Self::new(name, archives))
    }

    /// The archive of this layer that holds `name`, if one does.
    ///
    /// # Errors
    /// Two archives of the layer hold it.
    pub fn holder(&self, name: &str) -> Result<Option<&Archive>, String> {
        let mut found = self
            .archives
            .iter()
            .filter(|a| a.table.find(name).is_some());
        let first = found.next();
        if let (Some(a), Some(b)) = (first, found.next()) {
            return Err(format!(
                "{}: `{name}` is in both {} and {}",
                self.name, a.file, b.file
            ));
        }
        Ok(first)
    }
}

/// Where a name was found, and its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The layer's name (a mod's, or [`SOD`]).
    pub layer: String,
    /// The archive's file name.
    pub archive: String,
    /// The entry's data.
    pub bytes: Vec<u8>,
}

/// The game's view of the archives: the mods' layers over SoD's, highest priority first.
#[derive(Debug)]
pub struct Resources {
    layers: Vec<Layer>,
}

impl Resources {
    /// `mods` in `Mods/list.txt`'s order (lowest priority first, as [`mods_in_order`] gives
    /// them), over `base` (SoD's).
    #[must_use]
    pub fn new(mods: Vec<Layer>, base: Layer) -> Self {
        let mut layers: Vec<Layer> = mods.into_iter().rev().collect();
        layers.push(base);
        Self { layers }
    }

    /// Reads the oracle's mods from an ERA installation copy (`Mods/list.txt` and each mod's
    /// `Data/*.pac`) over SoD's `Data/H3bitmap.lod` from `sod_install`.
    ///
    /// # Errors
    /// The list does not name an oracle mod, or a file cannot be read or parsed.
    pub fn load(era: &Path, sod_install: &Path) -> Result<Self, String> {
        let list_path = era.join("Mods").join("list.txt");
        let list =
            std::fs::read(&list_path).map_err(|e| format!("{}: {e}", list_path.display()))?;
        let list = parse_mod_list(&decode_windows_1252(&list))?;
        let mut mods = Vec::new();
        for name in mods_in_order(&list, &ORACLE_MODS)? {
            mods.push(Layer::load_mod(&name, &era.join("Mods").join(&name))?);
        }
        let sod = sod_install.join("Data").join("H3bitmap.lod");
        let bytes = std::fs::read(&sod).map_err(|e| format!("{}: {e}", sod.display()))?;
        let base = Layer::new(SOD, vec![Archive::parse("H3bitmap.lod", bytes)?]);
        Ok(Self::new(mods, base))
    }

    /// The layers, highest priority first (SoD's last).
    #[must_use]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// The entry the game reads for `name`: from the highest layer that holds it.
    ///
    /// # Errors
    /// Two archives of that layer hold it, or its data does not inflate.
    pub fn find(&self, name: &str) -> Result<Option<Found>, String> {
        for layer in &self.layers {
            if let Some(archive) = layer.holder(name)? {
                let bytes = archive.read(name)?.unwrap_or_default();
                return Ok(Some(Found {
                    layer: layer.name.clone(),
                    archive: archive.file.clone(),
                    bytes,
                }));
            }
        }
        Ok(None)
    }

    /// Every entry name whose extension is `ext` (ignoring case) in any layer, lowercased and
    /// sorted, each with the layer and archive that serve it.
    ///
    /// # Errors
    /// Two archives of a name's serving layer hold it.
    pub fn names_with_extension(
        &self,
        ext: &str,
    ) -> Result<BTreeMap<String, (String, String)>, String> {
        let suffix = format!(".{}", ext.to_ascii_lowercase());
        let mut out: BTreeMap<String, (String, String)> = BTreeMap::new();
        for layer in &self.layers {
            for archive in &layer.archives {
                for entry in archive.entries() {
                    let name = entry.name.to_ascii_lowercase();
                    if !name.ends_with(&suffix) {
                        continue;
                    }
                    match out.get(&name) {
                        None => {
                            out.insert(name, (layer.name.clone(), archive.file.clone()));
                        }
                        Some((l, a)) if *l == layer.name && *a != archive.file => {
                            return Err(format!(
                                "{l}: `{name}` is in both {a} and {}",
                                archive.file
                            ));
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Parses one of WoG's text tables: the engine's rules ([`TextTable::parse`]) with records ending
/// at CRLF only, a bare LF kept in its field (survey §3.1).
///
/// # Errors
/// A quoted field that is never closed.
pub fn parse_table(bytes: &[u8]) -> Result<TextTable, String> {
    let chars: Vec<char> = decode_windows_1252(bytes).chars().collect();
    let mut records = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut i = 0;
    let mut at_field_start = true;
    while i < chars.len() {
        let c = chars[i];
        if at_field_start && c == '"' {
            let mut j = i + 1;
            loop {
                match chars.get(j) {
                    None => {
                        return Err(format!(
                            "record {}: unterminated quoted field",
                            records.len() + 1
                        ));
                    }
                    Some('"') if matches!(chars.get(j + 1), None | Some('\t' | '\r' | '\n')) => {
                        break;
                    }
                    // A run of quotes reads as one, as the engine's reader.
                    Some('"') if j > i + 1 && chars.get(j - 1) == Some(&'"') => {}
                    Some(&ch) => field.push(ch),
                }
                j += 1;
            }
            i = j + 1;
            at_field_start = false;
            continue;
        }
        at_field_start = false;
        match c {
            '\t' => {
                record.push(std::mem::take(&mut field));
                at_field_start = true;
            }
            '\r' if chars.get(i + 1) == Some(&'\n') => {}
            '\n' if i > 0 && chars[i - 1] == '\r' => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
                at_field_start = true;
            }
            _ => field.push(c),
        }
        i += 1;
    }
    if !at_field_start || !record.is_empty() || !field.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(TextTable { records })
}

#[cfg(test)]
mod tests;
