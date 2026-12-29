//! A whole game that goes on from a save (E24 M8, the second look, v168;
//! `docs/epics/E24-design-m8.md` §8.63): the saved game's commands re-run, then made its new
//! players': whoever held a colour, every seat is free and the game waits for its humans; a colour
//! nobody took is the computer's and a computer's can be taken, never leaving the game without a
//! human between; who had lost stays out; every timer from its start; its journal an ordinary one.

use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommandError, GameRuleset, GameSetup, SystemCommand};
use proptest::prelude::*;

use super::game_fold::one;
use super::game_presence::{conn, doomed, hosted, three};
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::map::game::{command, manifest};
use crate::session::ConnId;
use crate::session::game::{Allowance, Clock, GameEntry, GameOptions, GameSession};
use crate::wire::game::GameReject;
use crate::wire::{ClientMessage, Phase, Refusal, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);
const P2: PlayerId = PlayerId::new(2);

/// A minute a turn, waiting for its player's word, and 30 s a side in a battle between players.
const TIMED: GameOptions = GameOptions {
    checkpoint_every: 2,
    clock: Clock {
        turn_ms: Some(60_000),
        begin_ms: Some(5_000),
        level_up_ms: Some(20_000),
        battle: Some(Allowance {
            base_ms: 30_000,
            increment_ms: 5_000,
        }),
    },
    ..OPTIONS
};

/// What a loaded game takes of a journal's `entries`, as its host does: the commands, the hashes and
/// the memories.
fn carried(entries: &[GameEntry]) -> Vec<GameEntry> {
    let carries = |entry: &&GameEntry| {
        matches!(
            entry,
            GameEntry::Command(..)
                | GameEntry::Numbered(..)
                | GameEntry::Checkpoint(_)
                | GameEntry::Memory(..)
        )
    };
    entries.iter().filter(carries).cloned().collect()
}

/// The game `entries` hold up to there, hosted as another's save under `options`: its lines re-run,
/// no player's yet.
fn from_save<'r>(
    (rules, setup, seed): (&'r GameRuleset, &GameSetup, u64),
    options: GameOptions,
    entries: &[GameEntry],
) -> GameSession<'r> {
    let manifest = manifest(rules, MAP);
    let s = GameSession::new(rules, setup, seed, manifest, options, |p| {
        token(p).to_uppercase()
    });
    s.unwrap().reopened(&carried(entries)).unwrap()
}

/// The system's commands among `entries`, in order.
fn given(entries: &[GameEntry]) -> Vec<SystemCommand> {
    let given = |entry: &GameEntry| match entry {
        GameEntry::Command(Actor::System, h3_game::GameCommand::System(command)) => Some(*command),
        _ => None,
    };
    entries.iter().filter_map(given).collect()
}

/// Connection `who` takes `player`'s seat.
fn sits(s: &mut GameSession<'_>, who: ConnId, player: u8) -> Vec<ServerMessage> {
    to(&send(s, who, join(player, None)), who)
}

/// Whether `told` holds a turn.
fn turns(told: &[ServerMessage]) -> bool {
    told.iter()
        .any(|m| matches!(m, ServerMessage::GameTurn { .. }))
}

