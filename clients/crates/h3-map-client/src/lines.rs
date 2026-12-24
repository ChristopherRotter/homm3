//! The chat's lines on their way to the server (E24 M8, the second look of 2026-12-23,
//! `docs/epics/E24-design-m8.md` §8.29, *provisional*): each kept until the server takes it, in the
//! order typed, whichever screen it was typed on (the setup's, the map's, a battle's), so that none
//! is lost unseen. The server passes on so many at once and so many a second after them
//! (`h3-server`'s `[limits] lines_burst` and `lines_per_second`, 10 and 3 by default) and refuses
//! the rest; the client stays under that ([`BURST`], [`EVERY`]): the network may bring its lines
//! closer together than they went.

use std::collections::VecDeque;
use std::time::Duration;

use crate::remote::Sent;

/// The lines said at once after a rest.
const BURST: u32 = 8;

/// The time between two lines once the burst is spent.
const EVERY: Duration = Duration::from_millis(500);

/// A line and the player (or slot) it is whispered to; none: everyone.
pub(crate) type Line = (Option<u8>, String);

/// The lines waiting, and how many the server takes now.
#[derive(Debug)]
pub(crate) struct Lines {
    waiting: VecDeque<Line>,
    /// When a whole burst may be said again.
    rested: Sent,
}

impl Lines {
    pub(crate) fn new() -> Self {
        Self {
            waiting: VecDeque::new(),
            rested: Sent::now(),
        }
    }

    /// `line` behind those waiting.
    pub(crate) fn say(&mut self, line: Line) {
        self.waiting.push_back(line);
    }

    /// `lines`, given out before and not sent, in their order before those waiting.
    pub(crate) fn again(&mut self, lines: Vec<Line>) {
        for line in lines.into_iter().rev() {
            self.waiting.push_front(line);
        }
    }

    /// The next line the server takes at `now`.
    pub(crate) fn go(&mut self, now: Sent) -> Option<Line> {
        let rested = self.rested.max(now) + EVERY;
        if rested.duration_since(now) > EVERY * BURST {
            return None;
        }
        let line = self.waiting.pop_front()?;
        self.rested = rested;
        Some(line)
    }

    /// Whether any waits.
    pub(crate) fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Those waiting dropped (whoever said them left); what went still counts.
    pub(crate) fn clear(&mut self) {
        self.waiting.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_go_in_their_order_a_burst_then_two_a_second() {
        let mut lines = Lines::new();
        let start = Sent::now();
        let mut went = Vec::new();
        for k in 0..12 {
            lines.say((None, k.to_string()));
        }
        for ms in (0..=2_500).step_by(20) {
            while let Some((_, text)) = lines.go(start + Duration::from_millis(ms)) {
                went.push((ms, text));
            }
        }
        let at: Vec<u64> = went.iter().map(|(ms, _)| *ms).collect();
        assert_eq!(at[..8], [0; 8]);
        assert_eq!(at[8..], [500, 1_000, 1_500, 2_000]);
        let texts: Vec<&str> = went.iter().map(|(_, text)| text.as_str()).collect();
        assert_eq!(
            texts,
            ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]
        );
        assert!(!lines.waits());
        // What came back unsent goes first again.
        lines.say((None, "last".to_owned()));
        lines.again(vec![(Some(1), "a".to_owned()), (None, "b".to_owned())]);
        assert_eq!(
            [1, 2, 3].map(|_| lines.go(start + Duration::from_secs(60)).unwrap().1),
            ["a", "b", "last"]
        );
        lines.say((None, "left".to_owned()));
        lines.clear();
        assert!(!lines.waits() && lines.go(start + Duration::from_secs(90)).is_none());
    }
}
