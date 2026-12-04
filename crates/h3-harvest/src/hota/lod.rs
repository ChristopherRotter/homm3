//! `HotA.lod`, HotA's hashed LOD archive (E34 M2 T2a1; our reading,
//! `docs/rules/surveys/E34-installation.md` §4; ported from the reading half of the lane's tool
//! `docs/lanes/hota/tools/hota_lod.py`, whose naming half is T2a2's).
//!
//! A hashed LOD is a plain LOD (`docs/formats/installation.md` §3, [`h3_formats::lod`]) whose
//! header keeps a key `k` in the u32 at offset 12, where a plain one has 0 (or, `H3sprite.lod`,
//! 0x7E0213), and whose 32-byte entries are reordered:
//!
//! ```text
//! +0x00 u32  FNV-1a 32 of the entry's name in lower case (no name is stored)
//! +0x04 u32  data offset       ⊕ k
//! +0x08 u32  uncompressed size ⊕ k
//! +0x0C u32  compressed size   ⊕ k   (0: stored)
//! +0x10 u8   3 when compressed, 0 when stored; 15 more bytes the game never reads
//! ```
//!
//! The data are plain zlib streams, read as a plain LOD's ([`h3_formats::lod::read_entry`]).
//! Nothing is encrypted with a secret: the only key is in the file. What is lost is the names; the
//! game finds an entry by hashing the name it wants ([`HashedLod::find`]). The archive holds
//! HotA's art: read for the harvest and by the clients at run time, never committed (E34
//! decision 1).

use std::ops::Range;

use h3_formats::FormatError;
use h3_formats::lod::{LodEntry, read_entry};

/// The keys at offset 12 that mark a plain directory (HotA's own test): such an archive is read
/// with [`h3_formats::lod`].
pub const PLAIN_KEYS: [u32; 2] = [0, 0x007E_0213];
/// The directory's first entry, after the 92-byte header (as in a plain LOD).
pub const TABLE_OFFSET: usize = 92;
/// Bytes per directory entry.
pub const ENTRY_SIZE: usize = 32;
/// The flag byte (+0x10) of a compressed entry.
pub const FLAG_COMPRESSED: u8 = 3;

/// One directory entry, its numbers un-xored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// FNV-1a 32 of the entry's name in lower case ([`fnv1a`]).
    pub hash: u32,
    /// Absolute offset of the data in the archive.
    pub offset: u32,
    /// Size after decompression.
    pub size: u32,
    /// Size of the zlib stream, or 0 if the data is stored.
    pub compressed_size: u32,
    /// [`FLAG_COMPRESSED`] when compressed, 0 when stored (as found; the readers go by
    /// `compressed_size`, as the game does).
    pub flag: u8,
}

impl Entry {
    /// Number of bytes the entry occupies in the archive.
    #[must_use]
    pub fn stored_size(&self) -> u32 {
        if self.compressed_size == 0 {
            self.size
        } else {
            self.compressed_size
        }
    }

    /// The bytes the entry occupies in the archive (in `u64`, so the end cannot overflow).
    #[must_use]
    pub fn stored_range(&self) -> Range<u64> {
        let start = u64::from(self.offset);
        start..start + u64::from(self.stored_size())
    }
}

/// A parsed hashed archive, borrowing its bytes.
#[derive(Debug)]
pub struct HashedLod<'a> {
    data: &'a [u8],
    kind: u32,
    key: u32,
    entries: Vec<Entry>,
}