#[test]
fn a_loaded_game_waits_for_its_humans_and_goes_on_where_it_was_saved() {
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), TIMED, Some(9_000), &[0, 1]);
    s.elapse(7_000, &mut Vec::new());
    let first = s.state().turn_group()[0];
    let other = PlayerId::new(1 - first.raw());
    send(&mut s, conn(first.raw()), end_turn(4));
    // Time counted, a seat away: none of it is the save's.
    s.elapse(29_000, &mut Vec::new());
    s.disconnected(conn(first.raw()));
    s.elapse(33_000, &mut Vec::new());
    s.flush_time();
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let hash = s.state().state_hash();
    let saved = from_save((rules, &setup, 1), TIMED, &journal);
    assert_eq!(saved.state().state_hash(), hash);
    let mut n = saved.loaded(&[P0, P1]).unwrap();
    assert_eq!(
        n.state().state_hash(),
        hash,
        "the same humans: the same game"
    );
    // Every seat free, whoever held it: nothing runs until both are held.
    assert_eq!((n.phase(), n.open_seats()), (Phase::Waiting, vec![0, 1]));
    n.elapse(0, &mut Vec::new());
    n.elapse(90_000, &mut Vec::new());
    assert_eq!(n.deadline(), None);
    let made: Vec<GameEntry> = n.drain_entries().collect();
    assert_eq!(made, [GameEntry::Loaded]);
    // The old seat's token opens nothing here.
    let out = send(&mut n, conn(0), join(0, Some(&token(P0))));
    let reason = Refusal::BadToken;
    assert_eq!(to(&out, conn(0)), [ServerMessage::Refused { reason }]);
    // The first to sit hosts it; nobody acts before the last is there.
    let seated = sits(&mut n, conn(5), other.raw());
    assert!(
        matches!(&seated[0], ServerMessage::GameJoined { last: None, .. }),
        "{seated:?}"
    );
    assert!(!turns(&seated));
    let out = send(&mut n, conn(5), end_turn(1));
    let not_started = |m: &ServerMessage| {
        matches!(
            m,
            ServerMessage::GameRejected {
                code: GameReject::NotStarted {},
                ..
            }
        )
    };
    assert!(to(&out, conn(5)).iter().any(not_started));
    let out = send(&mut n, conn(6), join(first.raw(), None));
    assert_eq!(n.phase(), Phase::Running);
    // No first day's events again; the player in turn is the save's, its time whole.
    let told = to(&out, conn(5));
    assert!(turns(&told) && !turns(&to(&out, conn(6))));
    let day1 = |m: &ServerMessage| matches!(m, ServerMessage::GameStartEvents { .. });
    assert!(!told.iter().chain(&to(&out, conn(6))).any(day1));
    assert_eq!(n.deadline(), Some(90_000 + 5_000));
    let clock = |m: &ServerMessage| match m {
        ServerMessage::GameClock { clock, .. } => Some((clock.turn?.left_ms, clock.begins)),
        _ => None,
    };
    let clocks: Vec<_> = seated.iter().chain(&told).filter_map(clock).collect();
    assert_eq!(clocks, [(60_000, true)]);
    // Its numbers begin again.
    let out = send(&mut n, conn(5), end_turn(1));
    let accepted = |m: &ServerMessage| matches!(m, ServerMessage::GameAccepted { seq: 1, .. });
    assert!(to(&out, conn(5)).iter().any(accepted));
    // Its journal is an ordinary one: reopened, the same game with its own seats taken.
    let mut whole = carried(&journal);
    whole.extend(made);
    whole.extend(n.drain_entries());
    let taken = whole.iter().filter(|e| matches!(e, GameEntry::Taken(_)));
    assert_eq!(taken.count(), 2);
    let again = GameSession::new(rules, &setup, 1, manifest(rules, MAP), TIMED, token);
    let again = again.unwrap().reopened(&whole).unwrap();
    assert_eq!(again.state().state_hash(), n.state().state_hash());
    assert_eq!(
        (again.phase(), again.open_seats()),
        (Phase::Running, vec![])
    );
}

#[test]
fn a_game_hosted_again_tells_the_last_round_into_its_records() {
    // E24 L8 (the review's R-l8-1): a server's restarted game, and one going on from a save, keep
    // for each player what the others did since its last turn, as the original's save keeps its turn
    // records; the game the same as re-run without a word.
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), OPTIONS, None, &[0, 1]);
    let new = || {
        let s = GameSession::new(rules, &setup, 1, manifest(rules, MAP), OPTIONS, token);
        s.unwrap()
    };
    let lines = |s: &GameSession<'_>, player| {
        let record = s.record(player).unwrap();
        let ends = record.matches("TurnEnded").count();
        let first = record.lines().nth(1).map(|l| l.contains("GameSnapshot"));
        (first, ends)
    };
    // Never started, or its first turn running: the game as it stands.
    let mut journal: Vec<GameEntry> = s.drain_entries().collect();
    let waiting = new().reopened_told(&journal[..1]).unwrap();
    assert_eq!(
        (waiting.phase(), lines(&waiting, P0)),
        (Phase::Waiting, (None, 0))
    );
    let begun = new().reopened_told(&journal).unwrap();
    assert_eq!(
        (begun.phase(), lines(&begun, P1)),
        (Phase::Running, (Some(true), 0))
    );
    for (n, seq) in [(0, 1), (1, 1), (0, 2), (1, 2), (0, 3)] {
        send(&mut s, conn(n), end_turn(seq));
        journal.extend(s.drain_entries());
        for entries in [journal.clone(), carried(&journal)] {
            let silent = new().reopened(&entries).unwrap();
            let told = new().reopened_told(&entries).unwrap();
            let hash = s.state().state_hash();
            assert_eq!([&silent, &told].map(|s| s.state().state_hash()), [hash; 2]);
            assert_eq!(told.open_seats(), silent.open_seats());
            // Both players' last turns' ends, the first turn's one alone.
            let ends = if (n, seq) == (0, 1) { 1 } else { 2 };
            for player in [P0, P1] {
                assert_eq!(lines(&told, player), (Some(true), ends), "{n} {seq}");
                assert_eq!(lines(&silent, player).1, 0);
            }
        }
    }
    // The commands a host gave for its players are told alike.
    let given = |entry| match entry {
        GameEntry::Numbered(player, _, command) => {
            GameEntry::Command(Actor::Player(player), command)
        }
        other => other,
    };
    let hosts: Vec<GameEntry> = carried(&journal).into_iter().map(given).collect();
    let told = new().reopened_told(&hosts).unwrap();
    assert_eq!(told.state().state_hash(), s.state().state_hash());
    assert_eq!(lines(&told, P0), (Some(true), 2));
}

