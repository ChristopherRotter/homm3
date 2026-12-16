//! The dialog items' drawers (E24 M3 T2a): each [`ui::Draw`] drawn as the executable draws its
//! item, from decoded assets a viewer's batch gives through [`Assets`]. Ported from `h3-view`'s
//! compositor (E17 M3 T6a to M5 T4b1, `docs/epics/E17-design.md` §9.7), whose copy went at E17 M6
//! T6a: both viewers draw their dialogs with it (the battle screen's and the adventure screen's,
//! `docs/epics/E24-design.md` §4.1).

use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::def::Frame;
use h3_assets::fnt::Font;
use h3_assets::palette::{Palette, Rgb};
use h3_assets::pcx::Pcx;
use h3_render::Bugs;
use h3_render::blit::{
    Drawer, Placement, darken, draw_frame, draw_frame_clipped, draw_image_clipped,
    draw_image_keyed_clipped, draw_image_keyed_in_clipped,
};
use h3_render::palette::{ScreenPalette, with_player_colours};
use h3_render::screen::Screen;
use h3_render::text::{TextBox, TextStyle, draw_text_caret};

use crate::sprite::Sprite;
use crate::text::encode_1252;
use crate::ui::{Draw, PART_KEY, PlayerColours};

/// The decoded assets a draw names, by name as the draw spells it (a viewer's batch).
pub trait Assets {
    /// The DEF `name`.
    fn sprite(&self, name: &str) -> Option<&Sprite>;
    /// The picture `name`.
    fn picture(&self, name: &str) -> Option<&Pcx>;
    /// The palette `name`.
    fn palette(&self, name: &str) -> Option<&Palette>;
    /// The font `name`.
    fn font(&self, name: &str) -> Option<&Font>;
}

/// The plain drawer with runs skipped (0x47C570 from 0x47BF00).
const PLAIN: Drawer = Drawer::Plain {
    skip_runs: true,
    colour: None,
};

/// Every asset `draw` names.
#[must_use]
pub fn names(draw: &Draw) -> Vec<&str> {
    fn player(p: &Option<PlayerColours>) -> Option<&str> {
        p.as_ref().map(|p| p.palette.as_str())
    }
    match draw {
        Draw::Picture {
            picture, player: p, ..
        } => core::iter::once(picture.as_str())
            .chain(player(p))
            .collect(),
        Draw::Button { def, player: p, .. } => {
            core::iter::once(def.as_str()).chain(player(p)).collect()
        }
        Draw::Text { item, .. } => alloc::vec![
            item.picture.as_str(),
            item.font.as_str(),
            item.font_palette.as_str(),
        ],
        Draw::Label { item, .. } | Draw::Edit { item, .. } | Draw::Part { item, .. } => {
            alloc::vec![item.font.as_str(), item.font_palette.as_str()]
        }
        Draw::Darken { .. } | Draw::Keyed { .. } => Vec::new(),
        Draw::Fill { palette, .. } => alloc::vec![palette.as_str()],
        Draw::Creature { def, .. } | Draw::Placed { def, .. } => alloc::vec![def.as_str()],
        Draw::Shared { def, frames, .. } => alloc::vec![def.as_str(), frames.as_str()],
    }
}

