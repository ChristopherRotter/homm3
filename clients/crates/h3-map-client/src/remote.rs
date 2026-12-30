//! A seat of a server's whole game (E24 M8 T4a, `docs/epics/E24-design-m8.md` §8.16,
//! *provisional*): the game's host is a connection to the server ([`Remote`], a [`Host`]), its
//! seats' side the one the hot seat plays on ([`Online`], `hot_seat::Seats` over it) with one
//! seat of its own, a human's; the other players' seats are the server's.
//!
//! - **The dial** ([`Remote::join`]): the connection (`h3_battle_client::net`), the hello and the
//!   welcome's checks by the battle client's (`h3_view::remote::Client`: the protocol, the address
//!   dialed, the signature, the key pinned per address in the pins file as `h3-view connect`'s),
//!   then the lobby's ask ([`Ask`]): a game created of a host's map file (`UploadMap` under the
//!   server's rules for hosts' maps, its pieces after `UploadReady`; ADR-0018 point 11 as amended
//!   at E24 M8 T2), of a server's offer (`CreateMapGame`), the colours its creator names the
//!   server's computer's with either (E24 M8 T4b), or a game joined (`GameJoin` by its id and the
//!   player, a token re-taking a seat taken before). Its `GameJoined` gives the seat's
//!   token, the game's manifest and the seat's last number. Since E24 M8 T5c1 (design-m8 §8.31)
//!   the lobby's list (`ListGames`) is read first, for the game's clock ([`Remote::clock`]): the
//!   rules' for an upload, the offer's for a new game of it, the game's own for a join.
//! - **The content check** ([`content`]): the manifest's packs, profile and options compiled here,
//!   its four ruleset hashes compared, as `h3-view connect`'s (`h3_view::remote::Content`).
//! - **The seat's calls** ([`Host`]): a command numbered by the seat (its commands' and queries'
//!   one sequence, after `GameJoined`'s last), sent, and answered once its acceptance's events came
//!   (or its rejection); a query sent and its answer waited for, the frames that came meanwhile
//!   kept for the next call; the host's own steps and clock ([`Host::settle`], [`Host::elapse`]):
//!   what came since. Every numbered frame is told the seat ([`Told::Frame`]) in the order it came;
//!   a query's answer is not (it takes its last number, as `Record` does), nor what is not the
//!   seat's (a pong).
//!
//! - **A query without waiting** (E24 M8 T5a, the user: the window's queries asynchronous;
//!   [`Host::send`]): sent with the seat's next number (not taken), kept outstanding in the order
//!   sent; the server answers in order, so a `GameAnswer` read while any is outstanding is the
//!   first one's ([`Host::answers`]), and a query waited for after them takes the first answer
//!   past theirs. A re-join sends the outstanding ones again.
//! - **A battle** (E24 M8 T4b): the battle client's seat numbers its own commands from 1 in each
//!   battle, which a server would take as resends: each goes in the seat's one sequence, and the
//!   answers keep the server's number (the seat's record is the server's) while the battle seat is
//!   handed its own ([`Host::seat_number`]). Since E24 M8 T6a (design-m8 §8.35) its targets are
//!   asked without waiting (`Seats::serve`), and [`Host::wait`] ends at an answer too.
//!
//! - **The chat** (E24 M8 T5b2c4a, design-m8 §8.29, protocol v140): a line said ([`Remote::say`],
//!   to everyone or whispered to one player), the other players' lines kept as they come
//!   ([`Remote::heard`]); unnumbered, so neither told the seat nor in its record. Said no faster
//!   than the server takes them ([`crate::lines`]), whatever screen they were typed on.
//!
//! - **Auto Combat** (E24 M8 T6c, design-m8 §8.39, protocol v148; `MCL-STUB-31` lifted): the
//!   battle seat's request (`GameAuto { seq, cast }`, its `may_ask` the server's own) and its
//!   question's answer (`GameAutoAnswer { seq, ok }`) numbered in the seat's one sequence as a
//!   battle seat's command; answered as a command is (`GameAccepted` and its events), or by the
//!   question (`GameAsked` with its number, which takes none), or refused (`QuestionOpen`,
//!   `NoQuestion`, `NotHost`, a command's). A hidden battle's own question (`GameAsked` with no
//!   number, told again after a join) is a frame the seats keep (`Seats::hidden_question`), its
//!   answer the seat's next number.
//!
//! - **The connection lost** (E24 M8 T8a, design-m8 §8.50, `remote/link.rs`): dialed again on a
//!   thread of its own until the seat is re-taken, its calls meanwhile no error; what the server
//!   ends for good, [`Gone`].
//! - **The pace** (E24 M8 T8a, the review's R1-1): what the seat sends goes at the client's pace
//!   (`h3_view::remote::Pace`: at most ten messages in any second, half the server's default
//!   limit), in its order, released at each of its calls. A battle turn's targets are one query
//!   (T10, MCL-Q171 (b)).
//!
//! *Provisional* (T4a, T4b, agent decisions): the names; one wait ([`SILENCE`]) for every answer;
//! the other players' seats with a colour of their index until a view tells it; the client's picks
//! from the game's number and the seat (design §8.2). T6c's: a refusal of Auto Combat's but
//! `NoBattle` told the seat as its turn's (`AutoPlayed::Refused`), `NoBattle` nothing.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Duration;

use h3_battle_client::connect::{hex, pin, printable, read_pins};
use h3_battle_client::net::{self, Connection, Incoming};
use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_protocol::upload;
use h3_protocol::wire::game::{
    Answer, ArtifactPlace, BegunScreen, GameAnswer, GameCommand, GameEvent, GameManifest,
    GameQuery, GameReject, HostRules, MapGameInfo, MapOffer, OfferClock, TradeHeld,
};
use h3_protocol::wire::{ClientMessage, OptionValue, Refusal, ServerMessage, is_line};
use h3_view::remote::{Client, Content, Note, Pace};

use crate::host::{Auto, AutoPlayed, Host, Told};
use crate::hot_seat::{Seat, Seats, number, question_of};
use crate::lines::Lines;

mod held;
mod leave;
mod link;
mod presence;
mod saves;
#[cfg(test)]
pub(crate) mod tests;

pub use link::{Anew, Gone, News};
use link::{Failed, IN_PLACE, Link, Unanswered};
pub use presence::Presence;

/// The program's name in the hello.
pub const PROGRAM: &str = concat!("h3-map-view ", env!("CARGO_PKG_VERSION"));

/// How long a call waits for the server's next frame, a ping's too, before the connection counts
/// as lost (the battle client's: twice the server's ping interval).
pub const SILENCE: Duration = net::SILENT;

/// How long a seat may send nothing before it sends a keep-alive (E24 M8 T5c's check, design-m8
/// §8.33, *provisional*): well inside the server's idle timeout (300 s by default), a message a
/// minute at most.
pub const KEEP_ALIVE: Duration = Duration::from_secs(60);

/// The most frames kept to know the seat's record again by at a re-join (*provisional*: two games'
/// records with as many alike in the same places are alike).
const KEPT: usize = 4;

/// How long a wait stands while messages wait for the seat's pace, before it looks again.
const TICK: Duration = Duration::from_millis(20);

/// What the client's own picks are mixed with (`hot_seat`'s for the hot seat's).
const PICKS: u64 = 0x6D61_702D_7069_636B;

/// A server's whole game, a seat of it played here.
pub type Online = Seats<Remote>;

/// What a client asks the lobby once welcomed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// A new game of a map file of the host's (its bytes), under the server's rules for hosts'
    /// maps `rules` (`Games`' `host_rules`).
    Upload {
        /// The map file's bytes.
        map: Vec<u8>,
        /// The rules' id.
        rules: String,
    },
    /// A new game of the server's map offer, by its id.
    Offer(String),
    /// A game on the server, by its id.
    Join(u32),
}

/// A dial: where, what is asked, the seat and how the client calls itself.
#[derive(Debug, Clone, Copy)]
pub struct Dial<'a> {
    /// The address (`ws://…` or `wss://…`).
    pub address: &'a str,
    /// What is asked of the lobby.
    pub ask: &'a Ask,
    /// The player whose seat is taken: its index among the map's players.
    pub player: u8,
    /// The players a new game's creator names the server's computer's (E24 M8 T4b, protocol
    /// v132): by index; a join names none.
    pub computers: &'a [u8],
    /// The seat's token, re-taking a seat taken before.
    pub token: Option<&'a str>,
    /// The display name in the hello.
    pub name: &'a str,
    /// The pins file (the servers' keys by address).
    pub pins: &'a Path,
}

