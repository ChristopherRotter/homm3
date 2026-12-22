//! The connection's life in the shell (E24 M8 T7c, `docs/epics/E24-design-m8.md` §8.46,
//! *provisional*): the Multiplayer dialog's stage 2 against a server, over the setup's polled link
//! (`h3_map_client::setup`, T7b3), and the hand-over of the game in setup it entered to the
//! network scenario screen (T7d).
//!
//! - **The server** ([`configured`]): `--server <address>`, else the settings file's `[network]`
//!   table's `server`, else none; Search's address instead of either once it answered, for this
//!   run. [`address_of`] reads a bare name or address as a player types it: `ws://` before it, the
//!   server's default port after it.
//! - **Stage 2** ([`Network::serve`], each pass of the window's loop, never waiting): what the
//!   dialog asks taken, what the link gives told. TCP/IP dials the server at once (none: the
//!   stage waits for Search); the welcome opens the network; the lobby's list is asked again
//!   [`REFRESH`] after the last ask while the stage shows (the original's second under TCP/IP).
//!   Search dials its address beside the server's link, which stays until the other answers and
//!   goes on when it does not.
//! - **The rows** ([`rows`]): the games in setup, and those begun from one, closed with their
//!   texts as they were (protocol v152), in the ids' order, so that a game keeps its row when it
//!   begins. A whole game made without a setup (the tests', the runners') is left out.
//! - **The failures**: the dialog's boxes; why goes to standard error.
//!
//! **The hand-over** ([`Entered`]): Host and Join end the Multiplayer dialog
//! (`h3_view::shell::Ended::Network`) with the shell on `Screen::Scenario(Game::New,
//! Kind::Network)`, the link inside a game in setup ([`Network::take_entered`]). That screen owns
//! the link from then on and polls it each pass; Back drops the hand-over, which closes the
//! connection (the server frees the slot, as the original's `network_close` leaves its session),
//! and the shell shows New Game's menu, as the original's does.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::net::Ipv6Addr;
use std::path::Path;

use h3_map_client::setup::{Event, Link, Lobby, Request};
use h3_view::shell::menu::Did;
use h3_view::shell::multiplayer::{Ask, Failure, Multiplayer, Row, Told};

pub mod begin;
pub mod name;
pub mod setup;

/// The time between two asks of the lobby's list (ms): the original's refresh under TCP/IP
/// (`multiplayer_tcp_start` 0x51147D).
pub const REFRESH: u32 = 1000;

/// A server's default port (`h3-server`'s `bind`).
pub const PORT: u16 = 7878;

/// The most characters of a player's name on the server (`h3_protocol`'s `NAME_CHARS`, the Host
/// dialog's room; the Multiplayer dialog's name holds one more, cut here: *provisional*).
const NAME_CHARS: usize = 19;

/// The client's name in the hello.
const HELLO: &str = "h3-client";

/// A game in setup this client is in, as stage 2 hands it to the network scenario screen (`L`: a
/// test's own link).
#[derive(Debug)]
pub struct Entered<L = Link> {
    /// The connection, in the setup (`Stage::Setup`): its last state ([`Link::view`]) and the
    /// host's list ([`Link::list`]) as far as they came.
    pub link: L,
    /// Whether this client opened the game (else it joined). The host's role may move later:
    /// [`Link::is_host`] says who has it now.
    pub host: bool,
    /// The game's id on the server.
    pub game: u32,
    /// The player's name, as the server took it.
    pub player: String,
    /// The server's address as dialed (`ws://…` or `wss://…`).
    pub address: String,
    /// What came with the entry and stage 2 did not look at, in order.
    kept: Vec<Event>,
}

impl<L: Lobbied> Entered<L> {
    /// The hand-over of `link` in the game `game`, `kept` what came after the entry.
    #[must_use]
    pub const fn new(
        link: L,
        host: bool,
        game: u32,
        player: String,
        address: String,
        kept: Vec<Event>,
    ) -> Self {
        Self {
            link,
            host,
            game,
            player,
            address,
            kept,
        }
    }

    /// What came since the last call, in order, nothing waited for: first what came with the
    /// entry, then the link's ([`Link::poll`]). The screen calls this, not the link's own poll.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = std::mem::take(&mut self.kept);
        events.extend(self.link.poll());
        events
    }
}