/// Draws `draw` onto `screen` (in the screen's format) as the executable draws its item.
///
/// # Errors
/// The name of an asset, or a DEF's frame, that `assets` lacks.
pub fn draw(
    screen: &mut Screen,
    draw: &Draw,
    assets: &impl Assets,
    bugs: Bugs,
) -> Result<(), String> {
    match draw {
        Draw::Picture {
            picture,
            x,
            y,
            player,
            size,
        } => {
            // `H3DlgPcx` (0x450450 → 0x44FDB0): index 0 transparent, the picture's entries
            // 224-255 in the player's colours (0x450520) when it has one, at most the item's size
            // of it from its corner (E17 M5 T4a).
            let image = picture_of(assets, picture)?;
            let clip = size.map_or([i32::MIN, i32::MIN, i32::MAX, i32::MAX], |[w, h]| {
                [*x, *y, x.saturating_add(w), y.saturating_add(h)]
            });
            match (player, image) {
                (Some(colours), Pcx::Indexed(indexed)) => {
                    let of = colours_of(assets, colours)?;
                    let palette = with_player_colours(&indexed.palette, &of);
                    draw_image_keyed_in_clipped(screen, image, &palette, (*x, *y), clip);
                }
                _ => draw_image_keyed_clipped(screen, image, *x, *y, clip),
            }
        }
        Draw::Button {
            def,
            frame,
            x,
            y,
            mirrored,
            player,
        } => {
            // 0x456940: group 0's frame, frame 0 when the group has no such frame; the plain
            // drawer with runs skipped (0x47BF00 → 0x47C570); the DEF's entries 224-255 in a
            // player's colours when it has one (a DEF item's 0x4EAA4A, E17 M5 T4a; an adventure
            // button's 0x4569E0, E24 M3 T2a), mirrored as a DEF item's +0x3C says (E17 M5 T4b1).
            let (sprite, frame) = button_frame(assets, def, *frame)?;
            let palette = match player {
                Some(colours) => {
                    with_player_colours(&sprite.def.palette, &colours_of(assets, colours)?)
                }
                None => sprite.def.palette.clone(),
            };
            let at = Placement {
                x: *x,
                y: *y,
                mirrored: *mirrored,
            };
            let format = screen.format();
            draw_frame(
                screen,
                frame,
                &ScreenPalette::new(&palette, format),
                at,
                PLAIN,
            );
        }
        Draw::Darken { rect } => darken(screen, *rect),
        Draw::Fill {
            rect: [x, y, w, h],
            palette,
            entry,
        } => {
            let colours = assets.palette(palette).ok_or_else(|| palette.clone())?;
            let colours = ScreenPalette::new(colours, screen.format());
            let pixel = usize::try_from(*entry)
                .ok()
                .and_then(|e| colours.0.get(e))
                .copied()
                .ok_or_else(|| alloc::format!("{palette}: no entry {entry}"))?;
            for row in i64::from(*y)..i64::from(y.saturating_add(*h)) {
                for column in i64::from(*x)..i64::from(x.saturating_add(*w)) {
                    screen.set(column, row, pixel);
                }
            }
        }
        Draw::Text { item, x, y, text } => {
            // 0x5BC7F0: the item's picture, opaque (0x44FDB0), at most the item's size of it
            // (E17 M5 T3a: `spelroll.pcx` is a column wider), then its text (0x5BC5F0 →
            // 0x4B5490) in the item's box, the colour and alignment it was made with.
            let clip = [
                *x,
                *y,
                x.saturating_add(item.size[0]),
                y.saturating_add(item.size[1]),
            ];
            draw_image_clipped(screen, picture_of(assets, &item.picture)?, *x, *y, clip);
            let area = TextBox {
                x: *x,
                y: *y,
                width: item.size[0],
                height: item.size[1],
            };
            let font = (&item.font, &item.font_palette);
            text_in(
                screen,
                assets,
                font,
                (item.colour, item.align),
                area,
                (text, None),
                bugs,
            )?;
        }
        Draw::Label {
            item,
            x,
            y,
            text,
            disabled,
        } => {
            // 0x5BC5F0 (E17 M5 T3a): the text in the item's box, its colour 2 more with the
            // state's bit 8 (0x5BC641); the background colour, 0 in every one built, fills
            // nothing.
            let area = TextBox {
                x: *x,
                y: *y,
                width: item.size[0],
                height: item.size[1],
            };
            let colour = item.colour.saturating_add(if *disabled { 2 } else { 0 });
            let font = (&item.font, &item.font_palette);
            let text = (text.as_str(), None);
            text_in(screen, assets, font, (colour, item.align), area, text, bugs)?;
        }
        Draw::Edit {
            item,
            x,
            y,
            text,
            caret,
        } => {
            // `edit_draw` 0x5BB400 (E27 M2 T7) without a picture or a saved background: the text
            // in the item's box in its colour, the caret with the focus.
            let area = TextBox {
                x: *x,
                y: *y,
                width: item.size[0],
                height: item.size[1],
            };
            let font = (&item.font, &item.font_palette);
            let caret = caret.and_then(|c| usize::try_from(c).ok());
            let text = (text.as_str(), caret);
            text_in(
                screen,
                assets,
                font,
                (item.colour, item.align),
                area,
                text,
                bugs,
            )?;
        }
        Draw::Shared {
            def,
            frames,
            frame,
            x,
            y,
        } => {
            // CLT-Q36 (E17 M6 T2a1): the frame of the DEF that holds it under its name, in the
            // colours of the DEF the item names (0x47BF00 passes the item's DEF's palette +0x20).
            let (_, shown) = button_frame(assets, frames, *frame)?;
            let colours = assets.sprite(def).ok_or_else(|| def.clone())?;
            let at = Placement {
                x: *x,
                y: *y,
                mirrored: false,
            };
            let format = screen.format();
            draw_frame(
                screen,
                shown,
                &ScreenPalette::new(&colours.def.palette, format),
                at,
                PLAIN,
            );
        }
        Draw::Creature {
            def,
            group,
            frame,
            x,
            y,
            size,
        } => {
            let (sprite, shown, at) =
                creature_frame(assets, def, (*group, *frame), [*x, *y], *size)?;
            let format = screen.format();
            draw_frame_clipped(
                screen,
                shown,
                &ScreenPalette::new(&sprite.def.palette, format),
                at,
                Drawer::Shadowed { colour: None },
                [*x, *y, size[0], size[1]],
            );
        }
        Draw::Placed {
            def,
            group,
            frame,
            x,
            y,
        } => {
            let (sprite, shown) = placed_frame(assets, def, (*group, *frame))?;
            let at = Placement {
                x: *x,
                y: *y,
                mirrored: false,
            };
            let palette = ScreenPalette::new(&sprite.def.palette, screen.format());
            draw_frame(
                screen,
                shown,
                &palette,
                at,
                Drawer::Shadowed { colour: None },
            );
        }
        Draw::Part {
            item,
            text,
            part,
            x,
            y,
        } => {
            // E27 M4 T2 (`credits_screen` 0x4EDDA0): the text drawn whole into a picture of its
            // own filled with the key, then the part copied with the key skipped.
            let [w, h] = item.size.map(|side| u32::try_from(side).unwrap_or(0));
            let mut picture = Screen::new(w, h, screen.format())
                .ok_or_else(|| alloc::format!("a part's picture of {w} x {h}"))?;
            picture.fill(PART_KEY);
            let area = TextBox {
                x: 0,
                y: 0,
                width: item.size[0],
                height: item.size[1],
            };
            let font = (&item.font, &item.font_palette);
            let text = (text.as_str(), None);
            text_in(
                &mut picture,
                assets,
                font,
                (item.colour, item.align),
                area,
                text,
                bugs,
            )?;
            copy_keyed(screen, &picture, *part, [*x, *y]);
        }
        Draw::Keyed { rect: [x, y, w, h] } => {
            let at = |edge: i32, step: i64| i64::from(edge) + step;
            for row in 0..i64::from((*h).max(0)) {
                for column in 0..i64::from((*w).max(0)) {
                    let (px, py) = (at(*x, column), at(*y, row));
                    if screen.pixel(px, py) == Some(PART_KEY) {
                        screen.set(px, py, 0);
                    }
                }
            }
        }
    }
    Ok(())
}

