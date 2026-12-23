//! The connection of a seat under play, lost and dialed again (E24 M8 T8a,
//! `docs/epics/E24-design-m8.md` §8.50 step 2, *provisional*).
//!
//! - **Lost** ([`Remote::lose`]): the connection closed, silent past [`Remote`]'s silence, or the
//!   server's goodbye of a shutdown, an idle or a slow connection, a leaving nobody asked for. The
//!   seat is then *down*: its calls tell it nothing new and are no error, a query asked waits, a
//!   chat line waits.
//! - **Dialed again** ([`Remote::mend`]): on a thread of its own ([`redial`]: the dial, the seat
//!   re-taken by its token, its record fetched), so that a window's pass only looks whether it is
//!   done; a failed one again [`REDIAL`] later, without a bound (the server's grace ends it by its
//!   refusal, else the player by leaving; an unattended session after [`UNATTENDED`]).
//! - **Gone** ([`Gone`]): what the server said that no new connection mends; the calls then fail
//!   with it, as every loss did before E24 M8 T8a.
//! - **A command under way** ([`Remote::under_way`]): waits [`IN_PLACE`] for the new connection, the
//!   missed frames telling whether the server had it; sent again with its own number if it had not.
//!   Past that it is left ([`Unanswered`]), what became of it known at the re-join.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use h3_battle_client::net::Connection;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage};

use super::{Ask, Dial, Fetched, Joined, KEPT, Redial, Remote, Sent, fetch, open};
use crate::hot_seat::number;

/// The least time between two dials of a lost connection (the battle client's).
const REDIAL: Duration = Duration::from_secs(1);

/// The longest a call under way at the loss waits for the new connection (*provisional*: a blip
/// re-joins well within one second; a window stands meanwhile, as for any answer).
pub(super) const IN_PLACE: Duration = Duration::from_secs(3);

/// How long an unattended session dials a server that does not answer before it gives up
/// (*provisional*: the server's own grace for a whole game's seat, 300 s by default).
pub(super) const UNATTENDED: Duration = Duration::from_secs(300);

/// Why a seat is dialed no more (E24 M8 T8a): what the server said that no new connection mends.
/// Every other end of a connection is a loss, dialed again ([`Gone::said`], [`Gone::refused`] give
/// none). What the player is told of it is the leaving's (E24 M8 T8b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    /// The seat's colour is the computer's: resigned, or away beyond the server's grace.
    HandedOver,
    /// The game paused: a join resumes it, so none is made unasked (it would undo the host's
    /// pause).
    Paused,
    /// Another connection took the seat, with its token or as its account.
    Replaced,
    /// The game is void: the server's limit of commands reached without an end.
    Void,
    /// The server refused the seat's re-join, or a request of the seat's.
    Refused(Refusal),
    /// The server closed the connection for another reason.
    Closed(GoodbyeReason),
    /// What answers at the address now is not the server it was (its key, its protocol), or the
    /// seat's record there does not read.
    Fault,
}

impl Gone {
    /// What the server's goodbye `reason` leaves of the seat: none where it may be dialed again
    /// (a shutdown, the idle timeout, a connection too slow, a leaving not asked for).
    #[must_use]
    pub const fn said(reason: GoodbyeReason) -> Option<Self> {
        match reason {
            GoodbyeReason::Shutdown
            | GoodbyeReason::IdleTimeout
            | GoodbyeReason::TooSlow
            | GoodbyeReason::Left => None,
            GoodbyeReason::HandedOver => Some(Self::HandedOver),
            GoodbyeReason::Paused => Some(Self::Paused),
            GoodbyeReason::Replaced => Some(Self::Replaced),
            GoodbyeReason::CommandLimit => Some(Self::Void),
            reason => Some(Self::Closed(reason)),
        }
    }

    /// What the server's refusal `reason` of the seat's re-join leaves of it: none where it may be
    /// dialed again (a server full or draining).
    #[must_use]
    pub const fn refused(reason: Refusal) -> Option<Self> {
        match reason {
            Refusal::TooManyGames | Refusal::Draining => None,
            Refusal::HandedOver => Some(Self::HandedOver),
            reason => Some(Self::Refused(reason)),
        }
    }
}

/// Why a dial failed: again later, or never ([`Gone`]), with its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Failed {
    Again(String),
    Never(Gone, String),
}

