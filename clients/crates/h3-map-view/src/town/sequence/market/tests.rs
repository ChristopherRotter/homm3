use super::super::tests::{at, bar, panel, zone};
use super::super::{Ask, Input, Key, Opening, Shows, Timed, Town, WindowKit};
use super::*;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Dialog;

use crate::garrison::Bar;
use crate::town::dwelling::TownCreatures;
use crate::town::hover::{ClickMap, Facts, Side};
use crate::town::panel::TownLayout;
use crate::town::{Buildings, Faction, PieceArt, Table, View};

/// The view's buildings: the Marketplace, the merchants' 17 and the guild's 21, each a piece 100
/// apart from (10, 20) with a zone of 4 × 2.
const PIECES: [u8; 3] = [14, 17, 21];
/// A point on each piece's zone.
const MARKET: [i32; 2] = [11, 21];
const SPECIAL: [i32; 2] = [111, 21];
const SECOND: [i32; 2] = [211, 21];

/// What the screens are laid out from.
struct Fixture {
    layout: TownLayout,
    texts: Catalogue,
    panel: Dialog,
    bar: Dialog,
    creatures: TownCreatures,
}

impl Fixture {
    fn new() -> Self {
        let json = concat!(
            r#"{ "map.town.smith-visitors": "Only a visitor: {{name}}", "#,
            r#""map.town.special_dungeon-17": "Artifact Merchants", "#,
            r#""map.town.special_stronghold-21": "Freelancer's Guild" }"#,
        );
        Self {
            layout: TownLayout::parse(include_str!("../../../../../../map/layouts/town.toml"))
                .unwrap(),
            texts: Catalogue {
                packs: vec![Pack::from_json("en", json).unwrap()],
            },
            panel: panel(),
            bar: bar(),
            creatures: TownCreatures::default(),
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

/// Who is in the town: its faction, a visitor (an ally's or not), a garrison hero, an ally's town.
#[derive(Clone, Copy)]
struct Who {
    faction: u8,
    visitor: bool,
    visitor_ally: bool,
    garrison: bool,
    ally: bool,
}

/// A town of `faction` with a visitor.
const fn visited(faction: u8) -> Who {
    Who {
        faction,
        visitor: true,
        visitor_ally: false,
        garrison: false,
        ally: false,
    }
}

/// The town of `who`, its heroes' one stack `whole` (20) or after a sale (5).
fn town(f: &Fixture, who: Who, whole: bool) -> Town<'_> {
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
            index: who.faction,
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
    let view = View::load(&table, who.faction, buildings, &|_| Some(4)).unwrap();
    let map = ClickMap::build(&view, &zone).unwrap();
    let army: &[[i32; 2]] = if whole { &[[0, 20]] } else { &[[0, 5]] };
    let side = |hero: bool| Side {
        hero: hero.then_some("Hero"),
        army: hero.then_some(army),
    };
    Town {
        view,
        buildings,
        map,
        place: None,
        facts: Facts {
            faction: who.faction,
            standing: &PIECES,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: side(who.garrison),
            visitor: side(who.visitor),
            creatures: &f.creatures,
            ally: who.ally,
            visitor_ally: who.visitor_ally,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "",
    }
}

/// The screen opened over the town of `who`, its first frame step run.
fn screen(f: &Fixture, who: Who) -> Screen<'_> {
    let mut s = Screen::open(Opening {
        town: town(f, who, true),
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

fn play(screen: &mut Screen<'_>, t: u32, input: Input) {
    screen.play(&[Timed { at: t, input }], t).unwrap();
}

/// What a click at `point` asks of the screen over the town of `who`.
fn asks(f: &Fixture, who: Who, point: [i32; 2]) -> Option<Ask> {
    screen(f, who).ask(Input::Click(point))
}

#[test]
fn each_market_building_opens_the_screen_its_entry_does() {
    // E24 M7 T6e3 (0x5D3869, 0x5D3CDC, 0x5D3A10): the Marketplace with or without a hero its
    // screen 0, the merchants of three factions their screen 2, the Stronghold's guild screen 4.
    let f = Fixture::new();
    let market = |page| Some(Ask::Market(page));
    let empty = Who {
        visitor: false,
        ..visited(5)
    };
    assert_eq!(asks(&f, visited(5), MARKET), market(Page::Resources));
    assert_eq!(asks(&f, empty, MARKET), market(Page::Resources));
    for faction in [2, 5, 8] {
        assert_eq!(asks(&f, visited(faction), SPECIAL), market(Page::Buy));
    }
    assert_eq!(asks(&f, visited(6), SECOND), market(Page::Sell));
    // Another faction's 17 and 21 (a Dungeon's Mana Vortex): their descriptions.
    assert_eq!(asks(&f, visited(6), SPECIAL), None);
    assert_eq!(asks(&f, visited(5), SECOND), None);
}

#[test]
fn an_ally_s_marketplace_and_one_on_another_s_turn_open_nothing() {
    // 0x5D387F, 0x5D3896: the Marketplace its owner's in its own turn; the ally's merchants and
    // guild open for the viewer's visitor.
    let f = Fixture::new();
    let ally = Who {
        ally: true,
        ..visited(5)
    };
    let mut s = screen(&f, ally);
    assert_eq!(s.ask(Input::Click(MARKET)), None);
    play(&mut s, 400, Input::Click(MARKET));
    assert_eq!((s.window(), s.popup.is_some()), (None, false));
    assert_eq!(asks(&f, ally, SPECIAL), Some(Ask::Market(Page::Buy)));
    // Another player's turn: the guild's window (the host's read-only), the Marketplace's and the
    // merchants' clicks nothing (MCL-STUB-209), without a visitor the merchants' box all the same.
    let mut s = screen(&f, visited(6));
    s.wait();
    assert_eq!(s.ask(Input::Click(SECOND)), Some(Ask::Market(Page::Sell)));
    play(&mut s, 400, Input::Click(MARKET));
    let mut s = screen(&f, visited(5));
    s.wait();
    assert_eq!(s.ask(Input::Click(SPECIAL)), None);
    play(&mut s, 400, Input::Click(SPECIAL));
    assert_eq!((s.window(), s.popup.is_some()), (None, false));
    let mut s = screen(
        &f,
        Who {
            visitor: false,
            ..visited(5)
        },
    );
    s.wait();
    play(&mut s, 400, Input::Click(SPECIAL));
    assert!(s.popup.is_some());
}

#[test]
fn without_a_visitor_the_merchants_and_the_guild_show_their_box_and_end_the_click() {
    // 0x5E9D2E, 0x5E9EAF (recorded `merchants-none`, `guild-none`): GENRLTXT 274 in an OK box; the
    // garrison hero never counts, nor an ally's visitor; at its close the click's end (0x5D3D67),
    // no hover.
    let f = Fixture::new();
    let none = Who {
        visitor: false,
        garrison: true,
        ..visited(5)
    };
    let mut s = screen(&f, none);
    assert_eq!(s.ask(Input::Click(SPECIAL)), None);
    s.selected = Some((Bar::Upper, 0));
    play(&mut s, 400, Input::Click(SPECIAL));
    let popup = s.popup.as_ref().unwrap();
    assert!(!popup.held);
    let Shows::Message { text, picture, .. } = &popup.shows else {
        unreachable!("no message box");
    };
    assert_eq!(text, "Only a visitor: Artifact Merchants");
    assert!(picture.is_none());
    assert_eq!(s.selected, Some((Bar::Upper, 0)));
    play(&mut s, 500, Input::KeyDown(Key::Return));
    play(&mut s, 510, Input::KeyUp(Key::Return));
    assert!(s.popup.is_none());
    assert_eq!(s.selected, None, "the click's end");
    let ally = Who {
        visitor_ally: true,
        ..visited(6)
    };
    let mut s = screen(&f, ally);
    play(&mut s, 400, Input::Click(SECOND));
    let popup = s.popup.as_ref().unwrap();
    assert!(
        matches!(&popup.shows, Shows::Message { text, .. } if text.ends_with("Freelancer's Guild"))
    );
    // Another click's box ends no click: the merchants' flag gone with theirs.
    assert!(!screen(&f, visited(5)).market_refused(17));
    // The garrison hero's portrait selected changes nothing (the entries read the visitor alone),
    // and the click's end clears it too.
    let mut s = screen(&f, none);
    s.portrait = Some(Bar::Upper);
    assert_eq!(s.ask(Input::Click(SPECIAL)), None);
    play(&mut s, 400, Input::Click(SPECIAL));
    play(&mut s, 500, Input::KeyDown(Key::Return));
    play(&mut s, 510, Input::KeyUp(Key::Return));
    assert_eq!((s.popup.is_none(), s.portrait), (true, None));
    let both = Who {
        garrison: true,
        ..visited(5)
    };
    let mut s = screen(&f, both);
    s.portrait = Some(Bar::Upper);
    assert_eq!(
        s.ask(Input::Click(SPECIAL)),
        Some(Ask::Market(Page::Buy)),
        "the visitor's"
    );
}

#[test]
fn the_window_holds_the_screen_and_its_close_ends_the_click() {
    // Recorded `market-trade`, `guild-sale`: no tick under it, a held dialog the host's to tell; at
    // OK's click the click's end, the hover where the mouse moved and the overdue steps; by a key
    // no hover; after a sale the facts after it.
    let f = Fixture::new();
    let mut s = screen(&f, visited(6));
    s.selected = Some((Bar::Lower, 0));
    s.split = true;
    play(&mut s, 400, Input::Click(SECOND));
    assert_eq!(s.window(), Some(Window::Market));
    assert!(at(&s, 400).contains(&"top market".to_string()));
    let [x, y] = s.cursor.at;
    assert!(at(&s, 400).contains(&format!("cursor 1 0 {x} {y}")));
    assert_eq!([x, y], [210, 21], "the cursor at the mouse at once");
    assert_eq!(s.next_due(), None);
    let due = s.deadline();
    s.play(&[], due + 500).unwrap();
    assert_eq!(s.deadline(), due, "its deadline kept");
    let t = due + 500;
    s.window_top(t, "creature");
    assert!(at(&s, t).contains(&"top creature".to_string()));
    s.play(&[], t + 10).unwrap();
    s.window_top(t + 10, "market");
    play(&mut s, t + 20, Input::Pointer([700, 300]));
    play(&mut s, t + 30, Input::Release([700, 300]));
    assert_eq!(s.selected, Some((Bar::Lower, 0)));
    s.give(town(&f, visited(6), false));
    s.window_closed(t + 30, true).unwrap();
    assert!(at(&s, t + 30).contains(&"top town".to_string()));
    assert_eq!((s.selected, s.split, s.taken()), (None, false, 1));
    assert_eq!(s.seen, [700, 300], "hovered there");
    assert!(s.deadline() > t + 30);
    let army = s.opening.town.facts.visitor.army.unwrap();
    assert_eq!(army[0], [0, 5], "the facts after the sale");
    play(&mut s, t + 100, Input::Click(MARKET));
    play(&mut s, t + 110, Input::Pointer([700, 300]));
    play(&mut s, t + 120, Input::KeyUp(Key::Escape));
    s.window_closed(t + 120, false).unwrap();
    assert_eq!(s.seen, MARKET, "no hover");
    // A sale without the facts after it is the host's fault.
    play(&mut s, t + 200, Input::Click(MARKET));
    assert!(s.window_closed(t + 200, true).is_err());
}
