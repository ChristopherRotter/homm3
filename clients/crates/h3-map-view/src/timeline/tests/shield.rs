//! The minimap on another's turn in a server's view (E24 M8 T10, design-m8 §8.57): the shield
//! through the computers' turns after the viewer's own, down at a whole update; else drawn as on the
//! viewer's own turn, with the viewer's hero on it.

use super::*;

use super::waiting::{home, item, waiting, waiting_start};

/// The computer whose turn [`waiting_start`]'s first is.
fn other(start: &Start) -> u8 {
    start.turns[0].turn.player
}

#[test]
fn the_shield_stands_through_a_computer_s_turn_until_the_screen_is_drawn_whole() {
    let start = waiting_start();
    let mut l = waiting(&start);
    assert!(l.drawn().minimap.shield);
    let before = l.drawn().minimap.clone();
    // A scroll and a hero's selection on the view's level draw no minimap (0x412D33).
    l.run(3, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!(l.drawn().minimap, before);
    home(&mut l);
    l.run(4, &[Action::Scroll(Direction::East)]).unwrap();
    assert_ne!(l.drawn().view, before.view);
    assert_eq!(l.drawn().minimap, before);
    // A town's selection updates the screen whole (0x417478): the minimap at the view's corner.
    let town = item(&l, panels::id::TOWN_PICTURES);
    l.run(5, &[Action::Click(town)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert!(!l.drawn().minimap.shield);
    assert_eq!(l.drawn().minimap.view, l.view);
    assert_eq!(l.drawn().minimap.hero, None);
    // From then on drawn: a hero's selection marks the viewer's own, not the turn's walker; a scroll
    // moves its box.
    let portrait = item(&l, panels::id::PORTRAITS);
    l.run(6, &[Action::Click(portrait)]).unwrap();
    let a = Pos { x: 4, y: 3, z: 0 };
    assert_eq!(
        (l.drawn().minimap.hero, l.drawn().minimap.index),
        (Some(a), Some(0))
    );
    l.run(7, &[Action::Scroll(Direction::East)]).unwrap();
    assert_eq!(l.drawn().minimap.view, l.view);
    // The next computer's start puts it up again; a selection on the other level takes it down.
    l.others_minimap(other(&start));
    assert!(l.drawn().minimap.shield);
    assert!(l.updates_whole(Selected::Hero(0), 1));
    assert!(!l.updates_whole(Selected::Hero(0), l.view.z));
}

#[test]
fn no_shield_after_another_human_s_turn() {
    // The last human's machine plays the computers: every other one draws its minimap on.
    let mut start = waiting_start();
    start.chat.humans = vec![0, other(&start)];
    let mut l = waiting(&start);
    assert!(!l.drawn().minimap.shield && l.passed);
    assert_eq!(l.drawn().minimap.view, l.view);
    l.chat_humans.clear();
    l.others_minimap(other(&start));
    assert!(!l.drawn().minimap.shield);
    // The viewer's own turn begins it anew.
    let mut alone = waiting(&waiting_start());
    alone.passed = true;
    assert!(alone.drawn().minimap.shield);
}

#[test]
fn a_reveal_on_another_s_turn_is_drawn_on_the_minimap() {
    // `network_message` 0x4060B2, 0x4061C6: an ally's walk's tiles.
    let mut start = waiting_start();
    let human = other(&start);
    start.chat.humans = vec![human];
    let seen = Pos { x: 0, y: 6, z: 0 };
    let told = Sighted {
        explored: vec![seen],
        ..Sighted::default()
    };
    start.turns[0].walks = vec![Steps {
        hero: usize::MAX,
        slot: 0,
        steps: Vec::new(),
        unseen: Vec::new(),
        sea: Vec::new(),
        ends: vec![End {
            told,
            ..End::default()
        }],
        seen: None,
        defends: Vec::new(),
        came: None,
    }];
    let l = waiting(&start);
    assert!(l.walked_tiles.contains(&seen));
    assert!(l.drawn().minimap.walked.contains(&seen));
}
