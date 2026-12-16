//! A handed-over colour played by the host's computer player (E31 T5d1, T6f2; ADR-0030 points 2,
//! 5, 8, 14): with the host's computer, its seed and its variant, the colour's turns and decisions
//! are the original's computer player's in that variant (`h3_game::computer::Variant::choose`),
//! each command journaled as the colour's player's and the same as the env's host
//! (`h3_sim::computer::Host`) of the same variant gives on the same state from the same seat's
//! stream; its memory is journaled at the end of each call that asked it and
//! left nothing due, at a pause and at the host's stop (a turn its call's bound cut), and a
//! restore plays on from the last (one that does not decode a fresh memory; one of a player the
//! game does not have diverges). A colour the setup builds as the computer's (E24 M8 T4b: its
//! creator named it) is played so from the start: no one's seat, not waited for, no hand-over.

use std::boxed::Box;
use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::computer::{Memory, Variant};
use h3_game::{Actor, GameRuleset, GameSetup, GameState, NoopSink, SystemCommand};
use h3_sim::adventure::Seat;
use h3_sim::computer::Host;

use super::game_clock::{Striker, pick};
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::map::game::{command, manifest};
use crate::session::ConnId;
use crate::session::game::{GameEntry, GameRestoreError, GameSession};
use crate::wire::{ClientMessage, Phase, Refusal, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

/// The host's secret seed of the computers' streams, here the game's: the env's host draws the
/// seats' streams from the game's seed.
const SEED: u64 = 3;

/// Player `player`'s connection.
const fn conn(player: u8) -> ConnId {
    ConnId(600 + player as u64)
}

/// The duel map with both players human, as the server seats them.
fn humans() -> (&'static GameRuleset, GameSetup) {
    let (rules, mut setup) = duel();
    for player in &mut setup.players {
        player.human = true;
    }
    (rules, setup)
}

/// The duel with player `computer` built as the computer's (E24 M8 T4b, its creator's choice),
/// the other human.
fn computer_built(computer: usize) -> (&'static GameRuleset, GameSetup) {
    let (rules, mut setup) = humans();
    setup.players[computer].human = false;
    (rules, setup)
}

/// The duel's game of connections, both seats held, the host's computer handed over with
/// [`SEED`], the faithful variant; then player 1 resigns, its colour the computer's: the session
/// and its entries.
fn handed_over<'r>(rules: &'r GameRuleset, setup: &GameSetup) -> (GameSession<'r>, Vec<GameEntry>) {
    handed_over_in(rules, setup, Variant::Faithful)
}

/// [`handed_over`] with the host's computer player in `variant` (E31 T6f2).
fn handed_over_in<'r>(
    rules: &'r GameRuleset,
    setup: &GameSetup,
    variant: Variant,
) -> (GameSession<'r>, Vec<GameEntry>) {
    let mut s = GameSession::new(rules, setup, SEED, manifest(rules, MAP), OPTIONS, token).unwrap();
    for player in 0..2 {
        send(&mut s, conn(player), join(player, None));
    }
    assert_eq!(s.phase(), Phase::Running);
    s.computer(Box::new(Striker(7)), SEED, variant, &mut Vec::new());
    send(&mut s, conn(1), ClientMessage::Resign { seq: 1 });
    assert_eq!(s.state().human(P1), Some(false));
    let entries = s.drain_entries().collect();
    (s, entries)
}

/// Player 0's next command: its battle side's (a strike first), else its first answer, else its
/// turn's end; none while it may not act.
fn player_0(s: &GameSession<'_>, rules: &GameRuleset, stream: &mut u64) -> Option<ClientMessage> {
    let legal = h3_game::legal_commands(s.state(), rules, Actor::Player(P0));
    let battle = legal.iter().filter_map(|c| match c {
        h3_game::GameCommand::Battle(c) => Some(*c),
        _ => None,
    });
    let answer = || {
        legal
            .iter()
            .find(|c| matches!(c, h3_game::GameCommand::Answer(_)))
    };
    let end = || (legal.iter()).find(|c| matches!(c, h3_game::GameCommand::EndTurn));
    let next = if battle.clone().next().is_some() {
        h3_game::GameCommand::Battle(pick(stream, battle))
    } else {
        answer().or_else(end)?.clone()
    };
    Some(ClientMessage::GameCommand {
        seq: 0,
        command: command(&next),
    })
}

