use super::*;
use alloc::string::ToString;
use alloc::vec;

use h3_assets::build;
use h3_assets::palette::{Palette, Rgb};
use h3_map::model::Pos;
use h3_protocol::wire::game::{
    Pos as WirePos, SightKind, TemplatePicture, TilePicture, WorldMark, WorldObject, WorldPictures,
    WorldSight, WorldView,
};
use h3_ui::text::Catalogue;

use crate::art::{MapArt, ObjectArt, Piece, TemplateArt, TileArt};
use crate::batch::tests::{def, raw_frame};
use crate::compose::FORMAT;
use crate::live::{Facing, LiveBoat, LiveHero, LiveObject, Moment};
use crate::objects::Shape;
use crate::scene::cells;
use crate::sound::tests::template;
use crate::tables;
use crate::world::told::Ground;

/// The committed tables and layout (`clients/map/`).
fn tables() -> Tables {
    let text = include_str!("../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base").unwrap()
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../../map/layouts/adventure.toml")).unwrap()
}

const fn piece(code: u8, picture: u8) -> Piece {
    Piece {
        code,
        picture,
        mirror_x: false,
        mirror_y: false,
    }
}

const GRASS: TileArt = TileArt {
    terrain: piece(2, 0),
    river: None,
    road: None,
    flags: 0,
};

/// A map of grass, `side` tiles by `levels`, with these objects (template, anchor), each DEF one
/// tile, and Red looking at it, everything explored.
fn map(
    side: usize,
    levels: usize,
    objects: &[(TemplateArt, (u8, u8, u8))],
) -> (MapArt, Live, Shapes) {
    let mut shapes = Shapes::default();
    let one = Shape {
        width: 1,
        height: 1,
        colour: [0xff; 6],
        shadow: [0xff; 6],
        frames: 3,
    };
    let mut art = MapArt {
        size: side,
        levels,
        tiles: vec![GRASS; side * side * levels],
        templates: Vec::new(),
        objects: Vec::new(),
        order: Vec::new(),
        hero_names: alloc::collections::BTreeMap::new(),
        player_names: alloc::collections::BTreeMap::new(),
        town_names: Vec::new(),
    };
    for (t, (x, y, z)) in objects {
        shapes.insert(&t.def, one);
        art.objects.push(ObjectArt {
            anchor: Pos {
                x: *x,
                y: *y,
                z: *z,
            },
            template: art.templates.len(),
        });
        art.templates.push(t.clone());
    }
    let tables = tables();
    for (def, _) in tables.map.heroes.defs() {
        shapes.insert_frames(&def, 1);
    }
    let live = Live::at_start(None, &art, 0, &tables.map.towns);
    (art, live, shapes)
}

fn indexes(art: &MapArt, live: &Live, shapes: &Shapes) -> Vec<TileIndex> {
    (0..u8::try_from(art.levels).unwrap())
        .map(|z| TileIndex::build(art, live, &tables(), &layout(), shapes, z, Bugs::Fixed).unwrap())
        .collect()
}

fn hero(x: u8, y: u8, owner: u8) -> LiveHero {
    LiveHero {
        at: Pos { x, y, z: 0 },
        class: 0,
        owner,
        facing: Facing::Right,
        boat: None,
    }
}

/// Hides the tiles from column `x` on.
fn hide_from(live: &mut Live, x: i32) {
    let (side, levels) = live.explored.size();
    let side = i32::try_from(side).unwrap();
    for z in 0..u8::try_from(levels).unwrap() {
        for (x, y) in (x..side).flat_map(|x| (0..side).map(move |y| (x, y))) {
            live.explored.set(x, y, z, false);
        }
    }
}

/// The picture at the zoom it opens at, around the tile (`x`, `y`) of the level `z`.
fn picture(
    map: &(MapArt, Live, Shapes),
    told: Option<&Told>,
    spell: Option<(u8, u8)>,
    at: (i32, i32, u8),
) -> Result<Picture, SceneError> {
    picture_of(map, (told, false), spell, at)
}

/// [`picture`], with what lies beneath a hero (`beneath`: a profile without `ADV-QUIRK-88`).
fn picture_of(
    (art, live, shapes): &(MapArt, Live, Shapes),
    (told, beneath): (Option<&Told>, bool),
    spell: Option<(u8, u8)>,
    (x, y, z): (i32, i32, u8),
) -> Result<Picture, SceneError> {
    let (tables, layout) = (tables(), layout());
    let sound = Live {
        viewer: 0,
        ..live.clone()
    };
    let index = indexes(art, &sound, shapes);
    let source = Source {
        art,
        live,
        shapes,
        index: &index,
        tables: &tables,
        layout: &layout,
        told,
        beneath,
        bugs: Bugs::Fixed,
    };
    let zoom = &layout.world.zooms[1];
    let side = i32::try_from(art.size).unwrap();
    let part = Part::around(&layout.world, zoom, side, ViewAt { x, y, z });
    source.picture(&part, zoom, Reveals::of(spell))
}

/// The symbols drawn: each one's frame and tile, on a map the zoom shows whole from (`x0`, `y0`).
fn symbols(picture: &Picture, [x0, y0]: [i32; 2]) -> Vec<(u32, [i32; 2])> {
    (picture.over.draws.iter())
        .filter_map(|d| match d {
            Draw::Piece {
                def, frame, x, y, ..
            } if def == "VWsymbol.def" => Some((*frame, [(x + 10 - x0) / 11, (y + 10 - y0) / 11])),
            _ => None,
        })
        .collect()
}