/// What stage 2 needs of a connection: the setup's link ([`Link`]), a test's own beside it.
pub trait Lobbied {
    /// What came since the last call, in order, nothing waited for.
    fn poll(&mut self) -> Vec<Event>;
    /// The lobby's last list.
    fn lobby(&self) -> Option<&Lobby>;
    /// Asks the lobby's list.
    fn list_games(&mut self);
    /// Opens a game in setup.
    fn open_setup(&mut self, rules: &str, name: &str, player: &str);
    /// Joins a game in setup.
    fn join_setup(&mut self, game: u32, player: &str);
}

impl Lobbied for Link {
    fn poll(&mut self) -> Vec<Event> {
        Self::poll(self)
    }

    fn lobby(&self) -> Option<&Lobby> {
        Self::lobby(self)
    }

    fn list_games(&mut self) {
        Self::list_games(self);
    }

    fn open_setup(&mut self, rules: &str, name: &str, player: &str) {
        Self::open_setup(self, rules, name, player);
    }

    fn join_setup(&mut self, game: u32, player: &str) {
        Self::join_setup(self, game, player);
    }
}

/// A server dialed.
#[derive(Debug)]
struct Dialed<L> {
    link: L,
    /// Its address as dialed.
    address: String,
    /// Whether it answered: the welcome held.
    welcomed: bool,
    /// The player's name of the game asked for, until the server answers.
    player: String,
}

/// How a link is dialed: by its address.
type Dial<L> = Box<dyn FnMut(&str) -> Result<L, String>>;

/// The shell's connection to a server.
pub struct Network<L = Link> {
    /// The server TCP/IP dials: the configured one, or the last one a search found.
    server: Option<String>,
    dial: Dial<L>,
    link: Option<Dialed<L>>,
    /// The server Search asked for, until it answers.
    search: Option<Dialed<L>>,
    /// When the lobby's list was asked last (ms on the window's clock).
    asked: u32,
    entered: Option<Entered<L>>,
}

impl<L: fmt::Debug> fmt::Debug for Network<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Network")
            .field("server", &self.server)
            .field("link", &self.link)
            .field("search", &self.search)
            .field("entered", &self.entered)
            .finish_non_exhaustive()
    }
}

impl Network {
    /// No connection yet, `server` the address TCP/IP dials (none: Search names one), the
    /// servers' keys in the file `pins`.
    #[must_use]
    pub fn new(server: Option<String>, pins: &Path) -> Self {
        let pins = pins.to_owned();
        Self::over(
            server,
            Box::new(move |address| Link::dial(address, HELLO, &pins)),
        )
    }
}

impl<L: Lobbied> Network<L> {
    /// No connection yet, the links dialed by `dial`.
    fn over(server: Option<String>, dial: Dial<L>) -> Self {
        Self {
            server,
            dial,
            link: None,
            search: None,
            asked: 0,
            entered: None,
        }
    }

    /// Every connection closed: the shell left stage 2 and the network scenario screen.
    pub fn close(&mut self) {
        self.link = None;
        self.search = None;
        self.entered = None;
    }

    /// The game in setup Host or Join entered, once, for its scenario screen.
    pub fn take_entered(&mut self) -> Option<Entered<L>> {
        self.entered.take()
    }

    /// One pass of the window's loop at `now` (ms) with the Multiplayer dialog `dialog` on: its
    /// asks taken, the links polled, what came told. Whether the dialog shows otherwise, and how
    /// it ended.
    pub fn serve(&mut self, dialog: &mut Multiplayer, now: u32) -> Did {
        let mut did = Did::default();
        while let Some(ask) = dialog.take_ask() {
            for told in self.asked_for(ask, now) {
                did = did.with(dialog.told(told));
            }
        }
        let mut told = self.searched(now);
        told.extend(self.polled(now));
        for told in told {
            did = did.with(dialog.told(told));
        }
        // (An answer that lets wait shows on the cursor.)
        did.with(dialog.clock(now))
    }

    /// The dialog asks `ask`: what it is told at once.
    fn asked_for(&mut self, ask: Ask, now: u32) -> Vec<Told> {
        match ask {
            Ask::Open => {
                let Some(server) = self.server.clone() else {
                    eprintln!("h3-client shell: no server given: Search names one");
                    return vec![Told::Unnamed];
                };
                self.link = self.dialed(&server, now);
                if self.link.is_none() {
                    return vec![Told::Failed(Failure::Connection)];
                }
            }
            Ask::Close => self.close(),
            Ask::Search { address } => {
                self.search = address_of(&address).and_then(|at| self.dialed(&at, now));
                if self.search.is_none() {
                    eprintln!("h3-client shell: search: {address:?}: no server's address");
                    return self.not_found();
                }
            }
            Ask::Host { player, game } => return self.host(&player, &game),
            Ask::Join { player, game } => {
                // The link lives while Join is enabled, but may have gone since.
                if let Some(at) = &mut self.link {
                    at.player = cut(&player);
                    at.link.join_setup(game, &at.player);
                }
            }
        }
        Vec::new()
    }

