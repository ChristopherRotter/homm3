use super::super::tests::{GARRISON, VISITOR, at, bar, bar_texts, panel, timed, town, zone};
use super::super::{Ask, Input, Key, Opening, Popup, Screen, Town, Visit, Window, WindowKit};
use super::*;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Dialog;

use crate::garrison::Bar;
use crate::town::hover::ClickMap;
use crate::town::panel::TownLayout;
use crate::town::sequence::Shows;
use crate::town::{Buildings, Faction, PieceArt, Table, View};

/// The Castle Gate's piece's point (its zone 4 × 2 at (10, 20)).
const GATE: [i32; 2] = [11, 21];
/// A point of the view with no building.
const SKY: [i32; 2] = [700, 300];
/// The town list's first and second slots.
const SLOTS: [[i32; 2]; 2] = [[768, 446], [768, 478]];
/// A stack of the upper bar (its first slot) and Split.
const STACK: [i32; 2] = [340, 420];

struct Fixture {
    layout: TownLayout,
    texts: Catalogue,
    panel: Dialog,
    bar: Dialog,
    names: Vec<String>,
}

impl Fixture {
    fn new() -> Self {
        let mut texts = bar_texts();
        let json = r#"{ "map.town.gate.no-visitor": "Only visiting heroes" }"#;
        texts.packs.push(Pack::from_json("en", json).unwrap());
        Self {
            layout: TownLayout::parse(include_str!("../../../../../../map/layouts/town.toml"))
                .unwrap(),
            texts,
            panel: panel(),
            bar: bar(),
            names: ["Ashford", "Briarwood", "Coldpeak"]
                .map(String::from)
                .to_vec(),
        }
    }

    fn windows(&self) -> WindowKit<'_> {
        WindowKit {
            fort: &self.layout.fort,
            guild: &self.layout.guild,
            icons: "hallinfr.def",
            kingdom: &self.layout.kingdom_bar,
            smith: &self.layout.smith,
            transformer: &self.layout.transformer,
            creature_frame: self.layout.creature_frame,
        }
    }

    /// The town at `place` of `faction` with its building 22 (four frames), its visitor `visitor`.
    fn town(&self, faction: u8, place: Option<usize>, visitor: Option<&'static str>) -> Town<'_> {
        let table = Table {
            factions: vec![Faction {
                index: faction,
                background: "Back.pcx".to_string(),
                music: String::new(),
                display: Vec::new(),
                companions: Vec::new(),
                hall: None,
                pieces: vec![PieceArt {
                    building: 22,
                    def: "d22".to_string(),
                    x: 10,
                    y: 20,
                    outline: "o22".to_string(),
                }],
            }],
        };
        let standing = Buildings {
            standing: &[22],
            every_built: &[],
        };
        let view = View::load(&table, faction, standing, &|_| Some(4)).unwrap();
        let map = ClickMap::build(&view, &zone).unwrap();
        let mut town = town(view, map, &[22]);
        town.place = place;
        town.facts.faction = faction;
        town.facts.towns = &self.names;
        town.facts.garrison.army = Some(&GARRISON);
        town.facts.visitor.hero = visitor;
        town.facts.visitor.army = visitor.map(|_| &VISITOR[..]);
        town.music = "InfernoTown";
        town
    }

    /// The screen of the first of three towns with a visitor, the `after` facts given, played to
    /// 299.
    fn screen<'a>(&'a self, town: Town<'a>, after: Vec<Town<'a>>) -> Screen<'a> {
        let mut screen = Screen::open(Opening {
            town,
            after,
            outlines: true,
            pointer: [232, 470],
            poll_ms: 33,
            bugs: Bugs::Original,
            panel: &self.panel,
            bar: &self.bar,
            towns: 3,
            music: true,
            texts: &self.texts,
            hall: None,
            windows: Some(self.windows()),
        });
        screen.play(&[], 299).unwrap();
        screen
    }
}

fn play(screen: &mut Screen<'_>, t: u32, input: Input) {
    screen.play(&[timed(t, input)], t).unwrap();
}

