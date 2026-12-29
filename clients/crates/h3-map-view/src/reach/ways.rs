//! The host's ways to tiles past today's reach (E24 M8, MCL-Q88 (a), MCL-Q37 (a)'s days;
//! `docs/epics/E24-design-m8.md` §8.62): what the engine answers for the selected hero and one tile
//! (`GameQuery::Route`, ADV-MOV-012: the original's mouse search), asked where the mouse rests and
//! where a hero's destination is, and told the loop at the millisecond it came. A server's answer
//! comes later than its question, so each is known from its own millisecond on: what the screen
//! showed before stays what a run again shows ([`crate::replay::Replay`], the window's check).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::game::Route;

use super::{Stand, tile};
use crate::live::Arrow;
use crate::timeline::{self, GREEN};

/// A hero's way to a tile, as a click there shows it (`make_hero_path` 0x418DD0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// Its arrows, in order from the hero's tile: a step today green, a later day's its red twin
    /// ([`GREEN`] more), the last the cross.
    pub arrows: Vec<Arrow>,
    /// The day its last step falls on, 0 today (the cursor's days, 0x40E98F).
    pub days: u32,
}

impl Way {
    /// The way of `route` (the engine's answer), its arrows by the walk's table `table`
    /// (`path_arrow_frames`, [`timeline::arrows`]); none for a route that does not read.
    #[must_use]
    pub fn of(route: &Route, table: &[u8]) -> Option<Self> {
        let tiles = route
            .tiles()?
            .into_iter()
            .map(tile)
            .collect::<Option<Vec<_>>>()?;
        let mut arrows = timeline::arrows(table, tile(route.origin)?, &tiles)?;
        for (arrow, &day) in arrows.iter_mut().zip(&route.days) {
            if day > 0 {
                arrow.arrow += GREEN;
            }
        }
        let days = *route.days.last()?;
        Some(Self { arrows, days })
    }
}

/// A way asked of the host ([`crate::timeline::Loop::way_asked`]): the millisecond, the selected
/// hero's stand and the tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayAsked {
    /// The question's millisecond.
    pub at: u32,
    /// The hero's stand.
    pub stand: Stand,
    /// The tile.
    pub to: Pos,
}

/// A way the host gave: from its millisecond on ([`WayAsked::at`] the answer's here), none where the
/// hero's search does not reach the tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WayGiven {
    /// The question, its millisecond the answer's.
    pub asked: WayAsked,
    /// The way.
    pub way: Option<Arc<Way>>,
}

/// The most ways a running loop keeps: past it the oldest half goes, which are asked again if the
/// mouse comes back.
const KEPT: usize = 512;

/// The ways given so far, by their milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ways(Vec<WayGiven>);

impl Ways {
    /// `given` told; the oldest forgotten past [`KEPT`].
    pub fn give(&mut self, given: WayGiven) {
        if self.0.len() >= KEPT {
            self.0.drain(..KEPT / 2);
        }
        let place = self.0.partition_point(|w| w.asked.at <= given.asked.at);
        self.0.insert(place, given);
    }

    /// The way to `to` from `stand` known at `now`: none not given yet, else what was. One of another
    /// stand told in the same millisecond is passed over: a window's close asks before its answer and
    /// after it, and the two unsaid one another for ever (E24 M7's join: the view hung).
    #[must_use]
    pub fn known(&self, now: u32, stand: Stand, to: Pos) -> Option<Option<&Arc<Way>>> {
        let until = self.0.partition_point(|w| w.asked.at <= now);
        self.0[..until]
            .iter()
            .rev()
            .take_while(|w| w.asked.stand == stand || w.asked.at == now)
            .find(|w| (w.asked.stand, w.asked.to) == (stand, to))
            .map(|w| w.way.as_ref())
    }

    /// Whether one came at `now`.
    #[must_use]
    pub fn came(&self, now: u32) -> bool {
        self.0.binary_search_by_key(&now, |w| w.asked.at).is_ok()
    }
}

impl From<Vec<WayGiven>> for Ways {
    fn from(mut given: Vec<WayGiven>) -> Self {
        given.sort_by_key(|w| w.asked.at);
        Self(given)
    }
}

#[cfg(test)]
mod tests;
