//! A Shipyard's boat dialog (E24 M6 T6a, design-m6 §6.31): opened in the step's millisecond in
//! place of a question's box, its boat stepped every 100 ms on the map's frame deadline, its status
//! line over its items, Build's answer the boat put on its tile and the price paid at the close,
//! Cancel's nothing, the right button nothing; a neutral one flagged first.

use super::*;

use h3_ui::message::{Key, Style};
use h3_ui::shipyard::{self as dialog, BUILD, CANCEL, Texts};

use super::hosted::{hero_status, town_status};
use super::turns::{laid, started_by};
use crate::live::{ChosenHero, ChosenTown, Selected};
use crate::reach::Hosted;
use crate::replay::Replay;
use crate::sound::Cue;

/// The sequences' situations, timelines and kept live parts (their inputs and times the committed
/// `clients/map/sequences.toml`'s, [`SEQUENCES`]).
const SHIPYARDS: [(&str, &str, &str, &str); 5] = [
    (
        "shipyard-build",
        include_str!("../../../../../map/situations/seq-shipyard.toml"),
        include_str!("../../../../../map/timelines/shipyard-build.txt"),
        include_str!("../../../../../map/timelines/shipyard-build-live.toml"),
    ),
    (
        "shipyard-cancel",
        include_str!("../../../../../map/situations/seq-shipyard.toml"),
        include_str!("../../../../../map/timelines/shipyard-cancel.txt"),
        include_str!("../../../../../map/timelines/shipyard-cancel-live.toml"),
    ),
    (
        "shipyard-hover",
        include_str!("../../../../../map/situations/seq-shipyard.toml"),
        include_str!("../../../../../map/timelines/shipyard-hover.txt"),
        include_str!("../../../../../map/timelines/shipyard-hover-live.toml"),
    ),
    (
        "shipyard-right",
        include_str!("../../../../../map/situations/seq-shipyard.toml"),
        include_str!("../../../../../map/timelines/shipyard-right.txt"),
        include_str!("../../../../../map/timelines/shipyard-right-live.toml"),
    ),
    (
        "shipyard-flag",
        include_str!("../../../../../map/situations/seq-shipyard-flag.toml"),
        include_str!("../../../../../map/timelines/shipyard-flag.txt"),
        include_str!("../../../../../map/timelines/shipyard-flag-live.toml"),
    ),
];

/// The Shipyard's entrance, above the hero's (6, 8).
const ENTRANCE: Pos = Pos { x: 6, y: 7, z: 0 };
/// Its boat tile.
const TILE: Pos = Pos { x: 4, y: 6, z: 0 };
/// The Shipyard: the map's fifth object (three heroes and a town before it), flagged Red's.
const FLAG: (usize, u8) = (4, 0);
/// Build's and Cancel's middles on the screen.
const ON_BUILD: [i32; 2] = [309, 433];
const ON_CANCEL: [i32; 2] = [491, 433];

/// The dialog as the adapter opens it, its texts their own.
fn opened() -> Arc<ShipyardOpen> {
    let layout =
        AdventureLayout::parse(include_str!("../../../../../map/layouts/adventure.toml")).unwrap();
    let facts = crate::shipyard::dialog(&layout.shipyard, 8, crate::shipyard::PRICE);
    let texts = Texts {
        title: String::from("BUILD"),
        cost: String::from("COST"),
        build: String::from("B"),
        cancel: String::from("C"),
    };
    let window = dialog::layout(&layout.shipyard, &facts, &texts, (dialog::PLACE, 0));
    Arc::new(ShipyardOpen::new(window, &facts, &texts))
}

