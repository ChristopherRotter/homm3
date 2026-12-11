//! A scene composed into one frame (E24 M1 T3b1, *provisional*): each [`Draw`] with the drawer
//! the executable uses for it, from a [`Batch`], into a screen in the original's 16-bit format
//! (`docs/epics/E17-design.md` §3.2). The one place that decides how a named thing is drawn, as
//! `h3-view`'s compose is for the battle: the frame's picture opaque in the viewer's colours
//! (design §1.9), the view's tiles and the path's arrows through `draw_frame_raw`
//! ([`crate::draw::raw`]), the unexplored tiles' second time and the arrows' shadows through
//! 0x47E820 ([`crate::draw::shadows`]; E24 M1 T5b2, §2.2), the objects' bodies
//! and flat objects and the heroes' and boats' pictures through the flagged drawer
//! ([`crate::draw::flagged`]; an owned object's flag pixels in its entry of the flag palette,
//! E24 M1 T5b1, design §2.9), their shadows through
//! the shadow pass ([`crate::draw::shadow_pass`], §2.2), the gems through the plain drawer with
//! runs skipped (0x40F2F0: the raw drawer's literal pixels, E24 M3 T2b2), the dialog's items by
//! `h3_ui::paint` (E24 M3 T2a), the minimap's tiles as rectangles of their colours and its box
//! through the plain drawer with runs skipped (E24 M3 T3a, design §4.4). A DEF's palette is
//! cycled once per scene (design §1.6). A
//! [`Composer`] keeps a frame from scene to scene and draws only what changed (E24 M3 T2b1,
//! T2b2; design §4.2, §4.3).

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::fmt;

use h3_assets::palette::{Palette, Rgb};
use h3_assets::pcx::Pcx;
use h3_render::Bugs;
use h3_render::blit::draw_image_clipped;
use h3_render::palette::{ScreenPalette, with_player_colours};
use h3_render::screen::{PixelFormat, Screen};

use h3_ui::sprite::Sprite;

use crate::batch::{Batch, Drawable};
use crate::draw::{self, FrameSpans, Place};
use crate::minimap::{Colour, Tiles};
use crate::scene::{Cycle, Draw, Pass, Scene, ViewPlace};

/// The screen's pixel format (E17 design §3.2: the executable's 16-bit 5-6-5 screen).
pub const FORMAT: PixelFormat = PixelFormat::RGB565;

/// Why a scene does not compose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposeError {
    /// The frame is larger than a screen may be.
    Frame([u32; 2]),
    /// An asset or a frame the scene names is not in the batch.
    Missing(String),
}

impl fmt::Display for ComposeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame([w, h]) => write!(f, "a {w} x {h} frame is too large"),
            Self::Missing(what) => write!(f, "not in the batch: {what}"),
        }
    }
}

/// Draws `scene` in order onto a fresh `frame`-sized screen (black where nothing is drawn).
///
/// # Errors
/// A frame too large, or anything the scene names missing from `batch` (a picture past its DEF's
/// frames among them: the viewer refuses such a map, design §1.3).
pub fn compose(scene: &Scene, batch: &Batch, frame: [u32; 2]) -> Result<Screen, ComposeError> {
    let mut composer = Composer::new(frame)?;
    composer.compose(scene, batch)?;
    Ok(composer.screen)
}

/// A frame kept from scene to scene (E24 M3 T2b1, T2b2, *provisional*; design §4.2, §4.3): the
/// scene's leading draws that do not move with the view (the frame's picture and the dialog's
/// items) are drawn on black once as the background while they stay the same; of the view only
/// what changed is drawn again. The view's 32 × 32 cells are compared with the last scene's: a
/// cell whose draws (each draw whose rectangle meets it, in order, with its DEF's palette steps)
/// are the last scene's is left, the others restored from the background and drawn again, each
/// draw cut to them. A background whose items changed in some alone (a bar, a button's state) is
/// drawn again only in those items' rectangles, and the screen there over it (E24 M3 T4c). A view
/// moved by some pixels (a scroll, a walk) moves the clip's pixels by as many first and compares
/// each cell it kept with the last scene's draws moved (one clear of the clip with them unmoved),
/// so only what it brings in and what changed is drawn; a jump as far as the clip or farther draws
/// the whole view, a nearer one is a move (E24 M3 T7's review, F2-4). What it draws is
/// [`compose`]'s, pixel for pixel: every drawer puts a pixel from the screen's pixel there and the
/// draws over it.
#[derive(Debug, Clone)]
pub struct Composer {
    screen: Screen,
    background: Option<Background>,
    /// Each DEF's palette (by its name as the scenes spell it) for its cycles' ranges and steps.
    palettes: Palettes,
    /// The last scene's draws over the background.
    last: Option<Last>,
    /// The rectangles the last scene changed.
    damage: Vec<[i32; 4]>,
    /// The cells' draws, this scene's, the last's moved and the last's where they were (kept for
    /// their space).
    now: Buckets,
    was: Buckets,
    still: Buckets,
    /// Where the background's draws are drawn again before the rectangles their changed items
    /// reach are copied into it (E24 M3 T4c; kept for its space).
    scratch: Option<Screen>,
}

/// The background: the leading draws that do not move and the bugs they were drawn with, what
/// they drew on black, and the view's clip when the background is one colour across it (only
/// then may the clip's pixels move: a moved pixel of the background is the background).
#[derive(Debug, Clone)]
struct Background {
    still: Vec<Draw>,
    bugs: Bugs,
    screen: Screen,
    uniform: Option<[i32; 4]>,
}

/// A scene's draws over the background as drawn (those of `draws` from `from` on): each with its
/// rectangle, the view's place, the palette cycles and the flag palette.
#[derive(Debug, Clone)]
struct Last {
    draws: Vec<Draw>,
    from: usize,
    rects: Vec<[i32; 4]>,
    view: Option<ViewPlace>,
    cycles: Vec<Cycle>,
    flags: String,
}

impl Composer {
    /// A black `frame`-sized screen.
    ///
    /// # Errors
    /// A frame too large.
    pub fn new(frame: [u32; 2]) -> Result<Self, ComposeError> {
        let [width, height] = frame;
        let screen = Screen::new(width, height, FORMAT).ok_or(ComposeError::Frame(frame))?;
        Ok(Self {
            screen,
            background: None,
            palettes: BTreeMap::new(),
            last: None,
            damage: Vec::new(),
            now: Buckets::default(),
            was: Buckets::default(),
            still: Buckets::default(),
            scratch: None,
        })
    }

    /// The frame as the last scene left it.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// The rectangles of the frame the last scene changed (left, top, right, bottom; the last two
    /// exclusive), on the screen; they may overlap. Everything outside them is as the scene
    /// before left it.
    #[must_use]
    pub fn damage(&self) -> &[[i32; 4]] {
        &self.damage
    }

