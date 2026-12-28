//! The computer's Grail target (E31 T5g; survey `docs/rules/surveys/E31-computer-player.md` §1.5,
//! §2.4; `AI-STUB-15` lifted): the player record's +0x39, which `player_puzzle_target` 0x4BAE50
//! writes at the turn start and `player_puzzle_target_refresh` 0x4BAED0 after the computer's first
//! Obelisk visit and after a dig, both over `puzzle_map_compute` 0x52C9B0 (read whole at T5g):
//! once enough of the puzzle's pieces are uncovered, the computer infers where the puzzle's view
//! lies on the map by comparing the tiles it shows with the tiles it has explored
//! (`puzzle_target_pick` 0x52CF10, read whole at T5g), and takes a tile round the view's Grail
//! place: the Grail's own tile when its mark is in sight, else the nearest covered tile that can be
//! dug.
//!
//! The view's pieces are the engine's ([`crate::puzzle`], TWN-PUZ-001), its tiles in sight the
//! original's (E31 T5h, AI-Q74): every tile but those a covered piece's picture covers by the
//! tile's centre pixel (`puzzle_mask_piece` 0x52C8B0; the harvested `covers` of the record's
//! puzzle, TWN-HBL-002), not the human view's (TWN-PUZ-002); its place on the map
//! ([`crate::puzzle_origin`], the Grail's true place: the original's hidden read at 0x52CAF9,
//! the same for a human's view).
//! A tile's cell is what the original's `sub_52C770` records of it: the object the tile records
//! (0x505610's walks: the topmost visited from it, else the topmost ownable one blocking it, else
//! the topmost one blocking it, else a Hole on it; topmost the last in the objects' order, as the
//! engine's visits take it) with the tile's offset to its anchor, the terrain, river and road, and
//! whether it can be dug. The original keys the object by its class; the engine keeps no class for
//! a decoration and none of the original's for a typed object, so a typed object's type and a
//! decoration's scenery stand in (`AI-STUB-41`, AI-Q69). The original's reseeds of the game's
//! generator inside the view (`puzzle_pieces_revealed` 0x4BAF00, `puzzle_origin` 0x4CEA70) are not
//! made (ADR-0030 points 5 and 8; experiment X1 at T5h).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{
    AdventureRuleset, AdventureState, ObjectKind, ObjectTypeId, Pos, RiverId, RoadId, Scenery,
    TileMask,
};
use h3_content::TerrainId;
use h3_contracts::PlayerId;
use h3_towns::PuzzleParams;

use super::left::Left;
use super::slips;
use crate::{GameRuleset, GameState, puzzle, puzzle_origin};

/// The share of the puzzle's pieces a computer of each difficulty, Easy to Impossible, needs
/// uncovered before it computes a target, in percent (`puzzle_ai_thresholds` 0x6822C8: the f64s
/// 1.1, 0.5, 0.25, 0 and 0 against the count over 48.0 at 0x52C9FA; exact as percents of the
/// part's pieces, the original's 48): Easy never, Expert and Impossible from the first piece.
const SHARES: [u32; 5] = [110, 50, 25, 0, 0];

/// How far the refinement looks round the pick, on each axis (0x52CCCA, 0x52CD1F: −2 to +2).
const REACH: i32 = 2;

/// The ties above which the pick gives none (0x52D490: its count of placements near the best).
const TIES: u32 = 2;

/// A computer player's Grail target (the record's +0x39) and its team's Obelisk count when it was
/// computed: within the computer's own turn the count rises only by its own first visits, so a
/// count unlike it marks the refresh after such a visit (`visit_obelisk_case` 0x4A9872 at
/// 0x4A9930).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Grail {
    /// The tile its heroes dig on, none when the puzzle shows too little.
    pub(super) target: Option<Pos>,
    /// The Obelisks whose mark the player's team held then.
    pub(super) visited: u8,
}

/// `player`'s Grail target on the state as it stands ([`target`], given what its visits left:
/// `left`) with its team's Obelisk count.
// rule: CPU-STA-009
pub(super) fn grail(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    left: &Left,
) -> Grail {
    Grail {
        target: target(state, rules, player, left),
        visited: state.adventure().obelisks_visited(player),
    }
}

