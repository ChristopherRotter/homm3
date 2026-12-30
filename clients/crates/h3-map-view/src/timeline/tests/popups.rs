//! A right press on the map (E24 M6 T9, design-m6 §6.58): the popup of the monster or the hero
//! under the mouse, asked of play's host, held until the button's release.

use super::*;

use h3_ui::message::Style;

use crate::clock::Said;
use crate::levels::Offer;
use crate::live::{ChosenTown, TownName, TownStatus};
use crate::popup::text::Help;
use crate::popup::{Popup, PopupAsked, PopupOf, Stand, TileOf, TownOf};
use crate::replay::Replay;

use super::casts::{casting, tile};
use super::levels::{levelling, run as run_start};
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
        stand: Stand::Cell([5, 5]),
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
fn a_host_without_popups_and_one_that_lays_none_out_show_nothing() {
    let nothing = |start: &Start, at: [i32; 2]| {
        let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
        l.run(1, &right(at)).unwrap();
        assert!(l.popup_asked().is_none() && l.idle(), "{at:?}");
    };
    // No mouse-over.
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
    // The mouse-over's facts, which play's host lays a tile's text out of.
    assert!(replay.hover().is_some());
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

/// What a right press at `at` asks under `start`, and where it stands.
fn asks(start: &Start, at: [i32; 2]) -> Option<(Stand, PopupOf)> {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    l.run(1, &right(at)).unwrap();
    assert_eq!(l.popup_asked().is_none(), l.idle(), "{at:?}");
    l.popup_asked().map(|asked| (asked.stand, asked.of))
}

#[test]
fn every_tile_of_the_view_tells_something() {
    let start = hosted(true);
    let on = |start: &Start, c: [i32; 2]| {
        let (stand, of) = asks(start, cell(c)).unwrap();
        assert_eq!(stand, Stand::Cell(c));
        of
    };
    // Plain ground: the tile itself.
    let PopupOf::Tile(TileOf::Tile(ground, at)) = on(&start, [1, 1]) else {
        panic!("no tile");
    };
    assert_eq!((ground.class, ground.object, at), (0, None, [4, 7, 0]));
    // A tile hidden (from (24, 24) on) and one past the map's edge.
    let mut corner = start.clone();
    corner.view.x = 24;
    corner.view.y = 24;
    assert_eq!(on(&corner, [2, 2]), PopupOf::Tile(TileOf::Unexplored));
    assert_eq!(asks(&corner, cell([15, 2])), None);
    // A town's and a garrison's object, whatever part of it lies there.
    let mut seen = start;
    seen.hover = seen.hover.map(|hover| {
        let mut hover = Arc::unwrap_or_clone(hover);
        for (object, x, class) in [(98, 5, 98), (97, 6, 33)] {
            hover.come(&Added {
                object,
                at: tile(x, 12),
                class: hover::MONSTER,
                subclass: 0,
            });
            hover.became(object, class, 0);
        }
        Arc::new(hover)
    });
    assert_eq!(on(&seen, [2, 6]), PopupOf::Town(TownOf::Map(98)));
    assert_eq!(on(&seen, [3, 6]), PopupOf::Garrison(97));
}

#[test]
fn the_panels_items_tell_their_help_and_the_rows_their_heroes_and_towns() {
    let start = hosted(true);
    let help = |at| match asks(&start, at) {
        Some((_, PopupOf::Help(help))) => Some(help),
        None => None,
        other => panic!("{at:?}: {other:?}"),
    };
    // The minimap, the kingdom's button, the underground's (disabled on one level), end turn, the
    // hero list's down arrow (disabled), the status window's rim and the window, the resource
    // bar's gold, its picture's area, the wood's and the date; the status bar's edit and the frame
    // nothing.
    for (at, item) in [
        ([700, 98], 0),
        ([695, 212], 2),
        ([727, 212], 3),
        ([711, 372], 11),
        ([641, 380], 13),
        ([607, 395], 1),
        ([545, 586], 18),
        ([520, 586], 18),
        ([45, 586], 19),
        ([700, 586], 25),
        ([771, 204], 15),
        ([771, 380], 16),
    ] {
        assert_eq!(help(at), Some(Help::Item(item)), "{at:?}");
    }
    assert_eq!(help([700, 480]), Some(Help::StatusWindow));
    for at in [[300, 565], [604, 180], [602, 300]] {
        assert_eq!(help(at), None, "{at:?}");
    }
    // The first row's hero, its bars' help; the last row empty.
    let luna = Loop::start(rules(Bugs::Fixed), &start).unwrap().selected_id;
    let row = asks(&start, [641, 228]);
    assert_eq!(row, Some((Stand::Row(228), PopupOf::Hero(luna.unwrap()))));
    assert_eq!(help([613, 228]), Some(Help::Item(14)));
    assert_eq!(help([669, 228]), Some(Help::Item(14)));
    assert_eq!(help([641, 356]), None);
    assert_eq!(help([613, 356]), None);
    // The town list's first town; an empty slot.
    let mut towns = start.clone();
    towns.kingdom.towns = vec![KingdomTown::default(); 2];
    let row = asks(&towns, [771, 260]);
    assert_eq!(
        row,
        Some((Stand::Row(260), PopupOf::Town(TownOf::Listed(1, None))))
    );
    assert_eq!(asks(&towns, [771, 292]), None);
}

#[test]
fn a_town_s_row_is_its_town_s_wherever_it_stands_in_the_view_s_list() {
    // R-l3-1: the row's town by its entrance, as the list shown has it.
    let mut start = hosted(true);
    let listed = |start: &Start, y| match asks(start, [771, y]) {
        Some((_, PopupOf::Town(TownOf::Listed(place, door)))) => (place, door),
        other => panic!("{other:?}"),
    };
    start.kingdom.towns = vec![KingdomTown::default(); 2];
    let doors = [tile(18, 20), tile(3, 5)];
    let of = |at| ChosenTown {
        at,
        status: TownStatus {
            name: TownName::Record(0),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    };
    start.chosen.towns = vec![Some(of(doors[0])), Some(of(doors[1]))];
    assert_eq!(listed(&start, 228), (0, Some(doors[0])));
    assert_eq!(listed(&start, 260), (1, Some(doors[1])));
    start.chosen.towns = vec![Some(of(doors[1])), None];
    assert_eq!(listed(&start, 228), (0, Some(doors[1])));
    assert_eq!(listed(&start, 260), (1, None));
}

/// The recorded run `l` in play from here on, its host taking popups when `taken`.
fn takes_popups(l: &mut Loop, taken: bool) {
    l.live = true;
    l.host = Some(Arc::new(Hosted {
        popups: taken,
        ..Hosted::default()
    }));
}

/// A right press on `at` at `t` over the box of `l`, its text laid out by the host four milliseconds
/// later: it shows then, over the box, and goes at the release, the mouse shown again.
pub(super) fn held_late(l: &mut Loop, t: u32, at: [i32; 2]) {
    let mut host = l.host.as_deref().cloned().unwrap_or_default();
    host.popups = true;
    (l.live, l.host) = (true, Some(Arc::new(host)));
    let under = l.drawn().message.clone();
    assert!(under.is_some());
    l.run(t, &right(at)).unwrap();
    assert_eq!(l.popup_asked().map(|asked| asked.at), Some(t));
    let popup = laid("told", Style::Popup);
    l.give_popup(Popup {
        asked: t,
        at: t + 4,
        laid: Some(popup.clone()),
    });
    l.run(t + 3, &[]).unwrap();
    assert!(l.drawn().described.is_none() && !l.cursor.shown);
    l.run(t + 4, &[]).unwrap();
    assert_eq!(l.drawn().described, Some(popup));
    l.run(t + 5, &[Action::RightRelease]).unwrap();
    assert!(l.drawn().described.is_none() && l.cursor.shown);
    assert_eq!(l.drawn().message, under);
}

#[test]
fn a_level_ups_offer_holds_its_description_over_the_dialog() {
    let (start, actions, ..) = levelling("level-up");
    let mut l = run_start(&start, &actions, 1200);
    takes_popups(&mut l, true);
    let left = [351, 413];
    let dialog = l.drawn().message.clone().unwrap();
    // Beside the offers a right press does nothing.
    l.run(1210, &right([390, 300])).unwrap();
    assert!(l.popup_asked().is_none() && l.cursor.shown);
    l.run(1220, &right(left)).unwrap();
    let asked = l.popup_asked().unwrap();
    let PopupOf::Skill(Offer { .. }) = asked.of else {
        panic!("{asked:?}");
    };
    assert!(!l.cursor.shown && l.drawn().described.is_none());
    let popup = laid("a skill", Style::Popup);
    let give = |l: &mut Loop, asked, laid| {
        l.give_popup(Popup {
            asked,
            at: asked,
            laid,
        });
    };
    give(&mut l, 1220, Some(popup.clone()));
    // Held while the mouse moves away: an offer's key and Enter dropped, the dialog under it.
    let dropped = [
        Action::Pointer([448, 413]),
        Action::Offer(1),
        Action::BoxKey(Key::Ok),
    ];
    l.run(1230, &dropped).unwrap();
    assert_eq!(l.drawn().described.as_deref(), Some(&*popup));
    assert_eq!(l.drawn().message.as_deref(), Some(&*dialog));
    l.run(1240, &[Action::RightRelease]).unwrap();
    assert!(l.drawn().described.is_none() && l.cursor.shown);
    assert_eq!(l.cursor.at, l.rules.drawn_at([448, 413]));
    // A left press ends it and chooses nothing.
    l.run(1250, &right([448, 413])).unwrap();
    give(&mut l, 1250, Some(popup));
    l.run(1251, &[Action::Click([448, 413])]).unwrap();
    assert!(l.drawn().described.is_none());
    assert_eq!(l.drawn().message.as_deref(), Some(&*dialog));
    // One the host lays none out for is gone at once.
    l.run(1260, &right([448, 413])).unwrap();
    give(&mut l, 1260, None);
    l.run(1261, &[]).unwrap();
    assert!(l.drawn().described.is_none() && l.cursor.shown);
    // The dialog closed by the game under it: it goes too.
    l.run(1270, &right([448, 413])).unwrap();
    l.close_box(1271, boxes::OK).unwrap();
    assert!(l.popup_asked().is_none() && l.describing.is_none() && l.cursor.shown);
    // A recording's press without its popup is refused.
    let mut l = run_start(&start, &actions, 1200);
    assert_eq!(l.run(1220, &right(left)), Err(Unplayable::OverView(left)));
    // Without a host that takes popups nothing holds.
    let mut l = run_start(&start, &actions, 1200);
    takes_popups(&mut l, false);
    l.run(1220, &right(left)).unwrap();
    assert!(l.cursor.shown && l.popup_asked().is_none());
}

#[test]
fn a_boxes_pictures_hold_their_texts_over_it() {
    // A chest's choice (its two pictures the gold's): each held over the box, which stays as it
    // was; beside them nothing.
    let (start, mut actions, ..) = levelling("level-up-twice");
    actions.retain(|&t, _| t < 500);
    let mut l = run_start(&start, &actions, 900);
    takes_popups(&mut l, true);
    let shown = l.drawn().message.clone().unwrap();
    l.run(910, &right([400, 200])).unwrap();
    assert!(l.popup_asked().is_none() && l.cursor.shown);
    l.run(920, &right([462, 380])).unwrap();
    let asked = l.popup_asked().unwrap();
    assert_eq!(asked.of, PopupOf::Picture(6, 0));
    let popup = laid("a picture", Style::Popup);
    l.give_popup(Popup {
        asked: 920,
        at: 920,
        laid: Some(popup.clone()),
    });
    l.run(930, &[Action::Pointer([338, 380])]).unwrap();
    assert_eq!(l.drawn().described.as_deref(), Some(&*popup));
    l.run(940, &[Action::Click([338, 380])]).unwrap();
    assert!(l.drawn().described.is_none() && l.cursor.shown);
    assert_eq!(l.drawn().message.as_deref(), Some(&*shown));
    // The gold chosen and the OK held by the mouse: its own loop drops the right press.
    let ok = shown.dialog.item(boxes::OK).unwrap().area().unwrap();
    let [x, y] = [0, 1].map(|i| shown.dialog.place[i] + ok.0[i] + ok.1[i] / 2);
    l.run(950, &[Action::Click([462, 380])]).unwrap();
    // R-l12-1 (CLT-Q39): Enter held as the text opens and let go under it: the OK goes up without
    // its click, and the mouse can press it again.
    let down = |l: &Loop| {
        let message = l.drawn().message.as_ref();
        message.is_some_and(|m| m.shown.state(boxes::OK).pressed)
    };
    l.run(952, &[Action::BoxKey(Key::Ok)]).unwrap();
    assert!(down(&l));
    l.run(953, &right([462, 380])).unwrap();
    l.run(954, &[Action::BoxKeyUp(Key::Cancel)]).unwrap();
    assert!(down(&l) && l.describing.is_some());
    l.run(955, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(!down(&l) && l.describing.is_some());
    l.run(956, &[Action::RightRelease]).unwrap();
    assert!(l.describing.is_none());
    l.run(960, &[Action::Press([x, y])]).unwrap();
    assert!(down(&l));
    l.run(970, &right([462, 380])).unwrap();
    assert!(l.popup_asked().is_none() && l.cursor.shown);
}

#[test]
fn an_input_after_a_long_still_box_runs_the_loop_from_just_before_it() {
    // R-l3-4: the level-up's dialog open a minute with nothing moving.
    let (start, mut actions, ..) = levelling("level-up");
    actions.retain(|&t, _| t <= 1200);
    let new = |actions: &BTreeMap<u32, Vec<Action>>| {
        Replay::new(rules(Bugs::Original), &start, actions.clone()).unwrap()
    };
    let mut replay = new(&actions);
    let mut still = 0;
    while let Some(change) = replay.after(still, 2_000).unwrap() {
        still = change.t;
    }
    assert_eq!(replay.after(still, 60_000).unwrap(), None);
    assert_eq!(replay.behind(), None);
    let at = still + 59_700;
    let press = Action::Press([351, 413]);
    replay.give(at, press);
    assert!((at - 1_000..at).contains(&replay.ran()));
    // As known ahead; and from the change itself for one soon after it.
    actions.insert(at, vec![press]);
    let mut ahead = new(&actions);
    assert_eq!(replay.at(at).unwrap(), ahead.at(at).unwrap());
    replay.give(still + 10, Action::Pointer([390, 300]));
    assert_eq!(replay.ran(), still);
    replay.restart();
    assert_eq!(replay.ran(), 0);
}
