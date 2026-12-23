//! The view of the world (E24 M6 T6g, design-m6 §6.46, *provisional*): what the original opens for
//! View Earth and View Air (`adventure_spell` 0x41C490's cases 3 and 5) and for the plain view
//! (V, the adventure options' first button): `view_world_run` 0x5FBF90, its dialog 0x5FA600 over
//! the whole screen. The map drawn small in the view's place (`view_world_draw` 0x5FC4C0,
//! [`crate::compose::reduced`]), a symbol on every town, hero, artifact, mine and resource pile the
//! viewer has explored and on those the spell reveals, the minimap at the shown part with its
//! box, and the panel at the right: the three zooms, the legend, the puzzle map, the level, OK.
//!
//! - **What a spell reveals** ([`Reveals::of`], 0x5FBFE4 to 0x5FC03C): View Earth the piles, from
//!   Advanced the mines, at Expert the ground of the unexplored tiles too; View Air the artifacts,
//!   from Advanced the heroes, at Expert the towns; the plain view nothing. The minimap shows the
//!   revealed mines, heroes and towns as well (its three flags).
//! - **The window** ([`Open`]): opened at the middle zoom around the adventure view's middle, the
//!   part shown held inside the map ([`Part`]); a zoom's button keeps the middle, the level's
//!   changes the level alone, a press or a drag on the minimap centres the part there; no key
//!   scrolls it. OK, Enter and Escape close it. It has no hint and no help.
//! - **What it is drawn from** ([`Source`]): the map's art and live part, whole for a recording
//!   (the revealed things read off it), or play's view, which holds only what the viewer has
//!   explored, with what the engine told of the rest ([`Told`]: the cast's `WorldViewed`).
//! - **What stays of the last drawing** ([`Canvas`]): the original draws into the back buffer and
//!   shows it whole at a zoom's and the level's change, but at the minimap's only the area's
//!   rectangle; a symbol whose tile lies at the area's top reaches 8 pixels above it (its clip is
//!   not the area's, MCL-Q245) and stays there until the adventure screen is drawn again.

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::input::{Did, Input};
use h3_ui::press::Samples;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{self, Dialog, Item, Shown, State};
use serde::Deserialize;

use crate::art::MapArt;
use crate::batch::{self, Batch};
use crate::casts::{VIEW_AIR, VIEW_EARTH};
use crate::compose::ComposeError;
use crate::compose::reduced::{self, Cell, Reduced};
use crate::layout::AdventureLayout;
use crate::live::{Explored, Live};
use crate::minimap::{self, Colour, divided, scaled};
use crate::objects::Shapes;
use crate::panels;
use crate::scene::cells::{On, Tiles};
use crate::scene::{Draw, Pass, Scene, SceneError, TileIndex, ViewAt};
use crate::tables::Tables;

pub mod told;

pub use told::Told;

/// The window's items by the ids of the original's constructor (0x5FA600) but the level's two
/// buttons' (both −1 there) and the legend's symbols' (all 21).
pub mod id {
    /// The first of the legend's symbols: 19, in `VWsymbol.def`'s order.
    pub const LEGEND: u16 = 100;
    /// The puzzle map's button.
    pub const PUZZLE: u16 = 19;
    /// The underground's button, shown on the surface of a map of two levels.
    pub const DOWN: u16 = 22;
    /// The surface's, shown underground.
    pub const UP: u16 = 23;
    /// OK (0x7802).
    pub const OK: u16 = 30722;
}

/// The string catalogue's keys of the window's texts by their items (`clients/text/keys.toml`):
/// the title (GENRLTXT 612) and the legend's (613 to 626).
pub const TEXTS: [(u16, &str); 15] = [
    (15, "map.world.title"),
    (0, "map.world.town"),
    (1, "map.world.hero"),
    (2, "map.world.artifact"),
    (3, "map.world.teleporter"),
    (4, "map.world.gate"),
    (12, "map.world.mine"),
    (13, "map.world.resource"),
    (6, "map.world.wood"),
    (7, "map.world.mercury"),
    (8, "map.world.ore"),
    (9, "map.world.sulfur"),
    (10, "map.world.crystal"),
    (11, "map.world.gems"),
    (5, "map.world.gold"),
];

/// The hotkeys (the constructor's lists of scan codes): 1, 2 and 4 the zooms, P the puzzle map,
/// Escape and Enter OK.
const KEYS: [(u8, u16); 6] = [
    (2, 16),
    (3, 17),
    (5, 18),
    (0x19, id::PUZZLE),
    (ESCAPE, id::OK),
    (RETURN, id::OK),
];

