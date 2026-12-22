//! The registry (E16 M2 T1): the lobby ([`h3_protocol::lobby`]) and each game's inbox, shared by
//! the connection tasks and the games' threads behind one lock. A connection task looks a game up
//! and binds to it, or creates one; a game's thread reports where it is, and leaves when it is not
//! running and no connection is bound to it. Binding and leaving happen under the same lock, so a
//! connection never binds to a game that has left. No file is read or written under the lock (E16
//! M2 T5e): a new or resumed game makes its journal ready on its own thread, its creator's or
//! resumer's join already first in its inbox.
//!
//! At start, before the server listens, the games whose journals the data directory holds are
//! restored and listed again (E16 M2 T2). A paused game has no thread: the registry keeps its
//! seats' tokens and accounts, and a join with a seat's token, or as its account, restores it from
//! its journal (E16 M2 T3, M3 T3). A whole game's the same (E16 M5 T9b: its journals in
//! `<data>/whole/`, restored after the battles'; paused, [`Hosted::PausedMap`]).
//!
//! The server's life (E16 M2 T5a): a sweep ticks every game's thread, which pauses a running game
//! whose seats stayed empty, and voids a paused game nobody resumed in time; a drain refuses new
//! games and ends the waiting ones (a running whole game plays on, and the drain does not wait for
//! it: E16 M5 T9b); a stop ends every game's thread, their journals kept.
//!
//! The ladders' queues (E16 M4 T2; [`h3_protocol::ladder`]) live here too: a queued connection
//! hears from its queue through a channel of its own; a match both players accepted becomes a game
//! of its ladder's pool whose seats are the two accounts' from the start, created as the server's
//! own (no client's limit applies), and listed with its ladder until it is over.
//!
//! The games in setup (E24 M8 T7b1; design-m8 §8.42): listed in the lobby beside the games and
//! counted as a whole game's creation, each on a thread of its own (`crate::setup`), live until it
//! ends (no journal: a stop ends it, a restart has none).
//!
//! Provisional (E16 M2 T1–T3, T5e): the lock, the origin (the client's address), a creation whose
//! thread does not start refused as `TooManyGames`, one whose secrets or journal fail on its thread
//! ended with `Goodbye { Shutdown }` (its `GameCreated` sent already), the token checked before a
//! paused game is restored.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{fs, io};

use h3_protocol::codec;
use h3_protocol::ladder::{Matched, Queues, Told};
use h3_protocol::lobby::{self, Lobby};
use h3_protocol::session::{self, ConnId};
use h3_protocol::setup::{Bounds, Setup};
use h3_protocol::wire::game::{MapGameInfo, SeatedPlayer};
use h3_protocol::wire::setup::SetupInfo;
use h3_protocol::wire::{
    ClientMessage, GameInfo, Phase, Refusal, Seat, Seated, ServerMessage, UnqueueReason,
};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::archive::Archive;
use crate::game::{self, Offer, Outbox, Prepared, Stores, ToGame};
use crate::ladders::{Ladders, Pool};
use crate::whole::begin::Choices;
use crate::whole::host::{self, HostMap, HostRules};
use crate::whole::{self, MapOffer};
use crate::{Error, config, journal};

/// A game's inbox: messages waiting for the game's thread.
const GAME_INBOX: usize = 1024;

/// How often the matcher pairs the waiting players and gives up unanswered matches (E16 M4 T2).
const MATCH_EVERY: Duration = Duration::from_secs(1);

/// Where a queued connection hears from its queue (E16 M4 T2): a frame's text, and whether the
/// connection still waits in a queue after it (its lobby deadline waits meanwhile).
pub(crate) type ToConn = mpsc::Sender<(String, bool)>;

/// The registry, as the tasks and threads share it.
pub(crate) type Shared = Arc<Mutex<Registry>>;

/// Locks the registry (a thread that panicked under the lock leaves it usable).
pub(crate) fn lock(shared: &Shared) -> MutexGuard<'_, Registry> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A hosted game.
#[derive(Debug)]
pub(crate) enum Hosted {
    /// Its thread runs: its inbox, and how many connections are bound to it.
    Live {
        to: mpsc::Sender<ToGame>,
        bound: usize,
    },
    /// Paused (E16 M2 T3): its journal, the seats' tokens that resume it (none for the bot's), the
    /// accounts the seats belong to (E16 M3 T3: an account's seat resumes for the account alone),
    /// since when (E16 M2 T5a: its deadline), and an agreed pause's due time (E16 M4 T6: it wakes
    /// then, and has no deadline).
    Paused {
        tokens: [Option<String>; 2],
        accounts: [Option<String>; 2],
        since: Instant,
        due: Option<Instant>,
    },
    /// A whole game paused (E16 M5 T9b): its journal, the seats' tokens by player that resume it,
    /// the accounts its seats belong to (an account's seat resumes for the account alone), and
    /// since when (its deadline).
    PausedMap {
        tokens: Vec<String>,
        accounts: Vec<Option<String>>,
        since: Instant,
    },
}

/// What a registry's games are created from: the offers, the map offers (E16 M5 T9a) and the rules
/// for hosts' maps (E24 M8 T2c1).
pub(crate) type Offered = (Vec<Arc<Offer>>, Vec<Arc<MapOffer>>, Vec<Arc<HostRules>>);

/// The lobby and the hosted games.
#[derive(Debug)]
pub(crate) struct Registry {
    lobby: Lobby<IpAddr>,
    offers: Vec<Arc<Offer>>,
    /// The map offers (E16 M5 T9a).
    maps: Vec<Arc<MapOffer>>,
    /// The rules hosts' maps may play on (E24 M8 T2c1), compiled at start.
    hosts: Vec<Arc<HostRules>>,
    games: BTreeMap<u32, Hosted>,
    server: config::Server,
    /// The server's bounds: how many spectators each game takes (E16 M2 T4), the deadlines of
    /// abandoned games (E16 M2 T5a).
    limits: config::Limits,
    /// The finished games' replays (E16 M2 T5d).
    archive: Archive,
    /// The server's books (E16 M3 T3, M4 T3b): a game's thread names its seats' accounts and asks
    /// their preferences, records its id and rates its result, never under the lock.
    stores: Stores,
    /// The ladders' pools by ladder (E16 M4 T2): a match's game draws from them, and a restored
    /// or resumed game finds its offer among them too.
    pools: BTreeMap<String, Pool>,
    /// The ladders' queues (E16 M4 T2).
    queues: Queues<ConnId>,
    /// Where each connection that queued hears from its queue.
    queued: BTreeMap<ConnId, ToConn>,
    /// The matches' games that are not over, with their ladders and their seats' accounts: an
    /// account waits for no other match on the ladder meanwhile (ADR-0019 point 8). A game that
    /// stopped with its journal kept stays here until the next start ([`Registry::stopped`]).
    ranked: BTreeMap<u32, (String, [String; 2])>,
    /// The queues' clock starts here.
    epoch: Instant,
    /// Whether the server drains, or stops (M2 T5e's review): a game's thread asks after each
    /// message ([`Registry::signal`]), as the signal sent to a full inbox is lost.
    draining: bool,
    stopping: bool,
}

