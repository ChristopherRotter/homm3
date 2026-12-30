//! A game in setup (E24 M8 T7b1; `docs/epics/E24-design-m8.md` §8.42, MCL-Q113 (a), MCL-Q114
//! (a)): the original's network scenario screen, its state held by the server, which plays the
//! original's host's role of judge. Sans I/O, as [`crate::session`]: the host (`h3-server`, one
//! thread per game in setup) passes each connection's messages in and sends what comes out.
//!
//! - **The slots**: eight, each held by a connection with a name, a colour or none and its own
//!   record (v152: the original's eight human records; the computers' eight are by colour); the
//!   first join (the opening's) is the host's. A join takes the first free slot.
//! - **The state** ([`crate::wire::setup::SetupView`]): told whole to every slot at each change
//!   (`SetupState`, with its cause) and to a joiner; a request that changes nothing of it answered
//!   by it to its sender alone. The host's list of maps travels apart (`SetupList`), and the
//!   selected map's heroes (`SetupHeroes`, v152): to a joiner whole, to the others as the host
//!   sends them, so that no small request sends them again.
//! - **The requests**: each checked against the sender's slot (a payload never names the sender's
//!   slot or colour; the host's name others' by its authority), each refused with `Refused`,
//!   nothing changed and nobody else told: the host's list (`SetupMaps`, in pieces) and its look
//!   (`SetupLook`), selection (`SetupSelect`, its heroes completed by `SetupHeroes`), colours
//!   (`SetupColours`), options (`SetupOptions`) and panel (`SetupPanel`); a record's town, hero and
//!   bonus by the slot that holds its colour (a colour no slot holds: its town and bonus by the
//!   host), any handicap by the host (`SetupSet`). The summaries are the host's word until Begin.
//! - **The colours** as the original's host gives them (v152): at a selection each colour a human
//!   may play, in colour order, to the next held slot ([`Setup::seat`], `scenario_players_init`
//!   0x584C40, its network branch 0x584D9A); at a join the first such colour nobody holds to the new
//!   slot alone (`scenario_new_player` 0x589FA0, from 0x58A0E9), whatever panel the host shows: the
//!   original's host seats everyone anew while its advanced options are hidden, which undoes the
//!   players' choices (MCL-Q130 (b)); between, the host's requests. A slot whose colour changes has
//!   its town and hero Random; its bonus and handicap go with it.
//! - **Begin** (T7b2b, §8.44): the host's alone, on the original's conditions ([`Setup::begin`]: a
//!   selection, the host's own colour, two slots with one); the setup then holds still while the
//!   selected map's file comes (its connection's upload, not this core's), refusing every join and
//!   request but a line and a leaving (`SetupBeginning`); its host takes what the game is made of
//!   ([`Setup::begun`]), or it goes on ([`Setup::resume`]).
//! - **The load mode** (E24 M8, v168; [`load`]'s own text): the host's list holds saves, the
//!   selected one its server's to find, and who plays which colour is all that is chosen.
//! - **A reset** (a new list or selection, the host's leaving): every record's town and hero
//!   Random, its bonus and handicap kept (`scenario_select` 0x585500, 0x585774 to 0x58579B: all
//!   sixteen), and the colours given anew; none without a selection.
//! - **Leaving**: a guest's slot emptied, its record and its colour with it (`Left`); the host's (MCL-Q114 (a)):
//!   the lowest held slot the host, the list emptied and the selection none (`HostLeft`). With no
//!   slot left the setup has ended ([`Setup::ended`]): its host's thread ends it.
//! - **The chat**: `Say` to everyone, sent on as `Said` from the slot to every other slot;
//!   a whisper refused `BadLine`.
//!
//! *Provisional* (T7b1 and T9, the agent's beyond §8.42, for the server lane's review): the list
//! and the heroes in pieces that each fit the frame bound (`SetupMaps::from`, `SetupHeroes`: a
//! client's frame is 4 KiB by default, the list up to `[limits] setup_list_entries` summaries and
//! the heroes up to about 30 KiB); a hero another slot's record holds refused; a colour whose seat
//! offers no choice of town shows its first faction for its hero's offer (`h3-view`'s
//! `shown_town`); the host's leaving closes its panel; a new list's look keeps its sort and filter.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::session::{ConnId, Outbound, game_unseated, goodbye, refused, reply, unseated};
use crate::wire::save::SavedSeat;
use crate::wire::setup::{
    ADVANCED, CUSTOM_HEROES, DESCRIPTION_BYTES, DIFFICULTIES, FACTIONS, FILTER_SIZES, HANDICAPS,
    LOSS_CODES, MapSummary, NAME_CHARS, OFFER_TYPES, PANELS, PLAYER_CHARS, SIDE_TILES, SLOTS,
    SORT_KEYS, SUMMARY_NAME_BYTES, SetupCause, SetupChoice, SetupHeroes, SetupInfo, SetupLook,
    SetupRecord, SetupSlot, SetupView, SummarySeat, VICTORY_CODES,
};
use crate::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage, is_line};

mod load;

