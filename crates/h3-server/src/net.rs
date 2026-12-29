//! The network shell (ADR-0018 points 2, 3 and 9): a listener whose connections are counted, and a
//! task per connection over socket, outbound queue and idle timer. The protocol's hello gate
//! (`h3_protocol::connection`) and the lobby's messages are the task's; a game's messages go to
//! the thread of the game the connection is bound to (E16 M2 T1). When the server stops (E16 M2
//! T5a), the listener accepts no more and every connection hears `Goodbye { Shutdown }`.
//!
//! The connection's bounds (E16 M2 T5b): its messages per second, and those of its address across
//! all its connections, WebSocket pings included; the idle timeout; a deadline for the hello, then
//! one for being in a game (a connection in the lobby holds a counted place). A join the game
//! refused leaves the game, as if the connection had never joined.
//!
//! The peer's liveness (SRV-Q20): the server pings every connection (`ping_every_ms`; a browser's
//! WebSocket answers by itself), and one it heard nothing from, not even a pong, for
//! `ping_timeout_ms` closes. A client gone without a close (a cable pulled, a network gone) leaves
//! its seat within that, not the idle timeout, and a server-side outage drops every seat within a
//! ping of each other. The time the task spends writing to the connection does not count: a large
//! frame to a slow client delays its pong.
//!
//! The login (E16 M3 T2a): an account's request is answered off the task ([`Accounts`]: the
//! signatures, the player log's sync). Failed logins count per address, also across its
//! connections' lifetimes: beyond `failed_logins_per_address` a minute, a login closes its
//! connection `RateLimited`, as does any login from the address until the minute is over. The
//! requests that may write the player log (a registration, a re-key, a rename, a preference) count
//! per address too: beyond `account_changes_per_address` an hour, one closes its connection
//! `RateLimited` (E16 M3's review: each is a synced line, and the logins wait on the log's lock).
//!
//! Behind a reverse proxy (E16 M3 T4b): a connection from one of `[server] trusted_proxies`
//! counts, after its handshake, as the client the last entry of its `X-Forwarded-For` header
//! names (*provisional*: that header alone, its last entry); until then it holds a place in the
//! total only. A forwarded header from any other peer is ignored. Every limit per address counts
//! an IPv6 address by its /64 prefix, the block one host usually has ([`counted`]).
//!
//! The server's card (E16 M6 T2): a connection's `Describe` is answered off its task, with the
//! card signed again once the last one is a minute old ([`crate::card`]); the card counts the open
//! connections. `ListPeers` (E16 M6 T3) and `Lists` (T5) are answered on the task, from the cards
//! the server fetched of its peers and of the servers its lists name, and from those lists
//! ([`crate::peers`]).
//!
//! A host's map (E24 M8 T2c2a, [`crate::upload`]): a connection opens one upload at a time within
//! the places of `host_map_uploads` and `host_map_uploads_per_address`; its pieces are outside the
//! message rates, and the task reads the connection's next message only when they are within
//! `host_map_upload_rate`; the lobby's deadline waits while it uploads, `host_map_upload_ms` ends
//! an upload not whole. The whole file is accepted off the task, then its game created. A game in
//! setup's Begin (E24 M8 T7b2b) uploads alike, its file the setup's thread's to judge.
//!
//! A game in setup (E24 M8 T7b1, `crate::setup`): opened or joined by a connection in no game nor
//! setup (`AlreadyJoined` otherwise: it leaves first), bound to the setup's thread as to a game's;
//! its requests pass to it, and a connection in none is refused `NoSuchGame`.
//!
//! Accounts in games (E16 M3 T3): a connection opens a game with the account it is logged in as.
//! The server knows each account's logged-in connections and their keys: once one re-keyed the
//! account, the others logged in with another key close (`Goodbye { Rekeyed }`), before anything
//! else they sent is handled, so a session opened with a leaked password does not outlive the
//! re-key.

use std::collections::BTreeMap;
use std::future::Future;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::{FutureExt, SinkExt, StreamExt};
use h3_protocol::account::KEY_BYTES;
use h3_protocol::codec;
use h3_protocol::connection::{AccountRequest, Connection, Host, Received};
use h3_protocol::session::ConnId;
use h3_protocol::setup;
use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::{
    ClientMessage, GoodbyeReason, LeaderboardRow, Refusal, RejectCode, ServerMessage, SignedCard,
};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until, timeout, timeout_at};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::accounts::Accounts;
use crate::card::{self, Cards};
use crate::config::Limits;
use crate::game::{self, Frame, FromGame, ToGame};
use crate::key::ServerKey;
use crate::ladders::{self, Ladders};
use crate::peers::Peers;
use crate::proxies::TrustedProxy;
use crate::registry::{self, Opening, Shared, ToConn, lock};
use crate::upload::{self, Creation, File, Purpose, Upload};

/// What a transport received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Incoming {
    /// One text message.
    Text(String),
    /// One binary message (not this protocol).
    Binary,
    /// A WebSocket control frame, a ping or a pong: no message, but counted in the rate (E16 M2
    /// T5b).
    Control,
}

/// One connection's messages, whatever carries them (ADR-0018 point 3: WebSocket now; another
/// transport, native TLS for one, later behind the same trait).
pub(crate) trait Transport: Send {
    /// The next message; `None` once the peer closed or the connection failed.
    fn recv(&mut self) -> impl Future<Output = Option<Incoming>> + Send;
    /// Sends one text message; `false` if the connection failed.
    fn send(&mut self, text: String) -> impl Future<Output = bool> + Send;
    /// Sends a ping, which the peer answers (SRV-Q20); `false` if the connection failed.
    fn ping(&mut self) -> impl Future<Output = bool> + Send;
    /// Closes the connection.
    fn close(&mut self) -> impl Future<Output = ()> + Send;
}

impl Transport for WebSocketStream<TcpStream> {
    async fn recv(&mut self) -> Option<Incoming> {
        match self.next().await? {
            Ok(Message::Text(text)) => Some(Incoming::Text(text.as_str().to_owned())),
            Ok(Message::Binary(_)) => Some(Incoming::Binary),
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => Some(Incoming::Control),
            Ok(Message::Close(_)) | Err(_) => None,
        }
    }

    async fn send(&mut self, text: String) -> bool {
        SinkExt::send(self, Message::text(text)).await.is_ok()
    }

    async fn ping(&mut self) -> bool {
        SinkExt::send(self, Message::Ping(Default::default()))
            .await
            .is_ok()
    }

    async fn close(&mut self) {
        // The close frame's write is bounded too: a peer that stops reading would hold the task,
        // and its counted place, forever (the M1 review).
        let _ = timeout(LINGER, WebSocketStream::close(self, None)).await;
        // Read on until the peer's close, for a moment: a socket closed over unread data is reset,
        // and the reset makes the peer drop what it has not read yet, the goodbye with it.
        let drain = async { while let Some(Ok(_)) = self.next().await {} };
        let _ = timeout(LINGER, drain).await;
    }
}

/// How long a closing connection reads on for the peer's close.
const LINGER: Duration = Duration::from_secs(1);

/// The WebSocket's own bounds: well above the protocol's frame limit, so that a frame just over
/// it is answered with `Goodbye { TooLarge }`, and anything larger is dropped unread.
fn websocket_config(limits: &Limits) -> WebSocketConfig {
    let cap = limits.max_frame.saturating_mul(16).max(1 << 16);
    WebSocketConfig::default()
        .max_message_size(Some(cap))
        .max_frame_size(Some(cap))
}

/// Messages per second of one connection, or of one address (E16 M2 T5b); an address's failed
/// logins a minute (E16 M3 T2a).
#[derive(Debug)]
struct Rate {
    /// The limit.
    limit: u32,
    /// How long a window lasts.
    window: Duration,
    /// Where the current window started.
    since: Instant,
    /// Events in it.
    count: u32,
}

impl Rate {
    /// A limit a second.
    fn new(limit: u32) -> Self {
        Self::per(limit, Duration::from_secs(1))
    }

    /// A limit per `window`.
    fn per(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            since: Instant::now(),
            count: 0,
        }
    }

    /// Whether the window that holds `now` is over.
    fn over(&self, now: Instant) -> bool {
        now.duration_since(self.since) >= self.window
    }

    /// Counts an event at `now`; `false` beyond the limit.
    fn admit(&mut self, now: Instant) -> bool {
        if self.over(now) {
            self.since = now;
            self.count = 0;
        }
        self.count = self.count.saturating_add(1);
        self.count <= self.limit
    }

    /// Whether the limit is reached at `now`: the next event would be beyond it.
    fn full(&self, now: Instant) -> bool {
        !self.over(now) && self.count >= self.limit
    }
}

/// A connection's chat lines (E24 M8 T9's bound; since the second look of 2026-12-23 a token
/// bucket): `burst` at once, one more each `every`, so that what a person types in quick succession
/// passes and a flood does not, no faster over any time than `burst` and the rate together.
#[derive(Debug)]
struct Lines {
    /// How long until another line may be said.
    every: Duration,
    /// How long a spent bucket takes to fill.
    whole: Duration,
    /// When the bucket is full again.
    full: Instant,
}

impl Lines {
    /// `burst` lines at once, then `per_second`.
    fn new(per_second: u32, burst: u32, now: Instant) -> Self {
        let every = Duration::from_secs(1) / per_second.max(1);
        Self {
            every,
            whole: every.saturating_mul(burst),
            full: now,
        }
    }

    /// Whether a line at `now` is passed on; one refused takes nothing.
    fn admit(&mut self, now: Instant) -> bool {
        let full = self.full.max(now) + self.every;
        let passes = full.duration_since(now) <= self.whole;
        if passes {
            self.full = full;
        }
        passes
    }
}

/// The frames a connection's queue may hold for it (E16 M4 T2): a few at a time come.
const QUEUE_FRAMES: usize = 16;

/// The window of an address's failed logins (E16 M3 T2a).
const FAILED_LOGINS_WINDOW: Duration = Duration::from_secs(60);

/// The window of an address's requests that may write the player log (E16 M3's review).
const ACCOUNT_CHANGES_WINDOW: Duration = Duration::from_secs(3600);

/// The game a connection is bound to (E16 M2 T1): its inbox and the connection's queue for it, and
/// how many messages the connection passed it (E16 M2 T5b: a refused join's frame names its
/// number).
#[derive(Debug)]
struct Bound {
    game: u32,
    to_game: mpsc::Sender<ToGame>,
    from_game: FromGame,
    passed: u64,
}

