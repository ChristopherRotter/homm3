//! The viewer's walk streamed step by step in the window (E24's last task, L7, `MCL-STUB-24`
//! lifted; `docs/epics/E24-design-last.md` §9.73; MCL-Q87 (b), MCL-Q39 (a)): at each pass the
//! timeline is run to now, then the walk's next step asked of a host on this machine as the one
//! before has shown, or its stop where a message waits; a server's looked for, its stop sent as soon
//! as the message came. What was told is grafted onto the walk ([`h3_map_view::timeline::Streamed`]).
//!
//! **The window never waits.** A server's step not come as the hero needs it: for [`GRACE_MS`]
//! nothing past that moment is shown, so that a step a little late shows as one in time; then the
//! hero stands in mid-walk, everything else going on, and the step begins when it comes.

use std::sync::Arc;

use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Found, Move, Start, Streamed};

use super::{Session, unplayable};
use crate::paint::Painter;
use crate::play::Strode;

/// How late a step may come and still begin as the one before ends, ms: a frame of the walk's (`[map.walk]
/// frame_ms`), so that the hero's first frame on its way is shown shorter and the walk takes no longer. The
/// walk begins as the server's first answer comes, on its way as long as each later step, so a step is late
/// only by what the way or the server took longer than that once (measured on one machine: up to 48 ms in a
/// walk of 19 tiles; `docs/epics/E24-design-last.md` §9.75). One later than this begins as it comes, and
/// with it the walk's time moves on by as much.
const GRACE_MS: u32 = 50;

/// How soon a step on its way is looked for again, ms.
pub(super) const SOON_MS: u32 = 2;

/// How long after the stop it is given a server again while the hero still walks, ms (L7's review,
/// R-l7-5): one given as the connection was lost, or on its way then, went nowhere. A second one that
/// comes after the walk's end is refused and changes nothing; what the player does next comes behind it.
const AGAIN_MS: u32 = 500;

/// Whether the stop is to be given a server at `now`, a message waiting that stops the walk
/// (`stopping`), `given` when it was last: then that is now.
fn stops(stopping: bool, given: &mut Option<u32>, now: u32) -> bool {
    let due = stopping && given.is_none_or(|t| now >= t.saturating_add(AGAIN_MS));
    if due {
        *given = Some(now);
    }
    due
}

/// The viewer's walk its host is taking.
#[derive(Debug)]
struct On {
    /// Its place among the engine's walks.
    walk: usize,
    /// The viewer's last message read.
    read: u32,
    /// When its stop was given to a server last.
    stopped: Option<u32>,
    /// The step that did not come in time, by its place: the hero stands and waits for it.
    late: Option<usize>,
    /// The longest a step was waited for, and to be laid out, ms.
    waited: u32,
    laying: u128,
}

/// The walk in progress, if one is.
#[derive(Debug, Default)]
pub(super) struct Strides(Option<On>);

/// What a pass came to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Pass {
    /// No walk, or nothing due.
    Quiet,
    /// Looked for again soon; nothing shown from this millisecond on until then, if one is given.
    Waits(Option<u32>),
    /// More steps told: the frames are made again.
    On,
    /// The walk `walk` is over, or its record is to be read whole: known from the millisecond `at`.
    Whole { walk: usize, at: u32 },
}

impl Strides {
    /// Whether a walk is under way: where the timeline waits for its next step nothing may change on
    /// the map, so the window looks no further ahead than on another's turn ([`super::ahead`]).
    pub(super) const fn walks(&self) -> bool {
        self.0.is_some()
    }

    /// The walk `walk` begun, read up to the viewer's message `read`, still in progress or not.
    pub(super) fn begun(&mut self, walk: usize, read: u32, open: bool) {
        self.0 = open.then_some(On {
            walk,
            read,
            stopped: None,
            late: None,
            waited: 0,
            laying: 0,
        });
    }

    /// The walk read whole again up to `read`: still in progress, or over. How its steps fared, for
    /// the report.
    pub(super) fn whole(&mut self, read: u32, open: bool) -> String {
        let told = self.0.as_ref().map_or_else(String::new, |on| {
            let (waited, laying) = (on.waited, on.laying);
            format!(", a step waited for {waited} ms and laid out in {laying} ms at most")
        });
        match &mut self.0 {
            Some(on) if open => on.read = read,
            on => *on = None,
        }
        told
    }

    /// How far the timeline is known at the map's `now`: up to the end of the step whose next is
    /// asked, whose sounds and draws there the next one's may follow.
    ///
    /// # Errors
    /// The timeline does not play.
    pub(super) fn known(&self, replay: &mut Replay, now: u32) -> Result<u32, String> {
        if self.0.is_none() {
            return Ok(now);
        }
        replay.at(now).map_err(unplayable)?;
        Ok(replay.step_asked().map_or(now, |asked| now.min(asked.at)))
    }

