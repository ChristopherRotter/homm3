//! The network scenario screen on its connection (E24 M8 T7d, `docs/epics/E24-design-m8.md` §8.47,
//! *provisional*): the pure screen (`h3_view::shell::scenario`, a network game's) over the game in
//! setup the Multiplayer dialog's stage 2 entered ([`Entered`]).
//!
//! **A pass** ([`Room::pass`], each turn of the window's loop, never waiting): what the screen asks
//! goes to the link, what came of the server goes to the screen, and what the screen then asks (a
//! new host's own list) goes too. The screen shows the server's state with its own presses done
//! already (E24 M8 T7e, §8.52); the link paces the requests and says which are still unanswered
//! ([`Link::unanswered`]).
//!
//! - **The host's list** is the single screen's (its maps read at the shell's start), sent as
//!   summaries; the selected map's heroes go with the selection; its file is read as Begin sends it.
//! - **A load's** (E24 M8, design-m8 §8.63): the host's list is its saves of the server's games
//!   ([`Room::list_saves`], read as the screen opens), each sent as its file tells it; the selected one
//!   named to the server with its key, which gives its own summary in the entry's place. A save the
//!   server has no more, or cannot go on with, is said in a box.
//! - **Begin** ([`Passed::begun`]): the server seated this player, the link's seat goes to play
//!   with the setup's names and the lines of the wait ([`Room::seat`], `super::begin`: T7e). While
//!   the host's file goes up ([`Room::sending`]) the shell shows its loading screen.
//! - **The end:** Back drops the room, and the connection with it; the session lost shows the
//!   original's box, then the main menu (MCL-Q115 (b)); the game begun without this player's colour
//!   its box, then New Game's menu.

use std::fs;
use std::path::Path;

use h3_map_client::connect::Taken;
use h3_map_client::leaving::Seats;
use h3_map_client::setup::{
    self as link, Event, GoodbyeReason, Link, MapSummary, Refusal, Request, SetupCause,
    SetupChoice, SetupHeroes, SetupLook, SetupView,
};
use h3_ui::text::{Args, Catalogue};
use h3_view::message::MessageBox;
use h3_view::shell::menu::Hovers;
use h3_view::shell::scenario::{
    Ask, Cause, Change, ChatLook, ChatSound, ChatTexts, Entry, ListView, NAMED, NotBegun, Panel,
    SAID, Scenario, Setup, Slot,
};

use super::Entered;
use crate::save::kept::{self, Filed};

/// The pieces of the loading screen's twenty that the host's file fills (*provisional*).
const FILE: u8 = 10;

/// What a pass left the window to do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// The screen shows something new.
    pub changed: bool,
    /// The chat's samples to play, each unless the chat's last still plays.
    pub sounds: Vec<ChatSound>,
    /// The game began and this player is seated: the link holds the seat.
    pub begun: bool,
    /// Lines for standard error.
    pub notes: Vec<String>,
}

/// What the screen asks, taken by the connection (a test's stand-in beside [`Link`]).
trait Wire {
    fn send_list(&mut self, entries: Vec<MapSummary>);
    fn select(&mut self, entry: Option<u32>, heroes: SetupHeroes);
    fn show_list(&mut self, look: SetupLook);
    fn show_panel(&mut self, panel: u8);
    fn give_colours(&mut self, colours: [Option<u8>; 8]);
    fn set(&mut self, colour: u8, choice: SetupChoice);
    fn set_options(&mut self, difficulty: u8, duration: u8);
    fn say(&mut self, text: &str) -> Result<(), String>;
    fn ping(&mut self);
    fn begin(&mut self, file: Vec<u8>);
    fn select_save(&mut self, entry: u32, save: &str, key: &str);
    fn load(&mut self);
    /// What was asked and is not answered yet, in order.
    fn open(&self) -> Vec<Ask>;
}

