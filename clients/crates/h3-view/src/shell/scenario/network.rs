//! The scenario screen of a network game, as its host and as a guest (E24 M8 T7d, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.40, §8.47; `scenario_dialog_create` 0x579960 with
//! `network_game` 0x69954C set, `scenario_network_message` 0x5887A0): the single screen's model and
//! drawing over a setup the server holds.
//!
//! - **The setup** ([`Setup`]) is the original's records, setup block and selection (its messages
//!   1039, 1026 and 1027): what the rows, the difficulty and the duration show. A press asks
//!   ([`Ask`], [`Scenario::take_asks`]) and **shows at once**, as in the original, whose machines
//!   change their own records and tell the others (E24 M8 T7e, §8.52): the setup shown is the one
//!   the server told last ([`Scenario::set_up`]) with everything asked and not answered done to it in
//!   order, by the server's own rules ([`mod@judge`]). So quick presses add up, an answer drops its
//!   ask, a refusal ([`Scenario::not_taken`]) its own alone, and a state that comes in between (another
//!   player's change) shows with the open asks done again.
//! - **The host** ([`Setup::host`] is [`Setup::you`]) lists its own maps two humans may play, sorts
//!   and filters them, opens the panels, all at once, each told to the others by an ask; it gives
//!   the colours by the flags (as the hot seat's: `scenario_flag_click` 0x58B790), the
//!   difficulty, the duration, the handicaps, the computers' towns and bonuses; Begin on the
//!   original's conditions (`scenario_begin_tail` 0x58BFC0: GENRLTXT 530, 531, 83).
//! - **A guest** sees the host's list, selection and panel, its own town, bonus and hero arrows
//!   live, everything else of the host's disabled (`scenario_buttons_show` 0x57FB90,
//!   `scenario_list_toggle` 0x580B92, `scenario_advanced_toggle` 0x58138A). Until the host's list
//!   is whole it waits (GENRLTXT 510, `scenario_dialog_redraw` 0x584586); while the host begins it
//!   waits under a box (534: [`Wait`]), every input dropped.
//! - **The host gone**, the first held slot is the host: it lists its own maps (GENRLTXT 471 in its
//!   chat, 503 in the list's place until the server has the list: `scenario_list_reread`
//!   0x58B120), the others wait again (529: `scenario_new_host` 0x58B510).
//! - **The chat** ([`chat`]) shows arrivals (526), leavings (527) and the players' lines; those that
//!   come during the wait at Begin are kept and shown after it (MCL-Q117 (a)).
//! - **The session lost** ([`Scenario::lost`]): GENRLTXT 329, then the main menu (MCL-Q115 (b)); the
//!   game begun without this player ([`Scenario::late`]): 525, then New Game's menu.
//!
//! **A load** (E24 M8, design-m8 §8.63; the original's load mode, `scenario_load` 0x4F0610 from Load
//! Game's Multiplayer): the same screen in E27 §42's load mode, its host's list the saves of the
//! server's games this player keeps, the setup's own word ([`Setup::load`]) the mode of every
//! player's screen, whichever menu they came from. A selection asks for the save ([`Ask::Save`]); the
//! server's own summary takes its entry's place ([`Scenario::listed_anew`]); nothing changes after it
//! but the colours, by the host's flags. Load ([`Ask::Load`]) needs a save (530) and two players
//! with a colour (83), the host none. No save: the load's notice (686). Delete does nothing.
//!
//! *Not built:* Random Map in a network game shows the client's notice (`MCL-STUB-50`): its choices
//! are not on the wire.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::mem;

use h3_render::Bugs;
use h3_ui::edit::Scan;
use h3_ui::message::wait::{CREATURE, STEP, Wait};
use h3_ui::ui::{Dialog, Draw, Shown, State};

use super::advanced::{self, Record, Seated};
use super::load::Asked;
use super::{
    ADVANCED, BACK, BEGIN, BUILT_KEY, Bonus, COLUMNS, DESCRIPTION, DIFFICULTIES, Did, Ended, Entry,
    FILTERS, Heroes, LIST, LOSS, LOSS_MARK, Over, RANDOM, Refusal, Scenario, VICTORY, VICTORY_MARK,
    sort_by,
};
use crate::message::MessageBox;
use crate::shell::keys::Command;
use crate::shell::menu::Hovers;

mod chat;
mod judge;

use chat::{Chat, Typed};
pub use chat::{ChatLook, ChatSound, ChatTexts, NAMED, SAID, SWITCH as CHAT, chat_names};

/// The chat's items with a right press's popup, by id, with their names in the key catalogue
/// (`shell.scenario.help.<name>`: `Help.txt`'s record id − 83, as [`super::HELPED`]'s).
pub const CHAT_HELPED: [(u16, &str); 6] = [
    (CHAT, "chat"),
    (179, "chat-lines"),
    (180, "chat-edit"),
    (181, "chat-plug"),
    (182, "chat-names"),
    (336, "chat-bar"),
];

/// A held slot of the setup: a human record (`H3ScenarioPlayer`, +0x1064) with its player's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// The name.
    pub name: String,
    /// The record, its colour in it.
    pub record: Record,
}

/// The host's open panel (its presses on 128 to 130, message 1043).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Panel {
    /// None.
    #[default]
    None,
    /// The list (128).
    List,
    /// The advanced options (129).
    Options,
    /// The random map's tab (130).
    Random,
}

/// How the host looks at its list (its messages 1031, 1032 and 1027's top).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListView {
    /// The sort key (0 to 5, [`super::sort_by`]).
    pub key: u8,
    /// Whether it sorts descending.
    pub descending: bool,
    /// The size kept, 0 for every one.
    pub filter: u32,
    /// The row at the top.
    pub top: u32,
}