/// `pcx16_copy_rect` 0x44E2B0 with its key (E27 M4 T2, read whole): the part `[sx, sy, w, h]`
/// of `from` copied onto `to` with its corner at `[x, y]`, every pixel [`PART_KEY`] skipped. The
/// target's edges cut it (its left and top moving the part's corner with them, as the
/// executable's); the source's do too here (the executable reads past them: no caller does).
fn copy_keyed(to: &mut Screen, from: &Screen, [sx, sy, w, h]: [i32; 4], [x, y]: [i32; 2]) {
    let at = |edge: i32, step: i64| i64::from(edge) + step;
    for row in 0..i64::from(h.max(0)) {
        for column in 0..i64::from(w.max(0)) {
            let pixel = from.pixel(at(sx, column), at(sy, row));
            if let Some(pixel) = pixel.filter(|&p| p != PART_KEY) {
                to.set(at(x, column), at(y, row), pixel);
            }
        }
    }
}

/// A creature DEF item's frame and where its canvas goes (`dialog_def_draw` 0x4EAB40 with the
/// flags 0x12; E17 M6 T2a1): the canvas's left edge w / 2 − fw / 2 − m from the box's (fw the
/// width of group 2's first frame's drawn part, m its left margin, each half truncated), its top
/// h − 275 from the box's.
///
/// # Errors
/// The DEF's name when `assets` lacks it, its group 2's first frame or the frame shown.
pub fn creature_frame<'a>(
    assets: &'a impl Assets,
    def: &str,
    (group, frame): (u32, u32),
    [x, y]: [i32; 2],
    [w, h]: [i32; 2],
) -> Result<(&'a Sprite, &'a Frame, Placement), String> {
    let sprite = assets.sprite(def).ok_or_else(|| String::from(def))?;
    let missing = |what: &str| alloc::format!("{def}: {what}");
    let first = sprite.frame(2, 0).ok_or_else(|| missing("group 2"))?;
    let shown = sprite
        .frame(group, frame)
        .ok_or_else(|| missing(&alloc::format!("group {group} frame {frame}")))?;
    let width = i32::try_from(first.width).unwrap_or(i32::MAX);
    let left = x
        .saturating_add(w / 2)
        .saturating_sub(width / 2)
        .saturating_sub(first.left);
    let top = y.saturating_add(h).saturating_sub(CREATURE_ROW);
    let at = Placement {
        x: left,
        y: top,
        mirrored: false,
    };
    Ok((sprite, shown, at))
}

