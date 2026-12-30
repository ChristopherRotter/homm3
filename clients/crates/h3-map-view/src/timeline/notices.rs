//! The boxes the host tells over the map (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50 steps b3
//! and b4, *provisional*: `crate::ending`'s): each given at the host's millisecond
//! ([`Loop::say_box`]) and opened once nothing holds the loop (a box, a walk's step, a battle's
//! switch, a hosted dialog) and what the host told of the turns before it has been shown
//! ([`HostBox::after`]: the walk that ended in a defeat comes first); closed by its OK or by its own
//! time, never by a message the session kept. The last town's warning found as the viewer's turn
//! ends ([`Loop::warn_turns`]) opens before the turn's change, as the original's
//! (`next_player_turn`'s check), its close going on with it.

use alloc::sync::Arc;

use h3_ui::message::MessageBox;

use super::{Loop, Mark, NextTurn, Told};
use crate::finds::Gain;
use crate::reach::Hosted;

/// A box the host tells over the map ([`Loop::say_box`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBox {
    /// The millisecond the host told it at.
    pub at: u32,
    /// The parts of the turns told before it ([`told`]), shown before it opens.
    pub after: usize,
    /// The box, laid out.
    pub dialog: Arc<MessageBox>,
    /// How long it shows before it closes by itself; none: until its button.
    pub ms: Option<u32>,
    /// The resources the bar takes at its close on another player's turn (E24 M6 T9, a gift's;
    /// the viewer's own turn began with them).
    pub adds: [i32; 7],
    /// A question of the viewer's own (Escape's, E24's last task, §9.77): what the session keeps meanwhile
    /// closes it with its cancel, as any box he opened (MCL-Q104 (b)).
    pub own: bool,
}

/// A box of the host's closed: its place among the ones told, the millisecond, the button.
pub type HostClose = (usize, u32, u16);

/// How many parts `turns` tell: each turn's start and each walk of another player's.
#[must_use]
pub fn told(turns: &[NextTurn]) -> usize {
    turns.iter().map(|n| 1 + n.walks.len()).sum()
}

