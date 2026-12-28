use super::*;
use alloc::vec;

use crate::text::pack::Pack;

const PACK: &str = r#"{
    "book": {
        "place": "<{{spell}}>{{level}}/{{mastery}};{{points}}={{cost}}",
        "place-unskilled": "<{{spell}}>{{level}};{{points}}={{cost}}",
        "points": "SP",
        "level": { "1": "L1", "2": "L2", "3": "L3", "4": "L4", "5": "L5" },
        "mastery": { "basic": "Bas", "advanced": "Adv", "expert": "Exp" }
    }
}"#;

fn catalogue() -> Catalogue {
    Catalogue {
        packs: vec![Pack::from_json("en", PACK).unwrap()],
    }
}

/// A spell of `schools` at `level`, its handle and number `n`, named `name`.
fn spell(n: u16, name: &str, level: u8, schools: u8) -> Spell {
    Spell {
        handle: n,
        original: u32::from(n),
        name: name.into(),
        description: format!("[{name}]\n\nIt does things."),
        level,
        schools,
        kind: Kind::Combat,
        mastery: 1,
        cost: 5,
    }
}

/// A hero with 20 spell points, Expert Fire and Basic Air, and `spells`.
fn hero(spells: Vec<Spell>) -> Hero {
    Hero {
        id: 7,
        mana: 20,
        schools: [1, 3, 0, 0],
        spells,
    }
}

/// Fourteen fire spells of level 1 (handles 0 to 13, names `f00` to `f13`) and an air one.
fn many() -> Hero {
    let mut spells: Vec<Spell> = (0..14)
        .map(|n| spell(n, &format!("f{n:02}"), 1, 2))
        .collect();
    spells.push(spell(20, "Gust", 2, 1));
    hero(spells)
}

#[test]
fn the_first_opening_shows_page_0_of_all_schools_and_the_memory_keeps_the_rest() {
    let mut memory = Memory::default();
    let mut book = Book::open(&mut memory, 7);
    assert_eq!(
        book,
        Book {
            tab: ALL,
            kind: Kind::Combat,
            page: 0
        }
    );
    // The fire tab's second page, remembered for the same hero (0x684B40, 0x6A34F4).
    let hero = many();
    let page = book.page(&hero, &catalogue());
    assert_eq!(
        book.click(&mut memory, TAB_AREAS + 1, (&hero, &page)),
        Outcome::Turned
    );
    assert_eq!(
        book.click(&mut memory, NEXT, (&hero, &page)),
        Outcome::Turned
    );
    assert_eq!(Book::open(&mut memory, 7), book);
    assert_eq!((book.tab, book.page), (2, 1));
    // An adventure bookmark last: the next opening shows combat spells of all schools, page 0.
    assert_eq!(
        book.key(&mut memory, Key::Adventure, &page),
        Outcome::Turned
    );
    assert_eq!(Book::open(&mut memory, 7).tab, ALL);
    // Another hero forgets the last one's page and tab.
    let mut book = Book::open(&mut memory, 7);
    book.click(&mut memory, TAB_AREAS, (&hero, &page));
    assert_eq!(
        Book::open(&mut memory, 8),
        Book::open(&mut Memory::default(), 8)
    );
}

#[test]
fn the_page_lists_the_tab_s_spells_by_level_school_and_name() {
    let mut a = spell(1, "Bless", 1, 8);
    a.kind = Kind::Adventure;
    let hero = hero(vec![
        spell(2, "zap", 2, 2),
        spell(3, "Arrow", 1, ALL),
        spell(4, "bolt", 1, 2),
        spell(5, "Aim", 1, 2),
        spell(6, "Haste", 1, 1),
        a,
    ]);
    let book = Book::open(&mut Memory::default(), 7);
    // All schools: the arrow under the school its hero knows best (fire: Expert); fire's bit 2
    // after air's 1.
    let names: Vec<(&str, u8)> = book
        .entries(&hero)
        .into_iter()
        .map(|(s, school)| (s.name.as_str(), school))
        .collect();
    assert_eq!(
        names,
        [
            ("Haste", 1),
            ("Aim", 2),
            ("Arrow", 2),
            ("bolt", 2),
            ("zap", 2)
        ]
    );
    // A school's tab: its spells under its bit.
    let fire = Book { tab: 2, ..book };
    assert_eq!(fire.entries(&hero).len(), 4);
    let adventure = Book {
        kind: Kind::Adventure,
        ..book
    };
    assert_eq!(adventure.entries(&hero).len(), 1);
}

