//! The assets a scene needs, decoded once before it is drawn (E24 M1 T3b1, *provisional*; as
//! `h3-view`'s checkpoint batch, ADR-0020 point 7, which is the client lane's; the decoded DEF,
//! [`Sprite`], is the common crate's since E24 M3 T1a). The adapter reads the bytes from the
//! archives and adds them by name; [`names`] says which a scene needs.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_assets::def::{decode_frame, parse_def};
use h3_assets::fnt::{Font, decode_fnt};
use h3_assets::palette::{Palette, decode_pal};
use h3_assets::pcx::{Pcx, decode_pcx};

use h3_ui::paint::Assets;
use h3_ui::sprite::Sprite;

use crate::draw::{FrameSpans, Spans};
use crate::scene::{Draw, Scene};

/// The DEFs the game draws with frames of another DEF, `(drawn, lender)`: a frame's pixels are
/// taken by its name from the DEF loaded first with that name, its palette the drawn DEF's own
/// (observed, E24 M6 T6d1, design-m6 §6.37: the market's Max, `TPMrkBu6.def`, whose frames
/// `TPMrkXbn.pcx` to `TPMrkXbd.pcx` show `TPMrkB.def`'s arrows in its own golden palette, Trade's
/// `TPMrkB.def` created before it in each screen; recorded, `open`, `pair`, `press-max`).
pub const FRAMES_BY_NAME: [(&str, &str); 1] = [("TPMRKBU6.DEF", "TPMRKB.DEF")];

/// The decoded assets, by upper-cased name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Batch {
    /// Each DEF with its frames' spans, by the frames' offsets (E24 M3 T2b2).
    sprites: BTreeMap<String, (Sprite, BTreeMap<u32, Spans>)>,
    pictures: BTreeMap<String, Pcx>,
    palettes: BTreeMap<String, Palette>,
    fonts: BTreeMap<String, Font>,
}

/// Why an asset is not in the batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchError {
    /// The name's extension is not one a batch holds (`.DEF`, `.PCX`, `.PAL`, `.FNT`).
    Kind(String),
    /// The bytes do not decode: the name and the decoder's error.
    Decode(String, String),
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind(name) => write!(f, "{name}: not a DEF, PCX, PAL or FNT"),
            Self::Decode(name, why) => write!(f, "{name}: {why}"),
        }
    }
}

impl Batch {
    /// Decodes `bytes` as the asset `name` (by its extension) and keeps it.
    ///
    /// # Errors
    /// An extension the batch does not hold, bytes that do not decode.
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), BatchError> {
        let upper = name.to_ascii_uppercase();
        let failed = |e: h3_assets::Error| BatchError::Decode(upper.clone(), format!("{e:?}"));
        if upper.ends_with(".DEF") {
            let def = parse_def(bytes).map_err(failed)?;
            let mut frames = BTreeMap::new();
            for offset in def.offsets() {
                frames.insert(offset, decode_frame(bytes, offset).map_err(failed)?);
            }
            let spans = frames.iter().map(|(&o, f)| (o, Spans::of(f))).collect();
            self.sprites.insert(upper, (Sprite { def, frames }, spans));
            self.lend();
        } else if upper.ends_with(".PCX") {
            let picture = decode_pcx(bytes).map_err(failed)?;
            self.pictures.insert(upper, picture);
        } else if upper.ends_with(".PAL") {
            let palette = decode_pal(bytes).map_err(failed)?.palette;
            self.palettes.insert(upper, palette);
        } else if upper.ends_with(".FNT") {
            let font = decode_fnt(bytes).map_err(failed)?;
            self.fonts.insert(upper, font);
        } else {
            return Err(BatchError::Kind(upper));
        }
        Ok(())
    }

    /// Each drawn DEF of [`FRAMES_BY_NAME`] whose lender is kept too: its frames named as the
    /// lender's take the lender's pixels (its own palette kept).
    fn lend(&mut self) {
        for (drawn, lender) in FRAMES_BY_NAME {
            let Some((from, _)) = self.sprites.get(lender) else {
                continue;
            };
            let lent: BTreeMap<String, _> = (from.def.groups.iter())
                .flat_map(|g| g.frames.iter())
                .flat_map(|f| (from.frames.get(&f.offset)).map(|p| (f.name.clone(), p.clone())))
                .collect();
            let Some((to, spans)) = self.sprites.get_mut(drawn) else {
                continue;
            };
            let named: Vec<(u32, String)> = (to.def.groups.iter())
                .flat_map(|g| g.frames.iter())
                .map(|f| (f.offset, f.name.clone()))
                .collect();
            for (offset, name) in named {
                if let Some(frame) = lent.get(&name) {
                    spans.insert(offset, Spans::of(frame));
                    to.frames.insert(offset, frame.clone());
                }
            }
        }
    }

    /// Keeps `picture` as `name` (a picture made of another, E24 M7 T4c2: a flashed outline,
    /// `crate::town::flash_picture`).
    pub fn add_picture(&mut self, name: &str, picture: Pcx) {
        self.pictures.insert(name.to_ascii_uppercase(), picture);
    }

    /// The DEF `name`.
    #[must_use]
    pub fn sprite(&self, name: &str) -> Option<&Sprite> {
        upper(&self.sprites, name).map(|(sprite, _)| sprite)
    }

    /// The DEF `name` as the view's drawers take it: its frames with their spans.
    #[must_use]
    pub fn drawable(&self, name: &str) -> Option<Drawable<'_>> {
        upper(&self.sprites, name).map(|(sprite, spans)| Drawable { sprite, spans })
    }

    /// The picture `name`.
    #[must_use]
    pub fn picture(&self, name: &str) -> Option<&Pcx> {
        upper(&self.pictures, name)
    }

    /// The palette `name`.
    #[must_use]
    pub fn palette(&self, name: &str) -> Option<&Palette> {
        upper(&self.palettes, name)
    }

    /// The font `name` (E24 M3 T2a: the dialog's texts).
    #[must_use]
    pub fn font(&self, name: &str) -> Option<&Font> {
        upper(&self.fonts, name)
    }
}