/// `player`'s Grail target (`puzzle_map_compute` 0x52C9B0; CPU-STA-009): none unless the pieces its
/// puzzle shows uncovered reach the difficulty's share ([`SHARES`]), the Grail lies buried on the
/// map and at least one piece is uncovered; else the pick ([`pick`]) of where the view lies, by the
/// tiles in sight ([`Grid`]) and the map's tiles `player` has explored, refined over the tiles
/// round it ([`refine`]) that can be dug: none the game refused a hero of the fair player's this
/// week ([`Left::refuses`]; the pick compares its world's cells as they are, since its refusal says
/// nothing of where the view lies).
// rule: CPU-STA-009, CPU-TRN-007
pub(super) fn target(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    left: &Left,
) -> Option<Pos> {
    let adventure = state.adventure();
    let map = adventure.map();
    let share = SHARES
        .get(usize::from(adventure.difficulty()))
        .copied()
        .unwrap_or(0);
    let shows = |params: &&PuzzleParams| {
        let count = params.uncovered(map.obelisk_count(), adventure.obelisks_visited(player));
        count > 0 && u32::from(count) * 100 >= u32::from(params.pieces) * share
    };
    let params = rules.towns().params().map(|p| &p.puzzle).filter(shows);
    let grail = map.grail().filter(|_| adventure.grail_buried());
    let (params, grail) = params.zip(grail)?;
    let place = params.grail.map(i32::from);
    let size = (map.width(), map.height(), map.levels());
    let part = rules.adventure();
    let view = puzzle(state, rules, player);
    let record = view.as_ref().and_then(|v| rules.towns().town(v.faction));
    view.zip(record)
        .zip(puzzle_origin(state, rules))
        .and_then(|((view, record), origin)| {
            let cells = Cells::new(adventure, part);
            let [columns, rows] = params.tiles().map(usize::from);
            let in_sight = sight(&record.puzzle.covers, view.pieces, columns, rows);
            let seen = in_sight.into_iter().enumerate().map(|(at, in_sight)| {
                in_sight
                    .then(|| origin.tile(at, columns))
                    .flatten()
                    .map(|(x, y)| Pos::new(x, y, origin.level))
                    .and_then(|pos| cells.cell(pos).map(|cell| (cell, pos == grail)))
            });
            let grid = Grid::new(columns, seen.collect());
            let same = |pos: Pos, cell: Cell| {
                adventure
                    .is_explored(player, pos)
                    .then(|| cells.matches(pos, cell))
                    .flatten()
            };
            let diggable = |pos| adventure.diggable(part, pos) && !left.refuses(pos);
            pick(&grid, same, (size, place), slips(rules))
                .and_then(|picked| refine(&grid, picked, diggable, place))
        })
}

/// The view's tiles in sight for the computer, row by row (`puzzle_map_compute` 0x52C9B0 at
/// 0x52CA4D to 0x52CAE9; CPU-STA-009): every tile of the view's `columns` × `rows` (the
/// original's 19 × 17 mask of 1), then for each piece not uncovered (`uncovered`, bit p for piece
/// p; the original's ranks not shown, through the order) the tiles its picture covers cleared
/// (`puzzle_mask_piece` 0x52C8B0: the record's harvested `covers`, TWN-HBL-002, a mask a row).
/// Unlike the human view (TWN-PUZ-002) a tile no covered piece's picture covers is in sight, in
/// no piece or on a covered piece's undrawn pixel, and the last column is tested at its whole
/// tile's centre.
// rule: CPU-STA-009
fn sight(covers: &[Vec<u64>], uncovered: u64, columns: usize, rows: usize) -> Vec<bool> {
    let mut masks = vec![u64::MAX; rows];
    for (p, piece) in covers.iter().enumerate() {
        if uncovered >> p & 1 == 0 {
            masks.iter_mut().zip(piece).for_each(|(row, &m)| *row &= !m);
        }
    }
    masks
        .iter()
        .flat_map(|&row| (0..columns).map(move |c| row >> c & 1 == 1))
        .collect()
}

