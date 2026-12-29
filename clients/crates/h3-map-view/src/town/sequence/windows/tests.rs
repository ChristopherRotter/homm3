use super::super::tests::{at, bar, panel, zone};
use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Dialog, Item};

use crate::garrison::Bar;
use crate::town::dwelling::TownCreatures;
use crate::town::fort::Creature;
use crate::town::hover::{ClickMap, Facts, Side};
use crate::town::panel::TownLayout;
use crate::town::sequence::{Opening, Timed, Town};
use crate::town::{Buildings, Faction, PieceArt, Table, View};

/// The view's buildings: the Fort, the first guild, the Pikemen's dwelling, the Griffins' horde
/// and the Tavern, each a piece 100 apart from (10, 20) with a zone of 4 × 2.
const PIECES: [u8; 5] = [7, 0, 30, 18, 5];
/// A point on each piece's zone, in `PIECES`' order.
const ON: [[i32; 2]; 5] = [[11, 21], [111, 21], [211, 21], [311, 21], [411, 21]];

/// What the screens are laid out from.
struct Fixture {
    layout: TownLayout,
    texts: Catalogue,
    panel: Dialog,
    bar: Dialog,
    hordes: TownCreatures,
}

impl Fixture {
    fn new() -> Self {
        let json = concat!(
            r#"{ "map.town.guild-book": "Buy a book?", "map.town.guild-book-poor": "Too poor", "#,
            r#""map.town.guild-exit": "Exit Mage Guild", "spell.37": "Haste", "#,
            r#""map.town.available": "{{count}}" }"#,
        );
        Self {
            layout: TownLayout::parse(include_str!("../../../../../../map/layouts/town.toml"))
                .unwrap(),
            texts: Catalogue {
                packs: vec![Pack::from_json("en", json).unwrap()],
            },
            panel: panel(),
            bar: bar(),
            hordes: TownCreatures {
                hordes: vec![(18, 2)],
                ..TownCreatures::default()
            },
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

/// The view of `PIECES`, all standing.
fn view() -> View {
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
            index: 0,
            background: "Back.pcx".to_string(),
            music: String::new(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces,
        }],
    };
    let town = Buildings {
        standing: &PIECES,
        every_built: &[],
    };
    View::load(&table, 0, town, &|_| Some(4)).unwrap()
}

/// The screen opened over the town of `PIECES` (with the windows' art when `windows`) and its
/// first frame step run.
fn screen<'a>(f: &'a Fixture, windows: bool) -> Screen<'a> {
    let view = view();
    let map = ClickMap::build(&view, &zone).unwrap();
    let side = Side {
        hero: None,
        army: None,
    };
    let town = Town {
        view,
        buildings: Buildings {
            standing: &PIECES,
            every_built: &[],
        },
        map,
        place: None,
        facts: Facts {
            faction: 0,
            standing: &PIECES,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: side,
            visitor: side,
            creatures: &f.hordes,
            ally: false,
            visitor_ally: false,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "",
    };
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

/// A creature of the original's `number` whose DEF has `frames`' groups.
fn creature(number: u16) -> Creature {
    Creature {
        number,
        def: format!("c{number}.def"),
        town: Some(0),
        attack: 4,
        defense: 5,
        damage: [1, 3],
        health: 10,
        speed: 4,
    }
}

/// The fort's facts: the Pikemen's row built (14), the Archers' not, the Portal's (3); each
/// creature's DEF with a standing group of two frames and a walk of one.
fn fort_facts(count: i32) -> FortFacts {
    let row = |building, number, count: Option<i32>, portal| Row {
        building,
        creature: creature(number),
        count,
        growth: count.map(|_| 0),
        portal,
    };
    FortFacts {
        faction: 0,
        viewer: 0,
        standing: vec![7],
        rows: vec![
            row(30, 0, Some(count), false),
            row(31, 2, None, false),
            row(22, 13, Some(3), true),
        ],
        frames: vec![
            [(2, 2), (0, 1), (1, 1), (3, 1), (4, 1)]
                .into_iter()
                .collect();
            3
        ],
    }
}

/// The guild's facts: Haste and Slow in level 1's two first slots.
fn guild_facts(aurora: bool) -> GuildFacts {
    GuildFacts {
        faction: 0,
        viewer: 0,
        slots: [5, 4, 3, 2, 1],
        spells: vec![vec![37, 54], Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        aurora,
    }
}

/// The centre of the item `id` of `dialog`.
fn centre(dialog: &Dialog, id: u16) -> [i32; 2] {
    let ([x, y], [w, h]) = dialog.item(id).and_then(Item::area).unwrap();
    [dialog.place[0] + x + w / 2, dialog.place[1] + y + h / 2]
}

/// The open window's dialog.
fn dialog(s: &Screen<'_>) -> Dialog {
    s.window_open().unwrap().dialog.clone()
}

/// The open fort's status text.
fn status(s: &Screen<'_>) -> String {
    let shown = s.window_open().unwrap().shown;
    shown
        .texts
        .get(&fort::id::STATUS)
        .cloned()
        .unwrap_or_default()
}

/// The open guild's status text.
fn guild_status(s: &Screen<'_>) -> String {
    let shown = s.window_open().unwrap().shown;
    shown
        .texts
        .get(&guild::id::STATUS)
        .cloned()
        .unwrap_or_default()
}

/// The fort opened by a click on its building at 300.
fn fort_opened(f: &Fixture) -> Screen<'_> {
    let mut s = screen(f, true);
    assert_eq!(s.ask(Input::Click(ON[0])), Some(Ask::Fort));
    s.give_window(Given::Fort(fort_facts(14)));
    play(&mut s, 300, Input::Click(ON[0])).unwrap();
    s
}

#[test]
fn a_click_asks_the_fort_the_guild_a_hire_or_nothing_by_its_building() {
    let f = Fixture::new();
    let s = screen(&f, true);
    assert_eq!(s.ask(Input::Click(ON[0])), Some(Ask::Fort));
    assert_eq!(s.ask(Input::Click(ON[1])), Some(Ask::Guild));
    assert_eq!(s.ask(Input::Click(ON[2])), Some(Ask::Hire(30)));
    assert_eq!(s.ask(Input::Click(ON[3])), Some(Ask::Hire(18)));
    // The Tavern since E24 M7 T6e2: the host's tavern dialog.
    assert_eq!(s.ask(Input::Click(ON[4])), Some(Ask::Tavern));
    assert_eq!(s.ask(Input::Click([799, 0])), None);
    // Without the windows' art nothing is asked, and the click is not modelled.
    let mut plain = screen(&f, false);
    assert_eq!(plain.ask(Input::Click(ON[0])), None);
    assert!(play(&mut plain, 300, Input::Click(ON[0])).is_err());
}

#[test]
fn the_fort_opens_with_its_facts_and_its_clock_steps_its_creatures() {
    let f = Fixture::new();
    let mut s = fort_opened(&f);
    assert_eq!(s.deadline(), 400);
    assert_eq!(
        at(&s, 300),
        [
            "due 450",
            "counters 3 3 3 3 3",
            "hovered 7",
            "hovered -1",
            "top fort",
            "due 400",
            "creatures 2 0 2 0 2 0",
        ]
    );
    s.seed(5);
    assert_eq!(s.generator(), 5);
    s.play(&[], 450).unwrap();
    assert_eq!(at(&s, 400), ["due 500", "creatures 2 1 2 1 2 1"]);
    // A group's end draws the next from the shared generator, moving it on.
    s.play(&[], 500).unwrap();
    assert_ne!(s.generator(), 5);
    assert!(at(&s, 500).iter().any(|l| l.starts_with("creatures")));
    // A late step moves the deadline on by the lateness; the creatures shown are the items'.
    let w = s.window_open().unwrap();
    assert!(
        w.dialog
            .items
            .iter()
            .any(|i| matches!(i, Item::Def(d) if d.creature))
    );
    assert_eq!(w.kingdom.items, f.layout.kingdom_bar.items);
}

#[test]
fn the_fort_without_its_facts_or_art_is_not_modelled() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    let refused = play(&mut s, 300, Input::Click(ON[0])).unwrap_err();
    assert_eq!(refused.what, "a window without its facts");
    // The facts of another window are refused too.
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), None));
    assert!(play(&mut s, 300, Input::Click(ON[0])).is_err());
}

