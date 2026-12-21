//! What a setup's link asks and what the server answered (E24 M8 T7b3, `docs/epics/E24-design-m8.md`
//! §8.45, *provisional*): the requests waiting to go at the server's pace and those sent and not
//! answered yet, so that a refusal, which names no request on the wire, is told with its own.
//!
//! - **The pace** ([`EVERY`], [`BURST`]): a server closes a connection past its messages a second
//!   (20 by default), so the link sends a few at once, then ten a second. A list of maps goes
//!   behind the other requests, but a selection waits for the piece with its map.
//! - **The answers:** the server answers in order, an accepted change by the whole state told every
//!   slot, a refused one by its reason to the sender alone. Another slot's change tells a state
//!   too, so a state answers the first request sent whose change it is the first to show
//!   ([`Asked::shown`]); a line is answered by nothing, the list, the opening and Begin by their
//!   own messages. A refusal is the first request's that may be refused so ([`may_be`]).
//! - **Begin waits** until every request before it is answered (its own answer comes on another
//!   way inside the server and would overtake theirs), a second at most.

use std::collections::VecDeque;
use std::time::Duration;

use h3_protocol::wire::setup::{SetupChoice, SetupHeroes, SetupRecord, SetupView};
use h3_protocol::wire::{ClientMessage, Refusal};

use crate::remote::Sent;

/// The time between two messages once the burst is spent (*provisional*: ten a second, half a
/// server's default bound).
const EVERY: Duration = Duration::from_millis(100);

/// The messages sent at once after a rest (*provisional*).
const BURST: u32 = 6;

/// The longest Begin waits for the answers before it.
const PATIENCE: Duration = Duration::from_secs(1);

/// A request of the link's, as a refusal names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// The lobby's list.
    List,
    /// A game in setup opened.
    Open,
    /// The game in setup of this id joined.
    Join(u32),
    /// The host's list of maps.
    Maps,
    /// The host's selection of the list's entry.
    Select(u32),
    /// The host gives a slot a colour, or none.
    Colour {
        /// The slot.
        slot: u8,
        /// Its colour, none.
        colour: Option<u8>,
    },
    /// A colour's record changed.
    Set {
        /// The colour.
        colour: u8,
        /// The change.
        choice: SetupChoice,
    },
    /// The host's difficulty and turn duration.
    Options {
        /// The difficulty.
        difficulty: u8,
        /// The duration, a record of `turndur.txt`.
        duration: u8,
    },
    /// The host's open panel.
    Panel(u8),
    /// A chat line.
    Say,
    /// The host's Begin, its map's upload too.
    Begin,
}

/// A request waiting to go, or sent and not answered yet.
#[derive(Debug)]
pub(super) struct Asked {
    pub request: Request,
    pub message: ClientMessage,
    /// The heroes the state shows once the server has this piece of a selection's.
    pub heroes: Option<Box<SetupHeroes>>,
    /// Its refusal is not told: the first piece's of the same request was.
    quiet: bool,
}

impl Asked {
    pub const fn new(request: Request, message: ClientMessage) -> Self {
        Self {
            request,
            message,
            heroes: None,
            quiet: false,
        }
    }

    /// Whether `state`, a change told after `before`, answers this request: it shows what was asked,
    /// which `before` did not (or changes nothing, as a request for what is already so).
    fn shown(&self, before: Option<&SetupView>, state: &SetupView) -> bool {
        self.holds(state) && before.is_none_or(|before| !self.holds(before) || before == state)
    }

