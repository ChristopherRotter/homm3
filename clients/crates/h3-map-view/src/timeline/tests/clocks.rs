//! A timed turn's clock (E24 M5 T5 part five, design §5.32): the recorded `seat-clock*` sequences
//! replayed (their timelines and their samples as recorded), then the clock's other ways: a box
//! open at the turn's end, one opened late, the host's expiry, the host's time left, a warning's
//! sound held by the last one's.

use super::seats::{CLOCKS, recorded_samples, samples, seated};
use super::turns::laid;
use super::*;

use h3_ui::message::Style;

use crate::clock::{Said, Warning};

#[test]
fn replays_the_recorded_clocks() {
    for (id, ..) in CLOCKS {
        let (start, actions, ms, timeline, sounds) = seated(id);
        let (states, cues) = play_heard(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
        assert_eq!(samples(&cues), recorded_samples(sounds), "{id}");
    }
}

/// `start`'s loop run to `until` with `actions`.
fn run_to(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The loop `l` run on from `from` to `until` with no input.
fn run_on(l: &mut Loop, from: u32, until: u32) {
    for t in from..=until {
        l.run(t, &[]).unwrap();
    }
}

/// End Turn's key down and up at `at` (its question asked: the hero can move).
fn end_turn(at: u32) -> BTreeMap<u32, Vec<Action>> {
    BTreeMap::from([
        (at, vec![Action::Key(Hotkey::EndTurn)]),
        (at + 60, vec![Action::KeyUp(Hotkey::EndTurn)]),
    ])
}

/// `seat-clock`'s start with Move Reminder's question asked.
fn reminded() -> Start {
    let (mut start, ..) = seated("seat-clock");
    start.move_reminder = true;
    start
}

#[test]
fn the_chat_holds_the_last_warnings_and_the_lines_drawn() {
    let (start, actions, ..) = seated("seat-clock");
    let l = run_to(&start, &actions, 58_320);
    assert_eq!(l.timer_at(), Some(0));
    let chat = l.chat();
    assert_eq!(chat.len(), 9);
    assert_eq!(chat[0].said, Said::Warning(Warning::Seconds(9)));
    assert_eq!(chat[8].drawn, Some(58_320));
    let s = l.state(58_320);
    assert_eq!(s.drawn.chat.len(), 9);
    assert_eq!(s.warning, None);
}

#[test]
fn a_box_open_at_the_turn_s_end_closes_by_its_style() {
    // End Turn's question at 40 060 (20 s left: no deadline) answered No at 60 001, then the
    // expiry's box in that millisecond; its own close 15 s on, Blue's cover.
    let start = reminded();
    let l = run_to(&start, &end_turn(40_000), 60_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Question));
    assert_eq!(l.boxed.as_ref().unwrap().deadline, None);
    let mut l = l;
    run_on(&mut l, 60_001, 60_001);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    assert_eq!(l.boxed.as_ref().unwrap().deadline, Some(75_001));
    run_on(&mut l, 60_002, 75_001);
    assert_eq!(l.state(75_001).shown, Some(1));
}

#[test]
fn a_box_opened_late_closes_itself_15_s_on() {
    // End Turn's question at 50 060 (9 940 ms left): its deadline 65 060, past the turn's end;
    // the expiry's box after it.
    let start = reminded();
    let mut l = run_to(&start, &end_turn(50_000), 65_059);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Question));
    assert_eq!(l.boxed.as_ref().unwrap().deadline, Some(65_060));
    run_on(&mut l, 65_060, 65_060);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
}

#[test]
fn the_host_ends_the_turn_and_closes_the_box_open() {
    let mut start = reminded();
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    let actions = end_turn(50_000);
    // The loop's own test off: no box past the limit, the question without a deadline.
    let l = run_to(&start, &actions, 61_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Question));
    assert_eq!(l.boxed.as_ref().unwrap().deadline, None);
    // The host's expiry at 61 000: the question gone, the expiry's box, its 15 s.
    let mut l = run_to(&start, &actions, 60_999);
    l.expire(61_000);
    l.expire(62_000);
    run_on(&mut l, 61_000, 61_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    run_on(&mut l, 61_001, 76_000);
    assert_eq!(l.state(76_000).shown, Some(1));
    // With no box open, at the host's expiry; or known from the start.
    let mut l = run_to(&start, &BTreeMap::new(), 40_000);
    l.expire(40_001);
    run_on(&mut l, 40_001, 40_001);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    if let Some(clock) = &mut start.clock {
        clock.expiries = vec![40_001];
    }
    let l = run_to(&start, &BTreeMap::new(), 40_001);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
}

