//! What a setup's link asks and what the server answered (E24 M8 T7b3, `docs/epics/E24-design-m8.md`
//! §8.45, *provisional*): the requests waiting to go at the server's pace and those sent and not
//! answered yet, so that a refusal, which names no request on the wire, is told with its own.
//!
//! - **The pace** ([`EVERY`], [`BURST`]): a server closes a connection past its messages a second
//!   (20 by default), so the link sends a few at once, then ten a second. A list of maps goes
//!   behind the other requests, but a selection waits for the piece with its map. The chat's lines
//!   have a pace of their own ([`crate::lines`]) and hold back nothing else.
//! - **The answers:** the server answers in order, an accepted request by the whole state (told
//!   every slot when it changed, else the sender alone), a refused one by its reason to the sender
//!   alone. Another slot's change tells a state too, so a state answers the first request sent
//!   whose change it is the first to show, or, when it shows nothing new, the first there is
//!   ([`Outbox::told`]); a line is answered by nothing, the list, the opening and Begin by their
//!   own messages. A refusal is the first request's that may be refused so ([`may_be`]).
//! - **Begin waits** until every request before it is answered (its own answer comes on another
//!   way inside the server and would overtake theirs), a second at most.

use std::collections::VecDeque;
use std::time::Duration;

use h3_protocol::wire::setup::{SLOTS, SetupChoice, SetupLook, SetupView};
use h3_protocol::wire::{ClientMessage, Refusal};

use crate::lines::Lines;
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
    /// The host's selection of the list's entry, or of none.
    Select(Option<u32>),
    /// The host gives each slot its colour, or none.
    Colours([Option<u8>; SLOTS]),
    /// How the host's screen shows its list.
    Look(SetupLook),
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
    /// The host's Begin, its map's upload too, or a load's Load.
    Begin,
}

/// A request waiting to go, or sent and not answered yet.
#[derive(Debug)]
pub(super) struct Asked {
    pub request: Request,
    pub message: ClientMessage,
    /// Its refusal is not told: the first piece's of the same request was.
    quiet: bool,
}

impl Asked {
    pub const fn new(request: Request, message: ClientMessage) -> Self {
        Self {
            request,
            message,
            quiet: false,
        }
    }

    /// Whether the server answers it with a state.
    const fn stated(&self) -> bool {
        !matches!(
            self.request,
            Request::List | Request::Open | Request::Join(_) | Request::Say | Request::Begin
        )
    }

    /// Whether `state`, told after `before` and not alike, may answer this request: it shows what
    /// was asked, which `before` did not. A new list or a selection starts the colours and records
    /// afresh besides: it may answer them though `before` showed the same one.
    fn shown(&self, before: Option<&SetupView>, state: &SetupView) -> bool {
        let afresh = matches!(
            self.message,
            ClientMessage::SetupMaps { from: 0, .. }
                | ClientMessage::SetupSelect { .. }
                | ClientMessage::SetupSelectSave { .. }
        );
        self.holds(state) && (afresh || before.is_none_or(|before| !self.holds(before)))
    }

