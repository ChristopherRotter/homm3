//! The network scenario screen's tests (E24 M8 T7d): a host's and a guest's screens over a stand-in
//! of the server ([`Table`]: `h3_protocol::setup`'s rules as [`mod@judge`] has them, wire v152),
//! each ask answered in its turn by the setup told to all, or refused.

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::ui::{Draw, Item};

use super::super::advanced::tests::advanced_texts;
use super::super::tests::{many, map, texts};
use super::super::{Format, NAME, Seat, Texts};
use super::*;
use crate::message::{self, Style};
use crate::shell::look::parse_layout;
use crate::shell::menu::tests::font;
use crate::shell::menu::{Arrow, BOX_PLAYER};

mod chat;
mod guest;
mod host;
mod late;
mod load;

const LAYOUT: &str = include_str!("../../../../../../layouts/shell.toml");

/// The chat's texts, with the boxes' (their texts their names).
pub(crate) fn chat_texts(bugs: Bugs) -> ChatTexts {
    let layout = parse_layout(LAYOUT).unwrap();
    let (medium, small) = (font(8, 16), font(5, 10));
    let boxed = |text: &str| {
        let player = (BOX_PLAYER, bugs);
        let fonts = (&medium, &small);
        message::layout(&layout.message, fonts, text, Style::Ok, None, player)
    };
    ChatTexts {
        look: layout.scenario.chat,
        switch: ["Show Chat", "Hide Chat"].map(String::from),
        waiting: String::from("Receiving"),
        rereading: String::from("Reading"),
        line: format!("{NAMED}: {SAID}"),
        joined: format!("<S>{NAMED} joins"),
        left: format!("<S>{NAMED} left"),
        new_host: format!("<S>{NAMED} hosts"),
        now_host: String::from("<S>You host"),
        unsaid: String::from("<S>Unsaid"),
        ping_word: String::from("ping"),
        server: String::from("Server"),
        ping: format!("ping={SAID}ms"),
        lost: Some(boxed("Lost")),
        late: Some(boxed("Late")),
        refused: Some(boxed("Refused")),
        unloaded: ["Gone", "Unreadable"].map(|text| Some(boxed(text))),
    }
}

/// A seat both may play, every faction, its main town generating its hero.
pub(super) const OPEN: Seat = Seat {
    human: true,
    computer: true,
    factions: 0x1FF,
    random_town: true,
    generates: true,
    random_hero: false,
    main_hero: None,
};

/// A map of `size` where red, blue and green are [`OPEN`] and tan is the computer's, red's and
/// blue's offers under Castle and Rampart heroes 0 to 2 and 3 to 5.
pub(super) fn arena(file: &str, name: &str, size: u32) -> Entry {
    let mut entry = map(file, name);
    entry.size = size;
    entry.seats[0] = OPEN;
    entry.seats[1] = OPEN;
    entry.seats[3] = OPEN;
    for colour in [0, 1, 3] {
        entry.heroes.offers[colour][0] = vec![0, 1, 2];
        entry.heroes.offers[colour][1] = vec![3, 4, 5];
    }
    entry
}

/// The maps of a player: three for two humans or more, and one for one alone.
pub(super) fn maps() -> Vec<Entry> {
    let mut lone = map("Lone.h3m", "Lone");
    lone.seats[1].human = false;
    let mut maps = vec![
        arena("Alpha.h3m", "Alpha", 36),
        arena("Beta.h3m", "Beta", 72),
        arena("Arrogance.h3m", "Gamma", 36),
        lone,
    ];
    maps[1].format = Some(Format::Ab);
    super::super::sort(&mut maps);
    maps
}

/// The single screen over `entries` in the profile `bugs`, with every text a network game needs.
pub(super) fn base(entries: Vec<Entry>, bugs: Bugs) -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap();
    let mut texts = Texts {
        advanced: Some(advanced_texts()),
        chat: Some(chat_texts(bugs)),
        description_font: Some(font(5, 10)),
        ..texts(bugs)
    };
    let popup = texts.help[&LIST].clone();
    for (id, _) in CHAT_HELPED {
        texts.help.insert(id, popup.clone());
    }
    Scenario::new(
        layout.scenario.dialog,
        (layout.scenario.list, layout.scenario.description),
        texts,
        entries,
        bugs,
    )
}

