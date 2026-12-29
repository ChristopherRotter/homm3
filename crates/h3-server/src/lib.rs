//! `h3-server` (`hommage-server` in a release): hosts the engine's games for untrusted clients over
//! WebSocket (E16, ADR-0018). The I/O shell around `h3-protocol`'s sans-I/O core: sockets, clock, OS
//! randomness, files, configuration and the bot seats. M2: the games clients create from the
//! server's offers.
//!
//! - [`config`]: the TOML configuration (server, content, limits, the offers, the maps);
//! - [`game`]: the offers, compiled at start; a game prepared from an offer with secrets from the
//!   OS, or restored from its journal, run on its own OS thread; the replay written as the CLI's
//!   file at the end;
//! - [`whole`]: the map offers, compiled at start, and a whole game's thread (E16 M5 T9a);
//! - `setup`: a game in setup's thread, the network scenario screen the server judges (E24 M8
//!   T7b1);
//! - `journal`: each game's write-ahead journal in the data directory (M2 T2), a whole game's of
//!   its own format (E16 M5 T9a);
//! - `registry`: the lobby and the games' inboxes, shared by the tasks and the games' threads;
//!   the restore at start; the sweep of abandoned games;
//! - `net`: the listener and a `tokio` task per connection, behind the transport trait;
//! - `accounts`: the logins, re-keys, renames and listing preferences, checked by the
//!   `Authenticator` (Ed25519), and `players`, the player log they are kept in (M3 T2a, T2b);
//!   [`rebind`], the operator's;
//! - `key`: the server's key, its identity, which signs its welcomes (E16 M6 T1), and `card`, the
//!   server's signed card (E16 M6 T2); `peers`, the servers it vouches for, whose cards it fetches
//!   (with its TLS client) and relays (E16 M6 T3);
//! - `ladders`: the ranked game configurations, their scenario pools and results logs, and
//!   [`rating`], Glicko-2 (E16 M4 T1); `ids`, the game ids unique for the server's life (E16 M4
//!   T3b);
//! - `open`, what a start opens before it hosts a game, and `fate`, what it makes of an open game's
//!   journal, `engine`, whose journals are this build's: shared with [`check`], the operator's look
//!   before a start (E22 M1 T2);
//! - [`client`]: a headless client for tests and tools;
//! - [`record`]: an adventure replay run through the whole game's session, each player's record
//!   written (`h3-server record`, E16 M5 T6);
//! - `logs`: the formats the player log and the ladders' logs say they are in (E22 M2 T3);
//!   `backup`: the data directory copied from a running server and restored, [`backup()`] and
//!   [`restore()`], the operator's (E22 M2);
//! - [`bench`]: the session core's workload (`benches/server/`);
//! - [`measure`]: the long journals' measurement (`h3-server-journals`, E16 M5 T23);
//! - [`shipped`]: the shipped maps' identities, the committed table (E24 M8 T2c3a).
//!
//! Provisional (E16 M1 review): the module layout, the thread and channel layout, the log lines
//! on standard error.

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use h3_protocol::wire::{CardContent, CardPeer, ServerCard, SignedCard, WireU64};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// A line of the log, standard error's, after the program's name: `say!("game {game} restored")`.
macro_rules! say {
    ($($words:tt)*) => {
        eprintln!("{}: {}", $crate::program(), format_args!($($words)*))
    };
}

mod accounts;
mod address;
mod archive;
mod backup;
pub mod bench;
mod card;
pub mod check;
pub mod client;
pub mod config;
mod engine;
mod fate;
pub mod game;
mod ids;
mod journal;
mod key;
mod ladders;
mod lists;
mod logs;
pub mod measure;
mod net;
mod open;
mod peers;
mod players;
mod proxies;
pub mod rating;
pub mod record;
mod registry;
mod saves;
mod setup;
pub mod shipped;
mod upload;
mod version;
pub mod whole;

#[cfg(test)]
mod tests;