impl Registry {
    /// A registry of `offers`, of `maps` (E16 M5 T9a) and of the rules for hosts' maps `hosts`
    /// (E24 M8 T2c1), and of the ladders' queues within `limits`, and no games; its games' books
    /// are `stores` (their ids follow those handed out before, E16 M4 T3b).
    pub(crate) fn new(
        (offers, maps, hosts): Offered,
        limits: &config::Limits,
        server: config::Server,
        stores: Stores,
    ) -> Self {
        let infos = offers.iter().map(|o| o.info.clone()).collect();
        let map_infos = maps.iter().map(|m| m.info.clone()).collect();
        let host_infos = hosts.iter().map(|h| h.info.clone()).collect();
        let games = lobby::Limits {
            games: limits.games,
            games_per_origin: limits.games_per_address,
        };
        let mut lobby = Lobby::new((infos, map_infos, host_infos), games);
        lobby.skip(stores.ids.last());
        Self {
            lobby,
            offers,
            maps,
            hosts,
            games: BTreeMap::new(),
            server,
            limits: *limits,
            archive: Archive::default(),
            pools: stores.ladders.pools(),
            queues: Queues::new(stores.ladders.queues()),
            stores,
            queued: BTreeMap::new(),
            ranked: BTreeMap::new(),
            epoch: Instant::now(),
            draining: false,
            stopping: false,
        }
    }

    /// Every offer a game may be of: those clients create games of, then the ladders' pools'.
    fn offers(&self) -> Vec<Arc<Offer>> {
        let pools = self
            .pools
            .values()
            .flat_map(|pool| pool.offers.iter().cloned());
        self.offers.iter().cloned().chain(pools).collect()
    }

