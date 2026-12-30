//! A timed turn's clock on the map (E24 M5 T5 part five, *provisional*; `docs/epics/E24-design.md`
//! §5.32): the turn timer started at a human's start and stopped at its turn's end
//! (`turn_timer_start` 0x557D90, `turn_timer_stop` 0x557D60), its warnings from the tick every 60
//! ms (`turn_timer_poll` 0x557AF0: a line in the screen chat, `chat_system_message` 0x553960, and
//! `timeover.wav` unless the chat's last sample still plays), the chat aged at each view's draw
//! ([`Chat::draw`]: nothing drawn while a box or another screen is up, so the lines written
//! meanwhile show together at the map's next draw), and the turn's expiry at the adventure
//! manager's first message once its time is out (0x4087F3: GENRLTXT 202's box, its OK or its own
//! close 15 s on, then the turn's end without End Turn's question; a walk under way finishes first,
//! its steps inside the message that began it). A box opened with less than 15 s left closes by
//! itself 15 s on, and one open at the end by its style (`message_box_build` 0x4F6990,
//! `message_box_proc` 0x4F0906; survey `E16-timer-survey.md` §5): its caller's else, a question's
//! No. In play ([`TurnClock::hosted`]) the host's session ends the turn ([`Loop::expire`]): the box
//! open then is closed as the session's system answered it, no other box gets a deadline.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_ui::message::{self as boxes, Open};

use super::{ChatLine, Loop, Told, TurnTimer, Unplayable};
use crate::clock;

impl Loop {
    /// The turn timer started at `t` (`turn_timer_start`: its start and last warning now, the
    /// first warning a quarter of the limit on, half of one of a minute or less); the view's first
    /// start takes the host's time left ([`super::TurnClock::left`]), a start the host told its
    /// time left at that ([`Loop::timer_left`], E24 M8 T5c1) the host's.
    pub(super) fn timer_start(&mut self, t: u32) {
        let Some(clock) = &self.clock else {
            return;
        };
        let now = i64::from(t);
        let told = self.lefts.iter().find(|(at, _)| *at == t).map(|&(_, l)| l);
        let first = clock.left.filter(|_| !self.left_taken);
        let spent = match told.or(first) {
            Some(left) => i64::from(clock.limit) - i64::from(left.min(clock.limit)),
            None => 0,
        };
        self.left_taken = true;
        let start = now - spent;
        self.turn_timer = Some(TurnTimer {
            start,
            last: start,
            next: clock::first(clock.limit),
            at: t,
            held: false,
        });
    }

    /// The host's holds of the turn's timer due at `t`, in the order told (E24 M8 T6b3, design-m8
    /// §8.38: a level-up holding the game, the viewer's own or another player's, stops the
    /// server's turn's timer): a hold stops the timer running (no warning while it holds); a
    /// resume runs it again placed by the host's time left then, its start and its last warning
    /// moved on alike (`turn_timer_resume` 0x557DF0's way, the host's time in place of the
    /// pause's length).
    pub(super) fn timer_holds(&mut self, t: u32) {
        let (Some(clock), Some(timer)) = (&self.clock, &mut self.turn_timer) else {
            return;
        };
        for &(_, left) in self.holds.iter().filter(|(at, _)| *at == t) {
            let Some(left) = left else {
                timer.held = true;
                continue;
            };
            let spent = i64::from(clock.limit) - i64::from(left.min(clock.limit));
            let start = i64::from(t) - spent;
            timer.last += start - timer.start;
            timer.start = start;
            timer.held = false;
        }
    }

    /// The turn timer stopped (`turn_timer_stop`: the turn's end, the next player's turn).
    pub(super) fn timer_stop(&mut self) {
        self.turn_timer = None;
    }