/// What the connection's task waits for.
enum Wake {
    /// The client sent something, or closed (`None`).
    Client(Option<Incoming>),
    /// The bound game sent a frame, or dropped the queue (`None`: too slow).
    Game(Option<Frame>),
    /// The idle timeout passed, or the deadline for the hello or for a game (E16 M2 T5b).
    Idle,
    /// Time to ping the client (SRV-Q20).
    Ping,
    /// The client said nothing, not even a pong, for the ping timeout (SRV-Q20).
    Silent,
    /// The server stops (E16 M2 T5a).
    Stop,
    /// The connection's account re-keyed on another connection (E16 M3 T3).
    Rekeyed,
    /// The connection's queue told it something (E16 M4 T2).
    Queue(Option<(String, bool)>),
    /// The pace of an upload's pieces lets the connection be read again (E24 M8 T2c2a).
    Read,
    /// The open upload's time ran out (E24 M8 T2c2a).
    Expired,
}

/// Resolves once the server stops (E16 M2 T5a); never if the signal's sender is gone unset.
pub(crate) async fn stopped(stop: &mut watch::Receiver<bool>) {
    if stop.wait_for(|&stopping| stopping).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Resolves at `deadline`; never without one.
async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// The next frame of the bound game; never, while the connection is in no game.
async fn from_game(bound: &mut Option<Bound>) -> Option<Frame> {
    match bound {
        Some(bound) => bound.from_game.recv().await,
        None => std::future::pending().await,
    }
}

/// What every connection's task shares (E16 M3): the server as its welcome names it, whether it
/// takes anonymous players, its accounts.
#[derive(Debug)]
pub(crate) struct Service {
    /// The program's name and version.
    pub program: String,
    /// The server's id: the address its clients dial, which a login signs.
    pub id: String,
    /// The server's other addresses (E16 M6 T1): one a client dialed is its id on that connection.
    pub addresses: Vec<String>,
    /// The server's key, which signs its welcomes (E16 M6 T1).
    pub key: ServerKey,
    /// Whether a connection may join or create a game without logging in (E16 M3 T2a).
    pub anonymous: bool,
    /// The accounts (E16 M3 T2a).
    pub accounts: Arc<Accounts>,
    /// The logged-in connections by account, each with the key it logged in with and what closes
    /// it when another connection re-keys the account (E16 M3 T3).
    pub sessions: Mutex<Sessions>,
    /// The reverse proxies whose forwarded header names the client (E16 M3 T4b).
    pub proxies: Vec<TrustedProxy>,
    /// The ladders (E16 M4 T2): a queue goes by an account's rating on its ladder.
    pub ladders: Arc<Ladders>,
    /// The server's card (E16 M6 T2).
    pub card: Cards,
    /// The servers it vouches for and their cards, which it relays (E16 M6 T3).
    pub peers: Arc<Peers>,
    /// The open connections, in total and per address, which the listener counts.
    pub counts: Arc<Mutex<Counts>>,
}

/// The logged-in connections by account (E16 M3 T3): the key each logged in with, and what closes
/// it when the account re-keys elsewhere.
pub(crate) type Sessions = BTreeMap<(String, ConnId), ([u8; KEY_BYTES], Arc<Notify>)>;

impl Service {
    /// The account's logged-in connections, locked.
    fn sessions(&self) -> std::sync::MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The server's card as it stands (E16 M6 T2): the last one signed while it is younger than a
    /// minute, else a new one with the counts as they stand. Takes the registry's lock and the
    /// ladders' (which waits on a result's sync): call it off a connection's task.
    fn signed_card(&self, registry: &Shared) -> SignedCard {
        let live = || card::Live {
            players_online: ladders::count(
                self.counts
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .total,
            ),
            games_open: ladders::count(lock(registry).in_play()),
            ladders: self.ladders.cards(),
        };
        let now = (Instant::now(), card::wall_ms());
        self.card.signed(now, &self.key, live)
    }

    /// The account `login` re-keyed to `key` on `conn` (E16 M3 T3): every other connection logged
    /// in as it with another key closes.
    fn rekeyed(&self, login: &str, conn: ConnId, key: [u8; KEY_BYTES]) {
        let mut sessions = self.sessions();
        let from = (login.to_owned(), ConnId(0));
        let to = (login.to_owned(), ConnId(u64::MAX));
        for ((_, other), (with, rekeyed)) in sessions.range_mut(from..=to) {
            if *other == conn {
                *with = key;
            } else if *with != key {
                rekeyed.notify_one();
            }
        }
    }
}

/// Whether the connection's account re-keyed on another connection (E16 M3 T3): takes the signal.
fn kicked(rekeyed: &Notify) -> bool {
    rekeyed.notified().now_or_never().is_some()
}

/// One connection's task: reads frames through the hello gate, answers the lobby's messages and
/// passes the game's to the game it is bound to, writes the game's frames out, until either side
/// closes. A message within the idle timeout keeps it open; more messages per second than the
/// limits (the connection's and its address's in `place`; WebSocket pings count), a frame that does
/// not decode, no hello within its timeout or no game within the lobby's timeout after it or after
/// leaving a game it was in (a refused join or upload does not restart it), a full outbound queue
/// (the game drops the queue), a write that stalls for the idle timeout, no answer to its pings
/// (SRV-Q20) or the server's stop (`stop`) close it.
pub(crate) async fn serve<T: Transport>(
    mut transport: T,
    conn: ConnId,
    place: Place,
    registry: Shared,
    limits: Limits,
    server: Arc<Service>,
    mut stop: watch::Receiver<bool>,
) {
    // The login's challenge (E16 M3 T1): OS randomness, or no connection.
    let Ok(challenge) = game::challenge() else {
        transport.close().await;
        return;
    };
    let host = Host {
        program: &server.program,
        id: &server.id,
        addresses: &server.addresses,
        signer: &server.key,
    };
    let idle = Duration::from_millis(limits.idle_timeout_ms);
    let lobby = Duration::from_millis(limits.lobby_timeout_ms);
    let mut deadline = Instant::now() + idle;
    // The pings' period and the silence that closes the connection (SRV-Q20), none without pings;
    // when the next ping goes, and when the client was last heard.
    let pings = (limits.ping_every_ms > 0).then(|| {
        let every = Duration::from_millis(limits.ping_every_ms);
        (every, Duration::from_millis(limits.ping_timeout_ms))
    });
    let mut next_ping = pings.map(|(every, _)| Instant::now() + every);
    let mut heard = Instant::now();
    // The deadline to be in a game: the hello's first, then the lobby's (E16 M2 T5b).
    let mut unjoined = Some(Instant::now() + Duration::from_millis(limits.hello_timeout_ms));
    // How long asking for the games may put the lobby's deadline off (E24 M8 T9, R7-5), counted
    // from where that deadline starts afresh.
    let listing = Duration::from_millis(limits.lobby_listing_ms);
    let mut listed_until = Instant::now();
    let mut gate = Connection::new(limits.max_frame, challenge, server.anonymous);
    // Notified when another connection re-keys the account this one logs in as (E16 M3 T3).
    let rekeyed = Arc::new(Notify::new());
    let mut rate = Rate::new(limits.messages_per_second);
    let mut lines = Lines::new(limits.lines_per_second, limits.lines_burst, Instant::now());
    // Where the connection hears from a ladder's queue it waits in (E16 M4 T2).
    let (to_me, mut from_queue) = mpsc::channel(QUEUE_FRAMES);
    let mut link = Link {
        conn,
        origin: place.address,
        registry,
        queue: (limits.outbound_queue.max(1), limits.outbound_bytes),
        bound: None,
        ladders: Arc::clone(&server.ladders),
        accounts: Arc::clone(&server.accounts),
        to_me,
        queued: false,
        upload: None,
    };
    // When the connection's next message may be read: an upload's pieces pace it (E24 M8 T2c2a).
    let mut reading: Option<Instant> = None;
    loop {
        // The lobby's deadline waits while the connection is bound to a game, and starts afresh
        // only once it leaves a game it was in: a refused join does not restart it (E16 M2 T5e).
        // It waits while the connection waits in a ladder's queue too, and starts afresh once it
        // no longer does (E16 M4 T2: a match's players have it to join their game).
        if link.bound.is_none() && unjoined.is_none() {
            unjoined = Some(Instant::now() + lobby);
            listed_until = Instant::now() + listing;
        }
        // It waits while the connection uploads a map too (E24 M8 T2c2a), whose game it creates; an
        // upload that ends without one leaves it as it was (E24 M8 T9: uploads refused or run out
        // one after another would hold the connection's place for good).
        let lobby_due = if link.bound.is_some() || link.queued || link.upload.is_some() {
            None
        } else {
            unjoined
        };
        let was_queued = link.queued;
        let paused = reading.filter(|&at| at > Instant::now());
        let upload_due = link.upload.as_ref().map(Upload::due);
        let wake = tokio::select! {
            incoming = transport.recv(), if paused.is_none() => Wake::Client(incoming),
            frame = from_game(&mut link.bound) => Wake::Game(frame),
            () = sleep_until(deadline) => Wake::Idle,
            () = until(lobby_due) => Wake::Idle,
            () = until(next_ping) => Wake::Ping,
            () = until(pings.map(|(_, silence)| heard + silence)) => Wake::Silent,
            () = stopped(&mut stop) => Wake::Stop,
            () = rekeyed.notified() => Wake::Rekeyed,
            told = from_queue.recv() => Wake::Queue(told),
            () = until(paused) => Wake::Read,
            () = until(upload_due) => Wake::Expired,
        };
        let now = Instant::now();
        if matches!(wake, Wake::Client(Some(_))) {
            heard = now;
        }
        // A piece of the open upload is outside the message rates (E24 M8 T2c2a, the user at T2c2's
        // cut): a frame's length each, it paces the connection's reading instead.
        let piece = match (&wake, &link.upload) {
            (Wake::Client(Some(Incoming::Text(text))), Some(_)) => {
                upload::piece(text.as_bytes(), limits.max_frame)
            }
            _ => None,
        };
        let frame = if let Some((index, data)) = piece {
            if kicked(&rekeyed) {
                goodbye(GoodbyeReason::Rekeyed)
            } else {
                deadline = now + idle;
                match link.piece(index, &data, gate.account()).await {
                    Pieced::More => {
                        let at = upload::paced(reading, now, &limits);
                        reading = Some(at);
                        if let Some(open) = &mut link.upload {
                            open.awaits(at, &limits);
                        }
                        continue;
                    }
                    Pieced::Done(Routed::Reply(frame)) => frame,
                    Pieced::Done(Routed::Passed) => continue,
                }
            }
        } else {
            match wake {
                Wake::Client(None) => break,
                Wake::Client(Some(_)) if !(rate.admit(now) && place.admit(now)) => {
                    goodbye(GoodbyeReason::RateLimited)
                }
                // A re-key elsewhere closes the connection before it acts again (E16 M3's review).
                Wake::Client(Some(_)) if kicked(&rekeyed) => goodbye(GoodbyeReason::Rekeyed),
                Wake::Client(Some(Incoming::Control)) => continue,
                Wake::Client(Some(Incoming::Binary)) => goodbye(GoodbyeReason::Malformed),
                Wake::Client(Some(Incoming::Text(text))) => {
                    deadline = now + idle;
                    let greeted = gate.greeted();
                    let received = gate.receive(text.as_bytes(), &host);
                    if !greeted && gate.greeted() {
                        unjoined = Some(now + lobby);
                        listed_until = now + listing;
                    }
                    match received {
                        Received::Game(ClientMessage::Describe { seq }) => {
                            describe(&server, &link.registry, seq).await
                        }
                        Received::Game(ClientMessage::ListPeers { seq, from }) => {
                            relayed(&server, seq, from)
                        }
                        Received::Game(ClientMessage::Lists { seq }) => lists(&server, seq),
                        Received::Game(ClientMessage::UploadMap {
                            seq,
                            rules,
                            size,
                            player,
                            spectators,
                            computers,
                        }) => {
                            let seats = (player, computers);
                            let opening = (seq, rules, seats, spectators.unwrap_or(false));
                            link.open_upload((&place, &limits), opening, size, now)
                        }
                        Received::Game(ClientMessage::SetupBegin { seq, size })
                            if link.bound.is_some() =>
                        {
                            link.begin_setup((&place, &limits), (seq, size), now).await
                        }
                        // A chat line past the connection's burst and rate (E24 M8 T9, R5-5): the
                        // game never has it.
                        Received::Game(ClientMessage::Say { .. })
                            if link.bound.is_some() && !lines.admit(now) =>
                        {
                            refused(Refusal::TooManyLines)
                        }
                        Received::Game(message) => {
                            // The original's stage 2 asks for the games as long as its player
                            // looks (E24 M8 T9, R7-5).
                            if matches!(message, ClientMessage::ListGames { .. }) {
                                let later = (now + lobby).min(listed_until);
                                unjoined = unjoined.map(|at| at.max(later));
                            }
                            match link.route(message, gate.account()).await {
                                Routed::Reply(frame) => frame,
                                Routed::Passed => continue,
                            }
                        }
                        Received::Reply { frame, close } => Frame {
                            text: frame,
                            close,
                            left: None,
                            held: false,
                        },
                        Received::Account(request) => {
                            let at = (&place, conn, &rekeyed);
                            account(&server, &mut gate, at, request).await
                        }
                    }
                }
                Wake::Game(Some(frame)) => {
                    if frame.held {
                        unjoined = None;
                    }
                    if frame.left.is_some() && frame.left == link.bound.as_ref().map(|b| b.passed) {
                        link.unbind().await;
                    }
                    frame
                }
                Wake::Game(None) => goodbye(GoodbyeReason::TooSlow),
                Wake::Idle => goodbye(GoodbyeReason::IdleTimeout),
                Wake::Ping => {
                    next_ping = pings.map(|(every, _)| now + every);
                    let pinged = timeout(idle, transport.ping()).await;
                    heard += now.elapsed();
                    if !matches!(pinged, Ok(true)) {
                        break;
                    }
                    continue;
                }
                // Gone, most likely: its goodbye gets a moment, not the idle timeout.
                Wake::Silent => {
                    let silent = goodbye(GoodbyeReason::IdleTimeout).text;
                    let _ = timeout(LINGER, transport.send(silent)).await;
                    break;
                }
                // What the game still sends goes out before the goodbye, or a seat or a spectator
                // would miss the game's last messages (E16 M7 T1): the select may pick the stop
                // over a frame already waiting, and the game may be between two frames of one
                // answer (E22 M2; a clock seen missing). The game stops too: its last frame closes
                // the connection, in the goodbye's place, or it drops the queue. The frames get one
                // `LINGER` in all (M7's review), so neither a slow reader nor a busy game outlasts
                // the stop's grace.
                Wake::Stop => {
                    let mut last = goodbye(GoodbyeReason::Shutdown);
                    let until = Instant::now() + LINGER;
                    if let Some(bound) = &mut link.bound {
                        while let Ok(Some(queued)) = timeout_at(until, bound.from_game.recv()).await
                        {
                            if queued.close {
                                last = queued;
                                break;
                            }
                            let sent = timeout_at(until, transport.send(queued.text)).await;
                            if !matches!(sent, Ok(true)) {
                                break;
                            }
                        }
                    }
                    last
                }
                Wake::Rekeyed => goodbye(GoodbyeReason::Rekeyed),
                Wake::Queue(Some((text, waits))) => {
                    link.queued = waits;
                    Frame {
                        text,
                        close: false,
                        left: None,
                        held: false,
                    }
                }
                // The task holds a sender of its own: never.
                Wake::Queue(None) => continue,
                Wake::Read => continue,
                Wake::Expired => {
                    link.end_upload().await;
                    refused(Refusal::UploadExpired)
                }
            }
        };
        if was_queued && !link.queued {
            unjoined = Some(now + lobby);
            listed_until = now + listing;
        }
        let writing = Instant::now();
        let sent = timeout(idle, transport.send(frame.text)).await;
        heard += writing.elapsed();
        if frame.close || !matches!(sent, Ok(true)) {
            break;
        }
    }
    link.unbind().await;
    lock(&link.registry).closed(conn);
    if let Some(login) = gate.account() {
        server.sessions().remove(&(login.to_owned(), conn));
    }
    transport.close().await;
}

/// Answers an account's request (E16 M3 T2a) off the connection's task: the answer, or the
/// connection's goodbye when its address failed too many logins. A connection logged in is known
/// by its account with `rekeyed`, which another connection's re-key of the account notifies; its
/// own re-key notifies the others (E16 M3 T3).
async fn account(
    server: &Arc<Service>,
    gate: &mut Connection,
    (place, conn, rekeyed): (&Place, ConnId, &Arc<Notify>),
    request: AccountRequest,
) -> Frame {
    // The login name and key of a login; whether the request may write the player log.
    let (seq, login, changing) = match &request {
        AccountRequest::Login {
            seq,
            login,
            key,
            display,
            ..
        } => (*seq, Some((login.clone(), *key)), display.is_some()),
        AccountRequest::Rekey { seq, .. }
        | AccountRequest::Rename { seq, .. }
        | AccountRequest::SetListed { seq, .. } => (*seq, None, true),
    };
    let now = Instant::now();
    if (login.is_some() && place.barred(now)) || (changing && !place.changing(now)) {
        return goodbye(GoodbyeReason::RateLimited);
    }
    let rekey = match &request {
        AccountRequest::Rekey { key, .. } => Some(*key),
        _ => None,
    };
    // Known by its account before its key is checked: a re-key committed after the check reaches
    // it (one committed before refuses the key).
    let session = login.as_ref().map(|(login, _)| (login.clone(), conn));
    if let (Some(session), Some((_, key))) = (&session, &login) {
        let entry = (*key, Arc::clone(rekeyed));
        server.sessions().insert(session.clone(), entry);
    }
    // The key the connection logged in with, or re-keyed to: a change from a connection whose key
    // the account re-keyed from elsewhere meanwhile is refused (M3's review).
    let by = gate.account().and_then(|login| {
        let sessions = server.sessions();
        sessions.get(&(login.to_owned(), conn)).map(|(key, _)| *key)
    });
    let shared = Arc::clone(server);
    let answer = tokio::task::spawn_blocking(move || shared.accounts.answer(request, by))
        .await
        .unwrap_or(Err(Refusal::BadLogin));
    if let (Err(_), Some(session)) = (&answer, &session) {
        server.sessions().remove(session);
        // A re-key meanwhile signalled this attempt, not the account it may log in as later.
        kicked(rekeyed);
    }
    match answer {
        Ok((account, changed)) => {
            if let Some((login, _)) = login {
                gate.logged_in(login);
            } else if let (true, Some(login), Some(key)) = (changed, gate.account(), rekey) {
                server.rekeyed(login, conn, key);
            }
            Frame {
                text: codec::encode_text(&ServerMessage::Account {
                    seq,
                    display: account.display,
                    listed: account.listed,
                }),
                close: false,
                left: None,
                held: false,
            }
        }
        Err(Refusal::BadLogin) if login.is_some() && !place.failed(Instant::now()) => {
            goodbye(GoodbyeReason::RateLimited)
        }
        Err(reason) => refused(reason),
    }
}

/// The answer to `Describe` (E16 M6 T2): the server's card, signed off the connection's task.
async fn describe(server: &Arc<Service>, registry: &Shared, seq: u32) -> Frame {
    let (server, registry) = (Arc::clone(server), Arc::clone(registry));
    let card = tokio::task::spawn_blocking(move || server.signed_card(&registry));
    match card.await {
        Ok(card) => text(codec::encode_text(&ServerMessage::Described { seq, card })),
        // The runtime shuts down.
        Err(_) => goodbye(GoodbyeReason::Shutdown),
    }
}

/// The answer to `ListPeers` (E16 M6 T3): a page of the cards the server relays that hold now.
fn relayed(server: &Service, seq: u32, from: u32) -> Frame {
    text(codec::encode_text(&server.peers.page(
        seq,
        from,
        card::wall_ms(),
    )))
}

/// The answer to `Lists` (E16 M6 T5): the lists of servers the server serves that hold now.
fn lists(server: &Service, seq: u32) -> Frame {
    text(codec::encode_text(
        &server.peers.lists(seq, card::wall_ms()),
    ))
}

/// What became of a message for the lobby or a game.
enum Routed {
    /// An answer to send.
    Reply(Frame),
    /// Passed to the bound game, which answers.
    Passed,
}

/// A connection's link to the lobby and to the game it is bound to (E16 M2 T1).
struct Link {
    conn: ConnId,
    origin: IpAddr,
    registry: Shared,
    /// The capacity of the connection's queue for a game, in frames and in bytes (E16 M2 T5c).
    queue: (usize, usize),
    bound: Option<Bound>,
    /// The ladders, for the account's rating (E16 M4 T2).
    ladders: Arc<Ladders>,
    /// The accounts, for the display names on a leaderboard (E16 M4 T4).
    accounts: Arc<Accounts>,
    /// Where the connection hears from a ladder's queue.
    to_me: ToConn,
    /// Whether the connection waits in a ladder's queue, matched or not.
    queued: bool,
    /// The host's map the connection uploads (E24 M8 T2c2a).
    upload: Option<Upload>,
}

/// What a piece of an upload did (E24 M8 T2c2a).
enum Pieced {
    /// It was added; more are to come.
    More,
    /// It ended the upload: refused, or whole and answered as a creation.
    Done(Routed),
}

impl Link {
    /// Answers a lobby message, or passes a game message to the game it names or is bound to. A
    /// connection is in at most one game: joining or creating another leaves the first, as a
    /// disconnect would (its seat waits for its token or its account). It opens a game logged in
    /// as `login` (E16 M3 T3).
    async fn route(&mut self, message: ClientMessage, login: Option<&str>) -> Routed {
        let login = login.map(str::to_owned);
        match message {
            ClientMessage::ListGames { seq } => Routed::Reply(Frame {
                text: lock(&self.registry).list(seq),
                close: false,
                left: None,
                held: false,
            }),
            ClientMessage::ListReplays { seq, from } => Routed::Reply(Frame {
                text: lock(&self.registry).replays(seq, from),
                close: false,
                left: None,
                held: false,
            }),
            ClientMessage::FetchArchived { seq, replay } => {
                Routed::Reply(archived(&self.registry, seq, &replay).await)
            }
            ClientMessage::FetchArchivedMap { seq, replay } => {
                Routed::Reply(archived_map(&self.registry, seq, &replay).await)
            }
            ClientMessage::ListLadders { seq } => {
                Routed::Reply(text(lock(&self.registry).ladders(seq)))
            }
            ClientMessage::Leaderboard {
                seq,
                ladder,
                season,
                page,
            } => Routed::Reply(
                self.leaderboard(seq, ladder, Asked::Page { season, page })
                    .await,
            ),
            // The gate let it through logged in only (`Connection::receive`).
            ClientMessage::Standing { seq, ladder } => {
                let own = Asked::Own(login.unwrap_or_default());
                Routed::Reply(self.leaderboard(seq, ladder, own).await)
            }
            ClientMessage::Queue { seq, ladder, bots } => {
                // Outside the registry's lock, and off the task (E16 M4 T7): the ladders' lock
                // waits on a result's sync.
                let (tables, asked, who) =
                    (Arc::clone(&self.ladders), ladder.clone(), login.clone());
                let rating = tokio::task::spawn_blocking(move || {
                    who.map_or(0, |login| tables.points(&asked, &login))
                });
                let rating = rating.await.unwrap_or(0);
                let to = self.to_me.clone();
                // Left out: bots welcome (E16 M4 T5b, SRV-Q21).
                let asked = (seq, ladder.as_str(), bots.unwrap_or(true));
                let (answer, waits) =
                    lock(&self.registry).queue(self.conn, asked, login.as_deref(), (rating, to));
                self.queued = waits;
                Routed::Reply(text(answer))
            }
            ClientMessage::Dequeue { seq } | ClientMessage::DeclineMatch { seq } => {
                let decline = matches!(message, ClientMessage::DeclineMatch { .. });
                let (answer, waits) = lock(&self.registry).dequeue(self.conn, seq, decline);
                self.queued = waits;
                Routed::Reply(text(answer))
            }
            ClientMessage::AcceptMatch { .. } => {
                match registry::accept(&self.registry, self.conn) {
                    Some(refused) => Routed::Reply(text(refused)),
                    None => Routed::Passed,
                }
            }
            ClientMessage::CreateGame {
                seq,
                offer,
                seat,
                spectators,
            } => {
                let watchable = spectators.unwrap_or(true);
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let asked = (offer.as_str(), seat, watchable);
                let creator = (self.conn, to, login);
                match registry::create(&self.registry, self.origin, asked, creator) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((game, to_game)) => {
                        let created = ServerMessage::GameCreated { seq, game };
                        self.switch(game, (to_game, from_game), None, Some(created))
                            .await
                    }
                }
            }
            // Closed to spectators unless its creator opens it (E16 M5 T22b, SRV-Q36).
            ClientMessage::CreateMapGame {
                seq,
                offer,
                player,
                spectators,
                computers,
            } => {
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let creator = (self.conn, to, login);
                let seats = (player, computers);
                let asked = (offer.as_str(), seats, spectators.unwrap_or(false));
                match registry::create_map(&self.registry, self.origin, asked, creator) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((game, to_game)) => {
                        let created = ServerMessage::GameCreated { seq, game };
                        self.switch(game, (to_game, from_game), None, Some(created))
                            .await
                    }
                }
            }
            // A watch of another game than the bound one (E16 M5 T22b): the bound one's own is its
            // session's to refuse (`AlreadyJoined`).
            ClientMessage::GameWatch { game }
                if self.bound.as_ref().is_none_or(|bound| bound.game != game) =>
            {
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let opening = Opening {
                    conn: self.conn,
                    to,
                    login,
                    join: message,
                };
                match registry::watch_map(&self.registry, game, opening) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((to_game, opening)) => {
                        self.switch(game, (to_game, from_game), Some(opening), None)
                            .await
                    }
                }
            }
            // A game in setup (E24 M8 T7b1; design-m8 §8.42): opened by a connection in no game
            // nor setup, its names checked before the lobby hands out an id.
            ClientMessage::OpenSetup {
                seq,
                rules,
                name,
                player,
                load,
            } => {
                if self.bound.is_some() {
                    return Routed::Reply(refused(Refusal::AlreadyJoined));
                }
                if !setup::is_name(&name) || !setup::is_player_name(&player) {
                    return Routed::Reply(refused(Refusal::BadName));
                }
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let opener = (self.conn, to, login);
                let asked = ((rules.as_str(), load), name, player);
                match registry::open_setup(&self.registry, self.origin, asked, opener) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((game, to_game)) => {
                        let opened = ServerMessage::SetupOpened { seq, game };
                        self.switch(game, (to_game, from_game), None, Some(opened))
                            .await
                    }
                }
            }
            // Joined by a connection in no game nor setup; its slot is the setup's to give.
            ClientMessage::JoinSetup { game, .. } => {
                if self.bound.is_some() {
                    return Routed::Reply(refused(Refusal::AlreadyJoined));
                }
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let opening = Opening {
                    conn: self.conn,
                    to,
                    login,
                    join: message,
                };
                match registry::bind_setup(&self.registry, game, opening) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((to_game, opening)) => {
                        self.switch(game, (to_game, from_game), Some(opening), None)
                            .await
                    }
                }
            }
            // A save dropped, by any connection (E24 M8, v168): answered alike, there or not.
            ClientMessage::DropSave { seq, save, key } => {
                let saves = lock(&self.registry).saves();
                let _ = tokio::task::spawn_blocking(move || saves.drop_save(&save, &key)).await;
                Routed::Reply(text(codec::encode_text(&ServerMessage::SaveDropped {
                    seq,
                })))
            }
            // With an upload open, the connection's task takes its pieces before the lobby: here
            // there is none (E24 M8 T2c2a).
            ClientMessage::MapPiece { .. } => Routed::Reply(refused(Refusal::NoUpload)),
            ClientMessage::GameJoin {
                game,
                player,
                ref token,
            } if self.bound.as_ref().is_none_or(|bound| bound.game != game) => {
                let token = token.clone();
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let opening = Opening {
                    conn: self.conn,
                    to,
                    login,
                    join: message,
                };
                let asked = (game, player, token.as_deref());
                match registry::bind_map(&self.registry, asked, opening) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((to_game, opening)) => {
                        self.switch(game, (to_game, from_game), opening, None).await
                    }
                }
            }
            ClientMessage::Join {
                game,
                seat,
                ref token,
            } if self.bound.as_ref().is_none_or(|bound| bound.game != game) => {
                let token = token.clone();
                let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
                let opening = Opening {
                    conn: self.conn,
                    to,
                    login,
                    join: message,
                };
                let asked = (game, seat, token.as_deref());
                match registry::bind(&self.registry, asked, opening) {
                    Err(reason) => Routed::Reply(refused(reason)),
                    Ok((to_game, opening)) => {
                        self.switch(game, (to_game, from_game), opening, None).await
                    }
                }
            }
            message => match &mut self.bound {
                Some(bound) => {
                    let conn = self.conn;
                    bound.passed += 1;
                    // A game that is gone takes nothing, but what it said last may still wait in the
                    // connection's queue, its goodbye too: closing here lost it (E22). The
                    // goodbye, or the queue's end, closes the connection.
                    let _ = bound.to_game.send(ToGame::Message { conn, message }).await;
                    Routed::Passed
                }
                None => Routed::Reply(unbound(&message)),
            },
        }
    }

    /// Opens an upload of a host's map (E24 M8 T2c2a): `UploadMap`'s `opening` (its number, its
    /// rules, its player and computers, whether its game takes spectators) of a file of `size`
    /// bytes at `now`,
    /// within `limits` and a place beside the connection's `place`. Answered `UploadReady` with the
    /// most bytes a piece holds in the frame bound, or refused: another upload open, rules the
    /// server does not have, a size of none or beyond the bound, no place left.
    fn open_upload(
        &mut self,
        (place, limits): (&Place, &Limits),
        (seq, rules, seats, watchable): (u32, String, (u8, Vec<u8>), bool),
        size: u32,
        now: Instant,
    ) -> Frame {
        if self.upload.is_some() {
            return refused(Refusal::UploadOpen);
        }
        if !lock(&self.registry).takes_host_maps(&rules) {
            return refused(Refusal::NoSuchRules);
        }
        let (size, held) = match placed((place, limits), size) {
            Ok(placed) => placed,
            Err(reason) => return refused(reason),
        };
        let (player, computers) = seats;
        let creation = Creation {
            seq,
            rules,
            player,
            computers,
            watchable,
        };
        self.ready((Purpose::Create(creation), seq), (size, held), limits, now)
    }

    /// `SetupBegin` numbered `seq` of a file of `size` bytes from a connection bound to a game (E24
    /// M8 T7b2b), at `now` within `limits` and a place beside the connection's `place`: once the
    /// bound game in setup's thread takes it, its upload opened as [`Link::open_upload`]'s, else
    /// why not (a battle or a whole game: `NoSuchGame`): the setup's own conditions first, in the
    /// original's order, then the upload's (T9, R7-4: a host without a map has no file either).
    async fn begin_setup(
        &mut self,
        (place, limits): (&Place, &Limits),
        (seq, size): (u32, u32),
        now: Instant,
    ) -> Frame {
        let held = match self.upload {
            Some(_) => Err(Refusal::UploadOpen),
            None => placed((place, limits), size),
        };
        let conn = self.conn;
        let (asked, answer) = oneshot::channel();
        let file = held.as_ref().map(|_| ()).map_err(|&reason| reason);
        self.tell(ToGame::Begin { conn, file, asked }).await;
        // A thread that is gone answers nothing: its goodbye is on its way.
        let answer = answer.await.unwrap_or(Err(Refusal::NoSuchGame));
        match answer.and(held) {
            Ok(held) => self.ready((Purpose::Begin, seq), held, limits, now),
            Err(reason) => refused(reason),
        }
    }

    /// Opens the upload of a file of `size` bytes in its place `held` for `purpose`, at `now` within
    /// `limits`: `UploadReady` numbered `seq`, with the most bytes a piece holds in the frame bound.
    fn ready(
        &mut self,
        (purpose, seq): (Purpose, u32),
        (size, held): (usize, UploadPlace),
        limits: &Limits,
        now: Instant,
    ) -> Frame {
        self.upload = Some(Upload::new(purpose, (size, held), now, limits));
        let piece = h3_protocol::upload::piece_bytes(limits.max_frame);
        let piece = u32::try_from(piece).unwrap_or(u32::MAX);
        text(codec::encode_text(&ServerMessage::UploadReady {
            seq,
            piece,
        }))
    }

    /// The open upload ends without its file: a game in setup's Begin is over (E24 M8 T7b2b), its
    /// thread told.
    async fn end_upload(&mut self) {
        let ended = self.upload.take().map(|upload| upload.purpose);
        if matches!(ended, Some(Purpose::Begin)) {
            let conn = self.conn;
            self.tell(ToGame::File { conn, file: None }).await;
        }
    }

    /// Tells the bound game's thread `event`; nothing when there is none, or it is gone.
    async fn tell(&self, event: ToGame) {
        if let Some(bound) = &self.bound {
            let _ = bound.to_game.send(event).await;
        }
    }

    /// Adds the piece numbered `index` of base64 text `data` to the open upload (E24 M8 T2c2a):
    /// one more, or the end, refused (`NoUpload`, `BadPiece`), or whole: then the map is accepted
    /// off the task and its game created, its creator logged in as `login`; or, a game in setup's
    /// Begin's (E24 M8 T7b2b), passed to the setup's thread, which answers.
    async fn piece(&mut self, index: u32, data: &str, login: Option<&str>) -> Pieced {
        let Some(open) = self.upload.as_mut() else {
            return Pieced::Done(Routed::Reply(refused(Refusal::NoUpload)));
        };
        match open.add(index, data) {
            Err(reason) => {
                self.end_upload().await;
                Pieced::Done(Routed::Reply(refused(reason)))
            }
            Ok(()) if !open.whole() => Pieced::More,
            Ok(()) => match self.upload.take().map(Upload::into_file) {
                Some((Purpose::Create(creation), file)) => {
                    Pieced::Done(self.create_uploaded(creation, file, login).await)
                }
                Some((Purpose::Begin, file)) => {
                    let (conn, file) = (self.conn, Some(file));
                    self.tell(ToGame::File { conn, file }).await;
                    Pieced::Done(Routed::Passed)
                }
                None => Pieced::Done(Routed::Reply(refused(Refusal::NoUpload))),
            },
        }
    }

    /// Accepts the uploaded `file` off the task (`registry::accept_host_map`: its parse, its
    /// import, its game's start, within the upload's place) and creates its game, `creation`'s, as
    /// `CreateMapGame` creates an offer's (E24 M8 T2c2a): `GameCreated` with the upload's number, or
    /// why not.
    async fn create_uploaded(
        &mut self,
        creation: Creation,
        file: File,
        login: Option<&str>,
    ) -> Routed {
        let Creation {
            seq,
            rules,
            player,
            computers,
            watchable,
        } = creation;
        let shared = Arc::clone(&self.registry);
        let named = computers.clone();
        let accepted = tokio::task::spawn_blocking(move || {
            let accepted = registry::accept_host_map(&shared, (&rules, &named), file.bytes);
            drop(file.place);
            accepted
        });
        let map = match accepted.await {
            Ok(Ok(map)) => map,
            Ok(Err(why)) => return Routed::Reply(refused(why.refusal())),
            Err(_) => return Routed::Reply(refused(Refusal::MapCannotStart)),
        };
        let (to, from_game) = game::outbox(self.queue.0, self.queue.1);
        let creator = (self.conn, to, login.map(str::to_owned));
        let asked = (map, (player, computers), watchable);
        match registry::create_host_map(&self.registry, self.origin, asked, creator) {
            Err(reason) => Routed::Reply(refused(reason)),
            Ok((game, to_game)) => {
                let created = ServerMessage::GameCreated { seq, game };
                self.switch(game, (to_game, from_game), None, Some(created))
                    .await
            }
        }
    }

    /// Leaves the bound game for `game` (whose binding the registry counted already, its inbox
    /// `to_game`), passes it `opening` unless the registry queued it already (a new or a resumed
    /// game, E16 M2 T5e), and answers `first` if there is one; a game that is gone meanwhile
    /// refuses.
    async fn switch(
        &mut self,
        game: u32,
        (to_game, from_game): (mpsc::Sender<ToGame>, FromGame),
        opening: Option<Opening>,
        first: Option<ServerMessage>,
    ) -> Routed {
        self.unbind().await;
        if let Some(Opening {
            conn,
            to,
            login,
            join,
        }) = opening
        {
            let opened = to_game.send(ToGame::Open { conn, to, login }).await.is_ok()
                && to_game
                    .send(ToGame::Message {
                        conn,
                        message: join,
                    })
                    .await
                    .is_ok();
            if !opened {
                lock(&self.registry).unbind(game, &to_game);
                return Routed::Reply(refused(Refusal::NoSuchGame));
            }
        }
        self.bound = Some(Bound {
            game,
            to_game,
            from_game,
            passed: 1,
        });
        match first {
            Some(message) => Routed::Reply(Frame {
                text: codec::encode_text(&message),
                close: false,
                left: None,
                held: false,
            }),
            None => Routed::Passed,
        }
    }

    /// The answer to `Leaderboard` or `Standing` on the ladder `ladder` (E16 M4 T4), read off the
    /// connection's task: the ladders' lock and the player log's wait on their syncs. A row names
    /// its account's display name as it stands.
    async fn leaderboard(&self, seq: u32, ladder: String, asked: Asked) -> Frame {
        let (tables, players) = (Arc::clone(&self.ladders), Arc::clone(&self.accounts));
        let answer = tokio::task::spawn_blocking(move || -> Result<ServerMessage, Refusal> {
            let board = match &asked {
                Asked::Page { season, page } => tables.page(&ladder, *season, *page),
                Asked::Own(login) => tables.own(&ladder, login),
            }?;
            let names = players.displays(board.rows.iter().map(|(_, login, _)| login.as_str()));
            let rows = (board.rows.into_iter().zip(names))
                .map(|((rank, _, row), (display, bot))| LeaderboardRow {
                    rank,
                    display,
                    rating: ladders::points(row.rating),
                    games: row.games,
                    wins: row.wins,
                    losses: row.losses,
                    draws: row.draws,
                    bot,
                })
                .collect::<Vec<_>>();
            let (season, total) = (board.season, board.total);
            Ok(match asked {
                Asked::Page { .. } => ServerMessage::LeaderboardPage {
                    seq,
                    ladder,
                    season,
                    total,
                    rows,
                },
                Asked::Own(_) => ServerMessage::OwnStanding {
                    seq,
                    ladder,
                    season,
                    total,
                    row: rows.into_iter().next(),
                },
            })
        });
        match answer.await.unwrap_or(Err(Refusal::NoSuchLadder)) {
            Ok(message) => text(codec::encode_text(&message)),
            Err(reason) => refused(reason),
        }
    }

    /// Leaves the bound game, if any: the game hears the connection closed. An upload for its Begin
    /// goes with it (E24 M8 T7b2b).
    async fn unbind(&mut self) {
        if let Some(bound) = self.bound.take() {
            self.upload
                .take_if(|upload| matches!(upload.purpose, Purpose::Begin));
            lock(&self.registry).unbind(bound.game, &bound.to_game);
            let conn = self.conn;
            let _ = bound.to_game.send(ToGame::Closed { conn }).await;
        }
    }
}

