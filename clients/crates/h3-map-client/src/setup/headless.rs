//! A seat taken through a game in setup without a window (E24 M8 T7b3,
//! `docs/epics/E24-design-m8.md` §8.45, *provisional*): `h3-map-view connect --host <name> --map
//! <file>` and `connect --join <id or name>`, the network scenario screen's choices by flags, over
//! the setup's [`Link`]. Every arrival, leaving, change, line and refusal is a line of the report;
//! the begun game's seat then plays on as any of `connect`'s.
//!
//! - **The host** opens the setup under the rules `--rules` names (else the server's first), lists
//!   and selects its map alone, takes its colour (`--colour`, else the first a human may play),
//!   sets the options, gives each arriving guest the next free colour a human may play, and begins
//!   once `--begin-when` slots hold one and nothing came for [`SETTLED`] (so that the guests'
//!   choices, made at their colour, are in).
//! - **A guest** asks the lobby's list until the setup it names is there ([`PATIENCE`] at most),
//!   joins and waits. A host that leaves hands the setup on (MCL-Q114 (a)); a guest here has no map
//!   to host with, so its session ends.
//! - **Each** sets its own record (`--town`, `--hero`, `--bonus`) once its slot holds a colour, and
//!   says its lines (`--say`) once another slot is held. A refused choice is reported and the setup
//!   goes on; a refused opening, joining, list, selection or file ends the session.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Duration;

use h3_battle_client::maps;
use h3_view::shell::scenario::Entry;

use super::{
    Event, Link, Refusal, Request, SetupBonus, SetupCause, SetupChoice, SetupRecord, SetupView,
    Stage, heroes, summary,
};
use crate::host::TURN_MINUTES;
use crate::remote::{Remote, Sent, turns};

/// How long nothing comes before the host begins.
const SETTLED: Duration = Duration::from_secs(1);

/// How long a guest looks for its setup in the lobby.
const PATIENCE: Duration = Duration::from_secs(60);

/// The time between two asks of the lobby's list.
const ASKED: Duration = Duration::from_millis(500);

/// How long one wait for the server lasts.
const TICK: Duration = Duration::from_millis(100);

/// The colours by index, red first.
const COLOURS: [&str; 8] = [
    "red", "blue", "tan", "green", "orange", "purple", "teal", "pink",
];

/// The factions by index, Castle first.
const TOWNS: [&str; 9] = [
    "castle",
    "rampart",
    "tower",
    "inferno",
    "necropolis",
    "dungeon",
    "stronghold",
    "fortress",
    "conflux",
];

/// The difficulties by index.
const DIFFICULTIES: [&str; 5] = ["easy", "normal", "hard", "expert", "impossible"];

/// The way into the setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Way {
    /// A setup of its own.
    Host(Hosting),
    /// The setup of this id or name.
    Join(String),
}

/// What a host sets up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hosting {
    /// The game's name.
    pub name: String,
    /// The map's file.
    pub map: PathBuf,
    /// The server's rules' id, none its first.
    pub rules: Option<String>,
    /// The host's colour, none the first a human may play.
    pub colour: Option<u8>,
    /// The game's difficulty, none the rules'.
    pub difficulty: Option<u8>,
    /// The turn's duration, a record of `turndur.txt`; none the setup's first.
    pub duration: Option<u8>,
    /// The slots with a colour it begins at.
    pub begin_when: usize,
}

/// A seat's way through a setup: `connect`'s flags of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entering {
    /// Host or guest.
    pub way: Way,
    /// Its own record's changes, in order.
    pub choices: Vec<SetupChoice>,
    /// The lines it says.
    pub lines: Vec<String>,
}

/// The flags of a setup as `connect` reads them.
#[derive(Debug, Default)]
pub(crate) struct Flags {
    host: Option<String>,
    join: Option<String>,
    colour: Option<u8>,
    difficulty: Option<u8>,
    duration: Option<u8>,
    begin_when: Option<usize>,
    town: Option<Option<u8>>,
    hero: Option<Option<u8>>,
    bonus: Option<SetupBonus>,
    lines: Vec<String>,
}

