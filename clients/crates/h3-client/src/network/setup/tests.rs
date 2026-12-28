//! The screen's asks on the wire and the link's events on the screen, without a server: what the
//! screen asks is recorded, what the link knows is made up.

use std::collections::BTreeMap;

use h3_map_client::setup::{SetupBonus, SetupRecord, SetupSlot};
use h3_view::shell::look::parse_layout;
use h3_view::shell::scenario::{Entry, Format, Heroes, Seat, Texts, UNLIMITED};
use h3_view::shell::{Ended, keys::Command, scenario};

use super::*;

mod late;

const LAYOUT: &str = include_str!("../../../../../layouts/shell.toml");

/// Everything asked, as text.
#[derive(Default)]
struct Asked(Vec<String>);

impl Asked {
    fn did(&mut self, line: String) {
        self.0.push(line);
    }
}

impl Wire for Asked {
    fn send_list(&mut self, entries: Vec<MapSummary>) {
        let names: Vec<_> = entries.into_iter().map(|e| e.name).collect();
        self.did(format!("list {names:?}"));
    }
    fn select(&mut self, entry: Option<u32>, heroes: SetupHeroes) {
        self.did(format!("select {entry:?} {:?}", heroes.offers[0][0]));
    }
    fn show_list(&mut self, look: SetupLook) {
        self.did(format!("{look:?}"));
    }
    fn show_panel(&mut self, panel: u8) {
        self.did(format!("panel {panel}"));
    }
    fn give_colours(&mut self, colours: [Option<u8>; 8]) {
        self.did(format!("colours {:?}", &colours[..2]));
    }
    fn set(&mut self, colour: u8, choice: SetupChoice) {
        self.did(format!("set {colour} {choice:?}"));
    }
    fn set_options(&mut self, difficulty: u8, duration: u8) {
        self.did(format!("options {difficulty} {duration}"));
    }
    fn say(&mut self, text: &str) -> Result<(), String> {
        self.did(format!("say {text}"));
        if text == "bad" {
            Err("bad".to_owned())
        } else {
            Ok(())
        }
    }
    fn ping(&mut self) {
        self.did("ping".to_owned());
    }
    fn begin(&mut self, file: Vec<u8>) {
        self.did(format!("begin {file:?}"));
    }
    fn select_save(&mut self, entry: u32, save: &str, key: &str) {
        self.did(format!("save {entry} {save} {key}"));
    }
    fn load(&mut self) {
        self.did("load".to_owned());
    }
    fn open(&self) -> Vec<Ask> {
        Vec::new()
    }
}

/// A map two humans may play.
fn map(name: &str) -> Entry {
    let open = Seat {
        human: true,
        computer: true,
        factions: 0x1FF,
        random_town: true,
        generates: true,
        ..Seat::default()
    };
    let mut seats = [Seat::default(); 8];
    seats[..2].fill(open);
    let mut heroes = Heroes::default();
    heroes.offers[0][0] = vec![7];
    Entry {
        file: format!("{name}.h3m"),
        format: Some(Format::SoD),
        name: name.to_owned(),
        description: String::new(),
        size: 36,
        levels: 1,
        difficulty: 1,
        victory: None,
        standard: false,
        loss: None,
        seats,
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        heroes,
        saved: None,
    }
}

/// A network game's texts, their keys.
fn texts() -> Texts {
    let layout = parse_layout(LAYOUT).unwrap();
    let line = |s: &str| format!("{NAMED}{s}{SAID}");
    Texts {
        chat: Some(ChatTexts {
            look: layout.scenario.chat,
            switch: ["show", "hide"].map(String::from),
            waiting: "waiting".to_owned(),
            rereading: String::new(),
            line: line(": "),
            joined: line(" joined"),
            left: line(" left"),
            new_host: line(" hosts"),
            now_host: "you host".to_owned(),
            unsaid: "unsaid".to_owned(),
            ping_word: "ping".to_owned(),
            server: "Server".to_owned(),
            ping: format!("{SAID} ms"),
            lost: None,
            late: None,
            refused: None,
            unloaded: [None, None],
        }),
        labels: BTreeMap::new(),
        ..Texts::default()
    }
}