/// A placed creature's DEF and its frame `frame` of group `group` ([`Draw::Placed`]; E24 M8 T6b3).
///
/// # Errors
/// The DEF's name when `assets` lacks it, or the frame.
fn placed_frame<'a>(
    assets: &'a impl Assets,
    def: &str,
    (group, frame): (u32, u32),
) -> Result<(&'a Sprite, &'a Frame), String> {
    let sprite = assets.sprite(def).ok_or_else(|| String::from(def))?;
    let shown = sprite
        .frame(group, frame)
        .ok_or_else(|| alloc::format!("{def}: group {group} frame {frame}"))?;
    Ok((sprite, shown))
}

/// The creature's canvas row that lies on its item's bottom (0x4EABCE: the item's height less
/// 0x113).
pub const CREATURE_ROW: i32 = 275;

/// The rectangle of the screen `draw` can change (left, top, right, bottom; the last two
/// excluded), as its drawer reaches (E24 M3 T4c, *provisional*): a picture's at most its item's
/// size of it, a button's its frame's canvas, a darkened rectangle itself; a text's or a label's
/// its box widened by its font's overhangs (E24 M3 T5a, [`text_reach`]); `None` when unknown: an
/// asset `assets` lacks (drawing it fails).
#[must_use]
pub fn reach(draw: &Draw, assets: &impl Assets) -> Option<[i32; 4]> {
    let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    let rect = |x: i32, y: i32, [w, h]: [i32; 2]| [x, y, x.saturating_add(w), y.saturating_add(h)];
    match draw {
        Draw::Picture {
            picture,
            x,
            y,
            size,
            ..
        } => {
            let image = assets.picture(picture)?;
            let [w, h] = [side(image.width()), side(image.height())];
            let [w, h] = size.map_or([w, h], |[sw, sh]| [w.min(sw), h.min(sh)]);
            Some(rect(*x, *y, [w, h]))
        }
        Draw::Button {
            def, frame, x, y, ..
        } => {
            let (_, frame) = button_frame(assets, def, *frame).ok()?;
            Some(rect(
                *x,
                *y,
                [side(frame.full_width), side(frame.full_height)],
            ))
        }
        Draw::Darken { rect: [x, y, w, h] } | Draw::Keyed { rect: [x, y, w, h] } => {
            Some(rect(*x, *y, [*w, *h]))
        }
        Draw::Fill {
            rect: [x, y, w, h],
            palette,
            ..
        } => {
            assets.palette(palette)?;
            Some(rect(*x, *y, [*w, *h]))
        }
        Draw::Text { item, x, y, .. } => {
            // The picture opaque inside the box (0x5BC7F0), the text over it.
            assets.picture(&item.picture)?;
            assets.palette(&item.font_palette)?;
            Some(text_reach(assets.font(&item.font)?, *x, *y, item.size))
        }
        Draw::Label { item, x, y, .. } | Draw::Edit { item, x, y, .. } => {
            assets.palette(&item.font_palette)?;
            Some(text_reach(assets.font(&item.font)?, *x, *y, item.size))
        }
        // E27 M4 T2: only the part copied.
        Draw::Part {
            item,
            part: [_, _, w, h],
            x,
            y,
            ..
        } => {
            assets.palette(&item.font_palette)?;
            assets.font(&item.font)?;
            Some(rect(*x, *y, [(*w).max(0), (*h).max(0)]))
        }
        Draw::Shared {
            def,
            frames,
            frame,
            x,
            y,
        } => {
            assets.sprite(def)?;
            let (_, frame) = button_frame(assets, frames, *frame).ok()?;
            Some(rect(
                *x,
                *y,
                [side(frame.full_width), side(frame.full_height)],
            ))
        }
        Draw::Creature {
            def,
            group,
            frame,
            x,
            y,
            size,
        } => {
            // Cut to its item's box.
            creature_frame(assets, def, (*group, *frame), [*x, *y], *size).ok()?;
            Some(rect(*x, *y, *size))
        }
        // Its frame's drawn part, from its canvas's corner.
        Draw::Placed {
            def,
            group,
            frame,
            x,
            y,
        } => {
            let (_, shown) = placed_frame(assets, def, (*group, *frame)).ok()?;
            let size = [side(shown.width), side(shown.height)];
            Some(rect(
                x.saturating_add(shown.left),
                y.saturating_add(shown.top),
                size,
            ))
        }
    }
}