#[test]
fn a_spell_of_no_known_school_shows_on_the_tab_of_all_schools_alone() {
    // R4-4: its schools none of the layout's, no bit: listed under no school on the tab of all
    // schools (before a school's spell of its level), on no school's tab.
    let hero = hero(vec![spell(2, "Odd", 1, 0), spell(3, "Gust", 1, 1)]);
    let book = Book::open(&mut Memory::default(), 7);
    let names: Vec<(&str, u8)> = book
        .entries(&hero)
        .into_iter()
        .map(|(s, school)| (s.name.as_str(), school))
        .collect();
    assert_eq!(names, [("Odd", 0), ("Gust", 1)]);
    for tab in [1, 2, 4, 8] {
        let school = Book { tab, ..book };
        let listed: Vec<u16> = school
            .entries(&hero)
            .iter()
            .map(|(s, _)| s.handle)
            .collect();
        assert_eq!(listed, if tab == 1 { vec![3] } else { vec![] }, "{tab}");
    }
}

#[test]
fn the_best_school_is_tried_air_fire_earth_water() {
    assert_eq!(best_school([0, 0, 0, 0], ALL), 1);
    assert_eq!(best_school([0, 1, 0, 0], ALL), 2);
    assert_eq!(best_school([0, 0, 0, 1], ALL), 8);
    assert_eq!(best_school([0, 0, 2, 1], ALL), 4);
    assert_eq!(best_school([3, 3, 3, 3], 4 | 8), 8);
    assert_eq!(best_school([3, 3, 3, 3], 0), 0);
}

#[test]
fn a_school_s_index_is_its_first_bit_all_of_them_4_and_none_0() {
    assert_eq!(index_of(ALL), 4);
    assert_eq!(index_of(2 | 8), 1);
    assert_eq!(index_of(8), 3);
    assert_eq!(index_of(0), 0);
}

#[test]
fn a_page_holds_twelve_places_a_school_s_first_its_emblem() {
    let hero = many();
    let catalogue = catalogue();
    let all = Book::open(&mut Memory::default(), 7);
    let page = all.page(&hero, &catalogue);
    assert!(page.places.iter().all(Option::is_some));
    assert_eq!(page.emblem, None);
    assert!(!page.previous && page.next);
    let first = page.places[0].as_ref().unwrap();
    assert_eq!(first.text, "<f00>L1/Bas;SP=5");
    assert_eq!(first.hint, "[f00] (L1)");
    assert_eq!((first.school, first.mastery, first.greyed), (1, 1, false));
    let second = Book { page: 1, ..all }.page(&hero, &catalogue);
    let shown: Vec<bool> = second.places.iter().map(Option::is_some).collect();
    assert_eq!(&shown[..3], [true, true, true]);
    assert!(shown[3..].iter().all(|s| !s));
    assert!(second.previous && !second.next);
    // Fire's first page: the emblem over places 0 and 1, ten spells; its second starts two earlier.
    let fire = Book { tab: 2, ..all };
    let page = fire.page(&hero, &catalogue);
    assert_eq!(page.emblem, Some(1));
    assert!(page.places[..2].iter().all(Option::is_none));
    assert_eq!(page.places[2].as_ref().unwrap().handle, 0);
    let page = Book { page: 1, ..fire }.page(&hero, &catalogue);
    assert_eq!(page.places[0].as_ref().unwrap().handle, 10);
    assert_eq!(page.places[3].as_ref().unwrap().handle, 13);
    assert!(page.places[4].is_none() && !page.next);
    assert!(place_of(&page, 3).is_some() && place_of(&page, 12).is_none());
}

