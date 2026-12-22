//! A server's view as the viewer's turns pass (E24 M8 T9, design-m8 §8.51): a day's own town
//! choices (R4-3), a turn's time run out before the view began it (R5-3), with a hotkey held down
//! (R4-7) and with a find's box open (R5-2).

use super::*;

use h3_ui::message::Style;

use super::computers::computing;
use super::turns::laid;
use super::waiting::{waiting, waiting_start};
use crate::live::{ChosenTown, KingdomTown, TownName, TownStatus};

/// A town's choice at `(x, 2)`, its garrison `garrison`.
fn town(x: u8, garrison: bool) -> Option<ChosenTown> {
    Some(ChosenTown {
        at: Pos { x, y: 2, z: 0 },
        status: TownStatus {
            name: TownName::Record(0),
            buildings: 0,
            garrison,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    })
}

/// The viewer's next day as a server's record tells it, `selected`, its towns' choices `towns`.
fn day(selected: Selected, towns: Vec<Option<ChosenTown>>) -> NextTurn {
    let (ai, ..) = computing("ai-walk");
    let mut next = ai.turns[1].clone();
    assert!(!matches!(next.turn.status, Status::Turn(_)));
    next.turn.player = waiting_start().viewer();
    next.turn.kingdom.selected = selected;
    next.turn.kingdom.towns = vec![KingdomTown::default(); towns.len()];
    next.message = None;
    next.heroes.clear();
    next.towns = Some(towns);
    next
}

impl Start {
    /// The live part's viewer.
    fn viewer(&self) -> u8 {
        Loop::start(rules(Bugs::Fixed), self).unwrap().viewer
    }
}

/// `start` with a minute's turns the host's session ends (a server's), the first run out nowhere.
pub(super) fn timed(mut start: Start) -> Start {
    start.clock = Some(TurnClock {
        limit: 60_000,
        running: true,
        tick: 0,
        left: None,
        sample: None,
        expired: vec![(0, laid("Your time has expired.", Style::Ok))],
        hosted: true,
        expiries: Vec::new(),
        lefts: Vec::new(),
        ran: Vec::new(),
        holds: Vec::new(),
    });
    start
}

/// The turn under way closed with `next` after it, as the host grafts them on at `g`.
fn passed(l: &mut Loop, g: u32, next: NextTurn) {
    let mut closed = l.turns[0].clone();
    closed.open = false;
    l.grow_turns(g, &[closed, next]);
}

/// Whether the expiry's box shows.
fn expired(l: &Loop) -> bool {
    l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired)
}

#[test]
fn a_day_s_towns_are_its_own_after_one_was_lost() {
    // E24 M8 T9 (R4-3): the viewer's first of two towns lost on another's turn, the first selected
    // before: the next day's first town is the second, the view on it and its window its own; with
    // none lost the first's, its window the day's.
    let mut start = waiting_start();
    start.chosen.towns = vec![town(3, false), town(6, false)];
    start.kingdom.towns = vec![KingdomTown::default(); 2];
    start.kingdom.selected = Selected::Town(0);
    start.kingdom.selection = start.chosen.towns[0]
        .as_ref()
        .map(|c| Status::Town(c.status.clone()));
    for (towns, at) in [
        (vec![town(6, true)], 6),
        (vec![town(3, true), town(6, false)], 3),
    ] {
        let mut l = waiting(&start);
        passed(&mut l, 3, day(Selected::Town(0), towns.clone()));
        l.run(3, &[]).unwrap();
        assert!(l.ai.is_none() && !l.drawn.waiting);
        assert_eq!(
            (l.kingdom.selected, &l.chosen.towns),
            (Selected::Town(0), &towns)
        );
        let [mx, my] = l.rules.middle;
        assert_eq!([l.view.x + mx, l.view.y + my], [at, 2]);
        let Some(Status::Town(shown)) = &l.kingdom.selection else {
            panic!("{:?}", l.kingdom.selection);
        };
        assert!(shown.garrison);
    }
}