/// The view of the world's layout (`clients/map/layouts/adventure.toml`, `[world]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldLayout {
    /// The rectangle the map is drawn in, black first (left, top, right, bottom; the last two
    /// exclusive).
    pub area: [i32; 4],
    /// The width and height the shown tiles are counted in and centred on, from the screen's left
    /// and `down` below its top.
    pub room: [i32; 2],
    /// How much lower the rows lie than the room centres them.
    pub down: i32,
    /// The symbols' DEF.
    pub symbols: String,
    /// The rectangle the original cuts the symbols to (MCL-Q245; the client's profile `area`).
    pub symbols_area: [i32; 4],
    /// The symbols' blocks: the eight colours', then no owner's.
    pub owners: u32,
    /// The frames of a block.
    pub block: u32,
    /// The towns.
    pub towns: Kind,
    /// The heroes.
    pub heroes: Kind,
    /// The artifacts.
    pub artifacts: Kind,
    /// The mines, by their subclass.
    pub mines: Kind,
    /// The resource piles, by their subclass.
    pub piles: Kind,
    /// The classes drawn on an unexplored tile at Expert View Earth (the original's decorations).
    pub decorations: Vec<u32>,
    /// The zoom the window opens at, among `zooms`.
    pub opens: usize,
    /// The zooms.
    pub zooms: Vec<Zoom>,
    /// The window's items.
    pub dialog: Dialog,
}

/// A kind of symbol.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    /// Its classes as the game loads them.
    pub classes: Vec<u32>,
    /// Its frame in a block (a mine's and a pile's the first, its subclass added).
    pub frame: u32,
}

/// A zoom.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zoom {
    /// Its button.
    pub button: u16,
    /// A tile's side in pixels.
    pub side: i32,
    /// The tile's pixel each of the side's takes.
    pub lines: Vec<i32>,
    /// How far left of and above a tile its symbol's 32 × 32 lies.
    pub shift: i32,
    /// The minimap's box's frame by the map's side.
    pub boxes: Vec<BoxOf>,
    /// Any other side's.
    #[serde(rename = "box")]
    pub other: u32,
}

/// The minimap's box on a map of a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoxOf {
    /// The side.
    pub size: usize,
    /// Its frame; none: no box.
    #[serde(default)]
    pub frame: Option<u32>,
    /// The frame of the part's own size in the client's profile, where the original's is not
    /// (MCL-Q247).
    #[serde(default)]
    pub fixed: Option<u32>,
}

impl Zoom {
    /// The minimap's box's frame on a map of `side` tiles, if one is drawn.
    #[must_use]
    pub fn box_on(&self, side: usize, bugs: Bugs) -> Option<u32> {
        (self.boxes.iter())
            .find(|b| b.size == side)
            .map_or(Some(self.other), |b| match bugs {
                Bugs::Fixed => b.fixed.or(b.frame),
                Bugs::Original => b.frame,
            })
    }
}

impl WorldLayout {
    /// The layout with its items' loops written out.
    #[must_use]
    pub fn expanded(self) -> Self {
        Self {
            dialog: self.dialog.expanded(),
            ..self
        }
    }

    /// Whether a rule is broken: a zoom to open at, each zoom a tile's lines as many as its side
    /// and inside a tile.
    ///
    /// # Errors
    /// The rule broken.
    pub fn check(&self) -> Result<(), String> {
        if self.opens >= self.zooms.len() {
            return Err(alloc::format!(
                "the world view opens at no zoom {}",
                self.opens
            ));
        }
        for zoom in &self.zooms {
            let as_many = i32::try_from(zoom.lines.len()) == Ok(zoom.side) && zoom.side > 0;
            if !as_many || zoom.lines.iter().any(|l| !(0..32).contains(l)) {
                return Err(alloc::format!(
                    "the world view's zoom of {} pixels: its lines {:?}",
                    zoom.side,
                    zoom.lines
                ));
            }
        }
        Ok(())
    }
}

/// A symbol's side.
const SYMBOL: i32 = 32;

