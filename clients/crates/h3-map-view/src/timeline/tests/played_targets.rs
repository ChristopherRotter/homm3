//! Play's casts with a target (E24 M6 T5f2, design-m6 §6.30): the host's cast at the book's close
//! with the engine's targets for the dialog's cursor and no fact ([`crate::casts::targeting`]);
//! the target chosen asked of the host ([`Loop::target_asked`]) and its answer given in the cast's
//! place ([`Loop::add_target`]), the loop run again from the choice: drawn as the recording's
//! click; the cancel's 732 with nothing asked; Town Portal's list's choice alike.

use super::*;

use crate::casts::{self, DIMENSION_DOOR, SCUTTLE_BOAT, TOWN_PORTAL};
use crate::live::Cast;
use crate::reach::TargetAsked;
use crate::replay::Replay;
use h3_ui::message::Style;

use super::casts::{casting, run_with, tile};
use super::played::{closing, hosted};
use super::turns::laid;

/// `id` played through the replay as play's window plays it: C asks the book at 160, the host
/// gives `cast` (its box `laid`, its list `gate`) and closes the book at its millisecond, the
/// recording's inputs after that millisecond given as they come.
fn replayed(
    id: &str,
    cast: &Cast,
    laid: (Option<Arc<MessageBox>>, Option<Arc<TownGate>>),
) -> Replay {
    replayed_under(Bugs::Original, id, cast, laid)
}

/// The same under `bugs`.
pub(super) fn replayed_under(
    bugs: Bugs,
    id: &str,
    cast: &Cast,
    (laid, gate): (Option<Arc<MessageBox>>, Option<Arc<TownGate>>),
) -> Replay {
    let (start, actions) = hosted(id);
    let mut replay = Replay::new(rules(bugs), &start, BTreeMap::new()).unwrap();
    for (t, given) in actions.range(..=160) {
        for &action in given {
            replay.give(*t, action);
        }
    }
    assert!(replay.at(160).is_ok());
    assert_eq!(replay.book_asked().map(|a| a.at), Some(160));
    replay.add_cast(cast, laid.as_ref(), gate.as_ref());
    replay.close_book(160, Some(closing(cast.at)));
    for (t, given) in actions.range(cast.at + 1..) {
        for &action in given {
            replay.give(*t, action);
        }
    }
    replay
}

/// `id`'s recorded cast as the host's answer: the engine's (spent at the millisecond the drawing
/// reaches), answered, with the dialog's `targets`.
fn answer(id: &str, targets: Option<Vec<Pos>>) -> Cast {
    let (start, ..) = casting(id);
    Cast {
        played: true,
        answered: true,
        targets,
        ..start.casts[0].clone()
    }
}

/// The door's dialog's cast at the book's close at 300: the recording's spell points, `targets`.
pub(super) fn door(id: &str, targets: Vec<Pos>) -> Cast {
    let (start, ..) = casting(id);
    casts::targeting(
        (DIMENSION_DOOR, 300, start.casts[0].mana),
        Some(targets),
        None,
    )
}

#[test]
fn the_door_s_target_is_asked_of_the_host_and_drawn_as_the_recordings_click() {
    // `cast-door-lands`: the engine's targets the landing's (13, 10) alone: the cursor the door's
    // over it (the click at 700), the arrow over the lake (400) and over Luna's own tile (600:
    // `ADV-QUIRK-86` off); the click asks the landing's answer, the dialog kept; given, the loop
    // runs again from it and draws the recording's landing to its end (964).
    let id = "cast-door-lands";
    let targets = vec![tile(13, 10)];
    let given = door(id, targets.clone());
    let mut replay = replayed(id, &given, (Some(laid("732", Style::Ok)), None));
    let arrow = replay.at(450).unwrap().cursor;
    assert_eq!([arrow.kind, arrow.frame], [CURSOR_TYPE, 0]);
    let own = replay.at(650).unwrap().cursor;
    assert_eq!([own.kind, own.frame], [CURSOR_TYPE, 0]);
    let before = replay.at(700).unwrap();
    let asked = replay.target_asked().unwrap();
    assert_eq!(
        asked,
        TargetAsked {
            at: 700,
            cast: 0,
            target: tile(13, 10)
        }
    );
    assert_eq!(before.cursor.frame, 41);
    // Asked again by the replay's runs, the same question; not answered, the dialog shows on,
    // taking Escape (E24 M6 T6b's side check).
    assert!(replay.at(800).is_ok());
    assert!(replay.box_keys());
    assert_eq!(replay.target_asked(), Some(asked));
    // An answer in a place the loop holds no cast at changes nothing but the question.
    let elsewhere = TargetAsked { cast: 9, ..asked };
    let mut held = Loop::start(rules(Bugs::Original), &hosted(id).0).unwrap();
    held.add_target(&elsewhere, answer(id, None), None);
    assert_eq!((held.casts.len(), held.target_asked()), (0, None));
    replay.add_target(&asked, &answer(id, Some(targets)), None);
    assert_eq!(replay.target_asked(), None);
    let recorded = run_with(id, 964, Bugs::Original, |_| {});
    assert_eq!(&replay.at(964).unwrap().drawn, recorded.drawn());
    // The caster's own tile among the targets (`ADV-QUIRK-86` on): the door's cursor over it.
    let mut replay = replayed(
        id,
        &door(id, vec![tile(12, 14), tile(13, 10)]),
        (None, None),
    );
    let own = replay.at(650).unwrap().cursor;
    assert_eq!([own.kind, own.frame], [CURSOR_TYPE, 41]);
}

