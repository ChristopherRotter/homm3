//! What the engine told of the tiles a view of the world's viewer has not explored (E24 M6 T6g,
//! design-m6 §6.46, *provisional*): the cast's `AdventureEvent::WorldViewed` (ADV-INF-010,
//! ADV-INF-011; `h3_protocol::wire::game::world`), its symbols and, at Expert View Earth, the
//! ground's pictures, as [`super::Source`] draws them beside play's own view. Nothing of it is kept
//! past the window.
//!
//! A tile may hold two symbols without `ADV-QUIRK-88` (`strict-fixed`: a hero's tile the object's,
//! then the hero's, in that order), both drawn, the later over the earlier.

use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::game::{Pos as WirePos, SightKind, WorldSight, WorldView};
use h3_render::Bugs;

use super::WorldLayout;
use crate::art::told::ToldArt;
use crate::art::{ArtError, MapArt};
use crate::layout::AdventureLayout;
use crate::live::Live;
use crate::objects::Shapes;
use crate::scene::{SceneError, TileIndex};
use crate::tables::Tables;

/// The mine of the original's subclass 7, the abandoned mine: its symbol's frame is the seventh
/// past the mines' first, the wood pile's (`ADV-QUIRK-87`, A-73).
const ABANDONED: u32 = 7;

/// A symbol the engine told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sight {
    /// Its tile.
    pub at: Pos,
    /// Its frame in its owner's block of the symbols' DEF.
    pub frame: u32,
    /// Its owner's colour, none for none.
    pub owner: Option<u8>,
}

/// What the engine told of a cast's view of the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Told {
    /// The symbols ([`sights`]).
    pub sights: Vec<Sight>,
    /// The minimap's tiles and their owners ([`marks`]).
    pub marks: Vec<(Pos, Option<u8>)>,
    /// Expert View Earth's ground.
    pub ground: Option<Ground>,
}

/// Expert View Earth's ground as the engine told it, ready to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ground {
    /// The shown tiles' pictures and the decorations and flat objects there.
    pub art: MapArt,
    /// Their live part: every object standing.
    pub live: Live,
    /// Their shapes.
    pub shapes: Shapes,
    /// Each level's objects by their tiles.
    pub index: Vec<TileIndex>,
    /// The tiles told.
    shown: Vec<bool>,
}

/// The symbols of `view` by level, row and column, a tile's in the wire's order (a symbol off the
/// bytes of a map left out).
#[must_use]
pub fn sights(view: &WorldView, layout: &WorldLayout) -> Vec<Sight> {
    let sight = |sight: &WorldSight| {
        let of = |first: u32, resource: u16| first.saturating_add(u32::from(resource));
        let frame = match sight.kind {
            SightKind::Pile { resource } => of(layout.piles.frame, resource),
            SightKind::Mine { resource } => of(layout.mines.frame, resource),
            SightKind::AbandonedMine => layout.mines.frame.saturating_add(ABANDONED),
            SightKind::Artifact => layout.artifacts.frame,
            SightKind::Hero => layout.heroes.frame,
            SightKind::Town => layout.towns.frame,
        };
        Some(Sight {
            at: tile(sight.pos)?,
            frame,
            owner: sight.owner,
        })
    };
    let mut sights: Vec<Sight> = view.sights.iter().filter_map(sight).collect();
    sights.sort_by_key(|s| key(s.at));
    sights
}

/// The tiles `view`'s minimap colours past the explored ones, each with its owner: every tile of a
/// shown mine or town, a shown hero's (a tile off the bytes of a map left out).
#[must_use]
pub fn marks(view: &WorldView) -> Vec<(Pos, Option<u8>)> {
    let marks = view.marks.iter();
    marks
        .filter_map(|mark| Some((tile(mark.pos)?, mark.owner)))
        .collect()
}

/// A tile of the wire, none off the bytes of a map.
fn tile(pos: WirePos) -> Option<Pos> {
    Some(Pos {
        x: u8::try_from(pos.x).ok()?,
        y: u8::try_from(pos.y).ok()?,
        z: pos.level,
    })
}

/// The art of the ground `view` shows on a map of `size` and `levels`, for its shapes to be
/// loaded and [`Ground::new`]; none for a view that shows no ground (another cast's, a session's
/// whose host gave no pictures).
///
/// # Errors
/// As [`ToldArt::world`]'s.
pub fn art(view: &WorldView, map: (usize, usize)) -> Result<Option<ToldArt>, ArtError> {
    if view.pictures.tiles.is_empty() {
        return Ok(None);
    }
    ToldArt::world(&view.pictures, map).map(Some)
}

impl Ground {
    /// The ground of the told art `told`, its pictures' `shapes` loaded.
    ///
    /// # Errors
    /// [`SceneError`]: an object without its shape, a terrain the tables lack.
    pub fn new(
        told: ToldArt,
        shapes: Shapes,
        (tables, layout): (&Tables, &AdventureLayout),
        bugs: Bugs,
    ) -> Result<Self, SceneError> {
        let (art, shown) = (told.art, told.told);
        let live = Live::at_start(None, &art, 0, &tables.map.towns);
        let index = (0..=u8::MAX)
            .take(art.levels)
            .map(|z| TileIndex::build(&art, &live, tables, layout, &shapes, z, bugs))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            art,
            live,
            shapes,
            index,
            shown,
        })
    }

    /// Whether the tile (`x`, `y`, `z`) was told.
    pub(super) fn shows(&self, x: i32, y: i32, z: u8) -> bool {
        let tile = |v: i32| usize::try_from(v).ok().filter(|&v| v < self.art.size);
        tile(x)
            .zip(tile(y))
            .map(|(x, y)| (usize::from(z) * self.art.size + y) * self.art.size + x)
            .and_then(|i| self.shown.get(i).copied())
            .unwrap_or(false)
    }
}

/// A tile's place in the symbols' order.
const fn key(at: Pos) -> (u8, u8, u8) {
    (at.z, at.y, at.x)
}

impl Told {
    /// The symbols on the tile (`x`, `y`, `z`), in the wire's order.
    pub(super) fn sights_at(&self, x: i32, y: i32, z: u8) -> &[Sight] {
        let (Ok(x), Ok(y)) = (u8::try_from(x), u8::try_from(y)) else {
            return &[];
        };
        let at = (z, y, x);
        let from = self.sights.partition_point(|s| key(s.at) < at);
        let to = self.sights.partition_point(|s| key(s.at) <= at);
        self.sights.get(from..to).unwrap_or_default()
    }
}
