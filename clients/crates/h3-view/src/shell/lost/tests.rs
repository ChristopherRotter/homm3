//! The lost screen's tests (E27 M5 T6a): its open and sleep on both clocks, the clip's frames,
//! the end's fade and the music, the skips, and its picture.

use alloc::vec::Vec;

use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;

use super::{Lost, SLEPT, slept};
use crate::compose::FORMAT;
use crate::shell::Ended;
use crate::shell::menu::{Arrow, Hovers};
use crate::shell::start::{Header, Op, Pace, Part, Picture, Source};

/// `LOSEGAME.SMK`'s header: 800 × 600, 126 frames at 10 a second.
const LOSE: Header = Header {
    size: [800, 600],
    frames: 126,
    pace: Pace::Smacker(10_000),
};

/// The menus' template: silent, on the frozen clock, no music.
pub(crate) fn lost(bugs: Bugs) -> Lost {
    Lost::new((Some(LOSE), None), bugs, None, false, Hovers::default())
}

/// The screen opened at `open` and read every `step` ms until it ends or `until`, `skip` at that
/// reading: each op with its reading, and the end's time.
fn run(lost: &mut Lost, (open, step, until): (u32, u32, u32), skip: Option<u32>) -> Option<u32> {
    let mut now = open;
    loop {
        let did = lost.clock(now);
        if did.ended == Some(Ended::Done) {
            return Some(now);
        }
        if skip == Some(now) {
            let _ = lost.skip();
        }
        if now >= until {
            return None;
        }
        now += step;
    }
}

/// The readings at which the clip's frames went through.
fn frames(lost: &Lost) -> Vec<(u32, u32)> {
    lost.ops()
        .iter()
        .zip(lost.op_times())
        .filter_map(|(op, &t)| match op {
            Op::Frame(Part::Lose, n) => Some((t, *n)),
            _ => None,
        })
        .collect()
}

#[test]
fn on_the_frozen_clock_the_clip_waits_for_the_next_reading() {
    // *Recorded* (E27 M5 T6a): the end fade's black at 1 000, the harness's next reading 1 010
    // shows it and the clip's first wait reads it; frame k at 1 110 + 100 k (frame 6, the first
    // not black, at 1 710); the last (125) at 13 610 decoded and not shown, the fade from it, the
    // black and the main menu at 13 760 (`end-lost-week`'s `lost` and `menu`).
    let mut lost = lost(Bugs::Original);
    assert!(!lost.is_open());
    assert_eq!(run(&mut lost, (1_000, 10, 1_000), None), None);
    assert!(lost.is_open() && lost.shows_before());
    assert!(lost.take_music() && !lost.take_music());
    assert!(lost.ops().is_empty());
    assert_eq!(run(&mut lost, (1_010, 10, 20_000), None), Some(13_760));
    assert!(!lost.shows_before());
    let seen = frames(&lost);
    assert_eq!(seen.len(), 126);
    assert_eq!(seen[0], (1_110, 0));
    assert_eq!(seen[6], (1_710, 6));
    assert_eq!(seen[125], (13_610, 125));
    assert_eq!(lost.ops()[0], Op::Black);
    assert_eq!(lost.op_times()[0], 1_010);
    let shows = lost
        .ops()
        .iter()
        .filter(|op| matches!(op, Op::Show(_)))
        .count();
    assert_eq!(shows, 125);
    let tail: Vec<(Op, u32)> = lost
        .ops()
        .iter()
        .copied()
        .zip(lost.op_times().iter().copied())
        .skip_while(|(op, _)| *op != Op::Frame(Part::Lose, 125))
        .collect();
    assert_eq!(
        tail,
        [
            (Op::Frame(Part::Lose, 125), 13_610),
            (Op::Fade(0), 13_610),
            (Op::Fade(1), 13_660),
            (Op::Fade(2), 13_710),
            (Op::Black, 13_760),
        ]
    );
    assert!(!lost.skipped());
}

