//! How far past a change the window looks for the map's next one. The loop's timeline runs on a
//! millisecond at a time until something changes, so a map that stands still costs the whole reach of a
//! look: on another player's turn, whose map may stand still until the host tells more, the window looks
//! a little ahead at a time (E24 L2: a look of ten minutes stood play's loop still for a second, and with it
//! the computers' turns shown). Since E24 L3 all of play does: under a held popup the map stands still on
//! the viewer's own turn too, and the popup came that second late, or not before the button's release.

use super::LOOK_AHEAD_MS;

/// How far it looks past the clock in play.
const WAITS_AHEAD_MS: u32 = 500;

/// How far the window looked last, in play; none: as far as it ever looks.
#[derive(Debug, Default)]
pub(super) struct Looked(Option<u32>);

impl Looked {
    /// How far to look past the change at `t` with the map's clock at `now`, in play (`near`) or in
    /// a record's view.
    pub fn past(&mut self, t: u32, now: u32, near: bool) -> u32 {
        let to = near.then(|| now.max(t).saturating_add(WAITS_AHEAD_MS));
        self.0 = to;
        to.map_or(LOOK_AHEAD_MS, |to| to - t)
    }

    /// Whether to look again with the clock at `now`: nothing came of the last look (`none`) and the
    /// clock nears its end.
    pub fn again(&self, now: u32, none: bool) -> bool {
        let near = |to: u32| now.saturating_add(WAITS_AHEAD_MS / 2) >= to;
        none && self.0.is_some_and(near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_waiting_view_looks_a_little_ahead_at_a_time() {
        let mut looked = Looked::default();
        assert_eq!(looked.past(1_000, 1_200, false), LOOK_AHEAD_MS);
        assert!(!looked.again(500_000, true));
        // Waiting: to half a second past the clock, again once half of it is left.
        assert_eq!(looked.past(1_000, 1_200, true), 700);
        assert!(!looked.again(1_449, true) && looked.again(1_450, true));
        assert!(!looked.again(1_450, false), "a change was found");
        // A change ahead of the clock (a frame shown late or held).
        assert_eq!(looked.past(1_300, 1_200, true), 500);
        // The wait over with the last look's end near: the next look is whole.
        assert!(looked.again(1_600, true));
        assert_eq!(looked.past(1_300, 1_600, false), LOOK_AHEAD_MS);
        assert!(!looked.again(1_600, true));
    }
}
