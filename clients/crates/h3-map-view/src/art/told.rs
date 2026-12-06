//! A view's art as its frames told it (E24 M8 T2b3a, *provisional*; ADR-0020 point 8 as amended
//! 2026-12-05): the map's pictures a server, or the hot seat's in-process host, tells a viewer as
//! it discovers the map ([`Pictures`] in a view's [`Adventure`], `h3_protocol`'s session since
//! E24 M8 T2b2), read as [`MapArt::from_raw`] reads a map's file, so that play's view can be drawn
//! without the file (T2b3b builds the view on it). Only what was told:
//!
//! - **The tiles** the view shows, each with its record in the file; a tile never shown (or hidden
//!   again) is untold ([`ToldArt::told`]; its [`TileArt`] is [`UNTOLD`], which no view draws: a
//!   hidden tile is the shroud's).
//! - **The templates** by the viewer's numbers (the order it was told them, not the file's).
//! - **The objects** of the map's static layer the viewer saw, in the view's order (the wire's
//!   place order today; MCL-Q99 (a), the user 2026-12-06: the map's order among them, which the
//!   draw lists need, comes over the wire with T2b3b), each with its type ([`ToldArt::types`],
//!   none for scenery). No hero, boat, object added in play or random object's drawn picture:
//!   those are the clients' tables', as from the file.
//! - **No names** yet ([`MapArt::hero_names`] and [`MapArt::town_names`] empty): the hero types'
//!   (`MCL-STUB-27`) and the towns' (the wire's `Town::name`) come with T2b3b and T2b3c.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_map::model::{self, Pos};
use h3_protocol::wire::game::{Adventure, Pictures, TilePicture};

use super::{ArtError, MapArt, ObjectArt, Piece, TemplateArt, TileArt, tile};

/// An untold tile's art: never drawn (a view shows no tile it was not told).
pub const UNTOLD: TileArt = TileArt {
    terrain: Piece {
        code: 0,
        picture: 0,
        mirror_x: false,
        mirror_y: false,
    },
    river: None,
    road: None,
    flags: 0,
};

/// A view's art as its frames told it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToldArt {
    /// The art: the told tiles' pictures ([`UNTOLD`] for the others), the templates by the
    /// viewer's numbers, the told objects in the view's order.
    pub art: MapArt,
    /// Whether each tile's pictures were told, in tile order.
    pub told: Vec<bool>,
    /// Each object's type, by its index in the art's objects: none for scenery.
    pub types: Vec<Option<u16>>,
}

impl ToldArt {
    /// The art the view `view` was told ([`Adventure::pictures`], read by
    /// [`Adventure::tile_pictures`]).
    ///
    /// # Errors
    /// [`ArtError`]: the map is not square; its tiles do not fill its levels; a template's name is
    /// not a name; an object's template was not told, or its anchor is past any map's edge.
    pub fn of(view: &Adventure) -> Result<Self, ArtError> {
        if view.width != view.height {
            return Err(ArtError::Sides(view.width, view.height));
        }
        let (size, levels) = (usize::from(view.width), usize::from(view.levels));
        let expected = size.saturating_mul(size).saturating_mul(levels);
        if view.tiles.len() != expected {
            return Err(ArtError::Tiles {
                expected,
                found: view.tiles.len(),
            });
        }
        let pictures: Vec<Option<TilePicture>> = view.tile_pictures();
        let told = pictures.iter().map(Option::is_some).collect();
        let tiles = (pictures.iter())
            .map(|p| p.map_or(UNTOLD, |TilePicture(t)| tile(&record(t))))
            .collect();
        let Pictures {
            templates, objects, ..
        } = &view.pictures;
        let mut art_templates = Vec::with_capacity(templates.len());
        for (i, t) in templates.iter().enumerate() {
            let name = t.def.as_bytes();
            if name.is_empty() || !name.iter().all(u8::is_ascii_graphic) {
                return Err(ArtError::Name(i));
            }
            art_templates.push(TemplateArt {
                def: t.def.clone(),
                passable: t.passable,
                visitable: t.visitable,
                class: t.class,
                subclass: t.subclass,
                priority: t.priority,
            });
        }
        let mut art_objects = Vec::with_capacity(objects.len());
        let mut types = Vec::with_capacity(objects.len());
        for (i, o) in objects.iter().enumerate() {
            let template = usize::try_from(o.template())
                .ok()
                .filter(|&t| t < art_templates.len())
                .ok_or(ArtError::Template(i))?;
            let a = o.anchor();
            let (x, y) = (u8::try_from(a.x), u8::try_from(a.y));
            let (Ok(x), Ok(y)) = (x, y) else {
                return Err(ArtError::Anchor(i));
            };
            art_objects.push(ObjectArt {
                anchor: Pos { x, y, z: a.level },
                template,
            });
            types.push(o.object_type());
        }
        Ok(Self {
            art: MapArt {
                size,
                levels,
                tiles,
                templates: art_templates,
                objects: art_objects,
                hero_names: BTreeMap::new(),
                town_names: Vec::new(),
            },
            told,
            types,
        })
    }
}

/// A told tile's record as the file stores it (`TilePicture`'s bytes in the record's order).
fn record([terrain, view, river, river_dir, road, road_dir, flags]: [u8; 7]) -> model::Tile {
    model::Tile {
        terrain,
        view,
        river,
        river_dir,
        road,
        road_dir,
        flags,
    }
}

#[cfg(test)]
mod tests;