impl Flags {
    /// The names of the flags, each with a value.
    pub(crate) const NAMES: [&str; 10] = [
        "--host",
        "--join",
        "--colour",
        "--difficulty",
        "--duration",
        "--begin-when",
        "--town",
        "--hero",
        "--bonus",
        "--say",
    ];

    /// The flag `arg` with its `value`.
    ///
    /// # Errors
    /// A value that is none of the flag's.
    pub(crate) fn take(&mut self, arg: &str, value: String) -> Result<(), String> {
        let bad = || format!("connect: bad value `{value}` for `{arg}`");
        match arg {
            "--host" => self.host = Some(value),
            "--join" => self.join = Some(value),
            "--say" => self.lines.push(value),
            "--colour" => self.colour = Some(named(&COLOURS, &value).ok_or_else(bad)?),
            "--difficulty" => {
                self.difficulty = Some(named(&DIFFICULTIES, &value).ok_or_else(bad)?);
            }
            "--duration" => {
                let minutes = if value == "unlimited" { "0" } else { &value };
                let record = |m: u8| TURN_MINUTES.iter().position(|&of| of == m);
                let record = minutes.parse().ok().and_then(record);
                let record = record.and_then(|r| u8::try_from(r).ok());
                self.duration = Some(record.ok_or_else(bad)?);
            }
            "--begin-when" => {
                let slots = value.parse().ok().filter(|n| (2..=8).contains(n));
                self.begin_when = Some(slots.ok_or_else(bad)?);
            }
            "--town" if value == "random" => self.town = Some(None),
            "--town" => self.town = Some(Some(named(&TOWNS, &value).ok_or_else(bad)?)),
            "--hero" if value == "random" => self.hero = Some(None),
            "--hero" => self.hero = Some(Some(value.parse().map_err(|_| bad())?)),
            _ => {
                self.bonus = Some(match value.as_str() {
                    "random" => SetupBonus::Random,
                    "artifact" => SetupBonus::Artifact,
                    "gold" => SetupBonus::Gold,
                    "resource" => SetupBonus::Resource,
                    _ => return Err(bad()),
                });
            }
        }
        Ok(())
    }

    /// Whether the seat is taken through a setup of its own.
    pub(crate) const fn hosts(&self) -> bool {
        self.host.is_some()
    }

    /// The way the flags name, with the map file `map` and the rules `rules` of the host's; none
    /// without one of them.
    ///
    /// # Errors
    /// Both ways, a host without a map, a host's flag of a guest, a setup's flag without one.
    pub(crate) fn way(
        self,
        map: Option<PathBuf>,
        rules: &mut Option<String>,
    ) -> Result<Option<Entering>, String> {
        let hosts = self.colour.is_some()
            || self.difficulty.is_some()
            || self.duration.is_some()
            || self.begin_when.is_some();
        let own = self.town.is_some() || self.hero.is_some() || self.bonus.is_some();
        let way = match (self.host, self.join) {
            (Some(_), Some(_)) => return Err("connect: one of --host and --join".into()),
            (Some(name), None) => Way::Host(Hosting {
                name,
                map: map.ok_or("connect: --host needs --map <file>")?,
                rules: rules.take(),
                colour: self.colour,
                difficulty: self.difficulty,
                duration: self.duration,
                begin_when: self.begin_when.unwrap_or(2),
            }),
            (None, _) if hosts => {
                let flags = "--colour, --difficulty, --duration and --begin-when";
                return Err(format!("connect: {flags} are the host's (--host)"));
            }
            (None, Some(game)) => Way::Join(game),
            (None, None) if own || !self.lines.is_empty() => {
                let flags = "--town, --hero, --bonus and --say";
                return Err(format!("connect: {flags} need --host or --join"));
            }
            (None, None) => return Ok(None),
        };
        let town = self.town.map(SetupChoice::Town);
        let hero = self.hero.map(SetupChoice::Hero);
        let bonus = self.bonus.map(SetupChoice::Bonus);
        Ok(Some(Entering {
            way,
            choices: town.into_iter().chain(hero).chain(bonus).collect(),
            lines: self.lines,
        }))
    }
}

