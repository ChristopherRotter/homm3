//! A seat's walk stepped by the server (E24's last task, L7; MCL-Q87 (b), GAM-SYS-004): the game's
//! thread wakes at the pace the walk names, its owner's stop ends it after the step it is in, one
//! come late is refused, and the walk of a seat whose connection was lost is finished without it;
//! a restart re-runs the journal to what the seat saw.

use std::time::Duration;

use h3_contracts::PlayerId;
use h3_game::{Actor, SystemCommand};
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Answer, Decision, GameAnswer, GameCommand, GameEvent,
    GameObservation, GameQuery, GameReject, Pos,
};
use h3_protocol::wire::{ClientMessage, ServerMessage};
use tokio::time::Instant;

use super::greeted;
use super::whole::{asked, next, rejoined, started_on, with_map};
use crate::config::Config;
use crate::journal::whole as journal;
use crate::start;

/// Player 0's walk of `hero` along `path`, a step each `step_ms`.
fn walk(seq: u32, (hero, path): (u16, &[Pos]), step_ms: u16) -> ClientMessage {
    let command = AdventureCommand::Walk {
        hero,
        path: path.to_vec(),
        step_ms: Some(step_ms),
    };
    ClientMessage::GameCommand {
        seq,
        command: GameCommand::Adventure { command },
    }
}

/// Its stop.
const fn stop(seq: u32) -> ClientMessage {
    ClientMessage::GameCommand {
        seq,
        command: GameCommand::Answer {
            answer: Answer::Stop {},
        },
    }
}

/// The tile a step `message` tells leads to.
fn step(message: ServerMessage) -> Option<Pos> {
    let ServerMessage::GameEvents { events, .. } = message else {
        return None;
    };
    events.into_iter().find_map(|e| match e {
        GameEvent::Adventure {
            event: AdventureEvent::HeroStepped { to, .. },
        } => to,
        _ => None,
    })
}

/// Where `view` has `hero`.
fn stands(view: &GameObservation, hero: u16) -> Option<Pos> {
    let mut heroes = view.adventure.heroes.iter();
    heroes.find(|h| h.id == hero).map(|h| h.pos)
}

/// The steps the system took in game `game`'s journal.
fn steps(config: &Config, game: u32) -> usize {
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let taken = GameEntry::Command(
        Actor::System,
        h3_game::GameCommand::System(SystemCommand::Step {
            player: PlayerId::new(0),
        }),
    );
    let entries = journal::read(&path).unwrap().entries;
    entries.iter().filter(|e| **e == taken).count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_walk_is_stepped_stopped_and_finished_without_its_seat_through_a_restart() {
    let config = with_map();
    let running = start(&config).await.unwrap();
    let (mut a, b, game, [token, _]) = started_on(&running, "duel-map").await;
    // The first player's hero and a way of six tiles: nothing on it ends a walk before the fifth.
    let mut own = None;
    for hero in 0..16 {
        let answer = asked(&mut a, 100 + u32::from(hero), GameQuery::Moves { hero }).await;
        let GameAnswer::Moves { moves, .. } = answer else {
            panic!("{answer:?}")
        };
        let ways = moves.map(|m| {
            m.tiles()
                .into_iter()
                .filter_map(|(t, _)| m.path(t))
                .collect()
        });
        let ways: Vec<Vec<Pos>> = ways.unwrap_or_default();
        own = own.or(ways.into_iter().find(|p| p.len() == 6).map(|p| (hero, p)));
    }
    let (hero, way) = own.expect("the first player has a hero that may move six tiles");
    // Its first step at once, the second a pace later.
    let begun = Instant::now();
    a.send(&walk(1, (hero, &way[..5]), 400)).await.unwrap();
    assert_eq!(next(&mut a, step).await, way[0]);
    assert_eq!(next(&mut a, step).await, way[1]);
    assert!(begun.elapsed() >= Duration::from_millis(400));
    // Stopped in it: the hero stays on its tile.
    a.send(&stop(2)).await.unwrap();
    next(&mut a, |m| {
        matches!(m, ServerMessage::GameAccepted { seq: 2, .. }).then_some(())
    })
    .await;
    // Once more, come late.
    a.send(&stop(3)).await.unwrap();
    let why = next(&mut a, |m| match m {
        ServerMessage::GameRejected { seq: 3, code, .. } => Some(code),
        _ if step(m).is_some() => panic!("a step after the stop"),
        _ => None,
    })
    .await;
    assert_eq!(why, GameReject::NoDecision {});
    // On from there; the connection lost in the first step, the server finishes the walk.
    a.send(&walk(4, (hero, &way[2..5]), 50)).await.unwrap();
    assert_eq!(next(&mut a, step).await, way[2]);
    a.close().await;
    for _ in 0..500 {
        if steps(&config, game) == 3 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        steps(&config, game),
        3,
        "one before the stop, two without the seat"
    );
    let mut a = greeted(&running).await;
    let (last, view) = rejoined(&mut a, game, (0, &token)).await;
    // (Beside the fifth, where that is an object visited from there: its visit is the last step.)
    let stands = stands(&view, hero).unwrap();
    assert!(
        last == Some(4) && way[3..5].contains(&stands),
        "{stands:?} of {way:?}"
    );
    assert!(!matches!(view.decision, Some(Decision::Walk { .. })));
    // The restart re-runs the steps.
    a.close().await;
    b.close().await;
    running.shutdown().await;
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    let (last, again) = rejoined(&mut a, game, (0, &token)).await;
    let heroes = |view: &GameObservation| (view.heroes.clone(), view.adventure.heroes.clone());
    assert_eq!((last, heroes(&again)), (Some(4), heroes(&view)));
    assert_eq!(
        (again.treasury, again.decision),
        (view.treasury, view.decision)
    );
    running.shutdown().await;
}