    /// One pass at the map's `now`.
    ///
    /// # Errors
    /// The session's; the timeline does not play; what a step tells does not read.
    pub(super) fn pass(
        &mut self,
        s: &mut dyn Session,
        (painter, start, replay): (&mut Painter<'_>, &mut Start, &mut Replay),
        now: u32,
    ) -> Result<Pass, String> {
        let Some(on) = &mut self.0 else {
            return Ok(Pass::Quiet);
        };
        // The messages given since: the walk as it stands with them.
        replay.at(now).map_err(unplayable)?;
        let asked = replay.step_asked().filter(|a| a.at <= now);
        let ask = if s.online() {
            stops(replay.stopping(), &mut on.stopped, now).then_some(true)
        } else if let Some(asked) = asked {
            Some(asked.stop)
        } else {
            return Ok(Pass::Quiet);
        };
        let strode = s.stride(on.read, ask)?;
        let behind = asked.map_or(0, |a| now.saturating_sub(a.at));
        on.waited = on.waited.max(behind);
        if strode == Strode::Waits {
            // (A host on this machine told it: never here.)
            let Some(asked) = asked else {
                return Ok(Pass::Waits(None));
            };
            if behind >= GRACE_MS {
                on.late = Some(asked.taken);
            }
            return Ok(Pass::Waits((behind < GRACE_MS).then_some(asked.at)));
        }
        let at = asked.map_or(now, |a| a.at).max(1);
        // One late begins now.
        if let (Some(step), Some(stream)) = (on.late.take(), stream(start, on.walk)) {
            stream.came.push((step, now));
        }
        let whole = Pass::Whole { walk: on.walk, at };
        let Strode::On(messages) = strode else {
            return Ok(whole);
        };
        #[expect(
            clippy::disallowed_types,
            reason = "an adapter's measurement: how long the loop stood (clippy.toml forbids a clock in logic)"
        )]
        let laying = std::time::Instant::now();
        let steps = painter.walk_steps(&messages, s.rules())?;
        let walk = (start.moves.as_mut()).and_then(|moves| moves.get_mut(on.walk));
        let (Some(steps), Some(walk)) = (steps, walk) else {
            return Ok(whole);
        };
        on.read = s.last_told();
        for step in steps {
            walk.step(step.points, step.revealed, step.later);
        }
        if let Some(grown) = painter.grown()? {
            start.tell(&grown);
            replay.tell(&grown);
        }
        tell(start, replay, at, &[]);
        on.laying = on.laying.max(laying.elapsed().as_millis());
        Ok(Pass::On)
    }
}

/// The walk's answer came at `now` to what was asked at `t`: later than [`GRACE_MS`] (a far server's way
/// there and back) the hero sets out then. The later steps are as long on their way, so they come in time;
/// begun at `t` he would stand and wait after his first.
pub(super) fn answered(walk: &mut Move, t: u32, now: u32) {
    if let Some(stream) = walk.stream.as_mut().filter(|_| now >= t + GRACE_MS) {
        stream.came.push((0, now));
    }
}

/// The streamed walk `walk` of `start`.
fn stream(start: &mut Start, walk: usize) -> Option<&mut Streamed> {
    start.moves.as_mut()?.get_mut(walk)?.stream.as_mut()
}

/// The engine's walks as `start` has them and the finds `found` a walk's end tells given to the
/// replay, known from `at` on.
pub(super) fn tell(start: &Start, replay: &mut Replay, at: u32, found: &[Found]) {
    let moves = Arc::new(start.moves.clone().unwrap_or_default());
    replay.tell_walk(at, &moves, found);
}

/// The walk `walk` of `start` as its record read whole tells it (`whole`: it, and any after it) in
/// place of what its steps told so far; which of them came late stays.
pub(super) fn instead(start: &mut Start, walk: usize, whole: &[Move]) {
    let moves = start.moves.get_or_insert_default();
    let told = moves.drain(walk.min(moves.len())..).next();
    let came = told.and_then(|m| m.stream).map(|s| s.came);
    moves.extend_from_slice(whole);
    if let (Some(came), Some(stream)) = (came, stream(start, walk)) {
        stream.came = came;
    }
}

/// The tiles the walks `walks` were asked along, the steps they took so far, and whether the last
/// goes on.
pub(super) fn taken(walks: &[Move]) -> (usize, usize, bool) {
    let steps = |m: &Move| match &m.stream {
        Some(stream) if stream.open || stream.halted => stream.told,
        _ => m.stops.unwrap_or(m.tiles.len()),
    };
    (
        walks.iter().map(|m| m.tiles.len()).sum(),
        walks.iter().map(steps).sum(),
        walks.last().is_some_and(Move::open),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_that_went_nowhere_is_given_again() {
        // L7's review, R-l7-5: the connection lost as the player clicked.
        let mut given = None;
        assert!(!stops(false, &mut given, 5) && given.is_none());
        assert!(stops(true, &mut given, 10));
        assert!(!stops(true, &mut given, 509));
        assert!(stops(true, &mut given, 510) && given == Some(510));
        assert!(!stops(false, &mut given, 2_000));
    }
}
