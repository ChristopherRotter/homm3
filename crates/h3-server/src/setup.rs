//! The games in setup (E24 M8 T7b1; `docs/epics/E24-design-m8.md` §8.42): the original's network
//! scenario screen held by the server. Each one runs on its own OS thread, as a game's (ADR-0018
//! point 3), around the pure core `h3_protocol::setup::Setup`: the connections bound to it pass
//! their messages over its inbox and hear its frames through their queues ([`Bound`]), and it tells
//! the lobby what it lists of it (`Registry::report_setup`). No game state: never journaled, never
//! ranked, no spectators.
//!
//! Its end: no slot left (the last one's `Leave` or dropped connection) or `[limits] setup_ms`
//! without Begin, and it leaves the lobby, the connections still bound told `Goodbye { Abandoned }`;
//! a drain or the server's stop, `Goodbye { Shutdown }` (a restart has none).
//!
//! Shaped for Begin (T7b2): the thread keeps its bound connections, their queues, the messages
//! each passed and their accounts in one [`Bound`], so that Begin turns the setup's thread into
//! the whole game's with its connections already bound.
//!
//! *Provisional* (T7b1): a drain ends a game in setup as a waiting game (it would begin a game the
//! draining server takes no more); `setup_ms` counted from the thread's start.

use std::collections::BTreeMap;
use std::time::Duration;

use h3_protocol::session::{ConnId, Outbound};
use h3_protocol::setup::Setup;
use h3_protocol::wire::GoodbyeReason;
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::game::{Frame, Hosting, Outbox, ToGame, close_all, shut_down, turn_away};
use crate::registry::{Shared, lock};

/// The connections bound to a game in setup's thread (E24 M8 T7b1): what Begin hands the whole
/// game's thread (T7b2), its connections already bound.
#[derive(Debug, Default)]
pub(crate) struct Bound {
    /// Each connection's queue of frames from the game.
    pub outboxes: BTreeMap<ConnId, Outbox>,
    /// How many messages each connection passed the game (E16 M2 T5b: a refused join's frame
    /// names its number).
    pub passed: BTreeMap<ConnId, u64>,
    /// The account each connection is logged in as (E16 M3 T3), for the seats it takes at Begin.
    pub logins: BTreeMap<ConnId, String>,
}

impl Bound {
    /// The connection `conn` is gone: its queue, its count and its account.
    fn forget(&mut self, conn: ConnId) {
        self.outboxes.remove(&conn);
        self.passed.remove(&conn);
        self.logins.remove(&conn);
    }
}

/// A game in setup ready for its thread: its id, its core, and how long it may last without Begin.
#[derive(Debug)]
pub(crate) struct Prepared {
    game: u32,
    setup: Setup,
    lifetime: Duration,
}

impl Prepared {
    /// The game in setup `game` of `setup`, ending `setup_ms` milliseconds after its thread starts
    /// unless it begins.
    pub(crate) const fn new(game: u32, setup: Setup, setup_ms: u64) -> Self {
        Self {
            game,
            setup,
            lifetime: Duration::from_millis(setup_ms),
        }
    }

