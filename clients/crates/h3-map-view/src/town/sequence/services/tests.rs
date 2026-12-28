//! The Blacksmith's and the Skeleton Transformer's dialogs over the screen, the left click's boxes.
use super::super::tests::{at, bar, panel, zone};
use super::super::{Given, Opening, Timed, Town};
use super::*;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Dialog, Item};

use crate::town::describe;
use crate::town::dwelling::TownCreatures;
use crate::town::hover::{ClickMap, Facts, Side};
use crate::town::panel::TownLayout;
use crate::town::sequence::Picture;
use crate::town::transformer::{GIVEN, HOLDING, Step, slot_ids};
use crate::town::{Buildings, Faction, PieceArt, Table, View};

/// The view's buildings: the Blacksmith, the Silo, the building 22, the Tavern and the
/// Marketplace, each a piece 100 apart from (10, 20) with a zone of 4 × 2.
const PIECES: [u8; 5] = [16, 15, 22, 5, 14];
/// A point on each piece's zone, in `PIECES`' order.
const ON: [[i32; 2]; 5] = [[11, 21], [111, 21], [211, 21], [311, 21], [411, 21]];
/// The visitor's army: Pikemen, Skeletons, a Green Dragon.
const ARMY: [[i32; 2]; 7] = [
    [0, 12],
    [56, 9],
    [26, 1],
    [-1, 0],
    [-1, 0],
    [-1, 0],
    [-1, 0],
];
/// The same army after the dragon became a Bone Dragon.
const AFTER: [[i32; 2]; 7] = [
    [0, 12],
    [56, 9],
    [68, 1],
    [-1, 0],
    [-1, 0],
    [-1, 0],
    [-1, 0],
];

/// A bar's army, none.
type Army<'a> = Option<&'a [[i32; 2]]>;

struct Fixture {
    layout: TownLayout,
    texts: Catalogue,
    panel: Dialog,
    bar: Dialog,
    /// The Castle's, the Stronghold's and the Necropolis's roles (E24 M7 T8, R2-4: the records'
    /// smiths and Transformer).
    creatures: [TownCreatures; 3],
}

impl Fixture {
    fn new() -> Self {
        let json = concat!(
            r#"{ "map.town.smith-visitors": "Visitors only: {{name}}", "#,
            r#""map.town.smith-bought": "{{name}} purchased", "#,
            r#""map.town.smith-buy": "Build {{name}}", "creature.146": "Ballista", "#,
            r#""map.town.transformer-select": "Select {{name}}", "#,
            r#""map.town.transformer-will": "{{name}} into {{target}}", "#,
            r#""map.town.transformer-help": "help", "artifact-text.4": "A ballista." }"#,
        );
        Self {
            layout: TownLayout::parse(include_str!("../../../../../../map/layouts/town.toml"))
                .unwrap(),
            texts: Catalogue {
                packs: vec![Pack::from_json("en", json).unwrap()],
            },
            panel: panel(),
            bar: bar(),
            creatures: [(vec![16], None), (vec![16, 22], None), (vec![16], Some(22))].map(
                |(smiths, transformer)| TownCreatures {
                    smiths,
                    transformer,
                    ..TownCreatures::default()
                },
            ),
        }
    }

    fn kit(&self) -> WindowKit<'_> {
        WindowKit {
            fort: &self.layout.fort,
            guild: &self.layout.guild,
            icons: "hallcstl.def",
            kingdom: &self.layout.kingdom_bar,
            smith: &self.layout.smith,
            transformer: &self.layout.transformer,
            creature_frame: self.layout.creature_frame,
        }
    }
}