#[test]
fn a_place_s_text_names_the_mastery_and_greys_a_spell_above_the_mana() {
    let mut dear = spell(1, "Dear", 3, 4);
    dear.cost = 21;
    dear.mastery = 0;
    let mut sure = spell(2, "Sure", 5, 4);
    sure.mastery = 3;
    let hero = hero(vec![dear, sure]);
    let page = Book::open(&mut Memory::default(), 7).page(&hero, &catalogue());
    let [Some(a), Some(b)] = [&page.places[0], &page.places[1]] else {
        panic!("two places");
    };
    assert_eq!((a.text.as_str(), a.greyed), ("<Dear>L3;SP=21", true));
    assert_eq!((b.text.as_str(), b.mastery), ("<Sure>L5/Exp;SP=5", 3));
}

#[test]
fn the_items_show_the_page() {
    let hero = many();
    let mut book = Book::open(&mut Memory::default(), 7);
    book.tab = 2;
    let mut page = book.page(&hero, &catalogue());
    page.places[3].as_mut().unwrap().greyed = true;
    let ribbons: Vec<String> = ["a.def", "f.def", "w.def", "e.def"]
        .map(String::from)
        .to_vec();
    let shown = book.shown(&page, &hero, (&ribbons, 3), "hi");
    assert_eq!(shown.players[&BACKGROUND], 3);
    // Places 0 and 1 under the emblem: nothing.
    assert!(shown.state(RIBBONS).hidden && shown.state(ICONS + 1).hidden);
    assert_eq!(shown.defs[&(RIBBONS + 2)], "f.def");
    assert_eq!(shown.frames[&(RIBBONS + 2)], 1);
    assert_eq!(shown.frames[&(ICONS + 2)], 0);
    assert!(shown.texts[&(TEXTS + 2)].starts_with("<f00>"));
    assert!(shown.state(TEXTS + 3).disabled && !shown.state(TEXTS + 2).disabled);
    assert_eq!(shown.frames[&EMBLEM], 1);
    assert_eq!(shown.frames[&TABS], 1);
    assert!(shown.state(PREVIOUS).hidden && !shown.state(NEXT).hidden);
    assert_eq!(
        (shown.texts[&MANA].as_str(), shown.texts[&STATUS].as_str()),
        ("20", "hi")
    );
    // All schools, the last page: no emblem, the tabs' frame 4, the next corner hidden; a school
    // without a ribbon DEF shows its frame alone.
    book.tab = ALL;
    book.page = 1;
    let page = book.page(&hero, &catalogue());
    let shown = book.shown(&page, &hero, (&ribbons[..1], 0), "");
    assert!(shown.state(EMBLEM).hidden && shown.state(NEXT).hidden);
    assert!(!shown.state(PREVIOUS).hidden);
    assert_eq!(shown.frames[&TABS], 4);
    // The fire spells' ribbons (places 0 and 1) have no DEF in the one given, the air one's has.
    assert!(!shown.defs.contains_key(&RIBBONS) && shown.defs.contains_key(&(RIBBONS + 2)));
}

#[test]
fn a_place_gives_its_spell_or_refuses_it() {
    let mut dear = spell(1, "Dear", 3, 4);
    dear.cost = 21;
    let hero = hero(vec![spell(0, "Cheap", 1, 4), dear]);
    let mut memory = Memory::default();
    let mut book = Book::open(&mut memory, 7);
    let page = book.page(&hero, &catalogue());
    assert_eq!(
        book.click(&mut memory, ICONS, (&hero, &page)),
        Outcome::Chosen(0)
    );
    assert_eq!(
        book.click(&mut memory, ICONS + 1, (&hero, &page)),
        Outcome::Refused { cost: 21, mana: 20 }
    );
    assert_eq!(
        book.click(&mut memory, ICONS + 2, (&hero, &page)),
        Outcome::Nothing
    );
    // An adventure spell in battle: its description.
    let mut boat = spell(9, "Boat", 1, 4);
    boat.kind = Kind::Adventure;
    let hero = self::hero(vec![boat]);
    book.click(&mut memory, ADVENTURE, (&hero, &page));
    let page = book.page(&hero, &catalogue());
    assert_eq!(
        book.click(&mut memory, ICONS, (&hero, &page)),
        Outcome::Described(9)
    );
    assert_eq!(
        book.click(&mut memory, ICONS + 1, (&hero, &page)),
        Outcome::Nothing
    );
}

