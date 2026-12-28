//! The view of the world hosted (E24 M6 T6g): on the installation's archives (skipped without
//! them), over a map of grass with two heroes.
use std::collections::BTreeMap;

use h3_map::Limits;
use h3_map_view::compose::FORMAT;
use h3_map_view::situation::Situation;
use h3_protocol::wire::game::{Pos, SightKind, WorldSight};
use h3_ui::message::{Style, layout as laid};

use super::*;

const PLAIN: &str = "size = 72\nterrain = \"grass\"\n\
    heroes = [{ at = [34, 34] }, { at = [70, 1], owner = 1 }]\nview = [0, 0, 0]\n";

/// The map of [`PLAIN`] as the painter keeps it, everything explored but its east half.
pub(crate) fn kept(archives: &[LodArchive<'_>], tables: &Tables, layout: &AdventureLayout) -> Kept {
    let (map, extras) = Situation::parse(PLAIN)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = h3_map::writer::write_with(&map, &extras).unwrap();
    let raw = h3_map::parse(&bytes, &Limits::default()).unwrap();
    let art = MapArt::from_raw(&raw).unwrap();
    let mut live = Live::at_start(Some(&raw), &art, 0, &tables.map.towns);
    for (x, y) in (36..72).flat_map(|x| (0..72).map(move |y| (x, y))) {
        live.explored.set(x, y, 0, false);
    }
    let mut shapes = Shapes::default();
    let defs: Vec<String> = (tables.map.heroes.defs().into_iter())
        .map(|(def, _)| def)
        .collect();
    files::load_frames(archives, &defs, &mut shapes).unwrap();
    let index = TileIndex::build(&art, &live, tables, layout, &shapes, 0, Bugs::Original).unwrap();
    Kept {
        art,
        live,
        shapes,
        index: vec![index],
        batch: Batch::default(),
    }
}

fn click([x, y]: [i32; 2]) -> [Input; 2] {
    [true, false].map(|down| Input::Event(Event::Click { down, at: (x, y) }, None))
}

fn key(k: Key) -> [Input; 2] {
    [
        Input::Event(Event::Key(k), None),
        Input::Event(Event::KeyUp(k), None),
    ]
}

#[test]
fn the_window_over_a_map() {
    let install = files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let dir = files::default_map();
    let (layout, mut tables) = (
        files::load_layout(&dir).unwrap(),
        files::load_tables(&dir).unwrap(),
    );
    let lods = files::read_archives(&install).unwrap();
    let archives = files::parse_archives(&lods).unwrap();
    let catalogue = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    tables.texts = catalogue;
    let kept = kept(&archives, &tables, &layout);
    let mut fonts = Batch::default();
    for name in [&layout.message.font, &layout.message.caption_font] {
        decode(&mut fonts, &archives, name).unwrap();
    }
    let font = |name: &str| fonts.font(&name.to_ascii_uppercase()).unwrap();
    let message = &layout.message;
    let puzzle = laid(
        message,
        (font(&message.font), font(&message.caption_font)),
        "a puzzle",
        Style::Ok,
        None,
        (0, Bugs::Original),
    );
    let cast = Cast {
        spell: 5,
        mastery: 1,
        view: WorldView {
            sights: vec![WorldSight {
                pos: Pos {
                    x: 50,
                    y: 30,
                    level: 0,
                },
                kind: SightKind::Artifact,
                owner: None,
            }],
            ..WorldView::default()
        },
    };
    let under = Screen::new(800, 600, FORMAT).unwrap();
    let open = |cast: Option<&Cast>| {
        let fixed = Fixed {
            layout: &layout,
            archives: &archives,
            tables: &tables,
            puzzle: Some(&puzzle),
            bugs: Bugs::Original,
        };
        let view = ViewAt { x: 20, y: 20, z: 0 };
        World::open(fixed, kept.clone(), (cast, false), (view, &under), 1000).unwrap()
    };
    let drawn = |hosted: &mut World<'_>| {
        let mut screen = Screen::new(800, 600, FORMAT).unwrap();
        hosted.draw(&mut screen).unwrap();
        screen
    };
    // The spell's artifact where the plain view shows nothing.
    let (mut hosted, mut plain) = (open(Some(&cast)), open(None));
    assert!(hosted.changed && hosted.boxed.is_none());
    let first = drawn(&mut hosted);
    assert!(!hosted.changed);
    assert!(first != drawn(&mut plain));
    // x4 by its button and x1 by its key: the part each shows, told.
    let report = |hosted: &mut World<'_>| -> Vec<String> { hosted.lines.drain(..).collect() };
    let sounds = |hosted: &mut World<'_>| hosted.heard.drain(..).count();
    let zoom = |hosted: &mut World<'_>, inputs: [Input; 2]| {
        for input in inputs {
            hosted.input(&input, 1200);
        }
        report(hosted)
    };
    let wide = zoom(&mut hosted, key(Key::Digit1));
    assert_eq!(wide.len(), 1, "{wide:?}");
    assert!(wide[0].starts_with("the view of the world shows 72 x 72 tiles from (0, 0, 0)"));
    // A button's sample at its down, by the key as by the mouse.
    assert_eq!(sounds(&mut hosted), 1);
    let near = zoom(&mut hosted, click([740, 223]));
    assert_eq!(near.len(), 1, "{near:?}");
    assert!(near[0].starts_with("the view of the world shows 38 x 34 tiles from ("));
    assert_eq!(sounds(&mut hosted), 1);
    assert!(first != drawn(&mut hosted));
    // The puzzle map's notice over it, which takes the keys, then the close at the key's release.
    for input in key(Key::P) {
        hosted.input(&input, 1300);
    }
    assert!(hosted.boxed.is_some());
    assert_eq!(
        report(&mut hosted),
        ["the puzzle map is not built, its notice"]
    );
    for input in key(Key::Return) {
        hosted.input(&input, 1400);
    }
    assert!(hosted.boxed.is_none() && hosted.closed.is_none());
    let [down, up] = key(Key::Escape);
    hosted.input(&down, 1500);
    assert!(hosted.closed.is_none());
    hosted.input(&up, 1510);
    assert_eq!(hosted.closed, Some(Closed::Return));
    assert_eq!(report(&mut hosted), ["the view of the world closed"]);
    hosted.input(&down, 1520);
    assert!(hosted.lines.is_empty());
    // A ground whose object's template was not told is refused.
    let mut wrong = cast.clone();
    wrong.view.pictures.tiles = vec![0];
    wrong.view.pictures.objects = vec![h3_protocol::wire::game::WorldObject(0, 0, 0, 9)];
    let fixed = Fixed {
        layout: &layout,
        archives: &archives,
        tables: &tables,
        puzzle: None,
        bugs: Bugs::Original,
    };
    assert!(
        World::open(
            fixed,
            kept.clone(),
            (Some(&wrong), false),
            (ViewAt::default(), &under),
            0
        )
        .is_err()
    );
}
