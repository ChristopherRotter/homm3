//! The DEF buttons' press sample (E24 M7 T8b, the user's hand test of kit m7a: the map's dialogs
//! played none): `button_press` 0x456860 plays `button.wav` (`button_sample` 0x694DA4) once as a
//! DEF button goes down: by the mouse's press on it, by the mouse back over the button it holds
//! (0x4563A2), by its key (0x4565E7); a disabled button takes no press, so plays nothing
//! (`crate::input`'s rules, whose [`crate::input::Did::button_sound`] says when).
//!
//! One way for every dialog model: the model keeps its [`Samples`] (a [`crate::message::Open`]
//! keeps its buttons' own), notes each button that went down ([`Samples::did`] for the shared
//! input's, [`Samples::press`] for a model's own button, [`Samples::press_at`] for a press a model
//! takes at its release as a click) and its host takes them ([`Samples::take`]: the WAVs' names,
//! each played once). The battle's boxes, result window and stats dialog go this way too; its panel
//! and options dialog and the shell's windows keep their own (their `Did::button_sound` read where
//! the input runs), at the same [`VOLUME`].

use alloc::string::String;
use alloc::vec::Vec;

use crate::input::{self, Did};
use crate::music::FULL;
use crate::ui::{Dialog, Shown};

/// The press sample's name (`button_sample` 0x694DA4).
pub const SAMPLE: &str = "button.wav";

/// The press sample's own volume, of 127 (E24 M7 T9): its +0x2C, set before each play (`button_press`
/// 0x45688F; the options' boxes' presses the same, 0x5B36C7, 0x46FDE7).
pub const VOLUME: u8 = 0x40;

/// The own volume, of 127, of a sample a dialog of the map plays once, by its WAV's name in any
/// case (E24 M7 T9): the press sample's [`VOLUME`], every other's as its file loads
/// (`wav_object_load` 0x55C3C0: 127; past it only the press, the map's ambient loops and the
/// battle's stacks write a sample's +0x2C).
#[must_use]
pub const fn volume(name: &str) -> u8 {
    if name.eq_ignore_ascii_case(SAMPLE) {
        VOLUME
    } else {
        FULL
    }
}

/// The press samples a dialog's inputs started since its host last took them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Samples {
    started: u32,
}

impl Samples {
    /// A DEF button went down: its press sample.
    pub const fn press(&mut self) {
        self.started = self.started.saturating_add(1);
    }

    /// What the shared input `did`: the press sample of the DEF button it put down, if any.
    pub const fn did(&mut self, did: &Did) {
        if did.button_sound {
            self.press();
        }
    }

    /// A left press at `point` (on the screen) over `dialog` as `shown` draws it, which its model
    /// takes at the release as a click: the press sample when an enabled DEF button is there
    /// ([`input::button_down`]). Whether one was.
    pub fn press_at(&mut self, dialog: &Dialog, shown: &Shown, point: [i32; 2]) -> bool {
        let down = input::button_down(dialog, shown, point).is_some();
        if down {
            self.press();
        }
        down
    }

    /// The samples started since they were last taken, by their WAVs' names ([`SAMPLE`] each),
    /// taken.
    pub fn take(&mut self) -> Vec<String> {
        let started = core::mem::take(&mut self.started);
        (0..started).map(|_| String::from(SAMPLE)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_button_down_is_one_sample_taken_once() {
        let mut samples = Samples::default();
        assert!(samples.take().is_empty());
        samples.press();
        samples.did(&Did {
            button_sound: true,
            ..Did::default()
        });
        samples.did(&Did {
            changed: true,
            clicked: Some(1),
            ..Did::default()
        });
        assert_eq!(samples.take(), [SAMPLE, SAMPLE]);
        assert!(samples.take().is_empty());
    }

    #[test]
    fn the_press_alone_has_a_volume_of_its_own() {
        // E24 M7 T9: 0x40 of 127 (0x45688F), in any case of its name; a hire's, a level-up's and
        // a conversion's samples as loaded.
        assert_eq!((volume(SAMPLE), volume("BUTTON.WAV")), (64, 64));
        for name in ["buildtwn.wav", "nwherolv.wav", "pikeKill.wav", "newday.wav"] {
            assert_eq!(volume(name), 127, "{name}");
        }
    }
}
