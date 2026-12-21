//! What a server and a network do to a seat's connection beyond the game's messages (E24 M8
//! T8a, `docs/epics/E24-design-m8.md` §8.50), on the loopback host: the server's rate limit, its
//! pings and its idle timeout (`h3-server`'s `net`), a connection cut or gone silent, a host that
//! takes no new one, a command's connection cut around it, a turn's message late.

use std::collections::{BTreeSet, VecDeque};
use std::time::{Duration, Instant};

use h3_contracts::PlayerId;
use h3_protocol::codec;
use h3_protocol::session::game::CommandBounds;
use h3_protocol::wire::{GoodbyeReason, ServerMessage};
use tungstenite::Message;

use super::{Ask, Dial, Loopback, OFFER, Online, Remote, SILENCE, host, lock, scratch};
use crate::host::Host as _;

/// What the host does so, by its connections' numbers; nothing unless a test asks.
#[derive(Debug, Default)]
pub(crate) struct Faults {
    /// The most messages a connection may send within any second (`messages_per_second`): one
    /// more is answered `RateLimited`.
    pub(crate) rate: Option<usize>,
    /// How often a connection is pinged (`ping_every_ms`).
    pub(crate) ping: Option<Duration>,
    /// How long a connection may send no message, a pong none (`idle_timeout_ms`).
    pub(crate) idle: Option<Duration>,
    /// No new connection is taken.
    pub(crate) deaf: bool,
    /// The connections cut, their sockets closed with nothing said.
    pub(crate) cut: BTreeSet<u64>,
    /// The connections neither read nor written any more.
    pub(crate) silent: BTreeSet<u64>,
    /// A connection cut at its next command: before the game has it, or after, its answer unsent.
    pub(crate) trap: Option<(u64, Cut)>,
    /// How late every `GameTurn` goes.
    pub(crate) late_turns: Option<Duration>,
    /// A line of player 0's told right behind each join.
    pub(crate) greets: Option<String>,
    /// The bounds of the games created, as a server's; none unless a test asks.
    pub(crate) bounds: Option<CommandBounds>,
    /// The connections taken so far.
    pub(crate) dials: usize,
}

/// Where a command's connection is cut ([`Faults::trap`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cut {
    Before,
    After,
}

/// What a connection does at a look at the faults.
pub(super) enum Act {
    Nothing,
    Ping,
    /// Neither reads nor writes.
    Hush,
    /// Closes the socket.
    Cut,
    Goodbye(GoodbyeReason),
}

/// A connection's own times.
pub(super) struct Times {
    pinged: Instant,
    spoke: Instant,
    recent: VecDeque<Instant>,
}

impl Times {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            pinged: now,
            spoke: now,
            recent: VecDeque::new(),
        }
    }

    /// What connection `n` does now.
    pub(super) fn look(&mut self, faults: &mut Faults, n: u64) -> Act {
        if faults.cut.remove(&n) {
            return Act::Cut;
        }
        if faults.silent.contains(&n) {
            return Act::Hush;
        }
        if faults.idle.is_some_and(|idle| self.spoke.elapsed() >= idle) {
            return Act::Goodbye(GoodbyeReason::IdleTimeout);
        }
        if faults.ping.is_some_and(|every| self.pinged.elapsed() >= every) {
            self.pinged = Instant::now();
            return Act::Ping;
        }
        Act::Nothing
    }

    /// A message came on connection `n`: what it does before the game has it.
    pub(super) fn message(&mut self, faults: &mut Faults, n: u64, text: &str) -> Act {
        let now = Instant::now();
        self.spoke = now;
        self.recent.push_back(now);
        let second = Duration::from_secs(1);
        while (self.recent.front()).is_some_and(|&at| now.duration_since(at) >= second) {
            self.recent.pop_front();
        }
        if faults.rate.is_some_and(|most| self.recent.len() > most) {
            return Act::Goodbye(GoodbyeReason::RateLimited);
        }
        if faults.trap == Some((n, Cut::Before)) && command(text) {
            faults.trap = None;
            return Act::Cut;
        }
        Act::Nothing
    }
}

/// Whether the message `text`, which the game has now, was the one connection `n` is cut after.
pub(super) fn cut_after(faults: &mut Faults, n: u64, text: &str) -> bool {
    let cut = faults.trap == Some((n, Cut::After)) && command(text);
    if cut {
        faults.trap = None;
    }
    cut
}

/// Whether the client's frame `text` is a command of the game's.
fn command(text: &str) -> bool {
    text.starts_with(r#"{"GameCommand""#)
}

/// Waits before the server's `frame` goes where its kind is late.
pub(super) fn late(faults: &Faults, frame: &str) -> Option<Duration> {
    (faults.late_turns).filter(|_| frame.starts_with(r#"{"GameTurn""#))
}

/// The goodbye's frame.
pub(super) fn goodbye(reason: GoodbyeReason) -> Message {
    Message::text(codec::encode_text(&ServerMessage::Goodbye { reason }))
}

impl Loopback {
    /// The host's faults as `change` leaves them.
    pub(crate) fn faults<T>(&self, change: impl FnOnce(&mut Faults) -> T) -> T {
        change(&mut lock(&self.0).faults)
    }

    /// The connections that hold a seat now, in the order they came.
    pub(crate) fn seats(&self) -> Vec<u64> {
        lock(&self.0).seated.keys().copied().collect()
    }

    /// Connection `n`'s socket closed with nothing said.
    pub(crate) fn cut(&self, n: u64) {
        self.faults(|f| f.cut.insert(n));
    }

    /// `message` sent on connection `n`, closed after it where `close`.
    pub(crate) fn send(&self, n: u64, message: &ServerMessage, close: bool) {
        let shared = lock(&self.0);
        let (_, queue) = &shared.gates[&n];
        queue.send((codec::encode_text(message), close)).unwrap();
    }
}

/// Red's seat of the offer's game with Blue the computer's, in Red's first turn, the host taking
/// at most `per_turn` commands and settings of a player's a day (`TurnLimit` past it).
pub(crate) fn bounded_alone(name: &str, per_turn: u32) -> (Online, Loopback) {
    let (address, shared) = host();
    let bounds = CommandBounds {
        per_turn,
        ..CommandBounds::NONE
    };
    lock(&shared).faults.bounds = Some(bounds);
    let pins = scratch(name).join("pins.txt");
    let dial = Dial {
        address: &address,
        ask: &Ask::Offer(OFFER.to_owned()),
        player: 0,
        computers: &[1],
        token: None,
        name: "tester",
        pins: &pins,
    };
    let mut online = Remote::join(&dial, &mut Vec::new()).unwrap().seated();
    while online.turn() != Some(PlayerId::new(0)) {
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    (online, Loopback(shared))
}