/// A DEF as the view's drawers take it (E24 M3 T2b2): its frames and their spans.
#[derive(Debug, Clone, Copy)]
pub struct Drawable<'b> {
    /// The DEF.
    pub sprite: &'b Sprite,
    spans: &'b BTreeMap<u32, Spans>,
}

impl<'b> Drawable<'b> {
    /// Frame `index` of the group of id `group`, with its spans.
    #[must_use]
    pub fn frame(&self, group: u32, index: u32) -> Option<FrameSpans<'b>> {
        let group = self.sprite.def.groups.iter().find(|g| g.id == group)?;
        let at = group
            .frames
            .get(usize::try_from(index).unwrap_or(usize::MAX))?;
        // Both hold every offset the groups name.
        self.sprite
            .frames
            .get(&at.offset)
            .zip(self.spans.get(&at.offset))
    }
}

impl Assets for Batch {
    fn sprite(&self, name: &str) -> Option<&Sprite> {
        Batch::sprite(self, name)
    }
    fn picture(&self, name: &str) -> Option<&Pcx> {
        Batch::picture(self, name)
    }
    fn palette(&self, name: &str) -> Option<&Palette> {
        Batch::palette(self, name)
    }
    fn font(&self, name: &str) -> Option<&Font> {
        Batch::font(self, name)
    }
}

/// `name`'s entry of a map keyed by upper-cased names, a name with no lower-case letter looked up
/// as it is (a scene's thousands of lookups a view: E24 M2 T4b3).
fn upper<'m, T>(map: &'m BTreeMap<String, T>, name: &str) -> Option<&'m T> {
    if name.bytes().any(|b| b.is_ascii_lowercase()) {
        map.get(&name.to_ascii_uppercase())
    } else {
        map.get(name)
    }
}

/// Every asset `scene` draws, upper-cased (the flag palette when a piece takes an entry of it).
#[must_use]
pub fn names(scene: &Scene) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for draw in &scene.draws {
        match draw {
            Draw::Frame {
                picture, players, ..
            } => {
                names.insert(picture.to_ascii_uppercase());
                names.insert(players.to_ascii_uppercase());
            }
            Draw::Piece { def, flag, .. } => {
                names.insert(def.to_ascii_uppercase());
                if flag.is_some() {
                    names.insert(scene.flags.to_ascii_uppercase());
                }
            }
            Draw::Gem { def, .. } | Draw::Radar { def, .. } => {
                names.insert(def.to_ascii_uppercase());
            }
            Draw::Minimap(tiles) => {
                let (defs, owner) = tiles.drawn();
                names.extend(defs.into_iter().map(str::to_ascii_uppercase));
                if owner {
                    names.insert(scene.flags.to_ascii_uppercase());
                }
            }
            Draw::Dialog(draw) => {
                names.extend(
                    h3_ui::paint::names(draw)
                        .into_iter()
                        .map(str::to_ascii_uppercase),
                );
            }
            Draw::Within { draws, .. } => {
                names.extend(
                    (draws.iter())
                        .flat_map(h3_ui::paint::names)
                        .map(str::to_ascii_uppercase),
                );
            }
        }
    }
    // A DEF drawn with another's frames needs the lender too (E24 M6 T6d1, [`FRAMES_BY_NAME`]).
    for (drawn, lender) in FRAMES_BY_NAME {
        if names.contains(drawn) {
            names.insert(String::from(lender));
        }
    }
    names
}

/// Every asset `scene` draws as the scene spells it, once each (E24 M3 T2b1: no upper-cased copy
/// a piece; a viewer keeps those it decoded by this spelling and decodes only the new ones).
#[must_use]
pub fn spelled(scene: &Scene) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    each_spelled(scene, |name| {
        names.insert(name);
    });
    names
}

/// Hands `visit` every asset `scene` draws as the scene spells it, in order, as often as drawn.
fn each_spelled<'s>(scene: &'s Scene, mut visit: impl FnMut(&'s str)) {
    for draw in &scene.draws {
        match draw {
            Draw::Frame {
                picture, players, ..
            } => {
                visit(picture.as_str());
                visit(players.as_str());
            }
            Draw::Piece { def, flag, .. } => {
                visit(def.as_str());
                if flag.is_some() {
                    visit(scene.flags.as_str());
                }
            }
            Draw::Gem { def, .. } | Draw::Radar { def, .. } => {
                visit(def.as_str());
            }
            Draw::Minimap(tiles) => {
                let (defs, owner) = tiles.drawn();
                defs.into_iter().for_each(&mut visit);
                if owner {
                    visit(scene.flags.as_str());
                }
            }
            Draw::Dialog(draw) => h3_ui::paint::names(draw).into_iter().for_each(&mut visit),
            Draw::Within { draws, .. } => draws
                .iter()
                .flat_map(h3_ui::paint::names)
                .for_each(&mut visit),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