/// The town of `faction` with `PIECES` standing, its visitor's army `visitor` (a hero with it),
/// its garrison's `garrison`.
fn town<'a>(f: &'a Fixture, faction: u8, (visitor, garrison): (Army<'a>, Army<'a>)) -> Town<'a> {
    let pieces: Vec<PieceArt> = (0..)
        .zip(PIECES)
        .map(|(n, building)| PieceArt {
            building,
            def: format!("d{building}"),
            x: 10 + 100 * n,
            y: 20,
            outline: format!("o{building}"),
        })
        .collect();
    let table = Table {
        factions: vec![Faction {
            index: faction,
            background: "Back.pcx".to_string(),
            music: String::new(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces,
        }],
    };
    let buildings = Buildings {
        standing: &PIECES,
        every_built: &[],
    };
    let view = View::load(&table, faction, buildings, &|_| Some(4)).unwrap();
    let map = ClickMap::build(&view, &zone).unwrap();
    Town {
        view,
        buildings,
        map,
        place: None,
        facts: Facts {
            faction,
            standing: &PIECES,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: Side {
                hero: None,
                army: garrison,
            },
            visitor: Side {
                hero: visitor.map(|_| "Orrin"),
                army: visitor,
            },
            creatures: &f.creatures[match faction {
                6 => 1,
                4 => 2,
                _ => 0,
            }],
            ally: false,
            visitor_ally: false,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "",
    }
}

/// The screen opened over `town` (with the windows' art when `windows`), its first steps run.
fn screen<'a>(f: &'a Fixture, town: Town<'a>, windows: bool) -> Screen<'a> {
    let mut s = Screen::open(Opening {
        town,
        after: Vec::new(),
        outlines: true,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel: &f.panel,
        bar: &f.bar,
        towns: 1,
        music: false,
        texts: &f.texts,
        hall: None,
        windows: windows.then(|| f.kit()),
    });
    s.play(&[], 299).unwrap();
    s
}

fn play(screen: &mut Screen<'_>, t: u32, input: Input) -> Result<(), Unmodelled> {
    screen.play(&[Timed { at: t, input }], t)
}

fn smith_facts(buy: bool, frames: u32) -> SmithFacts {
    SmithFacts {
        viewer: 0,
        building: 16,
        machine: Machine {
            creature: 146,
            def: "smbal.def".to_string(),
            artifact: 4,
            price: 2500,
        },
        frames,
        buy,
    }
}

fn transformer_facts() -> TransformerFacts {
    TransformerFacts {
        viewer: 0,
        sale: Sale {
            into: 56,
            dragons_into: 68,
            dragons: vec![26],
        },
        deaths: [
            (0, "pikekill.wav"),
            (26, "gdrgkill.wav"),
            (56, "skelkill.wav"),
        ]
        .map(|(c, name)| (c, name.to_string()))
        .into(),
    }
}

/// The centre of the open window's item `id`.
fn centre(s: &Screen<'_>, id: u16) -> [i32; 2] {
    let dialog = s.window_open().unwrap().dialog;
    let ([x, y], [w, h]) = dialog.item(id).and_then(Item::area).unwrap();
    [dialog.place[0] + x + w / 2, dialog.place[1] + y + h / 2]
}

/// The open window's text of item `id`.
fn text(s: &Screen<'_>, id: u16) -> String {
    let shown = s.window_open().unwrap().shown;
    shown.texts.get(&id).cloned().unwrap_or_default()
}

/// A point on the Transformer's slot of `side`.
fn slot(f: &Fixture, (side, k): (usize, usize)) -> [i32; 2] {
    let layout = &f.layout.transformer;
    let [x, y] = layout.sides[side][k];
    [layout.place[0] + x + 10, layout.place[1] + y + 10]
}

/// The centre of the Transformer's item `id`.
fn button(f: &Fixture, id: u16) -> [i32; 2] {
    let layout = &f.layout.transformer;
    let item = layout.items.iter().find(|i| i.id() == id).unwrap();
    let ([x, y], [w, h]) = item.area().unwrap();
    [layout.place[0] + x + w / 2, layout.place[1] + y + h / 2]
}

/// The Blacksmith opened by a click on its building at 300.
fn smith_opened(f: &Fixture, buy: bool, frames: u32) -> Screen<'_> {
    let mut s = screen(f, town(f, 0, (Some(&ARMY), None)), true);
    assert_eq!(s.ask(Input::Click(ON[0])), Some(Ask::Smith(16)));
    s.give_window(Given::Smith(smith_facts(buy, frames)));
    play(&mut s, 300, Input::Click(ON[0])).unwrap();
    s
}

