//! A turn's timer that waits for its player's word (E24 M8 T10, v163; MCL-Q168 (b), MCL-Q167 (a)):
//! `TurnBegun` starts it, whose day must be the running turn's; so does the seat's first accepted
//! command of the turn, never a setting; without either it runs after the wait's bound; the wait
//! is journaled (its time as any timer's, the word as an entry), so that a restore keeps it; a
//! connection without a seat is told so.

use std::vec::Vec;

use h3_contracts::PlayerId;

use super::game_seats::{MAP, join, send, token};
use super::game_session::duel;
use crate::codec;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::{
    Began, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameRestoreError,
    GameSession, Spectators,
};
use crate::wire::game::{GameClock, GameCommand, GameReject, Timer};
use crate::wire::{ClientMessage, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

/// A minute a turn, which waits 15 s for its word.
const OPTIONS: GameOptions = GameOptions {
    game: 9,
    checkpoint_every: 0,
    record_bytes: usize::MAX,
    clock: Clock {
        turn_ms: Some(60_000),
        begin_ms: Some(Clock::BEGIN_MS),
        ..Clock::UNLIMITED
    },
    commands: CommandBounds::NONE,
    spectators: Spectators::NONE,
};

const fn conn(player: u8) -> ConnId {
    ConnId(300 + player as u64)
}

/// The duel map's game hosted for connections, both seats taken, the clock read first at 0.
fn started() -> GameSession<'static> {
    let (rules, setup) = duel();
    let manifest = manifest(rules, MAP);
    let mut s = GameSession::new(rules, &setup, 1, manifest, OPTIONS, token).unwrap();
    for player in 0..2 {
        send(&mut s, conn(player), join(player, None));
    }
    assert!(s.started());
    s.elapse(0, &mut Vec::new());
    s
}

/// `conn`'s word that its screen begins the turn of `day`; the clocks it was told.
fn begun(s: &mut GameSession<'_>, player: u8, day: u32) -> Vec<GameClock> {
    let out = send(s, conn(player), ClientMessage::TurnBegun { day });
    out.iter()
        .map(|o| {
            assert_eq!(o.to, conn(player));
            clock(&o.frame).expect("a clock alone")
        })
        .collect()
}

fn clock(frame: &str) -> Option<GameClock> {
    match codec::decode_server(frame.as_bytes(), usize::MAX).unwrap() {
        ServerMessage::GameClock { clock, .. } => Some(clock),
        _ => None,
    }
}

/// The last clock `player` was told in `frames`.
fn last(frames: &[GameOutbound], player: PlayerId) -> Option<GameClock> {
    let told = frames.iter().filter(|o| o.to == player);
    told.filter_map(|o| clock(&o.frame)).next_back()
}

/// The last clock of `player`'s record.
fn view(s: &GameSession<'_>, player: PlayerId) -> GameClock {
    let record = s.record(player).unwrap();
    record.lines().skip(1).filter_map(clock).last().unwrap()
}

/// A turn's timer alone, running or waiting for its word.
fn turn(left_ms: u32, begins: bool) -> GameClock {
    GameClock {
        turn: Some(Timer {
            left_ms,
            running: !begins,
        }),
        begins,
        ..GameClock::default()
    }
}

/// The running player's End Turn, numbered `seq`.
fn end_turn(s: &mut GameSession<'_>, player: u8, seq: u32) {
    let command = GameCommand::EndTurn {};
    send(s, conn(player), ClientMessage::GameCommand { seq, command });
}

fn entries(s: &mut GameSession<'_>) -> Vec<GameEntry> {
    s.drain_entries().collect()
}

#[test]
fn a_turns_timer_starts_at_its_players_word() {
    let mut s = started();
    assert_eq!(view(&s, P0), turn(60_000, true));
    entries(&mut s);
    let mut out = Vec::new();
    s.elapse(9_000, &mut out);
    assert_eq!(s.deadline(), Some(15_000));
    // Another day's word is none of this turn's, nor another player's.
    assert_eq!(begun(&mut s, 0, 2), []);
    assert_eq!(begun(&mut s, 1, 1), []);
    assert_eq!(entries(&mut s), []);
    // The word: the wait's time journaled, then the word; the whole turn's time runs from now.
    assert_eq!(begun(&mut s, 0, 1), [turn(60_000, false)]);
    assert_eq!(
        entries(&mut s),
        [GameEntry::Elapsed(9_000), GameEntry::Begun(P0, Began::Turn)]
    );
    // Said again (a seat that came back), nothing.
    s.elapse(29_000, &mut out);
    assert_eq!(begun(&mut s, 0, 1), []);
    s.elapse(68_999, &mut out);
    assert!(s.state().is_acting(P0));
    s.elapse(69_000, &mut out);
    assert!(s.state().is_acting(P1));
    // The next player's own wait.
    assert_eq!(last(&out, P1), Some(turn(60_000, true)));
    assert_eq!(last(&out, P0), Some(GameClock::default()));
}

