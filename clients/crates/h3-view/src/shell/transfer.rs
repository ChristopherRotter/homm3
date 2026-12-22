//! A network game's transfer over the loading screen (E24 M8 T7e, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.48; `network_game_send` 0x4CAFD0, `network_game_receive`
//! 0x4CBD40 with the corner progress): the clip `ProgressBar` at the share done and the share in
//! words over it, in the screen's lower right corner (`progress_step` 0x5574B0).
//!
//! On our server the host sends its map's file and a guest receives its first view of the game
//! (`GameSnapshot`), where the original's host sends its saved game to the guests. The clip's
//! frames are the adapter's.

use alloc::format;
use alloc::string::String;

use h3_ui::ui::{Draw, Label};
use serde::Deserialize;

/// The clip's frames by the share done (`progress_step`'s 20.0 at 0x6405C4).
const FRAMES: u64 = 20;

/// The corner window's look (the shell's layout `[transfer]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferLook {
    /// The clip, Smacker of the text's size: `ProgressBar.smk` (the clip table's 63).
    pub clip: String,
    /// The text over it, the window's place its own: (622, 403), 160 × 160 (`progress_place`
    /// 0x557460).
    pub text: Label,
}

/// The two words of a transfer: GENRLTXT 99 (sending), 100 (receiving).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransferTexts {
    /// The host's.
    pub sending: String,
    /// A guest's.
    pub receiving: String,
}

/// A transfer: which way it goes, what is done of it and the whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    /// Whether this machine sends (the host's), else it receives.
    pub sending: bool,
    /// The part done.
    pub done: usize,
    /// The whole.
    pub whole: usize,
}

impl Transfer {
    /// A transfer the way `sending` says, `done` of `whole` done.
    #[must_use]
    pub const fn new(sending: bool, done: usize, whole: usize) -> Self {
        Self {
            sending,
            done,
            whole,
        }
    }

    /// The share done times `n`, its rest and the divisor: all of it without a whole.
    fn share(self, n: u64) -> [u64; 3] {
        let whole = u64::try_from(self.whole).unwrap_or(u64::MAX).max(1);
        let done = if self.whole == 0 {
            whole
        } else {
            u64::try_from(self.done).unwrap_or(u64::MAX).min(whole)
        };
        // (A file and a snapshot are far under u64 / 100.)
        let done = done.saturating_mul(n);
        [done / whole, done % whole, whole]
    }

    /// The clip's frame, from 0: the share times 20 cut to a whole number, which `SmackGoto` takes
    /// as a number from 1 (0 the first too).
    #[must_use]
    pub fn frame(self) -> usize {
        let [n, ..] = self.share(FRAMES);
        usize::try_from(n.saturating_sub(1)).unwrap_or(0)
    }

    /// The share in percent as the original prints it (`"\n%0.0f%%"`: the nearest whole number, a
    /// half to the even one).
    #[must_use]
    pub fn percent(self) -> u64 {
        let [n, rest, whole] = self.share(100);
        let up = match (rest * 2).cmp(&whole) {
            core::cmp::Ordering::Less => false,
            core::cmp::Ordering::Equal => n % 2 == 1,
            core::cmp::Ordering::Greater => true,
        };
        n + u64::from(up)
    }

    /// The text over the clip: its word (`texts`) and the percentage on a line of its own.
    #[must_use]
    pub fn draw(self, look: &TransferLook, texts: &TransferTexts) -> Draw {
        let word = if self.sending {
            &texts.sending
        } else {
            &texts.receiving
        };
        Draw::Label {
            item: look.text.clone(),
            x: look.text.at[0],
            y: look.text.at[1],
            text: format!("{word}\n{}%", self.percent()),
            disabled: false,
        }
    }
}

#[cfg(test)]
mod tests;
