//! A whole game's command numbers and its journal of seats (E16 M5 T8b): a resend applies nothing and
//! is answered as the first time while its seat keeps that answer, else `Stale`, and a rejected
//! command takes no number; a game of connections reopens from its journal with its seats taken,
//! none held, its numbers kept, one from before v167 with its pauses too; a seat downloads its
//! record (E16 M5 T9b); a game nobody is in whose host keeps no save is over (E24 M8, v167).

use std::string::ToString;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{Actor, EndReason, GameCommand as Engine, GameSetup, SystemCommand};

use super::game_seats::{MAP, OPTIONS, end_turn, join, joined_after, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::{GameEntry, GameRestoreError, GameSession, KEPT_ANSWERS};
use crate::wire::game::{GameCommand, GameReject};
use crate::wire::{ClientMessage, Phase, Refusal, ServerMessage};

const A: ConnId = ConnId(1);
const C: ConnId = ConnId(3);
const D: ConnId = ConnId(4);
const E: ConnId = ConnId(5);

/// The duel's other player.
fn other(player: PlayerId) -> PlayerId {
    PlayerId::new(u8::from(player.raw() == 0))
}

/// Whether `told` starts with `GameAccepted` of `EndTurn` numbered `seq`.
fn accepted(told: &[ServerMessage], seq: u32) -> bool {
    matches!(
        told,
        [ServerMessage::GameAccepted { seq: s, command: GameCommand::EndTurn {}, .. }, ..]
            if *s == seq
    )
}

/// Whether `told` is `GameRejected` of `seq` with `code` alone.
fn rejected(told: &[ServerMessage], seq: u32, code: GameReject) -> bool {
    matches!(
        told,
        [ServerMessage::GameRejected { seq: s, code: c, .. }] if *s == seq && *c == code
    )
}

/// `Refused` with `reason`, alone.
fn refused(reason: Refusal) -> Vec<ServerMessage> {
    std::vec![ServerMessage::Refused { reason }]
}

#[test]
fn a_resend_applies_nothing_and_is_answered_as_the_first_time() {
    let (rules, setup) = duel();
    // The duel's players start without a town and the rounds below pass day 8: the fixtures'
    // switch (E10 decision 26), a game of connections reopened endless from no entry.
    let mut s =
        GameSession::reopen_endless(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token, &[])
            .unwrap();
    let acting = s.state().turn_group()[0];
    let waiting = other(acting);
    send(&mut s, C, join(acting.raw(), None));
    send(&mut s, A, join(waiting.raw(), None));
    assert!(s.started());
    assert!(s.drain_entries().count() > 0);
    // A command numbered 5: accepted and journaled with its number.
    assert!(accepted(&to(&send(&mut s, C, end_turn(5)), C), 5));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(entries, [GameEntry::Numbered(acting, 5, Engine::EndTurn)]);
    let hash = s.state().state_hash();
    // Sent again, as a client resends after a reconnect: nothing applied, nothing journaled, its
    // seat alone answered as the first time, numbered on.
    let out = send(&mut s, C, end_turn(5));
    assert!(out.iter().all(|o| o.to == C));
    assert!(matches!(
        to(&out, C)[..],
        [ServerMessage::GameAccepted {
            seq: 5,
            command: GameCommand::EndTurn {},
            ..
        }]
    ));
    assert_eq!(s.state().state_hash(), hash);
    assert_eq!(s.drain_entries().count(), 0);
    // A number below the last that no accepted command took (a gap) has no answer kept: stale.
    let stale = GameReject::Stale {};
    assert!(rejected(&to(&send(&mut s, C, end_turn(3)), C), 3, stale));
    // A rejected command takes no number: 6 out of its turn is the engine's rejection, then 6 in
    // its turn is accepted.
    let out = send(&mut s, C, end_turn(6));
    assert!(matches!(
        to(&out, C)[..],
        [ServerMessage::GameRejected {
            seq: 6,
            code: GameReject::NotYourTurn { .. },
            ..
        }]
    ));
    assert_eq!(s.state().state_hash(), hash);
    assert!(accepted(&to(&send(&mut s, A, end_turn(1)), A), 1));
    assert!(accepted(&to(&send(&mut s, C, end_turn(6)), C), 6));
    // A seat keeps its last `KEPT_ANSWERS` answers: an older command's resend is stale.
    for round in 0..u32::try_from(KEPT_ANSWERS).unwrap() {
        assert!(accepted(
            &to(&send(&mut s, A, end_turn(2 + round)), A),
            2 + round
        ));
        assert!(accepted(
            &to(&send(&mut s, C, end_turn(7 + round)), C),
            7 + round
        ));
    }
    let hash = s.state().state_hash();
    assert!(rejected(&to(&send(&mut s, C, end_turn(6)), C), 6, stale));
    let out = send(&mut s, C, end_turn(7));
    assert!(matches!(
        to(&out, C)[..],
        [ServerMessage::GameAccepted { seq: 7, .. }]
    ));
    assert_eq!(s.state().state_hash(), hash);
}

#[test]
fn a_game_of_connections_reopens_with_its_seats_taken_and_its_numbers_kept() {
    let (rules, setup) = duel();
    let host = || GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token);
    let mut s = host().unwrap();
    let acting = s.state().turn_group()[0];
    let waiting = other(acting);
    // The account's seat first (the host's), the anonymous one second; a command of each.
    s.logged_in(A, "ann".to_string());
    send(&mut s, A, join(acting.raw(), None));
    send(&mut s, C, join(waiting.raw(), None));
    assert!(accepted(&to(&send(&mut s, A, end_turn(4)), A), 4));
    assert!(accepted(&to(&send(&mut s, C, end_turn(1)), C), 1));
    let mut entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(
        entries,
        [
            GameEntry::TakenBy(acting, "ann".to_string()),
            GameEntry::Taken(waiting),
            GameEntry::Started,
            GameEntry::Numbered(acting, 4, Engine::EndTurn),
            GameEntry::Numbered(waiting, 1, Engine::EndTurn),
        ]
    );
    // As a server before v167 kept it: its host's pause, a seat's join, the pause again.
    entries.insert(4, GameEntry::Paused);
    entries.insert(5, GameEntry::Resumed);
    let ran = entries.clone();
    entries.push(GameEntry::Paused);
    // Reopened: the same game, said to have paused, no entry lacking; each player's record begins
    // again with its snapshot, told to nobody.
    let reopen = |entries: &[GameEntry]| {
        GameSession::reopen(
            rules,
            &setup,
            3,
            manifest(rules, MAP),
            OPTIONS,
            token,
            entries,
        )
    };
    assert!(!reopen(&ran).unwrap().paused());
    let mut back = reopen(&entries).unwrap();
    assert!(back.started() && back.paused());
    assert_eq!(back.phase(), Phase::Running);
    assert_eq!(back.state().state_hash(), s.state().state_hash());
    assert_eq!(back.drain_entries().count(), 0);
    assert!(back.record(acting).unwrap().lines().count() >= 2);
    // No seat held: the account's is re-taken by its account alone, the anonymous one with its
    // token.
    let taken = refused(Refusal::SeatTaken);
    let by_token = join(acting.raw(), Some(&token(acting)));
    assert_eq!(to(&send(&mut back, D, by_token), D), taken);
    back.logged_in(D, "ann".to_string());
    let out = send(&mut back, D, join(acting.raw(), None));
    assert_eq!(
        to(&out, D)[0],
        joined_after(&back, acting.raw(), None, Some(4))
    );
    assert_eq!(back.drain_entries().count(), 0);
    assert_eq!(to(&send(&mut back, E, join(waiting.raw(), None)), E), taken);
    let out = send(&mut back, E, join(waiting.raw(), Some(&token(waiting))));
    let rejoined = joined_after(&back, waiting.raw(), Some(token(waiting)), Some(1));
    assert_eq!(to(&out, E)[0], rejoined);
    // The numbers survived the restart: a resend applies nothing, answered as the first time.
    let hash = back.state().state_hash();
    let out = send(&mut back, E, end_turn(1));
    assert!(matches!(
        to(&out, E)[..],
        [ServerMessage::GameAccepted { seq: 1, .. }]
    ));
    assert_eq!(back.state().state_hash(), hash);
    // A game that never started reopens unstarted, its seat taken: it starts when both are held.
    let mut early = host().unwrap();
    send(&mut early, A, join(0, None));
    let entries: Vec<GameEntry> = early.drain_entries().collect();
    let mut back = reopen(&entries).unwrap();
    assert!(!back.started() && !back.paused());
    assert_eq!(to(&send(&mut back, C, join(0, None)), C), taken);
    send(&mut back, C, join(1, None));
    assert!(!back.started());
    send(&mut back, A, join(0, Some(&token(PlayerId::new(0)))));
    assert!(back.started());
    // In-process, the host holds every seat: a journal of seats is not its game.
    let mut out = Vec::new();
    let restored = GameSession::restore(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        &entries,
        &mut out,
    );
    assert!(matches!(restored, Err(GameRestoreError::Diverged { .. })));
    // A seat's numbered command re-runs in-process as its player's: the host vouches for it.
    let numbered = [GameEntry::Numbered(acting, 4, Engine::EndTurn)];
    let restored = GameSession::restore(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        &numbered,
        &mut out,
    )
    .unwrap();
    let mut twin = GameSession::start(rules, &setup, 3, manifest(rules, MAP), OPTIONS, &mut out);
    let twin = twin.as_mut().unwrap();
    twin.play(acting, 4, GameCommand::EndTurn {}, &mut out)
        .unwrap();
    assert_eq!(restored.state().state_hash(), twin.state().state_hash());
    // A setup that starts no game reopens none.
    let none = GameSetup {
        difficulty: 200,
        ..setup.clone()
    };
    let hosted = GameSession::reopen(
        rules,
        &none,
        3,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &entries,
    );
    assert!(matches!(hosted, Err(GameRestoreError::Setup(_))));
    // A journal the game rejects reopens none: the waiting player's turn ended out of its turn.
    let out_of_turn = [GameEntry::Numbered(waiting, 1, Engine::EndTurn)];
    let hosted = reopen(&out_of_turn);
    assert!(matches!(
        hosted,
        Err(GameRestoreError::Rejected { at: 0, .. })
    ));
}