impl<'a> HashedLod<'a> {
    /// Parses the header and the directory and checks every entry's data range against the file.
    ///
    /// # Errors
    /// Not a LOD, a plain directory (a key in [`PLAIN_KEYS`]), a directory that runs past the end,
    /// or an entry whose data end after the file.
    pub fn parse(data: &'a [u8]) -> Result<Self, FormatError> {
        if data.get(..4) != Some(b"LOD\0".as_slice()) {
            return Err(FormatError::BadMagic("LOD archive"));
        }
        let kind = u32_at(data, 4)?;
        let count = u32_at(data, 8)?;
        let key = u32_at(data, 12)?;
        if PLAIN_KEYS.contains(&key) {
            return Err(FormatError::OutOfRange {
                what: "hashed LOD key (a plain directory)",
                value: u64::from(key),
            });
        }
        let table = usize::try_from(count)
            .ok()
            .and_then(|c| c.checked_mul(ENTRY_SIZE))
            .and_then(|len| data.get(TABLE_OFFSET..TABLE_OFFSET.checked_add(len)?))
            .ok_or(FormatError::Truncated {
                what: "hashed LOD directory",
                offset: TABLE_OFFSET,
            })?;
        let file_len = data.len() as u64;
        let mut entries = Vec::with_capacity(table.len() / ENTRY_SIZE);
        for record in table.chunks_exact(ENTRY_SIZE) {
            let field = |at: usize| {
                let mut buf = [0u8; 4];
                buf.copy_from_slice(&record[at..at + 4]);
                u32::from_le_bytes(buf)
            };
            let entry = Entry {
                hash: field(0),
                offset: field(4) ^ key,
                size: field(8) ^ key,
                compressed_size: field(12) ^ key,
                flag: record[16],
            };
            let end = entry.stored_range().end;
            if end > file_len {
                return Err(FormatError::OutOfRange {
                    what: "hashed LOD entry data end",
                    value: end,
                });
            }
            entries.push(entry);
        }
        Ok(Self {
            data,
            kind,
            key,
            entries,
        })
    }

    /// The archive kind from the header (200 in `HotA.lod`).
    #[must_use]
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// The key at offset 12.
    #[must_use]
    pub fn key(&self) -> u32 {
        self.key
    }

    /// The directory, in the file's order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The archive's bytes.
    #[must_use]
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// The first entry whose hash is the name's (any case), as the game scans the directory.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Entry> {
        let hash = fnv1a(name.as_bytes());
        self.entries.iter().find(|e| e.hash == hash)
    }

    /// An entry's data, inflated when compressed.
    ///
    /// # Errors
    /// The entry is not this archive's (its range is outside the file), or
    /// [`h3_formats::lod::read_entry`]'s: a declared size over its limit, a corrupt stream, or a
    /// stream that inflates to another size than declared.
    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>, FormatError> {
        let range = entry.stored_range();
        let stored = usize::try_from(range.start)
            .ok()
            .zip(usize::try_from(range.end).ok())
            .and_then(|(start, end)| self.data.get(start..end))
            .ok_or(FormatError::OutOfRange {
                what: "hashed LOD entry data end",
                value: range.end,
            })?;
        let plain = LodEntry {
            name: format!("#{:08x}", entry.hash),
            offset: entry.offset,
            size: entry.size,
            type_tag: 0,
            compressed_size: entry.compressed_size,
        };
        read_entry(&plain, stored)
    }
}

fn u32_at(data: &[u8], at: usize) -> Result<u32, FormatError> {
    let bytes = data.get(at..at + 4).ok_or(FormatError::Truncated {
        what: "hashed LOD header",
        offset: at,
    })?;
    let mut buf = [0u8; 4];
    buf.copy_from_slice(bytes);
    Ok(u32::from_le_bytes(buf))
}

/// FNV-1a 32 of a name in ASCII lower case: the hash a hashed directory keeps for each entry.
#[must_use]
pub fn fnv1a(name: &[u8]) -> u32 {
    name.iter().fold(0x811C_9DC5, |h: u32, &c| {
        (h ^ u32::from(c.to_ascii_lowercase())).wrapping_mul(0x0100_0193)
    })
}

/// An entry's content kind as its bytes show it, for an entry whose name is not known: the
/// extension `hota_lod.py` gives such an entry (`#<hash>.<kind>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A DEF animation (a type 0x40 to 0x49, width and height up to 4 096).
    Def,
    /// A PCX picture (a size of width × height × 1, 3 or 4 bytes).
    Pcx,
    /// A gzip stream (a campaign or a map).
    H3c,
    /// A 14-byte object mask.
    Msk,
    /// Text (tabs, line ends and bytes from 32 up in its first 4 096 bytes).
    Txt,
    /// Anything else.
    Bin,
}

impl Kind {
    /// The kind's extension, as the tool writes it.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Def => "def",
            Self::Pcx => "pcx",
            Self::H3c => "h3c",
            Self::Msk => "msk",
            Self::Txt => "txt",
            Self::Bin => "bin",
        }
    }
}