/// The object a tile records, standing in for the original's class (`AI-STUB-41`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drawn {
    /// A typed object: its type.
    Typed(ObjectTypeId),
    /// A decoration (a blocker without a type): its scenery.
    Blocker(Scenery),
}

/// A tile's cell (`sub_52C770`): what the pick compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Cell {
    /// The object the tile records and the tile's offset to its anchor (the anchor's row less the
    /// tile's in the high four bits, its column less the tile's in the low four: +4), none
    /// without one (+0's class 0, +4 0xFF).
    object: Option<(Drawn, u8)>,
    /// The terrain (+8 bits 0 to 4).
    terrain: TerrainId,
    /// The river (+8 bits 5 to 8).
    river: Option<RiverId>,
    /// The road (+8 bits 9 to 12).
    road: Option<RoadId>,
    /// Whether it can be dug (`tile_diggable` 0x4FCCF0; +0xC bit 0).
    diggable: bool,
}

/// The map's tiles as cells: the object each records, found once.
struct Cells<'a> {
    /// The state they are read from.
    adventure: &'a AdventureState,
    /// The adventure part (the objects' kinds, the dig's test).
    part: &'a AdventureRuleset,
    /// Per tile, level by level and row by row, the walk that took its object (1 visited from it,
    /// 2 an ownable object blocking it, 3 any object blocking it, 4 a Hole on it; 5 none) and the
    /// object's index.
    tops: Vec<(u8, usize)>,
}

impl<'a> Cells<'a> {
    /// The cells of `adventure`'s map (0x505610's walks over the objects still on it, the topmost
    /// first: the last in the objects' order, the static map's then those added in play).
    fn new(adventure: &'a AdventureState, part: &'a AdventureRuleset) -> Self {
        let map = adventure.map();
        let (width, height) = (usize::from(map.width()), usize::from(map.height()));
        let mut tops = vec![(5_u8, 0_usize); width * height * usize::from(map.levels())];
        let count = map.objects().len() + adventure.added_objects().len();
        let objects = (0..count)
            .rev()
            .filter(|&index| !adventure.is_removed(index))
            .filter_map(|index| adventure.object(index).map(|object| (index, object)));
        for (index, object) in objects {
            let hole = object
                .object_type
                .and_then(|ty| part.object_type(ty))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Hole));
            let anchor = object.anchor;
            // A tile of an object sticking out past the map's right or bottom edge is none of the
            // map's (ADV-OBJ-001).
            let mut take = |pos: Pos, walk: u8| {
                let (x, y) = (usize::from(pos.x), usize::from(pos.y));
                (x < width && y < height)
                    .then(|| (usize::from(pos.level) * height + y) * width + x)
                    .and_then(|at| tops.get_mut(at))
                    .filter(|slot| walk < slot.0)
                    .into_iter()
                    .for_each(|slot| *slot = (walk, index));
            };
            if hole {
                take(anchor, 4);
                continue;
            }
            for dy in 0..u16::from(TileMask::ROWS) {
                for dx in 0..u16::from(TileMask::COLUMNS) {
                    let (Some(x), Some(y)) = (anchor.x.checked_sub(dx), anchor.y.checked_sub(dy))
                    else {
                        continue;
                    };
                    let pos = Pos::new(x, y, anchor.level);
                    let (blocks, visited) = object.covers(pos);
                    let walk = match (visited, blocks, object.scenery) {
                        (true, _, _) => 1,
                        (false, true, Scenery::Ownable) => 2,
                        (false, true, _) => 3,
                        (false, false, _) => continue,
                    };
                    take(pos, walk);
                }
            }
        }
        Self {
            adventure,
            part,
            tops,
        }
    }

    /// The object `pos` records with the tile's offset to its anchor (`pos` on the map).
    fn object(&self, pos: Pos) -> Option<(Drawn, u8)> {
        let map = self.adventure.map();
        let (width, height) = (usize::from(map.width()), usize::from(map.height()));
        let at =
            (usize::from(pos.level) * height + usize::from(pos.y)) * width + usize::from(pos.x);
        // stub: AI-STUB-41
        self.tops
            .get(at)
            .filter(|&&(walk, _)| walk < 5)
            .and_then(|&(_, index)| self.adventure.object(index))
            .map(|object| {
                let drawn = object
                    .object_type
                    .map_or(Drawn::Blocker(object.scenery), Drawn::Typed);
                let [dx, ..] = object.anchor.x.wrapping_sub(pos.x).to_le_bytes();
                let [dy, ..] = object.anchor.y.wrapping_sub(pos.y).to_le_bytes();
                (drawn, dy << 4 | dx & 0x0F)
            })
    }

    /// The cell of `pos`, none off the map.
    fn cell(&self, pos: Pos) -> Option<Cell> {
        self.adventure.map().tile(pos).map(|tile| Cell {
            object: self.object(pos),
            terrain: tile.terrain,
            river: tile.river,
            road: tile.road,
            diggable: self.adventure.diggable(self.part, pos),
        })
    }

    /// Whether the cell of `pos` is `cell` (none off the map): the tile's own fields first, the
    /// object and the dig's test only when they agree.
    fn matches(&self, pos: Pos, cell: Cell) -> Option<bool> {
        self.adventure.map().tile(pos).map(|tile| {
            (tile.terrain, tile.river, tile.road) == (cell.terrain, cell.river, cell.road)
                && self.object(pos) == cell.object
                && self.adventure.diggable(self.part, pos) == cell.diggable
        })
    }
}