impl Default for ListView {
    /// The list as built.
    fn default() -> Self {
        Self {
            key: BUILT_KEY,
            descending: false,
            filter: 0,
            top: 0,
        }
    }
}

/// The setup as the server tells it to this player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// The slots, each held or not.
    pub slots: [Option<Slot>; 8],
    /// The host's slot.
    pub host: u8,
    /// This player's.
    pub you: u8,
    /// The computers' records, by colour.
    pub computers: [Record; 8],
    /// The difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// The turn's duration (`turndur.txt`'s record).
    pub duration: u8,
    /// Whether the host's list is whole (its message 1025).
    pub listed: bool,
    /// The selected map: its place in the host's list as sent.
    pub selection: Option<u32>,
    /// How the host looks at its list.
    pub view: ListView,
    /// The host's panel.
    pub panel: Panel,
    /// Whether the host begins the game (its message 1045).
    pub beginning: bool,
    /// Whether it loads a saved game (its message 1024's load mode).
    pub load: bool,
}

impl Setup {
    /// Whether this player is the host.
    #[must_use]
    pub const fn hosts(&self) -> bool {
        self.host == self.you
    }

    /// The name of slot `slot`, empty for one not held.
    fn name(&self, slot: u8) -> &str {
        self.slots
            .get(usize::from(slot))
            .and_then(Option::as_ref)
            .map_or("", |s| s.name.as_str())
    }

    /// The colours of the slots.
    #[must_use]
    pub fn colours(&self) -> [Option<u8>; 8] {
        let colour = |slot: &Option<Slot>| slot.as_ref().and_then(|s| s.record.colour);
        self.slots.each_ref().map(colour)
    }

    /// What the advanced options read of it.
    fn seated(&self) -> Seated {
        let held = || (0u8..).zip(&self.slots).filter(|(_, s)| s.is_some());
        let slots = self.slots.iter().flatten();
        Seated {
            humans: slots.map(|s| (s.name.clone(), s.record)).collect(),
            slots: held().map(|(at, _)| at).collect(),
            mine: held().position(|(at, _)| at == self.you),
            host: self.hosts(),
            computers: self.computers,
            duration: self.duration,
        }
    }
}

/// Why a setup is told ([`Scenario::set_up`]), with the name of the slot it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    /// Another slot joined (GENRLTXT 526).
    Joined(String),
    /// A guest left (527).
    Left(String),
    /// The host left (527, then 529, or 471 for the new host).
    HostLeft(String),
    /// A change, Begin begun or ended, or this player's own arrival.
    Changed,
}

/// A change of a colour's record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Its town, none for Random (the hero Random with it).
    Town(Option<u8>),
    /// Its hero type, none for Random.
    Hero(Option<u8>),
    /// Its bonus.
    Bonus(Bonus),
    /// Its handicap (0 to 2).
    Handicap(u8),
}

/// What the screen asks of the server ([`Scenario::take_asks`]), in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// The host's list, whole, in its built order (each entry without its heroes): the selection
    /// goes.
    List(Vec<Entry>),
    /// The host's selection, the map's place in the list as sent, with its heroes; none over a
    /// list its filter emptied.
    Select(Option<u32>, Box<Heroes>),
    /// How the host looks at its list.
    View(ListView),
    /// The host's panel.
    Panel(Panel),
    /// The host's colours for the slots, all at once.
    Colours([Option<u8>; 8]),
    /// A change of a colour's record.
    Set(u8, Change),
    /// The host's difficulty and turn duration.
    Options(u8, u8),
    /// A chat line to the others (shown here already).
    Say(String),
    /// The chat's ping ([`Scenario::pinged`]).
    Ping,
    /// The host's Begin with the map's file.
    Begin(String),
    /// The host's selection in a load: the save's place in the list as sent, its file.
    Save(u32, String),
    /// The host's Load.
    Load,
}

/// Why the server refused Begin ([`Scenario::not_begun`]), or a load's save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotBegun {
    /// No map is selected (GENRLTXT 530).
    NoMap,
    /// The host has no colour (531).
    NoColour,
    /// Fewer than two slots have one (83).
    TooFew,
    /// Another reason, which the original has no text for.
    Other,
    /// A load's: the server has no such save any more.
    Gone,
    /// A load's: the save's game does not go on on the server.
    Unreadable,
}

impl Ask {
    /// Whether a later `ask` stands for this one too.
    const fn replaced(&self, ask: &Self) -> bool {
        matches!(
            (self, ask),
            (
                Self::Select(..) | Self::Save(..),
                Self::Select(..) | Self::Save(..)
            ) | (Self::View(_), Self::View(_))
                | (Self::Panel(_), Self::Panel(_))
                | (Self::Options(..), Self::Options(..))
        )
    }

    /// The ask kept until it is answered, without what only the server reads of it; none for one
    /// that changes nothing of the setup.
    fn kept(&self) -> Option<Self> {
        match self {
            Self::Say(_) | Self::Ping => None,
            Self::List(_) => Some(Self::List(Vec::new())),
            Self::Select(entry, _) => Some(Self::Select(*entry, Box::default())),
            Self::Save(entry, _) => Some(Self::Select(Some(*entry), Box::default())),
            Self::Begin(_) | Self::Load => Some(Self::Begin(String::new())),
            _ => Some(self.clone()),
        }
    }
}