    /// The queues' time: milliseconds since the registry began.
    fn now(&self) -> u64 {
        u64::try_from(self.epoch.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// Tells each connection what its queue told it, and whether it waits after it (a connection
    /// gone, or one that reads too slowly, misses it).
    fn tell(&self, told: Told<ConnId>) {
        for (conn, message) in told {
            if let Some(to) = self.queued.get(&conn) {
                let waits = self.queues.holds(conn);
                let _ = to.try_send((codec::encode_text(&message), waits));
            }
        }
    }

    /// The answer to `ListLadders`, as a frame's text (E16 M4 T2).
    pub(crate) fn ladders(&self, seq: u32) -> String {
        codec::encode_text(&self.queues.list(seq))
    }

    /// Connection `conn`, logged in as `login`, asks to wait in `ladder`'s queue, rated `rating`
    /// (whole points), playing a bot or not (`bots`, E16 M4 T5b), and hears from it through `to`
    /// (E16 M4 T2): the answer's text, and whether the connection waits in a queue.
    pub(crate) fn queue(
        &mut self,
        conn: ConnId,
        asked: (u32, &str, bool),
        login: Option<&str>,
        (rating, to): (i32, ToConn),
    ) -> (String, bool) {
        let mine = |accounts: &[String; 2]| accounts.iter().any(|a| Some(a.as_str()) == login);
        let ladder = asked.1;
        let unfinished = (self.ranked.values()).any(|(l, accounts)| l == ladder && mine(accounts));
        let now = self.now();
        let answer = (self.queues).queue(conn, asked, login, (rating, unfinished), now);
        self.queued.insert(conn, to);
        (codec::encode_text(&answer), self.queues.holds(conn))
    }

    /// Connection `conn` leaves its queue (`Dequeue`), or declines its match (`DeclineMatch`, if
    /// `decline`): the answer's text, and whether the connection waits in a queue.
    pub(crate) fn dequeue(&mut self, conn: ConnId, seq: u32, decline: bool) -> (String, bool) {
        let (mut told, now) = (Told::new(), self.now());
        let answer = if decline {
            self.queues.decline(conn, (seq, now), &mut told)
        } else {
            self.queues.dequeue(conn, (seq, now), &mut told)
        };
        self.tell(told);
        (codec::encode_text(&answer), self.queues.holds(conn))
    }

    /// Connection `conn` is gone: it leaves its queue, and the other player of its match waits
    /// again.
    pub(crate) fn closed(&mut self, conn: ConnId) {
        let mut told = Told::new();
        let now = self.now();
        self.queues.closed(conn, now, &mut told);
        self.queued.remove(&conn);
        self.tell(told);
    }

    /// The matcher's turn (E16 M4 T2): unanswered matches given up, the waiting paired; with the
    /// ladders' bots rated as `bots` says (E16 M4 T5: ladder, login name, whole points).
    pub(crate) fn tick_queues(&mut self, bots: &[(String, String, i32)]) {
        for (ladder, login, rating) in bots {
            self.queues.rate(ladder, login, *rating);
        }
        let mut told = Told::new();
        self.queues.tick(self.now(), &mut told);
        self.tell(told);
    }

    /// Creates the game of a match both players accepted (E16 M4 T2): a scenario of its ladder's
    /// pool and the sides at random (OS randomness), both seats its players' accounts from the
    /// start; a bot's seat (`bots`, E16 M4 T5) its account's, played by the server's bot. The
    /// game's id and each player's seat, or why not.
    fn create_match(
        &mut self,
        shared: &Shared,
        ladder: &str,
        (players, bots): ([String; 2], [bool; 2]),
    ) -> Result<(u32, [Seat; 2]), UnqueueReason> {
        let pool = self.pools.get(ladder).cloned();
        let random = game::os_u64().ok();
        let (Some(pool), Some(random)) = (pool, random) else {
            return Err(UnqueueReason::Full);
        };
        let count = u64::try_from(pool.offers.len()).unwrap_or(u64::MAX);
        let index = usize::try_from(random % count.max(1)).unwrap_or_default();
        let Some(offer) = pool.offers.get(index).cloned() else {
            return Err(UnqueueReason::Full);
        };
        let [first, second] = players;
        let (accounts, seats, bots) = if random >> 63 == 1 {
            (
                [second, first],
                [Seat::Defender, Seat::Attacker],
                [bots[1], bots[0]],
            )
        } else {
            ([first, second], [Seat::Attacker, Seat::Defender], bots)
        };
        let listed = pool.spectators && self.limits.spectators_per_game > 0;
        // The server's own: no client's address, and none of the limits per address.
        let origin = IpAddr::V6(Ipv6Addr::UNSPECIFIED);
        let game = (self.lobby)
            .create_ranked(origin, (&offer.id, ladder), listed)
            .map_err(|reason| match reason {
                Refusal::Draining => UnqueueReason::Draining,
                _ => UnqueueReason::Full,
            })?;
        let (server, limits) = (self.server.clone(), self.limits);
        let (stores, reserved) = (self.stores.clone(), accounts.clone());
        let watchable = pool.spectators;
        let host = move || (server, limits, stores);
        let prepare = move || {
            let (server, limits, stores) = host();
            let host = (&server, &limits, stores);
            match Prepared::new(offer, game, origin, host, (watchable, bots)) {
                Ok(prepared) => Some(prepared.reserved(reserved.map(Some))),
                Err(e) => {
                    eprintln!("h3-server: game {game} not created: {e}");
                    None
                }
            }
        };
        let (to_game, inbox) = mpsc::channel(GAME_INBOX);
        if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
            eprintln!("h3-server: game {game} not created: {e}");
            self.lobby.remove(game);
            return Err(UnqueueReason::Full);
        }
        let hosted = Hosted::Live {
            to: to_game,
            bound: 0,
        };
        self.games.insert(game, hosted);
        self.ranked.insert(game, (ladder.to_owned(), accounts));
        Ok((game, seats))
    }

    /// Reads the archive back from the data directory (E16 M2 T5d; at start, before the restore,
    /// which may finish a game).
    pub(crate) fn load_archive(&mut self) {
        self.archive = Archive::load(
            &self.server.data,
            (self.limits.replays_kept, self.limits.replay_maps_bytes),
        );
    }

    /// The replay just written to `path` joins the archive, listed or not (E16 M2 T5d).
    pub(crate) fn archived(&mut self, path: PathBuf, listed: bool) {
        self.archive.add(path, listed);
    }

    /// The answer to `ListReplays`, as a frame's text (E16 M2 T5d).
    pub(crate) fn replays(&self, seq: u32, from: u32) -> String {
        let (total, replays) = self.archive.page(from);
        codec::encode_text(&ServerMessage::Replays {
            seq,
            total,
            replays,
        })
    }

    /// The file of the listed replay `id` (E16 M2 T5d).
    pub(crate) fn replay(&self, id: &str) -> Option<PathBuf> {
        self.archive.path(id)
    }

    /// Where the map file beside the archive's listed replay `id` would be (`<id>.h3m`, E24 M8
    /// T2c3b; none beside a shipped map's, an offer's or a battle's), and the store that says
    /// whether it is served; `None` for an id the archive does not list.
    pub(crate) fn replay_map(&self, id: &str) -> Option<(PathBuf, Arc<host::Store>)> {
        let path = self.archive.path(id)?;
        Some((path.with_extension("h3m"), Arc::clone(&self.stores.maps)))
    }

    /// The server drains (E16 M2 T5a): the lobby refuses new games, and every game's thread hears
    /// it (a waiting one ends; a running one plays on).
    pub(crate) fn drain(&mut self) {
        self.lobby.drain();
        self.draining = true;
        self.tell_all(|| ToGame::Drain);
        // The queues empty, and match no one any more (E16 M4 T2).
        let mut told = Told::new();
        self.queues.drain(&mut told);
        self.tell(told);
    }

    /// How many games wait or run (E16 M2 T5a): a draining server stops at none.
    pub(crate) fn in_play(&self) -> usize {
        self.lobby.in_play()
    }

    /// How many games a draining server waits for (E16 M5 T9b): those in play but the running
    /// whole games, which may last days (each plays on until it ends or the server stops).
    pub(crate) fn to_end(&self) -> usize {
        self.lobby.to_end()
    }

    /// How many games have a thread (E16 M2 T5a): a stopping server waits for none.
    pub(crate) fn live(&self) -> usize {
        let live = |hosted: &&Hosted| matches!(hosted, Hosted::Live { .. });
        self.games.values().filter(live).count()
    }

    /// Every game's thread ends, their journals kept for the next start (E16 M2 T5a).
    pub(crate) fn stop_all(&mut self) {
        self.stopping = true;
        self.tell_all(|| ToGame::Stop);
    }

    /// Whether the server stops (`ToGame::Stop`) or drains (`ToGame::Drain`): a game's thread
    /// asks after each message, so a signal its full inbox missed still reaches it (M2 T5e's
    /// review; a missed `Tick` waits for the next sweep).
    pub(crate) const fn signal(&self) -> Option<ToGame> {
        if self.stopping {
            Some(ToGame::Stop)
        } else if self.draining {
            Some(ToGame::Drain)
        } else {
            None
        }
    }

    /// The deadlines of abandoned games at `now` (E16 M2 T5a): every game's thread is ticked (it
    /// pauses a running game whose seats stayed empty), and a paused game nobody resumed within
    /// `paused_game_ms` is void, a whole game's too (E16 M5 T9b); a game whose agreed pause is over
    /// wakes instead (E16 M4 T6).
    pub(crate) fn sweep(&mut self, shared: &Shared, now: Instant) {
        self.tell_all(|| ToGame::Tick);
        let woken: Vec<u32> = (self.games.iter())
            .filter(|(_, hosted)| {
                matches!(hosted, Hosted::Paused { due: Some(due), .. } if now >= *due)
            })
            .map(|(&game, _)| game)
            .collect();
        for game in woken {
            self.wake(shared, game);
        }
        let Some(limit) = (self.limits.paused_game_ms > 0)
            .then(|| Duration::from_millis(self.limits.paused_game_ms))
        else {
            return;
        };
        let expired: Vec<(u32, PathBuf)> = (self.games.iter())
            .filter_map(|(&game, hosted)| {
                let (since, dir) = match hosted {
                    Hosted::Paused {
                        since, due: None, ..
                    } => (since, journal::dir(&self.server.data)),
                    Hosted::PausedMap { since, .. } => {
                        (since, journal::whole::dir(&self.server.data))
                    }
                    Hosted::Live { .. } | Hosted::Paused { due: Some(_), .. } => return None,
                };
                let expired = now.saturating_duration_since(*since) >= limit;
                expired.then(|| (game, dir.join(format!("{game}.journal"))))
            })
            .collect();
        for (game, path) in expired {
            let why = format!("abandoned: paused for {} ms", self.limits.paused_game_ms);
            journal::void(&self.server.data, &path, &game.to_string(), &why);
            self.leave(game);
        }
    }

    /// Restores the paused game `game` on its own thread, its agreed pause over (E16 M4 T6): it runs
    /// on with its players away until they come back or the grace ends it. A game whose thread does
    /// not start stays paused, for the next sweep.
    fn wake(&mut self, shared: &Shared, game: u32) {
        let prepare = self.restorer(game, true);
        let (to_game, inbox) = mpsc::channel(GAME_INBOX);
        if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
            return eprintln!("h3-server: game {game} not woken: {e}");
        }
        let hosted = Hosted::Live {
            to: to_game,
            bound: 0,
        };
        self.games.insert(game, hosted);
    }

