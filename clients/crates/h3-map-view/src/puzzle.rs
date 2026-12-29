//! The puzzle map (E24 L8, `docs/epics/E24-design-last.md` §9.82, *provisional* where the agent
//! chose): what `puzzle_map_show` 0x41A7F0 shows for the adventure options' second button, the key
//! P, the view of the world's button and an Obelisk's first visit: the whole screen's dialog
//! (0x52C1E0: `puzzle.pcx` in the viewing player's colours, its logo and title, OK, the resource
//! bar), the 48 pieces of the player's faction's puzzle over the map's place, then, on a map with
//! Obelisks, those uncovered dissolved off the map round the Grail's place.
//!
//! - **What it is drawn from** ([`Facts`]): the engine's projection (`GameQuery::Puzzle`): the
//!   pieces uncovered, the tiles they lay open and what stands there, by their place in the view.
//!   It never tells the view's place on the map nor the Grail's tile (decision 284, the user's), so
//!   the mark the original draws there (T-41) is a recording's alone ([`Facts::mark`]).
//! - **The pieces' places and order** are the rules' (`h3_towns::Puzzle`: TWN-PUZ-001), their
//!   pictures' names the layout's by the faction.
//! - **The drawing** ([`Canvas`]): every piece in its rank's order over the dialog, the view's gems;
//!   then the map's view in its puzzle's mode (`crate::scene::puzzled`), its rectangle turned grey
//!   (0x44E940 with a saturation of 0), the pieces still covered and the gems again; the first
//!   picture dissolved into the second in eight steps ([`PuzzleLayout::step_ms`]), none where no
//!   piece is uncovered.
//! - **The window** ([`Open`]): OK alone, its keys Enter and Escape; no hint, no help.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{Puzzle, PuzzleObject, WorldObject, WorldPictures};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_render::tint::{Tint, adjust_hue_saturation};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::input::{Did, Input};
use h3_ui::press::Samples;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{self, Dialog, Shown};
use serde::Deserialize;

use crate::art::told::ToldArt;
use crate::art::{ArtError, MapArt};
use crate::batch::{self, Batch};
use crate::compose::{ComposeError, reduced};
use crate::layout::AdventureLayout;
use crate::live::{Live, Moment};
use crate::objects::{self, Shapes};
use crate::scene::{Draw, Scene, SceneError, TileIndex, puzzled};
use crate::tables::Tables;

/// The window's items by the original's ids but the logo's, the title's and OK's box's (−1 there).
pub mod id {
    /// The background.
    pub const BACKGROUND: u16 = 200;
    /// The title.
    pub const TITLE: u16 = 202;
    /// OK (0x7802).
    pub const OK: u16 = 30722;
}

/// The string catalogue's key of the title (GENRLTXT 464).
pub const TITLE: &str = "map.puzzle.title";

/// The dissolve's steps (`screen_dissolve` 0x602DC0).
pub const STEPS: u8 = 8;

/// The puzzle map's layout (`clients/map/layouts/adventure.toml`, `[puzzle]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzleLayout {
    /// The rectangle the map is shown in, turned grey and dissolved (left, top, right, bottom; the
    /// last two exclusive); the pieces' places are from its corner.
    pub area: [i32; 4],
    /// The grey's hue and saturation, the bits of the f32 values the original passes.
    pub tint: [u32; 2],
    /// A dissolve's step, ms.
    pub step_ms: u32,
    /// The resource bar's rectangle, the adventure screen's own under the window.
    pub bar: [i32; 4],
    /// The start of the pieces' pictures' names by the faction's key (`puz%s%02d.pcx` with
    /// `puzzle_faction_codes` 0x681880), the piece's number and `.pcx` after it.
    pub pieces: BTreeMap<String, String>,
    /// The sound as it opens (`Obelisk.wav`), cut at its close.
    pub sound: String,
    /// The window's items.
    pub dialog: Dialog,
}

