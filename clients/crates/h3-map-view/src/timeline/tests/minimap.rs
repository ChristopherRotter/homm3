//! The minimap on another's turn in a server's view (E24 M8 T10, design-m8 §8.57): drawn as on the
//! viewer's own turn, with the viewer's hero on it, a computer's turn too (MCL-Q194 (b): no shield,
//! no cover); on the machine that plays the computer the shield.

use super::*;

use super::waiting::{item, waiting, waiting_start};

/// The player whose turn [`waiting_start`]'s first is.
fn other(start: &Start) -> u8 {
    start.turns[0].turn.player
}

#[test]
fn the_minimap_stands_through_a_computer_s_turn_in_a_server_s_view() {
    let mut start = waiting_start();
    start.computer = Computer {
        speed: 5,
        blackout: true,
    };
    // Drawn as the turn starts, the viewer's selection gone; no cover under Blackout Computer.
    let mut l = waiting(&start);
    assert!(l.drawn().waiting && l.drawn().cover.is_none());
    assert_eq!(l.drawn().minimap.view, l.view);
    assert_eq!(
        (l.drawn().minimap.hero, l.drawn().minimap.index),
        (None, None)
    );
    // A hero's selection on the view's level marks the viewer's own, not the turn's walker; a
    // scroll moves its box.
    let a = Pos { x: 4, y: 3, z: 0 };
    l.run(3, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    let shown = &l.drawn().minimap;
    assert_eq!((shown.hero, shown.index), (Some(a), Some(0)));
    assert_eq!(shown.view, l.view);
    let before = l.view;
    l.run(4, &[Action::Scroll(Direction::East)]).unwrap();
    assert_ne!(l.view, before);
    assert_eq!(l.drawn().minimap.view, l.view);
    // A town's selection marks no hero.
    let town = item(&l, panels::id::TOWN_PICTURES);
    l.run(5, &[Action::Click(town)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!(l.drawn().minimap.view, l.view);
    assert_eq!(l.drawn().minimap.hero, None);
}

#[test]
fn the_minimap_stands_still_through_a_computer_s_turn_played_here() {
    // A single game's or a hot seat's: the shield in its place, every draw returning at once.
    let mut start = waiting_start();
    start.host = Some(Hosted::default());
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(2, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    assert!(l.drawn().computer && !l.drawn().waiting);
    let before = l.drawn().minimap.clone();
    l.view.x += 1;
    l.draw_minimap();
    assert_eq!(l.drawn().minimap, before);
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
        out: Vec::new(),
        sea: Vec::new(),
        ends: vec![End {
            told,
            ..End::default()
        }],
        seen: None,
        defends: Vec::new(),
        glass: Vec::new(),
        came: None,
    }];
    let l = waiting(&start);
    assert!(l.walked_tiles.contains(&seen));
    assert!(l.drawn().minimap.walked.contains(&seen));
}
