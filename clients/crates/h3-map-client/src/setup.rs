//! A game in setup from the client's side (E24 M8 T7b3, `docs/epics/E24-design-m8.md` §8.45,
//! *provisional*): one connection to a server from its dial to the seat of the begun game, polled
//! and never waited for, so that a window draws on while it dials, lists, sets up and uploads.
//! What the shell's stage 2, its network scenario screen and the headless `h3-map-view connect
//! --host` and `--join` stand on.
//!
//! ```text
//! let mut link = Link::dial(address, name, pins)?;     // at once: the thread dials
//! loop {
//!     for event in link.poll() { … }                   // each frame; `wait` for a headless caller
//!     link.lobby(); link.view(); link.list();          // what it knows, whenever drawn
//!     link.open(…); link.set(…); link.begin(…);        // asked, answered by a later poll
//! }
//! let remote = link.take_seat();                       // after `Event::Seated`
//! ```
//!
//! - **The dial** is the seat's ([`crate::remote`]: the hello, the welcome's checks, the key pinned
//!   per address); once welcomed the link asks the lobby's list by itself. A request made before
//!   the welcome waits for it.
//! - **The lobby** ([`Link::list_games`], asked again as often as its screen likes): the last list
//!   ([`Link::lobby`]). The server closes a connection that asks nothing for a minute in its lobby;
//!   the link dials again by itself then, and tells nothing.
//! - **The setup** ([`Link::open_setup`], [`Link::join_setup`]): its whole state, told at each
//!   change ([`Link::view`], [`Event::State`] with the cause; a colour's record is the view's
//!   `record`), the host's list, which comes in pieces ([`Link::list`]), and the selected map's
//!   heroes ([`Link::heroes`]). Each request is the server's to judge: an accepted one shows in the
//!   next state (every slot's), a refused one changes nothing ([`Event::Refused`] with the request
//!   and the reason). Requests go at a pace the server takes ([`mod@ask`]), a long list behind the
//!   others.
//! - **Begin** ([`Link::begin`]): the size, then the host's selected map's file in pieces, its
//!   share done read for a progress picture ([`Link::uploaded`]). A refusal leaves the setup as it
//!   was. At the server's `GameJoined` the connection becomes the begun game's seat
//!   ([`Link::take_seat`]: a [`Remote`], its record empty, `GameSnapshot` and what follows told as
//!   after `Remote::join`, its clock the setup's), which a drop later re-takes by its token.
//! - **Leaving** ([`Link::leave`]): the server closes the connection; the link dials again for the
//!   lobby and tells [`Event::Left`]. After a goodbye or a loss the link is over until
//!   [`Link::again`].
//! - **A saved game loaded** (the original's load mode, v168, design-m8 §8.63): a setup opened so
//!   ([`Link::open_setup`]'s `load`) whose host's list holds saves ([`MapSummary::save`]); the
//!   selection names the save with its key ([`Link::select_save`]), the server puts its own summary in
//!   the entry's place ([`Event::Entry`]), and the host's Load ([`Link::load`]) has no file to send.
//! - **The rows' conversions** ([`summary`], [`entry`], [`heroes`], [`shown_heroes`], [`record`],
//!   [`shown_record`], [`bonus`], [`shown_bonus`], [`saved`], [`save_file`]): between the scenario screen's and the wire's.
//!
//! *Provisional* (agent decisions): the names; the paces and bounds of [`mod@ask`]; the file's
//! pieces kept [`AHEAD`] of the socket.

use std::path::Path;
use std::time::Duration;

use h3_battle_client::net::{Connection, Incoming};
use h3_protocol::upload;
use h3_protocol::wire::game::{HostRules, MapGameInfo, OfferClock};
use h3_protocol::wire::{ClientMessage, ServerMessage, is_line};

use crate::host::TURN_MINUTES;
use crate::remote::{self, Greeting, Joined, KEEP_ALIVE, Redial, Remote, SILENCE, Sent};

mod ask;
mod convert;
pub mod headless;
#[cfg(test)]
mod tests;

