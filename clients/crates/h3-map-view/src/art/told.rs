//! A view's art as its frames told it (E24 M8 T2b3a, *provisional*; ADR-0020 point 8 as amended
//! 2026-12-05): the map's pictures a server, or the hot seat's in-process host, tells a viewer as
//! it discovers the map ([`Pictures`] in a view's [`Adventure`], `h3_protocol`'s session since
//! E24 M8 T2b2), read as [`MapArt::from_raw`] reads a map's file, so that play's view can be drawn
//! without the file (T2b3b2 builds the view on it). Only what was told:
//!
//! - **The tiles** the view shows, each with its record in the file; a tile never shown (or, in
//!   the first view, hidden again) is untold ([`ToldArt::told`]; its [`TileArt`] is [`UNTOLD`],
//!   which no view draws: a hidden tile is the shroud's); once told, its pictures kept.
//! - **The templates** by the viewer's numbers (the order it was told them, not the file's).
//! - **The objects** of the map's static layer the viewer saw, the first view's in the map's order
//!   among them (the wire's since E24 M8 T2b3b1, protocol v115; MCL-Q99 (a), the user 2026-12-06: the draw
//!   lists keep it at equal layers), each with its type ([`ToldArt::types`], none for scenery). No hero, boat, object added in play or random object's drawn picture:
//!   those are the clients' tables', as from the file.
//! - **No names** ([`MapArt::hero_names`] and [`MapArt::town_names`] empty): play's hero names
//!   are the view's looks' (E24 M6 T3a, MCL-Q61: every name the map gives a hero or a hero type,
//!   so the pictures hold none since E24 M8 T2b3c, `MCL-STUB-27` lifted), its towns' the wire's
//!   `Town::name`.
//!
//! Since E24 M8 T2b3b2 (*provisional*) the art grows as the view is told more: a reveal's objects
//! ([`ToldArt::reveal`]) and a later snapshot's ([`ToldArt::view`]) go after those told before,
//! each told object's index for good, [`MapArt::order`] keeping the map's order among them; a
//! view's object is the told one of its type on its anchor ([`ToldArt::find`]).
//!
//! Since E24 M6 T9 a told random dwelling takes the game's template of the dwelling it became
//! ([`ToldArt::resolve`]), after the viewer's numbers too.
//!
//! Since E24 M8 T9 (the review's R3-7, *provisional*) an object added in play (a creature month's
//! monster, a dug Hole), which has no picture of the map's, takes one of the game's templates and
//! goes after the told ones too ([`ToldArt::add`], [`ToldArt::added`]).

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use h3_map::RawMap;
use h3_map::model::{self, Pos};
use h3_protocol::session::game::{MapPictures, MapTexts, ObjectText, TextKind};
use h3_protocol::wire::game::{
    Adventure, Object, ObjectPicture, Pictures, Pos as WirePos, TemplatePicture, TilePicture,
    WorldPictures,
};

use super::{ArtError, MapArt, ObjectArt, Piece, TemplateArt, TileArt, tile};
use crate::timeline::Added;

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
    /// viewer's numbers, the told objects in the order they were told (since E24 M8 T2b3b2: each
    /// one's index for good, [`MapArt::order`] the map's order among them).
    pub art: MapArt,
    /// Whether each tile's pictures were told, in tile order.
    pub told: Vec<bool>,
    /// Each object's type, by its index in the art's objects: none for scenery.
    pub types: Vec<Option<u16>>,
    /// The objects added in play, in order (E24 M8 T9, R3-7: [`Self::add`]), as the mouse-over
    /// records them.
    pub added: Vec<Added>,
    /// Each object as the wire told it, by its index (a later view's objects matched with them);
    /// none for one added in play.
    pictures: Vec<Option<ObjectPicture>>,
    /// The art's template of each of the viewer's numbers (an added object's is none of them).
    numbers: Vec<usize>,
    /// The typed objects by their type and anchor (level, row, column), each list by index.
    typed: BTreeMap<(u16, u8, u16, u16), Vec<usize>>,
}