#[test]
fn a_left_click_s_box_without_a_visitor_or_on_a_building_that_opens_nothing() {
    let f = Fixture::new();
    // A Stronghold's Ballista Yard without a visitor: the Blacksmith's box, nothing asked.
    let mut s = screen(&f, town(&f, 6, (None, None)), true);
    assert_eq!(s.ask(Input::Click(ON[2])), None);
    play(&mut s, 300, Input::Click(ON[2])).unwrap();
    let name = describe::name(6, 16, &f.texts);
    assert_eq!(
        s.popup,
        Some(Popup::centred(false, format!("Visitors only: {name}")))
    );
    assert!(at(&s, 300).contains(&"top message".to_string()));
    play(&mut s, 400, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 450, Input::KeyUp(Key::Return)).unwrap();
    assert_eq!(s.popup, None);
    // No hover at its close: the building the click unhovered stays so.
    assert_eq!(s.hovered, None);
    // The Silo: its description as an OK box.
    play(&mut s, 500, Input::Click(ON[1])).unwrap();
    let popup = s.popup.clone().unwrap();
    assert!(!popup.held);
    assert!(matches!(
        popup.shows,
        Shows::Message {
            picture: Some(Picture::Building(15)),
            ..
        }
    ));
    // A window without its art is refused (the Marketplace's: built since E24 M7 T6e3).
    let mut market = screen(&f, town(&f, 0, (None, None)), false);
    let refused = play(&mut market, 300, Input::Click(ON[4])).unwrap_err();
    assert_eq!(refused.what, "a left click there");
    // Its own kind of refusal: play's notice (MCL-STUB-7; E24 M7 T8, R2-1).
    assert_eq!(refused.window, Some(14));
    // A visitor's Blacksmith without the windows' art is not modelled.
    let mut plain = screen(&f, town(&f, 0, (Some(&ARMY), None)), false);
    assert!(play(&mut plain, 300, Input::Click(ON[0])).is_err());
}

#[test]
fn the_blacksmith_opens_steps_its_machine_and_names_its_buttons() {
    let f = Fixture::new();
    let mut s = smith_opened(&f, true, 2);
    let s6 = screen(&f, town(&f, 6, (Some(&ARMY), None)), true);
    assert_eq!(s6.ask(Input::Click(ON[2])), Some(Ask::Smith(22)));
    assert!(at(&s, 300).ends_with(&["top smith", "due 400", "machine 0"].map(String::from)));
    assert!(!s.window_open().unwrap().whole);
    s.play(&[], 400).unwrap();
    assert_eq!(at(&s, 400), ["due 500", "machine 1"]);
    // A message steps the clock first.
    let buy = centre(&s, smith::id::BUY);
    play(&mut s, 500, Input::Pointer(buy)).unwrap();
    assert_eq!(at(&s, 500), ["due 600", "machine 0"]);
    assert_eq!(text(&s, smith::id::STATUS), "Build Ballista");
    assert_eq!(s.ask(Input::Pointer(buy)), None);
    // A click on the machine does nothing; a right press outside it shows nothing.
    let machine = centre(&s, smith::id::MACHINE);
    play(&mut s, 600, Input::Click(machine)).unwrap();
    play(&mut s, 610, Input::RightPress([0, 0])).unwrap();
    play(&mut s, 620, Input::RightRelease([0, 0])).unwrap();
    assert_eq!(s.popup, None);
    assert!(s.window_open().is_some());
}

#[test]
fn a_right_press_holds_the_machine_s_description() {
    let f = Fixture::new();
    let mut s = smith_opened(&f, true, 1);
    let machine = centre(&s, smith::id::MACHINE);
    play(&mut s, 500, Input::RightPress(machine)).unwrap();
    let popup = s.popup.clone().unwrap();
    assert!(popup.held);
    assert_eq!(
        popup.shows,
        Shows::Message {
            text: "A ballista.".to_string(),
            picture: None,
            at: [-1, 28],
        }
    );
    assert!(at(&s, 500).contains(&"top message".to_string()));
    play(&mut s, 700, Input::RightRelease(machine)).unwrap();
    assert!(at(&s, 700).contains(&"top smith".to_string()));
}

