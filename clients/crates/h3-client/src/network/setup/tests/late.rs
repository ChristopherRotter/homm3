//! The screens ahead of the server (E24 M8 T7e, design-m8 §8.52): random presses of a host and its
//! guests over the server's own core (`h3_protocol::setup`), each ask answered in its turn. What a
//! screen shows before the answers is what the server then says (`h3-view`'s mirror of its rules
//! held against them), no answer takes a press back, and all agree at the end.

use std::collections::VecDeque;

use h3_map_client::setup::SetupBonus as Bonus;
use h3_map_client::setup::{SavedGame, SavedSeat, SetupRecord};
use h3_protocol::codec::decode_server;
use h3_protocol::session::ConnId;
use h3_protocol::setup::{Bounds, Setup as Core};
use h3_protocol::wire::{ClientMessage, ServerMessage};
use h3_view::shell::keys::Scroll;
use h3_view::shell::scenario::AdvancedTexts;

use super::*;

/// The link's stand-in: what it asked and the server has not answered, in order, and what it was
/// told last.
#[derive(Default)]
struct Line {
    asks: VecDeque<(Request, ClientMessage)>,
    view: Option<SetupView>,
    list: Vec<MapSummary>,
    listed: bool,
    heroes: SetupHeroes,
}

impl Line {
    fn ask(&mut self, request: Request, message: ClientMessage) {
        self.asks.push_back((request, message));
    }

    /// The server's `message` taken: its event.
    fn take(&mut self, message: ServerMessage) -> Event {
        match message {
            ServerMessage::SetupState { cause, state } => {
                let first = self.view.replace(*state).is_none();
                match cause {
                    SetupCause::Opened {} => Event::Opened(1),
                    SetupCause::Joined { .. } if first => Event::Joined(1),
                    cause => {
                        if let SetupCause::HostLeft { .. } = cause {
                            (self.list, self.listed) = (Vec::new(), false);
                        }
                        Event::State { cause, name: None }
                    }
                }
            }
            ServerMessage::SetupList {
                from,
                entries,
                last,
            } => {
                assert_eq!(from, 0);
                (self.list, self.listed) = (entries, last);
                Event::List(0)
            }
            ServerMessage::SetupEntry { entry, summary } => {
                let at = usize::try_from(entry).unwrap();
                self.list[at] = *summary;
                Event::Entry(at)
            }
            ServerMessage::SetupHeroes { heroes, .. } => {
                self.heroes = *heroes;
                Event::Heroes
            }
            ServerMessage::Refused { reason } => Event::Refused {
                request: None,
                reason,
            },
            other => panic!("{other:?}"),
        }
    }
}

impl Wire for Line {
    fn send_list(&mut self, entries: Vec<MapSummary>) {
        (self.list, self.listed) = (entries.clone(), true);
        let piece = ClientMessage::SetupMaps {
            from: 0,
            entries,
            last: true,
        };
        self.ask(Request::Maps, piece);
    }
    fn select(&mut self, entry: Option<u32>, heroes: SetupHeroes) {
        self.heroes.clone_from(&heroes);
        let heroes = Box::new(heroes);
        let message = ClientMessage::SetupSelect { entry, heroes };
        self.ask(Request::Select(entry), message);
    }
    fn show_list(&mut self, look: SetupLook) {
        self.ask(Request::Look(look), ClientMessage::SetupLook { look });
    }
    fn show_panel(&mut self, panel: u8) {
        self.ask(Request::Panel(panel), ClientMessage::SetupPanel { panel });
    }
    fn give_colours(&mut self, colours: [Option<u8>; 8]) {
        let message = ClientMessage::SetupColours { colours };
        self.ask(Request::Colours(colours), message);
    }
    fn set(&mut self, colour: u8, choice: SetupChoice) {
        let message = ClientMessage::SetupSet { colour, choice };
        self.ask(Request::Set { colour, choice }, message);
    }
    fn set_options(&mut self, difficulty: u8, duration: u8) {
        let request = Request::Options {
            difficulty,
            duration,
        };
        let message = ClientMessage::SetupOptions {
            difficulty,
            duration,
        };
        self.ask(request, message);
    }
    fn say(&mut self, text: &str) -> Result<(), String> {
        panic!("{text}")
    }
    fn ping(&mut self) {
        panic!("a ping")
    }
    fn begin(&mut self, _file: Vec<u8>) {
        panic!("Begin")
    }
    fn select_save(&mut self, entry: u32, save: &str, key: &str) {
        self.heroes = SetupHeroes::default();
        let message = ClientMessage::SetupSelectSave {
            entry,
            save: save.to_owned(),
            key: key.to_owned(),
        };
        self.ask(Request::Select(Some(entry)), message);
    }
    fn load(&mut self) {
        panic!("Load")
    }
    fn open(&self) -> Vec<Ask> {
        self.asks.iter().filter_map(|(r, _)| ask_of(*r)).collect()
    }
}

