//! The input on another player's turn in a server's view (E24 M8 T5b2c1, design-m8 §8.22,
//! §8.24): the original's network game takes the map's own input on every turn its machine does
//! not play (a computer's too); the view's clicks select for the viewer alone, four buttons stay
//! disabled, the scrolls are the viewer's own turn's.

use super::*;

use h3_ui::message::Style;

use super::computers::computing;
use super::turns::laid;
use crate::hover::frame;
use crate::live::{ChosenTown, TownName, TownStatus};
use crate::notice::Notice;
use crate::reach::Hosted;

/// [`hovering_start`] live (Red's town body (2, 2), its entrance (3, 2); Red's heroes A (4, 3),
/// B (7, 3), the second able to move), its town's place known, with a server's host taking the
/// input on another's turn and, after the viewer's End Turn, a computer's turn under way with
/// nothing told of it yet (`ai-walk`'s, its walks and changes taken away).
pub(super) fn waiting_start() -> Start {
    let (ai, ..) = computing("ai-walk");
    let mut next = ai.turns[0].clone();
    next.walks.clear();
    next.heroes.clear();
    next.taken.clear();
    next.flags.clear();
    next.lost.clear();
    next.gone.clear();
    next.boats.clear();
    next.open = true;
    let mut start = hovering_start(true);
    let south = |x, y| Hero {
        at: Pos { x, y, z: 0 },
        facing: Direction::South,
    };
    start.heroes = vec![south(4, 3), south(7, 3)];
    start.index = Some(0);
    start.kingdom.heroes[1].movable = true;
    start.chosen.towns = vec![Some(ChosenTown {
        at: Pos { x: 3, y: 2, z: 0 },
        status: TownStatus {
            name: TownName::Record(0),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    })];
    start.turns = vec![next];
    start.host = Some(Hosted {
        others: true,
        dialogs: true,
        ..Hosted::default()
    });
    start
}

/// `start`'s loop after the viewer's End Turn (1 and 2): the computer's turn waits.
pub(super) fn waiting(start: &Start) -> Loop {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(2, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    assert!(l.ai.is_some() && l.drawn.waiting && l.drawn.computer);
    l
}

/// The view's corner at (0, 0) again, where [`on`] points at the map's tiles (a selection on
/// another's turn centres the view).
pub(super) fn home(l: &mut Loop) {
    l.view = ViewAt { x: 0, y: 0, z: 0 };
}

/// A point inside the panels' item `id`.
pub(super) fn item(l: &Loop, id: u16) -> [i32; 2] {
    let [left, top, ..] = l.rules.panels.area(id).unwrap();
    [left + 4, top + 4]
}

#[test]
fn another_s_turn_in_a_server_s_view_takes_the_mouse_over_the_map() {
    let start = waiting_start();
    let mut l = waiting(&start);
    // The adventure cursor stays (no busy one), no shield; nothing of the viewer's selected.
    assert_eq!(l.cursor.kind, CURSOR_TYPE);
    assert_eq!(l.kingdom.selected, Selected::None);
    assert!(l.state(2).drawn.waiting);
    // Over the viewer's town the town's cursor (no town selected: action 5) and its hint; over
    // the monster, a hero, the arrow alone.
    l.run(3, &[Action::Pointer(on(2, 2))]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::TOWN, 5));
    assert!(matches!(l.drawn.hint, Hint::Town { .. }));
    l.run(4, &[Action::Pointer(on(5, 4))]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::ARROW, -1));
    l.run(5, &[Action::Pointer(on(4, 3))]).unwrap();
    assert_eq!(l.cursor.frame, frame::ARROW);
    // Off the map: the arrow, the hint as it was.
    let hint = l.drawn.hint.clone();
    l.run(6, &[Action::Pointer(on(9, 3))]).unwrap();
    assert_eq!((l.cursor.frame, &l.drawn.hint), (frame::ARROW, &hint));
    // A hero of the viewer's selected (A, on the view): its level the only one looked at, the
    // town's cursor action 5 still (no town selected).
    l.run(7, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!((l.view.x, l.view.y), (4 - 9, 3 - 8));
    home(&mut l);
    l.run(8, &[Action::Pointer(on(2, 2))]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::TOWN, 5));
    l.view.z = 1;
    l.run(9, &[Action::Pointer(on(2, 3))]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::ARROW, -1));
    // Without the host's flag the input waits as through a computer's turn, the busy cursor.
    let mut alone = waiting_start();
    alone.host = Some(Hosted::default());
    let mut l = Loop::start(rules(Bugs::Fixed), &alone).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(2, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    assert!(l.ai.is_some() && !l.drawn.waiting);
    assert_eq!(l.cursor.kind, DEFAULT_CURSOR);
    l.run(3, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
}

#[test]
fn another_s_turn_s_clicks_select_for_the_viewer_alone() {
    let start = waiting_start();
    let mut l = waiting(&start);
    let walker = l.index;
    // A tile not explored, then one with nothing of the viewer's: nothing.
    l.view.x = 4;
    l.run(3, &[Action::Click(on(6, 6))]).unwrap();
    l.view.x = 0;
    l.run(4, &[Action::Click(on(5, 4))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
    // The town clicked on the map: selected for the viewer, the view on its place; again its
    // screen (none hosted here: nothing).
    l.run(5, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!((l.view.x, l.view.y), (3 - 9, 2 - 8));
    home(&mut l);
    l.run(6, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // Over the town now its cursor's action 3 (a town selected).
    l.run(6, &[Action::Pointer(on(2, 2))]).unwrap();
    assert_eq!((l.cursor.frame, l.action), (frame::TOWN, 3));
    // A hero of the viewer's clicked: selected, not lifted, the walker the current player's.
    l.run(7, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!(l.index, walker);
    home(&mut l);
    // With a hero selected on the level: its own tile its screen (none hosted here: nothing),
    // any other nothing (no path on another's turn).
    l.run(8, &[Action::Click(on(4, 3))]).unwrap();
    l.run(9, &[Action::Click(on(7, 3))]).unwrap();
    l.run(10, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert!(l.path.is_empty() && l.reach_asked().is_none());
    // The lists' slots: the other hero, then the town; each again its screen (none hosted here:
    // nothing).
    let [hero, town] = [
        item(&l, panels::id::PORTRAITS),
        item(&l, panels::id::TOWN_PICTURES),
    ];
    let second = [hero[0], hero[1] + 32];
    l.run(11, &[Action::Press(second), Action::Release(second)])
        .unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    l.run(12, &[Action::Click(second)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    l.run(13, &[Action::Click(town)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    l.run(14, &[Action::Click(town)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // A slot past the list nothing.
    let third = [hero[0], hero[1] + 64];
    l.run(15, &[Action::Click(third)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // Next Hero: the viewer's own next hero (MCL-Q101 (b)), the one able to move.
    l.run(16, &[Action::Key(Hotkey::NextHero)]).unwrap();
    l.run(17, &[Action::KeyUp(Hotkey::NextHero)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    assert_eq!(l.index, walker);
    // Again from it: round to itself, the only one able to move.
    l.run(18, &[Action::Key(Hotkey::NextHero)]).unwrap();
    l.run(19, &[Action::KeyUp(Hotkey::NextHero)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(1));
    // None able to move (the button enabled all the same): nothing.
    let mut still = waiting_start();
    still.kingdom.heroes[1].movable = false;
    let mut l = waiting(&still);
    l.buttons.next_hero = true;
    l.run(3, &[Action::Key(Hotkey::NextHero)]).unwrap();
    l.run(4, &[Action::KeyUp(Hotkey::NextHero)]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::None);
    // On another level a hero of the viewer's is selected again.
    l.kingdom.selected = Selected::Hero(1);
    l.heroes[1].at.z = 1;
    l.run(6, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
}

#[test]
fn another_s_turn_asks_the_selected_hero_s_screen_by_its_tile_and_its_slot() {
    use crate::reach::{Closing, HeroAsked};
    // E24 M8 T5b2c3a (design-m8 §8.25): a host taking the hero screen asks it on another's turn
    // as on the viewer's own, told so; the walker and the waiting kept through its close.
    let mut start = waiting_start();
    start.host = Some(Hosted {
        others: true,
        dialogs: true,
        heroes: true,
        ..Hosted::default()
    });
    let mut l = waiting(&start);
    let walker = l.index;
    l.run(3, &[Action::Click(on(4, 3))]).unwrap();
    assert_eq!(l.hero_asked(), None);
    home(&mut l);
    l.run(4, &[Action::Click(on(4, 3))]).unwrap();
    let asked = |at| HeroAsked {
        at,
        place: 0,
        id: Some(16),
        waiting: true,
    };
    assert_eq!(l.hero_asked(), Some(asked(4)));
    assert!(l.boxed.is_none());
    let closing = |at| Closing {
        at,
        point: on(4, 3),
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_hero(4, Some(closing(6)));
    l.run(6, &[]).unwrap();
    assert_eq!(l.hero_asked(), None);
    assert_eq!(l.index, walker);
    assert!(l.drawn.waiting && l.ai.is_some());
    // The selected hero's slot again: its screen asked again.
    let hero = item(&l, panels::id::PORTRAITS);
    l.run(7, &[Action::Click(hero)]).unwrap();
    assert_eq!(l.hero_asked(), Some(asked(7)));
    l.close_hero(7, Some(closing(8)));
    // On the viewer's own turn the ask is not another's (`waiting` false: the notices' tests).
}

#[test]
fn another_s_turn_asks_the_selected_town_s_screen_by_its_tile_and_its_slot() {
    use crate::reach::{Closing, TownAsked, TownOpened};
    // E24 M8 T5b2c3b (design-m8 §8.25): a host taking the town screen asks it on another's turn
    // by the selected town's tile and its slot, told so; the walker and the waiting kept through
    // its close.
    let mut start = waiting_start();
    start.host = Some(Hosted {
        others: true,
        dialogs: true,
        towns: true,
        ..Hosted::default()
    });
    let mut l = waiting(&start);
    let walker = l.index;
    // The town clicked: selected first, then its screen.
    l.run(3, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.town_asked(), None);
    home(&mut l);
    l.run(4, &[Action::Click(on(2, 2))]).unwrap();
    let asked = l.town_asked().unwrap();
    assert!(matches!(asked.opened, TownOpened::Map(_)));
    assert!(asked.at == 4 && asked.waiting);
    assert!(l.boxed.is_none());
    let closing = |at| Closing {
        at,
        point: on(2, 2),
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_town(4, Some(closing(6)));
    l.run(6, &[]).unwrap();
    assert_eq!(l.town_asked(), None);
    assert_eq!(l.index, walker);
    assert!(l.drawn.waiting && l.ai.is_some());
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // The slot past the list nothing (the panel takes none); the selected town's slot its screen.
    let past = u16::try_from(l.kingdom.towns.len()).unwrap();
    assert!(past < 5);
    let beyond = item(&l, panels::id::TOWN_PICTURES + past);
    l.run(7, &[Action::Click(beyond)]).unwrap();
    assert_eq!(l.town_asked(), None);
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    l.run(8, &[Action::Click(item(&l, panels::id::TOWN_PICTURES))])
        .unwrap();
    let listed = TownAsked {
        at: 8,
        opened: TownOpened::Listed(0),
        door: Some(Pos { x: 3, y: 2, z: 0 }),
        waiting: true,
    };
    assert_eq!(l.town_asked(), Some(listed));
    // A town of the viewer's whose place is not known: nothing (neither chosen nor its screen).
    let mut unknown = start.clone();
    unknown.chosen.towns = vec![None];
    let mut l = waiting(&unknown);
    l.run(3, &[Action::Click(on(2, 2))]).unwrap();
    assert_eq!(l.town_asked(), None);
    assert_eq!(l.kingdom.selected, Selected::None);
}

#[test]
fn another_s_turn_keeps_four_buttons_disabled_and_scrolls_as_the_viewer_s_own() {
    let start = waiting_start();
    let mut l = waiting(&start);
    // End Turn's hotkey and its button: nothing pressed, the turn goes on.
    let end = item(&l, panels::id::END_TURN);
    l.run(3, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    assert!(l.drawn.pressed.is_empty());
    l.run(4, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    l.run(5, &[Action::Click(end)]).unwrap();
    assert!(l.ai.is_some() && l.held.is_none() && l.boxed.is_none());
    // Its hint none (not taken), as a disabled button's.
    l.run(6, &[Action::Pointer(end)]).unwrap();
    assert_eq!(l.last_item, None);
    // A direction key alone and Space: nothing; Ctrl and a direction key scroll the view.
    l.view = ViewAt { x: -5, y: -5, z: 0 };
    let view = l.view;
    l.run(
        7,
        &[Action::Step(Direction::East), Action::Visit, Action::Up],
    )
    .unwrap();
    assert_eq!(l.view, view);
    l.run(8, &[Action::Scroll(Direction::South)]).unwrap();
    assert!(l.view.y > view.y && l.view.x == view.x);
    // The edge scroll between the turn's steps, the mouse at the left edge.
    l.run(9, &[Action::Pointer([1, 300])]).unwrap();
    let x = l.view.x;
    for t in 10..=400 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.view.x < x);
    // The minimap held down and dragged: the view follows, no edge scroll meanwhile.
    let minimap = item(&l, panels::id::MINIMAP);
    l.run(401, &[Action::Press(minimap)]).unwrap();
    assert!(l.dragging.is_some());
    l.run(402, &[Action::Pointer([1, 300])]).unwrap();
    let held = l.view;
    for t in 403..=600 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.view, held);
    l.run(601, &[Action::Release(minimap)]).unwrap();
    assert!(l.dragging.is_none());
    // The kingdom overview's button: taken as on the viewer's own turn (its notice none here);
    // held down, it holds the edge scroll.
    l.run(602, &[Action::Pointer([300, 300])]).unwrap();
    let down = item(&l, panels::id::KINGDOM);
    l.run(603, &[Action::Press(down)]).unwrap();
    assert!(l.held.is_some());
    l.run(604, &[Action::Pointer([1, 300])]).unwrap();
    let at = l.view;
    for t in 605..=800 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.view, at);
    l.run(801, &[Action::Release(down)]).unwrap();
    assert!(l.held.is_none());
    // Its notice where the host gives it: the box holds the turn until its OK.
    let mut noticed = waiting_start();
    let kingdom = (Notice::Kingdom, laid(Notice::Kingdom.key(), Style::Ok));
    noticed.host.as_mut().unwrap().notices = vec![kingdom];
    let mut l = waiting(&noticed);
    l.run(3, &[Action::Click(item(&l, panels::id::KINGDOM))])
        .unwrap();
    assert!(l.boxed.is_some());
    l.run(4, &[]).unwrap();
    l.run(5, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert!(l.boxed.is_none() && l.ai.is_some());
    // The status bar's chat (T5b2c4's) and the frame between the panels: nothing.
    l.run(801, &[Action::Click([300, 565]), Action::Click([60, 580])])
        .unwrap();
    // The other actions with nothing to do on the map: nothing.
    l.run(
        802,
        &[
            Action::RightPress,
            Action::RightRelease,
            Action::BoxKey(Key::Ok),
            Action::BoxKeyUp(Key::Ok),
            Action::Offer(0),
            Action::Repeat(Direction::East),
        ],
    )
    .unwrap();
    assert!(l.ai.is_some() && l.boxed.is_none());
}

#[test]
fn a_message_the_host_kept_closes_the_viewer_s_box_on_another_s_turn() {
    // E24 M8 T5b2c3c (design-m8 §8.28; MCL-Q104 (b)): the kingdom overview's notice open on
    // another's turn holds it; the host's session kept a message at 6: the box closes there with
    // its cancel (an OK box's OK), the turn going on. One kept before the box opened closes
    // nothing.
    let mut noticed = waiting_start();
    let host = noticed.host.as_mut().unwrap();
    host.notices = vec![(Notice::Kingdom, laid(Notice::Kingdom.key(), Style::Ok))];
    host.kept = vec![2, 6];
    let mut l = waiting(&noticed);
    l.run(3, &[Action::Click(item(&l, panels::id::KINGDOM))])
        .unwrap();
    l.run(4, &[]).unwrap();
    l.run(5, &[]).unwrap();
    assert!(l.boxed.is_some() && l.drawn.message.is_some());
    l.run(6, &[]).unwrap();
    assert!(l.boxed.is_none() && l.drawn.message.is_none() && l.ai.is_some());
    // Through the replay, as play tells it once the box shows: run again from before it.
    let mut noticed = noticed.clone();
    noticed.host.as_mut().unwrap().kept.clear();
    let mut r = crate::replay::Replay::new(rules(Bugs::Fixed), &noticed, BTreeMap::new()).unwrap();
    r.give(1, Action::Key(Hotkey::EndTurn));
    r.give(2, Action::KeyUp(Hotkey::EndTurn));
    let l = waiting(&noticed);
    r.give(3, Action::Click(item(&l, panels::id::KINGDOM)));
    assert!(r.at(10).unwrap().drawn.message.is_some());
    r.keep(10);
    assert!(r.at(10).unwrap().drawn.message.is_none());
    // Told after the start, as play tells it: known from then on.
    let mut l = waiting(&waiting_start());
    l.keep(4);
    assert_eq!(l.host.as_ref().map(|h| h.kept.clone()), Some(vec![4]));
    // Without a host nothing is kept.
    let mut bare = waiting_start();
    bare.host = None;
    let mut l = Loop::start(rules(Bugs::Fixed), &bare).unwrap();
    l.keep(4);
    assert!(l.host.is_none());
}

#[test]
fn a_dialog_over_another_s_turn_holds_it_and_its_next_turn_ends_the_waiting() {
    let start = waiting_start();
    let mut l = waiting(&start);
    // The System Options button: its dialog asked of the host; meanwhile the turn holds.
    let system = item(&l, panels::id::SYSTEM);
    l.run(3, &[Action::Click(system)]).unwrap();
    assert_eq!(l.dialog_asked(), Some(3));
    l.run(4, &[]).unwrap();
    assert!(l.under_dialog(4));
    // The underground's button on a map of two levels: the view's level the other, the walker
    // not put back, the turn's panel kept.
    let mut two = waiting_start();
    two.levels = 2;
    let mut l = waiting(&two);
    let lifted = l.lifted;
    let status = l.kingdom.status.clone();
    l.run(3, &[Action::Click(item(&l, panels::id::UNDERGROUND))])
        .unwrap();
    assert_eq!((l.view.z, l.lifted), (1, lifted));
    assert_eq!(l.kingdom.status, status);
    // The minimap pressed: the walker not put back either.
    l.run(4, &[Action::Press(item(&l, panels::id::MINIMAP))])
        .unwrap();
    assert_eq!(l.lifted, lifted);
}

#[test]
fn another_s_walk_keeps_the_viewer_s_mouse_and_follows_between_its_scrolls() {
    // `ai-walk`'s computer turn as a server's view would graft it (E24 M8 T5b1), the input taken
    // (E24 M8 T5b2c1): the cursor stays shown through the steps the viewer sees, the view
    // scrolled away by the viewer comes back to the walker at its next step.
    let (mut open, ..) = computing("ai-walk");
    open.turns.truncate(1);
    open.turns[0].open = true;
    open.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    let (_, actions, _, _) = computing("ai-walk");
    let mut l = Loop::start(rules(Bugs::Original), &open).unwrap();
    let mut stepped = 0;
    let mut scrolled = None;
    for t in 1..=6000 {
        let mut given = actions.get(&t).cloned().unwrap_or_default();
        if l.ai_step.is_some() {
            stepped += 1;
            assert!(l.cursor.shown, "{t} ms");
            if scrolled.is_none() {
                given.push(Action::Scroll(Direction::North));
                scrolled = Some((t, l.view));
            }
        }
        l.run(t, &given).unwrap();
    }
    assert!(stepped > 0 && l.drawn.waiting && l.ai.is_some());
    let (_, before) = scrolled.unwrap();
    let walker = l.hero.unwrap().at;
    assert_eq!(
        (l.view.x, l.view.y),
        (i32::from(walker.x) - 9, i32::from(walker.y) - 8)
    );
    assert_ne!(l.view, before);
}

#[test]
fn a_box_before_the_viewer_s_start_after_another_s_turn_waits_for_its_button() {
    // E24 M8 T8b (the exit's run): `ai-walk` in a server's view that takes the input, Red's next
    // turn with a map's event's box before its start. The turn is Red's own from there: a message
    // kept (its turn that came) closes no such box, its OK does.
    let (mut start, actions, ms, _) = computing("ai-walk");
    start.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    let last = start.turns.len() - 1;
    start.turns[last].before = Some(Before {
        events: vec![(laid("Gold.", Style::Ok), [0; 7])],
        ..Before::default()
    });
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut waited = false;
    for t in 1..=ms {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        waited |= l.drawn.waiting;
    }
    let before = |l: &Loop| matches!(l.boxed.as_ref().map(|b| &b.told), Some(Told::Before(_)));
    assert!(waited && before(&l) && !l.drawn.waiting && l.drawn.computer);
    l.keep(ms + 1);
    l.run(ms + 1, &[]).unwrap();
    assert!(before(&l) && l.starting.is_some());
    l.run(ms + 2, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(ms + 3, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(l.boxed.is_none() && l.starting.is_none());
}

#[test]
fn another_s_turn_selects_a_hero_or_town_it_cannot_place_without_moving_the_view() {
    // A third hero of the viewer's with no map hero (in a garrison) and a second town with no
    // place known: selected from their slots, the view stays.
    let mut start = waiting_start();
    start.kingdom.heroes.push(start.kingdom.heroes[0]);
    start.kingdom.towns.push(start.kingdom.towns[0]);
    let mut l = waiting(&start);
    let view = l.view;
    let [hero, town] = [
        item(&l, panels::id::PORTRAITS),
        item(&l, panels::id::TOWN_PICTURES),
    ];
    l.run(3, &[Action::Click([hero[0], hero[1] + 64])]).unwrap();
    assert_eq!((l.kingdom.selected, l.view), (Selected::Hero(2), view));
    l.run(4, &[Action::Click([town[0], town[1] + 32])]).unwrap();
    assert_eq!((l.kingdom.selected, l.view), (Selected::Town(1), view));
}

#[test]
fn another_s_turn_in_a_recording_refuses_what_is_not_built() {
    // Not live (a recording's loop with the host's flag): a button whose command is not built is
    // refused as on the viewer's own turn, by its click and by its hotkey.
    let mut start = waiting_start();
    start.live = false;
    let mut l = waiting(&start);
    let kingdom = item(&l, panels::id::KINGDOM);
    let refused = Err(Unplayable::Command(panels::id::KINGDOM));
    assert_eq!(l.run(3, &[Action::Click(kingdom)]), refused);
    l.run(4, &[Action::Key(Hotkey::Kingdom)]).unwrap();
    assert_eq!(l.run(5, &[Action::KeyUp(Hotkey::Kingdom)]), refused);
}