/// The single screen over two maps, its chat's texts their keys.
fn single() -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap();
    Scenario::new(
        layout.scenario.dialog,
        (layout.scenario.list, layout.scenario.description),
        texts(),
        vec![map("Alpha"), map("Beta")],
        h3_render::Bugs::Fixed,
    )
}

/// The setup of Ann (red, the host) and Bob (blue) as slot `you` sees it.
fn view(you: u8) -> SetupView {
    let slot = |name: &str, colour| {
        Some(SetupSlot {
            name: name.to_owned(),
            colour: Some(colour),
            record: SetupRecord {
                town: Some(3),
                bonus: SetupBonus::Gold,
                ..SetupRecord::default()
            },
        })
    };
    let mut slots: [Option<SetupSlot>; 8] = Default::default();
    slots[0] = slot("Ann", 0);
    slots[1] = slot("Bob", 1);
    SetupView {
        game: 5,
        name: "A game".to_owned(),
        rules: "standard".to_owned(),
        slots,
        host: 0,
        you,
        computers: [SetupRecord::default(); 8],
        difficulty: 2,
        duration: 3,
        selection: Some(1),
        look: SetupLook {
            key: 0,
            descending: true,
            size: 36,
            top: 0,
        },
        panel: 1,
        beginning: false,
        load: false,
    }
}

const NO_MAPS: &dyn Fn(&str) -> Result<Vec<u8>, String> = &|file| Err(format!("{file}: gone"));

fn known<'a>(
    view: Option<&'a SetupView>,
    list: &'a [MapSummary],
    heroes: &'a SetupHeroes,
) -> Told<'a> {
    Told {
        view,
        list,
        listed: true,
        heroes,
        open: &[],
    }
}

#[test]
fn the_server_s_view_is_the_screen_s_setup() {
    let mut told = view(1);
    let made = setup(&told, true);
    let ann = made.slots[0].as_ref().unwrap();
    assert_eq!((ann.name.as_str(), ann.record.colour), ("Ann", Some(0)));
    assert_eq!((ann.record.town, ann.record.hero), (Some(3), None));
    assert_eq!(ann.record.bonus, scenario::Bonus::Gold);
    assert!(made.slots[2].is_none() && made.listed && !made.hosts());
    assert_eq!((made.difficulty, made.duration), (2, 3));
    assert_eq!((made.selection, made.panel), (Some(1), Panel::List));
    let look = ListView {
        key: 0,
        descending: true,
        filter: 36,
        top: 0,
    };
    assert_eq!(made.view, look);
    for (panel, shown) in [
        (0, Panel::None),
        (2, Panel::Options),
        (3, Panel::Random),
        (9, Panel::None),
    ] {
        told.panel = panel;
        assert_eq!(setup(&told, false).panel, shown);
    }
}

#[test]
fn the_loading_bar_grows_with_the_host_s_file() {
    let grown = [
        (0, 3000),
        (299, 3000),
        (300, 3000),
        (2999, 3000),
        (3000, 3000),
    ];
    let grown = grown.map(|(gone, size)| pieces(gone, size));
    assert_eq!(grown, [0, 0, 1, 9, 10]);
    // Never more, nor of nothing.
    assert_eq!((pieces(9000, 3), pieces(0, 0)), (10, 0));
}

