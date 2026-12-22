//! A network game's wait (`network_wait_run` 0x556BA0; E24 M8 T6b3, design-m8 §8.38; the setup's,
//! `scenario_wait_vtable` 0x641CF8, §8.40, §8.47): a text over a creature walking in place, in a
//! framed box without a button, shown until what is waited for comes. Read, not recorded
//! (*provisional*). Laid out by the map client's level-up wait first; here since the network
//! scenario screen's wait at Begin shows the same one.

use alloc::collections::BTreeMap;
use alloc::string::String;

use h3_assets::fnt::Font;
use h3_render::Bugs;
use h3_render::text::{line_count, widest_line, wrapped_width};

use super::{MessageBox, MessageLayout, TEXT, frame, i32_of};
use crate::sprite::Sprite;
use crate::text::encode_1252;
use crate::ui::{Def, Dialog, Item, Label, Shown};

/// The text's width (0x490A9C's 0x158).
const WIDTH: i64 = 344;

/// The creature's item (*provisional*: the client's id).
pub const CREATURE: u16 = 2;

/// The time between the creature's frames in ms (0x554E26's 200).
pub const STEP: u32 = 200;

/// A wait's box and its creature's frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wait {
    /// The box (a framed dialog with no button), its creature the item [`CREATURE`].
    pub message: MessageBox,
    /// The creature's group 0's frames.
    pub frames: u32,
}

/// The wait's box: `text` in the message's font `font` over the battle DEF `def` (its `sprite`'s
/// group 0), laid out as `network_wait_layout` 0x554C30 lays it (`network_text_layout` 0x490A90:
/// the text's lines at 344 wide, the box its widest line rounded up to 64 plus 40 wide and the
/// text plus 40 high; the DEF's frames' box (`network_wait_def_box` 0x554B30) under it, 20
/// between, the box widened to it plus 40 where it is wider, 20 under it), centred on the screen;
/// its frame (`dialog_frame_build` 0x48FF00, the size rounded up to 64) in the colours of
/// `player` (its first draw, 0x554E90), the text at (20, 40), the creature as
/// `network_wait_creature` 0x554CF0 draws it (shadowed, at its canvas's corner, not cut: a
/// creature's DEF item of no size). None when the DEF has no group 0.
#[must_use]
pub fn layout(
    look: &MessageLayout,
    font: &Font,
    text: &str,
    (def, sprite): (&str, &Sprite),
    (player, bugs): (u8, Bugs),
) -> Option<Wait> {
    let bytes = encode_1252(text).0;
    let lines = line_count(font, &bytes, WIDTH, bugs);
    let mut text_w = widest_line(font, &bytes);
    if text_w > WIDTH {
        text_w = wrapped_width(font, &bytes, WIDTH);
    }
    let mut w = ((text_w + 63) & !63) + 40;
    let h = i64::from(font.height) * lines + 40;
    // The group 0's frames' box from the first's margins (0x554B30).
    let first = sprite.frame(0, 0)?;
    let (mut left, mut top, mut right, mut bottom) = (999_i64, 999_i64, 0_i64, 0_i64);
    let mut frames = 0;
    while let Some(f) = sprite.frame(0, frames) {
        let x = i64::from(f.left) - i64::from(first.left);
        let y = i64::from(f.top) - i64::from(first.top);
        left = left.min(x);
        top = top.min(y);
        right = right.max(x + i64::from(f.width));
        bottom = bottom.max(y + i64::from(f.height));
        frames += 1;
    }
    let (dw, dh) = (right - left, bottom - top);
    if dw > w {
        w = dw + 40;
    }
    let def_at = [(w - dw) / 2, h + 20 - top];
    let h = def_at[1] + dh + 20;
    let place = [(800 - w) / 2, (600 - h) / 2];
    let size = [(w + 63) & !63, (h + 63) & !63];
    let mut items = frame((&look.background, &look.frame), size);
    let players = items
        .iter()
        .filter_map(|item| match item {
            Item::Def(d) => Some((d.id, player)),
            _ => None,
        })
        .collect();
    items.push(Item::Label(Label {
        id: TEXT,
        at: [20, 40],
        size: [i32_of(w - 40), i32_of(h - 40)],
        font: look.font.clone(),
        font_palette: look.font_palette.clone(),
        colour: 1,
        align: 1,
        hint: None,
        repeat: None,
    }));
    items.push(Item::Def(Def {
        id: CREATURE,
        def: Some(String::from(def)),
        at: [
            i32_of(def_at[0] - i64::from(first.left)),
            i32_of(def_at[1] - i64::from(first.top)),
        ],
        // Of no size: drawn at its canvas's corner, not cut (`crate::ui::Draw::Placed`).
        size: [0, 0],
        frame: 0,
        mirrored: false,
        group: 0,
        creature: true,
        frames_of: None,
        repeat: None,
    }));
    let shown = Shown {
        texts: BTreeMap::from([(TEXT, String::from(text))]),
        players,
        ..Shown::default()
    };
    Some(Wait {
        message: MessageBox {
            dialog: Dialog {
                place: place.map(i32_of),
                shadow: Some(size.map(i32_of)),
                items,
            },
            shown,
        },
        frames,
    })
}

#[cfg(test)]
mod tests;