#[test]
fn the_forts_hover_names_a_row_and_exit_by_a_click_ends_it() {
    let f = Fixture::new();
    let mut s = fort_opened(&f);
    let d = dialog(&s);
    let row = centre(&d, fort::id::AREA);
    play(&mut s, 310, Input::Pointer(row)).unwrap();
    assert!(!status(&s).is_empty());
    // The same item again sets nothing.
    play(&mut s, 311, Input::Pointer(row)).unwrap();
    assert!(at(&s, 311).is_empty());
    // A click on Exit: the town again, its view drawn, its hover at the mouse.
    let exit = centre(&d, fort::id::EXIT);
    play(&mut s, 320, Input::Click(exit)).unwrap();
    assert!(s.window_open().is_none());
    let lines = at(&s, 320);
    assert!(lines.contains(&"top town".to_string()), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("counters")));
    // The next frame step is the town's again (its 150 ms).
    s.play(&[], 400).unwrap();
    assert_eq!(at(&s, 400).first().map(String::as_str), Some("due 550"));
}

#[test]
fn the_forts_exit_by_its_key_ends_it_at_the_release_without_a_hover() {
    let f = Fixture::new();
    let mut s = fort_opened(&f);
    // A release before the press does nothing.
    play(&mut s, 305, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.window_open().is_some());
    play(&mut s, 310, Input::KeyDown(Key::Escape)).unwrap();
    let shown = s.window_open().unwrap().shown;
    assert!(shown.state(fort::id::EXIT).pressed);
    play(&mut s, 320, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.window_open().is_none());
    assert!(!at(&s, 320).iter().any(|l| l.starts_with("hovered")));
    // Another input over the window is not modelled.
    let mut s = fort_opened(&f);
    assert!(play(&mut s, 310, Input::KeyDown(Key::Space)).is_err());
    assert!(s.window_open().is_some());
}