/// A game in setup's bounds, the server's (`[limits]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    /// The most entries of the host's list (`setup_list_entries`).
    pub list_entries: usize,
    /// The turn durations (`setup_durations`: `turndur.txt`'s records); at least one.
    pub durations: u8,
}

/// A held slot: its connection, the name its join gave, its colour and its own record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Slot {
    conn: ConnId,
    name: String,
    colour: Option<u8>,
    record: SetupRecord,
}

impl Slot {
    /// Colour `colour` its own: another than before, its record's town and hero Random.
    fn take(&mut self, colour: Option<u8>) {
        if self.colour != colour {
            self.colour = colour;
            unpicked(&mut self.record);
        }
    }
}

/// `record`'s town and hero Random; its bonus and handicap stay.
const fn unpicked(record: &mut SetupRecord) {
    record.town = None;
    record.hero = None;
}

/// A game in setup: its slots, records, options, the host's list and selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    game: u32,
    name: String,
    rules: String,
    bounds: Bounds,
    slots: [Option<Slot>; SLOTS],
    /// The host's slot.
    host: usize,
    /// The computers' records by colour: a colour's while no slot holds it.
    computers: [SetupRecord; SLOTS],
    difficulty: u8,
    duration: u8,
    list: Vec<MapSummary>,
    /// Whether the list is whole: the host's word (`SetupMaps::last`).
    whole: bool,
    look: SetupLook,
    selection: Option<u32>,
    heroes: SetupHeroes,
    panel: u8,
    /// Whether it begins: the host's file on its way ([`Setup::begin`]), or its save's game made
    /// ([`Setup::load`]).
    beginning: bool,
    /// Whether it loads a saved game ([`load`]; E24 M8, v168).
    load: bool,
}

/// What a game in setup begins with ([`Setup::begun`]; E24 M8 T7b2b): its host makes the whole
/// game of it and the selected map's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Begun {
    /// The rules for hosts' maps it is played under: their id.
    pub rules: String,
    /// The host's summary of the selected map, as the guests saw it.
    pub summary: MapSummary,
    /// The records by colour, red first.
    pub records: [SetupRecord; SLOTS],
    /// The game's difficulty.
    pub difficulty: u8,
    /// The turn's duration: a record of `turndur.txt`.
    pub duration: u8,
    /// Each held slot's connection and colour, the host's first, then in the slots' order: the
    /// first seated is the whole game's host.
    pub seats: Vec<(ConnId, Option<u8>)>,
    /// The name of the slot that holds each colour, red first; empty for a colour no slot holds
    /// (v168: the whole game tells them its seats).
    pub names: [String; SLOTS],
}

/// Whether `text` is a game in setup's name (`OpenSetup`): 1 to [`NAME_CHARS`] characters, none of
/// them a control character (the Host dialog's edit room).
pub fn is_name(text: &str) -> bool {
    named(text, NAME_CHARS)
}

/// Whether `text` is a slot's name, its player's (`OpenSetup`, `JoinSetup`): 1 to
/// [`PLAYER_CHARS`] characters, none of them a control character (the Multiplayer dialog's name
/// edit's room; E24 M8 T10); and none that reads as the system's, whose lines in the chat are the
/// server's and the client's own (E24 M8, v172; design-m8 §8.70): `<SYSTEM>`, `System`.
pub fn is_player_name(text: &str) -> bool {
    let letters = text.chars().filter(|c| c.is_alphanumeric());
    named(text, PLAYER_CHARS) && !letters.flat_map(char::to_lowercase).eq("system".chars())
}

/// Whether `text` is 1 to `most` characters, none of them a control character.
fn named(text: &str, most: usize) -> bool {
    (1..=most).contains(&text.chars().count()) && !text.chars().any(char::is_control)
}

/// Whether `summary` keeps every field within its bound ([`MapSummary`]'s).
fn summary_fits(summary: &MapSummary) -> bool {
    let seat = |s: &SummarySeat| s.factions < 1 << FACTIONS;
    summary.name.len() <= SUMMARY_NAME_BYTES
        && summary.description.len() <= DESCRIPTION_BYTES
        && (1..=SIDE_TILES).contains(&summary.size)
        && (1..=2).contains(&summary.levels)
        && summary.difficulty <= DIFFICULTIES
        && summary.victory.is_none_or(|code| code <= VICTORY_CODES)
        && summary.loss.is_none_or(|code| code <= LOSS_CODES)
        && summary.seats.iter().all(seat)
        && summary.teams.iter().all(|&team| usize::from(team) < SLOTS)
}

/// Whether `heroes` keeps every field within its bound ([`SetupHeroes`]'s).
fn heroes_fit(heroes: &SetupHeroes) -> bool {
    heroes
        .offers
        .iter()
        .flatten()
        .all(|o| o.len() <= OFFER_TYPES)
        && heroes
            .main_names
            .iter()
            .all(|n| n.len() <= SUMMARY_NAME_BYTES)
        && heroes.custom.len() <= CUSTOM_HEROES
        && heroes
            .custom
            .iter()
            .all(|h| h.name.len() <= SUMMARY_NAME_BYTES)
}