/// A network game's part of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Network {
    /// What shows: `told` with `open` and `asks` done ([`Network::redo`]).
    setup: Setup,
    /// The setup as the server told it last.
    told: Setup,
    chat: Chat,
    /// This player's own maps two humans may play, in the built order: its list as the host.
    own: Vec<Entry>,
    /// The files of the host's list, in the order sent (a guest's: the place's own number).
    sent: Vec<String>,
    /// What the server was asked and has not answered, in order ([`Ask::kept`]).
    open: Vec<Ask>,
    /// What is asked since the asks were taken last.
    asks: Vec<Ask>,
    /// The selected map's heroes, as the host told them (a guest's).
    heroes: Heroes,
    /// The file of the map the options' rows were made over.
    rows: Option<String>,
    /// The new host's list is on its way (GENRLTXT 503 in its place).
    rereading: bool,
    /// The lines that came during the wait at Begin.
    kept: Vec<(String, ChatSound)>,
    /// The guests' wait at Begin, and when its creature stepped last.
    wait: Option<Wait>,
    stepped: Option<u32>,
}

impl Network {
    /// What shows made anew: the setup told last with everything asked done, in order, over the
    /// screen's maps `entries`.
    fn redo(&mut self, entries: &[Entry]) {
        let mut setup = self.told.clone();
        for ask in self.open.iter().chain(&self.asks) {
            judge::done(ask, &mut setup, (&self.sent, entries), &self.heroes);
        }
        self.setup = setup;
    }

    /// `ask` for the server, shown done until it answers.
    fn ask(&mut self, ask: Ask, entries: &[Entry]) {
        if self.asks.last().is_some_and(|a| a.replaced(&ask)) {
            self.asks.pop();
        }
        self.asks.push(ask);
        self.redo(entries);
    }

    /// The server's word: the setup `told` (none: as before) and what is still `open` of the asks
    /// taken. A new host's list is on its way until it is answered; the lines kept during the wait
    /// at Begin show once it is over.
    fn hear(&mut self, told: Option<Setup>, open: Vec<Ask>, entries: &[Entry]) {
        if let Some(told) = told {
            self.told = told;
        }
        self.open = open;
        self.redo(entries);
        let mut asked = self.open.iter().chain(&self.asks);
        self.rereading &= asked.any(|a| matches!(a, Ask::List(_)));
        if !self.setup.beginning {
            for (line, sound) in mem::take(&mut self.kept) {
                self.chat.add(line, sound);
            }
        }
    }

    /// Whether this player is a guest still without the host's list (+0x1834 clear).
    const fn waits(&self) -> bool {
        !self.setup.hosts() && !self.setup.listed
    }

    /// A line for the chat, kept while the host begins (MCL-Q117 (a)).
    fn tell(&mut self, line: String, sound: ChatSound) {
        if self.setup.beginning {
            self.kept.push((line, sound));
        } else {
            self.chat.add(line, sound);
        }
    }

    /// What a network game changes of item `id`'s state: hidden, disabled.
    fn state(&self, id: u16) -> [bool; 2] {
        /// The description's label, its text's item, the goals' texts and marks: not with the chat.
        const COVERED: [u16; 6] = [105, DESCRIPTION, VICTORY, LOSS, VICTORY_MARK, LOSS_MARK];
        let hidden = if self.chat.shown {
            COVERED.contains(&id)
        } else {
            self.chat.owns(id)
        };
        let of = |first: u16, count: u16| (first..first + count).contains(&id);
        let guest = !self.setup.hosts()
            && (matches!(id, BEGIN | LIST | ADVANCED | RANDOM)
                || DIFFICULTIES.contains(&id)
                || FILTERS.iter().any(|&(f, _)| f == id)
                || COLUMNS.iter().any(|&(c, _)| c == id)
                || of(advanced::FLAG, 8));
        [hidden, guest]
    }

    /// The two columns' names: the held slots of 0 to 3 and of 4 to 7, a line each.
    fn names(&self) -> [String; 2] {
        let column = |slots: &[Option<Slot>]| {
            let mut text = String::new();
            for slot in slots.iter().flatten() {
                text.push_str(&slot.name);
                text.push('\n');
            }
            text
        };
        let (left, right) = self.setup.slots.split_at(4);
        [column(left), column(right)]
    }
}

/// `text` with `name` and `said` in its places ([`NAMED`], [`SAID`]).
fn filled(text: &str, name: &str, said: &str) -> String {
    text.replace(NAMED, name).replace(SAID, said)
}

/// A guest's entry's file (the guests have none): its place in the host's list, in digits that
/// sort as the places do.
fn place(k: usize) -> String {
    alloc::format!("{k:06}")
}

impl Scenario {
    /// The screen of a network game `setup`, opened from the Multiplayer dialog's Host or Join (New
    /// Game's Multiplayer, `scenario_new` 0x4F0490) as [`Scenario::opened`] does: the host's over
    /// its own maps two humans may play, the kept one selected, which it asks the server to list
    /// and select at once; a guest's waiting for the host's. None without the chat's texts. Of the
    /// load mode's screen, its entries this player's saves of the server, it is a load's.
    #[must_use]
    pub fn opened_network(&self, hovers: Hovers, setup: Setup) -> Option<Self> {
        let texts = self.texts.chat.as_ref()?;
        let mut own = self.entries.clone();
        own.retain(|e| e.humans() >= 2);
        let entries = if setup.hosts() {
            own.clone()
        } else {
            Vec::new()
        };
        let mut opened = self.anew(hovers, entries);
        opened.dialog.items.extend(Chat::items(&texts.look));
        opened.advanced = opened.advanced.take().map(advanced::Advanced::networked);
        opened.network = Some(Box::new(Network {
            chat: Chat::new(texts.look.clone()),
            told: setup.clone(),
            setup,
            own,
            sent: Vec::new(),
            open: Vec::new(),
            asks: Vec::new(),
            heroes: Heroes::default(),
            rows: None,
            rereading: false,
            kept: Vec::new(),
            wait: None,
            stepped: None,
        }));
        if let Some(begin) = &self.loading {
            opened.set_load(begin.clone(), self.offset);
        }
        let mut opened = opened.selecting();
        if opened.guest() {
            opened.follow();
        } else {
            opened.list();
            opened.refreshed();
        }
        Some(opened)
    }

