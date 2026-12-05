//! `h3_map_view::recruit` (E24 M6 T2a, `docs/epics/E24-design-m6.md` §6.4): the map's recruit
//! dialog of the engine's open hire, on a game the engine builds on a writer's map with the
//! repository's packs and the committed asset tables (no original data, an invented pack): its
//! cards, the treasury, read-only by the source's owner, and the dialog open.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::Sources;
use h3_map_view::engine;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::recruit;
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    Amount, Decision, GameManifest, GameObservation, Hire, HireCreature, HireSeen, HireTarget,
    MapIdentity, Pos,
};
use h3_render::Bugs;
use h3_ui::recruit::{COST_LABEL, STATUS, TITLE};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_view::tables::{self, Tables};

/// Red's hero on a grass map, Blue's far off with its town in Red's sight.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [30, 30], owner = 1, class = 9 }]
towns = [{ at = [16, 12], faction = 0, owner = 1, buildings = "fort" }]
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

/// An invented pack: each creature's names by its number and the dialog's texts.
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
        "map": {{ "recruit": {{ "title": "{{{{recruit}}}} {{{{creature}}}}", "recruit": "Hire",
            "cost": "Cost", "available": "Here", "total": "Total",
            "hint": {{ "max": "Most", "recruit": "Buy", "cancel": "Leave" }} }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The castle's template (the original's `Objects.txt` line, as `tests/engine.rs`' own).
fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// Red's first observation and the game's manifest on [`MAP`].
fn game() -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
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

/// A creature sold: `count` of `key` for `gold` and gems.
fn sold(key: &str, count: u32, gold: u32, gems: u32) -> HireCreature {
    let mut cost = vec![Amount {
        resource: 6,
        amount: gold,
    }];
    if gems > 0 {
        cost.push(Amount {
            resource: 5,
            amount: gems,
        });
    }
    // A resource past the seven is no cost the dialog shows.
    cost.push(Amount {
        resource: 9,
        amount: 1,
    });
    HireCreature {
        creature: creature(key),
        count,
        cost,
    }
}

/// `view` with its hire open from `source`, selling `creatures`.
fn hiring(view: &mut GameObservation, source: HireSeen, creatures: Vec<HireCreature>) {
    let hero = view.hero_list[0];
    view.decision = Some(Decision::Hire {
        hire: Hire {
            target: HireTarget::Hero { hero },
            source,
            creatures,
        },
    });
}

/// A dwelling on the map that the view does not hold.
fn nowhere() -> HireSeen {
    HireSeen::Object {
        object_type: 9999,
        anchor: Pos {
            x: 1,
            y: 1,
            level: 0,
        },
    }
}

#[test]
fn it_shows_a_card_per_creature_and_the_treasury() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    assert_eq!(recruit::hire(&view), None);
    hiring(
        &mut view,
        nowhere(),
        vec![
            sold("base:pikeman", 14, 60, 0),
            sold("base:angel", 1, 3_000, 1),
        ],
    );
    let hire = recruit::hire(&view).unwrap().clone();
    let r = recruit::of(&sources, &view, &hire).unwrap();
    assert_eq!(r.cards.len(), 2);
    let pikemen = &r.cards[0];
    assert_eq!(pikemen.title, "Hire many 0");
    assert_eq!(pikemen.def, tables().creatures["base:pikeman"].def);
    assert_eq!((pikemen.town, pikemen.count), (Some(0), 14));
    assert_eq!(pikemen.cost, [0, 0, 0, 0, 0, 0, 60]);
    assert_eq!(r.cards[1].cost, [0, 0, 0, 0, 0, 1, 3_000]);
    let treasury: Vec<u32> = view.treasury.iter().copied().take(7).collect();
    assert_eq!(r.resources.to_vec(), treasury);
    // A dwelling the view does not show is nobody's: not read-only.
    assert!(!r.read_only);
    // A creature the tables lack: none.
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 1, 60, 0)]);
    let mut hire = recruit::hire(&view).unwrap().clone();
    hire.creatures[0].creature = 9999;
    assert_eq!(recruit::of(&sources, &view, &hire), None);
    // The tables lack its key; the rules lack the creature.
    let pikeman = creature("base:pikeman");
    let mut odd = manifest.clone();
    odd.keys.creatures[usize::from(pikeman)] = String::from("none:such");
    let beyond = u16::try_from(odd.keys.creatures.len()).unwrap();
    odd.keys.creatures.push(String::from("base:pikeman"));
    let sources = Sources {
        manifest: &odd,
        ..sources
    };
    for raw in [pikeman, beyond] {
        hire.creatures[0].creature = raw;
        assert_eq!(recruit::of(&sources, &view, &hire), None);
    }
}

#[test]
fn another_players_source_is_read_only() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let town = view.towns.first().expect("Blue's town in sight");
    assert_eq!(town.owner, Some(1));
    let id = town.town;
    let object = view
        .adventure
        .objects
        .iter()
        .find(|o| o.town == Some(id))
        .unwrap();
    let by_object = HireSeen::Object {
        object_type: object.object_type,
        anchor: object.anchor,
    };
    for source in [
        HireSeen::Town { town: id, index: 0 },
        HireSeen::Portal { town: id },
        by_object,
    ] {
        hiring(&mut view, source, vec![sold("base:pikeman", 4, 60, 0)]);
        let hire = recruit::hire(&view).unwrap().clone();
        assert!(recruit::of(&sources, &view, &hire).unwrap().read_only);
    }
    // A town the view does not hold: nobody's.
    hiring(
        &mut view,
        HireSeen::Town {
            town: id + 50,
            index: 0,
        },
        vec![sold("base:pikeman", 4, 60, 0)],
    );
    let hire = recruit::hire(&view).unwrap().clone();
    assert!(!recruit::of(&sources, &view, &hire).unwrap().read_only);
}

#[test]
fn it_opens_on_the_engines_hire() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    assert!(
        recruit::open(
            &sources,
            &view,
            (&layout.recruit, 0),
            Memory::new(Bugs::Original)
        )
        .is_none()
    );
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 14, 60, 0)]);
    let open = recruit::open(
        &sources,
        &view,
        (&layout.recruit, 0),
        Memory::new(Bugs::Original),
    )
    .unwrap();
    assert_eq!(open.hire, *recruit::hire(&view).unwrap());
    let shown = &open.dialog.window.message.shown;
    assert_eq!(shown.texts[&TITLE], "Hire many 0");
    assert_eq!(shown.texts[&COST_LABEL], "Cost");
    assert_eq!(shown.texts[&STATUS], "");
    assert_eq!(open.dialog.most(), 14);
    // A creature the tables lack: none.
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 1, 60, 0)]);
    if let Some(Decision::Hire { hire }) = view.decision.as_mut() {
        hire.creatures[0].creature = 9999;
    }
    assert!(
        recruit::open(
            &sources,
            &view,
            (&layout.recruit, 0),
            Memory::new(Bugs::Original)
        )
        .is_none()
    );
}