    /// Draws `scene` over the kept frame: the background again only when its draws changed, of
    /// the rest only what changed.
    ///
    /// # Errors
    /// As [`compose`]; the next scene then draws everything again.
    pub fn compose(&mut self, scene: &Scene, batch: &Batch) -> Result<&Screen, ComposeError> {
        let mut last = self.drawn(scene, batch)?;
        last.draws = scene.draws.get(last.from..).unwrap_or_default().to_vec();
        last.from = 0;
        self.last = Some(last);
        Ok(&self.screen)
    }

    /// As [`Composer::compose`], keeping the scene's draws rather than a copy of them (E24 M3
    /// T2b2: the window's frames).
    ///
    /// # Errors
    /// As [`compose`]; the next scene then draws everything again.
    pub fn compose_owned(&mut self, scene: Scene, batch: &Batch) -> Result<&Screen, ComposeError> {
        let mut last = self.drawn(&scene, batch)?;
        last.draws = scene.draws;
        self.last = Some(last);
        Ok(&self.screen)
    }

    /// Draws `scene`; what it drew over the background, its draws the caller's to keep (from
    /// `from`, the background's count). A scene that fails leaves the next to draw everything.
    fn drawn(&mut self, scene: &Scene, batch: &Batch) -> Result<Last, ComposeError> {
        self.damage.clear();
        let drawn = self.draw(scene, batch);
        if drawn.is_err() {
            self.background = None;
            self.last = None;
            self.damage.clear();
            self.damage.push(whole(&self.screen));
        }
        drawn
    }

    fn draw(&mut self, scene: &Scene, batch: &Batch) -> Result<Last, ComposeError> {
        let still = scene
            .draws
            .iter()
            .take_while(|d| {
                matches!(
                    d,
                    Draw::Frame { .. } | Draw::Dialog(_) | Draw::Within { .. }
                )
            })
            .count();
        let (still, moving) = scene.draws.split_at(still);
        let all = whole(&self.screen);
        let rects = moving
            .iter()
            .map(|d| rect_of(d, batch, all))
            .collect::<Result<Vec<_>, _>>()?;
        let last = self.last.take();
        let Self {
            screen,
            background,
            palettes,
            damage,
            now,
            was,
            still: unmoved,
            scratch,
            ..
        } = self;
        let mut pen = Pen::new(scene, batch, palettes);
        // The rectangles the background's changed items reach, when they may be drawn again alone
        // (none when nothing changed; E24 M3 T4c).
        let areas = match background {
            Some(b) if b.bugs == scene.bugs => {
                let clips = [scene.view.map(|v| v.clip), b.uniform];
                changed_areas(&b.still, still, moving, batch, all, clips)
            }
            _ => None,
        };
        match (background.as_mut(), areas) {
            (Some(b), Some(areas)) => {
                if !areas.is_empty() {
                    let scratch = scratch.get_or_insert_with(|| screen.clone());
                    b.redraw(still, &areas, scratch, &mut pen)?;
                }
                let b = &*b;
                let usable = last.as_ref().filter(|l| {
                    l.flags == scene.flags
                        && !moving.iter().any(|d| {
                            matches!(
                                d,
                                Draw::Frame { .. } | Draw::Dialog(_) | Draw::Within { .. }
                            )
                        })
                });
                if let Some(last) = usable {
                    let view = Changed {
                        moving,
                        rects: &rects,
                        areas: &areas,
                        view: scene.view,
                        cycles: &scene.cycles,
                    };
                    view.draw(screen, b, last, &mut pen, [now, was, unmoved], damage)?;
                } else {
                    let covered = rects
                        .iter()
                        .chain(&areas)
                        .copied()
                        .fold(None, |r, d| union(r, Some(d)));
                    let before = last.iter().flat_map(|l| l.rects.iter().copied());
                    if let Some(rect) = before.fold(covered, |r, d| union(r, Some(d))) {
                        let rect = meet(rect, all).unwrap_or_default();
                        screen.copy_rect(&b.screen, rect.map(i64::from));
                        damage.push(rect);
                    }
                    for item in moving {
                        pen.draw(screen, item, None)?;
                    }
                }
            }
            _ => {
                let mut drawn = screen.clone();
                drawn.fill(0);
                for item in still {
                    pen.draw(&mut drawn, item, None)?;
                }
                let uniform = scene
                    .view
                    .map(|v| v.clip)
                    .filter(|&clip| one_colour(&drawn, clip));
                screen.clone_from(&drawn);
                *background = Some(Background {
                    still: still.to_vec(),
                    bugs: scene.bugs,
                    screen: drawn,
                    uniform,
                });
                for item in moving {
                    pen.draw(screen, item, None)?;
                }
                damage.push(all);
            }
        }
        Ok(Last {
            draws: Vec::new(),
            from: still.len(),
            rects,
            view: scene.view,
            cycles: scene.cycles.clone(),
            flags: scene.flags.clone(),
        })
    }
}

impl Background {
    /// Draws the background's draws `still` again in `areas` alone (E24 M3 T4c): on `scratch`,
    /// black there first, a frame's picture cut to each area and each dialog item that may reach
    /// one whole (its drawer has no cut; what it draws elsewhere on `scratch` is never copied),
    /// then each area copied into the background; `still` its draws from then on.
    fn redraw<'s>(
        &mut self,
        still: &'s [Draw],
        areas: &[[i32; 4]],
        scratch: &mut Screen,
        pen: &mut Pen<'s, '_>,
    ) -> Result<(), ComposeError> {
        for &area in areas {
            fill(scratch, area, 0);
        }
        for item in still {
            if let Draw::Dialog(d) = item {
                let reaches = h3_ui::paint::reach(d, pen.batch)
                    .is_none_or(|r| areas.iter().any(|&a| meet(r, a).is_some()));
                if reaches {
                    pen.draw(scratch, item, None)?;
                }
            } else {
                for &area in areas {
                    pen.draw(scratch, item, Some(area))?;
                }
            }
        }
        for &area in areas {
            self.screen.copy_rect(scratch, area.map(i64::from));
        }
        self.still.clear();
        self.still.extend_from_slice(still);
        Ok(())
    }
}