/// Whether the seat offers a choice of town (its random-town flag, or more than one faction).
const fn offers_towns(seat: &SummarySeat) -> bool {
    seat.random_town || seat.factions.count_ones() > 1
}

/// The town a colour's row shows for its hero's offer (`h3-view`'s `shown_town`): its record's
/// where its seat offers a choice, else the seat's first faction (none for none).
fn shown_town(seat: &SummarySeat, record: &SetupRecord) -> Option<u8> {
    if offers_towns(seat) {
        record.town
    } else {
        (seat.factions != 0).then(|| index(seat.factions.trailing_zeros()))
    }
}

/// A count or an index that fits a byte (the slots, the colours, the factions).
fn index(i: impl TryInto<u8>) -> u8 {
    i.try_into().unwrap_or(u8::MAX)
}

impl Setup {
    /// A game in setup `game` named `name` on the rules for hosts' maps `rules`, at `difficulty`
    /// and the turn's `duration` (the rules', first; the last its bounds allow at most), within
    /// `bounds`, with no slot held: its opening's join comes first and takes the host's slot.
    pub fn new(
        (game, name, rules): (u32, String, String),
        (difficulty, duration): (u8, u8),
        bounds: Bounds,
    ) -> Self {
        Self {
            game,
            name,
            rules,
            bounds,
            slots: Default::default(),
            host: 0,
            computers: [SetupRecord::default(); SLOTS],
            difficulty,
            duration: duration.min(bounds.durations.saturating_sub(1)),
            list: Vec::new(),
            whole: false,
            look: SetupLook::default(),
            selection: None,
            heroes: SetupHeroes::default(),
            panel: 0,
            beginning: false,
            load: false,
        }
    }

    /// Handles what connection `conn` sent; the frames to send go to `out`. `JoinSetup` takes a
    /// slot, the setup's requests are checked against the sender's slot, `Say` is the chat,
    /// `Leave` empties the slot and closes. A game's messages are answered as by a connection in
    /// no game (`NotSeated` numbered 0, a join or a watch `NoSuchGame`: a game in setup is none);
    /// the connection's and the lobby's are not the setup's: ignored here, `SetupBegin` too, whose
    /// file is the connection's to take (its task asks [`Setup::begin`]). While it begins, a join
    /// and every request of the setup's is `SetupBeginning`. An accepted request is answered by the
    /// state (`Changed`): to every slot, or to its sender alone where nothing of it changed.
    pub fn handle(&mut self, conn: ConnId, message: ClientMessage, out: &mut Vec<Outbound>) {
        let before = self.view(self.host);
        let done = match message {
            ClientMessage::JoinSetup { .. }
            | ClientMessage::SetupMaps { .. }
            | ClientMessage::SetupSelect { .. }
            | ClientMessage::SetupHeroes { .. }
            | ClientMessage::SetupColours { .. }
            | ClientMessage::SetupLook { .. }
            | ClientMessage::SetupSet { .. }
            | ClientMessage::SetupOptions { .. }
            | ClientMessage::SetupPanel { .. }
                if self.beginning =>
            {
                Err(Refusal::SetupBeginning)
            }
            ClientMessage::SetupMaps {
                from,
                entries,
                last,
            } => self.maps(conn, (from, entries, last), out),
            ClientMessage::SetupSelect { entry, heroes } => self.select(conn, entry, *heroes, out),
            ClientMessage::SetupHeroes { heroes } => self.more_heroes(conn, *heroes, out),
            ClientMessage::SetupColours { colours } => self.colours(conn, colours),
            ClientMessage::SetupLook { look } => self.show_list(conn, look),
            ClientMessage::SetupSet { colour, choice } => self.set(conn, colour, choice),
            ClientMessage::SetupOptions {
                difficulty,
                duration,
            } => self.options(conn, difficulty, duration),
            ClientMessage::SetupPanel { panel } => self.show_panel(conn, panel),
            // The save is its server's to find (E24 M8, v168), which takes the request before.
            ClientMessage::SetupSelectSave { entry, .. } => self
                .may_select_save(conn, entry)
                .and(Err(Refusal::NoSuchSave)),
            // The loaded game too.
            ClientMessage::SetupLoad {} => match self.load(conn, out) {
                Ok(()) => return self.resume(Some(Refusal::SaveUnreadable), out),
                refused => refused,
            },
            message => return self.other(conn, message, out),
        };
        match done {
            Err(reason) => out.push(refused(conn, reason)),
            Ok(()) if self.view(self.host) != before => self.tell(SetupCause::Changed {}, out),
            // A request is a slot's: the sender's.
            Ok(()) => out.extend(self.slot_of(conn).map(|you| {
                let state = Box::new(self.view(you));
                let cause = SetupCause::Changed {};
                reply(conn, &ServerMessage::SetupState { cause, state })
            })),
        }
    }