/// The server's setup (its core's rules in short) and each slot's screen.
pub(super) struct Table {
    pub setup: Setup,
    pub list: Vec<Entry>,
    pub heroes: Heroes,
    pub screens: Vec<Option<Scenario>>,
    /// Every ask taken, by its slot.
    pub asked: Vec<(u8, Ask)>,
    /// Those not answered yet.
    pub waiting: VecDeque<(u8, Ask)>,
    /// What a player's screen opens from.
    pub single: Scenario,
    /// A load's: the saves the server keeps, by their files, as it knows them.
    pub kept: Vec<Entry>,
}

/// A held slot of `name`, no colour yet.
pub(super) fn slot(name: &str) -> Slot {
    Slot {
        name: name.to_string(),
        record: Record::NEW,
    }
}

/// A setup of the host `name` alone, as the server opens one.
pub(super) fn opened(name: &str) -> Setup {
    let mut slots: [Option<Slot>; 8] = Default::default();
    slots[0] = Some(slot(name));
    Setup {
        slots,
        host: 0,
        you: 0,
        computers: [Record::NEW; 8],
        difficulty: 1,
        duration: 10,
        listed: false,
        selection: None,
        view: ListView::default(),
        panel: Panel::None,
        beginning: false,
        load: false,
    }
}

impl Table {
    /// The host's screen over [`maps`], its first asks answered.
    pub fn host() -> Self {
        Self::host_in(Bugs::Fixed)
    }

    /// [`Table::host`] in the profile `bugs`.
    pub fn host_in(bugs: Bugs) -> Self {
        Self::host_of(base(maps(), bugs), opened("Ann"), Vec::new())
    }

    /// The host's screen opened from `single` over the setup `setup`, the saves `kept` the server's.
    pub fn host_of(single: Scenario, setup: Setup, kept: Vec<Entry>) -> Self {
        let screen = single.opened_network(Hovers::default(), setup.clone());
        let mut table = Self {
            setup,
            list: Vec::new(),
            heroes: Heroes::default(),
            screens: vec![screen],
            asked: Vec::new(),
            waiting: VecDeque::new(),
            single,
            kept,
        };
        table.pass();
        table
    }

    /// The host and a guest, Bob, each on its colour.
    pub fn two() -> Self {
        Self::two_in(Bugs::Fixed)
    }

    /// [`Table::two`] in the profile `bugs`.
    pub fn two_in(bugs: Bugs) -> Self {
        let mut table = Self::host_in(bugs);
        table.join("Bob");
        table.pass();
        table
    }

    /// The setup as slot `you` sees it.
    pub fn view(&self, you: u8) -> Setup {
        Setup {
            you,
            ..self.setup.clone()
        }
    }

    pub fn screen(&mut self, slot: usize) -> &mut Scenario {
        self.screens[slot].as_mut().unwrap()
    }

    /// The colours a human may play on the selected map.
    fn humans(&self) -> Vec<u8> {
        let place = self.setup.selection.map(|s| s as usize);
        let map = place.and_then(|s| self.list.get(s));
        (0..8u8)
            .filter(|&c| map.is_some_and(|map| map.may_play(c)))
            .collect()
    }

    /// `scenario_players_init`: each colour a human may play to the next held slot.
    fn seat(&mut self) {
        let mut humans = self.humans().into_iter();
        for slot in self.setup.slots.iter_mut().flatten() {
            slot.record.colour = humans.next();
        }
        self.given();
    }

    /// A load's: each slot's record its colour's in the save.
    fn given(&mut self) {
        let place = self.setup.selection.map(|s| s as usize);
        let saved = place.and_then(|s| self.list.get(s)?.saved);
        let slots = self.setup.slots.iter_mut().flatten();
        for (slot, saved) in slots.filter_map(|slot| Some((slot, saved?))) {
            if let Some(c) = slot.record.colour {
                slot.record = Record {
                    colour: Some(c),
                    ..saved.records[usize::from(c)]
                };
            }
        }
    }

