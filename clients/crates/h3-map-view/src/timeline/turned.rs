//! Whose turn began in a server's game, for the window (E24 M8, `docs/epics/E24-design-m8.md`
//! §8.53; MCL-Q186 (b)): the original calls its player with a window of its own
//! (`network_turn_window` 0x419C80: its window raised, the music faded, sysmsg.wav, GENRLTXT 14's
//! box, all again every 15 s). By the user's word no box and no window raised at a turn's start: the
//! tone, and the window's button in the task bar flashing while the window lacks the focus, which
//! the window does by [`Loop::turned`].

use super::Loop;

impl Loop {
    /// The last turn begun in a server's view: its start's millisecond and whether it is the
    /// viewer's own (from its boxes on, where it opens with some; from 0 where the view opens in
    /// it); none in any other view.
    #[must_use]
    pub const fn turned(&self) -> Option<(u32, bool)> {
        self.turned
    }

    /// The viewer's own turn begins at `t` after another player's in a server's view: its tone
    /// (`network_turn_window` 0x419D04, sysmsg.wav), whatever its start shows first: once, before
    /// the others' walks shown again where the turn begins with them (E24 M8 T11). Nothing in
    /// another view.
    pub(super) fn own_begins(&mut self, t: u32) {
        if !matches!(self.turned, Some((_, false))) {
            return;
        }
        self.turned = Some((t, true));
        if let Some(sound) = &mut self.sound {
            sound.always(t, &self.rules.clock.system);
        }
    }
}
