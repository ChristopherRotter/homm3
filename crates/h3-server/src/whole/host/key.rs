//! What the store names a host's map by (E24 M8 T9, review R2-1): the SHA-256 of its file's bytes.
//! The content hash a replay and the wire name a map by (`map_content_hash`) is FNV-1a over 64
//! bits, no cryptographic digest: another file with a given hash can be computed, and named by it
//! alone an upload replaced the map a live game's journal named. A journal names its map by the
//! key's text ([`Key::text`]); one of format 2, written before, names it by the content hash
//! alone, whose file stays readable under its old name ([`Key::Hash`]) and is never written again.

use std::fmt::Write as _;

use h3_sim::adventure::replay::map_content_hash;
use sha2::{Digest as _, Sha256};

/// A digest's text in a journal starts so.
const SHA256: &str = "sha256:";

/// The extension of a stored map's file.
const H3M: &str = ".h3m";

/// A stored map's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Key {
    /// Its bytes' SHA-256: every map stored since E24 M8 T9 (the whole journal's format 3).
    Digest([u8; 32]),
    /// Its content hash alone (the whole journal's format 2, E24 M8 T2c1): read, never written.
    Hash(u64),
}

impl Key {
    /// The key a map file of `bytes` is stored under.
    pub(crate) fn of(bytes: &[u8]) -> Self {
        Self::Digest(Sha256::digest(bytes).into())
    }

    /// Whether `bytes` are the file this key names.
    pub(crate) fn names(self, bytes: &[u8]) -> bool {
        match self {
            Self::Digest(_) => Self::of(bytes) == self,
            Self::Hash(hash) => map_content_hash(bytes) == hash,
        }
    }

    /// As a journal's first line writes it: `sha256:` and 64 hex digits, or, a journal of format
    /// 2's, `0x` and 16.
    pub(crate) fn text(self) -> String {
        match self {
            Self::Digest(_) => format!("{SHA256}{}", self.digits()),
            Self::Hash(_) => format!("0x{}", self.digits()),
        }
    }

    /// The key a journal's `text` names; none for any other text.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text.strip_prefix(SHA256) {
            Some(hex) => digest(hex),
            None => parse_hash(text).map(Self::Hash),
        }
    }

    /// The stored file's name: the key's hex digits and `.h3m`.
    pub(crate) fn file(self) -> String {
        format!("{}{H3M}", self.digits())
    }

    /// The key whose stored file is named `name`; none for any other file.
    pub(crate) fn of_file(name: &str) -> Option<Self> {
        let hex = name.strip_suffix(H3M)?;
        digest(hex).or_else(|| parse_hash(&format!("0x{hex}")).map(Self::Hash))
    }

    /// Its hex digits: 64, or 16.
    fn digits(self) -> String {
        match self {
            Self::Digest(digest) => digest.iter().fold(String::new(), |mut hex, byte| {
                // Writing into a string does not fail.
                let _ = write!(hex, "{byte:02x}");
                hex
            }),
            Self::Hash(hash) => format!("{hash:016x}"),
        }
    }
}

/// The digest `hex` spells: 64 lowercase hex digits (one file name a digest).
fn digest(hex: &str) -> Option<Key> {
    let lower = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    if hex.len() != 64 || !hex.bytes().all(lower) {
        return None;
    }
    let mut digest = [0; 32];
    for (at, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(2 * at..2 * at + 2)?, 16).ok()?;
    }
    Some(Key::Digest(digest))
}

/// A map's content hash as the journals of format 2 and the shipped maps' table write it: `0x` and
/// 16 hex digits.
pub(crate) fn parse_hash(text: &str) -> Option<u64> {
    (text.strip_prefix("0x"))
        .filter(|hex| hex.len() == 16 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_the_sha_256_of_the_file_and_reads_back_from_its_text_and_its_file() {
        // FIPS 180-2's first example.
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let key = Key::of(b"abc");
        assert_eq!(key.text(), format!("sha256:{abc}"));
        assert_eq!(key.file(), format!("{abc}.h3m"));
        assert!(key.names(b"abc") && !key.names(b"abd"));
        // A journal of format 2 names its map by the content hash alone.
        let hash = map_content_hash(b"abc");
        let old = Key::Hash(hash);
        assert_eq!(old.text(), format!("{hash:#018x}"));
        assert_eq!(old.file(), format!("{hash:016x}.h3m"));
        assert!(old.names(b"abc") && !old.names(b"abd"));
        for key in [key, old] {
            assert_eq!(Key::parse(&key.text()), Some(key));
            assert_eq!(Key::of_file(&key.file()), Some(key));
        }
    }

    #[test]
    fn no_other_text_nor_file_is_a_key() {
        let hex = "0123456789abcdef".repeat(4);
        assert!(Key::parse(&format!("sha256:{hex}")).is_some());
        for text in [
            hex.clone(),
            format!("sha256:{}", &hex[1..]),
            format!("sha256:{}", hex.to_uppercase()),
            format!("sha256:{}g", &hex[1..]),
            format!("sha512:{hex}"),
            String::from("0x0123"),
            String::from("0x+123456789abcdef"),
            String::new(),
        ] {
            assert_eq!(Key::parse(&text), None, "{text}");
        }
        for file in [
            hex.clone(),
            format!("{hex}.h3m.part"),
            format!("sha256:{hex}.h3m"),
            format!("{}.h3m", &hex[1..]),
            String::from("notes.txt"),
        ] {
            assert_eq!(Key::of_file(&file), None, "{file}");
        }
    }
}
