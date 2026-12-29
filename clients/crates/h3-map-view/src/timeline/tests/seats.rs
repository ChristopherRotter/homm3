//! A hot seat's hand-over (E24 M5 T5, design §5.31): the recorded `seat-*` sequences replayed
//! (their timelines and their samples as recorded), then the cover's ways one by one.

use super::turns::laid;
use super::*;

use h3_ui::message::Style;

use crate::live::Turn;
use crate::reach::Hosted;
use crate::replay::Replay;

/// The recorded hand-overs: their situations, timelines, kept live parts and samples.
const SEATS: [(&str, &str, &str, &str, &str); 9] = [
    (
        "seat-hand-over",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-hand-over.txt"),
        include_str!("../../../../../map/timelines/seat-hand-over-live.toml"),
        include_str!("../../../../../map/timelines/seat-hand-over-sounds.txt"),
    ),
    (
        "seat-hand-over-late",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-hand-over-late.txt"),
        include_str!("../../../../../map/timelines/seat-hand-over-late-live.toml"),
        include_str!("../../../../../map/timelines/seat-hand-over-late-sounds.txt"),
    ),
    (
        "seat-new-day",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-new-day.txt"),
        include_str!("../../../../../map/timelines/seat-new-day-live.toml"),
        include_str!("../../../../../map/timelines/seat-new-day-sounds.txt"),
    ),
    (
        "seat-new-day-quick",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-new-day-quick.txt"),
        include_str!("../../../../../map/timelines/seat-new-day-quick-live.toml"),
        include_str!("../../../../../map/timelines/seat-new-day-quick-sounds.txt"),
    ),
    (
        "seat-new-day-ai",
        include_str!("../../../../../map/situations/seq-seat-ai.toml"),
        include_str!("../../../../../map/timelines/seat-new-day-ai.txt"),
        include_str!("../../../../../map/timelines/seat-new-day-ai-live.toml"),
        include_str!("../../../../../map/timelines/seat-new-day-ai-sounds.txt"),
    ),
    (
        "seat-new-week",
        include_str!("../../../../../map/situations/seq-seat-week.toml"),
        include_str!("../../../../../map/timelines/seat-new-week.txt"),
        include_str!("../../../../../map/timelines/seat-new-week-live.toml"),
        include_str!("../../../../../map/timelines/seat-new-week-sounds.txt"),
    ),
    (
        "seat-new-month",
        include_str!("../../../../../map/situations/seq-seat-month.toml"),
        include_str!("../../../../../map/timelines/seat-new-month.txt"),
        include_str!("../../../../../map/timelines/seat-new-month-live.toml"),
        include_str!("../../../../../map/timelines/seat-new-month-sounds.txt"),
    ),
    (
        "seat-timed-event",
        include_str!("../../../../../map/situations/seq-seat-event.toml"),
        include_str!("../../../../../map/timelines/seat-timed-event.txt"),
        include_str!("../../../../../map/timelines/seat-timed-event-live.toml"),
        include_str!("../../../../../map/timelines/seat-timed-event-sounds.txt"),
    ),
    (
        "seat-start",
        include_str!("../../../../../map/situations/seq-seat-start.toml"),
        include_str!("../../../../../map/timelines/seat-start.txt"),
        include_str!("../../../../../map/timelines/seat-start-live.toml"),
        include_str!("../../../../../map/timelines/seat-start-sounds.txt"),
    ),
];

/// The recorded turn's clocks (E24 M5 T5 part five, design §5.32): as [`SEATS`].
pub(super) const CLOCKS: [(&str, &str, &str, &str, &str); 5] = [
    (
        "seat-clock",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-clock.txt"),
        include_str!("../../../../../map/timelines/seat-clock-live.toml"),
        include_str!("../../../../../map/timelines/seat-clock-sounds.txt"),
    ),
    (
        "seat-clock-ok",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-clock-ok.txt"),
        include_str!("../../../../../map/timelines/seat-clock-ok-live.toml"),
        include_str!("../../../../../map/timelines/seat-clock-ok-sounds.txt"),
    ),
    (
        "seat-clock-box",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-clock-box.txt"),
        include_str!("../../../../../map/timelines/seat-clock-box-live.toml"),
        include_str!("../../../../../map/timelines/seat-clock-box-sounds.txt"),
    ),
    (
        "seat-clock-walk",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-clock-walk.txt"),
        include_str!("../../../../../map/timelines/seat-clock-walk-live.toml"),
        include_str!("../../../../../map/timelines/seat-clock-walk-sounds.txt"),
    ),
    (
        "seat-clock-two",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/seat-clock-two.txt"),
        include_str!("../../../../../map/timelines/seat-clock-two-live.toml"),
        include_str!("../../../../../map/timelines/seat-clock-two-sounds.txt"),
    ),
];