impl Loop {
    /// The box `said` told by the host, known to the loop from 0 on
    /// ([`Hosted::boxes`](crate::reach::Hosted::boxes)).
    pub fn say_box(&mut self, said: HostBox) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).boxes.push(said);
    }

    /// The warning `dialog` of the End Turn whose change asked the host at `t`: the box opens there
    /// before the change ([`Hosted::warnings`](crate::reach::Hosted::warnings)), the question to
    /// the host cleared (its close goes on with the turns given meanwhile, or asks again).
    pub fn warn_turns(&mut self, t: u32, dialog: Arc<MessageBox>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).warnings.push((t, dialog));
        self.turns_asked = None;
    }

    /// The host's boxes closed as far as the loop ran, in order.
    #[must_use]
    pub fn boxes_closed(&self) -> &[HostClose] {
        &self.boxes_closed
    }

    /// Whether a box of the host's is open: one it told over the map but the viewer's own question
    /// ([`HostBox::own`]) on a server's waiting view, a hidden battle's (its question, its result window, the boxes after it) or
    /// one of an attack defended (its cover's, its level-ups'); no message the session kept closes it.
    #[must_use]
    pub fn box_told(&self) -> bool {
        let boxes = self.host.as_ref().map_or(&[][..], |h| &h.boxes);
        let of_host = |told: &Told| match told {
            // (Off a server's waiting view it is one, too: nothing moves under it, a `message_box`'s own
            // loop, 0x40943A, and no message comes that would close it.)
            Told::Host(k) => !self.drawn.waiting || boxes.get(*k).is_none_or(|b| !b.own),
            Told::Hidden(_) | Told::HiddenBox(_) | Told::HiddenResult => true,
            _ => self.defending.is_some(),
        };
        self.boxed.as_ref().is_some_and(|b| of_host(&b.told))
    }

    /// The parts of the turns the host told so far ([`told`]).
    #[must_use]
    pub fn told_turns(&self) -> usize {
        told(&self.turns)
    }

    /// The parts of the turns shown or begun so far.
    pub(super) fn begun_turns(&self) -> usize {
        let begun = self.turns.get(..self.next_turn).unwrap_or_default();
        match (&self.ai, begun.split_last()) {
            (Some(ai), Some((_, before))) => told(before) + 1 + ai.begun,
            _ => told(begun),
        }
    }

    /// Whether nothing holds the loop at `t`: no box, no dialog, no input held, no walk's step, none
    /// of the others' shown again, no dissolve, no battle's switch, no turn's start under way, nothing the host must answer first
    /// (a reach aside: it is asked where the hero stands idle; the chat's edit stays open under a
    /// box).
    pub(super) fn free(&self, t: u32) -> bool {
        let still = self.boxed.is_none()
            && self.waiting.is_empty()
            && self.moving.is_none()
            && self.dissolving.is_none()
            && self.sounding.is_none()
            && self.switching.is_none()
            && self.handing.is_none()
            && self.starting.is_none()
            && self.defending.is_none()
            && !self.shows_again()
            && self.due_levels.is_empty();
        // (What a server's host grafted on later does not hold it before it came: a loop started
        // afresh knows it from its start.)
        // (Nor what it told after a word or a box of its own: E24 M8, design-m8 §8.69.)
        let turn = self.ai.as_ref().is_none_or(|ai| {
            let done = ai.steps.is_empty() && ai.ends.is_empty() && ai.defends.is_empty();
            let before = |&(g, mark): &(u32, Mark)| ai.at() >= mark && self.host_first(t, g);
            let rests = done || ai.held(t) || ai.grafts.front().is_some_and(before);
            self.ai_step.is_none() && self.fading.is_none() && !self.waits_in_stride() && rests
        });
        let hands = self.held.is_none()
            && self.dragging.is_none()
            && !self.book
            && self.targeting.is_none()
            && self.gating.is_none()
            && self.shipyarding.is_none()
            && !self.under_dialog(t);
        let asked = self.dialog_asked.is_some_and(|at| at <= t)
            || self.walk_asked.is_some()
            || self.answer_asked.is_some()
            || self.level_asked.is_some()
            || self.revisit_asked.is_some()
            || self.learnt_asked.is_some()
            || self.battle_asked.is_some()
            || self.hidden_asked.is_some()
            || self.target_asked.is_some()
            || self.turns_asked.is_some();
        still && turn && hands && !asked
    }

    /// Whether the map stands idle at `t` with everything the host told shown: its turns' starts
    /// and walks, its words to show them ([`Loop::show_walks`]), its boxes, its finds (the
    /// window's: the view may end).
    #[must_use]
    pub fn settled(&self, t: u32) -> bool {
        let told = |h: &Hosted| {
            self.boxes_next >= h.boxes.len()
                && self.opens_next >= h.opens.len()
                && self.walks_next >= h.walks.len()
        };
        self.free(t)
            && self.host.as_deref().is_none_or(told)
            && self.begun_turns() >= self.told_turns()
    }

    /// The host's next box due at `t` opened: whether it was. Its own close counts from now.
    pub(super) fn host_box(&mut self, t: u32) -> bool {
        let next = (self.host.as_ref())
            .and_then(|h| h.boxes.get(self.boxes_next))
            .filter(|b| b.at <= t && b.after <= self.begun_turns());
        let Some(said) = next.filter(|_| self.free(t)).cloned() else {
            return false;
        };
        self.open_box(said.dialog, Told::Host(self.boxes_next));
        if let (Some(boxed), Some(ms)) = (&mut self.boxed, said.ms) {
            boxed.deadline = Some(t.saturating_add(ms));
        }
        self.boxes_next += 1;
        true
    }

    /// Whether the host's box open closes by its own time at `t`; not under a text the right button
    /// holds over it, whose loop no time ends (`popup_run_held` 0x602A40): after its release.
    pub(super) fn host_box_out(&self, t: u32) -> bool {
        self.describing.is_none()
            && self.boxed.as_ref().is_some_and(|b| {
                matches!(b.told, Told::Host(_)) && b.deadline.is_some_and(|due| t >= due)
            })
    }

    /// The warning the host gave the turn's change asked at `t`, opened: whether there was one.
    pub(super) fn host_warning(&mut self, t: u32) -> bool {
        let given = self.host.as_ref().map(|h| h.warnings.as_slice());
        let warning = given
            .unwrap_or_default()
            .iter()
            .find(|(at, _)| *at == t)
            .map(|(_, dialog)| Arc::clone(dialog));
        let Some(warning) = warning else {
            return false;
        };
        self.open_box(warning, Told::Warning);
        true
    }

    /// The host's box `k` closed at `t` by its button `id` (its own time: its OK), then the map's
    /// idle step as after any box.
    pub(super) fn host_closed(&mut self, t: u32, k: usize, id: u16) {
        let said = self.host.as_ref().and_then(|h| h.boxes.get(k));
        if let (true, Some(resources)) = (self.drawn.waiting, said.map(|b| b.adds)) {
            self.gain(Gain {
                resources,
                ..Gain::default()
            });
        }
        self.boxes_closed.push((k, t, id));
    }
}