    /// What restores the paused game `game` from its journal on its own thread (E16 M2 T3; woken,
    /// E16 M4 T6: its agreed pause is over): a journal that no longer restores is void.
    fn restorer(
        &self,
        game: u32,
        wake: bool,
    ) -> impl FnOnce() -> Option<Prepared> + Send + 'static {
        let path = journal::dir(&self.server.data).join(format!("{game}.journal"));
        let (offers, server, limits) = (self.offers(), self.server.clone(), self.limits);
        let stores = self.stores.clone();
        move || {
            let prepared = journal::read(&path).and_then(|read| {
                let offer = offers
                    .iter()
                    .find(|o| o.id == read.start.offer)
                    .cloned()
                    .ok_or_else(|| format!("the server offers no `{}` now", read.start.offer))?;
                Prepared::restored(offer, &path, read, (&server, &limits, stores), None)
            });
            match prepared {
                Ok(prepared) if wake => Some(prepared.woken()),
                Ok(prepared) => Some(prepared),
                Err(why) => {
                    journal::void(&server.data, &path, &game.to_string(), &why);
                    None
                }
            }
        }
    }

    /// What restores the paused whole game `game` from its journal on its own thread (E16 M5
    /// T9b), as [`Registry::restorer`] a battle: a journal that no longer restores is void.
    fn restorer_map(&self, game: u32) -> impl FnOnce() -> Option<whole::Prepared> + Send + 'static {
        let path = journal::whole::dir(&self.server.data).join(format!("{game}.journal"));
        let (maps, hosts) = (self.maps.clone(), self.hosts.clone());
        let (server, limits) = (self.server.clone(), self.limits);
        let stores = self.stores.clone();
        move || {
            let prepared = journal::whole::read(&path).and_then(|read| {
                let offer = found_source(&read.start, (&maps, &hosts), &server.data)?;
                whole::Prepared::restored(offer, &path, read, (&server, &limits, stores), None)
            });
            let void = |why: String| journal::void(&server.data, &path, &game.to_string(), &why);
            prepared.map_err(void).ok()
        }
    }

    /// Every live game's thread gets `message` (one that is too busy to take it misses it: it
    /// asks for a drain or a stop itself, [`Registry::signal`]).
    fn tell_all(&self, message: impl Fn() -> ToGame) {
        for hosted in self.games.values() {
            if let Hosted::Live { to, .. } = hosted {
                let _ = to.try_send(message());
            }
        }
    }

    /// Whether the server takes hosts' maps under the `[[host_rules]]` `named` (E24 M8 T2c2a: an
    /// upload's opening).
    pub(crate) fn takes_host_maps(&self, named: &str) -> bool {
        self.hosts.iter().any(|rules| rules.config.id == named)
    }

    /// The answer to `ListGames`, as a frame's text.
    pub(crate) fn list(&self, seq: u32) -> String {
        codec::encode_text(&self.lobby.list(seq))
    }

    /// A connection bound to game `game` through the inbox `to` leaves it (a connection bound to
    /// the game before it paused does not count for the game a resume restored).
    pub(crate) fn unbind(&mut self, game: u32, to: &mpsc::Sender<ToGame>) {
        if let Some(Hosted::Live { to: inbox, bound }) = self.games.get_mut(&game)
            && inbox.same_channel(to)
        {
            *bound = bound.saturating_sub(1);
        }
    }

    /// Where game `game` is now: its phase, its open seats and whether it takes spectators.
    pub(crate) fn report(&mut self, game: u32, status: (Phase, Vec<Seat>, bool)) {
        // A match that is over keeps its players from no other (E16 M4 T2); its thread rated its
        // result before (E16 M4 T3b).
        if status.0 == Phase::Over {
            self.ended(game);
        }
        self.lobby.update(game, status);
    }

    /// Game `game` is over, a match's rated (E16 M4 T3b): it keeps its players from no other
    /// match on its ladder. Its thread says so before its players hear the end (E16 M4 T7), so a
    /// player who queues as soon as it hears it is not refused `InRankedGame`.
    pub(crate) fn ended(&mut self, game: u32) {
        self.ranked.remove(&game);
    }

    /// The seats of game `game` that belong to accounts, with their display names (E16 M3 T3).
    pub(crate) fn seat(&mut self, game: u32, seated: Vec<Seated>) {
        self.lobby.seat(game, seated);
    }

    /// Where the whole game `game` is now (E16 M5 T9a): its phase, its open seats and whether it
    /// takes spectators (E16 M5 T22b).
    pub(crate) fn report_map(&mut self, game: u32, status: (Phase, Vec<u8>, bool)) {
        self.lobby.update_map(game, status);
    }

    /// The seats of the whole game `game` that belong to accounts, with their display names (E16
    /// M5 T9a).
    pub(crate) fn seat_map(&mut self, game: u32, seated: Vec<SeatedPlayer>) {
        self.lobby.seat_map(game, seated);
    }

    /// What the lobby lists of the game in setup `game` now (E24 M8 T7b1), as its thread reports
    /// it: its host slot's name, the slots taken.
    pub(crate) fn report_setup(&mut self, game: u32, info: SetupInfo) {
        self.lobby.update_setup(game, info);
    }

    /// Whether game `game`, in `phase`, leaves now: when it is not running and no connection is
    /// bound to it, unless it is a match's game that waits for its players (E16 M4 T2: they have
    /// not come yet). Then it is gone from the lobby, and its thread ends.
    pub(crate) fn close_if_idle(&mut self, game: u32, phase: Phase) -> bool {
        let idle = !matches!(self.games.get(&game), Some(Hosted::Live { bound, .. }) if *bound > 0);
        let match_waits = phase == Phase::Waiting && self.ranked.contains_key(&game);
        let closes = idle && phase != Phase::Running && !match_waits;
        if closes {
            self.leave(game);
        }
        closes
    }

    /// Whether the ended whole game `game` may stay for a seat that was away at its end though no
    /// connection is bound to it (E24 M8 T8b): the lobby's bound on those (`Lobby::may_stay`).
    pub(crate) fn may_stay(&self, game: u32) -> bool {
        self.lobby.may_stay(game)
    }

    /// Lists a game a restart restored, as `origin` created it, and hosts it (E16 M2 T2, T3); a
    /// match's game, its seats `accounts`', keeps them from another match on its ladder (E16 M4
    /// T3a).
    pub(crate) fn reopen(
        &mut self,
        origin: IpAddr,
        info: GameInfo,
        hosted: Hosted,
        accounts: [Option<String>; 2],
    ) {
        let game = info.game;
        if let (Some(ladder), [Some(attacker), Some(defender)]) = (&info.ladder, accounts) {
            self.ranked
                .insert(game, (ladder.clone(), [attacker, defender]));
        }
        self.lobby.reopen(origin, info);
        self.games.insert(game, hosted);
    }

    /// Lists a whole game a restart restored, as `origin` created it, and hosts it (E16 M5 T9b).
    pub(crate) fn reopen_map(&mut self, origin: IpAddr, info: MapGameInfo, hosted: Hosted) {
        let game = info.game;
        self.lobby.reopen_map(origin, info);
        self.games.insert(game, hosted);
    }

    /// The whole game `game` paused (E16 M5 T9b): its thread ends; `tokens`, and `accounts` for
    /// their seats, by player, resume it.
    pub(crate) fn pause_map(
        &mut self,
        game: u32,
        (tokens, accounts): (Vec<String>, Vec<Option<String>>),
    ) {
        self.lobby
            .update_map(game, (Phase::Paused, Vec::new(), false));
        let paused = Hosted::PausedMap {
            tokens,
            accounts,
            since: Instant::now(),
        };
        self.games.insert(game, paused);
    }

    /// Game `game` paused (E16 M2 T3): its thread ends; `tokens`, and `accounts` for their seats,
    /// resume it (E16 M3 T3); an agreed pause of `ms` wakes it at its due time (E16 M4 T6).
    pub(crate) fn pause(
        &mut self,
        game: u32,
        (tokens, accounts): ([Option<String>; 2], [Option<String>; 2]),
        agreed: Option<u64>,
    ) {
        self.lobby.update(game, (Phase::Paused, Vec::new(), false));
        let since = Instant::now();
        let due = agreed.and_then(|ms| since.checked_add(Duration::from_millis(ms)));
        let paused = Hosted::Paused {
            tokens,
            accounts,
            since,
            due,
        };
        self.games.insert(game, paused);
    }

    /// Hosts a game whose inbox is `to`, outside the lobby (tests of the connection task).
    #[cfg(test)]
    pub(crate) fn host(&mut self, game: u32, to: mpsc::Sender<ToGame>) {
        self.games.insert(game, Hosted::Live { to, bound: 0 });
    }

    /// Game `game` is gone.
    pub(crate) fn leave(&mut self, game: u32) {
        self.games.remove(&game);
        self.lobby.remove(game);
        self.ranked.remove(&game);
    }

    /// Game `game` is gone, but its journal stays for the next start (its journal no longer
    /// writes, or its thread panicked): a match keeps its players from another on its ladder until
    /// then (ADR-0019 point 8; M4's review), its ladder and seats' accounts `ranked` when the
    /// registry does not hold them yet (a game restored at start).
    pub(crate) fn stopped(&mut self, game: u32, ranked: Option<(String, [String; 2])>) {
        let kept = self.ranked.remove(&game).or(ranked);
        self.leave(game);
        if let Some(kept) = kept {
            self.ranked.insert(game, kept);
        }
    }
}

