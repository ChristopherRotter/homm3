//! A host's map file sent to the server in pieces (E24 M8 T2c2a; ADR-0018 point 11 as amended at
//! E24 M8 T2): `ClientMessage::UploadMap` opens the upload, `ClientMessage::MapPiece` carries the
//! file's bytes in order, each piece within the server's frame bound as base64 text in its JSON
//! frame ([`encode`], [`decode`]; ADR-0018 point 4: one JSON document per frame). After its game
//! the file comes back whole, base64 in one `ServerMessage::MapFile` (E24 M8 T2c3b: the user's
//! choice at its cut), within the server's bound on a slow client's queue ([`map_file_frame`]).
//!
//! *Provisional* (E24 M8 T2c2a): base64 (the standard alphabet, padded, decoded strictly) rather
//! than hex, a third more of the file per frame.

use alloc::string::String;
use alloc::vec::Vec;

/// The bytes of a `MapPiece` frame besides its piece's text, at the largest index:
/// `{"MapPiece":{"index":4294967295,"data":""}}`.
pub const PIECE_FRAME: usize = 43;

/// The most bytes of the file one piece carries within frames of at most `max_frame` bytes: what
/// its base64 text holds beside [`PIECE_FRAME`], whole groups of three bytes. The server names it
/// in `UploadReady`.
pub const fn piece_bytes(max_frame: usize) -> usize {
    max_frame.saturating_sub(PIECE_FRAME) / 4 * 3
}

/// The bytes of a `MapFile` frame besides its file's text, at the largest numbers:
/// `{"MapFile":{"n":4294967295,"seq":4294967295,"data":""}}` (E24 M8 T2c3b).
pub const MAP_FILE_FRAME: usize = 55;

/// The most bytes of a `MapFile` frame carrying a map file of `file_bytes` bytes (E24 M8 T2c3b):
/// its base64 text beside [`MAP_FILE_FRAME`]. The server's bound on a host's map file must keep
/// it within its bound on a slow client's queue.
pub const fn map_file_frame(file_bytes: usize) -> usize {
    file_bytes
        .div_ceil(3)
        .saturating_mul(4)
        .saturating_add(MAP_FILE_FRAME)
}

/// The base64 alphabet (RFC 4648's standard one).
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` as base64 text: four characters for each three bytes, the last group padded with `=`.
pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let byte = |i: usize| u32::from(group.get(i).copied().unwrap_or(0));
        let n = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        for i in 0..4 {
            if i <= group.len() {
                let sextet = (n >> (18 - 6 * i)) & 0x3f;
                text.push(char::from(ALPHABET[sextet as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// The bytes the base64 text `text` spells, or `None` for any other text: a length that is no
/// multiple of four, a character outside the alphabet, padding anywhere but at the end of the last
/// group (at most two), or bits set below the last byte, which [`encode`] never writes (so a text
/// decodes only if it is the encoding of its bytes).
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let groups = text.len() / 4;
    let mut bytes = Vec::with_capacity(groups * 3);
    for (i, group) in text.chunks_exact(4).enumerate() {
        let padding = if i + 1 == groups {
            group.iter().rev().take_while(|&&c| c == b'=').count()
        } else {
            0
        };
        if padding > 2 {
            return None;
        }
        let mut n = 0u32;
        for &c in &group[..4 - padding] {
            n = (n << 6) | u32::from(sextet(c)?);
        }
        n <<= 6 * padding;
        if n & ((1 << (8 * padding)) - 1) != 0 {
            return None;
        }
        let three = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        bytes.extend_from_slice(&three[..3 - padding]);
    }
    Some(bytes)
}

/// The six bits base64's character `c` stands for, or `None` outside the alphabet.
const fn sextet(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}
