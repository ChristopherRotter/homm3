//! The others' walks as they happen, beside a waiting viewer's own input (E24 M8, the third look, the
//! user's answer of 2026-12-29; `docs/epics/E24-design-m8.md` §8.69; not the original's, whose remote
//! step jumps, `hero_move_step` 0x4810F5 to 0x481142): his view stands, and the walking hero is drawn
//! on its own tile of it, less its step's offset ([`Draw::aside`]). The turn goes on in the loop's own
//! turn ([`Loop::ai_on`]) and takes no message, so nothing of his waits for it.
//!
//! - **What takes time**: a step he sees that lies in his view ([`Loop::step_shows`]) at Computer
//!   Walk Speed, an object taken and a hero beaten there ([`Fade`]). All else is laid at once at
//!   its place in the order.
//! - **Between two steps told apart** the hero keeps his stride ([`STRIDE_MS`]), then stands.
//! - **What takes none**: what was told while a box, a hosted screen or his own battle held the loop
//!   ([`Loop::laid_until`], [`Loop::overtake`]); everything told so far once a move would begin more
//!   than [`BEHIND_MS`] after it was told; everything once his own turn is told, whose start shows it
//!   whole ([`super::missed`]).
//! - **What opens on his screen next** ([`Loop::opens_next`]: an attack on him, what the host is about
//!   to open): a key or a button down lays what is left up to it and does nothing more.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{AiTurn, DISSOLVE_STEPS, Dissolve, Draw, Loop, Mark, Status, Steps};

/// How long after it was told a move of another's may begin to show, ms (*provisional*).
pub(super) const BEHIND_MS: u32 = 3000;

/// How long a walker aside keeps its stride after the last step told, ms (*provisional*): another
/// player's walk is told step by step as he takes it (E24's last task, L7), so its next comes about as
/// this one ends, and the hero would stand between them.
pub(super) const STRIDE_MS: u32 = 200;

/// What fades out where it lies on another player's turn, over a draw without it: the view may move
/// under it, so the draw itself says what the picture before holds ([`Draw::faded`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fading {
    /// The objects of [`Draw::gone`] still in the picture before.
    pub objects: Vec<usize>,
    /// The heroes of [`Draw::left`] still in it.
    pub heroes: Vec<usize>,
    /// The rectangle (left, top, right, bottom, the last two exclusive).
    pub rect: [i64; 4],
    /// The step, 0 (the picture before) to 7.
    pub step: u8,
}

impl Draw {
    /// This draw as the dissolve its [`Draw::fading`] is; none without one.
    #[must_use]
    pub fn faded(&self) -> Option<Self> {
        let fading = self.fading.as_ref()?;
        let after = Self {
            fading: None,
            ..self.clone()
        };
        let mut before = after.clone();
        Arc::make_mut(&mut before.gone).retain(|o| !fading.objects.contains(o));
        before.left.retain(|h| !fading.heroes.contains(h));
        Some(Self {
            dissolve: Some(Dissolve {
                before: Arc::new(before),
                from: None,
                rect: fading.rect,
                step: fading.step,
            }),
            ..after
        })
    }
}

/// A fade under way: since when, about which tile, of what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fade {
    start: u32,
    at: Pos,
    objects: Vec<usize>,
    heroes: Vec<usize>,
}

/// What of the others' turns told so far concerns the waiting viewer first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ahead {
    /// An attack on it.
    Attack,
    /// Its own turn.
    Own,
}

/// What is told of a turn under way after the step just taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Known {
    /// Another step of the walk.
    Step,
    /// Something else: a battle, another hero's walk, the turn's end.
    Else,
}

/// Whether the walks `walks`, the first the turn's `first`th (from 1), attack the viewer before
/// `until` (none: at all).
fn attacks<'w>(walks: impl Iterator<Item = &'w Steps>, first: usize, until: Option<Mark>) -> bool {
    let known = |walk: usize, n: usize| {
        until.is_none_or(|m| walk < m.walks || walk == m.walks && n < m.defended)
    };
    walks
        .enumerate()
        .any(|(i, w)| !w.defends.is_empty() && known(first.saturating_add(i), 0))
}