/// The host's list's button, its options', and the filter of every size.
const LIST: [i32; 2] = [514, 91];
const OPTIONS: [i32; 2] = [514, 519];
const EVERY_SIZE: [i32; 2] = [370, 68];

/// The points a press may ask by: the panels' buttons, the difficulties, the list's filters and
/// columns, some of its rows, the duration's bar, and each row's buttons of the options.
fn points() -> Vec<[i32; 2]> {
    let dialog = parse_layout(LAYOUT).unwrap().scenario.dialog;
    let ids = [128, 129].into_iter().chain(107..112).chain(137..142);
    let ids = ids.chain(142..146).chain(190..196);
    let middle = |id| {
        let ([x, y], [w, h]) = dialog.item(id)?.area()?;
        Some([x + w / 2, y + h / 2])
    };
    let mut points: Vec<_> = ids.filter_map(middle).collect();
    assert_eq!(points.len(), 22);
    points.extend([[70, 565], [160, 565], [240, 565]]);
    for row in 0..6 {
        let columns = [35, 135, 169, 230, 245, 306, 321, 382];
        points.extend(columns.map(|x| [x, 155 + 50 * row]));
    }
    points
}

/// Numbers that look random, the same every run.
struct Draw(u64);

impl Draw {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 33).unwrap() % n
    }
}

/// A connected player: its connection, its line and its screen.
struct Player {
    conn: ConnId,
    line: Line,
    screen: Option<Scenario>,
    refused: usize,
}

/// The server's core and its players.
struct Room {
    core: Core,
    players: Vec<Player>,
    /// The single screen each opens from.
    single: Scenario,
    /// A load's: the saves every player keeps, the server's too, and their maps' heroes, which it
    /// alone has.
    saves: Vec<Filed>,
    heroes: Vec<SetupHeroes>,
    /// Where a press may ask something.
    points: Vec<[i32; 2]>,
    draw: Draw,
    joined: u64,
    /// The screens' clock.
    ms: u32,
}

/// The single screen with the options' rows, over maps of two, three and four humans.
fn single() -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap();
    let many = |n: usize| vec![String::new(); n];
    let advanced = AdvancedTexts {
        look: layout.scenario.advanced.clone(),
        hero_names: many(156),
        portraits: many(156),
        random_hero: Default::default(),
        hero_popup: Default::default(),
        hero_line: String::new(),
        hero_classes: many(156),
        specialties: many(156),
        kinds: Default::default(),
        computer: String::new(),
        handicaps: Default::default(),
        random: String::new(),
        none: String::new(),
        towns: many(9),
        bonuses: Default::default(),
        durations: many(11),
        alignment: String::new(),
        creatures: String::new(),
        creature_names: Vec::new(),
        random_town: Default::default(),
        bonus_popups: Default::default(),
        resources: vec![Default::default(); 9],
    };
    let mut texts = texts();
    texts.advanced = Some(advanced);
    let entries = (2..5).map(|humans| {
        let mut entry = map(&format!("Map {humans}"));
        for c in 0..6 {
            entry.seats[c] = entry.seats[0];
            entry.seats[c].human = c < humans;
            for (f, offer) in entry.heroes.offers[c].iter_mut().enumerate() {
                let first = u8::try_from(f * 3).unwrap();
                *offer = (first..first + 3).collect();
            }
        }
        // One town alone, and a choice of two.
        (entry.seats[1].factions, entry.seats[1].random_town) = (1 << humans, false);
        (entry.seats[2].factions, entry.seats[2].random_town) = (0b11, false);
        entry
    });
    Scenario::new(
        layout.scenario.dialog,
        (layout.scenario.list, layout.scenario.description),
        texts,
        entries.collect(),
        h3_render::Bugs::Fixed,
    )
}