/// The recorded chats (E24 M8 T5b2c4b, design-m8 §8.30): as [`SEATS`].
pub(super) const CHATS: [(&str, &str, &str, &str, &str); 2] = [
    (
        "chat-typing",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/chat-typing.txt"),
        include_str!("../../../../../map/timelines/chat-typing-live.toml"),
        include_str!("../../../../../map/timelines/chat-typing-sounds.txt"),
    ),
    (
        "chat-expiry",
        include_str!("../../../../../map/situations/seq-seat.toml"),
        include_str!("../../../../../map/timelines/chat-expiry.txt"),
        include_str!("../../../../../map/timelines/chat-expiry-live.toml"),
        include_str!("../../../../../map/timelines/chat-expiry-sounds.txt"),
    ),
];

/// The samples' lengths on the harness's clock (the recordings'; since part five the warning's
/// and the grass's step sound's; since E24 M8 T5b2c4b the chat's).
const LENGTHS: [(&str, u32); 10] = [
    ("NewWeek.wav", 5759),
    ("newweek.wav", 5759),
    ("newday.wav", 3739),
    ("newmonth.wav", 4784),
    ("button.wav", 151),
    ("timeover.wav", 921),
    ("horse02.wav", 479),
    ("chat.wav", CHAT_SAMPLES[0]),
    ("sysmsg.wav", CHAT_SAMPLES[1]),
    ("playexit.wav", CHAT_SAMPLES[2]),
];

/// A player's line's, a system line's and a player's leaving's sounds' lengths (the harness's
/// clock; the last the file's, not recorded).
pub(super) const CHAT_SAMPLES: [u32; 3] = [478, 1888, 1500];

/// The warning's sound's length (the harness's clock).
pub(super) const TIMEOVER: u32 = 921;

/// The turn durations' minutes (`turndur.txt`'s records: the binary's `hot_seat::TURN_MINUTES`).
const MINUTES: [u32; 11] = [1, 2, 4, 6, 8, 10, 15, 20, 25, 30, 0];

/// The cover's sound's length.
const COVER: u32 = 5759;

/// A recorded hand-over's start as the binary's `for_sequence` and `Painter::hot_seat` make it:
/// the live part's kingdom, heroes, selection and turns; each human's turn covered (its seat's
/// selection's window, a computer's colour between it and the human before), its first hero
/// selected and its heroes by the colour; a box of each human's; the cover's sound's length, the
/// clock, and the game's start covered with `start`.
pub(super) fn seated(
    id: &str,
) -> (
    Start,
    BTreeMap<u32, Vec<Action>>,
    u32,
    &'static str,
    &'static str,
) {
    seated_by(
        SEATS
            .iter()
            .chain(&CLOCKS)
            .chain(&CHATS)
            .find(|s| s.0 == id)
            .unwrap(),
    )
}

