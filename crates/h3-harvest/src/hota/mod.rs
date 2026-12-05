//! HotA 1.8.1's archives (E34 M2 T2a; the hota lane's module, E34 decision 9): the readers of
//! `HotA.dat` ([`dat`]) and `HotA.lod` ([`lod`]) that the `hota` pack is harvested from (T2b on).
//!
//! Our reading: `docs/rules/surveys/E34-installation.md` §2 and §4, ported from the lane's tools
//! `docs/lanes/hota/tools/hota_dat.py` and `hota_lod.py`. T2a1 reads the containers; naming
//! `HotA.lod`'s entries by hashing candidates is T2a2's. The installation is only ever read, and
//! nothing read here is committed but harvested numbers and names (E34 decision 1): `HotA.dat`
//! holds flavour text, `HotA.lod` HotA's art. The readers' tests use synthetic bytes; the check
//! against the user's installation is [`check_installation`] (`cargo xtask verify
//! --with-original-data`, through this crate's `original_data` example), and
//! `examples/hota_list.rs` lists both files as the tools do.

pub mod dat;
pub mod lod;

use std::fmt::Write as _;
use std::path::Path;

/// `HotA.dat`'s path in HotA's folder.
pub const DAT: &str = "HotA.dat";
/// `HotA.lod`'s path in HotA's folder.
pub const LOD: &str = "Data/HotA.lod";
/// HotA's folder in the staging set, beside the game's `install/` (`E34-installation.md` §7).
pub const STAGED: &str = "hota/install";

/// What 1.8.1's `HotA.dat` holds (§2): its entry count.
pub const DAT_ENTRIES: usize = 433;
/// What 1.8.1's `HotA.lod` holds (§4): its kind, entry count, key and compressed entries.
pub const LOD_KIND: u32 = 200;
/// See [`LOD_KIND`].
pub const LOD_ENTRIES: usize = 5_232;
/// See [`LOD_KIND`].
pub const LOD_KEY: u32 = 0xB5A4_D744;
/// See [`LOD_KIND`].
pub const LOD_COMPRESSED: usize = 3_869;

/// Bytes as Latin-1 text (the containers' names and keys).
#[must_use]
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// What a whole read of a hashed archive found ([`check_lod`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LodCheck {
    /// Entries in the directory.
    pub entries: usize,
    /// Entries stored compressed.
    pub compressed: usize,
    /// Distinct hashes (the game finds the first entry of a hash).
    pub hashes: usize,
}

/// Reads every entry of a hashed archive and checks the directory against the file: the entries
/// tile it exactly (the directory, then each entry's data in turn, to the last byte), every entry
/// reads to its declared size, and each flag byte says whether the entry is compressed.
///
/// # Errors
/// The first entry that breaks one of these, described.
pub fn check_lod(lod: &lod::HashedLod<'_>) -> Result<LodCheck, String> {
    let mut entries: Vec<(usize, &lod::Entry)> = lod.entries().iter().enumerate().collect();
    // Unique tie-breaker: the directory index.
    entries.sort_by_key(|&(i, e)| (e.offset, i));
    let mut at = (lod::TABLE_OFFSET + lod::ENTRY_SIZE * entries.len()) as u64;
    let mut compressed = 0;
    for &(i, e) in &entries {
        if u64::from(e.offset) != at {
            return Err(format!(
                "entry {i} starts at {}, the previous one ends at {at}",
                e.offset
            ));
        }
        let packed = e.compressed_size != 0;
        if (e.flag == lod::FLAG_COMPRESSED) != packed {
            return Err(format!(
                "entry {i}: flag {} for compressed size {}",
                e.flag, e.compressed_size
            ));
        }
        compressed += usize::from(packed);
        lod.read(e).map_err(|err| format!("entry {i}: {err}"))?;
        at = e.stored_range().end;
    }
    if at != lod.data().len() as u64 {
        return Err(format!(
            "the entries end at {at}, the file at {}",
            lod.data().len()
        ));
    }
    let mut hashes: Vec<u32> = lod.entries().iter().map(|e| e.hash).collect();
    hashes.sort_unstable();
    hashes.dedup();
    Ok(LodCheck {
        entries: entries.len(),
        compressed,
        hashes: hashes.len(),
    })
}

