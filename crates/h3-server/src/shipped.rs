//! The shipped maps' identities (E24 M8 T2c3a; ADR-0018 point 8 as amended at E24 M8 T2): every
//! byte-different copy of a map the original's installations ship, by its file's name and its
//! content hash (`h3_sim::adventure::replay::map_content_hash`: identifiers and numbers,
//! ADR-0009), committed as `shipped-maps.toml` beside this crate's manifest. A host's map whose
//! hash the table lists plays as any other, but its file is never kept beside its replay nor served
//! after its game's end: the replay names it by its hash, and a client resolves it from its own
//! installation.
//!
//! **The table** (the user, E24 M8 T2c3a): the base game's 161 copies. The 160 files of the
//! Complete edition as shipped (`original-data/install/Maps`; All for One's and Ascension's are the
//! 1999 bytes the SoD and HotA installations hold, the user's Complete and WoG copies having been
//! saved again by accident), and the SoD installation's 1999 Faeries, whose bytes differ from the
//! Complete edition's (which HotA's and WoG's installations share). HotA's own maps are the hota
//! lane's to add once their format imports. `examples/original_data.rs` checks the table against
//! the staged installation and prints it again (`--print`).
//!
//! **The summaries** (E24 M8 T7b3, design-m8 §8.45): `shipped-summaries.txt` beside the table holds,
//! for each map the Complete edition ships, a hash of its summary as this server reads it at Begin
//! ([`summary_hash`]). The host's client reads the same file on its own (`h3-battle-client`'s
//! `maps::entry`, `h3-map-client`'s `setup::summary`), and a map the two read differently never
//! begins (`OtherMap`). The two workspaces share no reading, so each checks itself against the file
//! where the original data are staged: this side in `examples/original_data.rs` (which prints it
//! again: `--print-summaries`), the client's in its tests.
//!
//! *Provisional* (E24 M8 T2c3a): the file's place and its format.

use h3_map::RawMap;
use h3_protocol::codec;
use h3_protocol::wire::setup::MapSummary;
use h3_sim::adventure::replay::map_content_hash;
use serde::Deserialize;

use crate::whole::begin;
use crate::whole::host::parse_hash;

/// The committed summaries: a line per map, its content hash and its summary's.
pub const SUMMARIES: &str = include_str!("../shipped-summaries.txt");

/// The characters of a text a summary's hash holds: less than any bound cuts at.
const HASHED: usize = 200;

/// The hash of `raw`'s summary as Begin reads it: the wire's text of it, its name and description
/// their first [`HASHED`] characters, a byte only Windows-1252 has (0x80 to 0x9F) as `?`.
pub fn summary_hash(raw: &RawMap) -> u64 {
    let text = |bytes: &[u8]| {
        let own = |&b: &u8| match b {
            0x80..=0x9F => '?',
            b => char::from(b),
        };
        bytes.iter().take(HASHED).map(own).collect()
    };
    let summary = MapSummary {
        name: text(raw.header.name.as_bytes()),
        description: text(raw.header.description.as_bytes()),
        ..begin::read(raw)
    };
    map_content_hash(codec::encode_text(&summary).as_bytes())
}

/// The committed table.
const TABLE: &str = include_str!("../shipped-maps.toml");

/// The table's comment, before its rows.
const HEADER: &str = "\
# The shipped maps' identities (E24 M8 T2c3a; ADR-0018 point 8): each byte-different copy of a map
# the original's installations ship, by its file's name and its content hash
# (`h3_sim::adventure::replay::map_content_hash`). A host's map listed here is never served after
# its game's end: a client resolves it from its own installation. Faeries has two copies (the 1999
# SoD installation's and the Complete edition's). Written by
# `cargo run -p h3-server --example original_data -- --print <Maps directory>...`; read by
# `h3_server::shipped`.
";

/// One shipped copy of a map.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ShippedMap {
    /// Its file's name in the installation's `Maps`.
    pub file: String,
    /// Its content hash.
    pub hash: u64,
}

/// The table's file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "map", default)]
    maps: Vec<Row>,
}

/// One row as written: its hash as `0x` and 16 hex digits.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    file: String,
    hash: String,
}

/// The committed table's rows, by file and then hash; why it does not read.
pub fn table() -> Result<Vec<ShippedMap>, String> {
    parse(TABLE)
}

/// The rows of a table's text, which must be in order (by file, then hash), each once.
fn parse(text: &str) -> Result<Vec<ShippedMap>, String> {
    let table: Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut rows = Vec::with_capacity(table.maps.len());
    for row in table.maps {
        let hash = parse_hash(&row.hash)
            .ok_or_else(|| format!("{}: the hash is not `0x` and 16 hex digits", row.file))?;
        let map = ShippedMap {
            file: row.file,
            hash,
        };
        if rows.last().is_some_and(|last| *last >= map) {
            return Err(format!("{}: out of order or twice", map.file));
        }
        rows.push(map);
    }
    Ok(rows)
}

