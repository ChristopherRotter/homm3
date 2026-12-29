//! The picture layer of a map (E24 M8 T2b1; ADR-0020 point 8 and ADR-0018 point 8 as amended on
//! 2026-12-05, *provisional*): what a map file fixes that a client draws or names and the import
//! keeps none of. Each tile's terrain, river and road pictures with their flags, the templates and
//! each object of the static layer with its template. No names: a hero's own name and portrait are
//! the engine's (`h3_game::HeroLooks`, GAM-HER-006, public map text in every observation since
//! E24 M6 T3a), so the layer no longer holds the hero types' names (E24 M8 T2b3c, `MCL-STUB-27`
//! lifted).
//!
//! The engine's state never holds it (logic crates have no graphics concerns): a server keeps it
//! beside a whole game and reveals it to each viewer as the viewer discovers the map, and an
//! in-process session gives it as a server does. What a viewer may be told of it is the
//! session's to decide (ADR-0018 point 8): this layer is the whole map's.
//!
//! [`pictures`] pairs its objects with [`crate::import_map`]'s static objects in order (both skip
//! the heroes, the hero placeholders and the boats: the import's `in_static_layer`), so the
//! static object at index `i` of the import's `MapSetup::objects` is [`Pictures::objects`]`[i]`.
//! A hero is drawn by its class, a boat by its kind and the objects added in play by their types
//! (the clients' tables), so none of them needs a template here.

use std::fmt;

use crate::import::in_static_layer;
use crate::model::{Pos, RawMap, Tile};

pub(crate) mod cells;

/// The picture layer of one map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pictures {
    /// The side of a level, in tiles.
    pub size: usize,
    /// The levels (1, or 2 with the underground).
    pub levels: usize,
    /// Each tile's pictures as the file stores them (its terrain, river and road codes and
    /// pictures, the flags' mirrors and coast bit; `docs/formats/h3m.md`), `size × size × levels`
    /// of them in tile order: tile (x, y, z) at `(z × size + y) × size + x`.
    pub tiles: Vec<Tile>,
    /// The templates, in the map's order.
    pub templates: Vec<TemplatePicture>,
    /// The static layer's objects in the import's order (the file's objects but the heroes, the
    /// hero placeholders and the boats): each one's anchor and template.
    pub objects: Vec<ObjectPicture>,
}

/// A template as a client draws it (`docs/formats/h3m.md`, "Templates").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplatePicture {
    /// Its DEF's name as the map gives it: printable ASCII (the archives look names up ignoring
    /// case).
    pub def: String,
    /// The passability mask as stored (a set bit passable).
    pub passable: [u8; 6],
    /// The visitability mask as stored (a set bit visitable).
    pub visitable: [u8; 6],
    /// The object class.
    pub class: u32,
    /// The object subclass.
    pub subclass: u32,
    /// The drawing priority byte (not 0: drawn flat, E24's design §2.1).
    pub priority: u8,
    /// The cells its picture draws a body or a shadow in, by the picture's name (E24 L8;
    /// [`scenery_cells`]); 0 for a picture the table lacks: no scenery's of the original's.
    pub cells: u64,
}

impl TemplatePicture {
    /// Whether the original draws an object of this template on the map for a player: not an
    /// event's (class 26, never shown) nor the Grail's (class 36, buried when the game starts).
    /// A server tells a viewer no picture of the others (ADR-0018 point 8; E24 M8 T2b2).
    #[must_use]
    pub const fn shown(&self) -> bool {
        !matches!(self.class, EVENT | GRAIL)
    }
}

/// The cells the scenery's picture `def` draws a body or a shadow in (E24 L8): bit 8 × row +
/// column for the cell so many columns left of and rows above the anchor, as
/// `h3_adventure::TileMask` has them. A map's file holds no picture's `.msk`, which says where the
/// original draws an object (`msk_load` 0x514610, the placement 0x505B20): the original's, from
/// its archives ([`cells::CELLS`]); 0 for any other name.
#[must_use]
pub fn scenery_cells(def: &str) -> u64 {
    let name = def.to_ascii_lowercase();
    let name = name.strip_suffix(".def").unwrap_or(&name);
    cells::CELLS
        .binary_search_by(|&(picture, _)| picture.cmp(name))
        .map_or(0, |i| cells::CELLS[i].1)
}

/// The event's class.
const EVENT: u32 = 26;
/// The Grail's class.
const GRAIL: u32 = 36;

/// An object of the static layer as a client draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectPicture {
    /// Its anchor: the template's bottom right corner (it may lie past the map's top and left).
    pub anchor: Pos,
    /// Its template, an index into [`Pictures::templates`].
    pub template: u32,
}

/// Why a raw map has no picture layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PicturesError {
    /// The terrain holds a number of tiles other than its size and levels give (the reader's
    /// maps never do).
    Tiles {
        /// The count the size and levels give.
        expected: usize,
        /// The count held.
        found: usize,
    },
    /// The template at this index names a DEF that is empty or not printable ASCII.
    Name(usize),
    /// The object at this index (in the file's order) names a template the map does not have.
    Template(usize),
}

impl fmt::Display for PicturesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tiles { expected, found } => {
                write!(f, "the terrain has {found} tiles, not {expected}")
            }
            Self::Name(t) => write!(f, "template {t}: its DEF's name is not printable ASCII"),
            Self::Template(o) => write!(f, "object {o} names a template the map does not have"),
        }
    }
}

impl std::error::Error for PicturesError {}

/// The picture layer of a raw map.
///
/// # Errors
/// [`PicturesError`]: the tiles do not fill the levels, a template's DEF name is not a name, or
/// an object names a missing template.
pub fn pictures(map: &RawMap) -> Result<Pictures, PicturesError> {
    let terrain = &map.terrain;
    let expected = terrain
        .size
        .saturating_mul(terrain.size)
        .saturating_mul(terrain.levels);
    if terrain.tiles.len() != expected {
        return Err(PicturesError::Tiles {
            expected,
            found: terrain.tiles.len(),
        });
    }
    let templates = map
        .templates
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let name = t.def.as_bytes();
            if name.is_empty() || !name.iter().all(u8::is_ascii_graphic) {
                return Err(PicturesError::Name(i));
            }
            let def: String = name.iter().map(|&b| char::from(b)).collect();
            Ok(TemplatePicture {
                cells: scenery_cells(&def),
                def,
                passable: t.passable,
                visitable: t.visitable,
                class: t.class,
                subclass: t.subclass,
                priority: t.priority,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut objects = Vec::new();
    for (i, object) in map.objects.iter().enumerate() {
        let template = usize::try_from(object.template)
            .ok()
            .and_then(|t| templates.get(t))
            .ok_or(PicturesError::Template(i))?;
        if in_static_layer(template.class) {
            objects.push(ObjectPicture {
                anchor: object.pos,
                template: object.template,
            });
        }
    }
    Ok(Pictures {
        size: terrain.size,
        levels: terrain.levels,
        tiles: terrain.tiles.clone(),
        templates,
        objects,
    })
}