    /// Whether it is a network game's.
    #[must_use]
    pub const fn is_network(&self) -> bool {
        self.network.is_some()
    }

    /// Whether it is a network game's guest's.
    pub(super) fn guest(&self) -> bool {
        self.network.as_ref().is_some_and(|n| !n.setup.hosts())
    }

    /// The network game's setup as it shows: as told last with this player's own asks done.
    #[must_use]
    pub fn setup(&self) -> Option<&Setup> {
        self.network.as_ref().map(|n| &n.setup)
    }

    /// The chat's lines, the oldest first, those kept during the wait at Begin last. Play's chat
    /// starts without them: the original empties it as the screen ends (0x587C0C, E24 M8 T7e).
    #[must_use]
    pub fn chat_lines(&self) -> Vec<String> {
        let network = self.network.iter();
        network
            .flat_map(|n| n.chat.lines().iter().chain(n.kept.iter().map(|(l, _)| l)))
            .cloned()
            .collect()
    }

    /// The guests' wait at Begin's box, its creature drawn by the adapter (GENRLTXT 534;
    /// `network_wait_run` 0x556BA0's look): shown while the host begins.
    pub fn set_wait(&mut self, wait: Wait) {
        if let Some(network) = self.network.as_deref_mut() {
            network.wait = Some(wait);
        }
    }

    /// Whether a guest's wait at Begin holds the screen: every input dropped.
    pub(super) fn held_still(&self) -> bool {
        self.network
            .as_ref()
            .is_some_and(|n| n.setup.beginning && !n.setup.hosts())
    }

    /// The wait's box while it shows (under the original's box over the screen, if one is).
    fn waiting(&self) -> Option<&Wait> {
        let network = self.network.as_ref().filter(|_| self.held_still())?;
        network.wait.as_ref()
    }

    /// The clock at `ms`: the wait's creature a frame on each [`STEP`] (`network_wait_step`
    /// 0x554E10). Whether it stepped.
    pub fn tick(&mut self, ms: u32) -> bool {
        let waits = self.waiting().is_some();
        let Some(network) = self.network.as_deref_mut() else {
            return false;
        };
        if !waits {
            network.stepped = None;
            return false;
        }
        let due = network.stepped.is_none_or(|t| ms.wrapping_sub(t) >= STEP);
        if let (true, Some(wait)) = (due, network.wait.as_mut()) {
            network.stepped = Some(ms);
            let frame = wait.message.shown.frames.entry(CREATURE).or_default();
            *frame = (*frame + 1) % wait.frames.max(1);
        }
        due
    }

    /// What the screen asks of the server since the last time: the presses' asks, then what the
    /// host's screen shows and the others do not yet (its selection, its view of the list, its
    /// panel, its duration).
    pub fn take_asks(&mut self) -> Vec<Ask> {
        self.settle();
        let Some(network) = self.network.as_deref_mut() else {
            return Vec::new();
        };
        let asks = mem::take(&mut network.asks);
        network.open.extend(asks.iter().filter_map(Ask::kept));
        asks
    }

    /// The chat's samples since the last time ([`ChatSound`]).
    pub fn take_sounds(&mut self) -> Vec<ChatSound> {
        let network = self.network.as_deref_mut();
        network
            .map(|n| mem::take(&mut n.chat.sounds))
            .unwrap_or_default()
    }

    /// The host's own changes asked: the server's setup follows the screen.
    fn settle(&mut self) {
        let wanted = self.host_shows();
        let duration = self.duration();
        let heroes = self.entry().map(|e| e.heroes.clone());
        let save = self.entry().filter(|_| self.is_load());
        let save = save.map(|e| e.file.clone());
        let Some(network) = self.network.as_deref_mut() else {
            return;
        };
        let Some((selected, view, panel)) = wanted.filter(|_| !network.setup.beginning) else {
            return;
        };
        let asked = network.asks.len();
        if selected != network.setup.selection {
            let ask = match selected.zip(save) {
                Some((at, file)) => Ask::Save(at, file),
                None => Ask::Select(selected, Box::new(heroes.unwrap_or_default())),
            };
            network.ask(ask, &self.entries);
        }
        if view != network.setup.view {
            network.ask(Ask::View(view), &self.entries);
        }
        if panel != network.setup.panel {
            network.ask(Ask::Panel(panel), &self.entries);
        }
        // (A load's is its save's, whatever showed before.)
        let duration = duration.filter(|&d| d != network.setup.duration && !network.setup.load);
        if let Some(duration) = duration {
            let ask = Ask::Options(network.setup.difficulty, duration);
            network.ask(ask, &self.entries);
        }
        if network.asks.len() != asked {
            self.refreshed();
        }
    }

    /// What the host's screen shows of its list: the selected map's place in it as sent, how it
    /// looks at it and its panel; none on a guest's.
    fn host_shows(&self) -> Option<(Option<u32>, ListView, Panel)> {
        let network = self.network.as_ref().filter(|n| n.setup.hosts())?;
        let file = self.entry().map(|e| &e.file);
        let at = |file: &String| (0u32..).zip(&network.sent).find(|(_, f)| *f == file);
        let view = ListView {
            key: self.key,
            descending: self.descending,
            filter: self.filter,
            top: u32::try_from(self.top).unwrap_or(u32::MAX),
        };
        Some((file.and_then(at).map(|(k, _)| k), view, self.panel()))
    }

    /// The panel that shows.
    fn panel(&self) -> Panel {
        if self.showing {
            Panel::List
        } else if self.advanced_showing() {
            Panel::Options
        } else {
            Panel::None
        }
    }

