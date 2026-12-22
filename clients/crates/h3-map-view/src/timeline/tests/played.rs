//! Play's casts without a target (E24 M6 T5f1, design-m6 §6.29): the hosted spell book's close
//! with the host's cast given ([`Loop::add_cast`]) drawn as a recording's click on its place; the
//! book's close with no spell (a recording's Escape, play's every close without a cast); Visions'
//! box and Disguise; MCL-Q217 (b): play's adventure cursor at a cast box's close.

use super::*;

use crate::casts::{CLOSED, DISGUISE, VIEW_AIR, VIEW_EARTH, VISIONS};
use crate::live::Cast;
use crate::reach::Closing;
use crate::replay::Replay;
use h3_ui::message::Style;

use super::casts::{casting, effects, run_to, run_with};
use super::turns::laid;

/// `id`'s start live, its book the host's, its casts none (the host gives them), under `bugs`;
/// its actions.
pub(super) fn hosted(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions, _, _) = casting(id);
    start.live = true;
    start.host = Some(Hosted {
        books: true,
        ..Hosted::default()
    });
    start.casts.clear();
    start.cast_boxes.clear();
    start.cast_gates.clear();
    (start, actions)
}

/// The close at `at` with the mouse at (700, 300), as play's window tells it.
pub(super) fn closing(at: u32) -> Closing {
    Closing {
        at,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    }
}

/// `id` played live under `bugs` to `until`: C asks the book at 160 (its click's actions left
/// out), the host gives `cast` (with its box `laid`) and closes the book at its millisecond.
fn played(id: &str, bugs: Bugs, (cast, laid): (Cast, Option<Arc<MessageBox>>), until: u32) -> Loop {
    let (start, actions) = hosted(id);
    let mut l = Loop::start(rules(bugs), &start).unwrap();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.book_asked().map(|a| a.at), Some(160));
    let at = cast.at;
    l.add_cast(cast, laid, None);
    l.close_book(160, Some(closing(at)));
    for t in 161..=until {
        // The box's keys of the recording after the close (`cast-boat-failed`'s Return).
        let given = actions.get(&t).filter(|_| t > at);
        l.run(t, given.map_or(&[][..], Vec::as_slice)).unwrap();
    }
    l
}

/// `id`'s recorded cast as play's host gives it: the engine's (spent at the millisecond the
/// drawing reaches), its points `points`.
fn engine(id: &str, points: Option<u32>) -> Cast {
    let (start, ..) = casting(id);
    Cast {
        played: true,
        points,
        ..start.casts[0].clone()
    }
}

#[test]
fn a_hosted_books_close_plays_the_hosts_cast_as_the_recordings_click() {
    // Fly given at the close's 300: drawn as `cast-fly`'s click at 300, every millisecond after.
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let l = played("cast-fly", bugs, (engine("cast-fly", None), None), 300);
        let recorded = run_with("cast-fly", 300, bugs, |_| {});
        assert!(!l.state(300).book && l.book_asked().is_none());
        assert_eq!(l.kingdom.heroes[0].mana, 10);
        assert_eq!(l.drawn(), recorded.drawn(), "{bugs:?}");
        assert_eq!(l.cursor(), recorded.cursor(), "{bugs:?}");
        let (l, recorded) = (
            played("cast-fly", bugs, (engine("cast-fly", None), None), 600),
            run_with("cast-fly", 600, bugs, |_| {}),
        );
        assert_eq!(l.drawn(), recorded.drawn(), "{bugs:?}");
    }
    // A cast given at another millisecond than the close's: the close a hosted dialog's whole
    // redraw, the cast never played.
    let mut late = engine("cast-fly", None);
    late.at = 301;
    let (start, actions) = hosted("cast-fly");
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l.add_cast(late, None, None);
    l.close_book(160, Some(closing(300)));
    for t in 161..=400 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!((l.next_cast, l.kingdom.heroes[0].mana), (0, 30));
}

#[test]
fn the_hosts_cast_is_given_through_the_replay_and_its_points_are_the_engines() {
    // Town Portal's landing given through the replay: its points the engine's at the landing's
    // end (564), not memory's.
    let (start, actions) = hosted("cast-portal-lands");
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    for (t, given) in actions.range(..=160) {
        for &action in given {
            replay.give(*t, action);
        }
    }
    assert!(replay.at(160).is_ok());
    assert_eq!(replay.book_asked().map(|a| a.at), Some(160));
    let cast = engine("cast-portal-lands", Some(1234));
    replay.add_cast(&cast, None, None);
    replay.close_book(160, Some(closing(300)));
    let landed = replay.at(564).unwrap();
    let i = match landed.drawn.kingdom.selected {
        Selected::Hero(i) => i,
        other => panic!("{other:?}"),
    };
    assert_eq!(landed.drawn.kingdom.heroes[i].points, 1234);
    assert_eq!(landed.drawn.kingdom.heroes[i].mana, cast.mana);
}

