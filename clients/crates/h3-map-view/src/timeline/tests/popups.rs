//! A right press on the map (E24 M6 T9, design-m6 §6.58): the popup of the monster or the hero
//! under the mouse, asked of play's host, held until the button's release.

use super::*;

use h3_ui::message::Style;

use crate::clock::Said;
use crate::popup::{Popup, PopupAsked, PopupOf};
use crate::replay::Replay;

use super::casts::{casting, tile};
use super::turns::laid;
use super::waiting::{waiting, waiting_start};

/// The middle of the view's cell (`column`, `row`) (`view_cell_tile` 0x407B10: the screen / 32).
fn cell([column, row]: [i32; 2]) -> [i32; 2] {
    [32 * column + 16, 32 * row + 16]
}

/// `cast-door-lands`' map live under a host that takes popups when `taken`: Red's Luna at
/// (12, 14), Blue's hero at (8, 11), the view's corner (3, 6); a monster (creature 13, 7 of it)
/// at (6, 9).
fn hosted(taken: bool) -> Start {
    let (mut start, ..) = casting("cast-door-lands");
    start.live = true;
    start.host = Some(Hosted {
        popups: taken,
        ..Hosted::default()
    });
    start.casts.clear();
    start.cast_boxes.clear();
    start.cast_gates.clear();
    start.hover = start.hover.map(|hover| {
        let mut hover = Arc::unwrap_or_clone(hover);
        hover.come(&Added {
            object: 99,
            at: tile(6, 9),
            class: hover::MONSTER,
            subclass: 13,
        });
        // The word's count its low 12 bits (0x41717A).
        hover.word(99, 0x7000 | 7);
        Arc::new(hover)
    });
    start
}

fn right(at: [i32; 2]) -> [Action; 2] {
    [Action::Pointer(at), Action::RightPress]
}

#[test]
fn a_right_press_asks_whose_popup_and_holds_the_map_until_the_release() {
    let mut l = Loop::start(rules(Bugs::Fixed), &hosted(true)).unwrap();
    l.run(1, &[Action::Pointer(cell([5, 5]))]).unwrap();
    let before = l.drawn().clone();
    // Blue's hero at (8, 11): asked, the mouse hidden, the map still, nothing drawn yet.
    l.run(2, &right(cell([5, 5]))).unwrap();
    let blue = l.hover.as_ref().unwrap().current([8, 11, 0], None).unwrap();
    let asked = PopupAsked {
        at: 2,
        cell: [5, 5],
        selected: l.selected_id,
        of: PopupOf::Hero(blue.hero.unwrap()),
    };
    assert_eq!(l.popup_asked(), Some(asked));
    assert!(!l.cursor.shown && !l.idle() && l.drawn().message.is_none());
    // Every message but the button's release dropped (0x602ACD): a key, a scroll, a move.
    let dropped = [
        Action::Scroll(Direction::East),
        Action::BoxKey(Key::Ok),
        Action::Key(Hotkey::EndTurn),
        Action::Pointer(cell([7, 7])),
        Action::RightPress,
    ];
    l.run(300, &dropped).unwrap();
    assert_eq!((l.view, l.popup_asked()), (before.view, Some(asked)));
    // The host's answer from 400 on (a server's): shown then.
    let popup = laid("popup", Style::Popup);
    l.give_popup(Popup {
        asked: 2,
        at: 400,
        laid: Some(popup.clone()),
    });
    assert_eq!(l.popup_asked(), None);
    l.run(399, &[]).unwrap();
    assert!(l.drawn().message.is_none());
    l.run(400, &[]).unwrap();
    assert_eq!(l.drawn().message.as_deref(), Some(&*popup));
    // The release: gone, the mouse shown where it is, the objects' step due since.
    l.run(500, &[Action::RightRelease]).unwrap();
    assert!(l.idle() && l.drawn().message.is_none() && l.cursor.shown);
    assert_eq!(l.cursor.at, l.rules.drawn_at(cell([7, 7])));
}

#[test]
fn a_left_press_or_release_ends_it_and_does_nothing_more() {
    let at = cell([3, 3]);
    for ends in [
        Action::Press(at),
        Action::Release(at),
        Action::Click(at),
        Action::RightRelease,
    ] {
        let mut l = Loop::start(rules(Bugs::Fixed), &hosted(true)).unwrap();
        l.run(1, &right(cell([3, 3]))).unwrap();
        // The monster at (6, 9), by its creature and its count's word's first count.
        let of = PopupOf::Monster {
            tile: [6, 9, 0],
            creature: 13,
            count: 7,
        };
        assert_eq!(l.popup_asked().map(|a| a.of), Some(of));
        l.run(2, &[ends]).unwrap();
        assert!(l.idle() && l.popup_asked().is_none(), "{ends:?}");
        assert!(l.path.is_empty() && l.moving.is_none() && l.held.is_none());
        // An answer after it shows nothing.
        l.give_popup(Popup {
            asked: 1,
            at: 3,
            laid: Some(laid("popup", Style::Popup)),
        });
        l.run(3, &[]).unwrap();
        assert!(l.idle() && l.drawn().message.is_none());
    }
}

