//! The walks a waiting viewer missed, shown before what another's move opens on its screen (E24 M8,
//! MCL-Q193, the user's answers of 2026-12-28 and 2026-12-29; `docs/epics/E24-design-m8.md` §8.64):
//! the hero that comes comes before it, not after it. All of them since its own turn, or since what
//! was opened so last, in order, the comer's last; then the map as it stands, what he came to
//! selected, and what waited, which holds on to the turn it came in meanwhile ([`Delayed`]). A key or
//! a button down ends them there. After it the viewer misses turns anew ([`Loop::misses_anew`]).
//!
//! - **A battle** an attack on the viewer opens ([`Loop::attack_on`]).
//! - **What the host opens** ([`Loop::show_walks`]): an ally's exchange screen with the viewer's hero,
//!   selected first; the viewer's own end (its elimination, the game's) by another's move, whose boxes
//!   wait for them ([`Loop::host_box`]).
//!
//! In a hot seat they come after the OK of the box that calls its player (a computer's attack),
//! while the cover's sound plays; only where its view missed the turns ([`super::Cover::replay`]): one
//! that watched the computer's turn has the battle at once, as recorded.
//!
//! **Their time** (*provisional*): the other player waits for them. Where the server limits a
//! battle's time ([`Hosted::battle_ms`](crate::reach::Hosted::battle_ms)) it runs from the battle's
//! start, so they take at most a tenth of it, the earliest steps left out.

use alloc::boxed::Box;
use alloc::sync::Arc;

use super::defend::Defending;
use super::missed::{Next, SHOWN_MS};
use super::parts::Place;
use super::{AiTurn, Attacked, CURSOR_TYPE, Hero, Loop, Status, Unplayable};

/// The part of a side's time in a battle the walks before it may take: one in so many.
const SHARE: u32 = 10;

/// The host's word to show the walks missed so far ([`Loop::show_walks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostWalks {
    /// The millisecond the host told it at.
    pub at: u32,
    /// The parts of the turns told before it ([`super::notices::told`]), taken before it.
    pub after: usize,
    /// The viewer's hero selected on the map as it stands after them, if one is.
    pub on: Option<Attacked>,
}

/// What another's move opens on the waiting viewer's screen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Opening {
    /// The battle of an attack on the viewer.
    Battle(Defending),
    /// The host's, over the map with this selected.
    Host(Option<Attacked>),
}

/// What waits for the walks before it, and what of the other's turn it came in goes on after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Delayed {
    opening: Opening,
    /// How far the turn went.
    pub(super) at: Place,
    pub(super) turn: AiTurn,
    player: u8,
    /// The attacking hero, chosen.
    hero: Option<Hero>,
    index: Option<usize>,
    /// The status window, memory's and the screen's.
    status: [Option<Status>; 2],
}

impl Loop {
    /// The attack `attack` on the viewer whose battle is due at `t`: the walks it missed first, the
    /// map's sounds with them as before its own turn; the battle at once without any.
    pub(super) fn attack_on(&mut self, t: u32, attack: Defending) -> Result<(), Unplayable> {
        self.open_after(t, Opening::Battle(attack))
    }

    /// The host about to open a screen or a box over the map because of another's move, once
    /// `walks` are due: the walks the viewer missed first (a map that misses none: nothing), then the
    /// map as it stands, on what `walks` select; known to the loop from 0 on
    /// ([`Hosted::walks`](crate::reach::Hosted::walks)). The map is settled once they are over
    /// ([`Loop::settled`]).
    pub fn show_walks(&mut self, walks: HostWalks) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).walks.push(walks);
    }

    /// The host's next word to show the walks due at `t` taken, once nothing holds the loop: whether
    /// it was.
    pub(super) fn host_walks(&mut self, t: u32) -> Result<bool, Unplayable> {
        let next = (self.host.as_ref())
            .and_then(|h| h.walks.get(self.walks_next))
            .filter(|w| w.at <= t && w.after <= self.begun_turns());
        let Some(&HostWalks { on, .. }) = next.filter(|_| self.free(t)) else {
            return Ok(false);
        };
        self.walks_next += 1;
        self.open_after(t, Opening::Host(on)).map(|()| true)
    }

    /// `opening` due at `t`, the walks the viewer missed before it: at once without any.
    fn open_after(&mut self, t: u32, opening: Opening) -> Result<(), Unplayable> {
        if let Some((at, skip)) = self.walks_due()
            && let Some(turn) = self.ai.take()
        {
            let status = [&self.kingdom, &*self.drawn.kingdom].map(|k| k.status.clone());
            let delayed = Delayed {
                opening,
                at,
                turn,
                player: self.player,
                hero: self.hero,
                index: self.index,
                status,
            };
            self.covered = None;
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
            self.show_again(Next::Opens(Box::new(delayed)), skip);
            self.own_sound(t);
            return self.again_on(t, false).map(|_| ());
        }
        self.open_now(t, opening);
        Ok(())
    }

    /// `opening` at `t` on the map as it stands: the battle; for the host the map drawn, what it
    /// opens over it its own, the turns missed anew from here (nothing before it is shown after it).
    fn open_now(&mut self, t: u32, opening: Opening) {
        match opening {
            Opening::Battle(attack) => self.defend_now(t, attack),
            Opening::Host(on) => {
                self.keep_hero();
                if on.is_some() {
                    self.attacked_selected(t, on);
                } else {
                    self.draw_minimap();
                    self.draw(t);
                }
                self.misses_anew();
            }
        }
    }

    /// The walks the viewer missed up to the turn under way's place: that place, and how many of
    /// their steps go at once first, for the rest to fit; none without a step to show.
    fn walks_due(&self) -> Option<(Place, usize)> {
        let fit = self.steps_fit();
        self.under_way().and_then(|at| {
            let seen = self.seen_since(Some(at));
            let shown = seen.min(fit);
            (shown > 0).then(|| (at, seen.saturating_sub(shown)))
        })
    }

    /// How many steps shown again fit before a battle: a [`SHARE`] of its time where the server
    /// limits it.
    fn steps_fit(&self) -> usize {
        let frames = self.rules.computer_pixels(self.computer_speed).len();
        let step = match u32::try_from(frames).unwrap_or(1) {
            0 => SHOWN_MS,
            frames => frames.saturating_mul(self.rules.walk.frame_ms).max(1),
        };
        let limit = self.host.as_ref().and_then(|h| h.battle_ms);
        limit.map_or(usize::MAX, |ms| {
            usize::try_from(ms / SHARE / step).unwrap_or(usize::MAX)
        })
    }

    /// The walks before what waited over at `t`, the map as it stands laid: the other's turn as it
    /// was, and what waited.
    pub(super) fn opens_now(&mut self, t: u32, delayed: Delayed) {
        self.ai = Some(delayed.turn);
        self.player = delayed.player;
        (self.hero, self.index) = (delayed.hero, delayed.index);
        let [memory, screen] = delayed.status;
        self.kingdom.status = memory;
        Arc::make_mut(&mut self.drawn.kingdom).status = screen;
        self.open_now(t, delayed.opening);
    }
}