    /// `name` joins: its slot, its colour by the host's panel, its screen; the others told.
    pub fn join(&mut self, name: &str) {
        let at = self.setup.slots.iter().position(Option::is_none).unwrap();
        self.setup.slots[at] = Some(slot(name));
        if self.setup.panel == Panel::Options {
            let held = self.setup.colours();
            let mut humans = self.humans().into_iter();
            let free = humans.find(|&c| !held.contains(&Some(c)));
            self.setup.slots[at].as_mut().unwrap().record.colour = free;
        } else {
            self.seat();
        }
        let you = at as u8;
        let mut screen = self
            .single
            .opened_network(
                Hovers::default(),
                Setup {
                    listed: false,
                    ..self.view(you)
                },
            )
            .unwrap();
        screen.offered(self.heroes.clone());
        if self.setup.listed {
            screen.listing(0, self.list.clone(), true);
        }
        self.screens.resize(self.screens.len().max(at + 1), None);
        self.screens[at] = Some(screen);
        self.tell(&Cause::Joined(name.to_string()));
    }

    /// Slot `slot` leaves; the host's role passes on.
    pub fn leave(&mut self, slot: u8) {
        let name = String::from(self.setup.name(slot));
        self.setup.slots[usize::from(slot)] = None;
        self.screens[usize::from(slot)] = None;
        self.waiting.retain(|(from, _)| *from != slot);
        if slot == self.setup.host {
            let next = self.setup.slots.iter().position(Option::is_some).unwrap();
            self.setup.host = next as u8;
            self.setup.listed = false;
            self.setup.selection = None;
            self.setup.panel = Panel::None;
            self.setup.view = ListView::default();
            self.setup.beginning = false;
            for slot in self.setup.slots.iter_mut().flatten() {
                slot.record = Record {
                    town: None,
                    hero: None,
                    ..slot.record
                };
            }
            self.seat();
            self.list.clear();
            self.tell(&Cause::HostLeft(name));
        } else {
            self.tell(&Cause::Left(name));
        }
    }

    /// The setup told to every screen for `cause`.
    pub fn tell(&mut self, cause: &Cause) {
        for you in 0..self.screens.len() {
            let setup = self.view(you as u8);
            let open = self.open(you as u8);
            if let Some(screen) = &mut self.screens[you] {
                // (A joiner is not told of itself.)
                let own = matches!(cause, Cause::Joined(name) if name == setup.name(setup.you));
                let cause = if own { Cause::Changed } else { cause.clone() };
                screen.set_up(cause, setup, open);
            }
        }
    }

    /// What slot `slot`'s link says is not answered yet.
    pub fn open(&self, slot: u8) -> Vec<Ask> {
        let own = self.waiting.iter().filter(|(from, _)| *from == slot);
        own.filter_map(|(_, ask)| ask.kept()).collect()
    }

    /// Each screen's asks taken, in the slots' order, to be answered.
    pub fn take(&mut self) {
        for from in 0..self.screens.len() {
            let asks = self.screens[from].as_mut().map(Scenario::take_asks);
            for ask in asks.unwrap_or_default() {
                self.asked.push((from as u8, ask.clone()));
                self.waiting.push_back((from as u8, ask));
            }
        }
    }

    /// Each screen's asks answered until none is left.
    pub fn pass(&mut self) {
        self.take();
        while !self.waiting.is_empty() {
            self.answer();
            self.take();
        }
    }

    /// The first ask of slot `slot` refused, whatever it is.
    pub fn refuse(&mut self, slot: u8) -> Did {
        let at = self.waiting.iter().position(|(from, _)| *from == slot);
        self.waiting.remove(at.unwrap());
        let open = self.open(slot);
        self.screen(usize::from(slot)).not_taken(open)
    }

