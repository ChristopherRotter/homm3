//! The connection's life in the shell against a link of the tests' own (E24 M8 T7c).

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use h3_assets::fnt::{Font, Glyph};
use h3_map_client::setup::{BegunSetup, GoodbyeReason, Refusal, SetupInfo};
use h3_render::Bugs;
use h3_view::message::{self, Style};
use h3_view::shell::keys::Command;
use h3_view::shell::look::{ShellLayout, parse_layout};
use h3_view::shell::menu::{Boxes, Kind, Menu};
use h3_view::shell::multiplayer::{HOST, JOIN, SEARCH, Texts};
use h3_view::shell::{Ended, Game};

use super::*;

/// What a fake server does and was asked.
#[derive(Debug, Default)]
struct Side {
    events: VecDeque<Event>,
    lobby: Option<Lobby>,
    asked: Vec<String>,
}

/// A link to one.
#[derive(Debug, Clone, Default)]
struct Fake(Rc<RefCell<Side>>);

impl Lobbied for Fake {
    fn poll(&mut self) -> Vec<Event> {
        self.0.borrow_mut().events.drain(..).collect()
    }

    fn lobby(&self) -> Option<&Lobby> {
        // The tests change the lobby through the cell; a leak a call is a test's.
        let lobby: Option<Lobby> = self.0.borrow().lobby.clone();
        lobby.map(|l| &*Box::leak(Box::new(l)))
    }

    fn list_games(&mut self) {
        self.0.borrow_mut().asked.push("list".to_owned());
    }

    fn open_setup(&mut self, rules: &str, name: &str, player: &str, load: bool) {
        let load = if load { " load" } else { "" };
        let line = format!("open {rules} {name} {player}{load}");
        self.0.borrow_mut().asked.push(line);
    }

    fn join_setup(&mut self, game: u32, player: &str) {
        self.0
            .borrow_mut()
            .asked
            .push(format!("join {game} {player}"));
    }
}

impl Fake {
    fn comes(&self, events: impl IntoIterator<Item = Event>) {
        self.0.borrow_mut().events.extend(events);
    }

    /// The games in setup `games` and the rules `r1`, listed.
    fn lists(&self, games: &[(u32, bool)]) {
        let setups = games
            .iter()
            .map(|&(game, full)| setup(game, full))
            .collect();
        self.0.borrow_mut().lobby = Some(Lobby {
            setups,
            rules: vec![toml::from_str(RULES).unwrap()],
            games: Vec::new(),
        });
        self.comes([Event::Listed]);
    }

    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.0.borrow_mut().asked)
    }
}

const RULES: &str = "id = \"r1\"\ndifficulty = 1\npacks = []\nprofile = \"sod\"\noptions = []\n\
    ruleset_hash = \"0\"\ncomputer = \"Fair\"\nsaves = true\nclock = { battle_ms = 0, increment_ms = 0 }\n";

fn setup(game: u32, full: bool) -> SetupInfo {
    SetupInfo {
        game,
        name: format!("Game {game}"),
        rules: "r1".to_owned(),
        host: "Bea".to_owned(),
        slots: 2,
        full,
    }
}

/// The servers a network dials, by address: the links and the addresses dialed, in order.
type Servers = Rc<RefCell<(BTreeMap<String, Fake>, Vec<String>)>>;

fn network(server: Option<&str>, servers: &[&str]) -> (Network<Fake>, Servers) {
    let links = servers.iter().map(|&s| (s.to_owned(), Fake::default()));
    let all: Servers = Rc::new(RefCell::new((links.collect(), Vec::new())));
    let dialed = Rc::clone(&all);
    let dial = move |address: &str| {
        let mut all = dialed.borrow_mut();
        all.1.push(address.to_owned());
        all.0
            .get(address)
            .cloned()
            .ok_or_else(|| "no such server".to_owned())
    };
    let seats = Seats::at(std::env::temp_dir().join("h3-client-no-seats.toml"));
    let retake = Box::new(|_: &Seat| Err("no seat's".to_owned()));
    (
        Network::over(server.map(str::to_owned), Box::new(dial), seats, retake),
        all,
    )
}