/// Another player's chat line (E24 M8 T5b2c4a, the server's `Said`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    /// The player who said it.
    pub from: PlayerId,
    /// Whether it was whispered to this seat alone.
    pub whisper: bool,
    /// The line.
    pub text: String,
}

/// The game's host as a seat of a server's game sees it: its connection (E24 M8 T4a).
#[derive(Debug)]
pub struct Remote {
    /// The connection, or its loss and the dial that mends it (E24 M8 T8a).
    link: RefCell<Link>,
    game: u32,
    player: PlayerId,
    token: Option<String>,
    manifest: GameManifest,
    /// The players' names by index, an unknown or a computer's empty, and whether the server keeps
    /// saves of the game (`GameJoined`; E24 M8, v168).
    names: Vec<String>,
    keeps_saves: bool,
    /// How the game is timed as the lobby listed it at the last dial (E24 M8 T5c1); none: not
    /// listed.
    clock: Cell<Option<OfferClock>>,
    /// The seat's last number taken: its commands' (E24 M8 T4c: a query takes none, nor a fetch
    /// of the record, so that its accepted commands are numbered as `h3-server record` numbers a
    /// replay's, from 1 without a gap).
    seq: Cell<u32>,
    /// The last frames told the seat, at most [`KEPT`], oldest first (E24 M8 T4c the last one's
    /// number; whole since T8a): a re-join's record adds what came after them, and is another one
    /// where it holds others in their places.
    told: RefCell<VecDeque<ServerMessage>>,
    /// What came and was not told yet (a query's wait reads past frames).
    pending: RefCell<VecDeque<ServerMessage>>,
    /// The battle seats' commands sent (E24 M8 T4b): each one's number on the wire and the
    /// battle client's seat's own (it numbers each battle from 1), in the order sent.
    battle: RefCell<Vec<(u32, u32)>>,
    /// The queries sent without waiting (E24 M8 T5a, [`Host::send`]) whose answers did not come
    /// yet, each with the number it went with, in the order sent: the server answers in order, so
    /// each `GameAnswer` read is the first one's while any is outstanding.
    sent: RefCell<VecDeque<(u32, GameQuery)>>,
    /// Their answers come and not taken yet ([`Host::answers`]).
    answered: RefCell<Vec<(GameQuery, Option<GameAnswer>)>>,
    /// The other players' chat lines come and not taken yet ([`Remote::heard`]), oldest first.
    heard: RefCell<Vec<Heard>>,
    /// What the server told of the others' seats and not taken yet ([`Remote::presence`]; E24 M8
    /// T8b), and the player it told last hosts the game.
    presence: RefCell<Vec<Presence>>,
    /// The seat's saves asked and told ([`Remote::save`]; E24 M8, design-m8 §8.63).
    saves: RefCell<saves::Saves>,
    hosted_by: Cell<Option<PlayerId>>,
    /// What the seat said it holds on its cursor in its trade since its last command, and what it was
    /// told the other player holds (E24 M6 T9: [`Remote::hold`], [`Remote::other_holds`]).
    holds: Cell<Option<ArtifactPlace>>,
    other_holds: RefCell<Option<Box<TradeHeld>>>,
    /// The chat's ping sent last and not answered yet (E24 M8 T5b2c4b, MCL-Q106 (b)): its nonce
    /// and when it went; the round trips come and not taken yet ([`Remote::pinged`]), ms.
    ping: Cell<Option<(u32, Sent)>>,
    pings: Cell<u32>,
    pinged: RefCell<Vec<u32>>,
    /// When the seat last sent a message (E24 M8 T5c's check, design-m8 §8.33), and how long
    /// it may stay quiet before it sends a keep-alive ([`KEEP_ALIVE`]; a test's shorter).
    quiet: Cell<Sent>,
    keep_alive: Cell<Duration>,
    /// Where and how the seat was dialed (E24 M8 T5c2): a planned drop's re-join dials so again.
    redial: Redial,
    /// The day its view reaches when the connection is dropped and the seat re-taken (E24 M8
    /// T4c, the window's since T5c2: [`Online::dropped`]); none: never.
    drop: Option<u32>,
    /// The day of the same inside a battle of the seat's (E24 M8 T8a, `connect --drop-battle`:
    /// [`Host::drop_in_battle`]); none: never.
    drop_battle: Option<u32>,
    /// The day its view reaches when the machine's Quick Combat is turned on (E24 M8 T6c,
    /// `connect --quick-combat`: [`Online::quick_combat_due`]); none: never.
    quick: Option<u32>,
    /// The day its view reaches when the connection is lost on purpose (E24 M8 T8a, `connect
    /// --lose`: the ordinary loss and re-join); none: never.
    lose: Option<u32>,
    /// What the seat sends, at the client's pace (E24 M8 T8a), and the start of its clock.
    pace: RefCell<Pace<ClientMessage>>,
    born: Sent,
    /// When anything last came, a ping too (E24 M8 T8a), and how long nothing may come before the
    /// connection counts as lost ([`SILENCE`]; a test's shorter).
    heard_at: Cell<Sent>,
    silence: Cell<Duration>,
    /// Why the seat is dialed no more and its text, once it is not (E24 M8 T8a).
    gone: OnceCell<(Gone, String)>,
    /// The game over, as the seat was told: a connection closed then is no loss.
    over: Cell<bool>,
    /// What happened to the connection and was not taken yet ([`Remote::news`]).
    news: RefCell<Vec<News>>,
    /// The server's last number of the seat at the last re-join.
    accepted: Cell<u32>,
    /// The command left at a loss, and whether the server had taken one left before
    /// ([`Remote::anew`]).
    unanswered: RefCell<Option<Unanswered>>,
    anew: Cell<Option<Anew>>,
    /// The next frame told begins the seat's messages again from number 1 ([`Told::Afresh`]).
    afresh: Cell<bool>,
    /// The record began anew at the last re-join.
    renewed: Cell<bool>,
    /// The chat lines the server has not taken yet: over its pace, or typed while the seat was away.
    lines: RefCell<Lines>,
    /// The day of the turn the seat's screen began last (E24 M8 T10, [`Remote::begun`]).
    begun: Cell<Option<u32>>,
    /// What else it has begun last (E24 M8, [`Host::begin`]).
    screen: Cell<Option<BegunScreen>>,
    /// How long a call under way at a loss waits, and how long an unattended session dials at all.
    in_place: Cell<Duration>,
    give_up: Cell<Option<Duration>>,
}

/// Where and how a seat was dialed (E24 M8 T5c2, *provisional*): the address, the hello's name
/// and the pins file, owned for a later re-join.
#[derive(Debug, Clone)]
pub(crate) struct Redial {
    pub(crate) address: String,
    pub(crate) name: String,
    pub(crate) pins: PathBuf,
}

impl Redial {
    /// Dialed at `address`, the hello's name `name`, the servers' keys in `pins`.
    pub(crate) fn of(address: &str, name: &str, pins: &Path) -> Self {
        Self {
            address: address.to_owned(),
            name: name.to_owned(),
            pins: pins.to_owned(),
        }
    }
}

/// The adapter's clock at a ping's send (MCL-Q106 (b): the round trip is the adapter's, never the
/// game's).
#[expect(
    clippy::disallowed_types,
    reason = "an adapter's measurement: a ping's round trip (clippy.toml forbids a clock in logic)"
)]
pub(crate) type Sent = std::time::Instant;