    /// The warnings' poll at `t` (`turn_timer_poll`): with a next warning due (the clock its
    /// interval past the last), the time left `r`: negative, no more; else the warning `r` shows
    /// in the chat, the last warning now and the next by [`clock::next`]; its sound unless the
    /// chat's last sample still plays (`sample_query` 0x59A030 with 4: the warning's own sound, or
    /// the step sound looping on the same sample, category 0's: recorded, `seat-clock-walk`'s
    /// 58 199 silent under the walk's step sound).
    pub(super) fn poll_timer(&mut self, t: u32) {
        let (Some(clock), Some(timer)) = (&self.clock, &mut self.turn_timer) else {
            return;
        };
        let now = i64::from(t);
        if timer.held || timer.next == 0 || now - timer.last <= i64::from(timer.next) {
            return;
        }
        let Ok(left) = u32::try_from(timer.start + i64::from(clock.limit) - now) else {
            timer.next = 0;
            return;
        };
        timer.last = now;
        timer.next = clock::next(left, clock.limit);
        self.warned = Some((t, timer.next));
        self.chat.add(
            clock::Said::Warning(clock::warning(left)),
            self.rules.clock.entries,
        );
        let stepping = self
            .sound
            .as_ref()
            .is_some_and(crate::sound::Sound::stepping);
        let plays = self.chat_sample.is_some_and(|end| t < end || stepping);
        if !plays && let Some(sound) = &mut self.sound {
            sound.effect(t, &self.rules.clock.sound);
            self.chat_sample = Some(t.saturating_add(clock.sample.unwrap_or(0)));
        }
    }

    /// The chat's lines by their first draws, −1 not drawn yet (the timeline's `chat`).
    pub(super) fn chat_drawn(&self) -> Vec<i64> {
        self.chat
            .lines()
            .iter()
            .map(|l| l.drawn.unwrap_or(-1))
            .collect()
    }

    /// The chat at a view's draw at `t` ([`Chat::draw`](crate::clock::Chat::draw)): the lines it
    /// shows, those of the last draw when none changed nor a battle left others.
    pub(super) fn chat_draw(&mut self, t: u32) -> Arc<Vec<clock::Said>> {
        let clock = &self.rules.clock;
        let changed = self.chat.draw(i64::from(t), clock.life, clock.more);
        if core::mem::take(&mut self.chat_anew) || changed {
            Arc::new(self.chat.shown())
        } else {
            Arc::clone(&self.drawn.chat)
        }
    }

    /// The adventure manager's test at a message at `t` (0x4087F3, before anything else): once
    /// the turn's time is out (the time since the start past the limit, or the host's expiry),
    /// the expiry's box opens and the message is not handled. Whether it opened.
    pub(super) fn expires(&mut self, t: u32) -> bool {
        let (Some(clock), Some(timer)) = (&self.clock, &self.turn_timer) else {
            return false;
        };
        let out = if clock.hosted {
            self.expired_now(t)
        } else {
            i64::from(t) - timer.start > i64::from(clock.limit)
        };
        let mine = clock.expired.iter().find(|(c, _)| *c == self.player);
        let Some((_, expired)) = mine.or(clock.expired.first()).filter(|_| out) else {
            return false;
        };
        let expired = Arc::clone(expired);
        self.open_box(expired, Told::Expired);
        true
    }

    /// A box's deadline as it opens now (`message_box_build`): the expiry's 15 s; another's when
    /// it opens with less than that left in a timed turn the loop times itself (not a level-up's,
    /// whose own the hot seat leaves to MCL-Q75).
    pub(super) fn deadline(&self, told: &Told) -> Option<u32> {
        let clock = self.clock.as_ref()?;
        let at = self.now.saturating_add(self.rules.clock.deadline);
        if *told == Told::Expired {
            return Some(at);
        }
        let timer = self.turn_timer.as_ref()?;
        let end = timer.start + i64::from(clock.limit);
        let late = !clock.hosted && !matches!(told, Told::Level(_)) && i64::from(at) > end;
        late.then_some(at)
    }

    /// The open box timed out at `t`: its deadline come (`dialog_default_proc` 0x4F0FC0: 9999,
    /// its caller's else), or the turn's time out with no deadline (`message_box_proc` 0x4F09D3:
    /// by its style); the button its close takes ([`timed_out`]). In play the host's expiry closes
    /// any box but the expiry's at once, as the session's system answered it (none asked of the
    /// host again), and opens the expiry's. Nothing while the right button holds a popup or a text
    /// over the box, whose loop no time ends (`popup_run_held` 0x602A40): after its release. Whether
    /// the loop's turn was taken.
    ///
    /// # Errors
    /// As [`Loop::close_box`]'s.
    pub(super) fn box_timeout(&mut self, t: u32) -> Result<bool, Unplayable> {
        let (Some(boxed), Some(clock)) = (&self.boxed, &self.clock) else {
            return Ok(false);
        };
        if self.popup_held() || self.describing.is_some() {
            return Ok(false);
        }
        if boxed.told == Told::Expired || clock.hosted {
            let hosted_out = clock.hosted && boxed.told != Told::Expired && self.expired_now(t);
            if hosted_out {
                self.dismiss_box(t);
                return Ok(self.expires(t));
            }
            if boxed.deadline.is_some_and(|d| t >= d) {
                return self.close_box(t, timed_out(&boxed.open)).map(|()| true);
            }
            return Ok(false);
        }
        let over = self
            .turn_timer
            .as_ref()
            .is_some_and(|timer| i64::from(t) - timer.start > i64::from(clock.limit));
        let due = match boxed.deadline {
            Some(d) => t >= d,
            None => over && !matches!(boxed.told, Told::Level(_)),
        };
        if !due {
            return Ok(false);
        }
        let id = timed_out(&boxed.open);
        self.close_box(t, id).map(|()| true)
    }

