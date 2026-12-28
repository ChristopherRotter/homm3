//! `h3_map_view::hill_fort` (E24 M6 T6e, `docs/epics/E24-design-m6.md` §6.41): a Hill Fort's window
//! of the engine's open decision, on a game the engine builds on a writer's map with the
//! repository's packs and the committed asset tables (no original data, an invented pack): its
//! rows, prices and states, its answers and what shows over it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::Sources;
use h3_map_view::engine;
use h3_map_view::hill_fort::{self, After, Answer, CREATURE_AT, Child, Kit, Open, Opening};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, Decision, GameCommand, GameManifest, GameObservation,
    HillFortAnswer, HillFortRow, HillFortState, HillFortWindow, MapIdentity, ObjectRef, Pos,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::hill_fort::{
    ALL, ALL_KEY, BACKGROUND, COUNTS, CREATURES, FIRST_KEY, GOLD, OK, PORTRAIT, Price, ROWS,
    SECOND, Standing,
};
use h3_ui::message::MessageBox;
use h3_ui::press::SAMPLE;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;
use h3_view::tables::{self, Tables};

/// Red's Ranger on a grass map, Blue's hero far off.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [30, 30], owner = 1, class = 9 }]
view = [0, 0, 0]
"#;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The battle's committed asset tables, Complete's.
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