#[test]
fn buy_asks_the_purchase_and_ends_with_its_box() {
    let f = Fixture::new();
    let mut s = smith_opened(&f, true, 1);
    let buy = centre(&s, smith::id::BUY);
    assert_eq!(s.ask(Input::Click(buy)), Some(Ask::BuyMachine(16)));
    play(&mut s, 500, Input::Click(buy)).unwrap();
    assert!(s.window_open().is_none());
    assert_eq!(
        s.popup,
        Some(Popup::centred(false, "Ballista purchased".to_string()))
    );
    let lines = at(&s, 500);
    let top = |kind: &str| lines.iter().position(|l| l == kind).unwrap();
    assert!(top("top town") < top("top message"));
    play(&mut s, 600, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 650, Input::KeyUp(Key::Return)).unwrap();
    assert_eq!(s.popup, None);
    // Enter's release buys too.
    let mut keyed = smith_opened(&f, true, 1);
    play(&mut keyed, 500, Input::KeyDown(Key::Return)).unwrap();
    let shown = keyed.window_open().unwrap().shown;
    assert!(shown.state(smith::id::BUY).pressed);
    assert_eq!(
        keyed.ask(Input::KeyUp(Key::Return)),
        Some(Ask::BuyMachine(16))
    );
    play(&mut keyed, 550, Input::KeyUp(Key::Return)).unwrap();
    assert!(keyed.popup.is_some());
}

#[test]
fn a_disabled_buy_takes_nothing_and_cancel_ends_the_dialog() {
    let f = Fixture::new();
    let mut s = smith_opened(&f, false, 1);
    let buy = centre(&s, smith::id::BUY);
    assert_eq!(s.ask(Input::Click(buy)), None);
    play(&mut s, 500, Input::Click(buy)).unwrap();
    play(&mut s, 510, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 520, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.window_open().is_some());
    // Escape presses Cancel, its release ends the dialog (no hover after a key).
    play(&mut s, 600, Input::KeyDown(Key::Escape)).unwrap();
    assert_eq!(s.ask(Input::KeyUp(Key::Escape)), None);
    play(&mut s, 650, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.window_open().is_none());
    assert!(at(&s, 650).contains(&"top town".to_string()));
    // Cancel's click: the town's hover where the mouse moved.
    let mut clicked = smith_opened(&f, true, 1);
    let cancel = centre(&clicked, smith::id::CANCEL);
    play(&mut clicked, 500, Input::Click(cancel)).unwrap();
    assert!(clicked.window_open().is_none());
    assert_eq!(clicked.seen, cancel);
}

/// The Transformer opened over a Necropolis with the visitor's army by a click at 300.
fn transformer_opened(f: &Fixture) -> Screen<'_> {
    let mut s = screen(f, town(f, 4, (Some(&ARMY), None)), true);
    assert_eq!(
        s.ask(Input::Click(ON[2])),
        Some(Ask::Transformer(Bar::Lower))
    );
    s.give_window(Given::Transformer(transformer_facts()));
    play(&mut s, 300, Input::Click(ON[2])).unwrap();
    s
}

#[test]
fn the_transformer_is_given_the_visitor_s_army_else_the_upper_bar_s() {
    let f = Fixture::new();
    let s = transformer_opened(&f);
    assert!(at(&s, 300).contains(&"top transformer".to_string()));
    assert!(!s.window_open().unwrap().whole);
    let [count, ..] = slot_ids(GIVEN, 0);
    assert_eq!(text(&s, count), "12");
    // Without a visitor, or a stack of the upper bar selected: the upper bar's.
    let mut upper = screen(&f, town(&f, 4, (None, Some(&ARMY))), true);
    assert_eq!(
        upper.ask(Input::Click(ON[2])),
        Some(Ask::Transformer(Bar::Upper))
    );
    upper.give_window(Given::Transformer(transformer_facts()));
    play(&mut upper, 300, Input::Click(ON[2])).unwrap();
    assert_eq!(text(&upper, count), "12");
    let mut selected = screen(&f, town(&f, 4, (Some(&ARMY), Some(&ARMY))), true);
    selected.selected = Some((Bar::Upper, 0));
    assert_eq!(selected.transformer_bar(), Bar::Upper);
    // No clock: nothing is told while it shows.
    let mut s = s;
    s.play(&[], 1000).unwrap();
    assert!(at(&s, 450).is_empty());
}

