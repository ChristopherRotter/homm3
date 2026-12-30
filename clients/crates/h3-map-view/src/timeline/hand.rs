//! A hot seat's hand-over (E24 M5 T5, *provisional*; `docs/epics/E24-design.md` §5.31): a
//! human's turn of a game begun with more than one human starts covered (`next_player_turn`
//! 0x4C6FE0's human start 0x4C7710, `covered_view_new_week` 0x4CA840): the input queue emptied, the
//! new player shown, the turn's clock stopped, the arrow, the music faded and the cover's sound,
//! the view drawn unexplored from the map's corner with the date's window asked (built when
//! another shows, MCL-Q74), the lists empty, the resource bar blank but the date, the shield;
//! then the box (GENRLTXT 14 with the human's name, its crest), whose OK waits for the cover's
//! sound (`wait_for_sample` 0x59A4C0: at most [`TurnArt::wait`], none without sound, none where the
//! player's program waits for no sounds: MCL-Q89, [`super::sounding`]); then the minimap drawn over
//! the shield, four buttons enabled, the clock started, the timed events' boxes over the covered
//! picture (MCL-Q71) and the turn's start ([`Loop::day_start`]), its date's window built once more
//! than a day's (MCL-Q72: recorded). The game's first turn (a
//! [`NextTurn::first`] made of the live part, [`super::Cover::opening`]) is covered so too, its
//! kingdom and selection kept, move hero drawn enabled under it (E24 M5 T9b). A play's view
//! set up again where the record since holds another's turn first (MCL-Q97 (b), the user
//! 2026-12-05: [`super::Cover::replay`]) is covered so too, its box the viewer's, and from its OK on
//! (E24 M8 T11, the user 2026-12-23) shows the walks its view missed before its own start
//! (`super::missed`), the clock started only there.
//!
//! [`TurnArt::wait`]: crate::turn::TurnArt::wait

use alloc::sync::Arc;

use crate::hover::Hint;
use crate::live::{Covered, Selected, Status};

use super::parts::Place;
use super::{
    Action, CURSOR_TYPE, Choice, DEFAULT_CURSOR, Handing, Loop, NextTurn, Told, Unplayable,
    VecDeque,
};

/// How far a box's shadow reaches right of it and below it (`vShow` 0x5FEAE0's strips,
/// `h3_ui::ui::Dialog::shadow_draws`).
const SHADOW: i32 = 8;

impl Loop {
    /// Whether `next` starts covered: a hot seat's human's turn ([`super::Start::seat`],
    /// [`NextTurn::cover`]).
    pub(super) fn covers(&self, next: &NextTurn) -> bool {
        self.seat.is_some() && next.cover.is_some()
    }

    /// The hand-over to `next`'s human at `t` (design §5.31's order: 0x4C7710 to 0x4C781E), its
    /// turn's selection `choice` kept for its start. A turn after another's takes the new
    /// player's kingdom with no selection yet (its start chooses), the colour shown, the four
    /// buttons a computer's turn disabled ([`super::Cover::computers`]); the game's start keeps
    /// its own ([`super::Cover::opening`]).
    pub(super) fn hand_over(&mut self, t: u32, next: NextTurn, choice: Choice) {
        let cover = next.cover.clone().unwrap_or_default();
        if !cover.opening {
            let mut kingdom = next.turn.kingdom.clone();
            kingdom.selected = Selected::None;
            kingdom.selection = None;
            kingdom.status = self.kingdom.status.take();
            kingdom.realm = self.kingdom.realm.take();
            self.kingdom = kingdom;
            self.player = next.turn.player;
            (self.hero, self.index, self.selected_id) = (None, None, None);
            self.drawn.computer = cover.computers;
        } else {
            // The game's start (E24 M5 T9b, design §5.42): move hero as the adventure dialog was
            // built, enabled, whatever the selection's path (recorded: `seat-start`'s live part
            // reads 1 under the cover, the client lane's `end-score-press` draws the horseman
            // there); the start's choice of the hero (0x4CCAB4, `make_hero_path` from 0x417FE2)
            // sets it from the path.
            self.buttons.move_hero = true;
        }
        // (2) the input queue emptied; (3) the new player shown; the turn's clock stopped at the
        // turn's end (0x4C708B).
        self.flush = true;
        self.shown = next.turn.player;
        self.timer = false;
        self.timer_stop();
        // The cover (0x4CA87D to 0x4CA962): the arrow, the music faded, its sound, the view
        // drawn covered with the date's window asked (built when another kind shows: the new
        // date's, at its first frame with its sound), the status bar's hint gone.
        self.set_cursor(DEFAULT_CURSOR, 0);
        if let Some(sound) = &mut self.sound {
            sound.fade(t);
            sound.cover(t, &self.rules.turn.cover);
        }
        self.covered = Some(Covered {
            frame: self.framed,
            date: self.kingdom.date,
            quests: self.kingdom.quests,
            resources: None,
            started: false,
            lists: false,
            shown: None,
        });
        self.seat_shown = cover.seat.or(self.seat_shown);
        self.drawn.hint = Hint::Empty;
        self.asked = 1;
        self.end = t.saturating_add(self.rules.turn.covered);
        // The window built now names the new date; one kept steps on with its own (MCL-Q74).
        let builds = !matches!(self.kingdom.status, Some(Status::Date(_)));
        self.draw(t);
        if builds {
            Arc::make_mut(&mut self.drawn.kingdom).date = self.kingdom.date;
        }
        let message = self
            .seat
            .as_ref()
            .and_then(|s| s.boxes.iter().find(|(c, _)| *c == self.shown))
            .map(|(_, m)| Arc::clone(m));
        // No box laid out for the colour (*provisional*): the start at the loop's next turn.
        self.handing = Some(Handing {
            next,
            choice,
            covered: t,
            wait: message.is_none().then_some((t, t)),
            queued: alloc::vec::Vec::new(),
            events: cover.events.into_iter().collect::<VecDeque<_>>(),
        });
        if let Some(message) = message {
            self.open_box(message, Told::Cover);
        }
    }