#[test]
fn a_key_a_press_or_a_right_press_ends_the_clip_in_a_fade() {
    // *Recorded*: `end-lost-skip`'s Space at 1 900 (frame 7 shown at 1 810), the input's step to
    // 2 000: the half and the quarter at 2 000 and 2 050, the main menu at 2 100.
    let mut lost = lost(Bugs::Original);
    let _ = lost.clock(1_000);
    assert_eq!(run(&mut lost, (1_010, 10, 1_900), None), None);
    assert_eq!(frames(&lost).last(), Some(&(1_810, 7)));
    // F4 does not end it.
    assert_eq!(lost.key("F4"), crate::shell::menu::Did::default());
    assert!(lost.key("space").changed);
    assert!(lost.skipped());
    assert_eq!(run(&mut lost, (2_000, 50, 3_000), None), Some(2_100));
    let tail: Vec<(Op, u32)> = lost
        .ops()
        .iter()
        .copied()
        .zip(lost.op_times().iter().copied())
        .skip_while(|(op, _)| !matches!(op, Op::Fade(_)))
        .collect();
    assert_eq!(
        tail,
        [
            (Op::Fade(0), 1_900),
            (Op::Fade(1), 2_000),
            (Op::Fade(2), 2_050),
            (Op::Black, 2_100),
        ]
    );
    // Nothing more: an input after the clip changes nothing.
    assert_eq!(lost.skip(), crate::shell::menu::Did::default());
}

#[test]
fn the_sleep_takes_its_inputs_and_on_the_window_s_clock_its_time() {
    // The window: 1.5 s asleep from the open, an input meanwhile flushed; the black at the open.
    let mut lost = Lost::new(
        (Some(LOSE), None),
        Bugs::Fixed,
        Some(SLEPT),
        false,
        Hovers::default(),
    );
    let _ = lost.clock(5_000);
    assert_eq!((lost.ops()[0], lost.op_times()[0]), (Op::Black, 5_000));
    assert!(!lost.shows_before());
    assert_eq!(lost.skip(), crate::shell::menu::Did::default());
    let _ = lost.clock(6_499);
    assert!(frames(&lost).is_empty() && !lost.skipped());
    // The first wait at the sleep's end, frame 0 a frame time later.
    let _ = lost.clock(6_500);
    let _ = lost.clock(6_600);
    assert_eq!(frames(&lost), [(6_600, 0)]);
}

#[test]
fn the_client_s_screen_opens_on_its_clip_with_no_sleep() {
    // The original's profile keeps the 1.5 s; the client's clip has its first wait at the open,
    // its first picture (frame 6: the ones before it are black) 700 ms after it.
    assert_eq!(slept(Bugs::Original), SLEPT);
    let mut lost = Lost::new(
        (Some(LOSE), None),
        Bugs::Fixed,
        Some(slept(Bugs::Fixed)),
        false,
        Hovers::default(),
    );
    assert!(lost.clock(5_000).changed && lost.is_open() && !lost.shows_before());
    for t in (5_010..=5_700).step_by(10) {
        let _ = lost.clock(t);
    }
    let shown = frames(&lost);
    assert_eq!((shown[0], shown[6]), ((5_100, 0), (5_700, 6)));
    // An input ends it from then on.
    assert!(lost.skip().changed && lost.skipped());
}

#[test]
fn after_a_clip_that_ran_out_the_screen_waits_for_the_music() {
    let mut lost = Lost::new(
        (Some(LOSE), None),
        Bugs::Fixed,
        None,
        true,
        Hovers::default(),
    );
    let _ = lost.clock(0);
    assert_eq!(run(&mut lost, (10, 10, 20_000), None), None);
    assert!(lost.waits_for_music());
    assert_eq!(lost.music_ended().ended, Some(Ended::Done));
    assert!(!lost.waits_for_music());
    assert_eq!(lost.music_ended(), crate::shell::menu::Did::default());
    // A skip ends it at the fade's black, music or not.
    let mut lost = Lost::new(
        (Some(LOSE), None),
        Bugs::Fixed,
        None,
        true,
        Hovers::default(),
    );
    let _ = lost.clock(0);
    let _ = lost.clock(10);
    assert!(lost.skip().changed);
    assert_eq!(run(&mut lost, (60, 50, 1_000), None), Some(160));
}

#[test]
fn without_its_clip_the_screen_fades_at_once() {
    // A clip that does not open (no archive holds it, a Bink header): the fade after the sleep.
    for header in [
        None,
        Some(Header {
            pace: Pace::Bink { num: 10, den: 1 },
            ..LOSE
        }),
    ] {
        let mut lost = Lost::new((header, None), Bugs::Fixed, None, false, Hovers::default());
        let _ = lost.clock(0);
        assert_eq!(run(&mut lost, (10, 50, 1_000), None), Some(160));
        assert!(frames(&lost).is_empty());
        assert_eq!(lost.skip(), crate::shell::menu::Did::default());
    }
}