#[test]
fn a_host_s_asks_go_out_in_order() {
    let mut told = view(0);
    told.selection = None;
    told.duration = UNLIMITED;
    let mut screen = single()
        .opened_network(Hovers::default(), setup(&told, false))
        .unwrap();
    let (mut wire, mut passed) = (Asked::default(), Passed::default());
    asked(&mut screen, &mut wire, (NO_MAPS, &[]), &mut passed);
    let shown = SetupLook::default();
    assert_eq!(
        wire.0,
        [
            "list [\"Alpha\", \"Beta\"]".to_owned(),
            "select Some(0) [7]".to_owned(),
            format!("{shown:?}"),
            "panel 0".to_owned(),
        ]
    );
    // A line, the word that pings, a line the link refuses.
    wire.0.clear();
    for line in ["hi", "ping", "bad"] {
        line.chars().for_each(|c| {
            screen.typed(c);
        });
        screen.key(None, Some(Command::Dialog(scenario::BEGIN)), "Return");
    }
    asked(&mut screen, &mut wire, (NO_MAPS, &[]), &mut passed);
    assert_eq!(wire.0, ["say hi", "ping", "say bad"]);
    assert_eq!(passed.notes, ["bad"]);
    // Begin's file unread: told, the setup going on; read, it goes.
    let mut click = |screen: &mut Scenario, wire: &mut Asked, passed: &mut Passed, maps| {
        told.selection = Some(0);
        screen.set_up(Cause::Changed, setup(&told, true), Vec::new());
        screen.press([500, 555]);
        screen.release();
        wire.0.clear();
        asked(screen, wire, (maps, &[]), passed);
    };
    click(&mut screen, &mut wire, &mut passed, NO_MAPS);
    assert_eq!(passed.notes, ["bad", "Alpha.h3m: gone"]);
    assert!(passed.changed);
    let read: &dyn Fn(&str) -> Result<Vec<u8>, String> = &|_| Ok(vec![1, 2]);
    click(&mut screen, &mut wire, &mut passed, read);
    assert!(wire.0.contains(&"begin [1, 2]".to_owned()), "{:?}", wire.0);
}

/// A load's screen over the saves `filed`, as the shell opens it over the setup `told`.
fn loading(filed: &[Filed], told: &SetupView) -> Scenario {
    let mut load = single().loading("scnrlod.def", 0);
    let row = |filed: &Filed| kept::entry(filed.file.clone(), &filed.kept);
    load.set_entries(filed.iter().map(row).collect());
    load.opened_network(Hovers::default(), setup(told, false))
        .unwrap()
}

#[test]
fn a_load_s_host_names_its_save_with_its_key() {
    // E24 M8, design-m8 §8.63.
    let saves = ["Friday", "Saturday"].map(|name| Filed {
        file: format!("{name}.GM3"),
        kept: kept::tests::kept(name, "ws://a:1", &format!("4-0-{name}")),
    });
    let mut told = view(0);
    (told.load, told.selection) = (true, None);
    let mut screen = loading(&saves, &told);
    let (mut wire, mut passed) = (Asked::default(), Passed::default());
    asked(&mut screen, &mut wire, (NO_MAPS, &saves), &mut passed);
    // The list as the files tell it (each save's own summary, its players among it), the first
    // selected by its id and key.
    assert_eq!(wire.0[0], "list [\"Two Neighbours\", \"Two Neighbours\"]");
    assert_eq!(wire.0[1], "save 0 4-0-Friday key of 4-0-Friday");
    assert!(passed.notes.is_empty());
    // The server's own summary in its place, told as the save it is; the map's heroes.
    let mut list: Vec<MapSummary> = saves.iter().map(|f| f.kept.summary.clone()).collect();
    list[0].name = "The server's".to_owned();
    let heroes = SetupHeroes::default();
    told.selection = Some(0);
    let known = known(Some(&told), &list, &heroes);
    let mut hear = |event: Event| heard(&event, known, &mut screen, &mut passed);
    assert!(!hear(Event::Entry(0)) && !hear(Event::Entry(7)));
    let changed = SetupCause::Changed {};
    assert!(!hear(Event::State {
        cause: changed,
        name: None
    }));
    // Refused: a save gone, one of another version, each said; the setup goes on.
    let refused = |reason| Event::Refused {
        request: Some(Request::Select(Some(0))),
        reason,
    };
    for reason in [
        Refusal::NoSuchSave,
        Refusal::SaveUnreadable,
        Refusal::BadChoice,
    ] {
        assert!(!hear(refused(reason)));
    }
    let entry = screen.entry().unwrap();
    assert_eq!(
        (entry.file.as_str(), entry.name.as_str()),
        ("Friday.GM3", "The server's")
    );
    // Load, with no file to send.
    screen.press([500, 555]);
    screen.release();
    wire.0.clear();
    asked(&mut screen, &mut wire, (NO_MAPS, &saves), &mut passed);
    assert_eq!(wire.0.last().unwrap(), "load");
    // A save whose file went from the list since (never the screen's own): told.
    let gone = send(Ask::Save(1, "Gone.GM3".to_owned()), &mut wire, &saves);
    assert_eq!(gone, Err("Gone.GM3: no save listed".to_owned()));
}

