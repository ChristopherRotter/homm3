//! What the `hota` pack is harvested from, opened for the harvest (E34 M2): `HotA.dat`'s entries by
//! key and `HotA_lng.lod`'s text tables by name, with checked access to their texts and records.

use std::collections::BTreeMap;

use h3_formats::lod::LodArchive;
use h3_formats::text::{TextTable, decode_windows_1252};

use super::{dat, edition, latin1};

/// `HotA.dat`'s entries by key.
#[derive(Debug)]
pub struct Dat<'a>(BTreeMap<String, dat::Entry<'a>>);

impl<'a> Dat<'a> {
    /// Opens the container.
    ///
    /// # Errors
    /// Bytes that are no `HotA.dat` ([`dat::read`]).
    pub fn read(bytes: &'a [u8]) -> Result<Self, String> {
        let entries = dat::read(bytes).map_err(|e| format!("{}: {e}", super::DAT))?;
        Ok(Self(
            entries.into_iter().map(|e| (latin1(e.key), e)).collect(),
        ))
    }

    /// The numbers of the entries whose key is `prefix` and three digits, in order.
    #[must_use]
    pub fn numbered(&self, prefix: &str) -> Vec<u32> {
        let rest = self.0.keys().filter_map(|key| key.strip_prefix(prefix));
        rest.filter(|n| n.len() == 3)
            .filter_map(|n| n.parse().ok())
            .collect()
    }

    fn entry(&self, key: &str) -> Result<&dat::Entry<'a>, String> {
        self.0
            .get(key)
            .ok_or_else(|| format!("{}: no entry `{key}`", super::DAT))
    }

    /// The string `index` of the entry `key`, decoded.
    ///
    /// # Errors
    /// No such entry or string.
    pub fn text(&self, key: &str, index: usize) -> Result<String, String> {
        self.entry(key)?
            .strings
            .get(index)
            .map(|s| decode_windows_1252(s))
            .ok_or_else(|| format!("{}: no text {index} of `{key}`", super::DAT))
    }

    /// A one-line name: the first line of the string `index` of the entry `key`.
    ///
    /// # Errors
    /// No such entry or string, or an empty one.
    pub fn name(&self, key: &str, index: usize) -> Result<String, String> {
        let text = self.text(key, index)?;
        let name = text.lines().next().unwrap_or_default().trim();
        if name.is_empty() {
            return Err(format!("{}: `{key}` has no name", super::DAT));
        }
        Ok(name.to_owned())
    }

    /// The numbers of the string `index` of the entry `key`, one list per line that starts with
    /// one: HotA's numbers carry their meaning in a `#` comment behind them, which is dropped.
    ///
    /// # Errors
    /// No such entry or string.
    pub fn rows(&self, key: &str, index: usize) -> Result<Vec<Vec<i32>>, String> {
        let text = self.text(key, index)?;
        Ok(text
            .lines()
            .map(|line| {
                let line = line.split('#').next().unwrap_or_default();
                line.split_whitespace()
                    .map_while(|n| n.parse().ok())
                    .collect()
            })
            .filter(|row: &Vec<i32>| !row.is_empty())
            .collect())
    }

    /// The record of the entry `key` as `N` little-endian i32 (its layout is the game's own).
    ///
    /// # Errors
    /// No such entry, no record, or one of another size.
    pub fn record<const N: usize>(&self, key: &str) -> Result<[i32; N], String> {
        let record = self.entry(key)?.record.unwrap_or_default();
        if record.len() != 4 * N {
            return Err(format!(
                "{}: the record of `{key}` has {} bytes, expected {}",
                super::DAT,
                record.len(),
                4 * N
            ));
        }
        let mut out = [0; N];
        for (value, bytes) in out.iter_mut().zip(record.chunks_exact(4)) {
            *value = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        Ok(out)
    }

    /// The record of the entry `key` as `N` bytes.
    ///
    /// # Errors
    /// No such entry, no record, or one of another size.
    pub fn bytes<const N: usize>(&self, key: &str) -> Result<[u8; N], String> {
        let record = self.entry(key)?.record.unwrap_or_default();
        record.try_into().map_err(|_| {
            format!(
                "{}: the record of `{key}` has {} bytes, expected {N}",
                super::DAT,
                record.len()
            )
        })
    }

    /// The trailing numbers of the entry `key`.
    ///
    /// # Errors
    /// No such entry, or fewer than `N` numbers.
    pub fn ints<const N: usize>(&self, key: &str) -> Result<[i32; N], String> {
        let ints = &self.entry(key)?.ints;
        ints.first_chunk::<N>().copied().ok_or_else(|| {
            format!(
                "{}: `{key}` has {} numbers, expected {N}",
                super::DAT,
                ints.len()
            )
        })
    }
}