#[test]
fn a_game_nobody_is_in_is_over_where_its_host_says_so_and_a_seat_downloads_its_record() {
    let (rules, setup) = duel();
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    let acting = s.state().turn_group()[0];
    let waiting = other(acting);
    let mut out = Vec::new();
    // Not a waiting game, nor a running one whose seat a connection holds.
    s.forsaken(&mut out);
    send(&mut s, A, join(waiting.raw(), None));
    send(&mut s, C, join(acting.raw(), None));
    assert!(s.started());
    s.disconnected(A);
    drop(s.drain_entries());
    s.forsaken(&mut out);
    assert!(out.is_empty() && s.drain_entries().count() == 0);
    // A seat's record: its header and its messages, the number of its last; none without a seat.
    let fetch = |seq| ClientMessage::FetchRecord { seq };
    let record = s.record(acting).unwrap();
    assert!(record.lines().count() > 1);
    assert!(matches!(
        &to(&send(&mut s, C, fetch(4)), C)[..],
        [ServerMessage::Record { n, seq: 4, record: r }] if *n > 0 && *r == record
    ));
    assert!(rejected(
        &to(&send(&mut s, D, fetch(5)), D),
        5,
        GameReject::NotSeated {}
    ));
    // Every seat empty: each human handed over, the last one ends the game, told to nobody; a seat
    // that comes back finds its end.
    s.disconnected(C);
    s.forsaken(&mut out);
    assert!(out.is_empty() && s.over() && s.awaited());
    let handed = [0, 1].map(|player| {
        let player = PlayerId::new(player);
        let command = Engine::System(SystemCommand::HandOver { player });
        GameEntry::Command(Actor::System, command)
    });
    assert_eq!(s.drain_entries().collect::<Vec<_>>(), handed);
    assert_eq!(s.state().result().unwrap().why, EndReason::NoHumanLeft);
    s.forsaken(&mut out);
    assert_eq!(s.drain_entries().count(), 0);
}