    /// Handles what is no request of a held slot's on the setup's state ([`Setup::handle`]).
    fn other(&mut self, conn: ConnId, message: ClientMessage, out: &mut Vec<Outbound>) {
        match message {
            ClientMessage::JoinSetup { player, .. } => self.join(conn, player, out),
            ClientMessage::Say { to, text } => self.say(conn, to, text, out),
            ClientMessage::Leave {} => {
                self.disconnected(conn, out);
                out.push(goodbye(conn, GoodbyeReason::Left));
            }
            ClientMessage::Join { .. }
            | ClientMessage::GameJoin { .. }
            | ClientMessage::GameWatch { .. }
            | ClientMessage::OpenSetup { .. } => out.push(refused(conn, Refusal::NoSuchGame)),
            ClientMessage::GameCommand { seq, .. }
            | ClientMessage::GameQuery { seq, .. }
            | ClientMessage::Resign { seq }
            | ClientMessage::FetchMap { seq }
            | ClientMessage::GameAuto { seq, .. }
            | ClientMessage::GameAutoAnswer { seq, .. }
            | ClientMessage::SaveGame { seq, .. } => out.push(game_unseated(conn, seq)),
            // A running game's turn's word (T10) and its trades' held artifact (M6 T9): a setup has
            // neither a turn nor a trade, nor the words a number.
            ClientMessage::TurnBegun { .. }
            | ClientMessage::ScreenBegun { .. }
            | ClientMessage::TradeHeld { .. } => {
                out.push(game_unseated(conn, 0));
            }
            ClientMessage::Command { seq, .. }
            | ClientMessage::Query { seq, .. }
            | ClientMessage::FetchReplay { seq }
            | ClientMessage::FetchRecord { seq }
            | ClientMessage::Pause { seq }
            | ClientMessage::SetSpectators { seq, .. }
            | ClientMessage::ProposePause { seq, .. }
            | ClientMessage::AnswerPause { seq, .. } => out.push(unseated(conn, seq)),
            // The connection's (`crate::connection`) and the lobby's (`crate::lobby`); the setup's
            // requests are `handle`'s.
            ClientMessage::Hello { .. }
            | ClientMessage::Ping { .. }
            | ClientMessage::Login { .. }
            | ClientMessage::Rekey { .. }
            | ClientMessage::Rename { .. }
            | ClientMessage::SetListed { .. }
            | ClientMessage::ListGames { .. }
            | ClientMessage::CreateGame { .. }
            | ClientMessage::CreateMapGame { .. }
            | ClientMessage::UploadMap { .. }
            | ClientMessage::MapPiece { .. }
            | ClientMessage::SetupBegin { .. }
            | ClientMessage::SetupMaps { .. }
            | ClientMessage::SetupSelect { .. }
            | ClientMessage::SetupHeroes { .. }
            | ClientMessage::SetupColours { .. }
            | ClientMessage::SetupLook { .. }
            | ClientMessage::SetupSet { .. }
            | ClientMessage::SetupOptions { .. }
            | ClientMessage::SetupPanel { .. }
            | ClientMessage::SetupSelectSave { .. }
            | ClientMessage::SetupLoad { .. }
            | ClientMessage::ListReplays { .. }
            | ClientMessage::FetchArchived { .. }
            | ClientMessage::FetchArchivedMap { .. }
            | ClientMessage::ListLadders { .. }
            | ClientMessage::Queue { .. }
            | ClientMessage::Dequeue { .. }
            | ClientMessage::AcceptMatch { .. }
            | ClientMessage::DeclineMatch { .. }
            | ClientMessage::Leaderboard { .. }
            | ClientMessage::Standing { .. }
            | ClientMessage::Describe { .. }
            | ClientMessage::ListPeers { .. }
            | ClientMessage::Lists { .. }
            | ClientMessage::DropSave { .. } => {}
        }
    }

    /// The connection `conn` is gone (a dropped connection is a leaving: the setup holds no
    /// token): its slot is emptied, its record and its colour with it, the others told (`Left`);
    /// the host's passes to the lowest held slot, the list and the selection gone, the colours with
    /// them (`HostLeft`), and its Begin over. Nothing for a connection without a slot, nor once no slot
    /// is left.
    pub fn disconnected(&mut self, conn: ConnId, out: &mut Vec<Outbound>) {
        let Some(left) = self.slot_of(conn) else {
            return;
        };
        self.slots[left] = None;
        if self.ended() {
            return;
        }
        let slot = index(left);
        let cause = if left == self.host {
            self.host = self.slots.iter().position(Option::is_some).unwrap_or(0);
            self.list.clear();
            self.whole = false;
            self.unselect();
            self.panel = 0;
            self.beginning = false;
            SetupCause::HostLeft { slot }
        } else {
            SetupCause::Left { slot }
        };
        self.tell(cause, out);
    }

    /// `SetupBegin` of connection `conn` (E24 M8 T7b2b; the original's conditions in its order,
    /// `scenario_begin_tail` 0x58BFC0): the host's, a map selected, its own slot with a colour, two
    /// slots with one at least; then `file`, what its connection's upload says of the file named;
    /// else why not, nothing changed. It begins then, every slot told (`Beginning`), until
    /// [`Setup::begun`] makes the game or [`Setup::resume`] ends it.
    pub fn begin(
        &mut self,
        conn: ConnId,
        file: Result<(), Refusal>,
        out: &mut Vec<Outbound>,
    ) -> Result<(), Refusal> {
        if !self.is_host(conn) {
            return Err(Refusal::NotSetupHost);
        }
        if self.load {
            return Err(Refusal::BadChoice);
        }
        if self.beginning {
            return Err(Refusal::SetupBeginning);
        }
        self.placed()?;
        file?;
        self.beginning = true;
        self.tell(SetupCause::Beginning {}, out);
        Ok(())
    }

