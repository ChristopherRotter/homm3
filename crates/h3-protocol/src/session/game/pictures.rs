//! The map's pictures a whole game's session tells its viewers (E24 M8 T2b2; ADR-0020 point 8
//! and ADR-0018 point 8 as amended 2026-12-05, *provisional*): what the map's file fixes that a
//! client draws, which the engine's state keeps none of. The host gives them with the game
//! ([`MapPictures`], from `h3_map::pictures`); the session tells each viewer, in its views
//! ([`Pictures`] in `Adventure` and `AdventureReveal`), what it discovers:
//!
//! - **A tile's pictures** with the tile when its view stops being hidden: a snapshot's for
//!   every tile it shows, a reveal's for those newly shown; a tile hidden again (a Cover of
//!   Darkness's hide) loses them with its view and takes them again when shown again.
//! - **An object's picture** (its template) once the viewer sees it, kept told: a typed object of
//!   the file's static layer when its view shows it (`Adventure::objects`, the engine's rule),
//!   scenery (an object of the static layer no view ever shows: a tree, a mountain) when a tile
//!   its picture draws on ([`MapPictures::cells`]) is [`Tile::Seen`] (explored, or on the fringe under `ADV-QUIRK-1`: what a view
//!   shows of objects there, ADV-FOG-004). An event's and the Grail's never (the host's
//!   [`MapPictures::objects`] holds none for them).
//! - **A template** with the first told object that uses it, numbered by the viewer's count.
//! - **The objects' order:** the map's among those told (E24 M8 T2b3b1, MCL-Q99 (a)): a
//!   snapshot lists them so, a reveal says where each new one goes among all told
//!   ([`Pictures::places`]); never an object's index in the map.
//!
//! What a viewer was told is the session's per viewer ([`Told`]): its numbers and objects stay
//! for its later snapshots, so that a view folded with its reveals equals a fresh snapshot.
//!
//! A puzzle's pictures (E09 T81b2, decision 306; [`PuzzlePictures`]) are read apart, at the view's
//! place on the map (`h3_game::puzzle_origin`, the server's alone): what the original's puzzle
//! map draws on the tiles in sight, told by their place in the view and kept by nobody (the
//! answer to a query, never a viewer's [`Told`]). So are Expert View Earth's (E12 T34b,
//! [`WorldPictures`]): what the original's view of the world draws on the ground it shows, told
//! with the event that shows it.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use h3_adventure::{TileMask, WorldView};
use h3_game::{GameState, PuzzleOrigin};
use h3_kernel::order::sort_by_unique_key;

use super::texts::{MapTexts, Teller};
use crate::wire::game::fold::{pack_pictures, revealed};
use crate::wire::game::{
    Adventure, AdventureReveal, ObjectPicture, Pictures, Pos, Puzzle, PuzzleEdge, PuzzleObject,
    PuzzlePictures, TemplatePicture, Tile, TilePicture, WorldObject, WorldPictures,
};
use crate::wire::setup::MapSummary;

/// A game's map's pictures as its host gives them to the session (`h3_map::pictures` in the
/// protocol's terms: the server's offer's, the in-process host's map's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapPictures {
    /// Each tile's pictures, in tile order (level, row, column): as many as the map's tiles.
    pub tiles: Vec<TilePicture>,
    /// The map's templates, in its order.
    pub templates: Vec<TemplatePicture>,
    /// The cells each template's picture draws a body or a shadow in, by template (E24 L8;
    /// `h3_map::pictures::TemplatePicture::cells`, a [`TileMask`]'s bits): the host's alone, never
    /// told. 0, or none, for a picture whose cells are not known: scenery then counts as on its
    /// masks' tiles and its anchor's.
    pub cells: Vec<u64>,
    /// The template of each object of the map's static layer (the engine's static objects, in
    /// `h3_map::import_map`'s order), an index into [`Self::templates`]; none for an object
    /// never told (an event's, the Grail's: `h3_map::pictures::TemplatePicture::shown`).
    pub objects: Vec<Option<u32>>,
    /// The map's own texts (E24 M8 T3b; `h3_map::texts`), each told with the event or the
    /// question that shows it ([`super::texts`]), never with the pictures.
    pub texts: MapTexts,
    /// The map's header as a scenario list shows it (E24 L8b; no save's part), told with the scenario
    /// information alone (`GameQuery::Scenario`); none where the host gives none.
    pub summary: Option<MapSummary>,
}

