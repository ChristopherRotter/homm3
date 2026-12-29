//! A hidden battle's boxes over the map (E24 M8 T6c, `docs/epics/E24-design-m8.md` §8.39,
//! *provisional*): Quick Combat's battle (GAM-BAT-017) shows no battle screen; Auto Combat's
//! questions the host tells as it plays the human's side ([`Loop::hidden_ask`]), each answered
//! in its box and played by the host ([`Loop::hidden_asked`], [`Loop::add_hidden_answer`]), then
//! the result window over the map ([`super::Hidden`]). A record's questions come with the record's
//! answers, which the record player gives ([`Loop::hidden_key`]).

use alloc::sync::Arc;

use h3_ui::message::Key;

use super::{Boxed, HiddenAsk, Loop, Phase, Start, Told, Unplayable};
use crate::reach::HiddenAsked;

impl Loop {
    /// The host's question `ask` in the hidden battle `battle` (E24 M8 T6c): known to the loop from
    /// 0 on (the battle's switch takes it, [`Loop::switch_out`]), and given to the switch under way
    /// for it; its box opens at its millisecond once the one before it closed.
    pub fn hidden_ask(&mut self, battle: u32, ask: &HiddenAsk) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).hidden.push((battle, ask.clone()));
        }
        if let Some(switching) = &mut self.switching
            && switching.phase == Phase::Hidden
            && switching.fight.battle == battle
        {
            switching.hidden.asks.push(ask.clone());
        }
    }

    /// The human's answer to a hidden battle's question that the host is to play (E24 M8 T6c):
    /// its box closed, the answer not given yet ([`Loop::add_hidden_answer`]); none else.
    #[must_use]
    pub const fn hidden_asked(&self) -> Option<HiddenAsked> {
        self.hidden_asked
    }

    /// The answer `asked` played by the host (E24 M8 T6c): listed with its facts (the loop run
    /// again asks it no more), the question cleared.
    pub fn add_hidden_answer(&mut self, asked: &HiddenAsked) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host)
                .hidden_answers
                .push((asked.battle, asked.k));
        }
        self.hidden_asked = None;
    }

    /// A hidden battle's result window left by its OK (E24 L4): gone, or standing under the boxes after
    /// it with its clip's last frame (recorded, `after-hidden` 860 to 1460).
    pub(super) fn hidden_result_left(&mut self) {
        let shown = self.drawn.clip.take();
        self.clip_close();
        let hidden = self.switching.as_ref().map(|s| &s.hidden);
        let result = hidden.filter(|h| !h.after.is_empty());
        self.drawn.under = result
            .and_then(|h| h.result.as_ref())
            .map(|r| Arc::clone(&r.dialog));
        self.drawn.clip = if self.drawn.under.is_some() {
            shown
        } else {
            None
        };
    }

    /// A hidden battle's boxes after its result window (E24 L4, [`super::Hidden::after`]), from its
    /// box `k` on at `t`: each opens with a pickup's sound, the map's return after the last.
    pub(super) fn hidden_told(&mut self, t: u32, k: usize) -> Result<(), Unplayable> {
        let told = (self.switching.as_ref()).and_then(|s| s.hidden.after.get(k));
        if let Some(told) = told.cloned() {
            self.pickup_sound(t);
            self.open_box(told, Told::HiddenBox(k));
            return Ok(());
        }
        (self.drawn.under, self.drawn.clip) = (None, None);
        (self.switching.take())
            .map(|switching| self.after_battle(t, switching))
            .transpose()
            .map(|_| ())
    }

    /// The key a record's answer presses in the open hidden battle's question (E24 M8 T6c: the
    /// record player's, `crate::director`): Enter for its OK, Escape for its Cancel; none for
    /// another box or a question without the record's answer.
    #[must_use]
    pub fn hidden_key(&self) -> Option<Key> {
        let Some(Boxed {
            told: Told::Hidden(k),
            ..
        }) = &self.boxed
        else {
            return None;
        };
        let ask = (self.switching.as_ref()).and_then(|s| s.hidden.asks.get(*k));
        ask.and_then(|a| a.answer).map(|ok| match ok {
            true => Key::Ok,
            false => Key::Cancel,
        })
    }
}

impl Start {
    /// The host's question `ask` in the hidden battle `battle` (E24 M8 T6c,
    /// [`Loop::hidden_ask`]), kept with the host's facts: the window's headless check plays it as
    /// the loop played it.
    pub fn add_hidden_ask(&mut self, battle: u32, ask: &HiddenAsk) {
        let host = self.host.get_or_insert_default();
        host.hidden.push((battle, ask.clone()));
    }

    /// The answer `asked` played by the host (E24 M8 T6c, [`Loop::add_hidden_answer`]), kept with
    /// the host's facts.
    pub fn add_hidden_answer(&mut self, asked: &HiddenAsked) {
        let host = self.host.get_or_insert_default();
        host.hidden_answers.push((asked.battle, asked.k));
    }
}
