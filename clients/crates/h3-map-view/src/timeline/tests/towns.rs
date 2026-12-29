//! The town list in a running view (E24 M8 T10, design-m8 §8.57): a town the viewer takes chosen
//! by its slot at once, an ally's town clicked on the map selected on any turn.

use super::*;

use super::clicks::{clicking, over};
use super::hosted::{entry, hero_status};
use super::waiting::{home, item, waiting, waiting_start};
use crate::hover::frame;
use crate::live::{
    ChosenTown, KingdomStatus, KingdomTown, Status, TownListed, TownName, TownStatus,
};
use crate::reach::{TownAfter, TownOpened};

/// A town listed: its entrance `at`, its hall's bit `hall`.
fn listed(at: Pos, hall: u32) -> TownListed {
    TownListed {
        row: KingdomTown {
            faction: 3,
            fort: true,
            built: false,
        },
        chosen: ChosenTown {
            at,
            status: TownStatus {
                name: TownName::Record(7),
                buildings: 1 << hall,
                garrison: false,
                army: [None; 7],
                silo: Vec::new(),
                income: 1000,
            },
        },
    }
}

/// The fixture's town's entrance.
const DOOR: Pos = Pos { x: 3, y: 2, z: 0 };

#[test]
fn an_ally_s_town_clicked_is_selected_as_the_view_has_it_then_opened() {
    let r = rules(Bugs::Fixed);
    let town = listed(DOOR, 11);
    // The fixture's town colour 2's, Red's ally. Nothing selected, its cells; a hero selected on
    // its level, its body (the mouse's mode 5).
    for (selected, cell) in [
        (Selected::None, on(2, 2)),
        (Selected::None, on(3, 2)),
        (Selected::Hero(0), on(2, 2)),
    ] {
        let mut start = clicking(selected);
        start.kingdom.tops[1] = 1;
        let mut l = Loop::start(r.clone(), &start).unwrap();
        l.set_owner(0, Some(2));
        assert_eq!(over(&mut l, 1, cell), frame::TOWN);
        let before = l.clone();
        // Asked of the host once, nothing selected yet.
        l.run(2, &[Action::Click(cell)]).unwrap();
        assert_eq!(l.ally_asked(), Some((2, DOOR)));
        assert_eq!(l.kingdom.selected, selected);
        assert!(!l.ally_selected());
        // Given: run again from before the click it is selected, its window built, the view on it,
        // no slot of the viewer's list marked and the list at its first town.
        let mut l = before;
        l.add_ally((2, DOOR), Some(town.clone()));
        l.run(2, &[Action::Click(cell)]).unwrap();
        assert_eq!(l.ally_asked(), None);
        assert_eq!(l.kingdom.selected, Selected::Ally(town.row, DOOR));
        assert!(l.ally_selected());
        assert_eq!((l.hero, l.index), (None, None));
        assert_eq!(l.kingdom.tops[1], 0);
        assert_eq!((l.view.x, l.view.y), (3 - 9, 2 - 8));
        let window = Some(Status::Town(town.chosen.status.clone()));
        assert_eq!(l.drawn().kingdom.status, window);
        assert_eq!(crate::lists::selected_slot(&l.drawn().kingdom), None);
        assert_eq!(l.town_asked(), None);
        // Clicked again: its town screen.
        assert_eq!(over(&mut l, 3, cell), frame::TOWN);
        l.run(4, &[Action::Click(cell)]).unwrap();
        assert_eq!(l.town_asked().map(|a| a.opened), Some(TownOpened::Map(0)));
        // A screen's close keeps it and its window.
        let hero = |i: usize, id| (id, start.kingdom.heroes[i], hero_status(id, false, 10));
        let after = TownAfter {
            heroes: Vec::from([hero(0, 16), hero(1, 20)]),
            ..TownAfter::default()
        };
        l.town_after(5, &after);
        assert_eq!(l.kingdom.selected, Selected::Ally(town.row, DOOR));
        assert_eq!(l.kingdom.selection, window);
    }
    // One the host's view does not show: nothing.
    let mut l = Loop::start(r.clone(), &clicking(Selected::None)).unwrap();
    l.set_owner(0, Some(2));
    l.add_ally((1, DOOR), None);
    l.run(1, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!((l.kingdom.selected, l.ally_asked()), (Selected::None, None));
    // An enemy's: nothing asked.
    let mut l = Loop::start(r.clone(), &clicking(Selected::None)).unwrap();
    l.set_owner(0, Some(1));
    l.run(1, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!((l.kingdom.selected, l.ally_asked()), (Selected::None, None));
    // A recording's, without a host: refused.
    let mut start = clicking(Selected::None);
    (start.host, start.live) = (None, false);
    let mut l = Loop::start(r, &start).unwrap();
    l.set_owner(0, Some(2));
    let refused = l.run(1, &[Action::Click(on(2, 2))]);
    assert_eq!(refused, Err(Unplayable::NoPath([3, 2, 0])));
}

#[test]
fn an_ally_s_town_told_plays_its_click_again() {
    let mut start = clicking(Selected::None);
    Arc::make_mut(start.hover.as_mut().unwrap()).own(0, Some(2));
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.give(2, Action::Click(on(2, 2)));
    replay.at(4).unwrap();
    let asked = replay.ally_asked().unwrap();
    assert_eq!((asked, replay.ally_selected()), ((2, DOOR), false));
    replay.add_ally(asked, Some(&listed(DOOR, 10)));
    replay.at(4).unwrap();
    assert_eq!((replay.ally_asked(), replay.ally_selected()), (None, true));
    assert_eq!(replay.called(), None);
}

#[test]
fn an_ally_s_town_clicked_on_another_s_turn_is_selected_for_the_viewer() {
    let start = waiting_start();
    let mut l = waiting(&start);
    l.set_owner(0, Some(2));
    home(&mut l);
    // The arrow over it (a town of the viewer's alone has the town's), its click asked, then
    // selected: the view on it, the turn's panel kept.
    l.run(3, &[Action::Pointer(on(2, 2))]).unwrap();
    assert_eq!(l.cursor.frame, frame::ARROW);
    let status = l.kingdom.status.clone();
    let town = listed(DOOR, 10);
    l.add_ally((4, DOOR), Some(town.clone()));
    l.run(4, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Ally(town.row, DOOR));
    assert_eq!((l.view.x, l.view.y), (3 - 9, 2 - 8));
    assert_eq!(l.kingdom.status, status);
    // With it selected the town's cursor over the viewer's own is action 3.
    l.set_owner(0, Some(0));
    home(&mut l);
    l.run(5, &[Action::Pointer(on(1, 2)), Action::Pointer(on(2, 2))])
        .unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::TOWN, 3));
}