    /// The loop's own dialogs at the turn's end the host told (E24 M6 T8, design-m6 §6.50: a
    /// cast's target dialog, Town Portal's town list, a Shipyard's boat dialog, whose procedures
    /// call the original's `dialog_proc_base` 0x41B1C0): the one open closes cancelled, nothing
    /// asked of the host (its session answered the decision, a cast sent nothing), and the
    /// expiry's box opens in the close's idle message. The target dialog's 732 box of a cancel is
    /// not shown: play's expiry closes any box at once ([`Loop::box_timeout`]). Whether one
    /// closed.
    ///
    /// # Errors
    /// As [`Loop::cast_closed`]'s.
    pub(super) fn dialog_timeout(&mut self, t: u32) -> Result<bool, Unplayable> {
        if !self.clock.as_ref().is_some_and(|c| c.hosted) || !self.expired_now(t) {
            return Ok(false);
        }
        if let Some(targeting) = self.targeting.take() {
            return self.cast_closed(t, &targeting.cast).map(|()| true);
        }
        if let Some(gating) = self.gating.take() {
            return self.gate_cancelled(t, &gating.cast).map(|()| true);
        }
        let Some(shipyarding) = self.shipyarding.take() else {
            return Ok(false);
        };
        self.drawn.shipyard = None;
        self.visited(t, shipyarding.find);
        Ok(true)
    }

    /// The open box and those waiting gone, nothing they do done (play: the host's session
    /// answered them at the turn's end). What a find's visit does to the map comes with the next
    /// turn told, by its record (E24 M8 T9, R5-2: a server's view lives on; `engine::played`'s
    /// [`between`](crate::engine::Played::between)); its marks, which no record tells, here, and
    /// what a battle's end held (E24 L4, [`Loop::raised_dismissed`]). A host's box is closed by the
    /// button its timing out takes ([`timed_out`]), so that who told it hears of it (R-join-5: Escape's
    /// question waited for ever).
    fn dismiss_box(&mut self, t: u32) {
        let before = [self.cursor.kind, self.cursor.frame];
        let boxed = self.boxed.take();
        [self.cursor.kind, self.cursor.frame] = boxed.as_ref().map_or(before, |b| b.cursor);
        match boxed.as_ref().map(|b| (&b.told, &b.open)) {
            Some((Told::Found(i, _), _)) => {
                self.mark(self.finds.get(*i).and_then(|f| f.marked));
            }
            Some((Told::Raised(_), _)) => self.raised_dismissed(t),
            Some((&Told::Host(k), open)) => self.host_closed(t, k, timed_out(open)),
            _ => {}
        }
        self.drawn.message = None;
        self.waiting.clear();
    }

    /// Whether the host ended the running timer's turn by its time at or before `t`: an expiry
    /// since the timer's start (E24 M8 T5c1, design-m8 §8.31: a server's view lives through many
    /// turns, an earlier turn's expiry none of the next's).
    fn expired_now(&self, t: u32) -> bool {
        self.turn_timer
            .is_some_and(|timer| (self.expired_at.iter()).any(|&at| timer.at <= at && at <= t))
    }

    /// The host's session ended the turn by its time at `t` (E24 M5 T5 part five: play's system
    /// actor): the expiry's box at the adventure manager's next message from then; one turn's
    /// first expiry kept (E24 M8 T5c1: each turn's).
    pub fn expire(&mut self, t: u32) {
        if !self.expired_at.contains(&t) {
            self.expired_at.push(t);
        }
    }

