//! The puzzle map (E24 L8, design-last §9.82): the layout's rules, what the uncovered pieces lay
//! open on a small map, the pieces' order and pictures, the window's two pictures and their
//! dissolve, its OK.

use super::*;
use alloc::string::ToString;
use alloc::vec;

use h3_assets::build;
use h3_assets::fnt::{Font, Glyph};
use h3_assets::palette::{Palette, Rgb};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    PuzzleEdge, PuzzleObject, PuzzlePictures, TemplatePicture, TilePicture,
};

use crate::batch::tests::{def, raw_frame};
use crate::compose::FORMAT;
use crate::objects::Shape;
use crate::scene::Pass;
use crate::tables;

fn tables() -> Tables {
    let text = include_str!("../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base").unwrap()
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../../map/layouts/adventure.toml")).unwrap()
}

/// Two pieces over the view's first six tiles of its first two rows: piece 1 the first in order.
fn record() -> h3_towns::Puzzle {
    let piece = |x| h3_towns::PuzzlePiece {
        x,
        y: 0,
        width: 96,
        height: 64,
    };
    h3_towns::Puzzle {
        order: vec![1, 0],
        pieces: vec![piece(0), piece(96)],
        covers: Vec::new(),
        touches: Vec::new(),
    }
}

fn template(def: &str, class: u32) -> TemplatePicture {
    TemplatePicture {
        def: def.to_string(),
        passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        visitable: [0; 6],
        class,
        subclass: 0,
        priority: 0,
    }
}

/// A view of 6 × 2 with piece 0 uncovered (`pieces` its bits): grass on its first tile, snow on the
/// second, the third off the map, a tree on the first and one anchored past the view.
fn puzzle(pieces: u64) -> Puzzle {
    Puzzle {
        obelisks: 2,
        visited: 1,
        faction: 0,
        pieces: WireU64(pieces),
        columns: 6,
        tiles: vec![0; 12],
        pictures: PuzzlePictures {
            palette: vec![
                TilePicture([2, 0, 0, 0, 0, 0, 0]),
                TilePicture([3, 0, 0, 0, 0, 0, 0]),
            ],
            tiles: vec![1, 2],
            edges: vec![PuzzleEdge(2, 24)],
            templates: vec![template("tree.def", 199)],
            objects: vec![PuzzleObject(0, 0, 0), PuzzleObject(8, 0, 0)],
        },
    }
}

fn shapes(told: &ToldArt) -> Shapes {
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
    shapes
}

fn facts(puzzle: &Puzzle) -> Result<Facts, String> {
    let told = art(puzzle).unwrap().map(|told| {
        let shapes = shapes(&told);
        (told, shapes)
    });
    let known = (&tables(), &layout());
    Facts::new(puzzle, ("base:castle", &record()), told, known, Bugs::Fixed)
}

fn window() -> Open {
    let texts = Catalogue::default();
    Open::new(&layout().puzzle, &texts, 2, Bugs::Fixed)
}

fn picture(facts: &Facts) -> Picture {
    let known = (&tables(), &layout());
    Picture::new(facts, &window(), known, (2, Moment::default()), Bugs::Fixed).unwrap()
}

/// The pieces' numbers a scene draws, in order.
fn drawn(scene: &Scene) -> Vec<String> {
    let mut names = Vec::new();
    for draw in &scene.draws {
        if let Draw::Dialog(ui::Draw::Picture { picture, .. }) = draw
            && picture.starts_with("puzcas")
        {
            names.push(picture.clone());
        }
    }
    names
}

#[test]
fn the_layout_s_rules() {
    let good = layout().puzzle;
    assert_eq!(good.check(), Ok(()));
    let bad = |change: fn(&mut PuzzleLayout)| {
        let mut layout = good.clone();
        change(&mut layout);
        layout.check().unwrap_err()
    };
    assert!(bad(|l| l.step_ms = 0).contains("a step") || bad(|l| l.step_ms = 0).contains("step"));
    assert!(bad(|l| l.area[2] = l.area[0]).contains("area"));
    assert!(bad(|l| l.area[3] = l.area[1]).contains("area"));
    assert_eq!(
        good.picture("ab:conflux", 7).as_deref(),
        Some("puzele07.pcx")
    );
    assert_eq!(good.picture("hota:cove", 7), None);
    assert_eq!(good.pieces.len(), 9);
}