impl PuzzleLayout {
    /// Whether a rule is broken: a dissolve's step of at least 1 ms, the area's sides in order.
    ///
    /// # Errors
    /// The rule broken.
    pub fn check(&self) -> Result<(), String> {
        let [left, top, right, bottom] = self.area;
        if self.step_ms == 0 || left >= right || top >= bottom {
            return Err(format!(
                "the puzzle map's area {:?} or its dissolve's step of {} ms",
                self.area, self.step_ms
            ));
        }
        Ok(())
    }

    /// The picture of piece `piece` of the puzzle of the faction of the key `faction`; none for a
    /// faction it does not name.
    #[must_use]
    pub fn picture(&self, faction: &str, piece: usize) -> Option<String> {
        let start = self.pieces.get(faction)?;
        Some(format!("{start}{piece:02}.pcx"))
    }
}

/// The columns and rows of the small map left of and above the view (an object's 8 × 6 cells at
/// most, less the one it is told for): what stands at the view's edge is ordered among the others by
/// their cells beyond it too, as on the whole map (`objects`' `higher_somewhere`, 0x505342).
pub(crate) const MARGIN: [u16; 2] = [7, 5];

/// What the uncovered pieces lay open, ready to draw: the tiles and objects by their place in the
/// view, on a small map of its own ([`MARGIN`] before the view's first tile).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ground {
    pub(crate) art: MapArt,
    pub(crate) live: Live,
    pub(crate) shapes: Shapes,
    pub(crate) index: TileIndex,
    /// The tiles open on the map, by the small map's place.
    shown: Vec<bool>,
    /// The tiles open off the map, by the small map's place, with the map's edge's frame there.
    edges: BTreeMap<(i32, i32), u8>,
}

impl Ground {
    /// Whether the small map's tile (`x`, `y`) lies open on the map.
    pub(crate) fn shows(&self, x: i32, y: i32) -> bool {
        let tile = |v: i32| usize::try_from(v).ok().filter(|&v| v < self.art.size);
        tile(x)
            .zip(tile(y))
            .and_then(|(x, y)| self.shown.get(y * self.art.size + x).copied())
            .unwrap_or(false)
    }

    /// The map's edge's frame at the small map's tile (`x`, `y`), where it lies open off the map.
    pub(crate) fn edge(&self, x: i32, y: i32) -> Option<u8> {
        self.edges.get(&(x, y)).copied()
    }
}

/// The art of what `puzzle`'s uncovered pieces lay open, for its shapes to be loaded and
/// [`Facts::new`]: a small square map with the view's top-left tile at [`MARGIN`]; none for a
/// puzzle without a map (no Obelisks), or a session whose host gave no pictures.
///
/// # Errors
/// As [`ToldArt::world`]'s; [`ArtError::Anchor`]: an object's place lies further past the view than
/// a picture reaches back ([`MARGIN`]), so that nothing of it stands in the view.
pub fn art(puzzle: &Puzzle) -> Result<Option<ToldArt>, ArtError> {
    let pictures = &puzzle.pictures;
    let columns = usize::from(puzzle.columns).max(1);
    if puzzle.tiles.is_empty() || (pictures.tiles.is_empty() && pictures.edges.is_empty()) {
        return Ok(None);
    }
    let [left, top] = MARGIN;
    let on = |o: &PuzzleObject| {
        let (column, row) = o.place();
        (column.saturating_add(left), row.saturating_add(top))
    };
    let rows = puzzle.tiles.len().div_ceil(columns);
    // Before the small map is made: its side is the farthest object's place.
    let past = |o: &PuzzleObject| {
        let (column, row) = o.place();
        usize::from(column) >= columns + usize::from(left)
            || usize::from(row) >= rows + usize::from(top)
    };
    if let Some(far) = pictures.objects.iter().position(past) {
        return Err(ArtError::Anchor(far));
    }
    let reach = pictures.objects.iter().map(|o| {
        let (x, y) = on(o);
        usize::from(x.max(y)) + 1
    });
    let (left, top) = (usize::from(left), usize::from(top));
    let size = reach.fold((left + columns).max(top + rows), usize::max);
    let mut tiles = alloc::vec![0; size * size];
    let lines = tiles.chunks_mut(size).skip(top);
    for (line, told) in lines.zip(pictures.tiles.chunks(columns)) {
        for (tile, &picture) in line.iter_mut().skip(left).zip(told) {
            *tile = picture;
        }
    }
    let world = WorldPictures {
        palette: pictures.palette.clone(),
        tiles,
        templates: pictures.templates.clone(),
        objects: pictures
            .objects
            .iter()
            .map(|o| {
                let (x, y) = on(o);
                WorldObject(x, y, 0, o.template())
            })
            .collect(),
    };
    ToldArt::world(&world, (size, 1)).map(Some)
}