#[test]
fn the_dialog_s_cancel_shows_732_and_asks_nothing() {
    // `cast-door-cancel`'s right press at 500: GENRLTXT 732 over the map as recorded, nothing
    // asked of the host, free; `cast-scuttle-cancel`'s Escape alike.
    let cancels = [
        ("cast-door-cancel", DIMENSION_DOOR),
        ("cast-scuttle-cancel", SCUTTLE_BOAT),
    ];
    for (id, spell) in cancels {
        let mut given = door(id, Vec::new());
        given.spell = spell;
        let mut replay = replayed(id, &given, (Some(laid("732", Style::Ok)), None));
        let recorded = run_with(id, 600, Bugs::Original, |_| {});
        assert_eq!(&replay.at(600).unwrap().drawn, recorded.drawn(), "{id}");
        assert_eq!(replay.target_asked(), None, "{id}");
    }
}

#[test]
fn an_answer_with_nothing_to_show_closes_the_dialog_free() {
    // The engine's refusal of the target with no box of the original's (the spell points): the
    // dialog closed at the click, nothing spent, no box; the next click asks nothing.
    let id = "cast-door-lands";
    let targets = vec![tile(13, 10)];
    let given = door(id, targets.clone());
    let mut replay = replayed(id, &given, (None, None));
    let mana = |change: &crate::replay::Change| {
        let i = match change.drawn.kingdom.selected {
            Selected::Hero(i) => i,
            other => panic!("{other:?}"),
        };
        change.drawn.kingdom.heroes[i].mana
    };
    let before = mana(&replay.at(699).unwrap());
    assert!(replay.at(700).is_ok());
    let asked = replay.target_asked().unwrap();
    let nothing = Cast {
        answered: true,
        ..given.clone()
    };
    replay.add_target(&asked, &nothing, None);
    let shown = replay.at(800).unwrap();
    assert!(shown.drawn.message.is_none());
    assert_eq!(replay.target_asked(), None);
    assert_eq!(mana(&shown), before);
    // A recording's own facts with nothing in them stay refused.
    let (start, ..) = casting(id);
    let mut bare = start.casts[0].clone();
    bare.to = None;
    let refused = run_with(id, 699, Bugs::Original, |s| s.casts[0] = bare.clone());
    let mut l = refused;
    assert_eq!(
        l.run(700, &[Action::Click([340, 148])]),
        Err(Unplayable::Cast(700))
    );
}