#[test]
fn what_the_pieces_lay_open_is_a_small_map() {
    // The margin, the view's six columns by two rows, and the object past them: 7 + 9 a side.
    let told = art(&puzzle(1)).unwrap().unwrap();
    assert_eq!((told.art.size, told.art.levels), (16, 1));
    let facts = facts(&puzzle(1)).unwrap();
    let ground = facts.ground.as_ref().unwrap();
    let [x, y] = MARGIN.map(i32::from);
    assert!(ground.shows(x, y) && ground.shows(x + 1, y));
    assert!(!ground.shows(x + 2, y) && !ground.shows(x, y + 1));
    assert!(!ground.shows(x - 1, y) && !ground.shows(-1, 0) && !ground.shows(0, 16));
    assert_eq!((ground.edge(x + 2, y), ground.edge(x, y)), (Some(24), None));
    // Without a map, or without its pictures: the pieces alone.
    let mut none = puzzle(1);
    none.tiles.clear();
    assert!(art(&none).unwrap().is_none());
    let mut none = puzzle(1);
    none.pictures = PuzzlePictures::default();
    assert!(art(&none).unwrap().is_none());
    assert!(!self::facts(&none).unwrap().opens());
    // Edges alone are drawn.
    let mut edge = puzzle(1);
    edge.pictures.tiles.clear();
    edge.pictures.objects.clear();
    assert!(self::facts(&edge).unwrap().opens());
    // What does not draw is told.
    let mut bad = puzzle(1);
    bad.pictures.objects = vec![PuzzleObject(0, 0, 9)];
    assert!(art(&bad).is_err());
    // An object nothing of which can stand in the view (six columns by two rows, a picture's reach
    // of 7 by 5 past them) is refused before the small map is made: the session's place that it
    // could not write would make one of 65,536 a side.
    for (column, row, refused) in [
        (12, 6, false),
        (13, 0, true),
        (0, 7, true),
        (u16::MAX, u16::MAX, true),
    ] {
        let mut far = puzzle(1);
        far.pictures.objects = vec![PuzzleObject(0, 0, 0), PuzzleObject(column, row, 0)];
        assert_eq!(
            art(&far).err(),
            refused.then_some(ArtError::Anchor(1)),
            "({column}, {row})"
        );
    }
}

#[test]
fn what_stands_at_the_view_s_edge_is_ordered_by_its_cells_beyond_it_too() {
    // Two on the view's first tile at one layer, the first of them higher left of the view (its
    // second column blocked from the anchor's row up): the original draws it over the second.
    let mut puzzle = puzzle(1);
    let mut high = template("high.def", 137);
    high.passable = [0xff, 0xff, 0xff, 0xff, 0x3f, 0xbf];
    let mut low = template("low.def", 137);
    low.passable = [0xff; 6];
    puzzle.pictures.templates = vec![high, low];
    puzzle.pictures.objects = vec![PuzzleObject(0, 1, 0), PuzzleObject(0, 0, 1)];
    let told = art(&puzzle).unwrap().unwrap();
    let mut shapes = Shapes::default();
    for (def, height) in [("high.def", 2), ("low.def", 1)] {
        let shape = Shape {
            width: 2,
            height,
            colour: [0xff; 6],
            shadow: [0; 6],
            frames: 9,
        };
        shapes.insert(def, shape);
    }
    let known = (&tables(), &layout());
    let of = ("base:castle", &record());
    let mut facts = Facts::new(&puzzle, of, Some((told, shapes)), known, Bugs::Fixed).unwrap();
    let bodies = |facts: &Facts| -> Vec<(String, u32)> {
        let shown = picture(facts);
        let draws = shown.opened.as_ref().unwrap()[0].draws.iter();
        draws
            .filter_map(|d| match d {
                Draw::Piece {
                    def,
                    frame,
                    pass: Pass::Body,
                    ..
                } => Some((def.clone(), *frame)),
                _ => None,
            })
            .collect()
    };
    let named = |high: u32| vec![("low.def".to_string(), 0), ("high.def".to_string(), high)];
    assert_eq!(bodies(&facts), named(0));
    // A recording's phases by the objects' places in the view; what is not known stays.
    facts.phases(|at, def| (at == [0, 1] && def == "high.def").then_some(7));
    assert_eq!(bodies(&facts), named(7));
}