    /// The host told the time `left` (ms) at the start of the timer started at `at` (E24 M8 T5c1,
    /// design-m8 §8.31: a server runs the turn's clock from its own start of the turn, which the
    /// view's start follows by the wire's and the view's delay): that timer's start placed by it,
    /// as [`super::TurnClock::left`] places the first, the one running started then placed anew.
    pub fn timer_left(&mut self, at: u32, left: u32) {
        self.lefts.retain(|(a, _)| *a != at);
        self.lefts.push((at, left));
        if self.turn_timer.is_some_and(|timer| timer.at == at) {
            self.timer_start(at);
        }
    }

    /// The host stopped the turn's timer at `t` (E24 M8 T6b3, design-m8 §8.38: a level-up holds
    /// the game, the viewer's own or another player's): known to the loop from 0 on, the timer
    /// running then holds from `t` on (no warning) until the host's [`Loop::timer_resume`].
    pub fn timer_hold(&mut self, t: u32) {
        if !self.holds.contains(&(t, None)) {
            self.holds.push((t, None));
        }
    }

    /// The host's turn's timer ran again at `t` with `left` ms left (E24 M8 T6b3, design-m8 §8.38:
    /// the level-up answered): known to the loop from 0 on, the timer running then runs again
    /// from `t` placed by it.
    pub fn timer_resume(&mut self, t: u32, left: u32) {
        self.holds.retain(|&(at, l)| at != t || l.is_none());
        self.holds.push((t, Some(left)));
    }

    /// What the turn's timer running has left at `t`, ms, as the view counts it (E24 M8 T9, R6-4: a
    /// hot seat's held through a hidden battle runs again with it); none without one.
    #[must_use]
    pub fn timer_rest(&self, t: u32) -> Option<u32> {
        let (clock, timer) = self.clock.as_ref().zip(self.turn_timer)?;
        let left = timer.start + i64::from(clock.limit) - i64::from(t);
        Some(u32::try_from(left).unwrap_or(0))
    }

    /// The host's turn's timer ran `ms` through the battle `battle` it hosted (E24 M8 T6a,
    /// design-m8 §8.35: a server's runs on through a battle against monsters, SRV-Q31, and the
    /// battle takes none of the map's time): known to the loop from 0 on, the timer running at
    /// the battle's hand-over is moved on by it there.
    pub fn timer_ran(&mut self, battle: u32, ms: u32) {
        self.ran.retain(|(b, _)| *b != battle);
        self.ran.push((battle, ms));
    }

    /// The host's session kept a message at `t` on another player's turn (E24 M8 T5b2c3c,
    /// design-m8 §8.28; MCL-Q104 (b)): a box the viewer opened that shows then closes at `t` with
    /// its cancel ([`Hosted::kept`](crate::reach::Hosted::kept)); nothing without a host.
    pub fn keep(&mut self, t: u32) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).kept.push(t);
        }
    }

    /// The screen chat's lines now, oldest first (play: carried over into the next human's view,
    /// MCL-Q70).
    #[must_use]
    pub fn chat(&self) -> Vec<ChatLine> {
        self.chat.lines()
    }

    /// The millisecond the turn's timer was started, while it runs (play: the host's clock, held
    /// since the turn passed, runs again from then).
    #[must_use]
    pub fn timer_at(&self) -> Option<u32> {
        self.turn_timer.map(|timer| timer.at)
    }
}

/// The button a box's timing out takes (survey §5: a question's No; an OK box's OK;
/// *provisional*: a choice's random picture, styles 7 and 10, not built: its Cancel, else its OK).
pub(super) fn timed_out(open: &Open) -> u16 {
    let dialog = &open.message.dialog;
    [boxes::NO, boxes::CANCEL]
        .into_iter()
        .find(|&id| dialog.item(id).is_some())
        .unwrap_or(boxes::OK)
}

/// The battle `battle` handed over (E24 M8 T6a, design-m8 §8.35): `timer`, the one running then,
/// moved on by the host's time the battle took as `ran` tells it ([`Loop::timer_ran`]), its
/// start and its last warning as long before: a warning that fell inside the battle is due at
/// once, as the original's poll finds one after a pause (*provisional*). Nothing where the host
/// told none, or no timer runs.
pub(super) fn ran_through(ran: &[(u32, u32)], timer: Option<&mut TurnTimer>, battle: u32) {
    let ran = ran.iter().find(|(b, _)| *b == battle);
    if let (Some(&(_, ms)), Some(timer)) = (ran, timer) {
        timer.start -= i64::from(ms);
        timer.last -= i64::from(ms);
    }
}
