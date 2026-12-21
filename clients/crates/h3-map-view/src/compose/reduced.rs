//! Tiles drawn smaller than they are, and a scene drawn onto a screen already there (E24 M6 T6g,
//! design-m6 §6.46, *provisional*): the view of the world's area (`view_world_draw` 0x5FC4C0;
//! [`crate::world`] lays it out). Each pass draws a tile's pieces into a picture of its own first
//! cleared to 0 (0x6AAC28, 64 x 64), then copies a few of its pixels to the screen, those whose
//! colour is not 0 (a black pixel shows what the passes before left, as every pass's copy skips
//! it): for the screen's column `j` of the tile the picture's column `lines[j]`, for its row `i`
//! the picture's row `lines[i - 1]`, the first row drawn (a tile cut by the area's top alike) row 0
//! (0x5FA3BA to 0x5FA416: the pointer to the next row is set after the row is copied, from the
//! line of the row just done).

use alloc::vec::Vec;
use core::ops::Range;

use h3_render::screen::Screen;

use super::{ComposeError, FORMAT, Palettes, Pen, fill};
use crate::batch::Batch;
use crate::scene::Scene;

/// The tiles of an area drawn smaller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reduced {
    /// Every cell's pieces in order, placed in the tile's own picture, its corner at `corner`.
    pub scene: Scene,
    /// The cells in the order they are drawn: each pass's of every tile.
    pub cells: Vec<Cell>,
    /// The tile's pixel each of a small tile's takes.
    pub lines: Vec<i32>,
    /// The tile's corner in its picture.
    pub corner: [i32; 2],
    /// The rectangle drawn into, black first (left, top, right, bottom; the last two exclusive).
    pub area: [i32; 4],
}

/// A tile's pieces of one pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Where the small tile's corner lies on the screen.
    pub at: [i32; 2],
    /// Its pieces among the scene's draws.
    pub pieces: Range<usize>,
}

/// A tile's side in its own picture.
const TILE: i32 = 32;

/// Draws `reduced` onto `screen`.
///
/// # Errors
/// As [`super::compose`].
pub fn reduced(screen: &mut Screen, reduced: &Reduced, batch: &Batch) -> Result<(), ComposeError> {
    let [left, top] = reduced.corner;
    let side = |from: i32| u32::try_from(from.saturating_add(TILE)).unwrap_or(0);
    let size = [side(left), side(top)];
    let mut picture =
        Screen::new(size[0], size[1], FORMAT).ok_or(ComposeError::Frame(size))?;
    fill(screen, reduced.area, 0);
    let mut kept = Palettes::new();
    let mut pen = Pen::new(&reduced.scene, batch, &mut kept);
    for cell in &reduced.cells {
        let pieces = reduced.scene.draws.get(cell.pieces.clone());
        picture.fill(0);
        for piece in pieces.unwrap_or_default() {
            pen.draw(&mut picture, piece, None)?;
        }
        copy(screen, &picture, reduced, cell.at);
    }
    Ok(())
}

/// The tile's picture copied small at `at` (the module's documentation).
fn copy(screen: &mut Screen, picture: &Screen, reduced: &Reduced, at: [i32; 2]) {
    let [left, top, right, bottom] = reduced.area;
    let lines = &reduced.lines;
    // The picture's row the next one drawn takes: 0 until a row was drawn.
    let mut from = 0;
    for (y, line) in (at[1]..).zip(lines) {
        if y < top || y >= bottom {
            continue;
        }
        for (x, column) in (at[0]..).zip(lines) {
            if x < left || x >= right {
                continue;
            }
            let source = [
                i64::from(reduced.corner[0].saturating_add(*column)),
                i64::from(reduced.corner[1].saturating_add(from)),
            ];
            if let Some(pixel) = picture.pixel(source[0], source[1]).filter(|&p| p != 0) {
                screen.set(i64::from(x), i64::from(y), pixel);
            }
        }
        from = *line;
    }
}

/// Draws `scene`'s draws in order onto `screen` as it is.
///
/// # Errors
/// As [`super::compose`].
pub fn onto(screen: &mut Screen, scene: &Scene, batch: &Batch) -> Result<(), ComposeError> {
    let mut kept = Palettes::new();
    let mut pen = Pen::new(scene, batch, &mut kept);
    for draw in &scene.draws {
        pen.draw(screen, draw, None)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