/// A connection's opening of a game it binds to (E16 M2 T5e): the connection, its outbound queue
/// for the game, the account it is logged in as (E16 M3 T3) and its join.
#[derive(Debug)]
pub(crate) struct Opening {
    /// The connection.
    pub conn: ConnId,
    /// Its outbound queue for the game.
    pub to: Outbox,
    /// The login name of the account it is logged in as.
    pub login: Option<String>,
    /// Its join.
    pub join: ClientMessage,
}

impl Opening {
    /// Queues the opening in a game's fresh inbox, which has room for it, before the game is
    /// hosted: it comes before anything another connection sends the game (E16 M2 T5e: the
    /// reviewer's finding; a stranger's join cannot take a new game's creator's seat, nor make a
    /// resuming game pause again).
    fn first(self, inbox: &mpsc::Sender<ToGame>) {
        let Self {
            conn,
            to,
            login,
            join,
        } = self;
        let _ = inbox.try_send(ToGame::Open { conn, to, login });
        let _ = inbox.try_send(ToGame::Message {
            conn,
            message: join,
        });
    }
}

/// Creates a game of `offer` for a client at `origin`, whose creator takes `seat` and chose
/// whether it takes spectators (`watchable`, E16 M2 T4c), and binds the creator (`conn`, its queue
/// `to`, its account's `login`) to it: the game's id and inbox, or why not. The creator's join is
/// the game's first message; the game draws its secrets and creates its journal on its own thread
/// ([`game::launch`]), so no file is written under the lock (E16 M2 T5e).
pub(crate) fn create(
    shared: &Shared,
    origin: IpAddr,
    (offer, seat, watchable): (&str, Seat, bool),
    (conn, to, login): (ConnId, Outbox, Option<String>),
) -> Result<(u32, mpsc::Sender<ToGame>), Refusal> {
    let mut registry = lock(shared);
    let listed = watchable && registry.limits.spectators_per_game > 0;
    let (game, index) = registry.lobby.create(origin, offer, seat, listed)?;
    let offer = Arc::clone(&registry.offers[index]);
    let (server, limits) = (registry.server.clone(), registry.limits);
    let stores = registry.stores.clone();
    let prepare = move || {
        let bots = offer.bot_seats();
        match Prepared::new(
            offer,
            game,
            origin,
            (&server, &limits, stores),
            (watchable, bots),
        ) {
            Ok(prepared) => Some(prepared),
            Err(e) => {
                eprintln!("h3-server: game {game} not created: {e}");
                None
            }
        }
    };
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    let join = ClientMessage::Join {
        game,
        seat,
        token: None,
    };
    Opening {
        conn,
        to,
        login,
        join,
    }
    .first(&to_game);
    if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
        eprintln!("h3-server: game {game} not created: {e}");
        registry.lobby.remove(game);
        return Err(Refusal::TooManyGames);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((game, to_game))
}

/// Creates a whole game of the map offer `offer` for a client at `origin`, whose creator takes
/// `player`'s seat, names the players the server's computer plays (`computers`, E24 M8 T4b) and
/// chose whether it takes spectators (`watchable`, E16 M5 T22b: listed so on a server that takes
/// them), and binds the creator (`conn`, its queue `to`, its account's `login`) to it (E16 M5
/// T9a): the game's id and inbox, or why not. As [`create`]: the creator's join is the game's
/// first message, the game draws its secrets and creates its journal on its own thread.
pub(crate) fn create_map(
    shared: &Shared,
    origin: IpAddr,
    (offer, (player, computers), watchable): (&str, (u8, Vec<u8>), bool),
    (conn, to, login): (ConnId, Outbox, Option<String>),
) -> Result<(u32, mpsc::Sender<ToGame>), Refusal> {
    let mut registry = lock(shared);
    let listed = watchable && registry.limits.spectators_per_game > 0;
    let asked = (offer, player, &computers[..]);
    let (game, index) = registry.lobby.create_map(origin, asked, listed)?;
    let offer = Arc::clone(&registry.maps[index]);
    let (server, limits) = (registry.server.clone(), registry.limits);
    let stores = registry.stores.clone();
    let prepare = move || {
        let host = (&server, &limits, stores);
        match whole::Prepared::new(offer, game, (origin, watchable), host) {
            Ok(prepared) => Some(prepared.computers(&computers)),
            Err(e) => {
                eprintln!("h3-server: game {game} not created: {e}");
                None
            }
        }
    };
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token: None,
    };
    Opening {
        conn,
        to,
        login,
        join,
    }
    .first(&to_game);
    if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
        eprintln!("h3-server: game {game} not created: {e}");
        registry.lobby.remove(game);
        return Err(Refusal::TooManyGames);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((game, to_game))
}

/// Creates a whole game of the host's map `map` (E24 M8 T2c1; accepted by [`accept_host_map`])
/// for a client at `origin`, whose creator takes `player`'s seat and names the players the
/// server's computer plays (`computers`, E24 M8 T4b), as [`create_map`] an offer's:
/// its thread stores the map before it creates its journal, which names the map by its stored
/// file's digest. The game's id and inbox, or why not. A connection's upload calls it once its map is
/// accepted (E24 M8 T2c2a).
pub(crate) fn create_host_map(
    shared: &Shared,
    origin: IpAddr,
    (map, (player, computers), watchable): (HostMap, (u8, Vec<u8>), bool),
    (conn, to, login): (ConnId, Outbox, Option<String>),
) -> Result<(u32, mpsc::Sender<ToGame>), Refusal> {
    let mut registry = lock(shared);
    let listed = watchable && registry.limits.spectators_per_game > 0;
    let asked = (&map.offer.info, player, &computers[..]);
    let game = (registry.lobby).create_hosted(origin, asked, listed)?;
    let (server, limits) = (registry.server.clone(), registry.limits);
    let stores = registry.stores.clone();
    let prepare = move || {
        let host = (&server, &limits, stores);
        let offer = Arc::clone(&map.offer);
        match whole::Prepared::new(offer, game, (origin, watchable), host) {
            Ok(prepared) => Some(prepared.of_host(&map).computers(&computers)),
            Err(e) => {
                eprintln!("h3-server: game {game} not created: {e}");
                None
            }
        }
    };
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token: None,
    };
    Opening {
        conn,
        to,
        login,
        join,
    }
    .first(&to_game);
    if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
        eprintln!("h3-server: game {game} not created: {e}");
        registry.lobby.remove(game);
        return Err(Refusal::TooManyGames);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((game, to_game))
}

