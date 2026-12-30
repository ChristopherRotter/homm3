//! A hidden battle of the viewer's open as its view opens (Quick Combat's; E24 M7's review, item 3,
//! the user 2026-12-23: a player's choice is always his; `docs/epics/E24-design-m7.md` §7.106;
//! `MCL-STUB-222` lifted), over a server: a seat taken again by a client that kept nothing, a view
//! opened again after a re-join, a game loaded from a save made in it. The original has none of it.
//!
//! - **Its question** (Auto Combat's: retreat? the offer?) stands over the map as the game stands, the
//!   player's to answer; the host fights on until the next one or the battle's end.
//! - **Its end**: its result window over the map (its slot bare), then the view opens again from where
//!   the game stands then: no walk of this view's began the battle, so its map takes nothing of it. A
//!   level-up is asked at that view's start ([`super::opened`]).
//!
//! Before the view one is waited for alone while it asks nothing ([`super::before`]).

use h3_battle_client::live::Question;
use h3_map_view::timeline::{HostBox, Start};
use h3_ui::message::{MessageBox, YES};
use std::sync::Arc;

use super::Session;
use crate::hidden::{self, Sources};
use crate::leaving::View;

/// The hidden battle a view opened on.
#[derive(Debug)]
pub(crate) struct Unseen {
    /// The number of the message that began it ([`Session::open_battle`]).
    battle: u32,
    /// The question asked now and its box's place among the host's.
    asked: Option<(usize, Question)>,
    /// Its end came, and its result window's place among the host's boxes.
    over: Option<Option<usize>>,
}

/// What a pass came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// Nothing new to show.
    On,
    /// A box told over the map.
    Said,
    /// The battle over and its result seen: the view opens again.
    Left,
}

impl Unseen {
    /// The hidden battle a server's game holds open as the view of `s` opens, if it does.
    pub(crate) fn of(s: &dyn Session) -> Option<Self> {
        let (battle, hidden) = s.open_battle().filter(|_| s.online())?;
        hidden.then_some(Self {
            battle,
            asked: None,
            over: None,
        })
    }

    /// A pass over `s` at the map's `t` and the host's `now`: the answer of the box closed played by
    /// the host, the question it asked since or its end's result window told over the map; what
    /// happened to `lines`.
    ///
    /// # Errors
    /// The session's; a box does not lay out (play ends with it told, the question as it stands).
    pub(crate) fn pass(
        &mut self,
        s: &mut dyn Session,
        sources: Sources<'_>,
        view: View<'_, '_>,
        (t, now): (u32, u64),
        lines: &mut Vec<String>,
    ) -> Result<Step, String> {
        let closed = |k: usize| view.1.box_closed(k, t);
        if let Some(result) = self.over {
            let seen = result.is_none_or(|k| closed(k).is_some());
            return Ok(if seen { Step::Left } else { Step::On });
        }
        let answer = self.asked.and_then(|(k, q)| Some((q, closed(k)?)));
        if let Some((question, (at, id))) = answer {
            self.asked = None;
            let ok = id == YES;
            s.answer_hidden(ok)?;
            lines.push(format!(
                "{at} ms: the hidden battle's {question:?} answered {}",
                if ok { "OK" } else { "Cancel" }
            ));
        }
        if s.fight_over() {
            s.returned(now)?;
            s.battle_ran(now);
            lines.push(format!("{t} ms: the hidden battle's end came"));
            let result = hidden::ended(&*s, view.0, sources, self.battle)?;
            let said = result.map(|dialog| say(view, t, dialog));
            self.over = Some(said);
            return Ok(said.map_or(Step::Left, |_| Step::Said));
        }
        if self.asked.is_none()
            && let Some(question) = s.hidden_question()
        {
            let dialog = hidden::asked(&*s, view.0, sources.2, (self.battle, question))?;
            self.asked = Some((say(view, t, dialog), question));
            s.begun(super::Begun::Battle);
            lines.push(format!(
                "{t} ms: the hidden battle's {question:?} open as the view opened: its box over the map"
            ));
            return Ok(Step::Said);
        }
        Ok(Step::On)
    }
}

/// `dialog` told over the map at `t`, kept for the headless check: its place among the host's boxes.
fn say((_, replay, start): View<'_, '_>, t: u32, dialog: Arc<MessageBox>) -> usize {
    let said = replay.say_box(t, dialog, (None, [0; 7]));
    kept(start, said)
}

/// The box `said` told over the map kept for the headless check: its place among the host's.
pub(super) fn kept(start: &mut Start, said: HostBox) -> usize {
    let boxes = &mut start.host.get_or_insert_with(Default::default).boxes;
    boxes.push(said);
    boxes.len() - 1
}
