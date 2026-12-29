//! The walks a waiting viewer missed, shown before the battle an attack on it opens (E24 M8,
//! MCL-Q193, the user's answer of 2026-12-28; `docs/epics/E24-design-m8.md` §8.64): the hero that
//! attacks comes before the battle, not after it. All of them since its own turn, or since the last
//! battle against it, in order, the attacker's last ([`Loop::attack_on`]); then the map as it
//! stands, what is attacked selected, and the battle, which holds on to the turn it came in
//! meanwhile ([`Delayed`]). A key or a button down ends them at the battle. After it the viewer misses
//! turns anew ([`Loop::misses_anew`]).
//!
//! In a hot seat they come after the OK of the box that calls its player (a computer's attack),
//! while the cover's sound plays; only where its view missed the turns ([`super::Cover::replay`]): one
//! that watched the computer's turn has the battle at once, as recorded.
//!
//! **Their time**: every step shows, however many (the user, 2026-12-29). The other player waits for
//! them; where the server limits a battle's time, the viewer's side's stands until the battle's screen
//! begins, 15 s at most, then it runs under them (§8.68).

use alloc::boxed::Box;
use alloc::sync::Arc;

use super::defend::Defending;
use super::missed::Next;
use super::parts::Place;
use super::{AiTurn, CURSOR_TYPE, Hero, Loop, Status, Unplayable};

/// A battle against the viewer that waits for the walks before it: the attack, and what of the
/// other's turn it came in goes on after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Delayed {
    attack: Defending,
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
        if let Some(at) = self.walks_due()
            && let Some(turn) = self.ai.take()
        {
            let status = [&self.kingdom, &*self.drawn.kingdom].map(|k| k.status.clone());
            let delayed = Delayed {
                attack,
                at,
                turn,
                player: self.player,
                hero: self.hero,
                index: self.index,
                status,
            };
            self.covered = None;
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
            self.show_again(Next::Battle(Box::new(delayed)));
            self.own_sound(t);
            return self.again_on(t, false).map(|_| ());
        }
        self.defend_now(t, attack);
        Ok(())
    }

    /// The turn under way's place, up to which the viewer missed walks; none without a step to show.
    fn walks_due(&self) -> Option<Place> {
        self.under_way().filter(|&at| self.seen_since(Some(at)) > 0)
    }

    /// The walks before the attack's battle over at `t`, the map as it stands laid: the other's
    /// turn as it was, and the battle.
    pub(super) fn battle_now(&mut self, t: u32, delayed: Delayed) {
        self.ai = Some(delayed.turn);
        self.player = delayed.player;
        (self.hero, self.index) = (delayed.hero, delayed.index);
        let [memory, screen] = delayed.status;
        self.kingdom.status = memory;
        Arc::make_mut(&mut self.drawn.kingdom).status = screen;
        self.defend_now(t, delayed.attack);
    }
}