pub use backup::{BACKUP_FORMAT_VERSION, backup, restore};
pub use card::shown as card_shown;
pub use config::{BotSeat, Config, Limits};
pub use journal::JOURNAL_FORMAT_VERSION;
pub use ladders::LADDER_LOG_FORMAT_VERSION;
pub use lists::{list_key, sign_list};
pub use players::PLAYER_LOG_FORMAT_VERSION;
use registry::Registry;
pub use version::{LEGAL_NOTICE, commit, program, version};

/// Why the server does not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// The exit code of a server that refuses to start until somebody changes its configuration or
/// the files it names (E22 M1 T6): `EX_CONFIG` of `sysexits.h`, which systemd calls `CONFIG`. The
/// service restarts after any other failure, not after this one. *Provisional.*
pub const REFUSED: u8 = 78;

/// Why a server did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unstarted {
    /// The reason.
    pub why: Error,
    /// Whether the next start would fail alike until somebody changes something: the
    /// configuration, a file it names, the data directory's rights. Not so where time may help: an
    /// address or a data directory in use.
    pub lasting: bool,
}

impl Unstarted {
    /// `why` holds until somebody changes something.
    fn lasting(why: Error) -> Self {
        Self { why, lasting: true }
    }
}

/// A failure that may be gone at the next start.
impl From<Error> for Unstarted {
    fn from(why: Error) -> Self {
        Self {
            why,
            lasting: false,
        }
    }
}

impl From<Unstarted> for Error {
    fn from(unstarted: Unstarted) -> Self {
        unstarted.why
    }
}

impl fmt::Display for Unstarted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.why.fmt(f)
    }
}

impl std::error::Error for Unstarted {}

/// A running server.
#[derive(Debug)]
pub struct Running {
    /// The address it listens on.
    pub address: SocketAddr,
    /// The accepting task: it ends once the server stopped and its connections closed.
    pub listener: JoinHandle<()>,
    /// The lobby and the games.
    registry: registry::Shared,
    /// Set once the server stops (E16 M2 T5a).
    stop: watch::Sender<bool>,
    /// The sweep of abandoned games (E16 M2 T5a).
    sweeper: JoinHandle<()>,
    /// The ladders' matcher (E16 M4 T2).
    matcher: JoinHandle<()>,
    /// The fetch of the peers' cards (E16 M6 T3).
    fetcher: JoinHandle<()>,
    /// The peers and their cards (E16 M6 T3): the tests wait on their fetches.
    #[cfg(test)]
    peers: Arc<peers::Peers>,
    /// The ladders (E16 M4 T1).
    ladders: Arc<ladders::Ladders>,
    /// The data directory's lock (E16 M3 T2b), held until the server stopped; its time says when it
    /// last ran (E24 M8, the second look: [`fate::away`]).
    lock: Arc<File>,
}

/// What the operator asks of a running server ([`Running::until_stopped`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// To let its battles end first.
    Drain,
    /// To stop at once, its games' journals kept.
    Stop,
}

/// How often a draining or stopping server looks at its games.
const POLL: Duration = Duration::from_millis(20);

/// How long a stopping server waits for its games' threads to end.
const STOP_GRACE: Duration = Duration::from_secs(3);

impl Running {
    /// Drains the server (E16 M2 T5a; `E16-design.md` §7): no game is created any more
    /// (`Refused { Draining }`), a game that waits for its players ends (`Goodbye { Shutdown }`),
    /// the running ones play on and paused ones may resume; [`drained`](Self::drained) resolves
    /// once none waits or runs, but for the running whole games (E16 M5 T9b): they end (E16 M7
    /// T2), but may take days, so a drain does not wait for them; they play on until they end or
    /// the stop, which keeps their journals for the next start.
    pub fn drain(&self) {
        registry::lock(&self.registry).drain();
    }

    /// How many games wait or run: a paused game and one that is over do not count.
    pub fn in_play(&self) -> usize {
        registry::lock(&self.registry).in_play()
    }