#[test]
fn the_transformer_s_slots_buttons_and_hints() {
    let f = Fixture::new();
    let mut s = transformer_opened(&f);
    let status = transformer::id::STATUS;
    play(&mut s, 400, Input::Pointer(slot(&f, (GIVEN, 0)))).unwrap();
    assert!(text(&s, status).starts_with("Select"));
    // A selection, then a move into the holding army: the hint after the click.
    play(&mut s, 500, Input::Click(slot(&f, (GIVEN, 0)))).unwrap();
    play(&mut s, 600, Input::Click(slot(&f, (HOLDING, 0)))).unwrap();
    assert!(text(&s, status).contains("into"));
    // Enter and Escape take nothing; the background nothing.
    play(&mut s, 610, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 620, Input::KeyUp(Key::Return)).unwrap();
    let place = s.window_open().unwrap().dialog.place;
    play(&mut s, 630, Input::Click([place[0] + 2, place[1] + 2])).unwrap();
    assert_eq!(s.ask(Input::Pointer(place)), None);
    // A right press on an empty slot asks and shows nothing.
    assert_eq!(s.ask(Input::RightPress(slot(&f, (HOLDING, 6)))), None);
    play(&mut s, 640, Input::RightPress(slot(&f, (HOLDING, 6)))).unwrap();
    play(&mut s, 650, Input::RightRelease(slot(&f, (HOLDING, 6)))).unwrap();
    assert_eq!(s.window(), None);
    // A right press on a button holds its help.
    let all = button(&f, transformer::id::ALL);
    play(&mut s, 700, Input::RightPress(all)).unwrap();
    assert_eq!(s.popup, Some(Popup::centred(true, "help".to_string())));
    play(&mut s, 750, Input::RightRelease(all)).unwrap();
    assert!(at(&s, 750).contains(&"top transformer".to_string()));
    // Move all, Convert.
    play(&mut s, 800, Input::Click(all)).unwrap();
    let convert = button(&f, transformer::id::CONVERT);
    play(&mut s, 900, Input::Click(convert)).unwrap();
    let [_, portrait, _] = slot_ids(HOLDING, 2);
    let shown = s.window_open().unwrap().shown;
    assert_eq!(shown.frames[&portrait], 70);
}

#[test]
fn a_stack_s_creature_type_dialog_is_the_host_s() {
    let f = Fixture::new();
    let mut s = transformer_opened(&f);
    let on = slot(&f, (GIVEN, 1));
    assert_eq!(
        s.ask(Input::RightPress(on)),
        Some(Ask::CreatureType {
            creature: 56,
            held: true
        })
    );
    play(&mut s, 400, Input::RightPress(on)).unwrap();
    assert_eq!(s.window(), Some(Window::Held));
    assert!(at(&s, 400).contains(&"top creature".to_string()));
    play(&mut s, 500, Input::RightRelease(on)).unwrap();
    s.window_closed(500, false).unwrap();
    assert_eq!(s.window(), None);
    assert!(at(&s, 500).contains(&"top transformer".to_string()));
    // A left click on the selected stack: modal.
    play(&mut s, 600, Input::Click(on)).unwrap();
    assert_eq!(s.ask(Input::Click(slot(&f, (GIVEN, 0)))), None);
    assert_eq!(
        s.ask(Input::Click(on)),
        Some(Ask::CreatureType {
            creature: 56,
            held: false
        })
    );
    play(&mut s, 700, Input::Click(on)).unwrap();
    assert_eq!(s.window(), Some(Window::Type));
    // Its procedure's clock (E24 M7 T9): the deadline from its opening, its idle tick at it.
    assert!(at(&s, 700).contains(&"due 800".to_string()));
    assert_eq!(s.next_due(), Some(800));
    play(&mut s, 800, Input::Pointer(on)).unwrap();
    assert!(at(&s, 800).contains(&"due 900".to_string()));
    s.window_closed(850, false).unwrap();
    // The selected empty slot shows nothing.
    play(&mut s, 900, Input::Click(slot(&f, (GIVEN, 4)))).unwrap();
    play(&mut s, 950, Input::Click(slot(&f, (GIVEN, 4)))).unwrap();
    assert_eq!(s.window(), None);
}