/// Opens a game in setup on the rules for hosts' maps `rules`, named `name`, for a client at
/// `origin`, whose opener (`conn`, its queue `to`, its account's `login`) takes its host's slot
/// named `player`, and binds the opener to it (E24 M8 T7b1; design-m8 §8.42): the game's id and
/// inbox, or why not (the lobby's: `Draining`, `NoSuchRules`, `TooManyGames`). As [`create_map`]:
/// the opener's join is the setup's first message, on the setup's own thread (`crate::setup`),
/// which holds no file; its first difficulty and duration the rules' (T9, R7-10), its bounds the
/// server's `[limits]`.
pub(crate) fn open_setup(
    shared: &Shared,
    origin: IpAddr,
    (rules, name, player): (&str, String, String),
    (conn, to, login): (ConnId, Outbox, Option<String>),
) -> Result<(u32, mpsc::Sender<ToGame>), Refusal> {
    let mut registry = lock(shared);
    let (game, difficulty) = (registry.lobby).create_setup(origin, (rules, &name, &player))?;
    let limits = registry.limits;
    let bounds = Bounds {
        list_entries: limits.setup_list_entries,
        durations: limits.setup_durations,
    };
    let duration = config::turn_record(registry.lobby.turn_ms(rules));
    let named = (game, name, rules.to_owned());
    let setup = Setup::new(named, (difficulty, duration), bounds);
    let hosted = crate::setup::Prepared::new(game, setup, limits.setup_ms);
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    let join = ClientMessage::JoinSetup { game, player };
    Opening {
        conn,
        to,
        login,
        join,
    }
    .first(&to_game);
    if let Err(e) = game::launch(game, move || Some(hosted), inbox, Arc::clone(shared)) {
        eprintln!("h3-server: setup {game} not opened: {e}");
        registry.lobby.remove(game);
        return Err(Refusal::TooManyGames);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((game, to_game))
}

/// Makes the game in setup `game` the whole game of its host's map `map` (E24 M8 T7b2b; design-m8
/// §8.44; accepted by [`begin_host_map`]), the players `computers` the server's computer's: its
/// secrets drawn, outside the lock (its id is recorded), then the lobby's entry turned into the
/// whole game's under the same id, for the origin that opened it. The setup's own thread calls it
/// and hosts the game (`whole::Prepared::run`), its inbox and its connections' bindings unchanged.
/// Or why not, the setup's entry as it was.
pub(crate) fn begin_setup(
    shared: &Shared,
    game: u32,
    (map, computers): (&HostMap, &[u8]),
) -> Result<whole::Prepared, Refusal> {
    let (origin, server, limits, stores) = {
        let registry = lock(shared);
        let origin = registry.lobby.origin(game).copied();
        let origin = origin.ok_or(Refusal::NoSuchGame)?;
        let stores = registry.stores.clone();
        (origin, registry.server.clone(), registry.limits, stores)
    };
    let offer = Arc::clone(&map.offer);
    let host = (&server, &limits, stores);
    let prepared = whole::Prepared::new(offer, game, (origin, false), host).map_err(|e| {
        eprintln!("h3-server: setup {game} not begun: {e}");
        Refusal::MapCannotStart
    })?;
    let begun = (&map.offer.info, computers);
    let begun = lock(shared).lobby.begin_setup(game, begun)?;
    Ok(prepared.of_host(map).computers(computers).of_setup(begun))
}

/// Binds a connection that joins the game in setup `game` (E24 M8 T7b1; its opening's message the
/// `JoinSetup`): its thread's inbox and the `opening` back for its task to pass, or `NoSuchGame`
/// for a game the lobby does not list in setup (none, a battle, a whole game). The setup's thread
/// decides whether it joins (`SetupFull`, `BadName`: refused, and the task leaves it at the
/// refusal).
pub(crate) fn bind_setup(
    shared: &Shared,
    game: u32,
    opening: Opening,
) -> Result<(mpsc::Sender<ToGame>, Opening), Refusal> {
    let mut registry = lock(shared);
    if !registry.lobby.in_setup(game) {
        return Err(Refusal::NoSuchGame);
    }
    match registry.games.get_mut(&game) {
        Some(Hosted::Live { to, bound }) => {
            *bound += 1;
            Ok((to.clone(), opening))
        }
        None | Some(Hosted::Paused { .. } | Hosted::PausedMap { .. }) => Err(Refusal::NoSuchGame),
    }
}

/// Binds a connection that joins `player`'s seat of the whole game `game` with `token` (E16 M5
/// T9a): the game's inbox, and the connection's `opening` back if its task is to pass it (a game
/// that runs), or why not. A paused whole game is restored first (E16 M5 T9b, as a battle's
/// [`bind`]), only for a seat's token or for its account (a missing or another token, another
/// account, a player the map does not have are refused as the running game refuses them), on its
/// own thread, the opening its first message. A battle is no whole game (a running one's session
/// refuses the join).
pub(crate) fn bind_map(
    shared: &Shared,
    (game, player, token): (u32, u8, Option<&str>),
    opening: Opening,
) -> Result<(mpsc::Sender<ToGame>, Option<Opening>), Refusal> {
    let mut registry = lock(shared);
    let (tokens, accounts) = match registry.games.get_mut(&game) {
        Some(Hosted::Live { to, bound }) => {
            *bound += 1;
            return Ok((to.clone(), Some(opening)));
        }
        Some(Hosted::PausedMap {
            tokens, accounts, ..
        }) => (tokens, accounts),
        None | Some(Hosted::Paused { .. }) => return Err(Refusal::NoSuchGame),
    };
    let index = usize::from(player);
    let (Some(expected), Some(account)) = (tokens.get(index), accounts.get(index)) else {
        return Err(Refusal::NoSuchSeat);
    };
    // A paused game started, so every seat was taken.
    let claim = (expected.as_str(), true, account.as_deref());
    if let Some(reason) = session::refusal(claim, token, opening.login.as_deref()) {
        return Err(reason);
    }
    let prepare = registry.restorer_map(game);
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    opening.first(&to_game);
    if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
        eprintln!("h3-server: game {game} not resumed: {e}");
        return Err(Refusal::NoSuchGame);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((to_game, None))
}

/// Binds a connection that watches the whole game `game` (E16 M5 T22b; its opening's message is
/// the `GameWatch`): the running game's inbox and the `opening` back for its task to pass, or why
/// not. The game's session decides whether it watches (closed, full, a battle's: refused, and the
/// task leaves the game at the refusal). A paused game takes none (its thread is gone, and a
/// spectator resumes nothing: `NoSpectators`, as a paused battle refuses a spectator); a game the
/// server does not host is `NoSuchGame`, a paused battle too (a running one's session refuses).
pub(crate) fn watch_map(
    shared: &Shared,
    game: u32,
    opening: Opening,
) -> Result<(mpsc::Sender<ToGame>, Opening), Refusal> {
    let mut registry = lock(shared);
    match registry.games.get_mut(&game) {
        Some(Hosted::Live { to, bound }) => {
            *bound += 1;
            Ok((to.clone(), opening))
        }
        Some(Hosted::PausedMap { .. }) => Err(Refusal::NoSpectators),
        None | Some(Hosted::Paused { .. }) => Err(Refusal::NoSuchGame),
    }
}

/// Binds a connection that joins `seat` of game `game` with `token`: the game's inbox, and the
/// connection's `opening` back if its task is to pass it (a game that runs), or why not. A paused
/// game is restored first (E16 M2 T3), only for a seat's token, or for its account (E16 M3 T3): a
/// spectator, the bot's seat, a missing or another token, another account are refused as a
/// running game refuses them (`session::refusal`). It is restored on its own
/// thread ([`game::launch`]; E16 M2 T5e: no file read under the lock), the opening its first
/// message; a paused journal that no longer restores is void, the game gone, and its joiner hears
/// `Goodbye { Shutdown }`.
pub(crate) fn bind(
    shared: &Shared,
    (game, seat, token): (u32, Seat, Option<&str>),
    opening: Opening,
) -> Result<(mpsc::Sender<ToGame>, Option<Opening>), Refusal> {
    let mut registry = lock(shared);
    let (tokens, accounts) = match registry.games.get_mut(&game) {
        None => return Err(Refusal::NoSuchGame),
        Some(Hosted::Live { to, bound }) => {
            *bound += 1;
            return Ok((to.clone(), Some(opening)));
        }
        Some(Hosted::Paused {
            tokens, accounts, ..
        }) => (tokens, accounts),
        // A whole game is no battle (E16 M5 T9b; a running one's session refuses the join).
        Some(Hosted::PausedMap { .. }) => return Err(Refusal::NoSuchGame),
    };
    let index = match seat {
        Seat::Attacker => 0,
        Seat::Defender => 1,
        Seat::Spectator => return Err(Refusal::NoSpectators),
    };
    // The bot's seat has no token; a paused game started, so every player's seat was taken.
    let Some(expected) = &tokens[index] else {
        return Err(Refusal::SeatTaken);
    };
    let claim = (expected.as_str(), true, accounts[index].as_deref());
    if let Some(reason) = session::refusal(claim, token, opening.login.as_deref()) {
        return Err(reason);
    }
    let prepare = registry.restorer(game, false);
    let (to_game, inbox) = mpsc::channel(GAME_INBOX);
    opening.first(&to_game);
    if let Err(e) = game::launch(game, prepare, inbox, Arc::clone(shared)) {
        eprintln!("h3-server: game {game} not resumed: {e}");
        return Err(Refusal::NoSuchGame);
    }
    registry.games.insert(
        game,
        Hosted::Live {
            to: to_game.clone(),
            bound: 1,
        },
    );
    Ok((to_game, None))
}

/// Restores the games whose journals the data directory holds (E16 M2 T2; call before the server
/// listens): each re-runs on its own thread, which lists it again if it goes on, one after another
/// by game id (M4's review: finished, unrated ranked games are rated in that order, and Glicko-2
/// depends on it); the whole games' after the battles' (E16 M5 T9b; none is ranked); this returns
/// once every re-run is done. A journal that does not read, that names an offer the server no
/// longer has, or whose engine or content identity is not the offer's, is void. A game thread
/// that does not start stops the server's start. Every journal's game id counts as handed out
/// (E16 M4 T3b: a journal of a server from before `next-game`); one that does not record stops the
/// start.
pub(crate) async fn restore(shared: &Shared) -> Result<(), Error> {
    let (data, ids) = {
        let registry = lock(shared);
        (
            registry.server.data.clone(),
            Arc::clone(&registry.stores.ids),
        )
    };
    let reach = |game: u32| {
        (ids.reach(game)).map_err(|e| Error(format!("{}: the game's id: {e}", data.display())))
    };
    for path in journals(&journal::dir(&data))? {
        let (to, inbox) = mpsc::channel(GAME_INBOX);
        let (done, finished) = oneshot::channel();
        let read = journal::read(&path);
        if let Ok(read) = &read {
            reach(read.start.game)?;
        }
        let prepared = read.and_then(|read| {
            let registry = lock(shared);
            let offer = (registry.offers().into_iter())
                .find(|o| o.id == read.start.offer)
                .ok_or_else(|| format!("the server offers no `{}` now", read.start.offer))?;
            let host = (&registry.server, &registry.limits, registry.stores.clone());
            Prepared::restored(offer, &path, read, host, Some((to, done)))
        });
        match prepared {
            Ok(prepared) => {
                prepared.spawn(inbox, Arc::clone(shared))?;
                let _ = finished.await;
            }
            Err(why) => journal::void(&data, &path, &stem(&path), &why),
        }
    }
    for path in journals(&journal::whole::dir(&data))? {
        let (to, inbox) = mpsc::channel(GAME_INBOX);
        let (done, finished) = oneshot::channel();
        let read = journal::whole::read(&path);
        if let Ok(read) = &read {
            reach(read.start.game)?;
        }
        let prepared = read.and_then(|read| {
            // A host's stored map is read outside the lock (E24 M8 T2c1).
            let (maps, hosts, server, limits, stores) = {
                let registry = lock(shared);
                let (maps, hosts) = (registry.maps.clone(), registry.hosts.clone());
                let stores = registry.stores.clone();
                (
                    maps,
                    hosts,
                    registry.server.clone(),
                    registry.limits,
                    stores,
                )
            };
            let offer = found_source(&read.start, (&maps, &hosts), &server.data)?;
            let host = (&server, &limits, stores);
            whole::Prepared::restored(offer, &path, read, host, Some((to, done)))
        });
        match prepared {
            Ok(prepared) => {
                prepared.spawn(inbox, Arc::clone(shared))?;
                let _ = finished.await;
            }
            Err(why) => journal::void(&data, &path, &stem(&path), &why),
        }
    }
    lock(shared).lobby.skip(ids.last());
    Ok(())
}

/// The journals in `dir`, by game id (not by name: "10" before "9"); a name that is no id last,
/// the path the tie-break. None when `dir` does not exist.
fn journals(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let listing = match fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Error(format!("{}: {e}", dir.display()))),
    };
    let mut paths: Vec<PathBuf> = listing
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "journal"))
        .collect();
    let id = |path: &PathBuf| {
        let stem = path.file_stem().and_then(|s| s.to_str());
        stem.and_then(|s| s.parse::<u32>().ok())
    };
    paths.sort_by_cached_key(|path| (id(path).is_none(), id(path), path.clone()));
    Ok(paths)
}