fn font() -> Font {
    let glyph = Glyph {
        left: 0,
        width: 7,
        right: 0,
        pixels: Vec::new(),
    };
    Font {
        height: 10,
        y_offset: 0,
        glyphs: vec![glyph; 256],
    }
}

fn layout() -> ShellLayout {
    parse_layout(include_str!("../../../../layouts/shell.toml")).unwrap()
}

/// The Multiplayer dialog over New Game's menu, `name` typed, TCP/IP pressed.
fn stage2(name: &str) -> Multiplayer {
    stage2_of(Game::New, name)
}

/// [`stage2`] over the menu of `game`.
fn stage2_of(game: Game, name: &str) -> Multiplayer {
    let layout = layout();
    let font = font();
    let laid = |text: &str| {
        let fonts = (&font, &font);
        message::layout(
            &layout.message,
            fonts,
            text,
            Style::Ok,
            None,
            (0, Bugs::Fixed),
        )
    };
    let pair = || [String::new(), String::new()];
    let texts = Texts {
        hints: BTreeMap::new(),
        help: BTreeMap::new(),
        network: laid("Not yet."),
        title: String::new(),
        address: pair(),
        headings: pair(),
        running: pair(),
        host_labels: pair(),
        search_labels: pair(),
        session: "Duel".to_owned(),
        failures: Failure::ALL
            .iter()
            .map(|&(f, text)| (f, laid(text)))
            .collect(),
        reasons: Reason::ALL
            .iter()
            .map(|&(why, text)| (why, laid(text)))
            .collect(),
        edit_font: font.clone(),
    };
    let boxes = Boxes {
        question: None,
        help: BTreeMap::new(),
    };
    let dialog = layout.game_type.dialog_for(game);
    let kind = Kind::GameType(game);
    let menu = Menu::new(kind, dialog, Vec::new(), boxes, [0, 0], Bugs::Fixed);
    let mut m =
        Multiplayer::new(layout.multiplayer_dialogs(), texts, Bugs::Fixed).opened(menu, [0, 0]);
    for c in name.chars() {
        m.typed(c);
    }
    click(&mut m, [578, 271]);
    assert!(m.sessions().is_some());
    m
}

fn click(m: &mut Multiplayer, at: [i32; 2]) {
    m.moved(at);
    m.press(at);
    m.release();
}

const HOST_AT: [i32; 2] = [578, 157];
const JOIN_AT: [i32; 2] = [578, 214];
const SEARCH_AT: [i32; 2] = [578, 271];
const CANCEL_AT: [i32; 2] = [578, 503];
const OK_AT: [i32; 2] = [342, 353];

fn games(m: &Multiplayer) -> Vec<u32> {
    let rows = m.sessions().map(|s| s.rows().to_vec());
    rows.unwrap_or_default().iter().map(|r| r.game).collect()
}

fn buttons(m: &Multiplayer) -> [bool; 3] {
    [HOST, JOIN, SEARCH].map(|id| m.enabled(id))
}

/// A network open on the server `a` listing the game 7, its dialog, its link.
fn open(name: &str) -> (Network<Fake>, Multiplayer, Fake, Servers) {
    open_of(Game::New, name)
}

/// [`open`] from the menu of `game`.
fn open_of(game: Game, name: &str) -> (Network<Fake>, Multiplayer, Fake, Servers) {
    let (mut n, all) = network(Some("ws://a:1"), &["ws://a:1", "ws://b:7878"]);
    let mut m = stage2_of(game, name);
    let a = all.borrow().0["ws://a:1"].clone();
    n.serve(&mut m, 0);
    a.comes([Event::Welcomed(vec!["program: x".to_owned()])]);
    a.lists(&[(7, false)]);
    assert!(n.serve(&mut m, 10).changed);
    (n, m, a, all)
}

/// Search's dialog filled with `address` and its OK pressed.
fn search(m: &mut Multiplayer, address: &str) {
    click(m, SEARCH_AT);
    for c in address.chars() {
        m.typed(c);
    }
    click(m, OK_AT);
}

