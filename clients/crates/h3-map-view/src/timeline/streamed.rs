//! A walk streamed step by step and stopped (E24's last task, L7, `MCL-STUB-24` lifted;
//! `docs/epics/E24-design-last.md` §9.70; MCL-Q87 (b), MCL-Q39 (a)). The original's path's walk
//! (`hero_move_loop` 0x407B80) takes a step (`hero_move_step` 0x4805E0, its frames waited out),
//! then reads the input ring up to its first key-down or button's down (0x407F80 to 0x407FFA), which
//! ends the walk there, and only then takes the next step. So does a walk of the engine's its host
//! takes step by step ([`Move::stream`]): at a step's end the next one is asked of it
//! ([`Loop::step_asked`]), or the walk's stop where such a message waits.
//!
//! - **A step told** is walked, whatever waits: the game took it. The in-process host takes one when
//!   it is asked, so a message always ends the walk after the step it came in, as the original's. A
//!   server takes them on its clock; a stop sent while a step shows reaches it before the next but for
//!   the way there, and one that comes after it leaves that step to be walked, the message waiting
//!   for the walk's end behind it.
//! - **Over water or an object** a flyer cannot stop (0x407F22 to 0x407F7E: the ring is not read
//!   there): the stop's answer is the steps up to where he may (ADV-MOV-013), walked with the message
//!   still waiting.
//! - **What the last step returned** to visit (an entrance, a boat, an event, a guard) leaves the
//!   ring unread (0x407EF9 to 0x407F1C): the messages wait for the visit's end.
//! - **A step told late** begins when it came ([`Streamed::came`]), the hero standing in mid-walk
//!   until then; the wait draws nothing and stops nothing else of the window's. So does the first,
//!   where the walk's answer was long on its way.
//! - **Walk Speed 4** draws a step once with no wait: here each such draw is given [`DRAW_MS`] of the
//!   map's clock (the window's hold of a held draw), so that a message can come between two.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{Found, Halt, Loop, Move, Moving, Sighted};
use crate::live::LiveBoat;

/// How long a streamed walk's step shows at Walk Speed 4, ms (*provisional*: what the window holds
/// each of a millisecond's draws).
pub const DRAW_MS: u32 = 20;

/// What the host told so far of a walk it takes step by step ([`Move::stream`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Streamed {
    /// The steps told, the first of the walk's tiles.
    pub told: usize,
    /// More is to come: its next step, or its owner's stop.
    pub open: bool,
    /// Its owner's stop ended it after the steps told, the rest of its tiles left.
    pub halted: bool,
    /// What its later steps show of the map's objects as each begins, by the step (from 1; the
    /// first's are the walk's own, [`Move::boats`] and [`Move::sighted`]).
    pub later: Vec<(usize, Later)>,
    /// The steps (or the end after as many) the live host told late, each by its place with its
    /// millisecond: it begins then. Any other begins as its turn comes. The first (0) where the walk's
    /// answer was longer on its way.
    pub came: Vec<(usize, u32)>,
}

/// What a step's reveal shows beside its tiles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Later {
    /// The empty boats.
    pub boats: Vec<LiveBoat>,
    /// The map's objects and heroes.
    pub sighted: Sighted,
}

impl Later {
    /// Whether it shows nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.boats.is_empty() && self.sighted == Sighted::default()
    }
}

/// The next step of the walk under way asked of its host, or its stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepAsked {
    /// The millisecond the step before ended.
    pub at: u32,
    /// The walk's place among the engine's.
    pub walk: usize,
    /// The steps taken.
    pub taken: usize,
    /// A message waits that ends the walk here.
    pub stop: bool,
}

/// How a path's walk goes on after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goes {
    /// By the messages alone: none of the engine's (a recording's).
    Own,
    /// Its next step is the engine's, taken already.
    On,
    /// It ends here.
    Ends,
    /// Its next step is not told yet.
    Waits,
}

impl Move {
    /// The steps after which its owner stopped it, if he did.
    #[must_use]
    pub fn halted(&self) -> Option<usize> {
        let stream = self.stream.as_ref().filter(|s| s.halted);
        stream.map(|s| s.told)
    }

    /// Whether more of it is to come ([`Streamed::open`]).
    #[must_use]
    pub fn open(&self) -> bool {
        self.stream.as_ref().is_some_and(|s| s.open)
    }

    /// Its next step told: the points it leaves, the tiles and what else it shows.
    pub fn step(&mut self, points: Option<i32>, revealed: Vec<Pos>, later: Later) {
        let Some(stream) = &mut self.stream else {
            return;
        };
        let k = stream.told;
        if let (Some(p), Some(r)) = (self.points.get_mut(k), self.revealed.get_mut(k)) {
            (*p, *r) = (points, revealed);
            stream.told += 1;
            if !later.is_empty() {
                stream.later.push((k, later));
            }
        }
    }

    /// Whether it ends after `taken` steps short of its path (an event, a guard, its owner's stop),
    /// its last tile not visited from beside either. An event on the tile before the last ends it there
    /// ([`Halt::Event`]): taken for a visit from beside it walked the hero on, and its guards' battle never
    /// showed (E24's soak: the map waited for ever).
    fn ends_short(&self, taken: usize) -> bool {
        let event = self.halt == Some(Halt::Event);
        let stopped = (self.stops).filter(|n| n + 1 < self.tiles.len() || event);
        !self.open() && (stopped == Some(taken) || self.halted() == Some(taken))
    }
}

impl Loop {
    /// The next step, or the stop, asked of the host ([`StepAsked`]); none since
    /// [`Loop::tell_walk`].
    #[must_use]
    pub const fn step_asked(&self) -> Option<StepAsked> {
        self.step_asked
    }

