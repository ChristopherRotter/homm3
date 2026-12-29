//! Enter on the map with nothing open over it (E24 L11, MCL-Q108 (a); `adventure_key_down`'s
//! 0x409606): the selected town's screen, a lifted hero's, a standing hero chosen again; on another
//! player's turn the same screens, the viewer's hero chosen for the viewer alone.

use super::*;

use super::clicks::clicking;
use super::waiting::{home, waiting, waiting_start};
use crate::live::{ChosenTown, KingdomTown};
use crate::reach::{Hosted, TownOpened};

const ENTER: [Action; 2] = [Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)];

#[test]
fn enter_opens_the_selected_town_s_or_the_lifted_hero_s_screen() {
    let r = rules(Bugs::Fixed);
    // A town of the list's.
    let mut l = Loop::start(r.clone(), &clicking(Selected::Town(1))).unwrap();
    l.run(3, &ENTER).unwrap();
    let asked = l.town_asked().unwrap();
    assert_eq!((asked.at, asked.opened), (3, TownOpened::Listed(1)));
    // An ally's, which no slot shows: by its object; one whose place no object has nothing.
    let door = Pos { x: 3, y: 2, z: 0 };
    let row = KingdomTown::default();
    for (at, opened) in [
        (door, Some(TownOpened::Map(0))),
        (Pos { x: 0, y: 7, z: 0 }, None),
        (Pos { x: 200, ..door }, None),
    ] {
        let mut l = Loop::start(r.clone(), &clicking(Selected::Ally(row, at))).unwrap();
        l.run(3, &ENTER).unwrap();
        assert_eq!(l.town_asked().map(|a| a.opened), opened);
    }
    // A hero standing on its tile (the view scrolled off it) chosen again: lifted, the view
    // centred on it, no screen; lifted, its screen.
    let mut l = Loop::start(r.clone(), &clicking(Selected::Hero(0))).unwrap();
    l.run(3, &ENTER).unwrap();
    let s = l.state(3);
    assert_eq!((s.view.x, s.view.y), (4 - 9, 3 - 8));
    assert!(s.drawn.lifted.is_some() && l.hero_asked().is_none());
    l.run(4, &ENTER).unwrap();
    let asked = l.hero_asked().unwrap();
    assert_eq!((asked.at, asked.place, asked.waiting), (4, 0, false));
    // Nothing selected: nothing.
    let mut l = Loop::start(r, &clicking(Selected::None)).unwrap();
    let view = l.view;
    l.run(3, &ENTER).unwrap();
    assert_eq!((l.view, l.town_asked(), l.hero_asked()), (view, None, None));
}

#[test]
fn enter_of_a_recording_chooses_a_standing_hero_again_and_opens_no_screen() {
    // `key-enter` (recorded): the view scrolled off the hero, then Enter; a second one opens the
    // hero's screen, which no recording's loop plays.
    let mut l = walking(2, vec![east()]);
    l.run(1, &[Action::Scroll(Direction::East)]).unwrap();
    assert_eq!(l.state(1).view.x, 10);
    l.run(2, &ENTER).unwrap();
    let s = l.state(2);
    assert_eq!((s.view.x, s.view.y), (8, 9));
    assert!(s.drawn.lifted.is_some());
    assert_eq!(l.run(3, &ENTER), Ok(()), "no kingdom told: no hero's place");
}

#[test]
fn enter_on_another_s_turn_opens_the_viewer_s_own_screens() {
    let mut start = waiting_start();
    let host = Hosted {
        others: true,
        dialogs: true,
        heroes: true,
        towns: true,
        ..Hosted::default()
    };
    start.host = Some(host);
    // The viewer's selected hero, no walker lifted: chosen again for the viewer, none stepped.
    let mut l = waiting(&start);
    l.kingdom.selected = Selected::Hero(1);
    home(&mut l);
    let walker = (l.index, l.hero);
    l.run(3, &ENTER).unwrap();
    assert_eq!((l.view.x, l.view.y), (7 - 9, 3 - 8));
    assert_eq!((l.index, l.hero), walker);
    assert!(l.hero_asked().is_none() && !l.lifted);
    // The walker lifted: the viewer's hero's screen, its changes disabled.
    l.lifted = true;
    l.run(4, &ENTER).unwrap();
    let asked = l.hero_asked().unwrap();
    assert_eq!((asked.place, asked.waiting), (1, true));
    // The selected town's.
    let mut l = waiting(&start);
    l.kingdom.selected = Selected::Town(0);
    l.run(3, &ENTER).unwrap();
    let asked = l.town_asked().unwrap();
    assert_eq!((asked.opened, asked.waiting), (TownOpened::Listed(0), true));
    let door = l.chosen.towns[0].as_ref().map(|c: &ChosenTown| c.at);
    assert_eq!(asked.door, door);
    // Nothing selected: nothing.
    let mut l = waiting(&start);
    l.kingdom.selected = Selected::None;
    let view = l.view;
    l.run(3, &ENTER).unwrap();
    assert_eq!((l.view, l.hero_asked(), l.town_asked()), (view, None, None));
}