/// The minimap's tiles not black but the ground's: each one's colour and tile.
fn owned(picture: &Picture, side: usize) -> Vec<(Colour, [usize; 2])> {
    let Some(Draw::Minimap(tiles)) = picture.over.draws.first() else {
        return Vec::new();
    };
    (tiles.shown().into_iter().enumerate())
        .filter(|(_, c)| matches!(c, Colour::Owner(_)))
        .map(|(i, c)| (c, [i % side, i / side]))
        .collect()
}

/// The DEFs drawn on the small tile whose corner lies at `at`, pass by pass.
fn drawn_at(picture: &Picture, at: [i32; 2]) -> Vec<Vec<String>> {
    (picture.tiles.cells.iter())
        .filter(|c| c.at == at)
        .map(|c| {
            (picture.tiles.scene.draws[c.pieces.clone()].iter())
                .map(|d| match d {
                    Draw::Piece { def, flag, .. } => {
                        assert_eq!(flag.is_some(), def.starts_with("t9"), "{def}");
                        def.clone()
                    }
                    other => panic!("{other:?}"),
                })
                .collect()
        })
        .collect()
}

/// A 36 × 36 map's place at the zoom it opens at: its tiles 11 pixels, centred in the room.
const SMALL: [i32; 2] = [(608 - 36 * 11) / 2, (544 - 36 * 11) / 2 + 8];

#[test]
fn what_a_cast_reveals() {
    // 0x5FBFE4 to 0x5FC03C: None as Basic.
    let on =
        |r: Reveals| [r.piles, r.mines, r.ground, r.artifacts, r.heroes, r.towns].map(u8::from);
    for (mastery, earth, air) in [
        (0, [1, 0, 0, 0, 0, 0], [0, 0, 0, 1, 0, 0]),
        (1, [1, 0, 0, 0, 0, 0], [0, 0, 0, 1, 0, 0]),
        (2, [1, 1, 0, 0, 0, 0], [0, 0, 0, 1, 1, 0]),
        (3, [1, 1, 1, 0, 0, 0], [0, 0, 0, 1, 1, 1]),
    ] {
        assert_eq!(on(Reveals::of(Some((3, mastery)))), earth);
        assert_eq!(on(Reveals::of(Some((5, mastery)))), air);
    }
    assert_eq!(on(Reveals::of(None)), [0; 6]);
    assert_eq!(on(Reveals::of(Some((6, 3)))), [0; 6]);
}

#[test]
fn the_part_shown_by_the_zoom_and_the_map() {
    let world = layout().world;
    let around = |zoom: usize, side: i32, [x, y]: [i32; 2]| {
        let part = Part::around(&world, &world.zooms[zoom], side, ViewAt { x, y, z: 1 });
        assert_eq!(part.corner.z, 1);
        (part.tiles, [part.corner.x, part.corner.y], part.origin)
    };
    // 0x5FC240: a tile of 7, 11 and 16 pixels in the room of 608 x 544.
    assert_eq!(around(0, 144, [72, 72]), ([86, 77], [29, 34], [3, 2]));
    assert_eq!(around(1, 144, [72, 72]), ([55, 49], [45, 48], [1, 2]));
    assert_eq!(around(2, 144, [72, 72]), ([38, 34], [53, 55], [0, 0]));
    // Held inside the map.
    assert_eq!(around(2, 144, [3, 140]).1, [0, 110]);
    // A side shown whole starts at 0, its tiles centred in the room.
    assert_eq!(around(2, 36, [30, 30]), ([36, 34], [0, 2], [16, 0]));
    assert_eq!(around(1, 36, [30, 30]), ([36, 36], [0, 0], [106, 74]));
    let whole = Part::around(&world, &world.zooms[1], 36, ViewAt { x: 9, y: 9, z: 0 });
    assert!(whole.whole(36) && !whole.whole(37));
    assert_eq!(whole.middle(), ViewAt { x: 18, y: 18, z: 0 });
    // The rows start 8 below the room's place.
    assert_eq!(whole.place(&world, &world.zooms[1], [1, 0]), [117, 82]);
}

#[test]
fn a_symbol_at_the_area_s_edges() {
    let world = layout().world;
    let at = |at: [i32; 2], bugs: Bugs| world.symbol_at(at, bugs);
    // Inside: drawn whole at its place by either; the client's cut to the map's area alone.
    assert_eq!(
        at([300, 200], Bugs::Original),
        Some(([300, 200], [300, 200, 332, 232]))
    );
    for place in [[300, 200], [-9, -11], [590, 540], [700, 600]] {
        assert_eq!(at(place, Bugs::Fixed), Some((place, world.area)));
    }
    // MCL-Q245: the first columns and rows cut are skipped and the rest drawn from the corner
    // still: at (-9, -11) from the column 17 and the row 11, 15 and 21 of them.
    assert_eq!(
        at([-9, -11], Bugs::Original),
        Some(([-26, -22], [0, 0, 6, 10]))
    );
    assert_eq!(
        at([2, 100], Bugs::Original),
        Some(([-4, 100], [2, 100, 28, 132]))
    );
    // Cut at the right and the bottom (544, not the area's 552).
    assert_eq!(
        at([590, 540], Bugs::Original),
        Some(([590, 540], [590, 540, 600, 544]))
    );
    // Cut whole.
    for place in [[600, 100], [-24, 100], [100, 544], [100, -32]] {
        assert_eq!(at(place, Bugs::Original), None);
    }
}

