//! The map played forward as the window asks (E24 M2 T4a, *provisional*): the timeline's loop
//! ([`Loop`]) run from a start and the actions at their milliseconds, as far as the window's clock
//! needs, giving the changes of what the screen shows (the view's draw, the cursor and, since E24
//! M3 T2a, move hero's and next hero's states) with their
//! times. The window composes a change's frame ahead of its time and shows it when it falls due,
//! a change overtaken by a later one passed over (`h3-view window`'s way, E17 design §8.1).
//! `sequences` plays the same loop ([`crate::timeline::play`]), so each change is a frame the
//! headless check draws; past the actions the map stands still on, the loop's redraws and palette
//! steps going on. Actions at 0 are not played, as `play` leaves them.
//!
//! The player's input (M2 T4b) is given as it comes ([`Replay::give`]), at a millisecond after the
//! change shown: the loop may have run past it to find the next change, so each change keeps the
//! loop as it stood at its millisecond and the loop runs again from the latest one before the
//! action. Given so, the changes are the ones a headless play of every action gives.
//!
//! The sound's cues (E24 M2 T5) are kept apart from the changes, by their milliseconds, until
//! the window takes them as its clock reaches them ([`Replay::take_cues`]); the loop run again
//! from a change gives the cues after it again, and the ones handed out already are not given
//! twice.
//!
//! A computer's steps at speed 4 (E24 M4 T1b2) are drawn inside one millisecond: the change of
//! that millisecond carries each of those draws ([`Change::held`]), which the window shows on its
//! own clock before it.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::iter;

use crate::clock::{ChatLine, Said};
use crate::finds::{Gain, HeroShown};
use h3_map::model::Pos;
use h3_ui::message::MessageBox;
use h3_ui::town_gate::Open as TownGate;

use crate::live::{Buttons, Cast, Stack, TownListed};
use crate::popup::{Popup, PopupAsked};
use crate::reach::{
    AnswerAsked, BattleAsked, BookAsked, Closing, Fought, HeroAsked, HiddenAsked, LevelAsked,
    Looks, OverviewTown, Reach, RevisitAsked, ShipyardAsked, Stand, TargetAsked, ThievesAsked,
    TownAsked, WalkAsked, Ways, WaysAsked, WaysGiven,
};
use crate::sound::Cue;
use crate::timeline::screens::{Dig, DigAsked, Leave, ScreenAsked, Shut};
use crate::timeline::{
    Action, Answer, Attacked, Cursor, Defend, Draw, Found, Grafts, Grown, Hero, HiddenAsk, HostBox,
    HostClose, HostWalks, KingdomAsked, LevelBox, Loop, Move, NextTurn, Options, Rules, Sighted,
    Start, StepAsked, Typed, Unplayable,
};

/// What the screen shows from a millisecond on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The millisecond.
    pub t: u32,
    /// The view's draw.
    pub drawn: Draw,
    /// The cursor.
    pub cursor: Cursor,
    /// Move hero's and next hero's states (E24 M3 T2a).
    pub buttons: Buttons,
    /// What the screen showed inside the millisecond before this (E24 M4 T1b2: a computer's
    /// steps at speed 4 seen, each drawn once with no wait: [`Loop::take_held`]), in order.
    pub held: Vec<Change>,
}

impl Change {
    /// Whether a frame made for this change, its cursor drawn as `cursor`, shows `other` too, whose
    /// cursor would be drawn as `drawn`: the same draw, the same buttons (the panels' pictures:
    /// E24 M3 T7's review, F2-1, a change of the buttons alone was never presented) and the same
    /// cursor drawn; their milliseconds aside.
    #[must_use]
    pub fn shows(&self, cursor: Cursor, other: &Self, drawn: Cursor) -> bool {
        self.drawn == other.drawn && self.buttons == other.buttons && cursor == drawn
    }
}

/// The loop run forward on demand, the changes kept from the one shown on, each with the loop as
/// of its millisecond.
#[derive(Debug, Clone)]
pub struct Replay {
    /// The loop after 0, for a restart.
    first: Loop,
    actions: BTreeMap<u32, Vec<Action>>,
    l: Loop,
    /// The last millisecond run.
    t: u32,
    /// The changes before `now` still kept, in time order.
    kept: VecDeque<(Change, Loop)>,
    /// The latest change, as of `t`.
    now: (Change, Loop),
    /// The loop at the last few steps of [`STAND_MS`] it ran through with nothing changed, in time
    /// order: under a box or a popup the map may stand still for minutes, and an action given then
    /// runs the loop again from there, not from the change before all of it.
    stands: VecDeque<(u32, Loop)>,
    /// The cues at 0 (the map's screen's start), given again at each restart.
    first_cues: Vec<(u32, Cue)>,
    /// The cues not taken yet, in time order.
    cues: VecDeque<(u32, Cue)>,
    /// The cues taken: up to this millisecond, that many at it.
    taken: Option<(u32, usize)>,
    /// The cues the loop gave again at the last taken millisecond since it last ran again.
    again: usize,
    /// The tiles whose ways the loop looked at, however often it ran again.
    looks: Looks,
}

/// How often the loop is kept while nothing changes.
const STAND_MS: u32 = 500;
/// How many of those are kept: the oldest lies before the clock, half a second behind how far the
/// window looks ahead in play.
const STANDS: usize = 3;

/// The change the loop shows now, with the loop.
fn shown(l: &Loop, t: u32) -> (Change, Loop) {
    (
        Change {
            t,
            drawn: l.drawn().clone(),
            cursor: l.cursor(),
            buttons: l.buttons(),
            held: Vec::new(),
        },
        l.clone(),
    )
}

impl Replay {
    /// The map from `start`, with the actions at their milliseconds.
    ///
    /// # Errors
    /// Why the loop cannot start (the pointer over the view).
    pub fn new(
        rules: Rules,
        start: &Start,
        actions: BTreeMap<u32, Vec<Action>>,
    ) -> Result<Self, Unplayable> {
        let mut first = Loop::start(rules, start)?;
        let first_cues = first.take_cues();
        Ok(Self {
            l: first.clone(),
            now: shown(&first, 0),
            first,
            actions,
            t: 0,
            kept: VecDeque::new(),
            stands: VecDeque::new(),
            cues: first_cues.iter().cloned().collect(),
            first_cues,
            taken: None,
            again: 0,
            looks: Looks::default(),
        })
    }

