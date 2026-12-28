//! The map's tiles one by one, each pass's pieces of a tile in a picture of its own (E24 M6 T6g,
//! design-m6 §6.46, *provisional*): what the view of the world draws and makes smaller
//! (`view_world_draw` 0x5FC4C0's passes 0x5FA1E0 to 0x5F82E0; [`crate::world`] lays them out,
//! [`crate::compose::Reduced`] draws them). The passes are the view's own ([`super::View`]), each
//! tile's pieces placed at one corner ([`Tiles::corner`]) and cut to one tile there, with the
//! world's differences:
//!
//! - **no shadow** (pass 5, 0x5F8BE0): it darkens the tile's picture just cleared to 0, which stays
//!   0, the colour the copy skips;
//! - **a road in its own tile**, not `road_offset` lower (0x5F95B0);
//! - **a flat object plain**: its flag runs skipped, the owned classes' too (0x5F9ED0:
//!   `def_draw_flagged_plain`);
//! - **the bodies' layers 0 to 5** (0x5F8898), the last the view's own pass draws one more of;
//! - **on a tile the viewer has not explored** (Expert View Earth) the ground, the flat objects and
//!   the bodies of the decorations alone, no hero and no boat;
//! - **no unexplored tile's piece** (0x5F9940 draws none: an explored tile's is nothing, another
//!   returns before it).

use alloc::vec::Vec;

use h3_render::Bugs;

use super::{
    Draw, MAX_LAYER, Pass, SLOTS, Scene, SceneError, Standing, TileIndex, View, ViewAt,
    check_hero_frames, check_view, cycles, standing,
};
use crate::art::{Layer, MapArt, TileArt};
use crate::layout::AdventureLayout;
use crate::live::{Explored, Live};
use crate::minimap::{self, Base};
use crate::objects::{self, Shapes};
use crate::record::Record;
use crate::tables::Tables;

/// A level's tiles, looked up as the view's passes look them up.
pub(crate) struct Tiles<'a> {
    view: View<'a>,
    /// The classes drawn on a tile the viewer has not explored; none: every object there.
    decorations: Option<&'a [u32]>,
}

/// What stands on a tile for the original's class of it (its +0x1E): a hero or a boat hides the
/// object beneath (`hero_show` 0x4D75D0, D-99).
pub(crate) enum On {
    /// A hero of this owner.
    Hero(u8),
    /// An empty boat.
    Boat,
    /// What the tile records ([`crate::record`]), with its object's owner.
    Object(Record, Option<u8>),
}

/// A flat piece without its owner's colour (`def_draw_flagged_plain`, 0x5F9ED0).
pub(crate) fn plain(draw: &mut Draw) {
    if let Draw::Piece { flag, .. } = draw {
        *flag = None;
    }
}

impl<'a> Tiles<'a> {
    /// Level `index.level()`'s tiles, every object of an unexplored one drawn when `decorations`
    /// is none, else those of its classes.
    ///
    /// # Errors
    /// As [`super::scene_in`]'s: a live part that does not fit the map, a hero's or boat's DEF
    /// without frames.
    #[expect(clippy::too_many_arguments, reason = "scene_in's")]
    pub(crate) fn new(
        index: &'a TileIndex,
        art: &'a MapArt,
        live: &'a Live,
        tables: &'a Tables,
        layout: &'a AdventureLayout,
        shapes: &'a Shapes,
        decorations: Option<&'a [u32]>,
        bugs: Bugs,
    ) -> Result<Self, SceneError> {
        let at = ViewAt {
            x: 0,
            y: 0,
            z: index.level(),
        };
        check_view(art, live, at)?;
        check_hero_frames(live, tables, shapes, at.z)?;
        Ok(Self {
            view: View {
                art,
                live,
                tables,
                layout,
                shapes,
                index,
                standing: standing(live, at.z),
                lifted: None,
                arrows: alloc::collections::BTreeMap::new(),
                at,
                bugs,
            },
            decorations,
        })
    }

    /// Where a tile's pieces are placed: the view's clip's top-left corner (the clip cuts nothing
    /// of the tile there).
    pub(crate) fn corner(&self) -> [i32; 2] {
        let [left, top, ..] = self.view.layout.view.clip;
        [left, top]
    }

