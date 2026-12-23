//! A whole game nobody is in (E24 M8, the second look; `docs/epics/E24-design-m8.md` §8.63): once it
//! stood empty for `[limits] whole_empty_ms` it stops, no colour the computer's for it, and is only
//! the automatic saves of its players then, made where it stood, which load together; its own
//! tokens are told so and nobody else; where its offer keeps no saves, or the server has no room
//! for them, it is over, its replay archived; a server that did not run for longer than that stops
//! them at its start, one that was back sooner does not; so does a game an older server paused.
//! While nobody is in it, no seat's grace runs.

use std::fs;
use std::path::Path;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_game::{Actor, SystemCommand};
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};

use super::check::{line, paused_by_an_older};
use super::loads::{loads, lobby, seated, selected};
use super::saves::{Told, bytes, ends_turn, files, saved};
use super::setup_begin::joins;
use super::whole::{duel_map, goodbye_after, map_listed_as, rejoined, started_with, voided};
use super::{config, fast, greeted};
use crate::config::{self, Config, Limits};
use crate::journal::whole as journal;
use crate::{Running, check, start};

/// The duel map with saves or without (`saves`), and rules to load under; a game nobody is in stops
/// after `whole_empty_ms`.
fn emptied(saves: bool, whole_empty_ms: u64) -> Config {
    Config {
        maps: vec![config::MapOffer {
            saves,
            ..duel_map()
        }],
        host_rules: vec![config::HostRules {
            saves: true,
            ..super::host_map::custom()
        }],
        ..config(Limits {
            whole_empty_ms,
            games_per_address: 8,
            ..fast()
        })
    }
}

/// What a connection that joins `player`'s seat of `game` with `token` is refused with.
async fn refusal(running: &Running, (game, player): (u32, u8), token: Option<&str>) -> Refusal {
    let mut client = greeted(running).await;
    let token = token.map(String::from);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token,
    };
    client.send(&join).await.unwrap();
    match client.recv().await {
        Some(ServerMessage::Refused { reason }) => reason,
        other => panic!("{other:?}"),
    }
}

/// The colours the journal at `path` hands to the computer.
fn handed(path: &Path) -> Vec<PlayerId> {
    let hands = |entry: GameEntry| match entry {
        GameEntry::Command(
            Actor::System,
            h3_game::GameCommand::System(SystemCommand::HandOver { player }),
        ) => Some(player),
        _ => None,
    };
    let entries = journal::read(path).unwrap().entries;
    entries.into_iter().filter_map(hands).collect()
}

/// Where the journal of `config`'s game `game` lies once it is kept for its saves.
fn kept(config: &Config, game: u32) -> std::path::PathBuf {
    journal::kept_dir(&config.server.data).join(format!("{game}.journal"))
}

/// The data directory's `lock` says that its server last ran `ago`.
fn last_ran(config: &Config, ago: Duration) {
    let lock = config.server.data.join("lock");
    let lock = fs::File::options().write(true).open(lock).unwrap();
    let then = std::time::UNIX_EPOCH + Duration::from_millis(crate::card::wall_ms()) - ago;
    lock.set_modified(then).unwrap();
}