#[test]
fn tcp_ip_dials_the_server_and_lists_its_games_each_second() {
    let (mut n, all) = network(Some("ws://a:1"), &["ws://a:1"]);
    let mut m = stage2("Anna");
    let a = all.borrow().0["ws://a:1"].clone();
    // Dialed once, nothing waited for; nothing asked before the welcome.
    assert_eq!(n.serve(&mut m, 0), Did::default());
    assert!(n.serve(&mut m, 5000).changed && m.busy());
    assert_eq!(all.borrow().1, ["ws://a:1"]);
    assert!(a.asked().is_empty());
    assert_eq!(buttons(&m), [false, false, true]);
    // The welcome, the first list (the link asks it by itself), then one a second.
    a.comes([Event::Welcomed(Vec::new())]);
    assert!(n.serve(&mut m, 5010).changed);
    assert_eq!(buttons(&m), [true, false, true]);
    assert_eq!(a.asked(), Vec::<String>::new());
    a.lists(&[(7, false), (3, true)]);
    n.serve(&mut m, 5020);
    assert_eq!(games(&m), [3, 7]);
    assert_eq!(n.serve(&mut m, 5030), Did::default());
    for now in [6030, 6040, 7029, 7030] {
        n.serve(&mut m, now);
    }
    assert_eq!(a.asked(), ["list", "list"]);
}

#[test]
fn a_server_that_is_down_shows_the_box_and_leaves_search() {
    // No link at all, one that fails, a goodbye: one box each.
    let (mut n, _) = network(Some("ws://gone:1"), &[]);
    let mut m = stage2("Anna");
    assert!(n.serve(&mut m, 0).changed);
    assert!(m.question().is_some());
    for event in [
        Event::Lost("refused".to_owned()),
        Event::Goodbye(GoodbyeReason::Shutdown),
    ] {
        let (mut n, mut m, a, _) = open("Anna");
        assert_eq!(buttons(&m), [true, true, true]);
        a.comes([event]);
        n.serve(&mut m, 20);
        assert!(m.question().is_some());
        assert_eq!((games(&m), buttons(&m)), (vec![], [false, false, true]));
        assert_eq!(n.serve(&mut m, 9000), Did::default());
    }
    // None configured: the stage waits for Search, nothing dialed.
    let (mut n, all) = network(None, &[]);
    let mut m = stage2("Anna");
    assert_eq!(n.serve(&mut m, 0), Did::default());
    assert_eq!(n.serve(&mut m, 900), Did::default());
    assert!(m.question().is_none() && all.borrow().1.is_empty() && !m.busy());
    assert_eq!(buttons(&m), [false, false, true]);
}

#[test]
fn an_answer_that_lets_wait_shows_the_hourglass() {
    let (mut n, all) = network(Some("ws://a:1"), &["ws://a:1"]);
    let mut m = stage2("Anna");
    n.serve(&mut m, 100);
    assert!(!n.serve(&mut m, 300).changed);
    assert!(n.serve(&mut m, 350).changed && m.busy());
    let a = all.borrow().0["ws://a:1"].clone();
    a.comes([Event::Welcomed(Vec::new())]);
    assert!(n.serve(&mut m, 400).changed && !m.busy());
    assert!(!n.serve(&mut m, 900).changed);
}

#[test]
fn join_enters_the_selected_game() {
    // A name of twenty characters, the edit's room, goes whole (E24 M8 T10).
    let (mut n, mut m, a, _) = open("Annabella of Erathia");
    click(&mut m, JOIN_AT);
    assert_eq!(n.serve(&mut m, 20), Did::default());
    assert_eq!(a.asked(), ["join 7 Annabella of Erathia"]);
    // Refused: the box, then the network again.
    a.comes([Event::Refused {
        request: Some(Request::Join(7)),
        reason: Refusal::SetupFull,
    }]);
    n.serve(&mut m, 30);
    assert!(m.question().is_some());
    assert_eq!(buttons(&m), [true, true, true]);
    // Another's refusal is nothing.
    a.comes([Event::Refused {
        request: Some(Request::List),
        reason: Refusal::Draining,
    }]);
    assert_eq!(n.serve(&mut m, 40), Did::default());
    // Taken: the dialog ends, the link handed over with what came after the entry.
    m.key(None, None, "x");
    let mut m2 = stage2("Bo");
    let (mut n, _, a, _) = open("Bo");
    m2.take_ask();
    m2.told(Told::Opened(None));
    m2.told(Told::Games(rows(a.lobby().unwrap(), &[])));
    click(&mut m2, JOIN_AT);
    a.comes([Event::Joined(7), Event::List(0)]);
    assert_eq!(n.serve(&mut m2, 50).ended, Some(Ended::Network));
    let mut entered = n.take_entered().unwrap();
    assert!(n.take_entered().is_none());
    assert_eq!(
        (entered.host, entered.game, entered.player.as_str()),
        (false, 7, "Bo")
    );
    assert_eq!(entered.address, "ws://a:1");
    a.comes([Event::Beginning]);
    assert_eq!(entered.poll(), [Event::List(0), Event::Beginning]);
    assert!(entered.poll().is_empty());
}

