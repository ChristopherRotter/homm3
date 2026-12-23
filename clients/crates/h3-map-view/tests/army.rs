//! `h3_map_view::army` (E24 M6 T1c1, `docs/epics/E24-design-m6.md` §6.3): what the map's army
//! dialog shows of the engine's `Decision::ArmyDialog`, on a game the engine builds on a writer's
//! map with the repository's packs and the committed asset tables (no original data, an invented
//! pack): the two armies by slot, the title by the decision's mine, the hero's owner and portrait,
//! and its refusals.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::army::{self, Answer, Child, Kit, Opening, Stack, TITLE};
use h3_map_view::creature::{self, At, Sources, Whose};
use h3_map_view::engine;
use h3_map_view::garrison::Bar;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_map_view::split::{self, Shared};
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, ArmyStack, Decision, GameCommand, GameManifest,
    GameObservation, HeroLook, Manage, MapIdentity, ObjectRef, OwnLook, Pos,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::{self, Memory};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;
use h3_view::tables::{self, Tables};

/// Red's hero on a grass map, Blue's far off.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2, map_army = [[0, 12], [2, 1]] }, { at = [30, 30], owner = 1, class = 9 }]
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

/// An invented pack: each creature's names by its number and the dialog's titles.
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
        "map": {{ "army": {{ "title": {{ "guards": "guards", "room": "room {{{{creature}}}}",
                                       "garrison": "garrison" }} }},
                  "garrison": {{ "count": "{{{{count}}}}" }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

fn game() -> (GameObservation, GameManifest) {
    game_on(MAP, &[])
}

/// The game of situation `text` with `templates`, Red's view and the manifest.
fn game_on(text: &str, templates: &[ObjectTemplate]) -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), templates)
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

fn creature(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// The army dialog of Red's hero with `group`, a mine's when `mine`.
fn decide(view: &mut GameObservation, group: &[(u8, &str, u32)], mine: bool) {
    let hero = view.hero_list[0];
    let group = group
        .iter()
        .map(|&(slot, key, count)| ArmyStack {
            slot,
            creature: creature(key),
            count,
        })
        .collect();
    let mine = mine.then_some(ObjectRef {
        object_type: 53,
        anchor: Pos {
            x: 6,
            y: 4,
            level: 0,
        },
    });
    view.decision = Some(Decision::ArmyDialog { hero, group, mine });
}

fn portraits() -> Vec<String> {
    (0..200).map(|n| format!("portrait {n}")).collect()
}

#[test]
fn it_shows_the_group_above_and_the_hero_s_army_below() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    decide(
        &mut view,
        &[(1, "base:unicorn", 6), (3, "base:dwarf", 1)],
        false,
    );
    let shown = army::of(&sources, &view, &portraits()).unwrap();
    assert_eq!(shown.title, "room many 24");
    assert_eq!(shown.owner, 0);
    let hero_type = view
        .heroes
        .iter()
        .find(|h| h.id == view.hero_list[0])
        .unwrap()
        .hero_type;
    assert_eq!(shown.portrait, format!("portrait {hero_type}"));
    // Its own portrait as the view's looks give it (E24 M6 T3a, MCL-Q61): the map's, not its
    // type's.
    let mut looked = view.clone();
    looked.hero_looks.heroes.push(OwnLook {
        hero: view.hero_list[0],
        look: HeroLook {
            name: None,
            portrait: Some(150),
        },
    });
    let own = army::of(&sources, &looked, &portraits()).unwrap();
    assert_eq!(own.portrait, "portrait 150");
    let stack = |creature: u16, count: u32| {
        Some(Stack {
            creature,
            count,
            singular: format!("one {creature}"),
            plural: format!("many {creature}"),
        })
    };
    assert_eq!(
        shown.upper,
        vec![None, stack(24, 6), None, stack(16, 1), None, None, None]
    );
    assert_eq!(shown.lower[..2], [stack(0, 12), stack(2, 1)]);
    assert!(shown.lower[2..].iter().all(Option::is_none));
    // The title's singular for one, the empty name for no group; a mine's Leave Guards.
    decide(&mut view, &[(0, "base:dwarf", 1)], false);
    assert_eq!(
        army::of(&sources, &view, &portraits()).unwrap().title,
        "room one 16"
    );
    decide(&mut view, &[], false);
    assert_eq!(
        army::of(&sources, &view, &portraits()).unwrap().title,
        "room "
    );
    decide(&mut view, &[], true);
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let open = army::open(
        &sources,
        &view,
        (&layout.army, &portraits(), 0),
        Memory::new(Bugs::Fixed),
    )
    .unwrap();
    assert_eq!(open.window.message.shown.texts[&TITLE], "guards");
}

#[test]
fn it_refuses_what_it_cannot_show() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    // No army dialog open.
    assert_eq!(army::of(&sources, &view, &portraits()), None);
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    assert!(
        army::open(
            &sources,
            &view,
            (&layout.army, &portraits(), 0),
            Memory::new(Bugs::Fixed)
        )
        .is_none()
    );
    // No portrait for the hero's type.
    decide(&mut view, &[(0, "base:dwarf", 3)], false);
    assert_eq!(army::of(&sources, &view, &[]), None);
    // A creature the tables lack.
    let hero = view.hero_list[0];
    view.decision = Some(Decision::ArmyDialog {
        hero,
        group: vec![ArmyStack {
            slot: 0,
            creature: u16::MAX,
            count: 1,
        }],
        mine: None,
    });
    assert_eq!(army::of(&sources, &view, &portraits()), None);
    // A hero not the viewer's.
    view.decision = Some(Decision::ArmyDialog {
        hero: hero + 100,
        group: Vec::new(),
        mine: None,
    });
    assert_eq!(army::of(&sources, &view, &portraits()), None);
}

