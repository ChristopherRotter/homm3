//! The Inferno's Castle Gate over the town screen (E24 M7 T6e4, `docs/epics/E24-design-m7.md`
//! §7.78 to §7.80; `town_screen_proc`'s building 22 case for the Inferno, `town_castle_gate_click`
//! 0x5D3B6D, and `town_castle_gate` 0x5D8480, both read whole):
//!
//! - **The click** on a standing Castle Gate: without a visitor its box ([`NO_VISITOR`]); with one
//!   the town list ([`super::Window::Gate`], the host's: M6's `h3_ui::town_gate`), whoever owns
//!   the visitor (no owner and no turn test), the garrison hero never sent.
//! - **Its Cancel** (`town_screen_refresh` 0x5D86CB, then the case's end 0x5D4217: no click's
//!   end): the town the topmost, its view drawn again, the hover where a click of the mouse left
//!   it, the steps due.
//! - **Its OK, the jump**: the visitor put on the chosen town's entrance (`hero_relocate` with
//!   every flag 0: nothing of the map shown), that town the screen's, then what a switch by the
//!   list runs (`busy_cursor_start`, `town_screen_pieces`, `town_screen_load` with its fades, the
//!   hover at no item, `busy_cursor_stop`), then the arriving visitor's boxes
//!   (`town_visit_buildings`, the visitor alone). **The town list's place (0x6AAA50) is not
//!   written**: its frame stays on the town left, whose slot then does nothing, and Up and Down
//!   step from it, until the list's next switch (MCL-Q320: the original's slip, copied).

use alloc::string::String;

use super::{Screen, Unmodelled};
use crate::town::hover::Facts;

/// The Inferno (the original's code) and its Castle Gate's original id.
const INFERNO: u8 = 3;
const CASTLE_GATE: u8 = 22;

/// The string catalogue's key of the box a Castle Gate without a visitor shows (GENRLTXT 127, an
/// OK box, no picture, centred).
pub const NO_VISITOR: &str = "map.town.gate.no-visitor";

/// Whether `building` is the town's Castle Gate (the click map holds standing buildings alone).
pub(super) fn stands(facts: &Facts<'_>, building: u8) -> bool {
    facts.faction == INFERNO && building == CASTLE_GATE
}

/// Whether a click on `building` opens the Castle Gate's town list: the gate, with a visitor.
pub(super) fn sends(facts: &Facts<'_>, building: u8) -> bool {
    stands(facts, building) && facts.visitor.hero.is_some()
}

impl Screen<'_> {
    /// The Castle Gate's town list closed at `t`: its Cancel (the screen drawn again), or its OK
    /// taken (`took`: the facts of the town the visitor went to given, [`Screen::give`], its visit's
    /// steps by [`Screen::visit`]) the jump.
    ///
    /// # Errors
    /// The jump without its facts.
    pub(super) fn gate_closed(&mut self, t: u32, took: bool) -> Result<(), Unmodelled> {
        self.window = None;
        self.line("top", String::from("town"));
        self.changed(t);
        if took {
            let next = self.after.pop_front().ok_or_else(|| Unmodelled {
                at: t,
                what: String::from("the Castle Gate's jump without the facts after it"),
                window: None,
            })?;
            // The list's top and place as they were (0x6AAA50 is not written).
            self.switch_begun(t, next, (self.top, self.place));
            return Ok(());
        }
        self.draw_view();
        if self.window_click {
            self.hover_moved(t);
        }
        self.step_due(t);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