    /// Serves until the operator stops the server (E22 M1 T2), `asked` giving what it is asked for,
    /// each time it is awaited (the binary's: the process's signals): [`Asked::Stop`] stops it at
    /// once ([`shutdown`](Self::shutdown)), [`Asked::Drain`] once it is drained
    /// ([`drain`](Self::drain)), and whatever is asked for during a drain at once.
    pub async fn until_stopped(self, mut asked: impl AsyncFnMut() -> Asked) {
        if asked().await == Asked::Drain {
            let (waited, whole) = {
                let mut registry = registry::lock(&self.registry);
                registry.drain();
                // Before the waiting games' threads end them.
                let waited = registry.to_end();
                (waited, registry.in_play().saturating_sub(waited))
            };
            say!(
                "draining: no new game; it stops once {waited} waiting and running \
                 games ended; a second signal stops it now"
            );
            if whole > 0 {
                say!(
                    "the drain does not wait for {whole} running whole games: the next \
                     start restores them"
                );
            }
            tokio::select! {
                () = self.drained() => say!("drained"),
                _ = asked() => {}
            }
        }
        say!(
            "stopping: {} games in play; the running ones go on at the next start",
            self.in_play()
        );
        self.shutdown().await;
        say!("stopped");
    }

    /// The ladder `ladder`'s current season (E16 M4 T1), if the server has it.
    pub fn season(&self, ladder: &str) -> Option<u32> {
        self.ladders.season(ladder)
    }

    /// The account `login`'s row on the ladder `ladder` in the season `season` (E16 M4 T1), if it
    /// played in it.
    pub fn standing(&self, ladder: &str, season: u32, login: &str) -> Option<rating::Standing> {
        self.ladders.standing(ladder, season, login)
    }

    /// Resolves once no game waits or runs, but for the running whole games (E16 M5 T9b).
    pub async fn drained(&self) {
        while registry::lock(&self.registry).to_end() > 0 {
            tokio::time::sleep(POLL).await;
        }
    }

    /// Stops the server (E16 M2 T5a): it accepts no connection any more, every game's thread ends
    /// and every connection hears `Goodbye { Shutdown }`. The journals stay: the running and the
    /// paused games restore at the next start. Resolves once the games' threads ended and the
    /// connections closed, each within a grace.
    pub async fn shutdown(self) {
        self.stop.send_replace(true);
        self.sweeper.abort();
        self.matcher.abort();
        self.fetcher.abort();
        registry::lock(&self.registry).stop_all();
        let grace = tokio::time::Instant::now() + STOP_GRACE;
        while registry::lock(&self.registry).live() > 0 && tokio::time::Instant::now() < grace {
            tokio::time::sleep(POLL).await;
        }
        let _ = self.listener.await;
        // It holds the `lock` too, which is free once this returns.
        let _ = self.sweeper.await;
        fate::ran(&self.lock);
    }
}

/// The server program's name in the welcome and in what it stores: the crate's, whatever its file is
/// called ([`program()`]), and its version alone, no commit ([`version()`] names it).
pub fn server_name() -> String {
    format!("h3-server {}", env!("CARGO_PKG_VERSION"))
}

/// Binds the address, compiles the offers, reads the accounts back, compiles the ladders and reads
/// their results back (a ladder whose content changed starts a season), restores the games the data
/// directory's journals hold, and accepts connections: call from a `tokio` runtime. Games are
/// created by clients (`CreateGame`), each on its own thread. The peers' cards are fetched from the
/// start on (E16 M6 T3), at `wss://` checked against the operating system's root certificates. A
/// start that fails before the restore has changed neither a log nor a game.
pub async fn start(config: &Config) -> Result<Running, Unstarted> {
    launch(config, peers::os_roots).await
}

