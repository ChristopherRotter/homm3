//! The market's window over the town screen (E24 M7 T6e3, `docs/epics/E24-design-m7.md` §7.73):
//! what a left click on the town's market buildings does (`town_screen_proc` 0x5D3240's cases 14
//! (0x5D3869), 17 (0x5D3CDC) and 21 (0x5D3A10)), the window the host's (M6's `h3_ui::market`,
//! [`Window::Market`]):
//!
//! - **The Marketplace (14):** its screen 0 for the town's owner in its own turn (0x5D388A; a hero or
//!   none); an ally's town's and one on another player's turn nothing.
//! - **The Artifact Merchants (17** of the Tower, the Dungeon and the Conflux) their screen 2 and
//!   **the Freelancer's Guild (21** of the Stronghold) its screen 4, with a visiting hero; without
//!   one (the garrison hero never counts) GENRLTXT 274 with the building's name in an OK box
//!   (`message_box` style 1, no picture, centred), no window. No owner and no turn test. An ally's
//!   visitor at an own town is none to the engine (E10 decision 24): the box.
//! - **The close** of all three (0x5D38A1, 0x5D3B0F, 0x5D3D67): the resource bar drawn again (the
//!   host's), then the click's end (nothing selected, the split mode off, both bars drawn again
//!   with the army the guild left, Split disabled) and the procedure's end 0x5D4217: no
//!   `town_screen_refresh`, no hover of its own (a close by the mouse's button hovers where it moved,
//!   as the University's), the steps overdue at once. The refusal's box's close the same click's end.
//! - **On another player's turn** the guild's window laid out read-only (the host's, MCL-Q103 (a));
//!   the merchants' click nothing: the engine tells their stock inside its decision alone
//!   (`MCL-STUB-209`, MCL-Q315).

use alloc::string::String;

use h3_ui::market::Screen as Page;
use h3_ui::text::Args;

use super::{ADVENTURE, ARROW, Cursor, MARKETPLACE, Popup, Screen, Unmodelled, Window, drawn_at};
use crate::garrison::Bar;
use crate::town::{describe, smith};

/// The Artifact Merchants' building (17) and the factions it is in (the original's codes: the
/// Tower, the Dungeon, the Conflux; 0x5D3CE7).
const MERCHANTS: u8 = 17;
const MERCHANTS_FACTIONS: [u8; 3] = [2, 5, 8];
/// The Freelancer's Guild's building (21) and its faction (the Stronghold; 0x5D3A17).
const GUILD: u8 = 21;
const STRONGHOLD: u8 = 6;

/// The screen the window opens on at `building` of a town of `faction` (`market_screen`
/// 0x6AAAA4: 0, 2 or 4), none for another building.
fn page(faction: u8, building: u8) -> Option<Page> {
    match building {
        MARKETPLACE => Some(Page::Resources),
        MERCHANTS if MERCHANTS_FACTIONS.contains(&faction) => Some(Page::Buy),
        GUILD if faction == STRONGHOLD => Some(Page::Sell),
        _ => None,
    }
}

impl Screen<'_> {
    /// Whether the town has a visitor its services serve (the town's +0x10; an ally's at an own town
    /// none to the engine).
    pub(super) fn served(&self) -> bool {
        let facts = &self.opening.town.facts;
        facts.visitor.hero.is_some() && !facts.foreign(Bar::Lower)
    }

    /// The market screen a left click on `building` opens; none for another building, or where the
    /// click shows [`Self::market_refusal`]'s box or does nothing ([`Self::market_nothing`]).
    pub(super) fn market_at(&self, building: u8) -> Option<Page> {
        let page = page(self.opening.town.facts.faction, building)?;
        let opens = match page {
            Page::Resources => !self.market_nothing(building),
            _ => self.served() && !self.market_nothing(building),
        };
        opens.then_some(page)
    }

    /// Whether a left click on `building`, a market's, does nothing: the Marketplace of an ally's
    /// town or on another player's turn (0x5D387F, 0x5D3896); the Artifact Merchants on another
    /// player's turn with a visitor (their stock is not told).
    pub(super) fn market_nothing(&self, building: u8) -> bool {
        match page(self.opening.town.facts.faction, building) {
            Some(Page::Resources) => self.waiting || self.opening.town.facts.ally,
            // stub: MCL-STUB-209 (the merchants' window on another player's turn: the stock is in
            // no view)
            Some(Page::Buy) => self.waiting && self.served(),
            _ => false,
        }
    }

    /// The OK box a left click on the Artifact Merchants or the Freelancer's Guild (`building`)
    /// shows without a visitor (0x5E9D2E, 0x5E9EAF: GENRLTXT 274 with BLDGSPEC's name); none for
    /// another building or with one.
    pub(super) fn market_refusal(&self, building: u8) -> Option<Popup> {
        let faction = self.opening.town.facts.faction;
        page(faction, building).filter(|page| *page != Page::Resources && !self.served())?;
        let texts = self.opening.texts;
        let name = describe::name(faction, building, texts);
        Some(Popup::centred(
            false,
            texts.text(smith::KEYS[0], &Args::new().text("name", &name)),
        ))
    }

    /// Whether the box of a left click on `building` is the market's refusal (the click's end at its
    /// close).
    pub(super) fn market_refused(&self, building: u8) -> bool {
        self.market_refusal(building).is_some()
    }

    /// The market's window opened at `t` (the host's): as every service's, the arrow cursor set
    /// and drawn at the mouse at once (`market_window_run` 0x5EA185: recorded, `market-trade`'s
    /// 400; the others' screens set none).
    pub(super) fn open_market(&mut self, t: u32) {
        self.open_service(t, Window::Market);
        self.cursor = Cursor {
            kind: ADVENTURE,
            frame: ARROW,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }

    /// The market's window closed at `t`, the visitor's army or artifacts changed by it (`took`:
    /// the facts after it the host's): the town the topmost, the click's end, the hover where a
    /// click's mouse moved, the steps due.
    pub(super) fn market_closed(&mut self, t: u32, took: bool) -> Result<(), Unmodelled> {
        self.window = None;
        self.line("top", String::from("town"));
        self.end_click(t);
        if took {
            self.take_after(t, "the market's trades")?;
        }
        if self.window_click {
            self.hover_moved(t);
        }
        self.step_due(t);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