    /// The first ask waiting judged and answered.
    pub fn answer(&mut self) {
        let (from, ask) = self.waiting.pop_front().unwrap();
        if let Ask::Say(text) = &ask {
            let name = String::from(self.setup.name(from));
            for (to, screen) in self.screens.iter_mut().enumerate() {
                if let Some(screen) = screen.as_mut().filter(|_| to != usize::from(from)) {
                    screen.said(&name, text);
                }
            }
            return;
        }
        if ask == Ask::Ping {
            self.screen(usize::from(from)).pinged(12);
            return;
        }
        if let Ask::List(entries) = &ask {
            self.list.clone_from(entries);
        }
        // A save the server has: its own summary in the entry's place, the map's heroes, to all.
        if let Ask::Save(at, file) = &ask {
            let Some(kept) = self.kept.iter().find(|kept| kept.file == *file).cloned() else {
                let open = self.open(from);
                let screen = self.screen(usize::from(from));
                screen.not_begun(NotBegun::Gone, open);
                return;
            };
            self.heroes = kept.heroes.clone();
            self.list[*at as usize] = kept.clone();
            for screen in self.screens.iter_mut().flatten() {
                screen.listed_anew(*at as usize, &kept);
                screen.offered(self.heroes.clone());
            }
        }
        if let Ask::Select(place, heroes) = &ask {
            self.heroes = (**heroes).clone();
            let selected = place.and_then(|at| self.list.get_mut(at as usize));
            if let Some(map) = selected {
                map.heroes = self.heroes.clone();
            }
        }
        let sent: Vec<String> = self.list.iter().map(|e| e.file.clone()).collect();
        let mut setup = self.view(from);
        judge::done(&ask, &mut setup, (&sent, &self.list), &self.heroes);
        if setup == self.view(from) {
            // As it was: the sender alone is told.
            let open = self.open(from);
            let screen = self.screen(usize::from(from));
            screen.set_up(Cause::Changed, setup, open);
            return;
        }
        self.setup = setup;
        let (list, heroes) = (self.list.clone(), self.heroes.clone());
        let host = usize::from(self.setup.host);
        for (to, screen) in self.screens.iter_mut().enumerate() {
            if let Some(screen) = screen.as_mut().filter(|_| to != host) {
                screen.offered(heroes.clone());
                if screen.entries().len() != list.len() {
                    screen.listing(0, list.clone(), true);
                }
            }
        }
        self.tell(&Cause::Changed);
    }
}

/// The middle of item `id`.
pub(super) fn middle(s: &Scenario, id: u16) -> [i32; 2] {
    let item = s.dialog.item(id).unwrap();
    let ([x, y], [w, h]) = item.area().unwrap();
    [x + w / 2, y + h / 2]
}

/// Item `id` clicked.
pub(super) fn click(s: &mut Scenario, id: u16) -> Did {
    let at = middle(s, id);
    s.moved(at);
    let did = s.press(at);
    did.with(s.release())
}

/// The texts of label `id` drawn.
pub(super) fn label(s: &Scenario, id: u16) -> Option<String> {
    s.draws("P").iter().find_map(|d| match d {
        Draw::Label { item, text, .. } if item.id == id => Some(text.clone()),
        _ => None,
    })
}

/// The frame of the DEF `def` drawn last at `at`.
pub(super) fn frame(s: &Scenario, def: &str, at: [i32; 2]) -> Option<u32> {
    let mut draws = s.draws("P").into_iter().rev();
    draws.find_map(|d| match d {
        Draw::Button {
            def: name,
            frame,
            x,
            y,
            ..
        } if name.eq_ignore_ascii_case(def) && [x, y] == at => Some(frame),
        _ => None,
    })
}

/// Button `id`'s frame as drawn, none hidden.
pub(super) fn button(s: &Scenario, id: u16) -> Option<u32> {
    let Some(Item::Button(b)) = s.dialog.item(id) else {
        panic!("{id}")
    };
    frame(s, &b.def.clone(), b.at)
}