#[test]
fn with_the_sound_on_the_frames_follow_the_track() {
    // 22 050 Hz, 16-bit stereo: the sound starts at the first frame's service, the close cuts it.
    let rate = 88_200;
    let mut lost = Lost::new(
        (Some(LOSE), Some(rate)),
        Bugs::Original,
        None,
        false,
        Hovers::default(),
    );
    let _ = lost.clock(0);
    assert!(run(&mut lost, (1, 1, 20_000), None).is_some());
    let ops = lost.ops();
    let sound = ops.iter().position(|op| *op == Op::Sound(Part::Lose));
    let closed = ops.iter().position(|op| *op == Op::Closed(Part::Lose));
    assert!(sound.is_some() && closed > sound);
    assert_eq!(frames(&lost).len(), 126);
    // A skip cuts it instead.
    let mut lost = Lost::new(
        (Some(LOSE), Some(rate)),
        Bugs::Original,
        None,
        false,
        Hovers::default(),
    );
    let _ = lost.clock(0);
    assert_eq!(run(&mut lost, (1, 1, 2_000), Some(1_500)), Some(1_650));
    assert!(lost.ops().contains(&Op::Quiet(Part::Lose)));
    assert!(!lost.ops().contains(&Op::Closed(Part::Lose)));
}

#[test]
fn it_opens_with_the_default_arrow_and_the_menus_items() {
    let hovers = Hovers {
        main: Some(3),
        arrow: Arrow::Adventure,
        ..Hovers::default()
    };
    let opened = lost(Bugs::Original).opened(hovers);
    assert_eq!(
        opened.hovers(),
        Hovers {
            arrow: Arrow::Default,
            ..hovers
        }
    );
    assert!(!opened.is_open());
}

#[test]
fn its_picture_plays_the_clip_at_the_corner_and_fades_it() {
    let bytes = h3_smacker::build::sample(3);
    let clip = h3_smacker::Clip::parse(&bytes).unwrap();
    let header = Header {
        size: [clip.width, clip.height],
        frames: 2,
        pace: Pace::Smacker(10_000),
    };
    let source = Source::Smacker {
        reader: alloc::boxed::Box::new(clip.reader()),
        decoder: alloc::boxed::Box::new(h3_smacker::Decoder::new(&clip).unwrap()),
    };
    let black = Pixels::new(800, 600, FORMAT).unwrap();
    let mut picture = Picture::lose(black, (source, header), Bugs::Fixed);
    for op in [Op::Black, Op::Frame(Part::Lose, 0), Op::Show(Part::Lose)] {
        picture.apply(op).unwrap();
    }
    // At (0, 0): the clip's rectangle shown, the rest black.
    let (w, h) = (i64::from(clip.width), i64::from(clip.height));
    let inside: Vec<u16> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| picture.screen().pixel(x, y).unwrap())
        .collect();
    let back: Vec<u16> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| picture.back().pixel(x, y).unwrap())
        .collect();
    assert_eq!(inside, back);
    assert_eq!(picture.screen().pixel(w, h), Some(0));
    // The fade's half of what shows.
    let shown = picture.screen().clone();
    picture.apply(Op::Fade(0)).unwrap();
    picture.apply(Op::Fade(1)).unwrap();
    let mut half = shown.clone();
    crate::shell::start::faded(&shown, &mut half, 1);
    assert_eq!(picture.screen(), &half);
    // Another clip's frame is not its.
    assert!(picture.apply(Op::Frame(Part::Logo, 0)).is_err());
    assert_eq!(Part::Lose.index(), 34);
    assert_eq!(Part::Lose.file(true), "LOSEGAME.SMK");
}

#[test]
fn its_front_takes_the_presses_and_shows_no_layout() {
    // A left or a right press ends the clip, as a key; the layout draws nothing of it (its
    // picture is the adapter's).
    for right in [false, true] {
        let mut lost = lost(Bugs::Original);
        let _ = lost.clock(0);
        let _ = lost.clock(10);
        let mut front = crate::shell::menu::Front::Lost(alloc::boxed::Box::new(lost));
        let did = if right {
            front.right([1, 2])
        } else {
            front.press([1, 2])
        };
        assert!(did.changed, "{right}");
        assert!(matches!(&front, crate::shell::menu::Front::Lost(l) if l.skipped()));
        assert_eq!(front.arrow(), Arrow::Default);
        let layout =
            crate::shell::look::parse_layout(include_str!("../../../../../layouts/shell.toml"))
                .unwrap();
        assert_eq!(
            crate::shell::look::look(&layout, crate::shell::Screen::Lost, Some(&front)),
            None
        );
    }
}