/// [`seated`]'s of a recording's entry (its id, situation, timeline, kept live part and samples).
pub(super) fn seated_by(
    &(id, situation, timeline, live, sounds): &(&str, &str, &'static str, &str, &'static str),
) -> (
    Start,
    BTreeMap<u32, Vec<Action>>,
    u32,
    &'static str,
    &'static str,
) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let sequence = sequences.get(id).unwrap();
    let mut start = start(situation, sequence.scroll_speed().unwrap());
    let situated = Situation::parse(situation).unwrap();
    (start.kingdom, start.buttons) = live_kingdom(live);
    let (heroes, viewer) = live_heroes(live);
    let table: toml::Table = live.parse().unwrap();
    let objects = table["anchors"].as_array().unwrap().len();
    let facts = hover::Facts::read(&table["hover"], objects, heroes.len(), 36, 1).unwrap();
    let index_of = |slot: usize| {
        facts
            .heroes
            .iter()
            .position(|h| h.0 == facts.hero_list[slot].0)
            .unwrap()
    };
    start.heroes = heroes
        .iter()
        .map(|h| Hero {
            at: h.at,
            facing: Direction::ALL[usize::from(h.facing.number())],
        })
        .collect();
    if let Selected::Hero(slot) = start.kingdom.selected {
        start.index = Some(index_of(slot));
        start.hero = Some(start.heroes[index_of(slot)]);
    }
    if let Some(Status::Hero(status)) = start.kingdom.status.clone() {
        start.chosen.heroes = vec![Some(ChosenHero {
            hero: index_of(0),
            status,
            path: Vec::new(),
        })];
    }
    start.player = viewer;
    start.move_reminder = sequence.move_reminder().unwrap();
    // A walk's paths, points, cursor and speed the recording shows (E24 M5 T5 part five:
    // `seat-clock-walk`; the binary's `for_sequence`).
    if sequence.walks() {
        start.paths = sequence.paths(timeline).unwrap();
        start.points = sequence.points(timeline).unwrap();
        start.reached = sequence.reached(timeline).unwrap();
        start.hero_speed = sequence.hero_speed().unwrap();
    }
    // The mouse-over's facts (the binary's): the viewer's heroes by its list.
    start.hover = Some(computers::hover_of(live));
    start.question = Some(laid("End?", Style::OkCancel));
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let names = sequence.names().unwrap().unwrap();
    let mut colours: Vec<u8> = heroes.iter().map(|h| h.owner).collect();
    colours.sort_unstable();
    colours.dedup();
    let humans: Vec<u8> = colours.iter().copied().take(names.len()).collect();
    let seats: &[toml::Value] = table
        .get("seat")
        .and_then(toml::Value::as_array)
        .map_or(&[], Vec::as_slice);
    let mut before = viewer;
    start.turns = table
        .get("turn")
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .map(|t| {
            let mut turn = Turn::read(t).unwrap();
            let player = turn.player;
            let seat = seats
                .iter()
                .position(|s| s["at"].as_integer() == Some(i64::from(turn.at)));
            let selection = seat
                .and_then(|k| seats[k].get("selection"))
                .map(|s| Status::read(s).unwrap());
            let computers = (1..8)
                .map(|k| (before + k) % 8)
                .take_while(|&c| c != player)
                .any(|c| colours.contains(&c) && !humans.contains(&c));
            before = player;
            if turn.kingdom.selected == Selected::None {
                turn.kingdom.selected = Selected::Hero(0);
            }
            let list = (player != viewer).then(|| {
                heroes
                    .iter()
                    .enumerate()
                    .filter(|(_, h)| h.owner == player)
                    .map(|(i, _)| Some(i))
                    .collect()
            });
            let week = turn::starts_week(turn.kingdom.date);
            // The situation's timed events for the player that day (the binary's from the map).
            let date = turn.kingdom.date;
            let day = (date.month - 1) * 28 + (date.week - 1) * 7 + date.day;
            let events = situated
                .events
                .iter()
                .filter(|e| e.day == day && e.players.contains(&player))
                .map(|e| (laid(&e.message, Style::Ok), e.resources))
                .collect();
            NextTurn {
                message: week.then(|| laid("Week of the Rat.", Style::Ok)),
                turn,
                heroes: Vec::new(),
                walks: Vec::new(),
                taken: Vec::new(),
                flags: Vec::new(),
                lost: Vec::new(),
                gone: Vec::new(),
                boats: Vec::new(),
                told: Sighted::default(),
                list,
                towns: None,
                first: false,
                open: false,
                cover: Some(Cover {
                    seat,
                    computers,
                    selection,
                    events,
                    opening: false,
                    replay: false,
                }),
                before: None,
                days: None,
                warning: None,
            }
        })
        .collect();
    if sequence.start {
        let kingdom = start.kingdom.clone();
        let opening = NextTurn {
            turn: Turn {
                at: 0,
                player: viewer,
                status: kingdom.status.clone().unwrap(),
                kingdom,
                week: crate::live::Calendar::Named(0),
                month: crate::live::Calendar::Named(0),
                heroes: None,
                boats: None,
            },
            message: None,
            heroes: Vec::new(),
            walks: Vec::new(),
            taken: Vec::new(),
            flags: Vec::new(),
            lost: Vec::new(),
            gone: Vec::new(),
            boats: Vec::new(),
            told: Sighted::default(),
            list: None,
            towns: None,
            first: true,
            open: false,
            cover: Some(Cover {
                opening: true,
                ..Cover::default()
            }),
            before: None,
            days: None,
            warning: None,
        };
        start.turns.insert(0, opening);
    }
    start.seat = Some(HandOver {
        boxes: humans
            .iter()
            .map(|&c| (c, laid("A human's turn.", Style::Ok)))
            .collect(),
        sample: Some(COVER),
        timed: sequence.timed(),
        framed: None,
    });
    // The chat (E24 M8 T5b2c4b): the binary's, its sounds' lengths and the humans.
    start.chat = ChatStart {
        lines: Vec::new(),
        left: Vec::new(),
        heard: Vec::new(),
        samples: CHAT_SAMPLES.map(Some),
        humans: humans.clone(),
    };
    // A timed turn's clock (E24 M5 T5 part five): the binary's, restarted at 0 but at a game's
    // start, the tick's next call at 59.
    start.clock = sequence
        .duration
        .filter(|_| sequence.timed())
        .map(|d| TurnClock {
            limit: MINUTES[usize::from(d)] * 60_000,
            running: !sequence.start,
            tick: 59,
            left: None,
            sample: Some(TIMEOVER),
            expired: humans
                .iter()
                .map(|&c| (c, laid("Out.", Style::Ok)))
                .collect(),
            hosted: false,
            expiries: Vec::new(),
            lefts: Vec::new(),
            ran: Vec::new(),
            holds: Vec::new(),
        });
    (
        start,
        sequence.actions().unwrap(),
        sequence.ms,
        timeline,
        sounds,
    )
}