impl WorldLayout {
    /// Where a symbol whose corner is `at` is drawn and the rectangle it is cut to; none for one
    /// cut whole. The original's (0x5F73E0 to 0x5F74EF, MCL-Q245) cuts it to `symbols_area` by
    /// skipping its first columns and rows, but draws what is left from its corner still, so that a
    /// symbol cut at the left or the top lies as much farther out over the frame; the client's
    /// profile cuts it to the map's own `area` in its place.
    #[must_use]
    pub fn symbol_at(&self, at: [i32; 2], bugs: Bugs) -> Option<([i32; 2], [i32; 4])> {
        if bugs == Bugs::Fixed {
            return Some((at, self.area));
        }
        let [left, top, right, bottom] = self.symbols_area;
        // The rows or columns skipped, and how many of them are drawn.
        let cut = |at: i32, from: i32, to: i32| {
            let skipped = from.saturating_sub(at).max(0);
            let count = (SYMBOL.saturating_sub(skipped)).min(to.saturating_sub(at.max(from)));
            (count > 0).then_some((skipped, count))
        };
        let (columns, width) = cut(at[0], left, right)?;
        let (rows, height) = cut(at[1], top, bottom)?;
        let place = [at[0].saturating_sub(columns), at[1].saturating_sub(rows)];
        let clip = [
            at[0].max(0),
            at[1].max(0),
            at[0].saturating_add(width),
            at[1].saturating_add(height),
        ];
        Some((place, clip))
    }
}

/// What a cast reveals of what the viewer has not explored (0x6AAB68 to 0x6AAC30's six flags).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reveals {
    /// The resource piles.
    pub piles: bool,
    /// The mines.
    pub mines: bool,
    /// The ground.
    pub ground: bool,
    /// The artifacts.
    pub artifacts: bool,
    /// The heroes.
    pub heroes: bool,
    /// The towns.
    pub towns: bool,
}

impl Reveals {
    /// What the original's `spell` cast at `mastery` (0 none to 3 Expert) reveals: View Earth
    /// (3) and View Air (5); nothing without a spell, the plain view, or for another.
    #[must_use]
    pub fn of(spell: Option<(u8, u8)>) -> Self {
        match spell {
            Some((VIEW_EARTH, mastery)) => Self {
                piles: true,
                mines: mastery >= 2,
                ground: mastery >= 3,
                ..Self::default()
            },
            Some((VIEW_AIR, mastery)) => Self {
                artifacts: true,
                heroes: mastery >= 2,
                towns: mastery >= 3,
                ..Self::default()
            },
            _ => Self::default(),
        }
    }
}

/// The part of the map shown (0x5FC240).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    /// Its corner's tile and level.
    pub corner: ViewAt,
    /// Its columns and rows.
    pub tiles: [i32; 2],
    /// Its corner's place in the room.
    pub origin: [i32; 2],
}

impl Part {
    /// The part around the tile `middle` at `zoom` on a map of `side` tiles: as many tiles as the
    /// room holds and the map has, their middle there where the map allows.
    #[must_use]
    pub fn around(layout: &WorldLayout, zoom: &Zoom, side: i32, middle: ViewAt) -> Self {
        let fit = |room: i32| room.checked_div(zoom.side).unwrap_or(0).min(side);
        let tiles = layout.room.map(fit);
        let corner = |at: i32, count: i32| {
            if count == side {
                0
            } else {
                at.saturating_sub(count >> 1)
                    .clamp(0, side.saturating_sub(count).max(0))
            }
        };
        let origin =
            |k: usize| layout.room[k].saturating_sub(tiles[k].saturating_mul(zoom.side)) >> 1;
        Self {
            corner: ViewAt {
                x: corner(middle.x, tiles[0]),
                y: corner(middle.y, tiles[1]),
                z: middle.z,
            },
            tiles,
            origin: [origin(0), origin(1)],
        }
    }

    /// The tile it is centred on.
    #[must_use]
    pub const fn middle(&self) -> ViewAt {
        ViewAt {
            x: self.corner.x.saturating_add(self.tiles[0] >> 1),
            y: self.corner.y.saturating_add(self.tiles[1] >> 1),
            z: self.corner.z,
        }
    }

    /// Whether the whole level shows: the minimap's press then does nothing (0x5FCD8B).
    #[must_use]
    pub fn whole(&self, side: i32) -> bool {
        self.tiles == [side, side]
    }

    /// The place on the screen of the tile (`x`, `y`) of the map.
    fn place(&self, layout: &WorldLayout, zoom: &Zoom, [x, y]: [i32; 2]) -> [i32; 2] {
        let along = |at: i32, corner: i32| at.saturating_sub(corner).saturating_mul(zoom.side);
        [
            self.origin[0].saturating_add(along(x, self.corner.x)),
            self.origin[1]
                .saturating_add(along(y, self.corner.y))
                .saturating_add(layout.down),
        ]
    }
}