    /// The host's list asked: its entries as they are, their places kept.
    fn list(&mut self) {
        let sent = self.entries.iter().map(|e| e.file.clone()).collect();
        let bare = |e: &Entry| Entry {
            heroes: Heroes::default(),
            ..e.clone()
        };
        let entries = self.entries.iter().map(bare).collect();
        if let Some(network) = self.network.as_deref_mut() {
            network.sent = sent;
            network.ask(Ask::List(entries), &self.entries);
        }
    }

    /// The setup told anew by the server, for `cause` (`scenario_network_message` 0x5887A0's
    /// 1014, 1015, 1026, 1027, 1031, 1032, 1038 to 1040, 1043 and 1045 at once); `open`: what was
    /// asked and is not answered yet, in order.
    pub fn set_up(&mut self, cause: Cause, setup: Setup, open: Vec<Ask>) -> Did {
        self.settle();
        let texts = self.texts.chat.clone();
        let (Some(network), Some(texts)) = (self.network.as_deref_mut(), texts) else {
            return Did::default();
        };
        let hosts = setup.hosts();
        let hosted = network.told.hosts();
        let left = |name: &str| filled(&texts.left, name, "");
        match &cause {
            Cause::Joined(name) => {
                network.tell(filled(&texts.joined, name, ""), ChatSound::Arrival);
            }
            Cause::Left(name) => network.tell(left(name), ChatSound::Leaving),
            Cause::HostLeft(name) => {
                network.tell(left(name), ChatSound::Leaving);
                let line = if hosts {
                    texts.now_host.clone()
                } else {
                    filled(&texts.new_host, setup.name(setup.host), "")
                };
                network.tell(line, ChatSound::System);
                // (What was asked goes with the selection it was asked on.)
                network.asks.clear();
                // (0x58B577: the guests' chat shown again.)
                if !hosts {
                    network.chat.show(true);
                }
            }
            Cause::Changed => {}
        }
        network.hear(Some(setup), open, &self.entries);
        if self.held_still() && matches!(self.over, Over::Help(_) | Over::Popup(_)) {
            self.over = Over::Nothing;
        }
        if hosts && !hosted {
            self.now_host();
        } else {
            self.follow();
        }
        Did::CHANGED
    }

    /// The host's list came or grew (its messages 1023 to 1030, or 1083's): `entries` (each file
    /// unused but a save's, by whose name it is listed) from the place `from` on, 0 a new one; `last`: it is whole (1025), the wait over.
    pub fn listing(&mut self, from: usize, entries: Vec<Entry>, last: bool) -> Did {
        let Some(network) = self.network.as_deref_mut().filter(|n| !n.setup.hosts()) else {
            return Did::default();
        };
        network.told.listed = last;
        network.sent.truncate(from);
        let sent = &network.sent;
        self.entries.retain(|e| sent.contains(&e.file));
        for entry in entries {
            // (A save's row shows its file's name.)
            let named = !entry.file.is_empty() && !network.sent.contains(&entry.file);
            let file = if entry.saved.is_some() && named {
                entry.file.clone()
            } else {
                place(network.sent.len())
            };
            network.sent.push(file.clone());
            self.entries.push(Entry { file, ..entry });
        }
        network.redo(&self.entries);
        // (Sorted by the next told setup's view.)
        self.key = u8::MAX;
        self.follow();
        Did::CHANGED
    }

    /// The server's own `entry` in the place `at` of a load's list as sent (its file as it was): the
    /// save the host selected, as the server keeps it.
    pub fn listed_anew(&mut self, at: usize, entry: &Entry) -> Did {
        let Some(network) = self.network.as_deref_mut() else {
            return Did::default();
        };
        let Some(file) = network.sent.get(at).cloned() else {
            return Did::default();
        };
        for listed in self.entries.iter_mut().chain(&mut network.own) {
            if listed.file == file {
                *listed = Entry {
                    file: file.clone(),
                    heroes: listed.heroes.clone(),
                    ..entry.clone()
                };
            }
        }
        network.redo(&self.entries);
        self.refreshed();
        Did::CHANGED
    }

    /// The selected map's heroes, from the host (a guest's), told before the setup that selects it.
    /// A load's from the server, its host's too: the host has a save's summary alone.
    pub fn offered(&mut self, heroes: Heroes) {
        if let Some(network) = self.network.as_deref_mut() {
            network.heroes = heroes;
        }
    }

    /// The server refused something asked: the screen as the setup says without it, with what is
    /// still `open` of the rest ([`Scenario::set_up`]'s).
    pub fn not_taken(&mut self, open: Vec<Ask>) -> Did {
        self.settle();
        let Some(network) = self.network.as_deref_mut() else {
            return Did::default();
        };
        network.hear(None, open, &self.entries);
        self.follow();
        Did::CHANGED
    }

    /// The server refused Begin, or the save a load's host selected: why in the original's box over the screen, the setup going on
    /// with what is still `open`.
    pub fn not_begun(&mut self, why: NotBegun, open: Vec<Ask>) -> Did {
        let did = self.not_taken(open);
        let message = match why {
            NotBegun::NoMap => self.texts.no_maps.clone(),
            NotBegun::NoColour => self.texts.unplaced.clone(),
            NotBegun::TooFew => self.texts.too_few.clone(),
            NotBegun::Other => self.texts.chat.as_ref().and_then(|c| c.refused.clone()),
            NotBegun::Gone | NotBegun::Unreadable => {
                let texts = self.texts.chat.as_ref();
                let at = usize::from(why == NotBegun::Unreadable);
                texts.and_then(|c| c.unloaded[at].clone())
            }
        };
        did.with(self.told(message))
    }