impl Remote {
    /// Dials `dial`'s address, checks the welcome (pinning the server's key at a first contact),
    /// asks the lobby and fetches the seat's record (E24 M8 T4c: what it holds is told the seat
    /// first, so a seat re-taken by a client that kept nothing has what it missed): the seat as
    /// `GameJoined` gave it. What happened goes to `lines`, a line each.
    ///
    /// # Errors
    /// The dial, the welcome's checks or the pins file failed; the lobby refused; the server said
    /// goodbye or went silent for [`SILENCE`]; a `GameJoined` of another seat; the record does not
    /// read.
    pub fn join(dial: &Dial<'_>, lines: &mut Vec<String>) -> Result<Self, String> {
        let (connection, mut joined) = open(dial, lines).map_err(Failed::text)?;
        let last = joined.last.unwrap_or(0);
        let fetched = fetch(&connection, last.saturating_add(1), &[]).map_err(Failed::text)?;
        joined.token = joined.token.or_else(|| dial.token.map(str::to_owned));
        let redial = Redial::of(dial.address, dial.name, dial.pins);
        Ok(Self::begun(connection, joined, fetched.missed, redial))
    }

    /// The seat `joined` over `connection`, which has told it what follows its `GameJoined`; what it
    /// `missed` before is told first. A new game begun from its setup (E24 M8 T7b3, [`crate::setup`])
    /// starts with its `GameJoined`: nothing was missed; one loaded there, what [`missed`] fetches.
    pub(crate) fn begun(
        connection: Connection,
        joined: Joined,
        missed: Vec<ServerMessage>,
        redial: Redial,
    ) -> Self {
        Self {
            link: RefCell::new(Link::Up(connection)),
            game: joined.game,
            player: PlayerId::new(joined.player),
            token: joined.token,
            manifest: joined.manifest,
            names: joined.names,
            keeps_saves: joined.saves,
            clock: Cell::new(joined.clock),
            seq: Cell::new(joined.last.unwrap_or(0)),
            told: RefCell::new(VecDeque::new()),
            pending: RefCell::new(missed.into()),
            battle: RefCell::new(Vec::new()),
            sent: RefCell::new(VecDeque::new()),
            answered: RefCell::new(Vec::new()),
            heard: RefCell::new(Vec::new()),
            presence: RefCell::new(Vec::new()),
            saves: RefCell::new(saves::Saves::default()),
            hosted_by: Cell::new(None),
            holds: Cell::new(None),
            other_holds: RefCell::new(None),
            ping: Cell::new(None),
            pings: Cell::new(0),
            pinged: RefCell::new(Vec::new()),
            quiet: Cell::new(Sent::now()),
            keep_alive: Cell::new(KEEP_ALIVE),
            redial,
            drop: None,
            drop_battle: None,
            quick: None,
            lose: None,
            pace: RefCell::new(Pace::default()),
            born: Sent::now(),
            heard_at: Cell::new(Sent::now()),
            silence: Cell::new(SILENCE),
            gone: OnceCell::new(),
            over: Cell::new(false),
            news: RefCell::new(Vec::new()),
            accepted: Cell::new(joined.last.unwrap_or(0)),
            unanswered: RefCell::new(None),
            anew: Cell::new(None),
            afresh: Cell::new(false),
            renewed: Cell::new(false),
            lines: RefCell::new(Lines::new()),
            begun: Cell::new(None),
            screen: Cell::new(None),
            in_place: Cell::new(IN_PLACE),
            give_up: Cell::new(None),
        }
    }

    /// The connection planned to drop once the seat's view shows `day` (E24 M8 T4c; in a window
    /// since E24 M8 T5c2, `connect --drop`), the seat then re-taken at once by its token over a
    /// new connection dialed as this one was ([`Online::dropped`]); none: never.
    pub const fn plan_drop(&mut self, day: Option<u32>) {
        self.drop = day;
    }

    /// The connection planned to drop inside the first battle of the seat's on or after `day`, once
    /// a command of its own was answered there (E24 M8 T8a, `connect --drop-battle`:
    /// [`Seats::battle_dropped`]), the seat re-taken as [`Remote::plan_drop`]'s; none: never.
    pub const fn plan_battle_drop(&mut self, day: Option<u32>) {
        self.drop_battle = day;
    }

    /// The machine's Quick Combat planned to be turned on once the seat's view shows `day` (E24 M8
    /// T6c, design-m8 §8.39, `connect --quick-combat`, *provisional*: a seat's window lends no
    /// system options, so a runner turns the setting on so; [`Online::quick_combat_due`]); none:
    /// never.
    pub const fn plan_quick_combat(&mut self, day: Option<u32>) {
        self.quick = day;
    }

    /// The connection planned to be lost once the seat's view shows `day` (E24 M8 T8a, `connect
    /// --lose`): closed here with nothing said, the next dial due [`LOST_FOR`] later, so that the
    /// ordinary loss and re-join run; none: never.
    pub const fn plan_loss(&mut self, day: Option<u32>) {
        self.lose = day;
    }

    /// The connection dropped and the seat re-taken by its token over a new one (E24 M8 T4c; a
    /// planned drop, of which the player is told nothing: [`Remote::news`]):
    /// `dial`'s address, pins and name, the game and player its own. The numbers go on from the
    /// later of its own and `GameJoined`'s last; what it missed comes from the seat's record
    /// (`FetchRecord`), the frames after the last told, then those that came meanwhile; the fresh
    /// `GameSnapshot` a re-taken seat gets is among them, which the seat's view folds anew.
    ///
    /// # Errors
    /// As [`Remote::join`]'s; a seat without a token (an account's: E28).
    pub fn rejoin(&mut self, dial: &Dial<'_>, lines: &mut Vec<String>) -> Result<(), String> {
        self.redial = Redial::of(dial.address, dial.name, dial.pins);
        // What it received already and no record holds is kept (the chat's lines, the answers), then
        // the connection dropped, so that the server holds the seat with none until the join.
        while let Some(incoming) = self.polled() {
            match incoming {
                Incoming::Message(message) => {
                    let message = self.came(*message).filter(presence::once);
                    self.pending.borrow_mut().extend(message);
                }
                Incoming::Heard => {}
                Incoming::Closed(_) => break,
            }
        }
        self.unlink("the connection dropped", Duration::ZERO);
        if !self.mend(SILENCE)? {
            return Err(self.lost());
        }
        let back = self.news.borrow_mut().pop();
        if let Some(News::Back(back)) = back {
            lines.extend(back);
        }
        Ok(())
    }

    /// The planned drop on `day`: [`Remote::rejoin`] over a connection dialed as this one was.
    ///
    /// # Errors
    /// [`Remote::rejoin`]'s.
    fn drop_now(&mut self, day: u32, lines: &mut Vec<String>) -> Result<(), String> {
        lines.push(format!("day {day}: dropped the connection"));
        let Redial {
            address,
            name,
            pins,
        } = self.redial.clone();
        let ask = Ask::Join(self.game);
        let dial = Dial {
            address: &address,
            ask: &ask,
            player: self.player.raw(),
            computers: &[],
            token: None,
            name: &name,
            pins: &pins,
        };
        self.rejoin(&dial, lines)
    }

    /// The seat's record as the server keeps it (`FetchRecord`, E24 M8 T4c), the frames that came
    /// meanwhile kept for the next call.
    ///
    /// # Errors
    /// The connection was lost and did not come back; the seat is gone.
    pub fn fetch_record(&self) -> Result<String, String> {
        loop {
            if !self.mend(self.silence.get())? {
                return Err(self.lost());
            }
            let seq = self.seq.get().saturating_add(1);
            self.put(ClientMessage::FetchRecord { seq })?;
            loop {
                match self.read(self.silence.get()) {
                    Ok(ServerMessage::Record { seq: s, record, .. }) if s == seq => {
                        return Ok(record);
                    }
                    Ok(message) => self.pending.borrow_mut().push_back(message),
                    // Lost meanwhile (E24 M8 T8a): asked again.
                    Err(_) if self.unlinked() => break,
                    Err(why) => return Err(why),
                }
            }
        }
    }

    /// The chat's lines typed before the seat was this one's (the setup's, at Begin), to say first,
    /// and what the server's pace has left.
    pub(crate) fn says(&mut self, lines: Lines) {
        *self.lines.get_mut() = lines;
    }

    /// A chat line `text` said to every other player, or whispered to `to` (E24 M8 T5b2c4a): sent
    /// once the server takes it, behind those typed before it ([`crate::lines`]); while the seat is
    /// away (E24 M8 T8a), once it is back. Answered by nothing.
    ///
    /// # Errors
    /// `text` is no line (`h3_protocol::wire::is_line`), `to` this seat's own player.
    pub fn say(&self, to: Option<PlayerId>, text: &str) -> Result<(), String> {
        if !is_line(text) {
            return Err(format!("not a chat line: {text:?}"));
        }
        if to == Some(self.player) {
            return Err("a whisper to the seat's own player".to_owned());
        }
        let line = (to.map(PlayerId::raw), text.to_owned());
        self.lines.borrow_mut().say(line);
        self.flush();
        Ok(())
    }