/// What the window is drawn from.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// The map's art.
    pub art: &'a MapArt,
    /// Its live part, the selected hero on its tile.
    pub live: &'a Live,
    /// Its objects' and heroes' shapes.
    pub shapes: &'a Shapes,
    /// Its levels' objects by their tiles.
    pub index: &'a [TileIndex],
    /// The tables.
    pub tables: &'a Tables,
    /// The adventure screen's layout.
    pub layout: &'a AdventureLayout,
    /// What the engine told of the tiles the viewer has not explored (play's); none: the art and
    /// the live part hold the whole map.
    pub told: Option<&'a Told>,
    /// Whether an explored tile shows the object beneath a hero too, its symbol under the hero's
    /// (the game's profile without `ADV-QUIRK-88`, as the engine tells an unexplored one: MCL-Q249
    /// (b)); else the hero stands for its tile, as the original (D-99).
    pub beneath: bool,
    /// The original's drawing bugs fixed or reproduced (the objects', as the view's).
    pub bugs: Bugs,
}

/// The window's drawing at a moment: what the original draws into the back buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The map's tiles.
    pub tiles: Reduced,
    /// The minimap, then the symbols and the view's gems.
    pub over: Scene,
}

impl Picture {
    /// Every asset it draws, upper-cased.
    #[must_use]
    pub fn names(&self) -> alloc::collections::BTreeSet<String> {
        let mut names = batch::names(&self.tiles.scene);
        names.extend(batch::names(&self.over));
        names
    }
}