/// The place of an upload of a file of `size` bytes within `limits`, beside its connection's
/// `place` (E24 M8 T2c2a), and the size; or why not: none, beyond the bound, no place left.
fn placed((place, limits): (&Place, &Limits), size: u32) -> Result<(usize, UploadPlace), Refusal> {
    let size = usize::try_from(size).unwrap_or(usize::MAX);
    if size == 0 {
        return Err(Refusal::MapUnreadable);
    }
    if size > limits.host_map_file_bytes {
        return Err(Refusal::MapTooLarge);
    }
    let held = place.upload().ok_or(Refusal::TooManyUploads)?;
    Ok((size, held))
}

/// What a leaderboard's request asks for (E16 M4 T4).
enum Asked {
    /// A page of the season's (the current one for `None`).
    Page { season: Option<u32>, page: u32 },
    /// The account's own row in the current season.
    Own(String),
}

/// The answer to `FetchArchived` (E16 M2 T5d): the archive's replay `id` read from its file off
/// the connection's task, or `Refused { NoSuchReplay }` for an id the archive does not list (the
/// file is never named by the client) or a file gone meanwhile.
async fn archived(registry: &Shared, seq: u32, id: &str) -> Frame {
    let Some(path) = lock(registry).replay(id) else {
        return refused(Refusal::NoSuchReplay);
    };
    let read = tokio::task::spawn_blocking(move || std::fs::read_to_string(path)).await;
    match read {
        Ok(Ok(replay)) => Frame {
            text: codec::encode_text(&ServerMessage::Replay { n: 0, seq, replay }),
            close: false,
            left: None,
            held: false,
        },
        _ => refused(Refusal::NoSuchReplay),
    }
}