#[test]
fn the_tabs_bookmarks_corners_and_close_turn_or_close_the_book() {
    let hero = many();
    let mut memory = Memory::default();
    let mut book = Book::open(&mut memory, 7);
    let page = book.page(&hero, &catalogue());
    let mut click = |book: &mut Book, id| book.click(&mut memory, id, (&hero, &page));
    // The tab already open, the bookmark already taken: nothing.
    assert_eq!(click(&mut book, TAB_AREAS + 4), Outcome::Nothing);
    assert_eq!(click(&mut book, COMBAT), Outcome::Nothing);
    assert_eq!(click(&mut book, TAB_AREAS + 3), Outcome::Turned);
    assert_eq!(book.tab, 8);
    assert_eq!(click(&mut book, NEXT), Outcome::Turned);
    assert_eq!(click(&mut book, PREVIOUS), Outcome::Turned);
    assert_eq!(book.page, 0);
    assert_eq!(click(&mut book, ADVENTURE), Outcome::Turned);
    assert_eq!(click(&mut book, COMBAT), Outcome::Turned);
    assert_eq!(book.kind, Kind::Combat);
    assert_eq!(click(&mut book, CLOSE), Outcome::Closed);
    assert_eq!(click(&mut book, BACKGROUND), Outcome::Nothing);
}

#[test]
fn the_keys_close_take_bookmarks_turn_pages_and_go_round_the_tabs() {
    let hero = many();
    let catalogue = catalogue();
    let mut memory = Memory::default();
    let mut book = Book::open(&mut memory, 7);
    let first = book.page(&hero, &catalogue);
    assert_eq!(book.key(&mut memory, Key::Close, &first), Outcome::Closed);
    assert_eq!(book.key(&mut memory, Key::Combat, &first), Outcome::Nothing);
    assert_eq!(
        book.key(&mut memory, Key::Previous, &first),
        Outcome::Nothing
    );
    assert_eq!(book.key(&mut memory, Key::Next, &first), Outcome::Turned);
    let last = book.page(&hero, &catalogue);
    assert_eq!(book.key(&mut memory, Key::Next, &last), Outcome::Nothing);
    assert_eq!(book.key(&mut memory, Key::Previous, &last), Outcome::Turned);
    assert_eq!(book.page, 0);
    // From all schools up: water, fire, earth, air, all again; down from all: air.
    let tabs: Vec<u8> = [Key::TabUp; 5]
        .into_iter()
        .map(|k| {
            book.key(&mut memory, k, &first);
            book.tab
        })
        .collect();
    assert_eq!(tabs, [4, 2, 8, 1, ALL]);
    book.key(&mut memory, Key::TabDown, &first);
    assert_eq!(book.tab, 1);
    assert_eq!(
        book.key(&mut memory, Key::Adventure, &first),
        Outcome::Turned
    );
    assert_eq!(book.key(&mut memory, Key::Combat, &first), Outcome::Turned);
}

/// The battle layout file's `[book]` (the other tables left to `h3_view::layout`).
#[derive(serde::Deserialize)]
struct File {
    book: BookLayout,
}

/// The committed battle layout's book.
const BATTLE: &str = include_str!("../../../../layouts/battle.toml");

fn layout() -> BookLayout {
    toml::from_str::<File>(BATTLE)
        .unwrap()
        .book
        .checked()
        .unwrap()
}

#[test]
fn a_layout_s_schools_are_the_four_the_book_draws_and_its_loops_expand() {
    let book = layout();
    assert_eq!(book.schools, ["air", "fire", "water", "earth"]);
    // The places' twelve icons, ribbons and texts and the five tabs' areas, each an item.
    for id in [RIBBONS, ICONS, LAST_ICON, TEXTS, TAB_AREAS, LAST_TAB] {
        assert!(book.dialog.item(id).is_some(), "item {id}");
    }
    let four = "schools = [\"air\", \"fire\", \"water\", \"earth\"]";
    for schools in [
        "[\"air\", \"fire\", \"water\"]",
        "[\"air\", \"fire\", \"water\", \"air\"]",
    ] {
        let text = BATTLE.replacen(four, &alloc::format!("schools = {schools}"), 1);
        let error = toml::from_str::<File>(&text)
            .unwrap()
            .book
            .checked()
            .unwrap_err();
        assert!(error.starts_with("book.schools: "), "{error}");
    }
}