/// Why a game's session takes no pictures ([`super::GameSession::pictured`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PicturesError {
    /// The session told its viewers something already: the pictures come before.
    Told,
    /// The tiles are not the map's: as many as found, the map's expected.
    Tiles {
        /// The pictures' count.
        found: usize,
        /// The map's tiles.
        expected: usize,
    },
    /// The objects are not the map's static layer's: as many as found, the layer's expected.
    Objects {
        /// The pictures' count.
        found: usize,
        /// The static objects.
        expected: usize,
    },
    /// The object at this index names a template the pictures do not hold.
    Template(usize),
    /// The text at this index ([`MapTexts::objects`]) names no object of the static layer, or
    /// one a text before it names (E24 M8 T3b).
    Text(usize),
}

impl fmt::Display for PicturesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Told => f.write_str("the session told its viewers already"),
            Self::Tiles { found, expected } => {
                write!(f, "{found} tiles' pictures for a map of {expected} tiles")
            }
            Self::Objects { found, expected } => {
                write!(f, "{found} objects' pictures for {expected} static objects")
            }
            Self::Template(o) => write!(f, "object {o} names a template the pictures lack"),
            Self::Text(t) => write!(f, "text {t} names no static object, or one named before"),
        }
    }
}

/// The session's reading of its game's pictures: the static objects by what finds them.
#[derive(Debug)]
pub(super) struct Painter {
    pictures: Arc<MapPictures>,
    /// The map's sides and levels.
    width: usize,
    height: usize,
    /// Each static object's anchor on the wire and its type's handle (none: scenery).
    anchors: Vec<Pos>,
    types: Vec<Option<u16>>,
    /// The typed static objects told by type and anchor (two special grounds may share one, in
    /// different pictures: E08 T113b, decision 322), with their masks: how a view's object is
    /// found.
    typed: BTreeMap<Place, Vec<Found>>,
    /// The scenery told by each tile its picture draws on, by tile index.
    cover: BTreeMap<usize, Vec<u32>>,
    /// The map's texts by what names them (E24 M8 T3b).
    pub(super) texts: Teller,
}

/// A typed object's place: its type's handle, its anchor's level, row and column.
type Place = (u16, u8, u16, u16);

/// A static object found at a [`Place`]: its index, its [`Masks`].
type Found = (u32, Masks);

/// An object's blocked, visitable and drawn masks: what tells two grounds on one anchor apart is
/// the last (E24 M8 T9, R3-4).
type Masks = [u64; 3];

/// What one viewer was told of the pictures.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Told {
    /// The tiles its view shows as it was last told them, a bit each in tile order.
    shown: Vec<u64>,
    /// By the map's template: its number for the viewer plus 1, 0 when not told.
    numbers: Vec<u32>,
    /// The templates told, by the map's index, in their numbers' order.
    templates: Vec<u32>,
    /// The static objects told, a bit each by index.
    objects: Vec<u64>,
}

/// Whether bit `i` of `bits` is set.
fn bit(bits: &[u64], i: usize) -> bool {
    bits.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
}

/// Sets bit `i` of `bits` to `on`, growing them as needed.
fn set(bits: &mut Vec<u64>, i: usize, on: bool) {
    let word = i / 64;
    if bits.len() <= word {
        bits.resize(word + 1, 0);
    }
    let mask = 1 << (i % 64);
    bits[word] = if on {
        bits[word] | mask
    } else {
        bits[word] & !mask
    };
}

/// The places of the static objects `objects` (their indexes, ascending) among those `told`
/// holds (a bit each by index, theirs set): how many it holds before each, in the map's order
/// (E24 M8 T2b3b1, MCL-Q99 (a); [`Pictures::places`]).
fn ranks(told: &[u64], objects: &[usize]) -> Vec<u32> {
    let mut ranks = Vec::with_capacity(objects.len());
    let (mut word, mut below) = (0, 0_u32);
    for &i in objects {
        while word < i / 64 {
            below += told.get(word).map_or(0, |w| w.count_ones());
            word += 1;
        }
        let lower = told
            .get(word)
            .map_or(0, |w| (w & ((1 << (i % 64)) - 1)).count_ones());
        ranks.push(below + lower);
    }
    ranks
}

/// A tile picture's flags that a puzzle's terrain keeps: the terrain's mirrors, left-right (bit
/// 0) and top-bottom (bit 1); the river's and road's (bits 2 to 5) and the coast (bit 6) not.
const TERRAIN_MIRRORS: u8 = 0b11;

