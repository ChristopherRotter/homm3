//! The tavern's rumours' parameters (`[params.rumours]`; GAM-RUM-001 to -004; E24 M6 T6c1a,
//! design note `E24-design-m6.md` §6.33): the original's numbers as data (ADR-0006), read by the
//! game's draw (`h3_game`'s rumour). The adventure part holds them beside the calendar: the week
//! redraws the rumour.

use core::num::{NonZeroU8, NonZeroU16};

use h3_kernel::{CanonicalHash, StateHasher};

/// The tavern's rumours' parameters (`[params.rumours]`; GAM-RUM-001 to -004): without them a game
/// has no rumour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RumourParams {
    /// The text rumours' rows, from 1 (the original's `randtvrn.txt`, whose first 256 rows
    /// `rumours_load` 0x4B8410 keeps: 256; GAM-RUM-002).
    pub texts: NonZeroU16,
    /// The weights of a text rumour, a map's rumour and a special one (the original's roll of 1 to
    /// 100 at 0x4C8D48: 32, 33, 35; GAM-RUM-001); their sum from 1.
    pub odds: [u8; 3],
    /// A special rumour's chance in percent of a leader's tries from the game's second day (the
    /// original's roll below 80 in `rumour_pick_special` 0x4CD170: 79; GAM-RUM-003), at most 100.
    pub leader: u8,
    /// A leader's tries, each a statistic drawn (the original's 200).
    pub leader_tries: NonZeroU8,
    /// A Grail's rumour's chance in percent of its direction, else its terrain (the original's
    /// roll up to 50: 50; GAM-RUM-004), at most 100.
    pub direction: u8,
    /// The map's regions in hundredths of its width (columns) and height (rows): a place below the
    /// first lies in the west or the north, above the second in the east or the south (the
    /// original's 0.33 and 0.66 at 0x4CD590: 33, 66; GAM-RUM-004). The first at most the second,
    /// the second at most 100.
    pub regions: [u8; 2],
}

/// The most of a chance in percent.
const PERCENT: u8 = 100;

impl RumourParams {
    /// Why the parameters are invalid, if they are: odds summing to 0, a chance above 100, or
    /// regions out of order or above 100.
    pub(super) fn check(&self) -> Option<&'static str> {
        if self.odds.iter().all(|&w| w == 0) {
            Some("rumours.odds sum to 0")
        } else if self.leader > PERCENT || self.direction > PERCENT {
            Some("a rumours chance is above 100")
        } else if self.regions[0] > self.regions[1] || self.regions[1] > PERCENT {
            Some("rumours.regions are not first <= second <= 100")
        } else {
            None
        }
    }
}

impl CanonicalHash for RumourParams {
    /// The texts' rows, the three weights, the leader's chance and tries, the direction's chance
    /// and the two regions' bounds.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u16(self.texts.get());
        self.odds.iter().for_each(|&w| h.write_u8(w));
        h.write_u8(self.leader);
        h.write_u8(self.leader_tries.get());
        h.write_u8(self.direction);
        self.regions.iter().for_each(|&r| h.write_u8(r));
    }
}