/// The index of `value` in `names`, by name or number.
fn named(names: &[&str], value: &str) -> Option<u8> {
    let named = names.iter().position(|&name| name == value);
    let index = named.or_else(|| value.parse().ok().filter(|&k| k < names.len()))?;
    u8::try_from(index).ok()
}

/// The seat of the game begun from the setup `entering` names, on the server at `address`, this
/// client called `name`, the servers' keys in `pins`. What happened goes to `lines`.
///
/// # Errors
/// The map file does not read; the dial or the connection failed; the server said goodbye; a
/// request the way needs was refused; the setup never listed; the host left.
pub fn enter(
    (address, name, pins): (&str, &str, &Path),
    entering: &Entering,
    lines: &mut Vec<String>,
) -> Result<Remote, String> {
    let map = match &entering.way {
        Way::Host(hosting) => Some(Map::read(&hosting.map)?),
        Way::Join(_) => None,
    };
    let mut seat = Entrant {
        link: Link::dial(address, name, pins)?,
        entering,
        name,
        map,
        asked: false,
        chosen: false,
        begun: false,
        given: [false; 8],
        said: entering.lines.iter().cloned().collect(),
        since: Sent::now(),
        came: Sent::now(),
        listed: Sent::now(),
        before: None,
    };
    loop {
        for event in seat.link.wait(TICK) {
            seat.came = Sent::now();
            seat.hears(event, lines)?;
        }
        if let Some(remote) = seat.link.take_seat() {
            lines.push(format!("the game's turns: {}", turns(remote.clock())));
            let (game, player) = (remote.game(), remote.player().raw());
            lines.push(format!("joined game {game} as player {player}"));
            return Ok(remote);
        }
        seat.acts(lines)?;
    }
}

/// The host's map: its file and what the scenario list reads of it.
struct Map {
    file: Vec<u8>,
    entry: Entry,
}

impl Map {
    /// The map of the file at `path`.
    fn read(path: &Path) -> Result<Self, String> {
        let failed = |why: &dyn std::fmt::Display| format!("{}: {why}", path.display());
        let file = std::fs::read(path).map_err(|e| failed(&e))?;
        let raw = h3_map::read(&file, &h3_map::Limits::default());
        let raw = raw.map_err(|e| failed(&format_args!("no map: {e:?}")))?;
        let entry = maps::entry(path.display().to_string(), &raw, &maps::rules()?);
        Ok(Self { file, entry })
    }
}

/// A seat on its way through a setup.
struct Entrant<'a> {
    link: Link,
    entering: &'a Entering,
    name: &'a str,
    map: Option<Map>,
    /// Whether the setup was opened or joined.
    asked: bool,
    /// Whether its own record's changes went.
    chosen: bool,
    /// Whether it asked Begin.
    begun: bool,
    /// The slots the host gave a colour, or found none for.
    given: [bool; 8],
    /// The lines not said yet.
    said: VecDeque<String>,
    since: Sent,
    came: Sent,
    listed: Sent,
    /// The state the report told last.
    before: Option<SetupView>,
}