#[test]
fn a_faction_or_a_terrain_it_does_not_know_is_told() {
    let known = (&tables(), &layout());
    let none = Facts::new(&puzzle(1), ("x:y", &record()), None, known, Bugs::Fixed);
    assert!(none.unwrap_err().contains("x:y"));
    let mut strange = puzzle(1);
    strange.pictures.palette[0] = TilePicture([77, 0, 0, 0, 0, 0, 0]);
    let facts = facts(&strange);
    let drawn = facts.map(|f| {
        let moment = (2, Moment::default());
        Picture::new(&f, &window(), known, moment, Bugs::Fixed).map(|_| ())
    });
    assert!(!matches!(drawn, Ok(Ok(()))));
    // One the tables lack once more as the view is drawn.
    let mut late = self::facts(&puzzle(1)).unwrap();
    let ground = late.ground.as_mut().unwrap();
    let first = usize::from(MARGIN[1]) * ground.art.size + usize::from(MARGIN[0]);
    ground.art.tiles[first].terrain.code = 77;
    let moment = (2, Moment::default());
    assert!(Picture::new(&late, &window(), known, moment, Bugs::Fixed).is_err());
}

#[test]
fn the_pieces_are_drawn_in_their_ranks_order_the_uncovered_ones_gone() {
    let facts = facts(&puzzle(1)).unwrap();
    let places: Vec<_> = facts.pieces.iter().map(|p| (p.at, p.uncovered)).collect();
    assert_eq!(places, [([104, 8], false), ([8, 8], true)]);
    let shown = picture(&facts);
    assert_eq!(drawn(&shown.covered), ["puzcas01.pcx", "puzcas00.pcx"]);
    let [view, over] = shown.opened.as_ref().unwrap();
    assert_eq!(drawn(over), ["puzcas01.pcx"]);
    let count = |pass: Pass| {
        let of = |d: &&Draw| matches!(d, Draw::Piece { pass: p, .. } if *p == pass);
        view.draws.iter().filter(of).count()
    };
    assert_eq!((count(Pass::Edge), count(Pass::Path)), (1, 0));
    assert_eq!(count(Pass::Terrain), 2);
    // The original's mark, a recording's alone: at 32 times its place, 8 pixels above its tile.
    let marked = Facts {
        mark: Some([1, 0]),
        ..facts.clone()
    };
    let marked = picture(&marked);
    let [view, _] = marked.opened.as_ref().unwrap();
    assert!(view.draws.iter().any(|d| matches!(
        d,
        Draw::Piece {
            pass: Pass::Path,
            x: 32,
            y: 0,
            ..
        }
    )));
    let names = shown.names();
    for name in [
        "PUZZLE.PCX",
        "PUZCAS00.PCX",
        "PUZCAS01.PCX",
        "TREE.DEF",
        "EDG.DEF",
    ] {
        assert!(names.contains(name), "{name}");
    }
    // None uncovered: nothing opens.
    let closed = self::facts(&puzzle(0)).unwrap();
    assert!(!closed.opens() && picture(&closed).opened.is_none());
}

/// Every picture `names` names, one colour each: a piece's 13, the rest 20.
fn batch(names: &BTreeSet<String>) -> Batch {
    let mut palette = Palette([Rgb::default(); 256]);
    for (i, c) in palette.0.iter_mut().enumerate() {
        let v = u8::try_from(i & 31).unwrap() << 3;
        (c.r, c.g, c.b) = (v, v / 2, 0);
    }
    let mut batch = Batch::default();
    for name in names {
        if name.ends_with(".DEF") {
            let frames = vec![raw_frame(32, 32, &[20; 1024]); 171];
            batch.add(name, &def(&palette, &frames)).unwrap();
        } else if name.ends_with(".PCX") {
            let (w, h, colour) = match name.as_str() {
                "PUZZLE.PCX" => (800, 600, 9),
                n if n.starts_with("PUZCAS") => (96, 64, 13),
                _ => (8, 8, 20),
            };
            let mut pixels = vec![colour; usize::try_from(w * h).unwrap()];
            // The window's background is open where the view is.
            if name == "PUZZLE.PCX" {
                for row in pixels.chunks_mut(800).take(552).skip(8) {
                    row[8..600].fill(0);
                }
            }
            batch
                .add(name, &build::pcx_indexed(w, h, &pixels, &palette))
                .unwrap();
        } else if name.ends_with(".FNT") {
            let glyph = Glyph {
                left: 0,
                width: 8,
                right: 0,
                pixels: vec![0; 8 * 16],
            };
            let font = Font {
                height: 16,
                y_offset: 0,
                glyphs: vec![glyph; 256],
            };
            batch.add(name, &build::fnt(&font)).unwrap();
        } else {
            batch
                .add(name, &build::pal(&palette, &[0; 256], 0, &[]))
                .unwrap();
        }
    }
    batch
}