    /// The seat's screen begins its player's turn of `day` (E24 M8 T10, design-m8 §8.56, protocol
    /// v163; MCL-Q168 (b)): told the server, which waits for it before the turn's time runs, 15 s
    /// at most. Said again at a re-join (the lost connection may have taken it), which begins
    /// nothing twice.
    ///
    /// # Errors
    /// The connection dropped.
    pub fn begin_turn(&self, day: u32) -> Result<(), String> {
        self.begun.set(Some(day));
        if self.away() {
            return Ok(());
        }
        self.put(ClientMessage::TurnBegun { day })
    }

    /// The other players' chat lines come since the last call (E24 M8 T5b2c4a), oldest first:
    /// those read by the calls before it (a line comes as the seat's frames do, read by its calls).
    pub fn heard(&self) -> Vec<Heard> {
        self.heard.take()
    }

    /// The chat's ping sent (E24 M8 T5b2c4b, MCL-Q106 (b): the line `ping`): the connection's own
    /// `Ping`, its `Pong` read by a later call ([`Remote::pinged`]); one sent before and not
    /// answered is forgotten.
    ///
    /// # Errors
    /// The connection dropped.
    pub fn ping(&self) -> Result<(), String> {
        // Away (E24 M8 T8a): no server to answer it.
        if self.away() {
            return Ok(());
        }
        let nonce = self.pings.get().wrapping_add(1);
        self.pings.set(nonce);
        self.put(ClientMessage::Ping { nonce })?;
        self.ping.set(Some((nonce, Sent::now())));
        Ok(())
    }

    /// The chat's pings answered since the last call, each its round trip in ms (rounded down).
    pub fn pinged(&self) -> Vec<u32> {
        self.pinged.take()
    }

    /// How the game is timed, as the lobby listed it (E24 M8 T5c1, design-m8 §8.31: its
    /// `MapGameInfo`'s for a join, the offer's or the rules' it was created by); none: not listed.
    #[must_use]
    pub fn clock(&self) -> Option<OfferClock> {
        self.clock.get()
    }

    /// A turn's duration, ms (E24 M8 T5c1): none unlimited, or the game's clock not listed.
    #[must_use]
    pub fn turn_ms(&self) -> Option<u32> {
        self.clock.get().and_then(|c| c.turn_ms)
    }

    /// The game's id on the server.
    #[must_use]
    pub const fn game(&self) -> u32 {
        self.game
    }

    /// The seat's player.
    #[must_use]
    pub const fn player(&self) -> PlayerId {
        self.player
    }

    /// The players' names as the game's server knows them, by index: empty for a computer's colour,
    /// and where it knows none.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Whether the game may be saved ([`Remote::save`]): its rules' word.
    #[must_use]
    pub const fn keeps_saves(&self) -> bool {
        self.keeps_saves
    }

    /// The seat's token, which re-takes it after a drop (none for an account's).
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// The seat of this connection's player over it, told nothing yet (its frames come with its
    /// first call): the players before it the server's, with their index for a colour until a view
    /// tells it; the client's picks seeded by the game's number and the seat.
    #[must_use]
    pub fn seated(self) -> Online {
        let own = self.player;
        let seats = (0..=own.raw())
            .map(|index| Seat::new(PlayerId::new(index), index, index == own.raw(), None))
            .collect();
        let picks = PICKS ^ (u64::from(self.game) << 8) ^ u64::from(own.raw());
        Seats::hosting(self, seats, picks)
    }

    /// The seat's next number.
    fn next(&self) -> u32 {
        let seq = self.seq.get().saturating_add(1);
        self.seq.set(seq);
        seq
    }

    /// The next message from the connection, waiting up to `within` (a ping waits on); an answer
    /// to a query sent without waiting is kept for [`Host::answers`] and waited past.
    fn read(&self, within: Duration) -> Result<ServerMessage, String> {
        loop {
            if let Some(message) = self.arrived(within)? {
                return Ok(message);
            }
        }
    }

    /// The next message from the connection, waiting up to `within` (a ping waits on); none when
    /// it was an answer to a query sent without waiting, kept for [`Host::answers`] (E24 M8 T6a:
    /// [`Host::wait`] ends at it, so that a battle seat's targets are handed at the next pass).
    ///
    /// # Errors
    /// Nothing came within `within`, a ping neither; the connection was lost ([`Remote::lose`]);
    /// the seat is gone.
    fn arrived(&self, within: Duration) -> Result<Option<ServerMessage>, String> {
        let from = Sent::now();
        loop {
            // What keeps a waiting seat's connection (E24 M8 T8a, the review's R1-3): pings alone
            // may come for as long as another player thinks.
            self.keep_alive()?;
            self.flush();
            let quiet = from.max(self.heard_at.get()).elapsed();
            let left = within.saturating_sub(quiet);
            let speaks = self
                .keep_alive
                .get()
                .saturating_sub(self.quiet.get().elapsed());
            let paced = self.pace.borrow().waiting() > 0 || self.lines.borrow().waits();
            let step = left.min(speaks).min(if paced { TICK } else { left });
            let incoming = match &*self.link.borrow() {
                Link::Up(connection) => connection.wait(step),
                Link::Down(_) => return Err(self.lost()),
            };
            match self.took(incoming)? {
                Some(Incoming::Message(message)) => return Ok(self.came(*message)),
                Some(_) => {}
                None if from.max(self.heard_at.get()).elapsed() >= within => {
                    return Err(format!("nothing from the server in {within:?}"));
                }
                None => {}
            }
        }
    }

    /// What the connection gave, `incoming`, looked at first (E24 M8 T8a): anything stamps when the
    /// server was last heard, and nothing for longer than its silence is a loss, as its close and
    /// the server's goodbye ([`Remote::farewell`]) are.
    ///
    /// # Errors
    /// The connection was lost so, or the seat is gone.
    fn took(&self, incoming: Option<Incoming>) -> Result<Option<Incoming>, String> {
        match incoming {
            None => {
                let silent = self.heard_at.get().elapsed();
                if silent >= self.silence.get() {
                    let why = format!("nothing from the server in {:?}", self.silence.get());
                    self.lose(&why);
                    return Err(why);
                }
                return Ok(None);
            }
            Some(Incoming::Closed(why)) => {
                self.lose(&why);
                return Err(why);
            }
            Some(Incoming::Message(message)) => {
                self.heard_at.set(Sent::now());
                if let ServerMessage::Goodbye { reason } = *message {
                    return Err(self.farewell(reason));
                }
                return Ok(Some(Incoming::Message(message)));
            }
            Some(Incoming::Heard) => self.heard_at.set(Sent::now()),
        }
        Ok(Some(Incoming::Heard))
    }

    /// What the connection has for the seat now, without waiting; none on a lost one.
    fn polled(&self) -> Option<Incoming> {
        match &*self.link.borrow() {
            Link::Up(connection) => connection.poll(),
            Link::Down(_) => None,
        }
    }

    /// `message` as it came (E24 M8 T5a): while queries sent without waiting are outstanding, a
    /// `GameAnswer` is the first one's, kept for [`Host::answers`] (none returned); a rejection
    /// numbered as the first one, which no command took (E16's queries are refused only before
    /// the start and while the game pauses), answers it with none and is returned (a numbered
    /// frame, the seat's to fold), its number taken. Anything else returned.
    fn came(&self, message: ServerMessage) -> Option<ServerMessage> {
        let first = self.sent.borrow().front().cloned();
        let Some((seq, query)) = first else {
            return Some(message);
        };
        match message {
            ServerMessage::GameAnswer { answer, .. } => {
                self.sent.borrow_mut().pop_front();
                self.answered.borrow_mut().push((query, Some(answer)));
                None
            }
            ServerMessage::GameRejected { seq: s, .. } if s == seq && s > self.seq.get() => {
                self.sent.borrow_mut().pop_front();
                self.answered.borrow_mut().push((query, None));
                self.seq.set(s);
                Some(message)
            }
            message => Some(message),
        }
    }