#[test]
fn a_hosted_cast_s_box_closes_with_the_adventure_cursor_in_play() {
    // MCL-Q217 (b): `cast-boat-failed`'s 337 given by the host, closed by Return at 560: the
    // cost spent then, the adventure cursor in play, the book's last as the original's.
    let laid = Some(laid("337", Style::Ok));
    for (bugs, cursor) in [
        (Bugs::Original, [DEFAULT_CURSOR, 1]),
        (Bugs::Fixed, [CURSOR_TYPE, 0]),
    ] {
        let given = (engine("cast-boat-failed", None), laid.clone());
        let l = played("cast-boat-failed", bugs, given.clone(), 559);
        assert!(l.boxed.is_some() && l.kingdom.heroes[0].mana == 10);
        let l = played("cast-boat-failed", bugs, given, 560);
        assert!(l.boxed.is_none());
        assert_eq!(l.kingdom.heroes[0].mana, 3, "{bugs:?}");
        assert_eq!([l.cursor.kind, l.cursor.frame], cursor, "{bugs:?}");
        // The recording's, under either: the same cursor.
        let recorded = run_with("cast-boat-failed", 560, bugs, |_| {});
        assert_eq!([recorded.cursor.kind, recorded.cursor.frame], cursor);
    }
    // Its box not laid out by the host: the close refused.
    let (start, actions) = hosted("cast-boat-failed");
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l.add_cast(engine("cast-boat-failed", None), None, None);
    l.close_book(160, Some(closing(300)));
    for t in 161..300 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.run(300, &[]), Err(Unplayable::Cast(300)));
}

#[test]
fn the_books_close_with_no_spell_steps_the_objects_and_casts_nothing() {
    // Play's close with no spell at 300: nothing cast, the redraw due since the book opened run
    // (the objects' step), the adventure cursor (recorded: `cast-escape`'s).
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let cursor = [CURSOR_TYPE, 0];
        let before = played("cast-fly", bugs, (Cast::closed(300), None), 299);
        let l = played("cast-fly", bugs, (Cast::closed(300), None), 300);
        assert!(!l.state(300).book && l.next_cast == 1);
        assert_eq!(l.kingdom.heroes[0].mana, 30);
        assert_eq!(l.state(300).objects, before.state(299).objects + 1);
        assert_eq!([l.cursor.kind, l.cursor.frame], cursor, "{bugs:?}");
    }
    // A recording's: a box key's press at the close's millisecond closes it (`cast-escape`'s
    // Escape at 300); another millisecond's, or a key at a spell's click, is dropped.
    let (mut start, mut actions, _, _) = casting("cast-fly");
    start.casts[0].spell = CLOSED;
    actions.insert(300, vec![Action::BoxKey(Key::Cancel)]);
    actions.insert(250, vec![Action::BoxKey(Key::Ok)]);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=299 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(l.state(299).book);
    l.run(300, &actions[&300]).unwrap();
    assert!(!l.state(300).book && l.kingdom.heroes[0].mana == 30);
    let (start, mut actions, _, _) = casting("cast-fly");
    actions
        .get_mut(&300)
        .unwrap()
        .insert(0, Action::BoxKey(Key::Ok));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=300 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(!l.state(300).book && l.kingdom.heroes[0].mana == 10);
}

#[test]
fn visions_sounds_before_its_box_and_disguise_as_fly() {
    // `cast-visions`: the spell's sound at the click, GENRLTXT 66 over the map, the cost at the
    // box's close (560); `cast-disguise`: its sound and the cost at the click, the adventure
    // cursor.
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-visions", 600),
        [press(100), "300 effect visions.wav".to_string(), press(500)]
    );
    let l = run_to("cast-visions", 300);
    assert_eq!(l.casts[0].spell, VISIONS);
    assert!(l.boxed.is_some() && l.kingdom.heroes[0].mana == 30);
    let l = run_to("cast-visions", 560);
    assert!(l.boxed.is_none() && l.kingdom.heroes[0].mana == 28);
    assert_eq!(
        effects("cast-disguise", 400),
        [press(100), "300 effect disguise.wav".to_string()]
    );
    let l = run_to("cast-disguise", 300);
    assert_eq!(l.casts[0].spell, DISGUISE);
    assert!(l.kingdom.heroes[0].mana < 30);
    // Visions' box is its spell's alone; Visions with no box of its own, refused.
    for (id, spell, record) in [("cast-boat-failed", 0, 66), ("cast-visions", VISIONS, 337)] {
        let (mut start, actions, _, _) = casting(id);
        start.casts[0].spell = spell;
        start.casts[0].told = Some(record);
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        for t in 1..300 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        assert_eq!(l.run(300, &actions[&300]), Err(Unplayable::Spell(spell)));
    }
}

#[test]
fn the_view_of_the_world_s_close_spends_the_cast() {
    // E24 M6 T6g (design-m6 §6.47): View Earth and View Air given at their window's close (here
    // the book's 300): the whole screen drawn, the engine's points spent, the adventure cursor;
    // a cast that spent nothing leaves them.
    let given = |spell: u8, spent: Option<u32>| Cast {
        spell,
        spent,
        mana: 18,
        ..engine("cast-fly", None)
    };
    for spell in [VIEW_EARTH, VIEW_AIR] {
        for bugs in [Bugs::Original, Bugs::Fixed] {
            let l = played("cast-fly", bugs, (given(spell, Some(250)), None), 299);
            assert_eq!((l.next_cast, l.kingdom.heroes[0].mana), (0, 30));
            let l = played("cast-fly", bugs, (given(spell, Some(250)), None), 300);
            assert!(!l.state(300).book && l.next_cast == 1);
            assert_eq!(l.kingdom.heroes[0].mana, 18);
            assert_eq!([l.cursor.kind, l.cursor.frame], [CURSOR_TYPE, 0]);
        }
    }
    let l = played("cast-fly", Bugs::Fixed, (given(VIEW_AIR, None), None), 300);
    assert_eq!((l.next_cast, l.kingdom.heroes[0].mana), (1, 30));
    // A recording's spent at another millisecond than its close's: refused.
    let (mut start, actions, _, _) = casting("cast-fly");
    start.casts[0].spell = VIEW_EARTH;
    start.casts[0].spent = Some(301);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..300 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.run(300, &actions[&300]), Err(Unplayable::Cast(300)));
}