#[test]
fn town_portal_s_choice_is_asked_and_its_cancel_is_free() {
    // `cast-portal-list`: the list given with the book's close, the third town chosen at 400 and
    // OK'd at 500: asked with its entrance (28, 20), the list kept; answered, drawn as the
    // recording's landing to its end (764). `cast-portal-list-cancel`'s Escape: nothing asked,
    // nothing spent.
    let id = "cast-portal-list";
    let (start, ..) = casting(id);
    let gate = start.cast_gates[0].clone();
    let towns = start.casts[0].gate.clone();
    let given = casts::targeting((TOWN_PORTAL, 300, start.casts[0].mana), None, towns);
    let mut replay = replayed(id, &given, (None, gate));
    assert!(replay.at(560).is_ok());
    let asked = replay.target_asked().unwrap();
    assert_eq!((asked.at, asked.target), (500, tile(28, 20)));
    assert!(replay.at(560).unwrap().drawn.gate.is_some());
    // While its answer has not come the list's Cancel and its OK (Escape's, Enter's) change
    // nothing.
    for (t, key) in [(600, Key::Cancel), (650, Key::Ok)] {
        replay.give(t, Action::BoxKey(key));
        replay.give(t + 10, Action::BoxKeyUp(key));
    }
    assert!(replay.at(700).unwrap().drawn.gate.is_some());
    assert_eq!(replay.target_asked(), Some(asked));
    replay.add_target(&asked, &answer(id, None), None);
    let recorded = run_with(id, 764, Bugs::Original, |_| {});
    assert_eq!(&replay.at(764).unwrap().drawn, recorded.drawn());
    let id = "cast-portal-list-cancel";
    let (start, ..) = casting(id);
    let gate = start.cast_gates[0].clone();
    let towns = start.casts[0].gate.clone();
    let given = casts::targeting((TOWN_PORTAL, 300, start.casts[0].mana), None, towns);
    let mut replay = replayed(id, &given, (None, gate));
    let recorded = run_with(id, 700, Bugs::Original, |_| {});
    assert_eq!(&replay.at(700).unwrap().drawn, recorded.drawn());
    assert_eq!(replay.target_asked(), None);
}

/// The town list's cast at the book's close at 300 of `id` and the list laid out.
fn listed(id: &str) -> (Cast, Option<Arc<TownGate>>) {
    let (start, ..) = casting(id);
    let towns = start.casts[0].gate.clone();
    let given = casts::targeting((TOWN_PORTAL, 300, start.casts[0].mana), None, towns);
    (given, start.cast_gates[0].clone())
}

#[test]
fn a_refused_town_closes_the_list_free_or_with_its_box() {
    // E24 M6 T8 (R7-1, R4-2; design-m6 §6.50): `cast-portal-list`'s town OK'd at 500 refused with
    // nothing of the original's to show (the host's words: the turn's time ran out): the list
    // closed free, the map going on, where it ended play; refused with a box (GENRLTXT 126, the
    // points): the box, free.
    let id = "cast-portal-list";
    let (given, gate) = listed(id);
    let refused = |told: Option<u16>| {
        let mut replay = replayed(id, &given, (None, gate.clone()));
        assert!(replay.at(560).is_ok());
        let asked = replay.target_asked().unwrap();
        let cast = Cast {
            answered: true,
            told,
            ..given.clone()
        };
        let laid = told.map(|_| laid("126", Style::Ok));
        replay.add_target(&asked, &cast, laid.as_ref());
        let shown = replay.at(700).unwrap();
        assert!(shown.drawn.gate.is_none());
        assert_eq!(replay.target_asked(), None);
        assert!(!replay.box_keys());
        (shown.drawn.message.clone(), laid)
    };
    assert_eq!(refused(None), (None, None));
    let (shown, laid) = refused(Some(126));
    assert!(laid.is_some());
    assert_eq!(shown, laid);
}

#[test]
fn a_refused_target_shows_its_box() {
    // The door's target refused with a box that comes before the dialog (GENRLTXT 126: the points
    // gone since): the box, free, where it ended play; a recording's own facts with it refused.
    let id = "cast-door-lands";
    let given = door(id, vec![tile(13, 10)]);
    let mut replay = replayed(id, &given, (None, None));
    assert!(replay.at(700).is_ok());
    let asked = replay.target_asked().unwrap();
    let cast = Cast {
        answered: true,
        told: Some(126),
        ..given
    };
    let tired = laid("126", Style::Ok);
    replay.add_target(&asked, &cast, Some(&tired));
    assert_eq!(replay.at(800).unwrap().drawn.message, Some(tired));
    let mut l = run_with(id, 699, Bugs::Original, |_| {});
    if let Some(targeting) = &mut l.targeting {
        targeting.cast.told = Some(126);
    }
    assert_eq!(
        l.run(700, &[Action::Click([340, 148])]),
        Err(Unplayable::Spell(DIMENSION_DOOR))
    );
}