impl ToldArt {
    /// The art the view `view` was told ([`Adventure::pictures`], read by
    /// [`Adventure::tile_pictures`]): its objects in the map's order.
    ///
    /// # Errors
    /// [`ArtError`]: the map is not square; its tiles do not fill its levels; a template's name is
    /// not a name; an object's template was not told, or its anchor is past any map's edge.
    pub fn of(view: &Adventure) -> Result<Self, ArtError> {
        let (size, levels, count) = sides(view)?;
        let mut told = Self {
            art: MapArt {
                size,
                levels,
                tiles: vec![UNTOLD; count],
                templates: Vec::new(),
                objects: Vec::new(),
                order: Vec::new(),
                hero_names: BTreeMap::new(),
                player_names: BTreeMap::new(),
                town_names: Vec::new(),
            },
            told: vec![false; count],
            types: Vec::new(),
            added: Vec::new(),
            pictures: Vec::new(),
            numbers: Vec::new(),
            typed: BTreeMap::new(),
        };
        told.view(view)?;
        Ok(told)
    }

    /// The art of what Expert View Earth's cast told of the tiles its viewer has not explored (E24
    /// M6 T6g, design-m6 §6.46, *provisional*; [`WorldPictures`], `crate::world`): the shown
    /// tiles' pictures on a map of `size` and `levels`, and the decorations and flat objects drawn
    /// there, in the map's order, none typed.
    ///
    /// # Errors
    /// As [`Self::of`]'s.
    pub fn world(
        pictures: &WorldPictures,
        (size, levels): (usize, usize),
    ) -> Result<Self, ArtError> {
        let count = size.saturating_mul(size).saturating_mul(levels);
        let mut told = Self {
            art: MapArt {
                size,
                levels,
                tiles: vec![UNTOLD; count],
                templates: Vec::new(),
                objects: Vec::new(),
                order: Vec::new(),
                hero_names: BTreeMap::new(),
                player_names: BTreeMap::new(),
                town_names: Vec::new(),
            },
            told: vec![false; count],
            types: Vec::new(),
            added: Vec::new(),
            pictures: Vec::new(),
            numbers: Vec::new(),
            typed: BTreeMap::new(),
        };
        for (i, &place) in pictures.tiles.iter().enumerate() {
            let picture = usize::try_from(place)
                .ok()
                .and_then(|p| p.checked_sub(1))
                .and_then(|p| pictures.palette.get(p));
            if let (Some(TilePicture(t)), Some(art), Some(shown)) =
                (picture, told.art.tiles.get_mut(i), told.told.get_mut(i))
            {
                *art = tile(&record(*t));
                *shown = true;
            }
        }
        told.templates(&pictures.templates, 0)?;
        for (i, object) in pictures.objects.iter().enumerate() {
            let a = object.anchor();
            told.object(i, ObjectPicture(a.x, a.y, a.level, None, object.template()))?;
        }
        Ok(told)
    }

