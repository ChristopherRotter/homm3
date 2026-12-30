//! The clip in a hidden battle's result window over the map (E24 M8, design-m8 §8.54;
//! `MCL-STUB-41` lifted): its frames as the shown battle's window's from the window's opening to
//! its OK, and their drawing.

use super::*;

use h3_ui::message::Style;
use h3_ui::ui;
use h3_view::clip::{Part, Timing};

use super::defends::network;
use super::turns::laid;

/// A clip of three frames, one of two circling after it, 15 a second.
fn clip(looped: bool) -> Arc<ResultClip> {
    let timing = |frames| Timing {
        frames,
        rate: [15, 1],
    };
    Arc::new(ResultClip {
        start: ("lbstart.bik".into(), timing(3)),
        looped: looped.then(|| ("lbloop.bik".into(), timing(2))),
        at: [272, 89],
    })
}

/// The network game's attack on the waiting viewer (told at its End Turn, 160, its walk out of the
/// viewer's sight) hidden, its result window with `clip` known from the start: its loop in the profile `bugs`.
fn fought(clip: Option<Arc<ResultClip>>, bugs: Bugs) -> (Loop, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions, end) = network(None);
    let walk = &mut start.turns[0].walks[0];
    walk.unseen = (0..walk.steps.len()).collect();
    walk.defends = vec![Defend {
        hidden: Some(Hidden {
            asks: Vec::new(),
            result: Some(HiddenResult {
                at: 0,
                dialog: laid("Defeat.", Style::Ok),
                track: "losecombat".into(),
                clip,
            }),
            after: Vec::new(),
            over: None,
        }),
        ..end
    }];
    (Loop::start(rules(bugs), &start).unwrap(), actions)
}

#[test]
fn the_result_window_s_clip_plays_over_the_map_until_its_ok() {
    // When each frame shows after the window's opening: the original's (its first three periods,
    // its last never) and the client's (CLT-Q31), as `h3_view::clip::shown` has them.
    let original = [
        (0, Part::Start, 0),
        (200, Part::Start, 1),
        (266, Part::Loop, 0),
        (332, Part::Loop, 1),
        (399, Part::Loop, 0),
        (466, Part::Loop, 1),
    ];
    let client = [
        (0, Part::Start, 0),
        (66, Part::Start, 1),
        (133, Part::Start, 2),
        (200, Part::Loop, 0),
        (266, Part::Loop, 1),
        (333, Part::Loop, 0),
        (400, Part::Loop, 1),
        (466, Part::Loop, 0),
    ];
    let of = clip(true);
    for (bugs, frames) in [(Bugs::Original, &original[..]), (Bugs::Fixed, &client[..])] {
        let (mut l, actions) = fought(Some(Arc::clone(&of)), bugs);
        let mut shown = Vec::new();
        for t in 1..=160 + 480 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
            let clip = l.drawn().clip.as_ref();
            assert_eq!(clip.is_some(), l.boxed(), "{t} ms");
            let frame = clip.map(|c| (c.part, c.frame));
            if let Some((part, k)) = frame
                && shown.last().is_none_or(|&(_, p, n)| (p, n) != (part, k))
            {
                shown.push((t - 160, part, k));
            }
        }
        assert_eq!(shown, frames, "{bugs:?}");
        // The window's OK ends it with the window.
        l.run(3_000, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
            .unwrap();
        assert!(!l.boxed() && l.drawn().clip.is_none() && l.clip.is_none());
    }
}

#[test]
fn a_clip_s_frame_is_a_picture_of_its_file_in_the_slot() {
    let frame = |looped, part, frame| ClipFrame {
        clip: clip(looped),
        part,
        frame,
    };
    let named = |shown: ClipFrame| match shown.draw() {
        ui::Draw::Picture {
            picture,
            x: 272,
            y: 89,
            player: None,
            size: None,
        } => picture,
        other => panic!("{other:?}"),
    };
    assert_eq!(named(frame(true, Part::Start, 2)), "lbstart.bik#2");
    assert_eq!(named(frame(true, Part::Loop, 1)), "lbloop.bik#1");
    // (A clip without a loop never shows one.)
    assert_eq!(named(frame(false, Part::Loop, 1)), "lbstart.bik#1");
    assert_eq!(clip_picture("Win3.bik", 0), "Win3.bik#0");
    // Without a clip, or with one of no frames, the slot stays bare.
    let empty = ResultClip {
        start: (
            "x.bik".into(),
            Timing {
                frames: 0,
                rate: [15, 1],
            },
        ),
        ..(*clip(false)).clone()
    };
    for bare in [None, Some(Arc::new(empty))] {
        let (mut l, actions) = fought(bare, Bugs::Fixed);
        for t in 1..=1700 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        assert!(l.boxed() && l.drawn().clip.is_none());
    }
}
