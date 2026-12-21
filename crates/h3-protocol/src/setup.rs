//! A game in setup (E24 M8 T7b1; `docs/epics/E24-design-m8.md` §8.42, MCL-Q113 (a), MCL-Q114
//! (a)): the original's network scenario screen, its state held by the server, which plays the
//! original's host's role of judge. Sans I/O, as [`crate::session`]: the host (`h3-server`, one
//! thread per game in setup) passes each connection's messages in and sends what comes out.
//!
//! - **The slots**: eight, each held by a connection with a name and a colour or none; the first
//!   join (the opening's) is the host's. A join takes the first free slot, no colour.
//! - **The state** ([`crate::wire::setup::SetupView`]): told whole to every slot at each change
//!   (`SetupState`, with its cause) and to a joiner; the host's list of maps travels apart
//!   (`SetupList`): to a joiner whole, to the others as the host sends it.
//! - **The requests**: each checked against the sender's slot (a payload never names the sender's
//!   slot or colour; the host's name others' by its authority), each refused with `Refused`,
//!   nothing changed and nobody else told: the host's list (`SetupMaps`, in pieces), selection
//!   (`SetupSelect`, its heroes completed by `SetupHeroes`), colours (`SetupColour`), options
//!   (`SetupOptions`) and panel (`SetupPanel`); a record's town, hero and bonus by the slot that
//!   holds its colour (a colour no slot holds: its town and bonus by the host), any handicap by
//!   the host (`SetupSet`). The summaries are the host's word until Begin.
//! - **Begin** (T7b2b, §8.44): the host's alone, on the original's conditions ([`Setup::begin`]: a
//!   selection, the host's own colour, two slots with one); the setup then holds still while the
//!   selected map's file comes (its connection's upload, not this core's), refusing every join and
//!   request but a line and a leaving (`SetupBeginning`); its host takes what the game is made of
//!   ([`Setup::begun`]), or it goes on ([`Setup::resume`]).
//! - **A reset** (a new list or selection, the host's leaving): every record Random town, hero and
//!   bonus, handicap 0; each slot keeps its colour where a human may play it on the selected map,
//!   else none (the original re-runs `scenario_players_init`).
//! - **Leaving**: a guest's slot emptied, its colour freed (`Left`); the host's (MCL-Q114 (a)):
//!   the lowest held slot the host, the list emptied and the selection none (`HostLeft`). With no
//!   slot left the setup has ended ([`Setup::ended`]): its host's thread ends it.
//! - **The chat**: `Say` to everyone, sent on as `Said` from the slot to every other slot;
//!   a whisper refused `BadLine`.
//!
//! *Provisional* (T7b1, the agent's beyond §8.42, for the server lane's review): the list and the
//! heroes in pieces that each fit the frame bound (`SetupMaps::from`, `SetupHeroes`: a client's
//! frame is 4 KiB by default, the list up to `[limits] setup_list_entries` summaries and the
//! heroes up to about 30 KiB); every accepted request told as the whole state to all (an append
//! too: the host's answer); a colour freed takes its record's hero back to Random (a computer's
//! none); a hero another colour's record holds refused; a colour whose seat offers no choice of
//! town shows its first faction for its hero's offer (`h3-view`'s `shown_town`); the host's
//! leaving closes its panel; the first duration the last (`turndur.txt`'s unlimited).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::session::{ConnId, Outbound, game_unseated, goodbye, refused, reply, unseated};
use crate::wire::setup::{
    CUSTOM_HEROES, DESCRIPTION_BYTES, DIFFICULTIES, FACTIONS, HANDICAPS, LOSS_CODES, MapSummary,
    NAME_CHARS, OFFER_TYPES, PANELS, SIDE_TILES, SLOTS, SUMMARY_NAME_BYTES, SetupCause,
    SetupChoice, SetupHeroes, SetupInfo, SetupRecord, SetupSlot, SetupView, SummarySeat,
    VICTORY_CODES,
};
use crate::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage, is_line};

/// A game in setup's bounds, the server's (`[limits]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    /// The most entries of the host's list (`setup_list_entries`).
    pub list_entries: usize,
    /// The turn durations (`setup_durations`: `turndur.txt`'s records); at least one.
    pub durations: u8,
}

/// A held slot: its connection, the name its join gave and its colour.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Slot {
    conn: ConnId,
    name: String,
    colour: Option<u8>,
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
    records: [SetupRecord; SLOTS],
    difficulty: u8,
    duration: u8,
    list: Vec<MapSummary>,
    selection: Option<u32>,
    heroes: SetupHeroes,
    panel: u8,
    /// Whether it begins: the host's file on its way ([`Setup::begin`]).
    beginning: bool,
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
}