#[test]
fn a_rows_press_asks_its_hire_and_a_purchase_counts_at_the_next_step() {
    let f = Fixture::new();
    let mut s = fort_opened(&f);
    let d = dialog(&s);
    let row = centre(&d, fort::id::AREA);
    let unbuilt = centre(&d, fort::id::AREA + 1);
    assert_eq!(s.ask(Input::Click(row)), Some(Ask::Hire(30)));
    assert_eq!(s.ask(Input::RightPress(row)), Some(Ask::Hire(30)));
    assert_eq!(s.ask(Input::Click(unbuilt)), None);
    assert_eq!(s.ask(Input::Pointer(row)), None);
    // An unbuilt row's press opens nothing.
    play(&mut s, 305, Input::Click(unbuilt)).unwrap();
    assert_eq!(s.window(), None);
    // A right press: the hover first, then the hire over the fort, its Exit disabled.
    play(&mut s, 310, Input::RightPress(row)).unwrap();
    assert_eq!(s.window(), Some(Window::Hire));
    assert!(
        s.window_open()
            .unwrap()
            .shown
            .state(fort::id::EXIT)
            .disabled
    );
    assert_eq!(at(&s, 310), ["due 410", "top hire", "cursor 0 0 232 470"]);
    // The hire's ticks move the deadline; the fort's creatures wait.
    s.play(&[], 420).unwrap();
    assert_eq!(at(&s, 410), ["due 510"]);
    // Its close after a purchase: the row's count at the next step, Exit enabled again.
    s.give_window(Given::Fort(fort_facts(4)));
    s.window_closed(420, true).unwrap_err();
    let mut s = fort_opened(&f);
    play(&mut s, 310, Input::Click(row)).unwrap();
    s.give_window(Given::Fort(fort_facts(4)));
    s.play(&[], 330).unwrap();
    s.window_closed(330, false).unwrap();
    assert_eq!(s.window(), None);
    assert!(
        !s.window_open()
            .unwrap()
            .shown
            .state(fort::id::EXIT)
            .disabled
    );
    assert!(at(&s, 330).contains(&"top fort".to_string()));
}

#[test]
fn over_a_window_the_next_due_is_its_tick_or_none() {
    // E24 M7 T8b (K2, `Screen::next_due`): the fort's own deadline, a hire's idle tick over it
    // (the shared deadline); the guild, which draws no clock, none.
    let f = Fixture::new();
    let mut s = fort_opened(&f);
    assert_eq!(s.next_due(), Some(400));
    let row = centre(&dialog(&s), fort::id::AREA);
    play(&mut s, 310, Input::RightPress(row)).unwrap();
    assert_eq!(s.window(), Some(Window::Hire));
    assert_eq!(s.next_due(), Some(410));
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    assert_eq!(s.next_due(), None);
}

#[test]
fn a_purchase_over_the_fort_takes_the_towns_facts_and_the_rows_count() {
    let f = Fixture::new();
    let mut s = screen_with_after(&f);
    assert_eq!(s.ask(Input::Click(ON[0])), Some(Ask::Fort));
    s.give_window(Given::Fort(fort_facts(14)));
    play(&mut s, 300, Input::Click(ON[0])).unwrap();
    let d = dialog(&s);
    let row = centre(&d, fort::id::AREA);
    play(&mut s, 310, Input::Click(row)).unwrap();
    s.give_window(Given::Fort(fort_facts(4)));
    s.play(&[], 330).unwrap();
    s.window_closed(330, true).unwrap();
    assert_eq!(s.taken(), 1);
    let count = |s: &Screen<'_>| {
        let shown = s.window_open().unwrap().shown;
        shown
            .texts
            .get(&fort::id::COUNT)
            .cloned()
            .unwrap_or_default()
    };
    let before = count(&s);
    s.play(&[], 600).unwrap();
    assert_ne!(count(&s), before);
}