#[test]
fn a_day_whose_selection_the_view_does_not_know_starts_with_none() {
    // E24 M8 T9 (R4-3): a town taken with no choice of its own, the viewer's last hero beaten on
    // another's turn: the day starts with nothing selected, after the computer's turn or after End
    // Turn itself; in a recording the turn is refused as before.
    let start = waiting_start();
    let unknown = day(Selected::Town(0), vec![None]);
    let mut l = waiting(&start);
    passed(&mut l, 3, unknown.clone());
    l.run(3, &[]).unwrap();
    assert!(l.ai.is_none() && !l.drawn.waiting && l.next_turn == 2);
    assert_eq!((l.kingdom.selected, l.hero), (Selected::None, None));
    let mut alone = start.clone();
    alone.turns = vec![unknown];
    let mut l = Loop::start(rules(Bugs::Fixed), &alone).unwrap();
    l.turn_proceed(1).unwrap();
    assert_eq!((l.kingdom.selected, l.next_turn), (Selected::None, 1));
    let mut l = Loop::start(rules(Bugs::Fixed), &alone).unwrap();
    l.live = false;
    assert_eq!(
        l.turn_proceed(1),
        Err(Unplayable::Command(panels::id::END_TURN))
    );
}

#[test]
fn a_turn_run_out_before_the_view_began_it_opens_the_expiry_s_box_at_its_start() {
    // E24 M8 T9 (R5-3): the server ended the viewer's turn while the view still played the turn
    // before it: an expiry told then is none of the turn's; told at its start it opens the box
    // there, its close the turn's end.
    let mut l = waiting(&timed(waiting_start()));
    l.run(3, &[]).unwrap();
    l.expire(3);
    passed(&mut l, 4, day(Selected::None, Vec::new()));
    let mut early = l.clone();
    early.run(4, &[]).unwrap();
    early.run(5, &[]).unwrap();
    assert!(early.timer_at() == Some(4) && early.boxed.is_none());
    l.expire(4);
    l.run(4, &[]).unwrap();
    l.run(5, &[]).unwrap();
    assert!(expired(&l));
    // Left alone the box closes by itself after its 15 s: End Turn asked there, the timer started
    // anew in the same millisecond (the window tells the two apart by the first: E24 M6 T8).
    let mut alone = l.clone();
    alone.run(15_005, &[]).unwrap();
    assert!(alone.boxed.is_none(), "{:?}", alone.boxed);
    let asked = alone.turns_asked();
    assert!(asked.is_some_and(|t| t > 15_000) && alone.timer_at() == asked);
    l.run(6, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(7, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(l.boxed.is_none() && l.turns_asked() == Some(7));
}

#[test]
fn the_time_left_is_the_running_timer_s() {
    // E24 M8 T9 (R6-4): what a hot seat's timer, held through a hidden battle, runs again with:
    // the minute less what ran, none past it; none without a timer.
    let start = timed(waiting_start());
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.at(100).unwrap();
    assert_eq!(replay.timer_rest(20_000), Some(40_000));
    assert_eq!(replay.timer_rest(60_001), Some(0));
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.timer_stop();
    assert_eq!(l.timer_rest(1), None);
}

#[test]
fn a_hotkey_held_as_the_time_runs_out_presses_nothing_on_the_next_turn() {
    // E24 M8 T9 (R4-7): End Turn's key down as the viewer's time runs out, its release the
    // expiry's box's; the key's next press and release on another's turn: no End Turn asked, the
    // button up. Whatever presses it there, nothing.
    let mut l = Loop::start(rules(Bugs::Fixed), &timed(waiting_start())).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    assert_eq!(l.drawn.pressed, [panels::id::END_TURN]);
    l.expire(2);
    l.run(2, &[]).unwrap();
    assert!(expired(&l));
    l.run(3, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    l.run(4, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(5, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(l.ai.is_some() && l.drawn.waiting && l.drawn.pressed.is_empty());
    l.run(6, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(7, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    l.command(8, panels::id::END_TURN).unwrap();
    assert!(l.ai.is_some() && l.boxed.is_none() && l.turns_asked().is_none());
}