#[test]
fn the_uncovered_pieces_dissolve_off_the_grey_map() {
    let layout = layout();
    let look = &layout.puzzle;
    let mut under = Screen::new(800, 600, FORMAT).unwrap();
    under.fill(5);
    let shown = picture(&facts(&puzzle(1)).unwrap());
    let batch = batch(&shown.names());
    let canvas = Canvas::new(&under, &shown, &batch, look).unwrap();
    assert!(canvas.dissolves());
    let (first, last) = (canvas.screen(0), canvas.screen(STEPS));
    // The adventure screen's resource bar stays, the pieces over the dialog at first.
    assert_eq!(first.pixel(10, 580), Some(5));
    let (gone, still) = ((8 + 40, 8 + 5), (104 + 40, 8 + 5));
    let at = |s: &Screen, (x, y)| s.pixel(x, y);
    assert_eq!(at(&first, gone), at(&first, still));
    assert_ne!(at(&first, gone), first.pixel(300, 300));
    // The uncovered one gone at the end, the map grey under it: its channels alike.
    assert_eq!(at(&last, still), at(&first, still));
    let map = at(&last, gone).unwrap();
    assert_ne!(Some(map), at(&first, gone));
    let grey = last.format().unpack(map);
    assert!(
        grey.r.abs_diff(grey.b) <= 12 && grey.r.abs_diff(grey.g) <= 12,
        "{grey:?}"
    );
    // The gems' rims beside the view: over the background as the window opens, under it once its
    // items are drawn again; within the view the gem stays.
    assert_eq!(first.pixel(7, 20), first.pixel(20, 20));
    assert_eq!(last.pixel(7, 20), last.pixel(300, 4));
    assert_eq!(last.pixel(20, 20), first.pixel(20, 20));
    assert_ne!(last.pixel(7, 20), last.pixel(20, 20));
    // Between, neither; past the last step the last.
    let mid = canvas.screen(4);
    assert!(at(&mid, gone) != Some(map) && at(&mid, gone) != at(&first, gone));
    assert_eq!(canvas.screen(200).pixels(), last.pixels());
    // Nothing uncovered: one picture at every step.
    let closed = picture(&facts(&puzzle(0)).unwrap());
    let canvas = Canvas::new(&under, &closed, &batch, look).unwrap();
    assert!(!canvas.dissolves());
    assert_eq!(canvas.screen(0).pixels(), canvas.screen(3).pixels());
    assert_eq!(canvas.screen(0).pixel(7, 20), last.pixel(7, 20));
    // An asset missing, of either picture or over the map.
    let without = |name: &str| {
        let mut names = shown.names();
        names.remove(name);
        Canvas::new(&under, &shown, &self::batch(&names), look).is_err()
    };
    assert!(without("PUZZLE.PCX") && without("TREE.DEF"));
    let none = Draw::Dialog(ui::Draw::Picture {
        picture: "NONE.PCX".to_string(),
        x: 0,
        y: 0,
        player: None,
        size: None,
    });
    let mut lone = shown.clone();
    if let Some([_, over]) = &mut lone.opened {
        over.draws.push(none.clone());
    }
    assert!(Canvas::new(&under, &lone, &batch, look).is_err());
    let mut lone = shown.clone();
    lone.items.draws.push(none);
    assert!(Canvas::new(&under, &lone, &batch, look).is_err());
}

#[test]
fn ok_closes_it() {
    let ok = [680, 545];
    let mut w = window();
    assert_eq!(w.moved(ok), Answer::Nothing);
    assert_eq!(w.press([300, 300]), Answer::Nothing);
    assert_eq!(w.press(ok), Answer::Changed);
    assert_eq!(w.sounds(), ["button.wav"]);
    assert_eq!(w.moved([0, 0]), Answer::Changed);
    assert_eq!(w.release(), Answer::Changed);
    assert_eq!(w.press(ok), Answer::Changed);
    assert_eq!(w.release(), Answer::Closed);
    // The right button's release as the left's; the keys.
    let mut w = window();
    assert_eq!(w.right_release(), Answer::Nothing);
    assert_eq!(w.press(ok), Answer::Changed);
    assert_eq!(w.right_release(), Answer::Closed);
    for code in [RETURN, ESCAPE] {
        let mut w = window();
        assert_eq!(w.key(code, "K"), Answer::Changed);
        assert_eq!(w.key_up("K"), Answer::Closed);
    }
    assert_eq!(window().key(0x19, "P"), Answer::Nothing);
    // Its items in the viewer's colours, OK's alone over the picture.
    let players = &layout().player_palette;
    let w = window();
    assert!(w.draws(players).iter().any(|d| matches!(
        d,
        ui::Draw::Picture { picture, player: Some(p), .. } if picture == "puzzle.pcx" && p.player == 2
    )));
    assert_eq!(w.button(players).len(), 1);
}