impl Entrant<'_> {
    /// What came, reported.
    fn hears(&mut self, event: Event, lines: &mut Vec<String>) -> Result<(), String> {
        match event {
            Event::Welcomed(welcome) => lines.extend(welcome),
            Event::Listed | Event::List(_) | Event::Pinged(_) | Event::Seated { .. } => {}
            Event::Opened(game) => lines.push(format!("opened the setup {game}")),
            Event::Joined(game) => {
                let slot = self.link.slot().unwrap_or(0);
                lines.push(format!("joined the setup {game} in slot {slot}"));
            }
            Event::State { cause, name } => {
                let name = name.unwrap_or_default();
                match cause {
                    SetupCause::Joined { slot } => lines.push(format!("slot {slot} came: {name}")),
                    SetupCause::Left { slot } => {
                        lines.push(format!("slot {slot} left: {name}"));
                        self.given[usize::from(slot & 7)] = false;
                    }
                    SetupCause::HostLeft { slot } => {
                        lines.push(format!("slot {slot} left, the host: {name}"));
                        if self.link.is_host() {
                            return Err("the host left, and this client has no map to host".into());
                        }
                    }
                    SetupCause::Opened {} | SetupCause::Changed {} | SetupCause::Beginning {} => {}
                }
            }
            Event::Said { slot, name, text } => {
                lines.push(format!("heard from slot {slot} ({name}): {text}"));
            }
            Event::Refused { request, reason } => {
                match request {
                    Some(request) => lines.push(format!("refused {request:?}: {reason:?}")),
                    None => lines.push(format!("refused: {reason:?}")),
                }
                let waits = matches!(reason, Refusal::NoColour | Refusal::TooFewPlayers);
                let own = self.link.slot().filter(|_| self.link.is_host());
                match request {
                    // A slot left meanwhile: it waits for another.
                    Some(Request::Begin) if waits => self.begun = false,
                    Some(
                        request @ (Request::Open
                        | Request::Join(_)
                        | Request::Maps
                        | Request::Select(_)
                        | Request::Begin),
                    ) => return Err(format!("refused {request:?}: {reason:?}")),
                    // The host's own colour: without one it never begins.
                    Some(Request::Colour { slot, .. }) if Some(slot) == own => {
                        return Err("the map gives the host no such colour".to_owned());
                    }
                    _ => {}
                }
            }
            Event::Beginning => lines.push("the game begins".to_owned()),
            Event::Left => {}
            Event::Goodbye(reason) => return Err(format!("goodbye: {reason:?}")),
            Event::Lost(why) => return Err(why),
        }
        self.told(lines);
        Ok(())
    }

    /// What the state shows that the one before did not, reported.
    fn told(&mut self, lines: &mut Vec<String>) {
        let Some(view) = self.link.view() else {
            return;
        };
        let before = self.before.as_ref();
        let slots = (0..).zip(&view.slots);
        for (k, slot) in slots {
            let had = before.and_then(|b| b.slots[k].as_ref()).map(|s| s.colour);
            let Some(slot) = slot else { continue };
            if let Some(colour) = slot.colour
                && had != Some(slot.colour)
            {
                let colour = COLOURS[usize::from(colour & 7)];
                lines.push(format!("slot {k} ({}) plays {colour}", slot.name));
            }
        }
        let selected = |v: &SetupView| v.selection;
        if view.selection.is_some() && before.and_then(selected) != view.selection {
            let name = self.link.selected().map_or("", |map| map.name.as_str());
            lines.push(format!("the map: {name}"));
        }
        let options = |v: &SetupView| (v.difficulty, v.duration);
        if before.is_none_or(|b| options(b) != options(view)) {
            let difficulty = DIFFICULTIES[usize::from(view.difficulty.min(4))];
            let minutes = TURN_MINUTES.get(usize::from(view.duration)).copied();
            let turn = match minutes {
                None | Some(0) => "unlimited".to_owned(),
                Some(minutes) => format!("{minutes} minutes"),
            };
            lines.push(format!("the options: {difficulty}, turns {turn}"));
        }
        for (k, record) in view.records.iter().enumerate() {
            let had = before.map_or_else(SetupRecord::default, |b| b.records[k]);
            if *record != had {
                lines.push(format!("{}: {}", COLOURS[k], shown(record)));
            }
        }
        self.before = Some(view.clone());
    }

    /// What the seat does next, by where the link is.
    fn acts(&mut self, lines: &mut Vec<String>) -> Result<(), String> {
        match self.link.stage() {
            Stage::Lobby if !self.asked => self.enters(lines),
            Stage::Setup => {
                self.chooses();
                self.says(lines)?;
                self.hosts(lines);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// The setup opened, or looked for and joined.
    fn enters(&mut self, lines: &mut Vec<String>) -> Result<(), String> {
        let Some(lobby) = self.link.lobby() else {
            return Ok(());
        };
        match &self.entering.way {
            Way::Host(hosting) => {
                let first = || lobby.rules.first().map(|rules| rules.id.clone());
                let rules = hosting.rules.clone().or_else(first);
                let rules = rules.ok_or("the server takes no host's map")?;
                self.link.open_setup(&rules, &hosting.name, self.name);
                self.asked = true;
            }
            Way::Join(wanted) => {
                let id = wanted.parse().ok();
                let is = |s: &&super::SetupInfo| s.name == *wanted || Some(s.game) == id;
                if let Some(setup) = lobby.setups.iter().find(is) {
                    let (game, name) = (setup.game, setup.name.clone());
                    lines.push(format!("found the setup {game}: {name}"));
                    self.link.join_setup(game, self.name);
                    self.asked = true;
                } else if self.since.elapsed() >= PATIENCE {
                    return Err(format!("no game in setup is {wanted}"));
                } else if self.listed.elapsed() >= ASKED {
                    self.listed = Sent::now();
                    self.link.list_games();
                }
            }
        }
        Ok(())
    }

    /// Its own record's changes, once its slot holds a colour.
    fn chooses(&mut self) {
        if let Some(colour) = self.link.colour()
            && !self.chosen
        {
            self.chosen = true;
            for &choice in &self.entering.choices {
                self.link.set(colour, choice);
            }
        }
    }

    /// Its lines, once another slot is held.
    fn says(&mut self, lines: &mut Vec<String>) -> Result<(), String> {
        let slots = self
            .link
            .view()
            .map_or(0, |v| v.slots.iter().flatten().count());
        while slots > 1
            && let Some(line) = self.said.pop_front()
        {
            self.link.say(&line)?;
            lines.push(format!("said: {line}"));
        }
        Ok(())
    }

    /// The host's part: its list and selection, the options, the slots' colours, Begin.
    fn hosts(&mut self, lines: &mut Vec<String>) {
        let (Way::Host(hosting), Some(map), Some(view)) =
            (&self.entering.way, &self.map, self.link.view().cloned())
        else {
            return;
        };
        if self.link.list().is_empty() {
            self.link.send_list(vec![summary(&map.entry)]);
            self.link.select(0, heroes(&map.entry.heroes));
            if hosting.difficulty.is_some() || hosting.duration.is_some() {
                let difficulty = hosting.difficulty.unwrap_or(view.difficulty);
                let duration = hosting.duration.unwrap_or(view.duration);
                self.link.set_options(difficulty, duration);
            }
            return;
        }
        if view.selection.is_none() || view.beginning || self.begun {
            return;
        }
        // The host's own slot first, then the guests' as they came.
        let own = usize::from(view.you);
        let held = |k: &usize| view.slots.get(*k).is_some_and(Option::is_some);
        for slot in std::iter::once(own).chain((0..8).filter(|&k| k != own)) {
            if !held(&slot) || self.given[slot] {
                continue;
            }
            // One at a time: the next free colour is read from the state.
            if self.link.asks_colour() {
                return;
            }
            let taken = |c: u8| view.slots.iter().flatten().any(|s| s.colour == Some(c));
            let human = |c: &u8| map.entry.seats[usize::from(*c)].human && !taken(*c);
            let chosen = hosting.colour.filter(|_| slot == own);
            self.given[slot] = true;
            match chosen.or_else(|| (0..8).find(human)) {
                Some(colour) => {
                    let slot = u8::try_from(slot).unwrap_or(u8::MAX);
                    self.link.give_colour(slot, Some(colour));
                    return;
                }
                None => lines.push(format!("no colour left for slot {slot}")),
            }
        }
        let coloured = view.slots.iter().flatten().filter(|s| s.colour.is_some());
        let settled = self.came.elapsed() >= SETTLED;
        if coloured.count() >= hosting.begin_when && settled {
            self.begun = true;
            self.link.begin(map.file.clone());
        }
    }
}

/// A record as the report names it.
fn shown(record: &SetupRecord) -> String {
    let town = record.town.map_or("random", |t| {
        TOWNS.get(usize::from(t)).copied().unwrap_or("unknown")
    });
    let hero = (record.hero).map_or_else(|| "random".to_owned(), |hero| hero.to_string());
    let bonus = match record.bonus {
        SetupBonus::Random => "random",
        SetupBonus::Artifact => "artifact",
        SetupBonus::Gold => "gold",
        SetupBonus::Resource => "resource",
    };
    let handicap = record.handicap;
    format!("town {town}, hero {hero}, bonus {bonus}, handicap {handicap}")
}
