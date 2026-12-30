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
//! - **Load Game's** (E24 M8, §8.63): the same stage 2; Host opens the network lobby in its load
//!   mode, whose list is this player's saves of the server. The lobbies of both kinds are listed
//!   under both menus, not told apart, as the original's: a guest's screen takes its host's mode. A
//!   server that keeps no saves says so in a box of the client's own.
//! - **A seat taken again** (E24 M8 T10, §8.58, the client's own: MCL-Q196 (b)): a game begun whose
//!   seat this machine keeps (`h3_map_client::leaving::Seats`) is open in Load Game's list alone
//!   (under New Game closed, as any begun: the original's session), its row saying that it runs
//!   (the third look, §8.70; while nobody is in it and a lobby loads a save of it the server does
//!   not list it), and Join takes the seat by its token, dialed beside the window; its place is then play's loading screen
//!   ([`Network::take_again`]), as `--online`'s.
//! - **The failures**: the dialog's boxes; why goes to standard error, and into a second box
//!   ([`reason_of`]) for a join on a server Search found, as the original's Search names its error,
//!   and for a game not opened on any (MCL-Q127 (b): the original says nothing there).
//!
//! **The hand-over** ([`Entered`]): Host and Join end the Multiplayer dialog
//! (`h3_view::shell::Ended::Network`) with the shell on `Screen::Scenario(_,
//! Kind::Network)`, the link inside a game in setup ([`Network::take_entered`]). That screen owns
//! the link from then on and polls it each pass; Back drops the hand-over, which closes the
//! connection (the server frees the slot, as the original's `network_close` leaves its session),
//! and the shell shows New Game's or Load Game's menu, whichever it came from, as the original's does.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::net::Ipv6Addr;
use std::path::Path;

use h3_map_client::connect::Options;
use h3_map_client::leaving::{Seat, Seats};
use h3_map_client::setup::{Event, Link, Lobby, Refusal, Request};
use h3_view::shell::menu::Did;
use h3_view::shell::multiplayer::{Ask, Failure, Multiplayer, Reason, Row, Told};

use begin::Launch;

pub mod begin;
pub mod name;
pub mod setup;

/// The time between two asks of the lobby's list (ms): the original's refresh under TCP/IP
/// (`multiplayer_tcp_start` 0x51147D).
pub const REFRESH: u32 = 1000;

/// A server's default port (`h3-server`'s `bind`).
pub const PORT: u16 = 7878;

/// The most characters of a player's name on the server (`h3_protocol`'s `PLAYER_CHARS`), the
/// Multiplayer dialog's name edit's (E24 M8 T10).
const NAME_CHARS: usize = 20;

/// The characters a seat's name was cut to when a player's longer name was kept with it before
/// (protocol v162 and older).
const CUT_CHARS: usize = 19;

/// The client's name in the hello: the crate's still, not the project's (Q2's answer).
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
    /// Opens a game in setup, a load's with `load`.
    fn open_setup(&mut self, rules: &str, name: &str, player: &str, load: bool);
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

    fn open_setup(&mut self, rules: &str, name: &str, player: &str, load: bool) {
        Self::open_setup(self, rules, name, player, load);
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

/// How a seat kept is taken again.
type Retake = Box<dyn FnMut(&Seat) -> Result<Launch, String>>;

/// The shell's connection to a server.
pub struct Network<L = Link> {
    /// The server TCP/IP dials: the configured one, or the last one a search found.
    server: Option<String>,
    dial: Dial<L>,
    link: Option<Dialed<L>>,
    /// The server Search asked for, until it answers.
    search: Option<Dialed<L>>,
    /// Whether a search found the server: a join refused there says why (the original's Search).
    found: bool,
    /// When the lobby's list was asked last (ms on the window's clock).
    asked: u32,
    entered: Option<Entered<L>>,
    /// The seats of servers' games this machine keeps.
    seats: Seats,
    retake: Retake,
    /// A seat being taken again.
    again: Option<Launch>,
    /// Whether the dialog is Load Game's.
    loads: bool,
}

impl<L: fmt::Debug> fmt::Debug for Network<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Network")
            .field("server", &self.server)
            .field("link", &self.link)
            .field("search", &self.search)
            .field("entered", &self.entered)
            .field("again", &self.again)
            .finish_non_exhaustive()
    }
}