/// [`start`], the TLS client checking a `wss://` peer's certificate against the roots `roots`
/// gives, asked only at the first fetch at `wss://` (tests pass a root of their own).
pub(crate) async fn launch(
    config: &Config,
    roots: fn() -> rustls::RootCertStore,
) -> Result<Running, Unstarted> {
    let lock = Arc::new(lock(&config.server.data)?);
    // Before anything is written, and above all before a game is restored, which ends another
    // engine's: a start that cannot have its address leaves the data directory as it was. Who
    // connects from now on waits until `net::listen` accepts.
    let listener = TcpListener::bind(&config.server.bind)
        .await
        .map_err(|e| Unstarted {
            why: unbound(&config.server.bind, &e),
            lasting: matches!(
                e.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::PermissionDenied
            ),
        })?;
    let address = listener
        .local_addr()
        .map_err(|e| Error(format!("bind {}: {e}", config.server.bind)))?;
    for note in notes(config, address) {
        say!("{note}");
    }
    let opened = open::open(config, roots, &open::Opener::start())
        .map_err(|faults| Unstarted::lasting(open::first(faults)))?;
    let id = id(&config.server, address);
    let stores = opened.stores;
    let card = cards(config, &id, (&opened.key, opened.content), &stores.ladders)
        .map_err(Unstarted::lasting)?;
    open::write_held(&stores)?;
    let (accounts, ladders) = (Arc::clone(&stores.accounts), Arc::clone(&stores.ladders));
    let (stored, saves) = (Arc::clone(&stores.maps), Arc::clone(&stores.saves));
    // Beyond every game the ladders' logs name, should `next-game` be lost (E16 M4 T7).
    (stores.ids.reach(ladders.last_game())).map_err(|e| {
        Error(format!(
            "{}: {e}",
            config.server.data.join("next-game").display()
        ))
    })?;
    let registry = Arc::new(Mutex::new(Registry::new(
        (opened.offers, opened.maps, opened.hosts),
        &config.limits,
        config.server.clone(),
        stores,
    )));
    registry::lock(&registry).load_archive();
    registry::restore(&registry).await?;
    fate::ran(&lock);
    // The saves without a journal and the journals without a save: a crash's (E24 M8).
    saves.sweep();
    // The stored maps no journal names: a crash's (E24 M8 T2c3a).
    stored.sweep();
    let server = Arc::new(net::Service {
        program: server_name(),
        id,
        addresses: config.server.addresses.clone(),
        key: opened.key,
        anonymous: config.server.anonymous,
        accounts,
        sessions: Mutex::default(),
        proxies: config.server.trusted_proxies.clone(),
        ladders: Arc::clone(&ladders),
        card,
        peers: Arc::clone(&opened.peers),
        counts: Arc::default(),
    });
    let fetcher = tokio::spawn(peers::fetch_every(
        Arc::clone(&opened.peers),
        opened.tls,
        config.discovery,
        server.id.clone(),
        config.server.data.join(lists::LISTS_DIR),
    ));
    let (stop, stopping) = watch::channel(false);
    let grace = (config.ladders.iter())
        .flat_map(|ladder| [ladder.grace_ms, ladder.grace_total_ms])
        .collect();
    let sweeper = tokio::spawn(registry::sweep_every(
        Arc::clone(&registry),
        config.limits,
        grace,
        Arc::clone(&lock),
    ));
    let matcher = tokio::spawn(registry::match_every(
        Arc::clone(&registry),
        Arc::clone(&ladders),
    ));
    let shared = Arc::clone(&registry);
    let listener = tokio::spawn(net::listen(
        listener,
        shared,
        config.limits,
        server,
        stopping,
    ));
    Ok(Running {
        address,
        listener,
        registry,
        stop,
        sweeper,
        matcher,
        fetcher,
        #[cfg(test)]
        peers: opened.peers,
        ladders,
        lock,
    })
}

/// The server's id (E16 M3 T2a): its public URL, else the address `address` it listens on.
fn id(server: &config::Server, address: SocketAddr) -> String {
    (server.public_url.clone()).unwrap_or_else(|| format!("ws://{address}"))
}

