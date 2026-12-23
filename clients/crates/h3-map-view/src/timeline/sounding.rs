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
//! A hot seat's cover's sound is waited for by the same call after its box's OK (0x4CA999), so its
//! waits stand on the same [`Sample`] ([`super::hand`], [`super::defend`]).
//!
//! A program that waits for no sound ([`Hosted::runs_on`]: the player's setting) is given no length,
//! so nothing waits, and no wait's end cuts what still plays.
//!
//! [`TurnArt::wait`]: crate::turn::TurnArt::wait
//! [`Hosted::runs_on`]: crate::reach::Hosted::runs_on

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::casts::sound;
use crate::live::Cast;

use super::{Action, CURSOR_TYPE, Loop, Unplayable};

/// A sound playing that a wait stands on (a spell's, a cover's): its name, when it began and when
/// it ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sample {
    name: String,
    from: u32,
    until: u32,
}

impl Sample {
    /// The sound `name` of `length` begun at `from`.
    pub(super) const fn begun(name: String, from: u32, length: u32) -> Self {
        Self {
            name,
            from,
            until: from.saturating_add(length),
        }
    }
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
        self.sample = (cast.sample.zip(name))
            .map(|(length, name)| Sample::begun(String::from(name), t, length));
    }

    /// How long a hot seat's cover's sound is heard in play from `t` on, ms ([`Hosted::covers`]):
    /// none where it is not (muted, no device, the effects' volume 0) or the program waits for no
    /// sound.
    ///
    /// [`Hosted::covers`]: crate::reach::Hosted::covers
    pub fn cover_heard(&mut self, t: u32, length: Option<u32>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).covers.push((t, length));
    }

    /// The cover's sound begun at `from` as a wait at `t` stands on it: the length the host last
    /// told, else the seat's ([`super::HandOver::sample`]: a recording's).
    pub(super) fn cover_sample(&self, from: u32, t: u32) -> Option<Sample> {
        let told = self.host.as_ref().and_then(|h| {
            let mut told = h.covers.iter().rev();
            told.find(|(at, _)| *at <= t).map(|&(_, length)| length)
        });
        let length = told.unwrap_or_else(|| self.seat.as_ref().and_then(|s| s.sample))?;
        Some(Sample::begun(self.rules.turn.cover.clone(), from, length))
    }

    /// The end of `wait_for_sample` begun at `t` on `sample`: the sound's, at most
    /// [`crate::turn::TurnArt::wait`] from now; now with none, or the focus lost.
    pub(super) fn sample_until(&self, t: u32, sample: Option<&Sample>) -> u32 {
        let left = match sample.map(|sample| self.heard(t, sample.clone())) {
            Some((sample, true)) => sample.until.saturating_sub(t).min(self.rules.turn.wait),
            _ => 0,
        };
        t.saturating_add(left)
    }

    /// Whether a wait from `from` is over at `t`: its end `until` come, or the sound stopped by the
    /// focus's loss since.
    pub(super) fn wait_over(&self, t: u32, (from, until): (u32, u32)) -> bool {
        t >= until || self.focus_changes(from, t).any(|(_, on)| !on)
    }

    /// What is left of the cover's sound at a wait's end at `t` cut (AIL_end_sample); it plays on
    /// in a program that waits for none.
    pub(super) fn cover_over(&mut self, t: u32) {
        let runs_on = self.host.as_ref().is_some_and(|h| h.runs_on);
        if let Some(sound) = self.sound.as_mut().filter(|_| !runs_on) {
            sound.cover_end(t);
        }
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
        let until = self.sample_until(t, self.sample.as_ref());
        let sample = self.sample.take().map(|sample| self.heard(t, sample).0);
        let sounding = Sounding {
            from: t,
            until,
            sample,
            queued,
            then,
        };
        if until == t {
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
        if self.wait_over(t, (sounding.from, sounding.until)) {
            self.sounded(t, sounding)?;
        } else {
            self.sounding = Some(sounding);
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