impl Source<'_> {
    /// The picture of `part` at `zoom` for a cast that reveals `reveals`.
    ///
    /// # Errors
    /// As [`crate::scene::scene`]'s.
    pub fn picture(
        &self,
        part: &Part,
        zoom: &Zoom,
        reveals: Reveals,
    ) -> Result<Picture, SceneError> {
        let world = &self.layout.world;
        let z = part.corner.z;
        let own = self.tiles(self.index, self.art, self.live, self.shapes, z, true)?;
        // The unexplored tiles' ground: the map's own, or what the engine told of it, at the
        // moment of the rest.
        let told = self.told.and_then(|told| told.ground.as_ref()).map(|g| {
            let live = Live {
                moment: self.live.moment,
                ..g.live.clone()
            };
            (g, live)
        });
        let ground = match &told {
            Some((g, live)) => Some((*g, self.tiles(&g.index, &g.art, live, &g.shapes, z, false)?)),
            None => None,
        };
        let mut passes: [Vec<([i32; 2], Vec<Draw>)>; 5] = Default::default();
        let mut symbols = Vec::new();
        for [x, y] in around(part) {
            let place = part.place(world, zoom, [x, y]);
            let explored = self.live.explored.explored(x, y, z);
            let pieces = if explored {
                Some(own.passes(x, y, true))
            } else if !reveals.ground {
                None
            } else if self.told.is_none() {
                Some(own.passes(x, y, false))
            } else {
                match &ground {
                    Some((told, tiles)) if told.shows(x, y, z) => Some(tiles.passes(x, y, false)),
                    _ => None,
                }
            };
            let pieces = pieces.transpose()?;
            for (pass, pieces) in passes.iter_mut().zip(pieces.into_iter().flatten()) {
                if !pieces.is_empty() {
                    pass.push((place, pieces));
                }
            }
            let whole = self.told.is_none();
            if explored || whole {
                let shown = |shown| explored || shown;
                let beneath = self.beneath.then(|| own.beneath(x, y)).flatten();
                for on in beneath.into_iter().chain(own.on(x, y)) {
                    symbols.extend(self.symbol(on, [x, y], shown, reveals));
                }
            }
            if let (false, Some(told)) = (explored, self.told) {
                let sights = told.sights_at(x, y, z).iter();
                symbols.extend(sights.map(|s| ([x, y], s.frame, s.owner)));
            }
        }
        let mut draws = Vec::new();
        let mut cells = Vec::new();
        for (at, pieces) in passes.into_iter().flatten() {
            let from = draws.len();
            draws.extend(pieces);
            cells.push(Cell {
                at,
                pieces: from..draws.len(),
            });
        }
        let mut over: Vec<Draw> = self.minimap(&own, part, zoom, reveals);
        over.extend(symbols.into_iter().filter_map(|(tile, frame, owner)| {
            let at = part.place(world, zoom, tile);
            let cut = world.symbol_at(at.map(|v| v.saturating_sub(zoom.shift)), self.bugs);
            cut.map(|([x, y], clip)| Draw::Piece {
                // The plain drawer's literal pixels, its runs skipped (0x47BCF0), as the gems'.
                pass: Pass::Path,
                def: world.symbols.clone(),
                group: 0,
                frame: world.frame(frame, owner),
                x,
                y,
                mirror_x: false,
                mirror_y: false,
                clip,
                flag: None,
            })
        }));
        over.extend(self.layout.view.gems.iter().map(|gem| Draw::Gem {
            def: gem.def.clone(),
            frame: u32::from(self.live.viewer),
            x: gem.at[0],
            y: gem.at[1],
        }));
        Ok(Picture {
            tiles: Reduced {
                scene: own.scene(draws),
                cells,
                lines: zoom.lines.clone(),
                corner: own.corner(),
                area: world.area,
            },
            over: own.scene(over),
        })
    }

    /// Level `z`'s tiles of `art`; the unexplored ones' objects the original's decorations alone
    /// where the art holds the whole map (`whole`).
    fn tiles<'s>(
        &'s self,
        index: &'s [TileIndex],
        art: &'s MapArt,
        live: &'s Live,
        shapes: &'s Shapes,
        z: u8,
        whole: bool,
    ) -> Result<Tiles<'s>, SceneError> {
        let index = index.get(usize::from(z)).ok_or(SceneError::Level(z))?;
        let decorations = whole.then_some(self.layout.world.decorations.as_slice());
        Tiles::new(
            index,
            art,
            live,
            self.tables,
            self.layout,
            shapes,
            decorations,
            self.bugs,
        )
    }

    /// The symbol of what `on` a tile of the map stands for it (`view_world_symbol` 0x5F80E0): an
    /// entrance's by the class the tile records, a hero's on its own, none for the kinds `shown`
    /// refuses (given whether the cast reveals it), a hero or a boat hiding the object beneath
    /// (D-99; [`Source::beneath`]).
    fn symbol(
        &self,
        on: On,
        [x, y]: [i32; 2],
        shown: impl Fn(bool) -> bool,
        reveals: Reveals,
    ) -> Option<([i32; 2], u32, Option<u8>)> {
        let world = &self.layout.world;
        let (frame, owner, revealed) = match on {
            On::Boat => return None,
            On::Hero(owner) => (world.heroes.frame, Some(owner), reveals.heroes),
            On::Object(record, _) if !record.entrance => return None,
            On::Object(record, owner) => {
                let of = |kind: &Kind| kind.classes.contains(&record.class);
                let owner = owner.filter(|_| self.tables.records.is_ownable(record.class));
                if of(&world.towns) {
                    (world.towns.frame, owner, reveals.towns)
                } else if of(&world.artifacts) {
                    (world.artifacts.frame, owner, reveals.artifacts)
                } else if of(&world.mines) {
                    let frame = world.mines.frame.saturating_add(record.subclass);
                    (frame, owner, reveals.mines)
                } else if of(&world.piles) {
                    let frame = world.piles.frame.saturating_add(record.subclass);
                    (frame, owner, reveals.piles)
                } else {
                    return None;
                }
            }
        };
        shown(revealed).then_some(([x, y], frame, owner))
    }

    /// The minimap at the part's corner (`minimap_draw` 0x412C40 with the cast's three reveals and
    /// the window open): the tiles the viewer has explored and those the revealed mines, heroes
    /// and towns record, then the box, its frame the zoom's on the map's side.
    fn minimap(&self, tiles: &Tiles<'_>, part: &Part, zoom: &Zoom, reveals: Reveals) -> Vec<Draw> {
        let z = part.corner.z;
        let world = &self.layout.world;
        let mut explored: Explored = self.live.explored.clone();
        if self.told.is_none() && (reveals.mines || reveals.heroes || reveals.towns) {
            let side = side(self.art);
            for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
                let shows = match tiles.on(x, y) {
                    Some(On::Hero(_)) => reveals.heroes,
                    Some(On::Object(record, _)) => {
                        let of = |kind: &Kind| kind.classes.contains(&record.class);
                        (reveals.mines && of(&world.mines)) || (reveals.towns && of(&world.towns))
                    }
                    _ => false,
                };
                if shows {
                    explored.set(x, y, z, true);
                }
            }
        }
        (tiles.minimap(explored)).map_or_else(Vec::new, |shown| self.mapped(shown, part, zoom))
    }

    /// The minimap's draws from the tiles `shown`, with what the engine told of the others.
    fn mapped(&self, mut shown: minimap::Tiles, part: &Part, zoom: &Zoom) -> Vec<Draw> {
        let z = part.corner.z;
        // stub: MCL-STUB-120 (a revealed mine's and town's entrance alone on play's minimap)
        if let Some(told) = self.told {
            let side = shown.look.side;
            for sight in told.sights.iter().filter(|s| s.at.z == z && s.mapped) {
                let at = usize::from(sight.at.y)
                    .saturating_mul(side)
                    .saturating_add(usize::from(sight.at.x));
                let colour = Colour::Owner(self.tables.map.owners.colour(sight.owner));
                shown.heroes.push((at, colour));
            }
        }
        let look = &shown.look;
        let area = [
            look.at[0],
            look.at[1],
            look.at[0].saturating_add(look.size[0]),
            look.at[1].saturating_add(look.size[1]),
        ];
        let minimap = &self.tables.map.minimap;
        let place = |at: i32, from: i32| {
            from.saturating_add(scaled(at.unsigned_abs(), minimap.scale(self.art.size)))
        };
        let radar = zoom
            .box_on(self.art.size, self.bugs)
            .map(|frame| Draw::Radar {
                def: minimap.radar.clone(),
                frame,
                at: [
                    place(part.corner.x, look.at[0]),
                    place(part.corner.y, look.at[1]),
                ],
                cut: [0, 0],
                area,
            });
        core::iter::once(Draw::Minimap(shown))
            .chain(radar)
            .collect()
    }
}