impl Failed {
    /// The server's goodbye `reason` in the dial.
    pub(super) fn said(reason: GoodbyeReason) -> Self {
        Self::of(Gone::said(reason), format!("goodbye: {reason:?}"))
    }

    /// The server's refusal `reason` in the dial.
    pub(super) fn refused(reason: Refusal) -> Self {
        Self::of(Gone::refused(reason), format!("refused: {reason:?}"))
    }

    /// The server is not the one it was, or what it sent does not read.
    pub(super) const fn fault(why: String) -> Self {
        Self::Never(Gone::Fault, why)
    }

    fn of(gone: Option<Gone>, why: String) -> Self {
        match gone {
            Some(gone) => Self::Never(gone, why),
            None => Self::Again(why),
        }
    }

    /// Its text, a first dial's error.
    pub(super) fn text(self) -> String {
        match self {
            Self::Again(why) | Self::Never(_, why) => why,
        }
    }
}

/// Why the seat's view must open again (E24 M8 T8a, [`Remote::anew`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anew {
    /// The server cut the seat's record while it was away: it begins at a snapshot past a gap.
    Cut,
    /// The server restarted and told the game afresh: another record, numbered from 1.
    Afresh,
    /// The server took a command the seat had given up at a loss, of which the view laid out
    /// nothing.
    Taken,
}

/// The seat's link to its server.
#[derive(Debug)]
pub(super) enum Link {
    Up(Connection),
    Down(Down),
}

/// A connection lost: since when, when the next dial is due, the dial under way.
#[derive(Debug)]
pub(super) struct Down {
    /// Why it was lost, then why the last dial failed.
    why: String,
    since: Sent,
    due: Sent,
    dial: Option<Receiver<Result<Taken, Failed>>>,
}

/// The seat re-taken over a new connection.
#[derive(Debug)]
struct Taken {
    connection: Connection,
    joined: Joined,
    /// What it missed ([`fetch`]).
    fetched: Fetched,
    /// What happened, a line each.
    lines: Vec<String>,
}

/// What happened to the seat's connection, for its report and its player ([`Remote::news`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// The connection was lost, and why.
    Lost(String),
    /// The seat re-joined: the dial's lines, then what it missed and how long it was away.
    Back(Vec<String>),
    /// A chat line of the seat's the server refused, and why (E24 M8, the second look).
    Unsaid(Refusal),
}

impl News {
    /// Its lines for the report.
    #[must_use]
    pub fn lines(self) -> Vec<String> {
        match self {
            Self::Lost(why) => vec![format!("the connection was lost: {why}")],
            Self::Back(lines) => lines,
            Self::Unsaid(why) => vec![format!("a chat line refused: {why:?}")],
        }
    }
}

/// A command the seat left at a loss, not known answered ([`Remote::under_way`]): its number, the
/// message, and whether a battle seat gave it, which waits for its answer: it is then sent again at
/// the re-join if the server had it not; the map's is not (its player gives it again).
#[derive(Debug, Clone)]
pub(super) struct Unanswered {
    seq: u32,
    message: ClientMessage,
    battle: bool,
}

/// What a dial of a lost seat needs, owned by its thread.
struct Redialed {
    redial: Redial,
    game: u32,
    player: u8,
    token: String,
    /// The seat's last number taken, and the last messages it has.
    seq: u32,
    last: Vec<ServerMessage>,
}

/// The seat of `ask` re-taken by its token over a new connection, what it missed fetched.
fn redial(ask: &Redialed) -> Result<Taken, Failed> {
    let mut lines = Vec::new();
    let join = Ask::Join(ask.game);
    let dial = Dial {
        address: &ask.redial.address,
        ask: &join,
        player: ask.player,
        computers: &[],
        token: Some(&ask.token),
        name: &ask.redial.name,
        pins: &ask.redial.pins,
    };
    let (connection, joined) = open(&dial, &mut lines)?;
    let seq = ask.seq.max(joined.last.unwrap_or(0));
    let fetched = fetch(&connection, seq.saturating_add(1), &ask.last)?;
    Ok(Taken {
        connection,
        joined,
        fetched,
        lines,
    })
}

impl Remote {
    /// Why the seat is dialed no more (E24 M8 T8a, design-m8 §8.50): set with the error that ends
    /// its play; none while it is seated, or lost and dialed again.
    #[must_use]
    pub fn gone(&self) -> Option<&Gone> {
        self.gone.get().map(|(gone, _)| gone)
    }