/// The screen of `screen` with a town's facts after one change given.
fn screen_with_after(f: &Fixture) -> Screen<'_> {
    let view = view();
    let map = ClickMap::build(&view, &zone).unwrap();
    let side = Side {
        hero: None,
        army: None,
    };
    let town = |view, map| Town {
        view,
        buildings: Buildings {
            standing: &PIECES,
            every_built: &[],
        },
        map,
        place: None,
        facts: Facts {
            faction: 0,
            standing: &PIECES,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: side,
            visitor: side,
            creatures: &f.hordes,
            ally: false,
            visitor_ally: false,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "",
    };
    let after = view.clone();
    let after_map = ClickMap::build(&after, &zone).unwrap();
    let mut s = Screen::open(Opening {
        town: town(view, map),
        after: vec![town(after, after_map)],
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
        windows: Some(f.kit()),
    });
    s.play(&[], 299).unwrap();
    s
}

#[test]
fn a_dwellings_click_opens_its_hire_over_the_town_screen() {
    let f = Fixture::new();
    let mut s = screen_with_after(&f);
    assert_eq!(s.ask(Input::Click(ON[2])), Some(Ask::Hire(30)));
    play(&mut s, 300, Input::Click(ON[2])).unwrap();
    assert_eq!(s.window(), Some(Window::Hire));
    // The town's Exit is disabled under it.
    let mut shown = h3_ui::ui::Shown::default();
    s.over(&mut shown);
    assert!(shown.state(crate::town::panel::id::EXIT).disabled);
    // A window's ask is none, the mouse's point kept.
    assert_eq!(s.ask(Input::Click(ON[2])), None);
    play(&mut s, 310, Input::Pointer([500, 300])).unwrap();
    // The purchase taken: the town's facts after it, the view drawn, the hover at the mouse.
    s.play(&[], 320).unwrap();
    s.window_closed(320, true).unwrap();
    assert_eq!(s.window(), None);
    assert_eq!(s.taken(), 1);
    assert!(at(&s, 320).contains(&"top town".to_string()));
    // A close without a window does nothing.
    s.window_closed(330, false).unwrap();
    // A second hire: the cursor the first left (the default one) kept.
    play(&mut s, 340, Input::Click(ON[3])).unwrap();
    assert_eq!(
        at(&s, 340),
        ["hovered 18", "hovered -1", "due 440", "top hire"]
    );
    // A purchase without the facts after it is not modelled.
    let mut s = screen(&f, true);
    play(&mut s, 300, Input::Click(ON[3])).unwrap();
    assert!(s.window_closed(320, true).is_err());
}

#[test]
fn the_guild_opens_hovers_and_shows_a_spells_boxes() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    assert!(at(&s, 300).contains(&"top guild".to_string()));
    let d = dialog(&s);
    let spell = centre(&d, guild::id::SPELL);
    play(&mut s, 310, Input::Pointer(spell)).unwrap();
    assert_eq!(guild_status(&s), "Haste");
    // The guild draws no clock.
    s.play(&[], 600).unwrap();
    assert!(!s.lines().iter().any(|(t, k, _)| *t > 310 && k == "due"));
    // A left press: an OK box, closed by Enter's release.
    play(&mut s, 610, Input::Click(spell)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| !p.held));
    assert_eq!(at(&s, 610), ["top message", "cursor 0 0 262 475"]);
    play(&mut s, 615, Input::Pointer(spell)).unwrap();
    play(&mut s, 616, Input::Click(spell)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| !p.ok));
    s.sounds();
    play(&mut s, 620, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| p.ok));
    // Its OK's press sample once (E24 M7 T8b): the key's repeat while it is down none.
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 625, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.sounds().is_empty());
    play(&mut s, 630, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.popup.is_none());
    assert_eq!(at(&s, 630), ["top guild", "cursor 1 0 262 475"]);
    // A right press: a held box, gone at the release.
    play(&mut s, 640, Input::RightPress(spell)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| p.held));
    play(&mut s, 650, Input::RightRelease(spell)).unwrap();
    assert!(s.popup.is_none());
    // An empty scroll shows nothing.
    play(&mut s, 660, Input::Click(centre(&d, guild::id::SCROLL + 2))).unwrap();
    assert!(s.popup.is_none());
    // A right press on Exit's own art does not end it; a click on Exit does.
    let exit = centre(&d, guild::id::EXIT);
    play(&mut s, 670, Input::RightPress(exit)).unwrap();
    assert!(s.window_open().is_some());
    play(&mut s, 680, Input::Click(exit)).unwrap();
    assert!(s.window_open().is_none());
    // The town's late frame steps at once.
    let lines = at(&s, 680);
    assert!(
        lines.iter().filter(|l| l.starts_with("due")).count() >= 1,
        "{lines:?}"
    );
}

#[test]
fn no_switch_is_asked_under_the_guild_or_the_fort() {
    // E24 M7 T8 (R1-2): the window takes Down's release and a list slot's click under it; a
    // switch asked there would commit play to a town (its `Switch`, its facts given) the model
    // never shows.
    let f = Fixture::new();
    let mut s = screen(&f, true);
    let slot = [768, 446];
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), Some(0));
    assert_eq!(s.switch_place(Input::Click(slot)), Some(0));
    s.give_window(Given::Guild(guild_facts(false), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    assert!(s.window_open().is_some());
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), None);
    assert_eq!(s.switch_place(Input::Click(slot)), None);
    let s = fort_opened(&f);
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), None);
}