/// The maps of [`single`] saved, each colour's records and what became of it its own: the humans
/// not the first colours, one of them lost, a computer's to be taken.
fn saves(maps: &Scenario) -> Vec<(Filed, SetupHeroes)> {
    let mut draw = Draw(3);
    let saved = |entry: &Entry| {
        let mut seats: [SavedSeat; 8] = Default::default();
        for (c, seat) in seats.iter_mut().enumerate().take(6) {
            seat.human = entry.seats[c].human && c % 3 != 0;
            seat.lost = c == 2 && entry.humans() > 3;
            let mut drawn = |n| u8::try_from(draw.below(n)).unwrap();
            seat.record = SetupRecord {
                town: Some(drawn(9)),
                hero: Some(drawn(150)),
                bonus: Bonus::Gold,
                handicap: drawn(3),
            };
        }
        let mut kept = kept::tests::kept(&entry.name, "ws://a:1", &entry.file);
        let game = SavedGame {
            name: entry.name.clone(),
            seats,
            difficulty: entry.humans() % 5,
            duration: entry.humans(),
            ..*kept.summary.save.take().unwrap()
        };
        kept.summary = MapSummary {
            save: Some(Box::new(game)),
            ..link::summary(entry)
        };
        let filed = Filed {
            file: kept.file(),
            kept,
        };
        (filed, link::heroes(&entry.heroes))
    };
    maps.entries().iter().map(saved).collect()
}

impl Room {
    /// The room of a load: each player keeps the same saves, and the server has them.
    fn loading(seed: u64) -> Self {
        let maps = single();
        let (saves, heroes): (Vec<Filed>, Vec<SetupHeroes>) = saves(&maps).into_iter().unzip();
        let layout = parse_layout(LAYOUT).unwrap();
        let mut load = maps.loading(&layout.scenario.load_begin, 0);
        let row = |filed: &Filed| kept::entry(filed.file.clone(), &filed.kept);
        load.set_entries(saves.iter().map(row).collect());
        Self::of(seed, load, saves, heroes)
    }

    fn new(seed: u64) -> Self {
        Self::of(seed, single(), Vec::new(), Vec::new())
    }

    fn of(seed: u64, single: Scenario, saves: Vec<Filed>, heroes: Vec<SetupHeroes>) -> Self {
        let named = (1, "A game".to_owned(), "standard".to_owned());
        let bounds = Bounds {
            list_entries: 100,
            durations: 11,
        };
        let core = Core::new(named, (1, 10), bounds);
        let mut room = Self {
            core: if single.is_load() {
                core.loading()
            } else {
                core
            },
            players: Vec::new(),
            single,
            saves,
            heroes,
            points: points(),
            draw: Draw(seed),
            joined: 0,
            ms: 0,
        };
        room.join();
        room.settle();
        room
    }

    /// A player joins: its screen opens with the server's answer.
    fn join(&mut self) {
        self.joined += 1;
        let conn = ConnId(self.joined);
        self.players.push(Player {
            conn,
            line: Line::default(),
            screen: None,
            refused: 0,
        });
        let player = format!("P{}", self.joined);
        self.handle(conn, ClientMessage::JoinSetup { game: 1, player });
    }

    /// `message` of `conn` judged by the server's core, its frames taken by the players.
    fn handle(&mut self, conn: ConnId, message: ClientMessage) {
        let mut out = Vec::new();
        // (The save is its server's to find.)
        match &message {
            ClientMessage::SetupSelectSave { entry, save, key }
                if self.core.may_select_save(conn, *entry).is_ok() =>
            {
                let is = |f: &Filed| f.kept.save == *save && f.kept.key == *key;
                let at = self.saves.iter().position(is).unwrap();
                let found = (self.saves[at].kept.summary.clone(), self.heroes[at].clone());
                self.core.select_save(*entry, found, &mut out);
            }
            _ => self.core.handle(conn, message, &mut out),
        }
        self.route(out);
    }

