//! What a server and a network do to a seat's connection beyond the game's messages (E24 M8
//! T8a, `docs/epics/E24-design-m8.md` §8.50), on the loopback host: the server's rate limit, its
//! pings and its idle timeout (`h3-server`'s `net`), a connection cut or gone silent, a host that
//! takes no new one, a command's connection cut around it, a turn's message late.

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::codec;
use h3_protocol::session::game::CommandBounds;
use h3_protocol::wire::{GoodbyeReason, ServerMessage};
use tungstenite::Message;

use super::{
    Ask, Dial, Loopback, OFFER, Online, RULES, Remote, SILENCE, Sent, Shared, computer_of, host,
    hosted, lock, paired_on, scratch,
};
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
    /// After, the host then restarted ([`restarted`]): every connection cut.
    Restart,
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
    pinged: Sent,
    spoke: Sent,
    recent: VecDeque<Sent>,
}

impl Times {
    pub(super) fn new() -> Self {
        let now = Sent::now();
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
        if faults
            .ping
            .is_some_and(|every| self.pinged.elapsed() >= every)
        {
            self.pinged = Sent::now();
            return Act::Ping;
        }
        Act::Nothing
    }

    /// A message came on connection `n`: what it does before the game has it.
    pub(super) fn message(&mut self, faults: &mut Faults, n: u64, text: &str) -> Act {
        let now = Sent::now();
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

/// How connection `n` is cut after the message `text`, which the game has now, if it is.
pub(super) fn cut_after(faults: &mut Faults, n: u64, text: &str) -> Option<Cut> {
    let (at, cut) = faults.trap?;
    if at != n || cut == Cut::Before || !command(text) {
        return None;
    }
    faults.trap = None;
    Some(cut)
}

/// The host restarted, as `h3-server` restores its games (`GameSession::reopen`): game `game`
/// hosted again from its journal, told its players afresh into their records; every connection cut.
pub(super) fn restarted(shared: &mut Shared, game: u32) {
    let (bytes, setup, entries) = shared.played[&game].clone();
    let mut session = hosted(shared, game, (&bytes, &setup));
    // (As the server: its last round told into the records again.)
    session = session.reopened_told(&entries).unwrap();
    // The re-run's own entries, which the journal has.
    session.drain_entries().for_each(drop);
    computer_of(shared, &mut session);
    shared.games.insert(game, session);
    shared.seated.clear();
    let all: Vec<u64> = shared.gates.keys().copied().collect();
    shared.faults.cut.extend(all);
}

/// Whether the client's frame `text` is a command of the game's, Auto Combat's request among them.
fn command(text: &str) -> bool {
    text.starts_with(r#"{"GameCommand""#) || text.starts_with(r#"{"GameAuto""#)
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

    /// The host restarted ([`restarted`]), game `game` hosted again.
    pub(crate) fn restart(&self, game: u32) {
        restarted(&mut lock(&self.0), game);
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

/// A pair of seats of the offer's game whose records the host bounds at `bytes`, and the host.
pub(crate) fn recorded_pair(name: &str, bytes: usize) -> (Online, Remote, Loopback) {
    let (address, shared) = host();
    lock(&shared).record_bytes = bytes;
    let ask = Ask::Offer(OFFER.to_owned());
    let (online, blue, shared) = paired_on(name, (address, shared), &ask);
    (online, blue, Loopback(shared))
}

/// Red's seat of a game of the map file `map` Red uploads with Blue the computer's, in Red's first
/// turn, each player's record bounded at `bytes`, the host's computer playing its battles' unowned
/// sides.
pub(crate) fn uploaded_bounded(name: &str, map: &Path, bytes: usize) -> Online {
    let (address, shared) = host();
    lock(&shared).computer = true;
    lock(&shared).record_bytes = bytes;
    let ask = Ask::Upload {
        map: std::fs::read(map).unwrap(),
        rules: RULES.to_owned(),
    };
    let pins = scratch(name).join("pins.txt");
    let dial = Dial {
        address: &address,
        ask: &ask,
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
    online
}

/// `old`'s seat re-taken by a client that kept nothing but its token (E24 M8 T8a: `connect --game
/// --token`), its frames so far read.
pub(crate) fn retaken(old: Online) -> Online {
    let remote = old.host();
    let redial = remote.redial.clone();
    let (ask, player) = (Ask::Join(remote.game()), remote.player().raw());
    let token = remote.token().map(str::to_owned);
    drop(old);
    let dial = Dial {
        address: &redial.address,
        ask: &ask,
        player,
        computers: &[],
        token: token.as_deref(),
        name: &redial.name,
        pins: &redial.pins,
    };
    let mut online = Remote::join(&dial, &mut Vec::new()).unwrap().seated();
    online.listen().unwrap();
    online
}