#[test]
fn the_layout_s_zooms_and_boxes() {
    let world = layout().world;
    let boxes = |side: usize| {
        (world.zooms.iter())
            .map(|z| z.box_on(side, Bugs::Original))
            .collect::<Vec<_>>()
    };
    // minimap_draw 0x4132C5: by the map's side and the zoom.
    assert_eq!(boxes(36), [None, None, Some(13)]);
    assert_eq!(boxes(72), [None, Some(12), Some(11)]);
    assert_eq!(boxes(108), [Some(10), Some(9), Some(10)]);
    assert_eq!(boxes(144), [Some(7), Some(6), Some(5)]);
    // MCL-Q247: the x4's own size on a 108 map in the client's profile, the others as they are.
    let fixed = |side: usize| world.zooms[2].box_on(side, Bugs::Fixed);
    assert_eq!([36, 108, 144].map(fixed), [Some(13), Some(8), Some(5)]);
    // The lines are round(i x 32 / scale), the shift trunc((32 - scale) / 2), in hundredths.
    for (zoom, scale) in world.zooms.iter().zip([768, 1184, 1600]) {
        for (i, line) in (0..).zip(&zoom.lines) {
            let twice: i32 = 2 * i * 3200;
            assert_eq!(*line, (twice + scale) / (2 * scale), "{} {i}", zoom.side);
        }
        assert_eq!(zoom.shift, (3200 - scale) / 200);
    }
    let broken = |change: fn(&mut WorldLayout)| {
        let mut world = layout().world;
        change(&mut world);
        world.check().unwrap_err()
    };
    assert_eq!(world.check(), Ok(()));
    assert!(broken(|w| w.opens = 3).contains("no zoom 3"));
    assert!(broken(|w| w.zooms[0].side = 8).contains("8 pixels"));
    assert!(broken(|w| w.zooms[0].lines[2] = 32).contains("7 pixels"));
    assert!(broken(|w| (w.zooms[0].side, w.zooms[0].lines) = (0, vec![])).contains("0 pixels"));
}

/// The map of the symbols' tests: a town, an artifact, a mine (flat), a pile, a tree and a mine
/// blocking two tiles, on each side of the edge of what Red has explored (column 18).
fn sighted() -> (MapArt, Live, Shapes) {
    let entrance =
        |i: usize, class: u32, subclass: u32| template(i, class, subclass, &[(0, 0)], &[(0, 0)]);
    let mut objects = Vec::new();
    for (n, x) in [(0, 3), (10, 20)] {
        let mut mine = entrance(n + 2, 53, 2);
        mine.priority = 1;
        objects.extend([
            (entrance(n, 98, 0), (x, 1, 0)),
            (entrance(n + 1, 5, 7), (x, 2, 0)),
            (mine, (x, 3, 0)),
            (entrance(n + 3, 79, 6), (x, 4, 0)),
            (template(n + 4, 199, 0, &[(0, 0)], &[]), (x, 5, 0)),
            (entrance(n + 5, 93, 0), (x, 6, 0)),
            (entrance(n + 6, 220, 7), (x, 7, 0)),
        ]);
    }
    // A mine's other tile, left of its entrance.
    objects.push((
        template(20, 53, 0, &[(0, 0), (1, 0)], &[(0, 0)]),
        (30, 9, 0),
    ));
    let mut map = map(36, 1, &objects);
    let wide = Shape {
        width: 2,
        height: 1,
        colour: [0xff; 6],
        shadow: [0xff; 6],
        frames: 3,
    };
    map.2.insert(&map.0.templates[14].def, wide);
    for (i, owner) in [(0, 1), (2, 2), (7, 3), (14, 4)] {
        map.1.objects[i].owner = Some(owner);
    }
    hide_from(&mut map.1, 18);
    map
}

#[test]
fn the_symbols_of_what_is_explored_and_what_the_spell_reveals() {
    let map = sighted();
    let of = |spell| {
        let p = picture(&map, None, spell, (0, 0, 0)).unwrap();
        (symbols(&p, SMALL), owned(&p, 36))
    };
    // The explored kinds always, each in its owner's block (Blue 19, Tan 38), 152 for none's: the
    // town, the artifact, the ore mine, the gold pile, the abandoned mine as the wood pile
    // (frame 12); never the Spell Scroll nor the tree.
    let explored = [
        (19, [3, 1]),
        (154, [3, 2]),
        (45, [3, 3]),
        (170, [3, 4]),
        (164, [3, 7]),
    ];
    let (seen, mapped) = of(None);
    assert_eq!(seen, explored);
    // The minimap's owned tiles: the town's, the mine's and the abandoned one's.
    let grey = Colour::Owner(63);
    let own = [
        (Colour::Owner(65), [3, 1]),
        (Colour::Owner(66), [3, 3]),
        (grey, [3, 7]),
    ];
    assert_eq!(mapped, own);
    let more = |spell, tiles: &[(u32, [i32; 2])]| {
        let mut all = explored.to_vec();
        all.extend(tiles);
        all.sort_by_key(|(_, [x, y])| (*y, *x));
        let mut seen = of(Some(spell));
        seen.0.sort_by_key(|(_, [x, y])| (*y, *x));
        assert_eq!(seen.0, all, "{spell:?}");
        seen.1
    };
    let (ore, wood, abandoned) = ((159, [20, 3]), (81, [30, 9]), (164, [20, 7]));
    let pile = (170, [20, 4]);
    assert_eq!(more((3, 1), &[pile]), own);
    // The mines on the minimap too, by every tile they block.
    let mines = more((3, 2), &[ore, pile, abandoned, wood]);
    let green = Colour::Owner(68);
    assert_eq!(
        mines,
        [
            own[0],
            own[1],
            (grey, [20, 3]),
            own[2],
            (grey, [20, 7]),
            (green, [29, 9]),
            (green, [30, 9])
        ]
    );
    assert_eq!(more((5, 1), &[(154, [20, 2])]), own);
    assert_eq!(more((5, 2), &[(154, [20, 2])]), own);
    let towns = more((5, 3), &[(57, [20, 1]), (154, [20, 2])]);
    assert_eq!(towns[1], (Colour::Owner(67), [20, 1]));
    assert_eq!(towns.len(), 4);
}

