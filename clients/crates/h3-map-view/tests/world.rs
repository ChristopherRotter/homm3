//! `h3_map_view::world` on the engine's `WorldViewed` (E24 M6 T6g, `docs/epics/E24-design-m6.md`
//! §6.46, §6.47): what a cast of View Earth or View Air tells its caster's owner draws the tiles
//! he has not explored as the whole map does (the recordings' way), in a session of a writer's map
//! with the repository's packs and invented templates (no original data); and a tile of two
//! symbols without `ADV-QUIRK-88`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use h3_content::WORLD_VIEW_HERO_HIDES_OBJECT;
use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_map::writer::{self, ObjectTemplate};
use h3_map::{Limits, RawMap};
use h3_map_view::art::MapArt;
use h3_map_view::art::told::map_pictures;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Live;
use h3_map_view::minimap::Colour;
use h3_map_view::objects::{Shape, Shapes};
use h3_map_view::scene::{Draw, TileIndex, ViewAt};
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, Tables};
use h3_map_view::world::told::{self, Ground};
use h3_map_view::world::{Part, Picture, Reveals, Source, Told};
use h3_protocol::codec;
use h3_protocol::map::game::manifest;
use h3_protocol::session::game::{Clock, CommandBounds, GameOptions, GameSession, Spectators};
use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, GameObservation, WorldView};
use h3_protocol::wire::{ServerMessage, WireU64};
use h3_render::Bugs;

/// Red's hero in the south-west with the book of both views at Expert, all he has not explored in
/// the north-east: snow, a road, trees, a flat ground and a flat mine, piles, artifacts, a
/// Spell Scroll, mines (one of Blue's, one abandoned), Blue's town with his hero on its entrance.
const MAP: &str = r#"
size = 36
terrain = "grass"
patches = [{ terrain = "snow", from = [20, 2], to = [31, 10] }]
roads = [{ kind = "gravel", row = 20, from = 14, to = 30 }]
heroes = [
    { at = [4, 32], class = 17, map_primary = [1, 1, 1, 9], spells = [3, 5], map_secondary = [[17, 3], [15, 3]] },
    { at = [27, 14], owner = 1, class = 4 },
    { at = [33, 33], owner = 1, class = 9 },
]
towns = [{ at = [29, 14], faction = 0, owner = 1, buildings = "fort" }]
view = [0, 0, 0]
objects = [
    { def = "tree.def", at = [22, 5] },
    { def = "tree.def", at = [24, 20] },
    { def = "tree.def", at = [29, 27] },
    { def = "plains.def", at = [16, 8] },
    { def = "pond.def", at = [12, 12], owner = 1 },
    { def = "wood.def", at = [20, 24] },
    { def = "gold.def", at = [22, 24] },
    { def = "helm.def", at = [24, 24] },
    { def = "scroll.def", at = [26, 24] },
    { def = "saw.def", at = [30, 24], owner = 1 },
    { def = "saw.def", at = [30, 28] },
    { def = "left.def", at = [10, 5] },
]
"#;

/// The invented templates, as `Objects.txt` writes one: its blocked and visitable tiles, the
/// terrains, the class and the subclass, the group and whether it lies flat.
const LINES: [&str; 10] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "tree.def 001111111111111111111111111111111111111111111111 000000000000000000000000000000000000000000000000 111111111 000000001 199 0 0 0",
    "plains.def 111111111111111111111111111111111111111111111111 000000000000000000000000000000000000000000000000 111111111 000000001 222 0 0 1",
    "pond.def 001111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 53 5 0 1",
    "wood.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 79 0 5 0",
    "gold.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0",
    "helm.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 5 7 4 0",
    "scroll.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 93 0 4 0",
    "saw.def 000011110011111111111111111111111111111111111111 010000000000000000000000000000000000000000000000 111111111 000010100 53 0 0 0",
    "left.def 000011110011111111111111111111111111111111111111 010000000000000000000000000000000000000000000000 111111111 000010100 220 7 0 0",
];

fn rules(ruleset: &str) -> GameRuleset {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
    let ids = ["base", "ab", "sod"].map(String::from);
    h3_files::adventure::load_rules(&packs, &ids, ruleset).unwrap()
}

