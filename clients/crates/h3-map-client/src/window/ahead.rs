//! How far past a change the window looks for the map's next one. The loop's timeline runs on a
//! millisecond at a time until something changes, so a map that stands still costs the whole reach of a
//! look. It stands still on another player's turn until the host tells more (E24 L2: a look of ten
//! minutes stood play's loop still for a second, and with it the computers' turns shown), and while a
//! button is held on the minimap (E24 L11: every move of the drag looked ten minutes ahead, a fifth of
//! a second each, design-last §9.117). So the window looks a little ahead at a time; the whole way with
//! its clock held, whose next change a key may show.

use h3_ui::clock::Clock;

/// How far past a change the window looks for the next one with its clock held.
const LOOK_AHEAD_MS: u32 = 600_000;

/// How far it looks past the running clock, in its adapter's time.
const AHEAD_MS: u32 = 500;

/// How far the window looked last with its clock running, and how far past the clock that was; none:
/// as far as it ever looks.
#[derive(Debug, Default)]
pub(crate) struct Looked(Option<(u32, u32)>);

/// How many times its adapter's `clock` runs; none, held.
pub fn running(clock: &Clock) -> Option<u32> {
    (!clock.paused()).then(|| clock.rate())
}

impl Looked {
    /// How far to look past the change at `t` with the map's clock at `now`, its `rate` as
    /// [`running`] gives it.
    pub fn past(&mut self, t: u32, now: u32, rate: Option<u32>) -> u32 {
        self.0 = rate.map(|rate| {
            let ahead = AHEAD_MS.saturating_mul(rate);
            (now.max(t).saturating_add(ahead), ahead)
        });
        self.0.map_or(LOOK_AHEAD_MS, |(to, _)| to - t)
    }

    /// Whether to look again with the clock at `now`: nothing came of the last look (`none`) and the
    /// clock nears its end.
    pub fn again(&self, now: u32, none: bool) -> bool {
        let near = |(to, ahead): (u32, u32)| now.saturating_add(ahead / 2) >= to;
        none && self.0.is_some_and(near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_clock_s_window_looks_a_little_ahead_at_a_time() {
        let mut looked = Looked::default();
        assert!(!looked.again(500_000, true));
        // To half a second past the clock, again once half of it is left.
        assert_eq!(looked.past(1_000, 1_200, Some(1)), 700);
        assert!(!looked.again(1_449, true) && looked.again(1_450, true));
        assert!(!looked.again(1_450, false), "a change was found");
        // A change ahead of the clock (a frame shown late or held).
        assert_eq!(looked.past(1_300, 1_200, Some(1)), 500);
        // A clock four times as fast: four times as far.
        assert_eq!(looked.past(1_000, 1_200, Some(4)), 2_200);
        assert!(!looked.again(2_199, true) && looked.again(2_200, true));
        // Held: the whole way, once.
        assert_eq!(looked.past(1_300, 1_600, None), LOOK_AHEAD_MS);
        assert!(!looked.again(1_600, true));
    }
}
