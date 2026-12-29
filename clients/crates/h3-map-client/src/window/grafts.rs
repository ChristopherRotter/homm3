//! How often what the others' turns told is laid out while the view waits. Each time the view's whole record is
//! read again ([`crate::paint::live_turns`]), longer with every turn of the game, and the map's clock stands
//! meanwhile (design-m8 §8.54). A command was told whole; a walk a server steps is told a step at a time
//! (E24's last task, L7; `docs/epics/E24-design-last.md` §9.74), a reading each: so the next one waits
//! [`REST`] times as long as the last took. Of a short record's walk each step shows as it is told; of a long
//! game's several come at once, the map standing for a small part of the time.

/// How many times as long as a reading took the next one waits (*provisional*: a fifth of the time read at most).
const REST: u64 = 4;

/// What was told since the last reading, and when the next may be.
#[derive(Debug, Default)]
pub(super) struct Grafts {
    told: bool,
    from: u64,
}

impl Grafts {
    /// The others' turns told more.
    pub fn told(&mut self) {
        self.told = true;
    }

    /// Whether it is to be read at the host's millisecond `now`.
    pub fn due(&self, now: u64) -> bool {
        self.told && now >= self.from
    }

    /// All of it read at `now`, in `took` ms.
    pub fn laid(&mut self, now: u64, took: u32) {
        (self.told, self.from) = (false, now + REST * u64::from(took));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_reading_waits_by_what_the_last_one_took() {
        let mut grafts = Grafts::default();
        assert!(!grafts.due(1_000));
        grafts.told();
        assert!(grafts.due(1_000));
        grafts.laid(1_000, 0);
        assert!(!grafts.due(1_000));
        grafts.told();
        assert!(grafts.due(1_000));
        // A long record's: told at once, read later.
        grafts.laid(1_200, 200);
        grafts.told();
        assert!(!grafts.due(1_999) && grafts.due(2_000));
    }
}