/// Whether the original's puzzle map draws an object of `template` (E09 T81b2, decision 306):
/// under `puzzle_view` (0x6989F4) the view draw skips the flat objects' pass (4), and the
/// bodies' and shadows' passes (`view_objects_pass` 0x410E6A, `view_objects_shadow_pass`
/// 0x411806) draw a template not flat (the file's priority byte 0: `structs.toml`'s inference of
/// the attribute +0x40) only of the classes 114 to 161 their tables keep (0x411504, 0x411B44):
/// not the Hole's (124) nor 139 to 146 (the river deltas', 143). The heroes and boats are never
/// drawn there (`view_tile_heroes_boats` 0x40FB36).
fn puzzle_draws(template: &TemplatePicture) -> bool {
    let class = template.class;
    template.priority == 0
        && (114..=161).contains(&class)
        && class != 124
        && !(139..=146).contains(&class)
}

impl Painter {
    /// The map's header, if the host gave it ([`MapPictures::summary`]).
    pub(super) fn summary(&self) -> Option<MapSummary> {
        self.pictures.summary.clone()
    }

    /// The reading of `pictures` for the game `state` starts.
    ///
    /// # Errors
    /// [`PicturesError`]: the pictures are not of this game's map.
    pub(super) fn new(
        pictures: Arc<MapPictures>,
        state: &GameState,
    ) -> Result<Self, PicturesError> {
        let map = state.adventure().map();
        let (width, height) = (usize::from(map.width()), usize::from(map.height()));
        let expected = width * height * usize::from(map.levels());
        if pictures.tiles.len() != expected {
            return Err(PicturesError::Tiles {
                found: pictures.tiles.len(),
                expected,
            });
        }
        let objects = map.objects();
        if pictures.objects.len() != objects.len() {
            return Err(PicturesError::Objects {
                found: pictures.objects.len(),
                expected: objects.len(),
            });
        }
        let mut painter = Self {
            pictures: Arc::clone(&pictures),
            width,
            height,
            anchors: Vec::with_capacity(objects.len()),
            types: Vec::with_capacity(objects.len()),
            typed: BTreeMap::new(),
            cover: BTreeMap::new(),
            texts: Teller::new(Arc::clone(&pictures)),
        };
        for (i, (object, &template)) in objects.iter().zip(&pictures.objects).enumerate() {
            let index = u32::try_from(i).unwrap_or(u32::MAX);
            let a = object.anchor;
            let object_type = object.object_type.map(|t| t.raw());
            painter.anchors.push(Pos {
                x: a.x,
                y: a.y,
                level: a.level,
            });
            painter.types.push(object_type);
            let Some(template) = template else { continue };
            if usize::try_from(template).map_or(true, |t| t >= pictures.templates.len()) {
                return Err(PicturesError::Template(i));
            }
            match object_type {
                Some(t) => painter
                    .typed
                    .entry((t, a.level, a.y, a.x))
                    .or_default()
                    .push((
                        index,
                        [object.blocked, object.visitable, object.drawn].map(TileMask::bits),
                    )),
                None => {
                    // The tiles the original draws a piece of it on (E24 L8): its picture's cells
                    // with a body or a shadow. Of a picture whose cells are not known its masks'
                    // tiles and its anchor's.
                    let on = |(column, row): (u8, u8)| {
                        let x = a.x.checked_sub(column.into()).filter(|&x| x < map.width());
                        let y = a.y.checked_sub(row.into()).filter(|&y| y < map.height());
                        x.zip(y).map(|(x, y)| painter.tile_index(x, y, a.level))
                    };
                    let cells = usize::try_from(template)
                        .ok()
                        .and_then(|t| pictures.cells.get(t))
                        .map_or_else(TileMask::default, |&bits| TileMask::from_bits(bits));
                    let covered: BTreeSet<usize> = if cells == TileMask::default() {
                        (object.tiles(map))
                            .map(|pos| painter.tile_index(pos.x, pos.y, pos.level))
                            .chain(on((0, 0)))
                            .collect()
                    } else {
                        cells.offsets().filter_map(on).collect()
                    };
                    for tile in covered {
                        painter.cover.entry(tile).or_default().push(index);
                    }
                }
            }
        }
        (painter.texts.name(&painter.anchors, &painter.types)).map_err(PicturesError::Text)?;
        Ok(painter)
    }

