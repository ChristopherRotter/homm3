//! The boxes the host tells over the map (E24 M8 T8b, design-m8 §8.50 steps b3 and b4): opened once
//! nothing holds the loop and what was told before was shown, closed by their OK or their own time
//! and never by a message kept; the last town's warning before the turn's change; the days left at
//! its start; the map idle once all was shown.

use super::*;

use h3_ui::message::Style;

use super::computers::computing;
use super::turns::{WEEK, ended, laid, turn_on, turning};
use super::waiting::{waiting, waiting_start};
use crate::reach::Hosted;
use crate::replay::Replay;
use crate::timeline::notices::told;

/// The box "`text`." told at `at` after `after` parts of the turns, closing by itself after `ms`.
fn said(text: &str, (at, after): (u32, usize), ms: Option<u32>) -> HostBox {
    HostBox {
        at,
        after,
        dialog: laid(text, Style::Ok),
        ms,
        adds: [0; 7],
        own: false,
    }
}

/// The text of the box shown.
fn shown(l: &Loop) -> Option<String> {
    let message = l.drawn().message.as_ref()?;
    message.shown.texts.values().next().cloned()
}

/// `l` run through the milliseconds after `from` up to `to`, nothing given.
fn run(l: &mut Loop, from: u32, to: u32) {
    for t in from + 1..=to {
        l.run(t, &[]).unwrap();
    }
}

const ENTER: [Action; 2] = [Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)];

#[test]
fn a_box_of_the_host_s_waits_its_turn_and_closes_by_its_ok_or_its_time() {
    // The viewer's own turn, a server's view without a clock.
    let mut l = ended(false, Vec::new(), true);
    assert!(l.settled(0) && !l.box_told());
    l.say_box(said("One", (5, 0), None));
    l.say_box(said("Two", (6, 0), Some(100)));
    assert!(!l.settled(1));
    run(&mut l, 0, 4);
    assert_eq!(shown(&l), None);
    run(&mut l, 4, 60);
    assert_eq!(shown(&l).as_deref(), Some("One"));
    assert!(l.box_told());
    l.run(61, &ENTER).unwrap();
    // Its close told, the next opened after it, for its hundred milliseconds.
    assert_eq!(l.boxes_closed(), [(0, 61, boxes::OK)]);
    run(&mut l, 61, 62);
    assert_eq!(shown(&l).as_deref(), Some("Two"));
    run(&mut l, 62, 161);
    assert!(l.box_told() && !l.settled(161));
    run(&mut l, 161, 162);
    assert_eq!(shown(&l), None);
    assert_eq!(l.boxes_closed()[1..], [(1, 162, boxes::OK)]);
    assert!(l.settled(162));
}

#[test]
fn a_box_of_the_host_s_outlasts_its_time_under_a_held_text() {
    // R-l12-4 (`popup_run_held` 0x602A40): its picture's text held as its hundred milliseconds end:
    // it closes once the right button lets the text go.
    let mut l = ended(false, Vec::new(), true);
    l.say_box(said("Gold", (5, 0), Some(100)));
    run(&mut l, 0, 60);
    l.describing = Some((60, [0, 0]));
    l.cursor.shown = false;
    run(&mut l, 60, 300);
    assert_eq!(shown(&l).as_deref(), Some("Gold"));
    l.run(301, &[Action::RightRelease]).unwrap();
    run(&mut l, 301, 302);
    assert_eq!(shown(&l), None);
    assert!(l.describing.is_none() && l.cursor.shown);
    assert_eq!(l.boxes_closed().len(), 1);
}

#[test]
fn a_box_of_the_host_s_stays_through_a_message_kept_on_another_s_turn() {
    let start = waiting_start();
    let mut l = waiting(&start);
    let after = l.told_turns();
    assert_eq!(after, told(&start.turns));
    assert!(l.settled(2));
    l.say_box(said("Out", (3, after), None));
    run(&mut l, 2, 3);
    assert_eq!(shown(&l).as_deref(), Some("Out"));
    // (`Loop::keep` closes the viewer's own boxes alone.)
    l.keep(5);
    run(&mut l, 3, 20);
    assert_eq!(shown(&l).as_deref(), Some("Out"));
    l.run(21, &ENTER).unwrap();
    assert_eq!(shown(&l), None);
    assert!(l.settled(21));
    // The viewer's own question (R-join-6, MCL-Q104 (b)) goes with its Cancel, as his boxes.
    l.say_box(HostBox {
        dialog: laid("Quit?", Style::OkCancel),
        own: true,
        ..said("", (22, after), None)
    });
    run(&mut l, 21, 22);
    assert_eq!(shown(&l).as_deref(), Some("Quit?"));
    assert!(!l.box_told());
    l.keep(25);
    run(&mut l, 22, 24);
    assert_eq!(shown(&l).as_deref(), Some("Quit?"));
    run(&mut l, 24, 25);
    assert_eq!((shown(&l), l.boxes_closed().len()), (None, 2));
    assert_eq!(l.boxes_closed()[1], (1, 25, boxes::NO));
    // Under a dialog of the host's nothing is told over the map.
    l.say_box(said("Late", (26, after), None));
    l.dialog_asked = Some(26);
    assert!(!l.settled(26));
    run(&mut l, 25, 40);
    assert_eq!(shown(&l), None);
}

