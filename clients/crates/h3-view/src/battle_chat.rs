//! The chat over the battlefield (E24 M8; `docs/epics/E24-design-m8.md` §8.55): the original's battle
//! shows the same screen chat as the adventure map (`screen_chat` 0x69D7B0) in a text item of its
//! own, drawn at each redraw of the battle after the panel and before the army info windows
//! (0x473290 from `battle_redraw` 0x494AAC: `chat_draw` with 1 and 20), and takes a line typed in
//! an edit over the log (0x472600: Tab). Its lines and their lives are the host's (the map client's
//! chat); here is what is drawn of them.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::chat::ChatEdit;
use h3_ui::ui;

use crate::layout::ChatLayout;
use crate::scene::Draw;

/// The edit's room with its terminator (0x47237B: 127, so 126 characters, the map's).
pub const ROOM: usize = 127;

/// The chat as shown now: its lines, oldest first, and the edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The lines, each as shown.
    pub lines: Vec<String>,
    /// The edit.
    pub edit: ChatEdit,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            edit: ChatEdit::new(ROOM),
        }
    }
}

impl Shown {
    /// The lines over the battlefield, joined by line breaks at the bottom of their box; nothing
    /// without one.
    #[must_use]
    pub fn lines(&self, layout: &ChatLayout) -> Option<Draw> {
        let [x, y] = layout.lines.at;
        (!self.lines.is_empty()).then(|| {
            Draw::Dialog(ui::Draw::Label {
                item: layout.lines.clone(),
                x,
                y,
                text: self.lines.join("\n"),
                disabled: false,
            })
        })
    }

    /// The edit over the log's item while a line is typed: its picture, the line and the caret;
    /// nothing while closed.
    #[must_use]
    pub fn edit(&self, layout: &ChatLayout) -> Vec<Draw> {
        let Some(edit) = self.edit.open() else {
            return Vec::new();
        };
        let ([x, y, width, height], [left, top]) = (layout.edit_item, layout.edit.at);
        let draws = [
            ui::Draw::Picture {
                picture: layout.edit_picture.clone(),
                x,
                y,
                player: None,
                size: Some([width, height]),
            },
            ui::Draw::Edit {
                item: layout.edit.clone(),
                x: left,
                y: top,
                text: String::from(edit.text()),
                caret: Some(u32::try_from(edit.caret()).unwrap_or(u32::MAX)),
            },
        ];
        draws.map(Draw::Dialog).into()
    }
}

#[cfg(test)]
mod tests;