#[test]
fn a_hero_and_a_boat_hide_the_object_beneath() {
    // D-99: the tile's class is the hero's or the boat's.
    let mut map = sighted();
    map.1.heroes = vec![hero(3, 1, 0), hero(20, 3, 5), hero(25, 25, 6)];
    map.1.boats = vec![LiveBoat {
        at: Pos { x: 3, y: 4, z: 0 },
        kind: 0,
        facing: Facing::Right,
    }];
    let on = |spell| {
        let p = picture(&map, None, spell, (0, 0, 0)).unwrap();
        (symbols(&p, SMALL), owned(&p, 36))
    };
    let (seen, _) = on(None);
    assert_eq!(seen[0], (1, [3, 1]));
    assert!(!seen.iter().any(|(_, at)| *at == [3, 4]));
    // View Earth's mine under the hero not shown, View Air's hero shown there, on the minimap too.
    let (seen, mapped) = on(Some((3, 2)));
    assert!(!seen.iter().any(|(_, at)| *at == [20, 3]));
    assert!(!mapped.iter().any(|(_, at)| *at == [20, 3]));
    let (seen, mapped) = on(Some((5, 2)));
    assert!(seen.contains(&(96, [20, 3])) && seen.contains(&(115, [25, 25])));
    assert!(mapped.contains(&(Colour::Owner(69), [20, 3])));
    assert!(mapped.contains(&(Colour::Owner(70), [25, 25])));
}

#[test]
fn without_the_quirk_a_hero_stands_over_the_object_beneath() {
    // MCL-Q249 (b): a town's explored entrance under a hero of Red's, a mine's unexplored one under
    // Tan's; a boat still hides what it lies on, a hero on open ground stands alone.
    let mut map = sighted();
    map.1.heroes = vec![hero(3, 1, 0), hero(20, 3, 5), hero(25, 25, 6)];
    map.1.boats = vec![LiveBoat {
        at: Pos { x: 3, y: 4, z: 0 },
        kind: 0,
        facing: Facing::Right,
    }];
    let on = |spell, beneath| {
        let p = picture_of(&map, (None, beneath), spell, (0, 0, 0)).unwrap();
        (symbols(&p, SMALL), owned(&p, 36))
    };
    let at = |shown: &[(u32, [i32; 2])], tile| -> Vec<u32> {
        let here = shown.iter().filter(|(_, at)| *at == tile);
        here.map(|(frame, _)| *frame).collect()
    };
    let ((faithful, mapped), (fixed, same)) = (on(None, false), on(None, true));
    assert_eq!(at(&faithful, [3, 1]), [1]);
    let seen = at(&fixed, [3, 1]);
    assert_eq!((seen.len(), seen[1]), (2, 1), "{seen:?}");
    assert!(at(&fixed, [3, 4]).is_empty());
    assert_eq!(mapped, same);
    // Unexplored: each by its own spell alone.
    let earth = on(Some((3, 2)), true).0;
    assert_eq!(at(&earth, [20, 3]).len(), 1);
    let air = on(Some((5, 2)), true).0;
    assert_eq!(at(&air, [20, 3]), [96]);
    assert_eq!(at(&air, [25, 25]), [115]);
}

#[test]
fn the_tiles_pass_by_pass_the_unexplored_ones_at_expert_view_earth_alone() {
    let mut map = sighted();
    let at = |x: i32, y: i32| [SMALL[0] + 11 * x, SMALL[1] + 11 * y];
    for (x, y) in [(5, 0), (22, 0)] {
        let tile = &mut map.0.tiles[y * 36 + x];
        tile.river = Some(piece(1, 2));
        tile.road = Some(piece(1, 3));
    }
    map.1.heroes = vec![hero(3, 5, 0), hero(20, 5, 1)];
    let names = |defs: &[&str]| vec![defs.iter().map(ToString::to_string).collect::<Vec<_>>()];
    let plain = picture(&map, None, None, (0, 0, 0)).unwrap();
    // The terrain, the river, the road; none of the unexplored.
    let ground = drawn_at(&plain, at(5, 0));
    assert_eq!(ground.len(), 3);
    assert_eq!(ground[0], names(&["grastl.def"])[0]);
    assert_eq!(drawn_at(&plain, at(22, 0)), Vec::<Vec<String>>::new());
    // A road lies in its own tile, not 16 pixels lower.
    let road = plain.tiles.cells.iter().filter(|c| c.at == at(5, 0)).nth(2);
    let road = &plain.tiles.scene.draws[road.unwrap().pieces.clone()][0];
    assert!(
        matches!(
            road,
            Draw::Piece {
                y: 8,
                clip: [8, 8, 40, 40],
                ..
            }
        ),
        "{road:?}"
    );
    // The flat mine plain, before the bodies; the tree and the hero before it on its row.
    assert_eq!(drawn_at(&plain, at(3, 3))[1], names(&["t2.def"])[0]);
    let bodies = drawn_at(&plain, at(3, 5));
    assert_eq!(bodies.len(), 2);
    assert_eq!(bodies[1].len(), 3);
    assert!(bodies[1].contains(&"t4.def".to_string()));
    // Expert View Earth: the ground, the flat mine and the tree alone, no hero, no pile.
    let expert = picture(&map, None, Some((3, 3)), (0, 0, 0)).unwrap();
    assert_eq!(drawn_at(&expert, at(22, 0)).len(), 3);
    assert_eq!(drawn_at(&expert, at(20, 3))[1], names(&["t12.def"])[0]);
    assert_eq!(drawn_at(&expert, at(20, 4)).len(), 1);
    assert_eq!(drawn_at(&expert, at(20, 5))[1], names(&["t14.def"])[0]);
    // The passes one after another over the whole part, a small tile's lines the zoom's.
    let first: Vec<_> = expert.tiles.cells[..3].iter().map(|c| c.at).collect();
    assert_eq!(first, [at(0, 0), at(1, 0), at(2, 0)]);
    assert_eq!(expert.tiles.lines.len(), 11);
    assert_eq!(
        (expert.tiles.area, expert.tiles.corner),
        ([8, 8, 600, 552], [8, 8])
    );
    assert!(expert.names().contains("VWSYMBOL.DEF") && expert.names().contains("T12.DEF"));
}