#[test]
fn the_group_s_stacks_show_their_own_numbers_and_split_by_the_bars_flags() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    decide(&mut view, &[(1, "base:unicorn", 6)], true);
    let group = |slot| At {
        whose: Whose::Group,
        slot,
    };
    let hero = view.hero_list[0];
    // No hero (E24 design §6.3): the creature's own numbers, the group's morale (one faction:
    // +1), no luck; its Dismiss as asked.
    let stats = creature::of(
        &sources,
        &view,
        group(1),
        true,
        (true, None),
        Bugs::Original,
    )
    .unwrap();
    assert_eq!(stats.count, 6);
    assert_eq!(stats.attack.own, stats.attack.now);
    assert_eq!(stats.defense.own, stats.defense.now);
    assert_eq!(stats.speed.own, stats.speed.now);
    assert_eq!((stats.morale, stats.luck), (1, 0));
    assert_eq!(stats.account.hero_morale, Default::default());
    // One alone by its count in play (MCL-Q200), the original's the plural.
    let mut lone = view.clone();
    decide(&mut lone, &[(1, "base:unicorn", 1)], true);
    for (bugs, name) in [(Bugs::Original, "many 24"), (Bugs::Fixed, "one 24")] {
        let one = creature::of(&sources, &lone, group(1), true, (true, None), bugs).unwrap();
        assert_eq!((one.count, one.name.as_str()), (1, name));
    }
    assert!(
        creature::of(
            &sources,
            &view,
            group(0),
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
    // A group's creature the battle part lacks: none.
    let mut strange = view.clone();
    strange.decision = Some(Decision::ArmyDialog {
        hero,
        group: vec![ArmyStack {
            slot: 0,
            creature: u16::MAX,
            count: 1,
        }],
        mine: None,
    });
    assert!(
        creature::of(
            &sources,
            &strange,
            group(0),
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
    // A hero's stack without its facts: none.
    let mut unfaced = view.clone();
    for h in &mut unfaced.heroes {
        if let Some(facts) = &mut h.facts {
            facts.stacks.clear();
        }
    }
    assert!(
        creature::of(
            &sources,
            &unfaced,
            (hero, 0).into(),
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
    // No army dialog open: no group.
    let closed = GameObservation {
        decision: None,
        ..view.clone()
    };
    assert!(
        creature::of(
            &sources,
            &closed,
            group(1),
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
    // The hero's own stack keeps its facts.
    assert!(
        creature::of(
            &sources,
            &view,
            (hero, 0).into(),
            true,
            (true, None),
            Bugs::Original
        )
        .is_some()
    );
    // A split between the bars, the hero's flag set: no bound while the hero holds two stacks.
    let shared = |from: At, to: At, keep| Shared { from, to, keep };
    let mine = |slot| At {
        whose: Whose::Hero(hero),
        slot,
    };
    let s = split::of(&sources, &view, shared(group(1), mine(4), [false, true])).unwrap();
    assert_eq!((s.counts, s.keep), ([6, 0], [0, 0]));
    // One stack left to the hero: into it m1 and m2 both (MCL-Q202), out of it m1.
    let own = view
        .adventure
        .heroes
        .iter_mut()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_mut())
        .unwrap();
    own.army.truncate(1);
    let s = split::of(&sources, &view, shared(group(1), mine(4), [false, true])).unwrap();
    assert_eq!(s.keep, [1, 1]);
    let s = split::of(&sources, &view, shared(mine(0), group(3), [true, false])).unwrap();
    assert_eq!((s.counts, s.keep), ([12, 0], [1, 0]));
    // The hero screen's form: no flags.
    assert_eq!(
        split::of(&sources, &view, (hero, 0, 3).into())
            .unwrap()
            .keep,
        [0, 0]
    );
    // A target army not the viewer's: none.
    let stranger = At {
        whose: Whose::Hero(hero + 100),
        slot: 0,
    };
    assert!(split::of(&sources, &view, shared(group(1), stranger, [false, true])).is_none());
    // Another creature or the same slot: none.
    assert!(split::of(&sources, &view, shared(group(1), mine(0), [false, true])).is_none());
    assert!(split::of(&sources, &view, shared(group(1), group(1), [false, false])).is_none());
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

/// A press and a release at `point`, the mouse moved there first: the release's answer.
fn click(open: &mut army::Open, point: [i32; 2]) -> Answer {
    open.moved(point, false);
    let pressed = open.press(point, false);
    if !matches!(pressed, Answer::Nothing | Answer::Changed) {
        return pressed;
    }
    open.release()
}

fn slot_of(id: u16, bar: Bar) -> u16 {
    bar.ids().frames + id
}

fn dismiss(army: ArmyRef, slot: u8) -> Answer {
    Answer::Command(GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Dismiss {
                at: ArmySlot { army, slot },
            },
        },
    })
}

#[test]
fn the_windows_a_click_opens_take_every_input_until_they_close() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    decide(&mut view, &[(1, "base:unicorn", 6)], true);
    let hero = view.hero_list[0];
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(
        &layout.message,
        (&font, &font),
        &catalogue,
        (0, Bugs::Fixed),
    );
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| Some(question.clone()),
        split: &layout.split,
        hero: Some(&question),
        player: 0,
    };
    assert!(format!("{kit:?}").starts_with("Kit"));
    let portraits = portraits();
    let mut open = army::open(
        &sources,
        &view,
        (&layout.army, &portraits, 0),
        Memory::new(Bugs::Fixed),
    )
    .unwrap();
    let at = |open: &army::Open, id| centre(&open.window.message, id);
    let opened = |open: &mut army::Open, answer: Answer| {
        let Answer::Open(opening) = answer else {
            panic!("no window opened: {answer:?}");
        };
        let child = army::child(open, &kit, &view, opening);
        assert!(child.is_some(), "{opening:?}");
        open.give(child)
    };
    // The lower Pikemen viewed: the creature dialog, its Dismiss (two stacks), over the dialog.
    let pikemen = at(&open, slot_of(0, Bar::Lower));
    click(&mut open, pikemen);
    let answer = click(&mut open, pikemen);
    opened(&mut open, answer);
    assert!(matches!(open.child(), Some(Child::Creature(_))));
    assert_eq!(
        open.boxes(),
        vec![[125, 102, 549, 392], [119, 20, 298, 311]]
    );
    assert!(
        open.draws("PLAYERS.PAL").len()
            > army::open(
                &sources,
                &view,
                (&layout.army, &portraits, 0),
                Memory::new(Bugs::Fixed)
            )
            .unwrap()
            .draws("PLAYERS.PAL")
            .len()
    );
    // Every input its own: the dialog's slots, keys and typing take none.
    assert_eq!(open.press([0, 0], false), Answer::Nothing);
    assert_eq!(open.right_press(pikemen, false), Answer::Nothing);
    assert_eq!(open.typed('1'), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x20), "D"), Answer::Nothing);
    let Some(Child::Creature(c)) = open.child() else {
        panic!("no creature dialog");
    };
    let (ok, button) = (
        centre(&c.modal.open.message, stats::OK),
        centre(&c.modal.open.message, stats::DISMISS),
    );
    // E24 M6 T6h (design §6.49): a right press on its morale gives its description, held over both
    // until the button's release; every other input dropped, a second press too.
    let morale = centre(&c.modal.open.message, stats::MORALE);
    let popup = |open: &mut army::Open| {
        let Answer::Described(text, picture) = open.right_press(morale, false) else {
            panic!("no description");
        };
        assert_eq!(picture.as_ref().map(|p| p.def.as_str()), Some("imrl82.def"));
        let bugs = (0, Bugs::Fixed);
        let fonts = (&font, &font);
        let popup = message::layout(
            &layout.message,
            fonts,
            &text,
            Style::Popup,
            picture.as_ref(),
            bugs,
        );
        assert_eq!(open.describe(popup.clone()), Answer::Changed);
        popup
    };
    let alone = open.draws("PLAYERS.PAL").len();
    let shown = popup(&mut open);
    let [x, y] = shown.dialog.place;
    let [w, h] = shown.dialog.shadow.unwrap();
    assert_eq!(open.boxes()[2..], [[x, y, w, h]]);
    assert!(open.draws("PLAYERS.PAL").len() > alone);
    assert_eq!(open.right_press(morale, false), Answer::Nothing);
    assert!(!open.moved(ok, false));
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.right_release(), Answer::Nothing);
    // The left button's press or release ends it and is taken (`popup_run_held` 0x602A40).
    popup(&mut open);
    assert_eq!(open.press(ok, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    popup(&mut open);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    // Its Dismiss asks the question over it, which describes nothing; Escape its no, then its yes
    // by Enter dismisses.
    open.moved(button, false);
    assert_eq!(open.press(button, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.boxes().len(), 3);
    assert_eq!(open.right_press(morale, false), Answer::Nothing);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    click(&mut open, button);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), dismiss(ArmyRef::Hero { hero }, 0));
    assert!(open.child().is_none());
    // A description given once its dialog closed shows nowhere.
    assert_eq!(open.describe(shown), Answer::Changed);
    assert_eq!(open.boxes().len(), 1);
    // The engine's view again: the click's end there (the decision as it was here).
    army::again(&mut open, &sources, &view, (&layout.army, &portraits));
    assert!(open.window.message.shown.state(army::SPLIT).disabled);
    // Viewed again, closed by its OK: the click's end at once.
    click(&mut open, pikemen);
    let answer = click(&mut open, pikemen);
    opened(&mut open, answer);
    assert!(!open.moved(ok, false) || open.child().is_some());
    assert_eq!(click(&mut open, ok), Answer::Changed);
    assert!(open.child().is_none());
    // An upper stack's: its own Dismiss always; the key's OK closes it.
    let unicorns = at(&open, slot_of(1, Bar::Upper));
    click(&mut open, unicorns);
    let answer = click(&mut open, unicorns);
    let Answer::Open(Opening::Creature { dismiss: true, .. }) = answer else {
        panic!("{answer:?}");
    };
    opened(&mut open, answer);
    assert_eq!(open.key(Scan::plain(0x20), "D"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    // A right press holds it: no input of the dialog's until the right button's release.
    let answer = open.right_press(unicorns, false);
    opened(&mut open, answer);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    assert_eq!(open.boxes().len(), 2);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
    assert!(!open.moved(unicorns, false));
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    for press in [true, false] {
        let answer = open.right_press(unicorns, false);
        opened(&mut open, answer);
        let ended = if press {
            open.press(unicorns, false)
        } else {
            open.release()
        };
        assert_eq!(ended, Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.right_release(), Answer::Nothing);
    }
    // The OK's key held as the right press comes and let go under it: no click (R5-1).
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    let answer = open.right_press(unicorns, false);
    opened(&mut open, answer);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    // A stack the view lacks lays out no dialog.
    let missing = Opening::Creature {
        at: At {
            whose: Whose::Group,
            slot: 5,
        },
        dismiss: false,
        held: true,
    };
    assert!(army::child(&mut open, &kit, &view, missing).is_none());
    // The portrait: the hero screen's notice, or none without one.
    let portrait = at(&open, army::PORTRAIT);
    let answer = click(&mut open, portrait);
    opened(&mut open, answer);
    assert!(matches!(open.child(), Some(Child::Notice(_))));
    let none = Kit { hero: None, ..kit };
    assert!(army::child(&mut open, &none, &view, Opening::Hero).is_none());
    // The view without the decision: the armies kept.
    let gone = GameObservation {
        decision: None,
        ..view.clone()
    };
    let before = open.army().clone();
    army::again(&mut open, &sources, &gone, (&layout.army, &portraits));
    assert_eq!(open.army(), &before);
    assert!(open.child_mut().is_some());
    *open.memory() = Memory::new(Bugs::Fixed);
}

#[test]
fn the_split_dialog_over_the_dialog_answers_with_the_engine_s_command() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    decide(&mut view, &[(1, "base:unicorn", 6)], true);
    let hero = view.hero_list[0];
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(
        &layout.message,
        (&font, &font),
        &catalogue,
        (0, Bugs::Fixed),
    );
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| Some(question.clone()),
        split: &layout.split,
        hero: None,
        player: 0,
    };
    let portraits = portraits();
    let mut open = army::open(
        &sources,
        &view,
        (&layout.army, &portraits, 0),
        Memory::new(Bugs::Fixed),
    )
    .unwrap();
    let at = |open: &army::Open, id| centre(&open.window.message, id);
    // The Unicorns selected, Split's mode, an empty slot of the hero's: the split dialog.
    let split = |open: &mut army::Open| {
        click(open, at(open, slot_of(1, Bar::Upper)));
        click(open, at(open, army::SPLIT));
        let answer = click(open, at(open, slot_of(4, Bar::Lower)));
        let Answer::Open(opening) = answer else {
            panic!("{answer:?}");
        };
        let child = army::child(open, &kit, &view, opening);
        open.give(child);
        let Some(Child::Split(s)) = open.child() else {
            panic!("no split dialog");
        };
        let message = &s.dialog.window.message;
        (
            centre(message, h3_ui::split::OK),
            centre(message, h3_ui::split::CANCEL),
        )
    };
    let (ok, cancel) = split(&mut open);
    assert_eq!(open.boxes().len(), 2);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
    assert!(open.moved(ok, false));
    // A count typed into the target's edit, a key's digit too.
    assert_eq!(open.typed('2'), Answer::Changed);
    assert_eq!(open.key(Scan::plain(0x0E), "BackSpace"), Answer::Changed);
    assert_eq!(open.key(Scan::plain(0x04), "3"), Answer::Changed);
    assert_eq!(open.key_up("3"), Answer::Nothing);
    open.moved(ok, false);
    assert_eq!(open.press(ok, false), Answer::Changed);
    assert_eq!(
        open.release(),
        Answer::Command(GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Split {
                    from: ArmySlot {
                        army: ArmyRef::Group {},
                        slot: 1,
                    },
                    to: ArmySlot {
                        army: ArmyRef::Hero { hero },
                        slot: 4,
                    },
                    count: 3,
                },
            },
        })
    );
    army::again(&mut open, &sources, &view, (&layout.army, &portraits));
    // Its OK with the counts as they were: no command, the click's end.
    split(&mut open);
    assert_eq!(open.press(ok, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Split by its key D (E24 M6 T9): nothing while it is disabled; its click at the key's
    // release, none where a held popup takes that.
    let d = Scan::plain(army::SPLIT_KEY);
    assert_eq!(open.key(d, "D"), Answer::Nothing);
    assert_eq!(open.key_up("D"), Answer::Nothing);
    let stack = at(&open, slot_of(1, Bar::Upper));
    click(&mut open, stack);
    let frames = open.draws("PLAYERS.PAL");
    assert_eq!(open.key(d, "D"), Answer::Changed);
    let Answer::Open(held) = open.right_press(stack, false) else {
        panic!("no creature dialog held");
    };
    let child = army::child(&mut open, &kit, &view, held);
    open.give(child);
    assert_eq!(open.key_up("D"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.draws("PLAYERS.PAL"), frames, "a held popup's release");
    assert_eq!(open.key(d, "D"), Answer::Changed);
    assert_eq!(open.key_up("D"), Answer::Changed);
    assert_ne!(open.draws("PLAYERS.PAL"), frames, "no split mode");
    let empty = at(&open, slot_of(4, Bar::Lower));
    let Answer::Open(opening) = click(&mut open, empty) else {
        panic!("no split dialog asked");
    };
    let child = army::child(&mut open, &kit, &view, opening);
    open.give(child);
    assert!(matches!(open.child(), Some(Child::Split(_))));
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert!(open.child().is_none());
    // Its Cancel, and Escape.
    split(&mut open);
    assert_eq!(open.press([0, 0], false), Answer::Nothing);
    assert_eq!(click(&mut open, cancel), Answer::Changed);
    assert!(open.child().is_none());
    // Held by the left button and the right one released: clicked too (§6.63).
    split(&mut open);
    assert_eq!(open.press(cancel, false), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    split(&mut open);
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert!(open.child().is_none());
    // A hover over nothing of the dialog's at the click's end: no window, the hover alone.
    assert!(open.moved([0, 0], false));
    assert_eq!(message::OK, h3_ui::split::OK);
}

/// Red's hero beside Red's garrison (E24 M6 T4a): six Unicorns in it.
const GARRISON_MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2, map_army = [[0, 12], [2, 1]] }, { at = [30, 30], owner = 1, class = 9 }]
objects = [{ def = "AVCgar10.def", class = 33, at = [13, 10], owner = 0, guards = { army = [[24, 6]] } }]
view = [0, 0, 0]
"#;

/// Red's view with the exchange of its garrison (`removable`) open.
fn exchanged(removable: bool) -> (GameObservation, GameManifest) {
    // The garrison's template (Objects.txt's line: its masks, class 33).
    let garrison = "AVCgar10.def 000111111111111111111111111111111111111111111111 \
                    010000000000000000000000000000000000000000000000 111111111 011111111 33 0 0 0";
    let templates = [ObjectTemplate::from_objects_txt(garrison).unwrap()];
    let (mut view, manifest) = game_on(GARRISON_MAP, &templates);
    let shown = view
        .garrisons
        .first()
        .expect("the garrison in sight")
        .clone();
    view.decision = Some(Decision::Exchange {
        hero: view.hero_list[0],
        object: ObjectRef {
            object_type: shown.object_type,
            anchor: shown.anchor,
        },
        removable,
        army: vec![ArmyStack {
            slot: 2,
            creature: creature("base:unicorn"),
            count: 6,
        }],
    });
    (view, manifest)
}

#[test]
fn an_exchange_shows_the_garrison_above_its_owner_by_its_removable_flag() {
    let (view, manifest) = exchanged(true);
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let shown = army::of(&sources, &view, &portraits()).unwrap();
    assert_eq!(shown.title, "garrison");
    assert_eq!(shown.garrison, Some(army::Garrison { owner: Some(0) }));
    assert_eq!(
        shown.upper[2].as_ref().map(|s| (s.creature, s.count)),
        Some((24, 6))
    );
    assert_eq!(shown.lower[0].as_ref().map(|s| s.count), Some(12));
    // Its troops kept: the bar no player's.
    let (fixed, _) = exchanged(false);
    let none = army::of(&sources, &fixed, &portraits()).unwrap();
    assert_eq!(none.garrison.map(|g| g.owner), Some(None));
    // A garrison the view does not show: nothing.
    let mut unseen = view.clone();
    unseen.garrisons.clear();
    assert_eq!(army::of(&sources, &unseen, &portraits()), None);
    // Opened: its title and the town's selects (the dialog's flag 0).
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let open = army::open(
        &sources,
        &view,
        (&layout.army, &portraits(), 0),
        Memory::new(Bugs::Fixed),
    )
    .unwrap();
    assert_eq!(open.window.message.shown.texts[&TITLE], "garrison");
    assert!(
        open.window
            .message
            .dialog
            .item(army::GARRISON_PICTURE)
            .is_some()
    );
}

#[test]
fn the_garrison_s_stacks_show_their_own_numbers() {
    let (view, manifest) = exchanged(true);
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let at = |slot| At {
        whose: Whose::MapGarrison,
        slot,
    };
    assert_eq!(
        at(2).slot(),
        ArmySlot {
            army: ArmyRef::MapGarrison {},
            slot: 2
        }
    );
    // No hero, no town: the creature's own numbers, no luck.
    let stats = creature::of(&sources, &view, at(2), true, (true, None), Bugs::Original).unwrap();
    assert_eq!(stats.count, 6);
    assert_eq!(stats.attack.own, stats.attack.now);
    assert_eq!(stats.luck, 0);
    // An empty slot, no exchange: none.
    assert!(creature::of(&sources, &view, at(0), true, (true, None), Bugs::Original).is_none());
    let closed = GameObservation {
        decision: None,
        ..view
    };
    assert!(creature::of(&sources, &closed, at(2), true, (true, None), Bugs::Original).is_none());
}

/// The hero's row of the army dialog offers a specialist's Upgrade (E24 M6, design-m6 §6.71;
/// 0x5D4D21 with the row's hero), the group's row, which passes none, does not.
#[test]
fn a_specialist_s_own_row_alone_is_offered_its_upgrade() {
    let (mut view, manifest) = game_on(
        r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 5, type = 147, map_army = [[8, 3], [0, 9]] },
    { at = [30, 30], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#,
        &[],
    );
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    decide(&mut view, &[(1, "base:monk", 6)], false);
    let hero = view.hero_list[0];
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let fonts = (&font, &font);
    let question = creature::question(&layout.message, fonts, &catalogue, (0, Bugs::Fixed));
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| Some(question.clone()),
        split: &layout.split,
        hero: None,
        player: 0,
    };
    let portraits = portraits();
    let laid = (&layout.army, &portraits[..], 0);
    let mut open = army::open(&sources, &view, laid, Memory::new(Bugs::Fixed)).unwrap();
    let modal = |at| Opening::Creature {
        at,
        dismiss: true,
        held: false,
    };
    let group = At {
        whose: Whose::Group,
        slot: 1,
    };
    for (at, offered) in [
        ((hero, 0).into(), true),
        ((hero, 1).into(), false),
        (group, false),
    ] {
        let child = army::child(&mut open, &kit, &view, modal(at));
        let Some(Child::Creature(c)) = child else {
            panic!("{child:?}");
        };
        let button = c.modal.open.message.dialog.item(stats::UPGRADE);
        assert_eq!(button.is_some(), offered, "{at:?}");
    }
    let lacks = Kit {
        upgrade: &|_| None,
        ..kit
    };
    let none = army::child(&mut open, &lacks, &view, modal((hero, 0).into()));
    assert!(none.is_none());
}