    /// Host's OK: a game in setup named `game` asked for under the server's first rules for
    /// hosts' maps (*provisional*: a server's others when it has more than one).
    fn host(&mut self, player: &str, game: &str) -> Vec<Told> {
        let Some(at) = &mut self.link else {
            return vec![Told::NotHosted];
        };
        let rules = at
            .link
            .lobby()
            .and_then(|l| l.rules.first())
            .map(|r| r.id.clone());
        let Some(rules) = rules else {
            eprintln!("h3-client shell: {}: takes no host's map", at.address);
            return vec![Told::NotHosted];
        };
        at.player = cut(player);
        at.link.open_setup(&rules, game, &at.player);
        Vec::new()
    }

    /// `address` dialed at `now`, none when it cannot be (told on standard error).
    fn dialed(&mut self, address: &str, now: u32) -> Option<Dialed<L>> {
        self.asked = now;
        match (self.dial)(address) {
            Ok(link) => Some(Dialed {
                link,
                address: address.to_owned(),
                welcomed: false,
                player: String::new(),
            }),
            Err(e) => {
                eprintln!("h3-client shell: {address}: {e}");
                None
            }
        }
    }

    /// Nothing at Search's address: its box, then the server's network again, if one is open.
    fn not_found(&mut self) -> Vec<Told> {
        self.search = None;
        let mut told = vec![Told::Failed(Failure::NotFound)];
        if let Some(at) = self.link.as_ref().filter(|at| at.welcomed) {
            told.extend(opened(at));
        }
        told
    }

    /// Search's server polled: its welcome makes it the shell's for this run.
    fn searched(&mut self, now: u32) -> Vec<Told> {
        let Some(at) = &mut self.search else {
            return Vec::new();
        };
        for event in at.link.poll() {
            match event {
                Event::Welcomed(lines) => {
                    tell(&lines);
                    self.server = Some(at.address.clone());
                    at.welcomed = true;
                    self.link = self.search.take();
                    self.asked = now;
                    return self.link.iter().flat_map(opened).collect();
                }
                Event::Goodbye(reason) => {
                    eprintln!("h3-client shell: {}: {reason:?}", at.address);
                    return self.not_found();
                }
                Event::Lost(why) => {
                    eprintln!("h3-client shell: {}: {why}", at.address);
                    return self.not_found();
                }
                _ => {}
            }
        }
        Vec::new()
    }

    /// The server's link polled, its list asked again when it is time.
    fn polled(&mut self, now: u32) -> Vec<Told> {
        // While Search waits the stage shows its server's list, none yet.
        let searching = self.search.is_some();
        let Some(at) = &mut self.link else {
            return Vec::new();
        };
        if at.welcomed && now.saturating_sub(self.asked) >= REFRESH {
            self.asked = now;
            at.link.list_games();
        }
        let mut told = Vec::new();
        let mut events = at.link.poll().into_iter();
        while let Some(event) = events.next() {
            match event {
                Event::Welcomed(lines) => {
                    tell(&lines);
                    // The link asks the first list by itself.
                    self.asked = now;
                    at.welcomed = true;
                    if !searching {
                        told.extend(opened(at));
                    }
                }
                Event::Listed if !searching => told.extend(at.link.lobby().map(listed)),
                Event::Opened(game) | Event::Joined(game) => {
                    let host = matches!(event, Event::Opened(_));
                    let kept = events.collect();
                    if let Some(at) = self.link.take() {
                        let Dialed {
                            link,
                            address,
                            player,
                            ..
                        } = at;
                        let entered = Entered::new(link, host, game, player, address, kept);
                        self.entered = Some(entered);
                    }
                    self.search = None;
                    told.push(Told::Entered);
                    return told;
                }
                Event::Refused { request, reason } => {
                    eprintln!(
                        "h3-client shell: {}: {request:?} refused: {reason:?}",
                        at.address
                    );
                    match request {
                        Some(Request::Open) => told.push(Told::NotHosted),
                        Some(Request::Join(_)) => {
                            told.push(Told::Failed(Failure::Refused));
                            told.extend(opened(at));
                        }
                        _ => {}
                    }
                }
                Event::Goodbye(_) | Event::Lost(_) => {
                    eprintln!("h3-client shell: {}: {event:?}", at.address);
                    self.link = None;
                    if !searching {
                        told.extend([Told::Games(Vec::new()), Told::Failed(Failure::Connection)]);
                    }
                    return told;
                }
                _ => {}
            }
        }
        told
    }
}

