//! Enter on the map with nothing open over it (E24 L11, MCL-Q108 (a); `adventure_key_down`'s
//! 0x409606): the selected town's screen, a lifted hero's, a standing hero chosen again; on another
//! player's turn the same screens, the viewer's hero chosen for the viewer alone.

use super::*;

use super::clicks::clicking;
use super::hosted::town_start;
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

#[test]
fn t_chooses_the_next_town_round_the_list() {
    let r = rules(Bugs::Fixed);
    let press = [Action::NextTown, Action::Up];
    // No town selected: the first, the hero's path cleared first; then the next, then round.
    let mut start = clicking(Selected::Hero(0));
    start.path = town_start().path;
    let mut l = Loop::start(r.clone(), &start).unwrap();
    assert!(!l.path.is_empty());
    for (t, town) in [(1, 0), (2, 1), (3, 0)] {
        l.run(t, &press).unwrap();
        assert_eq!(l.kingdom.selected, Selected::Town(town));
        assert_eq!((l.hero, l.town_asked()), (None, None));
        assert!(l.path.is_empty());
    }
    // An ally's town is in no list of the player's; no town, nothing.
    let ally = Selected::Ally(KingdomTown::default(), Pos { x: 3, y: 2, z: 0 });
    let mut l = Loop::start(r.clone(), &clicking(ally)).unwrap();
    l.run(1, &press).unwrap();
    assert_eq!(l.kingdom.selected, ally);
    let mut none = clicking(Selected::None);
    (none.kingdom.towns, none.chosen.towns) = (Vec::new(), Vec::new());
    let mut l = Loop::start(r, &none).unwrap();
    l.run(1, &press).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
    // On another's turn the viewer's own.
    let mut l = waiting(&waiting_start());
    let walker = l.index;
    l.run(3, &press).unwrap();
    assert_eq!((l.kingdom.selected, l.index), (Selected::Town(0), walker));
    assert_eq!((l.view.x, l.view.y), (3 - 9, 2 - 8));
}

#[test]
fn a_recording_refuses_the_screens_and_a_choice_it_does_not_know() {
    let refused = Err(Unplayable::Panel(PARK));
    let recorded = |selected| {
        let mut start = clicking(selected);
        (start.live, start.host) = (false, None);
        start
    };
    let r = rules(Bugs::Fixed);
    let start = recorded(Selected::Town(0));
    let mut l = Loop::start(r.clone(), &start).unwrap();
    assert_eq!(l.run(1, &ENTER), refused);
    // T from the first town to the second, whose choice the recording does not give.
    let mut start = start;
    start.chosen.towns[1] = None;
    let mut l = Loop::start(r, &start).unwrap();
    assert_eq!(l.run(1, &[Action::NextTown]), refused);
}

#[test]
fn a_view_of_play_opens_with_its_hero_lifted() {
    let mut start = clicking(Selected::Hero(0));
    start.host.as_mut().unwrap().lifted = true;
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    assert!(l.state(0).drawn.lifted.is_some());
    // Enter its screen at once; the view moved, it is put back.
    let mut moved = l.clone();
    l.run(1, &ENTER).unwrap();
    assert_eq!(l.hero_asked().unwrap().place, 0);
    moved.run(1, &[Action::Scroll(Direction::East)]).unwrap();
    assert!(moved.state(1).drawn.lifted.is_none());
    // None without a hero.
    let mut start = clicking(Selected::None);
    start.host.as_mut().unwrap().lifted = true;
    let l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    assert!(l.state(0).drawn.lifted.is_none());
}