/// How far a turn's walks went before the first of `grafts` that is later than `t`.
fn known_to<'g>(mut grafts: impl Iterator<Item = &'g (u32, Mark)>, t: u32) -> Option<Mark> {
    let next = grafts.find(|(g, _)| t < *g);
    next.map(|&(_, mark)| mark)
}

impl AiTurn {
    /// Whether what is left of the turn attacks the viewer before `until`.
    fn attacks(&self, until: Option<Mark>) -> bool {
        let under_way = until.is_none_or(|m| {
            self.begun < m.walks || self.begun == m.walks && self.defended < m.defended
        });
        !self.defends.is_empty() && under_way
            || attacks(self.walks.iter(), self.begun.saturating_add(1), until)
    }
}

impl Loop {
    /// Whether the step from `from` onto `to` of the turn the viewer waits through shows from `t` on
    /// in its view as it stands: in a server's game, one that lies in the view and was not told too
    /// long ago (the module's text).
    pub(super) fn step_shows(&mut self, t: u32, from: Pos, to: Pos) -> bool {
        let own = self.ahead(t) == Some(Ahead::Own);
        let near = self.in_view(from) || self.in_view(to);
        let others = self.host.as_ref().is_some_and(|h| h.others);
        self.told_mut().is_some_and(|told| {
            let begins = core::mem::take(&mut told.begins);
            if own || begins && t.saturating_sub(told.at) > BEHIND_MS {
                told.laid = Some(t);
            }
            let shows = others && near && !told.passes();
            // (It waits in its stride no more.)
            told.stands = told.stands.filter(|_| !shows);
            shows
        })
    }

    /// Whether what is under way of the others' turns is to be laid at once.
    pub(super) fn passes(&self) -> bool {
        self.told().is_some_and(super::missed::Told::passes)
    }

    /// What the others' turns told up to `t` laid at once.
    pub(super) fn laid_until(&mut self, t: u32) {
        if let Some(told) = self.told_mut() {
            told.laid = Some(t);
        }
    }

