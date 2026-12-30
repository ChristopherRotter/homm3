//! What the host opens on a waiting viewer's screen because of another's move (E24 M8, MCL-Q193, the
//! user's answers of 2026-12-28 and 2026-12-29; `docs/epics/E24-design-m8.md` §8.64, §8.69): an ally's
//! exchange screen with the viewer's hero, the viewer's own end (its elimination, the game's), whose
//! boxes wait for it. The host says so as it is told ([`Loop::show_walks`]); what still shows of the
//! walks told before it goes on to its end, a key or a button down laying what is left
//! ([`Loop::opens_next`]); then the map as it stands, the viewer's hero selected and in the middle;
//! what was told after it after that ([`Loop::host_first`]). An attack on the viewer needs no word: it
//! is told in its turn ([`Loop::defend_start`]). Nothing is shown again before either: the replay at
//! the viewer's own turn's start shows it whole (`super::missed`).

use alloc::sync::Arc;

use super::{Attacked, Loop};

/// The host's word that it opens something over the map once what was told is shown
/// ([`Loop::show_walks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostWalks {
    /// The millisecond the host told it at.
    pub at: u32,
    /// The parts of the turns told before it ([`super::notices::told`]), taken before it.
    pub after: usize,
    /// The viewer's hero selected on the map as it stands after them, if one is.
    pub on: Option<Attacked>,
}

impl Loop {
    /// The host about to open a screen or a box over the map because of another's move, once
    /// `walks` are due: what still shows of the walks told first, then the map as it stands, on what
    /// `walks` select; known to the loop from 0 on
    /// ([`Hosted::walks`](crate::reach::Hosted::walks)). The map is settled once they are over
    /// ([`Loop::settled`]).
    pub fn show_walks(&mut self, walks: HostWalks) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).walks.push(walks);
    }

    /// The host's next word due at `t` taken, once nothing holds the loop: the map drawn as it stands,
    /// on what it selects, what it opens over it its own. Whether it was.
    pub(super) fn host_walks(&mut self, t: u32) -> bool {
        let next = (self.host.as_ref())
            .and_then(|h| h.walks.get(self.walks_next))
            .filter(|w| w.at <= t && w.after <= self.begun_turns());
        let Some(&HostWalks { on, .. }) = next.filter(|_| self.free(t)) else {
            return false;
        };
        self.walks_next += 1;
        self.keep_hero();
        if on.is_some() {
            self.attacked_selected(t, on);
        } else {
            self.draw_minimap();
            self.draw(t);
        }
        true
    }
}
