//! A host's map in pieces (E24 M8 T2c2a): base64 round-trips every length and decodes nothing but
//! its own encodings; a piece of the most bytes at the largest index fills a frame and no more;
//! the map's fetch after its game (E24 M8 T2c3b) takes a frame of its bound at the largest numbers.

use std::vec;

use proptest::prelude::*;

use crate::codec::{decode_client, encode};
use crate::upload::{
    MAP_FILE_FRAME, PIECE_FRAME, decode, encode as base64, map_file_frame, piece_bytes,
};
use crate::wire::{ClientMessage, ServerMessage};

#[test]
fn base64_is_rfc_4648s() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (b"fo", "Zm8="),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg=="),
        (b"fooba", "Zm9vYmE="),
        (b"foobar", "Zm9vYmFy"),
        (&[0xfb, 0xff, 0xbf], "+/+/"),
    ] {
        assert_eq!(base64(bytes), text);
        assert_eq!(decode(text).as_deref(), Some(bytes), "{text}");
    }
}

#[test]
fn base64_decodes_nothing_but_an_encoding() {
    for text in [
        "Zg=", // not a multiple of four
        "Zg", "Z===", // too much padding
        "====", "Zg==Zg==", // padding before the last group
        "Z=g=",     // padding inside the last group
        "Zm9v!A==", // outside the alphabet
        "Zm9-", "Zh==", // bits set below the last byte
        "Zm9=",
    ] {
        assert_eq!(decode(text), None, "{text}");
    }
}

#[test]
fn a_piece_of_the_most_bytes_at_the_largest_index_fills_a_frame() {
    for max_frame in [256, 4096, 4097, 4098, 4099, 1 << 20] {
        let piece = |len: usize| {
            encode(&ClientMessage::MapPiece {
                index: u32::MAX,
                data: base64(&vec![0xa5; len]),
            })
        };
        let most = piece_bytes(max_frame);
        assert_eq!(most % 3, 0);
        assert!(piece(most).len() <= max_frame, "{max_frame}");
        assert!(piece(most + 3).len() > max_frame, "{max_frame}");
        assert_eq!(piece(0).len(), PIECE_FRAME);
    }
    assert_eq!(piece_bytes(4096), 3039);
    assert_eq!(piece_bytes(PIECE_FRAME), 0);
    assert_eq!(piece_bytes(0), 0);
}

#[test]
fn a_map_files_frame_at_the_largest_numbers_is_its_bound() {
    for len in [0, 1, 2, 3, 4, 1000, 123_343, 1 << 20] {
        let frame = encode(&ServerMessage::MapFile {
            n: u32::MAX,
            seq: u32::MAX,
            data: base64(&vec![0x5a; len]),
        });
        assert_eq!(frame.len(), map_file_frame(len), "{len}");
    }
    assert_eq!(map_file_frame(0), MAP_FILE_FRAME);
    // 1 MiB, the server's default bound, fits its default queue of 2 MiB for a slow client.
    assert_eq!(map_file_frame(1 << 20), 1_398_159);
    assert_eq!(map_file_frame(usize::MAX), usize::MAX);
}

proptest! {
    #[test]
    fn base64_round_trips(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
        let text = base64(&bytes);
        prop_assert_eq!(text.len(), bytes.len().div_ceil(3) * 4);
        prop_assert_eq!(decode(&text), Some(bytes.clone()));
        let piece = ClientMessage::MapPiece { index: 3, data: text };
        prop_assert_eq!(decode_client(&encode(&piece), 4096), Ok(piece));
    }

    #[test]
    fn any_text_that_decodes_is_its_bytes_encoding(text in "[A-Za-z0-9+/=!]{0,12}") {
        if let Some(bytes) = decode(&text) {
            prop_assert_eq!(base64(&bytes), text);
        }
    }
}
