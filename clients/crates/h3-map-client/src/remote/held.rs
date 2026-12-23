//! The artifact on the cursor in a network game's trade (E24 M6 T9, `docs/epics/E24-design-m6.md`
//! §6.61, protocol v166; GAM-TEM-005): the seat says what its exchange screen holds, so that the
//! other player sees it gone from its place, and is told what the other holds. Neither is numbered
//! or in a record: what was said ends with the seat's next command and with its connection, what was
//! told with the connection (told afresh over the next).

use h3_protocol::wire::game::{ArtifactPlace, HeldStep, TradeHeld};
use h3_protocol::wire::{ClientMessage, ServerMessage};

use super::Remote;

impl Remote {
    /// The artifact at the place given of the seat's trade's hero is on its cursor, or what the steps
    /// left there (HER-ART-009), or nothing is: said once, and again after a command or a re-join (the screen asks at each pass). Not while the seat is
    /// away.
    ///
    /// # Errors
    /// The connection dropped.
    pub fn hold(&self, held: Option<(ArtifactPlace, &[HeldStep])>) -> Result<(), String> {
        let held = held.map(|(place, steps)| (place, steps.to_vec()));
        if *self.holds.borrow() == held || self.away() {
            return Ok(());
        }
        self.holds.replace(held.clone());
        let (place, steps) = held.unzip();
        self.put(ClientMessage::TradeHeld {
            place,
            steps: steps.unwrap_or_default(),
        })
    }

    /// The hero of its trade's other player without the artifact on that player's cursor, as the
    /// server told it last; none: nothing held.
    #[must_use]
    pub fn other_holds(&self) -> Option<TradeHeld> {
        self.other_holds.borrow().as_deref().cloned()
    }

    /// The seat re-taken: neither said nor told anything over the new connection yet, what waits of
    /// the old one's dropped.
    pub(super) fn hold_afresh(&self) {
        self.holds.replace(None);
        self.other_holds.replace(None);
        let waits = |m: &ServerMessage| !matches!(m, ServerMessage::TradeHeld { .. });
        self.pending.borrow_mut().retain(waits);
    }
}
