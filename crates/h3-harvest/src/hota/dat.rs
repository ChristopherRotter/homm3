//! `HotA.dat`, HotA's `HDAT` container (E34 M2 T2a1; our reading,
//! `docs/rules/surveys/E34-installation.md` §2; ported from the lane's tool
//! `docs/lanes/hota/tools/hota_dat.py`).
//!
//! Little-endian, neither compressed nor encrypted:
//!
//! ```text
//! "HDAT"  u32 version (2)  u32 count
//! entry:  str key  str path  u32 n  n × str  u8 has_record  [str record]  u32 m  m × i32
//! str:    u32 length, then the bytes
//! ```
//!
//! 1.8.1's file holds 433 entries: HotA's creatures, heroes, classes and town as records in the
//! game's own layouts, and whole text tables (§2's table). Its strings hold flavour text: read for
//! the harvest, never committed (E34 decision 1). Every length is checked against the input before
//! it is used, and nothing is allocated beyond what the input can hold.

use h3_formats::FormatError;

/// The container's signature.
pub const MAGIC: &[u8; 4] = b"HDAT";
/// The only version read (1.8.1's).
pub const VERSION: u32 = 2;
/// The fewest bytes an entry takes: two empty strings, `n` = 0, no record, `m` = 0.
const MIN_ENTRY: usize = 4 + 4 + 4 + 1 + 4;

/// One entry, borrowing the container's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    /// The key (`monst150`), Latin-1.
    pub key: &'a [u8],
    /// The game's path (`Monsters\monster150.str`), Latin-1; empty for a text table.
    pub path: &'a [u8],
    /// The strings: art names, names, descriptions or whole text tables (9 in every entry of
    /// 1.8.1's file).
    pub strings: Vec<&'a [u8]>,
    /// The record in the game's own layout (a creature's 116 bytes, a hero's 92, a class's 64, a
    /// town's tables), if the entry has one.
    pub record: Option<&'a [u8]>,
    /// The trailing numbers (4; 8 for heroes).
    pub ints: Vec<i32>,
}

/// Reads the whole container.
///
/// # Errors
/// Not an `HDAT` container, a version other than [`VERSION`], a count or length that runs past
/// the end, a record flag other than 0 or 1, or bytes left after the last entry.
pub fn read(data: &[u8]) -> Result<Vec<Entry<'_>>, FormatError> {
    if data.get(..4) != Some(MAGIC.as_slice()) {
        return Err(FormatError::BadMagic("HotA.dat (HDAT) container"));
    }
    let mut r = Reader { data, at: 4 };
    let version = r.u32("HDAT header")?;
    if version != VERSION {
        return Err(FormatError::OutOfRange {
            what: "HDAT version",
            value: u64::from(version),
        });
    }
    let count = r.count(MIN_ENTRY, "HDAT entry count")?;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let key = r.str("HDAT entry key")?;
        let path = r.str("HDAT entry path")?;
        let n = r.count(4, "HDAT entry string count")?;
        let strings = (0..n)
            .map(|_| r.str("HDAT entry string"))
            .collect::<Result<Vec<_>, _>>()?;
        let record = match r.u8("HDAT entry record flag")? {
            0 => None,
            1 => Some(r.str("HDAT entry record")?),
            flag => {
                return Err(FormatError::OutOfRange {
                    what: "HDAT entry record flag",
                    value: u64::from(flag),
                });
            }
        };
        let m = r.count(4, "HDAT entry number count")?;
        let ints = (0..m)
            .map(|_| r.i32("HDAT entry number"))
            .collect::<Result<Vec<_>, _>>()?;
        entries.push(Entry {
            key,
            path,
            strings,
            record,
            ints,
        });
    }
    if r.remaining() != 0 {
        return Err(FormatError::OutOfRange {
            what: "HDAT bytes after the last entry",
            value: r.remaining() as u64,
        });
    }
    Ok(entries)
}