/// The one-shot samples of `cues` and the step sound's loops as `<ms> <length> <loops>`, each
/// millisecond's in order.
pub(super) fn samples(cues: &[(u32, Cue)]) -> Vec<String> {
    let length = |name: &String| LENGTHS.iter().find(|(n, _)| n == name).unwrap().1;
    let mut out: Vec<(u32, u32, u32)> = cues
        .iter()
        .filter_map(|(t, cue)| match cue {
            Cue::Effect { name, .. } | Cue::Cover(name) => Some((*t, length(name), 1)),
            Cue::Step(name) => Some((*t, length(name), 0)),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.iter()
        .map(|(t, l, n)| alloc::format!("{t} {l} {n}"))
        .collect()
}

/// A recording's samples without their channels, each millisecond's in order (a game's start's
/// cover at −1 the viewer's 0, its Begin's click before it left out).
pub(super) fn recorded_samples(text: &str) -> Vec<String> {
    let mut out: Vec<(u32, u32, u32)> = text
        .lines()
        .filter_map(|line| {
            let n: Vec<i64> = line.split(' ').map(|f| f.parse().unwrap()).collect();
            let t = match n[0] {
                -1 => 0,
                t => u32::try_from(t).ok()?,
            };
            let number = |v: i64| u32::try_from(v).unwrap();
            Some((t, number(n[2]), number(n[3])))
        })
        .collect();
    out.sort_unstable();
    out.iter()
        .map(|(t, l, n)| alloc::format!("{t} {l} {n}"))
        .collect()
}

#[test]
fn replays_the_recorded_hand_overs() {
    for (id, ..) in SEATS {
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

/// `id`'s loop run to `until` with its actions.
fn seat_run_to(start: &Start, id: &str, until: u32) -> Loop {
    let (_, actions, ..) = seated(id);
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

#[test]
fn the_cover_shows_the_new_colour_over_the_map_s_corner() {
    // `seat-hand-over` at 160: Blue's cover (the view from (0, 0), the view's corner kept, the
    // frame's picture Red's, the date and the quest log Blue's, the bar blank), its box, the
    // arrow; Blue's kingdom with no selection; Red's clock stopped.
    let (start, ..) = seated("seat-hand-over");
    let l = seat_run_to(&start, "seat-hand-over", 160);
    let s = l.state(160);
    let cover = s.drawn.cover.unwrap();
    assert_eq!(
        (cover.frame, cover.resources, cover.started),
        (0, None, false)
    );
    assert_eq!(s.drawn.view, ViewAt { x: 0, y: 0, z: 0 });
    assert_eq!(s.view, ViewAt { x: 14, y: 0, z: 0 });
    assert_eq!(s.drawn.seat, Some(0));
    assert_eq!(
        (s.player, s.shown, s.hero, s.points),
        (1, Some(1), None, None)
    );
    assert_eq!((s.cursor.kind, s.cursor.frame), (DEFAULT_CURSOR, 0));
    assert!(s.drawn.message.is_some() && s.drawn.hint == Hint::Empty);
    // The OK at 660 waits 4 000 ms (NewWeek.wav's end at 5 919 is later); nothing changes.
    let l = seat_run_to(&start, "seat-hand-over", 4659);
    assert!(l.state(4659).drawn.cover.is_some() && l.handing.is_some());
    let l = seat_run_to(&start, "seat-hand-over", 4660);
    let s = l.state(4660);
    assert!(s.drawn.cover.is_none() && l.handing.is_none());
    assert_eq!(s.hero.map(|h| h.at), Some(Pos { x: 30, y: 30, z: 0 }));
    assert_eq!(l.framed, 1);
}

#[test]
fn input_during_the_wait_is_taken_at_the_start() {
    // The pointer's moves and a key given while the start waits for the cover's sound: the point
    // read at once, the messages kept and taken in the start's millisecond.
    let (start, ..) = seated("seat-hand-over");
    let mut l = seat_run_to(&start, "seat-hand-over", 1000);
    l.run(
        1001,
        &[Action::Pointer([650, 250]), Action::Key(Hotkey::EndTurn)],
    )
    .unwrap();
    assert_eq!(l.pointer, [650, 250]);
    assert_eq!(l.handing.as_ref().map(|h| h.queued.len()), Some(2));
    for t in 1002..=4660 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.handing.is_none());
    assert_eq!(l.drawn().pressed, [panels::id::END_TURN]);
}

#[test]
fn input_during_the_wait_follows_the_queue_s_rules_at_the_start() {
    // E24 M5 T8 (F4, R4-4): a key's OK given during Red's wait on week 2's first day goes with
    // the week's box the start opens (it empties the queue as it opens: the box stays).
    let (start, mut actions, ..) = seated("seat-new-week");
    actions.insert(8000, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(8060, vec![Action::BoxKeyUp(Key::Ok)]);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=11_760 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(l.handing.is_none());
    assert_eq!(l.boxed.as_ref().map(|b| b.told.clone()), Some(Told::Week));
    // Two steps given during Blue's wait: the first walks, the second waits in its ring (not
    // taken mid-step).
    let (start, ..) = seated("seat-hand-over");
    let mut l = seat_run_to(&start, "seat-hand-over", 1000);
    let east = Action::Step(Direction::East);
    l.run(1001, &[east, east]).unwrap();
    for t in 1002..=4660 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.handing.is_none());
    assert_eq!(
        l.moving.as_ref().map(|m| m.queued.clone()),
        Some(vec![east])
    );
}

#[test]
fn a_cover_without_its_box_starts_at_once() {
    // No box laid out for the colour (*provisional*): the start at the loop's next turn.
    let (mut start, ..) = seated("seat-hand-over");
    if let Some(seat) = &mut start.seat {
        seat.boxes.clear();
    }
    let l = seat_run_to(&start, "seat-hand-over", 160);
    assert!(l.state(160).drawn.message.is_none());
    assert_eq!(l.handing.as_ref().and_then(|h| h.wait), Some((160, 160)));
    let l = seat_run_to(&start, "seat-hand-over", 161);
    assert!(l.handing.is_none() && l.state(161).drawn.cover.is_none());
}

#[test]
fn a_timed_event_s_box_over_the_cover_then_the_start() {
    // A timed event for Blue (MCL-Q71): its box after the wait, the resources added and drawn in
    // the bar over the cover, the minimap over the shield; its close starts the turn with them.
    let (mut start, ..) = seated("seat-hand-over");
    let event = laid("An event.", Style::Ok);
    if let Some(cover) = &mut start.turns[0].cover {
        cover.events = vec![(event, [0, 0, 0, 0, 0, 0, 500])];
    }
    let mut l = seat_run_to(&start, "seat-hand-over", 4660);
    let s = l.state(4660);
    let cover = s.drawn.cover.unwrap();
    assert!(cover.started && s.drawn.message.is_some());
    assert_eq!(cover.resources.map(|r| r[6]), Some(20_500));
    assert_eq!(s.timer, Some(false));
    l.run(4700, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(4760, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(4760);
    assert!(s.drawn.cover.is_none() && s.drawn.message.is_none());
    assert_eq!(s.drawn.kingdom.resources[6], 20_500);
    // A close with no hand-over under way goes to the idle step.
    assert_eq!(l.hand_events(4761), Ok(()));
}

#[test]
fn a_timed_turn_s_clock_stops_at_the_hand_over_and_starts_after_it() {
    let (mut start, ..) = seated("seat-hand-over");
    if let Some(seat) = &mut start.seat {
        seat.timed = true;
    }
    let l = seat_run_to(&start, "seat-hand-over", 159);
    assert_eq!(l.state(159).timer, Some(true));
    let l = seat_run_to(&start, "seat-hand-over", 160);
    assert_eq!(l.state(160).timer, Some(false));
    let l = seat_run_to(&start, "seat-hand-over", 4660);
    let states: Vec<State> = [159, 160, 4660]
        .iter()
        .map(|&t| {
            let mut s = l.state(t);
            s.timer = Some(t != 160);
            s
        })
        .collect();
    assert_eq!(
        lines(&states, &BTreeMap::new())
            .iter()
            .filter(|l| l.contains("timer"))
            .collect::<Vec<_>>(),
        ["160 timer 0 0", "4660 timer 1 0"]
    );
}

#[test]
fn a_town_event_s_box_shows_the_lists_drawn_under_it() {
    // E24 M7 T6c3 (design-m7 §7.47): the lists drawn again after the wait are the new player's;
    // each box's place and shadow show them, the rectangle growing with each box's.
    let (mut start, ..) = seated("seat-hand-over");
    let (narrow, wide) = (
        laid("An event.", Style::Ok),
        laid(&"A".repeat(400), Style::Ok),
    );
    let rect = |m: &Arc<MessageBox>| {
        let ([x, y], [w, h]) = (m.dialog.place, m.dialog.shadow.unwrap());
        [x, y, x + w + 8, y + h + 8]
    };
    let (first, second) = (rect(&narrow), rect(&wide));
    if let Some(cover) = &mut start.turns[0].cover {
        cover.events = vec![(narrow, [0; 7]), (wide, [0; 7])];
    }
    let blue = start.turns[0].turn.kingdom.heroes.clone();
    let mut l = seat_run_to(&start, "seat-hand-over", 4660);
    let s = l.state(4660);
    assert_eq!(s.drawn.cover.and_then(|c| c.shown), Some(first));
    assert_eq!(s.drawn.kingdom.heroes, blue);
    l.run(4700, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(4760, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(4760);
    let joined = [
        first[0].min(second[0]),
        first[1].min(second[1]),
        first[2].max(second[2]),
        first[3].max(second[3]),
    ];
    assert_eq!(s.drawn.cover.and_then(|c| c.shown), Some(joined));
    // A box without a shadow shows nothing more.
    let (mut start, ..) = seated("seat-hand-over");
    let mut plain = (*laid("An event.", Style::Ok)).clone();
    plain.dialog.shadow = None;
    if let Some(cover) = &mut start.turns[0].cover {
        cover.events = vec![(Arc::new(plain), [0; 7])];
    }
    let l = seat_run_to(&start, "seat-hand-over", 4660);
    assert_eq!(l.state(4660).drawn.cover.and_then(|c| c.shown), None);
}

/// The game's first turn made of `start`'s live part, its timed events `events`, without the
/// cover's sound.
pub(super) fn opening(mut start: Start, events: Events) -> Start {
    let mut kingdom = start.kingdom.clone();
    kingdom.status = Some(Status::Date(DateStatus { frame: 0 }));
    start.kingdom.status = kingdom.status.clone();
    let opening = NextTurn {
        turn: Turn {
            at: 0,
            player: 0,
            kingdom,
            status: Status::Date(DateStatus { frame: 0 }),
            week: crate::live::Calendar::Named(0),
            month: crate::live::Calendar::Named(0),
            heroes: None,
            boats: None,
        },
        message: None,
        heroes: Vec::new(),
        walks: Vec::new(),
        taken: Vec::new(),
        flags: Vec::new(),
        lost: Vec::new(),
        gone: Vec::new(),
        boats: Vec::new(),
        told: Sighted::default(),
        list: None,
        towns: None,
        first: true,
        open: false,
        cover: Some(Cover {
            opening: true,
            events,
            ..Cover::default()
        }),
        before: None,
        days: None,
        warning: None,
    };
    start.turns.insert(0, opening);
    if let Some(seat) = &mut start.seat {
        seat.sample = None;
        seat.framed = Some(5);
    }
    // Move hero as play's start gives it (no path: blank; E24 M5 T9b).
    start.buttons = None;
    start
}

#[test]
fn the_game_s_start_covered_keeps_its_selection() {
    // A first turn made of the live part (the opening, as `start = true`): covered at 0 with the
    // live part's kingdom and hero kept, its OK and the start without a wait (no sound).
    let (start, ..) = seated("seat-hand-over");
    let start = opening(start, Vec::new());
    assert!(start.path.is_empty());
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let s = l.state(0);
    // The frame's picture in the colours the human before's view drew it (play's).
    assert_eq!(s.drawn.cover.map(|c| c.frame), Some(5));
    // Move hero drawn enabled under the game's start's cover, as the dialog was built.
    assert!(s.buttons.move_hero);
    assert!(s.drawn.message.is_some());
    assert_eq!((s.player, s.shown), (0, Some(0)));
    assert!(s.hero.is_some() && s.points.is_some());
    assert_eq!(s.drawn.seat, None);
    l.run(1, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(2);
    assert!(s.drawn.cover.is_none() && s.drawn.message.is_none());
    assert_eq!((s.cursor.kind, s.hero), (CURSOR_TYPE, start.hero));
    // The start's choice of the hero sets it from the path: none, blank.
    assert!(!s.buttons.move_hero);
}

#[test]
fn the_game_s_first_day_s_events_after_its_start() {
    // E24 M7 T6c3 (design-m7 §7.47, recorded: `seat-town-start`): the first day's events' boxes
    // open after the start's redraw, uncovered, each adding its resources as it opens.
    let (start, ..) = seated("seat-hand-over");
    let [wood, .., gold] = start.kingdom.resources;
    let events = vec![
        (laid("A timed event.", Style::Ok), [0, 0, 0, 0, 0, 0, 100]),
        (laid("A town event.", Style::Ok), [1, 0, 0, 0, 0, 0, 0]),
    ];
    let mut l = Loop::start(rules(Bugs::Original), &opening(start, events)).unwrap();
    l.run(1, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(2);
    assert!(s.drawn.cover.is_none() && s.drawn.message.is_some());
    assert_eq!(s.drawn.kingdom.resources[6], gold + 100);
    l.run(3, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(4, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(4);
    assert!(s.drawn.message.is_some());
    assert_eq!(s.drawn.kingdom.resources[0], wood + 1);
}

#[test]
fn the_cover_s_sound_ends_at_the_start_and_a_step_sounds_the_day_s_window_again() {
    // E24 M5 T9b (design §5.42): `wait_for_sample` ends what is left of the cover's sound at
    // the wait's end: the recording's 4 000 ms after the OK, one without a length in the OK's step.
    let (start, actions, ..) = seated("seat-hand-over");
    let run = |from: u32, to: u32, l: &mut Loop, given: &[(u32, Action)]| {
        let mut cues = Vec::new();
        for t in from..=to {
            let mut now: Vec<Action> = actions.get(&t).cloned().unwrap_or_default();
            now.extend(given.iter().filter(|(at, _)| *at == t).map(|(_, a)| *a));
            l.run(t, &now).unwrap();
            cues.extend(l.take_cues());
        }
        cues
    };
    let at = |cues: &[(u32, Cue)], cue: &Cue| -> Vec<u32> {
        cues.iter()
            .filter(|(_, c)| c == cue)
            .map(|(t, _)| *t)
            .collect()
    };
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let cues = run(1, 4660, &mut l, &[]);
    assert_eq!(at(&cues, &Cue::CoverEnd), [4660]);
    let mut play = start.clone();
    if let Some(seat) = &mut play.seat {
        seat.sample = None;
    }
    let mut p = Loop::start(rules(Bugs::Original), &play).unwrap();
    let cues = run(1, 660, &mut p, &[]);
    assert_eq!(at(&cues, &Cue::CoverEnd), [660]);
    // A step by its key inside the start's date window's 3 000 ms builds the window again with
    // its sound (0x4090FE, `status_window_choose` with 1, 1, 1: MCL-Q90, the original's); one
    // after them builds the hero's, silent.
    let newday = Cue::effect("newday.wav");
    let east = Action::Step(Direction::East);
    let cues = run(4661, 6000, &mut l, &[(4700, east)]);
    assert_eq!(at(&cues, &newday).len(), 1);
    let cues = run(6001, 9500, &mut l, &[(8000, east)]);
    assert!(at(&cues, &newday).is_empty());
    // In the client's profile the window is built again silent (MCL-Q90 (b), E24 M5 T10a: a
    // sound slip); the original's sounds it, play's start as the recording's.
    let mut f = Loop::start(rules(Bugs::Fixed), &play).unwrap();
    run(1, 660, &mut f, &[]);
    let fixed = run(661, 2000, &mut f, &[(700, east)]);
    let original = run(661, 2000, &mut p, &[(700, east)]);
    assert!(at(&fixed, &newday).is_empty());
    assert_eq!(at(&original, &newday).len(), 1);
    assert_eq!(f.drawn().kingdom.status, p.drawn().kingdom.status);
}

#[test]
fn play_s_start_waits_for_the_cover_s_sound_as_it_is_heard_or_not_at_all() {
    // E24 M6 T9 (MCL-Q89 again, the user, 2026-12-22): play's host tells how long the cover's
    // sound is heard. Heard, the start waits for it as the recording's, at most 4 000 ms from the
    // OK (660), and cuts the rest; not heard (muted, no device), it starts at the OK. The player's
    // program that waits for no sound starts there too and the sound plays on. The focus lost stops
    // the sound and so the wait.
    let (start, actions, ..) = seated("seat-hand-over");
    let ends = |covers: &[(u32, Option<u32>)], runs_on: bool, focus: &[(u32, bool)]| {
        let mut start = start.clone();
        if let Some(seat) = &mut start.seat {
            seat.sample = None;
        }
        start.host = Some(Hosted {
            covers: covers.to_vec(),
            runs_on,
            focus: focus.to_vec(),
            ..Hosted::default()
        });
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        let (mut cut, mut began) = (None, None);
        for t in 1..=4_800 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
            let end = |(_, cue): &(u32, Cue)| *cue == Cue::CoverEnd;
            cut = cut.or(l.take_cues().iter().any(end).then_some(t));
            let over = began.is_none() && l.handing.is_none() && t >= 660;
            began = began.or(over.then_some(t));
        }
        (began, cut)
    };
    let at = |t: u32| (Some(t), Some(t));
    assert_eq!(ends(&[], false, &[]), at(660));
    assert_eq!(ends(&[(0, Some(COVER))], false, &[]), at(4_660));
    assert_eq!(ends(&[(0, None)], false, &[]), at(660));
    assert_eq!(ends(&[(0, None)], true, &[]), (Some(660), None));
    // A shorter one to its own end; the length told last before the OK counts.
    let began = actions.keys().next().copied().unwrap();
    let short = [(0, Some(COVER)), (1, Some(1_000)), (4_700, None)];
    let (short, _) = ends(&short, false, &[]);
    assert!(short.is_some_and(|t| began < t && t < 4_660), "{short:?}");
    let lost = [(2_000, false), (2_001, true)];
    assert_eq!(ends(&[(0, Some(COVER))], false, &lost), at(2_000));
    // Told through the replay, as play's window does: the loop run again from it.
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions.clone()).unwrap();
    let covered = |r: &mut Replay| r.at(700).unwrap().drawn.cover.is_some();
    assert!(covered(&mut replay));
    replay.cover_heard(0, None);
    assert!(!covered(&mut replay));
}

#[test]
fn the_hand_over_s_steps_without_a_hand_over_under_way() {
    // Each step called with none under way (an OK, a wait's end, an event's close): nothing
    // but the idle step; a timed event without the cover drawn opens its box over the map.
    let (start, ..) = seated("seat-hand-over");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    assert_eq!(l.covered_ok(5), Ok(()));
    assert!(l.handing.is_none() && l.covered.is_none() && !l.timer);
    let (_, actions, ..) = seated("seat-hand-over");
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l.covered = None;
    if let Some(handing) = &mut l.handing {
        handing
            .events
            .push_back((laid("An event.", Style::Ok), [0; 7]));
    }
    l.boxed = None;
    assert_eq!(l.hand_events(161), Ok(()));
    assert!(l.drawn().message.is_some() && l.drawn().cover.is_none());
}

#[test]
fn an_action_the_loop_cannot_play_given_during_the_wait_fails_at_the_start() {
    // A pointer over the view without the mouse-over's facts (a recording's refusal), given
    // while the start waits: refused in the start's millisecond at the wait's end; dropped by
    // an event's box, which empties the queue as it opens (E24 M5 T8, F4, R4-4); `play_heard`
    // names its millisecond, 0 for a start the loop refuses.
    let (mut start, mut actions, ..) = seated("seat-hand-over");
    start.hover = None;
    actions.insert(1000, vec![Action::Pointer([100, 100])]);
    let failed = play_heard(rules(Bugs::Original), &start, &actions, 8000);
    assert_eq!(failed.err(), Some((4660, Unplayable::OverView([100, 100]))));
    let mut evented = start.clone();
    if let Some(cover) = &mut evented.turns[0].cover {
        cover.events = vec![(laid("An event.", Style::Ok), [0; 7])];
    }
    actions.insert(5000, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(5060, vec![Action::BoxKeyUp(Key::Ok)]);
    assert!(play_heard(rules(Bugs::Original), &evented, &actions, 8000).is_ok());
    let mut over = start;
    over.pointer = [100, 100];
    let failed = play_heard(rules(Bugs::Original), &over, &BTreeMap::new(), 10);
    assert_eq!(failed.err(), Some((0, Unplayable::OverView([100, 100]))));
}
