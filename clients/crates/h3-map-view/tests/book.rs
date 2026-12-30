//! `h3_map_view::book` (E24 M6 T5c1, `docs/epics/E24-design-m6.md` §6.21): the spell book on the
//! map from the engine's facts of a game the engine builds on a writer's map with the repository's
//! packs (an invented pack of words), opened by the cast button and over the hero screen by its
//! Spell Book, with the boxes its presses show. Integration tests, not the module's own: its code
//! is then measured in one build of the library alone (the coverage gate counts the library's test
//! build and the one these link apart).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_content::SpellCategory;
use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::book::{self, Answer, Book, Clips, Facts, Over};
use h3_map_view::creature::{self, Sources};
use h3_map_view::engine;
use h3_map_view::hero::{self, BOOK_AT, Kit, Opening, Portraits, Told, WORN};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::page_turn::{self, Clip};
use h3_protocol::map::game::{book_spell, manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{BookSpell, GameManifest, GameObservation, MapIdentity};
use h3_render::Bugs;
use h3_ui::book::{Kind, Memory, Opener, Turn};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Draw, Item};
use h3_view::tables::{self, Tables};

/// Red's Wizard with Fire Magic at Advanced, Air Magic at Basic and Sorcery at Advanced, 10 spell
/// points, the book of Summon Boat, Fly, Dimension Door, Magic Arrow, Lightning Bolt, Bless and
/// Haste; Red's Knight without a book beside it; Blue's in sight.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 5, map_primary = [1, 1, 1, 1], spells = [0, 6, 8, 15, 17, 41, 53], map_secondary = [[14, 2], [15, 1], [25, 2]] },
    { at = [12, 10], class = 0 },
    { at = [14, 12], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let files: Vec<_> = ["base", "ab", "sod"]
            .iter()
            .map(|id| {
                let text = std::fs::read_to_string(dir.join(format!("{id}.toml"))).unwrap();
                tables::parse(&text).unwrap()
            })
            .collect();
        tables::load(&files, "sod").unwrap()
    })
}

