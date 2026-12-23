//! A click on a Shipyard of the player's team (E24 M6 T9, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.65): the mouse's move sets the mode 8 over it
//! (`shipyard_cursor` 0x40E7D0, 0x40E636), its click runs `shipyard_use_case` 0x4085A8:
//! `visit_shipyard` 0x49E2E0 of the clicked tile without a walk or a visitor.
//!
//! - **The hero** (`mobilize_hero` 0x4175E0 with 0, 0, 1 at its start): one lifted already stays; the
//!   selected one, else the next that can move (`next_hero_find` 0x4BAA40), is selected as from its
//!   list (the view centred on it), and with none the town after the selected one.
//! - **The visit**: its boxes and its boat dialog as after a walk ([`Loop::tell_found`]), the find
//!   a recording's (its Shipyard's, [`super::Start::finds`]) or asked of the host
//!   ([`Loop::shipyard_asked`]).
//! - **Its end** (0x4086BA to 0x408743): the minimap and the view drawn and shown, the terrain's
//!   track asked for (the one that plays: nothing), the mouse's tile and mode forgotten (its next
//!   move looks at them again). Neither the resource bar nor the status window is drawn: the
//!   original's bar keeps what it showed until something else draws it (recorded, `shipyard-click`;
//!   a slip: the client shows the price at once, `Loop::gain`, MCL-Q287).

use alloc::sync::Arc;

use crate::live::Selected;
use crate::reach::ShipyardAsked;

use super::{CURSOR_TYPE, Found, Loop, Unplayable};

impl Loop {
    /// The Shipyard's click asked of the host, until it was given ([`Loop::add_shipyard`]).
    #[must_use]
    pub const fn shipyard_asked(&self) -> Option<ShipyardAsked> {
        self.shipyard_asked
    }

    /// The click `asked` given by the host: the find it tells (added to the known ones), none where
    /// the view has no such Shipyard.
    pub fn add_shipyard(&mut self, asked: &ShipyardAsked, found: Option<&Found>) {
        let told = found.map(|f| {
            Arc::make_mut(&mut self.finds).push(f.clone());
            self.finds.len() - 1
        });
        self.host
            .iter_mut()
            .for_each(|host| Arc::make_mut(host).shipyards.push((asked.at, told)));
        self.shipyard_asked = None;
    }

    /// A click at `t` on `tile`, a Shipyard's of the player's team.
    pub(super) fn shipyard_click(&mut self, t: u32, tile: [i32; 3]) -> Result<(), Unplayable> {
        [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, self.rules.arrow];
        self.mobilize_any(t);
        let told = match &self.host {
            Some(host) => host.shipyard(t),
            None => Some(self.shipyard_at(tile)),
        };
        match told {
            Some(Some(i)) => {
                self.shipyard = Some(i);
                if !self.tell_found(t, i) {
                    self.shipyard_used(t, i);
                }
                Ok(())
            }
            Some(None) => self.refused(Unplayable::NoPath(tile)),
            None => {
                let hero = self.index;
                self.shipyard_asked
                    .get_or_insert(ShipyardAsked { at: t, tile, hero });
                Ok(())
            }
        }
    }

    /// The recording's find of the Shipyard on `tile`, told on its entrance.
    fn shipyard_at(&self, tile: [i32; 3]) -> Option<usize> {
        let door = self.hover.as_ref().and_then(|h| h.shipyard_door(tile));
        (self.finds.iter()).position(|f| Some([f.at.x, f.at.y, f.at.z].map(i32::from)) == door)
    }

    /// `mobilize_hero` 0x4175E0 with 0, 0, 1.
    fn mobilize_any(&mut self, t: u32) {
        if self.lifted {
            return;
        }
        if self.selected_hero().is_some() {
            self.reselect(t);
            return;
        }
        let heroes = &self.kingdom.heroes;
        let next = heroes.iter().position(|h| h.movable && !h.asleep);
        if let Some(i) = next {
            let chosen = self.chosen_hero(i).cloned();
            chosen
                .into_iter()
                .for_each(|chosen| self.choose_hero(t, i, chosen));
        } else {
            // `next_town_find` 0x4BAB40: the town after the selected one, round to the first.
            let after = match self.kingdom.selected {
                Selected::Town(i) => i + 1,
                _ => 0,
            };
            self.choose_own_town(t, after % self.kingdom.towns.len().max(1));
        }
    }

    /// The end of the click under way whose find is `i`, if that is the one: whether it was.
    pub(super) fn shipyard_used(&mut self, t: u32, i: usize) -> bool {
        if self.shipyard.take_if(|told| *told == i).is_none() {
            return false;
        }
        self.draw_minimap();
        self.draw(t);
        self.step_objects(t);
        (self.action, self.column) = (-1, None);
        self.idle_message(t);
        true
    }
}