/// The text of the box open over the screen.
pub(super) fn boxed(s: &Scenario) -> Option<String> {
    let open = s.question()?;
    Some(open.message.shown.texts[&message::TEXT].clone())
}

/// The box's OK clicked.
pub(super) fn ok(s: &mut Scenario) -> Did {
    let open = s.question().unwrap();
    let at = open
        .message
        .dialog
        .items
        .iter()
        .find_map(|i| match i {
            Item::Button(b) => Some([
                open.message.dialog.place[0] + b.at[0] + 8,
                open.message.dialog.place[1] + b.at[1] + 8,
            ]),
            _ => None,
        })
        .unwrap();
    s.moved(at);
    s.press(at);
    s.release()
}

/// A wait's box with a creature of three frames.
pub(super) fn a_wait() -> Wait {
    let message = chat_texts(Bugs::Fixed).lost.unwrap();
    Wait { message, frames: 3 }
}

/// Whether anything of the wait's shows, and its creature's frame.
pub(super) fn wait_frame(s: &Scenario) -> Option<u32> {
    let wait = s.waiting()?;
    assert!(!s.box_draws("P").is_empty());
    Some(
        wait.message
            .shown
            .frames
            .get(&CREATURE)
            .copied()
            .unwrap_or(0),
    )
}

#[test]
fn a_network_game_opens_as_its_host_or_as_a_guest() {
    let single = base(maps(), Bugs::Fixed);
    let hovers = Hovers {
        arrow: Arrow::Default,
        ..Hovers::default()
    };
    let host = single.opened_network(hovers, opened("Ann")).unwrap();
    assert!(host.is_network() && !host.guest() && !host.hot_seat());
    // Its own maps two humans may play, the kept one selected.
    assert_eq!(host.entries().len(), 3);
    assert_eq!(host.entry().unwrap().file, "Arrogance.h3m");
    assert_eq!(host.setup().unwrap().slots[0].as_ref().unwrap().name, "Ann");
    let mut setup = opened("Ann");
    setup.slots[1] = Some(slot("Bob"));
    setup.you = 1;
    let guest = single.opened_network(hovers, setup).unwrap();
    assert!(guest.guest());
    assert_eq!(guest.entries().len(), 0);
    // The original's busy cursor leaves the map's arrow, as at every opening.
    let original = base(maps(), Bugs::Original);
    let host = original.opened_network(hovers, opened("Ann")).unwrap();
    assert_eq!(host.hovers().arrow, Arrow::Adventure);
    // Without the options' texts there are no options, the rest as ever.
    let mut plain = single.clone();
    plain.texts.advanced = None;
    let mut host = plain.opened_network(hovers, opened("Ann")).unwrap();
    click(&mut host, ADVANCED);
    assert_eq!(host.panel(), Panel::None);
    // None without the chat's texts; the single screen has none of it.
    let mut bare = single.clone();
    bare.texts.chat = None;
    assert!(bare.opened_network(hovers, opened("Ann")).is_none());
    assert!(!single.is_network() && single.setup().is_none());
    assert!(single.dialog.item(CHAT).is_none());
}

#[test]
fn another_game_s_screen_takes_nothing_of_a_network_game_s() {
    let mut s = base(maps(), Bugs::Fixed);
    let before = s.clone();
    assert_eq!(
        s.set_up(Cause::Changed, opened("Ann"), Vec::new()),
        Did::default()
    );
    assert_eq!(s.listing(0, maps(), true), Did::default());
    assert_eq!(s.not_taken(Vec::new()), Did::default());
    assert_eq!(s.said("Ann", "x"), Did::default());
    assert_eq!(s.pinged(1), Did::default());
    assert_eq!(s.unsaid(), Did::default());
    assert!(s.take_asks().is_empty() && s.take_sounds().is_empty());
    assert!(!s.tick(5) && s.chat_lines().is_empty());
    s.offered(Heroes::default());
    s.set_wait(a_wait());
    s.now_host();
    s.follow();
    s.refreshed();
    s.row_asked(advanced::TOWN_LEFT);
    s.list();
    assert_eq!(s, before);
}
