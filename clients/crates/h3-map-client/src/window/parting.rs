//! Escape over play's map (the lead's word of 2026-12-29 on the soak's finding: in play the key does
//! what the original's does; `docs/epics/E24-design-last.md` §9.77). The viewers' quit key ended play
//! there at once, unsaved.
//!
//! The original (`adventure_key_down` 0x408C40, its scan code 1's case 0x40943A) asks: GENRLTXT 70 in a
//! box of style 2, on any player's turn, the videos paused meanwhile; its OK (0x7805) ends play to the
//! main menu (`screen_request` 0x6976D8 = 108), its Cancel goes on. Nothing is saved, nor offered to be.
//! In a battle the key does nothing (`battle_buttons`' switch 0x4758FB has no case for it) but stop Auto
//! Combat as any key: [`crate::battles`] takes the viewers' quit off its keys. The window's close button
//! ends the program as before, and a record's or a still's viewer its view.
//!
//! The question is the viewer's own: what the session keeps while it is open (his turn, an attack on
//! him) closes it with its Cancel, as any box he opened (MCL-Q104 (b), the user's), and so does his
//! turn's time run out. In a server's game its OK keeps the seat for the grace, as the closed window
//! does: MCL-Q149 (a), the user's, names the quit key so, where the options' Main Menu gives the seat
//! up (`MCL-Q548`).

use h3_map_view::finds::Told;
use h3_ui::message::YES;
use h3_ui::text::Args;

use super::unseen::kept;
use crate::leaving::View;

/// The question's text (GENRLTXT 70, the main menu's Quit's too).
const TEXT: &str = "shell.main-menu.quit";

/// The question open: its box's place among the host's.
#[derive(Debug, Default)]
pub(crate) struct Parting(Option<usize>);

/// How the question was answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Play goes on.
    Stays,
    /// Play ends.
    Parts,
}

impl Parting {
    /// Asked at the map's `t`, once until it is answered: whether its box was told now.
    ///
    /// # Errors
    /// The box does not lay out.
    pub(crate) fn ask(&mut self, view: View<'_, '_>, t: u32) -> Result<bool, String> {
        if self.0.is_some() {
            return Ok(false);
        }
        let text = (view.0.assets().tables.texts).text(TEXT, &Args::new());
        let pictures = Vec::new();
        let dialog = view.0.asked_box(&Told { text, pictures })?;
        let (_, replay, start) = view;
        let said = replay.ask_box(t, dialog);
        self.0 = Some(kept(start, said));
        Ok(true)
    }

    /// Its answer at or before the map's `t`, once: `closed` gives a host's box's close, its
    /// millisecond and its button (`Replay::box_closed`).
    pub(crate) fn answered(
        &mut self,
        closed: impl Fn(usize) -> Option<(u32, u16)>,
    ) -> Option<(u32, Answer)> {
        let (at, id) = closed(self.0?)?;
        self.0 = None;
        let answer = if id == YES {
            Answer::Parts
        } else {
            Answer::Stays
        };
        Some((at, answer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quit_question_is_asked_once_and_its_ok_alone_ends_play() {
        assert_eq!(Parting::default().answered(|_| Some((5, YES))), None);
        let mut open = Parting(Some(2));
        assert_eq!(open.answered(|_| None), None);
        let closed = |k: usize| (k == 2).then_some((70, YES));
        assert_eq!(open.answered(closed), Some((70, Answer::Parts)));
        assert_eq!(open.answered(closed), None);
        let mut open = Parting(Some(0));
        let cancelled = open.answered(|_| Some((9, h3_ui::message::NO)));
        assert_eq!(cancelled, Some((9, Answer::Stays)));
    }
}