#[test]
fn the_auroras_guild_shows_its_text_for_every_scroll() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(true), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    let d = dialog(&s);
    play(&mut s, 310, Input::Click(centre(&d, guild::id::SPELL))).unwrap();
    let popup = s.popup.as_ref().unwrap();
    assert!(matches!(&popup.shows, Shows::Message { picture: None, .. }));
    // Escape closes the box as Enter does.
    play(&mut s, 320, Input::KeyDown(Key::Escape)).unwrap();
    play(&mut s, 330, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.popup.is_none());
}

#[test]
fn the_books_offer_yes_buys_and_opens_the_guild() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), Some(Book::Offered)));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    let popup = s.popup.as_ref().unwrap();
    assert!(popup.message());
    assert!(matches!(
        &popup.shows,
        Shows::Ask { text, picture: Some(Picture::Of(ARTIFACT, 0)), no: false } if text == "Buy a book?"
    ));
    assert_eq!(s.ask(Input::KeyUp(Key::Return)), None);
    play(&mut s, 310, Input::KeyDown(Key::Return)).unwrap();
    assert_eq!(s.ask(Input::KeyUp(Key::Return)), Some(Ask::BuyBook));
    assert_eq!(s.ask(Input::KeyUp(Key::Escape)), None);
    play(&mut s, 320, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.window_open().is_some());
    assert_eq!(at(&s, 320), ["top guild", "cursor 1 0 110 21"]);
}

#[test]
fn the_books_offer_no_and_the_poor_box_open_nothing() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), Some(Book::Offered)));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    // Escape's release before its press does nothing.
    play(&mut s, 305, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.popup.is_some());
    play(&mut s, 310, Input::KeyDown(Key::Escape)).unwrap();
    assert!(matches!(
        &s.popup.as_ref().unwrap().shows,
        Shows::Ask { no: true, .. }
    ));
    // No's press sample once (E24 M7 T8b): the key's repeat while it is down none.
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 315, Input::KeyDown(Key::Escape)).unwrap();
    assert!(s.sounds().is_empty());
    play(&mut s, 320, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.popup.is_none() && s.window_open().is_none());
    let lines = at(&s, 320);
    assert!(lines.contains(&"top town".to_string()), "{lines:?}");
    // The poor box: an OK, Escape not its key; Enter opens nothing.
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), Some(Book::Poor)));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    assert!(matches!(
        &s.popup.as_ref().unwrap().shows,
        Shows::Message { text, .. } if text == "Too poor"
    ));
    play(&mut s, 310, Input::KeyDown(Key::Escape)).unwrap();
    assert!(!s.popup.as_ref().unwrap().ok);
    play(&mut s, 320, Input::KeyDown(Key::Return)).unwrap();
    assert_eq!(s.ask(Input::KeyUp(Key::Return)), None);
    play(&mut s, 330, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.popup.is_none() && s.window_open().is_none());
}

#[test]
fn the_books_offer_released_away_from_its_button_does_nothing() {
    // E24 M7 T8 (R3-4), since T9 by the box's buttons as its host laid them out: Yes and No down
    // under the mouse and up away from them, a release there nothing, the question kept; a press
    // beside them nothing; Yes's click buys, No's closes the question.
    let f = Fixture::new();
    let (yes, no) = ([350, 400], [450, 400]);
    let buttons = || {
        vec![
            (h3_ui::message::YES, [318, 385, 382, 415]),
            (h3_ui::message::NO, [418, 385, 482, 415]),
        ]
    };
    let offered = || {
        let mut s = screen(&f, true);
        assert!(!s.box_asked());
        s.give_window(Given::Guild(guild_facts(false), Some(Book::Offered)));
        play(&mut s, 300, Input::Click(ON[1])).unwrap();
        assert!(s.box_asked());
        // Without their places no press is a button's.
        play(&mut s, 305, Input::Click(yes)).unwrap();
        s.give_box(buttons());
        assert!(!s.box_asked() && s.popup.is_some());
        s
    };
    let mut s = offered();
    let shown = |s: &Screen<'_>| {
        let popup = s.popup.as_ref().unwrap();
        (popup.ok, matches!(popup.shows, Shows::Ask { no: true, .. }))
    };
    for (button, down) in [(yes, (true, false)), (no, (false, true))] {
        let t = s.now();
        play(&mut s, t + 10, Input::Press(button)).unwrap();
        assert_eq!(shown(&s), down);
        play(&mut s, t + 20, Input::Pointer([10, 10])).unwrap();
        assert_eq!(shown(&s), (false, false));
        assert_eq!(s.ask(Input::Release([10, 10])), None);
        play(&mut s, t + 30, Input::Release([10, 10])).unwrap();
        assert!(s.popup.is_some() && s.window_open().is_none());
    }
    play(&mut s, 400, Input::Press([10, 10])).unwrap();
    play(&mut s, 410, Input::Release(yes)).unwrap();
    assert!(s.popup.is_some() && s.held.is_none());
    play(&mut s, 420, Input::Press(yes)).unwrap();
    assert_eq!(s.ask(Input::Release(yes)), Some(Ask::BuyBook));
    play(&mut s, 430, Input::Release(yes)).unwrap();
    assert!(s.popup.is_none() && s.window_open().is_some());
    // No's click asks nothing and closes the question.
    let mut s = offered();
    play(&mut s, 420, Input::Press(no)).unwrap();
    assert_eq!(s.ask(Input::Release(no)), None);
    play(&mut s, 430, Input::Release(no)).unwrap();
    assert!(s.popup.is_none() && s.window_open().is_none());
}