/// Why the server cannot listen on `bind`: `e`, or that it names no port.
fn unbound(bind: &str, e: &dyn fmt::Display) -> Error {
    let whole = match bind.parse::<IpAddr>() {
        Ok(ip) => Some(SocketAddr::new(ip, config::PORT).to_string()),
        Err(_) => (!bind.contains(':')).then(|| format!("{bind}:{}", config::PORT)),
    };
    Error(whole.map_or_else(
        || format!("bind {bind}: {e}"),
        |whole| format!("bind {bind}: the port is missing: write bind = {whole:?}"),
    ))
}

/// What the operator is told of a configuration that starts, on the address `address`, but may not
/// do what was meant: at the start, and by `h3-server check`.
fn notes(config: &Config, address: SocketAddr) -> Vec<String> {
    let server = &config.server;
    let mut notes = Vec::new();
    // Its clients dial something else (E16 M3's review).
    let elsewhere = address.ip().is_unspecified() || !server.trusted_proxies.is_empty();
    if server.public_url.is_none() && elsewhere {
        notes.push(format!(
            "no [server] public_url: the server calls itself ws://{address}, and the program of a \
             player who dials another address refuses it; write the address your players dial"
        ));
    }
    for (key, url) in server.dialed() {
        notes.extend(unreached(server, (key, url.as_str()), address));
        if let Some(usual) = address::usual(url) {
            notes.push(format!(
                "[server] {key} = {url:?}: only players who type it exactly so get in, as their \
                 programs compare every letter; people write {usual:?}"
            ));
        }
    }
    let public = server.public_url.as_deref().unwrap_or_default();
    if public.starts_with("wss://") && server.trusted_proxies.is_empty() {
        let limits = &config.limits;
        notes.push(format!(
            "[server] public_url is wss://, which a proxy in front of the server answers, but \
             trusted_proxies names none: all players count as one address and share its {} \
             connections and {} games; with the proxy on this machine write trusted_proxies = \
             [\"127.0.0.1\"]",
            limits.connections_per_address, limits.games_per_address
        ));
    }
    notes
}

/// Why nobody may reach the address `url` of the setting `key` on a server that listens on
/// `address`: it listens to this machine alone, or on another port than the one a program dials
/// when the address names none. A hint: a proxy may stand between. One at another address than this
/// machine's is taken for that; the shipped configuration names this machine's whether there is one
/// or not. `wss://` always needs a proxy ([`notes`]).
fn unreached(
    server: &config::Server,
    (key, url): (&str, &str),
    address: SocketAddr,
) -> Vec<String> {
    let proxied = (server.trusted_proxies.iter()).any(|proxy| !proxy.is_this_machine());
    let Some((host, port)) = address::plain(url).filter(|_| !proxied) else {
        return Vec::new();
    };
    let mut notes = Vec::new();
    if address.ip().is_loopback() && !address::is_this_machine(host) {
        let open = SocketAddr::new(
            match address {
                SocketAddr::V4(_) => IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
                SocketAddr::V6(_) => IpAddr::V6(std::net::Ipv6Addr::UNSPECIFIED),
            },
            address.port(),
        );
        notes.push(format!(
            "[server] bind = {:?} takes connections from this machine alone, so without a proxy \
             nobody else reaches {key} = {url:?}: for a home network write bind = \"{open}\"",
            server.bind
        ));
    }
    let listens = address.port();
    if port.is_none() && ![0, 80].contains(&listens) {
        let rest = url["ws://".len()..].replacen(host, &format!("{host}:{listens}"), 1);
        notes.push(format!(
            "[server] {key} = {url:?} names no port, so players' programs dial port 80; without a \
             proxy there write \"ws://{rest}\", where the server listens"
        ));
    }
    notes
}