    /// What the whole view `view` tells beyond this art (E24 M8 T2b3b2, *provisional*: a record's
    /// later snapshot): its tiles' pictures, its templates past those held, and its objects these
    /// do not hold, each after them with its place in the map's order (the view's objects are all
    /// told in that order, those held among them); the new objects' indexes. A view told no
    /// pictures (the engine's projection, as a hot seat's battle's end gave until E24 M8 T3e1)
    /// tells nothing.
    ///
    /// # Errors
    /// As [`Self::of`]'s; [`ArtError::Told`]: the view's objects do not hold this art's in order.
    pub fn view(&mut self, view: &Adventure) -> Result<Range<usize>, ArtError> {
        let held = self.art.objects.len();
        let p = &view.pictures;
        if p.palette.is_empty() && p.templates.is_empty() && p.objects.is_empty() {
            return Ok(held..held);
        }
        self.tiles(view)?;
        let skip = self.numbers.len().min(p.templates.len());
        self.templates(&p.templates[skip..], skip)?;
        let ours = self.told_order();
        let mut kept = ours.iter().peekable();
        let mut order = Vec::with_capacity(p.objects.len().max(ours.len()));
        for (i, &picture) in p.objects.iter().enumerate() {
            match kept.peek() {
                Some(&&o) if self.pictures.get(o) == Some(&Some(picture)) => {
                    kept.next();
                    order.push(o);
                }
                _ => order.push(self.object(i, picture)?),
            }
        }
        if kept.next().is_some() {
            return Err(ArtError::Told);
        }
        self.set_order(order);
        Ok(held..self.art.objects.len())
    }

    /// What a reveal tells (E24 M8 T2b3b2, *provisional*): `revealed` its pictures (its templates
    /// numbered on after those held, its objects each with its place among all the viewer was told,
    /// [`Pictures::places`], as the protocol's fold puts them: one without a place or past those
    /// held after them), `view` the view with it folded in (the tiles it shows); the new objects'
    /// indexes, after those held. A tile told keeps its pictures (one hidden again is the shroud's).
    ///
    /// # Errors
    /// As [`Self::of`]'s.
    pub fn reveal(
        &mut self,
        revealed: &Pictures,
        view: &Adventure,
    ) -> Result<Range<usize>, ArtError> {
        let held = self.art.objects.len();
        self.tiles(view)?;
        let numbered = self.numbers.len();
        self.templates(&revealed.templates, numbered)?;
        let mut order = self.told_order();
        let mut places = revealed.places.iter();
        for (i, &picture) in revealed.objects.iter().enumerate() {
            let index = self.object(i, picture)?;
            let at = places.next().map_or(order.len(), |&place| {
                usize::try_from(place).map_or(order.len(), |place| place.min(order.len()))
            });
            order.insert(at, index);
        }
        self.set_order(order);
        Ok(held..self.art.objects.len())
    }

    /// The pictures of the tiles `view` shows taken; the others' kept.
    fn tiles(&mut self, view: &Adventure) -> Result<(), ArtError> {
        let (size, levels, count) = sides(view)?;
        if (size, levels) != (self.art.size, self.art.levels) || count != self.art.tiles.len() {
            return Err(ArtError::Sides(view.width, view.height));
        }
        for (i, picture) in view.tile_pictures().into_iter().enumerate() {
            if let (Some(TilePicture(t)), Some(art), Some(told)) =
                (picture, self.art.tiles.get_mut(i), self.told.get_mut(i))
            {
                *art = tile(&record(t));
                *told = true;
            }
        }
        Ok(())
    }

    /// The templates `templates` added, the first numbered `first`.
    fn templates(&mut self, templates: &[TemplatePicture], first: usize) -> Result<(), ArtError> {
        for (i, t) in templates.iter().enumerate() {
            let name = t.def.as_bytes();
            if name.is_empty() || !name.iter().all(u8::is_ascii_graphic) {
                return Err(ArtError::Name(first + i));
            }
            self.numbers.push(self.art.templates.len());
            self.art.templates.push(TemplateArt {
                def: t.def.clone(),
                passable: t.passable,
                visitable: t.visitable,
                class: t.class,
                subclass: t.subclass,
                priority: t.priority,
            });
        }
        Ok(())
    }

