//! How the loop fares while the view waits through the computers' turns of a game on this machine
//! (E24 L2, `docs/epics/E24-design-last.md` §9.21; "no freeze for loading content"): how long each wait
//! took until a human's turn came, and the longest the loop worked in one stretch meanwhile without
//! asking for input, for the view's report.

/// The waits measured, in nanoseconds of the window's clock.
#[derive(Debug, Default)]
pub(super) struct Thinking {
    /// The wait under way, since when.
    since: Option<u64>,
    /// When the loop last came back from asking for input.
    woke: Option<u64>,
    /// The waits over, the longest and their sum.
    waits: u32,
    longest: u64,
    whole: u64,
    /// The longest stretch.
    stood: u64,
}

impl Thinking {
    /// The loop about to ask for input at `now`, the view waiting (`waits`) or not.
    pub fn asks(&mut self, now: u64, waits: bool) {
        // The stretch that brought the human's turn too: its day laid out.
        if (self.since.is_some() || waits)
            && let Some(woke) = self.woke
        {
            self.stood = self.stood.max(now.saturating_sub(woke));
        }
        match (self.since, waits) {
            (None, true) => self.since = Some(now),
            (Some(since), false) => {
                self.since = None;
                self.waits += 1;
                let took = now.saturating_sub(since);
                self.longest = self.longest.max(took);
                self.whole = self.whole.saturating_add(took);
            }
            _ => {}
        }
    }

    /// The loop back from asking for input at `now`.
    pub fn woke(&mut self, now: u64) {
        self.woke = Some(now);
    }

    /// The loop back from a battle hosted in it at `now`: the wait counts from here.
    pub fn fought(&mut self, now: u64) {
        self.woke = Some(now);
        self.since = self.since.map(|_| now);
    }

    /// The report's line as the view ends at `now`; none without a wait.
    pub fn told(&mut self, now: u64) -> Option<String> {
        self.asks(now, false);
        let ms = |ns: u64| format!("{}.{}", ns / 1_000_000, ns / 100_000 % 10);
        (self.waits > 0).then(|| {
            format!(
                "the computers' turns: {} waited through, {} ms on average, {} at most; the loop at \
                 work without asking for input {} ms at most",
                self.waits,
                ms(self.whole / u64::from(self.waits)),
                ms(self.longest),
                ms(self.stood)
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_s_length_and_the_loop_s_longest_stretch_in_it_are_told() {
        const MS: u64 = 1_000_000;
        let mut thinking = Thinking::default();
        assert_eq!(thinking.told(0), None);
        // Not waiting: the loop's stretches are none of its.
        thinking.woke(0);
        thinking.asks(90 * MS, false);
        thinking.woke(100 * MS);
        thinking.asks(110 * MS, true);
        thinking.woke(120 * MS);
        thinking.asks(135 * MS, true);
        thinking.woke(140 * MS);
        // The own turn come.
        thinking.asks(160 * MS, false);
        thinking.woke(200 * MS);
        thinking.asks(201 * MS, true);
        thinking.woke(210 * MS);
        thinking.asks(221 * MS + MS / 2, false);
        // One whose view is left in it, a battle fought at its start.
        thinking.woke(300 * MS);
        thinking.asks(301 * MS, true);
        thinking.fought(9_000 * MS);
        assert_eq!(
            thinking.told(9_010 * MS).unwrap(),
            "the computers' turns: 3 waited through, 26.8 ms on average, 50.0 at most; the loop at \
             work without asking for input 20.0 ms at most"
        );
    }
}