#[test]
fn a_box_told_after_a_walk_waits_until_the_walk_was_shown() {
    // `ai-walk`'s computer's turn as a server's view grafts it: its walk told, on the map at once
    // (E24 M8 T11), then a defeat it ended in. In a single machine's view (the walk drawn, no input on
    // the turn) the box holds the turn too.
    for others in [true, false] {
        let (mut open, actions, ..) = computing("ai-walk");
        open.turns.truncate(1);
        open.turns[0].open = true;
        open.host = Some(Hosted {
            others,
            ..Hosted::default()
        });
        let mut l = Loop::start(rules(Bugs::Original), &open).unwrap();
        let after = l.told_turns();
        assert_eq!(after, 1 + open.turns[0].walks.len());
        // What a gift's box tells (E24 M6 T9): the bar takes it at the box's close where the viewer
        // waits; a single machine's next turn began with it.
        let adds = [1, 2, 3, 4, 5, 6, 700];
        l.say_box(HostBox {
            adds,
            ..said("Beaten", (1, after), Some(50))
        });
        let before = l.drawn().kingdom.resources;
        let (mut stepped, mut opened) = (0, None);
        for t in 1..=6_000 {
            l.run(t, &actions.get(&t).cloned().unwrap_or_default())
                .unwrap();
            if l.ai_step.is_some() {
                assert!(opened.is_none(), "{t} ms");
                stepped = t;
            }
            if l.box_told() && opened.is_none() {
                assert_eq!(l.drawn().kingdom.resources, before);
                opened = Some(t);
                assert!(!l.settled(t));
            }
        }
        assert!((stepped > 0) != others && opened.is_some_and(|t| t > stepped.max(159)));
        assert!(l.settled(6_000), "{others}");
        assert_eq!(l.boxes_closed().len(), 1);
        let taken = core::array::from_fn(|r| before[r] + if others { adds[r] } else { 0 });
        assert_eq!(l.drawn().kingdom.resources, taken);
    }
}

#[test]
fn the_viewer_s_own_question_holds_the_computers_turn_on_this_machine() {
    // R-last-1: Escape between two of a computer's walks, the second told under it. The original's
    // question is a `message_box`, a loop of its own (0x40943A): nothing moves under it, so no box of
    // the turns takes its place.
    let (mut start, actions, ..) = computing("ai-walk");
    start.turns.truncate(1);
    start.turns[0].open = true;
    let mut whole = start.turns.clone();
    let walk = whole[0].walks[0].clone();
    whole[0].walks.push(walk);
    start.host = Some(Hosted::default());
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let after = l.told_turns();
    l.say_box(HostBox {
        dialog: laid("Quit?", Style::OkCancel),
        own: true,
        ..said("", (1, after), None)
    });
    let mut opened = None;
    for t in 1..=6_000 {
        let given = actions.get(&t).cloned().unwrap_or_default();
        l.run(t, &given).unwrap();
        if shown(&l).as_deref() == Some("Quit?") {
            opened = Some(t);
            break;
        }
    }
    let opened = opened.unwrap();
    assert!(l.box_told() && l.ai.as_ref().is_some_and(|ai| ai.begun == 1));
    l.grow_turns(opened + 10, &whole);
    for t in opened + 1..=opened + 1_000 {
        l.run(t, &[]).unwrap();
        assert!(l.ai_step.is_none(), "{t} ms");
    }
    assert_eq!(shown(&l).as_deref(), Some("Quit?"));
    // Closed, the turn goes on.
    l.run(opened + 1_001, &ENTER).unwrap();
    assert_eq!((shown(&l), l.boxes_closed().len()), (None, 1));
    let steps = (opened + 1_002..=opened + 2_000).any(|t| {
        l.run(t, &[]).unwrap();
        l.ai_step.is_some()
    });
    assert!(steps);
}