#[test]
fn a_host_s_box_open_at_the_turn_s_end_is_told_closed() {
    // R-join-5: Escape's question open as the time runs out: gone with its Cancel, told its asker, who
    // waited for its close for ever; the expiry's box after it.
    let mut start = reminded();
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    let mut l = run_to(&start, &BTreeMap::new(), 40_000);
    l.say_box(HostBox {
        at: 40_001,
        after: 0,
        dialog: laid("Are you sure you want to quit?", Style::OkCancel),
        ms: None,
        adds: [0; 7],
        own: true,
    });
    run_on(&mut l, 40_001, 40_001);
    assert!((l.boxed.as_ref()).is_some_and(|b| b.told == Told::Host(0)));
    l.expire(41_000);
    run_on(&mut l, 40_002, 41_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    assert_eq!(l.boxes_closed(), [(0, 41_000, boxes::CANCEL)]);
}

#[test]
fn what_the_right_button_holds_outlasts_the_turn_s_end() {
    // R-l3-3 (`popup_run_held` 0x602A40): the host's expiry under a held popup, or a held text over
    // End Turn's question: the expiry's box after the button's release, the mouse shown.
    let mut start = reminded();
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    start.host = Some(Hosted {
        popups: true,
        ..start.host.take().unwrap_or_default()
    });
    let told = |l: &Loop| l.boxed.as_ref().map(|b| b.told.clone());
    let press = [Action::Pointer([700, 480]), Action::RightPress];
    let mut held = run_to(&start, &BTreeMap::new(), 40_000);
    held.run(40_001, &press).unwrap();
    assert_eq!(told(&held), Some(Told::Popup(40_001)));
    let mut over = run_to(&start, &end_turn(50_000), 60_000);
    over.describing = Some((60_000, [0, 0]));
    over.cursor.shown = false;
    for (mut l, from) in [(held, 40_002), (over, 60_001)] {
        let before = told(&l);
        l.expire(from);
        run_on(&mut l, from, from + 20_000);
        assert_eq!(told(&l), before);
        l.run(from + 20_001, &[Action::RightRelease]).unwrap();
        run_on(&mut l, from + 20_002, from + 20_002);
        assert_eq!(told(&l), Some(Told::Expired));
        assert!(l.cursor.shown && l.describing.is_none());
    }
}

#[test]
fn the_host_s_time_left_places_the_turn_s_start() {
    // 40 s left at 0: started 20 s before, the 30 s warning at the first poll past 10 000.
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.left = Some(40_000);
    }
    let l = run_to(&start, &BTreeMap::new(), 10_019);
    assert_eq!(l.state(10_019).warning, Some(19_981));
    // None left: the poll finds it past and gives no more.
    if let Some(clock) = &mut start.clock {
        clock.left = Some(0);
    }
    let l = run_to(&start, &BTreeMap::new(), 200);
    assert_eq!(l.turn_timer.unwrap().next, 0);
    assert!(l.chat().is_empty());
}

#[test]
fn a_warning_while_the_last_one_s_sound_plays_is_silent() {
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.sample = Some(2_000);
    }
    let (_, cues) = play_heard(rules(Bugs::Original), &start, &BTreeMap::new(), 53_000).unwrap();
    let at: Vec<u32> = cues
        .iter()
        .filter(|(_, c)| *c == Cue::effect("timeover.wav"))
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(at, [30_059, 50_039, 52_079]);
}

#[test]
fn a_message_a_walk_kept_finds_the_turn_s_end() {
    // `seat-clock-walk` with a move kept by the walk behind a hotkey's down (taken, not handled:
    // the last step ends it): taken at its end (60 500), it opens the expiry's box.
    let (start, mut actions, ..) = seated("seat-clock-walk");
    actions.insert(
        60_400,
        vec![Action::Key(Hotkey::NextHero), Action::Pointer([710, 310])],
    );
    let l = run_to(&start, &actions, 60_500);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
}

#[test]
fn the_chat_carried_over_keeps_its_lines_drawn() {
    // Play's next view (MCL-Q70): a line drawn before its 0 kept with its time, one not drawn
    // yet stamped at its first draw.
    let (mut start, ..) = seated("seat-clock");
    start.chat.lines = vec![
        ChatLine {
            said: Said::Warning(Warning::Minute),
            drawn: Some(-5_000),
        },
        ChatLine {
            said: Said::Warning(Warning::Seconds(9)),
            drawn: None,
        },
    ];
    let l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let drawn: Vec<Option<i64>> = l.chat().iter().map(|c| c.drawn).collect();
    assert_eq!(drawn, [Some(-5_000), Some(0)]);
    assert_eq!(l.state(0).chat, Some(vec![-5_000, 0]));
}