impl Wire for Link {
    fn send_list(&mut self, entries: Vec<MapSummary>) {
        Self::send_list(self, entries);
    }
    fn select(&mut self, entry: Option<u32>, heroes: SetupHeroes) {
        Self::select(self, entry, heroes);
    }
    fn show_list(&mut self, look: SetupLook) {
        Self::show_list(self, look);
    }
    fn show_panel(&mut self, panel: u8) {
        Self::show_panel(self, panel);
    }
    fn give_colours(&mut self, colours: [Option<u8>; 8]) {
        Self::give_colours(self, colours);
    }
    fn set(&mut self, colour: u8, choice: SetupChoice) {
        Self::set(self, colour, choice);
    }
    fn set_options(&mut self, difficulty: u8, duration: u8) {
        Self::set_options(self, difficulty, duration);
    }
    fn say(&mut self, text: &str) -> Result<(), String> {
        Self::say(self, text)
    }
    fn ping(&mut self) {
        Self::ping(self);
    }
    fn begin(&mut self, file: Vec<u8>) {
        Self::begin(self, file);
    }
    fn select_save(&mut self, entry: u32, save: &str, key: &str) {
        Self::select_save(self, entry, save, key);
    }
    fn load(&mut self) {
        Self::load(self);
    }
    fn open(&self) -> Vec<Ask> {
        self.unanswered().filter_map(ask_of).collect()
    }
}

/// What the link knows of the game in setup (a test's beside [`Link`]'s).
#[derive(Clone, Copy)]
struct Told<'a> {
    view: Option<&'a SetupView>,
    list: &'a [MapSummary],
    listed: bool,
    heroes: &'a SetupHeroes,
    /// What was asked and is not answered yet, in order.
    open: &'a [Ask],
}

impl<'a> Told<'a> {
    fn of(link: &'a Link, open: &'a [Ask]) -> Self {
        Self {
            view: link.view(),
            list: link.list(),
            listed: link.listed(),
            heroes: link.heroes(),
            open,
        }
    }
}

/// The game in setup the network scenario screen shows, on its connection.
#[derive(Debug)]
pub struct Room {
    entered: Entered,
    /// The link is over, or its seat waits: nothing more comes.
    over: bool,
    /// The other slots' lines that came during the wait at Begin (MCL-Q117 (a)): play's chat opens
    /// with them if the game begins, else the screen shows them.
    said: Vec<(u8, String)>,
    /// A load's: this player's saves of the server's games.
    saves: Vec<Filed>,
}

impl Room {
    /// The room of the game `entered`.
    #[must_use]
    pub const fn new(entered: Entered) -> Self {
        Self {
            entered,
            over: false,
            said: Vec::new(),
            saves: Vec::new(),
        }
    }

    /// Whether the game in setup loads a saved one: its host's mode, whatever menu this player came
    /// from.
    #[must_use]
    pub fn loads(&self) -> bool {
        self.entered.link.view().is_some_and(|view| view.load)
    }

    /// This player's saves of the server's games in the folder `games`, read now, for the list it
    /// shows as a load's host ([`kept::of_server`]; the servers' keys in the file `pins`). What does
    /// not read is told on standard error.
    pub fn list_saves(&mut self, games: &Path, pins: &Path) -> Vec<Entry> {
        let (saves, unread) = kept::of_server(games, &self.entered.address, pins);
        crate::shell::tell_unread(&unread);
        self.saves = saves;
        let entry = |filed: &Filed| kept::entry(filed.file.clone(), &filed.kept);
        self.saves.iter().map(entry).collect()
    }

    /// The screen of the game as it is now, opened from the shell's of a new game or, a load's, of its
    /// load mode (its maps or this player's saves in it); none without the server's state or the
    /// screen's texts.
    #[must_use]
    pub fn open(&self, (new, load): (&Scenario, &Scenario), hovers: Hovers) -> Option<Scenario> {
        let link = &self.entered.link;
        let single = if self.loads() { load } else { new };
        // (The list comes as events: a guest waits until its last piece is taken.)
        single.opened_network(hovers, setup(link.view()?, link.is_host() && link.listed()))
    }

    /// The pieces of the loading screen's bar the host's file has earned while the game begins (E24
    /// M8 T7e): one from the press on, [`FILE`] more as its bytes go; none for a guest or outside
    /// Begin.
    #[must_use]
    pub fn sending(&self) -> Option<u8> {
        let link = &self.entered.link;
        let begins = link.view().is_some_and(|v| v.beginning);
        // (From the press on; the file whole up: the server reads it.)
        let sent = link.uploaded().or_else(|| begins.then_some((1, 1)));
        let sent = sent.filter(|_| !self.over && link.is_host());
        sent.map(|(gone, size)| 1 + pieces(gone, size))
    }

