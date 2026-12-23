//! The map's clicks on the player's own turn (E24 M7 T8b, the hand test of kit m7a's K1;
//! `tile_click_path` 0x40A5D0's left branch): a town of the player's clicked is selected first
//! and its screen opens at the next click; with a hero selected on its level its body's click
//! selects it (the mouse's mode 5); a hero of the player's on the selected town's entrance is
//! selected, its screen at the next click. The cursor follows the selection.

use super::*;

use super::hosted::town_start;
use crate::hover::frame;
use crate::live::{KingdomTown, TownName, TownStatus};
use crate::reach::{HeroAsked, Hosted, Reach, Stand, TownOpened};

/// [`town_start`] with `selected` (a hero the loop's walker, none else; its path none), a second
/// town of Red's chosen at (1, 7) (off the map's drawn town), Blue's C away from the entrance at
/// (1, 7), and a host that takes the hero and town screens and gives an empty reach for A's and
/// B's stands.
pub(super) fn clicking(selected: Selected) -> Start {
    let mut start = town_start();
    start.heroes[2].at = Pos { x: 1, y: 7, z: 0 };
    start.kingdom.towns = vec![KingdomTown::default(); 2];
    start.chosen.towns.push(Some(ChosenTown {
        at: Pos { x: 1, y: 7, z: 0 },
        status: TownStatus {
            name: TownName::Record(1),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    }));
    start.kingdom.selected = selected;
    start.path = Vec::new();
    (start.hero, start.index) = match selected {
        Selected::Hero(i) => (Some(start.heroes[i]), Some(i)),
        _ => (None, None),
    };
    let still = |hero| Stand {
        hero,
        walks: 0,
        turns: 0,
        answers: 0,
        battles: 0,
    };
    start.host = Some(Hosted {
        heroes: true,
        towns: true,
        reaches: (0..2)
            .map(|h| (still(h), Arc::new(Reach::default())))
            .collect(),
        ..Hosted::default()
    });
    start
}

/// The view's corner at (0, 0) again, where [`on`] points at the map's tiles (a selection centres
/// the view), and the pointer moved over `at` at `t` (its tile looked at again): the cursor there.
pub(super) fn over(l: &mut Loop, t: u32, at: [i32; 2]) -> u32 {
    l.view = ViewAt { x: 0, y: 0, z: 0 };
    l.column = None;
    l.run(t, &[Action::Pointer(at)]).unwrap();
    l.state(t).cursor.frame
}

#[test]
fn a_town_of_the_player_s_clicked_on_the_map_is_selected_then_opened() {
    let r = rules(Bugs::Fixed);
    let body = on(2, 2);
    // Nothing selected: its body (or its entrance) selected first, no screen; the town's cursor
    // over it; its screen at the second click.
    for cell in [body, on(3, 2)] {
        let mut l = Loop::start(r.clone(), &clicking(Selected::None)).unwrap();
        l.run(1, &[Action::Click(cell)]).unwrap();
        assert_eq!(l.kingdom.selected, Selected::Town(0));
        assert_eq!(l.town_asked(), None);
        assert_eq!(over(&mut l, 2, cell), frame::TOWN);
        l.run(3, &[Action::Click(cell)]).unwrap();
        let asked = l.town_asked().unwrap();
        assert_eq!((asked.at, asked.opened), (3, TownOpened::Map(0)));
    }
    // Another town selected: the one clicked selected, no screen.
    let mut l = Loop::start(r.clone(), &clicking(Selected::Town(1))).unwrap();
    l.run(1, &[Action::Click(body)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!(l.town_asked(), None);
    // The same town selected: its screen at once.
    let mut l = Loop::start(r.clone(), &clicking(Selected::Town(0))).unwrap();
    l.run(1, &[Action::Click(body)]).unwrap();
    assert_eq!(l.town_asked().map(|a| a.opened), Some(TownOpened::Map(0)));
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // A hero selected: its body's click (the mouse's mode 5) selects it, the hero put back; then
    // its screen.
    let mut l = Loop::start(r.clone(), &clicking(Selected::Hero(0))).unwrap();
    assert_eq!(over(&mut l, 1, body), frame::TOWN);
    l.run(2, &[Action::Click(body)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!((l.hero, l.index, l.town_asked()), (None, None, None));
    assert_eq!(l.heroes()[0].at, Pos { x: 4, y: 3, z: 0 });
    assert_eq!(over(&mut l, 3, body), frame::TOWN);
    l.run(4, &[Action::Click(body)]).unwrap();
    assert_eq!(l.town_asked().map(|a| a.opened), Some(TownOpened::Map(0)));
    // A hero selected on another level: the arrow over the town, its click selects it.
    let mut below = clicking(Selected::Hero(0));
    below.heroes[0].at.z = 1;
    below.hero = Some(below.heroes[0]);
    let mut l = Loop::start(r.clone(), &below).unwrap();
    // A's record (the start's mouse-over has it on the first level alone).
    l.selected_id = Some(16);
    assert_eq!(over(&mut l, 1, body), frame::ARROW);
    l.run(2, &[Action::Click(body)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!(l.town_asked(), None);
    // Blue's hero on the entrance (a hero on top, not the player's): nothing.
    let mut blue = clicking(Selected::None);
    blue.heroes[2].at = Pos { x: 3, y: 2, z: 0 };
    let mut l = Loop::start(r.clone(), &blue).unwrap();
    l.run(1, &[Action::Click(on(3, 2))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
    assert_eq!(l.town_asked(), None);
    // A town whose choice the live part does not give: its click nothing, the hero's path kept.
    let mut unchosen = clicking(Selected::Hero(0));
    unchosen.chosen.towns[0] = None;
    let mut l = Loop::start(r, &unchosen).unwrap();
    l.run(1, &[Action::Click(body)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!(l.town_asked(), None);
}

#[test]
fn a_hero_on_the_selected_town_s_entrance_is_selected_then_its_screen_opens() {
    let r = rules(Bugs::Fixed);
    let entrance = on(3, 2);
    let mut start = clicking(Selected::Town(0));
    start.heroes[1].at = Pos { x: 3, y: 2, z: 0 };
    // The town selected: B selected (not the town's screen), the hero's cursor over it; its hero
    // screen at the second click.
    let mut l = Loop::start(r.clone(), &start).unwrap();
    l.run(1, &[Action::Click(entrance)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    assert_eq!(
        (l.index, l.town_asked(), l.hero_asked()),
        (Some(1), None, None)
    );
    assert_eq!(over(&mut l, 2, entrance), frame::HERO);
    l.run(3, &[Action::Click(entrance)]).unwrap();
    let asked = HeroAsked {
        at: 3,
        place: 1,
        id: Some(20),
        waiting: false,
    };
    assert_eq!(l.hero_asked(), Some(asked));
    assert_eq!(l.town_asked(), None);
    // Nothing selected: B selected too.
    start.kingdom.selected = Selected::None;
    let mut l = Loop::start(r.clone(), &start).unwrap();
    l.run(1, &[Action::Click(entrance)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    // B's choice not known: nothing live.
    let mut unknown = start.clone();
    unknown.chosen.heroes.truncate(1);
    let mut l = Loop::start(r.clone(), &unknown).unwrap();
    l.run(1, &[Action::Click(entrance)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
    // B the list's selection standing on its tile (no walker of the loop's): its screen (class
    // 34 and the screen player's selected hero, 0x40AA25).
    start.kingdom.selected = Selected::Hero(1);
    let mut l = Loop::start(r.clone(), &start).unwrap();
    l.run(1, &[Action::Click(entrance)]).unwrap();
    assert_eq!(l.hero_asked().map(|a| a.place), Some(1));
    // Another hero selected on its level: a meeting's path (none here), never B's selection.
    let mut met = clicking(Selected::Hero(0));
    met.heroes[1].at = Pos { x: 3, y: 2, z: 0 };
    let mut l = Loop::start(r, &met).unwrap();
    l.run(1, &[Action::Click(entrance)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!((l.town_asked(), l.hero_asked()), (None, None));
}