/// The answer to `FetchArchivedMap` (E24 M8 T2c3b): the map file beside the archive's replay `id`
/// read off the connection's task, sent whole as base64 in `MapFile` (numbered 0);
/// `Refused { NoSuchReplay }` for an id the archive does not list (the file is never named by the
/// client), `Refused { NoMapFile }` for a replay with none beside (a shipped map's, an offer's, a
/// battle's, or gone meanwhile) or one the server does not serve (a shipped map's by its content
/// hash, a file past its bound on a host's map: checked before it is read).
async fn archived_map(registry: &Shared, seq: u32, id: &str) -> Frame {
    let Some((path, maps)) = lock(registry).replay_map(id) else {
        return refused(Refusal::NoSuchReplay);
    };
    let read = tokio::task::spawn_blocking(move || {
        let len = std::fs::metadata(&path).ok()?.len();
        let bytes = maps.within(len).then(|| std::fs::read(&path).ok())??;
        let hash = h3_sim::adventure::replay::map_content_hash(&bytes);
        maps.serves(hash, bytes.len())
            .then(|| h3_protocol::upload::encode(&bytes))
    });
    match read.await {
        Ok(Some(data)) => text(codec::encode_text(&ServerMessage::MapFile {
            n: 0,
            seq,
            data,
        })),
        _ => refused(Refusal::NoMapFile),
    }
}