#[test]
fn on_another_players_turn_no_book_is_offered() {
    // E24 M8 T5b2c3b (`mage_guild_open` 0x5CE5E6: a human current player's offer alone): the
    // guild opens at once, its facts kept.
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.wait();
    s.give_window(Given::Guild(guild_facts(false), Some(Book::Offered)));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    assert!(s.popup.is_none());
    assert!(s.window_open().is_some());
    assert!(at(&s, 300).contains(&"top guild".to_string()));
}

#[test]
fn a_kept_message_ends_the_screen_with_what_is_over_it() {
    // E24 M8 T5b2c3c (design-m8 §8.28): the guild open on another's turn and a box over it; the
    // host's cancel ends the screen at the next millisecond as Exit's, the window and the box
    // gone; a second cancel changes nothing.
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.wait();
    s.give_window(Given::Guild(guild_facts(false), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    s.tell("told".to_string());
    assert!(s.window_open().is_some() && s.popup.is_some());
    // The right button over the box does nothing (E24 L12); a key that is none of its own is
    // refused, told; the box and the window kept.
    play(&mut s, 301, Input::RightPress(ON[1])).unwrap();
    play(&mut s, 301, Input::RightRelease(ON[1])).unwrap();
    assert!(play(&mut s, 301, Input::KeyDown(Key::Up)).is_err());
    assert!(s.window_open().is_some() && s.popup.is_some());
    s.cancel();
    assert_eq!(s.closed, Some(302));
    assert!(s.window_open().is_none() && s.popup.is_none() && !s.exit_pressed);
    assert!(at(&s, 302).contains(&"top map".to_string()));
    s.cancel();
    assert_eq!((s.closed, s.now()), (Some(302), 302));
}

#[test]
fn the_facts_lend_themselves() {
    let fort = fort_facts(14);
    assert_eq!(fort.facts().rows.len(), 3);
    let guild = guild_facts(false);
    assert_eq!(guild.facts().spell(0, 1), Some(54));
    let none = TownCreatures::default();
    let ask = |building, creatures| view_ask(building, (false, Bar::Lower), creatures);
    assert_eq!(ask(9, &none), Some(Ask::Fort));
    assert_eq!(ask(4, &none), Some(Ask::Guild));
    assert_eq!(ask(43, &none), Some(Ask::Hire(43)));
    let hordes = TownCreatures {
        hordes: vec![(19, 2)],
        ..TownCreatures::default()
    };
    assert_eq!(ask(19, &hordes), Some(Ask::Hire(19)));
    assert_eq!(ask(10, &none), None);
    // The Blacksmith and the Transformer by the record's roles (E24 M7 T8, R2-4): a record whose
    // building 16 sells no machine opens no Blacksmith, a 22 not its Transformer nothing.
    assert_eq!(ask(16, &none), None);
    assert_eq!(ask(22, &none), None);
    let roles = TownCreatures {
        smiths: vec![16],
        transformer: Some(22),
        ..TownCreatures::default()
    };
    assert_eq!(
        view_ask(16, (true, Bar::Lower), &roles),
        Some(Ask::Smith(16))
    );
    assert_eq!(ask(16, &roles), None);
    assert_eq!(ask(22, &roles), Some(Ask::Transformer(Bar::Lower)));
}

#[test]
fn the_guilds_exit_by_its_key_and_its_unmodelled_inputs() {
    let f = Fixture::new();
    let mut s = screen(&f, true);
    s.give_window(Given::Guild(guild_facts(false), None));
    play(&mut s, 300, Input::Click(ON[1])).unwrap();
    // Over the guild nothing is asked; a press and a release beside its spells nothing, Up is not
    // modelled.
    assert_eq!(s.ask(Input::Click([400, 300])), None);
    play(&mut s, 305, Input::Press([400, 300])).unwrap();
    play(&mut s, 306, Input::Release([400, 300])).unwrap();
    assert!(play(&mut s, 307, Input::KeyUp(Key::Up)).is_err());
    assert!(s.window_open().is_some() && s.popup.is_none());
    play(&mut s, 310, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 320, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.window_open().is_none());
}

#[test]
fn a_rows_creature_shows_its_step_with_or_without_the_portal() {
    let f = Fixture::new();
    let mut facts = fort_facts(14);
    let creatures = |fort: &Fort| -> Vec<(u32, u32)> {
        fort.dialog
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Def(d) if d.creature => Some((d.group, d.frame)),
                _ => None,
            })
            .collect()
    };
    let mut fort = Fort::open(&f.layout.fort, "hallcstl.def", &facts.facts(), &f.texts);
    fort.show_creature(2, [0, 1]);
    fort.show_creature(1, [3, 2]);
    assert_eq!(creatures(&fort), [(0, 1), (2, 0), (3, 2)]);
    facts.rows.pop();
    let mut fort = Fort::open(&f.layout.fort, "hallcstl.def", &facts.facts(), &f.texts);
    fort.show_creature(1, [4, 1]);
    fort.show_creature(5, [4, 1]);
    assert_eq!(creatures(&fort), [(2, 0), (4, 1)]);
}