    /// Whether `state` is as the request asks.
    fn holds(&self, state: &SetupView) -> bool {
        let mut records = (state.slots.iter().flatten())
            .map(|slot| &slot.record)
            .chain(&state.computers);
        let mut unpicked = || records.all(|r| r.town.is_none() && r.hero.is_none());
        match self.request {
            Request::Maps => match self.message {
                // A new list: no selection. A piece more changes nothing the state shows.
                ClientMessage::SetupMaps { from: 0, .. } => state.selection.is_none() && unpicked(),
                _ => true,
            },
            Request::Select(entry) => match self.message {
                ClientMessage::SetupSelect { .. } => state.selection == entry && unpicked(),
                // (A save's records are its own.)
                ClientMessage::SetupSelectSave { .. } => state.selection == entry,
                _ => true,
            },
            Request::Colours(colours) => {
                let held = state.slots.iter().zip(colours);
                { held }.all(|(slot, colour)| slot.as_ref().is_none_or(|s| s.colour == colour))
            }
            Request::Look(look) => state.look == look,
            Request::Set { colour, choice } => {
                let record = state.record(colour);
                match choice {
                    SetupChoice::Town(town) => record.town == town && record.hero.is_none(),
                    SetupChoice::Hero(hero) => record.hero == hero,
                    SetupChoice::Bonus(bonus) => record.bonus == bonus,
                    SetupChoice::Handicap(handicap) => record.handicap == handicap,
                }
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

/// Whether `choice` made after `last` of the same colour leaves nothing of it: a town takes the
/// hero back to Random.
const fn covers(choice: SetupChoice, last: SetupChoice) -> bool {
    use SetupChoice::{Bonus, Handicap, Hero, Town};
    matches!(
        (choice, last),
        (Town(_), Town(_) | Hero(_))
            | (Hero(_), Hero(_))
            | (Bonus(_), Bonus(_))
            | (Handicap(_), Handicap(_))
    )
}

/// Whether the server may refuse `request` for `reason`.
const fn may_be(request: Request, reason: Refusal) -> bool {
    use Request::{Begin, Colours, Join, List, Look, Maps, Open, Options, Panel, Say, Select, Set};
    match reason {
        Refusal::BadLine | Refusal::TooManyLines => matches!(request, Say),
        Refusal::NotYourRecord => matches!(request, Set { .. }),
        Refusal::NoSuchRules | Refusal::SavesOff => matches!(request, Open),
        // A load's: the save its host selects, or loads.
        Refusal::NoSuchSave | Refusal::SaveUnreadable => matches!(request, Select(_) | Begin),
        Refusal::SetupFull => matches!(request, Join(_)),
        Refusal::BadName | Refusal::AlreadyJoined | Refusal::NotLoggedIn => {
            matches!(request, Open | Join(_))
        }
        Refusal::TooManyGames | Refusal::Draining => matches!(request, Open | Begin),
        Refusal::BadChoice => matches!(
            request,
            Maps | Select(_) | Colours(_) | Look(_) | Set { .. } | Options { .. } | Panel(_)
        ),
        Refusal::NotSetupHost => matches!(
            request,
            Maps | Select(_) | Colours(_) | Look(_) | Options { .. } | Panel(_) | Begin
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
    /// The chat's lines, each before them as soon as the server takes it.
    lines: Lines,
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
            lines: Lines::new(),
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
        self.lines.clear();
        self.listed = 0;
        self.sent.clear();
    }

    /// Everything sent and not answered asks again on a new connection, before the rest.
    pub fn again(&mut self) {
        while let Some(asked) = self.sent.pop_back() {
            self.waiting.push_front(asked);
        }
    }

    /// Whether a request `like` this waits or is not answered yet.
    pub fn any(&self, like: impl Fn(Request) -> bool) -> bool {
        (self.waiting.iter().chain(&self.sent)).any(|a| like(a.request))
    }

    /// Whether anything waits to go.
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty() || !self.list.is_empty() || self.lines.waits()
    }

    /// A chat line `text` to every other slot.
    pub fn say(&mut self, text: String) {
        self.lines.say((None, text));
    }

    /// The chat's lines waiting and their pace, for the seat the connection goes on as: none is
    /// lost at Begin.
    pub fn take_lines(&mut self) -> Lines {
        std::mem::replace(&mut self.lines, Lines::new())
    }

    /// The requests about the setup not answered yet, in the order the server takes them (E24 M8
    /// T7e: what the scenario screen shows ahead of the answers). A list's or a map's heroes' later
    /// pieces are left out: they change nothing a state shows.
    pub fn open(&self) -> impl Iterator<Item = Request> {
        let shows = |a: &&Asked| match (&a.request, &a.message) {
            (Request::Maps, ClientMessage::SetupMaps { from, .. }) => *from == 0,
            (Request::Select(_), message) => matches!(
                message,
                ClientMessage::SetupSelect { .. } | ClientMessage::SetupSelectSave { .. }
            ),
            (request, _) => a.stated() || *request == Request::Begin,
        };
        let all = self.sent.iter().chain(&self.waiting);
        all.filter(shows).map(|a| a.request)
    }

    /// Whether nothing waits and all sent is answered but lines.
    pub fn settled(&self) -> bool {
        !self.waits() && self.sent.iter().all(|a| a.request == Request::Say)
    }

    /// `asked` after what waits; one that replaces the last waiting (the options, the list's look,
    /// a selection's pieces, the same field of the same colour's record: E24 M8 T7e) in its place.
    pub fn push(&mut self, asked: Asked) {
        let replaced = |last: &Asked| match asked.request {
            Request::Options { .. } => matches!(last.request, Request::Options { .. }),
            Request::Panel(_) => matches!(last.request, Request::Panel(_)),
            Request::Look(_) => matches!(last.request, Request::Look(_)),
            Request::Set { colour, choice } => match last.request {
                Request::Set {
                    colour: before,
                    choice: last,
                } => before == colour && covers(choice, last),
                _ => false,
            },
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
        if let Some((to, text)) = self.lines.go(now) {
            self.next = self.next.max(now) + EVERY;
            let message = ClientMessage::Say { to, text };
            (self.sent).push_back(Asked::new(Request::Say, message.clone()));
            return Some(message);
        }
        let ready = match self.waiting.front().map(|a| a.request) {
            // Its entry's piece first, unless none comes any more (refused then).
            Some(Request::Select(Some(entry))) => {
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
        if let ClientMessage::SetupMaps { from, entries, .. } = &asked.message {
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
        // Nothing new: told the sender alone, so it answers one of its own.
        let same = before == Some(state);
        let answered = |a: &Asked| a.stated() && (same || a.shown(before, state));
        if let Some(at) = self.sent.iter().position(answered) {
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
                && !matches!(
                    a.message,
                    ClientMessage::SetupSelect { .. } | ClientMessage::SetupSelectSave { .. }
                )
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