    /// Whether the connection is lost and dialed again (E24 M8 T8a): not once the seat is gone,
    /// nor once the game is over (nothing more comes then).
    #[must_use]
    pub fn down(&self) -> bool {
        self.unlinked() && self.gone.get().is_none() && !self.over.get()
    }

    /// Whether what the seat sends waits for a connection that may come: lost, the seat not gone.
    pub(super) fn away(&self) -> bool {
        self.unlinked() && self.gone.get().is_none()
    }

    /// Whether there is no connection, for whatever reason.
    pub(super) fn unlinked(&self) -> bool {
        matches!(*self.link.borrow(), Link::Down(_))
    }

    /// Why the view must open again since the last call (E24 M8 T8a), none where it goes on: the
    /// seat's messages do not follow those it laid out.
    pub fn anew(&self) -> Option<Anew> {
        self.anew.take()
    }

    /// What happened to the connection since the last call, in order.
    pub fn news(&self) -> Vec<News> {
        self.news.take()
    }

    /// The error of a call on a lost connection.
    pub(super) fn lost(&self) -> String {
        match (&*self.link.borrow(), self.gone.get()) {
            (_, Some((_, why))) => why.clone(),
            (Link::Down(down), None) => down.why.clone(),
            (Link::Up(_), None) => "the connection dropped".to_owned(),
        }
    }

    /// The connection lost for `why`: dialed again at once ([`Remote::mend`]); nothing on one lost
    /// already. What waited to be sent goes with it.
    pub(super) fn lose(&self, why: &str) {
        if self.unlinked() {
            return;
        }
        self.unlink(why, Duration::ZERO);
        if !self.over.get() {
            self.news.borrow_mut().push(News::Lost(why.to_owned()));
        }
    }

    /// The connection given up for `why`, the next dial due in `pause`.
    pub(super) fn unlink(&self, why: &str, pause: Duration) {
        let now = Sent::now();
        *self.link.borrow_mut() = Link::Down(Down {
            why: why.to_owned(),
            since: now,
            due: now + pause,
            dial: None,
        });
        // The chat's lines that did not go are said once the seat is back; the rest is asked again.
        let unsent = self.pace.borrow_mut().clear().into_iter();
        let said = unsent.filter_map(|message| match message {
            ClientMessage::Say { to, text } => Some((to, text)),
            _ => None,
        });
        self.lines.borrow_mut().again(said.collect());
        self.ping.set(None);
    }

    /// The seat gone for good (`gone`, in the words `why`), its connection given up.
    pub(super) fn end(&self, gone: Gone, why: &str) {
        self.gone.get_or_init(|| (gone, why.to_owned()));
        if !self.unlinked() {
            self.unlink(why, Duration::ZERO);
        }
    }

    /// The server's goodbye `reason`: the connection lost, or the seat gone. Its text.
    pub(super) fn farewell(&self, reason: GoodbyeReason) -> String {
        match Failed::said(reason) {
            Failed::Again(why) => {
                self.lose(&why);
                why
            }
            Failed::Never(gone, why) => {
                self.end(gone, &why);
                why
            }
        }
    }

    /// The lost connection dialed again when due and the seat re-taken once the dial is done: whether
    /// it is up. Waits for it at most `within` ([`Duration::ZERO`]: only looks).
    ///
    /// # Errors
    /// The seat is gone; it has no token (an account's: E28); an unattended session gave up.
    pub(super) fn mend(&self, within: Duration) -> Result<bool, String> {
        let until = Sent::now() + within;
        loop {
            if !self.unlinked() {
                return Ok(true);
            }
            if self.gone.get().is_some() {
                return Err(self.lost());
            }
            let Some(dialed) = self.dialed(until)? else {
                return Ok(false);
            };
            match dialed {
                Ok(taken) => self.take_up(taken)?,
                Err(Failed::Never(gone, why)) => self.end(gone, &why),
                Err(Failed::Again(why)) => {
                    if let Link::Down(down) = &mut *self.link.borrow_mut() {
                        (down.why, down.due, down.dial) = (why, Sent::now() + REDIAL, None);
                    }
                }
            }
        }
    }

