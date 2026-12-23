//! The screen chat through a battle hosted over the map (E24 M8, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.55): the original's battle draws the adventure map's own chat
//! (`screen_chat` 0x69D7B0) over its battlefield at each redraw (0x473290: `chat_draw` 0x553D00
//! with 1 and 20), its lines living as on the map: 20 s from their first draw, a player's next
//! ones 10 s more ([`crate::clock::Chat`]). The map's lines go into the battle with it, and what the battle
//! leaves goes on over the map; the map's clock stands still meanwhile, so the chat's goes on from
//! the hand-over's millisecond through the battle and back ([`BattleChat::left`]). In it: the
//! other players' lines and the viewer's own, the system's, and the viewer's side's clock where
//! the server limits the battle.

use alloc::string::String;
use alloc::vec::Vec;

use crate::clock::{Chat, ChatLine, ClockArt, Said, Voice};

/// The chat through a battle.
#[derive(Debug, Clone)]
pub struct BattleChat {
    chat: Chat,
    art: ClockArt,
    /// Each of [`Voice::ALL`]'s samples' lengths, ms (none: no sound).
    lengths: [Option<u32>; 4],
    /// The end of the chat's last sample.
    sample: Option<i64>,
    /// Drawn once.
    drawn: bool,
}

impl BattleChat {
    /// The chat with the map's `lines` as the battle takes it, by the clock's numbers `art` and the
    /// samples' `lengths` ([`Voice::ALL`]'s).
    #[must_use]
    pub fn new(art: &ClockArt, lines: &[ChatLine], lengths: [Option<u32>; 4]) -> Self {
        Self {
            chat: Chat::of(lines),
            art: art.clone(),
            lengths,
            sample: None,
            drawn: false,
        }
    }

    /// The chat over a window that shows its lines at their next change alone (the exchange
    /// screen's, `swap_manager_proc` 0x5B06C1: `chat_draw` only once a line came or the oldest's
    /// time is over; E24 M6 T9, design-m6 §6.61).
    #[must_use]
    pub const fn quiet(mut self) -> Self {
        self.drawn = true;
        self
    }

    /// `said` added at `t`, first drawn at the next draw: its sound's file to play, none while the
    /// chat's last sample still plays (`sample_query` 0x59A030 with 4) or where it has none.
    pub fn say(&mut self, t: i64, said: Said) -> Option<String> {
        let voice = said.voice();
        self.chat.add(said, self.art.entries);
        let length =
            (Voice::ALL.iter().zip(self.lengths)).find_map(|(v, n)| n.filter(|_| *v == voice))?;
        if self.sample.is_some_and(|end| t < end) {
            return None;
        }
        self.sample = Some(t.saturating_add(i64::from(length)));
        Some(String::from(self.art.file(voice)))
    }

    /// A draw at `t`: whether the lines shown changed (the first draw's always).
    pub fn draw(&mut self, t: i64) -> bool {
        let changed = self.chat.draw(t, self.art.life, self.art.more);
        !core::mem::replace(&mut self.drawn, true) || changed
    }

    /// What its lines say, oldest first.
    #[must_use]
    pub fn shown(&self) -> Vec<Said> {
        self.chat.shown()
    }

    /// The lines the battle leaves the map after `ms`, by the map's clock, which stood still.
    #[must_use]
    pub fn left(&self, ms: i64) -> Vec<ChatLine> {
        let mut lines = self.chat.lines();
        for drawn in lines.iter_mut().filter_map(|l| l.drawn.as_mut()) {
            *drawn = drawn.saturating_sub(ms);
        }
        lines
    }
}

/// The text a window's chat item shows of `lines`, oldest first (`chat_text_build` 0x553EE0): the
/// newest whose wrapped lines, by `count` (`text_line_count` in the item's font and width), sum to
/// `most` at most, joined by line breaks (E24 M6 T9).
#[must_use]
pub fn built(lines: &[String], count: impl Fn(&str) -> i64, most: i64) -> String {
    let mut left = most;
    let fits = (lines.iter().rev())
        .take_while(|line| {
            left = left.saturating_sub(count(line));
            left >= 0
        })
        .count();
    lines[lines.len() - fits..].join("\n")
}

#[cfg(test)]
mod tests;