    /// `query` sent without waiting (E24 M8 T5a), numbered as the seat's next without taking it
    /// (E24 M8 T4c), kept outstanding until its answer comes; asked while the seat is away (E24 M8
    /// T8a), sent once it is back.
    fn post(&self, query: GameQuery) -> Result<(), String> {
        let seq = self.seq.get().saturating_add(1);
        if !self.away() {
            let query = query.clone();
            self.put(ClientMessage::GameQuery { seq, query })?;
        }
        self.sent.borrow_mut().push_back((seq, query));
        Ok(())
    }

    /// `message` sent at the client's pace (E24 M8 T8a), behind what waits; the seat's quiet ended
    /// (E24 M8 T5c's check).
    ///
    /// # Errors
    /// The connection is lost, or the seat gone.
    fn put(&self, message: ClientMessage) -> Result<(), String> {
        if self.unlinked() {
            return Err(self.lost());
        }
        self.pace.borrow_mut().push(message);
        self.flush();
        self.quiet.set(Sent::now());
        Ok(())
    }

    /// What the client's pace lets go now sent, the chat's lines the server takes now among it.
    fn flush(&self) {
        if let Link::Up(connection) = &*self.link.borrow() {
            let mut pace = self.pace.borrow_mut();
            while let Some((to, text)) = self.lines.borrow_mut().go(Sent::now()) {
                pace.push(ClientMessage::Say { to, text });
                self.quiet.set(Sent::now());
            }
            let now = u64::try_from(self.born.elapsed().as_millis()).unwrap_or(u64::MAX);
            for message in pace.release(Some(now)) {
                connection.send(message);
            }
        }
    }

    /// A keep-alive sent when the seat sent nothing for its interval (E24 M8 T5c's check,
    /// design-m8 §8.33): the protocol's `Ping` ("keep the connection alive"), so that a human
    /// idle in a window, or a creator waiting for the others, is not closed `IdleTimeout` by the
    /// server (`[limits] idle_timeout_ms`, 300 s by default: a client's messages count, not the
    /// WebSocket's pongs its I/O thread answers). Its nonce is the chat's next, its `Pong` another
    /// pong ([`Remote::tell`]): never a round trip of the chat's.
    fn keep_alive(&self) -> Result<(), String> {
        if self.unlinked() || self.quiet.get().elapsed() < self.keep_alive.get() {
            return Ok(());
        }
        let nonce = self.pings.get().wrapping_add(1);
        self.pings.set(nonce);
        self.put(ClientMessage::Ping { nonce })
    }

    /// The keep-alive's interval set (E24 M8 T5c's check: a test's).
    #[cfg(test)]
    pub(crate) fn keep_alive_after(&self, quiet: Duration) {
        self.keep_alive.set(quiet);
    }

    /// The next message not told yet: one kept, else one from the connection within `within`.
    fn take(&self, within: Duration) -> Result<ServerMessage, String> {
        let kept = self.pending.borrow_mut().pop_front();
        kept.map_or_else(|| self.read(within), Ok)
    }

    /// `message` told the seat if it is one of its numbered frames.
    ///
    /// # Errors
    /// The server refused something this seat asked.
    fn tell(&self, message: ServerMessage, told: &mut Vec<Told>) -> Result<(), String> {
        if self.save_told(&message) {
            return Ok(());
        }
        match message {
            m if number(&m).is_some() => {
                if self.afresh.take() {
                    told.push(Told::Afresh(self.player));
                }
                self.remember(&m);
                self.over.set(self.over.get() || ends(&m));
                told.push(Told::Frame(self.player, m, 0));
            }
            // A chat line's (E24 M8, the second look): its player is told, nothing else happened.
            ServerMessage::Refused {
                reason: reason @ (Refusal::TooManyLines | Refusal::BadLine),
            } => self.news.borrow_mut().push(News::Unsaid(reason)),
            ServerMessage::Refused { reason } => {
                let why = refused(reason);
                (self.gone).get_or_init(|| (Gone::Refused(reason), why.clone()));
                return Err(why);
            }
            ServerMessage::Said {
                from,
                whisper,
                text,
            } => self.heard.borrow_mut().push(Heard {
                from: PlayerId::new(from),
                whisper,
                text,
            }),
            // The chat's ping answered (E24 M8 T5b2c4b); another pong.
            ServerMessage::Pong { nonce } => {
                if let Some((sent, at)) = self.ping.get()
                    && sent == nonce
                {
                    self.ping.set(None);
                    let ms = u32::try_from(at.elapsed().as_millis()).unwrap_or(u32::MAX);
                    self.pinged.borrow_mut().push(ms);
                }
            }
            // What the trade's other player holds on its cursor (E24 M6 T9).
            ServerMessage::TradeHeld { held } => {
                self.other_holds.replace(held);
            }
            // The others' seats' (E24 M8 T8b); a query's answer come late.
            m => self.attend(&m),
        }
        Ok(())
    }

    /// Everything that came and was not told yet, told; nothing waited for. A keep-alive first when
    /// the seat was quiet for its interval (E24 M8 T5c's check: every pass of a window and every
    /// listen of a headless seat drain). A lost connection is no error (E24 M8 T8a): dialed again
    /// meanwhile ([`Remote::mend`]), what the seat missed told once it is back.
    ///
    /// # Errors
    /// The seat is gone; the server refused something it asked.
    fn drain(&self, told: &mut Vec<Told>) -> Result<(), String> {
        loop {
            loop {
                let kept = self.pending.borrow_mut().pop_front();
                let Some(message) = kept else { break };
                self.tell(message, told)?;
            }
            if self.unlinked() {
                if self.over.get() || !self.mend(Duration::ZERO)? {
                    return Ok(());
                }
                continue;
            }
            self.keep_alive()?;
            self.flush();
            match self.took(self.polled()) {
                Ok(None) => return Ok(()),
                Ok(Some(Incoming::Message(message))) => {
                    if let Some(message) = self.came(*message) {
                        self.tell(message, told)?;
                    }
                }
                Ok(Some(_)) => {}
                Err(why) if self.gone.get().is_some() => return Err(why),
                Err(_) => {}
            }
        }
    }

    /// The answer to the seat's `query`, the frames that came meanwhile kept; none when the game
    /// rejected it (its rejection kept, a numbered frame). It takes no number (E24 M8 T4c: it is
    /// sent with the next, which its rejection takes). Asked again over a new connection when this
    /// one is lost (E24 M8 T8a).
    fn ask(&self, query: GameQuery) -> Result<Option<GameAnswer>, String> {
        loop {
            if !self.mend(self.silence.get())? {
                return Err(self.lost());
            }
            let seq = self.seq.get().saturating_add(1);
            let query = query.clone();
            self.put(ClientMessage::GameQuery { seq, query })?;
            loop {
                match self.read(self.silence.get()) {
                    Ok(ServerMessage::GameAnswer { seq: s, answer, .. }) if s == seq => {
                        return Ok(Some(answer));
                    }
                    Ok(message) => {
                        let rejected = matches!(message,
                            ServerMessage::GameRejected { seq: s, .. } if s == seq);
                        self.pending.borrow_mut().push_back(message);
                        if rejected {
                            self.seq.set(seq);
                            return Ok(None);
                        }
                    }
                    Err(_) if self.unlinked() => break,
                    Err(why) => return Err(why),
                }
            }
        }
    }

    /// `player` is this seat's.
    fn own(&self, player: PlayerId) -> Result<(), String> {
        if player == self.player {
            Ok(())
        } else {
            Err(format!("player {} is not this seat's", player.raw()))
        }
    }
}

/// Whether `message` tells its player the game's end.
fn ends(message: &ServerMessage) -> bool {
    match message {
        ServerMessage::GameEvents { events, .. } => events
            .iter()
            .any(|e| matches!(e, GameEvent::GameOver { .. })),
        ServerMessage::GameSnapshot { observation, .. } => observation.result.is_some(),
        _ => false,
    }
}

/// How long a connection lost on purpose stays so before its first dial (E24 M8 T8a, `connect
/// --lose`): a while in which the loss shows.
const LOST_FOR: Duration = Duration::from_secs(2);

