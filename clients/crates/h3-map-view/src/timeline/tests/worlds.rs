//! The plain view of the world by the key V (E24 M6 T9, design-m6 §6.58): asked of play's host at the
//! key's down with a hero selected or none, on another player's turn too; its close drawn as View
//! Earth's with nothing spent.

use super::*;

use crate::live::Cast;
use crate::replay::Replay;

use super::casts::casting;
use super::played::closing;
use super::waiting::{waiting, waiting_start};

/// `cast-fly`'s map live, its view of the world the host's when `worlds`.
fn hosted(worlds: bool) -> Start {
    let (mut start, ..) = casting("cast-fly");
    start.live = true;
    start.host = Some(Hosted {
        worlds,
        ..Hosted::default()
    });
    start.casts.clear();
    start.cast_boxes.clear();
    start.cast_gates.clear();
    start
}

#[test]
fn v_asks_the_plain_view_and_its_close_draws_the_map_again() {
    let start = hosted(true);
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.run(1, &[Action::World, Action::Up]).unwrap();
    assert_eq!(l.world_asked(), Some(1));
    assert!(!l.under_dialog(1) && l.under_dialog(2) && l.boxed.is_none());
    // The map stands still under it; V again asks nothing new; another close leaves it asked.
    let before = l.drawn().clone();
    for t in 2..400 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.drawn(), &before);
    l.world(400).unwrap();
    l.close_world(3, None);
    assert_eq!(l.world_asked(), Some(1));
    // Its close: nothing cast, nothing spent, the whole screen drawn, the adventure cursor.
    let mana = l.kingdom.heroes[0].mana;
    l.add_cast(Cast::world(401), None, None);
    l.close_world(1, Some(closing(401)));
    l.run(401, &[]).unwrap();
    assert_eq!((l.world_asked(), l.next_cast), (None, 1));
    assert_eq!(l.kingdom.heroes[0].mana, mana);
    assert_eq!([l.cursor.kind, l.cursor.frame], [CURSOR_TYPE, 0]);
    assert!(l.drawn().lifted.is_none());
    // One the host closed at that millisecond already is not asked again.
    let host = l.host.as_mut().map(Arc::make_mut);
    host.unwrap().closed.push(500);
    l.world(500).unwrap();
    assert_eq!(l.world_asked(), None);
    // No hero selected: asked all the same (0x409340 tests none).
    let mut none = hosted(true);
    none.kingdom.selected = Selected::None;
    let mut l = Loop::start(rules(Bugs::Fixed), &none).unwrap();
    l.run(1, &[Action::World]).unwrap();
    assert_eq!(l.world_asked(), Some(1));
}

#[test]
fn v_through_the_replay_is_not_asked_again_once_closed() {
    let start = hosted(true);
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.give(1, Action::World);
    assert!(replay.at(10).is_ok());
    assert_eq!(replay.world_asked(), Some(1));
    // A close whose window did not open: nothing asked any more, no close drawn.
    replay.close_world(1, None);
    assert_eq!(replay.world_asked(), None);
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.give(1, Action::World);
    assert!(replay.at(10).is_ok());
    replay.add_cast(&Cast::world(20), None, None);
    replay.close_world(1, Some(closing(20)));
    let shown = replay.at(30).unwrap();
    assert!(replay.world_asked().is_none() && shown.drawn.lifted.is_none());
}

#[test]
fn v_without_its_host_does_nothing_and_a_recording_s_is_refused() {
    let mut l = Loop::start(rules(Bugs::Fixed), &hosted(false)).unwrap();
    l.run(1, &[Action::World]).unwrap();
    assert_eq!(l.world_asked(), None);
    let (start, ..) = casting("cast-fly");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    assert_eq!(
        l.run(1, &[Action::World]),
        Err(Unplayable::Spell(VIEW_EARTH))
    );
    // V ends a walk, as every key down.
    assert!(Action::World.ends_walk());
}

#[test]
fn v_on_another_player_s_turn_leaves_the_turn_s_panel_and_walker() {
    let mut start = waiting_start();
    if let Some(host) = &mut start.host {
        host.worlds = true;
    }
    let mut l = waiting(&start);
    l.run(3, &[Action::World]).unwrap();
    assert_eq!(l.world_asked(), Some(3));
    l.run(4, &[]).unwrap();
    let (status, lifted) = (l.kingdom.status.clone(), l.lifted);
    l.add_cast(Cast::world(5), None, None);
    l.close_world(3, Some(closing(5)));
    l.run(5, &[]).unwrap();
    assert!(l.world_asked().is_none() && l.next_cast == 1 && l.drawn.waiting);
    assert_eq!((&l.kingdom.status, l.lifted), (&status, lifted));
}
