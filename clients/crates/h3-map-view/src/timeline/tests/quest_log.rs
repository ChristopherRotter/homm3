//! The Quest Log's button and key (E24 L9, `docs/epics/E24-design-last.md` §9.93): asked of play's host
//! while the viewer's log lists a quest, on another player's turn too; its close draws the map again.

use super::*;

use crate::engine::{OPENED, REVISIT, follow};
use crate::replay::Replay;

use super::director::record_start;
use super::played::closing;
use super::visits::run;
use super::waiting::{waiting, waiting_start};

/// Where the record's walk goes.
const EAST: Pos = Pos { x: 21, y: 17, z: 0 };

/// `start` with a quest in the viewer's log and a host that takes the quest log when `takes`.
fn listed(mut start: Start, takes: bool) -> Start {
    start.live = true;
    start.kingdom.quests = true;
    let host = start.host.get_or_insert_with(Hosted::default);
    host.quests = takes;
    start
}

/// Where the button is on the screen.
fn button(l: &Loop) -> [i32; 2] {
    let panels = &l.rules.panels;
    (0..800)
        .flat_map(|x| (0..600).map(move |y| [x, y]))
        .find(|&at| panels.at(at, |_| true) == Some(panels::id::QUESTS))
        .unwrap()
}

#[test]
fn the_button_asks_the_log_and_its_close_draws_the_map_again() {
    let start = listed(hovering_start(true), true);
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let at = button(&l);
    l.run(1, &[Action::Press(at)]).unwrap();
    assert_eq!(l.quests_asked(), None);
    l.run(2, &[Action::Release(at)]).unwrap();
    assert_eq!(l.quests_asked(), Some(2));
    assert!(!l.under_dialog(2) && l.under_dialog(3) && l.boxed.is_none());
    // The map stands still under it; asked again nothing new; another close leaves it asked.
    let before = l.drawn().clone();
    for t in 3..300 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.drawn(), &before);
    l.command(300, panels::id::QUESTS).unwrap();
    l.close_quests(1, None);
    assert_eq!(l.quests_asked(), Some(2));
    l.close_quests(2, Some(closing(301)));
    l.run(301, &[]).unwrap();
    assert_eq!(l.quests_asked(), None);
    assert_eq!([l.cursor.kind, l.cursor.frame], [CURSOR_TYPE, 0]);
    // One the host closed at that millisecond already is not asked again.
    let host = l.host.as_mut().map(Arc::make_mut);
    host.unwrap().closed.push(400);
    l.command(400, panels::id::QUESTS).unwrap();
    assert_eq!(l.quests_asked(), None);
}

#[test]
fn its_key_asks_it_with_a_quest_alone_and_without_its_host_its_notice() {
    let press = |start: &Start| {
        let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
        l.run(1, &[Action::Key(Hotkey::Quests)]).unwrap();
        l.run(2, &[Action::KeyUp(Hotkey::Quests)]).unwrap();
        l
    };
    assert_eq!(
        press(&listed(hovering_start(true), true)).quests_asked(),
        Some(2)
    );
    let mut none = listed(hovering_start(true), true);
    none.kingdom.quests = false;
    assert_eq!(press(&none).quests_asked(), None);
    let l = press(&listed(hovering_start(true), false));
    assert_eq!(l.quests_asked(), None);
}

#[test]
fn through_the_replay_it_is_not_asked_again_once_closed() {
    let start = listed(hovering_start(true), true);
    let asked = || {
        let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
        replay.give(1, Action::Key(Hotkey::Quests));
        replay.give(2, Action::KeyUp(Hotkey::Quests));
        assert!(replay.at(10).is_ok());
        assert_eq!(replay.quests_asked(), Some(2));
        replay
    };
    // A close whose window did not open: nothing asked any more, no close drawn.
    let mut replay = asked();
    replay.close_quests(2, None);
    assert_eq!(replay.quests_asked(), None);
    let mut replay = asked();
    replay.close_quests(2, Some(closing(20)));
    assert!(replay.at(30).is_ok());
    assert_eq!(replay.quests_asked(), None);
}

#[test]
fn on_another_player_s_turn_the_viewer_s_log_opens_too() {
    let start = listed(waiting_start(), true);
    let mut l = waiting(&start);
    l.run(3, &[Action::Key(Hotkey::Quests)]).unwrap();
    l.run(4, &[Action::KeyUp(Hotkey::Quests)]).unwrap();
    assert_eq!(l.quests_asked(), Some(4));
    l.close_quests(4, Some(closing(6)));
    l.run(6, &[]).unwrap();
    assert!(l.quests_asked().is_none() && l.drawn.waiting);
}