/// A piece: its picture and its corner on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Its picture.
    pub picture: String,
    /// Its corner.
    pub at: [i32; 2],
    /// It is uncovered.
    pub uncovered: bool,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The pieces in their ranks' order (`puzzle_piece_order` 0x681F64), the order they are drawn.
    pub pieces: Vec<Piece>,
    /// What the uncovered ones lay open; none without a map.
    pub ground: Option<Ground>,
    /// The view's place of the original's mark of the Grail's tile: a recording's, for the
    /// comparisons; never play's, which is not told it.
    pub mark: Option<[i32; 2]>,
}

impl Facts {
    /// The puzzle `puzzle` of the faction of the key `faction`, its pieces' places and order the
    /// rules' (`record`), its `told` art's shapes loaded.
    ///
    /// # Errors
    /// A faction the layout does not name, or as [`TileIndex::build`]'s.
    pub fn new(
        puzzle: &Puzzle,
        (faction, record): (&str, &h3_towns::Puzzle),
        told: Option<(ToldArt, Shapes)>,
        (tables, layout): (&Tables, &AdventureLayout),
        bugs: Bugs,
    ) -> Result<Self, String> {
        let look = &layout.puzzle;
        let [left, top, ..] = look.area;
        let pieces = record.order.iter().map(|&p| {
            let piece = usize::from(p);
            let picture = look
                .picture(faction, piece)
                .ok_or_else(|| format!("no pieces of the puzzle of `{faction}`"))?;
            let place = record.pieces.get(piece).map_or([0, 0], |r| [r.x, r.y]);
            Ok(Piece {
                picture,
                at: [
                    left.saturating_add(place[0].into()),
                    top.saturating_add(place[1].into()),
                ],
                uncovered: puzzle.pieces.0.checked_shr(p.into()).unwrap_or(0) & 1 == 1,
            })
        });
        let pieces = pieces.collect::<Result<Vec<_>, String>>()?;
        let ground = match told {
            Some((told, shapes)) => {
                let (art, shown) = (told.art, told.told);
                let live = Live::at_start(None, &art, 0, &tables.map.towns);
                let index = TileIndex::build(&art, &live, tables, layout, &shapes, 0, bugs)
                    .map_err(|e: SceneError| format!("{e}"))?;
                let columns = i32::from(puzzle.columns).max(1);
                let edges = puzzle.pictures.edges.iter().map(|edge| {
                    let at = i32::from(edge.0);
                    let [left, top] = MARGIN.map(i32::from);
                    ((at % columns + left, at / columns + top), edge.1)
                });
                Some(Ground {
                    art,
                    live,
                    shapes,
                    index,
                    shown,
                    edges: edges.collect(),
                })
            }
            None => None,
        };
        Ok(Self {
            pieces,
            ground,
            mark: None,
        })
    }

    /// The animation phases of what stands there, `of` an object's anchor by its place in the view
    /// and its picture: a recording's, read from the original's memory. Play's are 0, no phase
    /// being told.
    pub fn phases(&mut self, of: impl Fn([i32; 2], &str) -> Option<u8>) {
        let [left, top] = MARGIN.map(i32::from);
        for ground in self.ground.iter_mut() {
            let art = &ground.art;
            for (index, object) in art.objects.iter().enumerate() {
                let (a, def) = (object.anchor, objects::template(art, index).map(|t| &t.def));
                let place = [i32::from(a.x) - left, i32::from(a.y) - top];
                if let Some(phase) = def.and_then(|def| of(place, def)) {
                    ground.index.set_phase(index, phase);
                }
            }
        }
    }