#[test]
fn a_hero_stands_on_a_tile_without_an_object() {
    let mut map = map(36, 1, &[]);
    map.1.heroes = vec![hero(4, 4, 0)];
    let p = picture(&map, None, None, (0, 0, 0)).unwrap();
    // The hero's 96 x 64 reaches its tile's neighbours and the row above.
    for (x, y) in [(3, 3), (4, 3), (5, 3), (3, 4), (4, 4), (5, 4)] {
        let cells = drawn_at(&p, [SMALL[0] + 11 * x, SMALL[1] + 11 * y]);
        assert_eq!((cells.len(), cells[1].len()), (2, 2), "{x}, {y}");
    }
}

#[test]
fn a_flat_piece_is_plain() {
    let gem = Draw::Gem {
        def: "gem.def".to_string(),
        frame: 0,
        x: 1,
        y: 2,
    };
    let mut same = gem.clone();
    cells::plain(&mut same);
    assert_eq!(same, gem);
}

#[test]
fn a_picture_refused() {
    let small = map(36, 1, &[]);
    assert_eq!(
        picture(&small, None, None, (0, 0, 1)),
        Err(SceneError::Level(1))
    );
    // A viewer past the eight.
    let mut ninth = map(36, 1, &[]);
    ninth.1.viewer = 8;
    assert_eq!(
        picture(&ninth, None, None, (0, 0, 0)),
        Err(SceneError::Viewer(8))
    );
    // A code the tables lack.
    let mut coded = map(36, 1, &[]);
    coded.0.tiles[2].river = Some(piece(9, 0));
    assert_eq!(
        picture(&coded, None, None, (0, 0, 0)),
        Err(SceneError::Code {
            layer: crate::art::Layer::River,
            code: 9,
            at: [2, 0]
        })
    );
    coded.1.explored = Explored::all(36, 1, false);
    assert!(picture(&coded, None, None, (0, 0, 0)).is_ok());
    assert!(picture(&coded, None, Some((3, 3)), (0, 0, 0)).is_err());
    // A hero's DEF without frames.
    let mut framed = map(36, 1, &[]);
    framed.1.heroes = vec![hero(4, 4, 0)];
    framed.2 = Shapes::default();
    assert!(matches!(
        picture(&framed, None, None, (0, 0, 0)),
        Err(SceneError::Frames(_))
    ));
}

fn wire(x: u16, y: u16, kind: SightKind, owner: Option<u8>) -> WorldSight {
    WorldSight {
        pos: WirePos { x, y, level: 0 },
        kind,
        owner,
    }
}

#[test]
fn what_the_engine_told_in_place_of_the_unexplored_map() {
    let mut map = map(
        36,
        1,
        &[(template(0, 79, 0, &[(0, 0)], &[(0, 0)]), (3, 3, 0))],
    );
    hide_from(&mut map.1, 18);
    let view = WorldView {
        sights: vec![
            wire(20, 1, SightKind::Pile { resource: 6 }, None),
            wire(21, 1, SightKind::Mine { resource: 0 }, Some(1)),
            wire(22, 1, SightKind::AbandonedMine, None),
            wire(23, 1, SightKind::Artifact, None),
            // Without ADV-QUIRK-88 a hero's tile holds the object's symbol too, then the hero's.
            wire(24, 1, SightKind::Town, None),
            wire(24, 1, SightKind::Hero, Some(2)),
            wire(300, 1, SightKind::Artifact, None),
            wire(1, 300, SightKind::Artifact, None),
        ],
        marks: [
            (20, 0, 0, Some(1)),
            (21, 1, 0, Some(1)),
            (22, 1, 0, None),
            (23, 1, 1, Some(3)),
            (24, 1, 0, Some(2)),
            (300, 1, 0, None),
        ]
        .map(|(x, y, level, owner)| WorldMark {
            pos: WirePos { x, y, level },
            owner,
        })
        .to_vec(),
        ..WorldView::default()
    };
    let told = Told {
        sights: told::sights(&view, &layout().world),
        marks: told::marks(&view),
        ground: None,
    };
    assert_eq!((told.sights.len(), told.marks.len()), (6, 5));
    let p = picture(&map, Some(&told), Some((3, 3)), (0, 0, 0)).unwrap();
    assert_eq!(
        symbols(&p, SMALL),
        [
            (170, [20, 1]),
            (24, [21, 1]),
            (164, [22, 1]),
            (154, [23, 1]),
            (152, [24, 1]),
            (39, [24, 1]),
            (164, [3, 3]),
        ]
    );
    // The minimap: the marks of its level in their owners' colours (a mine's back tile among them),
    // nothing of the symbols.
    assert_eq!(
        owned(&p, 36),
        [
            (Colour::Owner(65), [20, 0]),
            (Colour::Owner(65), [21, 1]),
            (Colour::Owner(63), [22, 1]),
            (Colour::Owner(66), [24, 1]),
        ]
    );
    // No ground told: nothing drawn there though the spell shows it.
    let hidden = [SMALL[0] + 11 * 20, SMALL[1]];
    assert!(drawn_at(&p, hidden).is_empty());
}