/// The rectangles of the screen the background's items reach where `now`'s differ from `was`'s
/// (E24 M3 T4c, *provisional*): with as many items, each that differs as it was and as it is; else
/// those between the lists' common start and end. Overlapping ones are joined; each lies on the
/// screen (`all`). None when nothing changed. `None` (draw everything again) when a changed item's
/// reach is unknown (a frame's picture, an asset the batch lacks; a text's is known since T5a),
/// when one reaches a clip whose pixels may move (`clips`: the view's and the background's one
/// colour), or when a frame's picture or a dialog's item lies among the draws over the background
/// (`moving`), which no cut reaches.
fn changed_areas(
    was: &[Draw],
    now: &[Draw],
    moving: &[Draw],
    batch: &Batch,
    all: [i32; 4],
    clips: [Option<[i32; 4]>; 2],
) -> Option<Vec<[i32; 4]>> {
    if was == now {
        return Some(Vec::new());
    }
    if moving.iter().any(|d| {
        matches!(
            d,
            Draw::Frame { .. } | Draw::Dialog(_) | Draw::Within { .. }
        )
    }) {
        return None;
    }
    let mut areas: Vec<[i32; 4]> = Vec::new();
    let mut add = |draw: &Draw| -> Option<()> {
        match draw {
            Draw::Dialog(item) => areas.extend(meet(h3_ui::paint::reach(item, batch)?, all)),
            Draw::Within { rect, .. } => areas.extend(meet(*rect, all)),
            _ => return None,
        }
        Some(())
    };
    if was.len() == now.len() {
        for (a, b) in was.iter().zip(now) {
            if a != b {
                add(a)?;
                add(b)?;
            }
        }
    } else {
        let start = was.iter().zip(now).take_while(|(a, b)| a == b).count();
        let room = was.len().min(now.len()).saturating_sub(start);
        let end = was
            .iter()
            .rev()
            .zip(now.iter().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        let middle = |list: &'_ [Draw]| -> Vec<Draw> {
            list.get(start..list.len().saturating_sub(end))
                .unwrap_or_default()
                .to_vec()
        };
        for d in middle(was).iter().chain(&middle(now)) {
            add(d)?;
        }
    }
    let areas = joined(areas);
    let moves = |a: [i32; 4]| clips.iter().flatten().any(|&c| meet(a, c).is_some());
    (!areas.iter().any(|&a| moves(a))).then_some(areas)
}

/// `areas` with each two that overlap joined into the rectangle holding both, until none does.
fn joined(mut areas: Vec<[i32; 4]>) -> Vec<[i32; 4]> {
    let mut out: Vec<[i32; 4]> = Vec::new();
    while let Some(mut area) = areas.pop() {
        while let Some(i) = out.iter().position(|&o| meet(o, area).is_some()) {
            area = union(Some(area), Some(out.swap_remove(i))).unwrap_or(area);
        }
        out.push(area);
    }
    out
}

impl Last {
    /// The draws over the background.
    fn moving(&self) -> &[Draw] {
        self.draws.get(self.from..).unwrap_or_default()
    }
}

/// A scene's draws over the background, compared with the last's; `areas` where the background
/// changed (E24 M3 T4c: every cell meeting one drawn again).
struct Changed<'s> {
    moving: &'s [Draw],
    rects: &'s [[i32; 4]],
    areas: &'s [[i32; 4]],
    view: Option<ViewPlace>,
    cycles: &'s [Cycle],
}

impl<'s> Changed<'s> {
    /// Draws what changed since `last` onto `screen`: the clip's pixels moved with the view, the
    /// cells whose draws differ restored from `background` and drawn again; each rectangle
    /// changed pushed to `damage`.
    fn draw(
        &self,
        screen: &mut Screen,
        background: &Background,
        last: &Last,
        pen: &mut Pen<'s, '_>,
        [now, was, still]: [&mut Buckets; 3],
        damage: &mut Vec<[i32; 4]>,
    ) -> Result<(), ComposeError> {
        let all = whole(screen);
        // The view's move since the last scene, if its pixels may move (the same clip and tile,
        // a background of one colour across the clip, a move smaller than the clip).
        let moved = match (last.view, self.view) {
            (Some(a), Some(b))
                if a.clip == b.clip && a.tile == b.tile && background.uniform == Some(b.clip) =>
            {
                let s = [
                    b.origin[0].saturating_sub(a.origin[0]),
                    b.origin[1].saturating_sub(a.origin[1]),
                ];
                let [l, t, r, bottom] = b.clip;
                let small = s[0].unsigned_abs() < r.saturating_sub(l).unsigned_abs()
                    && s[1].unsigned_abs() < bottom.saturating_sub(t).unsigned_abs();
                (s != [0, 0] && small).then_some((b.clip, s))
            }
            _ => None,
        };
        let shift = moved.map_or([0, 0], |(_, s)| s);
        // What the move keeps: the clip's pixels whose old place lay in the clip (none when
        // none lies on the screen).
        let kept = moved.map(|(clip, s)| {
            let to = move_pixels(screen, clip, s);
            damage.extend(to);
            to.unwrap_or_default()
        });
        let changed = changed_defs(&last.cycles, self.cycles);
        let cycles = [last.cycles.as_slice(), self.cycles];
        let before = last.moving();
        // The last scene's rectangles moved with the view: a cell the move kept compares with them
        // (all its pixels moved, the minimap's too where it meets the clip), a cell clear of the
        // clip with the last's where they were (none of its pixels moved: E24 M3 T7's review,
        // F2-3; the minimap stays where it is, E24 M3 T3a).
        let was_at: Vec<[i32; 4]> = last.rects.iter().map(|&r| moved_by(r, shift)).collect();
        // The cells: every draw's rectangle now, the last's where they were and moved, the clip
        // when it moved, where the background changed.
        let rects = self
            .rects
            .iter()
            .copied()
            .chain(last.rects.iter().copied())
            .chain(was_at.iter().copied())
            .chain(moved.map(|(clip, _)| clip))
            .chain(self.areas.iter().copied());
        let Some(extent) = rects
            .fold(None, |r, d| union(r, Some(d)))
            .and_then(|r| meet(r, all))
        else {
            return Ok(());
        };
        let (align, tile) = self
            .view
            .map_or(([0, 0], DEFAULT_TILE), |v| (v.origin, v.tile.max(1)));
        let grid = Grid::new(extent, align, tile);
        grid.bucket(self.rects.iter().copied(), now);
        grid.bucket(was_at.iter().copied(), was);
        if moved.is_some() {
            grid.bucket(last.rects.iter().copied(), still);
        }
        // A minimap's draw meets many cells: its comparison made once a scene (E24 M3 T3a), moved
        // or not.
        let compared: RefCell<BTreeMap<(u32, u32, bool), bool>> = RefCell::new(BTreeMap::new());
        let pair = |i: u32, j: u32, by: [i32; 2]| {
            let (d, e) = (&self.moving[to_index(i)], &before[to_index(j)]);
            let fresh = || same_moved(d, e, by) && !uses(d, &changed, cycles);
            if matches!(d, Draw::Minimap(_)) {
                *compared
                    .borrow_mut()
                    .entry((i, j, by == [0, 0]))
                    .or_insert_with(fresh)
            } else {
                fresh()
            }
        };
        let same = |cell: usize, (lists, by): (&Buckets, [i32; 2])| {
            let (a, b) = (now.of(cell), lists.of(cell));
            a.len() == b.len() && a.iter().zip(b).all(|(&i, &j)| pair(i, j, by))
        };
        let dirty: Vec<bool> = (0..grid.cells())
            .map(|cell| {
                let rect = grid.rect(cell, extent);
                // A move changes only the clip's pixels: a cell it kept compares with the last's
                // draws moved, a cell clear of the clip with them where they were; a cell partly
                // kept, or where the background changed, is drawn again.
                let under = self.areas.iter().any(|&a| meet(rect, a).is_some());
                let compared_with = match (kept, moved) {
                    (None, _) => Some((&*was, shift)),
                    (Some(k), _) if contains(k, rect) => Some((&*was, shift)),
                    (Some(_), Some((clip, _))) if meet(rect, clip).is_none() => {
                        Some((&*still, [0, 0]))
                    }
                    _ => None,
                };
                under || !compared_with.is_some_and(|with| same(cell, with))
            })
            .collect();
        let mut indices = Vec::new();
        for (rect, cells) in grid.merged(&dirty, extent) {
            screen.copy_rect(&background.screen, rect.map(i64::from));
            damage.push(rect);
            indices.clear();
            for cell in cells {
                indices.extend_from_slice(now.of(cell));
            }
            indices.sort_unstable();
            indices.dedup();
            // Each draw cut to the rectangle (one meeting its cells only off the screen draws
            // nothing).
            for &i in &indices {
                pen.draw(screen, &self.moving[to_index(i)], Some(rect))?;
            }
        }
        Ok(())
    }
}