#[test]
fn a_change_goes_as_the_wire_names_it() {
    // (The rows' presses are `h3-view`'s tests'; here each of the changes and its wire's.)
    let changes = [
        (Change::Town(Some(2)), "Town(Some(2))"),
        (Change::Hero(None), "Hero(None)"),
        (Change::Bonus(scenario::Bonus::Artifact), "Bonus(Artifact)"),
        (Change::Handicap(1), "Handicap(1)"),
    ];
    for (change, text) in changes {
        let mut wire = Asked::default();
        send(Ask::Set(1, change), &mut wire, &[]).unwrap();
        assert_eq!(wire.0, [format!("set 1 {text}")]);
    }
    let mut wire = Asked::default();
    for ask in [
        Ask::Panel(Panel::List),
        Ask::Panel(Panel::Options),
        Ask::Panel(Panel::Random),
        Ask::Colours([Some(1), Some(0), None, None, None, None, None, None]),
        Ask::Options(3, 9),
    ] {
        send(ask, &mut wire, &[]).unwrap();
    }
    let sent = [
        "panel 1",
        "panel 2",
        "panel 3",
        "colours [Some(1), Some(0)]",
        "options 3 9",
    ];
    assert_eq!(wire.0, sent);
}

#[test]
fn a_guest_hears_the_setup_the_list_the_lines_and_the_end() {
    let told = view(1);
    let list: Vec<_> = [map("Alpha"), map("Beta")]
        .iter()
        .map(link::summary)
        .collect();
    let heroes = link::heroes(&map("Beta").heroes);
    let known = known(Some(&told), &list, &heroes);
    let mut screen = single()
        .opened_network(Hovers::default(), setup(&told, false))
        .unwrap();
    let mut passed = Passed::default();
    let mut hear = |event: Event, screen: &mut Scenario| heard(&event, known, screen, &mut passed);
    assert!(!hear(Event::Joined(5), &mut screen));
    assert!(!hear(Event::List(0), &mut screen));
    assert!(!hear(Event::Heroes, &mut screen));
    // A piece the link has no more: none.
    assert!(!hear(Event::List(9), &mut screen));
    assert!(!hear(Event::List(0), &mut screen));
    let state = |cause, name: &str| Event::State {
        cause,
        name: Some(name.to_owned()),
    };
    hear(state(SetupCause::Joined { slot: 2 }, "Cid"), &mut screen);
    hear(state(SetupCause::Changed {}, ""), &mut screen);
    assert_eq!(screen.entry().unwrap().name, "Beta");
    assert_eq!(screen.entry().unwrap().heroes.offers[0][0], [7]);
    assert!(screen.showing());
    hear(state(SetupCause::Left { slot: 2 }, "Cid"), &mut screen);
    let (name, text) = ("Ann".to_owned(), "hello".to_owned());
    hear(
        Event::Said {
            slot: 0,
            name,
            text,
        },
        &mut screen,
    );
    hear(Event::Pinged(9), &mut screen);
    hear(state(SetupCause::HostLeft { slot: 0 }, "Eve"), &mut screen);
    for event in [
        Event::Listed,
        Event::Left,
        Event::Welcomed(Vec::new()),
        Event::Beginning,
    ] {
        assert!(!hear(event, &mut screen));
    }
    let lines = screen.chat_lines();
    let mark = "\u{2}";
    assert!(!lines.iter().any(|l| l.contains(mark)));
    assert_eq!(
        lines,
        [
            "Cid joined",
            "Cid left",
            "Ann: hello",
            "Server: 9 ms",
            "Eve left",
            "Ann hosts"
        ]
    );
    let refused = |request, reason| Event::Refused { request, reason };
    for event in [
        refused(Some(Request::Say), Refusal::TooManyLines),
        refused(Some(Request::Begin), Refusal::NoSelection),
        refused(None, Refusal::BadChoice),
    ] {
        assert!(!hear(event, &mut screen));
    }
    let seated = Event::Seated {
        game: 5,
        player: 1,
        colour: Some(1),
    };
    assert!(hear(seated, &mut screen));
    assert!(passed.begun && passed.changed);
    assert_eq!(passed.notes[1], "Begin refused: NoSelection");
    assert_eq!(passed.notes[3], "game 5 began, seated as player 1");
}