/// `HotA_lng.lod`'s text tables.
#[derive(Debug)]
pub struct Lng<'a>(LodArchive<'a>);

impl<'a> Lng<'a> {
    /// Opens the archive.
    ///
    /// # Errors
    /// Bytes that are no LOD.
    pub fn read(bytes: &'a [u8]) -> Result<Self, String> {
        LodArchive::parse(bytes)
            .map(Self)
            .map_err(|e| format!("{}: {e}", edition::LNG.path))
    }

    /// The table `name` (case ignored).
    ///
    /// # Errors
    /// No such entry, or a malformed one.
    pub fn table(&self, name: &str) -> Result<TextTable, String> {
        let error = |e: String| format!("{}/{name}: {e}", edition::LNG.path);
        let bytes = self
            .0
            .read_by_name(name)
            .map_err(|e| error(e.to_string()))?
            .ok_or_else(|| error("not there".to_owned()))?;
        TextTable::parse(&bytes).map_err(|e| error(e.to_string()))
    }
}

/// The cell `column` of a table's row as a number.
///
/// # Errors
/// A missing cell or one that is no number of the wanted type, named by `what`.
pub fn number<T: std::str::FromStr>(
    row: &[String],
    column: usize,
    what: &str,
) -> Result<T, String> {
    let cell = row.get(column).map_or("", |c| c.trim());
    cell.parse()
        .map_err(|_| format!("{what}: column {column} `{cell}` is not a number"))
}

/// A record's number in the wanted type.
///
/// # Errors
/// A number out of its range, named by `what`.
pub fn fit<T: TryFrom<i32>>(value: i32, what: &str) -> Result<T, String> {
    T::try_from(value).map_err(|_| format!("{what}: {value} is out of range"))
}

#[cfg(test)]
mod tests {
    use super::super::dat::tests::build;
    use super::*;

    fn sample() -> Vec<u8> {
        let record = [1i32, -2, 3].map(i32::to_le_bytes).concat();
        build(&[(
            "monst1",
            "",
            &[
                "Newt\r\nmore",
                " ",
                "7 # cost\r\n# a comment\r\n\r\n12 -3 x 4 # two\r\n",
            ],
            Some(&record),
            &[5, 6],
        )])
    }

    #[test]
    fn an_entry_s_texts_numbers_and_record_are_read_checked() {
        let bytes = sample();
        let dat = Dat::read(&bytes).unwrap();
        assert_eq!(dat.name("monst1", 0), Ok("Newt".to_owned()));
        assert_eq!(dat.numbered("mon"), [0; 0]);
        assert_eq!(dat.rows("monst1", 2), Ok(vec![vec![7], vec![12, -3]]));
        assert_eq!(dat.record("monst1"), Ok([1, -2, 3]));
        assert_eq!(dat.ints("monst1"), Ok([5]));
        let err = |r: Result<String, String>| r.unwrap_err();
        assert_eq!(err(dat.text("monst2", 0)), "HotA.dat: no entry `monst2`");
        assert_eq!(
            err(dat.text("monst1", 3)),
            "HotA.dat: no text 3 of `monst1`"
        );
        assert_eq!(err(dat.name("monst1", 1)), "HotA.dat: `monst1` has no name");
        assert_eq!(
            dat.record::<4>("monst1").unwrap_err(),
            "HotA.dat: the record of `monst1` has 12 bytes, expected 16"
        );
        assert_eq!(
            dat.ints::<3>("monst1").unwrap_err(),
            "HotA.dat: `monst1` has 2 numbers, expected 3"
        );
        assert!(Dat::read(b"x").is_err());
    }

    #[test]
    fn a_table_is_found_by_name_and_its_cells_are_numbers() {
        let lod = h3_formats::lod::build(200, &[("A.TXT", b"x\t 7\r\ny\tz\r\n", true)]);
        let lng = Lng::read(&lod).unwrap();
        let table = lng.table("a.txt").unwrap();
        assert_eq!(number::<u8>(&table.records[0], 1, "row"), Ok(7));
        assert_eq!(
            number::<u8>(&table.records[1], 1, "row"),
            Err("row: column 1 `z` is not a number".to_owned())
        );
        assert_eq!(
            number::<u8>(&table.records[1], 2, "row"),
            Err("row: column 2 `` is not a number".to_owned())
        );
        assert_eq!(
            lng.table("b.txt").unwrap_err(),
            "Data/HotA_lng.lod/b.txt: not there"
        );
        assert!(Lng::read(b"x").is_err());
        assert_eq!(fit::<u8>(7, "n"), Ok(7));
        assert_eq!(fit::<u8>(-1, "n"), Err("n: -1 is out of range".to_owned()));
    }
}