    /// Whether `state` is as the request asks.
    fn holds(&self, state: &SetupView) -> bool {
        let at = |i: u8| usize::from(i);
        let reset = || state.records == [SetupRecord::default(); 8];
        match self.request {
            Request::Maps => match self.message {
                // A new list: no selection (an appended piece changes nothing the state shows).
                ClientMessage::SetupMaps { from: 0, .. } => state.selection.is_none() && reset(),
                _ => true,
            },
            Request::Select(entry) => {
                let heroes = self.heroes.as_deref();
                let first = matches!(self.message, ClientMessage::SetupSelect { .. });
                state.selection == Some(entry)
                    && heroes.is_none_or(|heroes| *heroes == state.heroes)
                    && (!first || reset())
            }
            Request::Colour { slot, colour } => {
                let slot = state.slots.get(at(slot)).and_then(Option::as_ref);
                slot.is_some_and(|slot| slot.colour == colour)
            }
            Request::Set { colour, choice } => {
                state
                    .records
                    .get(at(colour))
                    .is_some_and(|record| match choice {
                        SetupChoice::Town(town) => record.town == town && record.hero.is_none(),
                        SetupChoice::Hero(hero) => record.hero == hero,
                        SetupChoice::Bonus(bonus) => record.bonus == bonus,
                        SetupChoice::Handicap(handicap) => record.handicap == handicap,
                    })
            }
            Request::Options {
                difficulty,
                duration,
            } => (state.difficulty, state.duration) == (difficulty, duration),
            Request::Panel(panel) => state.panel == panel,
            // Answered by messages of their own, or by nothing.
            Request::List | Request::Open | Request::Join(_) | Request::Say | Request::Begin => {
                false
            }
        }
    }
}

/// Whether the server may refuse `request` for `reason`.
const fn may_be(request: Request, reason: Refusal) -> bool {
    use Request::{Begin, Colour, Join, List, Maps, Open, Options, Panel, Say, Select, Set};
    match reason {
        Refusal::BadLine => matches!(request, Say),
        Refusal::NotYourRecord => matches!(request, Set { .. }),
        Refusal::NoSuchRules => matches!(request, Open),
        Refusal::SetupFull => matches!(request, Join(_)),
        Refusal::BadName | Refusal::AlreadyJoined | Refusal::NotLoggedIn => {
            matches!(request, Open | Join(_))
        }
        Refusal::TooManyGames | Refusal::Draining => matches!(request, Open | Begin),
        Refusal::BadChoice => matches!(
            request,
            Maps | Select(_) | Colour { .. } | Set { .. } | Options { .. } | Panel(_)
        ),
        Refusal::NotSetupHost => matches!(
            request,
            Maps | Select(_) | Colour { .. } | Options { .. } | Panel(_) | Begin
        ),
        Refusal::NoSuchGame | Refusal::SetupBeginning => !matches!(request, List | Open | Say),
        // An upload's, a host's map's and Begin's own conditions.
        _ => matches!(request, Begin),
    }
}

/// The requests of a link, waiting and sent.
#[derive(Debug)]
pub(super) struct Outbox {
    /// Those to go in order.
    waiting: VecDeque<Asked>,
    /// The host's list after its first piece, behind them.
    list: VecDeque<Asked>,
    /// The entries of the host's list sent so far.
    listed: usize,
    /// Those sent and not answered, in order.
    sent: VecDeque<Asked>,
    /// When the last went.
    last: Sent,
    /// When the next may go once the burst is spent.
    next: Sent,
}

impl Outbox {
    pub fn new() -> Self {
        Self {
            waiting: VecDeque::new(),
            list: VecDeque::new(),
            listed: 0,
            sent: VecDeque::new(),
            last: Sent::now(),
            next: Sent::now(),
        }
    }

    /// Nothing asked any more, but the messages sent still count in the pace.
    pub fn clear(&mut self) {
        self.waiting.clear();
        self.list.clear();
        self.listed = 0;
        self.sent.clear();
    }

    /// Everything sent and not answered asks again on a new connection, before the rest.
    pub fn again(&mut self) {
        while let Some(asked) = self.sent.pop_back() {
            self.waiting.push_front(asked);
        }
    }

    /// Whether a request like `request` waits or is not answered yet.
    pub fn asks(&self, request: Request) -> bool {
        self.waiting
            .iter()
            .chain(&self.sent)
            .any(|a| a.request == request)
    }

