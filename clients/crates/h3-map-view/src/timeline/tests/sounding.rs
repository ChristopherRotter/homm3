//! A cast's wait for its spell's sound (E24 M6 T9, design-m6 §6.58; `wait_for_sample` 0x59A4C0):
//! the recorded casts with their sounds' lengths, as `h3map.py`'s sound runs (`cast-fly-sound` …)
//! have them, compared whole with those by `super::casts`; here what the wait does with the input.

use super::*;

use crate::clock::Said;
use crate::replay::Replay;
use crate::sound::Cue;

use super::casts::{casting, run_with};
use super::timeouts::clock;

/// Fly's `flyspell.wav`, ms.
const FLY_MS: u32 = 1251;

/// `cast-fly`'s loop to `until` with its sound `sample` long, `given` added to its inputs.
fn fly(sample: u32, given: &[(u32, Action)], until: u32) -> Loop {
    let (mut start, mut actions, _, _) = casting("cast-fly");
    start.casts[0].sample = Some(sample);
    for &(t, action) in given {
        actions.entry(t).or_default().push(action);
    }
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

#[test]
fn the_map_stands_until_the_spell_s_sound_ends() {
    // Fly at 300: the cost spent then, the objects still, the book's cursor following the mouse,
    // the palettes' clock on; at the sound's end (1551) the adventure cursor and the redraws due.
    let end = 300 + FLY_MS;
    let during = fly(FLY_MS, &[(700, Action::Pointer([720, 400]))], end - 1);
    let s = during.state(end - 1);
    assert_eq!((s.objects, s.cycles), (0, 7));
    assert_eq!(during.kingdom.heroes[0].mana, 10);
    assert_eq!(
        (s.cursor.kind, s.cursor.frame, s.cursor.at),
        (DEFAULT_CURSOR, 1, [720, 400])
    );
    assert!(!during.idle() && !during.state(end - 1).book);
    let after = fly(FLY_MS, &[(700, Action::Pointer([720, 400]))], end);
    let s = after.state(end);
    assert_eq!(s.objects, 2);
    assert_eq!(s.cursor.kind, CURSOR_TYPE);
    assert!(after.idle());
    // The wait is `wait_for_sample`'s 4 s at most, whatever the sound.
    assert!(!fly(9_000, &[], 4_299).idle());
    assert!(fly(9_000, &[], 4_300).idle());
    // No sound: none (the silent recording).
    let silent = run_with("cast-fly", 300, Bugs::Original, |_| {});
    assert_eq!(fly(0, &[], 300).drawn(), silent.drawn());
}

#[test]
fn a_wait_whose_facts_fail_is_refused_at_its_end() {
    // Scuttle Boat's cost spent at another millisecond than the wait's end (2018).
    let (mut start, actions, _, _) = casting("cast-scuttle");
    start.casts[0].sample = Some(1418);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..2018 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.run(2018, &[]), Err(Unplayable::Cast(2018)));
}

#[test]
fn what_is_given_during_the_wait_is_handled_at_its_end() {
    // A scroll by its key: at the end alone, not when it was given.
    let end = 300 + FLY_MS;
    let scroll = [(600, Action::Scroll(Direction::East))];
    let before = fly(FLY_MS, &scroll, end - 1);
    let after = fly(FLY_MS, &scroll, end);
    assert_eq!((before.view.x, after.view.x > before.view.x), (0, true));
}

/// `cast-fly`'s loop hosted, its sound [`FLY_MS`] long, to `until` with the focus's `changes`;
/// its sounds.
fn unfocused(changes: &[(u32, bool)], until: u32) -> (Loop, Vec<String>) {
    let (mut start, actions, _, _) = casting("cast-fly");
    start.casts[0].sample = Some(FLY_MS);
    start.host = Some(Hosted::default());
    let tiles = crate::sound::tests::tiles(36, |_, _| 1, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(tiles));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for &(t, on) in changes {
        l.focus(t, on);
    }
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    let ends = |(t, cue)| match cue {
        Cue::EffectEnd(name) => Some(alloc::format!("{t} {name}")),
        _ => None,
    };
    let ends = l.take_cues().into_iter().filter_map(ends).collect();
    (l, ends)
}

