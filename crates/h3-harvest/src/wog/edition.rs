//! The edition the `wog` pack is harvested from: ERA 2.304 + WoG 3.9.20 as installed (E35 decision
//! 8), pinned by the hashes of the files its data and behaviour come from (exit criterion 1; the
//! catalogue `docs/rules/surveys/E35-wog-era-2.304-files.tsv`). ERA updates itself, so the harvest
//! refuses any other build instead of reading another edition's numbers.

use std::fmt::Write as _;
use std::path::Path;

/// The pack's version: the build it was harvested from. A game's record names it with the pack.
pub const VERSION: &str = "era-2.304";
/// The edition in words, for the packs' headers.
pub const NAME: &str = "ERA 2.304 with WoG 3.9.20";

/// A file of the installation and the hash that pins it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pinned {
    /// Its path in the installation.
    pub path: &'static str,
    /// Its SHA-256, in lower-case hexadecimal.
    pub sha256: &'static str,
}

/// WoG's executable: the creature records ([`super::creatures`]).
pub const EXECUTABLE: &str = "h3era.exe";
/// ERA's plugin of bug fixes and rule changes: the creature flags it sets at its start.
pub const FIXES: &str = "Mods/WoG/EraPlugins/game bug fixes extended.dll";

/// The pinned files.
pub const PINNED: [Pinned; 6] = [
    Pinned {
        path: EXECUTABLE,
        sha256: "451e208cb2985bca75330f0e3c52f89f9219c0c3701bc6e1f354217890c36181",
    },
    Pinned {
        path: "era.dll",
        sha256: "ced15e83ddab9b4edf8039cf337341b5810609fbe1f84f3bc1d8ec7d118ea451",
    },
    Pinned {
        path: FIXES,
        sha256: "561d55143b50899057f2ac78c194959ec542a916b7ccb909cf6fcb132e7fa599",
    },
    Pinned {
        path: "Mods/WoG/Data/hmm35wog.pac",
        sha256: "5f4f0b602a0841c729cead908f6b1fb756a38cdf68bd815d5164abe5590a8a93",
    },
    Pinned {
        path: "Mods/WoG Scripts/Data/wog scripts.pac",
        sha256: "4f12da929114b8483cdfa624a2cffca407e81fbdb9c21a36b2d623d0173e1881",
    },
    Pinned {
        path: "Mods/list.txt",
        sha256: "14f96ccac0a07deb66a160d42ac9ee42b1fbc28d94e699cce79432c3bd57e732",
    },
];

/// Checks the `pinned` files of the installation (or its copy) at `era`.
///
/// # Errors
/// The first file that is missing or has another hash.
pub fn check(era: &Path, pinned: &[Pinned]) -> Result<(), String> {
    for file in pinned {
        let path = era.join(file.path);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let found = sha256(&bytes);
        if found != file.sha256 {
            return Err(format!(
                "{}: not {NAME}'s: its SHA-256 is {found}, not {}",
                path.display(),
                file.sha256
            ));
        }
    }
    Ok(())
}

/// The first 32 bits of the fractional parts of the cube roots of the first 64 primes (FIPS 180-4,
/// §4.2.2).
const ROUND: [u32; 64] = [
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

/// The SHA-256 of `data` in lower-case hexadecimal (FIPS 180-4). The tool crates have no hash
/// library, and a pinned file needs no more than this.
#[must_use]
pub fn sha256(data: &[u8]) -> String {
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut tail = data.chunks_exact(64).remainder().to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in data.chunks_exact(64).chain(tail.chunks_exact(64)) {
        compress(&mut state, block);
    }
    let mut out = String::with_capacity(64);
    for word in state {
        let _ = write!(out, "{word:08x}");
    }
    out
}

/// One block of 64 bytes (FIPS 180-4, §6.2.2).
fn compress(state: &mut [u32; 8], block: &[u8]) {
    let mut w = [0_u32; 64];
    for (slot, bytes) in w.iter_mut().zip(block.chunks_exact(4)) {
        *slot = bytes.iter().fold(0, |word, &b| word << 8 | u32::from(b));
    }
    for t in 16..64 {
        let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
        let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
        w[t] = w[t - 16]
            .wrapping_add(s0)
            .wrapping_add(w[t - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (k, w) in ROUND.iter().zip(&w) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add((e & f) ^ (!e & g))
            .wrapping_add(*k)
            .wrapping_add(*w);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (h, g, f, e) = (g, f, e, d.wrapping_add(t1));
        (d, c, b, a) = (c, b, a, t1.wrapping_add(t2));
    }
    for (slot, word) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *slot = slot.wrapping_add(word);
    }
}