#[test]
fn a_colour_nobody_took_is_the_computers_and_a_computers_can_be_taken() {
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), OPTIONS, None, &[0, 1]);
    send(&mut s, conn(1), ClientMessage::Resign { seq: 1 });
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let load = |humans: &[PlayerId]| {
        let mut n = from_save((rules, &setup, 1), OPTIONS, &journal)
            .loaded(humans)
            .unwrap();
        let given = given(&n.drain_entries().collect::<Vec<_>>());
        (n, given)
    };
    // As it was: red's alone.
    let (n, none) = load(&[P0]);
    assert_eq!((n.open_seats(), none), (vec![0], vec![]));
    // The computer's blue taken: over first, then red given, or the last human's hand-over would end
    // the game.
    let (mut n, both) = load(&[P1]);
    let (takes, gives) = (
        SystemCommand::TakeOver { player: P1 },
        SystemCommand::HandOver { player: P0 },
    );
    assert_eq!(both, [takes, gives]);
    assert!(!n.over());
    assert_eq!(n.open_seats(), [1]);
    assert!(sits(&mut n, conn(3), 0).iter().any(|m| {
        let reason = Refusal::HandedOver;
        *m == ServerMessage::Refused { reason } || matches!(m, ServerMessage::Refused { .. })
    }));
    assert!(matches!(
        sits(&mut n, conn(3), 1)[0],
        ServerMessage::GameJoined { player: 1, .. }
    ));
    assert_eq!(n.phase(), Phase::Running);
    // A colour the game does not have.
    let stranger = PlayerId::new(7);
    let refused = from_save((rules, &setup, 1), OPTIONS, &journal).loaded(&[P0, stranger]);
    let unknown = GameCommandError::UnknownPlayer(stranger);
    assert_eq!(refused.err(), Some(unknown));
}

#[test]
fn who_had_lost_stays_out_of_a_loaded_game() {
    let (rules, setup, _) = doomed();
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1, 2]);
    send(&mut s, conn(0), end_turn(1));
    assert!(s.state().defeated(P2).is_some());
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let of = (&rules, &setup, 1);
    let mut n = from_save(of, OPTIONS, &journal).loaded(&[P0, P1]).unwrap();
    // Its seat is nobody's to take, and not waited for.
    assert_eq!(n.open_seats(), [0, 1]);
    let told = sits(&mut n, conn(4), 2);
    assert!(
        matches!(told[..], [ServerMessage::Refused { .. }]),
        "{told:?}"
    );
    sits(&mut n, conn(0), 0);
    sits(&mut n, conn(1), 1);
    assert_eq!(n.phase(), Phase::Running);
    let told = sits(&mut n, conn(4), 2);
    assert!(
        matches!(told[..], [ServerMessage::Refused { .. }]),
        "{told:?}"
    );
    let lost = from_save(of, OPTIONS, &journal).loaded(&[P0, P2]);
    assert_eq!(lost.err(), Some(GameCommandError::Defeated(P2)));
}