    /// Whether anything waits to go.
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty() || !self.list.is_empty()
    }

    /// Whether nothing waits and all sent is answered but lines (a test's).
    #[cfg(test)]
    pub fn settled(&self) -> bool {
        !self.waits() && self.sent.iter().all(|a| a.request == Request::Say)
    }

    /// `asked` after what waits; one that replaces the last waiting (the options, a selection's
    /// pieces) in its place.
    pub fn push(&mut self, asked: Asked) {
        let replaced = |last: &Asked| match asked.request {
            Request::Options { .. } => matches!(last.request, Request::Options { .. }),
            Request::Panel(_) => matches!(last.request, Request::Panel(_)),
            Request::Select(_) => {
                matches!(asked.message, ClientMessage::SetupSelect { .. })
                    && matches!(last.request, Request::Select(_))
            }
            _ => false,
        };
        while self.waiting.back().is_some_and(replaced) {
            self.waiting.pop_back();
        }
        self.waiting.push_back(asked);
    }

    /// A new list of the host's in `pieces`: the first in its turn, the others behind the rest.
    pub fn push_list(&mut self, mut pieces: VecDeque<Asked>) {
        self.waiting.retain(|a| a.request != Request::Maps);
        self.listed = 0;
        let first = pieces.pop_front();
        self.list = pieces;
        self.waiting.extend(first);
    }

    /// The next message to send now, taken as sent; `begins` while the host's file goes up (the
    /// setup takes no request then: the list's pieces wait).
    pub fn go(&mut self, begins: bool) -> Option<ClientMessage> {
        let now = Sent::now();
        if self.next > now + EVERY * (BURST - 1) {
            return None;
        }
        let ready = match self.waiting.front().map(|a| a.request) {
            // Its entry's piece first, unless none comes any more (refused then).
            Some(Request::Select(entry)) => {
                let listed = usize::try_from(entry).is_ok_and(|e| e < self.listed);
                listed || self.list.is_empty()
            }
            Some(Request::Begin) => {
                let answered = |a: &Asked| matches!(a.request, Request::Say | Request::List);
                let all = self.sent.iter().all(answered);
                if !all && self.last.elapsed() < PATIENCE {
                    return None;
                }
                true
            }
            Some(_) => true,
            None => false,
        };
        let asked = if ready {
            self.waiting.pop_front()?
        } else if begins {
            return None;
        } else {
            self.list.pop_front()?
        };
        if let ClientMessage::SetupMaps { from, entries } = &asked.message {
            let from = usize::try_from(*from).unwrap_or(usize::MAX);
            self.listed = from.saturating_add(entries.len());
        }
        self.last = now;
        self.next = self.next.max(now) + EVERY;
        let message = asked.message.clone();
        self.sent.push_back(asked);
        Some(message)
    }

    /// The answer to the first request sent that is `like` this came: it is forgotten; whether one
    /// was.
    pub fn answered(&mut self, like: impl Fn(Request) -> bool) -> bool {
        let at = self.sent.iter().position(|a| like(a.request));
        at.is_some_and(|at| self.sent.remove(at).is_some())
    }

    /// A change's `state` came after `before`: the request it answers is forgotten, those before it
    /// too (answered already, or lines).
    pub fn told(&mut self, before: Option<&SetupView>, state: &SetupView) {
        if let Some(at) = self.sent.iter().position(|a| a.shown(before, state)) {
            let begin = |a: &Asked| matches!(a.request, Request::Begin | Request::List);
            let kept: Vec<Asked> = self.sent.drain(..=at).filter(begin).collect();
            kept.into_iter().rev().for_each(|a| self.sent.push_front(a));
        }
    }

    /// A refusal for `reason` came: its request, none when no request sent may be refused so, and
    /// whether it is told (a request in pieces is once). What waits of the same request is dropped;
    /// a list's is cut to the entries the server took, which come second.
    pub fn refused(&mut self, reason: Refusal) -> Option<(Request, bool, Option<usize>)> {
        let at = (self.sent.iter()).position(|a| may_be(a.request, reason))?;
        let asked = self.sent.remove(at)?;
        let mut took = None;
        let again = |a: &Asked| {
            a.request == asked.request
                && !matches!(a.message, ClientMessage::SetupSelect { .. })
                && !matches!(a.message, ClientMessage::SetupMaps { from: 0, .. })
        };
        if matches!(asked.request, Request::Maps | Request::Select(_)) {
            self.waiting.retain(|a| !again(a));
            (self.sent.iter_mut().filter(|a| again(a))).for_each(|a| a.quiet = true);
        }
        if let ClientMessage::SetupMaps { from, .. } = asked.message {
            self.list.clear();
            let from = usize::try_from(from).unwrap_or(usize::MAX);
            self.listed = from;
            took = (!asked.quiet).then_some(from);
        }
        Some((asked.request, !asked.quiet, took))
    }
}
