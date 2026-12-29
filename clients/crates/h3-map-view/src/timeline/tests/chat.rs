//! The chat on the map (E24 M8 T5b2c4b, design-m8 §8.30): the recorded `chat-*` sequences
//! replayed (their timelines and samples as recorded), then the chat edit's keys one by one, a
//! whisper, the ping, the lines from outside and the edit on another player's turn.

use super::seats::{CHATS, recorded_samples, samples, seated};
use super::*;

use crate::clock::{ChatLine, Line, Linked, Said};
use crate::timeline::screens::{Leave, Shortcut};

/// The test rules with the ping's word (the tables' catalogue holds no original text).
fn chat_rules() -> Rules {
    let mut rules = rules(Bugs::Original);
    rules.ping = "ping".into();
    rules
}

#[test]
fn replays_the_recorded_chats() {
    for (id, ..) in CHATS {
        let (start, actions, ms, timeline, sounds) = seated(id);
        let (states, cues) = play_heard(chat_rules(), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
        assert_eq!(samples(&cues), recorded_samples(sounds), "{id}");
    }
}

/// `chat-typing`'s start's loop with its chat edit opened at 1.
fn opened() -> Loop {
    let (start, ..) = seated("chat-typing");
    let mut l = Loop::start(chat_rules(), &start).unwrap();
    assert!(!l.chatting());
    l.run(1, &[Action::Tab]).unwrap();
    assert!(l.chatting());
    l
}

/// The edit's text and caret drawn.
fn edited(l: &Loop) -> Option<(String, usize)> {
    l.drawn
        .edit
        .as_ref()
        .map(|e| (String::from(e.text()), e.caret()))
}

#[test]
fn the_chat_edit_takes_every_key_while_it_is_open() {
    let mut l = opened();
    assert_eq!(edited(&l), Some((String::new(), 0)));
    // A hotkey's letter, Space, the offers' digits and a character typed; no panel pressed.
    let keys = [
        Action::Key(Hotkey::EndTurn),
        Action::Visit,
        Action::Offer(0),
        Action::Offer(1),
        Action::Text('x'),
    ];
    l.run(2, &keys).unwrap();
    assert_eq!(edited(&l), Some(("e 12x".into(), 5)));
    assert!(l.held.is_none());
    // V is a letter too (E24 M6 T9).
    let mut typing = l.clone();
    typing.run(3, &[Action::World]).unwrap();
    assert_eq!(edited(&typing), Some(("e 12xv".into(), 6)));
    // S too, which saves nothing then (E24 M8, `adventure_key_down_chat_gate` 0x408C49).
    typing.run(4, &[Action::Save]).unwrap();
    assert_eq!(edited(&typing), Some(("e 12xvs".into(), 7)));
    assert!(typing.dialog_asked().is_none());
    // P, I and D (E24 L8), N and L (E24 L11) alike.
    for (t, key, typed) in [
        (5, Shortcut::Puzzle, "e 12xvsp"),
        (6, Shortcut::Scenario, "e 12xvspi"),
        (7, Shortcut::Dig, "e 12xvspid"),
        (8, Shortcut::Leave(Leave::New), "e 12xvspidn"),
        (9, Shortcut::Leave(Leave::Load), "e 12xvspidnl"),
    ] {
        typing.run(t, &[Action::Shortcut(key)]).unwrap();
        assert_eq!(edited(&typing).map(|e| e.0), Some(typed.into()));
    }
    assert!(typing.screen_asked().is_none() && typing.dig_asked().is_none());
    // The direction keys: left, home, right, end move the caret; the others nothing; Tab nothing.
    l.run(3, &[Action::Step(Direction::West)]).unwrap();
    assert_eq!(edited(&l).map(|e| e.1), Some(4));
    l.run(4, &[Action::Repeat(Direction::NorthWest)]).unwrap();
    assert_eq!(edited(&l).map(|e| e.1), Some(0));
    l.run(5, &[Action::Scroll(Direction::East)]).unwrap();
    assert_eq!(edited(&l).map(|e| e.1), Some(1));
    let view = l.view;
    l.run(6, &[Action::Step(Direction::North), Action::Tab])
        .unwrap();
    assert_eq!(edited(&l), Some(("e 12x".into(), 1)));
    assert_eq!(l.view, view);
    l.run(7, &[Action::Step(Direction::SouthWest)]).unwrap();
    assert_eq!(edited(&l).map(|e| e.1), Some(5));
    l.run(8, &[Action::Caret(Caret::BackSpace)]).unwrap();
    assert_eq!(edited(&l), Some(("e 12".into(), 4)));
    // A key's release and the mouse go on to the map, the status bar's hint not set (a panel's,
    // a tile's).
    let hint = l.drawn.hint.clone();
    l.run(
        9,
        &[Action::KeyUp(Hotkey::EndTurn), Action::Pointer([700, 300])],
    )
    .unwrap();
    assert_eq!(l.pointer, [700, 300]);
    for (t, at) in [(10, [300, 200]), (11, [340, 240])] {
        l.run(t, &[Action::Pointer(at)]).unwrap();
    }
    assert_eq!(l.drawn.hint, hint);
    // Escape cancels: the line emptied, nothing sent, the status bar's empty edit.
    l.run(12, &[Action::BoxKey(Key::Cancel)]).unwrap();
    assert!(!l.chatting() && l.drawn.edit.is_none());
    assert_eq!(l.drawn.hint, Hint::Empty);
    assert!(l.typed().is_empty());
    // Closed, its keys are nothing (the map's own go on).
    l.run(
        13,
        &[
            Action::Text('y'),
            Action::Caret(Caret::Home),
            Action::Whisper(1),
        ],
    )
    .unwrap();
    assert!(!l.chatting());
}

#[test]
fn enter_sends_the_line_shown_and_kept_for_the_window() {
    let mut l = opened();
    // On an empty line nothing: the edit stays open.
    l.run(2, &[Action::BoxKey(Key::Ok), Action::Whisper(1)])
        .unwrap();
    assert!(l.chatting() && l.typed().is_empty());
    l.run(
        3,
        &[
            Action::Text('h'),
            Action::Text('i'),
            Action::BoxKey(Key::Ok),
        ],
    )
    .unwrap();
    assert!(!l.chatting());
    let red = |to, text: &str| {
        Said::Player(Line {
            from: 0,
            to,
            whisper: false,
            text: text.into(),
        })
    };
    assert_eq!(l.chat.shown(), [red(None, "hi")]);
    assert_eq!(
        l.typed(),
        [(
            3,
            Typed::Line {
                to: None,
                text: "hi".into()
            }
        )]
    );
    // A whisper to Blue (human) and to Pink (none): its addressee named, else `???`.
    for (t, colour) in [(4, 1), (6, 7)] {
        l.run(t, &[Action::Tab, Action::Text('w')]).unwrap();
        l.run(t + 1, &[Action::Whisper(colour)]).unwrap();
    }
    assert_eq!(
        l.chat.shown()[1..],
        [red(Some((1, true)), "w"), red(Some((7, false)), "w")]
    );
    // The ping's word, case ignored: a system line, kept as a ping.
    let ping = "PiNg".chars().map(Action::Text);
    l.run(8, &[Action::Tab]).unwrap();
    l.run(9, &ping.chain([Action::Whisper(1)]).collect::<Vec<_>>())
        .unwrap();
    assert_eq!(l.chat.shown()[3], Said::Pinging(Some(1)));
    assert_eq!(l.typed()[3], (9, Typed::Ping(Some(1))));
    assert_eq!(l.typed().len(), 4);
}

#[test]
fn a_line_from_outside_shows_at_its_millisecond_with_its_sound() {
    let (start, ..) = seated("chat-typing");
    let mut l = Loop::start(chat_rules(), &start).unwrap();
    let blue = Said::Player(Line {
        from: 1,
        to: None,
        whisper: true,
        text: "psst".into(),
    });
    l.hear(3, blue.clone());
    l.hear(3, Said::Turn(1));
    l.hear(5, Said::Ping(37));
    l.run(1, &[]).unwrap();
    l.run(2, &[]).unwrap();
    assert!(l.chat.shown().is_empty());
    l.run(3, &[]).unwrap();
    assert_eq!(l.chat.shown(), [blue, Said::Turn(1)]);
    l.run(4, &[]).unwrap();
    l.run(5, &[]).unwrap();
    assert_eq!(l.chat.shown().len(), 3);
    // The first's chat.wav alone: the others while it plays.
    let cues = samples(&l.take_cues());
    assert_eq!(cues, [alloc::format!("3 {} 1", seats::CHAT_SAMPLES[0])]);
}

#[test]
fn a_player_s_leaving_sounds_its_own_sample() {
    // E24 M8 T8b (`chat_message_leave` 0x553B60): playexit.wav, a line while it plays none.
    let (start, ..) = seated("chat-typing");
    let mut l = Loop::start(chat_rules(), &start).unwrap();
    let left = Said::Link(Linked::Left(1));
    l.hear(1, left.clone());
    l.hear(2, Said::Turn(0));
    (1..=2).for_each(|t| l.run(t, &[]).unwrap());
    assert_eq!(l.chat.shown(), [left, Said::Turn(0)]);
    let cues = samples(&l.take_cues());
    assert_eq!(cues, [alloc::format!("1 {} 1", seats::CHAT_SAMPLES[2])]);
}

#[test]
fn a_line_from_outside_known_from_the_start_shows_as_one_heard() {
    // E24 M8 T5c1: the window's headless check of its own run knows its lines from the start.
    let (mut start, ..) = seated("chat-typing");
    start.chat.heard = alloc::vec![(3, Said::Turn(1))];
    let mut l = Loop::start(chat_rules(), &start).unwrap();
    l.run(1, &[]).unwrap();
    l.run(2, &[]).unwrap();
    assert!(l.chat.shown().is_empty());
    l.run(3, &[]).unwrap();
    assert_eq!(l.chat.shown(), [Said::Turn(1)]);
}

#[test]
fn the_replay_gives_a_line_from_outside_again_when_it_runs_again() {
    let (start, ..) = seated("chat-typing");
    let mut replay = crate::replay::Replay::new(chat_rules(), &start, BTreeMap::new()).unwrap();
    replay.at(400).unwrap();
    replay.hear(300, &Said::Turn(1));
    replay.give(350, Action::Tab);
    assert!(!replay.chatting());
    replay.at(400).unwrap();
    assert!(replay.chatting());
    assert_eq!(replay.chat().len(), 1);
    replay.give(401, Action::Text('a'));
    replay.give(402, Action::BoxKey(Key::Ok));
    replay.at(500).unwrap();
    assert_eq!(replay.typed().len(), 1);
    assert_eq!(replay.chat().len(), 2);
}

#[test]
fn the_chat_a_battle_leaves_takes_the_map_s_place_at_its_hand_over() {
    // E24 M8 (design-m8 §8.55): a line on the map at 100; the battle handed over at 300 left it
    // and one of its own, drawn 5 s before by the map's clock, which stood still.
    let (start, ..) = seated("chat-typing");
    let mut replay = crate::replay::Replay::new(chat_rules(), &start, BTreeMap::new()).unwrap();
    replay.hear(100, &Said::Turn(1));
    replay.at(300).unwrap();
    let mut lines = replay.chat();
    assert_eq!(lines.len(), 1);
    lines.push(ChatLine {
        said: Said::Turn(2),
        drawn: Some(-4_700),
    });
    replay.chat_left(300, &lines);
    replay.hear(300, &Said::Turn(3));
    replay.at(600).unwrap();
    let said: Vec<Said> = replay.chat().into_iter().map(|l| l.said).collect();
    assert_eq!(said, [1, 2, 3].map(Said::Turn));
    assert_eq!(replay.map().drawn.chat.len(), 3, "drawn over the map");
    // Run again from before it, and from its start with what is known: the same.
    replay.give(350, Action::Tab);
    replay.at(600).unwrap();
    assert_eq!(replay.chat()[1].drawn, Some(-4_700));
    let start = Start {
        chat: ChatStart {
            heard: vec![(100, Said::Turn(1)), (300, Said::Turn(3))],
            left: vec![(300, lines)],
            ..start.chat.clone()
        },
        ..start
    };
    let mut again = crate::replay::Replay::new(chat_rules(), &start, BTreeMap::new()).unwrap();
    again.at(600).unwrap();
    assert_eq!(again.chat(), replay.chat());
}

#[test]
fn the_chat_edit_types_on_another_player_s_turn() {
    let mut l = waiting::waiting(&waiting::waiting_start());
    l.run(3, &[Action::Tab, Action::Text('a')]).unwrap();
    assert!(l.chatting());
    l.run(4, &[Action::BoxKey(Key::Ok)]).unwrap();
    assert_eq!(l.typed().len(), 1);
    // The idle step's redraws on another's turn show it (and a line another player said).
    l.hear(5, Said::Turn(1));
    for t in 5..=400 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.drawn.chat.len(), 2);
    // Closed, the chat's keys do nothing there either.
    l.run(5, &[Action::Text('b'), Action::Whisper(0)]).unwrap();
    assert_eq!(l.typed().len(), 1);
}
