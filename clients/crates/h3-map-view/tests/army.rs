//! `h3_map_view::army` (E24 M6 T1c1, `docs/epics/E24-design-m6.md` §6.3): what the map's army
//! dialog shows of the engine's `Decision::ArmyDialog`, on a game the engine builds on a writer's
//! map with the repository's packs and the committed asset tables (no original data, an invented
//! pack): the two armies by slot, the title by the decision's mine, the hero's owner and portrait,
//! and its refusals.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::army::{self, Stack, TITLE};
use h3_map_view::creature::{self, At, Sources, Whose};
use h3_map_view::engine;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_map_view::split::{self, Shared};
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    ArmyStack, Decision, GameManifest, GameObservation, MapIdentity, ObjectRef, Pos,
};
use h3_render::Bugs;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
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
        "map": {{ "army": {{ "title": {{ "guards": "guards", "room": "room {{{{creature}}}}" }} }},
                  "garrison": {{ "count": "{{{{count}}}}" }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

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
    let stats = creature::of(&sources, &view, group(1), true, (true, None)).unwrap();
    assert_eq!(stats.count, 6);
    assert_eq!(stats.attack.own, stats.attack.now);
    assert_eq!(stats.defense.own, stats.defense.now);
    assert_eq!(stats.speed.own, stats.speed.now);
    assert_eq!((stats.morale, stats.luck), (1, 0));
    assert_eq!(stats.account.hero_morale, Default::default());
    assert!(creature::of(&sources, &view, group(0), true, (true, None)).is_none());
    // The hero's own stack keeps its facts.
    assert!(creature::of(&sources, &view, (hero, 0), true, (true, None)).is_some());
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
        split::of(&sources, &view, (hero, 0, 3)).unwrap().keep,
        [0, 0]
    );
    // Another creature or the same slot: none.
    assert!(split::of(&sources, &view, shared(group(1), mine(0), [false, true])).is_none());
    assert!(split::of(&sources, &view, shared(group(1), group(1), [false, false])).is_none());
}
