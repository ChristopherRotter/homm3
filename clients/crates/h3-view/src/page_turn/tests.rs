//! The page turns' clips' headers, times and pictures on synthetic Smacker clips (E24 M6 T9,
//! `docs/epics/E24-design-m6.md` §6.58; from `h3-map-view`'s `tests/page_turn.rs`); their play over
//! the map's book: its `tests/book.rs`.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use h3_assets::palette::Rgb;
use h3_assets::pcx::Pcx;
use h3_render::Bugs;
use h3_smacker::check::Format;
use h3_ui::book::{Hero, Memory, Open, Turn};
use h3_ui::text::Catalogue;

use super::{Clip, Moment, Playing, Turning, picture, pictures};
use crate::batch::Batch;
use crate::scene::Draw;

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

#[test]
fn a_clip_at_a_time_is_the_ticked_one_at_the_client_s_pace() {
    // The original's nine frames of 66.66 ms: the first after 67 ms, the ninth, never seen, at 600.
    let turns = Clip {
        frames: 9,
        period: 6_666,
    };
    let at = |since| turns.at(since);
    let first = Moment {
        frame: None,
        began: 0,
        next: Some(67),
    };
    assert_eq!((at(0), at(66)), (first, first));
    assert_eq!(
        (at(67).frame, at(67).began, at(67).next),
        (Some(0), 67, Some(134))
    );
    let over = Moment {
        frame: None,
        began: 600,
        next: None,
    };
    assert_eq!(
        (at(599).frame, at(600), at(u32::MAX)),
        (Some(7), over, over)
    );
    for (frames, period) in [(9, 6_666), (3, 100), (5, 150), (2, 1), (1, 10_000)] {
        let clip = Clip { frames, period };
        let mut playing = Playing::new(Turn::On, clip);
        for now in 0..800 {
            let (_, on) = playing.tick(now, Bugs::Fixed);
            let moment = clip.at(now);
            assert_eq!(moment.next.is_some(), on, "{clip:?} at {now}");
            if !on {
                break;
            }
            assert_eq!(moment.frame, playing.frame(), "{clip:?} at {now}");
            assert!(moment.began <= now && moment.next > Some(now));
        }
    }
    // A clip of no frames, or of no time, is over at once.
    for (frames, period) in [(0, 6_666), (4, 0)] {
        assert_eq!(Clip { frames, period }.at(0).next, None);
    }
}

#[test]
fn a_turn_s_clip_plays_over_the_book_as_it_was_then_the_new_page_shows() {
    let layout = crate::layout::parse_battle(include_str!("../../../../layouts/battle.toml"))
        .unwrap()
        .book;
    let hero = Hero {
        id: 3,
        mana: 10,
        schools: [0; 4],
        spells: Vec::new(),
    };
    let before = Open::new(&mut Memory::default(), hero, &Catalogue { packs: vec![] });
    let clip = Clip {
        frames: 9,
        period: 6_666,
    };
    let turning = Turning::new(before.clone(), (Turn::On, clip), 1_000);
    let draws = |t| turning.draws(t, &layout, ("PLAYERS.PAL", 2));
    let old = crate::book::draws(&before, &layout, "PLAYERS.PAL", 2);
    assert_eq!(
        (draws(1_000), draws(1_066)),
        (Some(old.clone()), Some(old.clone()))
    );
    assert_eq!(
        (turning.at(1_066).began, turning.at(1_066).next),
        (1_000, Some(1_067))
    );
    let third = draws(1_200).unwrap();
    let [x, y] = layout.dialog.place;
    assert_eq!(third[..old.len()], old);
    assert_eq!(
        third[old.len()..],
        [Draw::Dialog(h3_ui::ui::Draw::Picture {
            picture: "PgTrnRgh.smk#2".into(),
            x: x + 13,
            y: y + 14,
            player: None,
            size: None,
        })]
    );
    assert_eq!((draws(1_600), turning.at(1_600).began), (None, 1_600));
    // The batch holds a frame's picture by its name, any case.
    let bytes = h3_smacker::build::sample(1);
    let frame = pictures(&bytes, [0, 0], Bugs::Fixed).unwrap().remove(0);
    let mut batch = Batch::default();
    batch.add_picture(&picture(Turn::On, 2), frame.clone());
    assert_eq!(batch.picture("pgtrnrgh.SMK#2"), Some(&frame));
}
