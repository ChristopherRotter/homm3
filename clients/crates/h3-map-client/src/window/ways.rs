//! The selected hero's ways asked of the game (E24 M8; `docs/epics/E24-design-m8.md` §8.62, §8.70):
//! where the timeline wants them (`h3_map_view::timeline::Loop::ways_asked`: once for each stand of
//! the hero), as the engine's `GameQuery::Ways`, every tile's way in one answer. A hot seat answers
//! at once, in the question's millisecond. A server's answer is not waited for: the ways are known
//! from the millisecond they came, and the map shows meanwhile what it knows itself.

use std::sync::Arc;

use h3_map_view::reach::{Field, WaysAsked, WaysGiven};
use h3_protocol::wire::game::Ways;

/// The question out to a server.
#[derive(Debug, Default)]
pub(super) struct Asking {
    out: Option<WaysAsked>,
}

/// What a pass came to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Pass {
    /// Ways for the timeline.
    Given(WaysGiven),
    /// A question out: asked again soon.
    Waits,
    /// Nothing asked.
    Quiet,
}

/// The game's answer to a hero's ways (`super::Session::ways`): none not come yet, none inside where
/// the game tells none now.
type Answer = Result<Option<Option<Ways>>, String>;

impl Asking {
    /// One pass of the window at the map's `t`: the ways `wanted` asked by `ask`. `ids` the view's
    /// heroes, `table` the walk's arrows.
    ///
    /// # Errors
    /// The question's; ways that do not read.
    pub(super) fn pass(
        &mut self,
        wanted: Option<WaysAsked>,
        (ids, table): (&[(u16, usize)], &[u8]),
        t: u32,
        ask: impl FnOnce(u16) -> Answer,
    ) -> Result<Pass, String> {
        // A command since changed what the one out asks about; the seat forgot it.
        (self.out).take_if(|out| wanted.is_some_and(|w| w.stand != out.stand));
        let Some(asked) = self.out.or(wanted) else {
            return Ok(Pass::Quiet);
        };
        let hero = ids.iter().find(|&&(_, i)| i == asked.stand.hero);
        let Some(told) = hero.map_or(Ok(Some(None)), |&(id, _)| ask(id))? else {
            self.out = Some(asked);
            return Ok(Pass::Waits);
        };
        let late = self.out.take().is_some();
        let at = if late { asked.at.max(t) } else { asked.at };
        let ways = told.map(|told| {
            let read = Field::of(&told, table).map(Arc::new);
            read.ok_or_else(|| format!("{t} ms: the engine's ways do not read"))
        });
        Ok(Pass::Given(WaysGiven {
            // Nothing the timeline is given changes its first frame.
            asked: WaysAsked {
                at: at.max(1),
                ..asked
            },
            ways: ways.transpose()?,
        }))
    }
}

#[cfg(test)]
mod tests;