#[test]
fn a_box_s_timing_out_takes_its_no_its_cancel_or_its_ok() {
    let open = |style| Open::new((*laid("Q?", style)).clone());
    let timed_out = clock::timed_out;
    assert_eq!(timed_out(&open(Style::OkCancel)), boxes::NO);
    assert_eq!(timed_out(&open(Style::ChooseCancel)), boxes::CANCEL);
    assert_eq!(timed_out(&open(Style::Ok)), boxes::OK);
}

#[test]
fn the_replay_takes_the_host_s_expiry() {
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    assert!(replay.at(40_000).unwrap().drawn.message.is_none());
    assert_eq!(replay.timer_at(), Some(0));
    assert_eq!(replay.chat().len(), 1);
    replay.expire(40_001);
    assert!(replay.at(40_001).unwrap().drawn.message.is_some());
}

#[test]
fn the_expiry_s_box_is_the_expired_player_s() {
    // E24 M5 T8 (F4, R4-9): each human's expiry box by its colour: Red's turn run out shows
    // Red's, Blue's (its start at 81 060, run out by the host) Blue's; a colour without one the
    // first's; none laid out, no box.
    let (mut start, actions, ..) = seated("seat-clock");
    let (red, blue) = (
        laid("Red's out.", Style::Ok),
        laid("Blue's out.", Style::Ok),
    );
    if let Some(clock) = &mut start.clock {
        clock.expired = vec![(0, Arc::clone(&red)), (1, Arc::clone(&blue))];
    }
    let l = run_to(&start, &actions, 60_000);
    let mut first = l.clone();
    if let Some(clock) = &mut first.clock {
        Arc::make_mut(clock).expired.remove(0);
    }
    run_on(&mut first, 60_001, 60_001);
    assert_eq!(first.drawn().message.as_ref(), Some(&blue));
    let mut none = l.clone();
    if let Some(clock) = &mut none.clock {
        Arc::make_mut(clock).expired.clear();
    }
    run_on(&mut none, 60_001, 60_001);
    assert!(none.drawn().message.is_none());
    let mut l = l;
    run_on(&mut l, 60_001, 60_001);
    assert_eq!(l.drawn().message.as_ref(), Some(&red));
    for t in 60_002..=81_100 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!((l.player, l.drawn().message.as_ref()), (1, None));
    if let Some(clock) = &mut l.clock {
        Arc::make_mut(clock).hosted = true;
    }
    l.expire(81_101);
    run_on(&mut l, 81_101, 81_101);
    assert_eq!(l.drawn().message.as_ref(), Some(&blue));
}