    /// The pictures of `puzzle`'s tiles in sight, its view's top-left tile on the map at `origin`
    /// (E09 T81b2, decision 306; [`PuzzlePictures`]): each such tile's terrain picture (its
    /// terrain's code, picture and mirrors) and the decoration the original's puzzle map draws
    /// with a cell there ([`puzzle_draws`]; its tiles the scenery's as a snapshot reads them, its
    /// picture's cells), each by its place in the view; a tile off the map the picture of the map's edge ([`PuzzleEdge::frame`]). Since E24 L8 the tiles in sight are those
    /// `opened` lays open in part or whole (`h3_game::puzzle_opened`: the original draws a tile at
    /// an opening's edge as far as the opening goes). Nothing of a tile the puzzle covers whole.
    pub(super) fn puzzle(
        &self,
        puzzle: &Puzzle,
        origin: PuzzleOrigin,
        opened: &[bool],
    ) -> PuzzlePictures {
        let columns = usize::from(puzzle.columns).max(1);
        // The map's index of each view tile in sight on the map; those in sight off it.
        let mut edges = Vec::new();
        let shown: Vec<Option<usize>> = (opened.iter().enumerate())
            .map(|(at, &open)| {
                let place =
                    |k: usize, from: i32| from.saturating_add(i32::try_from(k).unwrap_or(i32::MAX));
                let x = place(at % columns, origin.column);
                let y = place(at / columns, origin.row);
                let side =
                    |v: i32, side: usize| u16::try_from(v).ok().filter(|&v| usize::from(v) < side);
                match side(x, self.width).zip(side(y, self.height)) {
                    _ if !open => None,
                    Some((x, y)) => Some(self.tile_index(x, y, origin.level)),
                    None => {
                        let side = i32::try_from(self.width).unwrap_or(i32::MAX);
                        let at = u16::try_from(at).unwrap_or(u16::MAX);
                        edges.push(PuzzleEdge(at, PuzzleEdge::frame(x, y, side)));
                        None
                    }
                }
            })
            .collect();
        let terrain = |i: usize| {
            (self.pictures.tiles.get(i)).map(|&TilePicture(p)| {
                TilePicture([p[0], p[1], 0, 0, 0, 0, p[6] & TERRAIN_MIRRORS])
            })
        };
        let (palette, tiles) = pack_pictures(shown.iter().map(|&i| i.and_then(terrain)));
        // The decoration with a tile in sight, each once with its template, in the map's order.
        let drawn: BTreeMap<u32, u32> = (shown.iter().flatten())
            .filter_map(|i| self.cover.get(i))
            .flatten()
            .filter_map(|&object| {
                let at = usize::try_from(object).unwrap_or(usize::MAX);
                (self.pictures.objects.get(at).copied().flatten())
                    .filter(|&t| {
                        let t = usize::try_from(t).unwrap_or(usize::MAX);
                        self.pictures.templates.get(t).is_some_and(puzzle_draws)
                    })
                    .map(|template| (object, template))
            })
            .collect();
        let mut numbers = BTreeMap::new();
        let mut templates = Vec::new();
        let place = |at: u16, from: i32| u16::try_from(i32::from(at) - from).unwrap_or(u16::MAX);
        let objects = (drawn.into_iter())
            .map(|(object, template)| {
                let number = *numbers.entry(template).or_insert_with(|| {
                    let number = u32::try_from(templates.len()).unwrap_or(u32::MAX);
                    let t = usize::try_from(template).unwrap_or(usize::MAX);
                    templates.push(self.pictures.templates[t].clone());
                    number
                });
                let anchor = self.anchors[usize::try_from(object).unwrap_or(usize::MAX)];
                let (column, row) = (place(anchor.x, origin.column), place(anchor.y, origin.row));
                PuzzleObject(column, row, number)
            })
            .collect();
        PuzzlePictures {
            palette,
            tiles,
            edges,
            templates,
            objects,
        }
    }