impl Online {
    /// Why the seat is dialed no more ([`Remote::gone`]).
    #[must_use]
    pub fn gone(&self) -> Option<&Gone> {
        self.host().gone()
    }

    /// The seat's connection dropped and re-taken by its token (E24 M8 T4c, [`Remote::rejoin`]):
    /// what it missed and the fresh snapshot are folded at the next call.
    ///
    /// # Errors
    /// [`Remote::rejoin`]'s.
    pub fn rejoin(&mut self, dial: &Dial<'_>, lines: &mut Vec<String>) -> Result<(), String> {
        self.host_mut().rejoin(dial, lines)
    }

    /// The connection dropped and the seat re-taken by its token at once (E24 M8 T4c; the
    /// window's since T5c2, design-m8 §8.32) once its view reaches the day planned
    /// ([`Remote::plan_drop`]), outside a battle of its: whether it did (the plan then spent).
    /// The new connection is dialed as the first was; what the seat missed and the fresh snapshot
    /// are folded at the next call.
    ///
    /// # Errors
    /// [`Remote::rejoin`]'s.
    pub fn dropped(&mut self, lines: &mut Vec<String>) -> Result<bool, String> {
        let player = self.host().player();
        let view = self.seat(player).and_then(|s| s.view.as_ref());
        let today = view.map_or(0, |v| v.day);
        // Away by itself (E24 M8 T8a): what is planned waits until the seat is back.
        if self.host().down() {
            return Ok(false);
        }
        // The setting planned comes at the same moment (E24 M8 T6c).
        self.quick_combat_due(lines)?;
        // Inside a battle of its a drop is planned apart (E24 M8 T8a, [`Seats::battle_dropped`]).
        let fights = self.fighting() == Some(player);
        if !fights && self.host().lose.is_some_and(|day| today >= day) {
            let remote = self.host_mut();
            remote.lose = None;
            lines.push(format!("day {today}: closed the connection"));
            remote.unlink("closed by `--lose`", LOST_FOR);
            let why = News::Lost("closed by `--lose`".to_owned());
            remote.news.borrow_mut().push(why);
        }
        if fights || self.host().drop.is_none_or(|day| today < day) {
            return Ok(false);
        }
        let remote = self.host_mut();
        remote.drop = None;
        remote.drop_now(today, lines)?;
        Ok(true)
    }

    /// The machine's Quick Combat turned on once the seat's view reaches the day planned
    /// ([`Remote::plan_quick_combat`], E24 M8 T6c, design-m8 §8.39), outside a battle of its:
    /// sent as the system options' close sends a change (`Seats::quick_combat`, the command
    /// journaled as the seat's); whether it was due (the plan then spent).
    ///
    /// # Errors
    /// The game rejects it; the connection dropped.
    pub fn quick_combat_due(&mut self, lines: &mut Vec<String>) -> Result<bool, String> {
        let player = self.host().player();
        let view = self.seat(player).and_then(|s| s.view.as_ref());
        let today = view.map_or(0, |v| v.day);
        let fights = self.fighting() == Some(player);
        if fights || self.host().quick.is_none_or(|day| today < day) {
            return Ok(false);
        }
        self.host_mut().quick = None;
        let (sent, refused) = self.quick_combat(true)?;
        lines.push(match refused {
            None => format!("day {today}: Quick Combat on ({sent} sent)"),
            Some(code) => format!("day {today}: Quick Combat refused: {code:?}"),
        });
        Ok(true)
    }
}

impl Host for Remote {
    // Named, so that one said again begins no other. A turn's word said before a battle would begin
    // the turn's time after it too soon, were it said again.
    fn begin(&mut self, screen: BegunScreen) {
        if matches!(screen, BegunScreen::Battle { .. }) {
            self.begun.set(None);
        }
        self.screen.set(Some(screen));
        if !self.away() {
            // A connection lost with it: said again at the re-join.
            let _ = self.put(ClientMessage::ScreenBegun { screen });
        }
    }

    fn play(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        command: GameCommand,
        told: &mut Vec<Told>,
    ) -> Result<Result<(), GameReject>, String> {
        self.own(player)?;
        // A battle seat's command (E24 M8 T4b): numbered in the seat's one sequence, the battle
        // seat's own number kept for its answer ([`Host::seat_number`]).
        let own = seq;
        let seq = self.next();
        if let Some(own) = own {
            self.battle.borrow_mut().push((seq, own));
        }
        // A connection lost meanwhile (E24 M8 T8a) mended in place, the command sent again unless
        // the server had it; else left.
        let setting = matches!(command, GameCommand::QuickCombat { .. });
        let sent = ClientMessage::GameCommand { seq, command };
        // It ends what the seat said it holds (E24 M6 T9): said again after it.
        self.holds.set(None);
        // A battle seat waits for its command's answer, and a setting lays out nothing: either is
        // sent again at a later re-join; the map's command is its player's to give again.
        let given = (seq, &sent, own.is_some() || setting);
        self.give(given)?;
        // Its acceptance, then every viewer's events of it; or its rejection.
        let mut accepted = false;
        loop {
            let message = match self.take(self.silence.get()) {
                Ok(message) => message,
                Err(why) => {
                    if self.under_way(given, why)? {
                        self.drain(told)?;
                        return Ok(Ok(()));
                    }
                    continue;
                }
            };
            let events = accepted && matches!(message, ServerMessage::GameEvents { .. });
            let answer = match &message {
                ServerMessage::GameAccepted { seq: s, .. } if *s == seq => {
                    accepted = true;
                    None
                }
                ServerMessage::GameRejected { seq: s, code, .. } if *s == seq => Some(*code),
                _ => None,
            };
            self.tell(message, told)?;
            if let Some(code) = answer {
                return Ok(Err(code));
            }
            if events {
                return Ok(Ok(()));
            }
        }
    }

    /// Sent, not waited for (E24's last task, L7): a lost connection sends none, the walk its
    /// player's order meanwhile.
    fn stop_walk(&mut self, player: PlayerId, told: &mut Vec<Told>) -> Result<(), String> {
        self.own(player)?;
        if !self.unlinked() {
            let command = GameCommand::Answer {
                answer: Answer::Stop {},
            };
            let seq = self.next();
            let sent = self.put(ClientMessage::GameCommand { seq, command });
            if sent.is_err() && self.gone.get().is_some() {
                return sent;
            }
        }
        self.drain(told)
    }

    fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer> {
        self.own(player).ok()?;
        self.ask(query).ok().flatten()
    }

    /// Sent, answered later (E24 M8 T5a): the answer comes with a later read.
    fn send(
        &self,
        player: PlayerId,
        query: GameQuery,
    ) -> Result<Option<Option<GameAnswer>>, String> {
        self.own(player)?;
        self.post(query)?;
        Ok(None)
    }

    fn answers(&self) -> Vec<(GameQuery, Option<GameAnswer>)> {
        std::mem::take(&mut *self.answered.borrow_mut())
    }

    fn manifest(&self) -> &GameManifest {
        &self.manifest
    }

    fn game(&self) -> u32 {
        self.game
    }

    fn settle(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        self.drain(told)
    }

    fn elapse(&mut self, _now: u64, told: &mut Vec<Told>) -> Result<(), String> {
        self.drain(told)
    }

    fn deadline(&self) -> Option<u64> {
        None
    }

    fn seat_number(&self, seq: u32) -> u32 {
        let numbers = self.battle.borrow();
        numbers
            .iter()
            .rfind(|&&(n, _)| n == seq)
            .map_or(seq, |&(_, own)| own)
    }

    fn whole(&self) -> bool {
        false
    }

    /// Until something came that was not told yet, an answer to a query sent without waiting
    /// among it (E24 M8 T6a: a battle seat's targets); at once if something did.
    /// A lost connection waited for a moment (E24 M8 T8a: [`IN_PLACE`], an unattended session's
    /// longer), `false` while it is not back.
    fn wait(&self, within: Duration) -> Result<bool, String> {
        if !self.pending.borrow().is_empty() {
            return Ok(true);
        }
        if self.unlinked() {
            return Ok(!self.over.get() && self.mend(within.min(self.in_place.get()))?);
        }
        match self.arrived(within.min(self.silence.get())) {
            Ok(Some(message)) => {
                self.pending.borrow_mut().push_back(message);
                Ok(true)
            }
            Ok(None) => Ok(true),
            Err(_) if self.unlinked() && self.gone.get().is_none() => Ok(false),
            Err(why) => Err(why),
        }
    }

