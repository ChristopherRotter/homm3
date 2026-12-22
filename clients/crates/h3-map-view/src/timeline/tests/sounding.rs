//! A cast's wait for its spell's sound (E24 M6 T9, design-m6 §6.58; `wait_for_sample` 0x59A4C0):
//! the recorded casts with their sounds' lengths, as `h3map.py`'s sound runs (`cast-fly-sound` …)
//! have them, compared whole with those by `super::casts`; here what the wait does with the input.

use super::*;

use super::casts::{casting, run_with};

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
    let during = fly(FLY_MS, &[(700, Action::Pointer([280, 280]))], end - 1);
    let s = during.state(end - 1);
    assert_eq!((s.objects, s.cycles), (0, 7));
    assert_eq!(during.kingdom.heroes[0].mana, 10);
    assert_eq!(
        (s.cursor.kind, s.cursor.frame, s.cursor.at),
        (DEFAULT_CURSOR, 1, [280, 280])
    );
    assert!(!during.idle() && !during.state(end - 1).book);
    let after = fly(FLY_MS, &[(700, Action::Pointer([280, 280]))], end);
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
fn what_is_given_during_the_wait_is_handled_at_its_end() {
    // A scroll by its key: at the end alone, not when it was given.
    let end = 300 + FLY_MS;
    let scroll = [(600, Action::Scroll(Direction::East))];
    let before = fly(FLY_MS, &scroll, end - 1);
    let after = fly(FLY_MS, &scroll, end);
    assert_eq!((before.view.x, after.view.x > before.view.x), (0, true));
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