/// A frame of `text` that keeps the connection open.
const fn text(text: String) -> Frame {
    Frame {
        text,
        close: false,
        left: None,
        held: false,
    }
}

/// `Refused` for a lobby's or a join's refusal; the connection stays open.
fn refused(reason: Refusal) -> Frame {
    Frame {
        text: codec::encode_text(&ServerMessage::Refused { reason }),
        close: false,
        left: None,
        held: false,
    }
}

/// The answer to a game's message from a connection that is in no game: as a game answers a
/// connection without a seat (`NotSeated`; `Leave` closes). A join or a creation never comes here
/// (`Link::route` binds it).
fn unbound(message: &ClientMessage) -> Frame {
    let seq = match message {
        ClientMessage::Leave {} => return goodbye(GoodbyeReason::Left),
        ClientMessage::GameCommand { seq, .. }
        | ClientMessage::GameQuery { seq, .. }
        | ClientMessage::Resign { seq }
        | ClientMessage::FetchMap { seq }
        | ClientMessage::GameAuto { seq, .. }
        | ClientMessage::GameAutoAnswer { seq, .. }
        | ClientMessage::SaveGame { seq, .. } => {
            return text(codec::encode_text(&ServerMessage::GameRejected {
                n: 0,
                seq: *seq,
                code: GameReject::NotSeated {},
            }));
        }
        // A game in setup's request (E24 M8 T7b1): the connection is in none. Its opening and its
        // join are routed (`Link::route`): never here.
        ClientMessage::OpenSetup { .. }
        | ClientMessage::JoinSetup { .. }
        | ClientMessage::SetupMaps { .. }
        | ClientMessage::SetupSelect { .. }
        | ClientMessage::SetupHeroes { .. }
        | ClientMessage::SetupColours { .. }
        | ClientMessage::SetupLook { .. }
        | ClientMessage::SetupSet { .. }
        | ClientMessage::SetupOptions { .. }
        | ClientMessage::SetupPanel { .. }
        | ClientMessage::SetupBegin { .. }
        | ClientMessage::SetupSelectSave { .. }
        | ClientMessage::SetupLoad { .. } => return refused(Refusal::NoSuchGame),
        // A chat line (E24 M8 T5b2c4a), a turn's word (T10) and a trade's held artifact (M6 T9) have
        // no number: as a game answers a connection without a seat.
        ClientMessage::Say { .. }
        | ClientMessage::TurnBegun { .. }
        | ClientMessage::ScreenBegun { .. }
        | ClientMessage::TradeHeld { .. } => {
            return text(codec::encode_text(&ServerMessage::GameRejected {
                n: 0,
                seq: 0,
                code: GameReject::NotSeated {},
            }));
        }
        ClientMessage::Command { seq, .. }
        | ClientMessage::Query { seq, .. }
        | ClientMessage::FetchReplay { seq }
        | ClientMessage::FetchRecord { seq }
        | ClientMessage::Pause { seq }
        | ClientMessage::SetSpectators { seq, .. }
        | ClientMessage::ListGames { seq }
        | ClientMessage::CreateGame { seq, .. }
        | ClientMessage::CreateMapGame { seq, .. }
        | ClientMessage::UploadMap { seq, .. }
        | ClientMessage::ListReplays { seq, .. }
        | ClientMessage::FetchArchived { seq, .. }
        | ClientMessage::FetchArchivedMap { seq, .. }
        | ClientMessage::Login { seq, .. }
        | ClientMessage::Rekey { seq, .. }
        | ClientMessage::Rename { seq, .. }
        | ClientMessage::SetListed { seq, .. }
        | ClientMessage::ListLadders { seq }
        | ClientMessage::Queue { seq, .. }
        | ClientMessage::Dequeue { seq }
        | ClientMessage::AcceptMatch { seq }
        | ClientMessage::DeclineMatch { seq }
        | ClientMessage::DropSave { seq, .. }
        | ClientMessage::Leaderboard { seq, .. }
        | ClientMessage::Standing { seq, .. }
        | ClientMessage::ProposePause { seq, .. }
        | ClientMessage::AnswerPause { seq, .. }
        | ClientMessage::Describe { seq }
        | ClientMessage::ListPeers { seq, .. }
        | ClientMessage::Lists { seq } => *seq,
        ClientMessage::Hello { .. }
        | ClientMessage::Ping { .. }
        | ClientMessage::MapPiece { .. }
        | ClientMessage::Join { .. }
        | ClientMessage::GameJoin { .. }
        | ClientMessage::GameWatch { .. } => 0,
    };
    Frame {
        text: codec::encode_text(&ServerMessage::Rejected {
            n: 0,
            seq,
            code: RejectCode::NotSeated,
        }),
        close: false,
        left: None,
        held: false,
    }
}