/// An invented pack: each creature's and hero's names by its number, the classes and the texts.
fn catalogue() -> Catalogue {
    let names = |count: u16, entry: &dyn Fn(u16) -> String| {
        let mut out = String::new();
        for n in 0..count {
            let comma = if n == 0 { "" } else { ", " };
            write!(out, "{comma}{}", entry(n)).unwrap();
        }
        out
    };
    let creatures = names(150, &|n| {
        format!(r#""{n}_one": "one {n}", "{n}_other": "many {n}""#)
    });
    let heroes = names(156, &|n| format!(r#""{n}": "hero {n}""#));
    let classes = names(18, &|n| format!(r#""{n}": "class {n}""#));
    let json = format!(
        r#"{{ "creature": {{ {creatures} }}, "hero": {{ {heroes} }}, "hero-class": {{ {classes} }},
        "object": {{ "35": "The Fort" }},
        "map": {{ "hero": {{ "hint": {{ "portrait": "{{{{hero}}}} the {{{{class}}}}" }} }},
            "hill-fort": {{ "free": "For nothing", "none": "None",
                "told": {{ "none": "one none", "dear": "one dear", "all-none": "all none",
                    "all-dear": "all dear" }},
                "hint": {{ "all": "All of them", "upgrade": "Better {{{{creature}}}}" }} }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// Red's first observation and the game's manifest on [`MAP`].
fn game() -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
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
    (
        observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        manifest(rules, identity),
    )
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

fn creature(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// The large portraits, by hero type.
fn portraits() -> Vec<String> {
    (0..156).map(|n| format!("large{n}.pcx")).collect()
}

const FREE: HillFortState = HillFortState::Affordable {};
const NONE: HillFortState = HillFortState::NoUpgrade {};
const DEAR: HillFortState = HillFortState::TooDear {};

fn amounts(price: &[(u16, u32)]) -> Vec<Amount> {
    price
        .iter()
        .map(|&(resource, amount)| Amount { resource, amount })
        .collect()
}

/// Slot `slot`'s stack of `count` of `key`, its `upgrade` at `price` in `state`.
fn row(
    (slot, key, count): (u8, &str, u32),
    upgrade: Option<&str>,
    price: &[(u16, u32)],
    state: HillFortState,
) -> HillFortRow {
    HillFortRow {
        slot,
        creature: creature(key),
        count,
        upgrade: upgrade.map(creature),
        price: amounts(price),
        state,
    }
}

/// `view` with a Hill Fort open for its first hero with `rows`, the whole at `all`.
fn open_fort(
    view: &mut GameObservation,
    rows: Vec<HillFortRow>,
    (all, all_state): (&[(u16, u32)], HillFortState),
) {
    view.decision = Some(Decision::HillFort {
        fort: HillFortWindow {
            hero: view.hero_list[0],
            object: ObjectRef {
                object_type: 1,
                anchor: Pos {
                    x: 1,
                    y: 1,
                    level: 0,
                },
            },
            rows,
            all: amounts(all),
            all_state,
        },
    });
}

/// Pikemen for nothing, an Angel for 2 000 gold and 2 gems, Archangels without an upgrade in the
/// last slot, Pegasi too dear.
fn mixed(view: &mut GameObservation) {
    let rows = vec![
        row((0, "base:pikeman", 20), Some("base:halberdier"), &[], FREE),
        row(
            (2, "base:angel", 1),
            Some("base:archangel"),
            &[(5, 2), (6, 2000)],
            FREE,
        ),
        row(
            (3, "base:pegasus", 3000),
            Some("base:silver_pegasus"),
            &[(6, 56)],
            DEAR,
        ),
        row((6, "base:archangel", 2), None, &[], NONE),
    ];
    open_fort(view, rows, (&[(5, 2), (6, 2056), (9, 1)], DEAR));
}

/// A font of blank glyphs (the boxes' layout reads widths alone).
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

/// The centre of item `id` of `message` on the screen.
fn centre(message: &MessageBox, id: u16) -> [i32; 2] {
    let [px, py] = message.dialog.place;
    let ([x, y], [w, h]) = message.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

/// The window's item `id`'s centre.
fn at(open: &Open, id: u16) -> [i32; 2] {
    centre(&open.dialog.window, id)
}

fn click(open: &mut Open, point: [i32; 2]) -> Answer {
    open.moved(point);
    assert_eq!(open.press(point), Answer::Changed);
    open.release()
}

fn answered(answer: HillFortAnswer) -> Answer {
    Answer::Command(GameCommand::Answer {
        answer: WireAnswer::HillFort { answer },
    })
}

#[test]
fn it_shows_the_engine_s_rows() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let portraits = portraits();
    assert!(hill_fort::window(&view).is_none());
    assert!(hill_fort::of(&sources, &view, &portraits).is_none());
    mixed(&mut view);
    let (fort, texts) = hill_fort::of(&sources, &view, &portraits).unwrap();
    let hero = view.heroes[0].hero_type;
    assert_eq!(fort.portrait, format!("large{hero}.pcx"));
    let slots: Vec<bool> = fort.rows.iter().map(Option::is_some).collect();
    assert_eq!(slots, [true, false, true, true, false, false, true]);
    let row = |slot: usize| fort.rows[slot].clone().unwrap();
    assert_eq!(
        (row(0).price, row(0).standing),
        (Price::Free, Standing::Affordable)
    );
    let angel = Price::Costs {
        gold: 2000,
        second: Some((5, 2)),
    };
    assert_eq!((row(2).creature, row(2).price), (12, angel));
    assert_eq!(
        (row(2).plural.as_str(), row(2).upgrade.as_str()),
        ("many 12", "Better many 12")
    );
    let pegasi = Price::Costs {
        gold: 56,
        second: None,
    };
    assert_eq!((row(3).price, row(3).standing), (pegasi, Standing::TooDear));
    assert_eq!(
        (row(6).price, row(6).standing),
        (Price::None, Standing::NoUpgrade)
    );
    // A resource past the seven is none the window shows.
    assert_eq!(
        (fort.sum, fort.standing),
        ([0, 0, 0, 0, 0, 2, 2056], Standing::TooDear)
    );
    assert_eq!(texts.title, "The Fort");
    assert_eq!(texts.hero, format!("hero {hero} the class 2"));
    assert_eq!(
        (texts.free.as_str(), texts.none.as_str()),
        ("For nothing", "None")
    );
    assert_eq!(texts.row_told, ["one none", "one dear"]);
    assert_eq!(texts.all_told, ["all none", "all dear"]);
    assert_eq!(texts.all, "All of them");
}

#[test]
fn a_fact_the_tables_or_rules_lack_lays_out_nothing() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let portraits = portraits();
    mixed(&mut view);
    let none = |sources: &Sources<'_>, view: &GameObservation, portraits: &[String]| {
        hill_fort::of(sources, view, portraits).is_none()
    };
    assert!(!none(&sources, &view, &portraits));
    // No portrait of the hero's type, a creature the manifest or the tables lack, a slot past the
    // seven, a hero type the rules lack, a hero the view does not give.
    assert!(none(&sources, &view, &[]));
    let with = |change: &dyn Fn(&mut GameObservation, &mut GameManifest)| {
        let (mut view, mut manifest) = (view.clone(), manifest.clone());
        change(&mut view, &mut manifest);
        let sources = Sources {
            manifest: &manifest,
            ..sources
        };
        let mut portraits = portraits.clone();
        portraits.resize(1000, String::from("more.pcx"));
        none(&sources, &view, &portraits)
    };
    let fort = |view: &mut GameObservation, change: &dyn Fn(&mut HillFortWindow)| {
        if let Some(Decision::HillFort { fort }) = &mut view.decision {
            change(fort);
        }
    };
    assert!(!with(&|_, _| {}));
    assert!(with(&|v, _| fort(v, &|f| f.rows[0].creature = 9999)));
    assert!(with(&|_, m| {
        m.keys.creatures[usize::from(creature("base:pikeman"))] = "none:such".into();
    }));
    assert!(with(&|v, _| fort(v, &|f| f.rows[0].slot = 7)));
    assert!(with(&|v, _| v.heroes[0].hero_type = 999));
    assert!(with(&|v, _| fort(v, &|f| f.hero = 9999)));
}

#[test]
fn its_answers_are_the_engine_s_and_the_view_after_them_shows_or_closes_it() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (layout, portraits) = (layout(), portraits());
    let facts = (&sources, &portraits[..]);
    let laid = |view: &GameObservation| {
        let look = (&layout.hill_fort, 0);
        let profile = (None, Bugs::Original);
        hill_fort::open(facts, view, look, profile, Memory::new(Bugs::Original))
    };
    assert!(laid(&view).is_none());
    mixed(&mut view);
    let mut open = laid(&view).unwrap();
    let upgrade = |slot: u8| answered(HillFortAnswer::Upgrade { slot });
    let button = at(&open, ROWS + 2);
    assert_eq!(click(&mut open, button), upgrade(2));
    assert_eq!(open.sounds(), [SAMPLE]);
    assert_eq!(open.status(), "Better many 12");
    // The view after it: the Archangel, its amount of gems left, the whole affordable now.
    let left = vec![
        row((0, "base:pikeman", 20), Some("base:halberdier"), &[], FREE),
        row((2, "base:archangel", 1), None, &[], NONE),
    ];
    open_fort(&mut view, left, (&[], FREE));
    assert_eq!(open.after(facts, &view), After::Shown);
    let text = |open: &Open, id: u16| open.dialog.window.shown.texts[&id].clone();
    assert_eq!(
        (text(&open, GOLD + 2), text(&open, SECOND + 2)),
        ("None".into(), "2".into())
    );
    // The line kept while the mouse stays on the button.
    assert_eq!(open.status(), "Better many 12");
    // By the keys: the first slot's, All's, OK's.
    for (code, wanted) in [
        (FIRST_KEY, upgrade(0)),
        (ALL_KEY, answered(HillFortAnswer::All {})),
        (ESCAPE, answered(HillFortAnswer::Leave {})),
        (RETURN, answered(HillFortAnswer::Leave {})),
    ] {
        assert_eq!(open.key(Scan::plain(code), "k"), Answer::Changed);
        assert_eq!(open.key_up("k"), wanted);
    }
    // A view whose rows do not lay out leaves the window as it was.
    let mut odd = view.clone();
    if let Some(Decision::HillFort { fort }) = &mut odd.decision {
        fort.rows[0].creature = 9999;
    }
    let before = open.dialog.clone();
    assert_eq!(open.after(facts, &odd), After::Shown);
    assert_eq!(open.dialog, before);
    view.decision = None;
    assert_eq!(open.after(facts, &view), After::Closed);
}

#[test]
fn the_original_s_three_oddities_go_in_the_fixed_profile() {
    let (view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (layout, portraits) = (layout(), portraits());
    let facts = (&sources, &portraits[..]);
    for (bugs, colours, told, left) in [
        (Bugs::Original, None, false, "2"),
        (Bugs::Fixed, Some(4), true, ""),
    ] {
        let mut view = view.clone();
        mixed(&mut view);
        let look = (&layout.hill_fort, 4);
        let kept = (Some(ALL), bugs);
        let mut open = hill_fort::open(facts, &view, look, kept, Memory::new(bugs)).unwrap();
        // The background in the viewing player's colours or its own (MCL-Q231).
        let shown = &open.dialog.window.shown;
        assert_eq!(shown.players.get(&BACKGROUND).copied(), colours);
        // The item the last window left entered: its text at the first move or not (MCL-Q230).
        let all = at(&open, ALL);
        assert_eq!(open.moved(all), told);
        assert_eq!(open.status(), if told { "All of them" } else { "" });
        // The Angel upgraded: its second price's amount with its picture or left (MCL-Q229).
        let rows = vec![row((2, "base:archangel", 1), None, &[], NONE)];
        open_fort(&mut view, rows, (&[], NONE));
        assert_eq!(open.after(facts, &view), After::Shown);
        assert_eq!(open.dialog.window.shown.texts[&(SECOND + 2)], left);
    }
}

#[test]
fn its_windows_take_every_input_until_they_close() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (layout, portraits) = (layout(), portraits());
    mixed(&mut view);
    let mut open = hill_fort::open(
        (&sources, &portraits),
        &view,
        (&layout.hill_fort, 0),
        (None, Bugs::Original),
        Memory::new(Bugs::Original),
    )
    .unwrap();
    let font = font();
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        message: &layout.message,
        fonts: (&font, &font),
        player: 0,
    };
    assert_eq!(open.boxes(), [[74, 126, 652, 348]]);
    let alone = open.draws("player.pal").len();
    let (hero, angel) = (at(&open, PORTRAIT), at(&open, CREATURES + 2));
    // A move onto an item tells its text, a second one there nothing.
    assert!(open.moved(angel) && !open.moved(angel));
    // Nothing held: a release and a key without a window do nothing.
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0), "k"), Answer::Nothing);
    // A refusal's box and the hero's: OK by the mouse, Enter or Escape.
    let told = click_told(&mut open, ROWS + 6);
    assert_eq!(told, Opening::Told("one none".into()));
    let child = hill_fort::child(&mut open, &kit, &told);
    assert_eq!(open.give(child), Answer::Changed);
    assert!(matches!(open.child(), Some(Child::Box(_))));
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("player.pal").len() > alone);
    assert_eq!(open.status(), "Better many 13");
    let ok = centre(open.child().unwrap().message(), OK);
    assert!(!open.child().unwrap().held());
    assert!(!open.moved([0, 0]));
    assert_eq!(open.press([0, 0]), Answer::Nothing);
    assert_eq!(open.right_press(hero), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(ALL_KEY), "A"), Answer::Nothing);
    assert_eq!(open.press(ok), Answer::Changed);
    assert!(open.moved([0, 0]) && open.moved(ok));
    open.sounds();
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Closed with the mouse over the window: the item there tells its text.
    assert_eq!(open.status(), "");
    assert_eq!(
        open.press(hero),
        Answer::Open(Opening::Told(hero_text(&view)))
    );
    let child = hill_fort::child(&mut open, &kit, &Opening::Told(hero_text(&view)));
    open.give(child);
    // The OK the left button holds clicks at the right one's release too (§6.63).
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    open.sounds();
    let child = hill_fort::child(&mut open, &kit, &Opening::Told(hero_text(&view)));
    open.give(child);
    // Its OK has the one hotkey, Enter.
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.sounds(), [SAMPLE]);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    // The hero's popup held by the right button: no key's, no move's; its end the right release, or
    // a left press or release, the click dropped (`popup_run_held` 0x602A40; E24 M6 T8).
    let popup = Opening::Popup(hero_text(&view));
    assert_eq!(open.right_press(hero), Answer::Open(popup.clone()));
    let child = hill_fort::child(&mut open, &kit, &popup);
    open.give(child);
    assert!(open.child().unwrap().held() && !open.moved([0, 0]));
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    assert!(open.sounds().is_empty());
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    for down in [true, false] {
        let child = hill_fort::child(&mut open, &kit, &popup);
        open.give(child);
        let ended = if down {
            open.press(hero)
        } else {
            open.release()
        };
        assert_eq!(ended, Answer::Changed);
        assert!(open.child().is_none() && open.sounds().is_empty());
        assert_eq!(open.release(), Answer::Nothing);
    }
    // A button's key let go under it: no click, and the next key is taken as before (CLT-Q39 (b)).
    assert_eq!(open.key(Scan::plain(ALL_KEY), "A"), Answer::Changed);
    let child = hill_fort::child(&mut open, &kit, &popup);
    open.give(child);
    assert_eq!(open.key_up("A"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.key_up("A"), Answer::Nothing);
    open.sounds();
    // A creature's dialog: held by the right button, modal by the left one, centred.
    let held = Opening::Creature {
        slot: 2,
        held: true,
    };
    let count = at(&open, COUNTS + 2);
    assert_eq!(
        open.right_press([count[0], 273]),
        Answer::Open(held.clone())
    );
    let child = hill_fort::child(&mut open, &kit, &held);
    open.give(child);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    let [x, y] = CREATURE_AT;
    assert_eq!(open.boxes()[1], [x, y, 298, 311]);
    assert_eq!(open.status(), "");
    assert_eq!(open.right_release(), Answer::Changed);
    let modal = Opening::Creature {
        slot: 2,
        held: false,
    };
    assert_eq!(open.press(angel), Answer::Open(modal.clone()));
    let child = hill_fort::child(&mut open, &kit, &modal);
    open.give(child);
    let ok = centre(open.child_mut().unwrap().message(), OK);
    // Its status line is its own (its OK's hint: the invented pack has no text of the key); a
    // second move there changes nothing.
    assert!(open.moved(ok) && !open.moved(ok));
    assert_eq!(open.status(), "stats.hint.ok");
    assert_eq!(open.press([0, 0]), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(FIRST_KEY), "1"), Answer::Nothing);
    // A right press on its attack holds the description over both until the right button's release
    // or a left press, which is taken (E24 M6 T9, `creature_dialog_proc` 0x5F4850).
    let attack = [x + 160, y + 50];
    assert_eq!(open.right_press([0, 0]), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    let alone = open.draws("player.pal").len();
    for ended in [Open::right_release, |open: &mut Open| open.press([0, 0])] {
        let Answer::Described(text, None) = open.right_press(attack) else {
            panic!("no description");
        };
        let style = h3_ui::message::Style::Popup;
        let popup = h3_ui::message::layout(
            kit.message,
            kit.fonts,
            &text,
            style,
            None,
            (kit.player, Bugs::Fixed),
        );
        assert_eq!(open.describe(popup), Answer::Changed);
        assert_eq!(open.boxes().len(), 3);
        assert!(open.draws("player.pal").len() > alone);
        assert_eq!(open.right_press(attack), Answer::Nothing);
        assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
        assert_eq!(ended(&mut open), Answer::Changed);
        assert_eq!(open.boxes().len(), 2);
    }
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.sounds(), [SAMPLE]);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    let child = hill_fort::child(&mut open, &kit, &modal);
    open.give(child);
    // Closed by its key with the mouse left over another item: the line as before it, until the
    // mouse moves there (recorded: `creature-enter`).
    let line = open.dialog.status().to_owned();
    open.moved(hero);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(open.status(), line);
    assert!(open.moved(hero));
    assert_ne!(open.status(), line);
    // A description given with no creature's dialog: nothing shows.
    let popup = hill_fort::child(&mut open, &kit, &popup).unwrap();
    open.describe(popup.message().clone());
    assert_eq!(open.boxes().len(), 1);
    // An empty slot's or an unknown creature's dialog does not lay out.
    let empty = Opening::Creature {
        slot: 1,
        held: true,
    };
    assert!(hill_fort::child(&mut open, &kit, &empty).is_none());
    let mut odd = manifest.clone();
    odd.keys.creatures[usize::from(creature("base:angel"))] = "none:such".into();
    let lacking = Sources {
        manifest: &odd,
        ..sources
    };
    let lacks = Kit {
        sources: &lacking,
        ..kit
    };
    assert!(hill_fort::child(&mut open, &lacks, &modal).is_none());
    assert_eq!(open.give(None), Answer::Changed);
    let button = at(&open, ALL);
    assert_eq!(
        click(&mut open, button),
        Answer::Open(Opening::Told("all dear".into()))
    );
}

/// Item `id`'s click's opening.
fn click_told(open: &mut Open, id: u16) -> Opening {
    let point = at(open, id);
    match click(open, point) {
        Answer::Open(opening) => opening,
        other => panic!("no box: {other:?}"),
    }
}

/// The hero's text by the invented pack.
fn hero_text(view: &GameObservation) -> String {
    format!("hero {} the class 2", view.heroes[0].hero_type)
}