    fn down(&self) -> bool {
        Self::down(self)
    }

    /// None while the seat is away by itself: what is planned waits until it is back.
    fn drop_in_battle(&mut self, day: u32, lines: &mut Vec<String>) -> Result<bool, String> {
        if Self::down(self) || self.drop_battle.is_none_or(|planned| day < planned) {
            return Ok(false);
        }
        self.drop_battle = None;
        self.drop_now(day, lines)?;
        Ok(true)
    }

    /// `GameAuto` or `GameAutoAnswer` (E24 M8 T6c, design-m8 §8.39), numbered as the seat's next
    /// (taken by its acceptance or rejection; a question takes none, as the server's), a battle
    /// seat's own number kept for its answer ([`Host::seat_number`]); answered once its acceptance's
    /// events came, its question or its rejection.
    fn auto(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        self.own(player)?;
        let wire = self.seq.get().saturating_add(1);
        if let Some(own) = seq {
            self.battle.borrow_mut().push((wire, own));
        }
        let message = match auto {
            Auto::Turn { cast, .. } => ClientMessage::GameAuto { seq: wire, cast },
            Auto::Answer { ok, .. } => ClientMessage::GameAutoAnswer { seq: wire, ok },
        };
        let given = (wire, &message, true);
        self.give(given)?;
        let mut accepted = false;
        loop {
            let message = match self.take(self.silence.get()) {
                Ok(message) => message,
                Err(why) => {
                    if self.under_way(given, why)? {
                        self.drain(told)?;
                        return Ok(AutoPlayed::Nothing);
                    }
                    continue;
                }
            };
            let events = accepted && matches!(message, ServerMessage::GameEvents { .. });
            let answer = match &message {
                ServerMessage::GameAccepted { seq: s, .. } if *s == wire => {
                    self.seq.set(wire);
                    accepted = true;
                    None
                }
                ServerMessage::GameRejected { seq: s, code, .. } if *s == wire => {
                    self.seq.set(wire);
                    Some(match code {
                        GameReject::NoBattle {} => AutoPlayed::Nothing,
                        code => AutoPlayed::Refused(*code),
                    })
                }
                ServerMessage::GameAsked {
                    seq: Some(s),
                    question,
                    ..
                } if *s == wire => {
                    // The number not taken: the answer goes with it again, for its own seat's.
                    self.battle.borrow_mut().retain(|&(n, _)| n != wire);
                    Some(AutoPlayed::Asked(question_of(*question)))
                }
                _ => None,
            };
            self.tell(message, told)?;
            if let Some(answer) = answer {
                return Ok(answer);
            }
            if events {
                return Ok(AutoPlayed::Played(Vec::new()));
            }
        }
    }
}

/// The words of a server's refusal for `reason` in a report, and the error of a join it refused.
#[must_use]
pub fn refused(reason: Refusal) -> String {
    format!("refused: {reason:?}")
}

/// What a join gave the seat (`GameJoined`), and its game's clock as the lobby listed it.
#[derive(Debug)]
pub(crate) struct Joined {
    pub(crate) game: u32,
    pub(crate) player: u8,
    pub(crate) token: Option<String>,
    pub(crate) manifest: GameManifest,
    pub(crate) last: Option<u32>,
    pub(crate) clock: Option<OfferClock>,
    /// The players' names, by index, and whether the game may be saved (v168).
    pub(crate) names: Vec<String>,
    pub(crate) saves: bool,
}

/// A dial until the server's welcome held (E24 M8 T4a; apart since T7b3, the setup's link dials so
/// too: [`crate::setup`]).
#[derive(Debug)]
pub(crate) struct Greeting {
    client: Client,
    address: String,
    pins: PathBuf,
}

impl Greeting {
    /// Dials `redial`'s address on the connection's own thread, the hello queued: the greeting and
    /// the connection. Nothing is waited for.
    ///
    /// # Errors
    /// The pins file does not read; the OS gives no nonce.
    pub(crate) fn dial(redial: &Redial) -> Result<(Self, Connection), String> {
        let Redial {
            address,
            name,
            pins,
        } = redial;
        let known = read_pins(pins)?;
        let client = Client::new(address, net::nonce()?, known.key(address));
        let connection = Connection::open(address, net::os_roots);
        connection.send(client.hello(PROGRAM, name));
        let greeting = Self {
            client,
            address: address.clone(),
            pins: pins.clone(),
        };
        Ok((greeting, connection))
    }

    /// `message`, come before the welcome held: whether it was the welcome, its checks passed and
    /// the server's key pinned at a first contact. What happened goes to `lines`.
    ///
    /// # Errors
    /// The welcome's checks failed or its key does not pin; a goodbye or a refusal in its place.
    pub(crate) fn hear(
        &mut self,
        message: ServerMessage,
        lines: &mut Vec<String>,
    ) -> Result<bool, String> {
        let notes = (self.client.receive(message, net::verify)).map_err(|f| f.to_string())?;
        let mut welcomed = false;
        for note in notes {
            match note {
                Note::Pinned(key) => {
                    pin(&self.pins, &self.address, key)?;
                    lines.push(format!("pinned the server's key {}", hex(&key)));
                }
                Note::Welcomed(server) => {
                    lines.push(format!("welcomed by {}", printable(&server)));
                    welcomed = true;
                }
                Note::Goodbye(reason) => return Err(format!("goodbye: {reason:?}")),
                Note::Refused(reason) => return Err(format!("refused: {reason:?}")),
                _ => {}
            }
        }
        Ok(welcomed)
    }
}

/// Dials `dial`'s address, checks the welcome (pinning the server's key at a first contact),
/// reads the lobby's list for the game's clock (E24 M8 T5c1) and asks the lobby: the connection
/// and what its `GameJoined` gave. What happened goes to `lines`.
///
/// # Errors
/// As [`Remote::join`]'s, the record's apart.
fn open(dial: &Dial<'_>, lines: &mut Vec<String>) -> Result<(Connection, Joined), Failed> {
    let redial = Redial::of(dial.address, dial.name, dial.pins);
    let (mut greeting, connection) = Greeting::dial(&redial).map_err(Failed::Again)?;
    let mut welcomed = false;
    // The lobby's list's and its ask's sequence numbers, which their answers echo.
    let (list, seq) = (1, 2);
    let mut clock = None;
    loop {
        let message = answer(&connection)?;
        if !welcomed {
            welcomed = greeting.hear(message, lines).map_err(Failed::fault)?;
            if welcomed {
                connection.send(ClientMessage::ListGames { seq: list });
            }
            continue;
        }
        match message {
            // The lobby's list (E24 M8 T5c1): the game's clock, then the ask.
            ServerMessage::Games {
                seq: s,
                maps,
                host_rules,
                map_games,
                ..
            } if s == list => {
                clock = listed(dial.ask, &maps, &host_rules, &map_games);
                lines.push(format!("the game's turns: {}", turns(clock)));
                connection.send(ask(dial, seq));
            }
            ServerMessage::UploadReady { seq: s, piece } if s == seq => {
                let Ask::Upload { map, .. } = dial.ask else {
                    let why = "an upload's opening for no upload";
                    return Err(Failed::fault(why.to_owned()));
                };
                let piece = usize::try_from(piece.max(1)).unwrap_or(usize::MAX);
                for (index, bytes) in (0..).zip(map.chunks(piece)) {
                    let data = upload::encode(bytes);
                    connection.send(ClientMessage::MapPiece { index, data });
                }
                lines.push(format!(
                    "uploaded the map: {} bytes in pieces of {piece}",
                    map.len()
                ));
            }
            ServerMessage::GameCreated { game, .. } => {
                lines.push(format!("created game {game}"));
            }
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
                if player != dial.player {
                    return Err(Failed::fault(format!(
                        "joined player {player}'s seat, not {}",
                        dial.player
                    )));
                }
                lines.push(format!("joined game {game} as player {player}"));
                let joined = Joined {
                    game,
                    player,
                    token,
                    manifest,
                    last,
                    clock,
                    names,
                    saves,
                };
                return Ok((connection, joined));
            }
            // A pong; a lobby's answer this client did not ask.
            _ => {}
        }
    }
}