#[test]
fn a_line_of_the_wait_at_begin_is_kept_for_play_until_the_setup_goes_on() {
    let (goes_on, mut begins) = (view(1), view(1));
    begins.beginning = true;
    let opened = |view| {
        let screen = single().opened_network(Hovers::default(), setup(view, true));
        screen.unwrap()
    };
    let (before, during) = (opened(&goes_on), opened(&begins));
    let line = Event::Said {
        slot: 0,
        name: "Ann".to_owned(),
        text: "soon".to_owned(),
    };
    let state = Event::State {
        cause: SetupCause::Left { slot: 2 },
        name: None,
    };
    let mut said = Vec::new();
    // A line of the setup is the screen's alone (the original empties its chat at the start).
    waited(&line, Some(&goes_on), &before, &mut said);
    assert!(said.is_empty());
    waited(&line, Some(&begins), &during, &mut said);
    // Another slot's leaving is told while the game begins; a refusal ends the wait.
    waited(&state, Some(&begins), &during, &mut said);
    waited(&Event::Beginning, Some(&begins), &during, &mut said);
    assert_eq!(said, [(0, "soon".to_owned())]);
    waited(&state, Some(&goes_on), &during, &mut said);
    assert!(said.is_empty());
}

#[test]
fn the_ends_and_begin_s_refusals_are_the_original_s_boxes() {
    let told = view(1);
    let heroes = SetupHeroes::default();
    let known = known(Some(&told), &[], &heroes);
    let ends = [
        Event::Goodbye(GoodbyeReason::NoColour),
        Event::Goodbye(GoodbyeReason::Shutdown),
        Event::Lost("gone".to_owned()),
    ];
    for event in ends {
        let mut screen = single()
            .opened_network(Hovers::default(), setup(&told, true))
            .unwrap();
        let mut passed = Passed::default();
        assert!(heard(&event, known, &mut screen, &mut passed));
        assert!(passed.changed && !passed.begun);
    }
    // Without the boxes' texts the screen ends as they would.
    let mut screen = single()
        .opened_network(Hovers::default(), setup(&told, true))
        .unwrap();
    assert_eq!(screen.lost().ended, Some(Ended::Disconnected));
    assert_eq!(screen.late().ended, Some(Ended::Scenario(false)));
    let whys = [
        (Refusal::NoSelection, NotBegun::NoMap),
        (Refusal::NoColour, NotBegun::NoColour),
        (Refusal::TooFewPlayers, NotBegun::TooFew),
        (Refusal::OtherMap, NotBegun::Other),
        (Refusal::NoSuchSave, NotBegun::Gone),
        (Refusal::SaveUnreadable, NotBegun::Unreadable),
    ];
    for (reason, why) in whys {
        assert_eq!(not_begun(reason), why);
    }
}