#[test]
fn the_ground_the_engine_told() {
    let mut map = map(36, 1, &[]);
    hide_from(&mut map.1, 18);
    let template = |def: &str, class: u32, priority: u8| TemplatePicture {
        def: def.to_string(),
        passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        visitable: [0; 6],
        class,
        subclass: 0,
        priority,
    };
    // Tiles 20 and 21 of the first row told: snow with a road, dirt; a tree on the first, an
    // object of a class no table lists as a decoration flat on the second.
    let mut tiles = vec![0; 22];
    (tiles[20], tiles[21]) = (1, 2);
    let mut view = WorldView {
        pictures: WorldPictures {
            palette: vec![
                TilePicture([3, 4, 0, 0, 2, 5, 0]),
                TilePicture([0, 6, 0, 0, 0, 0, 0]),
            ],
            tiles,
            templates: vec![template("tree.def", 199, 0), template("ground.def", 222, 1)],
            objects: vec![WorldObject(20, 0, 0, 0), WorldObject(21, 0, 0, 1)],
        },
        ..WorldView::default()
    };
    let ground = |view: &WorldView| {
        let told = told::art(view, (36, 1)).unwrap().unwrap();
        let mut shapes = Shapes::default();
        for t in &told.art.templates {
            let shape = Shape {
                width: 1,
                height: 1,
                colour: [0xff; 6],
                shadow: [0xff; 6],
                frames: 1,
            };
            shapes.insert(&t.def, shape);
        }
        Ground::new(told, shapes, (&tables(), &layout()), Bugs::Fixed)
    };
    let told = Told {
        ground: Some(ground(&view).unwrap()),
        ..Told::default()
    };
    let p = picture(&map, Some(&told), Some((3, 3)), (0, 0, 0)).unwrap();
    let at = |x: i32| [SMALL[0] + 11 * x, SMALL[1]];
    let first = drawn_at(&p, at(20));
    assert_eq!((first.len(), &first[2][0]), (3, &"tree.def".to_string()));
    assert_eq!(first[0], ["snowtl.def"]);
    let second = drawn_at(&p, at(21));
    assert_eq!(
        (second.len(), &second[1][0]),
        (2, &"ground.def".to_string())
    );
    assert!(drawn_at(&p, at(22)).is_empty());
    // Without the spell's ground nothing of it.
    let p = picture(&map, Some(&told), Some((3, 2)), (0, 0, 0)).unwrap();
    assert!(drawn_at(&p, at(20)).is_empty());
    // Off the map no tile is told.
    let g = told.ground.as_ref().unwrap();
    assert!(g.shows(20, 0, 0) && !g.shows(-1, 0, 0) && !g.shows(36, 0, 0) && !g.shows(0, 0, 1));
    assert!(told.sights_at(-1, 0, 0).is_empty() && told.sights_at(0, 0, 0).is_empty());
    // Refused: a template without a name, an object's not told, a terrain the tables lack.
    let art = |view: &WorldView| told::art(view, (36, 1));
    assert_eq!(art(&WorldView::default()), Ok(None));
    view.pictures.objects.push(WorldObject(3, 0, 0, 7));
    assert!(art(&view).is_err());
    view.pictures.objects.pop();
    view.pictures.palette[0].0[0] = 99;
    assert!(ground(&view).is_err());
    view.pictures.templates[0].def.clear();
    assert!(art(&view).is_err());
    // A level the ground lacks.
    let mut two = self::map(36, 2, &[]);
    two.1.explored = Explored::all(36, 2, false);
    assert_eq!(
        picture(&two, Some(&told), Some((3, 3)), (0, 0, 1)),
        Err(SceneError::Level(1))
    );
}

/// The window open over a map of `side` tiles and `levels` for Blue, over the view at (20, 10).
fn open(side: usize, levels: usize) -> Open {
    opened(side, levels, Bugs::Original)
}

/// [`open`] under `bugs`.
fn opened(side: usize, levels: usize, bugs: Bugs) -> Open {
    let (art, _, _) = map(side, levels, &[]);
    let texts = Catalogue::default();
    let view = ViewAt { x: 20, y: 10, z: 0 };
    Open::new(&layout(), &tables(), &art, (view, 1), &texts, bugs)
}

fn shown(open: &Open) -> [i32; 5] {
    let part = open.part();
    let ViewAt { x, y, z } = part.corner;
    [part.tiles[0], part.tiles[1], x, y, i32::from(z)]
}