/// A cell's side for a scene without a view's place.
const DEFAULT_TILE: i32 = 32;

/// The cells of a rectangle of the screen: squares of a tile's side, their corners at `align`
/// plus whole tiles.
#[derive(Debug, Clone, Copy)]
struct Grid {
    left: i64,
    top: i64,
    tile: i64,
    columns: usize,
    rows: usize,
}

impl Grid {
    /// The cells covering `extent`.
    fn new(extent: [i32; 4], align: [i32; 2], tile: i32) -> Self {
        let tile = i64::from(tile);
        let [l, t, r, b] = extent.map(i64::from);
        let left = l - (l - i64::from(align[0])).rem_euclid(tile);
        let top = t - (t - i64::from(align[1])).rem_euclid(tile);
        let count =
            |from: i64, to: i64| usize::try_from((to - from + tile - 1) / tile).unwrap_or(0);
        Self {
            left,
            top,
            tile,
            columns: count(left, r),
            rows: count(top, b),
        }
    }

    fn cells(&self) -> usize {
        self.columns * self.rows
    }

    /// The columns and rows of the cells `rect` meets (none for an empty one).
    fn span(&self, [l, t, r, b]: [i32; 4]) -> Option<([usize; 2], [usize; 2])> {
        let (l, t, r, b) = (i64::from(l), i64::from(t), i64::from(r), i64::from(b));
        let cut = |v: i64, n: usize| usize::try_from(v.max(0)).unwrap_or(0).min(n);
        let columns = [
            cut((l - self.left).div_euclid(self.tile), self.columns),
            cut((r - 1 - self.left).div_euclid(self.tile) + 1, self.columns),
        ];
        let rows = [
            cut((t - self.top).div_euclid(self.tile), self.rows),
            cut((b - 1 - self.top).div_euclid(self.tile) + 1, self.rows),
        ];
        (columns[0] < columns[1] && rows[0] < rows[1]).then_some((columns, rows))
    }

    /// Cell `cell`'s rectangle, cut to `extent`.
    fn rect(&self, cell: usize, extent: [i32; 4]) -> [i32; 4] {
        let (c, r) = (cell % self.columns.max(1), cell / self.columns.max(1));
        self.cut([c, r], [c + 1, r + 1], extent)
    }

    /// The rectangle of columns `from[0]..to[0]` and rows `from[1]..to[1]`, cut to `extent`.
    fn cut(&self, from: [usize; 2], to: [usize; 2], extent: [i32; 4]) -> [i32; 4] {
        let at = |n: usize, start: i64| {
            i32::try_from(start + self.tile * i64::try_from(n).unwrap_or(0)).unwrap_or(i32::MAX)
        };
        let rect = [
            at(from[0], self.left),
            at(from[1], self.top),
            at(to[0], self.left),
            at(to[1], self.top),
        ];
        meet(rect, extent).unwrap_or_default()
    }

    /// Each rectangle's index listed in every cell it meets, in order.
    fn bucket(&self, rects: impl Iterator<Item = [i32; 4]>, out: &mut Buckets) {
        out.spans.clear();
        out.spans.extend(rects.map(|r| self.span(r)));
        out.starts.clear();
        out.starts.resize(self.cells() + 1, 0);
        for &([c0, c1], [r0, r1]) in out.spans.iter().flatten() {
            for r in r0..r1 {
                for count in &mut out.starts[r * self.columns + c0 + 1..r * self.columns + c1 + 1] {
                    *count += 1;
                }
            }
        }
        for i in 1..out.starts.len() {
            out.starts[i] += out.starts[i - 1];
        }
        out.items.clear();
        out.items
            .resize(to_index(*out.starts.last().unwrap_or(&0)), 0);
        out.next.clear();
        out.next.extend_from_slice(&out.starts);
        for (i, span) in out.spans.iter().enumerate() {
            let Some(([c0, c1], [r0, r1])) = *span else {
                continue;
            };
            let i = u32::try_from(i).unwrap_or(u32::MAX);
            for r in r0..r1 {
                for at in &mut out.next[r * self.columns + c0..r * self.columns + c1] {
                    out.items[to_index(*at)] = i;
                    *at += 1;
                }
            }
        }
    }