    /// The loop started again from `start`, which holds since what the host answered to what the loop's
    /// start asked at 0 (E24 M8 T8a: the reach under a mouse that is over the map as the view opens;
    /// an answer given to the loop is run again from 1 on at the earliest): the changes kept forgotten,
    /// the actions given kept, the cues taken not given again.
    ///
    /// # Errors
    /// As [`Replay::new`]'s; nothing changed then.
    pub fn start_again(&mut self, rules: Rules, start: &Start) -> Result<(), Unplayable> {
        let again = Self::new(rules, start, self.actions.clone())?;
        *self = Self {
            taken: self.taken,
            ..again
        };
        self.rewind();
        Ok(())
    }

    /// Back to 0 (the changes kept forgotten; the actions given kept), the sound from its start:
    /// the cues at 0 given again.
    pub fn restart(&mut self) {
        self.taken = None;
        self.rewind();
    }

    /// The loop from 0 again, the cues not taken forgotten and the ones at 0 given again but the
    /// ones taken.
    fn rewind(&mut self) {
        self.l = self.first.clone();
        self.t = 0;
        self.kept.clear();
        self.stands.clear();
        self.now = shown(&self.first, 0);
        self.cues.clear();
        self.again = 0;
        let first = self.first_cues.clone();
        self.keep_cues(first);
    }

    /// The cues the loop gave, but the ones taken already (the loop run again gives them again).
    fn keep_cues(&mut self, cues: Vec<(u32, Cue)>) {
        for (t, cue) in cues {
            if let Some((taken, n)) = self.taken {
                if t < taken {
                    continue;
                }
                if t == taken && self.again < n {
                    self.again += 1;
                    continue;
                }
            }
            self.cues.push_back((t, cue));
        }
    }

    /// The cues up to `t` not taken yet, in order, the loop run to `t` first.
    ///
    /// # Errors
    /// As [`Replay::at`].
    pub fn take_cues(&mut self, t: u32) -> Result<Vec<(u32, Cue)>, (u32, Unplayable)> {
        self.run_to(t)?;
        let due = self.cues.iter().take_while(|(c, _)| *c <= t).count();
        let out: Vec<(u32, Cue)> = self.cues.drain(..due).collect();
        let at_t = out.iter().filter(|(c, _)| *c == t).count();
        self.taken = match self.taken {
            Some((taken, n)) if taken == t => Some((t, n + at_t)),
            Some((taken, n)) if taken > t => Some((taken, n)),
            _ => Some((t, at_t)),
        };
        Ok(out)
    }

    /// The battles the map handed over up to the furthest millisecond run (E24 M4 T5b1,
    /// [`Loop::battles`]): each at its millisecond, with the record's number of the `GameEvents`
    /// that began it.
    #[must_use]
    pub fn battles(&self) -> &[(u32, u32)] {
        self.l.battles()
    }

    /// Whether the battle `battle` was handed over by a switch as far as the loop ran (E24 M5
    /// T6a, [`Loop::switched`]): else by a plain cut.
    #[must_use]
    pub fn switched(&self, battle: u32) -> bool {
        self.l.switched(battle)
    }

    /// The map as far as it ran (E24 M8 T9, R3-9: compared with its view).
    #[must_use]
    pub fn map(&self) -> &Loop {
        &self.l
    }

    /// The last millisecond run.
    #[must_use]
    pub fn ran(&self) -> u32 {
        self.t
    }

    /// The actions at their milliseconds, the ones given among them.
    #[must_use]
    pub fn actions(&self) -> &BTreeMap<u32, Vec<Action>> {
        &self.actions
    }

    /// An action given at `t` (the player's, live: at least 1, after the change shown), after the
    /// ones at `t` already: when the loop ran `t`, it runs again from the latest change kept
    /// before `t` (from 0 when none is: a time not after the change shown), the changes from `t`
    /// on forgotten.
    pub fn give(&mut self, t: u32, action: Action) {
        let t = t.max(1);
        self.actions.entry(t).or_default().push(action);
        self.again_from(t);
    }

    /// The loop to run again from the latest change kept before `t` (from 0 when none is), the
    /// changes from `t` on forgotten; nothing when it has not run `t` yet.
    fn again_from(&mut self, t: u32) {
        if t > self.t {
            return;
        }
        while self.now.0.t >= t {
            match self.kept.pop_back() {
                Some(earlier) => self.now = earlier,
                None => {
                    self.rewind();
                    return;
                }
            }
        }
        self.stands.retain(|(at, _)| *at < t);
        let still = self.stands.back().filter(|(at, _)| *at > self.now.0.t);
        let (from, l) = still.map_or((self.now.0.t, &self.now.1), |(at, l)| (*at, l));
        (self.t, self.l) = (from, l.clone());
        self.cues.retain(|(c, _)| *c <= from);
        self.again = 0;
    }

    /// The host's session ended the turn by its time at `t` (E24 M5 T5 part five,
    /// [`Loop::expire`]): known to the loop from 0 on, it runs again from the latest change kept
    /// before `t`, as [`Replay::add_turns`] makes it.
    pub fn expire(&mut self, t: u32) {
        self.each(|l| l.expire(t));
        self.again_from(t.max(1));
    }

    /// The host told the time `left` (ms) at the start of the timer started at `at` (E24 M8 T5c1,
    /// [`Loop::timer_left`]): known to the loop from 0 on, it runs again from the latest change
    /// kept before `at`.
    pub fn timer_left(&mut self, at: u32, left: u32) {
        self.each(|l| l.timer_left(at, left));
        self.again_from(at.max(1));
    }

    /// The host's turn's timer ran `ms` through the battle `battle` it hosted (E24 M8 T6a,
    /// [`Loop::timer_ran`]): given before the battle's result ([`Replay::add_battle`]), which runs
    /// the loop again from before its hand-over.
    pub fn timer_ran(&mut self, battle: u32, ms: u32) {
        self.each(|l| l.timer_ran(battle, ms));
    }

    /// The host stopped the turn's timer at `t` (E24 M8 T6b3, [`Loop::timer_hold`]): known to the
    /// loop from 0 on, it runs again from the latest change kept before `t`.
    pub fn timer_hold(&mut self, t: u32) {
        self.each(|l| l.timer_hold(t));
        self.again_from(t.max(1));
    }

    /// What the turn's timer running has left at `t` ([`Loop::timer_rest`]).
    #[must_use]
    pub fn timer_rest(&self, t: u32) -> Option<u32> {
        self.l.timer_rest(t)
    }

    /// The host's turn's timer ran again at `t` with `left` ms left (E24 M8 T6b3,
    /// [`Loop::timer_resume`]): known to the loop from 0 on, it runs again from the latest change
    /// kept before `t`.
    pub fn timer_resume(&mut self, t: u32, left: u32) {
        self.each(|l| l.timer_resume(t, left));
        self.again_from(t.max(1));
    }