fn tables() -> Tables {
    let text = include_str!("../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base").unwrap()
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

/// [`MAP`] as the writer writes it.
fn raw() -> RawMap {
    let templates: Vec<ObjectTemplate> = (LINES.iter())
        .map(|line| ObjectTemplate::from_objects_txt(line).unwrap())
        .collect();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    h3_map::read(&bytes, &Limits::default()).unwrap()
}

/// The world view the engine under `rules` tells Red of his hero's cast of `spell`, its mastery,
/// and Red's view before it.
fn cast(raw: &RawMap, rules: &GameRuleset, spell: u16) -> (WorldView, u8, GameObservation) {
    let setup = h3_map::import(raw, rules).unwrap();
    let options = GameOptions {
        game: 3,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let manifest = manifest(
        rules,
        h3_protocol::wire::game::MapIdentity {
            content_hash: WireU64(1),
            import_version: h3_map::MAP_IMPORT_VERSION,
        },
    );
    let mut out = Vec::new();
    let mut session = GameSession::prepare(rules, &setup, 7, manifest, options, true)
        .unwrap()
        .pictured(Arc::new(map_pictures(raw).unwrap()))
        .unwrap()
        .launch(&mut out);
    let red = PlayerId::new(0);
    let view =
        h3_protocol::map::game::observe(session.state(), rules, h3_game::Viewer::Player(red));
    let command = GameCommand::Cast {
        hero: view.hero_list[0],
        spell,
        target: None,
    };
    out.clear();
    session.play(red, 1, command, &mut out).unwrap();
    let told = (out.iter().filter(|o| o.to == red))
        .filter_map(|o| codec::decode_server(o.frame.as_bytes(), usize::MAX).ok())
        .find_map(|frame| match frame {
            ServerMessage::GameEvents { events, .. } => events.into_iter().find_map(|e| match e {
                GameEvent::Adventure {
                    event: AdventureEvent::WorldViewed { view, mastery, .. },
                } => Some((view, mastery)),
                _ => None,
            }),
            _ => None,
        });
    let (told, mastery) = told.unwrap();
    (told, mastery, view)
}

/// Every template's shape, six tiles by three (the largest's: a tile blocked past its picture is no
/// object's in the original, and no mine or town of the installation has one), and the heroes'.
fn shapes(art: &MapArt, tables: &Tables) -> Shapes {
    let mut shapes = Shapes::default();
    for t in &art.templates {
        let shape = Shape {
            width: 6,
            height: 3,
            colour: [0xff; 6],
            shadow: [0xff; 6],
            frames: 1,
        };
        shapes.insert(&t.def, shape);
    }
    for (def, _) in tables.map.heroes.defs() {
        shapes.insert_frames(&def, 1);
    }
    shapes
}

/// The pictures of the cast: from the whole map, then from what the engine told.
fn pictures(raw: &RawMap, rules: &GameRuleset, spell: u8) -> [Picture; 2] {
    let (tables, layout) = (tables(), layout());
    let (told, mastery, view) = cast(raw, rules, u16::from(spell));
    assert_eq!(mastery, 3);
    let art = MapArt::from_raw(raw).unwrap();
    let mut live = Live::at_start(Some(raw), &art, 0, &tables.map.towns);
    let a = &view.adventure;
    let stride = usize::from(a.stride);
    let mut hidden = 0;
    for (x, y) in (0..36_usize).flat_map(|x| (0..36_usize).map(move |y| (x, y))) {
        let word = a.explored[y * stride + x / 64].0;
        let explored = word >> (x % 64) & 1 == 1;
        hidden += usize::from(!explored);
        let [x, y] = [x, y].map(|v| i32::try_from(v).unwrap());
        live.explored.set(x, y, 0, explored);
    }
    assert!((900..1296).contains(&hidden), "{hidden}");
    let known = shapes(&art, &tables);
    let bugs = Bugs::Original;
    let index = [TileIndex::build(&art, &live, &tables, &layout, &known, 0, bugs).unwrap()];
    let ground = told::art(&told, (36, 1)).unwrap().map(|art| {
        let shapes = shapes(&art.art, &tables);
        Ground::new(art, shapes, (&tables, &layout), bugs).unwrap()
    });
    assert_eq!(ground.is_some(), spell == 3);
    let told = Told {
        sights: told::sights(&told, &layout.world),
        marks: told::marks(&told),
        ground,
    };
    let zoom = &layout.world.zooms[1];
    let part = Part::around(&layout.world, zoom, 36, ViewAt { x: 18, y: 18, z: 0 });
    [None, Some(&told)].map(|told| {
        let source = Source {
            art: &art,
            live: &live,
            shapes: &known,
            index: &index,
            tables: &tables,
            layout: &layout,
            told,
            beneath: !rules
                .core()
                .quirks()
                .is_enabled(WORLD_VIEW_HERO_HIDES_OBJECT),
            bugs,
        };
        source
            .picture(&part, zoom, Reveals::of(Some((spell, mastery))))
            .unwrap()
    })
}

/// The symbols of a picture: each one's frame and place.
fn symbols(picture: &Picture) -> Vec<(u32, [i32; 2])> {
    (picture.over.draws.iter())
        .filter_map(|d| match d {
            Draw::Piece { frame, x, y, .. } => Some((*frame, [*x, *y])),
            _ => None,
        })
        .collect()
}

/// The minimap's colour of each tile, row by row, the tiles laid over the level's taken in.
fn minimap(picture: &Picture) -> Vec<Colour> {
    let tiles = (picture.over.draws.iter()).find_map(|d| match d {
        Draw::Minimap(tiles) => Some(tiles),
        _ => None,
    });
    let tiles = tiles.unwrap();
    let mut colours = tiles.colours.to_vec();
    for &(at, colour) in &tiles.heroes {
        colours[at] = colour;
    }
    colours
}

/// Where two minimaps differ, by row and column, each with both colours.
fn apart(a: &[Colour], b: &[Colour]) -> Vec<([usize; 2], [Colour; 2])> {
    (a.iter().zip(b).enumerate())
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (&a, &b))| ([i % 36, i / 36], [a, b]))
        .collect()
}