/// The last frame on a connection.
fn goodbye(reason: GoodbyeReason) -> Frame {
    Frame {
        text: codec::encode_text(&ServerMessage::Goodbye { reason }),
        close: true,
        left: None,
        held: false,
    }
}

/// One address's open connections and their messages per second (E16 M2 T5b), and its uploads
/// open (E24 M8 T2c2a), which may outlive its connections: a setup's file is judged on the setup's
/// thread (E24 M8 T9).
#[derive(Debug)]
struct Address {
    connections: usize,
    rate: Rate,
    uploads: usize,
}

impl Address {
    /// Whether nothing of the address is open: it is forgotten.
    const fn idle(&self) -> bool {
        self.connections == 0 && self.uploads == 0
    }
}

/// The open connections, in total and per address; the addresses' failed logins (E16 M3 T2a),
/// kept beyond their connections for the window.
#[derive(Debug, Default)]
pub(crate) struct Counts {
    total: usize,
    /// The hosts' maps uploading (E24 M8 T2c2a).
    uploads: usize,
    by_address: BTreeMap<IpAddr, Address>,
    failures: BTreeMap<IpAddr, Rate>,
    /// The addresses' requests that may write the player log, kept beyond their connections for
    /// the window (E16 M3's review).
    changes: BTreeMap<IpAddr, Rate>,
}

/// The address a connection counts as in the limits per address (E16 M3 T4b): an IPv4 address
/// itself, also one mapped into IPv6; an IPv6 address its /64 prefix, the block one host usually
/// has, so that a host does not escape the limits by changing its interface identifier.
pub(crate) fn counted(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from(u128::from(v6) & !u128::from(u64::MAX))),
        v4 => v4,
    }
}

/// The client's address a trusted proxy names in the handshake (E16 M3 T4b): the last entry of
/// its last `X-Forwarded-For` header, the address the proxy itself saw; none if it does not read.
fn forwarded_for(request: &Request) -> Option<IpAddr> {
    let header = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .next_back()?;
    let last = header.to_str().ok()?.rsplit(',').next()?.trim();
    last.parse::<IpAddr>().ok()
}

/// What a handshake keeps of its request (E16 M3 T4b): the client a trusted proxy names.
struct Forwarded {
    /// Whether the peer is a trusted proxy: only then is the header read.
    proxied: bool,
    /// The client it names.
    client: Arc<Mutex<Option<IpAddr>>>,
}

impl Callback for Forwarded {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        if self.proxied {
            *self.client.lock().unwrap_or_else(PoisonError::into_inner) = forwarded_for(request);
        }
        Ok(response)
    }
}

/// A counted connection; dropping it releases its place.
#[derive(Debug)]
pub(crate) struct Place {
    counts: Arc<Mutex<Counts>>,
    address: IpAddr,
    /// Whether it counts for its address too, or in the total only (E16 M3 T4b: a trusted proxy's
    /// connection before its handshake names the client).
    per_address: bool,
    /// The address's failed logins a minute.
    failed_logins: u32,
    /// The address's requests that may write the player log, an hour.
    account_changes: u32,
    /// The uploads open at once, in total and from one address (E24 M8 T2c2a).
    uploads: (usize, usize),
}

impl Place {
    /// A place for a connection from `address` (as [`counted`]), if the limits leave one.
    fn take(counts: &Arc<Mutex<Counts>>, address: IpAddr, limits: &Limits) -> Option<Self> {
        let address = counted(address);
        let mut c = counts.lock().unwrap_or_else(PoisonError::into_inner);
        let here = c.by_address.get(&address).map_or(0, |a| a.connections);
        if c.total >= limits.connections || here >= limits.connections_per_address {
            return None;
        }
        c.total += 1;
        let rate = || Rate::new(limits.messages_per_address);
        let entry = c.by_address.entry(address);
        entry
            .or_insert_with(|| Address {
                connections: 0,
                rate: rate(),
                uploads: 0,
            })
            .connections += 1;
        Some(Self {
            counts: Arc::clone(counts),
            address,
            per_address: true,
            failed_logins: limits.failed_logins_per_address,
            account_changes: limits.account_changes_per_address,
            uploads: (limits.host_map_uploads, limits.host_map_uploads_per_address),
        })
    }

    /// A place in the total only for a connection from the trusted proxy `proxy` (E16 M3 T4b),
    /// until its handshake names the client, if the limit leaves one.
    fn proxied(counts: &Arc<Mutex<Counts>>, proxy: IpAddr, limits: &Limits) -> Option<Self> {
        let mut c = counts.lock().unwrap_or_else(PoisonError::into_inner);
        if c.total >= limits.connections {
            return None;
        }
        c.total += 1;
        Some(Self {
            counts: Arc::clone(counts),
            address: proxy,
            per_address: false,
            failed_logins: limits.failed_logins_per_address,
            account_changes: limits.account_changes_per_address,
            uploads: (limits.host_map_uploads, limits.host_map_uploads_per_address),
        })
    }

    /// Whether the address failed its logins of the minute at `now` (E16 M3 T2a).
    fn barred(&self, now: Instant) -> bool {
        let c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.failures.get(&self.address).is_some_and(|r| r.full(now))
    }

    /// Counts a failed login of the address at `now`; `false` beyond its limit (E16 M3 T2a). The
    /// addresses whose minute is over are forgotten.
    fn failed(&self, now: Instant) -> bool {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.failures.retain(|_, rate| !rate.over(now));
        let limit = self.failed_logins;
        c.failures
            .entry(self.address)
            .or_insert_with(|| Rate::per(limit, FAILED_LOGINS_WINDOW))
            .admit(now)
    }

    /// Counts a request of the address that may write the player log at `now`; `false` beyond its
    /// limit (E16 M3's review). The addresses whose hour is over are forgotten.
    fn changing(&self, now: Instant) -> bool {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.changes.retain(|_, rate| !rate.over(now));
        let limit = self.account_changes;
        c.changes
            .entry(self.address)
            .or_insert_with(|| Rate::per(limit, ACCOUNT_CHANGES_WINDOW))
            .admit(now)
    }

    /// A place for an upload of the connection (E24 M8 T2c2a), if the limits leave one: in the
    /// total, and its address's (a trusted proxy's connection before its handshake names the
    /// client has none).
    fn upload(&self) -> Option<UploadPlace> {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        let (total, per_address) = self.uploads;
        if c.uploads >= total {
            return None;
        }
        let address = if self.per_address {
            let a = c.by_address.get_mut(&self.address)?;
            if a.uploads >= per_address {
                return None;
            }
            a.uploads += 1;
            Some(self.address)
        } else {
            None
        };
        c.uploads += 1;
        Some(UploadPlace {
            counts: Arc::clone(&self.counts),
            address,
        })
    }

    /// Counts a message of the address at `now`; `false` beyond its limit (E16 M2 T5b).
    fn admit(&self, now: Instant) -> bool {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.by_address
            .get_mut(&self.address)
            .is_some_and(|a| a.rate.admit(now))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.total = c.total.saturating_sub(1);
        if !self.per_address {
            return;
        }
        if let Some(a) = c.by_address.get_mut(&self.address) {
            a.connections = a.connections.saturating_sub(1);
            if a.idle() {
                c.by_address.remove(&self.address);
            }
        }
    }
}