#[test]
fn a_hosted_view_takes_an_expiry_each_turn() {
    // E24 M8 T5c1 (design-m8 §8.31): a server's view lives through many turns. `seat-clock`
    // hosted: Red's turn run out at 60 001, its box closing itself, Blue's start (its cover's OK)
    // timed afresh: Red's expiry none of Blue's turn, one known for later not yet due.
    let (mut start, actions, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
        clock.expiries = vec![60_001, 90_000];
    }
    let l = run_to(&start, &actions, 60_001);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    let mut l = run_to(&start, &actions, 85_000);
    assert_eq!((l.player, l.drawn().message.as_ref()), (1, None));
    assert!(l.timer_at().is_some_and(|at| at > 60_001));
    run_on(&mut l, 85_001, 90_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    // One told while the view runs, the same twice kept once.
    let mut l = run_to(&start, &actions, 85_000);
    l.expire(86_000);
    l.expire(86_000);
    assert_eq!(l.expired_at, [60_001, 90_000, 86_000]);
    run_on(&mut l, 85_001, 86_000);
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
}

#[test]
fn the_host_s_time_left_places_a_later_start() {
    // E24 M8 T5c1 (design-m8 §8.31): Blue's start in `seat-clock` with 30 s of its minute left as
    // the host tells it: known from the start, or told while its timer runs (placed anew); told
    // for a start that is not the running timer's, kept for it.
    let (mut start, actions, ..) = seated("seat-clock");
    let l = run_to(&start, &actions, 85_000);
    let at = l.timer_at().unwrap();
    let placed = i64::from(at) - 30_000;
    if let Some(clock) = &mut start.clock {
        clock.lefts = vec![(at, 30_000)];
    }
    let known = run_to(&start, &actions, at + 1);
    assert_eq!(known.turn_timer.unwrap().start, placed);
    let mut told = l.clone();
    told.timer_left(at, 40_000);
    told.timer_left(at, 30_000);
    told.timer_left(at + 5, 10_000);
    assert_eq!(told.turn_timer.unwrap().start, placed);
    assert_eq!(told.lefts, [(at, 30_000), (at + 5, 10_000)]);
    // More left than the limit: the limit's.
    let mut over = l;
    over.timer_left(at, 90_000);
    assert_eq!(over.turn_timer.unwrap().start, i64::from(at));
}

#[test]
fn the_replay_takes_the_host_s_time_left() {
    // The timer started at 0 placed anew by the host's 40 s left: its 30 s warning at 10 019.
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    replay.at(5_000).unwrap();
    replay.timer_left(0, 40_000);
    replay.at(10_100).unwrap();
    assert_eq!(replay.chat().len(), 1);
}

#[test]
fn the_host_holds_the_turn_s_timer_and_places_it_after() {
    // E24 M8 T6b3 (design-m8 §8.38): `seat-clock`'s minute from 0 held by the host at 5 000 (a
    // level-up holds the game): its 30 s warning not given while it holds; run again at 40 001
    // with 50 s left, its start placed 10 s before and its last warning as far on: the 30 s one at
    // the first poll past 60 001. A hold told twice kept once, a resume told again replaced; known
    // from the start the same, more than the limit left the limit's.
    let (mut start, ..) = seated("seat-clock");
    let mut l = run_to(&start, &BTreeMap::new(), 4_999);
    l.timer_hold(5_000);
    l.timer_hold(5_000);
    run_on(&mut l, 5_000, 40_000);
    assert!(l.chat().is_empty());
    l.timer_resume(40_001, 45_000);
    l.timer_resume(40_001, 50_000);
    assert_eq!(l.holds, [(5_000, None), (40_001, Some(50_000))]);
    run_on(&mut l, 40_001, 60_000);
    assert_eq!(l.turn_timer.unwrap().start, 30_001);
    assert!(l.chat().is_empty());
    run_on(&mut l, 60_001, 60_100);
    let said: Vec<Said> = l.chat().into_iter().map(|c| c.said).collect();
    assert_eq!(said, [Said::Warning(Warning::Seconds(30))]);
    if let Some(clock) = &mut start.clock {
        clock.holds = vec![(5_000, None), (40_001, Some(90_000))];
    }
    let known = run_to(&start, &BTreeMap::new(), 40_001);
    assert_eq!(known.turn_timer.unwrap().start, 40_001);
    assert!(known.chat().is_empty());
}

#[test]
fn a_warning_from_outside_sounds_as_the_turn_timer_s() {
    // E24 M8 T6b3: a level-up's warning the window hears plays `timeover.wav` as the turn timer's,
    // none while the last one's sample plays.
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.sample = Some(2_000);
    }
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for (t, s) in [(100, 9), (1_000, 8), (2_200, 7)] {
        l.hear(t, Said::Warning(Warning::Seconds(s)));
    }
    run_on(&mut l, 1, 2_300);
    let at: Vec<u32> = (l.take_cues().into_iter())
        .filter(|(_, c)| *c == Cue::effect("timeover.wav"))
        .map(|(t, _)| t)
        .collect();
    assert_eq!(at, [100, 2_200]);
    assert_eq!(l.chat().len(), 3);
}

#[test]
fn the_replay_takes_the_host_s_holds_and_closes() {
    // E24 M8 T6b3: the hold at 4 000 and the resume at 40 001 with 50 s left told while the
    // replay runs: its first warning past 60 001; a level-up's run-out and a wait's end with
    // nothing open to close change nothing.
    let (mut start, ..) = seated("seat-clock");
    if let Some(clock) = &mut start.clock {
        clock.hosted = true;
    }
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    replay.at(5_000).unwrap();
    replay.timer_hold(4_000);
    replay.at(40_000).unwrap();
    assert!(replay.chat().is_empty());
    replay.timer_resume(40_001, 50_000);
    replay.at(60_100).unwrap();
    assert_eq!(replay.chat().len(), 1);
    replay.level_out(60_100, (0, 2), 0);
    replay.wait_end(9, 60_100);
    assert_eq!((replay.level_open(), replay.wait_open()), (None, None));
}