    /// The session lost (message 1076): GENRLTXT 329, whose OK ends the screen for the main menu
    /// (MCL-Q115 (b)).
    pub fn lost(&mut self) -> Did {
        let message = self.texts.chat.as_ref().and_then(|c| c.lost.clone());
        self.ends(message, Asked::Lost)
    }

    /// The game begun without this player, whose slot held no colour (`network_game_join`
    /// 0x589B20): GENRLTXT 525, whose OK ends the screen for New Game's menu.
    pub fn late(&mut self) -> Did {
        let message = self.texts.chat.as_ref().and_then(|c| c.late.clone());
        self.ends(message, Asked::Late)
    }

    /// `message` over the screen, its OK the screen's end; at once without it.
    fn ends(&mut self, message: Option<MessageBox>, asked: Asked) -> Did {
        match message {
            Some(message) => self.notice(message, asked),
            None => Did {
                ended: asked.ended(),
                ..Did::default()
            },
        }
    }

    /// The player `name` said `text` (message 1004).
    pub fn said(&mut self, name: &str, text: &str) -> Did {
        let (Some(network), Some(texts)) = (self.network.as_deref_mut(), &self.texts.chat) else {
            return Did::default();
        };
        network.tell(filled(&texts.line, name, text), ChatSound::Line);
        Did::CHANGED
    }

    /// The server refused a line of this player's, whose own chat shows it as said (E24 M8, the
    /// second look; the original's machines pass every line on): so told.
    pub fn unsaid(&mut self) -> Did {
        let (Some(network), Some(texts)) = (self.network.as_deref_mut(), &self.texts.chat) else {
            return Did::default();
        };
        network.tell(texts.unsaid.clone(), ChatSound::System);
        Did::CHANGED
    }

    /// The ping's answer after `ms` (`scenario_ping_received` 0x589510: a player's line of the
    /// machine that answered; here the server did, so under a word for it: MCL-Q131 (b)).
    pub fn pinged(&mut self, ms: u32) -> Did {
        let answer = (self.texts.chat.as_ref()).map(|t| {
            (
                t.server.clone(),
                filled(&t.ping, "", &alloc::format!("{ms}")),
            )
        });
        answer.map_or_else(Did::default, |(server, answer)| self.said(&server, &answer))
    }

    /// This player is the host now (`scenario_list_reread` 0x58B120): its own maps listed, the
    /// first selected, the list shown.
    fn now_host(&mut self) {
        let Some(network) = self.network.as_deref_mut() else {
            return;
        };
        network.rereading = true;
        self.entries = network.own.clone();
        self.filter = 0;
        self.sort_list(BUILT_KEY, false);
        self.key = BUILT_KEY;
        self.descending = false;
        self.select();
        self.show_panel(Panel::List);
        self.list();
        self.refreshed();
        if self.is_load() {
            self.no_saves();
        }
    }

    /// The screen's list, its selection and its panel as the setup says, then the rest
    /// ([`Scenario::refreshed`]): a guest's; the host's where it shows otherwise, once the server
    /// refused it something.
    fn follow(&mut self) {
        let Some(network) = self.network.as_deref() else {
            return;
        };
        let setup = &network.setup;
        if self.host_shows() == Some((setup.selection, setup.view, setup.panel)) {
            return self.refreshed();
        }
        let waits = network.waits();
        let view = setup.view;
        let selected = (setup.selection)
            .and_then(|s| usize::try_from(s).ok())
            .and_then(|s| network.sent.get(s))
            .filter(|_| !waits)
            .cloned();
        let panel = if waits { Panel::None } else { setup.panel };
        // (The host's first showing brings its page to the kept map: [`Scenario::finish`].)
        self.built |= !setup.hosts();
        let now = (self.key, self.descending, self.filter);
        if now != (view.key, view.descending, view.filter) {
            (self.key, self.descending, self.filter) = (view.key, view.descending, view.filter);
            sort_by(&mut self.entries, view.key, view.descending, self.bugs);
            self.relist();
        }
        let before = self.entry().map(|e| e.file.clone());
        let row = selected.and_then(|file| self.listed().position(|e| e.file == file));
        self.selected = row;
        let rows = usize::from(self.look.rows);
        let last = self.listed.len().saturating_sub(rows);
        self.top = usize::try_from(view.top).unwrap_or(last).min(last);
        self.bar.set_ticks(self.ticks());
        self.set_bar();
        if self.entry().map(|e| &e.file) != before.as_ref() || row.is_none() {
            self.select();
        }
        self.show_panel(panel);
        self.refreshed();
    }

    /// The panel `panel` shown, another hidden.
    fn show_panel(&mut self, panel: Panel) {
        match (self.panel(), panel) {
            (now, wanted) if now == wanted => {}
            (_, Panel::List) | (Panel::List, Panel::None | Panel::Random) => {
                self.toggle_list(false);
            }
            (_, Panel::Options) | (Panel::Options, _) => {
                self.toggle_advanced();
            }
            _ => {}
        }
    }

    /// The rows, the difficulty, the duration and the flags as the setup says.
    fn refreshed(&mut self) {
        let Some(network) = self.network.as_deref() else {
            return;
        };
        let seated = network.setup.seated();
        self.difficulty = network.setup.difficulty;
        self.chosen = true;
        let selected = self.selected.and_then(|row| self.listed.get(row).copied());
        if let Some(entry) = selected
            .filter(|_| !network.setup.hosts() || network.setup.load)
            .and_then(|at| self.entries.get_mut(at))
        {
            entry.heroes.clone_from(&network.heroes);
        }
        if let Some(advanced) = self.advanced.as_mut() {
            advanced.told(&seated);
        }
        let map = self.players();
        let file = self.options_entry().map(|e| e.file.clone());
        let (dialog, shown) = (&mut self.dialog, &mut self.shown);
        if let (Some(network), Some(advanced)) = (
            self.network.as_deref_mut(),
            self.advanced.as_mut().filter(|a| a.showing()),
        ) {
            if network.rows == file {
                advanced.redrawn(&map, shown);
            } else {
                advanced.show(&map, dialog, shown);
                network.rows = file;
            }
        }
        self.show();
        self.whole();
    }

