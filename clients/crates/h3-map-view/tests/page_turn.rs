//! `h3_map_view::page_turn` (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.58): the page turns' clips'
//! headers and pictures on synthetic Smacker clips; their play over the book: `tests/book.rs`.
//! Integration tests, as `tests/book.rs` says why.

use std::collections::BTreeSet;

use h3_assets::palette::Rgb;
use h3_assets::pcx::Pcx;
use h3_map_view::page_turn::{Clip, Playing, picture, pictures};
use h3_render::Bugs;
use h3_smacker::check::Format;
use h3_ui::book::Turn;

/// The 5-6-5 pixels of a picture made of them.
fn pixels(picture: &Pcx) -> (u32, Vec<u16>) {
    let Pcx::Rgb(image) = picture else {
        panic!("no 24-bit picture");
    };
    let word = |p: &Rgb| u16::from(p.r >> 3) << 11 | u16::from(p.g >> 2) << 5 | u16::from(p.b >> 3);
    (image.width, image.pixels.iter().map(word).collect())
}

#[test]
fn a_clip_s_pictures_are_the_dll_s_16_bit_frames() {
    // The synthetic clips (`h3_smacker::build::sample`): in the client's profile each frame's every
    // pixel (the check's own conversion of the frame); in the original's the written blocks' alone,
    // within the rectangle `video_show` shows of it, whatever the clip's corner on the screen.
    let mut differ = BTreeSet::new();
    for seed in 0..8 {
        let bytes = h3_smacker::build::sample(seed);
        let clip = Clip::read(&bytes).unwrap();
        let frames = h3_smacker::check::frames(&bytes).unwrap();
        let fixed = pictures(&bytes, [103, 16], Bugs::Fixed).unwrap();
        assert_eq!(clip.frames as usize, fixed.len());
        assert!(clip.period > 0);
        for (frame, picture) in frames.iter().zip(&fixed) {
            let mut whole = vec![0; frame.pixels().len()];
            let width = frame.width();
            frame.copy_16(Format::Rgb565, true, &mut whole, width as usize, [0, 0]);
            assert_eq!(pixels(picture), (width, whole), "{seed}");
        }
        let original = pictures(&bytes, [103, 16], Bugs::Original).unwrap();
        assert_eq!(original, pictures(&bytes, [0, 0], Bugs::Original).unwrap());
        assert_eq!(original.len(), fixed.len());
        differ.insert(original != fixed);
    }
    assert!(differ.contains(&true));
    // No clip: neither reads.
    assert!(Clip::read(b"BIKi").is_err());
    assert!(pictures(b"BIKi", [0, 0], Bugs::Fixed).is_err());
}

#[test]
fn a_damaged_clip_is_an_error_or_pictures_never_a_panic() {
    // Each of its bytes turned over, and the file cut short at each: the header, the trees, a
    // frame's packet or its video fail, or the clip still reads.
    let bytes = h3_smacker::build::sample(1);
    let mut failed = 0;
    for i in 0..bytes.len() {
        let mut turned = bytes.clone();
        turned[i] ^= 0xFF;
        for damaged in [turned.as_slice(), &bytes[..i]] {
            failed += usize::from(pictures(damaged, [0, 0], Bugs::Fixed).is_err());
        }
    }
    assert!(failed > 100, "{failed}");
}

#[test]
fn the_files_are_the_clip_table_s() {
    assert_eq!(
        [Turn::Back, Turn::On].map(|t| picture(t, 3)),
        ["PgTrnLft.smk#3", "PgTrnRgh.smk#3"]
    );
    let clip = Clip {
        frames: 1,
        period: 10_000,
    };
    let mut playing = Playing::new(Turn::Back, clip);
    assert_eq!((playing.turn(), playing.frame()), (Turn::Back, None));
    assert_eq!(playing.tick(0, Bugs::Fixed), (false, true));
    assert_eq!(playing.tick(100, Bugs::Fixed), (true, false));
}