const HINTS: &str = r#"{
    "book": {
        "level": { "1": "L1", "2": "L2" },
        "hint": { "fire": "Fire!", "close": "Shut" }
    }
}"#;

#[test]
fn the_open_book_takes_presses_keys_and_the_mouse() {
    let layout = layout();
    let catalogue = Catalogue {
        packs: vec![
            Pack::from_json("en", HINTS).unwrap(),
            Pack::from_json("en", PACK).unwrap(),
        ],
    };
    let mut memory = Memory::default();
    let mut open = Open::new(&mut memory, many(), &catalogue);
    assert_eq!((open.status.as_str(), open.cursor), ("", None));
    // The fire tab's area on the screen (the dialog at (90, 2), the area at its (523, 205)).
    assert_eq!(
        open.press(&mut memory, (&layout, &catalogue), [654, 228]),
        Outcome::Turned
    );
    assert_eq!((open.book.tab, open.page.emblem), (2, Some(1)));
    assert_eq!(open.turned, Some(Turn::On));
    // Outside the book nothing takes the press.
    assert_eq!(
        open.press(&mut memory, (&layout, &catalogue), [20, 300]),
        Outcome::Nothing
    );
    assert_eq!(
        open.key(&mut memory, Key::Next, &catalogue),
        Outcome::Turned
    );
    assert_eq!(open.page.places[0].as_ref().map(|p| p.handle), Some(10));
    // The mouse over place 0's icon (its centre (246, 123)): its hint, the cursor over an item.
    assert!(open.hover(&mut memory, (&layout, &catalogue), [246, 123]));
    assert_eq!((open.status.as_str(), open.cursor), ("[f10] (L1)", Some(1)));
    // The same item again: nothing changes.
    assert!(!open.hover(&mut memory, (&layout, &catalogue), [247, 124]));
    // The fire tab's own hint, the close's; the book's picture has none; outside: nothing.
    assert!(open.hover(&mut memory, (&layout, &catalogue), [654, 228]));
    assert_eq!(open.status, "Fire!");
    assert!(open.hover(&mut memory, (&layout, &catalogue), [585, 430]));
    assert_eq!(open.status, "Shut");
    assert!(open.hover(&mut memory, (&layout, &catalogue), [300, 30]));
    assert_eq!((open.status.as_str(), open.cursor), ("", Some(1)));
    assert!(open.hover(&mut memory, (&layout, &catalogue), [20, 300]));
    assert_eq!((open.status.as_str(), open.cursor), ("", Some(0)));
    // On the air tab the emblem takes the mouse over place 0, whose icon is hidden.
    let mut open = Open::new(&mut memory, many(), &catalogue);
    open.key(&mut memory, Key::TabDown, &catalogue);
    assert!(open.hover(&mut memory, (&layout, &catalogue), [246, 123]));
    // Reopened, the mouse resting on the item it was over last: the original's shows no hint
    // (0x684B4C is never reset; CLT-Q26), the client's forgets the item at each opening.
    let mut fixed = memory;
    let mut original = Memory {
        bugs: Bugs::Original,
        ..memory
    };
    let mut again = Open::new(&mut original, many(), &catalogue);
    assert!(!again.hover(&mut original, (&layout, &catalogue), [246, 123]));
    assert_eq!(again.status, "");
    let mut client = Open::new(&mut fixed, many(), &catalogue);
    assert!(client.hover(&mut fixed, (&layout, &catalogue), [246, 123]));
    assert_eq!(client.cursor, Some(1));
    // The cursor it set: none yet in the reopened book; over an item frame 1 and its hot spot.
    assert_eq!(again.cursor(&layout), None);
    assert_eq!(open.cursor(&layout), Some((1, [0, 0])));
    // A frame past the layout's hot spots: its spot (0, 0).
    let past = Open {
        cursor: Some(99),
        ..open.clone()
    };
    assert_eq!(past.cursor(&layout), Some((99, [0, 0])));
    // Its draws: the dialog's shadow, then its items as shown.
    let draws = again.dialog_draws(&layout, "PLAYERS.PAL", 2);
    assert!(
        draws[..4]
            .iter()
            .all(|d| matches!(d, crate::ui::Draw::Darken { .. }))
    );
    assert!(matches!(
        &draws[4],
        crate::ui::Draw::Picture { picture, player: Some(p), .. }
            if picture == "Spelback.pcx" && p.player == 2
    ));
}