    /// Each pass's pieces of the tile (`x`, `y`) of the map, in the passes' order (the terrain,
    /// the river, the road, the flat objects, the bodies): an explored one's, or as Expert View
    /// Earth shows another. A pass that draws nothing there gives an empty list.
    ///
    /// # Errors
    /// [`SceneError::Code`]: a terrain, river or road code the tables lack.
    pub(crate) fn passes(
        &self,
        x: i32,
        y: i32,
        explored: bool,
    ) -> Result<[Vec<Draw>; 5], SceneError> {
        let view = &self.view;
        let place = self.corner();
        let mut out: [Vec<Draw>; 5] = Default::default();
        let Some(tile) = view.art.tile(x, y, view.at.z) else {
            return Ok(out);
        };
        let layers = [
            (Layer::Terrain, Some(tile.terrain)),
            (Layer::River, tile.river),
            (Layer::Road, tile.road),
        ];
        for (layer, piece) in layers {
            let code = piece.map(|p| p.code);
            if let Some(code) = code.filter(|c| !view.tables.layer(layer).contains_key(c)) {
                return Err(SceneError::Code {
                    layer,
                    code,
                    at: [x, y],
                });
            }
        }
        view.terrain(x, y, place, &mut out[0]);
        view.river(x, y, place, &mut out[1]);
        if let (Some(road), Some(clip)) = (tile.road, view.clip(place, 0)) {
            out[2].push(Draw::Piece {
                pass: Pass::Road,
                def: view.def(Layer::Road, road.code).into(),
                group: 0,
                frame: u32::from(road.picture),
                x: place[0],
                y: place[1],
                mirror_x: road.mirror_x,
                mirror_y: road.mirror_y,
                clip,
                flag: None,
            });
        }
        view.flat(x, y, place, &mut out[3]);
        out[3].iter_mut().for_each(plain);
        self.bodies(x, y, explored, &mut out[4]);
        Ok(out)
    }

    /// The bodies' pass of a tile (0x5F82E0): the view's ([`View::bodies`]) with its layers to 5,
    /// on an unexplored one its decorations' alone.
    fn bodies(&self, x: i32, y: i32, explored: bool, out: &mut Vec<Draw>) {
        let view = &self.view;
        let place = self.corner();
        let clip = view.clip(place, 0).unwrap_or_default();
        let entries = view.index.lists.at(x, y);
        if entries.is_empty() && explored {
            view.standing(x, y, place, out, Pass::Body, 0..SLOTS);
            return;
        }
        for layer in 0..MAX_LAYER {
            for entry in entries.iter().filter(|e| e.layer == layer) {
                let drawn = explored
                    || self.decorations.is_none_or(|classes| {
                        objects::class(view.art, view.live, entry.object)
                            .is_some_and(|c| classes.contains(&c))
                    });
                if drawn {
                    out.extend(view.object_piece(entry, place, clip, Pass::Body));
                }
            }
            let slots = match layer {
                1 => 0..3,
                2 => 3..SLOTS,
                _ => continue,
            };
            if explored {
                view.standing(x, y, place, out, Pass::Body, slots);
            }
        }
    }

    /// What the tile (`x`, `y`) holds for its class; none off the map.
    pub(crate) fn on(&self, x: i32, y: i32) -> Option<On> {
        let view = &self.view;
        let tile = view.art.tile(x, y, view.at.z)?;
        Some(match view.standing.get(&(x, y)) {
            Some(Standing::Hero(hero)) => On::Hero(hero.owner),
            Some(Standing::Boat(_)) => On::Boat,
            None => self.recorded(x, y, tile),
        })
    }

    /// What the tile (`x`, `y`) records beneath the hero standing on it; none without a hero.
    pub(crate) fn beneath(&self, x: i32, y: i32) -> Option<On> {
        let view = &self.view;
        let hero = matches!(view.standing.get(&(x, y)), Some(Standing::Hero(_)));
        let tile = view.art.tile(x, y, view.at.z).filter(|_| hero);
        tile.map(|tile| self.recorded(x, y, tile))
    }

    /// What `tile`, at (`x`, `y`), records, with its object's owner.
    fn recorded(&self, x: i32, y: i32, tile: &TileArt) -> On {
        let view = &self.view;
        let entries = view.index.lists.at(x, y);
        let record = view
            .tables
            .records
            .record(view.art, view.live, tile, entries);
        let owner = (record.object)
            .and_then(|o| view.live.objects.get(o))
            .and_then(|o| o.owner);
        On::Object(record, owner)
    }

    /// The level's minimap's tiles with `explored` in place of the live part's explored tiles, its
    /// objects and heroes there in their colours; none without the layout's area.
    pub(crate) fn minimap(&self, explored: Explored) -> Option<minimap::Tiles> {
        let view = &self.view;
        let live = Live {
            explored,
            ..view.live.clone()
        };
        let lists = &view.index.lists;
        let base = Base::build(
            view.art,
            &live,
            view.tables,
            view.layout,
            lists,
            view.at.z,
            view.bugs,
        );
        base.map(|base| base.tiles(&live, view.tables, None))
    }

    /// A scene of `draws` with no view, drawn with the tables' flag palette and the moment's
    /// cycles.
    pub(crate) fn scene(&self, draws: Vec<Draw>) -> Scene {
        Scene {
            draws,
            view: None,
            cycles: cycles(self.view.tables, self.view.live.moment),
            flags: self.view.tables.map.owners.palette.clone(),
            bugs: self.view.bugs,
        }
    }
}