    fn route(&mut self, out: Vec<h3_protocol::session::Outbound>) {
        for frame in out {
            let message = decode_server(frame.frame.as_bytes(), usize::MAX).unwrap();
            let to = self.players.iter_mut().find(|p| p.conn == frame.to);
            let Player {
                line,
                screen,
                refused,
                ..
            } = to.unwrap();
            let event = line.take(message);
            *refused += usize::from(matches!(event, Event::Refused { .. }));
            let screen = screen.get_or_insert_with(|| {
                let first = setup(line.view.as_ref().unwrap(), false);
                self.single
                    .opened_network(Hovers::default(), first)
                    .unwrap()
            });
            let open = line.open();
            let told = Told {
                view: line.view.as_ref(),
                list: &line.list,
                listed: line.listed,
                heroes: &line.heroes,
                open: &open,
            };
            assert!(!heard(&event, told, screen, &mut Passed::default()));
        }
    }

    /// Player `k`'s asks taken.
    fn take(&mut self, k: usize) {
        let Player { line, screen, .. } = &mut self.players[k];
        let screen = screen.as_mut().unwrap();
        asked(screen, line, (NO_MAPS, &self.saves), &mut Passed::default());
    }

    /// The first ask of player `k` answered, if one is open.
    fn answer(&mut self, k: usize) -> bool {
        let Player { conn, line, .. } = &mut self.players[k];
        let conn = *conn;
        // (Taken as answered before its answer is told, as the link does.)
        let asked = line.asks.pop_front();
        asked.is_some_and(|(_, message)| {
            self.handle(conn, message);
            true
        })
    }

    /// Everything asked and answered.
    fn settle(&mut self) {
        loop {
            (0..self.players.len()).for_each(|k| self.take(k));
            let answered = (0..self.players.len()).map(|k| self.answer(k));
            if !answered.fold(false, |a, b| a | b) {
                break;
            }
        }
        for player in &self.players {
            let view = setup(player.line.view.as_ref().unwrap(), player.line.listed);
            assert_eq!(player.screen.as_ref().unwrap().setup(), Some(&view));
        }
    }

    /// The host shows its options over a map, whose rows are then everyone's.
    fn show_options(&mut self) {
        let hosts = |k: &usize| shown(self, *k).hosts();
        let k = (0..self.players.len()).find(hosts).unwrap();
        // (Its screen's own clicks show in its setup once taken.)
        let now = |room: &mut Self| {
            room.take(k);
            shown(room, k).clone()
        };
        if now(self).selection.is_none() {
            if now(self).panel != Panel::List {
                self.click(k, LIST);
            }
            self.click(k, EVERY_SIZE);
        }
        if now(self).panel != Panel::Options {
            self.click(k, OPTIONS);
        }
        self.settle();
        let now = now(self);
        assert!(now.selection.is_some() && now.panel == Panel::Options);
    }

    fn click(&mut self, k: usize, at: [i32; 2]) {
        let screen = self.players[k].screen.as_mut().unwrap();
        // (Never a row's double press, which would begin.)
        self.ms += 5_000;
        screen.clock(self.ms);
        screen.moved(at);
        screen.press(at);
        screen.release();
    }

    /// Something random pressed by player `k`: a button, or the list's keys.
    fn press(&mut self, k: usize) {
        if self.draw.below(12) == 0 {
            let screen = self.players[k].screen.as_mut().unwrap();
            let scroll = [Scroll::Up, Scroll::Down][self.draw.below(2)];
            screen.key(None, Some(Command::List(scroll)), "Up");
        } else {
            let at = self.points[self.draw.below(self.points.len())];
            self.click(k, at);
        }
    }
}

/// The setup that slot `k`'s screen shows.
fn shown(room: &Room, k: usize) -> &Setup {
    room.players[k].screen.as_ref().unwrap().setup().unwrap()
}

#[test]
fn a_screen_shows_what_the_server_then_says() {
    let mut room = Room::new(7);
    room.join();
    room.join();
    room.settle();
    let mut asked = [0; 3];
    for _ in 0..600 {
        let k = [0, 0, 1, 2][room.draw.below(4)];
        if room.draw.below(3) > 0 {
            room.show_options();
        }
        for _ in 0..=room.draw.below([6, 20, 20][k]) {
            room.press(k);
        }
        room.take(k);
        let wanted = shown(&room, k).clone();
        while room.answer(k) {
            asked[k] += 1;
            assert_eq!(*shown(&room, k), wanted);
        }
        let view = setup(room.players[k].line.view.as_ref().unwrap(), true);
        assert_eq!(view, wanted);
        // Nothing is asked that the server refuses, but on the rows of a map whose selection the
        // host's filter took away.
        let refused = std::mem::take(&mut room.players[k].refused);
        assert!(refused == 0 || wanted.selection.is_none());
    }
    // (Each asked enough for the run to mean something.)
    assert!(asked.iter().all(|&n| n > 15), "{asked:?}");
}