    /// The dirty cells as rectangles (each row's runs, a run below one of the same columns
    /// joined to it), cut to `extent`, with their cells.
    fn merged(&self, dirty: &[bool], extent: [i32; 4]) -> Vec<([i32; 4], Vec<usize>)> {
        // Each rectangle as its columns, first row and rows; those the last row reached.
        let mut runs: Vec<([usize; 2], usize, usize)> = Vec::new();
        let (mut above, mut reached) = (Vec::new(), Vec::new());
        for r in 0..self.rows {
            let row = dirty
                .get(r * self.columns..(r + 1) * self.columns)
                .unwrap_or_default();
            reached.clear();
            let mut c = 0;
            while c < row.len() {
                if !row[c] {
                    c += 1;
                    continue;
                }
                let from = c;
                while c < row.len() && row[c] {
                    c += 1;
                }
                let columns = [from, c];
                if let Some(&k) = above.iter().find(|&&k: &&usize| runs[k].0 == columns) {
                    runs[k].2 += 1;
                    reached.push(k);
                } else {
                    reached.push(runs.len());
                    runs.push((columns, r, 1));
                }
            }
            core::mem::swap(&mut above, &mut reached);
        }
        runs.into_iter()
            .map(|([c0, c1], r0, n)| {
                let rect = self.cut([c0, r0], [c1, r0 + n], extent);
                let cells = (r0..r0 + n)
                    .flat_map(|r| (c0..c1).map(move |c| r * self.columns + c))
                    .collect();
                (rect, cells)
            })
            .collect()
    }
}

/// Each cell's list of draws: cell `c`'s from `starts[c]` to `starts[c + 1]` of `items`.
#[derive(Debug, Clone, Default)]
struct Buckets {
    starts: Vec<u32>,
    items: Vec<u32>,
    /// Each rectangle's columns and rows of cells; the next free place of each cell's list.
    spans: Vec<Option<([usize; 2], [usize; 2])>>,
    next: Vec<u32>,
}

impl Buckets {
    fn of(&self, cell: usize) -> &[u32] {
        let at = |i: usize| to_index(self.starts.get(i).copied().unwrap_or(0));
        self.items.get(at(cell)..at(cell + 1)).unwrap_or_default()
    }
}

fn to_index(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// Whether `now` draws what `was` drew moved by `shift`.
fn same_moved(now: &Draw, was: &Draw, shift: [i32; 2]) -> bool {
    let at = |x: i32, from: i32, by: i32| x == from.saturating_add(by);
    match (now, was) {
        (
            Draw::Piece {
                pass,
                def,
                group,
                frame,
                x,
                y,
                mirror_x,
                mirror_y,
                clip,
                flag,
            },
            Draw::Piece {
                pass: pass_was,
                def: def_was,
                group: group_was,
                frame: frame_was,
                x: x_was,
                y: y_was,
                mirror_x: mirror_x_was,
                mirror_y: mirror_y_was,
                clip: clip_was,
                flag: flag_was,
            },
        ) => {
            pass == pass_was
                && group == group_was
                && frame == frame_was
                && mirror_x == mirror_x_was
                && mirror_y == mirror_y_was
                && flag == flag_was
                && at(*x, *x_was, shift[0])
                && at(*y, *y_was, shift[1])
                && *clip == moved_by(*clip_was, shift)
                && def == def_was
        }
        (
            Draw::Gem { def, frame, x, y },
            Draw::Gem {
                def: def_was,
                frame: frame_was,
                x: x_was,
                y: y_was,
            },
        ) => {
            frame == frame_was
                && at(*x, *x_was, shift[0])
                && at(*y, *y_was, shift[1])
                && def == def_was
        }
        // The minimap stays where it is, whatever the view does: the same only where its pixels
        // did not move (E24 M3 T7's review, F2-3).
        (Draw::Minimap(_), Draw::Minimap(_)) | (Draw::Radar { .. }, Draw::Radar { .. }) => {
            now == was && shift == [0, 0]
        }
        _ => false,
    }
}

/// Whether `draw`'s DEF is one of `defs` (ignoring case); the minimap's only where one of
/// `cycles` (the last scene's and this one's) rotates the entries its colours take.
fn uses(draw: &Draw, defs: &[String], cycles: [&[Cycle]; 2]) -> bool {
    let named = |def: &str| defs.iter().any(|d| d.eq_ignore_ascii_case(def));
    match draw {
        Draw::Piece { def, .. } | Draw::Gem { def, .. } | Draw::Radar { def, .. } => named(def),
        Draw::Minimap(tiles) => {
            let entries = tiles.look.entries;
            let rotated = |def: &str| {
                cycles
                    .iter()
                    .flat_map(|c| c.iter())
                    .filter(|c| c.def.eq_ignore_ascii_case(def))
                    .flat_map(|c| c.ranges.iter())
                    .any(|&[first, last]| entries.iter().any(|e| (first..=last).contains(e)))
            };
            tiles
                .look
                .terrains
                .iter()
                .any(|def| named(def) && rotated(def))
        }
        Draw::Frame { .. } | Draw::Dialog(_) | Draw::Within { .. } => true,
    }
}

/// The DEFs whose palettes cycle otherwise in `now` than in `was` (their ranges or steps).
fn changed_defs(was: &[Cycle], now: &[Cycle]) -> Vec<String> {
    let of = |list: &'_ [Cycle], def: &str| -> Vec<(Vec<[u8; 2]>, u32)> {
        list.iter()
            .filter(|c| c.def.eq_ignore_ascii_case(def))
            .map(|c| (c.ranges.clone(), c.steps))
            .collect()
    };
    let mut changed: Vec<String> = Vec::new();
    for cycle in was.iter().chain(now) {
        let def = &cycle.def;
        if !changed.iter().any(|d| d.eq_ignore_ascii_case(def)) && of(was, def) != of(now, def) {
            changed.push(def.clone());
        }
    }
    changed
}

/// Moves the screen's pixels inside `clip` by `shift`: those whose new place lies in the clip
/// and whose old one did too; the rectangle they now fill, if any.
fn move_pixels(screen: &mut Screen, clip: [i32; 4], [sx, sy]: [i32; 2]) -> Option<[i32; 4]> {
    let clip = meet(clip, whole(screen))?;
    let to = meet(clip, moved_by(clip, [sx, sy]))?;
    let width = i64::from(screen.width());
    let [l, t, r, b] = to.map(i64::from);
    let n = usize::try_from(r - l).unwrap_or(0);
    let (sx, sy) = (i64::from(sx), i64::from(sy));
    let pixels = screen.pixels_mut();
    let mut copy = |y: i64| {
        let from = usize::try_from((y - sy) * width + l - sx).unwrap_or(0);
        let at = usize::try_from(y * width + l).unwrap_or(0);
        pixels.copy_within(from..from + n, at);
    };
    // Rows moving down are copied from the bottom up, so that none is overwritten first.
    if sy > 0 {
        (t..b).rev().for_each(&mut copy);
    } else {
        (t..b).for_each(&mut copy);
    }
    Some(to)
}