/// The cards of the server at `id`, its key `key`, with the rulesets `content` (E16 M6 T2); why
/// not, if one could break a card's bounds.
fn cards(
    config: &Config,
    id: &str,
    (key, content): (&key::ServerKey, Vec<CardContent>),
    ladders: &ladders::Ladders,
) -> Result<card::Cards, Error> {
    let template = card_template(config, id, key, content);
    let discovery = (config.discovery.card_ms, config.discovery.counts);
    card::Cards::new(template, discovery, ladders.cards())
}

/// Each ruleset of the offers `offers` and of the ladders' pools once, as the server's card names
/// them (E16 M6 T2).
fn card_content(offers: &[Arc<game::Offer>], ladders: &ladders::Ladders) -> Vec<CardContent> {
    let pools = ladders.pools().into_values().flat_map(|pool| pool.offers);
    let content = (offers.iter().cloned().chain(pools)).map(|offer| CardContent {
        packs: offer.info.packs.clone(),
        profile: offer.info.profile.clone(),
        options: offer.info.options.clone(),
        ruleset_hash: offer.info.ruleset_hash,
        battle_ruleset_hash: offer.info.battle_ruleset_hash,
    });
    card::distinct(content)
}

/// The server's card as its configuration makes it (E16 M6 T2), its times, counts and ladders left
/// to each signing: named by the configuration (its id's first 64 bytes by default), at the server's id `id` and its
/// other addresses, with the rulesets `content`, vouching for its peers (E16 M6 T3).
fn card_template(
    config: &Config,
    id: &str,
    key: &key::ServerKey,
    content: Vec<CardContent>,
) -> ServerCard {
    use h3_protocol::connection::Signer as _;
    let server = &config.server;
    let peers = (config.peers.iter())
        .map(|peer| CardPeer {
            key: peer.key.clone(),
            address: peer.address.clone(),
        })
        .collect();
    ServerCard {
        key: h3_protocol::account::to_hex(&key.key()),
        // The id by default, cut to a name's bound (E16 M6's review: a `public_url` may be longer).
        name: server.name.clone().unwrap_or_else(|| {
            (id.char_indices())
                .take_while(|(at, c)| at + c.len_utf8() <= h3_protocol::card::MAX_TEXT)
                .map(|(_, c)| c)
                .collect()
        }),
        description: server.description.clone(),
        addresses: std::iter::once(id.to_owned())
            .chain(server.addresses.iter().filter(|a| *a != id).cloned())
            .collect(),
        protocol: h3_protocol::PROTOCOL_VERSION,
        engine: String::from(env!("CARGO_PKG_VERSION")),
        content,
        ladders: Vec::new(),
        players_online: None,
        games_open: None,
        anonymous: server.anonymous,
        operator: server.operator.clone(),
        issued: WireU64(0),
        expires: WireU64(0),
        peers,
    }
}

/// Takes the data directory's lock (E16 M3 T2b): one server, or one operator's command, at a time
/// on a data directory. Released when the file closes, also when the process dies.
fn lock(data: &Path) -> Result<File, Unstarted> {
    let path = data.join("lock");
    let shown = |e: &dyn fmt::Display| Error(format!("{}: {e}", path.display()));
    // Its directory is not there or not writable: the setting that names it, or the directory's
    // rights, are the operator's to change.
    let refused = |e: io::Error| {
        let meant = match e.kind() {
            io::ErrorKind::ReadOnlyFilesystem => {
                "`data` in the configuration names a directory the server cannot write to; the \
                 systemd service writes to \"/var/lib/hommage-server\" alone"
            }
            io::ErrorKind::PermissionDenied => {
                "`data` in the configuration names a directory that this user cannot write to: \
                 all of it belongs to the user the server runs as, who runs every command on it"
            }
            _ => "the data directory is `data` in the configuration",
        };
        Unstarted::lasting(shown(&format!("{e}: {meant}")))
    };
    journal::create_dir(data).map_err(refused)?;
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(&path).map_err(refused)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            Err(shown(&"the data directory is in use: a server runs on it").into())
        }
        Err(TryLockError::Error(e)) => Err(shown(&e).into()),
    }
}

