//! View Earth's and View Air's world view on the wire (E12 T34b, v147; ADV-INF-010, ADV-INF-011,
//! E12 decision 76, E12's increment 3 design note §48): what [`super::AdventureEvent::WorldViewed`]
//! shows its caster's owner. The engine's event names the view and holds none; the session builds
//! it from the game after the command (`h3_adventure::AdventureState::world_view`, the cast changes
//! nothing it reads) and adds the map's pictures Expert View Earth draws on the ground it shows,
//! when its host gave it the map's. Nothing lasts: a fold keeps none of it (the original's view
//! sets no explored tile and no mark).
//!
//! Only what the viewer's team has not explored is told: what it explored is in its view already
//! (the original draws both; the client merges). A tile's ground and its pictures travel as the
//! views' do, packed: the distinct values once, then a place per tile of the whole map in tile
//! order (level, row, column), 0 for a tile not shown, the trailing 0s left out.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{Pos, TemplatePicture, TilePicture};
use crate::wire::WireU64;

/// Which spell's view (`h3_adventure::AdventureSpell::ViewEarth` or `ViewAir`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldSpell {
    /// View Earth: the resource piles, from Advanced the mines, at Expert the ground.
    Earth,
    /// View Air: the artifacts, from Advanced the heroes, at Expert the towns.
    Air,
}

/// A world view (`h3_adventure::WorldView`): what the viewer's team has not explored, both levels.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldView {
    /// The symbols in tile order: at most one a tile under `ADV-QUIRK-88` (`faithful`: a hero
    /// stands for its tile); without it (`strict-fixed`) a hero's tile may hold two, the object's
    /// then the hero's (E12 decision 79).
    pub sights: Vec<WorldSight>,
    /// Expert View Earth's grounds: the distinct grounds of [`Self::ground`], in the order it
    /// first uses them; empty for every other cast.
    pub grounds: Vec<WorldGround>,
    /// Expert View Earth's ground (E12 decision 73): each tile of the map in tile order, its
    /// place in [`Self::grounds`] from 1, 0 for a tile the viewer's team explored; the trailing
    /// 0s left out; empty for every other cast.
    pub ground: Vec<u32>,
    /// Expert View Earth's flat objects (E12 decisions 73, 74; the packs' `[adventure_flat]`):
    /// each object still on the map of a flat type with a tile the viewer's team has not
    /// explored, in the map's order; empty for every other cast.
    pub flat: Vec<FlatObject>,
    /// The tiles the view's minimap colours beyond the explored ones (`h3_adventure::WorldMark`;
    /// E24 M6 T9): in tile order, one each.
    pub marks: Vec<WorldMark>,
    /// The map's pictures of what Expert View Earth draws there; empty for every other cast and
    /// in a session whose host gave no pictures.
    pub pictures: WorldPictures,
}

/// A symbol of a world view (`h3_adventure::WorldSight`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldSight {
    /// The tile: an object's entrance, or a hero's tile.
    pub pos: Pos,
    /// What stands there.
    pub kind: SightKind,
    /// The owner whose colour it is drawn in: a hero's, an owned mine's or town's; none for a
    /// neutral one, a pile and an artifact.
    pub owner: Option<u8>,
}

/// A tile of a world view's minimap in an owner's colour (`h3_adventure::WorldMark`; E24 M6 T9): a
/// tile a shown mine or town is recorded on, or a shown hero's. The colour alone, as the original's
/// minimap has it: not of what, nor which tiles are one object's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldMark {
    /// The tile.
    pub pos: Pos,
    /// The owner, none a neutral one's.
    pub owner: Option<u8>,
}

/// What a world view's symbol shows (`h3_adventure::SightKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SightKind {
    /// A resource pile (View Earth).
    Pile {
        /// The resource's handle.
        resource: u16,
    },
    /// A mine (View Earth from Advanced).
    Mine {
        /// The resource's handle.
        resource: u16,
    },
    /// An abandoned mine, never its resource (View Earth from Advanced; E12 decision 75: the
    /// original draws the wood pile's symbol, `ADV-QUIRK-87`).
    AbandonedMine,
    /// An artifact, never a Spell Scroll (View Air).
    Artifact,
    /// A hero on the map (View Air from Advanced).
    Hero,
    /// A town (View Air at Expert).
    Town,
}

/// A tile's ground as Expert View Earth shows it (`h3_adventure::WorldGround`), as a fringe's
/// [`super::Tile::Ground`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldGround {
    /// The terrain's handle.
    pub terrain: u16,
    /// The road's handle, if any.
    pub road: Option<u16>,
    /// The river's handle, if any.
    pub river: Option<u16>,
}

/// A flat object as Expert View Earth shows it (`h3_adventure::FlatObject`): named as a view's
/// [`super::Object`], by its type and anchor, with its masks; drawn plain (no owner's colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlatObject {
    /// The object's type handle.
    pub object_type: u16,
    /// Its anchor.
    pub anchor: Pos,
    /// The tiles no hero enters, laid out as [`super::Object::blocked`].
    pub blocked: WireU64,
    /// The tiles a hero visits it from, laid out likewise.
    pub visitable: WireU64,
    /// The tiles its picture is drawn on beyond those, laid out likewise.
    pub drawn: WireU64,
}

/// The map's pictures Expert View Earth draws (E12 T34b): the original's `view_world_draw`
/// (0x5FC4C0) draws on a tile the viewer has not explored its terrain, river and road, every
/// flat template and the decorations' bodies and shadows, never another object. The session reads
/// them from its host's map; they are kept by nobody (never a viewer's told pictures).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldPictures {
    /// The distinct tile pictures of [`Self::tiles`], in the order it first uses them: the map's
    /// tile records whole (terrain, river, road, mirrors).
    pub palette: Vec<TilePicture>,
    /// Each tile's picture as [`WorldView::ground`] shows the tile, its place in
    /// [`Self::palette`] from 1, 0 for a tile not shown; the trailing 0s left out.
    pub tiles: Vec<u32>,
    /// The templates of [`Self::objects`], numbered by their place, in the order they first use
    /// them.
    pub templates: Vec<TemplatePicture>,
    /// The objects of the map's file drawn on the ground shown, in the map's order: each
    /// decoration (an object no view shows: a tree, a mountain) with a tile among them (its
    /// masks' and its anchor's, as the session's scenery, `TWN-STUB-26`), and each of
    /// [`WorldView::flat`] that is the file's (an object added in play has no picture there).
    pub objects: Vec<WorldObject>,
}

/// An object a world view draws ([`WorldPictures::objects`]): on the wire the array `[x, y, level,
/// template]`: its anchor's column, row and level on the map, then its template by its number in
/// [`WorldPictures::templates`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldObject(pub u16, pub u16, pub u8, pub u32);

impl WorldObject {
    /// Its anchor on the map.
    pub const fn anchor(&self) -> Pos {
        Pos {
            x: self.0,
            y: self.1,
            level: self.2,
        }
    }

    /// Its template's number in [`WorldPictures::templates`].
    pub const fn template(&self) -> u32 {
        self.3
    }
}