#[test]
fn the_focus_lost_stops_the_sound_and_with_it_the_wait() {
    // `sound_focus_lost` 0x599C40 stops the sample: the wait's loop leaves, what is left cut.
    let end = 300 + FLY_MS;
    assert!(!unfocused(&[(700, false)], 699).0.idle());
    let (l, ends) = unfocused(&[(700, false)], 700);
    assert!(l.idle());
    assert_eq!(ends, ["700 flyspell.wav"]);
    // Regained does not bring it back; a change before the cast is none of its.
    assert!(unfocused(&[(700, false), (701, true)], 702).0.idle());
    let before = [(100, false), (200, true)];
    assert!(!unfocused(&before, end - 1).0.idle());
    let (l, ends) = unfocused(&before, end);
    assert!(l.idle() && ends.is_empty());
    // Lost as the wait begins: none.
    assert!(unfocused(&[(300, false)], 300).0.idle());
    // Through the replay: run again from the loss, the click of the start's casts with it.
    let (mut start, actions, _, _) = casting("cast-fly");
    start.casts[0].sample = Some(FLY_MS);
    start.host = Some(Hosted::default());
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let stands = replay.at(end - 1).unwrap().drawn.frames;
    replay.focus(700, false);
    assert!(replay.at(end - 1).unwrap().drawn.frames > stands);
    // No host: nothing kept.
    let mut bare = run_with("cast-fly", 1, Bugs::Original, |_| {});
    bare.focus(1, false);
    assert!(bare.host.is_none());
}

#[test]
fn what_comes_from_outside_during_the_wait_leaves_it_whole() {
    // E24 M8's chat and host's clock beside it: a player's line shows and sounds at once, the
    // turn's time run out in it opens its box once the spell's sound is over; the map as still as
    // without them.
    let end = 300 + FLY_MS;
    let (mut start, actions, _, _) = casting("cast-fly");
    start.casts[0].sample = Some(FLY_MS);
    start.host = Some(Hosted::default());
    start.clock = Some(clock(true));
    let mut plain = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut l = plain.clone();
    for t in 1..=end + 1 {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        plain.run(t, given).unwrap();
        if t == 700 {
            l.hear(t, Said::Turn(1));
        }
        if t == 800 {
            l.expire(t);
        }
        l.run(t, given).unwrap();
        if (700..end).contains(&t) {
            assert_eq!(l.chat.shown(), [Said::Turn(1)], "{t}");
            assert!(l.sounding.is_some() && l.boxed.is_none(), "{t}");
            assert_eq!(l.state(t).objects, plain.state(t).objects, "{t}");
        }
    }
    assert!(plain.idle());
    assert_eq!(l.boxed.as_ref().map(|b| &b.told), Some(&Told::Expired));
}

#[test]
fn a_sound_held_before_the_wait_plays_on_as_much_later() {
    // Scuttle Boat's sound at 600, its dissolve to 864: the focus away from 700 to 800, so the
    // sound's end at 2018 comes at 2118; away still at 864 the wait is none.
    let to = |changes: &[(u32, bool)], spent: u32, until: u32| {
        let change = |start: &mut Start| {
            start.casts[0].sample = Some(1418);
            start.casts[0].spent = Some(spent);
            start.host = Some(Hosted {
                focus: changes.to_vec(),
                ..Hosted::default()
            });
        };
        run_with("cast-scuttle", until, Bugs::Original, change)
    };
    assert!(!to(&[], 2018, 2017).idle() && to(&[], 2018, 2018).idle());
    let held = [(700, false), (800, true)];
    assert!(!to(&held, 2118, 2117).idle() && to(&held, 2118, 2118).idle());
    assert!(to(&[(700, false)], 864, 864).sounding.is_none());
}

#[test]
fn a_box_over_the_map_and_the_silent_casts_wait_for_nothing_left() {
    // Visions' sound shorter than its box stood: nothing left at its close (560); longer, the
    // wait from there, the cost already spent.
    let visions = |sample, until| {
        run_with("cast-visions", until, Bugs::Original, |start| {
            start.casts[0].sample = Some(sample);
        })
    };
    let l = visions(200, 560);
    assert!(l.sounding.is_none() && l.boxed.is_none());
    let l = visions(1_481, 1_780);
    assert!(l.sounding.is_some() && l.kingdom.heroes[0].mana == 28);
    assert!(visions(1_481, 1_781).sounding.is_none());
    // Summon Boat's failed draw plays no sound: its length waits for nothing.
    let l = run_with("cast-boat-failed", 560, Bugs::Original, |start| {
        start.casts[0].sample = Some(1_200);
    });
    assert!(l.sounding.is_none() && l.boxed.is_none());
}