#[test]
fn the_other_tiles_and_a_host_without_popups_show_nothing() {
    let nothing = |start: &Start, at: [i32; 2]| {
        let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
        l.run(1, &right(at)).unwrap();
        assert!(l.popup_asked().is_none() && l.idle(), "{at:?}");
    };
    // Plain ground, off the view (a list's slot), an unexplored tile (hidden from (24, 24) on),
    // no mouse-over.
    nothing(&hosted(true), cell([1, 1]));
    nothing(&hosted(true), [640, 230]);
    let mut hidden = hosted(true);
    hidden.view.x = 18;
    hidden.view.y = 18;
    nothing(&hidden, cell([10, 10]));
    let mut bare = hosted(true);
    bare.hover = None;
    nothing(&bare, cell([5, 5]));
    // A host that takes none: as the other screens it does not take.
    nothing(&hosted(false), cell([5, 5]));
    // One that lays none out: given before or after, no popup.
    let mut l = Loop::start(rules(Bugs::Fixed), &hosted(true)).unwrap();
    let none = |asked, at| Popup {
        asked,
        at,
        laid: None,
    };
    l.give_popup(none(1, 1));
    l.run(1, &right(cell([5, 5]))).unwrap();
    assert!(l.idle() && l.popup_asked().is_none());
    l.run(2, &right(cell([5, 5]))).unwrap();
    assert!(!l.idle());
    l.give_popup(none(2, 3));
    l.run(3, &[]).unwrap();
    assert!(l.idle());
}

#[test]
fn the_selected_hero_lifted_off_the_middle_is_asked_too() {
    // Luna at (12, 14): the view's middle (9, 8), where the click's selection lifts her.
    let mut l = Loop::start(rules(Bugs::Fixed), &hosted(true)).unwrap();
    l.lifted = true;
    let luna = l.selected_id.unwrap();
    l.run(1, &right(cell([9, 8]))).unwrap();
    assert_eq!(l.popup_asked().map(|a| a.of), Some(PopupOf::Hero(luna)));
}

#[test]
fn another_players_turn_shows_popups_too() {
    let start = hosted(true);
    let mut waits = waiting_start();
    waits.hover = start.hover.clone();
    waits.view = start.view;
    if let Some(host) = &mut waits.host {
        host.popups = true;
    }
    let mut l = waiting(&waits);
    l.run(50, &right(cell([3, 3]))).unwrap();
    assert!(l.popup_asked().is_some());
    l.run(60, &[Action::RightRelease]).unwrap();
    assert!(l.boxed.is_none());
}

#[test]
fn a_message_from_the_server_closes_a_popup_held_on_another_players_turn() {
    // E24 M8's kept message (design-m8 §8.28) over a popup, shown or still asked of the server: gone
    // as at its button's release, the mouse shown again; a player's line under it closes nothing.
    // An answer come after it shows nothing.
    let start = hosted(true);
    let mut waits = waiting_start();
    waits.hover = start.hover.clone();
    waits.view = start.view;
    if let Some(host) = &mut waits.host {
        host.popups = true;
    }
    for answered in [true, false] {
        let mut l = waiting(&waits);
        l.run(50, &right(cell([3, 3]))).unwrap();
        let popup = |at| Popup {
            asked: 50,
            at,
            laid: Some(laid("popup", Style::Popup)),
        };
        if answered {
            l.give_popup(popup(50));
        }
        l.hear(55, Said::Turn(1));
        l.run(55, &[]).unwrap();
        assert_eq!(l.chat.shown().last(), Some(&Said::Turn(1)));
        assert_eq!(l.drawn().message.is_some(), answered);
        assert!(l.popup_held() && !l.cursor.shown);
        l.keep(60);
        l.run(60, &[]).unwrap();
        assert!(l.boxed.is_none() && l.cursor.shown && l.ai.is_some());
        assert!(l.popup_asked().is_none());
        l.give_popup(popup(61));
        l.run(61, &[Action::RightRelease]).unwrap();
        assert!(l.boxed.is_none() && l.drawn().message.is_none());
    }
}

#[test]
fn the_replay_runs_again_with_the_popup_given() {
    let mut replay = Replay::new(rules(Bugs::Fixed), &hosted(true), BTreeMap::new()).unwrap();
    for action in right(cell([5, 5])) {
        replay.give(2, action);
    }
    assert!(replay.at(20).is_ok());
    let asked = replay.popup_asked().unwrap();
    let popup = laid("popup", Style::Popup);
    replay.give_popup(&Popup {
        asked: asked.at,
        at: asked.at,
        laid: Some(popup.clone()),
    });
    let shown = replay.at(20).unwrap();
    assert_eq!(shown.drawn.message.as_deref(), Some(&*popup));
    assert!(replay.popup_asked().is_none());
}

#[test]
fn a_recordings_press_shows_its_own_popup_or_fails() {
    let mut start = hosted(false);
    (start.live, start.host) = (false, None);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let refused = Err(Unplayable::OverView(cell([5, 5])));
    assert_eq!(l.run(1, &right(cell([5, 5]))), refused);
    let popup = laid("popup", Style::Popup);
    start.popups = vec![Popup {
        asked: 1,
        at: 1,
        laid: Some(popup.clone()),
    }];
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.run(1, &right(cell([5, 5]))).unwrap();
    assert_eq!(l.drawn().message.as_deref(), Some(&*popup));
}
