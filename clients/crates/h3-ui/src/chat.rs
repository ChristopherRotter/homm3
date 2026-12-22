//! A chat's edit, the base of every one (`chat_edit_create` 0x5541A0, its vtable 0x640E30): its keys
//! ([`ChatKey`]: `chat_edit_base_key` 0x554240, moved from the map's key table at E24 M8, design-m8
//! §8.55) and the line typed with them ([`ChatEdit`], the battle's: `combat_dialog_create`
//! 0x4721D0's item, its key 0x472600). Closed it takes Tab alone; open, Escape empties and closes
//! it, Enter sends its line to everyone and F1 to F8 whisper it to a colour (an empty line sends
//! nothing and keeps it open), every other key is the edit's.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::edit::{Caret, Edit};

/// A chat edit's keys (E24 M8 T5b2c4b, design-m8 §8.30): the original's by scan code
/// (`chat_edit_key` 0x4021F0, `chat_edit_base_key` 0x554240, `edit_key` 0x5BAC50).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChatKey {
    /// Tab: the edit opened (nothing open over its screen).
    Open,
    /// Enter: the line sent to everyone.
    Send,
    /// Escape: the line cancelled.
    Cancel,
    /// F1 to F8: the line whispered to the colour 0 to 7.
    Whisper(u8),
    /// One of the edit's own keys.
    Caret(Caret),
}

impl ChatKey {
    /// Every one, in a key table's order.
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::from([Self::Open, Self::Send, Self::Cancel]);
        all.extend((0..8).map(Self::Whisper));
        all.extend(Caret::ALL.map(Self::Caret));
        all
    }

    /// Its name in a user's file and its default key.
    #[must_use]
    pub fn name_key(self) -> (String, String) {
        let (name, key) = match self {
            Self::Open => ("chat-open", "Tab"),
            Self::Send => ("chat-send", "Return"),
            Self::Cancel => ("chat-cancel", "Escape"),
            Self::Whisper(c) => {
                return (
                    format!("chat-whisper-{}", u16::from(c) + 1),
                    format!("F{}", u16::from(c) + 1),
                );
            }
            Self::Caret(Caret::Home) => ("chat-home", "Home"),
            Self::Caret(Caret::End) => ("chat-end", "End"),
            Self::Caret(Caret::Left) => ("chat-left", "Left"),
            Self::Caret(Caret::Right) => ("chat-right", "Right"),
            Self::Caret(Caret::Delete) => ("chat-delete", "Delete"),
            Self::Caret(Caret::BackSpace) => ("chat-backspace", "BackSpace"),
        };
        (name.into(), key.into())
    }
}

/// A line typed and sent: the colour whispered to (F1 to F8), none to everyone, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// The colour whispered to.
    pub to: Option<u8>,
    /// The line.
    pub text: String,
}

/// A chat's edit: closed, or a line being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatEdit {
    /// The line's room with its terminator (127 in both of the original's: 126 characters).
    room: usize,
    edit: Option<Edit>,
}

impl ChatEdit {
    /// A closed edit whose line has `room` characters with the terminator.
    #[must_use]
    pub const fn new(room: usize) -> Self {
        Self { room, edit: None }
    }

    /// The line being typed; none while closed.
    #[must_use]
    pub const fn open(&self) -> Option<&Edit> {
        self.edit.as_ref()
    }

    /// `key` pressed: the line it sent, if any.
    pub fn key(&mut self, key: ChatKey) -> Option<Sent> {
        let Some(edit) = &mut self.edit else {
            if key == ChatKey::Open {
                let mut edit = Edit::new("", self.room);
                edit.set_focus(true);
                self.edit = Some(edit);
            }
            return None;
        };
        let to = match key {
            ChatKey::Open => return None,
            ChatKey::Cancel => {
                self.edit = None;
                return None;
            }
            ChatKey::Caret(caret) => {
                edit.caret_key(caret);
                return None;
            }
            ChatKey::Send => None,
            ChatKey::Whisper(colour) => Some(colour),
        };
        let text = String::from(edit.text());
        if text.is_empty() {
            return None;
        }
        self.edit = None;
        Some(Sent { to, text })
    }

    /// The window's text input gave `c` (nothing while closed).
    pub fn typed(&mut self, c: char) {
        if let Some(edit) = &mut self.edit {
            edit.typed(c);
        }
    }
}

#[cfg(test)]
mod tests;