#[test]
fn the_window_opens_around_the_view_s_middle() {
    let open = open(144, 2);
    // The tile (29, 18), 55 x 49 tiles.
    assert_eq!(shown(&open), [55, 49, 2, 0, 0]);
    assert_eq!(open.zoom().unwrap().button, 17);
    let draws = open.draws("players.pal");
    let frames: Vec<(&str, u32, [i32; 2])> = (draws.iter())
        .filter_map(|d| match d {
            ui::Draw::Button {
                def, frame, x, y, ..
            } => Some((def.as_str(), *frame, [*x, *y])),
            _ => None,
        })
        .collect();
    // The legend in the viewer's block, the zoom's button selected, the way down in the viewer's
    // colours, no way up.
    assert_eq!(frames[0], ("VWsymbol.def", 19, [612, 254]));
    assert_eq!(frames[18], ("VWsymbol.def", 37, [761, 498]));
    assert_eq!(
        frames[19..],
        [
            ("VWMag1.def", 0, [608, 218]),
            ("VWMag2.def", 3, [671, 218]),
            ("VWMag4.def", 0, [735, 218]),
            ("VWPuz.def", 0, [612, 538]),
            ("iam010.def", 0, [686, 538]),
            ("iOkay32.def", 0, [726, 538]),
        ]
    );
    let coloured =
        |d: &&ui::Draw| matches!(d, ui::Draw::Button { player: Some(p), .. } if p.player == 1);
    assert_eq!(draws.iter().filter(coloured).count(), 1);
    let texts = draws.iter().filter(|d| matches!(d, ui::Draw::Label { .. }));
    assert_eq!(texts.count(), TEXTS.len());
}

#[test]
fn the_zooms_the_level_and_the_puzzle_map() {
    let mut open = open(144, 2);
    let click = |open: &mut Open, at| {
        assert_eq!(open.press(at), Answer::Changed);
        open.release()
    };
    // The zooms keep the middle.
    assert_eq!(click(&mut open, [765, 234]), Answer::Drawn(Showing::All));
    assert_eq!(shown(&open), [38, 34, 10, 7, 0]);
    assert_eq!(click(&mut open, [638, 234]), Answer::Drawn(Showing::All));
    assert_eq!(shown(&open), [86, 77, 0, 0, 0]);
    // The other level, the corner kept; its button the way back.
    assert_eq!(click(&mut open, [702, 554]), Answer::Drawn(Showing::All));
    assert_eq!(shown(&open), [86, 77, 0, 0, 1]);
    assert_eq!(click(&mut open, [702, 554]), Answer::Drawn(Showing::All));
    assert_eq!(shown(&open), [86, 77, 0, 0, 0]);
    assert_eq!(click(&mut open, [645, 554]), Answer::Puzzle);
    assert_eq!(click(&mut open, [759, 554]), Answer::Closed);
    assert_eq!(open.sounds().len(), 6);
    assert!(open.sounds().is_empty());
    // A button let go elsewhere, or by the right button's release.
    assert_eq!(open.press([765, 234]), Answer::Changed);
    assert_eq!(open.moved([400, 300]), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.press([765, 234]), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Drawn(Showing::All));
    // Nothing to press on the map, the legend, or the panel; the mouse alone changes nothing.
    for at in [[300, 300], [620, 260], [700, 210]] {
        assert_eq!(open.press(at), Answer::Nothing);
        assert_eq!(open.moved(at), Answer::Nothing);
        assert_eq!(open.release(), Answer::Nothing);
    }
    // One level: no button for it.
    let mut one = self::open(144, 1);
    assert_eq!(one.press([702, 554]), Answer::Nothing);
}

#[test]
fn the_keys() {
    let mut open = open(144, 1);
    let mut key = |code: u8| {
        let down = open.key(code, "k");
        if down == Answer::Nothing {
            return down;
        }
        assert_eq!(down, Answer::Changed);
        assert_eq!(open.key_up("other"), Answer::Nothing);
        open.key_up("k")
    };
    let all = Answer::Drawn(Showing::All);
    // 1, 2, 4, P, Escape and Enter by their scan codes; another nothing.
    assert_eq!([2, 3, 5].map(&mut key), [all; 3]);
    assert_eq!(key(0x19), Answer::Puzzle);
    assert_eq!([1, 0x1C].map(&mut key), [Answer::Closed; 2]);
    assert_eq!(key(0x2F), Answer::Nothing);
}