    /// The viewer's hosted level-up `key` answered by the server's default at `t` with `offer`
    /// (E24 M8 T6b3, [`Loop::level_out`]), given with its next levels ([`Replay::add_level`],
    /// which runs the loop again from before it).
    pub fn level_out(&mut self, t: u32, key: (usize, u8), offer: usize) {
        self.each(|l| l.level_out(t, key, offer));
    }

    /// The host's end of the wait after the battle `battle` at `t` (E24 M8 T6b3,
    /// [`Loop::wait_end`]): known to the loop from 0 on, it runs again from the latest change kept
    /// before `t`.
    pub fn wait_end(&mut self, battle: u32, t: u32) {
        self.each(|l| l.wait_end(battle, t));
        self.again_from(t.max(1));
    }

    /// The open level-up's dialog the host is to answer as far as the loop ran (E24 M8 T6b3,
    /// [`Loop::level_open`]).
    #[must_use]
    pub fn level_open(&self) -> Option<(usize, u8)> {
        self.l.level_open()
    }

    /// Whether a battle of the viewer's is under way as far as the loop ran ([`Loop::fights`]).
    #[must_use]
    pub const fn fights(&self) -> bool {
        self.l.fights()
    }

    /// Whether a hidden battle's question is open as far as the loop ran ([`Loop::hidden_open`]).
    #[must_use]
    pub fn hidden_open(&self) -> bool {
        self.l.hidden_open()
    }

    /// The battle whose wait shows as far as the loop ran (E24 M8 T6b3, [`Loop::wait_open`]).
    #[must_use]
    pub fn wait_open(&self) -> Option<u32> {
        self.l.wait_open()
    }

    /// The host's session kept a message at `t` on another player's turn (E24 M8 T5b2c3c,
    /// [`Loop::keep`]): known to the loop from 0 on, it runs again from the latest change kept
    /// before `t`, a box the viewer opened closing there.
    pub fn keep(&mut self, t: u32) {
        self.each(|l| l.keep(t));
        self.again_from(t.max(1));
    }

    /// The screen chat's lines as far as the loop ran (E24 M5 T5 part five, [`Loop::chat`]).
    #[must_use]
    pub fn chat(&self) -> Vec<ChatLine> {
        self.l.chat()
    }

    /// A chat line from outside the loop at `t` (E24 M8 T5b2c4b, [`Loop::hear`]): known to the
    /// loop from 0 on, it runs again from the latest change kept before `t`.
    pub fn hear(&mut self, t: u32, said: &Said) {
        self.each(|l| l.hear(t, said.clone()));
        self.again_from(t.max(1));
    }

    /// The chat as the battle handed over at `t` left it (E24 M8, [`Loop::chat_left`]): given
    /// before the battle's result ([`Replay::add_battle`]) or without one, it is known to the loop
    /// from 0 on, which runs again from the latest change kept before `t`.
    pub fn chat_left(&mut self, t: u32, lines: &[ChatLine]) {
        self.each(|l| l.chat_left(t, lines.to_vec()));
        self.again_from(t.max(1));
    }

    /// What the host told of the map at `t` (E24 M8 T9, [`Loop::learn`]): known to the loop from 0
    /// on, it runs again from the latest change kept before `t`.
    pub fn learn(&mut self, t: u32, told: &Sighted) {
        self.each(|l| l.learn(t, told.clone()));
        self.again_from(t.max(1));
    }

    /// What a window over the map changed in the map's status window at `t` while it stays open
    /// (E24 M6 T9, [`Loop::enlist`]): known to the loop from 0 on, it runs again from the latest
    /// change kept before `t`.
    pub fn enlist(&mut self, t: u32, gain: Gain) {
        self.each(|l| l.enlist(t, gain));
        self.again_from(t.max(1));
    }

    /// What the answer to a turn's start's question changed of a hero's status, told at `t` (E24
    /// M6, [`Loop::equipped`]): known to the loop from 0 on, it runs again from the latest change
    /// kept before `t`.
    pub fn equipped(&mut self, t: u32, hero: (u8, HeroShown)) {
        self.each(|l| l.equipped(t, hero));
        self.again_from(t.max(1));
    }

    /// What the hints read with the hero of `stand` (E24 L1, [`Loop::add_hints`]), given just before
    /// its reach ([`Replay::add_reach`], from whose question the loop runs again).
    pub fn add_hints(&mut self, stand: Stand, learnt: &Arc<crate::hover::Learnt>) {
        self.each(|l| l.add_hints(stand, learnt));
    }

    /// The viewer's treasury `have` as the engine tells it from `t` on (E24 L1, [`Loop::treasury`]):
    /// known to the loop from 0 on, it runs again from the latest change kept before `t`.
    pub fn treasury(&mut self, t: u32, have: [i32; 7]) {
        self.each(|l| l.treasury(t, have));
        self.again_from(t.max(1));
    }

    /// Whether the viewer's quest log lists a quest, `lit`, as the engine tells it from `t` on (E24
    /// L9, [`Loop::log_lit`]), as [`Replay::treasury`].
    pub fn log_lit(&mut self, t: u32, lit: bool) {
        self.each(|l| l.log_lit(t, lit));
        self.again_from(t.max(1));
    }

    /// The earliest question the host is asked as far as the loop ran (E24 L1,
    /// [`Loop::asked_at`]).
    #[must_use]
    pub fn asked_at(&self) -> Option<u32> {
        self.l.asked_at()
    }

    /// The lines typed in the view as far as the loop ran (E24 M8 T5b2c4b, [`Loop::typed`]).
    #[must_use]
    pub fn typed(&self) -> &[(u32, Typed)] {
        self.l.typed()
    }

    /// The questions among the turns' starts' boxes answered as far as the loop ran (E24 M6,
    /// [`Loop::start_answers`]).
    #[must_use]
    pub fn start_answers(&self) -> &[(u32, bool)] {
        self.l.start_answers()
    }

    /// Whether the chat edit is open as far as the loop ran (E24 M8 T5b2c4b, [`Loop::chatting`]).
    #[must_use]
    pub fn chatting(&self) -> bool {
        self.l.chatting()
    }

    /// The millisecond the turn's timer was started as far as the loop ran, while it runs (E24 M5
    /// T5 part five, [`Loop::timer_at`]).
    #[must_use]
    pub fn timer_at(&self) -> Option<u32> {
        self.l.timer_at()
    }

    /// The millisecond End Turn's change asked the host for the turns after it, as far as the loop
    /// ran (E24 M5 T3b, [`Loop::turns_asked`]).
    #[must_use]
    pub fn turns_asked(&self) -> Option<u32> {
        self.l.turns_asked()
    }