    /// The object `picture` (the `i`th told) added after those held: its index.
    fn object(&mut self, i: usize, picture: ObjectPicture) -> Result<usize, ArtError> {
        let template = usize::try_from(picture.template())
            .ok()
            .and_then(|t| self.numbers.get(t).copied())
            .ok_or(ArtError::Template(i))?;
        let a = picture.anchor();
        let (Ok(x), Ok(y)) = (u8::try_from(a.x), u8::try_from(a.y)) else {
            return Err(ArtError::Anchor(i));
        };
        let index = self.art.objects.len();
        self.art.objects.push(ObjectArt {
            anchor: Pos { x, y, z: a.level },
            template,
        });
        if let Some(t) = picture.object_type() {
            let key = (t, a.level, a.y, a.x);
            self.typed.entry(key).or_default().push(index);
        }
        self.types.push(picture.object_type());
        self.pictures.push(Some(picture));
        Ok(index)
    }

    /// An object of the type `object_type` on `at` added in play (E24 M8 T9, R3-7, *provisional*),
    /// drawn with the game's template `template`, as the mouse-over records it: after every told one in the map's order, its index for good; found
    /// before an earlier one of its type on its anchor (one beaten there).
    pub fn add(&mut self, object_type: u16, at: Pos, template: &TemplateArt) -> Added {
        let template = self.template(template);
        let order = self.told_order();
        let index = self.art.objects.len();
        self.art.objects.push(ObjectArt {
            anchor: at,
            template,
        });
        let key = (object_type, at.z, u16::from(at.y), u16::from(at.x));
        self.typed.entry(key).or_default().insert(0, index);
        self.types.push(Some(object_type));
        self.pictures.push(None);
        let template = &self.art.templates[template];
        let added = Added {
            object: index,
            at,
            class: template.class,
            subclass: template.subclass,
        };
        self.added.push(added);
        self.set_order(order);
        added
    }

    /// The number of `template` in the art, added after those held where it is none of them.
    fn template(&mut self, template: &TemplateArt) -> usize {
        let templates = &mut self.art.templates;
        templates
            .iter()
            .position(|t| t == template)
            .unwrap_or_else(|| {
                templates.push(template.clone());
                templates.len() - 1
            })
    }

    /// The told objects from index `from` on that are drawn with another template than the map's
    /// (E24 M6 T9, design-m6 §6.59): `became` gives an object's by its type and the map's, none to
    /// leave it. A random dwelling's is the one the original gives it as the map loads
    /// (`random_dwellings_resolve` 0x502B60), so its picture, its cells and its entrance are that
    /// dwelling's.
    pub fn resolve(
        &mut self,
        from: usize,
        became: &dyn Fn(u16, &TemplateArt) -> Option<TemplateArt>,
    ) {
        for index in from..self.art.objects.len() {
            let held = self.art.objects[index].template;
            let template = self.types[index]
                .zip(self.art.templates.get(held))
                .and_then(|(object_type, template)| became(object_type, template));
            if let Some(template) = template {
                self.art.objects[index].template = self.template(&template);
            }
        }
    }

    /// The told objects in the map's order, those added in play left out.
    fn told_order(&self) -> Vec<usize> {
        let told = |i: &usize| self.pictures.get(*i).is_some_and(Option::is_some);
        self.art.in_order().filter(told).collect()
    }

    /// The told object the view's object `object` is (E24 M8 T2b3b2, *provisional*): of its type
    /// on its anchor, as the session tells a typed object (`h3_protocol`'s session: its type and
    /// anchor, one of alike objects on one anchor either way), the first not `taken` by its index;
    /// none for one not told (an object added in play has no picture of the file's).
    #[must_use]
    pub fn find(&self, object: &Object, taken: &[bool]) -> Option<usize> {
        self.find_at((object.object_type, object.anchor), taken)
    }

    /// [`Self::find`]'s by the object's type and anchor, as an event names it (E24 M8 T9).
    #[must_use]
    pub fn find_at(&self, (object_type, a): (u16, WirePos), taken: &[bool]) -> Option<usize> {
        let key = (object_type, a.level, a.y, a.x);
        let found = self.typed.get(&key)?;
        found
            .iter()
            .copied()
            .find(|&i| !taken.get(i).copied().unwrap_or(false))
    }