/// The tiles of a minimap in an owner's colour, by row and column.
fn owned(colours: &[Colour]) -> Vec<[usize; 2]> {
    let owned = |c: &Colour| matches!(c, Colour::Owner(_));
    (colours.iter().enumerate())
        .filter(|(_, c)| owned(c))
        .map(|(i, _)| [i % 36, i / 36])
        .collect()
}

/// The place of the symbol of the tile (`x`, `y`).
fn place(x: i32, y: i32) -> [i32; 2] {
    [106 + 11 * x - 10, 82 + 11 * y - 10]
}

#[test]
fn what_the_engine_told_draws_as_the_whole_map() {
    let (raw, rules) = (raw(), rules("base:faithful"));
    // View Earth: the ground tile by tile (its road, trees and flat objects), the piles and
    // the mines; no town, hero, artifact.
    let [whole, told] = pictures(&raw, &rules, 3);
    assert_eq!(whole.tiles, told.tiles);
    let seen = symbols(&whole);
    assert_eq!(symbols(&told), seen);
    // By row and column: the abandoned mine, Blue's gem pond, the piles, the sawmills, Red's hero.
    assert_eq!(
        seen,
        [
            (164, place(9, 5)),
            (29, place(12, 12)),
            (164, place(20, 24)),
            (170, place(22, 24)),
            (24, place(29, 24)),
            (157, place(29, 28)),
            (1, place(4, 32)),
        ]
    );
    // The minimap: every tile of the mines, not their entrances alone (E24 M6 T9, `minimap_draw`
    // 0x412C40), Blue's hero's tile and his town's no colour.
    let mapped = minimap(&whole);
    assert_eq!(apart(&minimap(&told), &mapped), []);
    let seen = owned(&mapped);
    assert!(seen.len() > 12 && seen.contains(&[29, 27]), "{seen:?}");
    assert!(
        !seen.contains(&[27, 14]) && !seen.contains(&[28, 14]),
        "{seen:?}"
    );
    // View Air: the artifact, Blue's hero over his town's entrance alone (ADV-QUIRK-88), his other
    // hero; not the scroll.
    let [whole, told] = pictures(&raw, &rules, 5);
    assert_eq!(whole.tiles, told.tiles);
    let seen = symbols(&whole);
    assert_eq!(symbols(&told), seen);
    // Red's hero, his own explored, first in the south-west's row.
    assert_eq!(
        seen,
        [
            (20, place(27, 14)),
            (154, place(24, 24)),
            (1, place(4, 32)),
            (20, place(33, 33)),
        ]
    );
    let mapped = minimap(&whole);
    assert_eq!(apart(&minimap(&told), &mapped), []);
    let seen = owned(&mapped);
    assert!(
        seen.contains(&[27, 14]) && seen.contains(&[28, 14]),
        "{seen:?}"
    );
    assert!(!seen.contains(&[29, 27]), "{seen:?}");
}

#[test]
fn without_the_quirk_a_hero_s_tile_shows_two_symbols() {
    let [whole, told] = pictures(&raw(), &rules("base:strict-fixed"), 5);
    // The engine's: the town, then its hero; the whole map's as the client draws it the same
    // (MCL-Q249 (b)), under `faithful` the hero alone, as the original's.
    let at = |p: &Picture| {
        let mut seen = symbols(p);
        seen.retain(|(_, at)| *at == place(27, 14));
        seen.into_iter().map(|(frame, _)| frame).collect::<Vec<_>>()
    };
    assert_eq!((at(&whole), at(&told)), (vec![19, 20], vec![19, 20]));
    let [whole, told] = pictures(&raw(), &rules("base:faithful"), 5);
    assert_eq!((at(&whole), at(&told)), (vec![20], vec![20]));
}