#[test]
fn the_windows_art_given_at_a_switch_and_a_box_told_over_the_fort() {
    // E24 M7 T5d1 (design-m7 §7.35): play gives the art of the town a switch shows; without it a
    // click on the fort asks nothing.
    let f = Fixture::new();
    let mut s = screen(&f, false);
    assert_eq!(s.ask(Input::Click(ON[0])), None);
    s.give_windows_kit(Some(f.kit()));
    assert_eq!(s.ask(Input::Click(ON[0])), Some(Ask::Fort));
    s.give_windows_kit(None);
    assert_eq!(s.ask(Input::Click(ON[0])), None);
    // A box the host tells over the fort (play's notice of a row's hire): its clock held, its OK by
    // Enter, then the fort the topmost again under the arrow.
    let mut s = fort_opened(&f);
    s.tell("Not yet.".to_string());
    assert_eq!(
        at(&s, 300).last().map(String::as_str),
        Some("cursor 0 0 10 21")
    );
    play(&mut s, 310, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.popup.as_ref().unwrap().ok);
    play(&mut s, 320, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.popup.is_none() && s.window_open().is_some());
    assert_eq!(at(&s, 320), ["top fort", "cursor 1 0 10 21"]);
}

/// A Conflux with its Magic University (21) at (10, 20), a visitor and a garrison hero as given
/// (E24 M7 T6e1), played to 299.
fn conflux(f: &Fixture, (visitor, garrison): (bool, bool)) -> Screen<'_> {
    let pieces = vec![PieceArt {
        building: 21,
        def: "d21".to_string(),
        x: 10,
        y: 20,
        outline: "o21".to_string(),
    }];
    let table = Table {
        factions: vec![Faction {
            index: 8,
            background: "Back.pcx".to_string(),
            music: String::new(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces,
        }],
    };
    let standing: &[u8] = &[21];
    let buildings = Buildings {
        standing,
        every_built: &[],
    };
    let view = View::load(&table, 8, buildings, &|_| Some(4)).unwrap();
    let map = ClickMap::build(&view, &zone).unwrap();
    let side = |hero: bool| Side {
        hero: hero.then_some("Halon"),
        army: None,
    };
    let town = Town {
        view,
        buildings,
        map,
        place: None,
        facts: Facts {
            faction: 8,
            standing,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: side(garrison),
            visitor: side(visitor),
            creatures: &f.hordes,
            ally: false,
            visitor_ally: false,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "",
    };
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
        windows: Some(f.kit()),
    });
    s.play(&[], 299).unwrap();
    s
}

#[test]
fn the_university_s_student_is_the_visitor_unless_an_upper_stack_is_selected() {
    // E24 M7 T6e1 (`town_university_open` 0x5D2DA0): the visitor, else the garrison hero, the
    // garrison hero with a stack of the upper bar selected; none without a hero.
    let f = Fixture::new();
    assert_eq!(conflux(&f, (false, false)).student(), None);
    assert_eq!(conflux(&f, (false, true)).student(), Some(Bar::Upper));
    let mut s = conflux(&f, (true, false));
    assert_eq!(s.student(), Some(Bar::Lower));
    s.selected = Some((Bar::Upper, 0));
    assert_eq!(s.student(), Some(Bar::Lower), "no garrison hero to take");
    let mut s = conflux(&f, (true, true));
    assert_eq!(s.student(), Some(Bar::Lower));
    s.selected = Some((Bar::Lower, 0));
    assert_eq!(s.student(), Some(Bar::Lower));
    s.selected = Some((Bar::Upper, 0));
    assert_eq!(s.student(), Some(Bar::Upper));
    // T6E-1: the upper bar's portrait selected chooses it as a stack does (0x5D2E10 reads the bar
    // alone), the lower's does not.
    s.selected = None;
    s.portrait = Some(Bar::Upper);
    assert_eq!(s.student(), Some(Bar::Upper));
    assert_eq!(s.transformer_bar(), Bar::Upper);
    s.portrait = Some(Bar::Lower);
    assert_eq!(s.student(), Some(Bar::Lower));
    assert_eq!(s.transformer_bar(), Bar::Lower);
}