#[test]
fn an_infernos_gate_opens_the_list_for_its_visitor_alone_and_a_box_without_one() {
    let f = Fixture::new();
    let s = f.screen(f.town(3, Some(0), Some("Visitor")), Vec::new());
    assert_eq!(s.ask(Input::Click(GATE)), Some(Ask::Gate));
    // Another faction's 22 is no gate; on another player's turn the list still opens (design-m8
    // §8.25: its OK is the host's never to enable).
    let s = f.screen(f.town(1, Some(0), Some("Visitor")), Vec::new());
    assert_ne!(s.ask(Input::Click(GATE)), Some(Ask::Gate));
    let mut s = f.screen(f.town(3, Some(0), Some("Visitor")), Vec::new());
    s.wait();
    assert_eq!(s.ask(Input::Click(GATE)), Some(Ask::Gate));
    // No visitor, though the garrison holds a hero: GENRLTXT 127's OK box (recorded,
    // `gate-none`), its close no hover (the click's text kept).
    let mut town = f.town(3, Some(0), None);
    town.facts.garrison.hero = Some("Inside");
    let mut s = f.screen(town, Vec::new());
    assert_eq!(s.ask(Input::Click(GATE)), None);
    play(&mut s, 400, Input::Click(GATE));
    let shown = |p: &Popup| match &p.shows {
        Shows::Message { text, picture, at } => (text.clone(), *picture, *at),
        _ => panic!("no message"),
    };
    let popup = s.popup.as_ref().unwrap();
    assert_eq!(
        shown(popup),
        ("Only visiting heroes".to_string(), None, [-1, -1])
    );
    assert!(!popup.held);
    play(&mut s, 500, Input::Pointer(SKY));
    play(&mut s, 700, Input::KeyDown(Key::Return));
    play(&mut s, 750, Input::KeyUp(Key::Return));
    assert!(s.popup.is_none());
    assert_eq!(s.seen, GATE, "no hover");
}

#[test]
fn the_list_holds_the_screen_and_its_cancel_draws_the_view_again() {
    // Recorded, `gate-list`: the deadline kept under it, at Cancel's click `town_screen_refresh`
    // (the view's counters a step on), the hover where the mouse moved, the steps overdue; by
    // Escape no hover.
    let f = Fixture::new();
    let mut s = f.screen(f.town(3, Some(0), Some("Visitor")), Vec::new());
    play(&mut s, 400, Input::Click(GATE));
    assert_eq!(s.window(), Some(Window::Gate));
    assert!(at(&s, 400).contains(&"top gate".to_string()));
    assert_eq!(s.next_due(), None);
    let due = s.deadline();
    s.play(&[], 890).unwrap();
    assert_eq!(s.deadline(), due);
    let drawn = |s: &Screen<'_>, t: u32| {
        let lines = at(s, t);
        lines.iter().filter(|l| l.starts_with("counters")).count()
    };
    play(&mut s, 895, Input::Pointer(SKY));
    play(&mut s, 900, Input::Release(SKY));
    s.window_closed(900, false).unwrap();
    assert!(at(&s, 900).contains(&"top town".to_string()));
    assert_eq!(s.seen, SKY, "hovered there");
    assert!(drawn(&s, 900) >= 2, "the refresh, then the steps due");
    assert!(s.deadline() > 900);
    assert_eq!((s.shown_place(), s.list().1), (Some(0), Some(0)));
    play(&mut s, 1200, Input::Click(GATE));
    play(&mut s, 1300, Input::Pointer(SKY));
    play(&mut s, 1310, Input::KeyUp(Key::Escape));
    s.window_closed(1310, false).unwrap();
    assert_eq!(s.seen, GATE, "no hover after a key");
}

#[test]
fn the_ok_shows_the_town_chosen_as_a_switch_and_leaves_the_lists_place() {
    // Recorded, `gate-jump`: the OK's click at 900, the busy cursor, the old screen faded out to
    // 1 050, the load, whole at 1 150; the arriving visitor's box then; the list's place the town
    // left's (0x6AAA50), its slot nothing, Down from it.
    let f = Fixture::new();
    let after = vec![
        f.town(3, Some(2), Some("Visitor")),
        f.town(3, Some(1), None),
    ];
    let mut s = f.screen(f.town(3, Some(0), Some("Visitor")), after);
    play(&mut s, 400, Input::Click(GATE));
    play(&mut s, 900, Input::Click([294, 482]));
    s.visit(vec![Visit::Box("power".to_string(), None)]);
    s.window_closed(900, true).unwrap();
    assert!(s.switching());
    assert_eq!(s.shown_place(), Some(0), "the old town until the load");
    assert!(at(&s, 900).contains(&"list 0 0".to_string()));
    assert!(at(&s, 900).contains(&"cursor 1 1 10 21".to_string()));
    s.play(&[], 1049).unwrap();
    assert_eq!((s.taken(), s.fading_out()), (0, Some(2)));
    s.play(&[], 1050).unwrap();
    assert_eq!((s.taken(), s.shown_place()), (1, Some(2)));
    assert_eq!(s.list(), (0, Some(0)), "the frame on the town left");
    assert!(at(&s, 1050).contains(&"music InfernoTown 0 1".to_string()));
    assert!(s.popup.is_none());
    s.play(&[], 1150).unwrap();
    assert!(!s.switching());
    assert!(s.popup.is_some(), "the visit's box at the fade in's end");
    let due = s.deadline();
    s.play(&[], 1390).unwrap();
    assert_eq!(s.deadline(), due, "no step under it");
    play(&mut s, 1400, Input::KeyDown(Key::Return));
    play(&mut s, 1450, Input::KeyUp(Key::Return));
    assert!(s.popup.is_none());
    assert!(s.deadline() > 1450, "the steps due at its close");
    // The slot of the town left does nothing, the frame's own; Up nothing above it; Down the
    // next from it, the list's place the town's shown again.
    assert_eq!(s.switch_place(Input::Click(SLOTS[0])), None);
    assert_eq!(s.switch_place(Input::Click(SLOTS[1])), Some(1));
    assert_eq!(s.switch_place(Input::KeyUp(Key::Up)), None);
    play(&mut s, 1800, Input::KeyUp(Key::Down));
    assert_eq!(s.shown_place(), Some(2));
    s.play(&[], 2050).unwrap();
    assert_eq!((s.shown_place(), s.list().1), (Some(1), Some(1)));
    assert!(s.popup.is_none(), "a switch by the list visits nothing");
}

