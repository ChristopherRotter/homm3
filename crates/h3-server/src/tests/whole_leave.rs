//! A hosted whole game's leaving seats (E16 M7 T3; SRV-Q39 (a)): a seat that resigns hands its
//! colour to the computer at once, its connection closed, and after a restart the colour is still
//! the computer's (its seat refused, its turns played by the server's computer player with its
//! memory journaled, E31 T5d1); a seat away beyond `[limits]
//! whole_grace_ms` while the other is held is handed over, its stretch kept across a restart (the
//! stop journals it); one taken again before then keeps its seat and its stretch ends; the last
//! human's resign ends the game, finished before the end is told (M7's review).
//!
//! What the others are told of it (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50): a seat's
//! connection gone and back, with what is left of its grace, through a restart; the host's role
//! passed on with the host's leaving, kept by a restart; and an ended game that stays for a seat
//! that was away at its end, for `[limits] ended_game_ms` and within the server's bound.

use std::time::Duration;

use h3_contracts::PlayerId;
use h3_game::{Actor, SystemCommand};
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{GameCommand, GameEvent};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};

use super::whole::{goodbye_after, map_listed_as, next, rejoined, started_with, with_map};
use super::whole_end::{ends, goal_map, golden, verifies};
use super::{config, fast, greeted};
use crate::client::Client;
use crate::config::{Config, Limits};
use crate::journal::whole as journal;
use crate::{Running, start};

/// Player 1's hand-over, the system's command as its journal holds it.
const HAND_OVER: GameEntry = GameEntry::Command(
    Actor::System,
    h3_game::GameCommand::System(SystemCommand::HandOver {
        player: PlayerId::new(1),
    }),
);

/// The duel map offered, a seat's grace `grace_ms`.
fn with_grace(grace_ms: u64) -> Config {
    Config {
        limits: Limits {
            whole_grace_ms: grace_ms,
            ..fast()
        },
        ..with_map()
    }
}

/// Whether `message` tells player 1's hand-over.
fn handed(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.contains(&GameEvent::PlayerHandedOver { player: 1 }))
}

/// The entries of game `game`'s journal in `config`'s data directory.
fn journaled(config: &Config, game: u32) -> Vec<GameEntry> {
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    journal::read(&path).unwrap().entries
}

/// A join of game `game`'s player 1 with `token` is refused: its seat is no one's.
async fn refused_seat(running: &Running, game: u32, token: String) {
    refused_for(running, (game, token), Refusal::HandedOver).await;
}

/// A join of `game`'s player 1 with `token` is refused for `reason`.
async fn refused_for(running: &Running, (game, token): (u32, String), reason: Refusal) {
    let mut back = greeted(running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: Some(token),
    };
    back.send(&join).await.unwrap();
    assert_eq!(back.recv().await, Some(ServerMessage::Refused { reason }));
    back.close().await;
}

/// `client` hears that player `of`'s seat is away: what is left of its grace.
async fn hears_away(client: &mut Client, of: u8) -> Option<u32> {
    next(client, |m| match m {
        ServerMessage::SeatAway { player, grace_ms } if player == of => Some(grace_ms),
        ServerMessage::SeatBack { .. } => panic!("back: {m:?}"),
        _ => None,
    })
    .await
}

