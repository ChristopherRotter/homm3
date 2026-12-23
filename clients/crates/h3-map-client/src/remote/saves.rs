//! A seat's saves over its connection (E24 M8, `docs/epics/E24-design-m8.md` §8.63, protocol v167,
//! *provisional*): the save asked of the server ([`Remote::save`]), never waited for, and what the
//! server told of the seat's saves since ([`Remote::saves`]): the one asked made or refused, and the
//! automatic one, at the game's start and at the end of each of the seat's turns. Unnumbered and in
//! no record but a rejection, as the chat's lines; one told and not taken yet outlives its
//! connection.
//!
//! A save's request is numbered from the top down, apart from the seat's commands and queries: the
//! server keeps no order of it, only echoes it.

use h3_protocol::wire::{ClientMessage, Refusal, ServerMessage};

use super::Remote;
use crate::saved::{Kept, NotSaved, SaveTold};

/// The seat's saves on their way.
#[derive(Debug, Default)]
pub(super) struct Saves {
    /// How many were asked.
    asked: u32,
    /// The number of the one asked and not answered.
    open: Option<u32>,
    /// What was told and not taken yet.
    told: Vec<SaveTold>,
}

/// Whether the server refuses a save so.
const fn refuses(reason: Refusal) -> bool {
    matches!(
        reason,
        Refusal::SavesOff | Refusal::BadName | Refusal::TooManySaves | Refusal::SaveFailed
    )
}

impl Remote {
    /// The game saved on its server as `name` ([`Remote::saves`] tells the answer); while the seat is
    /// away, or once it is gone, told lost at once. Nothing while one is asked already.
    pub fn save(&self, name: &str) {
        let mut saves = self.saves.borrow_mut();
        if saves.open.is_some() {
            return;
        }
        let seq = u32::MAX.wrapping_sub(saves.asked);
        saves.asked = saves.asked.wrapping_add(1);
        let name = name.to_owned();
        drop(saves);
        let sent = !self.away() && self.put(ClientMessage::SaveGame { seq, name }).is_ok();
        let mut saves = self.saves.borrow_mut();
        if sent {
            saves.open = Some(seq);
        } else {
            saves.told.push(SaveTold::Refused(NotSaved::Lost));
        }
    }

    /// Whether a save is asked and not answered yet.
    #[must_use]
    pub fn saving(&self) -> bool {
        self.saves.borrow().open.is_some()
    }

    /// What the server told of the seat's saves since the last call, the oldest first.
    #[must_use]
    pub fn saves(&self) -> Vec<SaveTold> {
        std::mem::take(&mut self.saves.borrow_mut().told)
    }

    /// `message` kept for [`Remote::saves`] if it tells of a save; whether it did and is nothing
    /// else (a rejection is the seat's record's too).
    pub(super) fn save_told(&self, message: &ServerMessage) -> bool {
        let mut saves = self.saves.borrow_mut();
        let open = saves.open;
        let why = match message {
            ServerMessage::GameSaved {
                seq,
                save,
                key,
                summary,
            } => {
                if seq.is_some() && *seq == open {
                    saves.open = None;
                }
                let kept = Kept {
                    address: self.redial.address.clone(),
                    save: save.clone(),
                    key: key.clone(),
                    summary: (**summary).clone(),
                };
                saves.told.push(SaveTold::Made(*seq, Box::new(kept)));
                return true;
            }
            ServerMessage::Refused { reason } if open.is_some() && refuses(*reason) => {
                NotSaved::Refused(*reason)
            }
            ServerMessage::GameRejected { seq, code, .. } if open == Some(*seq) => {
                NotSaved::Rejected(*code)
            }
            _ => return false,
        };
        saves.open = None;
        saves.told.push(SaveTold::Refused(why));
        matches!(message, ServerMessage::Refused { .. })
    }

    /// The connection given up: the save asked on it told lost.
    pub(super) fn save_lost(&self) {
        let mut saves = self.saves.borrow_mut();
        if saves.open.take().is_some() {
            saves.told.push(SaveTold::Refused(NotSaved::Lost));
        }
    }

    /// The save `save` with its key dropped on the server: its file is overwritten. Its answer says
    /// nothing; one that does not go is the server's to forget.
    pub fn drop_save(&self, (save, key): (&str, &str)) {
        let seq = self.seq.get().saturating_add(1);
        let _ = self.put(ClientMessage::DropSave {
            seq,
            save: save.to_owned(),
            key: key.to_owned(),
        });
    }
}
