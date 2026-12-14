//! The chat (E24 M8 T5b2c4a, `docs/epics/E24-design-m8.md` §8.29): a seat's line goes to the
//! connections that hold the other seats, a whisper to its player's alone, never back to its
//! sender; it changes nothing of the game, its journal or any record; a line from a connection
//! without a seat, or one that is no line, is answered to its sender alone.

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;

use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::GameSession;
use crate::wire::game::GameReject;
use crate::wire::{ClientMessage, Refusal, ServerMessage};

/// The connections: the seats' and one without a seat.
const RED: ConnId = ConnId(1);
const BLUE: ConnId = ConnId(2);
const NONE: ConnId = ConnId(3);

/// `Say` of `text`, to everyone or whispered to `to`.
fn say(to: Option<u8>, text: &str) -> ClientMessage {
    ClientMessage::Say {
        to,
        text: text.to_string(),
    }
}

/// `Said` from `from`.
fn said(from: u8, whisper: bool, text: &str) -> ServerMessage {
    ServerMessage::Said {
        from,
        whisper,
        text: text.to_string(),
    }
}

/// Every seat's record.
fn records(s: &GameSession<'_>) -> Vec<Option<String>> {
    (0..2).map(|p| s.record(PlayerId::new(p))).collect()
}

#[test]
fn a_line_goes_to_the_other_seats_a_whisper_to_one_and_nothing_changes() {
    let (rules, setup) = duel();
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    // Before the start (the scenario screen's chat): Red's seat alone held, Blue's line nobody's.
    send(&mut s, RED, join(0, None));
    assert!(!s.started());
    assert_eq!(send(&mut s, RED, say(None, "Anyone?")), []);
    send(&mut s, BLUE, join(1, None));
    assert!(s.started());
    s.drain_entries().for_each(drop);
    let (hash, before) = (s.state().state_hash(), records(&s));
    // To everyone: the other seat's connection alone, the sender's player named.
    let out = send(&mut s, RED, say(None, "Well met."));
    assert_eq!(out.len(), 1);
    assert_eq!(to(&out, BLUE), [said(0, false, "Well met.")]);
    // A whisper: the addressed seat's alone.
    let out = send(&mut s, BLUE, say(Some(0), "Ally?"));
    assert_eq!(out.len(), 1);
    assert_eq!(to(&out, RED), [said(1, true, "Ally?")]);
    // No number, no entry, no record, no change of the game.
    assert_eq!(s.drain_entries().count(), 0);
    assert_eq!((s.state().state_hash(), records(&s)), (hash, before));
    // A seat no connection holds hears nothing, nor later: a line is not kept for a re-take.
    s.disconnected(BLUE);
    assert_eq!(send(&mut s, RED, say(None, "Gone?")), []);
    assert_eq!(send(&mut s, RED, say(Some(1), "Gone?")), []);
    let back = send(&mut s, BLUE, join(1, Some(&token(PlayerId::new(1)))));
    assert!(
        !to(&back, BLUE)
            .iter()
            .any(|m| matches!(m, ServerMessage::Said { .. }))
    );
}

#[test]
fn a_line_out_of_place_is_answered_to_its_sender_alone() {
    let (rules, setup) = duel();
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    // A connection without a seat: no viewer, so numbered 0, as a command's.
    let unseated = ServerMessage::GameRejected {
        n: 0,
        seq: 0,
        code: GameReject::NotSeated {},
    };
    assert_eq!(to(&send(&mut s, NONE, say(None, "hi")), NONE), [unseated]);
    send(&mut s, RED, join(0, None));
    send(&mut s, BLUE, join(1, None));
    let bad = vec![ServerMessage::Refused {
        reason: Refusal::BadLine,
    }];
    // No line: empty, too long, a control character; a whisper to itself, to no player.
    let long = "x".repeat(127);
    for text in ["", long.as_str(), "a\nb"] {
        let out = send(&mut s, RED, say(None, text));
        assert_eq!((out.len(), to(&out, RED)), (1, bad.clone()));
    }
    for whom in [0, 2, 255] {
        let out = send(&mut s, RED, say(Some(whom), "hi"));
        assert_eq!((out.len(), to(&out, RED)), (1, bad.clone()));
    }
    // The longest line goes.
    let longest = "x".repeat(126);
    let out = send(&mut s, RED, say(None, &longest));
    assert_eq!(to(&out, BLUE), [said(0, false, &longest)]);
}