    /// The click of item `id` in a network game, none where the single screen's own is right.
    pub(super) fn network_click(&mut self, id: u16) -> Option<Did> {
        // (What the host's screen shows by now is asked before the press's own.)
        self.settle();
        let taken = self.state(id);
        let network = self.network.as_deref_mut()?;
        if id == BACK {
            return None;
        }
        // Gone since its press, or not the guest's: nothing.
        if taken.hidden || taken.disabled {
            return Some(Did::default());
        }
        if id == CHAT {
            // (+0x186C: nothing while the host's list comes.)
            let waits = network.waits();
            if !waits {
                let shown = !network.chat.shown;
                network.chat.show(shown);
                self.whole();
            }
            return Some(Did::CHANGED);
        }
        // The host's Begin holds everything else.
        if network.setup.beginning {
            return Some(Did::default());
        }
        if let Some(k) = DIFFICULTIES.iter().position(|&d| d == id) {
            let ask = Ask::Options(u8::try_from(k).unwrap_or(1), network.setup.duration);
            network.ask(ask, &self.entries);
            self.refreshed();
            return Some(Did::CHANGED);
        }
        // (`random_map_toggle` 0x57FEB0 returns at once in a load; its caller redraws all.)
        if id == RANDOM && self.is_load() {
            self.whole();
            return Some(Did::CHANGED);
        }
        // stub: MCL-STUB-50
        if id == RANDOM {
            let message = self.texts.random_stub.clone();
            return Some(self.told(message));
        }
        advanced::owns_row(id).then(|| {
            self.row_asked(id);
            Did::CHANGED
        })
    }

    /// The click of an advanced option's `id` asked: what it changes of the setup shown, which
    /// shows it at once.
    fn row_asked(&mut self, id: u16) {
        let map = self.players();
        let Some(network) = self.network.as_deref_mut() else {
            return;
        };
        let seated = network.setup.seated();
        let Some(tried) = (self.advanced.as_mut()).and_then(|a| a.tried(id, &map, &seated)) else {
            return;
        };
        let colours = network.setup.colours();
        let mut wanted = colours;
        for (slot, colour) in tried.colours {
            wanted[usize::from(slot & 7)] = colour;
        }
        if wanted != colours {
            network.ask(Ask::Colours(wanted), &self.entries);
        }
        for (colour, change) in tried.changes {
            network.ask(Ask::Set(colour, change), &self.entries);
        }
        self.refreshed();
    }

    /// Begin (186) of a network game's host (`scenario_begin_tail` 0x58BFC0): the original's
    /// refusals, else asked, once; a load's Load, whose host needs no colour (531 is a new game's).
    /// None in another game; a guest's never comes here
    /// ([`Scenario::network_click`]).
    pub(super) fn network_begin(&mut self) -> Option<Did> {
        self.settle();
        let file = self.entry().map(|e| e.file.clone());
        let network = self.network.as_deref_mut()?;
        if network.setup.beginning {
            return Some(Did::default());
        }
        let colours = network.setup.colours();
        let held = colours.iter().flatten().count();
        let Some(file) = file else {
            let message = self.texts.no_maps.clone();
            return Some(self.told(message));
        };
        let load = network.setup.load;
        let refusal = if !load && colours[usize::from(network.setup.you & 7)].is_none() {
            Some(Refusal::Unplaced)
        } else {
            (held < 2).then_some(Refusal::TooFew)
        };
        let message = match refusal {
            Some(Refusal::Unplaced) => self.texts.unplaced.clone(),
            Some(Refusal::TooFew) => self.texts.too_few.clone(),
            None => {
                let ask = if load { Ask::Load } else { Ask::Begin(file) };
                network.ask(ask, &self.entries);
                return Some(Did::default());
            }
        };
        Some(self.told(message))
    }

    /// The left button pressed at `point` in a network game, none where the single screen's own
    /// press is right: nothing while a guest waits at Begin or the host begins (but for Back), on
    /// the chat's bar the bar, on the list's bar and rows nothing for a guest.
    pub(super) fn network_press(&mut self, point: [i32; 2]) -> Option<Did> {
        if self.held_still() {
            return Some(Did::default());
        }
        let inside = self.inside(point);
        let on_list = self.showing && (self.bar.contains(inside) || self.row_at(point).is_some());
        let id = self.item_at(point);
        let guest = self.guest();
        let network = self.network.as_deref_mut()?;
        if network.chat.bar_at(inside).is_some() {
            network.chat.bar(|bar| bar.press(inside));
            return Some(Did::CHANGED);
        }
        let still = network.setup.beginning && id != Some(BACK) && id != Some(CHAT);
        (still || (guest && on_list)).then(Did::default)
    }

    /// The mouse moved to `point` or let go (none) while it holds the chat's bar; none when it
    /// does not.
    pub(super) fn chat_bar(&mut self, point: Option<[i32; 2]>) -> Option<Did> {
        let inside = point.map(|p| self.inside(p));
        let network = self.network.as_deref_mut().filter(|n| n.chat.held())?;
        network.chat.bar(|bar| match inside {
            Some(inside) => bar.moved(inside),
            None => bar.release(),
        });
        Some(Did::CHANGED)
    }

