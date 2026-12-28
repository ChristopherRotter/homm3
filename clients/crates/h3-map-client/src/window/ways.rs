//! The selected hero's way past today's reach asked of the game (E24 M8;
//! `docs/epics/E24-design-m8.md` §8.62): the tile the timeline wants
//! (`h3_map_view::timeline::Loop::way_asked`: a click's, a hero's destination, the mouse's) as the
//! engine's `GameQuery::Route`. A hot seat answers at once, in the question's millisecond. A
//! server's answer is not waited for: one question is out at a time, the next the tile wanted by
//! then, and the way is known from the millisecond it came.

use std::sync::Arc;

use h3_map_view::reach::{Way, WayAsked, WayGiven};
use h3_protocol::wire::game::{Pos as WirePos, Route};

/// The least time between two questions to a server, ms: the mouse crossing a map of far tiles
/// leaves the client's pace (`h3_view::remote::Pace`: ten messages a second) to its commands.
const APART: u64 = 200;

/// The question out to a server.
#[derive(Debug, Default)]
pub(super) struct Routing {
    out: Option<WayAsked>,
    /// The host's clock as the last one went out.
    sent: Option<u64>,
}

/// What a pass came to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Pass {
    /// A way for the timeline.
    Given(WayGiven),
    /// A question out, or one to come: asked again soon.
    Waits,
    /// Nothing asked.
    Quiet,
}

/// The game's answer to a hero's way to a tile (`super::Session::route`): none not come yet, none
/// inside where the hero's search does not reach it.
type Answer = Result<Option<Option<Route>>, String>;

impl Routing {
    /// One pass of the window: the way `wanted` asked by `ask`, at the map's `t` and the host's
    /// `host`. `ids` the view's heroes, `table` the walk's arrows.
    ///
    /// # Errors
    /// The question's; a route that does not read.
    pub(super) fn pass(
        &mut self,
        wanted: Option<WayAsked>,
        (ids, table): (&[(u16, usize)], &[u8]),
        (t, host): (u32, u64),
        ask: impl FnOnce(u16, WirePos) -> Answer,
    ) -> Result<Pass, String> {
        // A command since changed what the one out asks about; the seat forgot it.
        (self.out).take_if(|out| wanted.is_some_and(|w| w.stand != out.stand));
        let Some(asked) = self.out.or(wanted) else {
            return Ok(Pass::Quiet);
        };
        let soon = |at: u64| host.saturating_sub(at) < APART;
        if self.out.is_none() && self.sent.is_some_and(soon) {
            return Ok(Pass::Waits);
        }
        let to = WirePos {
            x: u16::from(asked.to.x),
            y: u16::from(asked.to.y),
            level: asked.to.z,
        };
        let hero = ids.iter().find(|&&(_, i)| i == asked.stand.hero);
        let route = hero.map_or(Ok(Some(None)), |&(id, _)| ask(id, to))?;
        let Some(route) = route else {
            if self.out.replace(asked).is_none() {
                self.sent = Some(host);
            }
            return Ok(Pass::Waits);
        };
        let late = self.out.take().is_some();
        let at = if late { asked.at.max(t) } else { asked.at };
        let way = route.map(|r| {
            Way::of(&r, table)
                .map(Arc::new)
                .ok_or_else(|| format!("{t} ms: the engine's way to {to:?} does not read: {r:?}"))
        });
        Ok(Pass::Given(WayGiven {
            // Nothing the timeline is given changes its first frame.
            asked: WayAsked {
                at: at.max(1),
                ..asked
            },
            way: way.transpose()?,
        }))
    }
}

#[cfg(test)]
mod tests;