impl WorldLayout {
    /// A symbol's frame: `frame` of its owner's block, the last for none.
    fn frame(&self, frame: u32, owner: Option<u8>) -> u32 {
        let block = owner.map_or(self.owners.saturating_sub(1), u32::from);
        block.saturating_mul(self.block).saturating_add(frame)
    }
}

/// The tiles a drawing visits, rows outer, columns inner: the part's and one more on each side
/// (0x5FC4F8: from −1 to the counts), as each pass does.
fn around(part: &Part) -> impl Iterator<Item = [i32; 2]> {
    let ViewAt { x, y, .. } = part.corner;
    let [columns, rows] = part.tiles;
    (-1..=rows)
        .flat_map(move |r| (-1..=columns).map(move |c| [x.saturating_add(c), y.saturating_add(r)]))
}

/// A map's side.
fn side(art: &MapArt) -> i32 {
    i32::try_from(art.size).unwrap_or(i32::MAX)
}

/// What an input did to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing drawn.
    Nothing,
    /// An item drawn again (a button's press or release).
    Changed,
    /// The map drawn again and the screen shown: whole after a zoom's or the level's button, the
    /// area and the minimap alone after the minimap's press or drag.
    Drawn(Showing),
    /// The puzzle map's button.
    Puzzle,
    /// Closed (OK, Enter, Escape).
    Closed,
}

/// How much of the back buffer a drawing shows ([`Canvas`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Showing {
    /// All of it.
    All,
    /// The map's area and the minimap.
    Area,
}

/// The window open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The items: the level's buttons of the level shown alone.
    dialog: Dialog,
    shown: Shown,
    input: Input,
    samples: Samples,
    zoom: usize,
    part: Part,
    /// The map's side and whether it has two levels.
    side: i32,
    levels: usize,
    /// The mouse holds the minimap: its area on the screen (its corner, its width and height).
    dragging: Option<[[i32; 2]; 2]>,
    layout: WorldLayout,
    /// The minimap's divisor of a point for its tile (an f32's bits).
    click: u32,
    bugs: Bugs,
}