    /// Whether a message waits that ends the streamed walk under way: a server is told at once, not
    /// at the step's end.
    #[must_use]
    pub fn stopping(&self) -> bool {
        self.streams() && self.moving.as_ref().is_some_and(Moving::ends)
    }

    /// The engine's walks with what the host told since of the one under way, and the finds its end
    /// tells; the question cleared.
    pub fn tell_walk(&mut self, moves: &Arc<Vec<Move>>, finds: &[Found]) {
        self.moves = Some(Arc::clone(moves));
        if !finds.is_empty() {
            Arc::make_mut(&mut self.finds).extend_from_slice(finds);
        }
        self.step_asked = None;
    }

    /// How long a step of the viewer's walk takes on the map's clock at its Walk Speed, ms: the pace
    /// its host is told.
    #[must_use]
    pub fn step_ms(&self) -> u32 {
        let frames = u32::try_from(self.pixels.len()).unwrap_or(u32::MAX);
        let ms = frames.saturating_mul(self.rules.walk.frame_ms);
        if frames == 0 { DRAW_MS } else { ms }
    }

    /// Whether the walk under way is one its host takes step by step.
    pub(super) fn streams(&self) -> bool {
        let walk = self.moves.as_ref().zip(self.walking);
        let walk = walk.and_then(|(moves, (m, _))| moves.get(m));
        walk.is_some_and(|w| w.stream.is_some())
    }

    /// When the host's answer to the walk about to begin came, if that was late.
    pub(super) fn sets_out(&self) -> Option<u32> {
        let walk = self.moves.as_ref().zip(self.walking);
        let walk = walk.and_then(|(moves, (m, _))| moves.get(m));
        let mut came = walk?.stream.as_ref()?.came.iter();
        came.find_map(|&(step, came)| (step == 0).then_some(came))
    }

    /// How the walk under way goes on at `t` after the step it took: `stop` whether a message waits
    /// that ends it, `left` whether its path has more nodes.
    pub(super) fn goes(&mut self, t: u32, stop: bool, left: bool) -> Goes {
        let moves = self.moves.clone();
        let walk = moves.as_ref().zip(self.walking);
        let walk = walk.and_then(|(moves, (m, taken))| moves.get(m).map(|w| (w, m, taken)));
        let Some((walk, m, taken)) = walk else {
            return Goes::Own;
        };
        let stream = walk.stream.as_ref();
        // Told late, a step or the end: known when it came.
        let mut came = stream.iter().flat_map(|s| &s.came);
        if came.any(|&(step, came)| step == taken && came > t) {
            return Goes::Waits;
        }
        if stream.is_some_and(|s| taken < s.told) {
            return Goes::On;
        }
        if walk.open() {
            self.step_asked = Some(StepAsked {
                at: self.step_asked.map_or(t, |asked| asked.at),
                walk: m,
                taken,
                stop,
            });
            return Goes::Waits;
        }
        if left && !(stream.is_some() && walk.ends_short(taken)) {
            Goes::On
        } else {
            Goes::Ends
        }
    }

    /// Whether the step the walk under way takes next, with `left` more nodes after it or none, is
    /// its last: the path's, or one the engine ends it on (an event's, a guard's).
    pub(super) fn last_step(&self, left: bool) -> bool {
        let walk = self.moves.as_ref().zip(self.walking);
        let short = walk.and_then(|(moves, (m, taken))| {
            let walk = moves.get(m).filter(|w| w.stream.is_some())?;
            (walk.halted().is_none() && walk.ends_short(taken + 1)).then_some(())
        });
        !left || short.is_some()
    }

    /// Whether its owner stopped the engine's walk under way or just over.
    pub(super) fn stopped(&self) -> bool {
        let walk = self.moves.as_ref().zip(self.walking);
        let walk = walk.and_then(|(moves, (m, _))| moves.get(m));
        walk.is_some_and(|w| w.halted().is_some())
    }

    /// Whether the last step of the engine's walk under way returned what its end visits, so that the
    /// original leaves the messages unread (0x407EF9 to 0x407F1C).
    pub(super) fn returned(&self) -> bool {
        let walk = self.moves.as_ref().zip(self.walking);
        let walk = walk.and_then(|(moves, (m, _))| moves.get(m));
        self.aboard.is_some()
            || self.inside()
            || self.event_due()
            || walk.is_some_and(|w| w.battle.is_some())
            // An entrance reached, whether its visit tells anything or nothing (0x481528).
            || !self.stopped() && self.entrance(self.hero.map(|h| h.at)).is_some()
    }

    /// Whether the viewer's own hero walks, or is about to: a walk asked of the host, one under
    /// way, a key's step too. Every key down is a message to the map then (`input_key_message`
    /// 0x4EC0E0 queues each), the window's own shortcuts but quit apart.
    #[must_use]
    pub fn walks(&self) -> bool {
        self.walk_asked.is_some() || self.moving.is_some() && self.ai.is_none()
    }

    /// What the step `taken` (from 1) of the walk under way shows of the map's objects as it begins.
    pub(super) fn later(&mut self, (walk, taken): (usize, usize)) {
        let moves = self.moves.clone();
        let stream = (moves.as_ref())
            .and_then(|moves| moves.get(walk))
            .and_then(|w| w.stream.as_ref());
        let shown = stream.and_then(|s| s.later.iter().find(|(step, _)| *step == taken));
        if let Some((_, later)) = shown {
            self.put_boats(&later.boats);
            self.sight(&later.sighted);
        }
    }
}