/// Checks the readers on HotA 1.8.1's files in `dir` (HotA's folder or its staged copy): `HotA.dat`
/// reads whole with its 433 entries, and `HotA.lod` has its kind, count and key and passes
/// [`check_lod`] with its 3 869 compressed entries. The files are only read.
///
/// # Errors
/// A file that cannot be read, or every difference found, one per line.
pub fn check_installation(dir: &Path) -> Result<String, String> {
    let read = |f: &str| std::fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}"));
    let mut wrong = String::new();
    let dat_bytes = read(DAT)?;
    let dat_entries = dat::read(&dat_bytes)
        .map_err(|e| format!("{DAT}: {e}"))?
        .len();
    if dat_entries != DAT_ENTRIES {
        let _ = writeln!(
            wrong,
            "{DAT}: {dat_entries} entries, 1.8.1's has {DAT_ENTRIES}"
        );
    }
    let lod_bytes = read(LOD)?;
    let archive = lod::HashedLod::parse(&lod_bytes).map_err(|e| format!("{LOD}: {e}"))?;
    let (kind, count, key) = (archive.kind(), archive.entries().len(), archive.key());
    if (kind, count, key) != (LOD_KIND, LOD_ENTRIES, LOD_KEY) {
        let _ = writeln!(
            wrong,
            "{LOD}: kind {kind}, {count} entries, key 0x{key:08X}; 1.8.1's: kind {LOD_KIND}, \
             {LOD_ENTRIES} entries, key 0x{LOD_KEY:08X}"
        );
    }
    let check = check_lod(&archive).map_err(|e| format!("{LOD}: {e}"))?;
    if check.compressed != LOD_COMPRESSED {
        let _ = writeln!(
            wrong,
            "{LOD}: {} compressed entries, 1.8.1's has {LOD_COMPRESSED}",
            check.compressed
        );
    }
    if !wrong.is_empty() {
        return Err(wrong.trim_end().to_owned());
    }
    Ok(format!(
        "{DAT} {dat_entries} entries; {LOD} {} entries ({} compressed, {} hashes) tile the file \
         and read whole",
        check.entries, check.compressed, check.hashes
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_keeps_every_byte() {
        assert_eq!(latin1(b"Monsters\\m\xE9"), "Monsters\\m\u{e9}");
    }

    #[test]
    fn checks_a_whole_archive() {
        let data = lod::tests::hashed(
            7,
            &[
                ("a.txt", b"stored", false),
                ("b.txt", b"packed packed packed", true),
                ("A.TXT", b"same hash", false),
            ],
        );
        let archive = lod::HashedLod::parse(&data).unwrap();
        assert_eq!(
            check_lod(&archive),
            Ok(LodCheck {
                entries: 3,
                compressed: 1,
                hashes: 2
            })
        );
    }

    #[test]
    fn refuses_gaps_flags_and_bad_streams() {
        let items: &[(&str, &[u8], bool)] = &[
            ("a.txt", b"stored", false),
            ("b.txt", b"packed packed", true),
        ];
        let ok = lod::tests::hashed(7, items);
        // A byte after the last entry.
        let mut longer = ok.clone();
        longer.push(0);
        let archive = lod::HashedLod::parse(&longer).unwrap();
        assert_eq!(
            check_lod(&archive),
            Err(format!(
                "the entries end at {}, the file at {}",
                ok.len(),
                ok.len() + 1
            ))
        );
        // The second entry's offset moved one byte on (its data still in the file, one byte
        // shorter): a gap.
        let second = lod::TABLE_OFFSET + lod::ENTRY_SIZE + 4;
        let mut gap = ok.clone();
        let moved = u32::from_le_bytes(gap[second..second + 4].try_into().unwrap()) ^ 7;
        gap[second..second + 4].copy_from_slice(&((moved + 1) ^ 7).to_le_bytes());
        gap.push(0);
        let archive = lod::HashedLod::parse(&gap).unwrap();
        let err = check_lod(&archive).unwrap_err();
        assert!(err.starts_with("entry 1 starts at"), "{err}");
        // A stored entry flagged compressed.
        let mut flagged = ok.clone();
        flagged[lod::TABLE_OFFSET + 16] = lod::FLAG_COMPRESSED;
        let archive = lod::HashedLod::parse(&flagged).unwrap();
        assert_eq!(
            check_lod(&archive),
            Err("entry 0: flag 3 for compressed size 0".to_owned())
        );
        // A corrupt stream.
        let mut corrupt = ok;
        let archive = lod::HashedLod::parse(&corrupt).unwrap();
        let at = archive.entries()[1].offset as usize;
        corrupt[at] ^= 0xFF;
        let archive = lod::HashedLod::parse(&corrupt).unwrap();
        assert!(
            check_lod(&archive)
                .unwrap_err()
                .starts_with("entry 1: cannot inflate")
        );
    }

    #[test]
    fn the_installation_check_reads_both_files() {
        let dir = std::env::temp_dir().join(format!("h3-harvest-hota-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Data")).unwrap();
        assert!(
            check_installation(&dir)
                .unwrap_err()
                .starts_with("HotA.dat: ")
        );
        // Synthetic files: they read, but are not 1.8.1's.
        let mut dat = b"HDAT".to_vec();
        dat.extend_from_slice(&dat::VERSION.to_le_bytes());
        dat.extend_from_slice(&0u32.to_le_bytes());
        std::fs::write(dir.join(DAT), &dat).unwrap();
        assert!(
            check_installation(&dir)
                .unwrap_err()
                .starts_with("Data/HotA.lod: ")
        );
        std::fs::write(
            dir.join(LOD),
            lod::tests::hashed(7, &[("a.txt", b"x", false)]),
        )
        .unwrap();
        let err = check_installation(&dir).unwrap_err();
        assert_eq!(
            err.lines().collect::<Vec<_>>(),
            [
                "HotA.dat: 0 entries, 1.8.1's has 433",
                "Data/HotA.lod: kind 200, 1 entries, key 0x00000007; 1.8.1's: kind 200, 5232 \
                 entries, key 0xB5A4D744",
                "Data/HotA.lod: 0 compressed entries, 1.8.1's has 3869",
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