/// [`clicking`] with the find of a walk (record's walk 4) onto the fixture's town, which it `took`.
fn taking(took: Option<TownListed>) -> Loop {
    let mut start = clicking(Selected::Hero(0));
    start.kingdom.realm = Some(KingdomStatus {
        halls: [2, 0, 0, 0],
        allies: Vec::from([0, 2]),
        enemies: Vec::from([1]),
    });
    start.took = Arc::new(Took {
        towns: took.map(|town| (4, town)).into_iter().collect(),
        ..Took::default()
    });
    start.finds = vec![entry(4)];
    // The town listed first elsewhere: the one taken on the map stands at its entrance.
    let first = start.chosen.towns[0].as_mut().unwrap();
    first.at = Pos { x: 6, y: 6, z: 0 };
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.set_owner(0, Some(1));
    l
}

#[test]
fn an_undefended_town_walked_into_is_listed_before_its_screen_opens() {
    // `town_visit` 0x4AB1B3 to 0x4AB242: the owner changed, the minimap and both lists, then the
    // town screen.
    let town = listed(DOOR, 12);
    let mut l = taking(Some(town.clone()));
    assert!(l.tell_found(1, 0));
    assert_eq!(
        l.town_asked().map(|a| a.opened),
        Some(TownOpened::Entered(0))
    );
    assert_eq!(l.kingdom.towns.len(), 3);
    assert_eq!(l.kingdom.towns[2], town.row);
    assert_eq!(l.chosen.towns[2], Some(town.chosen.clone()));
    assert_eq!(l.drawn().kingdom.towns.len(), 3);
    assert!(l.owners.contains(&(0, Some(0))));
    assert_eq!(l.drawn().minimap.owners, l.owners);
    // The kingdom's window counts its City Hall.
    assert_eq!(l.realm.as_ref().map(|r| r.halls), Some([2, 0, 1, 0]));
    // The screen's facts by the towns' entrances: the engine's view has it first, the running list
    // last; its Fort's row and its window after.
    let mut after = town.clone();
    after.row.built = true;
    after.chosen.status.buildings = 1 << 13;
    let other = listed(Pos { x: 1, y: 7, z: 0 }, 10);
    let new = listed(Pos { x: 5, y: 5, z: 0 }, 11);
    l.towns_after(&[after.clone(), other.clone(), new.clone()]);
    assert_eq!(l.kingdom.towns[2], after.row);
    assert_eq!(l.kingdom.towns[1], other.row);
    assert_eq!(l.chosen.towns[2], Some(after.chosen));
    assert_eq!(
        (l.kingdom.towns[3], l.chosen.towns[3].clone()),
        (new.row, Some(new.chosen))
    );
    assert_eq!(l.realm.as_ref().map(|r| r.halls), Some([2, 1, 0, 1]));
    // An entry into a town of the viewer's own takes none.
    let mut l = taking(None);
    assert!(l.tell_found(1, 0));
    assert_eq!(l.kingdom.towns.len(), 2);
    assert!(l.town_asked().is_some());
    // A town whose choice is not known leaves the kingdom's window as it was.
    l.chosen.towns[0] = None;
    l.towns_after(&[]);
    assert_eq!(l.realm.as_ref().map(|r| r.halls), Some([2, 0, 0, 0]));
}

#[test]
fn a_town_taken_is_chosen_by_its_slot_the_same_day() {
    // The slot clicked: its choice, the view on it; again its town screen by its entrance.
    let town = listed(DOOR, 12);
    let mut l = taking(Some(town.clone()));
    l.walked_in(0);
    let at = item(&l, panels::id::TOWN_PICTURES + 2);
    l.run(1, &[Action::Click(at)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(2));
    assert_eq!((l.view.x, l.view.y), (3 - 9, 2 - 8));
    assert_eq!(l.kingdom.status, Some(Status::Town(town.chosen.status)));
    l.run(2, &[Action::Click(at)]).unwrap();
    let asked = l.town_asked().unwrap();
    assert_eq!(
        (asked.opened, asked.door),
        (TownOpened::Listed(2), Some(DOOR))
    );
}
