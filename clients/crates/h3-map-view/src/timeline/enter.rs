//! Enter on the map with nothing open over it (E24 L11, MCL-Q108 (a); `docs/epics/E24-design-last.md`
//! §9.111; `adventure_key_down` 0x408C40's case of scan code 28, 0x409606): the screen player's
//! selected town's screen (`hero_move_loop` 0x407B80 with the manager's +0x40 at 3), else, without a
//! hero selected, nothing; a hero lifted off its tile (+0x20C: after a choice, a walk or a step) its
//! screen (+0x40 at 2); one standing on it (a scroll or a screen put it back) chosen again as Space
//! chooses it, the view centred on it. The screens are a click's on the selected hero or town.
//!
//! T (scan code 20, 0x40953D) chooses the player's next town as its slot's click does: the first
//! with no town selected, else the one after it, round to the first (`next_town_find` 0x4BAB40).
//!
//! On another player's turn (the not-here flag, 0x409662) the same screens, their changes disabled;
//! a hero of the viewer's is chosen for the viewer alone.

use crate::live::Selected;
use crate::reach::TownOpened;

use super::{Loop, Unplayable};

// stub: MCL-STUB-184 (I, L and N: the scenario information, a game loaded, a new one)
impl Loop {
    /// Enter pressed at `t` with nothing open over the map (the module's text).
    pub(super) fn enter(&mut self, t: u32) -> Result<(), Unplayable> {
        let why = Unplayable::Panel(self.pointer);
        let hero = match self.kingdom.selected {
            Selected::Town(i) => return self.town_screen(t, TownOpened::Listed(i), why),
            Selected::Ally(_, door) => {
                let door = [door.x, door.y, door.z].map(i32::from);
                let town = self.hover.as_ref().and_then(|h| h.base(door)?.object);
                return town.map_or(Ok(()), |object| {
                    self.town_screen(t, TownOpened::Map(object), why)
                });
            }
            Selected::Hero(_) | Selected::None => self.selected_hero(),
        };
        match hero {
            Some(place) if self.lifted => return self.hero_screen(t, place, why),
            Some(place) if self.drawn.waiting => self.wait_choose_hero(t, place),
            // With nothing of the viewer's chosen on another's turn the walker is the other's.
            _ if self.hero.is_some() && !self.lifted && !self.drawn.waiting => self.stand_up(t),
            _ => {}
        }
        Ok(())
    }

    /// T pressed at `t`: the next town chosen; nothing without a town, or from an ally's (in no
    /// list of the player's). On another player's turn the viewer's own next town, for the viewer
    /// alone, as Next Hero ([`Loop::wait_next_hero`]).
    pub(super) fn next_town(&mut self, t: u32) -> Result<(), Unplayable> {
        let count = self.kingdom.towns.len();
        let next = match self.kingdom.selected {
            Selected::Town(i) => i.saturating_add(1),
            Selected::Ally(..) => return Ok(()),
            Selected::Hero(_) | Selected::None => 0,
        };
        let Some(next) = next.checked_rem(count) else {
            return Ok(());
        };
        if self.drawn.waiting {
            self.wait_choose_town(t, next);
            return Ok(());
        }
        self.take_town(t, next, self.pointer)
    }
}