/// `client` hears that player `of`'s seat is held again.
async fn hears_back(client: &mut Client, of: u8) {
    next(client, |m| match m {
        ServerMessage::SeatBack { player } if player == of => Some(()),
        ServerMessage::SeatAway { .. } => panic!("away: {m:?}"),
        _ => None,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resigned_seats_colour_stays_the_computers_through_a_restart() {
    let config = with_grace(0);
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    // Player 1 resigns: answered with the system's hand-over, then its connection closes.
    b.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    next(&mut b, |m| match m {
        ServerMessage::GameAccepted {
            seq: 0, command, ..
        } => {
            assert!(matches!(command, GameCommand::System { .. }), "{command:?}");
            Some(())
        }
        _ => None,
    })
    .await;
    assert_eq!(goodbye_after(&mut b).await, GoodbyeReason::HandedOver);
    next(&mut a, |m| handed(&m).then_some(())).await;
    // Journaled as the system's before it was told.
    assert!(journaled(&config, game).contains(&HAND_OVER));
    a.close().await;
    running.shutdown().await;
    // Restored: player 1's seat is no one's, player 0 plays on and its turns come back at once
    // (the server's computer player plays player 1's, E31 T5d1).
    let running = start(&config).await.unwrap();
    refused_seat(&running, game, t1).await;
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    for seq in 0..3 {
        let end_turn = ClientMessage::GameCommand {
            seq,
            command: GameCommand::EndTurn {},
        };
        a.send(&end_turn).await.unwrap();
        next(&mut a, |m| {
            matches!(m, ServerMessage::GameTurn { .. }).then_some(())
        })
        .await;
    }
    // Its turns are its computer player's, journaled as its own with its memory after them,
    // never ended by the system (E31 T5d1); the memory lines read back.
    let entries = journaled(&config, game);
    let p1 = PlayerId::new(1);
    let ended = GameEntry::Command(Actor::Player(p1), h3_game::GameCommand::EndTurn);
    assert!(entries.contains(&ended));
    let system = GameEntry::Command(
        Actor::System,
        h3_game::GameCommand::System(SystemCommand::EndTurn { player: p1 }),
    );
    assert!(!entries.contains(&system));
    let memory = entries.iter().rev().find_map(|e| match e {
        GameEntry::Memory(player, bytes) if *player == p1 => Some(bytes),
        _ => None,
    });
    assert!(h3_game::computer::Memory::decode(memory.unwrap()).is_ok());
    a.close().await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_away_beyond_the_grace_is_handed_over_its_stretch_kept_through_a_restart() {
    let config = with_grace(2_000);
    let running = start(&config).await.unwrap();
    let (a, b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    // Player 1's connection is gone while player 0's is held: its stretch counts until the stop,
    // which journals it.
    b.close().await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    a.close().await;
    running.shutdown().await;
    let away: u64 = (journaled(&config, game).iter())
        .filter_map(|e| match e {
            GameEntry::Absent(player, ms) if *player == PlayerId::new(1) => Some(*ms),
            _ => None,
        })
        .sum();
    assert!(away > 0, "the stretch was not journaled");
    assert!(!journaled(&config, game).contains(&HAND_OVER));
    // Restored: nothing counts until player 0 is back; then player 1's stretch goes on, past the
    // grace it is handed over, told to player 0, and its seat is no one's.
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    next(&mut a, |m| handed(&m).then_some(())).await;
    assert!(journaled(&config, game).contains(&HAND_OVER));
    refused_seat(&running, game, t1).await;
    a.close().await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_taken_again_within_the_grace_through_a_restart_is_kept() {
    let config = with_grace(2_000);
    let running = start(&config).await.unwrap();
    let (a, b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    b.close().await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    a.close().await;
    running.shutdown().await;
    // Restored: player 1 is back first (nothing counts while no seat is held), its stretch ends.
    let running = start(&config).await.unwrap();
    let mut b = greeted(&running).await;
    rejoined(&mut b, game, (1, &t1)).await;
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    // Both held beyond the grace: player 1 keeps its seat (its record answers it).
    tokio::time::sleep(Duration::from_millis(2_500)).await;
    b.send(&ClientMessage::FetchRecord { seq: 7 })
        .await
        .unwrap();
    next(&mut b, |m| {
        matches!(m, ServerMessage::Record { seq: 7, .. }).then_some(())
    })
    .await;
    let entries = journaled(&config, game);
    assert!(entries.contains(&GameEntry::Back(PlayerId::new(1))));
    assert!(!entries.contains(&HAND_OVER));
    for client in [a, b] {
        client.close().await;
    }
    running.shutdown().await;
}

/// M7's review: a game the last human's resign ends is finished as one a seat's command ends (its
/// replay verified and archived, its journal gone) before the end is told.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_last_humans_resign_ends_the_game_archived_before_it_is_told() {
    let config = with_grace(0);
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, _) = started_with(&running, "duel-map", None).await;
    let path = journal::dir(data).join(format!("{game}.journal"));
    b.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    assert_eq!(goodbye_after(&mut b).await, GoodbyeReason::HandedOver);
    assert!(path.exists());
    a.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    assert!(!path.exists(), "the replay is the finished journal");
    let marker = format!("duel-map-game{game}-");
    // Closed to spectators: archived unlisted.
    let file = std::fs::read_dir(data.join("replays").join("closed"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.to_string_lossy().contains(&marker))
        .expect("no replay archived");
    assert!(verifies(&file, &config) > 0);
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::HandedOver);
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seats_absence_and_its_return_are_told_to_the_other_through_a_restart() {
    let config = with_grace(60_000);
    let running = start(&config).await.unwrap();
    let (mut a, b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    // Twice in a row: each told once, with its whole grace.
    b.close().await;
    for _ in 0..2 {
        assert_eq!(hears_away(&mut a, 1).await, Some(60_000));
        let mut b = greeted(&running).await;
        rejoined(&mut b, game, (1, &t1)).await;
        hears_back(&mut a, 1).await;
        b.close().await;
    }
    assert_eq!(hears_away(&mut a, 1).await, Some(60_000));
    tokio::time::sleep(Duration::from_millis(200)).await;
    a.close().await;
    running.shutdown().await;
    // Restored, both away: the first back is told the other's, its stretch gone on.
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    let left = hears_away(&mut a, 1).await.expect("no grace");
    assert!(left < 60_000, "{left}");
    let mut b = greeted(&running).await;
    rejoined(&mut b, game, (1, &t1)).await;
    hears_back(&mut a, 1).await;
    // None of it is in a record.
    a.send(&ClientMessage::FetchRecord { seq: 7 })
        .await
        .unwrap();
    let record = next(&mut a, |m| match m {
        ServerMessage::Record { record, .. } => Some(record),
        _ => None,
    });
    assert!(!record.await.contains("Seat"));
    for client in [a, b] {
        client.close().await;
    }
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_hosts_leaving_makes_the_other_player_the_host_through_a_restart() {
    let config = with_grace(0);
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, [_, t1]) = started_with(&running, "duel-map", None).await;
    a.send(&ClientMessage::Resign { seq: 0 }).await.unwrap();
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::HandedOver);
    let hosts = |m: ServerMessage| match m {
        ServerMessage::GameHost { player } => Some(player),
        _ => None,
    };
    assert_eq!(next(&mut b, hosts).await, 1);
    b.close().await;
    running.shutdown().await;
    // Restored: told so at its join, and its pause pauses the game.
    let running = start(&config).await.unwrap();
    let mut b = greeted(&running).await;
    rejoined(&mut b, game, (1, &t1)).await;
    assert_eq!(next(&mut b, hosts).await, 1);
    b.send(&ClientMessage::Pause { seq: 1 }).await.unwrap();
    assert_eq!(goodbye_after(&mut b).await, GoodbyeReason::Paused);
    map_listed_as(&running, game, Some(Phase::Paused)).await;
    running.shutdown().await;
}

/// A game of the goal map ended by its first player's only command while the second's seat is
/// away, the first player then gone: the game and the second seat's token.
async fn ended_alone(running: &Running) -> (u32, String) {
    let (mut a, b, game, [_, t1]) = started_with(running, "goal-map", None).await;
    b.close().await;
    hears_away(&mut a, 1).await;
    let command = h3_protocol::map::game::command(&golden().1);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    next(&mut a, |m| ends(&m).then_some(())).await;
    a.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::Left);
    (game, t1)
}

/// The goal map offered, its ended games staying `ended_game_ms`, one address's `games` at once.
fn with_end(ended_game_ms: u64, games: usize) -> Config {
    Config {
        maps: vec![goal_map(golden().0)],
        ..config(Limits {
            ended_game_ms,
            games_per_address: games,
            ..fast()
        })
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ended_game_stays_for_the_seat_that_was_away_until_it_came() {
    let config = with_end(600_000, 1);
    let running = start(&config).await.unwrap();
    let (game, t1) = ended_alone(&running).await;
    // One of its address's may stay, the oldest: the next one leaves with its last connection.
    let (second, t2) = ended_alone(&running).await;
    map_listed_as(&running, second, None).await;
    refused_for(&running, (second, t2), Refusal::NoSuchGame).await;
    map_listed_as(&running, game, Some(Phase::Over)).await;
    // The late join is answered as any: the game as it ended, then the record with the end and
    // the replay.
    let mut b = greeted(&running).await;
    let (_, view) = rejoined(&mut b, game, (1, &t1)).await;
    assert!(view.result.is_some());
    b.send(&ClientMessage::FetchRecord { seq: 1 })
        .await
        .unwrap();
    b.send(&ClientMessage::FetchReplay { seq: 2 })
        .await
        .unwrap();
    let record = next(&mut b, |m| match m {
        ServerMessage::Record { record, .. } => Some(record),
        _ => None,
    });
    assert!(record.await.contains("GameOver"));
    let replay = |m| matches!(m, ServerMessage::Replay { seq: 2, .. }).then_some(());
    next(&mut b, replay).await;
    // It came: the game leaves with it.
    b.close().await;
    map_listed_as(&running, game, None).await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ended_game_leaves_when_its_time_for_an_absent_seat_is_over() {
    // Not at all, or a moment that nobody wakes but the game's own clock.
    for ended_game_ms in [0, 300] {
        let running = start(&with_end(ended_game_ms, 2)).await.unwrap();
        let (game, t1) = ended_alone(&running).await;
        map_listed_as(&running, game, None).await;
        refused_for(&running, (game, t1), Refusal::NoSuchGame).await;
        running.shutdown().await;
    }
}