    /// The mouse wheel turned by `notches` at `point`, back above 0: the chat's lines scroll under
    /// it, in the client's profile alone (E24 M8 T7e), with nothing open over the screen.
    pub fn wheel(&mut self, point: [i32; 2], notches: i32) -> Did {
        let (inside, bugs) = (self.inside(point), self.bugs);
        let free = matches!(self.over, Over::Nothing) && !self.held_still();
        let font = self.texts.description_font.as_ref();
        let network = self.network.as_deref_mut();
        let chat = network.map(|n| &mut n.chat).filter(|chat| {
            let on = chat.lines_at(inside) && !chat.held();
            on && free && bugs == Bugs::Fixed
        });
        Did {
            changed: chat.is_some_and(|chat| chat.wheel(notches, font, bugs)),
            ..Did::default()
        }
    }

    /// Whether the mouse holds the chat's bar.
    pub(super) fn chat_held(&self) -> bool {
        self.network.as_ref().is_some_and(|n| n.chat.held())
    }

    /// The chat's bar's id at `inside` (from the dialog's corner), for its right press.
    pub(super) fn chat_bar_at(&self, inside: [i32; 2]) -> Option<u16> {
        self.network.as_ref()?.chat.bar_at(inside)
    }

    /// Whether the chat shows in the description's place, its edit with the focus.
    pub(super) fn chatting(&self) -> bool {
        self.network.as_ref().is_some_and(|n| n.chat.shown)
    }

    /// A key down for the chat's edit (it has the focus while the chat shows): none, not the
    /// edit's.
    pub(super) fn chat_key(&mut self, scan: Option<Scan>, command: Option<Command>) -> Option<Did> {
        let bugs = self.bugs;
        let texts = self.texts.chat.clone()?;
        let network = self.network.as_deref_mut().filter(|n| n.chat.shown)?;
        let line = match network.chat.key(bugs, scan, command) {
            Typed::Passed => return None,
            Typed::Taken => return Some(Did::CHANGED),
            Typed::Line(line) => line,
        };
        // `scenario_chat_line` 0x57CC00: the word that pings, its case ignored, is no line.
        if line.eq_ignore_ascii_case(&texts.ping_word) {
            network.ask(Ask::Ping, &self.entries);
        } else {
            let name = String::from(network.setup.name(network.setup.you));
            network
                .chat
                .add(filled(&texts.line, &name, &line), ChatSound::Line);
            network.ask(Ask::Say(line), &self.entries);
        }
        Some(Did::CHANGED)
    }

    /// A character typed (the client's profile) into the chat's edit while the chat shows.
    pub(super) fn chat_typed(&mut self, c: char) -> Option<bool> {
        let network = self.network.as_deref_mut().filter(|n| n.chat.shown)?;
        Some(network.chat.edit.typed(c))
    }

    /// Item `id`'s state as the screen shows it: a network game's changes among it.
    pub(super) fn state(&self, id: u16) -> State {
        let state = self.shown.state(id);
        let [hidden, disabled] = self
            .network
            .as_ref()
            .map_or([false; 2], |network| network.state(id));
        State {
            hidden: state.hidden || hidden,
            disabled: state.disabled || disabled,
            ..state
        }
    }

    /// What the dialog's items show in a network game: the states ([`Scenario::state`]) and the
    /// chat's texts.
    pub(super) fn network_shown(&self) -> Option<Shown> {
        let (network, texts) = self.network.as_ref().zip(self.texts.chat.as_ref())?;
        let mut shown = self.shown.clone();
        for item in &self.dialog.items {
            shown.states.insert(item.id(), self.state(item.id()));
        }
        let font = (self.texts.description_font.as_ref(), self.bugs);
        let names = network.names();
        network.chat.texts(&mut shown, &texts.switch, names, font);
        Some(shown)
    }

    /// What a network game draws after the dialog's items: the chat's edit and bar, the wait for
    /// the host's list, the new host's own.
    pub(super) fn network_draws(&self, draws: &mut Vec<Draw>) {
        let (Some(network), Some(texts)) = (&self.network, &self.texts.chat) else {
            return;
        };
        network.chat.place(self.dialog.place, draws);
        let told = |label, text: &str| Chat::told(label, &self.dialog, text);
        if network.waits() {
            draws.push(told(&texts.look.waiting, &texts.waiting));
        }
        if self.rereading() {
            draws.push(told(&texts.look.rereading, &texts.rereading));
        }
    }

    /// Whether the new host's list is still on its way to the server, GENRLTXT 503 in the rows'
    /// place.
    pub(super) fn rereading(&self) -> bool {
        self.showing && self.network.as_ref().is_some_and(|n| n.rereading)
    }

    /// The guests' wait's box over the screen, none while it does not show.
    pub(super) fn wait_draws(&self, players: &str) -> Option<Vec<Draw>> {
        if matches!(self.over, Over::Notice(_)) {
            return None;
        }
        let MessageBox { dialog, shown } = &self.waiting()?.message;
        Some(dialog.draws(shown, players))
    }

    /// `dialog` less what a network game hides or disables.
    pub(super) fn network_dialog(&self, mut dialog: Dialog) -> Dialog {
        if self.network.is_some() {
            dialog.items.retain(|i| {
                let state = self.state(i.id());
                !state.hidden && !state.disabled
            });
        }
        dialog
    }

    /// Whether the list's keys do nothing: a guest's, or the host's while it begins.
    pub(super) fn list_still(&self) -> bool {
        self.network
            .as_ref()
            .is_some_and(|n| !n.setup.hosts() || n.setup.beginning)
    }
}

impl Asked {
    /// How the screen ends as its box closes, if it does.
    pub(super) const fn ended(self) -> Option<Ended> {
        match self {
            Self::Lost => Some(Ended::Disconnected),
            Self::Late => Some(Ended::Scenario(false)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