impl Network {
    /// No connection yet, `server` the address TCP/IP dials (none: Search names one), the
    /// servers' keys in the file `pins`, the seats kept beside it.
    #[must_use]
    pub fn new(server: Option<String>, pins: &Path) -> Self {
        let (pins, keys) = (pins.to_owned(), pins.to_owned());
        Self::over(
            server,
            Box::new(move |address| Link::dial(address, HELLO, &keys)),
            Seats::beside(&pins),
            Box::new(move |seat| Launch::dialing(kept_seat(seat, &pins)?)),
        )
    }
}

impl<L: Lobbied> Network<L> {
    /// No connection yet, the links dialed by `dial`, the seats kept in `seats` taken again by
    /// `retake`.
    fn over(server: Option<String>, dial: Dial<L>, seats: Seats, retake: Retake) -> Self {
        Self {
            server,
            dial,
            link: None,
            search: None,
            found: false,
            asked: 0,
            entered: None,
            seats,
            retake,
            again: None,
            loads: false,
        }
    }

    /// Every connection closed: the shell left stage 2 and the network scenario screen.
    pub fn close(&mut self) {
        self.link = None;
        self.search = None;
        self.entered = None;
        self.again = None;
    }

    /// The seat of a game begun Join took again, once, for play behind its loading screen; the
    /// dialog ended with it as with a game joined.
    pub fn take_again(&mut self) -> Option<Launch> {
        self.again.take_if(|again| again.taken())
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
        self.loads = dialog.loads();
        while let Some(ask) = dialog.take_ask() {
            for told in self.asked_for(ask, now) {
                did = did.with(dialog.told(told));
            }
        }
        let mut told = self.searched(now);
        told.extend(self.polled(now));
        told.extend(self.retaken());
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
                    say!("shell: no server given: Search names one");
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
                    say!("shell: search: {address:?}: no server's address");
                    return self.not_found();
                }
            }
            Ask::Host { player, game } => return self.host(&player, &game),
            Ask::Join { player, game } => {
                if let Some(seat) = self.held(game, &player) {
                    return self.retakes(&seat);
                }
                // The link lives while Join is enabled, but may have gone since.
                if let Some(at) = &mut self.link {
                    at.player = cut(&player);
                    at.link.join_setup(game, &at.player);
                }
            }
        }
        Vec::new()
    }

    /// The seat this machine keeps of the game `game` begun on the open server: the one taken under
    /// `player`'s name if there are more, else the newest. None for a game in setup, whatever an
    /// older game's seat of its number says, nor under New Game (a game begun is gone on with from
    /// Load Game: MCL-Q196 (b)).
    fn held(&self, game: u32, player: &str) -> Option<Seat> {
        let at = self.link.as_ref().filter(|_| self.loads)?;
        if !at.link.lobby()?.games.iter().any(|g| g.game == game) {
            return None;
        }
        let mut seats = kept(&self.seats, &at.address);
        seats.retain(|seat| seat.game == game);
        let name = cut(player);
        // One kept before the server took the name's last character holds the rest of it.
        let shorter = |seat: &Seat| {
            seat.name.chars().count() == CUT_CHARS && name.starts_with(seat.name.as_str())
        };
        let exact = seats.iter().rposition(|seat| seat.name == name);
        match exact.or_else(|| seats.iter().rposition(shorter)) {
            Some(k) => Some(seats.swap_remove(k)),
            None => seats.pop(),
        }
    }

    /// The seat `seat` dialed to be taken again.
    fn retakes(&mut self, seat: &Seat) -> Vec<Told> {
        match (self.retake)(seat) {
            Ok(launch) => {
                self.again = Some(launch);
                Vec::new()
            }
            Err(why) => self.not_retaken(&why),
        }
    }

    /// The seat being taken again, polled: taken, the dialog ends and its links close; refused or
    /// lost, 456's box and why, the server's network open again.
    fn retaken(&mut self) -> Vec<Told> {
        let Some(again) = &mut self.again else {
            return Vec::new();
        };
        if again.taken() {
            return Vec::new();
        }
        let went = again.pass();
        tell(&went.notes);
        if let Some(why) = went.lost {
            return self.not_retaken(&why);
        }
        if !again.taken() {
            return Vec::new();
        }
        (self.link, self.search) = (None, None);
        vec![Told::Entered]
    }

    /// The seat not taken again: why it is to standard error.
    fn not_retaken(&mut self, why: &str) -> Vec<Told> {
        say!("shell: the seat kept: {why}");
        self.again = None;
        let stopped = why == h3_map_client::remote::refused(Refusal::GameStopped);
        let reason = if stopped {
            Reason::Stopped
        } else {
            Reason::Seat
        };
        let mut told = vec![Told::Refused(Some(reason))];
        if let Some(at) = self.link.as_ref().filter(|at| at.welcomed) {
            told.extend(opened(at, &self.seats, self.loads));
        }
        told
    }

    /// Host's OK: a game in setup named `game` asked for under the server's first rules for
    /// hosts' maps (*provisional*: a server's others when it has more than one), a load's under the
    /// first that keep saves.
    fn host(&mut self, player: &str, game: &str) -> Vec<Told> {
        let Some(at) = &mut self.link else {
            return vec![Told::Failed(Failure::Connection)];
        };
        let loads = self.loads;
        let listed = at.link.lobby().map_or(&[][..], |l| l.rules.as_slice());
        let rules = listed.iter().find(|r| r.saves || !loads);
        let Some(rules) = rules.map(|r| r.id.clone()) else {
            if !listed.is_empty() {
                say!("shell: {}: keeps no saves", at.address);
                return self.saveless();
            }
            say!("shell: {}: takes no host's map", at.address);
            return self.not_hosted(Reason::Hosts);
        };
        at.player = cut(player);
        at.link.open_setup(&rules, game, &at.player, loads);
        Vec::new()
    }

    /// A load refused by a server that keeps no saves: its words, the server's network open again.
    fn saveless(&self) -> Vec<Told> {
        let mut told = vec![Told::Saveless];
        if let Some(at) = self.link.as_ref().filter(|at| at.welcomed) {
            told.extend(opened(at, &self.seats, self.loads));
        }
        told
    }

    /// A game not opened for `why`: Join's boxes, the reason's on every server (MCL-Q127 (b)), the
    /// server's network open again.
    fn not_hosted(&self, why: Reason) -> Vec<Told> {
        let mut told = vec![Told::NotHosted(Some(why))];
        if let Some(at) = self.link.as_ref().filter(|at| at.welcomed) {
            told.extend(opened(at, &self.seats, self.loads));
        }
        told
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
                say!("shell: {address}: {e}");
                None
            }
        }
    }

    /// Nothing at Search's address: its box, then the server's network again, if one is open.
    fn not_found(&mut self) -> Vec<Told> {
        self.search = None;
        let mut told = vec![Told::Failed(Failure::NotFound)];
        if let Some(at) = self.link.as_ref().filter(|at| at.welcomed) {
            told.extend(opened(at, &self.seats, self.loads));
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
                    self.found = true;
                    at.welcomed = true;
                    self.link = self.search.take();
                    self.asked = now;
                    let (seats, loads) = (&self.seats, self.loads);
                    let told = self.link.iter().flat_map(|at| opened(at, seats, loads));
                    return told.collect();
                }
                Event::Goodbye(reason) => {
                    say!("shell: {}: {reason:?}", at.address);
                    return self.not_found();
                }
                Event::Lost(why) => {
                    say!("shell: {}: {why}", at.address);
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
                        told.extend(opened(at, &self.seats, self.loads));
                    }
                }
                Event::Listed if !searching => told.extend(games(at, &self.seats, self.loads)),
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
                    say!("shell: {}: {request:?} refused: {reason:?}", at.address);
                    match request {
                        Some(Request::Open) if reason == Refusal::SavesOff => {
                            told.push(Told::Saveless);
                            told.extend(opened(at, &self.seats, self.loads));
                        }
                        Some(Request::Open) => {
                            told.push(Told::NotHosted(Some(reason_of(reason))));
                            told.extend(opened(at, &self.seats, self.loads));
                        }
                        Some(Request::Join(_)) => {
                            told.push(Told::Refused(self.found.then(|| reason_of(reason))));
                            told.extend(opened(at, &self.seats, self.loads));
                        }
                        _ => {}
                    }
                }
                Event::Goodbye(_) | Event::Lost(_) => {
                    say!("shell: {}: {event:?}", at.address);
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
/// and its games as last listed, those whose seats `seats` keeps open.
fn opened<L: Lobbied>(at: &Dialed<L>, seats: &Seats, loads: bool) -> Vec<Told> {
    let shown = at.address.strip_prefix("ws://").unwrap_or(&at.address);
    let mut told = vec![Told::Opened(Some(shown.trim_end_matches('/').to_owned()))];
    told.extend(games(at, seats, loads));
    told
}

/// The lobby's list of `at` told, once it came: under Load Game (`loads`) a game begun open to the
/// holder of a seat of it.
fn games<L: Lobbied>(at: &Dialed<L>, seats: &Seats, loads: bool) -> Option<Told> {
    let held: Vec<u32> = if loads {
        kept(seats, &at.address).iter().map(|s| s.game).collect()
    } else {
        Vec::new()
    };
    (at.link.lobby()).map(|lobby| Told::Games(rows(lobby, &held)))
}

/// The seats `seats` keeps of the server at `address`, oldest first; none (told on standard error)
/// where the file does not read.
fn kept(seats: &Seats, address: &str) -> Vec<Seat> {
    let mut kept = seats.read().unwrap_or_else(|why| {
        say!("shell: the seats kept: {why}");
        Vec::new()
    });
    kept.retain(|seat| seat.address == address);
    kept
}

/// How `h3-map-view connect` names the seat `seat`, its token read from the seats beside `pins`.
///
/// # Errors
/// As [`Options::parse`]'s.
fn kept_seat(seat: &Seat, pins: &Path) -> Result<Options, String> {
    let (game, player) = (seat.game.to_string(), seat.player.to_string());
    let pins = pins.display().to_string();
    let args = [
        &seat.address,
        "--game",
        &game,
        "--player",
        &player,
        "--name",
        &seat.name,
        "--pins",
        &pins,
    ];
    Options::parse(&args.map(String::from))
}

/// Why the server refused a join or a game, as the second box says it.
const fn reason_of(refusal: Refusal) -> Reason {
    match refusal {
        Refusal::NoSuchGame => Reason::Gone,
        Refusal::SetupFull => Reason::Full,
        Refusal::BadName => Reason::Name,
        Refusal::NotLoggedIn => Reason::Account,
        Refusal::Draining => Reason::Closed,
        Refusal::TooManyGames => Reason::Games,
        Refusal::NoSuchRules => Reason::Hosts,
        _ => Reason::Other,
    }
}

/// The list's rows: the games in setup, open while they take a player, and the games begun from
/// one, closed but to the holder of a seat of theirs, whose row says that it runs (`held`:
/// MCL-Q196 (b), Load Game's), in the ids' order.
#[must_use]
pub fn rows(lobby: &Lobby, held: &[u32]) -> Vec<Row> {
    let waiting = lobby.setups.iter().map(|s| Row {
        game: s.game,
        name: s.name.clone(),
        host: s.host.clone(),
        players: s.slots,
        open: !s.full,
        running: false,
    });
    let begun = lobby.games.iter().filter_map(|g| {
        let setup = g.setup.as_ref()?;
        let held = held.contains(&g.game);
        Some(Row {
            game: g.game,
            name: setup.name.clone(),
            host: setup.host.clone(),
            players: setup.slots,
            open: held,
            running: held,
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
        say!("shell: {line}");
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