/// The clock of the game `ask` creates or joins as the lobby lists it (E24 M8 T5c1): the rules'
/// for an upload (a host's map game's is its rules', *provisional* until the network scenario
/// screen, E24 M8 T7), the offer's for a new game of it, the game's own for a join (a restart
/// keeps its own); none not listed.
fn listed(
    ask: &Ask,
    maps: &[MapOffer],
    host_rules: &[HostRules],
    map_games: &[MapGameInfo],
) -> Option<OfferClock> {
    match ask {
        Ask::Upload { rules, .. } => host_rules.iter().find(|r| r.id == *rules).map(|r| r.clock),
        Ask::Offer(offer) => maps.iter().find(|m| m.id == *offer).map(|m| m.clock),
        Ask::Join(game) => map_games.iter().find(|g| g.game == *game).map(|g| g.clock),
    }
}

/// A game's turns as the report names them (E24 M8 T5c1).
pub(crate) fn turns(clock: Option<OfferClock>) -> String {
    match clock.map(|c| c.turn_ms) {
        None => "not listed".to_owned(),
        Some(None) => "unlimited".to_owned(),
        Some(Some(ms)) => format!("{ms} ms each"),
    }
}

/// The next message in answer to a dial, a ping waited past.
///
/// # Errors
/// The connection ended or went silent; the server said goodbye or refused.
fn answer(connection: &Connection) -> Result<ServerMessage, Failed> {
    loop {
        match connection.wait(SILENCE) {
            None => {
                let why = format!("nothing from the server in {SILENCE:?}");
                return Err(Failed::Again(why));
            }
            Some(Incoming::Closed(why)) => return Err(Failed::Again(why)),
            Some(Incoming::Heard) => {}
            Some(Incoming::Message(message)) => match *message {
                ServerMessage::Goodbye { reason } => return Err(Failed::said(reason)),
                ServerMessage::Refused { reason } => return Err(Failed::refused(reason)),
                message => return Ok(message),
            },
        }
    }
}

/// What the record of the seat `joined` over `connection` holds as its client begins, with what came
/// meanwhile (E24 L8b: a game loaded in its setup, whose server told the round before its save into
/// the records). None where the connection gave none: the seat's first call finds it lost, and what
/// mends it fetches the record whole.
pub(crate) fn missed(connection: &Connection, joined: &Joined) -> Vec<ServerMessage> {
    let seq = joined.last.unwrap_or(0).saturating_add(1);
    let fetched = fetch(connection, seq, &[]);
    fetched.map(|fetched| fetched.missed).unwrap_or_default()
}

/// What a seat's record holds that its client has not ([`fetch`]).
#[derive(Debug, Default)]
struct Fetched {
    /// The messages to tell, in order.
    missed: Vec<ServerMessage>,
    /// They follow the client's last one; else the record began anew.
    renewed: Option<Anew>,
}

/// The seat's record fetched over `connection` (`FetchRecord` numbered `seq`, E24 M8 T4c): its
/// messages after `last` (the last ones the client has; none: all), then those that came meanwhile and
/// after the record's last, in order (what came meanwhile that the record holds is dropped), the
/// chat's lines among them (E24 M8 T8a: unnumbered and in no record, they come once). A record that
/// does not hold `last` is another (E24 M8 T8a): one cut since, whose messages follow a gap from a
/// snapshot, or a restarted server's, whose numbers begin again from 1.
///
/// # Errors
/// The connection ended or went silent; the server said goodbye or refused; the record does not
/// read, or a message the record lists is not numbered after the one before it.
fn fetch(connection: &Connection, seq: u32, last: &[ServerMessage]) -> Result<Fetched, Failed> {
    connection.send(ClientMessage::FetchRecord { seq });
    let mut held = Vec::new();
    let (n, record) = loop {
        match answer(connection)? {
            ServerMessage::Record {
                seq: s, n, record, ..
            } if s == seq => break (n, record),
            message => held.push(message),
        }
    };
    let (_, messages) = h3_protocol::record::read_game(&record)
        .map_err(|e| Failed::fault(format!("the seat's record: {e}")))?;
    let mut before = 0;
    for message in &messages {
        let Some(n) = number(message).filter(|&k| k > before) else {
            let why = "the seat's record: a message out of its order";
            return Err(Failed::fault(why.to_owned()));
        };
        before = n;
    }
    let later = held.into_iter().filter(|m| match number(m) {
        Some(k) => k > n,
        None => presence::once(m),
    });
    let had = last.last().and_then(number).unwrap_or(0);
    // A message of the record in the place of another of the client's.
    let other = |m: &ServerMessage| last.iter().any(|l| number(l) == number(m) && l != m);
    let first = messages.first().and_then(number).unwrap_or(n);
    let renewed = if had == 0 {
        None
    } else if first > had.saturating_add(1) {
        Some(Anew::Cut)
    } else if had > n || messages.iter().any(other) {
        Some(Anew::Afresh)
    } else {
        None
    };
    let after = if renewed == Some(Anew::Afresh) {
        0
    } else {
        had
    };
    let missed = messages
        .into_iter()
        .filter(|m| number(m).is_some_and(|k| k > after));
    Ok(Fetched {
        missed: missed.chain(later).collect(),
        renewed,
    })
}

/// The lobby's ask of `dial`, numbered `seq`.
fn ask(dial: &Dial<'_>, seq: u32) -> ClientMessage {
    let player = dial.player;
    match dial.ask {
        Ask::Upload { map, rules } => ClientMessage::UploadMap {
            seq,
            rules: rules.clone(),
            size: u32::try_from(map.len()).unwrap_or(u32::MAX),
            player,
            spectators: None,
            computers: dial.computers.to_vec(),
        },
        Ask::Offer(offer) => ClientMessage::CreateMapGame {
            seq,
            offer: offer.clone(),
            player,
            spectators: None,
            computers: dial.computers.to_vec(),
        },
        Ask::Join(game) => ClientMessage::GameJoin {
            game: *game,
            player,
            token: dial.token.map(str::to_owned),
        },
    }
}

/// The content check of `manifest` (the game's): its packs, profile and options compiled from
/// `packs` here (its packs' order their ranking, as a replay's), its four ruleset hashes compared
/// with the game's.
#[must_use]
pub fn content(packs: &Path, manifest: &GameManifest) -> Content {
    compiled(packs, manifest).1
}

/// The game's rules compiled here from `packs` for `manifest` as the content check compiles them
/// (E24 M8 T5a: the window's view reads them).
///
/// # Errors
/// They do not compile, or are not the game's (the check's verdict named).
pub fn ruleset(packs: &Path, manifest: &GameManifest) -> Result<GameRuleset, String> {
    match compiled(packs, manifest) {
        (Some(rules), Content::Same) => Ok(rules),
        (_, verdict) => Err(format!("the game's content here: {verdict:?}")),
    }
}

/// `manifest`'s rules compiled from `packs` ([`content`]) and the check's verdict.
fn compiled(packs: &Path, manifest: &GameManifest) -> (Option<GameRuleset>, Content) {
    let ids: Vec<String> = manifest.packs.iter().map(|p| p.id.clone()).collect();
    let options = manifest.options.iter().map(|o| {
        let value = match &o.value {
            OptionValue::Bool(on) => h3_content::OptionValue::Bool(*on),
            OptionValue::Choice(name) => h3_content::OptionValue::Choice(name.clone()),
            OptionValue::Int(v) => h3_content::OptionValue::Int(i64::from(*v)),
        };
        (o.key.clone(), value)
    });
    let setup = h3_content::RulesetSetup::new(manifest.profile.as_str())
        .with_ranking(&ids)
        .with_options(options);
    let Ok(rules) = h3_files::adventure::load_rules_setup(packs, &ids, &setup) else {
        return (None, Content::Absent);
    };
    let own = h3_protocol::map::game::manifest(&rules, manifest.map);
    let hashes = |m: &GameManifest| {
        (
            m.ruleset_hash,
            m.battle_ruleset_hash,
            m.adventure_ruleset_hash,
            m.town_ruleset_hash,
        )
    };
    if hashes(&own) == hashes(manifest) {
        (Some(rules), Content::Same)
    } else {
        (Some(rules), Content::Different)
    }
}
