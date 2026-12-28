use super::*;
use alloc::string::ToString;
use alloc::vec;

use h3_assets::palette::{Palette, Rgb};
use h3_render::Bugs;

use crate::batch::tests::{def, raw_frame};
use crate::scene::{Draw, Pass};

/// A 32 x 32 DEF whose pixel (x, y) is the 565 colour x + 32 y (its index y % 8 x 32 + x: index
/// 0 the colour 0), and its batch.
fn tile_batch() -> Batch {
    let mut palette = Palette([Rgb::default(); 256]);
    for (i, c) in (0u8..=255).zip(palette.0.iter_mut()) {
        c.g = (i >> 5) << 2;
        c.b = (i & 31) << 3;
    }
    let pixels: Vec<u8> = (0..1024u32)
        .map(|i| u8::try_from(i % 256).unwrap())
        .collect();
    let mut batch = Batch::default();
    batch
        .add("tile.def", &def(&palette, &[raw_frame(32, 32, &pixels)]))
        .unwrap();
    batch
}

fn piece(x: i32, y: i32) -> Draw {
    Draw::Piece {
        pass: Pass::Terrain,
        def: "tile.def".to_string(),
        group: 0,
        frame: 0,
        x,
        y,
        mirror_x: false,
        mirror_y: false,
        clip: [2, 3, 34, 35],
        flag: None,
    }
}

fn scene(draws: Vec<Draw>) -> Scene {
    Scene {
        draws,
        view: None,
        cycles: vec![],
        flags: String::new(),
        bugs: Bugs::Fixed,
    }
}

use alloc::string::String;

fn at(at: [i32; 2], area: [i32; 4]) -> Reduced {
    Reduced {
        scene: scene(vec![piece(2, 3)]),
        cells: vec![Cell { at, pieces: 0..1 }],
        lines: vec![0, 10, 20],
        corner: [2, 3],
        area,
    }
}

#[test]
fn a_tile_drawn_small_its_rows_a_line_late() {
    let batch = tile_batch();
    let mut screen = Screen::new(8, 6, FORMAT).unwrap();
    screen.fill(0xFFFF);
    reduced(&mut screen, &at([2, 1], [1, 1, 7, 6]), &batch).unwrap();
    // Rows 0, 0 and 10 of the tile (10 % 8 = 2), its columns 0, 10 and 20; its colour 0 left
    // black; outside the area nothing.
    let rows: Vec<&[u16]> = screen.pixels().chunks(8).collect();
    let white = 0xFFFF;
    assert_eq!(rows[0], [white; 8]);
    assert_eq!(rows[1], [white, 0, 0, 10, 20, 0, 0, white]);
    assert_eq!(rows[2], rows[1]);
    assert_eq!(rows[3], [white, 0, 64, 74, 84, 0, 0, white]);
    assert_eq!(rows[4], [white, 0, 0, 0, 0, 0, 0, white]);
}

#[test]
fn a_tile_cut_by_the_area_starts_at_its_first_row() {
    let batch = tile_batch();
    let mut screen = Screen::new(8, 6, FORMAT).unwrap();
    // The tile's first row and column above and left of the area: the first row drawn is the
    // tile's row 0 again, the next the line of the one before it.
    reduced(&mut screen, &at([0, 0], [1, 1, 7, 6]), &batch).unwrap();
    let rows: Vec<&[u16]> = screen.pixels().chunks(8).collect();
    assert_eq!(rows[0], [0; 8]);
    assert_eq!(rows[1], [0, 10, 20, 0, 0, 0, 0, 0]);
    assert_eq!(rows[2], [0, 74, 84, 0, 0, 0, 0, 0]);
    // Cut at the right and the bottom.
    reduced(&mut screen, &at([6, 5], [1, 1, 7, 6]), &batch).unwrap();
    assert!(screen.pixels().iter().all(|&p| p == 0));
}

#[test]
fn a_later_pass_s_black_shows_the_one_before() {
    let batch = tile_batch();
    let mut screen = Screen::new(8, 6, FORMAT).unwrap();
    let mut twice = at([2, 1], [1, 1, 7, 6]);
    // The second pass's piece 1 down and right: the tile's row 0 and column 0 are not drawn.
    twice.scene.draws.push(piece(3, 4));
    twice.cells.push(Cell {
        at: [2, 1],
        pieces: 1..2,
    });
    // A cell without pieces draws nothing.
    twice.cells.push(Cell {
        at: [2, 1],
        pieces: 5..6,
    });
    reduced(&mut screen, &twice, &batch).unwrap();
    let rows: Vec<&[u16]> = screen.pixels().chunks(8).collect();
    assert_eq!(rows[1], [0, 0, 0, 10, 20, 0, 0, 0]);
    assert_eq!(rows[3], [0, 0, 64, 41, 51, 0, 0, 0]);
}

#[test]
fn what_is_missing_is_named() {
    let mut screen = Screen::new(8, 6, FORMAT).unwrap();
    let missing = Err(ComposeError::Missing("tile.def".to_string()));
    let none = Batch::default();
    assert_eq!(
        reduced(&mut screen, &at([2, 1], [1, 1, 7, 6]), &none),
        missing
    );
    assert_eq!(onto(&mut screen, &scene(vec![piece(2, 3)]), &none), missing);
    // A picture too large.
    let mut wide = at([0, 0], [1, 1, 7, 6]);
    wide.corner = [i32::MAX, 0];
    assert!(matches!(
        reduced(&mut screen, &wide, &tile_batch()),
        Err(ComposeError::Frame(_))
    ));
}

#[test]
fn a_scene_onto_a_screen_as_it_is() {
    let mut screen = Screen::new(4, 4, FORMAT).unwrap();
    screen.fill(7);
    onto(&mut screen, &scene(vec![piece(1, 1)]), &tile_batch()).unwrap();
    // Clipped to its rectangle, the rest as it was.
    assert_eq!(screen.pixel(1, 1), Some(7));
    assert_eq!(screen.pixel(3, 3), Some(66));
}