/// The content's kind ([`Kind`]), tested in the tool's order.
#[must_use]
pub fn sniff(bytes: &[u8]) -> Kind {
    if let Some(head) = bytes.get(..12).filter(|_| bytes.len() >= 16) {
        let word = |at: usize| {
            let mut buf = [0u8; 4];
            buf.copy_from_slice(&head[at..at + 4]);
            u64::from(u32::from_le_bytes(buf))
        };
        let (first, w, h) = (word(0), word(4), word(8));
        let sized = (1..=4096).contains(&w) && (1..=4096).contains(&h);
        if sized && (0x40..=0x49).contains(&first) {
            return Kind::Def;
        }
        if sized && [w * h, w * h * 3, w * h * 4].contains(&first) {
            return Kind::Pcx;
        }
    }
    if bytes.starts_with(&[0x1F, 0x8B]) {
        return Kind::H3c;
    }
    if bytes.len() == 14 {
        return Kind::Msk;
    }
    let text = |c: &u8| matches!(c, b'\t' | b'\r' | b'\n') || *c >= 32;
    if !bytes.is_empty() && bytes.iter().take(4096).all(text) {
        return Kind::Txt;
    }
    Kind::Bin
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A hashed archive made from a plain one ([`h3_formats::lod::build`]): the header's key set,
    /// each name replaced by its hash and the numbers xored (our own bytes, nothing of HotA's).
    pub(crate) fn hashed(key: u32, items: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let mut data = h3_formats::lod::build(200, items);
        data[12..16].copy_from_slice(&key.to_le_bytes());
        for (i, (name, _, _)) in items.iter().enumerate() {
            let at = TABLE_OFFSET + i * ENTRY_SIZE;
            let word =
                |d: &[u8], o: usize| u32::from_le_bytes(d[at + o..at + o + 4].try_into().unwrap());
            let (offset, size, csize) = (word(&data, 16), word(&data, 20), word(&data, 28));
            let mut record = [0u8; ENTRY_SIZE];
            record[0..4].copy_from_slice(&fnv1a(name.as_bytes()).to_le_bytes());
            record[4..8].copy_from_slice(&(offset ^ key).to_le_bytes());
            record[8..12].copy_from_slice(&(size ^ key).to_le_bytes());
            record[12..16].copy_from_slice(&(csize ^ key).to_le_bytes());
            record[16] = if csize == 0 { 0 } else { FLAG_COMPRESSED };
            data[at..at + ENTRY_SIZE].copy_from_slice(&record);
        }
        data
    }

    const KEY: u32 = 0x1234_5678;

    fn sample() -> Vec<u8> {
        hashed(
            KEY,
            &[
                ("Stored.txt", b"a\tb\r\n", false),
                ("Packed.TXT", b"packed packed packed packed", true),
                ("empty.msk", b"", false),
            ],
        )
    }

    #[test]
    fn hashes_names_in_lower_case() {
        // FNV-1a 32's published values.
        assert_eq!(fnv1a(b""), 0x811C_9DC5);
        assert_eq!(fnv1a(b"a"), 0xE40C_292C);
        assert_eq!(fnv1a(b"foobar"), 0xBF9C_F968);
        assert_eq!(fnv1a(b"FooBar"), fnv1a(b"foobar"));
    }

    #[test]
    fn reads_the_directory_and_the_data() {
        let data = sample();
        let lod = HashedLod::parse(&data).unwrap();
        assert_eq!(
            (lod.kind(), lod.key(), lod.data().len()),
            (200, KEY, data.len())
        );
        let e = lod.entries();
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].hash, fnv1a(b"stored.txt"));
        assert_eq!(
            (
                e[0].offset as usize,
                e[0].size,
                e[0].compressed_size,
                e[0].flag
            ),
            (TABLE_OFFSET + 3 * ENTRY_SIZE, 5, 0, 0)
        );
        assert_eq!((e[1].size, e[1].flag), (27, FLAG_COMPRESSED));
        assert!(e[1].compressed_size > 0);
        assert_eq!(e[1].stored_size(), e[1].compressed_size);
        assert_eq!(e[0].stored_size(), 5);
        assert_eq!(e[1].offset, e[0].offset + 5);
        assert_eq!(lod.read(&e[0]).unwrap(), b"a\tb\r\n");
        assert_eq!(lod.read(&e[1]).unwrap(), b"packed packed packed packed");
        assert_eq!(lod.read(&e[2]).unwrap(), b"");
        // The game's lookup: by the name's hash, in any case.
        assert_eq!(lod.find("PACKED.txt"), Some(&e[1]));
        assert_eq!(lod.find("missing.txt"), None);
    }

    #[test]
    fn refuses_what_is_not_a_hashed_archive() {
        let plain = h3_formats::lod::build(200, &[("a.txt", b"x", false)]);
        assert_eq!(
            HashedLod::parse(&plain).unwrap_err(),
            FormatError::OutOfRange {
                what: "hashed LOD key (a plain directory)",
                value: 0
            }
        );
        let sprites = hashed(PLAIN_KEYS[1], &[("a.txt", b"x", false)]);
        assert!(HashedLod::parse(&sprites).is_err());
        assert_eq!(
            HashedLod::parse(b"DOL\0").unwrap_err(),
            FormatError::BadMagic("LOD archive")
        );
        assert_eq!(
            HashedLod::parse(b"LOD\0\xC8\0\0\0").unwrap_err(),
            FormatError::Truncated {
                what: "hashed LOD header",
                offset: 8
            }
        );
    }

    #[test]
    fn refuses_a_directory_or_data_past_the_end() {
        let data = sample();
        // The directory cut short.
        assert_eq!(
            HashedLod::parse(&data[..TABLE_OFFSET + 2 * ENTRY_SIZE]).unwrap_err(),
            FormatError::Truncated {
                what: "hashed LOD directory",
                offset: TABLE_OFFSET
            }
        );
        let mut huge = data.clone();
        huge[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(HashedLod::parse(&huge).is_err());
        // The last entry's data cut short.
        let cut = &data[..data.len() - 1];
        assert!(matches!(
            HashedLod::parse(cut),
            Err(FormatError::OutOfRange {
                what: "hashed LOD entry data end",
                ..
            })
        ));
        // An entry of another archive.
        let lod = HashedLod::parse(&data).unwrap();
        let foreign = Entry {
            offset: u32::MAX,
            ..lod.entries()[0]
        };
        assert!(lod.read(&foreign).is_err());
    }

    #[test]
    fn refuses_a_corrupt_stream() {
        let mut data = sample();
        let lod = HashedLod::parse(&data).unwrap();
        let packed = lod.entries()[1];
        data[packed.offset as usize] ^= 0xFF;
        let lod = HashedLod::parse(&data).unwrap();
        assert!(matches!(lod.read(&packed), Err(FormatError::Inflate(_))));
    }

    #[test]
    fn sniffs_the_kinds() {
        let words = |v: [u32; 4]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
        assert_eq!(sniff(&words([0x42, 32, 32, 0])), Kind::Def);
        assert_eq!(sniff(&words([32 * 32 * 3, 32, 32, 0])), Kind::Pcx);
        assert_eq!(sniff(&words([96 * 64, 96, 64, 0])), Kind::Pcx);
        // A DEF's type with a width out of range, a PCX's size that fits no depth: bytes.
        assert_eq!(sniff(&words([0x42, 0, 32, 0])), Kind::Bin);
        assert_eq!(sniff(&words([5, 32, 32, 0])), Kind::Bin);
        assert_eq!(sniff(&[0x1F, 0x8B, 8, 0]), Kind::H3c);
        assert_eq!(sniff(&[0u8; 14]), Kind::Msk);
        assert_eq!(sniff(b"name\tvalue\r\n\xE9"), Kind::Txt);
        assert_eq!(sniff(b""), Kind::Bin);
        assert_eq!(sniff(b"\x01\x02"), Kind::Bin);
        // Only the first 4 096 bytes decide text.
        let mut long = vec![b'a'; 4096];
        long.push(0);
        assert_eq!(sniff(&long), Kind::Txt);
        let names: Vec<_> = [
            Kind::Def,
            Kind::Pcx,
            Kind::H3c,
            Kind::Msk,
            Kind::Txt,
            Kind::Bin,
        ]
        .map(Kind::extension)
        .into();
        assert_eq!(names, ["def", "pcx", "h3c", "msk", "txt", "bin"]);
    }
}