/// The rectangle the text drawer (0x4B5490, `h3_render::text`) can change for a text in the box
/// at (`x`, `y`) of `size` in `font` (E24 M3 T5a, design §4.7; *provisional*): the box's rows, its
/// columns widened by the font's widest overhang on each side. Its line drawer (0x4B5260) draws a
/// line only when it lies inside the box's height, skips the glyphs that would start left of the
/// box and ends before the first whose advance passes its right edge; so a glyph's pixels pass the
/// box only by a negative right space (its last pixels past its advance) or, after the first, a
/// negative left one (`smalfont.fnt`'s are 1 at most).
#[must_use]
pub fn text_reach(font: &Font, x: i32, y: i32, [w, h]: [i32; 2]) -> [i32; 4] {
    let over = |space: i32| space.saturating_neg().max(0);
    let left = font.glyphs.iter().map(|g| over(g.left)).max().unwrap_or(0);
    let right = font.glyphs.iter().map(|g| over(g.right)).max().unwrap_or(0);
    [
        x.saturating_sub(left),
        y,
        x.saturating_add(w).saturating_add(right),
        y.saturating_add(h),
    ]
}

/// A button's frame (0x456940): frame `index` of `def`'s group 0, frame 0 when the group has no
/// such frame.
fn button_frame<'a>(
    assets: &'a impl Assets,
    def: &str,
    index: u32,
) -> Result<(&'a Sprite, &'a Frame), String> {
    let count = assets
        .sprite(def)
        .and_then(|s| s.def.groups.iter().find(|g| g.id == 0))
        .map_or(0, |g| g.frames.len());
    let index = if usize::try_from(index).unwrap_or(usize::MAX) < count {
        index
    } else {
        0
    };
    frame_of(assets, def, index)
}

/// `text` in `area` by the text drawer (0x4B5490), in a font and the palette its colours come
/// from, with a colour argument and an alignment, and the caret's index if any (E27 M2 T7).
fn text_in(
    screen: &mut Screen,
    assets: &impl Assets,
    (font, palette): (&String, &String),
    (colour, alignment): (u32, u32),
    area: TextBox,
    (text, caret): (&str, Option<usize>),
    bugs: Bugs,
) -> Result<(), String> {
    let font = assets.font(font).ok_or_else(|| font.clone())?;
    let palette = assets.palette(palette).ok_or_else(|| palette.clone())?;
    let colours = ScreenPalette::new(palette, screen.format());
    let style = TextStyle {
        font,
        colours: &colours,
        colour,
        alignment,
        bugs,
    };
    draw_text_caret(screen, &encode_1252(text).0, area, style, caret);
    Ok(())
}

/// A player's 32 colours of the players' palette (from entry 32 × the player's colour).
#[must_use]
pub fn player_colours(players: &Palette, player: u8) -> Vec<Rgb> {
    players
        .0
        .iter()
        .skip(32 * usize::from(player))
        .take(32)
        .copied()
        .collect()
}

/// The 32 colours `colours` names.
fn colours_of(assets: &impl Assets, colours: &PlayerColours) -> Result<Vec<Rgb>, String> {
    let players = assets
        .palette(&colours.palette)
        .ok_or_else(|| colours.palette.clone())?;
    Ok(player_colours(players, colours.player))
}

fn picture_of<'a>(assets: &'a impl Assets, name: &str) -> Result<&'a Pcx, String> {
    assets.picture(name).ok_or_else(|| name.into())
}

/// Frame `index` of `def`'s group 0.
fn frame_of<'a>(
    assets: &'a impl Assets,
    def: &str,
    index: u32,
) -> Result<(&'a Sprite, &'a Frame), String> {
    let sprite = assets.sprite(def).ok_or_else(|| String::from(def))?;
    let frame = sprite
        .frame(0, index)
        .ok_or_else(|| alloc::format!("{def} group 0 frame {index}"))?;
    Ok((sprite, frame))
}

#[cfg(test)]
mod tests;