/// Whether `text` is a game in setup's name or a slot's (`OpenSetup`, `JoinSetup`): 1 to
/// [`NAME_CHARS`] characters, none of them a control character (the Host dialog's edit room).
pub fn is_name(text: &str) -> bool {
    (1..=NAME_CHARS).contains(&text.chars().count()) && !text.chars().any(char::is_control)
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
    /// (the rules', first), within `bounds`, with no slot held: its opening's join comes first
    /// and takes the host's slot.
    pub fn new((game, name, rules): (u32, String, String), difficulty: u8, bounds: Bounds) -> Self {
        Self {
            game,
            name,
            rules,
            bounds,
            slots: Default::default(),
            host: 0,
            records: [SetupRecord::default(); SLOTS],
            difficulty,
            duration: bounds.durations.saturating_sub(1),
            list: Vec::new(),
            selection: None,
            heroes: SetupHeroes::default(),
            panel: 0,
            beginning: false,
        }
    }

    /// Handles what connection `conn` sent; the frames to send go to `out`. `JoinSetup` takes a
    /// slot, the setup's requests are checked against the sender's slot, `Say` is the chat,
    /// `Leave` empties the slot and closes. A game's messages are answered as by a connection in
    /// no game (`NotSeated` numbered 0, a join or a watch `NoSuchGame`: a game in setup is none);
    /// the connection's and the lobby's are not the setup's: ignored here, `SetupBegin` too, whose
    /// file is the connection's to take (its task asks [`Setup::begin`]). While it begins, a join
    /// and every request of the setup's is `SetupBeginning`.
    pub fn handle(&mut self, conn: ConnId, message: ClientMessage, out: &mut Vec<Outbound>) {
        match message {
            ClientMessage::JoinSetup { .. }
            | ClientMessage::SetupMaps { .. }
            | ClientMessage::SetupSelect { .. }
            | ClientMessage::SetupHeroes { .. }
            | ClientMessage::SetupColour { .. }
            | ClientMessage::SetupSet { .. }
            | ClientMessage::SetupOptions { .. }
            | ClientMessage::SetupPanel { .. }
                if self.beginning =>
            {
                out.push(refused(conn, Refusal::SetupBeginning));
            }
            ClientMessage::JoinSetup { player, .. } => self.join(conn, player, out),
            ClientMessage::SetupMaps { from, entries } => self.maps(conn, from, entries, out),
            ClientMessage::SetupSelect { entry, heroes } => self.select(conn, entry, heroes, out),
            ClientMessage::SetupHeroes { heroes } => self.more_heroes(conn, *heroes, out),
            ClientMessage::SetupColour { slot, colour } => self.colour(conn, slot, colour, out),
            ClientMessage::SetupSet { colour, choice } => self.set(conn, colour, choice, out),
            ClientMessage::SetupOptions {
                difficulty,
                duration,
            } => self.options(conn, difficulty, duration, out),
            ClientMessage::SetupPanel { panel } => self.show_panel(conn, panel, out),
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
            | ClientMessage::GameAutoAnswer { seq, .. } => out.push(game_unseated(conn, seq)),
            ClientMessage::Command { seq, .. }
            | ClientMessage::Query { seq, .. }
            | ClientMessage::FetchReplay { seq }
            | ClientMessage::FetchRecord { seq }
            | ClientMessage::Pause { seq }
            | ClientMessage::SetSpectators { seq, .. }
            | ClientMessage::ProposePause { seq, .. }
            | ClientMessage::AnswerPause { seq, .. } => out.push(unseated(conn, seq)),
            // The connection's (`crate::connection`) and the lobby's (`crate::lobby`).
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
            | ClientMessage::Lists { .. } => {}
        }
    }

    /// The connection `conn` is gone (a dropped connection is a leaving: the setup holds no
    /// token): its slot is emptied and its colour freed, the others told (`Left`); the host's
    /// passes to the lowest held slot, the list and the selection gone, the records reset
    /// (`HostLeft`), and its Begin over. Nothing for a connection without a slot, nor once no slot
    /// is left.
    pub fn disconnected(&mut self, conn: ConnId, out: &mut Vec<Outbound>) {
        let Some(left) = self.slot_of(conn) else {
            return;
        };
        let colour = self.slots[left].take().and_then(|slot| slot.colour);
        self.free(colour);
        if self.ended() {
            return;
        }
        let slot = index(left);
        let cause = if left == self.host {
            self.host = self.slots.iter().position(Option::is_some).unwrap_or(0);
            self.list.clear();
            self.selection = None;
            self.heroes = SetupHeroes::default();
            self.panel = 0;
            self.beginning = false;
            self.reset();
            SetupCause::HostLeft { slot }
        } else {
            SetupCause::Left { slot }
        };
        self.tell(cause, out);
    }

    /// `SetupBegin` of connection `conn` (E24 M8 T7b2b; the original's conditions in its order,
    /// `scenario_begin_tail` 0x58BFC0): the host's, a map selected, its own slot with a colour, two
    /// slots with one at least; else why not, nothing changed. It begins then, every slot told
    /// (`Beginning`), until [`Setup::begun`] makes the game or [`Setup::resume`] ends it.
    pub fn begin(&mut self, conn: ConnId, out: &mut Vec<Outbound>) -> Result<(), Refusal> {
        if !self.is_host(conn) {
            return Err(Refusal::NotSetupHost);
        }
        if self.beginning {
            return Err(Refusal::SetupBeginning);
        }
        self.placed()?;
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
        let mut seats: Vec<(usize, &Slot)> = (self.slots.iter().enumerate())
            .filter_map(|(at, slot)| Some((at, slot.as_ref()?)))
            .collect();
        seats.sort_by_key(|&(at, _)| (at != self.host, at));
        Ok(Begun {
            rules: self.rules.clone(),
            summary,
            records: self.records,
            difficulty: self.difficulty,
            duration: self.duration,
            seats: (seats.into_iter())
                .map(|(_, slot)| (slot.conn, slot.colour))
                .collect(),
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
        if !self.slots[self.host].as_ref().is_some_and(coloured) {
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

    /// The selected entry of the host's list.
    fn selected(&self) -> Option<&MapSummary> {
        let entry = |e: u32| usize::try_from(e).unwrap_or(usize::MAX);
        self.selection.and_then(|e| self.list.get(entry(e)))
    }

    /// The state as slot `you` sees it.
    fn view(&self, you: usize) -> SetupView {
        let slot = |slot: &Option<Slot>| {
            (slot.as_ref()).map(|s| SetupSlot {
                name: s.name.clone(),
                colour: s.colour,
            })
        };
        SetupView {
            game: self.game,
            name: self.name.clone(),
            rules: self.rules.clone(),
            slots: self.slots.each_ref().map(slot),
            host: index(self.host),
            you: index(you),
            records: self.records,
            difficulty: self.difficulty,
            duration: self.duration,
            selection: self.selection,
            heroes: self.heroes.clone(),
            panel: self.panel,
            beginning: self.beginning,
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

    /// The reset (§8.42): every record Random, no handicap; each slot keeps its colour where a
    /// human may play it on the selected map, else none.
    fn reset(&mut self) {
        self.records = [SetupRecord::default(); SLOTS];
        let humans = self.selected().map(|map| map.seats.map(|seat| seat.human));
        let human = |colour: u8| humans.and_then(|h| h.get(usize::from(colour)).copied());
        for slot in self.slots.iter_mut().flatten() {
            slot.colour = slot.colour.filter(|&c| human(c).unwrap_or(false));
        }
    }

    /// Colour `colour`, freed, is no slot's: its record's hero back to Random (a computer's none).
    fn free(&mut self, colour: Option<u8>) {
        let record = colour.and_then(|c| self.records.get_mut(usize::from(c)));
        record.into_iter().for_each(|record| record.hero = None);
    }

    /// `JoinSetup`: the first free slot for `conn`, named `player`, no colour; the opening's
    /// (no slot held yet) the host's, told `Opened`; another's told `Joined` to every slot, then
    /// the list to the joiner.
    fn join(&mut self, conn: ConnId, player: String, out: &mut Vec<Outbound>) {
        if self.holds(conn) {
            return out.push(refused(conn, Refusal::AlreadyJoined));
        }
        if !is_name(&player) {
            return out.push(refused(conn, Refusal::BadName));
        }
        let Some(free) = self.slots.iter().position(Option::is_none) else {
            return out.push(refused(conn, Refusal::SetupFull));
        };
        let opening = self.ended();
        self.slots[free] = Some(Slot {
            conn,
            name: player,
            colour: None,
        });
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
        };
        out.push(reply(conn, &list));
    }

    /// `SetupMaps`: the host's list from `from` (0: a new list, the selection none and the
    /// records reset; the list's length: appended), within the bounds.
    fn maps(&mut self, conn: ConnId, from: u32, entries: Vec<MapSummary>, out: &mut Vec<Outbound>) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
        let at = usize::try_from(from).unwrap_or(usize::MAX);
        let placed = at == 0 || at == self.list.len();
        let within = at.saturating_add(entries.len()) <= self.bounds.list_entries;
        if !placed || !within || !entries.iter().all(summary_fits) {
            return out.push(refused(conn, Refusal::BadChoice));
        }
        self.list.truncate(at);
        self.list.extend(entries.iter().cloned());
        if at == 0 {
            self.selection = None;
            self.heroes = SetupHeroes::default();
            self.reset();
        }
        self.tell_others(conn, &ServerMessage::SetupList { from, entries }, out);
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupSelect`: the host's selection of the list's `entry` with its map's `heroes`, the
    /// records reset.
    fn select(
        &mut self,
        conn: ConnId,
        entry: u32,
        heroes: Box<SetupHeroes>,
        out: &mut Vec<Outbound>,
    ) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
        let listed = usize::try_from(entry).is_ok_and(|e| e < self.list.len());
        if !listed || !heroes_fit(&heroes) {
            return out.push(refused(conn, Refusal::BadChoice));
        }
        self.selection = Some(entry);
        self.heroes = *heroes;
        self.reset();
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupHeroes`: more of the selected map's heroes, where none was given yet (an offer, a
    /// main hero's name), its customised heroes appended.
    fn more_heroes(&mut self, conn: ConnId, heroes: SetupHeroes, out: &mut Vec<Outbound>) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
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
        if self.selection.is_none() || !heroes_fit(&heroes) || !fits {
            return out.push(refused(conn, Refusal::BadChoice));
        }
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
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupColour`: the host gives the held slot `slot` a colour a human may play on the
    /// selected map and no other slot holds, or none; a colour it frees is no slot's.
    fn colour(&mut self, conn: ConnId, slot: u8, colour: Option<u8>, out: &mut Vec<Outbound>) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
        let at = usize::from(slot);
        let held = self.slots.get(at).is_some_and(Option::is_some);
        let human = |c: u8| {
            let seat = self
                .selected()
                .and_then(|map| map.seats.get(usize::from(c)));
            seat.is_some_and(|seat| seat.human)
        };
        let free = |c: u8| self.holder(c).is_none_or(|holder| holder == at);
        let allowed = colour.is_none_or(|c| human(c) && free(c));
        if self.selection.is_none() || !held || !allowed {
            return out.push(refused(conn, Refusal::BadChoice));
        }
        let slot = self.slots[at]
            .as_mut()
            .map(|s| core::mem::replace(&mut s.colour, colour));
        self.free(slot.flatten().filter(|&had| Some(had) != colour));
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupSet`: a change of colour `colour`'s record, by the slot that holds the colour (its
    /// town, hero and bonus), or by the host (a colour no slot holds's town, its hero Random alone,
    /// and bonus; any colour's handicap); its value checked against the selected map's summary
    /// and heroes.
    fn set(&mut self, conn: ConnId, colour: u8, choice: SetupChoice, out: &mut Vec<Outbound>) {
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
            return out.push(refused(conn, Refusal::NotYourRecord));
        }
        let c = usize::from(colour);
        let seat = self.selected().and_then(|map| map.seats.get(c)).copied();
        let Some(seat) = seat.filter(SummarySeat::plays) else {
            return out.push(refused(conn, Refusal::BadChoice));
        };
        let mut record = self.records[c];
        let fits = match choice {
            SetupChoice::Town(town) => {
                record.town = town;
                record.hero = None;
                town.is_none_or(|f| usize::from(f) < FACTIONS && seat.factions & (1 << f) != 0)
            }
            SetupChoice::Hero(hero) => {
                record.hero = hero;
                hero.is_none_or(|h| holder.is_some() && self.offered(&seat, c, h))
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
            return out.push(refused(conn, Refusal::BadChoice));
        }
        self.records[c] = record;
        self.tell(SetupCause::Changed {}, out);
    }

    /// Whether colour `c` (of seat `seat`) may pick hero type `hero`: of its offer for its shown
    /// town, and no other colour's record's.
    fn offered(&self, seat: &SummarySeat, c: usize, hero: u8) -> bool {
        let town = shown_town(seat, &self.records[c]);
        let offer = town.and_then(|f| self.heroes.offers[c].get(usize::from(f)));
        let other = |(k, record): (usize, &SetupRecord)| k != c && record.hero == Some(hero);
        offer.is_some_and(|offer| offer.contains(&hero))
            && !self.records.iter().enumerate().any(other)
    }

    /// `SetupOptions`: the host's difficulty and turn duration.
    fn options(&mut self, conn: ConnId, difficulty: u8, duration: u8, out: &mut Vec<Outbound>) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
        if difficulty > DIFFICULTIES || duration >= self.bounds.durations {
            return out.push(refused(conn, Refusal::BadChoice));
        }
        self.difficulty = difficulty;
        self.duration = duration;
        self.tell(SetupCause::Changed {}, out);
    }

    /// `SetupPanel`: the host's open panel.
    fn show_panel(&mut self, conn: ConnId, panel: u8, out: &mut Vec<Outbound>) {
        if !self.is_host(conn) {
            return out.push(refused(conn, Refusal::NotSetupHost));
        }
        if panel > PANELS {
            return out.push(refused(conn, Refusal::BadChoice));
        }
        self.panel = panel;
        self.tell(SetupCause::Changed {}, out);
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