impl Open {
    /// The window opened over the adventure view at `view` (`view_world_run`: around its tile
    /// (9, 8), its middle) on `art`'s map for `viewer`, its texts from `texts`.
    #[must_use]
    pub fn new(
        layout: &AdventureLayout,
        tables: &Tables,
        art: &MapArt,
        (view, viewer): (ViewAt, u8),
        texts: &Catalogue,
        bugs: Bugs,
    ) -> Self {
        let world = &layout.world;
        let zoom = world.opens;
        let [mx, my] = layout.scroll.middle;
        let middle = ViewAt {
            x: view.x.saturating_add(mx),
            y: view.y.saturating_add(my),
            z: view.z,
        };
        let side = side(art);
        let part = (world.zooms.get(zoom)).map_or(Part::default(), |zoom| {
            Part::around(world, zoom, side, middle)
        });
        let mut shown = Shown::default();
        for (id, key) in TEXTS {
            shown.texts.insert(id, texts.text(key, &Args::new()));
        }
        for item in &world.dialog.items {
            if let Item::Def(d) = item {
                let frame = u32::from(d.id.saturating_sub(id::LEGEND));
                shown.frames.insert(d.id, world.frame(frame, Some(viewer)));
            }
        }
        // The level's buttons in the viewer's colours (0x5FBCAF, 0x5FBCC5).
        for button in [id::DOWN, id::UP] {
            shown.players.insert(button, viewer);
        }
        let mut open = Self {
            dialog: world.dialog.clone(),
            shown,
            input: Input::new(bugs),
            samples: Samples::default(),
            zoom,
            part,
            side,
            levels: art.levels,
            dragging: None,
            layout: world.clone(),
            click: tables.map.minimap.click(art.size),
            bugs,
        };
        open.items();
        open.mark();
        open
    }

    /// The items with the level's button that shows alone: the hidden one takes no mouse (state
    /// bits 2 and 4 cleared both, 0x5FE7C0's 6).
    fn items(&mut self) {
        let (two, below) = (self.levels > 1, self.part.corner.z > 0);
        let mut dialog = self.layout.dialog.clone();
        dialog.items.retain(|item| match item.id() {
            id::DOWN => two && !below,
            id::UP => two && below,
            _ => true,
        });
        self.dialog = dialog;
    }

    /// The zoom's button marked (state bit 0x10: its frame 3), the others not.
    fn mark(&mut self) {
        for (i, zoom) in self.layout.zooms.iter().enumerate() {
            let state = self.shown.state(zoom.button);
            let selected = i == self.zoom;
            self.shown
                .states
                .insert(zoom.button, State { selected, ..state });
        }
    }

    /// The part shown.
    #[must_use]
    pub const fn part(&self) -> &Part {
        &self.part
    }

    /// The zoom.
    #[must_use]
    pub fn zoom(&self) -> Option<&Zoom> {
        self.layout.zooms.get(self.zoom)
    }

    /// The items' draws, `players` the players' palette.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<ui::Draw> {
        self.dialog.draws(&self.shown, players)
    }

    /// The button samples started since they were last taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// The left button pressed at `point`: a button goes down; the minimap's area centres the
    /// part there and holds the mouse until its release (0x5FCD81: its own loop), unless the whole
    /// level shows.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if let Some(Item::Area(area)) = self.dialog.item_at(point) {
            if self.part.whole(self.side) || self.input.held().is_some() {
                return Answer::Nothing;
            }
            let [x, y] = self.dialog.place;
            let area = [[x + area.at[0], y + area.at[1]], area.size];
            self.dragging = Some(area);
            return self.centre(point, area);
        }
        let did = self.input.press(&self.dialog, &mut self.shown, point);
        self.did(did)
    }

    /// The mouse moved to `point`: the button it holds follows it; the minimap held centres the
    /// part there.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if let Some(area) = self.dragging {
            return self.centre(point, area);
        }
        let did = self.input.moved(&self.dialog, &mut self.shown, point);
        self.did(did)
    }

    /// The left button released.
    pub fn release(&mut self) -> Answer {
        if self.dragging.take().is_some() {
            return Answer::Nothing;
        }
        let did = self.input.release(&mut self.shown);
        self.did(did)
    }

    /// The right button released: a button the mouse holds ends its press as the left's does.
    pub fn right_release(&mut self) -> Answer {
        let did = self.input.right_release(&mut self.shown);
        self.did(did)
    }

    /// A key pressed, by its scan code: the button whose hotkey it is goes down, held by the key
    /// `by`.
    pub fn key(&mut self, code: u8, by: &str) -> Answer {
        let Some(&(_, id)) = KEYS.iter().find(|(k, _)| *k == code) else {
            return Answer::Nothing;
        };
        if self.dragging.is_some() {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.shown, id, by);
        self.did(did)
    }

    /// The key `by` released: the button it holds clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.shown, by);
        self.did(did)
    }

    /// What the shared input `did`, its click the window's.
    fn did(&mut self, did: Did) -> Answer {
        self.samples.did(&did);
        match did.clicked {
            Some(id::OK) => Answer::Closed,
            Some(id::PUZZLE) => Answer::Puzzle,
            Some(id @ (id::DOWN | id::UP)) => {
                // The level alone: the part's corner stays (0x5FBEC0, 0x5FBDF0).
                self.part.corner.z = u8::from(id == id::DOWN);
                self.items();
                Answer::Drawn(Showing::All)
            }
            other => {
                let zoomed = |id| self.layout.zooms.iter().position(|z| z.button == id);
                match other.and_then(zoomed) {
                    Some(zoom) => {
                        self.zoom = zoom;
                        self.mark();
                        self.around(self.part.middle());
                        Answer::Drawn(Showing::All)
                    }
                    None if did.changed => Answer::Changed,
                    None => Answer::Nothing,
                }
            }
        }
    }

    /// The part around `middle` at the zoom.
    fn around(&mut self, middle: ViewAt) {
        let zoom = self.layout.zooms.get(self.zoom);
        self.part = zoom.map_or(self.part, |zoom| {
            Part::around(&self.layout, zoom, self.side, middle)
        });
    }

    /// The part centred on the minimap's tile under `point` (0x5FC8F0), held inside the area (its
    /// corner, its width and height); past its right and bottom the original takes the point 2 ×
    /// the map's side − 1 from its corner in place of the area's last, which on a 36 × 36 map is
    /// its middle (MCL-Q246).
    fn centre(&mut self, point: [i32; 2], [at, size]: [[i32; 2]; 2]) -> Answer {
        let tile = |k: usize| {
            let within = point[k].saturating_sub(at[k]).max(0);
            let last = match self.bugs {
                Bugs::Fixed => size[k].saturating_sub(1),
                Bugs::Original => self.side.saturating_mul(2).saturating_sub(1),
            };
            let within = if within < size[k] { within } else { last };
            divided(within.unsigned_abs(), self.click)
        };
        self.around(ViewAt {
            x: tile(0),
            y: tile(1),
            z: self.part.corner.z,
        });
        Answer::Drawn(Showing::Area)
    }
}