#[test]
fn host_opens_a_game_under_the_server_s_first_rules() {
    let (mut n, mut m, a, _) = open("Anna");
    click(&mut m, HOST_AT);
    click(&mut m, OK_AT);
    assert_eq!(n.serve(&mut m, 20), Did::default());
    assert_eq!(a.asked(), ["open r1 Duel Anna"]);
    a.comes([Event::Opened(9)]);
    assert_eq!(n.serve(&mut m, 30).ended, Some(Ended::Network));
    let entered = n.take_entered().unwrap();
    assert!(entered.host && entered.game == 9);
    // The link gone since the press.
    let lost = network(None, &[]).0.host("Anna", "Duel");
    assert_eq!(lost, [Told::Failed(Failure::Connection)]);
}

#[test]
fn a_game_not_opened_says_so_and_stage_2_stays() {
    // MCL-Q127 (b): refused, or a server that takes no host's map: Join's box and the reason's, on
    // the configured server and on one Search found; the server's network open again behind them.
    let refused = || Event::Refused {
        request: Some(Request::Open),
        reason: Refusal::TooManyGames,
    };
    let host = |n: &mut Network<Fake>, m: &mut Multiplayer, now| {
        click(m, HOST_AT);
        click(m, OK_AT);
        n.serve(m, now).ended
    };
    let bare = |fake: &Fake| fake.0.borrow_mut().lobby.as_mut().unwrap().rules.clear();
    let (mut n, mut m, a, all) = open("Anna");
    assert_eq!(host(&mut n, &mut m, 20), None);
    a.comes([refused()]);
    assert_eq!(n.serve(&mut m, 30).ended, None);
    assert_eq!(boxes(&mut m), 2);
    assert_eq!(buttons(&m), [true, true, true]);
    bare(&a);
    assert_eq!(host(&mut n, &mut m, 40), None);
    assert_eq!(boxes(&mut m), 2);
    assert_eq!(buttons(&m), [true, true, true]);
    let b = all.borrow().0["ws://b:7878"].clone();
    search(&mut m, "b");
    n.serve(&mut m, 100);
    b.comes([Event::Welcomed(Vec::new())]);
    b.lists(&[(1, false)]);
    n.serve(&mut m, 110);
    assert_eq!(host(&mut n, &mut m, 120), None);
    b.comes([refused()]);
    assert_eq!(n.serve(&mut m, 130).ended, None);
    assert_eq!(boxes(&mut m), 2);
    bare(&b);
    assert_eq!(host(&mut n, &mut m, 140), None);
    assert_eq!(boxes(&mut m), 2);
    assert_eq!(buttons(&m), [true, true, true]);
    assert!(n.take_entered().is_none());
}