    /// The pictures Expert View Earth draws of `view`'s ground (E12 T34b, v147; ADV-INF-010,
    /// [`WorldPictures`]): the original's `view_world_draw` (0x5FC4C0) draws on a tile its viewer
    /// has not explored its terrain, river and road (each tile's picture whole) and, from the
    /// tiles, the decoration's shadows and bodies (scenery with a cell there, as a snapshot's
    /// scenery reads its tiles: its picture's) and the flat
    /// templates (each of the view's flat objects that is the file's, found as a view's typed
    /// object is: an object added in play has no picture there). Each object once with its
    /// template, in the map's order. Nothing for a view without ground: every cast but Expert
    /// View Earth's.
    pub(super) fn world(&self, view: &WorldView) -> WorldPictures {
        if view.ground.is_empty() {
            return WorldPictures::default();
        }
        let mut shown = vec![false; self.pictures.tiles.len()];
        for ground in &view.ground {
            let p = ground.pos;
            // The view's tiles are the map's, as the pictures' (`Self::new`).
            shown[self.tile_index(p.x, p.y, p.level)] = true;
        }
        let pictures = (shown.iter().zip(&self.pictures.tiles)).map(|(&s, &p)| s.then_some(p));
        let (palette, tiles) = pack_pictures(pictures);
        let flat = view.flat.iter().filter_map(|flat| {
            let a = flat.anchor;
            let masks = [flat.blocked, flat.visitable, flat.drawn].map(TileMask::bits);
            (self.typed.get(&(flat.object_type.raw(), a.level, a.y, a.x)))
                .and_then(|found| found.iter().find(|&&(_, m)| m == masks))
                .map(|&(index, _)| index)
        });
        let drawn: BTreeSet<u32> = (shown.iter().enumerate())
            .filter(|&(_, &s)| s)
            .filter_map(|(i, _)| self.cover.get(&i))
            .flatten()
            .copied()
            .chain(flat)
            .collect();
        let mut numbers = BTreeMap::new();
        let mut templates = Vec::new();
        let objects = (drawn.into_iter())
            .filter_map(|object| {
                // Every drawn object has a template (`Self::new` keeps no other).
                let at = usize::try_from(object).unwrap_or(usize::MAX);
                let template = self.pictures.objects.get(at).copied().flatten();
                template.map(|template| {
                    let number = *numbers.entry(template).or_insert_with(|| {
                        let number = u32::try_from(templates.len()).unwrap_or(u32::MAX);
                        let t = usize::try_from(template).unwrap_or(usize::MAX);
                        templates.push(self.pictures.templates[t].clone());
                        number
                    });
                    let a = self.anchors[at];
                    WorldObject(a.x, a.y, a.level, number)
                })
            })
            .collect();
        WorldPictures {
            palette,
            tiles,
            templates,
            objects,
        }
    }

    /// The index of the tile at column `x`, row `y` of `level`, in tile order.
    fn tile_index(&self, x: u16, y: u16, level: u8) -> usize {
        (usize::from(level) * self.height + usize::from(y)) * self.width + usize::from(x)
    }

    /// A snapshot's pictures: what `view` shows told to the viewer (`told`), then the view's
    /// pictures set to all it was told.
    pub(super) fn snapshot(&self, told: &mut Told, view: &mut Adventure) {
        told.shown.clear();
        let mut seen = Vec::new();
        for i in 0..view.tiles.len() {
            match view.tile(i) {
                None | Some(Tile::Hidden {}) => {}
                Some(tile) => {
                    set(&mut told.shown, i, true);
                    if matches!(tile, Tile::Seen { .. }) {
                        self.scenery(i, told, &mut seen);
                    }
                }
            }
        }
        for object in &view.objects {
            self.typed(object, told, &mut seen);
        }
        self.number(told, seen);
        self.show(told, view);
    }

    /// `view`'s pictures as `told` holds them, nothing told anew (a spectator's copy of a
    /// player's view, E16 M5 T22b: the player's stream goes on from what it was told).
    pub(super) fn show(&self, told: &Told, view: &mut Adventure) {
        let shown = (0..view.tiles.len())
            .filter(|&i| !matches!(view.tile(i), None | Some(Tile::Hidden {})))
            .map(|i| Some(self.pictures.tiles[i]));
        let (palette, tiles) = pack_pictures(shown);
        // In the map's order (MCL-Q99 (a)).
        let objects = (0..self.anchors.len())
            .filter(|&i| bit(&told.objects, i))
            .filter_map(|i| self.picture(told, i))
            .collect();
        view.pictures = Pictures {
            palette,
            tiles,
            templates: self.templates(told, 0),
            objects,
            places: Vec::new(),
        };
    }