/// Player 0 plays its seat (`player_0`) until day `last` ends or the game does: its entries.
fn play_to(s: &mut GameSession<'_>, rules: &GameRuleset, last: u32) -> Vec<GameEntry> {
    let (mut entries, mut stream, mut seq) = (Vec::new(), 11, 1);
    while !s.over() && s.state().day() <= last {
        let mut message = player_0(s, rules, &mut stream).expect("player 0 waits on nobody");
        seq += 1;
        if let ClientMessage::GameCommand { seq: n, .. } = &mut message {
            *n = seq;
        }
        send(s, conn(0), message);
        entries.extend(s.drain_entries());
        assert!(seq < 5_000, "the game did not move on");
    }
    entries
}

/// The commands of `entries` in order, with their actors.
fn commands(entries: &[GameEntry]) -> Vec<(Actor, h3_game::GameCommand)> {
    let command = |entry: &GameEntry| match entry {
        GameEntry::Command(actor, command) => Some((*actor, command.clone())),
        GameEntry::Numbered(player, _, command) => Some((Actor::Player(*player), command.clone())),
        _ => None,
    };
    entries.iter().filter_map(command).collect()
}

/// The last memory `entries` keep for `player`, decoded.
fn last_memory(entries: &[GameEntry], player: PlayerId) -> Memory {
    let kept = entries.iter().rev().find_map(|entry| match entry {
        GameEntry::Memory(p, bytes) if *p == player => Some(bytes),
        _ => None,
    });
    Memory::decode(kept.expect("a memory kept")).unwrap()
}

#[test]
fn a_handed_over_colour_is_played_as_the_envs_host_plays_it_its_memory_kept() {
    for variant in [Variant::Faithful, Variant::Fair] {
        played_as_the_envs_host(variant);
    }
}

/// [`a_handed_over_colour_is_played_as_the_envs_host_plays_it_its_memory_kept`] in `variant`: the
/// env's host of the same variant gives each command.
fn played_as_the_envs_host(variant: Variant) {
    let (rules, setup) = humans();
    let (mut s, mut entries) = handed_over_in(rules, &setup, variant);
    entries.extend(play_to(&mut s, rules, 4));
    let played = commands(&entries);
    // The colour's turns are its computer player's: its own `EndTurn`s, never the system's, and
    // more than those (its heroes move).
    let p1 = |c: &&(Actor, h3_game::GameCommand)| c.0 == Actor::Player(P1);
    let ends = (played.iter().filter(p1))
        .filter(|c| c.1 == h3_game::GameCommand::EndTurn)
        .count();
    assert!(
        ends >= 3 && played.iter().filter(p1).count() > ends,
        "{played:?}"
    );
    let system_end = h3_game::GameCommand::System(SystemCommand::EndTurn { player: P1 });
    assert!(!played.contains(&(Actor::System, system_end)));
    // Each of its commands is the env's host's on the same state from the seat's stream under
    // the same seed (the env's host draws them from the game's).
    let mut state = GameState::new(rules, &setup, SEED).unwrap();
    let mut host = Host::new(SEED, state.players(), &[Seat::Player(P1)], variant);
    for (at, (actor, command)) in played.into_iter().enumerate() {
        if actor == Actor::Player(P1) {
            let hosted = host.next(&state, rules);
            assert_eq!(hosted, Some((actor, command.clone())), "{variant:?} {at}");
        }
        h3_game::apply(&mut state, rules, actor, command, &mut NoopSink).unwrap();
    }
    assert_eq!(state.state_hash(), s.state().state_hash());
    // Its memory is kept at the end of each call that asked it (no turn here is cut at the
    // call's bound): after each of its turns' ends, before player 0's next command; the last is
    // the host's now.
    let ended = GameEntry::Command(Actor::Player(P1), h3_game::GameCommand::EndTurn);
    for (at, _) in entries.iter().enumerate().filter(|(_, e)| **e == ended) {
        let after = entries[at..].iter();
        let next = after.take_while(|e| !matches!(e, GameEntry::Numbered(..)));
        assert!(
            next.filter(|e| matches!(e, GameEntry::Memory(P1, _)))
                .count()
                == 1,
            "{entries:?}"
        );
    }
    assert_eq!(&last_memory(&entries, P1), host.memory(P1).unwrap());
    assert!(
        !entries
            .iter()
            .any(|e| matches!(e, GameEntry::Memory(P0, _)))
    );
}