    /// What a server's host grafts onto the turns at `g` next ([`Loop::grow_turns`]) laid at once: told
    /// while a screen of the host's lay over the map; known to the loop from 0 on.
    pub fn overtake(&mut self, g: u32) {
        let g = self.graft_at(g);
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).overtaken.push(g);
    }

    /// The grafts laid at once so far.
    pub(crate) fn overtaken(&self) -> Vec<u32> {
        let host = self.host.as_ref();
        host.map(|h| h.overtaken.clone()).unwrap_or_default()
    }

    /// A part of the turn under way told at `g` begins.
    pub(super) fn part_told(&mut self, g: u32) {
        let over = (self.host.as_ref()).is_some_and(|h| h.overtaken.contains(&g));
        if let Some(told) = self.told_mut() {
            told.at = g;
            told.begins = true;
            if over {
                told.laid = Some(g);
            }
        }
    }

    /// A move of the turn under way begins next.
    pub(super) fn move_begins(&mut self) {
        if let Some(told) = self.told_mut() {
            told.begins = true;
        }
    }

    /// What concerns the waiting viewer first of what is left of the others' turns told by `t` (a loop
    /// started afresh holds them all from its start: what came later is known by its graft).
    fn ahead(&self, t: u32) -> Option<Ahead> {
        let ai = self.ai.as_ref();
        let until = ai.and_then(|ai| known_to(ai.grafts.iter(), t));
        if ai.is_some_and(|ai| ai.attacks(until)) {
            return Some(Ahead::Attack);
        }
        if until.is_some() || ai.is_some_and(|ai| ai.open) {
            return None;
        }
        for (i, next) in self.turns.iter().enumerate().skip(self.next_turn) {
            if !matches!(next.turn.status, Status::Turn(_)) {
                return Some(Ahead::Own);
            }
            let until = known_to(self.grafts.0.get(&i).into_iter().flatten(), t);
            if attacks(next.walks.iter(), 1, until) {
                return Some(Ahead::Attack);
            }
            if until.is_some() || next.open {
                return None;
            }
        }
        None
    }

    /// Whether a walk aside at `t` leads to something that opens on the waiting viewer's screen: an
    /// attack told, or the host's word ([`Loop::show_walks`]).
    pub(crate) fn opens_next(&self, t: u32) -> bool {
        let shows = self.told().is_some() && (self.ai_step.is_some() || self.fading.is_some());
        let word = (self.host.as_ref()).and_then(|h| h.walks.get(self.walks_next));
        shows && (word.is_some_and(|w| w.at <= t) || self.ahead(t) == Some(Ahead::Attack))
    }

    /// Whether a word or a box of the host's due at `t` was told before what was grafted on at `g`
    /// and is not taken yet: it comes first.
    pub(super) fn host_first(&self, t: u32, g: u32) -> bool {
        let first = |at: u32, after: usize| at <= t && at < g && after <= self.begun_turns();
        self.host.as_ref().is_some_and(|h| {
            let word = h.walks.get(self.walks_next);
            let said = h.boxes.get(self.boxes_next);
            word.is_some_and(|w| first(w.at, w.after)) || said.is_some_and(|b| first(b.at, b.after))
        })
    }

    /// Whether what goes off the map on or beside the tile `at` in the turn the viewer waits through
    /// fades out there: in a server's game, in the view, one at a time.
    pub(super) fn fades_at(&self, at: Pos) -> bool {
        self.told().is_some_and(|told| !told.passes())
            && self.host.as_ref().is_some_and(|h| h.others)
            && self.fading.is_none()
            && self.in_view(at)
    }

    /// The objects `objects` taken from the hero on `at`, off the map already, fading out from `t` on
    /// where they lie, or a hero beaten there ([`Loop::beaten`]).
    pub(super) fn fade(&mut self, t: u32, at: Pos, objects: Vec<usize>, heroes: Vec<usize>) {
        self.fading = Some(Fade {
            start: t,
            at,
            objects,
            heroes,
        });
        self.keep_hero();
        self.draw(t);
    }

    /// The heroes `lost`, off the map already, beaten at `t` in the turn the viewer waits through or is
    /// shown again: the first in the view fades out on its tile, where that takes time.
    pub(super) fn beaten(&mut self, t: u32, lost: &[usize]) {
        if self.index.is_some_and(|i| lost.contains(&i)) {
            self.keep_hero();
            self.lifted = false;
            (self.hero, self.index, self.selected_id) = (None, None, None);
        }
        let tile = |&i: &usize| self.heroes.get(i).map(|h| (i, h.at));
        // (Not in the original's Replay Opponent Turn, whose records dissolve nothing.)
        let shows = |at: Pos| {
            let again = self.shows_again() && !self.plainly() && self.fading.is_none();
            let again = again && self.in_view(at);
            (again || self.fades_at(at)) && self.sees(at)
        };
        let seen = lost.iter().filter_map(tile).find(|&(_, at)| shows(at));
        if let Some((hero, at)) = seen {
            self.fade(t, at, Vec::new(), vec![hero]);
        }
    }

    /// What comes after the step of the turn under way as far as it is told by `t` and nothing of the
    /// host's comes first ([`Loop::host_first`]); none where the turn is open there.
    pub(super) fn next_known(&self, t: u32) -> Option<Known> {
        let ai = self.ai.as_ref()?;
        let first = |g: u32| t < g || self.host_first(t, g);
        let until = ai.grafts.iter().find(|(g, _)| first(*g)).map(|&(_, m)| m);
        let before = |walks: usize, at: usize, of: fn(&Mark) -> usize| {
            until.is_none_or(|m| walks < m.walks || walks == m.walks && at < of(&m))
        };
        if !ai.steps.is_empty() && before(ai.begun, ai.done, |m| m.steps) {
            return Some(Known::Step);
        }
        let fights = !ai.defends.is_empty() && before(ai.begun, ai.defended, |m| m.defended);
        let walks = !ai.walks.is_empty() && until.is_none_or(|m| ai.begun < m.walks);
        let over = until.is_none() && !ai.open;
        (fights || walks || over).then_some(Known::Else)
    }

    /// Whether a word or a box of the host's waits to be taken at `t`.
    fn host_due(&self, t: u32) -> bool {
        self.host.as_ref().is_some_and(|h| {
            let word = h.walks.get(self.walks_next);
            let said = h.boxes.get(self.boxes_next);
            word.is_some_and(|w| w.at <= t) || said.is_some_and(|b| b.at <= t)
        })
    }

    /// The walker aside at the end of its last step told, at `t`: it keeps its stride a while where
    /// nothing says that it goes no further, nor is anything of the host's to open. Whether it does.
    pub(super) fn strides(&mut self, t: u32) -> bool {
        let lifted = self.lifted && !self.host_due(t);
        (self.told_mut().filter(|told| lifted && !told.passes()))
            .map(|told| told.stands = Some(t.saturating_add(STRIDE_MS)))
            .is_some()
    }

    /// Whether the walker aside waits in its stride for its next step.
    pub(super) fn waits_in_stride(&self) -> bool {
        self.lifted && self.told().is_some_and(|told| told.stands.is_some())
    }

    /// The walker aside that waited long enough for its next step at `t` stands on its tile, the turn at
    /// rest.
    pub(super) fn stands_due(&mut self, t: u32) {
        let due =
            |told: &super::missed::Told| told.passes() || told.stands.is_some_and(|due| t >= due);
        if self.waits_in_stride() && (self.host_due(t) || self.told().is_some_and(due)) {
            self.lifted = false;
            self.stand();
            self.keep_hero();
            self.last_drawn(t);
        }
    }

    /// The fade under way at `t`, each step's time ([`super::Loop::dissolve_step`]'s): whether it holds
    /// the turn.
    pub(super) fn fades(&mut self, t: u32) -> bool {
        let Some(start) = self.fading.as_ref().map(|f| f.start) else {
            return false;
        };
        let step = self.fade_step(t, start);
        if step >= DISSOLVE_STEPS || self.passes() {
            self.fading = None;
            self.drawn.fading = None;
            return false;
        }
        if let Some(drawn) = &mut self.drawn.fading {
            drawn.step = u8::try_from(step).unwrap_or(0);
        }
        true
    }

    /// The step at `t` of a fade begun at `start`.
    fn fade_step(&self, t: u32, start: u32) -> u32 {
        t.saturating_sub(start) / self.rules.finds.dissolve_ms.max(1)
    }

    /// The fade under way as a draw at `t` shows it: the tables' dissolve's box about its tile, cut to
    /// the view; none where nothing of it lies there.
    pub(super) fn fade_drawn(&self, t: u32) -> Option<Fading> {
        let fade = self.fading.as_ref().filter(|f| f.at.z == self.view.z)?;
        let [x, y, w, h] = self.rules.finds.dissolve.map(i64::from);
        let [left, top, right, bottom] = self.rules.cast.clip.map(i64::from);
        let side = i64::from(self.rules.tile);
        let [mx, my] = self.rules.middle;
        let by = |at: u8, view: i32, middle: i32| {
            side * (i64::from(at) - i64::from(view) - i64::from(middle))
        };
        let (dx, dy) = (
            by(fade.at.x, self.view.x, mx),
            by(fade.at.y, self.view.y, my),
        );
        let rect = [
            (x + dx).max(left),
            (y + dy).max(top),
            (x + dx + w).min(right + 1),
            (y + dy + h).min(bottom + 1),
        ];
        (rect[0] < rect[2] && rect[1] < rect[3]).then(|| Fading {
            objects: fade.objects.clone(),
            heroes: fade.heroes.clone(),
            rect,
            step: u8::try_from(self.fade_step(t, fade.start)).unwrap_or(0),
        })
    }
}