#[test]
fn cancel_ends_the_transformer_taking_the_facts_after_a_change() {
    let f = Fixture::new();
    // Unchanged: no facts needed.
    let mut s = transformer_opened(&f);
    let cancel = button(&f, transformer::id::CANCEL);
    assert_eq!(s.ask(Input::Click(cancel)), None);
    play(&mut s, 400, Input::Click(cancel)).unwrap();
    assert!(s.window_open().is_none());
    assert!(at(&s, 400).contains(&"top town".to_string()));
    // Converted: the facts after it, refused without them.
    let mut s = transformer_opened(&f);
    let dragon = slot(&f, (GIVEN, 2));
    play(&mut s, 400, Input::Click(dragon)).unwrap();
    play(&mut s, 500, Input::Click(slot(&f, (HOLDING, 2)))).unwrap();
    play(
        &mut s,
        600,
        Input::Click(button(&f, transformer::id::CONVERT)),
    )
    .unwrap();
    let refused = play(&mut s, 700, Input::Click(cancel)).unwrap_err();
    assert_eq!(
        refused.what,
        "the Transformer's work without the facts after it"
    );
    let mut s = transformer_opened(&f);
    play(&mut s, 400, Input::Click(dragon)).unwrap();
    play(&mut s, 500, Input::Click(slot(&f, (HOLDING, 2)))).unwrap();
    play(
        &mut s,
        600,
        Input::Click(button(&f, transformer::id::CONVERT)),
    )
    .unwrap();
    // E24 M7 T6a4: Cancel's click asks the host for the work first (the dragon transformed in
    // place), the facts after it the host's.
    assert_eq!(
        s.ask(Input::Click(cancel)),
        Some(Ask::Transform {
            bar: Bar::Lower,
            steps: vec![Step::Transform(2)]
        })
    );
    s.give(town(&f, 4, (Some(&AFTER), None)));
    play(&mut s, 700, Input::Click(cancel)).unwrap();
    assert_eq!(s.taken(), 1);
}

#[test]
fn on_another_players_turn_buy_is_disabled_and_the_marketplace_takes_nothing() {
    // E24 M8 T5b2c3b (design-m8 §8.25): the Blacksmith's Buy disabled whatever its facts
    // (0x5D1E04); the Marketplace's left click nothing (0x5D388A), not its window's notice.
    let f = Fixture::new();
    let mut s = screen(&f, town(&f, 0, (Some(&ARMY), None)), true);
    s.wait();
    s.give_window(Given::Smith(smith_facts(true, 1)));
    play(&mut s, 300, Input::Click(ON[0])).unwrap();
    let buy = centre(&s, smith::id::BUY);
    assert!(
        s.window_open()
            .unwrap()
            .shown
            .state(smith::id::BUY)
            .disabled
    );
    assert_eq!(s.ask(Input::Click(buy)), None);
    play(&mut s, 500, Input::Click(buy)).unwrap();
    assert!(s.window_open().is_some() && s.popup.is_none());
    let mut market = screen(&f, town(&f, 0, (None, None)), true);
    play(&mut market, 300, Input::Click(ON[4])).unwrap();
    assert_eq!(market.window(), Some(Window::Market));
    let mut market = screen(&f, town(&f, 0, (None, None)), true);
    market.wait();
    assert_eq!(market.ask(Input::Click(ON[4])), None);
    play(&mut market, 300, Input::Click(ON[4])).unwrap();
    assert!(market.popup.is_none() && market.window_open().is_none());
    // The Tavern opens there too (E24 M7 T6e2: its gates the host's dialog's).
    assert_eq!(market.ask(Input::Click(ON[3])), Some(Ask::Tavern));
}