#[test]
fn host_of_load_game_opens_a_load_and_a_server_without_saves_says_so() {
    // E24 M8, design-m8 §8.63: under the first rules that keep saves.
    let (mut n, mut m, a, _) = open_of(Game::Load, "Anna");
    let rules = |id: &str, saves| {
        let text = RULES.replace("r1", id);
        let saves = format!("saves = {saves}");
        toml::from_str(&text.replace("saves = true", &saves)).unwrap()
    };
    let lobby = |all: Vec<h3_protocol::wire::game::HostRules>| {
        a.0.borrow_mut().lobby.as_mut().unwrap().rules = all;
    };
    lobby(vec![rules("ranked", false), rules("standard", true)]);
    let host = |n: &mut Network<Fake>, m: &mut Multiplayer, now| {
        click(m, HOST_AT);
        click(m, OK_AT);
        n.serve(m, now)
    };
    host(&mut n, &mut m, 20);
    assert_eq!(a.asked(), ["open standard Duel Anna load"]);
    // Refused all the same (its rules changed since): the server's words, the stage as it was.
    a.comes([Event::Refused {
        request: Some(Request::Open),
        reason: Refusal::SavesOff,
    }]);
    n.serve(&mut m, 30);
    let text = |m: &Multiplayer| {
        let open = m.question().unwrap();
        open.message.shown.texts[&message::TEXT].clone()
    };
    assert_eq!(text(&m), "saves");
    assert_eq!((boxes(&mut m), buttons(&m)), (1, [true, true, true]));
    // No rules that keep any: said at once, nothing asked.
    lobby(vec![rules("ranked", false)]);
    host(&mut n, &mut m, 40);
    assert_eq!(text(&m), "saves");
    assert!(a.asked().is_empty() && m.sessions().is_some());
    assert_eq!((boxes(&mut m), buttons(&m)), (1, [true, true, true]));
    // No rules at all: a server of no hosts' games, Join's box (MCL-Q127 (b)).
    lobby(Vec::new());
    assert_eq!(host(&mut n, &mut m, 50).ended, None);
    assert_eq!(text(&m), "refused");
    assert_eq!((boxes(&mut m), buttons(&m)), (2, [true, true, true]));
}

#[test]
fn search_takes_the_server_it_finds_for_the_run() {
    let (mut n, mut m, a, all) = open("Anna");
    let b = all.borrow().0["ws://b:7878"].clone();
    search(&mut m, "b");
    assert!(n.serve(&mut m, 100).changed || games(&m).is_empty());
    assert_eq!(all.borrow().1, ["ws://a:1", "ws://b:7878"]);
    // The other server's news shows nothing meanwhile.
    a.lists(&[(7, false), (8, false)]);
    n.serve(&mut m, 110);
    assert!(games(&m).is_empty());
    b.comes([Event::Listed, Event::Welcomed(Vec::new())]);
    n.serve(&mut m, 120);
    assert_eq!(buttons(&m), [true, false, true]);
    b.lists(&[(1, false)]);
    n.serve(&mut m, 130);
    assert_eq!(games(&m), [1]);
    // Left and opened again: the found one is dialed.
    click(&mut m, CANCEL_AT);
    click(&mut m, SEARCH_AT);
    n.serve(&mut m, 140);
    assert_eq!(all.borrow().1.last().unwrap(), "ws://b:7878");
    assert_eq!(all.borrow().1.len(), 3);
}

#[test]
fn a_search_that_finds_nothing_goes_back_to_the_server() {
    for (address, event) in [
        ("no name", None),
        ("nobody", None),
        ("b", Some(Event::Lost("silent".to_owned()))),
        ("b", Some(Event::Goodbye(GoodbyeReason::Shutdown))),
    ] {
        let (mut n, mut m, _, all) = open("Anna");
        let b = all.borrow().0["ws://b:7878"].clone();
        search(&mut m, address);
        b.comes(event);
        n.serve(&mut m, 100);
        assert!(m.question().is_some(), "{address}");
        // The server's games again, Host and Join back.
        assert_eq!((games(&m), buttons(&m)), (vec![7], [true, true, true]));
    }
    // With the server gone meanwhile, or none: the box alone; no box of the lost one's.
    let (mut n, mut m, a, all) = open("Anna");
    let b = all.borrow().0["ws://b:7878"].clone();
    search(&mut m, "b");
    a.comes([Event::Lost("gone".to_owned())]);
    n.serve(&mut m, 100);
    assert!(m.question().is_none());
    b.comes([Event::Lost("silent".to_owned())]);
    n.serve(&mut m, 110);
    assert!(m.question().is_some());
    assert_eq!(buttons(&m), [false, false, true]);
}