#[test]
fn without_a_word_the_timer_starts_after_its_bound() {
    let mut s = started();
    entries(&mut s);
    let mut out = Vec::new();
    s.elapse(14_999, &mut out);
    assert!(out.is_empty());
    s.elapse(15_000, &mut out);
    assert_eq!(last(&out, P0), Some(turn(60_000, false)));
    assert_eq!(entries(&mut s), [GameEntry::Elapsed(15_000)]);
    // Too late: it runs.
    assert_eq!(begun(&mut s, 0, 1), []);
    s.elapse(75_000, &mut out);
    assert!(s.state().is_acting(P1));
}

#[test]
fn a_command_begins_its_players_turn_and_a_setting_does_not() {
    let mut s = started();
    let mut out = Vec::new();
    s.elapse(5_000, &mut out);
    let set = GameCommand::QuickCombat { on: true };
    let set = ClientMessage::GameCommand {
        seq: 1,
        command: set,
    };
    send(&mut s, conn(0), set);
    assert_eq!(view(&s, P0), turn(60_000, true));
    // A refused command neither.
    end_turn(&mut s, 1, 1);
    assert!(s.state().is_acting(P0));
    assert_eq!(view(&s, P0), turn(60_000, true));
    // Its hero's move does.
    let answer = s.query(P0, crate::wire::game::GameQuery::Moves { hero: 0 });
    let Ok(crate::wire::game::GameAnswer::Moves {
        moves: Some(moves), ..
    }) = answer
    else {
        panic!("{answer:?}")
    };
    let (to, _) = moves.tiles()[0];
    let command = GameCommand::Adventure {
        command: crate::wire::game::AdventureCommand::MoveHero {
            hero: 0,
            path: moves.path(to).unwrap(),
        },
    };
    send(
        &mut s,
        conn(0),
        ClientMessage::GameCommand { seq: 2, command },
    );
    assert_eq!(view(&s, P0), turn(60_000, false));
    // Its End Turn begins no turn of its own: the next day's waits again.
    end_turn(&mut s, 0, 3);
    end_turn(&mut s, 1, 2);
    assert!(s.state().is_acting(P0));
    assert_eq!(view(&s, P0), turn(60_000, true));
}

#[test]
fn a_restore_keeps_the_wait_and_the_word() {
    let (rules, setup) = duel();
    let mut s = started();
    let mut out = Vec::new();
    s.elapse(6_000, &mut out);
    s.flush_time();
    let mut journal = entries(&mut s);
    let reopen = |entries: &[GameEntry]| {
        let manifest = manifest(rules, MAP);
        GameSession::reopen(rules, &setup, 1, manifest, OPTIONS, token, entries)
    };
    let mut r = reopen(&journal).unwrap();
    r.elapse(1_000_000, &mut out);
    assert_eq!(r.deadline(), None, "nobody there: it stands");
    // Somebody back, 9 s of the wait are left.
    send(&mut r, conn(1), join(1, Some(&token(P1))));
    assert_eq!(r.deadline(), Some(1_009_000));
    assert_eq!(view(&r, P0), turn(60_000, true));
    begun(&mut s, 0, 1);
    journal.extend(entries(&mut s));
    assert_eq!(journal.last(), Some(&GameEntry::Begun(P0, Began::Turn)));
    let mut r = reopen(&journal).unwrap();
    send(&mut r, conn(1), join(1, Some(&token(P1))));
    r.elapse(1_000_000, &mut out);
    assert_eq!(view(&r, P0), turn(60_000, false));
    // A player the game does not have: another game's journal.
    journal.push(GameEntry::Begun(PlayerId::new(7), Began::Turn));
    let at = journal.len() - 1;
    assert_eq!(
        reopen(&journal).err(),
        Some(GameRestoreError::Diverged { at })
    );
}

#[test]
fn a_word_of_no_seat_is_told_so_and_one_in_a_paused_game_is_nothing() {
    let mut s = started();
    let out = send(&mut s, ConnId(7), ClientMessage::TurnBegun { day: 1 });
    let told = codec::decode_server(out[0].frame.as_bytes(), usize::MAX).unwrap();
    let code = GameReject::NotSeated {};
    assert_eq!(told, ServerMessage::GameRejected { n: 0, seq: 0, code });
    // A game that never began: nothing to begin.
    let (rules, setup) = duel();
    let manifest = manifest(rules, MAP);
    let mut waiting = GameSession::new(rules, &setup, 1, manifest, OPTIONS, token).unwrap();
    send(&mut waiting, conn(0), join(0, None));
    assert_eq!(begun(&mut waiting, 0, 1), []);
}