/// The game `game` of `config`, whose seats' tokens are `tokens`, stopped: kept where it stood for
/// both its automatic saves, no colour the computer's, its own tokens told so.
async fn stopped(running: &Running, config: &Config, game: u32, tokens: &[String; 2]) {
    map_listed_as(running, game, None).await;
    let path = kept(config, game);
    assert!(files(config, "whole").is_empty());
    assert_eq!(handed(&path), []);
    let own = [0, 1].map(|player| format!("{game}-{player}"));
    assert_eq!(files(config, "saves"), own.clone().map(|id| id + ".toml"));
    let end = fs::metadata(&path).unwrap().len();
    assert_eq!(own.map(|id| bytes(config, &id)), [end, end]);
    let [t0, t1] = tokens;
    for (player, token, reason) in [
        (0, Some(t0.as_str()), Refusal::GameStopped),
        (1, Some(t1.as_str()), Refusal::GameStopped),
        (1, Some(t0.as_str()), Refusal::NoSuchGame),
        (0, None, Refusal::NoSuchGame),
        (7, Some(t0.as_str()), Refusal::NoSuchGame),
    ] {
        assert_eq!(refusal(running, (game, player), token).await, reason);
    }
    assert!(voided(&config.server.data).is_empty());
    assert!(files(config, "replays/closed").is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_nobody_is_in_stops_and_its_players_load_it_together() {
    let config = emptied(true, 300);
    let running = start(&config).await.unwrap();
    let (mut a, mut b, game, tokens) = started_with(&running, "duel-map", Some(true)).await;
    let mut watcher = greeted(&running).await;
    let watch = ClientMessage::GameWatch { game };
    watcher.send(&watch).await.unwrap();
    // Red's turn is over and blue's runs: red's automatic save is of its turn's end, blue's of the
    // game's start.
    ends_turn(&mut a, 0).await;
    let start = saved(&mut b).await;
    b.close().await;
    // One is there still: it goes on.
    tokio::time::sleep(Duration::from_millis(700)).await;
    let mut b = greeted(&running).await;
    let (_, view) = rejoined(&mut b, game, (1, &tokens[1])).await;
    a.close().await;
    b.close().await;
    // Its spectator hears that it is gone.
    assert_eq!(goodbye_after(&mut watcher).await, GoodbyeReason::Abandoned);
    stopped(&running, &config, game, &tokens).await;
    // Blue's save, whose key is its token, loads it where it stood: blue's turn.
    let summary = start.summary.clone();
    let save = Told {
        key: tokens[1].clone(),
        summary,
        ..start
    };
    let [mut ann, mut bob] = [greeted(&running).await, greeted(&running).await];
    let again = lobby(&mut ann, "Ann", &[&save]).await;
    let mark = super::saves::mark(&config, &save.save);
    let mark = toml::from_str::<crate::saves::Mark>(&fs::read_to_string(mark).unwrap()).unwrap();
    let save = Told {
        summary: mark.summary,
        ..save
    };
    selected(&mut ann, &save, &mut []).await;
    joins(&mut bob, (again, "Bob"), &mut [&mut ann]).await;
    loads(&mut [&mut ann, &mut bob]).await;
    seated(&mut ann, (again, 0), &["Ann", "Bob"]).await;
    let (_, there) = seated(&mut bob, (again, 1), &["Ann", "Bob"]).await;
    assert_eq!(there, view);
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_nobody_is_in_is_over_without_saves_or_without_room_for_them() {
    let mut full = emptied(true, 200);
    full.limits.saves_bytes = 1;
    for config in [emptied(false, 200), full] {
        let running = start(&config).await.unwrap();
        let (a, b, game, [t0, _]) = started_with(&running, "duel-map", None).await;
        a.close().await;
        b.close().await;
        map_listed_as(&running, game, None).await;
        assert!(files(&config, "saves").is_empty() && files(&config, "saves/games").is_empty());
        assert!(files(&config, "whole").is_empty() && voided(&config.server.data).is_empty());
        let closed = files(&config, "replays/closed");
        assert!(
            matches!(&closed[..], [one] if one.starts_with(&format!("duel-map-game{game}-"))),
            "{closed:?}"
        );
        let answer = refusal(&running, (game, 0), Some(&t0)).await;
        assert_eq!(answer, Refusal::NoSuchGame);
        running.shutdown().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_after_a_longer_absence_stops_every_whole_game() {
    let config = emptied(true, 120_000);
    let running = start(&config).await.unwrap();
    let (mut a, _b, game, tokens) = started_with(&running, "duel-map", None).await;
    saved(&mut a).await;
    // Its turn's end is played once its save is told.
    ends_turn(&mut a, 0).await;
    saved(&mut a).await;
    running.shutdown().await;
    // Back within the bound: it goes on, its seats empty.
    last_ran(&config, Duration::from_secs(100));
    let report = check::checked(Ok(config.clone()));
    assert!(line(&report, game).ends_with("; kept"), "{}", report.text);
    let running = start(&config).await.unwrap();
    map_listed_as(&running, game, Some(Phase::Running)).await;
    rejoined(&mut greeted(&running).await, game, (0, &tokens[0])).await;
    running.shutdown().await;
    // Over night: whoever is there first finds it stopped, and a check says so before.
    last_ran(&config, Duration::from_secs(9 * 3_600));
    let report = check::checked(Ok(config.clone()));
    let stops = "; nobody in it, 1 commands; kept: it stops at the start, for its saves, or is over \
                 without them";
    assert!(line(&report, game).ends_with(stops), "{}", report.text);
    assert_eq!(report.code, 0);
    let running = start(&config).await.unwrap();
    stopped(&running, &config, game, &tokens).await;
    running.shutdown().await;
    // The start noted that it runs: the next one is no longer absence.
    let lock = config.server.data.join("lock");
    let ran = crate::saves::written_ms(&lock);
    assert!(crate::card::wall_ms() - ran < 60_000);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_an_older_server_paused_is_a_stopped_one() {
    for saves in [true, false] {
        let config = emptied(saves, 120_000);
        let running = start(&config).await.unwrap();
        let (_a, _b, game, tokens) = started_with(&running, "duel-map", None).await;
        running.shutdown().await;
        let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
        paused_by_an_older(&path);
        let running = start(&config).await.unwrap();
        if saves {
            stopped(&running, &config, game, &tokens).await;
        } else {
            map_listed_as(&running, game, None).await;
            assert_eq!(files(&config, "replays/closed").len(), 1);
            assert!(!path.exists() && voided(&config.server.data).is_empty());
        }
        running.shutdown().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_seats_grace_runs_while_nobody_is_in_the_game() {
    let mut config = emptied(true, 0);
    config.limits.whole_grace_ms = 400;
    let running = start(&config).await.unwrap();
    let (a, b, game, [t0, t1]) = started_with(&running, "duel-map", None).await;
    a.close().await;
    b.close().await;
    // Far beyond the grace, and through a restart: both colours are their players' still.
    tokio::time::sleep(Duration::from_millis(1_000)).await;
    running.shutdown().await;
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    assert_eq!(handed(&path), []);
    let running = start(&config).await.unwrap();
    tokio::time::sleep(Duration::from_millis(1_000)).await;
    let mut b = greeted(&running).await;
    rejoined(&mut b, game, (1, &t1)).await;
    let mut a = greeted(&running).await;
    rejoined(&mut a, game, (0, &t0)).await;
    assert_eq!(handed(&path), []);
    // One there alone: the other's grace runs, as ever.
    a.close().await;
    super::whole::next(&mut b, |m| {
        matches!(m, ServerMessage::SeatAway { .. }).then_some(())
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1_000)).await;
    assert_eq!(handed(&path), [PlayerId::new(0)]);
    running.shutdown().await;
}