    /// The dial under way, begun when due, waited for until `until`: what it gave, none while it
    /// is not done.
    fn dialed(&self, until: Sent) -> Result<Option<Result<Taken, Failed>>, String> {
        loop {
            let now = Sent::now();
            let left = until.saturating_duration_since(now);
            let pause = {
                let mut link = self.link.borrow_mut();
                let Link::Down(down) = &mut *link else {
                    return Ok(None);
                };
                if let Some(bound) = self.give_up.get()
                    && now.saturating_duration_since(down.since) > bound
                {
                    return Err(format!("no connection in {bound:?}: {}", down.why));
                }
                if down.dial.is_none() && now >= down.due {
                    down.dial = Some(self.dial()?);
                }
                match &down.dial {
                    Some(dial) => {
                        return Ok(match dial.recv_timeout(left) {
                            Ok(dialed) => Some(dialed),
                            Err(RecvTimeoutError::Timeout) => None,
                            Err(RecvTimeoutError::Disconnected) => {
                                Some(Err(Failed::Again("the dial's thread ended".to_owned())))
                            }
                        });
                    }
                    None => down.due.saturating_duration_since(now),
                }
            };
            if left.is_zero() {
                return Ok(None);
            }
            std::thread::sleep(pause.min(left));
        }
    }

    /// A dial of the seat begun on a thread of its own ([`redial`]).
    fn dial(&self) -> Result<Receiver<Result<Taken, Failed>>, String> {
        let token = self.token.clone();
        let ask = Redialed {
            redial: self.redial.clone(),
            game: self.game,
            player: self.player.raw(),
            token: token.ok_or("a seat without a token: E28's accounts")?,
            seq: self.seq.get(),
            last: self.had(),
        };
        let (done, dialed) = mpsc::channel();
        std::thread::Builder::new()
            .name("h3-map-view dial".to_owned())
            .spawn(move || {
                // The seat may be gone meanwhile: the new connection is dropped with the channel.
                let _ = done.send(redial(&ask));
            })
            .map_err(|e| format!("the dial's thread: {e}"))?;
        Ok(dialed)
    }

    /// The last messages the seat has: told, then kept to tell.
    fn had(&self) -> Vec<ServerMessage> {
        let mut had: Vec<_> = self.told.borrow().iter().cloned().collect();
        let pending = self.pending.borrow();
        had.extend(pending.iter().filter(|m| number(m).is_some()).cloned());
        had
    }

    /// `message`, a numbered frame, told the seat.
    pub(super) fn remember(&self, message: &ServerMessage) {
        let mut told = self.told.borrow_mut();
        if told.len() == KEPT {
            told.pop_front();
        }
        told.push_back(message.clone());
    }

    /// The seat re-taken: the new connection its own, its numbers going on from the later of its own
    /// and `GameJoined`'s last, what it missed kept to tell (the frames after the last it has, the
    /// fresh `GameSnapshot` a re-taken seat gets among them, then what came meanwhile), what it
    /// waits for asked again.
    fn take_up(&self, taken: Taken) -> Result<(), String> {
        let Taken {
            connection,
            joined,
            fetched: Fetched { missed, renewed },
            mut lines,
        } = taken;
        self.hold_afresh();
        let after = self.had().last().and_then(number).unwrap_or(0);
        let since = missed.iter().filter(|m| number(m).is_some()).count();
        if renewed == Some(Anew::Afresh) {
            // Another record: what was kept of the one before is not told (its chat lines are).
            (self.pending.borrow_mut()).retain(|m| number(m).is_none());
            self.told.borrow_mut().clear();
            self.afresh.set(true);
            lines.push("the game told afresh: the server restarted".to_owned());
        }
        self.clock.set(joined.clock.or(self.clock.get()));
        let last = joined.last.unwrap_or(0);
        self.seq.set(self.seq.get().max(last));
        self.accepted.set(last);
        self.pending.borrow_mut().extend(missed);
        let up = Link::Up(connection);
        if let Link::Down(down) = self.link.replace(up) {
            lines.push(format!(
                "re-joined after message {after}: {since} since, {} ms down",
                down.since.elapsed().as_millis()
            ));
        }
        self.quiet.set(Sent::now());
        self.heard_at.set(Sent::now());
        self.news.borrow_mut().push(News::Back(lines));
        // The queries whose answers the lost connection took with it sent again (E24 M8 T5a).
        let sent: Vec<_> = self.sent.borrow_mut().drain(..).map(|(_, q)| q).collect();
        // The command left: the server had it, or it is the battle seat's to send again.
        let left = self.unanswered.take();
        let mut again = None;
        let mut anew = renewed;
        match left {
            Some(left) if self.answered_for(left.seq) => {
                anew = anew.or((!left.battle).then_some(Anew::Taken));
            }
            Some(left) if left.battle => again = Some(left.message),
            // Never sent again: its number is the next command's.
            Some(left) => self
                .seq
                .set(self.seq.get().min(left.seq.saturating_sub(1)).max(last)),
            None => {}
        }
        self.renewed.set(renewed.is_some());
        self.anew.set(self.anew.take().or(anew));
        for query in sent {
            self.post(query)?;
        }
        if let Some(message) = again {
            self.put(message)?;
        }
        // Its turn's word, which the lost connection may have taken with it (E24 M8 T10).
        if let Some(day) = self.begun.get() {
            self.put(ClientMessage::TurnBegun { day })?;
        }
        self.flush();
        Ok(())
    }