/// The table's text for `rows` (in order, each once), as the committed file is written.
pub fn render(rows: &[ShippedMap]) -> String {
    let mut text = String::from(HEADER);
    for row in rows {
        let file = toml::Value::String(row.file.clone());
        text.push_str(&format!(
            "\n[[map]]\nfile = {file}\nhash = \"{:#018x}\"\n",
            row.hash
        ));
    }
    text
}

/// The shipped maps' content hashes, for the server's question whether a host's map is one
/// (E24 M8 T2c3a).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Shipped {
    /// Sorted, each once.
    hashes: Vec<u64>,
}

impl Shipped {
    /// The committed table's; a table that does not read refuses the start.
    pub(crate) fn load() -> Result<Self, crate::Error> {
        let rows = table().map_err(|e| crate::Error(format!("shipped-maps.toml: {e}")))?;
        Ok(Self::of(rows.iter().map(|row| row.hash)))
    }

    /// The table of `hashes`.
    pub(crate) fn of(hashes: impl IntoIterator<Item = u64>) -> Self {
        let mut hashes: Vec<u64> = hashes.into_iter().collect();
        hashes.sort_unstable();
        hashes.dedup();
        Self { hashes }
    }

    /// These and `extra`: a test's maps counted as shipped (`config::Server::test_shipped`).
    #[cfg(test)]
    pub(crate) fn with(self, extra: &[u64]) -> Self {
        Self::of(self.hashes.into_iter().chain(extra.iter().copied()))
    }

    /// Whether the map whose content hash is `hash` is a shipped copy.
    pub(crate) fn contains(&self, hash: u64) -> bool {
        self.hashes.binary_search(&hash).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_table_reads_and_is_written_as_rendered() {
        let rows = table().unwrap();
        // The base game's copies: the Complete edition's 160 and the 1999 SoD Faeries.
        assert_eq!(rows.len(), 161);
        let faeries = rows.iter().filter(|r| r.file == "Faeries.h3m").count();
        assert_eq!(faeries, 2);
        assert_eq!(render(&rows), TABLE, "the file is the generator's");
        let shipped = Shipped::load().unwrap();
        assert!(rows.iter().all(|row| shipped.contains(row.hash)));
        assert_eq!(
            shipped.hashes.len(),
            rows.len(),
            "no two copies share a hash"
        );
        assert!(!shipped.contains(0));
    }

    #[test]
    fn the_summaries_name_each_map_once_and_hash_what_begin_reads() {
        let lines: Vec<&str> = SUMMARIES.lines().collect();
        assert_eq!(lines.len(), 159);
        assert!(lines.is_sorted());
        let hashes = lines.iter().map(|line| line.split_once(' ').unwrap());
        let shipped = Shipped::load().unwrap();
        for (map, summary) in hashes {
            assert!(shipped.contains(parse_hash(map).unwrap()), "{map}");
            assert!(parse_hash(summary).is_some(), "{summary}");
        }
        // A fact of the header or a text's character read otherwise is another hash.
        let maps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/maps");
        let bytes = std::fs::read(maps.join("e10-start-36.h3m")).unwrap();
        let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
        let hash = summary_hash(&raw);
        let mut other = raw.clone();
        other.header.difficulty ^= 1;
        assert_ne!(summary_hash(&other), hash);
        let mut other = raw.clone();
        other.players[0].human = false;
        assert_ne!(summary_hash(&other), hash);
        assert_eq!(summary_hash(&raw), hash);
    }

    #[test]
    fn a_table_out_of_order_or_with_a_bad_hash_does_not_read() {
        let row =
            |file: &str, hash: &str| format!("[[map]]\nfile = \"{file}\"\nhash = \"{hash}\"\n");
        let a = row("A.h3m", "0x0000000000000002");
        let b = row("B.h3m", "0x0000000000000001");
        assert_eq!(
            parse(&format!("{a}{b}")).unwrap(),
            [("A.h3m", 2), ("B.h3m", 1)].map(|(file, hash)| ShippedMap {
                file: file.into(),
                hash
            })
        );
        assert!(parse(&format!("{b}{a}")).is_err(), "out of order");
        assert!(parse(&format!("{a}{a}")).is_err(), "twice");
        for bad in ["2", "0x2", "0x000000000000000g", "0x00000000000000002"] {
            assert!(parse(&row("A.h3m", bad)).is_err(), "{bad}");
        }
        assert!(parse("[[map]]\nfile = \"A.h3m\"\n").is_err(), "no hash");
        assert_eq!(parse("").unwrap(), []);
        assert!(render(&[]).starts_with("# The shipped maps'"));
    }
}