    /// A reveal's pictures: the tiles newly shown, the objects newly seen and their new
    /// templates, told to the viewer (`told`) and set in `reveal`.
    pub(super) fn reveal(&self, told: &mut Told, reveal: &mut AdventureReveal) {
        let mut newly = Vec::new();
        let mut seen = Vec::new();
        // The session's own reveal: every tile on the map.
        for (pos, revealed) in revealed(&reveal.palette, &reveal.areas) {
            let i = self.tile_index(pos.x, pos.y, pos.level);
            match revealed.view {
                Tile::Hidden {} => set(&mut told.shown, i, false),
                view => {
                    if !bit(&told.shown, i) {
                        set(&mut told.shown, i, true);
                        newly.push(self.pictures.tiles.get(i).copied());
                    }
                    if matches!(view, Tile::Seen { .. }) {
                        self.scenery(i, told, &mut seen);
                    }
                }
            }
        }
        for object in &reveal.objects {
            self.typed(object, told, &mut seen);
        }
        let from = told.templates.len();
        let objects = self.number(told, seen);
        let places = ranks(&told.objects, &objects);
        let (objects, places) = (objects.into_iter().zip(places))
            .filter_map(|(i, place)| self.picture(told, i).map(|picture| (picture, place)))
            .unzip();
        let (palette, tiles) = pack_pictures(newly);
        reveal.pictures = Pictures {
            palette,
            tiles,
            templates: self.templates(told, from),
            objects,
            places,
        };
    }

    /// Notes the scenery covering tile `i` that the viewer was not told yet.
    fn scenery(&self, i: usize, told: &mut Told, seen: &mut Vec<u32>) {
        for &object in self.cover.get(&i).into_iter().flatten() {
            let at = usize::try_from(object).unwrap_or(usize::MAX);
            if !bit(&told.objects, at) {
                set(&mut told.objects, at, true);
                seen.push(object);
            }
        }
    }

    /// Notes the typed static object `object` stands for, if the viewer was not told it yet: by
    /// its type, anchor and masks (two special grounds on one anchor by the tiles they lie on).
    fn typed(&self, object: &crate::wire::game::Object, told: &mut Told, seen: &mut Vec<u32>) {
        let key = (
            object.object_type,
            object.anchor.level,
            object.anchor.y,
            object.anchor.x,
        );
        let masks = [object.blocked.0, object.visitable.0, object.drawn.0];
        // None for an object added in play: no picture of the file's.
        let found = self
            .typed
            .get(&key)
            .and_then(|found| (found.iter()).find(|&&(_, m)| m == masks).or(found.first()));
        if let Some(&(index, _)) = found {
            let at = usize::try_from(index).unwrap_or(usize::MAX);
            if !bit(&told.objects, at) {
                set(&mut told.objects, at, true);
                seen.push(index);
            }
        }
    }

    /// Numbers the templates of the objects newly told (`seen`) that the viewer holds no number
    /// for, in the map's order of the objects (each told once: their indexes unique); returns
    /// them in that order.
    fn number(&self, told: &mut Told, mut seen: Vec<u32>) -> Vec<usize> {
        if told.numbers.len() < self.pictures.templates.len() {
            told.numbers.resize(self.pictures.templates.len(), 0);
        }
        let _ = sort_by_unique_key(&mut seen, |&i| i);
        let mut objects = Vec::with_capacity(seen.len());
        for object in seen {
            let at = usize::try_from(object).unwrap_or(usize::MAX);
            let template = self.pictures.objects.get(at).copied().flatten();
            if let Some(t) = template.and_then(|t| usize::try_from(t).ok())
                && told.numbers.get(t) == Some(&0)
            {
                told.templates.push(u32::try_from(t).unwrap_or(u32::MAX));
                told.numbers[t] = u32::try_from(told.templates.len()).unwrap_or(u32::MAX);
            }
            objects.push(at);
        }
        objects
    }

    /// The templates the viewer was told from its number `from` on.
    fn templates(&self, told: &Told, from: usize) -> Vec<TemplatePicture> {
        (told.templates.iter().skip(from))
            .filter_map(|&t| {
                (self.pictures.templates).get(usize::try_from(t).unwrap_or(usize::MAX))
            })
            .cloned()
            .collect()
    }

    /// The picture of static object `i` as the viewer was told it (every one told has a template
    /// it was told).
    fn picture(&self, told: &Told, i: usize) -> Option<ObjectPicture> {
        let template = (self.pictures.objects.get(i).copied().flatten())
            .and_then(|t| told.numbers.get(usize::try_from(t).unwrap_or(usize::MAX)))
            .and_then(|n| n.checked_sub(1));
        template.zip(self.anchors.get(i)).map(|(number, a)| {
            let object_type = self.types.get(i).copied().flatten();
            ObjectPicture(a.x, a.y, a.level, object_type, number)
        })
    }
}