#[test]
fn a_level_up_that_holds_the_game_is_answered_before_a_colour_changes_hands() {
    // Player 0's hero levels up after its battle, in its own turn.
    let (rules, setup, replay) = one("rewards-stone-guard-s1");
    let commands = replay.commands[..=1].iter();
    let journal: Vec<GameEntry> = commands
        .map(|(actor, command)| GameEntry::Command(*actor, command.clone()))
        .collect();
    let of = (&rules, &setup, replay.seed);
    let load = |humans: &[PlayerId]| {
        let s = from_save(of, OPTIONS, &journal);
        assert_eq!(s.state().waiting_for(), Some(P0));
        let mut n = s.loaded(humans).unwrap();
        let given = given(&n.drain_entries().collect::<Vec<_>>());
        (n.state().waiting_for(), given)
    };
    // Nobody's colour changes: it waits still, its time from its start.
    assert_eq!(load(&[P0, P1]), (Some(P0), vec![]));
    // The other's does: the level-up takes its default first.
    let answer = SystemCommand::Answer { player: P0 };
    let gives = |player| SystemCommand::HandOver { player };
    assert_eq!(load(&[P0]), (None, vec![answer, gives(P1)]));
    // Its own does: the hold's owner may leave.
    assert_eq!(load(&[P1]), (Some(P0), vec![gives(P0)]));
    // Nobody in it and no save to go on from: over, the level-up answered before (v168).
    let mut n = from_save(of, OPTIONS, &journal).loaded(&[P0, P1]).unwrap();
    for player in 0..2 {
        sits(&mut n, conn(player), player);
    }
    for player in 0..2 {
        n.disconnected(conn(player));
    }
    n.drain_entries().for_each(drop);
    n.forsaken(&mut Vec::new());
    assert!(n.over());
    let entries: Vec<GameEntry> = n.drain_entries().collect();
    assert_eq!(given(&entries), [answer, gives(P0), gives(P1)]);
    // An ended game is loaded by nobody.
    let over = n.loaded(&[P0]);
    assert_eq!(over.err(), Some(GameCommandError::GameOver));
}

#[test]
fn a_game_saved_in_a_battle_goes_on_in_it() {
    let (rules, setup, replay) = three();
    let mut s = hosted((&rules, &setup), TIMED, None, &[0, 1, 2]);
    let attack = ClientMessage::GameCommand {
        seq: 1,
        command: command(&replay.commands[0].1),
    };
    send(&mut s, conn(0), attack);
    s.elapse(11_000, &mut Vec::new());
    s.flush_time();
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let of = (&rules, &setup, 1);
    // All three again: the battle open, each side's clock whole.
    let mut n = from_save(of, TIMED, &journal)
        .loaded(&[P0, P1, P2])
        .unwrap();
    for player in 0..3 {
        sits(&mut n, conn(player), player);
    }
    n.elapse(0, &mut Vec::new());
    assert!(n.state().battle(P0).is_some());
    assert_eq!(n.deadline(), Some(15_000), "journaled every 15 s");
    // The defender's player missing: its side is the computer's, which fights on; it does not
    // retreat, as one who leaves in the battle does.
    let mut n = from_save(of, TIMED, &journal).loaded(&[P0, P2]).unwrap();
    for player in [0, 2] {
        sits(&mut n, conn(player), player);
    }
    n.elapse(0, &mut Vec::new());
    let entries: Vec<GameEntry> = n.drain_entries().collect();
    let retreat = SystemCommand::Battle {
        player: P1,
        command: h3_battle::Command::Retreat,
    };
    assert!(!given(&entries).contains(&retreat), "{entries:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Wherever a golden game was saved and whoever comes back to it: the game loads for them or is
    /// refused, never over, its humans exactly they who had not lost, and its journal reopens to the
    /// same state.
    #[test]
    fn a_golden_game_loads_wherever_it_was_saved(at in 0usize..480, who in 1u8..4) {
        let (rules, setup, replay) = one("towns-s1702-d21");
        let commands = replay.commands[..at.min(replay.commands.len())].iter();
        let journal: Vec<GameEntry> = commands
            .map(|(actor, command)| GameEntry::Command(*actor, command.clone()))
            .collect();
        let humans: Vec<PlayerId> = [P0, P1]
            .into_iter()
            .filter(|p| who & (1 << p.raw()) != 0)
            .collect();
        let manifest = || manifest(&rules, MAP);
        let options = GameOptions { checkpoint_every: 0, ..OPTIONS };
        let new = || GameSession::new(&rules, &setup, replay.seed, manifest(), options, token);
        let s = new().unwrap().reopened(&journal).unwrap();
        let lost = |p: &PlayerId| s.state().defeated(*p).is_some();
        if s.over() || humans.iter().any(lost) {
            prop_assert!(s.loaded(&humans).is_err());
            return Ok(());
        }
        let mut n = s.loaded(&humans).unwrap();
        prop_assert!(!n.over());
        for player in [P0, P1] {
            prop_assert_eq!(n.state().human(player), Some(humans.contains(&player)));
        }
        let open: Vec<u8> = humans.iter().map(|p| p.raw()).collect();
        prop_assert_eq!(n.open_seats(), open);
        let mut whole = journal;
        whole.extend(n.drain_entries());
        let again = new().unwrap().reopened(&whole).unwrap();
        prop_assert_eq!(again.state().state_hash(), n.state().state_hash());
        prop_assert_eq!(again.phase(), Phase::Waiting);
    }
}