#[test]
fn on_another_players_turn_the_transformer_changes_nothing() {
    // E24 M8 T5b2c3b, MCL-Q103 (a): Move all and Convert disabled, the slots' presses nothing, a
    // stack's type dialog by the right button as ever; Cancel asks no work.
    let f = Fixture::new();
    let mut s = screen(&f, town(&f, 4, (Some(&ARMY), None)), true);
    s.wait();
    s.give_window(Given::Transformer(transformer_facts()));
    play(&mut s, 300, Input::Click(ON[2])).unwrap();
    let shown = s.window_open().unwrap().shown;
    let disabled = |id| shown.state(id).disabled;
    assert!(disabled(transformer::id::ALL) && disabled(transformer::id::CONVERT));
    assert!(!disabled(transformer::id::CANCEL));
    play(&mut s, 400, Input::Click(button(&f, transformer::id::ALL))).unwrap();
    play(&mut s, 500, Input::Click(slot(&f, (GIVEN, 0)))).unwrap();
    play(&mut s, 600, Input::Click(slot(&f, (HOLDING, 0)))).unwrap();
    let [count, ..] = slot_ids(GIVEN, 0);
    assert_eq!(text(&s, count), "12");
    let on = slot(&f, (GIVEN, 1));
    assert!(matches!(
        s.ask(Input::RightPress(on)),
        Some(Ask::CreatureType { held: true, .. })
    ));
    let cancel = button(&f, transformer::id::CANCEL);
    assert_eq!(s.ask(Input::Click(cancel)), None);
    play(&mut s, 700, Input::Click(cancel)).unwrap();
    assert!(s.window_open().is_none());
}

#[test]
fn an_ally_s_town_from_afar_is_read_alone() {
    // E24 M8 (MCL-Q195, design-m8 §8.57): no hero of the screen player's in it, or the ally's own
    // on its entrance: the Transformer, given the ally's garrison, changes nothing; with the
    // player's own hero there it works.
    let f = Fixture::new();
    for (visitor, ally, changes) in [(None, false, false), (Some(&ARMY[..]), true, false)]
        .into_iter()
        .chain([(Some(&ARMY[..]), false, true)])
    {
        let mut town = town(&f, 4, (visitor, Some(&ARMY)));
        (town.facts.ally, town.facts.visitor_ally) = (true, ally);
        assert_eq!(town.facts.afar(), !changes);
        let mut s = screen(&f, town, true);
        assert_eq!(s.reads(), !changes);
        s.give_window(Given::Transformer(transformer_facts()));
        play(&mut s, 300, Input::Click(ON[2])).unwrap();
        let shown = s.window_open().unwrap().shown;
        assert_eq!(shown.state(transformer::id::ALL).disabled, !changes);
        let presses = [
            slot(&f, (GIVEN, 0)),
            slot(&f, (HOLDING, 0)),
            button(&f, transformer::id::CONVERT),
        ];
        for (t, at) in (400..).step_by(100).zip(presses) {
            play(&mut s, t, Input::Click(at)).unwrap();
        }
        let cancel = button(&f, transformer::id::CANCEL);
        assert_eq!(s.ask(Input::Click(cancel)).is_some(), changes);
    }
    // The player's own town is never read alone but on another's turn.
    let mut s = screen(&f, town(&f, 4, (None, None)), true);
    assert!(!s.reads());
    s.wait();
    assert!(s.reads());
}

