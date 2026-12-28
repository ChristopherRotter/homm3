//! `h3_map_view::split` (E24 M6 T1b2, `docs/epics/E24-design-m6.md` §6.2): the map's split
//! dialog of two slots of an own hero's army, on a game the engine builds on a writer's map with
//! the repository's packs and the committed asset tables (no original data, an invented pack): what
//! it shows, its refusals, and the engine's command its OK answers.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::Sources;
use h3_map_view::engine;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_map_view::{army, creature, hero, split};
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, ArmyStack, GameCommand, GameManifest, GameObservation, Manage,
    MapIdentity,
};
use h3_render::Bugs;
use h3_ui::edit::{RETURN, Scan};
use h3_ui::message;
use h3_ui::split::{Answer, STATUS, TITLE};
use h3_ui::stats::{Hints, Memory, Modal};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_view::tables::{self, Tables};

/// Red's hero on a grass map, Blue's far off.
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

/// An invented pack: each creature's names by its number (`one 13`, `many 13`) and the dialog's
/// two texts.
fn catalogue() -> Catalogue {
    let mut names = String::new();
    for n in 0..150 {
        let comma = if n == 0 { "" } else { ", " };
        write!(
            names,
            r#"{comma}"{n}_one": "one {n}", "{n}_other": "many {n}""#
        )
        .unwrap();
    }
    let json = format!(
        r#"{{ "creature": {{ {names} }},
        "split": {{ "title": "Split {{{{creature}}}}", "cancel": "Cancel" }} }}"#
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

/// Red's hero's id.
fn hero(view: &GameObservation) -> u16 {
    view.hero_list[0]
}

