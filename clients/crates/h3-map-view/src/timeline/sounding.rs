//! A cast's wait for its spell's sound (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md`
//! §6.58): the original plays a spell's sound (`play_sound_file` 0x59A470) and at a place of its
//! own in each cast waits until it ends (`wait_for_sample` 0x59A4C0 with -1: at most
//! [`TurnArt::wait`] from there, the messages pumped into the input's queue and the tick run, so the
//! cursor follows the mouse and the palettes' clock goes on; nothing drawn, no object stepped):
//! Fly, Water Walk and Disguise with the cost already spent (0x41C788, 0x41C83A, 0x41C66D), Visions
//! after its box and its cost (0x41C5BC), Summon Boat, Scuttle Boat and a landing (Town Portal,
//! Dimension Door) between their dissolve and their end (0x41CD17, 0x41D001, 0x41DC66).
//!
//! The sound's length is the host's ([`Cast::sample`]): none without sound (no driver or the
//! effects at volume 0, where the original's `play_sample` 0x59A210 starts none), so the silent
//! recordings wait for nothing.
//!
//! [`TurnArt::wait`]: crate::turn::TurnArt::wait

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::casts::sound;
use crate::live::Cast;

use super::{Action, CURSOR_TYPE, Loop, Unplayable};

/// A wait under way: its end, the actions given meanwhile (the input's queue), what follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sounding {
    until: u32,
    queued: Vec<Action>,
    then: Sounded,
}

/// What follows a spell's sound's wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Sounded {
    /// Fly's, Water Walk's and Disguise's end ([`Loop::cast_level`]).
    Level,
    /// A cast's box's ([`Loop::cast_closed`]: Visions' alone has a sound).
    Told,
    /// Summon Boat's ([`Loop::cast_end`]).
    Summoned(Box<Cast>),
    /// Scuttle Boat's ([`Loop::scuttled`]).
    Scuttled(Box<Cast>),
    /// A landing's ([`Loop::relocated`]).
    Relocated(Box<Cast>),
}

impl Loop {
    /// The sound of `cast`'s spell played at `t` (the spell table's +0x4, [`sound`]), its end kept
    /// for the cast's wait when its length is known.
    pub(super) fn spell_sound(&mut self, t: u32, cast: &Cast) {
        if let Some(effects) = &mut self.sound
            && let Some(name) = sound(&self.rules.cast, cast.spell)
        {
            effects.effect(t, name);
        }
        self.sample_end = cast.sample.map(|length| t.saturating_add(length));
    }

    /// `wait_for_sample` at `t`, the actions `queued` given before it: `then` once the spell's sound
    /// ended, at once when none plays any more.
    pub(super) fn wait_sample(
        &mut self,
        t: u32,
        queued: Vec<Action>,
        then: Sounded,
    ) -> Result<(), Unplayable> {
        let end = self.sample_end.take().unwrap_or(t);
        let left = end.saturating_sub(t).min(self.rules.turn.wait);
        let sounding = Sounding {
            until: t.saturating_add(left),
            queued,
            then,
        };
        if left == 0 {
            return self.sounded(t, sounding);
        }
        self.sounding = Some(sounding);
        Ok(())
    }

    /// A wait's turn at `t`: whether one held the loop's (its end runs what follows it instead).
    pub(super) fn sounding(&mut self, t: u32) -> Result<bool, Unplayable> {
        let Some(sounding) = self.sounding.take() else {
            return Ok(false);
        };
        if t < sounding.until {
            self.sounding = Some(sounding);
        } else {
            self.sounded(t, sounding)?;
        }
        Ok(true)
    }

    /// An action given during a wait: the mouse's point read at once, the message kept for its
    /// end. Whether it was.
    pub(super) fn sounding_input(&mut self, action: Action) -> bool {
        let Some(sounding) = &mut self.sounding else {
            return false;
        };
        self.pointer = action.point().unwrap_or(self.pointer);
        sounding.queued.push(action);
        true
    }

    /// What follows a wait ended at `t`, then the actions given meanwhile and the idle message.
    fn sounded(&mut self, t: u32, sounding: Sounding) -> Result<(), Unplayable> {
        let Sounding { queued, then, .. } = sounding;
        match then {
            Sounded::Level => {
                self.choose(t, true);
                // Where the mouse manager last drew it (recorded: `cast-fly`'s arrow at 300 where
                // the poll left it, not at the click's point).
                [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, self.rules.arrow];
                self.resume(t, queued)
            }
            Sounded::Told => {
                self.choose(t, true);
                self.resume(t, queued)
            }
            Sounded::Summoned(cast) => self.cast_end(t, &cast, queued),
            Sounded::Scuttled(cast) => self.scuttled(t, &cast, queued),
            Sounded::Relocated(cast) => self.relocated(t, &cast, queued),
        }
    }
}