#[test]
fn a_jump_moves_the_list_to_the_town_shown_in_the_clients_profile() {
    // MCL-Q320 (b) (the user, 2026-12-22): the frame on the town jumped to from its load, its
    // slot nothing, the slot of the town left the way back, Up from the town shown; the list's top
    // moved as little as shows it, none for a town not in the list.
    let f = Fixture::new();
    let mut s = f.screen(
        f.town(3, Some(0), Some("Visitor")),
        vec![f.town(3, Some(2), Some("Visitor"))],
    );
    s.opening.bugs = Bugs::Fixed;
    play(&mut s, 400, Input::Click(GATE));
    play(&mut s, 900, Input::Click([294, 482]));
    s.window_closed(900, true).unwrap();
    assert_eq!(s.list(), (0, Some(0)), "the old frame until the load");
    s.play(&[], 1200).unwrap();
    assert_eq!((s.list(), s.shown_place()), ((0, Some(2)), Some(2)));
    assert_eq!(s.switch_place(Input::Click(SLOTS[0])), Some(0));
    assert_eq!(s.switch_place(Input::KeyUp(Key::Up)), Some(1));
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), None);
    for (top, place, now) in [(0, 5, 3), (4, 1, 1), (1, 3, 1), (2, 2, 2)] {
        let got = listed((top, Some(0)), Some(place), Bugs::Fixed);
        assert_eq!(got, (now, Some(place)));
    }
    assert_eq!(listed((1, Some(0)), None, Bugs::Fixed), (1, Some(0)));
}

#[test]
fn a_jump_from_a_town_outside_the_list_hides_its_frame_still() {
    // An ally's town at its visit (design-m7 §7.30): the list's place none before the jump and
    // after it; Down shows the list's first town.
    let f = Fixture::new();
    let after = vec![f.town(3, Some(1), Some("Visitor"))];
    let mut s = f.screen(f.town(3, None, Some("Visitor")), after);
    play(&mut s, 400, Input::Click(GATE));
    s.window_closed(400, true).unwrap();
    s.play(&[], 650).unwrap();
    assert_eq!((s.shown_place(), s.list().1), (Some(1), None));
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), Some(0));
}

#[test]
fn a_jump_with_splits_mode_on_clears_it_with_the_selection_at_the_load() {
    // The original keeps +0x1C4 and reads the selected bar the load cleared (0x5D54B0: the
    // address 0 + 0x6C); ours clears both.
    let f = Fixture::new();
    let after = vec![f.town(3, Some(1), Some("Visitor"))];
    let mut s = f.screen(f.town(3, Some(0), Some("Visitor")), after);
    play(&mut s, 400, Input::Click(STACK));
    assert_eq!(s.selected.map(|(bar, _)| bar), Some(Bar::Upper));
    s.split = true;
    play(&mut s, 500, Input::Click(GATE));
    s.window_closed(500, true).unwrap();
    s.play(&[], 649).unwrap();
    assert!(s.split && s.selected.is_some());
    s.play(&[], 650).unwrap();
    assert_eq!((s.split, s.selected), (false, None));
    assert!(at(&s, 650).contains(&"split 0".to_string()));
}

#[test]
fn a_jump_without_its_facts_is_not_modelled() {
    let f = Fixture::new();
    let mut s = f.screen(f.town(3, Some(0), Some("Visitor")), Vec::new());
    play(&mut s, 400, Input::Click(GATE));
    let err = s.window_closed(400, true).unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 400 ms: the Castle Gate's jump without the facts after it is not modelled yet"
    );
}
