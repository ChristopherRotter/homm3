//! What goes on after a battle or a guard's answer in play (E24 L4,
//! `docs/epics/E24-design-last.md` §9.41, §9.44): the question the engine holds open after them (a
//! garrison's exchange, a reward's army dialog, a dwelling's hire), and the visit that goes on once
//! the guard's is over ([`h3_map_view::engine::follow`]), its find given to the view beside the
//! battle's result or the answer that ended the guard's.

use h3_map::model::Pos;
use h3_map_view::engine::{follow, follows};
use h3_map_view::hover::Hover;
use h3_map_view::reach::Fought;
use h3_map_view::timeline::{Answer, Fight, Found, LevelBox, Question, Start};
use h3_protocol::wire::game::Decision;

use super::{Session, asks};
use crate::paint::{self, Painter};

/// The decisions the view's visits opened, each by its visit's key.
type Opened = Vec<(usize, Decision)>;

/// The key of the last visit the record tells where it goes on after the visit `walk`'s.
fn goes_on(painter: &Painter<'_>, walk: usize) -> Option<usize> {
    let next = follow(walk);
    (painter.last_visit).filter(|&last| last == next || last == follow(next))
}

/// The question the engine holds open after what the visit `walk` showed so far, its find on the tile
/// `at` of the mouse-over `hover`: the visit's next, kept in `opened`. None without one, or where the
/// visit that goes on after it asks it ([`gone_on`]).
///
/// # Errors
/// Its box does not lay out.
pub(super) fn next_question(
    painter: &mut Painter<'_>,
    s: &dyn Session,
    (hover, at): (Option<&Hover>, Option<Pos>),
    (walk, opened): (Option<usize>, &mut Opened),
) -> Result<Option<Box<Question>>, String> {
    let open = s.decision().filter(asks);
    let (Some(next), Some(hover), Some(at), Some(walk)) = (open, hover, at, walk) else {
        return Ok(None);
    };
    if goes_on(painter, walk).is_some() {
        return Ok(None);
    }
    let of = || opened.iter().filter(|(w, _)| *w == walk);
    let known = of().position(|(_, d)| *d == next);
    let nth = known.unwrap_or_else(|| of().count());
    let nth = u8::try_from(nth).unwrap_or(u8::MAX);
    let then = paint::live_question(painter, &next, (hover, at), nth)?;
    if then.is_some() && known.is_none() {
        opened.push((walk, next));
    }
    Ok(then.map(Box::new))
}

/// The finds of the visits that go on after the visit `walk`'s as the session's record tells them,
/// but those `start` holds; the decision the engine holds open is the last one's (`opened`).
///
/// # Errors
/// As [`paint::live_walks`]'.
pub(super) fn gone_on(
    painter: &mut Painter<'_>,
    s: &dyn Session,
    (start, opened): (&Start, &mut Opened),
    walk: Option<usize>,
) -> Result<Vec<Found>, String> {
    let Some(last) = walk.and_then(|walk| goes_on(painter, walk)) else {
        return Ok(Vec::new());
    };
    let open = s.decision().filter(asks);
    if let Some(decision) = open.filter(|_| !opened.iter().any(|(w, _)| *w == last)) {
        opened.push((last, decision));
    }
    let label = format!("play: colour {}'s view", s.colour());
    let (record, live) = s.record()?;
    let hover = start.hover.as_deref();
    let (_, finds) = paint::live_walks(painter, (record, s.rules(), live), (hover, opened), label)?;
    let known = |f: &Found| start.finds.iter().any(|held| held.walk == f.walk);
    Ok(finds
        .into_iter()
        .filter(|f| f.walk.is_some_and(follows) && !known(f))
        .collect())
}

/// The battle, shown, one of the finds `gone` begins, whose first frame its switch needs.
pub(super) fn begins(gone: &[Found]) -> Option<u32> {
    let fights = gone.iter().filter_map(|f| f.fight.as_ref());
    fights
        .into_iter()
        .find(|f| f.hidden.is_none())
        .map(|f| f.battle)
}

/// The key of the visit whose own fight, or whose answer's, the battle `battle` is; none known.
pub(super) fn fought_by(start: &Start, battle: u32) -> Option<usize> {
    let of = |f: Option<&Fight>| f.is_some_and(|f| f.battle == battle);
    let answers = start.host.iter().flat_map(|h| &h.answers);
    let answered = (answers.into_iter()).find(|(_, a)| of(a.fight.as_ref()));
    let found = (start.finds.iter()).find(|f| of(f.fight.as_ref()));
    let found = found.or_else(|| start.finds.get(answered?.0.find));
    found.and_then(|f| f.walk)
}

/// What the battle `fought` leaves for its visit's handler: its answer's, else its own.
pub(super) fn rest(fought: &Fought) -> Option<&Answer> {
    let own = fought.fight.wake.rest.as_deref();
    fought.answer.as_ref().or(own)
}

/// Every level-up the visit of `found` opens: its own, then its battle's rest's or its question's
/// replies'.
pub(super) fn levels(found: &Found) -> Vec<LevelBox> {
    let replies = (found.ask.iter()).flat_map(|q| [&q.yes, &q.second, &q.no]);
    let rest = found.fight.as_ref().and_then(|f| f.wake.rest.as_deref());
    let rests = replies.flatten().chain(rest);
    let later = rests.flat_map(|a: &Answer| &a.levels);
    found.levels.iter().chain(later).cloned().collect()
}