/// The view's cells (`puzzle_map_compute`'s grid of 19 × 17 at `ebp − 0x15D4`): a tile in sight
/// on the map has its cell and whether it is the Grail's (+0xC bit 1, the mark); a covered one or
/// one off the map none (its terrain 0x1F).
pub(super) struct Grid {
    /// The view's columns.
    columns: usize,
    /// Its cells row by row from its top-left.
    cells: Vec<Option<(Cell, bool)>>,
}

impl Grid {
    /// The grid of `columns` columns of `cells`, row by row.
    pub(super) fn new(columns: usize, cells: Vec<Option<(Cell, bool)>>) -> Self {
        Self { columns, cells }
    }

    /// Its rows.
    fn rows(&self) -> usize {
        self.cells.len() / self.columns.max(1)
    }

    /// The cell at `column` and `row` when the view has it in sight.
    fn get(&self, column: i32, row: i32) -> Option<(Cell, bool)> {
        usize::try_from(column)
            .ok()
            .filter(|&c| c < self.columns)
            .zip(usize::try_from(row).ok())
            .and_then(|(c, r)| self.cells.get(r * self.columns + c).copied().flatten())
    }
}

/// The tile at `x` and `y` on `level`, none left of or above the map.
fn tile(x: i32, y: i32, level: u8) -> Option<Pos> {
    u16::try_from(x)
        .ok()
        .zip(u16::try_from(y).ok())
        .map(|(x, y)| Pos::new(x, y, level))
}