#[test]
fn a_restore_plays_on_from_the_last_memory_kept() {
    let (rules, setup) = humans();
    let (mut s, mut entries) = handed_over(rules, &setup);
    entries.extend(play_to(&mut s, rules, 2));
    let reopen = |entries: &[GameEntry]| {
        GameSession::reopen(
            rules,
            &setup,
            SEED,
            manifest(rules, MAP),
            OPTIONS,
            token,
            entries,
        )
    };
    let mut back = reopen(&entries).unwrap();
    // The memory is the last kept, which is the session's own: nothing asked it since.
    let kept = last_memory(&entries, P1);
    assert_ne!(kept, Memory::new());
    assert_eq!(back.memory(P1), Some(&kept));
    assert_eq!(s.memory(P1), Some(&kept));
    // It plays on: the computer handed over (a fresh stream, the host's secret at each hosting)
    // plays the colour's next turns as its own.
    back.computer(
        Box::new(Striker(7)),
        SEED + 1,
        Variant::Faithful,
        &mut Vec::new(),
    );
    send(&mut back, conn(0), join(0, Some("token-0")));
    back.drain_entries().for_each(drop);
    let on = commands(&play_to(&mut back, rules, 3));
    let system_end = h3_game::GameCommand::System(SystemCommand::EndTurn { player: P1 });
    assert!(on.contains(&(Actor::Player(P1), h3_game::GameCommand::EndTurn)));
    assert!(!on.contains(&(Actor::System, system_end)));
    // A memory of another encoding (a policy's new version) restores as a fresh one, the game
    // not void; one of a player the game does not have diverges.
    let mut other = entries.clone();
    other.push(GameEntry::Memory(P1, vec![0xff, 0, 0, 0]));
    assert_eq!(reopen(&other).unwrap().memory(P1), Some(&Memory::new()));
    let mut stranger = entries.clone();
    stranger.push(GameEntry::Memory(PlayerId::new(9), Vec::new()));
    assert_eq!(
        reopen(&stranger).err(),
        Some(GameRestoreError::Diverged { at: entries.len() })
    );
}

#[test]
fn a_turn_cut_at_the_calls_bound_keeps_its_memory_at_the_stop_and_at_a_pause() {
    let (rules, setup) = humans();
    let (mut s, mut entries) = handed_over(rules, &setup);
    s.drive_steps(1);
    // Player 0's turn's end: the call plays one step of player 1's turn and stops there, its
    // memory not kept (the next call goes on at once).
    send(&mut s, conn(0), end_turn(2));
    let cut: Vec<GameEntry> = s.drain_entries().collect();
    assert!(s.state().is_acting(P1));
    assert!(
        !cut.iter().any(|e| matches!(e, GameEntry::Memory(..))),
        "{cut:?}"
    );
    entries.extend(cut);
    // The host's stop keeps it, once.
    s.flush_time();
    let kept: Vec<GameEntry> = s.drain_entries().collect();
    assert!(matches!(kept[..], [GameEntry::Memory(P1, _)]), "{kept:?}");
    entries.extend(kept);
    s.flush_time();
    assert_eq!(s.drain_entries().count(), 0);
    // The next call goes on one more step; the host's pause keeps it before the pause.
    s.elapse(0, &mut Vec::new());
    assert!(s.state().is_acting(P1));
    send(&mut s, conn(0), ClientMessage::Pause { seq: 3 });
    let paused: Vec<GameEntry> = s.drain_entries().collect();
    let at = paused.iter().position(|e| *e == GameEntry::Paused).unwrap();
    assert!(
        matches!(paused[at - 1], GameEntry::Memory(P1, _)),
        "{paused:?}"
    );
    entries.extend(paused);
    // The paused game's journal restores the memory mid-turn.
    let back = GameSession::reopen(
        rules,
        &setup,
        SEED,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &entries,
    );
    let kept = last_memory(&entries, P1);
    assert_eq!(back.unwrap().memory(P1), Some(&kept));
    assert_eq!(s.memory(P1), Some(&kept));
}