#[test]
fn the_blacksmith_s_buttons_report_their_press_sample_a_disabled_buy_none() {
    // E24 M7 T8b (`h3_ui::press`; since T9 at the mouse's own press): the enabled Cancel's `button.wav`, the disabled Buy's none; by their keys
    // likewise (Enter none while Buy is disabled, Escape Cancel's), once per key down.
    let f = Fixture::new();
    let mut s = smith_opened(&f, false, 2);
    let (buy, cancel) = (centre(&s, smith::id::BUY), centre(&s, smith::id::CANCEL));
    play(&mut s, 310, Input::Press(buy)).unwrap();
    play(&mut s, 320, Input::Release(buy)).unwrap();
    assert!(s.sounds().is_empty() && s.pressed().is_none());
    play(&mut s, 330, Input::Press(cancel)).unwrap();
    play(&mut s, 340, Input::Release(buy)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    assert!(s.sounds().is_empty());
    play(&mut s, 400, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.sounds().is_empty());
    play(&mut s, 450, Input::KeyDown(Key::Escape)).unwrap();
    play(&mut s, 460, Input::KeyDown(Key::Escape)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    // An enabled Buy's own.
    let mut s = smith_opened(&f, true, 2);
    play(&mut s, 330, Input::Press(buy)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
}

#[test]
fn a_window_s_button_the_mouse_holds_holds_its_clock() {
    // E24 M7 T9 (recorded, `hold-smith`): Buy held over the dialog's steps, none taken until the
    // release; a purchase the engine refuses leaves it up ([`Screen::let_go`]), by its key too;
    // released away nothing bought.
    let f = Fixture::new();
    let mut s = smith_opened(&f, true, 2);
    let (buy, cancel) = (centre(&s, smith::id::BUY), centre(&s, smith::id::CANCEL));
    let down = |s: &Screen<'_>, id: u16| s.window_open().unwrap().shown.state(id).pressed;
    play(&mut s, 350, Input::Press(buy)).unwrap();
    assert!(down(&s, smith::id::BUY) && s.next_due().is_none());
    play(&mut s, 360, Input::Pointer(cancel)).unwrap();
    assert!(!down(&s, smith::id::BUY) && !down(&s, smith::id::CANCEL));
    s.play(&[], 699).unwrap();
    assert!(!s.lines().iter().any(|(t, k, _)| *t > 300 && k == "due"));
    assert_eq!(s.ask(Input::Release(cancel)), None);
    play(&mut s, 700, Input::Release(cancel)).unwrap();
    assert!(at(&s, 700).iter().any(|l| l.starts_with("due ")));
    assert!(s.window_open().is_some() && s.popup.is_none());
    play(&mut s, 710, Input::Press(buy)).unwrap();
    assert_eq!(s.ask(Input::Release(buy)), Some(Ask::BuyMachine(16)));
    s.let_go(715);
    assert!(!down(&s, smith::id::BUY) && s.held.is_none());
    play(&mut s, 720, Input::KeyDown(Key::Return)).unwrap();
    assert!(down(&s, smith::id::BUY));
    s.let_go(725);
    assert!(!down(&s, smith::id::BUY));
    // Its click's message steps the dialog's clock before its end (`hold-smith`'s 1 200): the
    // town's step waits for the deadline that moved on.
    let steps = |s: &Screen<'_>| s.lines().iter().filter(|(_, k, _)| k == "counters").count();
    let before = steps(&s);
    play(&mut s, 730, Input::Press(cancel)).unwrap();
    play(&mut s, 840, Input::Release(cancel)).unwrap();
    assert!(s.window_open().is_none() && s.deadline() > 840);
    assert_eq!(steps(&s), before);
}

#[test]
fn convert_plays_the_last_changed_stack_s_death_sound() {
    // E24 M7 T8b (`transformer_convert` 0x566CE9: each changed stack's death sound in the WAV's
    // category 0, whose one handle each start takes over, so the last one sounds): the Pikemen
    // and the Green Dragon converted, the Skeletons kept: the dragon's alone; Move all none,
    // Convert with nothing left to change none.
    let f = Fixture::new();
    let mut s = transformer_opened(&f);
    play(&mut s, 800, Input::Click(button(&f, transformer::id::ALL))).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    let convert = button(&f, transformer::id::CONVERT);
    play(&mut s, 900, Input::Click(convert)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE, "gdrgkill.wav"]);
    assert!(s.ended().is_empty());
    // Convert again: its press alone (no sound known of what it changes).
    play(&mut s, 1000, Input::Click(convert)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    // The dialog's end cuts what is left of it (E24 M7 T9: `transformer_dialog_destroy`
    // 0x565FB7), once; so does the screen's end for a message kept.
    let cancel = button(&f, transformer::id::CANCEL);
    s.give(town(&f, 4, (Some(&ARMY), None)));
    play(&mut s, 1100, Input::Click(cancel)).unwrap();
    assert!(s.window_open().is_none());
    assert_eq!(s.ended(), ["gdrgkill.wav"]);
    assert!(s.ended().is_empty());
    let mut s = transformer_opened(&f);
    play(&mut s, 800, Input::Click(button(&f, transformer::id::ALL))).unwrap();
    play(&mut s, 900, Input::Click(convert)).unwrap();
    s.cancel();
    assert_eq!(s.ended(), ["gdrgkill.wav"]);
    // Cut before its host took it: never started.
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE, h3_ui::press::SAMPLE]);
}
