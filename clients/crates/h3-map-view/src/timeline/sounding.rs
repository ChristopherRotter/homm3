//! A cast's wait for its spell's sound (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md`
//! §6.58): the original plays a spell's sound (`play_sound_file` 0x59A470) and at a place of its
//! own in each cast waits until it ends (`wait_for_sample` 0x59A4C0 with -1: at most
//! [`TurnArt::wait`] from there, the messages pumped into the input's queue and the tick run, so the
//! cursor follows the mouse and the palettes' clock goes on; nothing drawn, no object stepped):
//! Fly, Water Walk and Disguise with the cost already spent (0x41C788, 0x41C83A, 0x41C66D), Visions
//! after its box and its cost (0x41C5BC), Summon Boat, Scuttle Boat and a landing (Town Portal,
//! Dimension Door) between their dissolve and their end (0x41CD17, 0x41D001, 0x41DC66).
//!
//! The window's focus lost meanwhile stops the sound (`sound_focus_lost` 0x599C40,
//! AIL_stop_sample) and so the wait, which cuts what is left of it (AIL_end_sample) as at the
//! wait's most; lost and regained before the wait, the sound plays on that much later.
//!
//! The sound's length is the host's ([`Cast::sample`]): none without sound (no driver or the
//! effects at volume 0, where the original's `play_sample` 0x59A210 starts none), so the silent
//! recordings wait for nothing.
//!
//! [`TurnArt::wait`]: crate::turn::TurnArt::wait

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::casts::sound;
use crate::live::Cast;

use super::{Action, CURSOR_TYPE, Loop, Unplayable};

/// A spell's sound playing: its name, when it began and when it ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sample {
    name: String,
    from: u32,
    until: u32,
}

/// A wait under way: its beginning and its end at most, the sound it waits for, the actions given
/// meanwhile (the input's queue), what follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sounding {
    from: u32,
    until: u32,
    sample: Option<Sample>,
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
    /// The window's focus lost (`on` false) or regained at `t` ([`crate::reach::Hosted::focus`]).
    pub fn focus(&mut self, t: u32, on: bool) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).focus.push((t, on));
        }
    }

    /// The sound of `cast`'s spell played at `t` (the spell table's +0x4, [`sound`]), its end kept
    /// for the cast's wait when its length is known.
    pub(super) fn spell_sound(&mut self, t: u32, cast: &Cast) {
        let name = sound(&self.rules.cast, cast.spell);
        if let Some((effects, name)) = self.sound.as_mut().zip(name) {
            effects.effect(t, name);
        }
        self.sample = cast.sample.zip(name).map(|(length, name)| Sample {
            name: name.into(),
            from: t,
            until: t.saturating_add(length),
        });
    }

    /// The focus's changes from `from` to `to`, both with them.
    fn focus_changes(&self, from: u32, to: u32) -> impl Iterator<Item = (u32, bool)> {
        let changes = self.host.as_ref().map_or(&[][..], |h| h.focus.as_slice());
        (changes.iter().copied()).filter(move |&(at, _)| from <= at && at <= to)
    }

    /// `sample` as it plays at `t`: as much later as it was held without the focus since it
    /// began, and whether the focus is there.
    fn heard(&self, t: u32, mut sample: Sample) -> (Sample, bool) {
        let mut lost = None;
        for (at, on) in self.focus_changes(sample.from, t) {
            let held = lost.filter(|_| on).map(|from| at.saturating_sub(from));
            sample.until = sample.until.saturating_add(held.unwrap_or(0));
            lost = if on { None } else { Some(at) };
        }
        (sample, lost.is_none())
    }

    /// `wait_for_sample` at `t`, the actions `queued` given before it: `then` once the spell's sound
    /// ended, at once when none plays any more.
    pub(super) fn wait_sample(
        &mut self,
        t: u32,
        queued: Vec<Action>,
        then: Sounded,
    ) -> Result<(), Unplayable> {
        let sample = self.sample.take().map(|sample| self.heard(t, sample));
        let left = match &sample {
            Some((sample, true)) => sample.until.saturating_sub(t).min(self.rules.turn.wait),
            _ => 0,
        };
        let sounding = Sounding {
            from: t,
            until: t.saturating_add(left),
            sample: sample.map(|(sample, _)| sample),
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
        let lost = self.focus_changes(sounding.from, t).any(|(_, on)| !on);
        if t < sounding.until && !lost {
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
        let Sounding {
            sample,
            queued,
            then,
            ..
        } = sounding;
        if let Some(sample) = sample.filter(|s| t < s.until)
            && let Some(effects) = &mut self.sound
        {
            effects.effect_end(t, &sample.name);
        }
        // The view a dissolve's box showed alone ([`super::Dissolve::ended`]) shown whole with what follows.
        self.drawn.dissolve = None;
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