#[test]
fn a_colour_built_as_the_computers_has_no_seat_and_its_computer_player_plays_it_from_the_start() {
    let (rules, setup) = computer_built(1);
    let mut s =
        GameSession::new(rules, &setup, SEED, manifest(rules, MAP), OPTIONS, token).unwrap();
    // The host hands its computer over before any join, as the server's thread does.
    s.computer(
        Box::new(Striker(7)),
        SEED,
        Variant::Faithful,
        &mut Vec::new(),
    );
    // The computer's starting resources (GAM-RES-002), the human's another row.
    assert_ne!(s.state().treasury(P0), s.state().treasury(P1));
    assert_eq!(s.open_seats(), [0]);
    // Its seat is no one's: refused as a handed-over colour's, nothing else sent or journaled.
    let out = send(&mut s, conn(1), join(1, None));
    let refused = ServerMessage::Refused {
        reason: Refusal::HandedOver,
    };
    assert_eq!((out.len(), to(&out, conn(1))), (1, vec![refused]));
    assert_eq!((s.phase(), s.drain_entries().count()), (Phase::Waiting, 0));
    // The human's seat is the last to hold: the game starts.
    send(&mut s, conn(0), join(0, None));
    assert_eq!(s.phase(), Phase::Running);
    assert!(s.open_seats().is_empty());
    let mut entries: Vec<_> = s.drain_entries().collect();
    entries.extend(play_to(&mut s, rules, 3));
    // Its turns are its computer player's from day 1, the env's host's on the same state; nobody
    // handed it over.
    let played = commands(&entries);
    let hand_over = h3_game::GameCommand::System(SystemCommand::HandOver { player: P1 });
    assert!(!played.iter().any(|(_, command)| *command == hand_over));
    let ended = (Actor::Player(P1), h3_game::GameCommand::EndTurn);
    assert!(played.iter().filter(|c| **c == ended).count() >= 2);
    let mut state = GameState::new(rules, &setup, SEED).unwrap();
    let mut host = Host::new(
        SEED,
        state.players(),
        &[Seat::Player(P1)],
        Variant::Faithful,
    );
    for (at, (actor, command)) in played.into_iter().enumerate() {
        if actor == Actor::Player(P1) {
            assert_eq!(
                host.next(&state, rules),
                Some((actor, command.clone())),
                "{at}"
            );
        }
        h3_game::apply(&mut state, rules, actor, command, &mut NoopSink).unwrap();
    }
    assert_eq!(state.state_hash(), s.state().state_hash());
}

#[test]
fn a_colour_built_as_the_computers_that_acts_first_plays_at_the_start() {
    let (rules, setup) = computer_built(0);
    let mut s =
        GameSession::new(rules, &setup, SEED, manifest(rules, MAP), OPTIONS, token).unwrap();
    s.computer(
        Box::new(Striker(7)),
        SEED,
        Variant::Faithful,
        &mut Vec::new(),
    );
    assert_eq!(s.open_seats(), [1]);
    // Player 1's join starts the game: the computer plays player 0's first turn to its end at
    // once, then player 1 may act, told so last.
    let out = send(&mut s, conn(1), join(1, None));
    assert_eq!(s.phase(), Phase::Running);
    let played = commands(&s.drain_entries().collect::<Vec<_>>());
    let ended = (Actor::Player(P0), h3_game::GameCommand::EndTurn);
    assert_eq!(played.last(), Some(&ended), "{played:?}");
    assert!(played.iter().all(|(actor, _)| *actor == Actor::Player(P0)));
    let told = to(&out, conn(1));
    assert!(
        matches!(told.last(), Some(ServerMessage::GameTurn { .. })),
        "{told:?}"
    );
}
