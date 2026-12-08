//! A player's puzzle map (TWN-PUZ-001, -002; E09 T81a, the town epic's design note §147,
//! decisions 278, 284 and 304; survey `E09-travel-grail.md` §5): a projection for its player,
//! never a command and never a draw (`TWN-QUIRK-28`: the original reseeds its one generator at
//! every look; here the state is the same whether or how often a player looks). It composes the
//! town part's puzzle arithmetic (`h3_towns`' [`h3_towns::PuzzleParams`] and
//! [`h3_towns::Puzzle`]) with the map: the count from the Obelisks the static map numbered and
//! the player's team's marks (TWN-OBL-001), the pieces through the player's chosen faction's
//! order, and the view's tiles round the Grail's place (TWN-GRL-001) masked by the covered
//! pieces.
//!
//! **The Grail's place is never in it** (decision 284, `docs/06-security.md`): the view's tiles
//! come by their place in the view, never with the map's coordinates of its origin, and no tile
//! is marked, even with every piece uncovered or after the dig; the Grail is inferred from the
//! terrain, as a player of the original infers it without the mark. The objects' pictures are a
//! client's (the map's picture layer); the engine gives each tile in sight its terrain.

use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_content::{FactionId, TerrainId};
use h3_contracts::PlayerId;

use crate::{GameRuleset, GameState};

/// A tile of a puzzle's view (TWN-PUZ-002): what its player sees there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PuzzleTile {
    /// Under a covered piece (or in no piece of the puzzle): nothing of the map.
    Covered,
    /// In sight but off the map (the view may reach past the map's edges): nothing drawn.
    Outside,
    /// In sight: the map's terrain on this tile of the Grail's level.
    Terrain(TerrainId),
}

/// A player's puzzle map as the player sees it (TWN-PUZ-001, -002; E09 T81a, the town epic's
/// design note §147): the Obelisks' count (v of n), the pieces uncovered and the view's tiles
/// they leave in sight, each by its place in the view. Built on request ([`puzzle`]), never
/// stored; never the Grail's place (decision 284).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleView {
    /// The Obelisks the map numbered (n; TWN-OBL-001), never recounted.
    pub obelisks: u8,
    /// The Obelisks whose mark the player's team holds (v).
    pub visited: u8,
    /// The faction whose puzzle it is (its pieces' pictures and rectangles): the player's chosen
    /// faction at the setup (TWN-SET-001's resolved choice), else, for a player without one, the
    /// town part's first record's (the engine's call, E09 T81a).
    pub faction: FactionId,
    /// The pieces uncovered, bit p for the faction's piece p: as many as the count gives
    /// ([`h3_towns::PuzzleParams::uncovered`]), at the ranks of the player's colour's walk.
    pub pieces: u64,
    /// The view's columns (the original's 19): [`Self::tiles`] holds them row by row.
    pub columns: u16,
    /// The view's tiles by their place in it, row by row from its top-left (the original's 19 ×
    /// 17), each covered, outside the map or the terrain in sight; none without a map: on a map
    /// without numbered Obelisks or without a Grail's place, the pieces alone.
    pub tiles: Vec<PuzzleTile>,
}

impl PuzzleView {
    /// How many pieces are uncovered.
    pub const fn count(&self) -> u32 {
        self.pieces.count_ones()
    }
}

/// A player's count of the Obelisks (TWN-OBL-001, TWN-VEW-007; E09 T81b1, decision 305): v of
/// n, in every observation ([`crate::GameObservation::obelisks`]), as the puzzle's
/// ([`PuzzleView::visited`] of [`PuzzleView::obelisks`]). Its team's, never another team's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObeliskCount {
    /// The Obelisks whose mark the player's team holds (v).
    pub visited: u8,
    /// The Obelisks the map numbered (n), never recounted.
    pub numbered: u8,
}

/// `viewer`'s count of the Obelisks (TWN-OBL-001; E09 T81b1): its team's marks of the map's
/// numbered Obelisks; none marked for a player the game does not have.
// rule: TWN-VEW-007
pub(crate) fn obelisk_count(state: &GameState, viewer: PlayerId) -> ObeliskCount {
    let adventure = state.adventure();
    ObeliskCount {
        visited: adventure.obelisks_visited(viewer),
        numbered: adventure.map().obelisk_count(),
    }
}

/// `viewer`'s puzzle map (TWN-PUZ-001, -002; E09 T81a, the town epic's design note §147): the
/// count from the map's numbered Obelisks and `viewer`'s team's marks, the pieces of its walk
/// (seeded by its colour) through its faction's order, and, with Obelisks and a Grail's place,
/// the view round the place (shifted by the place's own seed, on its level), each tile whose
/// shown part's centre lies under no covered piece with its terrain (decision 304: the last,
/// half-shown column at its shown half's centre). A pure function of the state: no stream draws
/// and nothing changes (`TWN-QUIRK-28`). `None` for a player the game does not have or a town
/// part without a puzzle (no town record).
// rule: TWN-PUZ-001, TWN-PUZ-002
pub fn puzzle(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Option<PuzzleView> {
    let colour = state.colour(viewer)?;
    let part = rules.towns();
    let own = state
        .player_tavern(viewer)
        .and_then(|tavern| tavern.faction)
        .and_then(|faction| part.town(faction));
    let (params, record) = part.params().zip(own.or_else(|| part.towns().first()))?;
    let params = &params.puzzle;
    let adventure = state.adventure();
    let map = adventure.map();
    let (obelisks, visited) = (map.obelisk_count(), adventure.obelisks_visited(viewer));
    let ranks = params.ranks(colour, params.uncovered(obelisks, visited));
    let pieces = record.puzzle.pieces(ranks);
    let [columns, _] = params.tiles();
    let tiles = match map.grail().filter(|_| obelisks > 0) {
        None => Vec::new(),
        Some(grail) => {
            let (left, top) = params.origin((grail.x, grail.y));
            let width = usize::from(columns.max(1));
            let terrain = |at: usize| {
                let column = left.saturating_add(i32::try_from(at % width).unwrap_or(i32::MAX));
                let row = top.saturating_add(i32::try_from(at / width).unwrap_or(i32::MAX));
                let pos = u16::try_from(column)
                    .ok()
                    .zip(u16::try_from(row).ok())
                    .and_then(|(x, y)| map.tile(Pos::new(x, y, grail.level)));
                pos.map_or(PuzzleTile::Outside, |tile| {
                    PuzzleTile::Terrain(tile.terrain)
                })
            };
            params
                .shown(&record.puzzle, pieces)
                .into_iter()
                .enumerate()
                .map(|(at, shown)| {
                    if shown {
                        terrain(at)
                    } else {
                        PuzzleTile::Covered
                    }
                })
                .collect()
        }
    };
    Some(PuzzleView {
        obelisks,
        visited,
        faction: record.faction,
        pieces,
        columns,
        tiles,
    })
}