    /// The map's order `order` of the told objects held, those added in play after them: none
    /// kept where it is their indexes'.
    fn set_order(&mut self, mut order: Vec<usize>) {
        order.extend(self.added.iter().map(|a| a.object));
        let own = order.iter().enumerate().all(|(i, &o)| i == o);
        self.art.order = if own { Vec::new() } else { order };
    }
}

/// A view's side, levels and tile count.
///
/// # Errors
/// [`ArtError::Sides`]: the map is not square; [`ArtError::Tiles`]: its tiles do not fill its
/// levels.
fn sides(view: &Adventure) -> Result<(usize, usize, usize), ArtError> {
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
    Ok((size, levels, expected))
}

/// The pictures of the map `raw` as the in-process host gives them to its session (E24 M8 T2b3a;
/// ADR-0020 point 8 as amended: a hot seat's session tells its views the map's pictures as a
/// server does): `h3_map::pictures`' layer in the protocol's terms, an event's and the Grail's
/// objects left untold (`h3_map::pictures::TemplatePicture::shown`). The server's
/// `whole::map_pictures` copied (the user, E24 M8 T2b3a: a refactoring target, not in E24); here
/// since E24 M8 T2b3b2, where both `h3-map` and the protocol are read (the hot seat's host's and
/// the tests').
///
/// # Errors
/// [`h3_map::PicturesError`]: the map has no picture layer.
pub fn map_pictures(raw: &RawMap) -> Result<MapPictures, h3_map::PicturesError> {
    let layer = h3_map::pictures(raw)?;
    let tiles = (layer.tiles.iter())
        .map(|t| {
            TilePicture([
                t.terrain,
                t.view,
                t.river,
                t.river_dir,
                t.road,
                t.road_dir,
                t.flags,
            ])
        })
        .collect();
    let shown = |template: u32| {
        usize::try_from(template)
            .ok()
            .and_then(|t| layer.templates.get(t))
            .is_some_and(h3_map::pictures::TemplatePicture::shown)
    };
    let objects = (layer.objects.iter())
        .map(|o| shown(o.template).then_some(o.template))
        .collect();
    let cells = layer.templates.iter().map(|t| t.cells).collect();
    let templates = (layer.templates.into_iter())
        .map(|t| TemplatePicture {
            def: t.def,
            passable: t.passable,
            visitable: t.visitable,
            class: t.class,
            subclass: t.subclass,
            priority: t.priority,
        })
        .collect();
    Ok(MapPictures {
        tiles,
        templates,
        cells,
        objects,
        // The texts refuse what the pictures refused already (an object without its template).
        texts: map_texts(h3_map::texts(raw).unwrap_or_default()),
        // The host's to give, which reads a map as a scenario list does.
        summary: None,
    })
}

/// The map's texts as the in-process host gives them to its session with the pictures (E24 M8
/// T3b, MCL-Q62 (a): a hot seat's session tells each with the event or the question that shows it,
/// as a server does): `h3_map::texts` in the protocol's terms, the server's `whole::map_texts`
/// copied (the refactoring target's fourth part).
fn map_texts(texts: h3_map::Texts) -> MapTexts {
    use h3_map::texts::TextKind as Kind;
    let objects = (texts.objects.into_iter())
        .map(|o| ObjectText {
            index: o.index,
            kind: match o.kind {
                Kind::Pandora => TextKind::Pandora,
                Kind::Guards => TextKind::Guards,
                Kind::Sign => TextKind::Sign,
                Kind::Event => TextKind::Event,
                Kind::QuestFirst => TextKind::QuestFirst,
                Kind::QuestNext => TextKind::QuestNext,
                Kind::QuestDone => TextKind::QuestDone,
            },
            text: o.text,
        })
        .collect();
    MapTexts {
        objects,
        timed: texts.timed,
        towns: texts.towns,
        rumours: texts.rumours,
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