    /// Whether it begins by connection `conn`'s request, its host's: whose file it waits for.
    pub fn begins(&self, conn: ConnId) -> bool {
        self.beginning && self.is_host(conn)
    }

    /// What it begins with, its file come: its state now, the conditions checked again (a slot may
    /// have left since [`Setup::begin`]).
    pub fn begun(&self) -> Result<Begun, Refusal> {
        let summary = self.placed()?.clone();
        let slots = || self.slots.iter().enumerate();
        let host = slots().filter(|&(at, _)| at == self.host);
        let guests = slots().filter(|&(at, _)| at != self.host);
        let seats = host.chain(guests).filter_map(|(_, slot)| slot.as_ref());
        let name = |c: usize| {
            let slot = self.holder(index(c)).and_then(|at| self.slots[at].as_ref());
            slot.map(|slot| slot.name.clone()).unwrap_or_default()
        };
        Ok(Begun {
            rules: self.rules.clone(),
            summary,
            records: core::array::from_fn(|c| self.record(index(c))),
            difficulty: self.difficulty,
            duration: self.duration,
            seats: seats.map(|slot| (slot.conn, slot.colour)).collect(),
            names: core::array::from_fn(name),
        })
    }

    /// Its Begin ends without a game: the host refused for `reason`, if its connection was not told
    /// already (a piece's refusal), and the state told to every slot (`Changed`): it goes on.
    pub fn resume(&mut self, reason: Option<Refusal>, out: &mut Vec<Outbound>) {
        let host = self.slots[self.host].as_ref().map(|slot| slot.conn);
        out.extend(host.zip(reason).map(|(host, reason)| refused(host, reason)));
        self.beginning = false;
        self.tell(SetupCause::Changed {}, out);
    }

    /// The selected map, if the setup may begin with its slots as they stand: the host's holds a
    /// colour and two at least do.
    fn placed(&self) -> Result<&MapSummary, Refusal> {
        let selected = self.selected().ok_or(Refusal::NoSelection)?;
        let coloured = |slot: &Slot| slot.colour.is_some();
        // A load asks no colour of the host's (v168, `scenario_begin_tail` 0x58BFC0).
        if !self.load && !self.slots[self.host].as_ref().is_some_and(coloured) {
            return Err(Refusal::NoColour);
        }
        if self.slots.iter().flatten().filter(|s| coloured(s)).count() < 2 {
            return Err(Refusal::TooFewPlayers);
        }
        Ok(selected)
    }

    /// Whether connection `conn` holds a slot.
    pub fn holds(&self, conn: ConnId) -> bool {
        self.slot_of(conn).is_some()
    }