/// Whether the screen is one colour across `clip` (cut to it).
fn one_colour(screen: &Screen, clip: [i32; 4]) -> bool {
    let Some([l, t, r, b]) = meet(clip, whole(screen)) else {
        return true;
    };
    let width = usize::try_from(screen.width()).unwrap_or(0);
    let at =
        |x: i32, y: i32| usize::try_from(y).unwrap_or(0) * width + usize::try_from(x).unwrap_or(0);
    let pixels = screen.pixels();
    let first = pixels.get(at(l, t)).copied();
    (t..b).all(|y| {
        pixels
            .get(at(l, y)..at(r, y))
            .unwrap_or_default()
            .iter()
            .all(|&p| Some(p) == first)
    })
}

/// The rectangle `draw` can change: a piece's clip, a gem's frame's canvas, `all` (the screen)
/// for a frame's picture or a dialog's item.
///
/// # Errors
/// A gem whose DEF or frame the batch lacks.
fn rect_of(draw: &Draw, batch: &Batch, all: [i32; 4]) -> Result<[i32; 4], ComposeError> {
    Ok(match draw {
        Draw::Piece { clip, .. } => *clip,
        Draw::Gem { def, frame, x, y } => {
            let ((f, _), _) = gem_frame(batch, def, *frame)?;
            let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
            [
                *x,
                *y,
                x.saturating_add(side(f.full_width)),
                y.saturating_add(side(f.full_height)),
            ]
        }
        Draw::Minimap(tiles) => {
            let look = &tiles.look;
            [
                look.at[0],
                look.at[1],
                look.at[0].saturating_add(look.size[0]),
                look.at[1].saturating_add(look.size[1]),
            ]
        }
        Draw::Radar {
            def,
            frame,
            at,
            cut,
            area,
        } => radar(batch, def, *frame, *at, *cut, *area)?.0,
        Draw::Within { rect, .. } => meet(*rect, all).unwrap_or([0, 0, 0, 0]),
        Draw::Frame { .. } | Draw::Dialog(_) => all,
    })
}

/// The minimap's box (`def_draw_button_frame` 0x47BF00, design §4.4): the rectangle drawn, frame
/// `frame` of `def`'s group 0 and its DEF. As wide as the DEF (its header's width, the loaded
/// DEF's +0x30) less the columns `cut`, less what lies past `area`'s right edge; as high
/// likewise.
///
/// # Errors
/// The DEF or its frame not in the batch.
fn radar<'b>(
    batch: &'b Batch,
    def: &str,
    frame: u32,
    at: [i32; 2],
    cut: [i32; 2],
    area: [i32; 4],
) -> Result<([i32; 4], FrameSpans<'b>, &'b Sprite), ComposeError> {
    let (f, sprite) = gem_frame(batch, def, frame)?;
    let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    let along = |size: i32, at: i32, cut: i32, end: i32| {
        let mut length = size.saturating_sub(cut);
        if at.saturating_add(size) > end {
            length = length.saturating_add(end.saturating_sub(size).saturating_sub(at));
        }
        at.saturating_add(length.max(0))
    };
    let right = along(side(sprite.def.width), at[0], cut[0], area[2]);
    let bottom = along(side(sprite.def.height), at[1], cut[1], area[3]);
    Ok(([at[0], at[1], right, bottom], f, sprite))
}

/// Fills `rect` (on the screen) with `colour`.
fn fill(screen: &mut Screen, rect: [i32; 4], colour: u16) {
    let width = usize::try_from(screen.width()).unwrap_or(0).max(1);
    let [l, t, r, b] = rect.map(|v| usize::try_from(v).unwrap_or(0));
    for row in screen.pixels_mut().chunks_mut(width).take(b).skip(t) {
        for pixel in row.iter_mut().take(r).skip(l) {
            *pixel = colour;
        }
    }
}

/// The whole screen as a rectangle.
fn whole(screen: &Screen) -> [i32; 4] {
    let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    [0, 0, side(screen.width()), side(screen.height())]
}

/// The smallest rectangle holding both.
fn union(a: Option<[i32; 4]>, b: Option<[i32; 4]>) -> Option<[i32; 4]> {
    match (a, b) {
        (Some(a), Some(b)) => Some([
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]),
        (a, b) => a.or(b),
    }
}

/// Where two rectangles meet, if they do.
fn meet(a: [i32; 4], b: [i32; 4]) -> Option<[i32; 4]> {
    let r = [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}

/// Whether `outer` holds all of `inner`.
fn contains(outer: [i32; 4], inner: [i32; 4]) -> bool {
    outer[0] <= inner[0] && outer[1] <= inner[1] && inner[2] <= outer[2] && inner[3] <= outer[3]
}

/// `rect` moved by `shift`.
fn moved_by(rect: [i32; 4], [sx, sy]: [i32; 2]) -> [i32; 4] {
    [
        rect[0].saturating_add(sx),
        rect[1].saturating_add(sy),
        rect[2].saturating_add(sx),
        rect[3].saturating_add(sy),
    ]
}

/// What drawing a scene looks up once (its DEFs' frames and palettes, the flag palette's
/// colours), each DEF's palette cycled from the kept ones (E24 M2 T4b3, M3 T2b1).
struct Pen<'s, 'k> {
    scene: &'s Scene,
    batch: &'s Batch,
    kept: &'k mut Palettes,
    defs: BTreeMap<&'s str, (Drawable<'s>, ScreenPalette)>,
    flag_colours: Option<ScreenPalette>,
}

impl<'s, 'k> Pen<'s, 'k> {
    fn new(scene: &'s Scene, batch: &'s Batch, kept: &'k mut Palettes) -> Self {
        Self {
            scene,
            batch,
            kept,
            defs: BTreeMap::new(),
            flag_colours: None,
        }
    }