    /// What a server's host grafted onto the turns so far (E24 M8 T5b1, [`Loop::grafts`]): the
    /// same in every kept loop ([`Replay::grow_turns`] tells each).
    #[must_use]
    pub fn grafts(&self) -> &Grafts {
        self.l.grafts()
    }

    /// The turns' starts the host gives after the known ones (E24 M5 T3b: the hot seat's session
    /// played the End Turn asked at `t`), known to the loop from 0 on: it runs again from the
    /// latest change kept before `t` (from 0 when none is), as an action given at `t` makes it.
    pub fn add_turns(&mut self, t: u32, turns: &[NextTurn]) {
        self.each(|l| l.add_turns(turns));
        self.again_from(t.max(1));
    }

    /// The turns a server's host grew at `g` (E24 M8 T5b1: another player's turn under way grown,
    /// the turns after it, [`Loop::grow_turns`]), known to the loop from 0 on: it runs again from
    /// the latest change kept before `g`, nothing of them taken before `g`.
    pub fn grow_turns(&mut self, g: u32, turns: &[NextTurn]) {
        self.each(|l| l.grow_turns(g, turns));
        self.again_from(g.max(1));
    }

    /// What is grafted on at `g` next ([`Replay::grow_turns`]) laid at once ([`Loop::overtake`]); the
    /// grafts so, for the headless check.
    pub fn overtake(&mut self, g: u32) -> Vec<u32> {
        self.each(|l| l.overtake(g));
        self.l.overtaken()
    }

    /// The End Turn asked at `t` refused by the engine (E24 M5 T8, F3, R3-1), the loop run again
    /// from before it: the view goes on as it was.
    pub fn refuse_turns(&mut self, t: u32) {
        self.each(|l| l.refuse_turns(t));
        self.again_from(t.max(1));
    }

    /// The box `dialog` told by the host at `t` (E24 M8 T8b, [`Loop::say_box`]), after the turns
    /// told so far, closing by itself after `ms`, its close giving `adds` ([`HostBox::adds`]): known to the loop from 0 on, it runs again from
    /// the latest change kept before `t`. The box as told, for the headless check.
    pub fn say_box(
        &mut self,
        t: u32,
        dialog: Arc<MessageBox>,
        (ms, adds): (Option<u32>, [i32; 7]),
    ) -> HostBox {
        self.tell_box(
            t,
            HostBox {
                at: t.max(self.l.grafted_at()),
                after: self.l.told_turns(),
                dialog,
                ms,
                adds,
                own: false,
            },
        )
    }

    /// The viewer's own question `dialog` over the map at `t` ([`HostBox::own`]: Escape's), else as
    /// [`Replay::say_box`]'s.
    pub fn ask_box(&mut self, t: u32, dialog: Arc<MessageBox>) -> HostBox {
        self.tell_box(
            t,
            HostBox {
                at: t.max(self.l.grafted_at()),
                after: self.l.told_turns(),
                dialog,
                ms: None,
                adds: [0; 7],
                own: true,
            },
        )
    }

    /// `said`, told at `t`, known to the loop from 0 on, run again from before it.
    fn tell_box(&mut self, t: u32, said: HostBox) -> HostBox {
        self.each(|l| l.say_box(said.clone()));
        self.again_from(t.max(1));
        said
    }

    /// The host's word at `t` that it opens something over the map, its hero there selected with
    /// `on`, once what the turns told so far still show is over (E24 M8, MCL-Q193,
    /// [`Loop::show_walks`]): known to the loop from 0 on, it runs again from the latest change kept
    /// before `t`; the map is settled then ([`Replay::settled`]). The word as told, for the headless
    /// check.
    pub fn show_walks(&mut self, t: u32, on: Option<Attacked>) -> HostWalks {
        let after = self.l.told_turns();
        let at = t.max(self.l.grafted_at());
        let walks = HostWalks { at, after, on };
        self.each(|l| l.show_walks(walks));
        self.again_from(t.max(1));
        walks
    }

    /// Whether a walk of another's shows that leads to what opens on the waiting viewer's screen, as far
    /// as the loop ran: a key or a button down ends it (E24 M8, design-m8 §8.69).
    #[must_use]
    pub fn leads(&self) -> bool {
        self.l.opens_next(self.t)
    }

    /// The last town's warning `dialog` of the End Turn whose change asked the host at `t` (E24 M8
    /// T8b, [`Loop::warn_turns`]), the loop run again from before it.
    pub fn warn_turns(&mut self, t: u32, dialog: &Arc<MessageBox>) {
        self.each(|l| l.warn_turns(t, Arc::clone(dialog)));
        self.again_from(t.max(1));
    }

    /// Whether a box of the host's is open as far as the loop ran.
    #[must_use]
    pub fn box_told(&self) -> bool {
        self.l.box_told()
    }

    /// The close of the host's box `k` at or before `t`: its millisecond and its button.
    #[must_use]
    pub fn box_closed(&self, k: usize, t: u32) -> Option<(u32, u16)> {
        let closed = self.l.boxes_closed().iter();
        let own = closed.filter(|&&(of, at, _): &&HostClose| of == k && at <= t);
        own.map(|&(_, at, id)| (at, id)).next()
    }

    /// Whether the map stands idle at `t` with everything the host told shown (E24 M8 T8b,
    /// [`Loop::settled`]), as of the latest change at or before `t`.
    ///
    /// # Errors
    /// As [`Replay::at`].
    pub fn settled(&mut self, t: u32) -> Result<bool, (u32, Unplayable)> {
        Ok(self.latest(t)?.1.settled(t))
    }

    /// The millisecond the System Options button asked the host for its dialog as far as the loop
    /// ran (E27 M5 T1b, [`Loop::dialog_asked`]).
    #[must_use]
    pub fn dialog_asked(&self) -> Option<u32> {
        self.l.dialog_asked()
    }

    /// The host's own dialog opened over the map at `t` (E24 M8, [`Loop::open_dialog`]), known to the
    /// loop until [`Replay::close_dialog`].
    pub fn open_dialog(&mut self, t: u32) {
        self.each(|l| l.open_dialog(t));
        self.again_from(t.max(1));
    }

    /// Whether that dialog is Save's screen, by its key ([`Loop::save_asked`]; E24 M8).
    #[must_use]
    pub const fn save_asked(&self) -> bool {
        self.l.save_asked()
    }

