//! The screens' notice in play (E24 M5 T4c, design §5.28, `MCL-STUB-7`): a screen of M6 or M7
//! without a decision (the hero screen, the town screen, the spell book, the kingdom overview,
//! the quest log, the adventure options) shows its notice where the host's facts give it, its OK
//! closing it; a recording refuses the click as before, a live view without a host does nothing.

use super::*;

use h3_ui::message::Style;

use super::turns::laid;
use crate::notice::Notice;
use crate::reach::Hosted;

/// The host's facts with each screen's notice, its text its key.
fn notices() -> Hosted {
    Hosted {
        notices: Notice::SCREENS
            .map(|n| (n, laid(n.key(), Style::Ok)))
            .to_vec(),
        ..Hosted::default()
    }
}

/// The box the loop shows at `t`, and the box of `notice`.
fn shows(l: &Loop, t: u32, notice: Notice) -> bool {
    l.state(t).drawn.message == Some(laid(notice.key(), Style::Ok))
}

/// Enter on the open box at `t`.
fn enter(l: &mut Loop, t: u32) {
    l.run(t, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
}

#[test]
fn the_panels_screens_in_play_show_their_notices() {
    let (start, _, _, _) = choosing("choose-lists");
    let r = rules(Bugs::Original);
    let mut play = start.clone();
    play.live = true;
    play.host = Some(notices());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    // The selected hero's slot: the hero screen's notice, closed by its OK.
    l.run(1, &[Action::Press([641, 228])]).unwrap();
    assert!(shows(&l, 1, Notice::Hero));
    enter(&mut l, 2);
    assert!(l.boxed.is_none() && l.state(2).drawn.message.is_none());
    // A town chosen, then its slot again: the town screen's.
    l.run(3, &[Action::Press([771, 228])]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert!(l.boxed.is_none());
    l.run(4, &[Action::Press([771, 228])]).unwrap();
    assert!(shows(&l, 4, Notice::Town));
    enter(&mut l, 5);
    // The buttons without a screen: the kingdom overview, the quest log, the adventure options,
    // cast a spell's book.
    let mut t = 6;
    for (id, notice) in [
        (panels::id::KINGDOM, Notice::Kingdom),
        (panels::id::QUESTS, Notice::Quests),
        (panels::id::ADVENTURE, Notice::Adventure),
        (panels::id::CAST, Notice::Book),
    ] {
        l.command(t, id).unwrap();
        assert!(shows(&l, t, notice), "{notice:?}");
        enter(&mut l, t + 1);
        assert!(l.boxed.is_none(), "{notice:?}");
        t += 2;
    }
    // Without the notice in the host's facts: nothing, as live without one.
    let mut bare = play.clone();
    bare.host = Some(Hosted::default());
    let mut l = Loop::start(r.clone(), &bare).unwrap();
    l.run(1, &[Action::Press([641, 228])]).unwrap();
    l.command(2, panels::id::KINGDOM).unwrap();
    assert!(l.boxed.is_none());
    // A recording's: refused, as before.
    let mut l = Loop::start(r, &start).unwrap();
    assert_eq!(
        l.command(1, panels::id::QUESTS),
        Err(Unplayable::Command(panels::id::QUESTS))
    );
    assert_eq!(
        l.command(1, panels::id::ADVENTURE),
        Err(Unplayable::Command(panels::id::ADVENTURE))
    );
}

#[test]
fn the_selected_hero_or_a_town_of_the_viewers_clicked_on_the_map() {
    // `hovering`'s map: Red's hero A on (4, 3) selected, Red's town's body at (2, 2), Blue's
    // garrison's at (2, 4).
    let mut start = hovering_start(true);
    start.host = Some(notices());
    let r = rules(Bugs::Fixed);
    let mut l = Loop::start(r.clone(), &start).unwrap();
    l.run(1, &[Action::Click(on(4, 3))]).unwrap();
    assert!(shows(&l, 1, Notice::Hero));
    enter(&mut l, 2);
    // A hero selected: the town's body its selection (none whose choice is known here), not
    // its screen.
    l.run(3, &[Action::Click(on(2, 2))]).unwrap();
    assert!(l.boxed.is_none());
    // The town selected (since E24 M7 T8b known by its choice's place): its click its screen's
    // notice; another's nothing.
    let mut town = start.clone();
    town.hero = None;
    town.kingdom.selected = Selected::Town(0);
    town.chosen.towns = hosted::town_start().chosen.towns;
    let mut l = Loop::start(r.clone(), &town).unwrap();
    l.run(1, &[Action::Click(on(2, 4))]).unwrap();
    assert!(l.boxed.is_none());
    l.run(2, &[Action::Click(on(2, 2))]).unwrap();
    assert!(shows(&l, 2, Notice::Town));
    // No mouse-over's facts: no town known.
    town.hover = None;
    let mut l = Loop::start(r.clone(), &town).unwrap();
    l.run(1, &[Action::Click(on(2, 2))]).unwrap();
    assert!(l.boxed.is_none());
    // Without the host's notices: the click as before (its reach asked of the host).
    let mut bare = start.clone();
    bare.host = Some(Hosted::default());
    bare.index = Some(0);
    let mut l = Loop::start(r, &bare).unwrap();
    l.run(1, &[Action::Click(on(4, 3))]).unwrap();
    assert!(l.boxed.is_none());
    assert!(l.reach_asked().is_some());
}

/// The host's facts with each screen's notice, the town screen hosted (E24 M7 T3a).
fn towns() -> Hosted {
    Hosted {
        towns: true,
        ..notices()
    }
}

#[test]
fn the_town_screen_hosted_asked_by_its_slot_and_closed_with_its_visitor_chosen() {
    use crate::reach::{Closing, TownAsked, TownOpened};
    use crate::replay::Replay;
    let (start, _, _, _) = choosing("choose-lists");
    let r = rules(Bugs::Original);
    let mut play = start.clone();
    play.live = true;
    play.host = Some(towns());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    // A town chosen, then its slot again: the town screen asked, no notice; asked again before
    // the close, the first stays.
    l.run(3, &[Action::Press([771, 228])]).unwrap();
    l.run(4, &[Action::Press([771, 228])]).unwrap();
    let asked = TownAsked {
        at: 4,
        opened: TownOpened::Listed(0),
        door: Some(Pos { x: 6, y: 6, z: 0 }),
        waiting: false,
    };
    assert_eq!(l.town_asked(), Some(asked));
    assert!(l.boxed.is_none());
    assert!(l.under_dialog(5));
    l.run(5, &[Action::Press([771, 228])]).unwrap();
    assert_eq!(l.town_asked(), Some(asked));
    // Another millisecond's close leaves it; its own clears it, listed.
    l.close_town(3, None);
    assert_eq!(l.town_asked(), Some(asked));
    let hero = l.heroes[0].at;
    let closing = Closing {
        at: 20,
        point: [700, 300],
        told: None,
        select: Some([i32::from(hero.x), i32::from(hero.y), i32::from(hero.z)]),
        after: None,
        music: None,
    };
    l.close_town(4, Some(closing.clone()));
    assert_eq!(l.town_asked(), None);
    assert!(l.host.as_ref().unwrap().closed.contains(&4));
    // Through the replay: the close's redraw chooses the hero standing on the tile given.
    play.host = Some(Hosted {
        closed: vec![4],
        closes: vec![(4, closing.clone())],
        ..towns()
    });
    let mut replay = Replay::new(r.clone(), &play, BTreeMap::new()).unwrap();
    replay.give(3, Action::Press([771, 228]));
    replay.give(4, Action::Press([771, 228]));
    replay.close_town(5, None);
    // Closed at 4 already: not asked again.
    assert!(replay.at(10).is_ok());
    assert_eq!(replay.town_asked(), None);
    replay.close_town(4, Some(closing));
    let shown = replay.at(30).unwrap();
    assert_eq!(shown.drawn.kingdom.selected, Selected::Hero(0));
    // A tile no hero stands on: the town stays selected; without a host's towns its notice.
    let mut l = Loop::start(r.clone(), &play).unwrap();
    l.run(3, &[Action::Press([771, 228])]).unwrap();
    l.run(6, &[Action::Press([771, 228])]).unwrap();
    l.close_town(
        6,
        Some(Closing {
            at: 8,
            point: [700, 300],
            told: None,
            select: Some([0, 0, 1]),
            after: None,
            music: None,
        }),
    );
    l.run(8, &[]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    play.host = Some(notices());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    l.run(3, &[Action::Press([771, 228])]).unwrap();
    l.run(4, &[Action::Press([771, 228])]).unwrap();
    assert_eq!(l.town_asked(), None);
    assert!(shows(&l, 4, Notice::Town));
    // A loop without a host: a close changes nothing.
    play.host = None;
    let mut l = Loop::start(r, &play).unwrap();
    l.close_town(4, None);
    assert!(l.host.is_none() && l.town_asked().is_none());
}

#[test]
fn the_kingdom_overview_hosted_asked_by_its_button_and_closed_for_a_town_s_screen() {
    use crate::reach::{Closing, OverviewTown, TownOpened};
    use crate::replay::Replay;
    use crate::timeline::KingdomAsked;
    // E24 L10 (design-last §9.105): the button asks the window of a host that takes it, no notice;
    // the first asked stays until its own close; closed for a town, that town's screen is asked at
    // the close, by its own entrance (R-l10-3): the map's list, behind the host's view after a town
    // lost on another's turn, holds another at that place.
    let (start, _, _, _) = choosing("choose-lists");
    let door = Pos { x: 9, y: 4, z: 0 };
    let town = OverviewTown {
        place: 0,
        door: Some(door),
    };
    let listed = start.chosen.towns[0].as_ref().map(|town| town.at);
    assert!(listed.is_some() && listed != Some(door));
    let r = rules(Bugs::Original);
    let mut play = start;
    play.live = true;
    let host = Hosted {
        kingdoms: true,
        ..towns()
    };
    play.host = Some(host.clone());
    let closing = Closing {
        at: 20,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    let mut l = Loop::start(r.clone(), &play).unwrap();
    assert_eq!(l.kingdom_asked(), None);
    l.command(4, panels::id::KINGDOM).unwrap();
    let asked = Some(KingdomAsked {
        at: 4,
        waiting: false,
    });
    assert_eq!(l.kingdom_asked(), asked);
    assert!(l.boxed.is_none() && l.under_dialog(5));
    l.command(5, panels::id::KINGDOM).unwrap();
    l.close_kingdom(3, None, None);
    assert_eq!(l.kingdom_asked(), asked);
    let mut for_town = l.clone();
    l.close_kingdom(4, Some(closing.clone()), None);
    assert_eq!(l.kingdom_asked(), None);
    l.run(20, &[]).unwrap();
    assert!(!l.under_dialog(21) && l.town_asked().is_none());
    for_town.close_kingdom(4, Some(closing.clone()), Some(town));
    assert_eq!(for_town.town_asked(), None);
    for_town.run(20, &[]).unwrap();
    let opened = for_town.town_asked().unwrap();
    assert_eq!((opened.at, opened.opened), (20, TownOpened::Listed(0)));
    assert_eq!(opened.door, Some(door));
    // A host without town screens: the town's notice in its place.
    let mut bare = play.clone();
    bare.host = Some(Hosted {
        towns: false,
        ..host.clone()
    });
    let mut l = Loop::start(r.clone(), &bare).unwrap();
    l.command(4, panels::id::KINGDOM).unwrap();
    l.close_kingdom(4, Some(closing.clone()), Some(town));
    l.run(20, &[]).unwrap();
    assert!(shows(&l, 20, Notice::Town));
    // Closed at its asking already (a run again from the start): not asked again.
    let mut again = play.clone();
    again.host = Some(Hosted {
        closed: vec![4],
        closes: vec![(4, closing.clone())],
        ..host.clone()
    });
    let mut l = Loop::start(r.clone(), &again).unwrap();
    l.command(4, panels::id::KINGDOM).unwrap();
    assert_eq!(l.kingdom_asked(), None);
    // Through the replay, its closes given at the start: asked once, the town's screen at the close.
    let button = [695, 212];
    let given = |replay: &mut Replay| {
        replay.give(3, Action::Press(button));
        replay.give(4, Action::Release(button));
        replay.at(10).unwrap();
    };
    let mut replay = Replay::new(r.clone(), &play, BTreeMap::new()).unwrap();
    given(&mut replay);
    let asked = replay.kingdom_asked().unwrap();
    replay.close_kingdom(asked.at, None, None);
    assert_eq!(replay.kingdom_asked(), None);
    let mut replay = Replay::new(r.clone(), &play, BTreeMap::new()).unwrap();
    given(&mut replay);
    replay.close_kingdom(asked.at, Some(closing.clone()), Some(town));
    replay.at(30).unwrap();
    assert_eq!(replay.town_asked().map(|a| a.at), Some(20));
    assert_eq!(replay.kingdom_asked(), None);
    // A loop without a host: a close changes nothing.
    play.host = None;
    let mut l = Loop::start(r, &play).unwrap();
    l.close_kingdom(4, Some(closing), Some(town));
    assert!(l.host.is_none() && l.kingdom_asked().is_none());
}

#[test]
fn a_town_of_the_viewers_clicked_on_the_map_asks_the_hosted_town_screen() {
    use crate::reach::TownOpened;
    let mut start = hovering_start(true);
    start.host = Some(towns());
    start.hero = None;
    start.kingdom.selected = Selected::Town(0);
    start.chosen.towns = hosted::town_start().chosen.towns;
    let r = rules(Bugs::Fixed);
    let mut l = Loop::start(r, &start).unwrap();
    l.run(1, &[Action::Click(on(2, 4))]).unwrap();
    assert_eq!(l.town_asked(), None);
    l.run(2, &[Action::Click(on(2, 2))]).unwrap();
    let asked = l.town_asked().unwrap();
    assert_eq!(asked.at, 2);
    assert!(matches!(asked.opened, TownOpened::Map(_)));
    assert!(l.boxed.is_none());
}

/// The host's facts with each screen's notice, the hero screen hosted (E24 M6 T3c1b).
fn heroes() -> Hosted {
    Hosted {
        heroes: true,
        ..notices()
    }
}

#[test]
fn the_hero_screen_hosted_asked_by_its_slot_and_closed() {
    use crate::reach::{Closing, HeroAsked};
    use crate::replay::Replay;
    let (start, _, _, _) = choosing("choose-lists");
    let r = rules(Bugs::Original);
    let mut play = start.clone();
    play.live = true;
    play.host = Some(heroes());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    // The selected hero's slot: the hero screen asked, no notice; asked again before the close,
    // the first stays.
    l.run(1, &[Action::Press([641, 228])]).unwrap();
    let asked = HeroAsked {
        at: 1,
        place: 0,
        id: None,
        waiting: false,
    };
    assert_eq!(l.hero_asked(), Some(asked));
    assert!(l.boxed.is_none());
    assert!(!l.under_dialog(1) && l.under_dialog(2));
    l.run(2, &[Action::Press([641, 228])]).unwrap();
    assert_eq!(l.hero_asked(), Some(asked));
    // Another millisecond's close leaves it; its own clears it, listed.
    l.close_hero(3, None);
    assert_eq!(l.hero_asked(), Some(asked));
    let closing = Closing {
        at: 20,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_hero(1, Some(closing.clone()));
    assert_eq!(l.hero_asked(), None);
    assert!(l.host.as_ref().unwrap().closed.contains(&1));
    // Through the replay: closed at 1 already, not asked again; the close's redraw keeps the hero.
    play.host = Some(Hosted {
        closed: vec![1],
        closes: vec![(1, closing.clone())],
        ..heroes()
    });
    let mut replay = Replay::new(r.clone(), &play, BTreeMap::new()).unwrap();
    replay.give(1, Action::Press([641, 228]));
    replay.close_hero(2, None);
    assert!(replay.at(10).is_ok());
    assert_eq!(replay.hero_asked(), None);
    replay.close_hero(1, Some(closing));
    let shown = replay.at(30).unwrap();
    assert_eq!(shown.drawn.kingdom.selected, Selected::Hero(0));
    // Without the host's heroes: its notice, as before.
    play.host = Some(notices());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    l.run(1, &[Action::Press([641, 228])]).unwrap();
    assert_eq!(l.hero_asked(), None);
    assert!(shows(&l, 1, Notice::Hero));
    // A loop without a host: a close changes nothing.
    play.host = None;
    let mut l = Loop::start(r, &play).unwrap();
    l.close_hero(1, None);
    assert!(l.host.is_none() && l.hero_asked().is_none());
}

#[test]
fn the_selected_hero_clicked_on_the_map_asks_the_hosted_hero_screen() {
    use crate::reach::HeroAsked;
    let mut start = hovering_start(true);
    start.host = Some(heroes());
    let r = rules(Bugs::Fixed);
    let mut l = Loop::start(r.clone(), &start).unwrap();
    l.run(1, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(
        l.hero_asked(),
        Some(HeroAsked {
            at: 1,
            place: 0,
            id: None,
            waiting: false,
        })
    );
    assert!(l.boxed.is_none());
    // No hero of the list selected (the loop's hero alone): its notice.
    start.kingdom.selected = Selected::None;
    let mut l = Loop::start(r, &start).unwrap();
    l.run(1, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.hero_asked(), None);
    assert!(shows(&l, 1, Notice::Hero));
}

/// The host's facts with each screen's notice, the spell book hosted (E24 M6 T5c2).
fn books() -> Hosted {
    Hosted {
        books: true,
        ..notices()
    }
}

#[test]
fn the_cast_button_asks_the_hosted_spell_book_and_its_close_ends_it() {
    use crate::reach::{BookAsked, Closing};
    use crate::replay::Replay;
    let (start, _, _, _) = choosing("choose-lists");
    let r = rules(Bugs::Original);
    let mut play = start.clone();
    play.live = true;
    play.host = Some(books());
    let mut l = Loop::start(r.clone(), &play).unwrap();
    // The cast button with the hero selected: the hero lifted and the book asked, no notice, the
    // loop's own book not open; asked again before the close, the first stays.
    l.command(1, panels::id::CAST).unwrap();
    let asked = BookAsked { at: 1, place: 0 };
    assert_eq!(l.book_asked(), Some(asked));
    assert!(l.boxed.is_none() && !l.book && l.drawn().lifted.is_some());
    assert!(!l.under_dialog(1) && l.under_dialog(2));
    l.command(2, panels::id::CAST).unwrap();
    assert_eq!(l.book_asked(), Some(asked));
    // Another millisecond's close leaves it; its own clears it, listed.
    l.close_book(3, None);
    assert_eq!(l.book_asked(), Some(asked));
    let closing = Closing {
        at: 20,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_book(1, Some(closing.clone()));
    assert_eq!(l.book_asked(), None);
    assert!(l.host.as_ref().unwrap().closed.contains(&1));
    // Through the replay: C's click closed at 1 already, not asked again; the close's redraw.
    play.host = Some(Hosted {
        closed: vec![1],
        closes: vec![(1, closing.clone())],
        ..books()
    });
    let mut replay = Replay::new(r.clone(), &play, BTreeMap::new()).unwrap();
    replay.give(1, Action::Key(Hotkey::Cast));
    replay.give(1, Action::KeyUp(Hotkey::Cast));
    replay.close_book(2, None);
    assert!(replay.at(10).is_ok());
    assert_eq!(replay.book_asked(), None);
    replay.close_book(1, Some(closing));
    let shown = replay.at(30).unwrap();
    assert!(shown.drawn.lifted.is_some() && shown.drawn.message.is_none());
    // No hero selected: nothing (the command's end), no notice.
    let mut none = play.clone();
    none.host = Some(books());
    none.kingdom.selected = Selected::None;
    let mut l = Loop::start(r.clone(), &none).unwrap();
    l.command(1, panels::id::CAST).unwrap();
    assert!(l.book_asked().is_none() && l.boxed.is_none() && !l.book);
    // A loop without a host: a close changes nothing.
    play.host = None;
    let mut l = Loop::start(r, &play).unwrap();
    l.close_book(1, None);
    assert!(l.host.is_none() && l.book_asked().is_none());
}