pub use ask::Request;
use ask::{Asked, Outbox};
pub use convert::{
    bonus, entry, heroes, record, save_file, saved, shown_bonus, shown_heroes, shown_record,
    summary,
};
pub use h3_protocol::wire::save::{SavedGame, SavedSeat};
/// The wire's types the link gives and takes, for a caller without the protocol's crate.
pub use h3_protocol::wire::setup::{
    BegunSetup, MapSummary, SLOTS, SetupBonus, SetupCause, SetupChoice, SetupHeroes, SetupInfo,
    SetupLook, SetupRecord, SetupSlot, SetupView, SummarySeat,
};
pub use h3_protocol::wire::{GoodbyeReason, Refusal};

/// The pieces of the host's file queued before the socket took the ones before them.
const AHEAD: usize = 16;

/// How long a headless caller's wait sleeps while something is due without a message.
const STEP: Duration = Duration::from_millis(10);

/// Where a link is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Dialing, or greeted and not welcomed yet.
    Dialing,
    /// Welcomed, in no game.
    Lobby,
    /// In a game in setup.
    Setup,
    /// The game begun: the seat is [`Link::take_seat`]'s.
    Seated,
    /// Over: the server said goodbye or the connection is lost ([`Link::again`]).
    Over,
}

/// The lobby's list as the server told it last, what a client of setups reads of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lobby {
    /// The games in setup, by id.
    pub setups: Vec<SetupInfo>,
    /// The rules a setup may be opened under, in the server's order; none: it takes no host's map.
    pub rules: Vec<HostRules>,
    /// The whole games begun, by id (one id space with the setups): one begun from a setup keeps its
    /// row's texts ([`MapGameInfo::setup`]).
    pub games: Vec<MapGameInfo>,
}

/// What came, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The server's welcome held (its program, a key pinned at a first contact: a report's lines).
    Welcomed(Vec<String>),
    /// The lobby's list came ([`Link::lobby`]).
    Listed,
    /// This client's setup is open, itself its host ([`Link::view`]).
    Opened(u32),
    /// This client holds a slot of the setup ([`Link::view`]); the host's list follows.
    Joined(u32),
    /// The setup changed ([`Link::view`] holds the last state).
    State {
        /// Why: another slot's arrival or leaving, or a change.
        cause: SetupCause,
        /// The name of the slot the cause names, the one that left included.
        name: Option<String>,
    },
    /// The host's list came or grew ([`Link::list`]), from this entry on (0: a new one); whether it
    /// is whole is [`Link::listed`]'s.
    List(usize),
    /// The server's own summary of the selected save came in the place of this entry of the list (a
    /// load's: [`Link::list`] has it).
    Entry(usize),
    /// The selected map's heroes came or grew ([`Link::heroes`]).
    Heroes,
    /// Another slot's chat line.
    Said {
        /// The slot.
        slot: u8,
        /// Its name.
        name: String,
        /// The line.
        text: String,
    },
    /// The chat's ping came back after this many ms.
    Pinged(u32),
    /// A request of this link's was refused; nothing changed. The request is none if the link
    /// cannot tell which.
    Refused {
        /// The request.
        request: Option<Request>,
        /// Why.
        reason: Refusal,
    },
    /// The host began the game: the setup is held while the map goes up; it ends at `Seated`, at a
    /// `State` that does not begin, or at the goodbye.
    Beginning,
    /// The game began and this client's seat is taken ([`Link::take_seat`]).
    Seated {
        /// The game's id (the setup's).
        game: u32,
        /// The seat's player: its index among the map's players.
        player: u8,
        /// The colour its slot held.
        colour: Option<u8>,
    },
    /// The setup was left ([`Link::leave`]): the link dials again for the lobby.
    Left,
    /// The server's last message; the link is over.
    Goodbye(GoodbyeReason),
    /// The dial failed or the connection is lost, and why; the link is over.
    Lost(String),
}

/// The host's map's file on its way.
#[derive(Debug)]
struct Upload {
    file: Vec<u8>,
    /// The most bytes of a piece, once the server is ready.
    piece: Option<usize>,
    /// The next piece's index.
    next: usize,
    /// The connection's messages before the first piece.
    before: usize,
}

