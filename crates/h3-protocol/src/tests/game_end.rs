//! A whole game's end in its session (E16 M7 T2; GAM-END-007): the engine's `GameOver` ends a
//! game of connections; the lobby then lists it over, every command and a seat's `Pause` are
//! refused `GameOver`, its timers stop (a player whose clock ran told it stopped, nothing counted
//! or journaled after), and a seat's `FetchReplay` is answered `Replay` once the host published the
//! replay (`NotOver` before, `Unverified` once withheld; a connection without a seat
//! `NotSeated`), and its `FetchMap` the map's file published with it (E24 M8 T2c3b; `NoMapFile`
//! for a game published without one).

use std::string::String;
use std::vec::Vec;

use h3_contracts::PlayerId;

use super::game_seats::{MAP, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::{Allowance, Clock, CommandBounds, GameOptions, GameSession, Spectators};
use crate::wire::game::{GameClock, GameEvent, GameReject, Timer};
use crate::wire::{ClientMessage, Phase, ServerMessage};

const A: ConnId = ConnId(1);
const C: ConnId = ConnId(3);
const E: ConnId = ConnId(5);

/// Game 9 with a minute a turn, no checkpoints, every record unbounded.
const OPTIONS: GameOptions = GameOptions {
    game: 9,
    checkpoint_every: 0,
    record_bytes: usize::MAX,
    clock: Clock {
        turn_ms: Some(60_000),
        begin_ms: None,
        level_up_ms: None,
        battle: Some(Allowance {
            base_ms: 0,
            increment_ms: 0,
        }),
    },
    commands: CommandBounds::NONE,
    spectators: Spectators::NONE,
};

/// `FetchReplay` numbered `seq`.
const fn fetch(seq: u32) -> ClientMessage {
    ClientMessage::FetchReplay { seq }
}

/// `FetchMap` numbered `seq` (E24 M8 T2c3b).
const fn fetch_map(seq: u32) -> ClientMessage {
    ClientMessage::FetchMap { seq }
}

/// `told` is `GameRejected` of `seq` with `code` alone, numbered.
fn rejected(told: &[ServerMessage], seq: u32, code: GameReject) {
    assert!(
        matches!(
            told,
            [ServerMessage::GameRejected { n, seq: s, code: c }] if *n > 0 && *s == seq && *c == code
        ),
        "{told:?}"
    );
}

#[test]
fn a_game_of_connections_ends_refuses_on_and_gives_its_seats_its_replay() {
    let (rules, setup) = duel();
    // The duel's players start without a town: the eighth day defeats them (GAM-END-002).
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    s.elapse(0, &mut Vec::new());
    let conns = [C, A];
    for (player, conn) in (0..).zip(conns) {
        send(&mut s, conn, join(player, None));
    }
    assert_eq!(s.phase(), Phase::Running);
    // Before the end: `NotOver`, a rejection of the seat's, numbered.
    rejected(
        &to(&send(&mut s, C, fetch(1)), C),
        1,
        GameReject::NotOver {},
    );
    rejected(
        &to(&send(&mut s, A, fetch_map(1)), A),
        1,
        GameReject::NotOver {},
    );
    // Every acting seat ends its turn until the game is over.
    let mut seqs = [1, 1];
    let mut last = Vec::new();
    while !s.over() {
        let player = s.state().turn_group()[0];
        let k = player.index();
        seqs[k] += 1;
        last = send(&mut s, conns[k], end_turn(seqs[k]));
        assert!(s.state().day() <= 8, "the game did not end");
    }
    assert!(s.state().result().is_some());
    // Both seats heard the end among the last command's events; the one whose clock ran was then
    // told it stopped (a defeated player's turn has no timer left to show).
    let mut told_clocks = 0;
    for conn in conns {
        let told = to(&last, conn);
        let ended = told.iter().any(|m| {
            matches!(m, ServerMessage::GameEvents { events, .. }
                if events.iter().any(|e| matches!(e, GameEvent::GameOver { .. })))
        });
        assert!(ended, "{told:?}");
        let clock = told.iter().rev().find_map(|m| match m {
            ServerMessage::GameClock { clock, .. } => Some(*clock),
            _ => None,
        });
        let stopped = |c: GameClock| c.turn.is_none_or(|t: Timer| !t.running) && !c.waits;
        assert!(clock.is_none_or(stopped), "{clock:?}");
        told_clocks += usize::from(clock.is_some());
    }
    assert!(told_clocks > 0);
    s.drain_entries().for_each(drop);
    // The lobby lists it over; its sweep never pauses it.
    assert_eq!(s.phase(), Phase::Over);
    assert!(!s.suspend(&mut Vec::new()));
    // Its timers stop: no deadline, nothing counted or journaled however long it waits, and the
    // system acts no more.
    assert_eq!(s.deadline(), None);
    let mut frames = Vec::new();
    s.elapse(3_600_000, &mut frames);
    assert!(frames.is_empty(), "{frames:?}");
    assert_eq!(s.drain_entries().count(), 0);
    // Every command and the host's pause are refused, the engine's `GameOver`.
    let player = s
        .state()
        .turn_group()
        .first()
        .copied()
        .unwrap_or(PlayerId::new(0));
    let (conn, seq) = (conns[player.index()], seqs[player.index()] + 1);
    rejected(
        &to(&send(&mut s, conn, end_turn(seq)), conn),
        seq,
        GameReject::GameOver {},
    );
    rejected(
        &to(&send(&mut s, C, ClientMessage::Pause { seq: 40 }), C),
        40,
        GameReject::GameOver {},
    );
    assert_eq!(s.drain_entries().count(), 0);
    // Over but not yet verified by its host: still `NotOver`.
    rejected(
        &to(&send(&mut s, C, fetch(41)), C),
        41,
        GameReject::NotOver {},
    );
    rejected(
        &to(&send(&mut s, C, fetch_map(41)), C),
        41,
        GameReject::NotOver {},
    );
    // Withheld: `Unverified`, the map's too.
    s.withhold_replay();
    rejected(
        &to(&send(&mut s, A, fetch(42)), A),
        42,
        GameReject::Unverified {},
    );
    rejected(
        &to(&send(&mut s, A, fetch_map(42)), A),
        42,
        GameReject::Unverified {},
    );
    // Held back for a save of it (E24 M8, v167): `SaveKept`.
    s.hold_replay();
    for ask in [fetch(42), fetch_map(42)] {
        rejected(&to(&send(&mut s, A, ask), A), 42, GameReject::SaveKept {});
    }
    // Published without a map (a shipped map's, an offer's game): `NoMapFile`.
    let text = String::from("# the replay");
    s.publish_replay(text.clone(), None);
    rejected(
        &to(&send(&mut s, C, fetch_map(42)), C),
        42,
        GameReject::NoMapFile {},
    );
    // Published with a host's custom map: each seat's answer carries the number of its last
    // message and takes none, as the replay's.
    let map = crate::upload::encode(b"a map's file");
    s.publish_replay(text.clone(), Some(map.clone()));
    for (conn, seq) in [(C, 47), (A, 48)] {
        let told = to(&send(&mut s, conn, fetch_map(seq)), conn);
        let [ServerMessage::MapFile { n, seq: s_, data }] = &told[..] else {
            panic!("{told:?}");
        };
        assert_eq!((*s_, data), (seq, &map));
        let record = s.record(PlayerId::new(u8::from(conn == A))).unwrap();
        assert_eq!(usize::try_from(*n).unwrap(), record.lines().count() - 1);
    }
    // Published: each seat's answer carries the number of its last message and takes none.
    for (conn, seq) in [(C, 43), (A, 44), (A, 45)] {
        let told = to(&send(&mut s, conn, fetch(seq)), conn);
        let [ServerMessage::Replay { n, seq: s_, replay }] = &told[..] else {
            panic!("{told:?}");
        };
        assert_eq!((*s_, replay), (seq, &text));
        let record = s.record(PlayerId::new(u8::from(conn == A))).unwrap();
        assert_eq!(usize::try_from(*n).unwrap(), record.lines().count() - 1);
    }
    // A connection without a seat: `NotSeated`, unnumbered, for the replay and the map alike.
    for ask in [fetch(46), fetch_map(46)] {
        let told = to(&send(&mut s, E, ask), E);
        assert!(
            matches!(
                &told[..],
                [ServerMessage::GameRejected {
                    n: 0,
                    seq: 46,
                    code: GameReject::NotSeated {}
                }]
            ),
            "{told:?}"
        );
    }
}