    /// The seat of the game begun, for play, its rules compiled of `packs`, its token kept beside
    /// the file `pins` (E24 M8 T8b).
    #[must_use]
    pub fn seat(mut self, packs: &Path, pins: &Path) -> Option<Taken> {
        let seats = Seats::beside(pins);
        let kept = (packs, seats, self.entered.player.as_str());
        Taken::begun(&mut self.entered.link, &self.said, kept)
    }

    /// A turn of the window's loop: the module's docs. `install` holds the maps' files.
    pub fn pass(&mut self, screen: &mut Scenario, install: &Path) -> Passed {
        let mut passed = Passed::default();
        if self.over {
            return passed;
        }
        let maps = |file: &str| {
            let path = crate::begin::map_path(install, file);
            fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let files = (&maps as &Maps<'_>, self.saves.as_slice());
        asked(screen, &mut self.entered.link, files, &mut passed);
        let events = self.entered.poll();
        let open = Wire::open(&self.entered.link);
        for event in events {
            let link = Told::of(&self.entered.link, &open);
            waited(&event, link.view, screen, &mut self.said);
            self.over |= heard(&event, link, screen, &mut passed);
        }
        if !self.over {
            asked(screen, &mut self.entered.link, files, &mut passed);
        }
        passed.sounds = screen.take_sounds();
        passed
    }
}

/// The pieces of the loading screen's bar for a file of `size` bytes with `gone` of them gone.
fn pieces(gone: usize, size: usize) -> u8 {
    let earned = gone.saturating_mul(usize::from(FILE)) / size.max(1);
    u8::try_from(earned).map_or(FILE, |n| n.min(FILE))
}

/// How a map's file is read.
type Maps<'m> = dyn Fn(&str) -> Result<Vec<u8>, String> + 'm;

/// What `screen` asks sent on `wire`, Begin with the file `maps` reads, a load's list and selection
/// as the `saves` tell them.
fn asked(
    screen: &mut Scenario,
    wire: &mut impl Wire,
    (maps, saves): (&Maps<'_>, &[Filed]),
    passed: &mut Passed,
) {
    let asks = screen.take_asks();
    // (What is asked shows already.)
    passed.changed |= !asks.is_empty();
    for ask in asks {
        if let Ask::Begin(file) = &ask {
            match maps(file) {
                Ok(bytes) => wire.begin(bytes),
                Err(why) => {
                    passed.notes.push(why);
                    screen.not_begun(NotBegun::Other, wire.open());
                    passed.changed = true;
                }
            }
        } else {
            passed.notes.extend(send(ask, wire, saves).err());
        }
    }
}

/// `ask` on `wire`, but for Begin, which goes with its file ([`asked`]).
fn send(ask: Ask, wire: &mut impl Wire, saves: &[Filed]) -> Result<(), String> {
    let filed = |file: &str| saves.iter().find(|filed| filed.file == file);
    match ask {
        Ask::List(entries) => {
            let summary = |entry: &Entry| match filed(&entry.file) {
                Some(filed) => filed.kept.summary.clone(),
                None => link::summary(entry),
            };
            wire.send_list(entries.iter().map(summary).collect());
        }
        Ask::Save(at, file) => {
            let filed = filed(&file).ok_or_else(|| format!("{file}: no save listed"))?;
            wire.select_save(at, &filed.kept.save, &filed.kept.key);
        }
        Ask::Load => wire.load(),
        Ask::Select(entry, heroes) => wire.select(entry, link::heroes(&heroes)),
        Ask::View(view) => wire.show_list(SetupLook {
            key: view.key,
            descending: view.descending,
            size: view.filter,
            top: view.top,
        }),
        Ask::Panel(panel) => wire.show_panel(match panel {
            Panel::None => 0,
            Panel::List => 1,
            Panel::Options => 2,
            Panel::Random => 3,
        }),
        Ask::Colours(colours) => wire.give_colours(colours),
        Ask::Set(colour, change) => wire.set(
            colour,
            match change {
                Change::Town(town) => SetupChoice::Town(town),
                Change::Hero(hero) => SetupChoice::Hero(hero),
                Change::Bonus(bonus) => SetupChoice::Bonus(link::bonus(bonus)),
                Change::Handicap(handicap) => SetupChoice::Handicap(handicap),
            },
        ),
        Ask::Options(difficulty, duration) => wire.set_options(difficulty, duration),
        Ask::Say(line) => return wire.say(&line),
        Ask::Ping => wire.ping(),
        Ask::Begin(_) => {}
    }
    Ok(())
}

/// `request` as the screen asked it, without what only the server reads of it; none for one of the
/// lobby's or a line.
fn ask_of(request: Request) -> Option<Ask> {
    Some(match request {
        Request::Maps => Ask::List(Vec::new()),
        Request::Select(entry) => Ask::Select(entry, Box::default()),
        Request::Colours(colours) => Ask::Colours(colours),
        Request::Look(look) => Ask::View(shown_look(look)),
        Request::Set { colour, choice } => Ask::Set(
            colour,
            match choice {
                SetupChoice::Town(town) => Change::Town(town),
                SetupChoice::Hero(hero) => Change::Hero(hero),
                SetupChoice::Bonus(bonus) => Change::Bonus(link::shown_bonus(bonus)),
                SetupChoice::Handicap(handicap) => Change::Handicap(handicap),
            },
        ),
        Request::Options {
            difficulty,
            duration,
        } => Ask::Options(difficulty, duration),
        Request::Panel(panel) => Ask::Panel(shown_panel(panel)),
        Request::Begin => Ask::Begin(String::new()),
        Request::List | Request::Open | Request::Join(_) | Request::Say => return None,
    })
}

/// The lines `said` of the wait at Begin as `event` leaves them, `screen` before it and `view` the
/// setup now: another line kept while the game begins, none once the setup goes on (the screen
/// shows them then).
fn waited(
    event: &Event,
    view: Option<&SetupView>,
    screen: &Scenario,
    said: &mut Vec<(u8, String)>,
) {
    let waits = screen.setup().is_some_and(|setup| setup.beginning);
    match event {
        Event::Said { slot, text, .. } if waits => said.push((*slot, text.clone())),
        Event::State { .. } if view.is_some_and(|view| !view.beginning) => said.clear(),
        _ => {}
    }
}

/// `event` shown on `screen` as the link knows the game (`known`); whether nothing more comes after it.
fn heard(event: &Event, known: Told<'_>, screen: &mut Scenario, passed: &mut Passed) -> bool {
    let told = |cause, screen: &mut Scenario| {
        known.view.is_some_and(|view| {
            let setup = setup(view, known.listed);
            screen.set_up(cause, setup, known.open.to_vec()).changed
        })
    };
    passed.changed |= match event {
        // The dial and the lobby's, over before the room.
        Event::Welcomed(_) | Event::Listed | Event::Left => false,
        Event::Opened(_) | Event::Joined(_) | Event::Beginning => told(Cause::Changed, screen),
        Event::State { cause, name } => {
            let name = name.clone().unwrap_or_default();
            let cause = match cause {
                SetupCause::Joined { .. } => Cause::Joined(name),
                SetupCause::Left { .. } => Cause::Left(name),
                SetupCause::HostLeft { .. } => Cause::HostLeft(name),
                SetupCause::Opened {} | SetupCause::Changed {} | SetupCause::Beginning {} => {
                    Cause::Changed
                }
            };
            told(cause, screen)
        }
        Event::List(from) => {
            let pieces = known.list.get(*from..).unwrap_or_default();
            let entries = pieces.iter().map(link::entry).collect();
            screen.listing(*from, entries, known.listed).changed
        }
        Event::Entry(at) => match known.list.get(*at).map(link::entry) {
            Some(entry) => screen.listed_anew(*at, &entry).changed,
            None => false,
        },
        Event::Heroes => {
            screen.offered(link::shown_heroes(known.heroes));
            false
        }
        Event::Said { name, text, .. } => screen.said(name, text).changed,
        Event::Pinged(ms) => screen.pinged(*ms).changed,
        Event::Refused { request, reason } => {
            let what = request.map_or_else(|| "a request".to_owned(), |r| format!("{r:?}"));
            passed.notes.push(format!("{what} refused: {reason:?}"));
            let open = known.open.to_vec();
            match request {
                Some(Request::Say) => screen.unsaid().changed,
                Some(Request::Begin) => screen.not_begun(not_begun(*reason), open).changed,
                Some(Request::Select(_)) if not_begun(*reason) != NotBegun::Other => {
                    screen.not_begun(not_begun(*reason), open).changed
                }
                _ => screen.not_taken(open).changed,
            }
        }
        Event::Seated { game, player, .. } => {
            let line = format!("game {game} began, seated as player {player}");
            passed.notes.push(line);
            passed.begun = true;
            return true;
        }
        Event::Goodbye(GoodbyeReason::NoColour) => {
            screen.late();
            passed.changed = true;
            return true;
        }
        Event::Goodbye(reason) => {
            passed
                .notes
                .push(format!("the server's goodbye: {reason:?}"));
            screen.lost();
            passed.changed = true;
            return true;
        }
        Event::Lost(why) => {
            passed.notes.push(why.clone());
            screen.lost();
            passed.changed = true;
            return true;
        }
    };
    false
}

/// The server's refusal of Begin as the original's box says it.
const fn not_begun(reason: Refusal) -> NotBegun {
    match reason {
        Refusal::NoSelection => NotBegun::NoMap,
        Refusal::NoColour => NotBegun::NoColour,
        Refusal::TooFewPlayers => NotBegun::TooFew,
        Refusal::NoSuchSave => NotBegun::Gone,
        Refusal::SaveUnreadable => NotBegun::Unreadable,
        _ => NotBegun::Other,
    }
}

/// The server's `view` as the screen's setup, its list whole or not (`listed`).
fn setup(view: &SetupView, listed: bool) -> Setup {
    let slot = |slot: &Option<link::SetupSlot>| {
        slot.as_ref().map(|s| Slot {
            name: s.name.clone(),
            record: link::shown_record(&s.record, s.colour),
        })
    };
    Setup {
        slots: view.slots.each_ref().map(slot),
        host: view.host,
        you: view.you,
        computers: (view.computers.each_ref()).map(|record| link::shown_record(record, None)),
        difficulty: view.difficulty,
        duration: view.duration,
        listed,
        selection: view.selection,
        view: shown_look(view.look),
        panel: shown_panel(view.panel),
        beginning: view.beginning,
        load: view.load,
    }
}

/// The wire's look at the host's list as the screen has it.
const fn shown_look(look: SetupLook) -> ListView {
    ListView {
        key: look.key,
        descending: look.descending,
        filter: look.size,
        top: look.top,
    }
}

/// The wire's panel `panel` as the screen has it.
const fn shown_panel(panel: u8) -> Panel {
    match panel {
        1 => Panel::List,
        2 => Panel::Options,
        3 => Panel::Random,
        _ => Panel::None,
    }
}

/// The chat's texts of `look` from the user's tables: its lines' places the screen's to fill, its
/// boxes laid out by `boxed` (a key's text in an OK box).
pub(crate) fn chat_texts(
    look: &ChatLook,
    catalogue: &Catalogue,
    boxed: &dyn Fn(&str) -> MessageBox,
) -> ChatTexts {
    let text = |key: &str| catalogue.text(key, &Args::new());
    let named = |key: &str| {
        let line = catalogue.text(key, &Args::new().text("name", &NAMED.to_string()));
        format!("{}{line}", text("map.clock.system"))
    };
    ChatTexts {
        look: look.clone(),
        switch: ["show", "hide"].map(|name| text(&format!("shell.scenario.chat.{name}"))),
        waiting: text("shell.scenario.network.waiting"),
        rereading: text("shell.scenario.network.rereading"),
        line: catalogue.text(
            "map.chat.line",
            &Args::new()
                .text("name", &NAMED.to_string())
                .text("text", &SAID.to_string()),
        ),
        joined: named("shell.scenario.network.joined"),
        left: named("shell.scenario.network.left"),
        new_host: named("shell.scenario.network.new-host"),
        now_host: named("shell.scenario.network.now-host"),
        unsaid: named("shell.scenario.network.unsaid"),
        ping_word: text("map.chat.ping-word"),
        server: text("shell.scenario.network.server"),
        // (Its number the screen's to fill.)
        ping: catalogue
            .text("map.chat.ping", &Args::new().number("ms", PLACE))
            .replace(&PLACE.to_string(), &SAID.to_string()),
        lost: Some(boxed("shell.scenario.network.lost")),
        late: Some(boxed("shell.scenario.network.late")),
        refused: Some(boxed("shell.stub.play-refused")),
        unloaded: ["save-gone", "save-unreadable"]
            .map(|name| Some(boxed(&format!("shell.scenario.network.{name}")))),
    }
}

/// A number no text of a ping holds, in its milliseconds' place.
const PLACE: i64 = 987_654_321;

#[cfg(test)]
mod tests;