#[test]
fn each_opener_takes_its_bookmark_and_the_hero_screen_s_the_one_remembered() {
    let hero = many();
    let catalogue = catalogue();
    let mut memory = Memory::default();
    // A new hero: the cast button's and the hero screen's the adventure bookmark, all schools,
    // page 0, remembered (0x59C7A4).
    let mut book = Book::opened(&mut memory, 7, Opener::HeroScreen);
    assert_eq!((book.kind, book.tab, book.page), (Kind::Adventure, ALL, 0));
    let mut fresh = Memory::default();
    assert_eq!(Book::opened(&mut fresh, 7, Opener::Cast), book);
    // The fire tab's second page of the combat bookmark: the hero screen's shows it again, the
    // cast button's its own bookmark at all schools, page 0, which the hero screen's then shows.
    let page = book.page(&hero, &catalogue);
    book.click(&mut memory, COMBAT, (&hero, &page));
    book.click(&mut memory, TAB_AREAS + 1, (&hero, &page));
    book.click(&mut memory, NEXT, (&hero, &page));
    assert_eq!(Book::opened(&mut memory, 7, Opener::HeroScreen), book);
    assert_eq!(Book::open(&mut memory, 7), book);
    let cast = Book::opened(&mut memory, 7, Opener::Cast);
    assert_eq!((cast.kind, cast.tab, cast.page), (Kind::Adventure, ALL, 0));
    assert_eq!(Book::opened(&mut memory, 7, Opener::HeroScreen), cast);
    // The adventure bookmark's fire tab remembered: the cast button's shows it again.
    let mut cast = cast;
    cast.click(&mut memory, TAB_AREAS + 1, (&hero, &page));
    assert_eq!(Book::opened(&mut memory, 7, Opener::Cast), cast);
    // Another hero: the hero screen's starts again.
    let other = Book::opened(&mut memory, 8, Opener::HeroScreen);
    assert_eq!((other.kind, other.tab), (Kind::Adventure, ALL));
    assert_eq!(Opener::default(), Opener::Battle);
}

#[test]
fn a_place_s_press_casts_on_the_opener_s_own_bookmark_alone() {
    let mut dear = spell(1, "Dear", 3, 4);
    dear.cost = 21;
    dear.kind = Kind::Adventure;
    let mut cheap = spell(0, "Cheap", 1, 4);
    cheap.kind = Kind::Adventure;
    let hero = hero(vec![cheap, dear, spell(2, "Zap", 1, 2)]);
    let catalogue = catalogue();
    let mut memory = Memory::default();
    let mut book = Book::opened(&mut memory, 7, Opener::Cast);
    let page = book.page(&hero, &catalogue);
    let cast = Opener::Cast;
    assert_eq!(
        book.click_by(&mut memory, ICONS, (&hero, &page), cast),
        Outcome::Chosen(0)
    );
    assert_eq!(
        book.click_by(&mut memory, ICONS + 1, (&hero, &page), cast),
        Outcome::Refused { cost: 21, mana: 20 }
    );
    // The hero screen's: every place its description.
    let screen = Opener::HeroScreen;
    assert_eq!(
        book.click_by(&mut memory, ICONS + 1, (&hero, &page), screen),
        Outcome::Described(1)
    );
    // The cast button's on the combat bookmark: a combat spell's description.
    book.click_by(&mut memory, COMBAT, (&hero, &page), cast);
    let page = book.page(&hero, &catalogue);
    assert_eq!(
        book.click_by(&mut memory, ICONS, (&hero, &page), cast),
        Outcome::Described(2)
    );
    assert_eq!(
        book.click_by(&mut memory, ICONS + 1, (&hero, &page), cast),
        Outcome::Nothing
    );
}