impl Default for Part {
    fn default() -> Self {
        Self {
            corner: ViewAt { x: 0, y: 0, z: 0 },
            tiles: [0, 0],
            origin: [0, 0],
        }
    }
}

/// The two pictures of the screen the window draws into and shows (the module's documentation):
/// the back buffer, on the adventure screen as it stood, and what of it was shown.
#[derive(Debug, Clone)]
pub struct Canvas {
    back: Screen,
    front: Screen,
}

impl Canvas {
    /// The window's canvas over the adventure screen `under`.
    #[must_use]
    pub fn new(under: &Screen) -> Self {
        Self {
            back: under.clone(),
            front: under.clone(),
        }
    }

    /// `picture` drawn into the back buffer and shown as `showing` says; `minimap` the minimap's
    /// area (left, top, right, bottom).
    ///
    /// # Errors
    /// An asset it names not in `batch`.
    pub fn draw(
        &mut self,
        picture: &Picture,
        batch: &Batch,
        (showing, minimap): (Showing, [i32; 4]),
    ) -> Result<(), ComposeError> {
        reduced::reduced(&mut self.back, &picture.tiles, batch)?;
        reduced::onto(&mut self.back, &picture.over, batch)?;
        match showing {
            Showing::All => self.front.clone_from(&self.back),
            Showing::Area => {
                for rect in [picture.tiles.area, minimap] {
                    self.front.copy_rect(&self.back, rect.map(i64::from));
                }
            }
        }
        Ok(())
    }

    /// What is shown, the window's items not on it.
    #[must_use]
    pub const fn screen(&self) -> &Screen {
        &self.front
    }
}

/// The minimap's area on the screen (left, top, right, bottom): the adventure screen's.
#[must_use]
pub fn minimap_area(layout: &AdventureLayout) -> [i32; 4] {
    let area = (layout.dialog.item(panels::id::MINIMAP)).and_then(Item::area);
    area.map_or([0; 4], |(at, size)| {
        let corner = |k: usize| layout.dialog.place[k].saturating_add(at[k]);
        let [x, y] = [corner(0), corner(1)];
        [x, y, x.saturating_add(size[0]), y.saturating_add(size[1])]
    })
}

/// The live part as the window draws it: the lifted hero on its tile (`adventure_hero_stop`
/// 0x417680 before the dialog), no path, no walk.
#[must_use]
pub fn standing(live: &Live) -> Live {
    Live {
        walking: crate::live::Walking::default(),
        path: Vec::new(),
        ..live.clone()
    }
}

#[cfg(test)]
mod tests;