    /// The cover's box closed by its OK at `t` (0x4CA994): the start once the cover's sound ends,
    /// at most [`crate::turn::TurnArt::wait`] from now (an OK in its last part waits for its end,
    /// one after it none); the turn's start at once without a wait, then the idle step. A replay's
    /// cover with a walk to show again shows it from here on (E24 M8 T11, `missed`).
    pub(super) fn covered_ok(&mut self, t: u32) -> Result<(), Unplayable> {
        let from = self.handing.as_ref().map(|h| h.covered);
        let sample = from.and_then(|from| self.cover_sample(from, t));
        let until = self.sample_until(t, sample.as_ref());
        // The others' walks its view missed at once (E24 M8 T11, the user 2026-12-23), while the
        // cover's sound plays; what is left of the wait after them.
        if self.replaying()
            && !self.runs_on()
            && self.seen_from(Place::turn(self.next_turn), None) > 0
        {
            self.handing = None;
            self.covered = None;
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
            self.misses(Some((t, until)));
            return self.turn_proceed(t);
        }
        if let Some(handing) = &mut self.handing {
            handing.wait = Some((t, until));
        }
        // A start at once, the redraws due since run in that millisecond (recorded:
        // `seat-hand-over-late`'s objects stepped at 6 160, the OK's release).
        if until <= t {
            return self.hand_start(t).map(|()| self.idle_message(t));
        }
        Ok(())
    }

    /// A hand-over's wait at `t` (`wait_for_sample`: the messages pumped, the tick run, nothing
    /// drawn): whether it holds the loop's turn; at its end the start, the loop's turn then run.
    pub(super) fn waiting(&mut self, t: u32) -> Result<bool, Unplayable> {
        let Some(wait) = self.handing.as_ref().and_then(|h| h.wait) else {
            return Ok(false);
        };
        if !self.wait_over(t, wait) {
            return Ok(true);
        }
        self.hand_start(t)?;
        Ok(false)
    }

    /// An action given during a hand-over's wait: the mouse's point read at once, the message
    /// kept for the start. Whether it was.
    pub(super) fn wait_input(&mut self, action: Action) -> bool {
        let Some(handing) = self.handing.as_mut().filter(|h| h.wait.is_some()) else {
            return false;
        };
        if let Some(at) = action.point() {
            self.pointer = at;
        }
        handing.queued.push(action);
        true
    }

    /// The start after the wait (0x4C7862 to 0x4C78F0): what is left of the cover's sound ended
    /// (`wait_for_sample`'s `AIL_end_sample`, E24 M5 T9b), the minimap drawn over the shield (the
    /// view's corner as it stands), sleep, cast and End Turn enabled (move hero as it stood:
    /// `panels::STARTED`), the clock started (not before a replay: at the viewer's own start
    /// after it, MCL-Q97 (b)); then the timed events and the turn's start
    /// ([`Loop::hand_events`]).
    fn hand_start(&mut self, t: u32) -> Result<(), Unplayable> {
        if let Some(handing) = &mut self.handing {
            handing.wait = None;
        }
        self.cover_over(t);
        if let Some(covered) = &mut self.covered {
            covered.started = true;
        }
        self.drawn.computer = false;
        self.drawn.waiting = false;
        self.draw_minimap();
        self.drawn.cover = self.covered;
        if !self.replaying() {
            self.timer = self.seat.as_ref().is_some_and(|s| s.timed);
            // The turn's clock started (E24 M5 T5 part five, design §5.32).
            self.timer_start(t);
        }
        self.hand_events(t)
    }