/// A journal's name without its extension, as the void's log names it.
fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The map offer `id` of `maps`, or why a journal that names it is void (E16 M5 T9b).
fn found_map(maps: &[Arc<MapOffer>], id: &str) -> Result<Arc<MapOffer>, String> {
    let found = maps.iter().find(|m| m.id == id).cloned();
    found.ok_or_else(|| format!("the server offers no map `{id}` now"))
}

/// The offer the whole game's journal whose first line is `start` names (E24 M8 T2c1): one of
/// `maps`, or a host's map stored in the data directory `data` under one of `hosts`
/// (`host::stored`, a file read: never under the registry's lock).
fn found_source(
    start: &journal::whole::GameStart,
    (maps, hosts): (&[Arc<MapOffer>], &[Arc<HostRules>]),
    data: &Path,
) -> Result<Arc<MapOffer>, String> {
    match &start.map {
        None => found_map(maps, &start.offer),
        Some(key) => host::stored(hosts, (&start.offer, key), data).map(Arc::new),
    }
}

/// Accepts the map file `bytes` a host provides under its `[[host_rules]]` `named`, its players
/// `computers` the server's computer's (E24 M8 T2c1; `host::accept`), the server's bounds and data
/// directory taken under the lock, the map read outside it; or why not. Nothing is stored: the
/// game created from it stores it ([`create_host_map`], with the same computers).
pub(crate) fn accept_host_map(
    shared: &Shared,
    (named, computers): (&str, &[u8]),
    bytes: Vec<u8>,
) -> Result<HostMap, host::Refused> {
    let (hosts, limits, data) = accepting(shared);
    host::accept(&hosts, named, (bytes, computers), (&limits, &data))
}