/// The path of the directory that names `path`: this one for a bare file name, whose own parent is
/// empty and opens as no directory.
pub(crate) fn parent(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// The running server's card (E16 M6 T2), read and as it is signed: the card the server on the
/// configuration's data directory gives a client's `Describe` at its `bind` address (the loopback
/// address for an unspecified one), checked as a client checks it, its key the data directory's.
/// The operator's `h3-server card` prints the first ([`card_shown`]), with `--signed` the second as
/// JSON, for a web page.
pub async fn card(config: &Config) -> Result<(ServerCard, SignedCard), Error> {
    use h3_protocol::connection::Signer as _;
    let key = key::ServerKey::existing(&config.server.data)?.key();
    let bind = &config.server.bind;
    let failed = |e: &dyn fmt::Display| Error(format!("the server at {bind}: {e}"));
    let address = (tokio::net::lookup_host(bind)
        .await
        .map_err(|e| failed(&e))?)
    .next()
    .ok_or_else(|| failed(&"no address"))?;
    let mut client = client::Client::connect(reachable(address))
        .await
        .map_err(|e| failed(&e))?;
    client.pin(key);
    let welcome = client
        .hello("h3-server card")
        .await
        .map_err(|e| failed(&e))?;
    if !matches!(
        welcome,
        Some(h3_protocol::wire::ServerMessage::Welcome { .. })
    ) {
        return Err(failed(&format!("no welcome: {welcome:?}")));
    }
    let card = client.describe(1).await.map_err(|e| failed(&e))?;
    client.close().await;
    Ok(card)
}

/// `text` from a file, or a file's name, fit for a line on a terminal: at most its first `most`
/// characters, what is not printable escaped (a name can hold a terminal's commands, a line's end).
/// Quotes and `\\` stay as they are: a Windows path has them.
pub(crate) fn shown(text: &str, most: usize) -> String {
    let mut shown = String::new();
    for c in text.chars().take(most) {
        if matches!(c, '\\' | '"' | '\'') {
            shown.push(c);
        } else {
            shown.extend(c.escape_debug());
        }
    }
    shown
}

/// Where a client on this machine reaches a server bound to `address`: the loopback address for an
/// unspecified one (Windows refuses a connect to `0.0.0.0`; the battle lane's Windows verify,
/// 2026-10-16), else `address`.
pub(crate) fn reachable(mut address: SocketAddr) -> SocketAddr {
    if address.ip().is_unspecified() {
        let loopback = match address {
            SocketAddr::V4(_) => IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            SocketAddr::V6(_) => IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
        };
        address.set_ip(loopback);
    }
    address
}

/// The operator binds the account `login` to the public key `key` (64 hex digits) while no server
/// runs on the configuration's data directory (E16 M3 T2b; ADR-0019 point 1): after a forgotten
/// password, the key of the player's new one. From the next start only that key logs in. Its line
/// in the player log is `Rebound`. The account's display name.
pub fn rebind(config: &Config, login: &str, key: &str) -> Result<String, Error> {
    use accounts::Authenticator;
    let key = h3_protocol::account::from_hex(key)
        .filter(|key| accounts::Ed25519.accepts(key))
        .ok_or_else(|| {
            Error(String::from(
                "not a public key: 64 lowercase hex digits of an Ed25519 key",
            ))
        })?;
    let data = &config.server.data;
    let _lock = lock(data)?;
    // Looked for as a check does, which makes no log where there is none.
    let read = players::Players::opened(data, &open::Opener::check()).map_err(Error)?;
    if read.get(login).is_none() {
        return Err(Error(format!("no account `{login}`")));
    }
    let mut players = players::Players::open(data).map_err(Error)?;
    let event = players::Event::Rebound {
        login: login.to_owned(),
        key: players::Hex(key),
    };
    players
        .record(event)
        .map(|account| account.display)
        .map_err(|e| Error(format!("the player log: {e}")))
}