/// The network of `at` told open, its line the address without what every plain one starts with,
/// and its games as last listed.
fn opened<L: Lobbied>(at: &Dialed<L>) -> Vec<Told> {
    let shown = at.address.strip_prefix("ws://").unwrap_or(&at.address);
    let mut told = vec![Told::Opened(Some(shown.trim_end_matches('/').to_owned()))];
    told.extend(at.link.lobby().map(listed));
    told
}

/// The lobby's list told.
fn listed(lobby: &Lobby) -> Told {
    Told::Games(rows(lobby))
}

/// The list's rows: the games in setup, open while they take a player, and the games begun from
/// one, closed, in the ids' order.
#[must_use]
pub fn rows(lobby: &Lobby) -> Vec<Row> {
    let waiting = lobby.setups.iter().map(|s| Row {
        game: s.game,
        name: s.name.clone(),
        host: s.host.clone(),
        players: s.slots,
        open: !s.full,
    });
    let begun = lobby.games.iter().filter_map(|g| {
        let setup = g.setup.as_ref()?;
        Some(Row {
            game: g.game,
            name: setup.name.clone(),
            host: setup.host.clone(),
            players: setup.slots,
            open: false,
        })
    });
    let mut rows: Vec<Row> = waiting.chain(begun).collect();
    rows.sort_by_key(|row| row.game);
    rows
}

/// A player's name as the server takes it: its first [`NAME_CHARS`] characters.
fn cut(name: &str) -> String {
    name.chars().take(NAME_CHARS).collect()
}

/// A welcome's lines told on standard error.
fn tell(lines: &[String]) {
    for line in lines {
        eprintln!("h3-client shell: {line}");
    }
}

/// The address `typed` names (`--server`'s, the settings', Search's edit's) as the link dials it:
/// a `ws://` or `wss://` address as it is; a name or an address, with a port or without
/// ([`PORT`]), over plain `ws://`; none when it is neither.
#[must_use]
pub fn address_of(typed: &str) -> Option<String> {
    let typed = typed.trim();
    if let Some((scheme, rest)) = typed.split_once("://") {
        let known = matches!(scheme, "ws" | "wss") && !rest.is_empty();
        return known.then(|| typed.to_owned());
    }
    if typed.is_empty() || typed.contains(|c: char| c.is_whitespace() || c == '/') {
        return None;
    }
    if typed.parse::<Ipv6Addr>().is_ok() {
        return Some(format!("ws://[{typed}]:{PORT}"));
    }
    // A port after the last colon, past an IPv6 address's bracket.
    let ported = typed
        .rsplit_once(':')
        .is_some_and(|(_, port)| port.parse::<u16>().is_ok());
    Some(if ported {
        format!("ws://{typed}")
    } else {
        format!("ws://{typed}:{PORT}")
    })
}

/// The server TCP/IP dials: `flag`'s (`--server`), else the settings file `settings`' `[network]`
/// table's `server`; none when neither names one.
///
/// # Errors
/// The address is none ([`address_of`]); the file does not read or is not TOML; its `server` is no
/// text.
pub fn configured(flag: Option<&str>, settings: Option<&Path>) -> Result<Option<String>, String> {
    let given = match (flag, settings) {
        (Some(flag), _) => Some(flag.to_owned()),
        (None, Some(path)) => match fs::read_to_string(path) {
            Ok(text) => server_in(&text).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        },
        (None, None) => None,
    };
    given
        .map(|typed| address_of(&typed).ok_or_else(|| format!("no server's address: {typed:?}")))
        .transpose()
}

/// The settings text's `[network]` table's `server`.
fn server_in(text: &str) -> Result<Option<String>, String> {
    let file: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let Some(server) = file.get("network").and_then(|n| n.get("server")) else {
        return Ok(None);
    };
    match server.as_str() {
        Some(server) => Ok(Some(server.to_owned())),
        None => Err("[network] server is no text".to_owned()),
    }
}

#[cfg(test)]
mod tests;