    /// The setup's loop until it ends: one event at a time through the core, its frames queued
    /// after it ([`deliver`]); then the lobby hears what it lists, and a drain or a stop its full
    /// inbox missed is taken (M2 T5e's review).
    fn serve(&mut self, inbox: &mut mpsc::Receiver<ToGame>, registry: &Shared, bound: &mut Bound) {
        let game = self.game;
        let timer = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build();
        let timer = match timer {
            Ok(timer) => timer,
            Err(e) => {
                eprintln!("h3-server: setup {game}: no timer ({e}): it ends");
                return shut_down(game, (&BTreeMap::new(), false, None), registry, inbox);
            }
        };
        let due = Instant::now() + self.lifetime;
        let mut reported = self.setup.info();
        loop {
            // The timer is made inside its runtime.
            let next = timer.block_on(async { tokio::time::timeout_at(due, inbox.recv()).await });
            let event = match next {
                Ok(Some(event)) => event,
                // Its senders gone: never while the registry lists it.
                Ok(None) => break,
                Err(_) => {
                    eprintln!("h3-server: setup {game}: not begun in time");
                    return abandon(game, (&bound.outboxes, &[]), registry, inbox);
                }
            };
            let mut out = Vec::new();
            let mut left = None;
            match event {
                // Nothing changes for the setup until the connection's join.
                ToGame::Open { conn, to, login } => {
                    bound.outboxes.insert(conn, to);
                    if let Some(login) = login {
                        bound.logins.insert(conn, login);
                    }
                    continue;
                }
                ToGame::Message { conn, message } => {
                    let k = bound.passed.entry(conn).or_default();
                    *k += 1;
                    self.setup.handle(conn, message, &mut out);
                    left = (!self.setup.holds(conn)).then_some((conn, *k));
                }
                ToGame::Closed { conn } => {
                    bound.forget(conn);
                    self.setup.disconnected(conn, &mut out);
                }
                // Its clock is its own.
                ToGame::Tick => {}
                ToGame::Drain | ToGame::Stop => {
                    return shut_down(game, (&bound.outboxes, false, None), registry, inbox);
                }
            }
            let closed: Vec<ConnId> = out.iter().filter(|o| o.close).map(|o| o.to).collect();
            deliver(&mut self.setup, bound, out, left);
            if self.setup.ended() {
                eprintln!("h3-server: setup {game}: its last slot left");
                return abandon(game, (&bound.outboxes, &closed), registry, inbox);
            }
            let now = self.setup.info();
            let signal = {
                let mut registry = lock(registry);
                if now != reported {
                    registry.report_setup(game, now.clone());
                    reported = now;
                }
                registry.signal()
            };
            if signal.is_some() {
                return shut_down(game, (&bound.outboxes, false, None), registry, inbox);
            }
        }
        lock(registry).leave(game);
    }
}

impl Hosting for Prepared {
    /// The game in setup's thread: its loop until it ends ([`Prepared::serve`]).
    fn host(mut self, mut inbox: mpsc::Receiver<ToGame>, registry: &Shared) {
        let mut bound = Bound::default();
        self.serve(&mut inbox, registry, &mut bound);
    }
}

/// The game in setup `game` ends without Begin: every connection in `outboxes` but those in
/// `closed` hears it is abandoned, it leaves the lobby, and the connections on their way hear it
/// too.
fn abandon(
    game: u32,
    (outboxes, closed): (&BTreeMap<ConnId, Outbox>, &[ConnId]),
    registry: &Shared,
    inbox: &mut mpsc::Receiver<ToGame>,
) {
    close_all(outboxes, closed, GoodbyeReason::Abandoned);
    lock(registry).leave(game);
    turn_away(inbox, GoodbyeReason::Abandoned);
}

/// Queues the frames of `out` for their connections, the last frame to the connection `left`
/// names marked with its count ([`Frame::left`], E16 M2 T5b), each marked `held` while its
/// connection holds a slot. A queue full in frames or in bytes (E16 M2 T5c) drops its connection:
/// its slot leaves as a dropped connection's, and the frames that tells the others are queued in
/// turn.
fn deliver(
    setup: &mut Setup,
    bound: &mut Bound,
    mut out: Vec<Outbound>,
    left: Option<(ConnId, u64)>,
) {
    let mut last = left.and_then(|(conn, k)| Some((out.iter().rposition(|o| o.to == conn)?, k)));
    while !out.is_empty() {
        let mut dropped = Vec::new();
        for (i, outbound) in out.drain(..).enumerate() {
            let Some(to) = bound.outboxes.get(&outbound.to) else {
                continue;
            };
            let frame = Frame {
                text: outbound.frame,
                close: outbound.close,
                left: last.filter(|&(at, _)| at == i).map(|(_, k)| k),
                held: setup.holds(outbound.to),
            };
            if !to.offer(frame) {
                dropped.push(outbound.to);
            }
        }
        last = None;
        for conn in dropped {
            bound.forget(conn);
            setup.disconnected(conn, &mut out);
        }
    }
}