/// The hero's army set to `stacks` (slot, creature key, count).
fn set_army(view: &mut GameObservation, stacks: &[(u8, &str, u32)]) {
    let id = hero(view);
    let map_hero = view.adventure.heroes.iter_mut().find(|h| h.id == id);
    map_hero.unwrap().own.as_mut().unwrap().army = stacks
        .iter()
        .map(|&(slot, key, count)| ArmyStack {
            slot,
            creature: rules().core().creature_by_key(key).unwrap().raw(),
            count,
        })
        .collect();
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

fn army(command: ArmyCommand) -> Option<GameCommand> {
    Some(GameCommand::Manage {
        manage: Manage::Army { command },
    })
}

#[test]
fn it_shows_the_stack_and_the_slot_it_shares() {
    let (mut view, manifest) = game();
    set_army(
        &mut view,
        &[
            (0, "base:pikeman", 10),
            (2, "base:pikeman", 3),
            (4, "base:archer", 5),
        ],
    );
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let id = hero(&view);
    let s = split::of(&sources, &view, (id, 0, 2).into()).unwrap();
    // The plural for any count, Castle's frame, the hero screen's bounds.
    assert_eq!(s.title, "Split many 0");
    assert_eq!((s.town, s.counts, s.keep), (Some(0), [10, 3], [0, 0]));
    assert_eq!(s.def, tables().creatures["base:pikeman"].def);
    let s = split::of(&sources, &view, (id, 4, 6).into()).unwrap();
    assert_eq!((s.title.as_str(), s.counts), ("Split many 2", [5, 0]));
    // Refused: onto another creature, onto itself, from an empty slot, another's hero.
    for (from, to) in [(0, 4), (0, 0), (1, 3)] {
        assert_eq!(split::of(&sources, &view, (id, from, to).into()), None);
    }
    assert_eq!(split::of(&sources, &view, (id + 100, 0, 1).into()), None);
    // A creature the manifest's keys lack, the tables lack, the rules lack.
    let creature = |view: &mut GameObservation, raw: u16| {
        let map_hero = view.adventure.heroes.iter_mut().find(|h| h.id == id);
        map_hero.unwrap().own.as_mut().unwrap().army[0].creature = raw;
    };
    creature(&mut view, 9999);
    assert_eq!(split::of(&sources, &view, (id, 0, 1).into()), None);
    let mut odd = manifest.clone();
    let pikeman = rules()
        .core()
        .creature_by_key("base:pikeman")
        .unwrap()
        .raw();
    odd.keys.creatures[usize::from(pikeman)] = String::from("none:such");
    let beyond = u16::try_from(odd.keys.creatures.len()).unwrap();
    odd.keys.creatures.push(String::from("base:pikeman"));
    let sources = Sources {
        manifest: &odd,
        ..sources
    };
    creature(&mut view, pikeman);
    assert_eq!(split::of(&sources, &view, (id, 0, 1).into()), None);
    creature(&mut view, beyond);
    assert_eq!(split::of(&sources, &view, (id, 0, 1).into()), None);
}

#[test]
fn the_ok_answers_with_the_engines_command() {
    let (mut view, manifest) = game();
    set_army(
        &mut view,
        &[(0, "base:pikeman", 10), (2, "base:pikeman", 3)],
    );
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    let id = hero(&view);
    let open = |from, to| {
        split::open(
            &sources,
            &view,
            (id, from, to).into(),
            (&layout.split, 0, Bugs::Original),
        )
        .unwrap()
    };
    let mut dialog = open(0, 2);
    assert_eq!(
        dialog.dialog.window.message.shown.texts[&TITLE],
        "Split many 0"
    );
    // The status line over the Cancel, then the OK.
    assert!(dialog.dialog.hover([177 + 246, 20 + 278]));
    assert_eq!(dialog.dialog.window.message.shown.texts[&STATUS], "Cancel");
    let slot = |slot| ArmySlot {
        army: ArmyRef::Hero { hero: id },
        slot,
    };
    // Nothing changes, the source emptied, the target emptied, a split.
    assert_eq!(dialog.command([10, 3]), None);
    assert_eq!(
        dialog.command([0, 13]),
        army(ArmyCommand::Move {
            from: slot(0),
            to: slot(2)
        })
    );
    assert_eq!(
        dialog.command([13, 0]),
        army(ArmyCommand::Move {
            from: slot(2),
            to: slot(0)
        })
    );
    assert_eq!(
        dialog.command([6, 7]),
        army(ArmyCommand::Split {
            from: slot(0),
            to: slot(2),
            count: 7
        })
    );
    // Its OK's click: the counts it leaves.
    let ok = [177 + 52, 20 + 279];
    assert!(dialog.dialog.hover(ok));
    assert_eq!(
        dialog.dialog.window.message.shown.texts[&STATUS],
        "Split many 0"
    );
    assert_eq!(dialog.dialog.press(ok), Answer::Changed);
    assert_eq!(dialog.dialog.release(), Answer::Ok([10, 3]));
    assert!(
        split::open(
            &sources,
            &view,
            (id, 0, 0).into(),
            (&layout.split, 0, Bugs::Original)
        )
        .is_none()
    );
}

#[test]
fn a_button_down_reports_its_press_sample_once() {
    // E24 M7 T8b (`h3_ui::press`): the OK's and the Cancel's press their `button.wav` each, taken
    // once; a press off them (on the bar's edge) none; Enter the OK's.
    let (mut view, manifest) = game();
    set_army(
        &mut view,
        &[(0, "base:pikeman", 10), (2, "base:pikeman", 3)],
    );
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    let id = hero(&view);
    let mut dialog = split::open(
        &sources,
        &view,
        (id, 0, 2).into(),
        (&layout.split, 0, Bugs::Original),
    )
    .unwrap();
    dialog.dialog.press([0, 0]);
    assert!(dialog.dialog.sounds().is_empty());
    dialog.dialog.press([177 + 52, 20 + 279]);
    assert_eq!(dialog.dialog.sounds(), ["button.wav"]);
    dialog.dialog.release();
    dialog.dialog.press([177 + 246, 20 + 278]);
    dialog.dialog.release();
    dialog.dialog.key(Scan::plain(RETURN), "Return");
    assert_eq!(dialog.dialog.sounds(), ["button.wav", "button.wav"]);
    assert!(dialog.dialog.sounds().is_empty());
}

#[test]
fn the_windows_over_a_screen_report_their_buttons_press_samples_a_held_one_none() {
    // E24 M7 T8b (`h3_ui::press`): what shows over the hero screen (and the meeting) and over the
    // army dialog gives its buttons' samples (`Child::sounds`): a box's, the creature dialog's, the
    // split dialog's, each OK pressed once; a held one has no buttons.
    let (mut view, manifest) = game();
    set_army(
        &mut view,
        &[(0, "base:pikeman", 10), (2, "base:pikeman", 3)],
    );
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    let id = hero(&view);
    let split = || {
        split::open(
            &sources,
            &view,
            (id, 0, 2).into(),
            (&layout.split, 0, Bugs::Original),
        )
        .unwrap()
    };
    let ok = [177 + 52, 20 + 279];
    let laid = split().dialog.window.message;
    let boxed = || {
        let mut open = message::Open::new(laid.clone());
        open.press(ok);
        open
    };
    let creature = || {
        let modal = Modal::new(
            laid.clone(),
            Hints::default(),
            &mut Memory::new(Bugs::Fixed),
        );
        let mut open = creature::Open::new(modal, laid.clone(), (id, 0).into());
        open.press(ok);
        open
    };
    let split = || {
        let mut open = split();
        open.dialog.press(ok);
        open
    };
    for (mut child, want) in [
        (hero::Child::Told(boxed()), 1),
        (hero::Child::Held(laid.clone()), 0),
        (hero::Child::Creature(Box::new(creature())), 1),
        (hero::Child::Split(Box::new(split())), 1),
    ] {
        assert_eq!(child.sounds(), vec!["button.wav"; want]);
        assert!(child.sounds().is_empty());
    }
    for (mut child, want) in [
        (army::Child::Creature(creature()), 1),
        (army::Child::Held(creature()), 0),
        (army::Child::Split(split()), 1),
        (army::Child::Notice(boxed()), 1),
    ] {
        assert_eq!(child.sounds(), vec!["button.wav"; want]);
    }
}