#[test]
fn the_minimap_centres_the_part() {
    let mut open = open(144, 1);
    let area = Answer::Drawn(Showing::Area);
    // A pixel a tile on a 144 map: the tile less half the part, held inside the map.
    assert_eq!(open.press([630 + 60, 26 + 70]), area);
    assert_eq!(shown(&open), [55, 49, 33, 46, 0]);
    // Held: the moves centre it on, past the left and top the first tile, past the right and
    // bottom the last; no key meanwhile.
    assert_eq!(open.moved([700, 100]), area);
    assert_eq!(shown(&open), [55, 49, 43, 50, 0]);
    assert_eq!(open.key(2, "1"), Answer::Nothing);
    assert_eq!(open.moved([0, 0]), area);
    assert_eq!(shown(&open), [55, 49, 0, 0, 0]);
    assert_eq!(open.moved([799, 599]), area);
    assert_eq!(shown(&open), [55, 49, 89, 95, 0]);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.moved([700, 100]), Answer::Nothing);
    // Not while a button is held.
    assert_eq!(open.key(2, "1"), Answer::Changed);
    assert_eq!(open.press([700, 100]), Answer::Nothing);
    assert_eq!(open.key_up("1"), Answer::Drawn(Showing::All));
    // MCL-Q246: on a 36 map (4 pixels a tile) past the bottom is the middle, not the last row.
    let mut small = self::open(36, 1);
    // Shown whole at the zoom it opens at: no scroll.
    assert_eq!(small.press([700, 100]), Answer::Nothing);
    small.key(5, "4");
    small.key_up("4");
    assert_eq!(small.press([700, 26 + 143]), area);
    assert_eq!(shown(&small), [36, 34, 0, 2, 0]);
    assert_eq!(small.moved([700, 26 + 144]), area);
    assert_eq!(shown(&small), [36, 34, 0, 0, 0]);
    // The last row's in the client's profile.
    let mut small = opened(36, 1, Bugs::Fixed);
    small.key(5, "4");
    small.key_up("4");
    assert_eq!(small.press([700, 26 + 60]), area);
    assert_eq!(shown(&small), [36, 34, 0, 0, 0]);
    assert_eq!(small.moved([700, 26 + 144]), area);
    assert_eq!(shown(&small), [36, 34, 0, 2, 0]);
}

/// A batch of one-colour DEFs of 32 x 32 (the symbols' of two pixels) for a canvas.
fn batch(names: &alloc::collections::BTreeSet<String>) -> Batch {
    let mut palette = Palette([Rgb::default(); 256]);
    for (i, c) in palette.0.iter_mut().enumerate() {
        c.b = u8::try_from(i & 31).unwrap() << 3;
    }
    let mut batch = Batch::default();
    for (i, name) in names.iter().enumerate() {
        let shade = u8::try_from(10 + i % 20).unwrap();
        let frame = if name == "VWSYMBOL.DEF" {
            raw_frame(32, 32, &[31; 1024])
        } else {
            raw_frame(32, 32, &[shade; 1024])
        };
        if name.ends_with(".DEF") {
            batch.add(name, &def(&palette, &vec![frame; 171])).unwrap();
        } else {
            batch
                .add(name, &build::pal(&palette, &[0; 256], 0, &[]))
                .unwrap();
        }
    }
    batch
}

#[test]
fn the_canvas_shows_the_area_alone_at_the_minimap_s_scroll() {
    // A pile on the map's row 47: its symbol 10 pixels above its tile, its clip from the screen's
    // top, so it reaches above the area when its tile is the first shown (MCL-Q245).
    let pile = template(0, 79, 0, &[(0, 0)], &[(0, 0)]);
    let map = map(144, 1, &[(pile, (20, 47, 0))]);
    let (tables, layout) = (tables(), layout());
    let index = indexes(&map.0, &map.1, &map.2);
    let source = Source {
        art: &map.0,
        live: &map.1,
        shapes: &map.2,
        index: &index,
        tables: &tables,
        layout: &layout,
        told: None,
        beneath: false,
        bugs: Bugs::Original,
    };
    let zoom = &layout.world.zooms[1];
    let at = |y: i32| {
        let part = Part::around(&layout.world, zoom, 144, ViewAt { x: 30, y, z: 0 });
        source.picture(&part, zoom, Reveals::default()).unwrap()
    };
    let (first, second) = (at(71), at(90));
    let batch = batch(&first.names());
    let mut under = Screen::new(800, 600, FORMAT).unwrap();
    under.fill(5);
    let minimap = minimap_area(&layout);
    assert_eq!(minimap, [630, 26, 774, 170]);
    let mut canvas = Canvas::new(&under);
    let above = |canvas: &Canvas| canvas.screen().pixel(1 + 11 * 18, 4);
    assert_eq!(above(&canvas), Some(5));
    // Shown by the area alone, what lies above it is not.
    canvas
        .draw(&first, &batch, (Showing::Area, minimap))
        .unwrap();
    assert_eq!(above(&canvas), Some(5));
    assert_ne!(canvas.screen().pixel(300, 300), Some(5));
    assert_ne!(canvas.screen().pixel(700, 100), Some(5));
    // The next whole showing shows it, though the part no longer holds the pile.
    canvas
        .draw(&second, &batch, (Showing::All, minimap))
        .unwrap();
    assert_eq!(above(&canvas), Some(31));
    assert_eq!(canvas.screen().pixel(700, 4), Some(5));
    // An asset missing.
    let none = canvas.draw(&first, &Batch::default(), (Showing::All, minimap));
    assert!(matches!(none, Err(ComposeError::Missing(_))));
    let ground = self::batch(&batch::names(&first.tiles.scene));
    let none = canvas.draw(&first, &ground, (Showing::All, minimap));
    assert!(matches!(none, Err(ComposeError::Missing(_))));
}

#[test]
fn the_live_part_the_window_stands_on() {
    let (_, mut live, _) = map(36, 1, &[]);
    live.heroes = vec![hero(4, 4, 0)];
    live.moment = Moment {
        frames: 7,
        ..Moment::default()
    };
    live.walking.lifted = Some(crate::live::Lifted {
        hero: 0,
        group: 0,
        frame: 0,
    });
    live.objects = vec![LiveObject {
        standing: true,
        drawn: None,
        owner: None,
        phase: 0,
    }];
    let stood = standing(&live);
    assert_eq!(stood.walking, crate::live::Walking::default());
    assert_eq!((&stood.heroes, stood.moment), (&live.heroes, live.moment));
}