    /// Whether the turns after the cover are still played on this machine (R-l6-4: the first human's,
    /// whose computers play before it): they are none its view missed, and shown as any other of a
    /// computer's here, with its shield and its hourglass, nothing taking the input.
    fn runs_on(&self) -> bool {
        let here = self.host.as_ref().is_some_and(|host| !host.others);
        let another = |n: &&NextTurn| matches!(n.turn.status, Status::Turn(_));
        let turns = self.turns.iter().skip(self.next_turn);
        here && turns.take_while(another).any(|n| n.open)
    }

    /// Whether the hand-over under way is a replay's cover ([`super::Cover::replay`]).
    fn replaying(&self) -> bool {
        self.handing
            .as_ref()
            .and_then(|h| h.next.cover.as_ref())
            .is_some_and(|c| c.replay)
    }

    /// The next timed event's box over the covered picture (MCL-Q71: its resources added and the
    /// resource bar drawn with them as it opens), or after the last the turn's start: the cover
    /// gone, the turn's end its human left, the start's date window built once more (MCL-Q72),
    /// [`Loop::day_start`], then the actions given during the wait (dropped by a box the start or
    /// an event opens: E24 M5 T8, F4, R4-4). After a replay's cover (MCL-Q97 (b)) whose turns have
    /// no walk to show again (Blackout Computer's: E24 M8 T11) the cover gone, the turns after it
    /// taken at once ([`Loop::turn_proceed`]), then the viewer's start uncovered, the actions given
    /// during the wait dropped (another's turn takes none).
    pub(super) fn hand_events(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(mut handing) = self.handing.take() else {
            self.idle_message(t);
            return Ok(());
        };
        // The game's first day's events wait for the start's redraw (E24 M7 T6c3, design-m7
        // §7.47: recorded, `seat-town-start`).
        let opening = handing.next.cover.as_ref().is_some_and(|c| c.opening);
        if !opening && let Some((message, resources)) = handing.events.pop_front() {
            for (have, add) in self.kingdom.resources.iter_mut().zip(resources) {
                *have = have.saturating_add(add);
            }
            if let Some(covered) = &mut self.covered {
                covered.resources = Some(self.kingdom.resources);
                // What the box shows of the lists drawn again after the wait (E24 M7 T6c3,
                // design-m7 §7.47): its place and its shadow.
                if let Some([w, h]) = message.dialog.shadow {
                    let [x, y] = message.dialog.place;
                    let [r, b] = [x + w + SHADOW, y + h + SHADOW];
                    covered.shown = Some(covered.shown.map_or([x, y, r, b], |[l, t, rr, bb]| {
                        [l.min(x), t.min(y), rr.max(r), bb.max(b)]
                    }));
                    // The lists drawn after the wait are the new player's: the drawn kingdom's
                    // lists and their tops its, the rest as the last draw left it.
                    let mut drawn = (*self.drawn.kingdom).clone();
                    drawn.heroes.clone_from(&self.kingdom.heroes);
                    drawn.towns.clone_from(&self.kingdom.towns);
                    drawn.tops = self.kingdom.tops;
                    self.drawn.kingdom = Arc::new(drawn);
                }
            }
            self.drawn.cover = self.covered;
            // The box empties the input queue as it opens (E24 M5 T8, F4, R4-4).
            handing.queued.clear();
            self.handing = Some(handing);
            self.open_box(message, Told::Event);
            return Ok(());
        }
        let Handing {
            mut next,
            choice,
            queued,
            events,
            ..
        } = handing;
        next.turn.kingdom.resources = self.kingdom.resources;
        self.covered = None;
        // The adventure's cursor again before the start's boxes (recorded: `seat-new-week`'s
        // week's box gives it back at its close; `adventure_mouse_again` 0x419570 last).
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        if next.cover.as_ref().is_some_and(|c| c.replay) {
            if !self.runs_on() {
                self.misses(None);
            }
            return self.turn_proceed(t);
        }
        let ended = self.ends.remove(&next.turn.player).unwrap_or_default();
        // The start's full redraw builds the date's window once more than a day's (MCL-Q72:
        // recorded, three `newday.wav` in the start's millisecond; not read).
        self.choose(t, true);
        self.day_start(t, next, choice, ended);
        // The game's first day's events after the start's redraw.
        self.first_boxes(events.into());
        // The messages kept through the wait (E24 M5 T8, F4, R4-4): gone with a box the start
        // opened (the days left's, the week's: it empties the queue as it opens), else given as
        // the queue gives them after a walk ([`Loop::give_queued`]: one that walks puts the rest
        // in its ring). The start's own emptying of the queue is the hand-over's, before the
        // cover (0x4C7720).
        if self.boxed.is_none() {
            self.flush = false;
            self.give_queued(t, queued)?;
        }
        Ok(())
    }
}