#[test]
fn a_load_s_screen_shows_what_the_server_then_says() {
    // E24 M8, design-m8 §8.63: a save's records, its humans' colours first, one that lost nobody's;
    // the colours alone the host's to change.
    let mut room = Room::loading(5);
    room.join();
    room.join();
    room.settle();
    let mut asked = [0; 3];
    let mut colours = std::collections::BTreeSet::new();
    for _ in 0..600 {
        let k = [0, 0, 1, 2][room.draw.below(4)];
        if room.draw.below(3) > 0 {
            room.show_options();
        }
        for _ in 0..=room.draw.below([6, 20, 20][k]) {
            room.press(k);
        }
        room.take(k);
        let wanted = shown(&room, k).clone();
        while room.answer(k) {
            asked[k] += 1;
            assert_eq!(*shown(&room, k), wanted);
        }
        let view = setup(room.players[k].line.view.as_ref().unwrap(), true);
        assert_eq!(view, wanted);
        assert!(wanted.load);
        colours.insert(wanted.colours());
        let refused = std::mem::take(&mut room.players[k].refused);
        assert!(refused == 0 || wanted.selection.is_none());
    }
    // The host changed enough for the run to mean something; a guest has nothing to change.
    assert!(asked[0] > 40 && asked[1..] == [0, 0], "{asked:?}");
    assert!(colours.len() > 10, "{colours:?}");
}

#[test]
fn a_load_s_screens_agree_in_the_end_whoever_comes_and_goes() {
    // (Nothing one player asks of a load is another's to change.)
    assert_eq!(agree(Room::loading(13)), 0);
}

#[test]
fn screens_pressed_at_once_agree_in_the_end_whoever_comes_and_goes() {
    assert!(agree(Room::new(11)) > 0);
}

/// Random presses, answers, comings and goings in `room`, then everything answered: every screen
/// shows the server's setup. How many of the asks the server refused.
fn agree(mut room: Room) -> usize {
    (0..2).for_each(|_| room.join());
    room.settle();
    let mut refused = 0;
    for round in 0..300 {
        for _ in 0..room.draw.below(20) {
            let k = room.draw.below(room.players.len());
            match room.draw.below(3) {
                0 => {
                    room.answer(k);
                }
                1 => room.take(k),
                _ => room.press(k),
            }
        }
        // One leaves with asks open, now and then the host; another comes.
        if round % 5 == 4 {
            let gone = room.draw.below(room.players.len());
            let gone = room.players.remove(gone);
            refused += gone.refused;
            let mut out = Vec::new();
            room.core.disconnected(gone.conn, &mut out);
            room.route(out);
            room.join();
        }
        if round % 3 == 0 {
            room.settle();
            room.show_options();
        }
    }
    room.settle();
    refused + room.players.iter().map(|p| p.refused).sum::<usize>()
}

#[test]
fn a_request_unanswered_is_the_ask_it_was() {
    let choices = [
        (SetupChoice::Town(Some(2)), Change::Town(Some(2))),
        (SetupChoice::Hero(Some(9)), Change::Hero(Some(9))),
        (
            SetupChoice::Bonus(Bonus::Artifact),
            Change::Bonus(scenario::Bonus::Artifact),
        ),
        (SetupChoice::Handicap(1), Change::Handicap(1)),
    ];
    for (choice, change) in choices {
        let asked = ask_of(Request::Set { colour: 3, choice });
        assert_eq!(asked, Some(Ask::Set(3, change)));
    }
    assert_eq!(ask_of(Request::Begin), Some(Ask::Begin(String::new())));
    for none in [Request::List, Request::Open, Request::Join(4), Request::Say] {
        assert_eq!(ask_of(none), None);
    }
}