    /// The dialog asked at `t` closed by the host (E27 M5 T1b, [`Loop::close_dialog`]), known to
    /// the loop from 0 on; with `closing` (its close's millisecond and the mouse's point: E27 M5
    /// T2b1; the box after it: E27 M5 T7) the loop runs again from the latest change kept before
    /// the close, which draws the screen whole at it.
    pub fn close_dialog(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_dialog(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The system options from the millisecond `at` on (E24 M8 T10, [`Loop::set_options`]: a hosted
    /// dialog's close), known to the loop from 0 on; it runs again from the latest change kept
    /// before `at`.
    pub fn set_options(&mut self, at: u32, options: Options) {
        let at = at.max(1);
        self.each(|l| l.set_options(at, options));
        self.again_from(at);
    }

    /// The town screen asked of the host as far as the loop ran (E24 M7 T3a,
    /// [`Loop::town_asked`]).
    #[must_use]
    pub fn town_asked(&self) -> Option<TownAsked> {
        self.l.town_asked()
    }

    /// The town screen asked at `t` closed by the host (E24 M7 T3a, [`Loop::close_town`]), the
    /// loop run again from the latest change kept before the close as after a dialog's.
    pub fn close_town(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_town(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The hero screen asked of the host as far as the loop ran (E24 M6 T3c1b,
    /// [`Loop::hero_asked`]).
    #[must_use]
    pub fn hero_asked(&self) -> Option<HeroAsked> {
        self.l.hero_asked()
    }

    /// The hero screen asked at `t` closed by the host (E24 M6 T3c1b, [`Loop::close_hero`]), the
    /// loop run again from the latest change kept before the close as after a dialog's.
    pub fn close_hero(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_hero(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The spell book asked of the host as far as the loop ran (E24 M6 T5c2,
    /// [`Loop::book_asked`]).
    #[must_use]
    pub fn book_asked(&self) -> Option<BookAsked> {
        self.l.book_asked()
    }

    /// The spell book asked at `t` closed by the host (E24 M6 T5c2, [`Loop::close_book`]), the
    /// loop run again from the latest change kept before the close as after a dialog's.
    pub fn close_book(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_book(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The host's cast at the hosted book's close (E24 M6 T5f1, [`Loop::add_cast`]; since E24 M6
    /// T5f2 with Town Portal's list laid out) given to every loop kept, before its
    /// [`Replay::close_book`], which runs the loop again.
    pub fn add_cast(
        &mut self,
        cast: &Cast,
        laid: Option<&Arc<MessageBox>>,
        gate: Option<&Arc<TownGate>>,
    ) {
        self.each(|l| l.add_cast(cast.clone(), laid.cloned(), gate.cloned()));
    }

    /// The plain view of the world asked of the host as far as the loop ran (E24 M6 T9,
    /// [`Loop::world_asked`]).
    #[must_use]
    pub const fn world_asked(&self) -> Option<u32> {
        self.l.world_asked()
    }

    /// The plain view of the world asked at `t` closed by the host (E24 M6 T9,
    /// [`Loop::close_world`]), the loop run again from the latest change kept before the close as
    /// after a dialog's.
    pub fn close_world(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_world(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The adventure options, the puzzle map or the scenario information asked of the host as far
    /// as the loop ran (E24 L8, [`Loop::screen_asked`]).
    #[must_use]
    pub const fn screen_asked(&self) -> Option<ScreenAsked> {
        self.l.screen_asked()
    }

    /// What the player left the game for by N or L, as far as the loop ran ([`Loop::left_for`]).
    #[must_use]
    pub const fn left_for(&self) -> Option<(u32, Leave)> {
        self.l.left_for()
    }

    /// The window asked at `t` closed by the host as `shut` says ([`Loop::close_screen`]), the loop
    /// run again from the latest change kept before the close as after a dialog's.
    pub fn close_screen(&mut self, t: u32, shut: Shut, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_screen(t, shut, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The host has the others' turns before the viewer's that begins after the view's first `turns`
    /// (E24 L8b, [`Loop::host_replays`]).
    pub fn host_replays(&mut self, turns: usize) {
        self.each(|l| l.host_replays(turns));
    }

    /// The quest log asked of the host as far as the loop ran (E24 L9, [`Loop::quests_asked`]).
    #[must_use]
    pub const fn quests_asked(&self) -> Option<u32> {
        self.l.quests_asked()
    }

    /// The quest log asked at `t` closed by the host (E24 L9, [`Loop::close_quests`]), the loop run
    /// again from the latest change kept before the close as after a dialog's.
    pub fn close_quests(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_quests(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The Kingdom Overview asked of the host as far as the loop ran (E24 L10,
    /// [`Loop::kingdom_asked`]).
    #[must_use]
    pub const fn kingdom_asked(&self) -> Option<KingdomAsked> {
        self.l.kingdom_asked()
    }

    /// The Kingdom Overview asked at `t` closed by the host (E24 L10, [`Loop::close_kingdom`]), the
    /// loop run again from the latest change kept before the close as after a dialog's.
    pub fn close_kingdom(&mut self, t: u32, closing: Option<Closing>, town: Option<OverviewTown>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_kingdom(t, closing.clone(), town));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The dig asked of the host as far as the loop ran (E24 L8, [`Loop::dig_asked`]).
    #[must_use]
    pub const fn dig_asked(&self) -> Option<DigAsked> {
        self.l.dig_asked()
    }

    /// What the dig `asked` tells ([`Loop::add_dig`]), the loop run again from it.
    pub fn add_dig(&mut self, asked: &DigAsked, dig: &Arc<Dig>) {
        self.each(|l| l.add_dig(asked, Arc::clone(dig)));
        self.again_from(asked.at.max(1));
    }

    /// The puzzle map over the view of the world opened or closed at `t`
    /// ([`Loop::puzzle_over_world`]), the loop run again from it.
    pub fn puzzle_over_world(&mut self, t: u32, open: bool) {
        self.each(|l| l.puzzle_over_world(t, open));
        self.again_from(t.max(1));
    }

    /// The window's focus lost or regained at `t` (E24 M6 T9, [`Loop::focus`]), the loop run again
    /// from it.
    pub fn focus(&mut self, t: u32, on: bool) {
        self.each(|l| l.focus(t, on));
        self.again_from(t.max(1));
    }

    /// How long a hot seat's cover's sound is heard from `t` on (E24 M6 T9, [`Loop::cover_heard`]),
    /// the loop run again from it.
    pub fn cover_heard(&mut self, t: u32, length: Option<u32>) {
        self.each(|l| l.cover_heard(t, length));
        self.again_from(t.max(1));
    }

    /// The mouse-over's facts as far as the loop ran (E24 L3: play's popup of a tile).
    #[must_use]
    pub fn hover(&self) -> Option<&crate::hover::Hover> {
        self.l.hover()
    }

    /// How long a monolith's sound is heard from `t` on (E24 L1, [`Loop::leap_heard`]), the loop run
    /// again from it.
    pub fn leap_heard(&mut self, t: u32, length: Option<u32>) {
        self.each(|l| l.leap_heard(t, length));
        self.again_from(t.max(1));
    }

    /// The popup asked of the host as far as the loop ran (E24 M6 T9, [`Loop::popup_asked`]).
    #[must_use]
    pub const fn popup_asked(&self) -> Option<PopupAsked> {
        self.l.popup_asked()
    }

    /// How far the map is behind what its host told as far as the loop ran (E24 L3, [`Loop::behind`]).
    #[must_use]
    pub fn behind(&self) -> Option<u32> {
        self.l.behind()
    }

    /// The popup asked given by the host (E24 M6 T9, [`Loop::give_popup`]), the loop run again from
    /// the millisecond it shows from.
    pub fn give_popup(&mut self, popup: &Popup) {
        self.each(|l| l.give_popup(popup.clone()));
        self.again_from(popup.at.max(1));
    }

    /// Whether the dialog over the map takes Enter and Escape as far as the loop ran (E24 M6 T6b,
    /// [`Loop::box_keys`]: Town Portal's town list, a cast's target dialog).
    #[must_use]
    pub const fn box_keys(&self) -> bool {
        self.l.box_keys()
    }

    /// Play's cast at a target chosen asked of the host as far as the loop ran (E24 M6 T5f2,
    /// [`Loop::target_asked`]).
    #[must_use]
    pub fn target_asked(&self) -> Option<TargetAsked> {
        self.l.target_asked()
    }

    /// The host's answer to the target `asked` (E24 M6 T5f2, [`Loop::add_target`]) given to every
    /// loop kept, the loop run again from before the choice.
    pub fn add_target(&mut self, asked: &TargetAsked, cast: &Cast, laid: Option<&Arc<MessageBox>>) {
        self.each(|l| l.add_target(asked, cast.clone(), laid.cloned()));
        self.again_from(asked.at.max(1));
    }

    /// The Thieves' Guild's window asked of the host as far as the loop ran (E24 M7 T6b4,
    /// [`Loop::thieves_asked`]).
    #[must_use]
    pub fn thieves_asked(&self) -> Option<&ThievesAsked> {
        self.l.thieves_asked()
    }

    /// The Thieves' Guild's window asked at `t` closed by the host (E24 M7 T6b4,
    /// [`Loop::close_thieves`]), the loop run again from the latest change kept before the close
    /// as after a dialog's.
    pub fn close_thieves(&mut self, t: u32, closing: Option<Closing>) {
        let at = closing.as_ref().map(|c| c.at);
        self.each(|l| l.close_thieves(t, closing.clone()));
        if let Some(at) = at {
            self.again_from(at.max(1));
        }
    }

    /// The walk asked of the host as far as the loop ran (E24 M5 T4a, [`Loop::walk_asked`]).
    #[must_use]
    pub fn walk_asked(&self) -> Option<&WalkAsked> {
        self.l.walk_asked()
    }

    /// What `grown` tells grafted on every loop kept (E24 M8 T2b3b2, [`Loop::tell`]): the objects
    /// play's view was told since the start, under the shroud until the reveal that told them;
    /// the host's walks or turns given next run the loop again.
    pub fn tell(&mut self, grown: &Grown) {
        self.each(|l| l.tell(grown));
    }

    /// The engine's walks and their finds the host gives for the walk asked at `t` (E24 M5 T4a:
    /// it played its `MoveHero`), known to the loop from 0 on: it runs again from the latest
    /// change kept before `t`, as [`Replay::add_turns`] makes it.
    pub fn add_walks(&mut self, t: u32, moves: &[Move], finds: &[Found]) {
        self.each(|l| l.add_walks(moves, finds));
        self.again_from(t.max(1));
    }

    /// The finds of the visits that go on after their guard's (E24 L4, [`Loop::add_finds`]), given
    /// just before what ended it, which the loop is run again for.
    pub fn add_finds(&mut self, finds: &[Found]) {
        self.each(|l| l.add_finds(finds));
    }

    /// The next step of the streamed walk under way, or its stop, asked of the host as far as the
    /// loop ran (E24's last task, L7, [`Loop::step_asked`]).
    #[must_use]
    pub const fn step_asked(&self) -> Option<StepAsked> {
        self.l.step_asked()
    }

    /// How long a step of the viewer's walk takes (L7, [`Loop::step_ms`]).
    #[must_use]
    pub fn step_ms(&self) -> u32 {
        self.l.step_ms()
    }

    /// Whether a message that ends the streamed walk under way waits, as far as the loop ran (L7,
    /// [`Loop::stopping`]).
    #[must_use]
    pub fn stopping(&self) -> bool {
        self.l.stopping()
    }

    /// The engine's walks with what the host told of the one under way by `t`, and the finds its end
    /// tells (L7, [`Loop::tell_walk`]), the loop run again from before `t`.
    pub fn tell_walk(&mut self, t: u32, moves: &Arc<Vec<Move>>, finds: &[Found]) {
        self.each(|l| l.tell_walk(moves, finds));
        self.again_from(t.max(1));
    }

    /// The walk `asked` refused by the engine (E24 M5 T4a), the loop run again from before it.
    pub fn refuse_walk(&mut self, asked: &WalkAsked) {
        self.each(|l| l.refuse_walk(asked));
        self.again_from(asked.at.max(1));
    }

    /// The millisecond and the stand whose reach is asked of the host as far as the loop ran (E24
    /// M5 T4a, [`Loop::reach_asked`]).
    #[must_use]
    pub fn reach_asked(&self) -> Option<(u32, Stand)> {
        self.l.reach_asked()
    }

    /// The reach of `stand` the host gives for the question asked at `t` (E24 M5 T4a), the loop
    /// run again from before it.
    pub fn add_reach(&mut self, t: u32, stand: Stand, reach: &Arc<Reach>) {
        self.each(|l| l.add_reach(stand, reach));
        self.again_from(t.max(1));
    }

    /// The ways asked of the host as far as the loop ran (E24 M8, [`Loop::ways_asked`]), once a
    /// stand: a loop that runs again to before they came asks for them again.
    #[must_use]
    pub fn ways_asked(&self) -> Option<WaysAsked> {
        let asked = self.l.ways_asked();
        asked.filter(|asked| !self.l.ways().told(asked.stand))
    }

    /// A stand's ways the host gives (E24 M8), known from their millisecond on, the loop run again
    /// from before it.
    pub fn add_ways(&mut self, given: WaysGiven) {
        let at = given.asked.at;
        let mut ways = Arc::clone(self.l.ways());
        Arc::make_mut(&mut ways).give(given, &mut self.looks);
        self.each(|l| l.set_ways(&ways));
        self.again_from(at.max(1));
    }

    /// The ways given so far as they are kept, for the host's facts ([`crate::reach::Hosted::ways`]).
    #[must_use]
    pub fn ways(&self) -> &Ways {
        self.l.ways()
    }

    /// The destinations of the viewer's heroes as far as the loop ran (E24 M8, [`Loop::goals`]).
    #[must_use]
    pub fn goals(&self) -> &[(u8, Pos)] {
        self.l.goals()
    }

    /// The last battle against the waiting viewer that began, as far as the loop ran (E24 M8 T10,
    /// [`Loop::called`]).
    #[must_use]
    pub const fn called(&self) -> Option<(u32, u32)> {
        self.l.called()
    }

    /// The last turn begun in a server's view, as far as the loop ran (E24 M8,
    /// [`Loop::turned`]).
    #[must_use]
    pub const fn turned(&self) -> Option<(u32, bool)> {
        self.l.turned()
    }

    /// The ally's town asked of the host as far as the loop ran (E24 M8 T10,
    /// [`Loop::ally_asked`]).
    #[must_use]
    pub const fn ally_asked(&self) -> Option<(u32, Pos)> {
        self.l.ally_asked()
    }

    /// The find `found` of a decision open that no walk of the view asks, opened at `t` for the map's
    /// hero `hero` (E24 M8 T10, [`Loop::open_find`]), the loop run again from before it.
    pub fn open_find(&mut self, t: u32, found: &Found, hero: usize) {
        self.each(|l| l.open_find(t, found, hero));
        self.again_from(t.max(1));
    }

    /// The start's boxes `laid` a level-up may follow ([`Loop::learning`]): before the turn that opens
    /// them is given.
    pub fn learning(&mut self, laid: &[Arc<MessageBox>]) {
        self.each(|l| l.learning(laid));
    }

    /// The close of such a box whose level-up is asked of the host as far as the loop ran
    /// ([`Loop::learnt_asked`]).
    #[must_use]
    pub const fn learnt_asked(&self) -> Option<u32> {
        self.l.learnt_asked()
    }

    /// None held open at the close `t` ([`Loop::none_learnt`]), the loop run again from before it.
    pub fn none_learnt(&mut self, t: u32) {
        self.each(|l| l.none_learnt(t));
        self.again_from(t.max(1));
    }

    /// Whether an ally's town is the selected one ([`Loop::ally_selected`]).
    #[must_use]
    pub const fn ally_selected(&self) -> bool {
        self.l.ally_selected()
    }

    /// The ally's town `asked` as the host's view has it (E24 M8 T10, [`Loop::add_ally`]), the loop
    /// run again from before its click.
    pub fn add_ally(&mut self, asked: (u32, Pos), town: Option<&TownListed>) {
        self.each(|l| l.add_ally(asked, town.cloned()));
        self.again_from(asked.0.max(1));
    }

    /// The question's answer asked of the host as far as the loop ran (E24 M5 T4b,
    /// [`Loop::answer_asked`]).
    #[must_use]
    pub fn answer_asked(&self) -> Option<AnswerAsked> {
        self.l.answer_asked()
    }

    /// What the answer `asked` (its click at `asked.at`) shows, given by the host with its
    /// find's levels (E24 M5 T4b, [`Loop::add_answer`]), the loop run again from before it.
    pub fn add_answer(&mut self, asked: AnswerAsked, answer: &Answer, levels: &[LevelBox]) {
        self.each(|l| l.add_answer(asked.asked, answer, levels));
        self.again_from(asked.at.max(1));
    }

    /// The window of the question `asked` could not be opened by the host (E24 M6 T8,
    /// [`Loop::window_failed`]), the loop run again from before it: its box in the window's place.
    pub fn window_failed(&mut self, asked: AnswerAsked) {
        self.each(|l| l.window_failed(asked.asked));
        self.again_from(asked.at.max(1));
    }

    /// The level-up's offer asked of the host as far as the loop ran (E24 M5 T4b,
    /// [`Loop::level_asked`]).
    #[must_use]
    pub fn level_asked(&self) -> Option<LevelAsked> {
        self.l.level_asked()
    }

    /// The levels the engine opened after the level-up `asked`, given by the host (E24 M5 T4b,
    /// [`Loop::add_level`]) with the hero's status after it (E24 M6 T3a), the loop run again
    /// from before it.
    pub fn add_level(&mut self, asked: &LevelAsked, next: &[LevelBox], shown: Option<HeroShown>) {
        self.each(|l| l.add_level(asked, next, shown));
        self.again_from(asked.at.max(1));
    }

    /// Space's revisit asked of the host as far as the loop ran (E24 M5 T4b,
    /// [`Loop::revisit_asked`]).
    #[must_use]
    pub fn revisit_asked(&self) -> Option<RevisitAsked> {
        self.l.revisit_asked()
    }

    /// The revisit `asked` given by the host with the find its visit tells (E24 M5 T4b,
    /// [`Loop::add_revisit`]), the loop run again from before it.
    pub fn add_revisit(&mut self, asked: &RevisitAsked, found: Option<&Found>) {
        self.each(|l| l.add_revisit(asked, found));
        self.again_from(asked.at.max(1));
    }

    /// The Shipyard's click asked of the host as far as the loop ran (E24 M6 T9,
    /// [`Loop::shipyard_asked`]).
    #[must_use]
    pub const fn shipyard_asked(&self) -> Option<ShipyardAsked> {
        self.l.shipyard_asked()
    }

    /// The click `asked` given by the host with the find it tells ([`Loop::add_shipyard`]), the loop
    /// run again from before it.
    pub fn add_shipyard(&mut self, asked: &ShipyardAsked, found: Option<&Found>) {
        self.each(|l| l.add_shipyard(asked, found));
        self.again_from(asked.at.max(1));
    }

    /// The battle asked of the host as far as the loop ran (E24 M5 T6a, [`Loop::battle_asked`]).
    #[must_use]
    pub fn battle_asked(&self) -> Option<BattleAsked> {
        self.l.battle_asked()
    }

    /// The result of the battle `asked` given by the host (E24 M5 T6a, [`Loop::add_battle`]; since
    /// E24 M5 T8, F5, R5-2, with the walked hero's `army`), the loop run again from before its
    /// hand-over (a switch's then closed by the host's
    /// [`crate::timeline::Action::BattleClosed`] at that millisecond, given apart).
    pub fn add_battle(
        &mut self,
        asked: BattleAsked,
        fought: Option<&Fought>,
        army: Option<[Option<Stack>; 7]>,
    ) {
        self.each(|l| l.add_battle(asked.battle, fought, army));
        self.again_from(asked.at.max(1));
    }

    /// The host's question `ask` in the hidden battle `battle` (E24 M8 T6c, [`Loop::hidden_ask`]):
    /// known to the loop from 0 on, it runs again from the latest change kept before its
    /// millisecond.
    pub fn hidden_ask(&mut self, battle: u32, ask: &HiddenAsk) {
        self.each(|l| l.hidden_ask(battle, ask));
        self.again_from(ask.at.max(1));
    }

    /// The hidden battle's answer the host is to play as far as the loop ran (E24 M8 T6c,
    /// [`Loop::hidden_asked`]).
    #[must_use]
    pub const fn hidden_asked(&self) -> Option<HiddenAsked> {
        self.l.hidden_asked()
    }

    /// The answer `asked` played by the host (E24 M8 T6c, [`Loop::add_hidden_answer`]).
    pub fn add_hidden_answer(&mut self, asked: &HiddenAsked) {
        self.each(|l| l.add_hidden_answer(asked));
    }

    /// The end of a battle the viewer defended given by the host (E24 M8 T6b1, [`Loop::add_defended`]),
    /// given before the battle's result ([`Replay::add_battle`]), which runs the loop again from
    /// before its hand-over.
    pub fn add_defended(&mut self, end: &Defend) {
        self.each(|l| l.add_defended(end));
    }

    /// The rest of the answer whose battle is `battle` laid out again after the winner's level-ups
    /// (E24 M5 T6e2, [`Loop::add_rest`]), given before the last level-up's answer
    /// ([`Replay::add_level`]), which runs the loop again from before it.
    pub fn add_rest(&mut self, battle: u32, answer: &Answer) {
        self.each(|l| l.add_rest(battle, answer));
    }

    /// `f` done to every loop kept: the first, the changes', the running one.
    fn each(&mut self, mut f: impl FnMut(&mut Loop)) {
        f(&mut self.first);
        for (_, l) in &mut self.kept {
            f(l);
        }
        f(&mut self.now.1);
        for (_, l) in &mut self.stands {
            f(l);
        }
        f(&mut self.l);
    }

    /// The map's heroes where they stand and face as far as the loop ran (E24 M5 T3b,
    /// [`Loop::heroes`]).
    #[must_use]
    pub fn heroes(&self) -> Vec<Hero> {
        self.l.heroes()
    }

    /// What the screen shows at `t`: the latest change at or before it, the loop run to `t` (the
    /// earliest change kept for a time before it).
    ///
    /// # Errors
    /// The millisecond of the first action the loop cannot play yet, and why; the replay is spent
    /// then (restart it).
    pub fn at(&mut self, t: u32) -> Result<Change, (u32, Unplayable)> {
        Ok(self.latest(t)?.0.clone())
    }

    /// The latest change at or before `t` with the loop after it, the loop run to `t`
    /// ([`Replay::at`]).
    fn latest(&mut self, t: u32) -> Result<&(Change, Loop), (u32, Unplayable)> {
        self.run_to(t)?;
        let mut found = &self.now;
        let mut earlier = self.kept.iter().rev();
        while found.0.t > t {
            match earlier.next() {
                Some(change) => found = change,
                None => break,
            }
        }
        Ok(found)
    }

    /// The first step of a dissolve from the change at `from` (the one due after the one shown) to
    /// `t`, the loop run to `t`; none without one. A window late past it shows it and runs its clock
    /// on from it (E24 M8, the second look, design-m8 §8.54): the original draws every step of a
    /// dissolve, each a wait after the one before (`screen_dissolve` 0x602DC0), however slow the
    /// machine; a late window else showed a beaten hero gone at once.
    ///
    /// # Errors
    /// As [`Replay::at`].
    pub fn dissolving(&mut self, from: u32, t: u32) -> Result<Option<Change>, (u32, Unplayable)> {
        self.run_to(t)?;
        let mut changes = self.kept.iter().chain(iter::once(&self.now));
        let step = changes.find(|(c, _)| c.t >= from && c.drawn.dissolve.is_some());
        Ok(step.map(|(c, _)| c.clone()).filter(|c| c.t <= t))
    }

    /// The first change after `t`, the loop run until one comes or `limit` milliseconds past `t`
    /// (none then); the changes before the one shown at `t` forgotten but the last of them: what is
    /// answered at the shown one's own millisecond (the ways looked at as a town screen opened over it)
    /// runs the loop again from there, not from 0.
    ///
    /// # Errors
    /// As [`Replay::at`].
    pub fn after(&mut self, t: u32, limit: u32) -> Result<Option<Change>, (u32, Unplayable)> {
        let shown = self.kept.partition_point(|(c, _)| c.t <= t);
        let before = shown.saturating_sub(usize::from(self.now.0.t > t));
        self.kept.drain(..before.saturating_sub(1));
        let until = t.saturating_add(limit);
        while self.now.0.t <= t && self.t < until {
            self.run_to(self.t.saturating_add(1))?;
        }
        Ok(self
            .kept
            .iter()
            .chain(iter::once(&self.now))
            .map(|(c, _)| c)
            .find(|c| c.t > t)
            .cloned())
    }

    /// Runs the loop to `t` (nothing if it ran that far), keeping each change.
    fn run_to(&mut self, t: u32) -> Result<(), (u32, Unplayable)> {
        while self.t < t {
            let next = self.t.saturating_add(1);
            let given = self.actions.get(&next).map_or(&[][..], Vec::as_slice);
            self.l.run(next, given).map_err(|why| (next, why))?;
            self.t = next;
            for (stand, at) in self.l.take_looks() {
                if !self.l.ways().traced(stand) {
                    self.looks.add(stand, at);
                }
            }
            let cues = self.l.take_cues();
            self.keep_cues(cues);
            let held: Vec<Change> = self
                .l
                .take_held()
                .into_iter()
                .map(|s| Change {
                    t: next,
                    drawn: s.drawn,
                    cursor: s.cursor,
                    buttons: s.buttons,
                    held: Vec::new(),
                })
                .collect();
            if !held.is_empty()
                || *self.l.drawn() != self.now.0.drawn
                || self.l.cursor() != self.now.0.cursor
                || self.l.buttons() != self.now.0.buttons
            {
                let mut change = shown(&self.l, next);
                change.0.held = held;
                self.kept
                    .push_back(core::mem::replace(&mut self.now, change));
            } else if next.is_multiple_of(STAND_MS) {
                self.stands.push_back((next, self.l.clone()));
                if self.stands.len() > STANDS {
                    self.stands.pop_front();
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