const HELPS: &str = r#"{
    "book": {
        "help": { "fire": "About fire", "close": "About the close", "points": "About points" },
        "damage": "\nDoes {{damage}}."
    }
}"#;

#[test]
fn the_right_button_shows_a_place_s_spell_or_an_item_s_help() {
    let layout = layout();
    let catalogue = Catalogue {
        packs: vec![
            Pack::from_json("en", HELPS).unwrap(),
            Pack::from_json("en", PACK).unwrap(),
        ],
    };
    let mut memory = Memory::default();
    let open = Open::opened(&mut memory, many(), &catalogue, Opener::HeroScreen);
    assert_eq!(
        (open.opener, open.book.kind),
        (Opener::HeroScreen, Kind::Adventure)
    );
    let mut open = Open::opened(&mut memory, many(), &catalogue, Opener::Cast);
    open.key(&mut memory, Key::Combat, &catalogue);
    let help = |open: &Open, point| open.help((&layout, &catalogue), point);
    // Place 0's icon, the fire tab, the close, the spell points; the picture and outside nothing.
    assert_eq!(help(&open, [246, 123]), Help::Spell(0));
    assert_eq!(help(&open, [654, 228]), Help::Text("About fire".into()));
    assert_eq!(
        help(&open, [585, 430]),
        Help::Text("About the close".into())
    );
    assert_eq!(help(&open, [525, 430]), Help::Text("About points".into()));
    assert_eq!(help(&open, [300, 30]), Help::Nothing);
    assert_eq!(help(&open, [20, 300]), Help::Nothing);
    // An empty place: nothing.
    open.key(&mut memory, Key::Next, &catalogue);
    assert_eq!(open.page.places[4], None);
    assert_eq!(help(&open, [418, 219]), Help::Nothing);
    // A spell's whole text: its description, a damage spell's damage after it.
    let spell = open.spell(10).unwrap().clone();
    assert_eq!(open.spell(99), None);
    assert_eq!(whole_text(&spell, None, &catalogue), spell.description);
    assert_eq!(
        whole_text(&spell, Some(45), &catalogue),
        format!("{}\nDoes 45.", spell.description)
    );
}

#[test]
fn each_turn_names_the_clip_the_original_plays_before_it() {
    // E24 M6 T9 (design-m6 §6.58): `PgTrnLft` for the page before and the combat bookmark,
    // `PgTrnRgh` for every other turn; none before a turn, the last one's kept at an input that
    // turns nothing.
    let layout = layout();
    let catalogue = catalogue();
    let mut memory = Memory::default();
    let mut open = Open::new(&mut memory, many(), &catalogue);
    assert_eq!(open.turned, None);
    let mut key = |open: &mut Open, key| {
        open.key(&mut memory, key, &catalogue);
        open.turned
    };
    assert_eq!(key(&mut open, Key::Combat), None);
    for (pressed, turn) in [
        (Key::Next, Turn::On),
        (Key::Previous, Turn::Back),
        (Key::TabDown, Turn::On),
        (Key::Adventure, Turn::On),
        (Key::Combat, Turn::Back),
        (Key::Combat, Turn::Back),
        (Key::TabUp, Turn::On),
    ] {
        assert_eq!(key(&mut open, pressed), Some(turn), "{pressed:?}");
    }
    // By the mouse: the next page's corner, then the previous one's; the bookmarks.
    for (point, turn) in [
        ([90 + 501, 2 + 90], Turn::On),
        ([90 + 113, 2 + 96], Turn::Back),
        ([90 + 370, 2 + 425], Turn::On),
        ([90 + 237, 2 + 427], Turn::Back),
    ] {
        let pressed = open.press(&mut memory, (&layout, &catalogue), point);
        assert_eq!((pressed, open.turned), (Outcome::Turned, Some(turn)));
    }
}