    /// Draws `item` onto `screen`, cut to `cut` if one is given (the dialog's items are drawn
    /// whole).
    fn draw(
        &mut self,
        screen: &mut Screen,
        item: &'s Draw,
        cut: Option<[i32; 4]>,
    ) -> Result<(), ComposeError> {
        let (batch, scene) = (self.batch, self.scene);
        match item {
            Draw::Frame {
                picture,
                players,
                viewer,
            } => {
                let image = batch
                    .picture(picture)
                    .ok_or_else(|| ComposeError::Missing(picture.clone()))?;
                let players = batch
                    .palette(players)
                    .ok_or_else(|| ComposeError::Missing(players.clone()))?;
                frame_picture(screen, image, players, *viewer, cut);
            }
            Draw::Piece {
                pass,
                def,
                group,
                frame,
                x,
                y,
                mirror_x,
                mirror_y,
                clip,
                flag,
            } => {
                let Some(clip) = cut.map_or(Some(*clip), |c| meet(*clip, c)) else {
                    return Ok(());
                };
                let Self {
                    kept,
                    defs,
                    flag_colours,
                    ..
                } = self;
                let (f, palette) = frame_in(defs, kept, batch, scene, def, *group, *frame)?;
                let at = Place {
                    x: *x,
                    y: *y,
                    mirror_x: *mirror_x,
                    mirror_y: *mirror_y,
                };
                match pass {
                    Pass::Flat | Pass::Body => {
                        let colour = flag_colour(batch, scene, flag_colours, *flag)?;
                        draw::flagged(screen, f, palette, at, clip, colour);
                    }
                    Pass::Shadow => draw::shadow_pass(screen, f, at, clip),
                    Pass::PathShadow => draw::shadows(screen, f, at, clip),
                    Pass::Blend => draw::blend(screen, f, palette, at, clip),
                    _ => draw::raw(screen, f, palette, at, clip),
                }
                if *pass == Pass::Shroud {
                    draw::shadows(screen, f, at, clip);
                }
            }
            Draw::Gem { def, frame, x, y } => {
                // The plain drawer with runs skipped, unmirrored, on the screen (0x40F2F0): the
                // raw drawer's literal pixels (design §1.1), in the DEF's own palette.
                // A cut lies on the screen (a cell's rectangle).
                let clip = cut.unwrap_or_else(|| whole(screen));
                let (f, sprite) = gem_frame(batch, def, *frame)?;
                let palette = ScreenPalette::new(&sprite.def.palette, FORMAT);
                let at = Place {
                    x: *x,
                    y: *y,
                    ..Place::default()
                };
                draw::raw(screen, f, &palette, at, clip);
            }
            Draw::Dialog(draw) => {
                // The dialog's items by their own drawers (E24 M3 T2a, design §4.1).
                h3_ui::paint::draw(screen, draw, batch, scene.bugs)
                    .map_err(ComposeError::Missing)?;
            }
            Draw::Within { rect, draws } => {
                // Drawn on a copy, only the rectangle's pixels kept (E24 M7 T6c3).
                let Some(clip) = meet(*rect, cut.unwrap_or_else(|| whole(screen))) else {
                    return Ok(());
                };
                let mut copy = screen.clone();
                for draw in draws {
                    h3_ui::paint::draw(&mut copy, draw, batch, scene.bugs)
                        .map_err(ComposeError::Missing)?;
                }
                screen.copy_rect(&copy, clip.map(i64::from));
            }
            Draw::Minimap(tiles) => self.minimap(screen, tiles, cut)?,
            Draw::Radar {
                def,
                frame,
                at,
                cut: from,
                area,
            } => {
                // The plain drawer with runs skipped, unmirrored (0x47BF00): the raw drawer's
                // literal pixels, the box's (radar.def's runs are all of index 0).
                let (rect, f, sprite) = radar(batch, def, *frame, *at, *from, *area)?;
                let Some(clip) = meet(rect, cut.unwrap_or_else(|| whole(screen))) else {
                    return Ok(());
                };
                let palette = ScreenPalette::new(&sprite.def.palette, FORMAT);
                let place = Place {
                    x: at[0].saturating_sub(from[0]),
                    y: at[1].saturating_sub(from[1]),
                    ..Place::default()
                };
                draw::raw(screen, f, &palette, place, clip);
            }
        }
        Ok(())
    }

    /// The minimap's tiles (`minimap_draw` 0x412C40, design §4.4): each tile's rectangle of its
    /// colour, cut to `cut`, the screen and the minimap's own area (its [`rect_of`]: a pattern
    /// whose widths pass the area draws nothing past it, as every kept frame's path assumes; E24
    /// M3 T7's review, F2-2); a terrain's colours from its DEF's palette as the scene cycles it,
    /// an owner's from the flag palette, each looked up once a draw.
    fn minimap(
        &mut self,
        screen: &mut Screen,
        tiles: &'s Tiles,
        cut: Option<[i32; 4]>,
    ) -> Result<(), ComposeError> {
        let look = &tiles.look;
        let area = [
            look.at[0],
            look.at[1],
            look.at[0].saturating_add(look.size[0]),
            look.at[1].saturating_add(look.size[1]),
        ];
        let Some(clip) = meet(cut.unwrap_or_else(|| whole(screen)), whole(screen))
            .and_then(|clip| meet(clip, area))
        else {
            return Ok(());
        };
        let mut terrains: BTreeMap<u8, [u16; 2]> = BTreeMap::new();
        let mut owners: BTreeMap<u8, u16> = BTreeMap::new();
        let (columns, rows) = (tiles.columns(), tiles.rows());
        let colours = tiles.shown();
        let side = look.side;
        for (y, &[top, bottom]) in rows.iter().enumerate() {
            if bottom <= clip[1] || top >= clip[3] {
                continue;
            }
            for (x, &[left, right]) in columns.iter().enumerate() {
                let Some(rect) = meet([left, top, right, bottom], clip) else {
                    continue;
                };
                let colour = match colours.get(y * side + x) {
                    Some(Colour::Open(code)) => self.terrain(&mut terrains, look, *code)?[0],
                    Some(Colour::Blocked(code)) => self.terrain(&mut terrains, look, *code)?[1],
                    Some(&Colour::Owner(entry)) => {
                        if let Some(&colour) = owners.get(&entry) {
                            colour
                        } else {
                            let Self {
                                batch,
                                scene,
                                flag_colours,
                                ..
                            } = self;
                            let colour = flag_colour(batch, scene, flag_colours, Some(entry))?;
                            *owners.entry(entry).or_insert(colour.unwrap_or(0))
                        }
                    }
                    Some(Colour::Black) | None => 0,
                };
                fill(screen, rect, colour);
            }
        }
        Ok(())
    }

    /// Terrain `code`'s open and blocked colours: its DEF's palette's entries as the scene cycles
    /// it, kept in `terrains` for the draw.
    fn terrain(
        &mut self,
        terrains: &mut BTreeMap<u8, [u16; 2]>,
        look: &'s crate::minimap::Look,
        code: u8,
    ) -> Result<[u16; 2], ComposeError> {
        if let Some(&colours) = terrains.get(&code) {
            return Ok(colours);
        }
        let def = look
            .terrains
            .get(usize::from(code))
            .map_or("", String::as_str);
        let Self {
            kept,
            defs,
            batch,
            scene,
            ..
        } = self;
        let (_, palette) = def_in(defs, kept, batch, scene, def)?;
        let colours = look.entries.map(|entry| palette.get(entry));
        terrains.insert(code, colours);
        Ok(colours)
    }
}