    /// Whether a piece shows the map under it: then the pieces dissolve off it.
    #[must_use]
    pub fn opens(&self) -> bool {
        self.ground.is_some() && self.pieces.iter().any(|p| p.uncovered)
    }

    /// The pieces' draws in their order: every one, or those still covered alone.
    fn draws(&self, all: bool) -> impl Iterator<Item = ui::Draw> + '_ {
        (self.pieces.iter())
            .filter(move |p| all || !p.uncovered)
            .map(|p| ui::Draw::Picture {
                picture: p.picture.clone(),
                x: p.at[0],
                y: p.at[1],
                player: None,
                size: None,
            })
    }
}

/// The window's picture: what its canvas draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The window's items, every piece over them, the view's gems.
    pub covered: Scene,
    /// The map's view, then the pieces still covered and the gems; none where nothing opens.
    pub opened: Option<[Scene; 2]>,
    /// The window's items alone, drawn again as its loop begins (`dialog_run_modal` 0x5FF460, after
    /// the pieces' dissolve): its background, open where the view is, over the gems' rims beside it.
    pub items: Scene,
}

impl Picture {
    /// The picture of `facts` in the window `open`, at `moment` for `viewer`.
    ///
    /// # Errors
    /// As [`crate::scene::scene`]'s.
    pub fn new(
        facts: &Facts,
        open: &Open,
        (tables, layout): (&Tables, &AdventureLayout),
        (viewer, moment): (u8, Moment),
        bugs: Bugs,
    ) -> Result<Self, SceneError> {
        let gems = || {
            layout.view.gems.iter().map(move |gem| Draw::Gem {
                def: gem.def.clone(),
                frame: u32::from(viewer),
                x: gem.at[0],
                y: gem.at[1],
            })
        };
        let over = |draws: Vec<Draw>| Scene {
            draws,
            view: None,
            cycles: Vec::new(),
            flags: tables.map.owners.palette.clone(),
            bugs,
        };
        let items = || open.draws(&layout.player_palette).into_iter();
        let covered = items().chain(facts.draws(true)).map(Draw::Dialog);
        let opened = match &facts.ground {
            Some(ground) if facts.opens() => {
                let view = puzzled::scene(ground, (tables, layout), moment, facts.mark, bugs)?;
                let still = facts.draws(false).map(Draw::Dialog);
                Some([view, over(still.chain(gems()).collect())])
            }
            _ => None,
        };
        Ok(Self {
            covered: over(covered.chain(gems()).collect()),
            opened,
            items: over(items().map(Draw::Dialog).collect()),
        })
    }

    /// Every asset it draws, upper-cased.
    #[must_use]
    pub fn names(&self) -> BTreeSet<String> {
        let opened = self.opened.iter().flatten();
        core::iter::once(&self.covered)
            .chain(opened)
            .flat_map(batch::names)
            .collect()
    }
}

/// The window's pictures: every piece on it as it opens, and as it stays, the uncovered ones gone.
#[derive(Debug, Clone)]
pub struct Canvas {
    /// Before the dissolve, where there is one.
    covered: Option<Screen>,
    stays: Screen,
    area: [i32; 4],
}

