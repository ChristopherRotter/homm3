//! Steps 11 and 12 (survey `docs/rules/surveys/E14-generator.md` §2.4): with two levels the
//! underground's cells left for obstacles made rock and the zones' rock cells kept free or under
//! an object given back their terrain (`rmg_underground_rock_paint` 0x5439E0, through the game's
//! terrain painter, [`crate::painter`]); then, on every level, the land beside water marked a
//! shore (`rmg_map_shores_mark` 0x531310).

use crate::cells::{Cells, ENTRANCE, FREE, KEPT, SHORE};
use crate::generate::{GenerateError, Stream, Trace};
use crate::layout::ZoneGenerator;
use crate::painter::{Painter, Pictures, ROCK, WATER};

/// The level step 11 paints: the underground.
const UNDERGROUND: i32 = 1;

/// Step 11 (`rmg_underground_rock_paint` 0x5439E0), with two levels: a painter of rock through
/// a view of level 1 (`terrain_painter_init(view, 9, 4)`) paints, row by row, every cell that is
/// not kept free (+0x28 bit 27 clear), free (bit 25), not rock and without an entrance (bit 22):
/// the cells left for obstacles, one cell a rectangle. Then per zone generator of level 1 (its
/// +0x18) in order: while the painter's terrain is still rock it is flushed to the zone's
/// terrain (`terrain_painter_flush(terrain, 4)`, the first such zone's at once, its cells or
/// not); every cell of its box (+0x20 to +0x2C), row by row, that is rock, of its index (the
/// signed zone byte) and kept free or holding an object is painted the zone's terrain, the
/// painter flushed to it first when it paints another; then finished. Each cell is tested on
/// the map as painted so far, before the flush its terrain may ask for. Progress (+1200 twice)
/// draws nothing.
///
/// # Errors
///
/// [`GenerateError::Paint`] (step 11): the painter's first fault (RMG-QUIRK-3, -4).
// rule: RMG-TER-004
pub(crate) fn underground<T: Trace>(
    stream: &mut Stream<'_, T>,
    pictures: &Pictures,
    cosmetic: bool,
    gens: &[ZoneGenerator],
    cells: &mut Cells,
) -> Result<(), GenerateError> {
    let (w, h, _) = cells.size();
    let rock = i32::from(ROCK);
    let mut painter = Painter::new(pictures, cells, stream, UNDERGROUND, ROCK, cosmetic);
    for y in 0..h {
        for x in 0..w {
            let left = painter.cells().get(x, y, UNDERGROUND).is_some_and(|c| {
                c.tile_data & (KEPT | FREE | ENTRANCE) == FREE && c.land() != u32::from(ROCK)
            });
            if left {
                painter.add_rect(x, y, 1, 1);
            }
        }
    }
    let mut current = rock;
    for (i, g) in gens.iter().enumerate() {
        if g.position[2] != UNDERGROUND {
            continue;
        }
        if current == rock {
            painter.flush(g.terrain as u8);
            current = g.terrain;
        }
        let [x0, y0, x1, y1] = g.bounds;
        for y in y0..y1 {
            for x in x0..x1 {
                let cells = painter.cells();
                let back = cells.get(x, y, UNDERGROUND).is_some_and(|c| {
                    c.land() == u32::from(ROCK)
                        && i64::from(c.zone_index()) == i as i64
                        && (c.tile_data & KEPT != 0
                            || !cells.objects_at(x, y, UNDERGROUND).is_empty())
                });
                if !back {
                    continue;
                }
                if g.terrain != current {
                    painter.flush(g.terrain as u8);
                    current = g.terrain;
                }
                painter.add_rect(x, y, 1, 1);
            }
        }
    }
    painter
        .finish()
        .map_err(|fault| GenerateError::Paint { step: 11, fault })
}

/// Step 12 (`rmg_map_shores_mark` 0x531310), on the map: level by level, row by row, every
/// water cell's 3 × 3 clamped to the map: each cell of it neither water nor rock gets +0x28 bit
/// 21 (a shore). No draw.
// rule: RMG-OBS-003
pub(crate) fn shores(cells: &mut Cells) {
    let (w, h, levels) = cells.size();
    let all = cells.cells_mut();
    let at = |x: i32, y: i32, z: i32| ((h * z + y) * w + x).cast_unsigned() as usize;
    let water = u32::from(WATER);
    let rock = u32::from(ROCK);
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                if all[at(x, y, z)].land() != water {
                    continue;
                }
                for v in (y - 1).max(0)..(y + 2).min(h) {
                    for u in (x - 1).max(0)..(x + 2).min(w) {
                        let c = &mut all[at(u, v, z)];
                        if c.land() != water && c.land() != rock {
                            c.tile_data |= SHORE;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