/// Accepts the map file `bytes` of a game in setup's host with the setup's `choices` (E24 M8
/// T7b2a; `host::begin`), as [`accept_host_map`]: its game is [`begin_setup`]'s with the computer's
/// colours the choices leave.
pub(crate) fn begin_host_map(
    shared: &Shared,
    named: &str,
    (bytes, choices): (Vec<u8>, &Choices),
) -> Result<HostMap, host::Refused> {
    let (hosts, limits, data) = accepting(shared);
    host::begin(&hosts, named, (bytes, choices), (&limits, &data))
}

/// What accepts a host's map, taken under the lock: the rules, the bounds, the data directory.
fn accepting(shared: &Shared) -> (Vec<Arc<HostRules>>, config::Limits, PathBuf) {
    let registry = lock(shared);
    let data = registry.server.data.clone();
    (registry.hosts.clone(), registry.limits, data)
}

/// Sweeps the registry for abandoned games (E16 M2 T5a) and the ranked games' absent players (E16
/// M4 T3a: the ladders' `grace`), every quarter of its shortest deadline, at least every minute
/// and at most every 10 ms.
pub(crate) async fn sweep_every(shared: Shared, limits: config::Limits, grace: Vec<u64>) {
    let shortest = [limits.empty_game_ms, limits.paused_game_ms]
        .into_iter()
        .chain(grace)
        .filter(|&ms| ms > 0)
        .min()
        .unwrap_or(u64::MAX);
    let period = Duration::from_millis((shortest / 4).clamp(10, 60_000));
    let mut tick = tokio::time::interval(period);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        lock(&shared).sweep(&shared, Instant::now());
    }
}

/// Connection `conn` accepts its match (E16 M4 T2): the refusal's text without a match; nothing
/// while the other player has not accepted; once both did, the match's game is created and both
/// hear `MatchReady` (or `Unqueued` when the server has no room for it, or drains).
pub(crate) fn accept(shared: &Shared, conn: ConnId) -> Option<String> {
    let mut registry = lock(shared);
    let Matched { ladder, players } = match registry.queues.accept(conn) {
        Err(reason) => return Some(codec::encode_text(&ServerMessage::Refused { reason })),
        Ok(None) => return None,
        Ok(Some(matched)) => matched,
    };
    // A bot has no connection (E16 M4 T5): the server's bot plays its seat.
    let [(a, first), (b, second)] = players;
    let bots = [a.is_none(), b.is_none()];
    let told = match registry.create_match(shared, &ladder, ([first, second], bots)) {
        Ok((game, seats)) => [a, b]
            .into_iter()
            .zip(seats)
            .filter_map(|(conn, seat)| {
                let ladder = ladder.clone();
                Some((conn?, ServerMessage::MatchReady { ladder, game, seat }))
            })
            .collect(),
        Err(reason) => [a, b]
            .into_iter()
            .flatten()
            .map(|conn| (conn, ServerMessage::Unqueued { reason }))
            .collect(),
    };
    registry.tell(told);
    None
}

/// Runs the matcher every [`MATCH_EVERY`] (E16 M4 T2), until the task is aborted; the ladders'
/// bots rated as `ladders` holds them, read outside the registry's lock (E16 M4 T5) and off the
/// task (E16 M4 T7: the ladders' lock waits on a result's sync).
pub(crate) async fn match_every(shared: Shared, ladders: Arc<Ladders>) {
    let mut tick = tokio::time::interval(MATCH_EVERY);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        let tables = Arc::clone(&ladders);
        let bots = tokio::task::spawn_blocking(move || tables.bots());
        let bots = bots.await.unwrap_or_default();
        lock(&shared).tick_queues(&bots);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::{Accounts, Ed25519};
    use crate::ids::GameIds;
    use crate::shipped::Shipped;
    use crate::whole::host::Store;

    /// A registry without offers, its books in a fresh directory (removed by the caller).
    fn registry() -> (Registry, PathBuf) {
        let data =
            std::env::temp_dir().join(format!("h3-registry-{:016x}", game::os_u64().unwrap()));
        let server = config::Server {
            data: data.clone(),
            ..config::Server::default()
        };
        let stores = Stores {
            accounts: Arc::new(Accounts::open(&data, Box::new(Ed25519)).unwrap()),
            ladders: Arc::new(Ladders::default()),
            ids: Arc::new(GameIds::open(&data).unwrap()),
            maps: Arc::new(Store::new(&data, Shipped::default(), usize::MAX)),
        };
        let limits = config::Limits::default();
        (
            Registry::new((vec![], vec![], vec![]), &limits, server, stores),
            data,
        )
    }

    #[test]
    fn a_drain_or_a_stop_a_full_inbox_missed_is_still_told() {
        // M2 T5e's review: the signal sent to a full inbox is lost; the game's thread asks.
        let (mut registry, data) = registry();
        let (to, mut inbox) = mpsc::channel(1);
        registry.host(7, to.clone());
        to.try_send(ToGame::Tick).unwrap();
        assert!(registry.signal().is_none());
        registry.drain();
        assert!(matches!(registry.signal(), Some(ToGame::Drain)));
        registry.stop_all();
        assert!(matches!(registry.signal(), Some(ToGame::Stop)));
        assert!(matches!(inbox.try_recv(), Ok(ToGame::Tick)));
        assert!(inbox.try_recv().is_err(), "both missed");
        let _ = fs::remove_dir_all(&data);
    }

    #[test]
    fn a_match_that_stopped_with_its_journal_kept_keeps_its_players() {
        // M4's review: a match whose journal no longer writes, or whose thread panicked, keeps its
        // players from another match on its ladder until the next start restores it.
        let (mut registry, data) = registry();
        let entry = || {
            (
                String::from("arena"),
                [String::from("ann"), String::from("bob")],
            )
        };
        // Restored at start, its journal not writing: named here.
        registry.stopped(3, Some(entry()));
        assert_eq!(registry.ranked.get(&3), Some(&entry()));
        // Held already: kept.
        registry.stopped(3, None);
        assert_eq!(registry.ranked.get(&3), Some(&entry()));
        // Gone with its journal: its players are free.
        registry.leave(3);
        assert!(registry.ranked.is_empty());
        // Another game keeps nothing.
        registry.stopped(4, None);
        assert!(registry.ranked.is_empty());
        let _ = fs::remove_dir_all(&data);
    }
}
