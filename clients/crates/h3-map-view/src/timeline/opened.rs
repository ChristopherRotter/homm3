//! A decision the game holds open as a server's seat's view opens (E24 M8 T10, MCL-Q172 (b);
//! `docs/epics/E24-design-m8.md` §8.57, *provisional*: the original has no such case, a machine lost
//! from its game never comes back): its box over the map at the view's start, as the visit that
//! asked it would have shown it, the player's to answer. Its find
//! ([`Hosted::opens`](crate::reach::Hosted::opens)) lies on no walk
//! ([`crate::engine::OPENED`]); its answer, its battle, its level-ups and the visit's end go on as
//! a walk's. A level-up of a battle the viewer defended, open in another's turn, holds that turn as
//! it did after the battle.
//!
//! Since E24 M7's review (item 3, the user 2026-12-23: a player's choice is always his;
//! `docs/epics/E24-design-m7.md` §7.106) the same opens at any time what the game holds open that no
//! box of the view asked: a level-up after a battle no find tells or a town screen that did not
//! show it, a won garrison's exchange, an army dialog after an event's guards. A level-up of
//! another hero than the selected one (a town's garrison hero's, another human's) is none of the
//! viewer's panels'.

use alloc::sync::Arc;

use super::{After, Found, Loop};

/// A find the host opens over the map (E24 M8 T10): its millisecond, its place among the loop's
/// finds and its hero's among the map's.
pub type Opens = (u32, usize, usize);

impl Loop {
    /// The find `found` told by the host to open at `t` for the map's hero `hero`.
    pub fn open_find(&mut self, t: u32, found: &Found, hero: usize) {
        Arc::make_mut(&mut self.finds).push(found.clone());
        let opens = (t, self.finds.len() - 1, hero);
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).opens.push(opens);
        self.learnt_asked = None;
    }

    /// The host's next find due at `t` opened once nothing holds the loop: whether it was.
    pub(super) fn find_opens(&mut self, t: u32) -> bool {
        let next = (self.host.as_ref())
            .and_then(|h| h.opens.get(self.opens_next))
            .filter(|(at, ..)| *at <= t);
        let Some((_, i, hero)) = next.filter(|_| self.free(t)).copied() else {
            return false;
        };
        self.opens_next += 1;
        let found = &self.finds[i];
        let (asks, levels) = (found.ask.is_some(), found.levels.clone());
        if self.ai.is_some() {
            return self
                .defender_level_up(t, hero, levels, After::Defended)
                .is_none();
        }
        // Another hero's than the selected one: as a defender's, then the map goes on.
        if !asks && self.index != Some(hero) {
            return self
                .defender_level_up(t, hero, levels, After::Visited(i))
                .is_none();
        }
        // Its level-ups alone: due now, no gain of the visit's before them.
        if !asks {
            self.due_levels.extend(levels);
        }
        self.tell_found(t, i)
    }
}
