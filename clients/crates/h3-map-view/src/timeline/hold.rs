//! What the host closes while a level-up holds the game (E24 M8 T6b3, `docs/epics/E24-design-m8.md`
//! §8.38, *provisional*): the viewer's own hosted level-up the server answered by its default at
//! its time's run-out (`level_up_dialog_proc` 0x4F9780's close with 9999 at the turn's end, the
//! computer's choice `ai_level_up_choice` 0x52BBD0: the dialog closes with that offer, no box),
//! and a network game's wait for another player's level-up after the viewer's battle
//! (`adventure_battle` 0x4AE3DA: `network_wait_dialog` 0x556AB0 run by `network_wait_run`
//! 0x556BA0, GENRLTXT 472 over a creature walking in place, until the defender's message comes:
//! [`WaitBox`]), then the loser's leave.

use alloc::boxed::Box;
use alloc::sync::Arc;

use super::{Boxed, Loop, Told, WAIT_STEP, WaitBox, Waiting};
use crate::levels;

impl Loop {
    /// Whether the host closes the open box at `t`: a hosted level-up the server answered (its
    /// offer then chosen in the dialog, which its OK closes with), or a wait the host ended.
    pub(super) fn host_closes(&mut self, t: u32) -> bool {
        let (Some(boxed), Some(host)) = (&mut self.boxed, &self.host) else {
            return false;
        };
        match &boxed.told {
            Told::Level(leveling) => {
                let key = (
                    leveling.hero.or(self.index).unwrap_or_default(),
                    leveling.open.level,
                );
                let out = host.outs.iter().find(|&&(k, at, _)| k == key && at <= t);
                let Some(&(_, _, offer)) = out else {
                    return false;
                };
                let offers = leveling.open.offers.len();
                levels::choose(&mut boxed.open.message, offer, offers);
                true
            }
            Told::Wait(waiting) => {
                (host.waited.iter()).any(|&(b, at)| b == waiting.battle && at <= t)
            }
            _ => false,
        }
    }

    /// The wait for the defender's level-up after the battle `battle` opened at `t` (its box
    /// `wait`, its creature's first step as it opens), `monster` a draw's to take off after the
    /// loser's leave.
    pub(super) fn open_wait(
        &mut self,
        t: u32,
        (battle, monster): (u32, Option<usize>),
        wait: &WaitBox,
    ) {
        let frame = 1_u32.checked_rem(wait.frames).unwrap_or(0);
        let mut message = (*wait.dialog).clone();
        message.shown.frames.insert(wait.creature, frame);
        let waiting = Waiting {
            battle,
            monster,
            creature: wait.creature,
            frames: wait.frames,
            frame,
            next: t.saturating_add(WAIT_STEP),
        };
        self.open_box(Arc::new(message), Told::Wait(Box::new(waiting)));
    }

    /// The open wait's creature stepped to its next frame when due at `t` (`network_wait_step`
    /// 0x554E10: every 200 ms by the clock, the dialog drawn again and shown).
    pub(super) fn wait_step(&mut self, t: u32) {
        let Some(Boxed {
            told: Told::Wait(waiting),
            open,
            ..
        }) = &mut self.boxed
        else {
            return;
        };
        if t < waiting.next {
            return;
        }
        waiting.frame = (waiting.frame + 1).checked_rem(waiting.frames).unwrap_or(0);
        waiting.next = t.saturating_add(WAIT_STEP);
        open.message
            .shown
            .frames
            .insert(waiting.creature, waiting.frame);
        self.drawn.message = Some(Arc::new(open.message.clone()));
    }

    /// The viewer's hosted level-up `key` (its hero, as [`crate::reach::Hosted::levels`], and its
    /// level) answered by the server's default at `t` with the offer `offer`, at its time's
    /// run-out (E24 M8 T6b3): known to the loop from 0 on, its dialog open then closes with that
    /// offer, no box; the levels after it the host's ([`Loop::add_level`], given with it).
    pub fn level_out(&mut self, t: u32, key: (usize, u8), offer: usize) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).outs.push((key, t, offer));
        }
    }

    /// The host's end of the wait for the defender's level-up after the battle `battle` at `t`
    /// (E24 M8 T6b3): known to the loop from 0 on, its box closes then (at once if it opens
    /// later), the loser's leave after it.
    pub fn wait_end(&mut self, battle: u32, t: u32) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).waited.push((battle, t));
        }
    }

    /// The open level-up's dialog the host is to answer (E24 M8 T6b3: one the server may answer at
    /// its time's run-out), by its hero and level: hosted, not asked of the host, its next levels
    /// not given; none else.
    #[must_use]
    pub fn level_open(&self) -> Option<(usize, u8)> {
        let Some(Boxed {
            told: Told::Level(leveling),
            ..
        }) = &self.boxed
        else {
            return None;
        };
        let (hero, level) = (
            leveling.hero.or(self.index).unwrap_or_default(),
            leveling.open.level,
        );
        let given = self.host.as_ref().and_then(|h| h.leveled(hero, level));
        let open = leveling.open.hosted && self.level_asked.is_none() && given.is_none();
        open.then_some((hero, level))
    }

    /// Whether a battle of the viewer's is under way on the map: from its hand-over to the map's
    /// return, a hidden one's to its result window's close (E24 M8, design-m8 §8.68).
    #[must_use]
    pub const fn fights(&self) -> bool {
        self.switching.is_some()
    }

    /// Whether a hidden battle's question is open over the map (E24 M8 T6c).
    #[must_use]
    pub fn hidden_open(&self) -> bool {
        (self.boxed.as_ref()).is_some_and(|boxed| matches!(boxed.told, Told::Hidden(_)))
    }

    /// The battle whose wait for the defender's level-up shows (E24 M8 T6b3), if one does.
    #[must_use]
    pub fn wait_open(&self) -> Option<u32> {
        match &self.boxed {
            Some(Boxed {
                told: Told::Wait(waiting),
                ..
            }) => Some(waiting.battle),
            _ => None,
        }
    }
}