/// A connection to a server for its lobby and a game in setup.
#[derive(Debug)]
pub struct Link {
    redial: Redial,
    /// None once over, or handed to the seat.
    connection: Option<Connection>,
    /// Until the welcome.
    greeting: Option<Greeting>,
    stage: Stage,
    /// The messages queued on this connection.
    queued: usize,
    /// The last number sent (the lobby's list, the opening, Begin).
    seq: u32,
    outbox: Outbox,
    lobby: Option<Lobby>,
    view: Option<SetupView>,
    list: Vec<MapSummary>,
    /// Whether the list is whole.
    listed: bool,
    heroes: SetupHeroes,
    upload: Option<Upload>,
    /// Whether the setup is being left.
    leaving: bool,
    /// Whether the welcome is told (not when the link dialed again by itself).
    told: bool,
    seat: Option<Box<Remote>>,
    /// The chat's ping not answered yet: its nonce and when it went.
    ping: Option<(u32, Sent)>,
    nonce: u32,
    heard: Sent,
    quiet: Sent,
    /// How long the link stays quiet before a keep-alive and how long a server may be silent
    /// ([`KEEP_ALIVE`], [`SILENCE`]; a test's shorter).
    patience: (Duration, Duration),
    events: Vec<Event>,
}

impl Link {
    /// Dials `address` (`ws://…` or `wss://…`), the hello's name `name`, the servers' keys in the
    /// file `pins`: on the connection's own thread, at once. A dial that fails comes as
    /// [`Event::Lost`].
    ///
    /// # Errors
    /// The pins file does not read; the operating system gives no nonce.
    pub fn dial(address: &str, name: &str, pins: &Path) -> Result<Self, String> {
        let redial = Redial::of(address, name, pins);
        let (greeting, connection) = Greeting::dial(&redial)?;
        Ok(Self {
            redial,
            connection: Some(connection),
            greeting: Some(greeting),
            stage: Stage::Dialing,
            queued: 1,
            seq: 0,
            outbox: Outbox::new(),
            lobby: None,
            view: None,
            list: Vec::new(),
            listed: false,
            heroes: SetupHeroes::default(),
            upload: None,
            leaving: false,
            told: true,
            seat: None,
            ping: None,
            nonce: 0,
            heard: Sent::now(),
            quiet: Sent::now(),
            patience: (KEEP_ALIVE, SILENCE),
            events: Vec::new(),
        })
    }

    /// Dials again for the lobby, whatever the link was: after a goodbye or a loss, or to leave at
    /// once. What it kept of a setup is gone, the lobby's list stays until the next.
    ///
    /// # Errors
    /// [`Link::dial`]'s.
    pub fn again(&mut self) -> Result<(), String> {
        self.outbox.clear();
        self.told = true;
        self.redialed()
    }

    /// What came since the last call, in order, nothing waited for; what is due is sent.
    pub fn poll(&mut self) -> Vec<Event> {
        while let Some(incoming) = self.connection.as_ref().and_then(Connection::poll) {
            self.take(incoming);
        }
        self.due();
        std::mem::take(&mut self.events)
    }

    /// [`Link::poll`] for a headless caller: returns once something came, at most after `within`.
    pub fn wait(&mut self, within: Duration) -> Vec<Event> {
        let until = Sent::now() + within;
        loop {
            let events = self.poll();
            let left = until.saturating_duration_since(Sent::now());
            let Some(connection) = self.connection.as_ref().filter(|_| !left.is_zero()) else {
                return events;
            };
            if !events.is_empty() {
                return events;
            }
            let busy = self.outbox.waits() || self.upload.is_some();
            let step = if busy { STEP } else { Duration::from_secs(1) };
            if let Some(incoming) = connection.wait(step.min(left)) {
                self.take(incoming);
            }
        }
    }

    /// Where the link is.
    #[must_use]
    pub const fn stage(&self) -> Stage {
        self.stage
    }

    /// The lobby's last list.
    #[must_use]
    pub const fn lobby(&self) -> Option<&Lobby> {
        self.lobby.as_ref()
    }

    /// The setup's last state, kept after the game began and after a goodbye (its slots' names, for
    /// the chat); none in the lobby.
    #[must_use]
    pub const fn view(&self) -> Option<&SetupView> {
        self.view.as_ref()
    }

    /// The host's list: a guest's as far as it came, the host's own whole.
    #[must_use]
    pub fn list(&self) -> &[MapSummary] {
        &self.list
    }

    /// Whether the host's list is whole, by the host's word (the host's own unless the server refused
    /// a part of it).
    #[must_use]
    pub const fn listed(&self) -> bool {
        self.listed
    }

    /// The selected map's heroes: a guest's as far as they came, none without a selection; the
    /// host's own as it selected them last.
    #[must_use]
    pub const fn heroes(&self) -> &SetupHeroes {
        &self.heroes
    }