/// E10 T4, decision 26: the fixtures' switch through the session. A game of connections reopened
/// endless from its journal is the endless game (the flag is in the state's hash, so its journal's
/// checkpoints are the endless game's), started or not; a setup that starts no game reopens none.
#[test]
fn a_journal_reopens_its_game_endless_for_the_fixtures() {
    let (rules, setup) = duel();
    let host = || GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token);
    let reopen = |setup: &GameSetup, entries: &[GameEntry]| {
        GameSession::reopen_endless(
            rules,
            setup,
            3,
            manifest(rules, MAP),
            OPTIONS,
            token,
            entries,
        )
    };
    let mut early = host().unwrap();
    send(&mut early, A, join(0, None));
    let unstarted: Vec<GameEntry> = early.drain_entries().collect();
    send(&mut early, C, join(1, None));
    assert!(early.started() && !early.state().is_endless());
    let started: Vec<GameEntry> = unstarted
        .iter()
        .cloned()
        .chain(early.drain_entries())
        .collect();
    let endless = early.state().clone().endless().state_hash();
    for (entries, on) in [(&unstarted, false), (&started, true)] {
        let back = reopen(&setup, entries).unwrap();
        assert_eq!(back.started(), on);
        assert!(back.state().is_endless());
        assert_eq!(back.state().state_hash(), endless);
    }
    let none = GameSetup {
        difficulty: 200,
        ..setup.clone()
    };
    assert!(matches!(
        reopen(&none, &started),
        Err(GameRestoreError::Setup(_))
    ));
}