#[test]
fn an_ally_s_hero_is_no_student_the_viewer_s_own_is() {
    // T6E-4 (E10 decision 24: the original teaches an ally's hero too, the engine refuses it): an
    // ally's visitor beside the viewer's garrison hero, an ally's garrison hero beside the
    // viewer's visitor even when chosen, no hero of the viewer's: the description's box.
    let f = Fixture::new();
    let mut s = conflux(&f, (true, true));
    s.opening.town.facts.visitor_ally = true;
    assert_eq!(s.student(), Some(Bar::Upper));
    let mut s = conflux(&f, (true, true));
    s.opening.town.facts.ally = true;
    s.portrait = Some(Bar::Upper);
    assert_eq!(s.student(), Some(Bar::Lower));
    // The Transformer's army by the same rule (0x5D2F90).
    assert_eq!(s.transformer_bar(), Bar::Lower);
    let mut s = conflux(&f, (true, false));
    s.opening.town.facts.visitor_ally = true;
    assert_eq!(s.student(), None);
    assert_eq!(s.transformer_bar(), Bar::Upper);
    assert_eq!(s.ask(Input::Click([11, 21])), None);
    play(&mut s, 400, Input::Click([11, 21])).unwrap();
    assert!(s.popup.is_some() && s.window().is_none());
}

#[test]
fn without_a_student_the_university_shows_its_description_in_an_ok_box() {
    let f = Fixture::new();
    let mut s = conflux(&f, (false, false));
    assert_eq!(s.ask(Input::Click([11, 21])), None);
    play(&mut s, 400, Input::Click([11, 21])).unwrap();
    let popup = s.popup.as_ref().unwrap();
    assert!(!popup.held);
    assert!(matches!(
        popup.shows,
        Shows::Message {
            picture: Some(Picture::Building(21)),
            ..
        }
    ));
    assert_eq!(s.window(), None);
}

#[test]
fn the_university_s_dialog_holds_the_screen_its_boxes_the_host_s_to_tell() {
    // E24 M7 T6e1 (recorded `university`): no tick under it; a box over it the default cursor
    // from its opening to its close; at OK's click the hover where the mouse moved and the steps
    // overdue at once.
    let f = Fixture::new();
    let mut s = conflux(&f, (true, false));
    s.window_top(300, "message");
    assert!(at(&s, 300).is_empty(), "no window: nothing");
    assert_eq!(
        s.ask(Input::Click([11, 21])),
        Some(Ask::University(Bar::Lower))
    );
    play(&mut s, 400, Input::Click([11, 21])).unwrap();
    assert_eq!(s.window(), Some(Window::University));
    assert!(at(&s, 400).contains(&"top university".to_string()));
    assert_eq!(s.next_due(), None);
    let due = s.deadline();
    s.play(&[], due + 500).unwrap();
    assert_eq!(s.deadline(), due, "its deadline kept");
    let t = due + 500;
    s.window_top(t, "message");
    s.window_top(t, "message");
    assert_eq!((s.cursor.kind, s.cursor.frame), (DEFAULT, 0));
    assert_eq!(
        at(&s, t).iter().filter(|l| l.starts_with("cursor")).count(),
        1
    );
    s.play(&[], t + 10).unwrap();
    s.window_top(t + 10, "university_buy");
    assert_eq!(s.cursor.kind, ADVENTURE);
    assert!(at(&s, t + 10).contains(&"top university_buy".to_string()));
    // OK's release away from the piece: the town again, the hover there, the overdue steps.
    play(&mut s, t + 20, Input::Pointer([700, 300])).unwrap();
    play(&mut s, t + 30, Input::Release([700, 300])).unwrap();
    s.window_closed(t + 30, false).unwrap();
    assert!(at(&s, t + 30).contains(&"top town".to_string()));
    assert_eq!(s.seen, [700, 300], "hovered there");
    assert!(s.deadline() > t + 30);
    // Closed by a key: no hover.
    play(&mut s, t + 100, Input::Click([11, 21])).unwrap();
    play(&mut s, t + 110, Input::Pointer([700, 300])).unwrap();
    play(&mut s, t + 120, Input::KeyUp(Key::Return)).unwrap();
    s.window_closed(t + 120, false).unwrap();
    assert_eq!(s.seen, [11, 21], "no hover");
}