/// `def`'s frame with its spans and the DEF's palette cycled, looked up once a scene by the name as
/// the scene spells it (in `defs`).
fn frame_in<'s, 'd>(
    defs: &'d mut BTreeMap<&'s str, (Drawable<'s>, ScreenPalette)>,
    kept: &mut Palettes,
    batch: &'s Batch,
    scene: &Scene,
    def: &'s str,
    group: u32,
    index: u32,
) -> Result<(FrameSpans<'s>, &'d ScreenPalette), ComposeError> {
    let (drawable, palette) = def_in(defs, kept, batch, scene, def)?;
    let f = drawable
        .frame(group, index)
        .ok_or_else(|| ComposeError::Missing(format!("{def} group {group} frame {index}")))?;
    Ok((f, palette))
}

/// `def` and its palette cycled, looked up once a scene by the name as the scene spells it (in
/// `defs`).
fn def_in<'s, 'd>(
    defs: &'d mut BTreeMap<&'s str, (Drawable<'s>, ScreenPalette)>,
    kept: &mut Palettes,
    batch: &'s Batch,
    scene: &Scene,
    def: &'s str,
) -> Result<(&'d Drawable<'s>, &'d ScreenPalette), ComposeError> {
    let (drawable, palette) = match defs.entry(def) {
        Entry::Occupied(known) => known.into_mut(),
        Entry::Vacant(new) => {
            let drawable = batch
                .drawable(def)
                .ok_or_else(|| ComposeError::Missing(def.into()))?;
            let palette = cycled_kept(kept, drawable.sprite, def, &scene.cycles);
            new.insert((drawable, palette))
        }
    };
    Ok((drawable, palette))
}

/// A gem's frame (group 0) with its spans, and its DEF.
fn gem_frame<'b>(
    batch: &'b Batch,
    def: &str,
    index: u32,
) -> Result<(FrameSpans<'b>, &'b Sprite), ComposeError> {
    let drawable = batch
        .drawable(def)
        .ok_or_else(|| ComposeError::Missing(def.into()))?;
    let f = drawable
        .frame(0, index)
        .ok_or_else(|| ComposeError::Missing(format!("{def} group 0 frame {index}")))?;
    Ok((f, drawable.sprite))
}

/// Each DEF's palette (by its name as the scenes spell it) for its cycles' ranges and steps.
type Palettes = BTreeMap<String, (Vec<(Vec<[u8; 2]>, u32)>, ScreenPalette)>;

/// [`cycled`], kept by the DEF's name for the ranges and steps of its cycles: made again only when
/// they change (E24 M3 T2b1; the ranges too since E24 M3 T7's review, F2-6, as `changed_defs`
/// compares them).
fn cycled_kept(kept: &mut Palettes, sprite: &Sprite, def: &str, cycles: &[Cycle]) -> ScreenPalette {
    let own = || {
        cycles
            .iter()
            .filter(|c| c.def.eq_ignore_ascii_case(def))
            .map(|c| (c.ranges.as_slice(), c.steps))
    };
    if let Some((was, palette)) = kept.get(def)
        && was.iter().map(|(r, s)| (r.as_slice(), *s)).eq(own())
    {
        return palette.clone();
    }
    let palette = cycled(sprite, def, cycles);
    let key = own().map(|(r, s)| (r.to_vec(), s)).collect();
    kept.insert(def.into(), (key, palette.clone()));
    palette
}

/// The screen colour of entry `flag` of the scene's flag palette, `None` without an entry or for a
/// colour of 0, which the flagged drawer takes as none (0x47D0A0; design §2.9); the palette's
/// colours worked out once a scene, in `colours`.
fn flag_colour(
    batch: &Batch,
    scene: &Scene,
    colours: &mut Option<ScreenPalette>,
    flag: Option<u8>,
) -> Result<Option<u16>, ComposeError> {
    let Some(entry) = flag else {
        return Ok(None);
    };
    let palette = match colours.take() {
        Some(palette) => palette,
        None => {
            let flags = &scene.flags;
            let palette = batch
                .palette(flags)
                .ok_or_else(|| ComposeError::Missing(flags.clone()))?;
            ScreenPalette::new(palette, FORMAT)
        }
    };
    let colour = colours.insert(palette).get(entry);
    Ok((colour != 0).then_some(colour))
}

/// The frame's picture drawn opaque at the screen's top-left corner in a viewer's colours: an
/// 8-bit one's entries 224–255 its 32 colours of the players' palette (from entry 32 × the
/// colour), row by row with no copy of it; a 24-bit one has no palette and is drawn as it is.
/// Only inside `cut` if one is given (E24 M3 T4c).
fn frame_picture(
    screen: &mut Screen,
    image: &Pcx,
    players: &Palette,
    viewer: u8,
    cut: Option<[i32; 4]>,
) {
    let all = whole(screen);
    let rect = cut.map_or(all, |c| meet(c, all).unwrap_or_default());
    match image {
        Pcx::Indexed(indexed) => {
            let colours: Vec<Rgb> = players
                .0
                .iter()
                .skip(32 * usize::from(viewer))
                .take(32)
                .copied()
                .collect();
            let palette =
                ScreenPalette::new(&with_player_colours(&indexed.palette, &colours), FORMAT);
            let width = usize::try_from(screen.width()).unwrap_or(0).max(1);
            let from = usize::try_from(indexed.width).unwrap_or(0).max(1);
            let [l, t, r, b] = rect.map(|v| usize::try_from(v).unwrap_or(0));
            for (row, line) in screen
                .pixels_mut()
                .chunks_mut(width)
                .zip(indexed.pixels.chunks(from))
                .take(b)
                .skip(t)
            {
                for (p, &index) in row.iter_mut().zip(line).take(r).skip(l) {
                    *p = palette.get(index);
                }
            }
        }
        Pcx::Rgb(_) => draw_image_clipped(screen, image, 0, 0, rect),
    }
}

/// `sprite`'s palette in the screen's format, the ranges of `def`'s cycles (by name, ignoring
/// case) rotated their steps: each step gives every entry of a range its lower neighbour's colour
/// and the first the last's (`palette16_rotate` with −1, design §1.6).
fn cycled(sprite: &Sprite, def: &str, cycles: &[Cycle]) -> ScreenPalette {
    let mut palette = sprite.def.palette.clone();
    for cycle in cycles.iter().filter(|c| c.def.eq_ignore_ascii_case(def)) {
        for &[first, last] in &cycle.ranges {
            rotate(&mut palette, first, last, cycle.steps);
        }
    }
    ScreenPalette::new(&palette, FORMAT)
}

/// Rotates entries `first` to `last` of `palette` up by `steps` (an empty range is left).
fn rotate(palette: &mut Palette, first: u8, last: u8, steps: u32) {
    let (first, last) = (usize::from(first), usize::from(last));
    let Some(range) = palette.0.get_mut(first..=last) else {
        return;
    };
    let n = u32::try_from(range.len()).unwrap_or(1).max(1);
    let k = usize::try_from(steps % n).unwrap_or(0);
    range.rotate_right(k);
}

#[cfg(test)]
mod tests;