    /// Whether no slot is held: the setup has ended (before its opening's join, too).
    pub fn ended(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    /// What the lobby lists of it: its id, name and rules, its host slot's name, the slots taken
    /// and whether it takes no joiner (every slot taken, or it begins).
    pub fn info(&self) -> SetupInfo {
        let taken = self.slots.iter().flatten().count();
        let host = self.slots[self.host].as_ref();
        SetupInfo {
            game: self.game,
            name: self.name.clone(),
            rules: self.rules.clone(),
            host: host.map(|slot| slot.name.clone()).unwrap_or_default(),
            slots: index(taken),
            full: self.beginning || taken == SLOTS,
        }
    }

    /// The slot connection `conn` holds.
    fn slot_of(&self, conn: ConnId) -> Option<usize> {
        let holds = |slot: &Option<Slot>| slot.as_ref().is_some_and(|s| s.conn == conn);
        self.slots.iter().position(holds)
    }

    /// Whether connection `conn` holds the host's slot.
    fn is_host(&self, conn: ConnId) -> bool {
        self.slot_of(conn) == Some(self.host)
    }

    /// The slot that holds colour `colour`.
    fn holder(&self, colour: u8) -> Option<usize> {
        let holds = |slot: &Option<Slot>| slot.as_ref().is_some_and(|s| s.colour == Some(colour));
        self.slots.iter().position(holds)
    }

    /// Colour `colour`'s record: its slot's, else the computer's.
    fn record(&self, colour: u8) -> SetupRecord {
        let slot = self.holder(colour).and_then(|at| self.slots[at].as_ref());
        let computer = || self.computers.get(usize::from(colour)).copied();
        slot.map(|slot| slot.record)
            .or_else(computer)
            .unwrap_or_default()
    }

    /// The selected entry of the host's list.
    fn selected(&self) -> Option<&MapSummary> {
        let entry = |e: u32| usize::try_from(e).unwrap_or(usize::MAX);
        self.selection.and_then(|e| self.list.get(entry(e)))
    }

    /// The colours a human may play on the selected map, in order, those that lost in a selected
    /// save left out (v168); none without one.
    fn humans(&self) -> impl Iterator<Item = u8> + use<> {
        let mut seats = self
            .selected()
            .map_or_else(Default::default, |map| map.seats);
        for (seat, saved) in seats
            .iter_mut()
            .zip(self.saved().iter().flat_map(|s| &s.seats))
        {
            seat.human &= !saved.lost;
        }
        (seats.into_iter().zip(0..)).filter_map(|(seat, colour)| seat.human.then_some(colour))
    }

    /// The state as slot `you` sees it.
    fn view(&self, you: usize) -> SetupView {
        let slot = |slot: &Option<Slot>| {
            (slot.as_ref()).map(|s| SetupSlot {
                name: s.name.clone(),
                colour: s.colour,
                record: s.record,
            })
        };
        SetupView {
            game: self.game,
            name: self.name.clone(),
            rules: self.rules.clone(),
            slots: self.slots.each_ref().map(slot),
            host: index(self.host),
            you: index(you),
            computers: self.computers,
            difficulty: self.difficulty,
            duration: self.duration,
            selection: self.selection,
            look: self.look,
            panel: self.panel,
            beginning: self.beginning,
            load: self.load,
        }
    }

    /// The state to every held slot, as each sees it, with `cause`.
    fn tell(&self, cause: SetupCause, out: &mut Vec<Outbound>) {
        let held = self.slots.iter().enumerate();
        let held = held.filter_map(|(you, slot)| slot.as_ref().map(|slot| (you, slot.conn)));
        out.extend(held.map(|(you, conn)| {
            let state = Box::new(self.view(you));
            reply(conn, &ServerMessage::SetupState { cause, state })
        }));
    }

    /// `message` to every held slot but `from`'s.
    fn tell_others(&self, from: ConnId, message: &ServerMessage, out: &mut Vec<Outbound>) {
        let others = self.slots.iter().flatten().filter(|s| s.conn != from);
        out.extend(others.map(|slot| reply(slot.conn, message)));
    }

    /// The reset (§8.51): every record's town and hero Random, the colours given anew.
    fn reset(&mut self) {
        let slots = self.slots.iter_mut().flatten().map(|slot| &mut slot.record);
        slots.chain(&mut self.computers).for_each(unpicked);
        self.seat();
    }

    /// No selection: its heroes gone, and every colour with it; the list from its first row.
    fn unselect(&mut self) {
        self.selection = None;
        self.heroes = SetupHeroes::default();
        self.look.top = 0;
        self.reset();
    }

    /// The colours given anew (`scenario_players_init` 0x584D9A): each one a human may play on the
    /// selected map, in order, to the next held slot; past the last, none. Of a selected save its
    /// humans' first ([`Self::by_arrival`]).
    fn seat(&mut self) {
        let mut humans = self.by_arrival().into_iter();
        for slot in self.slots.iter_mut().flatten() {
            slot.take(humans.next());
        }
        self.given();
    }

    /// The colours a human may play on the selected map in the order the slots are given them: in
    /// colour order, of a selected save (v168; its two passes, 0x584CBB) its humans' first.
    fn by_arrival(&self) -> Vec<u8> {
        let played = |colour: &u8| {
            let saved = self.saved();
            let seat = saved.and_then(|save| save.seats.get(usize::from(*colour)));
            seat.is_some_and(SavedSeat::plays)
        };
        let (mut first, then): (Vec<u8>, Vec<u8>) = self.humans().partition(played);
        first.extend(then);
        first
    }

    /// `JoinSetup`: the first free slot for `conn`, named `player`, and the first colour nobody
    /// holds, nobody else's changed (MCL-Q130 (b)): in the order the slots are given them, in plain
    /// colour order while the host shows the advanced options (0x58A168: a save's); the opening's
    /// (no slot held yet) the host's, told `Opened`; another's told `Joined` to every slot, then
    /// the list and the selected map's heroes to the joiner.
    fn join(&mut self, conn: ConnId, player: String, out: &mut Vec<Outbound>) {
        if self.holds(conn) {
            return out.push(refused(conn, Refusal::AlreadyJoined));
        }
        if !is_player_name(&player) {
            return out.push(refused(conn, Refusal::BadName));
        }
        let Some(free) = self.slots.iter().position(Option::is_none) else {
            return out.push(refused(conn, Refusal::SetupFull));
        };
        let opening = self.ended();
        let mut colours = if self.panel == ADVANCED {
            self.humans().collect()
        } else {
            self.by_arrival()
        };
        colours.retain(|&colour| self.holder(colour).is_none());
        self.slots[free] = Some(Slot {
            conn,
            name: player,
            colour: colours.first().copied(),
            record: SetupRecord::default(),
        });
        self.given();
        if opening {
            self.host = free;
            return out.push(reply(
                conn,
                &ServerMessage::SetupState {
                    cause: SetupCause::Opened {},
                    state: Box::new(self.view(free)),
                },
            ));
        }
        self.tell(SetupCause::Joined { slot: index(free) }, out);
        let list = ServerMessage::SetupList {
            from: 0,
            entries: self.list.clone(),
            last: self.whole,
        };
        out.push(reply(conn, &list));
        if self.selection.is_some() {
            let heroes = ServerMessage::SetupHeroes {
                first: true,
                heroes: Box::new(self.heroes.clone()),
            };
            out.push(reply(conn, &heroes));
        }
    }

    /// Connection `conn` the host's, else why not.
    fn hosted(&self, conn: ConnId) -> Result<(), Refusal> {
        let host = self.is_host(conn).then_some(());
        host.ok_or(Refusal::NotSetupHost)
    }

    /// `SetupMaps`: the host's list from `from` (0: a new list, no selection; the list's length:
    /// appended), within the bounds, whole with them if `last`; told to the other slots.
    fn maps(
        &mut self,
        conn: ConnId,
        (from, entries, last): (u32, Vec<MapSummary>, bool),
        out: &mut Vec<Outbound>,
    ) -> Result<(), Refusal> {
        self.hosted(conn)?;
        let at = usize::try_from(from).unwrap_or(usize::MAX);
        let placed = at == 0 || at == self.list.len();
        let within = at.saturating_add(entries.len()) <= self.bounds.list_entries;
        let fits = |entry| load::entry_fits(entry, (self.load, &self.bounds));
        if !placed || !within || !entries.iter().all(fits) {
            return Err(Refusal::BadChoice);
        }
        self.list.truncate(at);
        self.list.extend(entries.iter().cloned());
        self.whole = last;
        if at == 0 {
            self.unselect();
        }
        let list = ServerMessage::SetupList {
            from,
            entries,
            last,
        };
        self.tell_others(conn, &list, out);
        Ok(())
    }

    /// `SetupSelect`: the host's selection of the list's `entry` with its map's `heroes`, told to
    /// the other slots, or of none; the records reset.
    fn select(
        &mut self,
        conn: ConnId,
        entry: Option<u32>,
        heroes: SetupHeroes,
        out: &mut Vec<Outbound>,
    ) -> Result<(), Refusal> {
        self.hosted(conn)?;
        let listed = |e: u32| usize::try_from(e).is_ok_and(|e| e < self.list.len());
        let fits = match entry {
            // A save is selected with its key (`SetupSelectSave`; v168).
            Some(entry) => !self.load && listed(entry) && heroes_fit(&heroes),
            None => heroes == SetupHeroes::default(),
        };
        if !fits {
            return Err(Refusal::BadChoice);
        }
        self.selection = entry;
        self.reset();
        self.heroes = heroes;
        if entry.is_some() {
            self.tell_heroes(conn, (true, &self.heroes), out);
        }
        Ok(())
    }

    /// The selected map's `heroes`, the selection's `first` or added, to every slot but the host's.
    fn tell_heroes(
        &self,
        conn: ConnId,
        (first, heroes): (bool, &SetupHeroes),
        out: &mut Vec<Outbound>,
    ) {
        let heroes = Box::new(heroes.clone());
        self.tell_others(conn, &ServerMessage::SetupHeroes { first, heroes }, out);
    }

    /// `SetupHeroes`: more of the selected map's heroes, where none was given yet (an offer, a
    /// main hero's name), its customised heroes appended; told to the other slots.
    fn more_heroes(
        &mut self,
        conn: ConnId,
        heroes: SetupHeroes,
        out: &mut Vec<Outbound>,
    ) -> Result<(), Refusal> {
        self.hosted(conn)?;
        let had = &self.heroes;
        let offers = had
            .offers
            .iter()
            .flatten()
            .zip(heroes.offers.iter().flatten());
        let names = had.main_names.iter().zip(&heroes.main_names);
        let new = |(had, given): (&Vec<u8>, &Vec<u8>)| had.is_empty() || given.is_empty();
        let new_name = |(had, given): (&String, &String)| had.is_empty() || given.is_empty();
        let room = had.custom.len().saturating_add(heroes.custom.len()) <= CUSTOM_HEROES;
        let fits = { offers }.all(new) && { names }.all(new_name) && room;
        if self.load || self.selection.is_none() || !heroes_fit(&heroes) || !fits {
            return Err(Refusal::BadChoice);
        }
        self.tell_heroes(conn, (false, &heroes), out);
        let SetupHeroes {
            offers,
            main_names,
            custom,
        } = heroes;
        let had = self.heroes.offers.iter_mut().flatten();
        had.zip(offers.into_iter().flatten())
            .for_each(|(had, given)| had.extend(given));
        let had = self.heroes.main_names.iter_mut();
        had.zip(main_names)
            .for_each(|(had, given)| had.push_str(&given));
        self.heroes.custom.extend(custom);
        Ok(())
    }

    /// `SetupColours`: the host gives each slot its colour, or none: a held slot's alone, each a
    /// human's on the selected map and no other's.
    fn colours(&mut self, conn: ConnId, colours: [Option<u8>; SLOTS]) -> Result<(), Refusal> {
        self.hosted(conn)?;
        let given = |(at, slot): (usize, &Option<Slot>)| {
            colours[at].is_none_or(|c| {
                let twice = colours[..at].contains(&Some(c));
                slot.is_some() && !twice && self.humans().any(|human| human == c)
            })
        };
        if !self.slots.iter().enumerate().all(given) {
            return Err(Refusal::BadChoice);
        }
        for (slot, colour) in self.slots.iter_mut().zip(colours) {
            slot.iter_mut().for_each(|slot| slot.take(colour));
        }
        self.given();
        Ok(())
    }

    /// `SetupLook`: how the host's screen shows its list.
    fn show_list(&mut self, conn: ConnId, look: SetupLook) -> Result<(), Refusal> {
        self.hosted(conn)?;
        let row = usize::try_from(look.top).is_ok_and(|top| top < self.bounds.list_entries);
        if look.key > SORT_KEYS || !FILTER_SIZES.contains(&look.size) || !row {
            return Err(Refusal::BadChoice);
        }
        self.look = look;
        Ok(())
    }

    /// `SetupSet`: a change of colour `colour`'s record, by the slot that holds the colour (its
    /// town, hero and bonus), or by the host (a colour no slot holds's town, its hero Random alone,
    /// and bonus; any colour's handicap); its value checked against the selected map's summary
    /// and heroes.
    fn set(&mut self, conn: ConnId, colour: u8, choice: SetupChoice) -> Result<(), Refusal> {
        // A save's records are its own (v168).
        if self.load {
            return Err(Refusal::BadChoice);
        }
        let sender = self.slot_of(conn);
        let holder = self.holder(colour);
        let host = sender == Some(self.host);
        let own = sender.is_some() && sender == holder;
        let allowed = match choice {
            SetupChoice::Handicap(_) => host,
            SetupChoice::Town(_) | SetupChoice::Hero(_) | SetupChoice::Bonus(_) => {
                own || (holder.is_none() && host)
            }
        };
        if !allowed {
            return Err(Refusal::NotYourRecord);
        }
        let c = usize::from(colour);
        let seat = self.selected().and_then(|map| map.seats.get(c)).copied();
        let seat = seat.filter(SummarySeat::plays).ok_or(Refusal::BadChoice)?;
        let mut record = self.record(colour);
        let fits = match choice {
            SetupChoice::Town(town) => {
                unpicked(&mut record);
                record.town = town;
                town.is_none_or(|f| usize::from(f) < FACTIONS && seat.factions & (1 << f) != 0)
            }
            SetupChoice::Hero(hero) => {
                record.hero = hero;
                hero.is_none_or(|h| holder.is_some() && self.offered(&seat, colour, h))
            }
            SetupChoice::Bonus(bonus) => {
                record.bonus = bonus;
                true
            }
            SetupChoice::Handicap(handicap) => {
                record.handicap = handicap;
                handicap <= HANDICAPS
            }
        };
        if !fits {
            return Err(Refusal::BadChoice);
        }
        match holder.and_then(|at| self.slots[at].as_mut()) {
            Some(slot) => slot.record = record,
            // A seat of the map's: below `SLOTS`.
            None => self.computers[c] = record,
        }
        Ok(())
    }

    /// Whether colour `colour` (of seat `seat`) may pick hero type `hero`: of its offer for its
    /// shown town, and no other slot's record's.
    fn offered(&self, seat: &SummarySeat, colour: u8, hero: u8) -> bool {
        let town = shown_town(seat, &self.record(colour));
        let offers = &self.heroes.offers[usize::from(colour)];
        let offer = town.and_then(|f| offers.get(usize::from(f)));
        let other = |slot: &Slot| slot.colour != Some(colour) && slot.record.hero == Some(hero);
        offer.is_some_and(|offer| offer.contains(&hero)) && !self.slots.iter().flatten().any(other)
    }

    /// `SetupOptions`: the host's difficulty and turn duration.
    fn options(&mut self, conn: ConnId, difficulty: u8, duration: u8) -> Result<(), Refusal> {
        self.hosted(conn)?;
        if self.load || difficulty > DIFFICULTIES || duration >= self.bounds.durations {
            return Err(Refusal::BadChoice);
        }
        self.difficulty = difficulty;
        self.duration = duration;
        Ok(())
    }

    /// `SetupPanel`: the host's open panel.
    fn show_panel(&mut self, conn: ConnId, panel: u8) -> Result<(), Refusal> {
        self.hosted(conn)?;
        if panel > PANELS {
            return Err(Refusal::BadChoice);
        }
        self.panel = panel;
        Ok(())
    }

    /// `Say`: a line to everyone, sent on as `Said` from the sender's slot to every other slot; a
    /// whisper (*provisional*: none in setup) or a text that is no line `BadLine`, a connection
    /// without a slot `NotSeated` numbered 0 (as a game's chat).
    fn say(&self, conn: ConnId, to: Option<u8>, text: String, out: &mut Vec<Outbound>) {
        let Some(from) = self.slot_of(conn) else {
            return out.push(game_unseated(conn, 0));
        };
        if to.is_some() || !is_line(&text) {
            return out.push(refused(conn, Refusal::BadLine));
        }
        let said = ServerMessage::Said {
            from: index(from),
            whisper: false,
            text,
        };
        self.tell_others(conn, &said, out);
    }
}