    /// The selected map's summary.
    #[must_use]
    pub fn selected(&self) -> Option<&MapSummary> {
        let entry = usize::try_from(self.view.as_ref()?.selection?).ok()?;
        self.list.get(entry)
    }

    /// The slot this client holds.
    #[must_use]
    pub fn slot(&self) -> Option<u8> {
        self.view.as_ref().map(|view| view.you)
    }

    /// The colour this client's slot holds.
    #[must_use]
    pub fn colour(&self) -> Option<u8> {
        let view = self.view.as_ref()?;
        view.slots.get(usize::from(view.you))?.as_ref()?.colour
    }

    /// Whether this client is the setup's host.
    #[must_use]
    pub fn is_host(&self) -> bool {
        self.view.as_ref().is_some_and(|view| view.host == view.you)
    }

    /// The requests about the setup the server has not answered yet, in the order it takes them,
    /// the later pieces of a list and of a map's heroes left out (E24 M8 T7e): with them done to
    /// [`Link::view`], the scenario screen shows its own presses at once. None outside a setup.
    pub fn unanswered(&self) -> impl Iterator<Item = Request> {
        self.outbox.open()
    }

    /// Whether every request made is answered, a chat line needing none.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.outbox.settled()
    }

    /// The bytes of the host's file gone and its size, from [`Link::begin`] until the game begins
    /// or the setup goes on.
    #[must_use]
    pub fn uploaded(&self) -> Option<(usize, usize)> {
        let upload = self.upload.as_ref()?;
        let size = upload.file.len();
        let gone = self.connection.as_ref().map_or(0, Connection::sent);
        let gone = gone.saturating_sub(upload.before).min(upload.next);
        let bytes = gone.saturating_mul(upload.piece.unwrap_or(0));
        Some((bytes.min(size), size))
    }

    /// The begun game's seat, once, after [`Event::Seated`].
    pub fn take_seat(&mut self) -> Option<Remote> {
        self.seat.take().map(|seat| *seat)
    }

    /// Whether the colours asked are not answered yet.
    fn asks_colours(&self) -> bool {
        self.outbox
            .any(|request| matches!(request, Request::Colours(_)))
    }

    /// Asks the lobby's list ([`Event::Listed`]); nothing while one is asked already.
    pub fn list_games(&mut self) {
        if !self.outbox.any(|request| request == Request::List) {
            let seq = self.next();
            self.ask(Request::List, ClientMessage::ListGames { seq });
        }
    }

    /// Opens a game in setup under the server's rules `rules` (a [`Lobby::rules`]' id), named
    /// `name`, this client its host in slot 0 as `player` (1 to 19 characters, `player` to 20):
    /// [`Event::Opened`]. With `load` it loads a saved game: its host's list holds saves.
    pub fn open_setup(&mut self, rules: &str, name: &str, player: &str, load: bool) {
        let message = ClientMessage::OpenSetup {
            seq: self.next(),
            rules: rules.to_owned(),
            name: name.to_owned(),
            player: player.to_owned(),
            load,
        };
        self.ask(Request::Open, message);
    }

    /// Joins the game in setup `game` as `player`: [`Event::Joined`], then the host's list.
    pub fn join_setup(&mut self, game: u32, player: &str) {
        let player = player.to_owned();
        self.ask(
            Request::Join(game),
            ClientMessage::JoinSetup { game, player },
        );
    }

    /// The host's list of maps, whole ([`summary`] of its entries): sent in pieces; the selection
    /// goes and the colours with it, every town and hero back to Random.
    pub fn send_list(&mut self, entries: Vec<MapSummary>) {
        self.list.clone_from(&entries);
        self.listed = true;
        self.heroes = SetupHeroes::default();
        let mut from = 0;
        let pieces = convert::list_pieces(entries);
        let whole = pieces.len();
        let pieces = (1..).zip(pieces).map(|(k, entries)| {
            let count = u32::try_from(entries.len()).unwrap_or(u32::MAX);
            let last = k == whole;
            let piece = ClientMessage::SetupMaps {
                from,
                entries,
                last,
            };
            from = from.saturating_add(count);
            Asked::new(Request::Maps, piece)
        });
        let pieces = pieces.collect();
        self.queue(|outbox| outbox.push_list(pieces));
    }

    /// The host selects its list's entry `entry`, its map's heroes `heroes` ([`heroes`] of the
    /// entry's), or none with no heroes: every town and hero back to Random, and the server gives
    /// the slots the colours a human may play there, in their order.
    pub fn select(&mut self, entry: Option<u32>, heroes: SetupHeroes) {
        self.heroes.clone_from(&heroes);
        for (k, piece) in convert::hero_pieces(heroes).into_iter().enumerate() {
            let heroes = Box::new(piece);
            let message = if k == 0 {
                ClientMessage::SetupSelect { entry, heroes }
            } else {
                ClientMessage::SetupHeroes { heroes }
            };
            let asked = Asked::new(Request::Select(entry), message);
            self.queue(|outbox| outbox.push(asked));
        }
    }

    /// The host of a load selects its list's entry `entry`, the server's save `save` with its key: the
    /// server's own summary comes in the entry's place ([`Event::Entry`]), and the setup takes the
    /// save's difficulty, duration, records and colours.
    pub fn select_save(&mut self, entry: u32, save: &str, key: &str) {
        self.heroes = SetupHeroes::default();
        let message = ClientMessage::SetupSelectSave {
            entry,
            save: save.to_owned(),
            key: key.to_owned(),
        };
        self.ask(Request::Select(Some(entry)), message);
    }

    /// The host gives every slot its colour, one a human may play each, or none (an empty slot
    /// none), all or nothing: a colour passed on or two exchanged in one step. A slot whose colour
    /// changes has its town and hero back to Random.
    pub fn give_colours(&mut self, colours: [Option<u8>; SLOTS]) {
        let message = ClientMessage::SetupColours { colours };
        self.ask(Request::Colours(colours), message);
    }

    /// How the host's screen shows its list (the sort, the size filtered, the top row), for the
    /// guests' to follow ([`SetupView::look`]).
    pub fn show_list(&mut self, look: SetupLook) {
        self.ask(Request::Look(look), ClientMessage::SetupLook { look });
    }

    /// Changes colour `colour`'s record: its own town, hero or bonus by the slot that holds it, a
    /// free colour's town and bonus and any handicap by the host.
    pub fn set(&mut self, colour: u8, choice: SetupChoice) {
        let message = ClientMessage::SetupSet { colour, choice };
        self.ask(Request::Set { colour, choice }, message);
    }

    /// The host's difficulty (0 to 4) and turn duration (a record of `turndur.txt`).
    pub fn set_options(&mut self, difficulty: u8, duration: u8) {
        let message = ClientMessage::SetupOptions {
            difficulty,
            duration,
        };
        let request = Request::Options {
            difficulty,
            duration,
        };
        self.ask(request, message);
    }

    /// The host's open panel (0 none, 1 to 3), so that the guests' opens with it.
    pub fn show_panel(&mut self, panel: u8) {
        self.ask(Request::Panel(panel), ClientMessage::SetupPanel { panel });
    }

    /// A chat line to every other slot, which hears it ([`Event::Said`]); this client does not. Sent
    /// as soon as the server takes it, the lines typed before it first ([`crate::lines`]); one still
    /// waiting at Begin is the seat's to say.
    ///
    /// # Errors
    /// `text` is no line (`h3_protocol::wire::is_line`).
    pub fn say(&mut self, text: &str) -> Result<(), String> {
        if !is_line(text) {
            return Err(format!("not a chat line: {text:?}"));
        }
        let text = text.to_owned();
        self.queue(|outbox| outbox.say(text));
        Ok(())
    }

    /// The chat's `ping`: [`Event::Pinged`] with the round trip to the server.
    pub fn ping(&mut self) {
        if self.greeting.is_none() {
            let nonce = self.pinged();
            self.ping = Some((nonce, Sent::now()));
        }
    }

    /// The host begins the game with its selected map's `file`: the size now, the file in pieces
    /// once the server is ready ([`Link::uploaded`]). [`Event::Beginning`] for every slot, then
    /// [`Event::Seated`]; or [`Event::Refused`], the setup going on. Nothing outside a setup, or
    /// while it begins already.
    pub fn begin(&mut self, file: Vec<u8>) {
        if self.upload.is_some() || self.stage != Stage::Setup {
            return;
        }
        let size = u32::try_from(file.len()).unwrap_or(u32::MAX);
        let seq = self.next();
        self.ask(Request::Begin, ClientMessage::SetupBegin { seq, size });
        self.upload = Some(Upload {
            file,
            piece: None,
            next: 0,
            before: 0,
        });
    }

    /// The host of a load loads the selected save ([`Link::begin`]'s answers; there is no file to
    /// send: the save is the server's). Nothing outside a setup, or while it begins already.
    pub fn load(&mut self) {
        let begins = self.outbox.any(|request| request == Request::Begin);
        if !begins && self.stage == Stage::Setup {
            self.ask(Request::Begin, ClientMessage::SetupLoad {});
        }
    }

    /// Leaves the setup: what waits is dropped, the server closes the connection, the link dials
    /// again for the lobby ([`Event::Left`]). Nothing outside a setup.
    pub fn leave(&mut self) {
        if self.stage == Stage::Setup && !self.leaving {
            self.leaving = true;
            self.outbox.clear();
            self.upload = None;
            self.post(ClientMessage::Leave {});
        }
    }

    /// The keep-alive's interval and the server's longest silence set (a test's).
    #[cfg(test)]
    pub(crate) const fn patient(&mut self, quiet: Duration, silence: Duration) {
        self.patience = (quiet, silence);
    }

    /// The link's next number.
    const fn next(&mut self) -> u32 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }

    /// `message` asked as `request`: sent now, or in its turn.
    fn ask(&mut self, request: Request, message: ClientMessage) {
        self.queue(|outbox| outbox.push(Asked::new(request, message)));
    }

    /// What `push` puts in the outbox sent as far as the pace allows; nothing once over or leaving.
    fn queue(&mut self, push: impl FnOnce(&mut Outbox)) {
        if !matches!(self.stage, Stage::Seated | Stage::Over) && !self.leaving {
            push(&mut self.outbox);
            self.go();
        }
    }

    /// The requests that may go now sent.
    fn go(&mut self) {
        if self.greeting.is_some() || self.leaving {
            return;
        }
        let begins = self.view.as_ref().is_some_and(|view| view.beginning);
        while let Some(message) = self.outbox.go(begins) {
            self.post(message);
        }
    }

    /// `message` queued on the connection.
    fn post(&mut self, message: ClientMessage) {
        if let Some(connection) = &self.connection {
            connection.send(message);
            self.queued += 1;
            self.quiet = Sent::now();
        }
    }

    /// A ping queued: its nonce.
    fn pinged(&mut self) -> u32 {
        self.nonce = self.nonce.wrapping_add(1);
        let nonce = self.nonce;
        self.post(ClientMessage::Ping { nonce });
        nonce
    }

    /// Dials again, what waits asked on the new connection.
    fn redialed(&mut self) -> Result<(), String> {
        let (greeting, connection) = Greeting::dial(&self.redial)?;
        self.greeting = Some(greeting);
        self.connection = Some(connection);
        self.stage = Stage::Dialing;
        self.queued = 1;
        self.view = None;
        self.list.clear();
        self.listed = false;
        self.heroes = SetupHeroes::default();
        self.upload = None;
        self.leaving = false;
        self.seat = None;
        self.ping = None;
        self.heard = Sent::now();
        self.quiet = Sent::now();
        Ok(())
    }

    /// The link is over.
    fn over(&mut self, event: Event) {
        self.connection = None;
        self.greeting = None;
        self.stage = Stage::Over;
        self.upload = None;
        self.outbox.clear();
        self.events.push(event);
    }

    /// What is due without a message from the server: the requests, the file's pieces, a
    /// keep-alive; a silent server's connection lost.
    fn due(&mut self) {
        if self.connection.is_none() {
            return;
        }
        let (quiet, silence) = self.patience;
        if self.heard.elapsed() > silence {
            let why = format!("nothing from the server in {silence:?}");
            return self.over(Event::Lost(why));
        }
        if self.greeting.is_some() || self.leaving {
            return;
        }
        self.go();
        self.feed();
        // The server closes a connection it heard no message of for its idle timeout.
        if self.quiet.elapsed() >= quiet {
            self.pinged();
        }
    }

    /// The file's next pieces, a few ahead of the socket.
    fn feed(&mut self) {
        loop {
            let gone = self.connection.as_ref().map_or(0, Connection::sent);
            let queued = self.queued;
            let Some(upload) = &mut self.upload else {
                return;
            };
            let Some(piece) = upload.piece else {
                return;
            };
            let Some(bytes) = upload.file.chunks(piece).nth(upload.next) else {
                return;
            };
            if queued.saturating_sub(gone) >= AHEAD {
                return;
            }
            let index = u32::try_from(upload.next).unwrap_or(u32::MAX);
            let data = upload::encode(bytes);
            upload.next += 1;
            self.post(ClientMessage::MapPiece { index, data });
        }
    }

    /// What came of the connection.
    fn take(&mut self, incoming: Incoming) {
        self.heard = Sent::now();
        match incoming {
            Incoming::Heard => {}
            Incoming::Closed(why) => self.over(Event::Lost(why)),
            Incoming::Message(message) => match &mut self.greeting {
                Some(greeting) => {
                    let mut lines = Vec::new();
                    match greeting.hear(*message, &mut lines) {
                        Err(why) => self.over(Event::Lost(why)),
                        Ok(false) => {}
                        Ok(true) => self.welcomed(lines),
                    }
                }
                None => self.hear(*message),
            },
        }
    }

    /// The welcome held: the lobby's list is asked, what waited goes.
    fn welcomed(&mut self, lines: Vec<String>) {
        self.greeting = None;
        self.stage = Stage::Lobby;
        if self.told {
            self.events.push(Event::Welcomed(lines));
        }
        self.told = true;
        self.outbox.again();
        self.list_games();
    }

    /// The server's `message` after its welcome.
    fn hear(&mut self, message: ServerMessage) {
        match message {
            ServerMessage::Games {
                host_rules,
                map_games,
                setups,
                ..
            } => {
                self.outbox.answered(|r| r == Request::List);
                self.lobby = Some(Lobby {
                    setups,
                    rules: host_rules,
                    games: map_games,
                });
                self.events.push(Event::Listed);
            }
            ServerMessage::SetupOpened { .. } => {
                self.outbox.answered(|r| r == Request::Open);
            }
            ServerMessage::SetupState { cause, state } => self.state(cause, *state),
            ServerMessage::SetupList {
                from,
                entries,
                last,
            } => {
                let from = usize::try_from(from).unwrap_or(usize::MAX);
                self.list.truncate(from);
                self.list.extend(entries);
                self.listed = last;
                self.events.push(Event::List(from));
            }
            ServerMessage::SetupEntry { entry, summary } => {
                let entry = usize::try_from(entry).unwrap_or(usize::MAX);
                if let Some(listed) = self.list.get_mut(entry) {
                    *listed = *summary;
                    self.events.push(Event::Entry(entry));
                }
            }
            ServerMessage::SetupHeroes { first, heroes } => {
                if first {
                    self.heroes = *heroes;
                } else {
                    convert::add_heroes(&mut self.heroes, &heroes);
                }
                self.events.push(Event::Heroes);
            }
            ServerMessage::Said { from, text, .. } => {
                let name = named(self.view.as_ref(), from).unwrap_or_default();
                let slot = from;
                self.events.push(Event::Said { slot, name, text });
            }
            ServerMessage::Pong { nonce } => {
                if let Some((_, at)) = self.ping.take_if(|(sent, _)| *sent == nonce) {
                    let ms = u32::try_from(at.elapsed().as_millis()).unwrap_or(u32::MAX);
                    self.events.push(Event::Pinged(ms));
                }
            }
            ServerMessage::UploadReady { piece, .. } => {
                let before = self.queued;
                if let Some(upload) = &mut self.upload {
                    upload.piece = Some(usize::try_from(piece.max(1)).unwrap_or(usize::MAX));
                    upload.before = before;
                }
            }
            ServerMessage::Refused { reason } => self.refused(reason),
            ServerMessage::GameJoined {
                game,
                player,
                token,
                manifest,
                last,
                names,
                saves,
                ..
            } => {
                let joined = Joined {
                    game,
                    player,
                    token,
                    manifest,
                    last,
                    clock: self.clock(),
                    names,
                    saves,
                };
                self.seated(joined);
            }
            ServerMessage::Goodbye { reason } => self.goodbye(reason),
            // A lobby's answer the link did not ask.
            _ => {}
        }
    }

    /// The setup's `state` came for `cause`.
    fn state(&mut self, cause: SetupCause, state: SetupView) {
        let before = self.view.take();
        let game = state.game;
        let name = match cause {
            SetupCause::Joined { slot } => named(Some(&state), slot),
            SetupCause::Left { slot } | SetupCause::HostLeft { slot } => {
                named(before.as_ref(), slot)
            }
            SetupCause::Opened {} | SetupCause::Changed {} | SetupCause::Beginning {} => None,
        };
        let event = match cause {
            SetupCause::Opened {} => Event::Opened(game),
            SetupCause::Joined { .. } if before.is_none() => {
                self.outbox.answered(|r| matches!(r, Request::Join(_)));
                Event::Joined(game)
            }
            SetupCause::Beginning {} => Event::Beginning,
            SetupCause::Changed {} => {
                self.outbox.told(before.as_ref(), &state);
                Event::State { cause, name }
            }
            SetupCause::Joined { .. } | SetupCause::Left { .. } => Event::State { cause, name },
            SetupCause::HostLeft { .. } => {
                self.list.clear();
                self.listed = false;
                self.heroes = SetupHeroes::default();
                Event::State { cause, name }
            }
        };
        // The host's own are what it selects, answered or not.
        if state.selection.is_none() && state.host != state.you {
            self.heroes = SetupHeroes::default();
        }
        // Begin ended without a game, or the host left it: the file is no more on its way. A state
        // before Begin's own leaves it.
        if before.is_some_and(|before| before.beginning) && !state.beginning {
            self.upload = None;
            self.outbox.answered(|r| r == Request::Begin);
        }
        self.stage = Stage::Setup;
        self.view = Some(state);
        self.events.push(event);
    }

    /// A request refused for `reason`.
    fn refused(&mut self, reason: Refusal) {
        // A piece under way when the server ended the upload: that end was told already.
        if reason == Refusal::NoUpload {
            return;
        }
        let refused = self.outbox.refused(reason);
        let (request, told) = match refused {
            None => (None, true),
            Some((request, told, took)) => {
                if let Some(took) = took {
                    self.list.truncate(took);
                    self.listed = false;
                }
                if request == Request::Begin {
                    self.upload = None;
                }
                (Some(request), told)
            }
        };
        if told {
            self.events.push(Event::Refused { request, reason });
        }
    }

    /// The game's clock: the setup's duration for the turn, the rest its rules'.
    fn clock(&self) -> Option<OfferClock> {
        let view = self.view.as_ref()?;
        let rules = self.lobby.as_ref()?.rules.iter();
        let clock = rules.clone().find(|r| r.id == view.rules)?.clock;
        let minutes = TURN_MINUTES.get(usize::from(view.duration)).copied();
        let minutes = minutes.filter(|&m| m != 0);
        Some(OfferClock {
            turn_ms: minutes.map(|m| u32::from(m) * 60_000),
            ..clock
        })
    }

    /// The game began: the connection is the seat's.
    fn seated(&mut self, joined: Joined) {
        let Some(connection) = self.connection.take() else {
            return;
        };
        let event = Event::Seated {
            game: joined.game,
            player: joined.player,
            colour: self.colour(),
        };
        // A loaded game's record holds the round before its save already (E24 L8b, for Replay
        // Opponent Turn); a new game's begins with what comes.
        let loads = self.view.as_ref().is_some_and(|view| view.load);
        let missed = loads.then(|| remote::missed(&connection, &joined));
        let missed = missed.unwrap_or_default();
        let mut seat = Remote::begun(connection, joined, missed, self.redial.clone());
        seat.says(self.outbox.take_lines());
        self.seat = Some(Box::new(seat));
        self.stage = Stage::Seated;
        self.upload = None;
        self.outbox.clear();
        self.events.push(event);
    }

    /// The server's goodbye for `reason`: the lobby's time over, or the setup left, the link dials
    /// again.
    fn goodbye(&mut self, reason: GoodbyeReason) {
        let left = self.leaving && reason == GoodbyeReason::Left;
        let idle = self.stage == Stage::Lobby && reason == GoodbyeReason::IdleTimeout;
        if !left && !idle {
            return self.over(Event::Goodbye(reason));
        }
        self.told = false;
        if let Err(why) = self.redialed() {
            return self.over(Event::Lost(why));
        }
        if left {
            self.events.push(Event::Left);
        }
    }
}

/// The name of `view`'s slot `slot`.
fn named(view: Option<&SetupView>, slot: u8) -> Option<String> {
    let slot = view?.slots.get(usize::from(slot))?.as_ref()?;
    Some(slot.name.clone())
}