#[test]
fn the_server_welcomed_during_a_search_is_told_after_it() {
    let (mut n, all) = network(Some("ws://a:1"), &["ws://a:1", "ws://b:7878"]);
    let (a, b) = {
        let all = all.borrow();
        (all.0["ws://a:1"].clone(), all.0["ws://b:7878"].clone())
    };
    let mut m = stage2("Anna");
    n.serve(&mut m, 0);
    search(&mut m, "b");
    a.comes([Event::Welcomed(Vec::new())]);
    n.serve(&mut m, 10);
    assert_eq!(buttons(&m), [false, false, true]);
    b.comes([Event::Lost("silent".to_owned())]);
    n.serve(&mut m, 20);
    assert_eq!(buttons(&m), [true, false, true]);
}

#[test]
fn leaving_the_stage_closes_the_connections() {
    let (mut n, mut m, _, _) = open("Anna");
    click(&mut m, CANCEL_AT);
    n.serve(&mut m, 20);
    assert!(n.link.is_none());
    // Join asked with the link gone asks nobody.
    let ask = Ask::Join {
        player: "Anna".to_owned(),
        game: 7,
    };
    assert!(n.asked_for(ask, 30).is_empty());
    let (mut n, ..) = open("Anna");
    n.close();
    assert!(n.link.is_none() && n.search.is_none() && n.take_entered().is_none());
}

/// The game `game` begun, from `setup`, as the server lists it.
fn begun(game: u32, setup: Option<BegunSetup>) -> h3_protocol::wire::game::MapGameInfo {
    let text = format!(
        "game = {game}\noffer = \"o\"\nclock = {{ battle_ms = 0, increment_ms = 0 }}\nphase = \"Running\"\nopen = []\n\
         seated = []\nspectators = false\n"
    );
    let mut lobby = Lobby {
        games: vec![toml::from_str(&text).unwrap()],
        ..Lobby::default()
    };
    lobby.games[0].setup = setup;
    lobby.games.remove(0)
}

#[test]
fn the_rows_are_the_games_in_setup_and_those_begun_from_one() {
    let duel = BegunSetup {
        name: "Duel".to_owned(),
        host: "Cid".to_owned(),
        slots: 4,
    };
    let lobby = Lobby {
        setups: vec![setup(5, false), setup(9, true)],
        rules: Vec::new(),
        games: vec![begun(2, None), begun(7, Some(duel))],
    };
    let shown: Vec<_> = rows(&lobby, &[2])
        .into_iter()
        .map(|r| {
            assert!(!r.running);
            (r.game, r.name, r.host, r.players, r.open)
        })
        .collect();
    let row = |game, name: &str, host: &str, players, open| {
        (game, name.to_owned(), host.to_owned(), players, open)
    };
    assert_eq!(
        shown,
        [
            row(5, "Game 5", "Bea", 2, true),
            row(7, "Duel", "Cid", 4, false),
            row(9, "Game 9", "Bea", 2, false),
        ]
    );
    // The holder of a seat of it may come back: open, and it says that it runs.
    let own = rows(&lobby, &[7]);
    assert_eq!(
        [(own[1].open, own[1].running), (own[0].open, own[0].running)],
        [(true, true), (true, false)]
    );
}

#[test]
fn an_address_is_read_as_a_player_types_it() {
    for (typed, dialed) in [
        ("ws://a.b:1/x", Some("ws://a.b:1/x")),
        ("wss://a.b", Some("wss://a.b")),
        (" 192.168.1.5 ", Some("ws://192.168.1.5:7878")),
        ("192.168.1.5:9000", Some("ws://192.168.1.5:9000")),
        ("heroes.example", Some("ws://heroes.example:7878")),
        ("::1", Some("ws://[::1]:7878")),
        ("[::1]", Some("ws://[::1]:7878")),
        ("[::1]:9", Some("ws://[::1]:9")),
        ("", None),
        ("a b", None),
        ("a/b", None),
        ("http://a", None),
        ("ws://", None),
    ] {
        assert_eq!(address_of(typed).as_deref(), dialed, "{typed}");
    }
}