/// An upload's place among the server's and its address's (E24 M8 T2c2a); dropping it releases
/// it.
#[derive(Debug)]
pub(crate) struct UploadPlace {
    counts: Arc<Mutex<Counts>>,
    /// Its address, where it counts there too.
    address: Option<IpAddr>,
}

impl UploadPlace {
    /// A place among no server's (tests).
    #[cfg(test)]
    pub(crate) fn alone() -> Self {
        Self {
            counts: Arc::default(),
            address: None,
        }
    }
}

impl Drop for UploadPlace {
    fn drop(&mut self) {
        let mut c = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        c.uploads = c.uploads.saturating_sub(1);
        let Some(address) = self.address else {
            return;
        };
        if let Some(a) = c.by_address.get_mut(&address) {
            a.uploads = a.uploads.saturating_sub(1);
            if a.idle() {
                c.by_address.remove(&address);
            }
        }
    }
}

/// Accepts connections until the server stops (`stop`, E16 M2 T5a): a connection beyond the
/// limits is closed at once, every other one gets its WebSocket handshake and its task. A trusted
/// proxy's connection is counted by its client's address after the handshake, and closed then if
/// that address has no place (E16 M3 T4b). Once stopped, it waits for the open connections to
/// close, for a grace.
pub(crate) async fn listen(
    listener: TcpListener,
    registry: Shared,
    limits: Limits,
    server: Arc<Service>,
    mut stop: watch::Receiver<bool>,
) {
    let counts = Arc::clone(&server.counts);
    let mut next = 0u64;
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            () = stopped(&mut stop) => break,
        };
        let Ok((stream, peer)) = accepted else {
            continue;
        };
        // Each frame goes out at once: an answer of two (the events, then the turn) else waits for
        // the client's delayed acknowledgement of the first, 40 ms.
        let _ = stream.set_nodelay(true);
        let peer = peer.ip().to_canonical();
        let proxied = server.proxies.iter().any(|proxy| proxy.contains(peer));
        let place = if proxied {
            Place::proxied(&counts, peer, &limits)
        } else {
            Place::take(&counts, peer, &limits)
        };
        let Some(place) = place else {
            drop(stream);
            continue;
        };
        next += 1;
        let conn = ConnId(next);
        let (registry, server, stop) = (Arc::clone(&registry), Arc::clone(&server), stop.clone());
        let counts = Arc::clone(&counts);
        tokio::spawn(async move {
            let config = websocket_config(&limits);
            let client = Arc::new(Mutex::new(None));
            let read = Forwarded {
                proxied,
                client: Arc::clone(&client),
            };
            let handshake =
                tokio_tungstenite::accept_hdr_async_with_config(stream, read, Some(config));
            let idle = Duration::from_millis(limits.idle_timeout_ms);
            let Ok(Ok(mut socket)) = timeout(idle, handshake).await else {
                return;
            };
            let place = if proxied {
                let client = client.lock().unwrap_or_else(PoisonError::into_inner).take();
                drop(place);
                match Place::take(&counts, client.unwrap_or(peer), &limits) {
                    Some(place) => place,
                    None => return Transport::close(&mut socket).await,
                }
            } else {
                place
            };
            serve(socket, conn, place, registry, limits, server, stop).await;
        });
    }
    // Stopped: no new connection; the open ones close, each after its goodbye, within a grace.
    drop(listener);
    let grace = Instant::now() + SHUTDOWN_GRACE;
    let open = || counts.lock().unwrap_or_else(PoisonError::into_inner).total;
    while open() > 0 && Instant::now() < grace {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// How long a stopping server waits for its connections to close: each one's frames its game
/// queued before the stop take at most one `LINGER` (M7's review), its goodbye and close about two
/// more.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

#[cfg(test)]
mod tests {
    use h3_protocol::wire::Seat;

    use super::*;
    use crate::ids::GameIds;
    use crate::registry::Registry;

    #[test]
    fn an_address_counts_by_its_ipv6_prefix() {
        let ip = |text: &str| text.parse::<IpAddr>().unwrap();
        assert_eq!(counted(ip("203.0.113.9")), ip("203.0.113.9"));
        assert_eq!(counted(ip("::ffff:203.0.113.9")), ip("203.0.113.9"));
        assert_eq!(counted(ip("2001:db8:1:2:3:4:5:6")), ip("2001:db8:1:2::"));
    }

    #[test]
    fn a_proxys_header_names_the_client_by_its_last_entry() {
        let forwarded = |headers: &[&str]| {
            let mut request = Request::builder();
            for value in headers {
                request = request.header("X-Forwarded-For", *value);
            }
            forwarded_for(&request.body(()).unwrap())
        };
        let ip = |text: &str| Some(text.parse::<IpAddr>().unwrap());
        assert_eq!(forwarded(&["203.0.113.1"]), ip("203.0.113.1"));
        assert_eq!(forwarded(&["10.0.0.1, 203.0.113.1 "]), ip("203.0.113.1"));
        assert_eq!(forwarded(&["10.0.0.1", "2001:db8::1"]), ip("2001:db8::1"));
        assert_eq!(forwarded(&[]), None);
        assert_eq!(forwarded(&["203.0.113.1, unknown"]), None);
    }

    /// A transport over channels.
    #[derive(Debug)]
    struct Fake {
        inbound: mpsc::UnboundedReceiver<Incoming>,
        outbound: mpsc::UnboundedSender<String>,
    }

    impl Transport for Fake {
        async fn recv(&mut self) -> Option<Incoming> {
            self.inbound.recv().await
        }

        async fn send(&mut self, text: String) -> bool {
            self.outbound.send(text).is_ok()
        }

        async fn ping(&mut self) -> bool {
            self.outbound.send(String::from(PING)).is_ok()
        }

        async fn close(&mut self) {}
    }

    /// What the fake transport sends for a ping.
    const PING: &str = "<ping>";

    /// A connection's task over a fake transport, with game 7 hosted in its registry.
    struct Rig {
        /// What the client sends.
        client: mpsc::UnboundedSender<Incoming>,
        /// What the task sent the client.
        sent: mpsc::UnboundedReceiver<String>,
        /// What the task told game 7.
        inbox: mpsc::Receiver<ToGame>,
        registry: Shared,
        /// The server's stop.
        stop: watch::Sender<bool>,
        task: tokio::task::JoinHandle<()>,
    }

    impl Rig {
        fn new() -> Self {
            Self::with(Limits::default())
        }

        /// A rig within `limits`, one game in total.
        fn with(limits: Limits) -> Self {
            let (client, inbound) = mpsc::unbounded_channel();
            let (outbound, sent) = mpsc::unbounded_channel();
            let (game, inbox) = mpsc::channel(8);
            let limits = Limits {
                games: 1,
                games_per_address: 1,
                ..limits
            };
            let accounts = Arc::new(
                Accounts::open(
                    &std::env::temp_dir().join(format!("h3-net-{:016x}", game::os_u64().unwrap())),
                    Box::new(crate::accounts::Ed25519),
                )
                .unwrap(),
            );
            let server = crate::config::Server::default();
            let ladders = Arc::new(Ladders::default());
            let maps = Arc::new(crate::whole::host::Store::new(
                &server.data,
                crate::shipped::Shipped::default(),
                usize::MAX,
            ));
            let kept = limits.saves();
            let saves = crate::saves::Saves::open(&server.data, kept, Arc::clone(&maps));
            let stores = game::Stores {
                accounts: Arc::clone(&accounts),
                ladders: Arc::clone(&ladders),
                ids: Arc::new(GameIds::open(&server.data).unwrap()),
                maps,
                saves: Arc::new(saves),
            };
            let mut registry = Registry::new((vec![], vec![], vec![]), &limits, server, stores);
            registry.host(7, game);
            let registry = Arc::new(Mutex::new(registry));
            let counts = Arc::new(Mutex::new(Counts::default()));
            let place = Place::take(&counts, [127, 0, 0, 1].into(), &limits).unwrap();
            let key = ServerKey::from_seed([5; 32]);
            let template = card::tests::template(&key);
            let card = Cards::new(template, (86_400_000, true), Vec::new()).unwrap();
            let (stop, stopping) = watch::channel(false);
            let task = tokio::spawn(serve(
                Fake { inbound, outbound },
                ConnId(4),
                place,
                Arc::clone(&registry),
                limits,
                Arc::new(Service {
                    program: String::from("s"),
                    id: String::from("ws://s"),
                    addresses: Vec::new(),
                    key,
                    anonymous: true,
                    accounts,
                    sessions: Mutex::default(),
                    proxies: Vec::new(),
                    ladders,
                    card,
                    peers: Arc::new(
                        Peers::new(&[], &crate::config::Discovery::default(), [0; 32]).unwrap(),
                    ),
                    counts,
                }),
                stopping,
            ));
            Self {
                client,
                sent,
                inbox,
                registry,
                stop,
                task,
            }
        }

        /// The client sends `message`.
        fn says(&self, message: &ClientMessage) {
            let text = codec::encode_text(message);
            self.client.send(Incoming::Text(text)).unwrap();
        }

        /// The next frame the task sent the client, within a moment.
        async fn next(&mut self) -> Option<String> {
            timeout(Duration::from_secs(5), self.sent.recv())
                .await
                .ok()?
        }

        /// The next thing the task told the game, within a moment.
        async fn told(&mut self) -> Option<ToGame> {
            timeout(Duration::from_secs(5), self.inbox.recv())
                .await
                .ok()?
        }

        /// The client's hello and its join of game 7's `seat`: the game's queue to the client.
        async fn joined(&mut self, seat: Seat) -> game::Outbox {
            self.says(&ClientMessage::Hello {
                protocol: h3_protocol::PROTOCOL_VERSION,
                client: String::new(),
                name: String::new(),
                nonce: "00".repeat(32),
                address: String::from("ws://s"),
            });
            self.says(&join(seat));
            assert!(self.next().await.unwrap().contains("Welcome"));
            let Some(ToGame::Open { conn, to, login }) = self.told().await else {
                panic!("no open")
            };
            assert_eq!((conn, login), (ConnId(4), None));
            assert!(matches!(
                self.told().await,
                Some(ToGame::Message {
                    message: ClientMessage::Join { game: 7, .. },
                    ..
                })
            ));
            to
        }
    }

    /// A join of game 7's `seat`.
    fn join(seat: Seat) -> ClientMessage {
        ClientMessage::Join {
            game: 7,
            seat,
            token: None,
        }
    }

    /// A frame from the game, `left` after the connection's `k`-th message if `Some(k)`, else to
    /// a connection in the game.
    fn frame(text: &str, left: Option<u64>) -> Frame {
        Frame {
            text: String::from(text),
            close: false,
            left,
            held: left.is_none(),
        }
    }

    #[tokio::test]
    async fn a_connection_whose_queue_the_game_dropped_is_too_slow() {
        let mut rig = Rig::new();
        let to = rig.joined(Seat::Attacker).await;
        assert!(to.offer(frame("first", None)));
        drop(to);
        assert_eq!(rig.next().await.as_deref(), Some("first"));
        let too_slow = goodbye(GoodbyeReason::TooSlow).text;
        assert_eq!(rig.next().await, Some(too_slow));
        assert!(matches!(
            rig.told().await,
            Some(ToGame::Closed { conn: ConnId(4) })
        ));
        rig.task.await.unwrap();
        // The connection left the game it was bound to.
        assert!(lock(&rig.registry).close_if_idle(7));
    }

    /// E22 M2: a stop between two frames of a game's answer cuts none off: the connection says
    /// goodbye with the game's own last frame, or once the game is gone.
    #[tokio::test]
    async fn a_stop_waits_for_the_rest_of_what_the_game_sends() {
        for closes in [true, false] {
            let mut rig = Rig::new();
            let to = rig.joined(Seat::Attacker).await;
            assert!(to.offer(frame("accepted", None)));
            assert_eq!(rig.next().await.as_deref(), Some("accepted"));
            rig.stop.send_replace(true);
            // The task sees the stop, its queue empty, before the game sends on.
            for _ in 0..100 {
                tokio::task::yield_now().await;
            }
            assert!(to.offer(frame("clock", None)));
            if closes {
                to.last(goodbye(GoodbyeReason::Shutdown));
            }
            drop(to);
            assert_eq!(rig.next().await.as_deref(), Some("clock"));
            let shutdown = goodbye(GoodbyeReason::Shutdown).text;
            assert_eq!(rig.next().await, Some(shutdown));
            assert_eq!(rig.next().await, None, "one goodbye");
            rig.task.await.unwrap();
        }
    }

    /// E22 M2: a game that says nothing at a stop holds its connection up for one `LINGER`, no
    /// longer: the connection says goodbye itself.
    #[tokio::test]
    async fn a_stop_waits_for_a_silent_game_no_longer_than_its_linger() {
        let mut rig = Rig::new();
        let to = rig.joined(Seat::Attacker).await;
        rig.stop.send_replace(true);
        let stopped = Instant::now();
        let shutdown = goodbye(GoodbyeReason::Shutdown).text;
        assert_eq!(rig.next().await, Some(shutdown));
        assert!(stopped.elapsed() >= LINGER, "it waited for the game");
        assert_eq!(rig.next().await, None, "one goodbye");
        rig.task.await.unwrap();
        // The game's end of the queue was there all along.
        drop(to);
    }

    /// E16 M2 T5b: a frame marked `left` after the connection's last message to the game makes it
    /// leave the game; one marked after an earlier message does not (a join that followed may
    /// have taken a seat).
    #[tokio::test]
    async fn a_refused_join_leaves_the_game_unless_another_message_followed() {
        let mut rig = Rig::new();
        let to = rig.joined(Seat::Attacker).await;
        // A second join, passed before the game's answer to the first.
        rig.says(&join(Seat::Defender));
        assert!(matches!(rig.told().await, Some(ToGame::Message { .. })));
        assert!(to.offer(frame("refused", Some(1))));
        assert!(to.offer(frame("joined", None)));
        assert_eq!(rig.next().await.as_deref(), Some("refused"));
        assert_eq!(
            rig.next().await.as_deref(),
            Some("joined"),
            "still in the game"
        );
        assert_eq!(
            to.queued(),
            0,
            "the task took off what it took out (E16 M2 T5c)"
        );
        rig.says(&join(Seat::Attacker));
        assert!(matches!(rig.told().await, Some(ToGame::Message { .. })));
        assert!(to.offer(frame("refused", Some(3))));
        assert_eq!(rig.next().await.as_deref(), Some("refused"));
        assert!(matches!(
            rig.told().await,
            Some(ToGame::Closed { conn: ConnId(4) })
        ));
        assert!(lock(&rig.registry).close_if_idle(7));
    }

    /// E22: a message that finds the game gone does not close the connection before the client
    /// was sent what the game said last.
    #[tokio::test]
    async fn a_message_to_a_game_that_is_gone_leaves_its_goodbye_to_be_sent() {
        let mut rig = Rig::new();
        let to = rig.joined(Seat::Attacker).await;
        rig.inbox.close();
        let command = h3_protocol::wire::Command::Wait {};
        rig.says(&ClientMessage::Command { seq: 1, command });
        // The task takes the message before there is a frame to choose: both waiting, it picks one
        // at random.
        tokio::task::yield_now().await;
        assert!(to.offer(frame("the end", None)));
        let ended = goodbye(GoodbyeReason::CommandLimit);
        let text = ended.text.clone();
        to.last(ended);
        assert_eq!(rig.next().await.as_deref(), Some("the end"));
        assert_eq!(rig.next().await, Some(text));
        rig.task.await.unwrap();
    }

    /// SRV-Q20: a client that answers the pings stays, one that falls silent is gone within the
    /// ping timeout, long before the idle timeout, and leaves its game.
    #[tokio::test]
    async fn a_connection_that_stops_answering_pings_closes() {
        let mut rig = Rig::with(Limits {
            ping_every_ms: 100,
            ping_timeout_ms: 300,
            ..Limits::default()
        });
        let _to = rig.joined(Seat::Attacker).await;
        let begun = Instant::now();
        while begun.elapsed() < Duration::from_millis(800) {
            assert_eq!(rig.next().await.as_deref(), Some(PING));
            rig.client.send(Incoming::Control).unwrap();
        }
        // Silent from here: pings, then the goodbye, and the game hears the connection close.
        let silent = Instant::now();
        let goodbye = goodbye(GoodbyeReason::IdleTimeout).text;
        let mut pings = 0;
        loop {
            match rig.next().await {
                Some(text) if text == PING => pings += 1,
                Some(text) => {
                    assert_eq!(text, goodbye);
                    break;
                }
                None => panic!("no goodbye"),
            }
        }
        assert!(pings >= 2, "{pings} pings");
        assert!(
            silent.elapsed() < Duration::from_secs(2),
            "{:?}",
            silent.elapsed()
        );
        assert!(matches!(
            rig.told().await,
            Some(ToGame::Closed { conn: ConnId(4) })
        ));
        rig.task.await.unwrap();
    }

    #[test]
    fn the_rate_counts_messages_per_second() {
        let start = Instant::now();
        let mut rate = Rate::new(2);
        rate.since = start;
        assert!(rate.admit(start));
        assert!(rate.admit(start + Duration::from_millis(500)));
        assert!(!rate.admit(start + Duration::from_millis(900)));
        assert!(
            rate.admit(start + Duration::from_millis(1000)),
            "a new second"
        );
    }

    #[test]
    fn a_burst_of_lines_passes_then_the_rate() {
        // Three a second after ten at once; a refused line takes nothing, a quiet spell gives back
        // no more than the burst.
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut lines = Lines::new(3, 10, start);
        let passed = |lines: &mut Lines, ms, tries: usize| {
            (0..tries).filter(|_| lines.admit(at(ms))).count()
        };
        assert_eq!(passed(&mut lines, 0, 15), 10);
        assert_eq!(passed(&mut lines, 300, 5), 0);
        assert_eq!(passed(&mut lines, 340, 5), 1);
        assert_eq!(passed(&mut lines, 1_340, 5), 3);
        assert_eq!(passed(&mut lines, 60_000, 15), 10);
        // One at a time, whatever the burst.
        let mut lines = Lines::new(1, 1, start);
        assert_eq!(
            [0, 999, 1_000].map(|ms| lines.admit(at(ms))),
            [true, false, true]
        );
    }

    #[test]
    fn places_are_limited_in_total_and_per_address_and_released() {
        let counts = Arc::new(Mutex::new(Counts::default()));
        let limits = Limits {
            connections: 3,
            connections_per_address: 2,
            ..Limits::default()
        };
        let (a, b): (IpAddr, IpAddr) = ([127, 0, 0, 1].into(), [10, 0, 0, 1].into());
        let first = Place::take(&counts, a, &limits).unwrap();
        let second = Place::take(&counts, a, &limits).unwrap();
        assert!(Place::take(&counts, a, &limits).is_none(), "per address");
        let third = Place::take(&counts, b, &limits).unwrap();
        assert!(Place::take(&counts, b, &limits).is_none(), "in total");
        // The address's connections share its rate (E16 M2 T5b); another address has its own.
        let now = Instant::now();
        let shared = (0..limits.messages_per_address).all(|i| {
            let place = if i % 2 == 0 { &first } else { &second };
            place.admit(now)
        });
        assert!(shared && !first.admit(now) && !second.admit(now));
        assert!(third.admit(now));
        drop(first);
        assert!(Place::take(&counts, a, &limits).is_some());
        drop((second, third));
        let c = counts.lock().unwrap();
        assert_eq!((c.total, c.by_address.len()), (0, 0));
    }

    /// E24 M8 T2c2a: a host's map's uploads hold places in total and per address, released when
    /// they end; a trusted proxy's connection before its handshake counts in the total only.
    #[test]
    fn uploads_are_limited_in_total_and_per_address_and_released() {
        let counts = Arc::new(Mutex::new(Counts::default()));
        let limits = Limits {
            host_map_uploads: 2,
            host_map_uploads_per_address: 1,
            ..Limits::default()
        };
        let address = |last: u8| IpAddr::from([10, 0, 0, last]);
        let places = [1, 1, 2, 3].map(|last| Place::take(&counts, address(last), &limits).unwrap());
        let first = places[0].upload().unwrap();
        assert!(places[1].upload().is_none(), "per address");
        let second = places[2].upload().unwrap();
        assert!(places[3].upload().is_none(), "in total");
        drop(first);
        assert!(places[1].upload().is_some(), "released, at once again");
        let third = places[3].upload().unwrap();
        drop((second, third));
        let proxy = Place::proxied(&counts, address(9), &limits).unwrap();
        let proxied = proxy.upload().unwrap();
        {
            let c = counts.lock().unwrap();
            assert_eq!(c.uploads, 1);
            assert!(c.by_address.values().all(|a| a.uploads == 0));
        }
        drop(proxied);
        assert_eq!(counts.lock().unwrap().uploads, 0);
        // An upload that outlives its address's connections (a setup's file, judged on the setup's
        // thread) still counts for the address (E24 M8 T9), which is forgotten with it.
        let judged = places[3].upload().unwrap();
        drop((places, proxy));
        let again = Place::take(&counts, address(3), &limits).unwrap();
        assert!(again.upload().is_none(), "the address's is still judged");
        drop(judged);
        assert!(again.upload().is_some());
        let last = again.upload().unwrap();
        drop(again);
        assert_eq!(counts.lock().unwrap().by_address.len(), 1);
        drop(last);
        let c = counts.lock().unwrap();
        assert_eq!((c.total, c.uploads, c.by_address.len()), (0, 0, 0));
    }
}