/// A bounds-checked little-endian cursor.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        self.data.len() - self.at
    }

    fn take(&mut self, n: usize, what: &'static str) -> Result<&'a [u8], FormatError> {
        let bytes = self
            .at
            .checked_add(n)
            .and_then(|end| self.data.get(self.at..end))
            .ok_or(FormatError::Truncated {
                what,
                offset: self.at,
            })?;
        self.at += n;
        Ok(bytes)
    }

    fn word(&mut self, what: &'static str) -> Result<[u8; 4], FormatError> {
        let mut buf = [0u8; 4];
        buf.copy_from_slice(self.take(4, what)?);
        Ok(buf)
    }

    fn u8(&mut self, what: &'static str) -> Result<u8, FormatError> {
        Ok(self.take(1, what)?[0])
    }

    fn u32(&mut self, what: &'static str) -> Result<u32, FormatError> {
        self.word(what).map(u32::from_le_bytes)
    }

    fn i32(&mut self, what: &'static str) -> Result<i32, FormatError> {
        self.word(what).map(i32::from_le_bytes)
    }

    /// A u32 length, then that many bytes.
    fn str(&mut self, what: &'static str) -> Result<&'a [u8], FormatError> {
        let n = self.u32(what)?;
        self.take(usize::try_from(n).unwrap_or(usize::MAX), what)
    }

    /// A u32 count of items of at least `unit` bytes each, refused when they cannot fit in the
    /// bytes left (so a count never allocates beyond the input's size).
    fn count(&mut self, unit: usize, what: &'static str) -> Result<usize, FormatError> {
        let n = self.u32(what)?;
        usize::try_from(n)
            .ok()
            .filter(|&n| n.checked_mul(unit).is_some_and(|b| b <= self.remaining()))
            .ok_or(FormatError::OutOfRange {
                what,
                value: u64::from(n),
            })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// One synthetic entry: key, path, strings, record, numbers.
    pub(in crate::hota) type Spec<'a> =
        (&'a str, &'a str, &'a [&'a str], Option<&'a [u8]>, &'a [i32]);

    fn put(out: &mut Vec<u8>, bytes: &[u8]) {
        out.extend_from_slice(&u32::try_from(bytes.len()).unwrap().to_le_bytes());
        out.extend_from_slice(bytes);
    }

    /// A container in 1.8.1's layout (our own bytes, nothing of HotA's).
    pub(in crate::hota) fn build(entries: &[Spec<'_>]) -> Vec<u8> {
        let mut out = b"HDAT".to_vec();
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&u32::try_from(entries.len()).unwrap().to_le_bytes());
        for (key, path, strings, record, ints) in entries {
            put(&mut out, key.as_bytes());
            put(&mut out, path.as_bytes());
            out.extend_from_slice(&u32::try_from(strings.len()).unwrap().to_le_bytes());
            for s in *strings {
                put(&mut out, s.as_bytes());
            }
            match record {
                Some(r) => {
                    out.push(1);
                    put(&mut out, r);
                }
                None => out.push(0),
            }
            out.extend_from_slice(&u32::try_from(ints.len()).unwrap().to_le_bytes());
            for v in *ints {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out
    }

    const RECORD: [u8; 5] = [1, 2, 3, 4, 5];

    fn sample() -> Vec<u8> {
        build(&[
            (
                "monst1",
                "Monsters\\monster1.str",
                &["art", "", "name"],
                Some(&RECORD),
                &[1, -2, 3, 4],
            ),
            ("table", "", &[], None, &[]),
        ])
    }

    #[test]
    fn reads_every_field() {
        let data = sample();
        let entries = read(&data).unwrap();
        assert_eq!(
            entries,
            vec![
                Entry {
                    key: b"monst1",
                    path: b"Monsters\\monster1.str",
                    strings: vec![b"art".as_slice(), b"", b"name"],
                    record: Some(RECORD.as_slice()),
                    ints: vec![1, -2, 3, 4],
                },
                Entry {
                    key: b"table",
                    path: b"",
                    strings: vec![],
                    record: None,
                    ints: vec![],
                },
            ]
        );
        assert_eq!(read(&build(&[])).unwrap(), vec![]);
    }

    #[test]
    fn refuses_a_foreign_header() {
        assert_eq!(
            read(b"HDA"),
            Err(FormatError::BadMagic("HotA.dat (HDAT) container"))
        );
        assert_eq!(
            read(b"LOD\0\x02\0\0\0"),
            Err(FormatError::BadMagic("HotA.dat (HDAT) container"))
        );
        let mut data = sample();
        data[4] = 3;
        assert_eq!(
            read(&data),
            Err(FormatError::OutOfRange {
                what: "HDAT version",
                value: 3
            })
        );
        assert_eq!(
            read(b"HDAT\x02\0\0"),
            Err(FormatError::Truncated {
                what: "HDAT header",
                offset: 4
            })
        );
    }

    #[test]
    fn refuses_counts_past_the_end() {
        // Two entries' worth of count in a container that holds none.
        let mut data = build(&[]);
        data[8] = 2;
        assert_eq!(
            read(&data),
            Err(FormatError::OutOfRange {
                what: "HDAT entry count",
                value: 2
            })
        );
        // A string count no bytes can hold: offset of the first entry's `n`.
        let mut data = build(&[("k", "", &[], None, &[])]);
        let n_at = 12 + 4 + 1 + 4;
        data[n_at..n_at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(
            read(&data),
            Err(FormatError::OutOfRange {
                what: "HDAT entry string count",
                value: u64::from(u32::MAX)
            })
        );
        // A key longer than the file.
        let mut data = build(&[("k", "", &[], None, &[])]);
        data[12..16].copy_from_slice(&1000u32.to_le_bytes());
        assert_eq!(
            read(&data),
            Err(FormatError::Truncated {
                what: "HDAT entry key",
                offset: 16
            })
        );
    }

    #[test]
    fn refuses_a_bad_record_flag_and_trailing_bytes() {
        let mut data = build(&[("k", "", &[], None, &[])]);
        let flag_at = 12 + 4 + 1 + 4 + 4;
        data[flag_at] = 2;
        assert_eq!(
            read(&data),
            Err(FormatError::OutOfRange {
                what: "HDAT entry record flag",
                value: 2
            })
        );
        let mut data = sample();
        data.push(0);
        assert_eq!(
            read(&data),
            Err(FormatError::OutOfRange {
                what: "HDAT bytes after the last entry",
                value: 1
            })
        );
        // Every proper prefix of a well-formed container is refused, never misread.
        let data = sample();
        for end in 0..data.len() {
            assert!(read(&data[..end]).is_err(), "prefix of {end} bytes");
        }
    }
}