    /// Whether the server had the command numbered `seq` at the last re-join: accepted (its last
    /// number), or refused or answered by a question among what the seat was told since (neither
    /// takes a number there).
    pub(super) fn answered_for(&self, seq: u32) -> bool {
        let answers = |m: &ServerMessage| match m {
            ServerMessage::GameRejected { seq: s, .. } => *s == seq,
            ServerMessage::GameAsked { seq: s, .. } => *s == Some(seq),
            _ => false,
        };
        self.accepted.get() >= seq || self.pending.borrow().iter().any(answers)
    }

    /// The loss of the connection with `message`, a command numbered `seq`, under way: the seat
    /// re-taken within [`IN_PLACE`], the command sent again with the same number unless the server
    /// had it. Whether it had it and tells its answer no more (the record began anew since): the
    /// game took it, the snapshot after it shows it. Else its answers come, among the missed or
    /// later. `battle`: a battle seat's.
    ///
    /// # Errors
    /// `why`, the loss, when no connection came in time: the command is left ([`Unanswered`]); the
    /// seat is gone.
    pub(super) fn under_way(
        &self,
        (seq, message, battle): (u32, &ClientMessage, bool),
        why: String,
    ) -> Result<bool, String> {
        if !self.unlinked() {
            return Err(why);
        }
        if !self.mend(self.in_place.get())? {
            self.leave(seq, message, battle);
            return Err(why);
        }
        if !self.answered_for(seq) {
            self.put(message.clone())?;
            return Ok(false);
        }
        Ok(self.renewed.take())
    }

    /// The command `given` (its number, the message, whether a battle seat's) sent. On a connection
    /// lost already (E24 M8 T8a) as one lost under it: mended in place, a battle seat's not waited
    /// for (it goes once the seat is back).
    ///
    /// # Errors
    /// The connection did not come back in time: the command is left; the seat is gone.
    pub(super) fn give(&self, given: (u32, &ClientMessage, bool)) -> Result<(), String> {
        let (seq, message, battle) = given;
        if battle && self.down() {
            self.leave(seq, message, battle);
            return Err(self.lost());
        }
        match self.put(message.clone()) {
            Ok(()) => Ok(()),
            // Not sent before: the server cannot have had it.
            Err(why) => self.under_way(given, why).map(|_| ()),
        }
    }

    /// The command `message` numbered `seq` left unanswered until the re-join.
    pub(super) fn leave(&self, seq: u32, message: &ClientMessage, battle: bool) {
        self.unanswered.replace(Some(Unanswered {
            seq,
            message: message.clone(),
            battle,
        }));
    }

    /// An unattended session's connection (`h3-map-view connect` without a window): a call under way
    /// at a loss waits as long as the server takes, up to [`UNATTENDED`], after which it fails.
    pub fn unattended(&self) {
        self.in_place.set(UNATTENDED);
        self.give_up.set(Some(UNATTENDED));
    }
}

#[cfg(test)]
impl Remote {
    /// The connection's silence and a command's wait for a new one set (a test's shorter).
    pub(crate) fn times(&self, silence: Duration, in_place: Duration) {
        self.silence.set(silence);
        self.in_place.set(in_place);
    }
}