/// A sequence's find as the binary builds it: the Shipyard's question, its dialog in place of its
/// box, Build's answer the boat and the price; a neutral one's flag first.
fn found(id: &str) -> Found {
    let question = Question {
        window: false,
        shipyard: Some(opened()),
        hosted: None,
        asked: laid("", Style::OkCancel),
        chooses: false,
        yes: Some(Answer {
            gain: Gain {
                resources: crate::shipyard::paid(crate::shipyard::PRICE),
                ..Gain::default()
            },
            boat: Some(crate::shipyard::boat(TILE)),
            ..Answer::default()
        }),
        no: Some(Answer::default()),
        attacker: None,
        second: None,
    };
    Found {
        marked: None,
        at: ENTRANCE,
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: Some(question),
        flag: (id == "shipyard-flag").then_some(FLAG),
        fight: None,
        walk: None,
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }
}

/// A Shipyard sequence's start, its actions, its end and its timeline.
pub(super) fn sailing(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let entry = SHIPYARDS.iter().find(|(s, ..)| *s == id).unwrap();
    let (mut start, actions, ms, timeline) = started_by(sequences.get(id).unwrap(), entry);
    start.finds = vec![found(id)];
    (start, actions, ms, timeline)
}

#[test]
fn replays_the_recorded_dialogs() {
    for (id, ..) in SHIPYARDS {
        let (start, actions, ms, timeline) = sailing(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
    }
}

/// The loop of a Shipyard sequence run to `until` with its actions.
fn run_to(id: &str, until: u32) -> Loop {
    let (start, actions, _, _) = sailing(id);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The dialog drawn, none without one.
fn shown(l: &Loop) -> Option<Arc<ShipyardOpen>> {
    l.drawn().shipyard.clone()
}

#[test]
fn the_dialog_opens_steps_and_names_its_buttons() {
    // `shipyard-hover`: open at 100 at frame 0, the boat's next frame at 180 and every 100 ms
    // after (the map's deadline, not its 180); Build's text at 300, Cancel's at 400, none over
    // the boat at 500; the map's objects never stepped under it.
    let l = run_to("shipyard-hover", 100);
    let open = shown(&l).unwrap();
    assert_eq!((open.frame(), open.status()), (0, ""));
    let l = run_to("shipyard-hover", 180);
    assert_eq!(shown(&l).unwrap().frame(), 1);
    let l = run_to("shipyard-hover", 380);
    assert_eq!(shown(&l).unwrap().frame(), 3);
    let l = run_to("shipyard-hover", 300);
    assert_eq!(shown(&l).unwrap().status(), "B");
    let l = run_to("shipyard-hover", 400);
    assert_eq!(shown(&l).unwrap().status(), "C");
    let mut l = run_to("shipyard-hover", 500);
    assert_eq!(shown(&l).unwrap().status(), "");
    assert_eq!(l.state(500).objects, 0);
    // Enter's press draws Build down, its release builds: the dialog gone, the price paid, the
    // boat on its tile at the next draw.
    l.run(501, &[Action::BoxKey(Key::Ok)]).unwrap();
    assert!(shown(&l).unwrap().window.message.shown.state(BUILD).pressed);
    l.run(502, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(shown(&l).is_none() && l.shipyarding.is_none());
    assert_eq!(l.drawn().kingdom.resources, [10, 10, 20, 10, 10, 10, 19000]);
    assert!(l.boats.empty.iter().any(|b| b.at == TILE));
}

#[test]
fn cancel_builds_nothing_and_the_right_button_nothing() {
    // `shipyard-right`: the right button's press and release on Build change nothing; Cancel's
    // click at 800 closes it with nothing built or paid.
    let l = run_to("shipyard-right", 450);
    let open = shown(&l).unwrap();
    assert!(!open.window.message.shown.state(BUILD).pressed);
    let l = run_to("shipyard-right", 800);
    assert!(shown(&l).is_none());
    assert!(!l.boats.empty.iter().any(|b| b.at == TILE));
    assert_eq!(l.drawn().kingdom.resources, [20, 10, 20, 10, 10, 10, 20000]);
    // A click's press on Cancel and a move off it: nothing clicked.
    let mut l = run_to("shipyard-right", 300);
    l.run(301, &[Action::Press(ON_CANCEL)]).unwrap();
    assert!(
        shown(&l)
            .unwrap()
            .window
            .message
            .shown
            .state(CANCEL)
            .pressed
    );
    l.run(302, &[Action::Pointer(ON_BUILD)]).unwrap();
    l.run(303, &[Action::Release(ON_BUILD)]).unwrap();
    assert!(shown(&l).is_some());
    // Held by the left button and the right one released over it: clicked (E24 M6 T9, §6.63).
    l.run(304, &[Action::Press(ON_CANCEL)]).unwrap();
    l.run(305, &[Action::RightRelease]).unwrap();
    assert!(shown(&l).is_none());
}

#[test]
fn a_neutral_shipyard_flagged_before_its_dialog() {
    // `shipyard-flag`: Red's at 100 in memory, drawn at the dialog's close (Escape at 860).
    let l = run_to("shipyard-flag", 100);
    assert!(shown(&l).is_some());
    assert_eq!(l.owners.to_vec(), [(FLAG.0, Some(FLAG.1))]);
    let l = run_to("shipyard-flag", 860);
    assert!(shown(&l).is_none());
    assert_eq!(l.drawn().minimap.owners, l.owners);
}

#[test]
fn a_hosted_dialogs_answer_is_the_hosts() {
    // Live (E24 M5 T4b): Build's answer asked of the host, the dialog gone; nothing shown until
    // it is given.
    let mut l = run_to("shipyard-build", 500);
    if let Some(shipyarding) = &mut l.shipyarding {
        shipyarding.question.yes = None;
        shipyarding.question.hosted = Some(0);
    }
    l.host = Some(Arc::new(Hosted::default()));
    l.run(600, &[Action::Click(ON_BUILD)]).unwrap();
    assert!(shown(&l).is_none());
    assert_eq!(
        l.answer_asked().map(|a| a.asked),
        Some(AnswerKey {
            find: 0,
            nth: 0,
            pick: Pick::Yes,
        })
    );
    assert!(!l.boats.empty.iter().any(|b| b.at == TILE));
}

/// The press samples of a Shipyard sequence run with the map's sound to `until`, `change`d first
/// (the actions `more` after the sequence's), by their milliseconds.
fn presses(
    id: &str,
    until: u32,
    change: impl FnOnce(&mut Start),
    more: &[(u32, Action)],
) -> Vec<u32> {
    let (mut start, actions, _, _) = sailing(id);
    let tiles = crate::sound::tests::tiles(36, |_, _| 1, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(tiles));
    change(&mut start);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let last = more.iter().map(|&(t, _)| t).max().unwrap_or(0).max(until);
    for t in 1..=last {
        let mut at: Vec<Action> = actions.get(&t).cloned().unwrap_or_default();
        at.extend(more.iter().filter(|&&(m, _)| m == t).map(|&(_, a)| a));
        l.run(t, &at).unwrap();
    }
    l.take_cues()
        .iter()
        .filter(|(_, c)| matches!(c, Cue::Effect { name, .. } if name == h3_ui::press::SAMPLE))
        .map(|&(t, _)| t)
        .collect()
}

#[test]
fn its_buttons_give_the_press_sample_a_disabled_build_none() {
    // E24 M7 T8b (`docs/08-work-process.md`, "Sounds"): Build's click at 600 its `button.wav`
    // once; Escape's down at 600 Cancel's; the right button's press on Build none, Cancel's click
    // at 800 its own; the mouse off a held Cancel and back over it its own again.
    assert_eq!(presses("shipyard-build", 700, |_| {}, &[]), [600]);
    assert_eq!(presses("shipyard-cancel", 700, |_| {}, &[]), [600]);
    assert_eq!(presses("shipyard-right", 900, |_| {}, &[]), [800]);
    let held = [
        (301, Action::Press(ON_CANCEL)),
        (302, Action::Pointer(ON_BUILD)),
        (303, Action::Pointer(ON_CANCEL)),
        (304, Action::Pointer(ON_BUILD)),
        (305, Action::Release(ON_BUILD)),
    ];
    assert_eq!(presses("shipyard-right", 300, |_| {}, &held), [301, 303]);
    // Build disabled (not the map's: its visit opens it only when the treasury pays): its click
    // and Enter none.
    let disabled = |start: &mut Start| {
        let open = Arc::make_mut(
            start.finds[0]
                .ask
                .as_mut()
                .and_then(|q| q.shipyard.as_mut())
                .unwrap(),
        );
        open.window
            .message
            .shown
            .states
            .entry(BUILD)
            .or_default()
            .disabled = true;
    };
    let tried = [
        (301, Action::Click(ON_BUILD)),
        (302, Action::BoxKey(Key::Ok)),
        (303, Action::BoxKeyUp(Key::Ok)),
    ];
    assert!(presses("shipyard-right", 300, disabled, &tried).is_empty());
}

/// The map of [`hovering_start`] (E24 M6 T9, design-m6 §6.65): an ally's Shipyard, its entrance
/// (6, 2), its body (5, 2), Red's hero A (4, 3) selected; `finds` told. The recorded clicks
/// (`shipyard-click` and its five kin) are compared by the harness, which has the objects' tiles.
fn beside(finds: Vec<Found>) -> Start {
    let mut start = hovering_start(false);
    start.finds = finds;
    start
}

/// The Shipyard's body on the screen.
fn body() -> [i32; 2] {
    on(5, 2)
}

/// The Shipyard's find on its entrance (6, 2): the boat dialog, or a box alone.
fn used(dialog: bool) -> Found {
    let mut told = found("");
    told.at = Pos { x: 6, y: 2, z: 0 };
    if !dialog {
        let boxed = laid("told", Style::Ok);
        told.first = vec![(Arc::clone(&boxed), Gain::default())];
        (told.again, told.ask) = (Some(boxed), None);
    }
    told
}

#[test]
fn a_click_on_the_team_s_shipyard_shows_its_visit_without_a_walk() {
    use crate::hover::frame;
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut l = Loop::start(rules(bugs), &beside(vec![used(true)])).unwrap();
        let (hero, resources) = (l.hero, l.kingdom.resources);
        l.run(1, &[Action::Pointer(body())]).unwrap();
        assert_eq!((l.cursor.frame, l.action), (frame::BOARD, USE_SHIPYARD));
        l.run(2, &[Action::Click(body())]).unwrap();
        assert!(shown(&l).is_some() && l.lifted);
        assert_eq!((l.cursor.frame, l.hero), (frame::ARROW, hero));
        // Build: the boat, the price; the bar keeps the old number in the original (a slip), the
        // mouse looks at the map again at its next move alone.
        l.run(3, &[Action::Click(ON_BUILD)]).unwrap();
        assert!(shown(&l).is_none() && l.boats.empty.iter().any(|b| b.at == TILE));
        assert_ne!(l.kingdom.resources, resources);
        let drawn = l.drawn.kingdom.resources;
        let bar = if bugs == Bugs::Fixed {
            l.kingdom.resources
        } else {
            resources
        };
        assert_eq!(drawn, bar, "{bugs:?}");
        assert_eq!((l.action, l.column, l.shipyard), (-1, None, None));
        // (The click lifted the hero, the view centred on it.)
        let body = on(5 - l.view.x, 2 - l.view.y);
        l.run(4, &[Action::Pointer(body)]).unwrap();
        assert_eq!(l.action, USE_SHIPYARD);
        // Built once, a recording tells it nothing more.
        l.run(5, &[Action::Click(body)]).unwrap();
        assert!(shown(&l).is_none() && l.shipyard.is_none());
    }
    // A box: gone by its OK, the map as before.
    let mut l = Loop::start(rules(Bugs::Original), &beside(vec![used(false)])).unwrap();
    l.run(1, &[Action::Pointer(body())]).unwrap();
    l.run(2, &[Action::Click(body())]).unwrap();
    assert!(l.boxed() && l.shipyard.is_some());
    l.run(3, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(4, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(!l.boxed() && l.shipyard.is_none());
    // A recording without its find is refused.
    let mut l = Loop::start(rules(Bugs::Original), &beside(Vec::new())).unwrap();
    l.run(1, &[Action::Pointer(body())]).unwrap();
    assert!(l.run(2, &[Action::Click(body())]).is_err());
}

#[test]
fn a_clicked_shipyard_is_asked_of_the_host_and_so_is_its_boat() {
    let mut start = beside(Vec::new());
    start.live = true;
    start.host = Some(Hosted::default());
    let actions = BTreeMap::from([
        (1, vec![Action::Pointer(body())]),
        (2, vec![Action::Click(body())]),
        (5, vec![Action::Click(ON_BUILD)]),
    ]);
    let run = || {
        let mut replay = Replay::new(rules(Bugs::Fixed), &start, actions.clone()).unwrap();
        replay.at(3).unwrap();
        let asked = replay.shipyard_asked().unwrap();
        assert_eq!((asked.at, asked.tile), (2, [5, 2, 0]));
        assert!(replay.at(3).unwrap().drawn.shipyard.is_none());
        (replay, asked)
    };
    let (mut replay, asked) = run();
    let mut told = used(true);
    if let Some(question) = &mut told.ask {
        (question.yes, question.hosted) = (None, Some(0));
    }
    replay.add_shipyard(&asked, Some(&told));
    assert!(replay.shipyard_asked().is_none());
    assert!(replay.at(4).unwrap().drawn.shipyard.is_some());
    replay.at(6).unwrap();
    let answer = replay.answer_asked().unwrap();
    assert_eq!((answer.at, answer.asked.pick), (5, Pick::Yes));
    // None of the host's: nothing shows, the map goes on.
    let (mut replay, asked) = run();
    replay.add_shipyard(&asked, None);
    assert!(replay.at(6).unwrap().drawn.shipyard.is_none());
    assert!(replay.answer_asked().is_none());
}

#[test]
fn a_clicked_shipyard_selects_a_hero_first_or_the_next_town() {
    // `mobilize_hero` 0x4175E0 with 0, 0, 1: without a selected hero the first that can move, with
    // none the town after the selected one, the first without one.
    let at = |x, y| Hero {
        at: Pos { x, y, z: 0 },
        facing: Direction::South,
    };
    let clicked = |selected: Selected, movable: bool| {
        let mut start = beside(vec![used(false)]);
        start.heroes = vec![at(4, 3), at(7, 3)];
        start.hero = None;
        start.kingdom.selected = selected;
        for hero in &mut start.kingdom.heroes {
            hero.movable = movable;
        }
        start.chosen.heroes = vec![Some(ChosenHero {
            hero: 0,
            status: hero_status(16, false, 10),
            path: Vec::new(),
        })];
        start.chosen.towns = vec![Some(ChosenTown {
            at: Pos { x: 3, y: 2, z: 0 },
            status: town_status(30),
        })];
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        l.run(1, &[Action::Pointer(body())]).unwrap();
        assert_eq!(l.action, USE_SHIPYARD);
        l.run(2, &[Action::Click(body())]).unwrap();
        assert!(l.boxed());
        l
    };
    let l = clicked(Selected::Town(0), true);
    assert_eq!((l.kingdom.selected, l.index), (Selected::Hero(0), Some(0)));
    let l = clicked(Selected::Town(0), false);
    assert_eq!((l.kingdom.selected, l.index), (Selected::Town(0), None));
    let l = clicked(Selected::None, false);
    assert_eq!(l.kingdom.selected, Selected::Town(0));
}
