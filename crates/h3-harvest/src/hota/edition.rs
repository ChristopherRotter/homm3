//! HotA 1.8.1 as the edition the `hota` pack is harvested from (E34 M2 T2b, decision 2): its
//! version and the files the pack is made of, pinned by size and SHA-256
//! (`docs/rules/surveys/E34-installation.md` §1). HotA's launcher can update the installation: a
//! file that is not 1.8.1's is refused before anything is harvested from it, never misread.

use std::fmt::Write as _;
use std::path::Path;

/// The version (`HotA_Setup.ini`, "Main Version").
pub const VERSION: &str = "1.8.1";

/// A file the pack is harvested from, as 1.8.1 has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pinned {
    /// Its path in HotA's folder.
    pub path: &'static str,
    /// Its size in bytes.
    pub size: usize,
    /// Its SHA-256, in lower-case hex.
    pub sha256: &'static str,
}

/// `HotA.dat`: HotA's new content, records and text tables.
pub const DAT: Pinned = Pinned {
    path: super::DAT,
    size: 394_985,
    sha256: "da6f506f1ab7b499d23f2c99c8f25d13f5f1ec852cc71f9bd3b56c6aa2a390af",
};

/// `HotA_lng.lod`: the game's text tables as HotA changes them.
pub const LNG: Pinned = Pinned {
    path: "Data/HotA_lng.lod",
    size: 9_008_325,
    sha256: "0004afa10a7337099056e6fd776fc2fb40f9f732b6d52133fcc20b962b882972",
};

/// `HotA.lod`: HotA's art and masks.
pub const LOD: Pinned = Pinned {
    path: super::LOD,
    size: 111_378_616,
    sha256: "3797f706f5a9aa7a3e8f0309f3d19823f28992ae656f5e6a89eeb7a35dc52847",
};

/// The files that make the edition, in the order the pack's header names them.
pub const FILES: [Pinned; 3] = [DAT, LNG, LOD];

impl Pinned {
    /// Reads the file from HotA's folder `dir`, refusing one that is not 1.8.1's.
    ///
    /// # Errors
    /// A file that cannot be read, or whose bytes differ ([`Pinned::check`]).
    pub fn read(&self, dir: &Path) -> Result<Vec<u8>, String> {
        let bytes =
            std::fs::read(dir.join(self.path)).map_err(|e| format!("{}: {e}", self.path))?;
        self.check(&bytes)?;
        Ok(bytes)
    }

    /// Checks the file's bytes against the pinned size and hash.
    ///
    /// # Errors
    /// The size or the hash that differs.
    pub fn check(&self, bytes: &[u8]) -> Result<(), String> {
        let (path, size) = (self.path, self.size);
        if bytes.len() != size {
            let len = bytes.len();
            return Err(format!("{path}: {len} bytes, {VERSION}'s has {size}"));
        }
        let hash = sha256_hex(bytes);
        if hash != self.sha256 {
            let pinned = self.sha256;
            return Err(format!("{path}: SHA-256 {hash}, {VERSION}'s is {pinned}"));
        }
        Ok(())
    }
}

/// SHA-256's round constants (FIPS 180-4 §4.2.2).
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// SHA-256's initial state (FIPS 180-4 §5.3.3).
const H: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// The SHA-256 of `bytes` in lower-case hex (FIPS 180-4). Written out here so that the harvester
/// needs no dependency for one identity check; it guards against another version of a file, not
/// against an attacker.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut state = H;
    let mut blocks = bytes.chunks_exact(64);
    for block in &mut blocks {
        compress(&mut state, block);
    }
    // The padding: a 1 bit, zeros, the length in bits.
    let mut tail = blocks.remainder().to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&(bytes.len() as u64 * 8).to_be_bytes());
    for block in tail.chunks_exact(64) {
        compress(&mut state, block);
    }
    state.iter().fold(String::new(), |mut out, word| {
        let _ = write!(out, "{word:08x}");
        out
    })
}

/// One block of 64 bytes into the state (FIPS 180-4 §6.2.2, its variables' names).
#[allow(clippy::many_single_char_names, reason = "FIPS 180-4's names")]
fn compress(state: &mut [u32; 8], block: &[u8]) {
    let mut w = [0u32; 64];
    for (word, bytes) in w.iter_mut().zip(block.chunks_exact(4)) {
        *word = bytes.iter().fold(0, |v, &b| v << 8 | u32::from(b));
    }
    for t in 16..64 {
        let (a, b) = (w[t - 15], w[t - 2]);
        let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
        let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
        w[t] = w[t - 16]
            .wrapping_add(s0)
            .wrapping_add(w[t - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (k, w) in K.iter().zip(w) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add((e & f) ^ (!e & g))
            .wrapping_add(*k)
            .wrapping_add(w);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (h, g, f, e) = (g, f, e, d.wrapping_add(t1));
        (d, c, b, a) = (c, b, a, t1.wrapping_add(t2));
    }
    for (word, v) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *word = word.wrapping_add(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_standards_vectors() {
        // FIPS 180-4's examples and the padding's edges (55, 56 and 64 bytes).
        for (bytes, hash) in [
            (
                b"".to_vec(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                b"abc".to_vec(),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".to_vec(),
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
            (
                vec![b'a'; 55],
                "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            ),
            (
                vec![b'a'; 64],
                "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
            ),
        ] {
            assert_eq!(sha256_hex(&bytes), hash, "{} bytes", bytes.len());
        }
    }

    #[test]
    fn another_versions_file_is_refused() {
        let pinned = Pinned {
            path: "a.dat",
            size: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        };
        assert_eq!(pinned.check(b"abc"), Ok(()));
        assert_eq!(
            pinned.check(b"abcd"),
            Err("a.dat: 4 bytes, 1.8.1's has 3".to_owned())
        );
        let err = pinned.check(b"abd").unwrap_err();
        assert!(err.starts_with("a.dat: SHA-256 a52d159f"), "{err}");
        assert!(
            pinned
                .read(Path::new("/nowhere"))
                .unwrap_err()
                .starts_with("a.dat: ")
        );
    }
}