/// An invented pack: the spells' names and descriptions by mastery, the book's words, the hero
/// screen's families.
fn catalogue() -> Catalogue {
    let mut families = String::new();
    for (family, count) in [
        ("hero", 160),
        ("hero-class", 18),
        ("hero-specialty", 160),
        ("secondary-skill", 28),
        ("skill-level", 3),
        ("primary-skill", 4),
        ("artifact", 145),
        ("spell", 70),
    ] {
        let mut entries = String::new();
        for n in 0..count {
            let comma = if n == 0 { "" } else { ", " };
            write!(entries, r#"{comma}"{n}": "{family} {n}""#).unwrap();
        }
        write!(families, r#""{family}": {{ {entries} }}, "#).unwrap();
    }
    let mut texts = String::new();
    for n in 0..70 {
        for mastery in ["none", "basic", "advanced", "expert"] {
            let comma = if texts.is_empty() { "" } else { ", " };
            write!(texts, r#"{comma}"{n}_{mastery}": "{mastery} {n}\n\nmore""#).unwrap();
        }
    }
    let json = format!(
        r#"{{ {families} "spell-text": {{ {texts} }},
        "book": {{ "place": "{{{{spell}}}}", "place-unskilled": "{{{{spell}}}}", "points": "SP",
                   "level": {{ "1": "L1", "2": "L2", "3": "L3", "4": "L4", "5": "L5" }},
                   "mastery": {{ "basic": "B", "advanced": "A", "expert": "E" }},
                   "hint": {{ "fire": "Fire!" }},
                   "help": {{ "fire": "About fire", "close": "About the close" }},
                   "refused": "costs {{{{cost}}}}, has {{{{mana}}}}",
                   "damage": "\nDoes {{{{damage}}}}." }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

/// The engine's game on the writer's `MAP`, Red's view and the manifest.
fn game() -> (GameState, GameObservation, GameManifest) {
    game_of(MAP)
}

/// [`game`] on the map of the situation `text`.
fn game_of(text: &str) -> (GameState, GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = h3_map_view::situation::Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    let view = observe(&state, rules, Viewer::Player(PlayerId::new(0)));
    (state, view, manifest(rules, identity))
}

/// The hero standing at `(x, y)`.
fn at(view: &GameObservation, x: u16, y: u16) -> u16 {
    view.adventure
        .heroes
        .iter()
        .find(|h| (h.pos.x, h.pos.y) == (x, y))
        .unwrap()
        .id
}

/// The engine's book of Red's `hero` on the wire.
fn wire(state: &GameState, hero: u16) -> Vec<BookSpell> {
    state
        .book_spells(rules(), PlayerId::new(0), HeroId::new(hero))
        .unwrap()
        .iter()
        .map(book_spell)
        .collect()
}

/// The caster's book facts.
fn caster() -> (Facts, GameObservation, GameManifest) {
    let (state, view, manifest) = game();
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let hero = at(&view, 10, 10);
    let facts = book::facts(&sources, &view, hero, &wire(&state, hero), &layout().book).unwrap();
    (facts, view, manifest)
}

fn font() -> Font {
    Font {
        height: 16,
        y_offset: 0,
        glyphs: vec![
            Glyph {
                left: 0,
                width: 8,
                right: 0,
                pixels: Vec::new(),
            };
            256
        ],
    }
}

/// `told` laid out with its picture's DEF, if it has one.
fn laid(told: &Told, style: Style) -> MessageBox {
    let font = font();
    let picture = told.picture.map(|(_, subtype)| message::Picture {
        def: "spells.def".to_owned(),
        frame: u32::try_from(subtype).unwrap(),
        size: [78, 65],
        caption: String::new(),
    });
    message::told(
        &layout().message,
        (&font, &font),
        &told.text,
        style,
        picture.as_slice(),
        (0, Bugs::Fixed),
    )
}

/// The screen point of place `k`'s icon (the book at (90, 2), its places as the layout's).
fn place(k: i32) -> [i32; 2] {
    let (page, k) = (k / 6, k % 6);
    [90 + 156 + 216 * page + 86 * (k % 2), 2 + 121 + 96 * (k / 2)]
}

const COMBAT: [i32; 2] = [90 + 237, 2 + 427];
const FIRE: [i32; 2] = [90 + 564, 2 + 226];
const CLOSE: [i32; 2] = [90 + 495, 2 + 428];

/// Every spell a hero can hold (a map file's bits, the original's numbers 0 to 69, through the
/// import) is named, told and pictured by the original's number, which is its handle no longer from
/// Titan's Lightning Bolt (57, SoD's pack's) on (E24 M6 T9, design-m6 §6.59: `game-scholar` told
/// Blind as Forgetfulness).
#[test]
fn a_spell_is_named_and_pictured_by_the_original_s_number() {
    let all: Vec<u32> = (0..70).collect();
    let own = "spells = [0, 6, 8, 15, 17, 41, 53]";
    assert!(MAP.contains(own));
    let (state, view, manifest) = game_of(&MAP.replace(own, &format!("spells = {all:?}")));
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let hero = at(&view, 10, 10);
    let facts = book::facts(&sources, &view, hero, &wire(&state, hero), &layout().book).unwrap();
    // The book's memory knows the hero by its number, its type, as the battle's book does: one
    // memory for both (0x684B40).
    let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
    assert_eq!(facts.hero.id, info.hero_type);
    let mut numbers: Vec<u32> = facts.hero.spells.iter().map(|s| s.original).collect();
    numbers.sort_unstable();
    assert_eq!(numbers, all);
    let key = |key: &str| rules().core().spell_by_key(key).unwrap().raw();
    for (key, handle, number) in [
        (key("base:frenzy"), 56, 56),
        (key("base:counterstrike"), 57, 58),
        (key("base:blind"), 61, 62),
        (key("sod:titans_lightning_bolt"), 80, 57),
    ] {
        assert_eq!(key, handle);
        let shown = facts.hero.spells.iter().find(|s| s.handle == key).unwrap();
        assert_eq!(shown.original, number);
        assert_eq!(shown.name, format!("spell {number}"));
        assert_eq!(
            shown
                .description
                .split('\n')
                .next()
                .unwrap()
                .split(' ')
                .nth(1),
            Some(&*number.to_string())
        );
    }
}

#[test]
fn the_facts_are_the_engine_s_book_as_the_layout_orders_its_schools() {
    let (facts, view, manifest) = caster();
    let hero = &facts.hero;
    // The school masteries the hero's magic skills (air Basic, fire Advanced), the points 10.
    assert_eq!((hero.schools, hero.mana), ([1, 2, 0, 0], 10));
    let spells: Vec<(u16, Kind, u8)> = hero
        .spells
        .iter()
        .map(|s| (s.handle, s.kind, s.mastery))
        .collect();
    assert_eq!(
        spells,
        [
            (0, Kind::Adventure, 0),
            (6, Kind::Adventure, 1),
            (8, Kind::Adventure, 1),
            (15, Kind::Combat, 2),
            (17, Kind::Combat, 1),
            (41, Kind::Combat, 0),
            (53, Kind::Combat, 1),
        ]
    );
    let arrow = &hero.spells[3];
    assert_eq!(
        (arrow.original, arrow.name.as_str(), arrow.schools),
        (15, "spell 15", 0xF)
    );
    assert_eq!(arrow.description, "advanced 15\n\nmore");
    // The damage spells' damage, the engine's.
    assert_eq!(facts.damage.keys().copied().collect::<Vec<_>>(), [15, 17]);
    // A spell the rules do not know and a creature's ability are left out; a hero without
    // details (Blue's) or not in the view has none.
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let core = rules().core();
    let ability = (0..core.spells().len())
        .find(|&s| core.spells()[s].category == SpellCategory::Ability)
        .unwrap();
    let strange = [999, u16::try_from(ability).unwrap()].map(|spell| BookSpell {
        spell,
        mastery: 0,
        cost: 1,
        damage: None,
    });
    let caster = at(&view, 10, 10);
    let none = book::facts(&sources, &view, caster, &strange, &layout().book).unwrap();
    assert!(none.hero.spells.is_empty());
    let blue = at(&view, 14, 12);
    for hero in [blue, 999] {
        assert_eq!(
            book::facts(&sources, &view, hero, &strange, &layout().book),
            None
        );
    }
    // A school the layout does not name counts for none.
    let mut odd = layout().book;
    odd.schools[0] = "wind".into();
    let facts = book::facts(&sources, &view, caster, &strange, &odd).unwrap();
    assert_eq!(facts.hero.schools, [0, 2, 0, 0]);
}

#[test]
fn the_keys_are_the_original_s_scan_codes() {
    use h3_ui::book::Key;
    for (scan, key) in [
        (ESCAPE, Key::Close),
        (RETURN, Key::Close),
        (0x1E, Key::Adventure),
        (0x2E, Key::Combat),
        (0x4B, Key::Previous),
        (0x4D, Key::Next),
        (0x48, Key::TabUp),
        (0x50, Key::TabDown),
    ] {
        assert_eq!(book::key_of(scan), Some(key));
        // Back from the table's command (E24 M6 T5c2): the close's first, Escape.
        let back = if scan == RETURN { ESCAPE } else { scan };
        assert_eq!(book::scan_of(key), back);
    }
    assert_eq!(book::key_of(0x26), None);
}

#[test]
fn the_cast_button_s_book_casts_refuses_describes_and_holds_its_help() {
    let (facts, _, _) = caster();
    let texts = catalogue();
    let layout = layout();
    let mut memory = Memory::new(Bugs::Original);
    let mut book = Book::open(
        &mut memory,
        facts.clone(),
        (&layout.book, &texts),
        (Opener::Cast, 0),
    );
    assert_eq!((book.open.book.kind, book.status()), (Kind::Adventure, ""));
    assert_eq!(book.boxes(), [[90, 2, 620, 595]]);
    assert!(book.over().is_none());
    // The adventure page: Summon Boat, Fly, Dimension Door. Summon Boat paid: cast.
    let mut cast = book.clone();
    assert!(cast.moved(&mut memory, &texts, place(1)));
    assert_eq!(cast.status(), "basic 6 (L5)");
    assert_eq!(
        cast.press(&mut memory, &texts, (place(0), false)),
        Answer::Cast(0)
    );
    // Dimension Door above the 10 points: GENRLTXT 207's box.
    let Answer::Open(told, Style::Ok) = book.press(&mut memory, &texts, (place(2), false)) else {
        panic!("no refusal");
    };
    assert_eq!(
        (told.text.as_str(), told.picture),
        ("costs 20, has 10", None)
    );
    // Nothing at nothing; the close closes.
    assert_eq!(
        book.press(&mut memory, &texts, ([20, 300], false)),
        Answer::Nothing
    );
    assert_eq!(
        book.clone().press(&mut memory, &texts, (CLOSE, false)),
        Answer::Closed
    );
    // The combat bookmark: a combat spell's whole text with its picture, the damage after it.
    assert_eq!(
        book.press(&mut memory, &texts, (COMBAT, false)),
        Answer::Changed
    );
    let Answer::Open(told, Style::Ok) = book.press(&mut memory, &texts, (place(1), false)) else {
        panic!("no text");
    };
    let damage = facts.damage[&15];
    assert_eq!(told.text, format!("advanced 15\n\nmore\nDoes {damage}."));
    assert_eq!(told.picture, Some((9, 15)));
    // Its box over the book takes the inputs: the mouse over its button, its OK by Enter.
    assert_eq!(
        book.give(Some(laid(&told, Style::Ok)), Style::Ok),
        Answer::Changed
    );
    let Some(Over::Told(open)) = book.over() else {
        panic!("no box");
    };
    let ok = {
        let m = &open.message;
        let [px, py] = m.dialog.place;
        let ([x, y], [w, h]) = m.dialog.item(message::OK).and_then(Item::area).unwrap();
        [px + x + w / 2, py + y + h / 2]
    };
    assert_eq!(book.boxes().len(), 2);
    assert!(book.draws("PLAYERS.PAL").len() > book.open.dialog_draws(&layout.book, "P", 0).len());
    assert!(!book.moved(&mut memory, &texts, [20, 300]));
    assert_eq!(book.press(&mut memory, &texts, (ok, true)), Answer::Nothing);
    assert_eq!(book.key(&mut memory, &texts, (0x1E, "a")), Answer::Nothing);
    assert_eq!(
        book.key(&mut memory, &texts, (RETURN, "r")),
        Answer::Changed
    );
    assert_eq!(book.key_up("r"), Answer::Changed);
    assert!(book.over().is_none());
    // E24 L12 (`choice_frame_popup` 0x4F0B20): the right button on the box's picture holds what it
    // is over the box, the mouse hidden, until its release.
    book.press(&mut memory, &texts, (place(1), false));
    let shown = laid(&told, Style::Ok);
    book.give(Some(shown.clone()), Style::Ok);
    let [left, top, ..] = shown.frames().next().unwrap().1;
    let Answer::Open(what, Style::Popup) = book.press(&mut memory, &texts, ([left, top], true))
    else {
        panic!("no picture's text");
    };
    let named = h3_map_view::popup::pictures::told(&texts, 9, 15).unwrap();
    assert_eq!(what, Told::plain(named.text));
    assert!(!book.over().unwrap().holds());
    assert_eq!(
        book.give(Some(laid(&what, Style::Popup)), Style::Popup),
        Answer::Changed
    );
    assert!(book.over().unwrap().holds());
    assert_eq!(book.boxes().len(), 3);
    assert_eq!(book.right_release(), Answer::Changed);
    assert_eq!(book.boxes().len(), 2);
    book.key(&mut memory, &texts, (RETURN, "r"));
    book.key_up("r");
    assert!(book.over().is_none());
    // Its OK held by the left button and the right one released: clicked (§6.63).
    book.give(Some(laid(&told, Style::Ok)), Style::Ok);
    assert_eq!(book.right_release(), Answer::Nothing);
    book.press(&mut memory, &texts, (ok, false));
    assert_eq!(book.right_release(), Answer::Changed);
    assert!(book.over().is_none());
    // Again: Escape leaves an OK box; its OK clicked.
    book.give(Some(laid(&told, Style::Ok)), Style::Ok);
    assert_eq!(
        book.key(&mut memory, &texts, (ESCAPE, "e")),
        Answer::Nothing
    );
    assert_eq!(
        book.press(&mut memory, &texts, (ok, false)),
        Answer::Changed
    );
    assert_eq!(book.release(), Answer::Changed);
    assert!(book.over().is_none());
    assert_eq!(book.release(), Answer::Nothing);
    assert_eq!(book.key_up("r"), Answer::Nothing);
    // The right button: a place's text and picture held, an item's help, nothing elsewhere.
    let Answer::Open(held, Style::Popup) = book.press(&mut memory, &texts, (place(0), true)) else {
        panic!("no held box");
    };
    assert_eq!(held.picture, Some((9, 53)));
    assert_eq!(
        book.press(&mut memory, &texts, (FIRE, true)),
        Answer::Open(Told::plain("About fire".into()), Style::Popup)
    );
    assert_eq!(
        book.press(&mut memory, &texts, ([20, 300], true)),
        Answer::Nothing
    );
    assert_eq!(book.give(None, Style::Popup), Answer::Nothing);
    book.give(Some(laid(&held, Style::Popup)), Style::Popup);
    assert!(matches!(book.over(), Some(over @ Over::Held(_)) if over.holds()));
    assert_eq!(
        book.press(&mut memory, &texts, (place(0), true)),
        Answer::Nothing
    );
    assert_eq!(book.boxes().len(), 2);
    assert!(book.draws("PLAYERS.PAL").len() > book.open.dialog_draws(&layout.book, "P", 0).len());
    assert!(!book.moved(&mut memory, &texts, place(1)));
    assert_eq!(
        book.key(&mut memory, &texts, (ESCAPE, "e")),
        Answer::Nothing
    );
    assert_eq!(book.right_release(), Answer::Changed);
    assert_eq!(book.right_release(), Answer::Nothing);
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    for press in [true, false] {
        book.give(Some(laid(&held, Style::Popup)), Style::Popup);
        let ended = if press {
            book.press(&mut memory, &texts, (place(1), false))
        } else {
            book.release()
        };
        assert_eq!(ended, Answer::Changed);
        assert!(book.over().is_none());
    }
    // The book's keys: a turn, nothing, the close; a key it does not know nothing.
    assert_eq!(book.key(&mut memory, &texts, (0x4B, "l")), Answer::Nothing);
    assert_eq!(book.key(&mut memory, &texts, (0x1E, "a")), Answer::Changed);
    assert_eq!(book.key(&mut memory, &texts, (0x26, "x")), Answer::Nothing);
    assert_eq!(book.key(&mut memory, &texts, (ESCAPE, "e")), Answer::Closed);
    // A spell gone from the hero's book shows no box.
    let mut gone = Book::open(
        &mut memory,
        facts,
        (&layout.book, &texts),
        (Opener::Cast, 0),
    );
    gone.press(&mut memory, &texts, (COMBAT, false));
    gone.open.hero.spells.clear();
    assert_eq!(
        gone.press(&mut memory, &texts, (place(1), false)),
        Answer::Nothing
    );
    assert_eq!(
        gone.press(&mut memory, &texts, (place(1), true)),
        Answer::Nothing
    );
}

#[test]
fn the_hero_screen_s_spell_book_opens_the_book_over_it() {
    let (facts, view, manifest) = caster();
    let number = facts.hero.id;
    let texts = catalogue();
    let layout = layout();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let (large, small): (Vec<String>, Vec<String>) = (
        (0..10_000).map(|n| format!("large {n}")).collect(),
        (0..10_000).map(|n| format!("small {n}")).collect(),
    );
    let portraits = Portraits {
        large: &large,
        small: &small,
    };
    let caster = at(&view, 10, 10);
    let screen = hero::of(&sources, &view, caster, (&layout.hero, portraits, false)).unwrap();
    let window = hero::layout(&layout.hero, &screen, (0, true), &texts);
    let stats_memory = stats::Memory::new(Bugs::Original);
    let spell_book = {
        let m = &window;
        let [px, py] = m.dialog.place;
        let id = WORN + u16::try_from(BOOK_AT).unwrap();
        let ([x, y], [w, h]) = m.dialog.item(id).and_then(Item::area).unwrap();
        [px + x + w / 2, py + y + h / 2]
    };
    // Without the spell book's opening (play until T5c2) its press shows nothing.
    let mut plain = hero::Open::new(window.clone(), screen.clone(), stats_memory);
    assert_eq!(
        plain.press(spell_book, (false, false), &texts),
        hero::Answer::Nothing
    );
    let mut open =
        hero::Open::new(window, screen, stats_memory).with_spell_book(Memory::new(Bugs::Original));
    assert_eq!(open.book_memory(), Memory::new(Bugs::Original));
    assert_eq!(
        open.press(spell_book, (false, false), &texts),
        hero::Answer::Open(Opening::Book)
    );
    open.release(&texts);
    // The host lays out no child for it; without facts nothing opens.
    let font = font();
    let question = creature::question(&layout.message, (&font, &font), &texts, (0, Bugs::Fixed));
    let told = |told: &Told, style: Style| Some(laid(told, style));
    let art = h3_map_view::tables::parse(
        &std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
        )
        .unwrap(),
    )
    .unwrap()
    .map
    .unwrap()
    .status;
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| None,
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &art),
        told: &told,
        player: 0,
    };
    assert!(hero::child(&mut open, &kit, &view, Opening::Book).is_none());
    assert_eq!(
        open.open_book(None, (&layout.book, &texts), 0),
        hero::Answer::Nothing
    );
    assert!(open.book().is_none());
    assert_eq!(
        open.open_book(Some(facts), (&layout.book, &texts), 0),
        hero::Answer::Changed
    );
    // A new hero's book: the adventure bookmark; its box after the screen's.
    let shown = open.book().unwrap();
    assert_eq!(
        (shown.open.book.kind, shown.open.opener),
        (Kind::Adventure, Opener::HeroScreen)
    );
    assert_eq!(open.boxes().len(), 2);
    let screen_draws = open
        .window
        .message
        .dialog
        .draws(&open.window.message.shown, "P")
        .len();
    assert!(open.draws("P").len() > screen_draws);
    // The book takes every input: the mouse, a press's box (every press its text), its keys.
    assert!(open.moved(place(1), &texts));
    assert_eq!(open.book().unwrap().status(), "basic 6 (L5)");
    let answer = open.press(place(2), (false, false), &texts);
    let hero::Answer::Open(opening @ Opening::Told(_, Style::Ok)) = answer else {
        panic!("no text: {answer:?}");
    };
    let child = hero::child(&mut open, &kit, &view, opening);
    assert_eq!(open.give(child, &texts), hero::Answer::Changed);
    assert_eq!(open.boxes().len(), 3);
    assert_eq!(open.release(&texts), hero::Answer::Nothing);
    assert_eq!(open.typed('x', &texts), hero::Answer::Nothing);
    assert_eq!(
        open.key(Scan::plain(RETURN), "r", &texts),
        hero::Answer::Changed
    );
    assert_eq!(open.key_up("r", &texts), hero::Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    // The right button's help held until its release; a box not laid out shows nothing.
    let answer = open.press(FIRE, (true, false), &texts);
    let hero::Answer::Open(opening @ Opening::Told(_, Style::Popup)) = answer else {
        panic!("no help: {answer:?}");
    };
    let child = hero::child(&mut open, &kit, &view, opening);
    open.give(child, &texts);
    assert_eq!(open.boxes().len(), 3);
    assert_eq!(open.right_release(&texts), hero::Answer::Changed);
    assert_eq!(open.give(None, &texts), hero::Answer::Nothing);
    // A turn's clip over it (E24 M6 T9): stopped by a key down; with none playing nothing to stop.
    assert!(!open.stop_turn());
    open.book_mut().unwrap().animate(clips());
    open.press(FIRE, (false, false), &texts);
    assert!(open.book().unwrap().turning().is_some());
    assert!(open.stop_turn() && !open.stop_turn());
    open.book_mut().unwrap().animate(Clips::default());
    // The combat bookmark remembered after the close; the screen's again.
    open.press(COMBAT, (false, false), &texts);
    assert_eq!(
        open.key(Scan::plain(ESCAPE), "e", &texts),
        hero::Answer::Changed
    );
    assert!(open.book().is_none());
    let mut kept = open.book_memory();
    let again = h3_ui::book::Book::opened(&mut kept, number, Opener::HeroScreen);
    assert_eq!(again.kind, Kind::Combat);
    // Opened again: the close by its area.
    let (facts, _, _) = self::caster();
    open.open_book(Some(facts), (&layout.book, &texts), 0);
    assert_eq!(open.book().unwrap().open.book.kind, Kind::Combat);
    assert_eq!(open.release(&texts), hero::Answer::Nothing);
    assert_eq!(
        open.press(CLOSE, (false, false), &texts),
        hero::Answer::Changed
    );
    assert!(open.book().is_none());
}

#[test]
fn its_box_s_ok_reports_its_press_sample_the_book_s_own_items_none() {
    // E24 M7 T8b (`h3_ui::press`): the book's own items are no DEF buttons (a place, a bookmark,
    // the close: none); its OK box's OK down its `button.wav`, taken once.
    let (facts, _, _) = caster();
    let texts = catalogue();
    let layout = layout();
    let mut memory = Memory::new(Bugs::Original);
    let mut book = Book::open(
        &mut memory,
        facts,
        (&layout.book, &texts),
        (Opener::Cast, 0),
    );
    book.clone().press(&mut memory, &texts, (CLOSE, false));
    book.press(&mut memory, &texts, (COMBAT, false));
    let Answer::Open(told, Style::Ok) = book.press(&mut memory, &texts, (place(1), false)) else {
        panic!("no text");
    };
    assert!(book.sounds().is_empty());
    book.give(Some(laid(&told, Style::Ok)), Style::Ok);
    let Some(Over::Told(open)) = book.over() else {
        panic!("no box");
    };
    let ok = {
        let m = &open.message;
        let [px, py] = m.dialog.place;
        let ([x, y], [w, h]) = m.dialog.item(message::OK).and_then(Item::area).unwrap();
        [px + x + w / 2, py + y + h / 2]
    };
    book.press(&mut memory, &texts, (ok, false));
    assert_eq!(book.sounds(), [h3_ui::press::SAMPLE]);
    assert!(book.sounds().is_empty());
}

/// The two page turns' clips as `PgTrnLft`'s and `PgTrnRgh`'s headers give them: nine frames of
/// 66.66 ms.
fn clips() -> Clips {
    let clip = Some(Clip {
        frames: 9,
        period: 6666,
    });
    Clips {
        clips: [clip; 2],
        bugs: Bugs::Original,
    }
}

#[test]
fn a_turn_plays_its_clip_over_the_old_page_until_its_end_or_an_input() {
    // E24 M6 T9 (design-m6 §6.58), as recorded: the fire tab's clip on the frozen clock stepped 10
    // ms: the old page alone at 60, the clip's first frame at 70, its fifth at 350, its eighth at
    // 620, the new page at 630.
    let (facts, _, _) = caster();
    let texts = catalogue();
    let layout = layout();
    let mut memory = Memory::new(Bugs::Original);
    let open = |memory: &mut Memory| {
        let facts = facts.clone();
        let mut book = Book::open(memory, facts, (&layout.book, &texts), (Opener::Cast, 0));
        book.animate(clips());
        book
    };
    let mut book = open(&mut memory);
    assert_eq!(book.profile(), Bugs::Original);
    assert!(book.turning().is_none() && !book.tick(0));
    assert_eq!(book.stop(), Answer::Nothing);
    book.moved(&mut memory, &texts, FIRE);
    let (old, hint) = (book.draws("P"), book.status().to_owned());
    let pressed = book.press(&mut memory, &texts, (FIRE, false));
    assert_eq!((pressed, book.turning()), (Answer::Changed, Some(Turn::On)));
    assert!(!book.tick(0));
    let mut frames = Vec::new();
    for now in (10..=630).step_by(10) {
        let came = book.tick(now);
        let picture = book.draws("P").last().and_then(|d| match d {
            Draw::Picture { picture, x, y, .. } if picture.starts_with("PgTrn") => {
                Some((picture.clone(), [*x, *y]))
            }
            _ => None,
        });
        if came {
            frames.push((now, picture));
        } else if now < 70 {
            assert_eq!(book.draws("P"), old, "{now}");
        }
        // The old page's state meanwhile, the mouse over another item nothing.
        if now == 350 {
            assert_eq!(book.showing().book.tab, 15);
            assert_eq!(book.status(), hint);
            assert!(!book.moved(&mut memory, &texts, CLOSE));
            assert_eq!(book.release(), Answer::Nothing);
        }
    }
    let shown: Vec<_> = (0..8)
        .map(|k| {
            (
                70 * (k + 1),
                Some((page_turn::picture(Turn::On, k), [103, 16])),
            )
        })
        .chain([(630, None)])
        .collect();
    assert_eq!(frames, shown);
    assert!(book.turning().is_none() && book.showing().book.tab == 2);
    // A press or a key during a clip stops it and is the clip's: the page it turned to at once.
    book.press(&mut memory, &texts, (COMBAT, false));
    assert_eq!(book.turning(), Some(Turn::Back));
    let pressed = book.press(&mut memory, &texts, (CLOSE, false));
    assert_eq!((pressed, book.turning()), (Answer::Changed, None));
    assert_eq!(book.open.book.kind, Kind::Combat);
    book.key(&mut memory, &texts, (0x1E, "a"));
    assert_eq!(book.turning(), Some(Turn::On));
    assert_eq!(
        book.key(&mut memory, &texts, (ESCAPE, "e")),
        Answer::Changed
    );
    assert_eq!(
        (book.turning(), book.open.book.kind),
        (None, Kind::Adventure)
    );
    // The client's profile keeps each frame on its time however late it is looked at; a clip the
    // host has not turns at once.
    book.animate(Clips {
        clips: [None, clips().clips[1]],
        bugs: Bugs::Fixed,
    });
    book.press(&mut memory, &texts, (COMBAT, false));
    assert_eq!((book.turning(), book.open.book.kind), (None, Kind::Combat));
    book.key(&mut memory, &texts, (0x1E, "a"));
    book.tick(1_000);
    assert!(book.tick(1_350) && book.turning().is_some());
    let fifth = page_turn::picture(Turn::On, 4);
    assert!(book.draws("P").iter().any(|d| matches!(
        d,
        Draw::Picture { picture, .. } if *picture == fifth
    )));
    assert!(book.tick(1_600) && book.turning().is_none());
}