impl Canvas {
    /// `picture` drawn over the screen `under` (whose resource bar it keeps).
    ///
    /// # Errors
    /// An asset it names not in `batch`.
    pub fn new(
        under: &Screen,
        picture: &Picture,
        batch: &Batch,
        layout: &PuzzleLayout,
    ) -> Result<Self, ComposeError> {
        let mut covered = under.clone();
        reduced::onto(&mut covered, &picture.covered, batch)?;
        covered.copy_rect(under, layout.bar.map(i64::from));
        let mut stays = covered.clone();
        let covered = match &picture.opened {
            None => None,
            Some([view, over]) => {
                let opened = &mut stays;
                reduced::onto(opened, view, batch)?;
                let [left, top, right, bottom] = layout.area;
                let [hue, saturation] = layout.tint;
                adjust_hue_saturation(
                    opened,
                    [left, top],
                    [right.saturating_sub(left), bottom.saturating_sub(top)],
                    Tint { hue, saturation },
                );
                reduced::onto(opened, over, batch)?;
                Some(covered)
            }
        };
        reduced::onto(&mut stays, &picture.items, batch)?;
        stays.copy_rect(under, layout.bar.map(i64::from));
        Ok(Self {
            covered,
            stays,
            area: layout.area,
        })
    }

    /// Whether it dissolves as it opens.
    #[must_use]
    pub const fn dissolves(&self) -> bool {
        self.covered.is_some()
    }

    /// What shows at the dissolve's step `step`: from 0 (every piece) to [`STEPS`] and past it (the
    /// uncovered ones gone).
    #[must_use]
    pub fn screen(&self, step: u8) -> Screen {
        match &self.covered {
            Some(covered) if step < STEPS => {
                let mut screen = covered.clone();
                screen.dissolve_rect(&self.stays, self.area.map(i64::from), step);
                screen
            }
            _ => self.stays.clone(),
        }
    }
}

/// What an input did to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing drawn.
    Nothing,
    /// OK drawn again.
    Changed,
    /// Closed.
    Closed,
}

/// The window open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    dialog: Dialog,
    shown: Shown,
    input: Input,
    samples: Samples,
}

impl Open {
    /// The window opened for `viewer`, its title from `texts`.
    #[must_use]
    pub fn new(layout: &PuzzleLayout, texts: &Catalogue, viewer: u8, bugs: Bugs) -> Self {
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, viewer);
        shown
            .texts
            .insert(id::TITLE, texts.text(TITLE, &Args::new()));
        Self {
            dialog: layout.dialog.clone(),
            shown,
            input: Input::new(bugs),
            samples: Samples::default(),
        }
    }

    /// The window's items' draws, `players` the players' palette.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<ui::Draw> {
        self.dialog.draws(&self.shown, players)
    }

    /// OK's draw alone, over the window's picture.
    #[must_use]
    pub fn button(&self, players: &str) -> Vec<ui::Draw> {
        let dialog = Dialog {
            items: self.dialog.item(id::OK).into_iter().cloned().collect(),
            ..self.dialog.clone()
        };
        dialog.draws(&self.shown, players)
    }

    /// The button samples started since they were last taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// The left button pressed at `point`.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        let did = self.input.press(&self.dialog, &mut self.shown, point);
        self.did(did)
    }

    /// The mouse moved to `point`.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let did = self.input.moved(&self.dialog, &mut self.shown, point);
        self.did(did)
    }

    /// The left button released.
    pub fn release(&mut self) -> Answer {
        let did = self.input.release(&mut self.shown);
        self.did(did)
    }

    /// The right button released: it ends OK's hold by the mouse as the left's does.
    pub fn right_release(&mut self) -> Answer {
        let did = self.input.right_release(&mut self.shown);
        self.did(did)
    }

    /// A key pressed, by its scan code: Enter and Escape put OK down, held by the key `by`.
    pub fn key(&mut self, code: u8, by: &str) -> Answer {
        if !matches!(code, RETURN | ESCAPE) {
            return Answer::Nothing;
        }
        let did = self.input.key(&mut self.shown, id::OK, by);
        self.did(did)
    }

    /// The key `by` released: OK clicks if it holds it.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.shown, by);
        self.did(did)
    }

    /// What the shared input `did`, OK's click the window's close.
    fn did(&mut self, did: Did) -> Answer {
        self.samples.did(&did);
        match did.clicked {
            Some(_) => Answer::Closed,
            None if did.changed => Answer::Changed,
            None => Answer::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