#[test]
fn the_server_is_the_flag_s_then_the_settings_file_s() {
    let dir = std::env::temp_dir().join(format!("h3-client-network-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    let read = |text: &str| {
        fs::write(&path, text).unwrap();
        configured(None, Some(&path))
    };
    let at = |a: &str| Ok(Some(a.to_owned()));
    assert_eq!(read("[network]\nserver = \"a\"\n"), at("ws://a:7878"));
    assert_eq!(configured(Some("b:1"), Some(&path)), at("ws://b:1"));
    assert_eq!(read("[system]\nmusic = 3\n"), Ok(None));
    assert_eq!(read("[network]\n"), Ok(None));
    for bad in [
        "[network]\nserver = 3\n",
        "[network]\nserver = \"a b\"\n",
        "x",
    ] {
        assert!(read(bad).is_err(), "{bad}");
    }
    assert_eq!(configured(None, None), Ok(None));
    assert_eq!(configured(None, Some(&dir.join("none.toml"))), Ok(None));
    assert!(configured(None, Some(&dir)).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

/// The boxes over `m` closed one after the other, each by its OK's key: how many there were.
fn boxes(m: &mut Multiplayer) -> usize {
    let mut n = 0;
    while m.question().is_some() {
        let ok = Command::Message(message::Key::Ok);
        m.key(None, Some(ok), "Return");
        m.key_up("Return");
        n += 1;
    }
    n
}

#[test]
fn a_join_refused_on_a_server_search_found_says_why_in_a_second_box() {
    // E24 M8 T10 (`multiplayer_search` 0x511660): the same refusal on the configured server shows
    // 456's box alone, on the server a search found a second one too, the server's network open
    // again behind them.
    let refused = |game| Event::Refused {
        request: Some(Request::Join(game)),
        reason: Refusal::SetupFull,
    };
    let (mut n, mut m, a, all) = open("Anna");
    click(&mut m, JOIN_AT);
    a.comes([refused(7)]);
    n.serve(&mut m, 20);
    assert_eq!(boxes(&mut m), 1);
    let b = all.borrow().0["ws://b:7878"].clone();
    search(&mut m, "b");
    n.serve(&mut m, 100);
    b.comes([Event::Welcomed(Vec::new())]);
    b.lists(&[(1, false)]);
    n.serve(&mut m, 110);
    click(&mut m, JOIN_AT);
    b.comes([refused(1)]);
    n.serve(&mut m, 120);
    assert_eq!(boxes(&mut m), 2);
    assert_eq!(buttons(&m), [true, true, true]);
    for (refusal, reason) in [
        (Refusal::NoSuchGame, Reason::Gone),
        (Refusal::SetupFull, Reason::Full),
        (Refusal::BadName, Reason::Name),
        (Refusal::NotLoggedIn, Reason::Account),
        (Refusal::Draining, Reason::Closed),
        (Refusal::TooManyGames, Reason::Games),
        (Refusal::NoSuchRules, Reason::Hosts),
        (Refusal::AlreadyJoined, Reason::Other),
    ] {
        assert_eq!(reason_of(refusal), reason);
    }
}

#[test]
fn a_game_begun_is_open_to_its_seat_s_holder_under_load_game_and_join_takes_the_seat_again() {
    // E24 M8 T10, design-m8 §8.63 (MCL-Q196 (b)): the games 7 (in setup), 8 and 9 (begun); this machine keeps two seats
    // of 8, one of another server's 9 and one of 7's number, an older game's. 8's row is open, 9's
    // closed; Join on 8 dials the seat taken under the typed name, on 7 joins the setup.
    let dir = std::env::temp_dir().join(format!("h3-client-seats-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let seats = Seats::at(dir.join("seats.toml"));
    let seat = |address: &str, game, player, name: &str| Seat {
        address: address.to_owned(),
        game,
        player,
        token: "t".to_owned(),
        name: name.to_owned(),
    };
    for seat in [
        seat("ws://a:1", 8, 0, "Anna"),
        seat("ws://a:1", 8, 1, "Bob"),
        seat("ws://b:7878", 9, 0, "Anna"),
        seat("ws://a:1", 7, 0, "Anna"),
        // Two of 10: the first kept when the server cut a name of twenty characters.
        seat("ws://a:1", 10, 0, "Annabella of Erathi"),
        seat("ws://a:1", 10, 1, "Bob"),
    ] {
        seats.keep(seat).unwrap();
    }
    let (mut n, mut m, a, _) = open_of(Game::Load, "Anna");
    n.seats = seats.clone();
    let dialed: Rc<RefCell<Vec<(u32, u8)>>> = Rc::default();
    let taken = Rc::clone(&dialed);
    // The dial finds nobody: a port of this machine none listens on.
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://{}", nobody.local_addr().unwrap());
    drop(nobody);
    let pins = dir.join("pins.txt");
    n.retake = Box::new(move |seat| {
        taken.borrow_mut().push((seat.game, seat.player));
        let seat = Seat {
            address: address.clone(),
            ..seat.clone()
        };
        Launch::dialing(kept_seat(&seat, &pins)?)
    });
    let duel = || BegunSetup {
        name: "Duel".to_owned(),
        host: "Bea".to_owned(),
        slots: 2,
    };
    a.lists(&[(7, false)]);
    a.0.borrow_mut().lobby.as_mut().unwrap().games =
        vec![begun(8, Some(duel())), begun(9, Some(duel()))];
    n.serve(&mut m, 20);
    let rows = |m: &Multiplayer| -> Vec<(u32, bool)> {
        let rows = m.sessions().unwrap().rows();
        rows.iter().map(|r| (r.game, r.open)).collect()
    };
    assert_eq!(rows(&m), [(7, true), (8, true), (9, false)]);
    click(&mut m, JOIN_AT);
    n.serve(&mut m, 30);
    assert_eq!(a.asked(), ["join 7 Anna"]);
    a.comes([Event::Refused {
        request: Some(Request::Join(7)),
        reason: Refusal::SetupFull,
    }]);
    n.serve(&mut m, 40);
    assert_eq!(boxes(&mut m), 1);
    // The second row's.
    click(&mut m, [300, 203]);
    assert_eq!(m.sessions().unwrap().selected().map(|r| r.game), Some(8));
    click(&mut m, JOIN_AT);
    // (The dial's thread may have failed already.)
    n.serve(&mut m, 50);
    assert_eq!(*dialed.borrow(), [(8, 0)]);
    assert!(a.asked().is_empty() && n.take_again().is_none());
    // Nobody there: 456's box and why, the network open again.
    for now in 60..3_000 {
        n.serve(&mut m, now);
        if m.question().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(boxes(&mut m), 2);
    assert_eq!(buttons(&m), [true, true, true]);
    // The newest seat where none has the typed name.
    assert_eq!(n.held(8, "Cleo").map(|s| s.player), Some(1));
    // One kept under the cut name is its player's still; another's of that start is not.
    a.0.borrow_mut().lobby.as_mut().unwrap().games = vec![begun(10, Some(duel()))];
    let player = |name| n.held(10, name).map(|s| s.player);
    assert_eq!(player("Annabella of Erathia"), Some(0));
    assert_eq!(player("Annabella"), Some(1));
    a.0.borrow_mut().lobby.as_mut().unwrap().games =
        vec![begun(8, Some(duel())), begun(9, Some(duel()))];
    assert!(n.held(9, "Anna").is_none() && n.held(7, "Anna").is_none());
    // A game that stopped meanwhile (nobody was in it): the second box says where it goes on.
    n.retake = Box::new(|_| Err(h3_map_client::remote::refused(Refusal::GameStopped)));
    n.serve(&mut m, 3_100);
    click(&mut m, [300, 203]);
    click(&mut m, JOIN_AT);
    n.serve(&mut m, 3_200);
    let ok = Command::Message(h3_ui::message::Key::Ok);
    m.key(None, Some(ok), "Return");
    m.key_up("Return");
    let text = &m.question().unwrap().message.shown.texts[&message::TEXT];
    assert_eq!(text, "stopped");
    // Under New Game the row is closed, as any begun game's: the original's session.
    let (mut n, mut m, a, _) = open("Anna");
    n.seats = seats;
    a.lists(&[(7, false)]);
    a.0.borrow_mut().lobby.as_mut().unwrap().games = vec![begun(8, Some(duel()))];
    n.serve(&mut m, 20);
    assert_eq!(rows(&m), [(7, true), (8, false)]);
    assert!(n.held(8, "Anna").is_none());
    fs::remove_dir_all(&dir).unwrap();
}
