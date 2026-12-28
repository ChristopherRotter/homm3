//! How a server stops (E22 M1 T2, [`crate::Running::until_stopped`]): at once when a service
//! manager asks, its games' journals kept and its connections told; once drained when an operator
//! asks for that, and at once when asked again. The binary's signals: `tests/stop.rs` of the
//! package.

use std::time::Duration;

use h3_protocol::wire::{GoodbyeReason, Phase, Seat};
use tokio::sync::mpsc;

use super::check::roomy;
use super::whole::{goodbye_after, map_listed, started_on, with_map};
use super::{GAME_TIME, created, goodbye, journal_file, listed, play, play_turns};
use crate::{Asked, Running, journal, start};

/// A stop ends well within what a container's or a service manager's gives it (10 s, 90 s).
const PROMPT: Duration = Duration::from_secs(5);

/// `running` served until what is sent asks for its stop.
fn served(running: Running) -> (mpsc::UnboundedSender<Asked>, tokio::task::JoinHandle<()>) {
    let (ask, mut asked) = mpsc::unbounded_channel();
    let next = async move || match asked.recv().await {
        Some(asked) => asked,
        None => std::future::pending().await,
    };
    (ask, tokio::spawn(running.until_stopped(next)))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stop_is_prompt_with_games_running_and_keeps_them() {
    let config = with_map();
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (mut battle, first, _) = created(&running, "bot", Seat::Attacker).await;
    play_turns(&mut battle, 5, 1).await;
    let (mut a, mut b, second, _) = started_on(&running, "duel-map").await;
    let (ask, served) = served(running);
    ask.send(Asked::Stop).unwrap();
    tokio::time::timeout(PROMPT, served).await.unwrap().unwrap();
    assert_eq!(goodbye(&mut battle).await, GoodbyeReason::Shutdown);
    for client in [&mut a, &mut b] {
        assert_eq!(goodbye_after(client).await, GoodbyeReason::Shutdown);
    }
    assert!(journal_file(data, first).exists());
    let whole = journal::whole::dir(data).join(format!("{second}.journal"));
    assert!(whole.exists());
    // Both go on at the next start.
    let again = start(&config).await.unwrap();
    assert_eq!(listed(&again).await[0].phase, Phase::Running);
    assert_eq!(map_listed(&again).await.1[0].phase, Phase::Running);
    again.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drain_waits_for_the_battles_alone_and_a_second_ask_stops_it() {
    let config = roomy(with_map());
    let running = start(&config).await.unwrap();
    let (mut waiting, _, _) = created(&running, "pvp", Seat::Attacker).await;
    let (battle, first, _) = created(&running, "bot", Seat::Attacker).await;
    let (mut a, _b, _, _) = started_on(&running, "duel-map").await;
    let (ask, served_one) = served(running);
    ask.send(Asked::Drain).unwrap();
    assert_eq!(goodbye(&mut waiting).await, GoodbyeReason::Shutdown);
    // The battle plays on to its end; then the server stops by itself, the whole game with it.
    assert!(!served_one.is_finished());
    let (_battle, _) = tokio::time::timeout(GAME_TIME, play(battle, 3))
        .await
        .unwrap();
    tokio::time::timeout(PROMPT, served_one)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::Shutdown);
    assert!(
        !journal_file(&config.server.data, first).exists(),
        "it ended"
    );

    // Asked again while a battle runs, whatever for, it stops at once.
    for again in [Asked::Drain, Asked::Stop] {
        let config = super::config(super::fast());
        let running = start(&config).await.unwrap();
        let (mut battle, game, _) = created(&running, "bot", Seat::Attacker).await;
        let (ask, served) = served(running);
        ask.send(Asked::Drain).unwrap();
        ask.send(again).unwrap();
        tokio::time::timeout(PROMPT, served).await.unwrap().unwrap();
        assert_eq!(goodbye_after(&mut battle).await, GoodbyeReason::Shutdown);
        assert!(journal_file(&config.server.data, game).exists());
    }
}