#[test]
fn space_s_visit_that_tells_nothing_lights_the_button_too() {
    // R-l9-6: Space's visit (0x408E65) is `visit_and_update`'s as a step's: its end by the engine's
    // log and treasury though it told no box.
    let mut start = hovering_start(true);
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.kingdom.quests = false;
    start.host = Some(Hosted {
        log_lit: vec![(1, true)],
        treasury: vec![(1, [7, 0, 0, 0, 0, 0, 0])],
        ..Hosted::default()
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    // On the shipwreck's entrance.
    l.hero = Some(Hero {
        at: Pos { x: 1, y: 0, z: 0 },
        facing: Direction::South,
    });
    let before = l.clone();
    l.run(1, &[Action::Visit]).unwrap();
    let asked = l.revisit_asked().unwrap();
    assert!(!l.drawn().kingdom.quests);
    let mut l = before;
    l.add_revisit(&asked, None);
    l.run(1, &[Action::Visit]).unwrap();
    let shown = &l.drawn().kingdom;
    assert_eq!((shown.quests, shown.resources[0]), (true, 7));
}

#[test]
fn a_visit_s_end_lights_the_button_by_the_engine_s_log() {
    // `visit_and_update` 0x4AAAA0's `quest_log_state` 0x4039B0: at the walk's end by what the
    // engine's log lists then, told before that or with the reply; a hut's only quest completed
    // puts it out again; told nothing, the start's state.
    let walk = [(1, Action::Walk(EAST))];
    let shown = |told: &[(u32, bool)]| {
        let mut start = record_start();
        start.host = Some(Hosted {
            log_lit: told.to_vec(),
            ..Hosted::default()
        });
        let l = run(&start, &walk, 1_000).unwrap();
        assert_eq!(l.kingdom.quests, l.drawn().kingdom.quests);
        l.drawn().kingdom.quests
    };
    assert!(shown(&[(0, false), (1, true)]));
    assert!(!shown(&[(0, true), (1, false)]));
    assert!(!shown(&[(0, false), (5_000, true)]));
    assert!(!shown(&[]));
    // A visit from beside that tells nothing (a Quest Guard's first: `Loop::pass_by`; R-l1-6).
    let mut start = record_start();
    let walks = start.moves.as_mut().unwrap();
    walks[0].stops = Some(walks[0].tiles.len() - 1);
    let bar = [4, 0, 0, 0, 0, 0, 0];
    start.host = Some(Hosted {
        log_lit: vec![(0, false), (1, true)],
        treasury: vec![(0, [0; 7]), (1, bar)],
        ..Hosted::default()
    });
    let l = run(&start, &walk, 1_000).unwrap();
    assert_ne!(l.hero.map(|h| h.at), Some(EAST));
    assert!(l.drawn().kingdom.quests);
    assert_eq!(l.drawn().kingdom.resources, bar);
    // Told as the loop ran on, from its question's millisecond.
    let start = record_start();
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(walk[0].0, walk[0].1);
    assert!(!r.at(1_000).unwrap().drawn.kingdom.quests);
    r.log_lit(1, true);
    assert!(r.at(1_000).unwrap().drawn.kingdom.quests);
}

#[test]
fn without_a_host_the_button_is_as_the_visits_left_it() {
    // R-l9-2: a record's by the log its session told with each visit's walk, the last told up to the
    // visit's; a recording's by the button's own millisecond.
    let walk = [(1, Action::Walk(EAST))];
    let shown = |took: Took, visits: bool| {
        let mut start = record_start();
        start.took = Arc::new(took);
        if visits {
            let mut found = Found::bare(EAST);
            found.walk = Some(0);
            start.finds = vec![found];
        }
        run(&start, &walk, 1_000).unwrap().drawn().kingdom.quests
    };
    let logs = |logs: &[(usize, bool)]| Took {
        logs: logs.to_vec(),
        ..Took::default()
    };
    assert!(shown(logs(&[(0, true), (1, false)]), true));
    assert!(!shown(logs(&[(0, true), (0, false)]), true));
    assert!(!shown(logs(&[(1, true)]), true));
    // A decision's open as the record starts comes before every walk's, Space's visits after them.
    assert!(shown(logs(&[(OPENED, true), (1, false)]), true));
    assert!(!shown(logs(&[(REVISIT, true)]), true));
    // The visit that goes on after a guard's has its own, told once it is (E24 L4).
    assert!(!shown(logs(&[(0, false), (follow(0), true)]), true));
    assert!(!shown(
        logs(&[(OPENED, false), (follow(OPENED), true)]),
        true
    ));
    // A walk that visits nothing changes nothing.
    assert!(!shown(logs(&[(0, true)]), false));
    let lit = |at| Took {
        lit: vec![(at, true)],
        ..Took::default()
    };
    assert!(shown(lit(1), false));
    assert!(!shown(lit(5_000), false));
}
