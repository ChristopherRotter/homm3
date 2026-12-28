//! The clip of a hidden battle's result window over the map (E24 M8, `docs/epics/E24-design-m8.md`
//! §8.54; `MCL-STUB-41` lifted): as the shown battle's (`h3_view::clip`: which clip, which of its
//! frames when; `battle_result_dialog` 0x4702D0 plays it over the map alike), from the window's
//! opening to its close, the map standing still under it. The clips have no sound of their own:
//! the window's tune is theirs.

use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;

use h3_render::Bugs;
use h3_ui::ui;
use h3_view::clip::{self, Part, Timing};

use super::Loop;

/// A result window's clip ([`super::HiddenResult::clip`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultClip {
    /// The clip played first: its file's name and its timing.
    pub start: (String, Timing),
    /// The one that takes over from it and circles, if any.
    pub looped: Option<(String, Timing)>,
    /// Its slot's top-left corner on the screen.
    pub at: [i32; 2],
}

/// The frame of a result window's clip on the screen (`Draw::clip`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipFrame {
    /// The clip.
    pub clip: Arc<ResultClip>,
    /// Which of its two files.
    pub part: Part,
    /// The file's frame.
    pub frame: usize,
}

/// The name of the picture that frame `frame` of the clip's file `file` is in the viewer's batch.
#[must_use]
pub fn picture(file: &str, frame: usize) -> String {
    format!("{file}#{frame}")
}

impl ClipFrame {
    /// The file the frame is of.
    #[must_use]
    pub fn file(&self) -> &str {
        match (self.part, &self.clip.looped) {
            (Part::Loop, Some((file, _))) => file,
            _ => &self.clip.start.0,
        }
    }

    /// Its drawing: the frame's [`picture`] in the slot.
    #[must_use]
    pub fn draw(&self) -> ui::Draw {
        ui::Draw::Picture {
            picture: picture(self.file(), self.frame),
            x: self.clip.at[0],
            y: self.clip.at[1],
            player: None,
            size: None,
        }
    }
}

impl ResultClip {
    /// The frame on the screen `since` ms after the window opened in the profile `bugs`
    /// (CLT-Q31); none of a clip without frames.
    fn shown(&self, since: u32, bugs: Bugs) -> Option<(Part, usize)> {
        let looped = self.looped.as_ref().map(|(_, timing)| *timing);
        clip::shown(since, self.start.1, looped, bugs)
    }
}

impl Loop {
    /// The window whose clip is `clip` opened at `t`: its first frame in that millisecond.
    pub(super) fn clip_open(&mut self, t: u32, clip: Option<Arc<ResultClip>>) {
        self.clip = clip.map(|clip| (t, clip));
        self.clip_step(t);
    }

    /// The clip's frame at `t`, if a clip plays.
    pub(super) fn clip_step(&mut self, t: u32) {
        let Some((opened, clip)) = &self.clip else {
            return;
        };
        let shown = clip.shown(t.saturating_sub(*opened), self.rules.bugs);
        if self.drawn.clip.as_ref().map(|c| (c.part, c.frame)) != shown {
            self.drawn.clip = shown.map(|(part, frame)| ClipFrame {
                clip: Arc::clone(clip),
                part,
                frame,
            });
        }
    }

    /// The clip ended with its window.
    pub(super) fn clip_close(&mut self) {
        self.clip = None;
        self.drawn.clip = None;
    }
}
