//! A chat's edit, the base of every one (`chat_edit_create` 0x5541A0, its vtable 0x640E30): its keys
//! ([`ChatKey`]: `chat_edit_base_key` 0x554240, moved from the map's key table at E24 M8, design-m8
//! §8.55) and the line typed with them ([`ChatEdit`], the battle's: `combat_dialog_create`
//! 0x4721D0's item, its key 0x472600; since E24 M6 T9 the exchange screen's too). Closed it takes
//! Tab alone; open, Escape closes it with its line kept for the next Tab (`battle_chat_edit_cancel`
//! 0x4727F0; the map's and the exchange screen's empty it, [`ChatEdit::emptied`]: MCL-Q191),
//! Enter sends the line to everyone and F1 to F8 whisper it to a colour (an empty line sends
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
    /// The line, with the focus while it is open.
    edit: Edit,
    /// Whether Escape empties the line.
    empties: bool,
}

impl ChatEdit {
    /// A closed edit whose line has `room` characters with the terminator.
    #[must_use]
    pub fn new(room: usize) -> Self {
        Self {
            edit: Edit::new("", room),
            empties: false,
        }
    }

    /// The edit whose Escape empties the line (`chat_edit_cancel` 0x402240: the adventure map's
    /// and the exchange screen's).
    #[must_use]
    pub fn emptied(mut self) -> Self {
        self.empties = true;
        self
    }

    /// The line being typed; none while closed.
    #[must_use]
    pub fn open(&self) -> Option<&Edit> {
        Some(&self.edit).filter(|edit| edit.focused())
    }

    /// `key` pressed: the line it sent, if any.
    pub fn key(&mut self, key: ChatKey) -> Option<Sent> {
        if !self.edit.focused() {
            self.edit.set_focus(key == ChatKey::Open);
            return None;
        }
        let to = match key {
            ChatKey::Open => return None,
            ChatKey::Cancel => {
                if self.empties {
                    self.edit.set_text("");
                }
                self.edit.set_focus(false);
                return None;
            }
            ChatKey::Caret(caret) => {
                self.edit.caret_key(caret);
                return None;
            }
            ChatKey::Send => None,
            ChatKey::Whisper(colour) => Some(colour),
        };
        let text = String::from(self.edit.text());
        if text.is_empty() {
            return None;
        }
        self.edit.set_text("");
        self.edit.set_focus(false);
        Some(Sent { to, text })
    }

    /// The window's text input gave `c` (nothing while closed).
    pub fn typed(&mut self, c: char) {
        self.edit.typed(c);
    }
}

#[cfg(test)]
mod tests;