/// Where the view lies (`puzzle_target_pick` 0x52CF10, read whole at E31 T5g; CPU-STA-009): the
/// view's Grail place `place` (the original's (9, 8)) on the map under the placement that matches
/// the most cells in sight, none when no cell is in sight, none matches or more than [`TIES`]
/// placements came near the best. `same` tells whether the map's tile is the cell (none for a
/// tile off the map or not explored); `size` the map's width, height and levels.
///
/// The cells in sight, column by column, give the first one (its column c0, the leftmost, and its
/// row r0, the top one in that column) and the rows and columns they span. Each placement puts
/// that first cell on a tile, level by level, row by row, column by column, from
/// max(0, c0 − 9, r0 − 8, r0 less the top row) to below min(the side, the side + c0 − 9 or + r0 −
/// 8, the width less the cells' end + c0 or + r0): the bottom bound takes the map's width for its
/// height (0x52D0B3; every map is square). Over the cells compared, one whose tile is explored and
/// unlike it drops the placement, each alike counts; a placement counting more than the best
/// takes it, and every one at least the best adds one tie, reset to one when it counts more than
/// twice the best.
///
/// With AI-QUIRK-1 (survey §5.5 #88, AI-Q69) the cells compared are those from row r0 down, every
/// column (cells in sight above it are never compared, 0x52D1A4), and the bounds' last terms keep
/// the cells one tile short of the map's last column and row; without it every cell in sight is
/// compared and a placement may reach the last column and row.
// rule: CPU-STA-009
pub(super) fn pick(
    grid: &Grid,
    same: impl Fn(Pos, Cell) -> Option<bool>,
    ((width, height, levels), [vx, vy]): ((u16, u16, u8), [i32; 2]),
    slips: bool,
) -> Option<Pos> {
    let rows = i32::try_from(grid.rows()).unwrap_or(i32::MAX);
    let columns = i32::try_from(grid.columns).unwrap_or(i32::MAX);
    let seen: Vec<(i32, i32, Cell)> = (0..columns)
        .flat_map(|c| (0..rows).map(move |r| (c, r)))
        .filter_map(|(c, r)| grid.get(c, r).map(|(cell, _)| (c, r, cell)))
        .collect();
    let &(c0, r0, _) = seen.first()?;
    let top = seen.iter().map(|&(_, r, _)| r).min().unwrap_or(r0);
    let right = seen.iter().map(|&(c, _, _)| c + 1).max().unwrap_or(c0);
    let bottom = seen.iter().map(|&(_, r, _)| r + 1).max().unwrap_or(r0);
    let (w, h) = (i32::from(width), i32::from(height));
    let edge = i32::from(!slips);
    let (x_from, x_to) = (
        (c0 - vx).max(0),
        w.min(w + c0 - vx).min(w - right + c0 + edge),
    );
    let y_from = (r0 - vy).max(r0 - top).max(0);
    let y_to = h.min(h + r0 - vy).min(w - bottom + r0 + edge);
    let compared: Vec<&(i32, i32, Cell)> = seen.iter().filter(|s| !slips || s.1 >= r0).collect();
    let (mut best, mut ties, mut found) = (0_u32, 0_u32, None);
    for level in 0..levels {
        for y in y_from..y_to {
            for x in x_from..x_to {
                let (ox, oy) = (x - c0, y - r0);
                let count = compared.iter().try_fold(0_u32, |count, &&(c, r, cell)| {
                    match tile(ox + c, oy + r, level).and_then(|pos| same(pos, cell)) {
                        None => Some(count),
                        Some(true) => Some(count + 1),
                        Some(false) => None,
                    }
                });
                let Some(count) = count.filter(|&count| count > 0 && count >= best) else {
                    continue;
                };
                ties += 1;
                if count == best {
                    continue;
                }
                if count > 2 * best {
                    ties = 1;
                }
                best = count;
                found = tile(ox + vx, oy + vy, level);
            }
        }
    }
    found.filter(|_| ties <= TIES)
}

/// The target round the pick `picked` (`puzzle_map_compute` 0x52C9B0 at 0x52CC8D..0x52CEF0;
/// CPU-STA-009): over the tiles within [`REACH`] columns and rows of it, column by column, those on
/// the map that can be dug (`diggable`), each read in the grid as if the pick were the view's Grail
/// place `place`: a cell in sight with the Grail's mark is the target at once; a cell in sight
/// without it is passed; a covered one counts by its steps to the pick (columns plus rows), the
/// first of the fewest kept. None when no tile counts.
// rule: CPU-STA-009
pub(super) fn refine(
    grid: &Grid,
    picked: Pos,
    diggable: impl Fn(Pos) -> bool,
    [vx, vy]: [i32; 2],
) -> Option<Pos> {
    let (px, py) = (i32::from(picked.x), i32::from(picked.y));
    let mut best: Option<(Pos, i32)> = None;
    for x in px - REACH..=px + REACH {
        for y in py - REACH..=py + REACH {
            let Some(pos) = tile(x, y, picked.level).filter(|&pos| diggable(pos)) else {
                continue;
            };
            match grid.get(x - px + vx, y - py + vy) {
                Some((_, true)) => return Some(pos),
                Some((_, false)) => {}
                None => {
                    let steps = (py - y).abs() + (px - x).abs();
                    if best.is_none_or(|(_, fewest)| steps < fewest) {
                        best = Some((pos, steps));
                    }
                }
            }
        }
    }
    best.map(|(pos, _)| pos)
}

#[cfg(test)]
pub(in crate::computer) mod tests;