#[test]
fn the_last_town_s_warning_opens_before_the_turn_s_change() {
    // The End Turn asks the host; its warning given with the next day, the day starts at the box's
    // close; given with none (a hot seat's next human's turn), the change is asked again there.
    for again in [true, false] {
        let mut l = ended(false, Vec::new(), true);
        l.host = Some(Arc::default());
        let end = [Action::Key(Hotkey::EndTurn), Action::KeyUp(Hotkey::EndTurn)];
        l.run(1, &end).unwrap();
        assert_eq!(l.turns_asked(), Some(1));
        assert!(!l.settled(1));
        let mut l = ended(false, Vec::new(), true);
        l.warn_turns(1, laid("No town", Style::Ok));
        assert_eq!(l.turns_asked(), None);
        if again {
            l.add_turns(&[turn_on(WEEK, Selected::Hero(0))]);
        }
        l.run(1, &end).unwrap();
        assert_eq!(
            (shown(&l).as_deref(), l.turns_asked()),
            (Some("No town"), None)
        );
        let day = l.kingdom.date;
        run(&mut l, 1, 30);
        assert_eq!(l.kingdom.date, day);
        l.run(31, &ENTER).unwrap();
        if again {
            assert_eq!((l.kingdom.date, l.turns_asked()), (WEEK, None));
            assert_eq!(shown(&l).as_deref(), Some("Week of the Rat."));
        } else {
            assert_eq!((l.kingdom.date, l.turns_asked()), (day, Some(31)));
            assert_eq!(shown(&l), None);
        }
    }
}

#[test]
fn the_days_left_are_told_at_the_turn_s_start_before_the_week_s_message() {
    let mut next = turn_on(WEEK, Selected::Hero(0));
    next.days = Some((6, laid("6 days left", Style::Ok)));
    let mut l = ended(false, vec![next], false);
    let end = [Action::Key(Hotkey::EndTurn), Action::KeyUp(Hotkey::EndTurn)];
    l.run(1, &end).unwrap();
    assert_eq!(shown(&l).as_deref(), Some("6 days left"));
    l.run(2, &ENTER).unwrap();
    assert_eq!(shown(&l).as_deref(), Some("Week of the Rat."));
}

#[test]
fn the_replay_tells_the_host_s_boxes_and_a_start_that_holds_them_plays_them_alike() {
    let (mut start, ..) = turning("turn-question");
    start.move_reminder = false;
    (start.turns, start.live) = (Vec::new(), true);
    let rules = || rules(Bugs::Original);
    let mut replay = Replay::new(rules(), &start, BTreeMap::new()).unwrap();
    assert_eq!(replay.settled(40), Ok(true));
    // Told at a millisecond the loop ran past: it runs again from before it.
    let one = replay.say_box(20, laid("One", Style::Ok), (None, [0; 7]));
    let two = replay.say_box(20, laid("Two", Style::OkCancel), (Some(80), [0; 7]));
    assert_eq!((one.at, one.after, one.ms), (20, 0, None));
    assert_eq!(replay.settled(40), Ok(false));
    assert!(replay.box_told());
    assert_eq!(replay.box_closed(0, 40), None);
    for action in ENTER {
        replay.give(50, action);
    }
    replay.at(60).unwrap();
    assert_eq!(replay.box_closed(0, 60), Some((50, boxes::OK)));
    assert_eq!(replay.box_closed(0, 49), None);
    // The second closes by itself; the loop ran past its close, the clock not.
    replay.after(60, 5_000).unwrap();
    replay.at(4_000).unwrap();
    let (at, id) = replay.box_closed(1, 4_000).unwrap();
    assert!(at > 100 && id == boxes::OK, "{at}, {id}");
    assert_eq!(replay.box_closed(1, at - 1), None);
    assert_eq!(replay.settled(4_000), Ok(true));
    // The viewer's own (Escape's): no box of the host's.
    let own = replay
        .clone()
        .ask_box(4_000, laid("Quit?", Style::OkCancel));
    assert_eq!((own.at, own.ms, own.own), (4_000, None, true));
    assert!(!one.own && !two.own);
    let change = replay.at(4_000).unwrap();
    // The headless check's: the same start holding them, the same inputs.
    start.host = Some(Hosted {
        boxes: vec![one, two],
        ..Hosted::default()
    });
    let mut again = Replay::new(rules(), &start, replay.actions().clone()).unwrap();
    assert_eq!(again.at(4_000).unwrap(), change);
    // A warning's: the End Turn asked again at its close.
    let end = [Action::Key(Hotkey::EndTurn), Action::KeyUp(Hotkey::EndTurn)];
    for action in end {
        replay.give(4_010, action);
    }
    replay.at(4_020).unwrap();
    assert_eq!(replay.turns_asked(), Some(4_010));
    replay.warn_turns(4_010, &laid("No town", Style::Ok));
    replay.at(4_020).unwrap();
    assert_eq!(replay.turns_asked(), None);
    for action in ENTER {
        replay.give(4_030, action);
    }
    replay.at(4_040).unwrap();
    assert_eq!(replay.turns_asked(), Some(4_030));
}
