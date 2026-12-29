//! A whole game's battle played live through its host's game (E17 M7 T3b2; design §13.4): the
//! element's side of a host's whole game (an in-process `h3_protocol::session::game::GameSession`,
//! the map client's), as a seat on a server is the window's side of a server ([`crate::online`]).
//!
//! - **Two humans** (E24 M5 T6c, `CLT-STUB-5` lifted; the map client lane's design §5.34): a
//!   battle between two of a hot seat's humans is one combat screen played by both
//!   ([`GameSeat::both`]): the host hands the seat each player's messages in the order it
//!   delivered them ([`GameSeat::receive`] the record's player's, the attacker's, the original's
//!   viewing player in a hot seat; [`GameSeat::receive_other`] the other's). The record shown is
//!   the first player's, the other player's turns, acceptances and refusals read into it in their
//!   place, so each turn is the acting side's, its command sent as that side's player's
//!   ([`ToHost`]'s `side`), its targets asked for that side; the turn's own view (its hero's
//!   spell book) is that side's player's opening ([`Remote::turn_opening`]). Both sides are human
//!   here ([`Remote::humans`]): the panel in the acting side's colours, Auto Combat disabled,
//!   Surrender and Retreat by the acting side's rights, the winner's result window alone.
//!   *Provisional*: the events drawn are the record's player's (a side's hidden obstacles and a
//!   Faerie Dragon's drawn spell as that player sees them).
//!
//! - **In:** the host hands the seat its player's messages as they come ([`GameSeat::receive`]),
//!   from the game's start or from the `GameEvents` whose `BattleStarted` begins the battle. The
//!   seat follows the last battle that opened in them (E17 M7 T4, R3-3: the battles done before
//!   it are not kept), its record growing as `h3_view::game_record` reads the game's messages (the
//!   battle's `Snapshot`, its events inside `GameEvents`, the player's turns in `GameTurn`,
//!   `GameAccepted`, `GameRejected`, until `BattleEnded`). Loaded (`Ground::load_game`, which takes
//!   the seat: one seat for each battle a host shows), it stays on that battle: past the message
//!   right after its end (its last snapshot) it reads nothing more.
//! - **Out:** what the battle sends goes to the host ([`GameSeat::take_outgoing`]): its human
//!   side's commands, as the side's player's `GameCommand::Battle` numbered by the seat (the host
//!   plays each as that player's with its number, which the game's answer echoes), and each turn's
//!   question of its casts' targets (one a turn since E24 M8 T10, MCL-Q171 (b):
//!   [`ToHost::Targets`]), which the host answers ([`GameSeat::answer`]: its game's
//!   `GameQuery::BattleTargets`). A turn is played once it is answered, as a server's seat's.
//! - **Auto Combat** (E24 M5 T6d, `CLT-STUB-4` lifted; the map client lane's design §5.36): the
//!   battle's switch on a seat of one human ([`Remote::takes_auto`]) hands each turn Auto Combat
//!   plays to the host as the turn starts ([`Remote::auto`], [`ToHost::Auto`]): the host, which
//!   holds the battle's state, plays the computer's command for the side as the side's player's
//!   with the seat's number, or asks the human Auto Combat's question or offer instead
//!   ([`GameSeat::ask`], [`Remote::question`]), whose answer goes back the same way
//!   ([`Remote::reply`], [`ToHost::Answer`]). The battle keeps its switches and stops as a
//!   battle fought here keeps them (`h3_view::auto`); the seat only carries the requests.
//! - **Waiting:** none. The host's loop hands the messages over and takes what goes out between
//!   the element's passes; the battle takes what came at each pass ([`Remote::poll`]).
//!
//! An adapter beside the window's battle. *Provisional*: the names, the question the host
//! answers, the seat's own numbers (from 1, its commands' and its questions' one sequence), the
//! battle followed (the last to open in what the host hands over until it is loaded, then that
//! one: E17 M7 T4, an agent decision; T3b2's followed the first).

use std::collections::VecDeque;

use h3_protocol::wire::game::{GameCommand, GameRecordHeader, SpellTargets};
use h3_protocol::wire::{Command, Observation, Seat, ServerMessage, Side, Target};
use h3_view::game_record::{Battles, GameBattle, InGame};
use h3_view::record::Record;

use crate::battle::Remote;
use crate::live::Question;

/// What the seat sends its host ([`GameSeat::take_outgoing`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToHost {
    /// The `command` of the battle side `side`'s player for its turn, numbered `seq`: the host
    /// plays it as that player's (`GameSession::play`), whose `GameAccepted` or `GameRejected`
    /// echoes the number.
    Command {
        /// The seat's number of it.
        seq: u32,
        /// The command (`GameCommand::Battle`).
        command: GameCommand,
        /// The battle side whose turn it is (the seat's player's; either, a battle of two
        /// humans: E24 M5 T6c).
        side: Side,
    },
    /// Every target the game's rules allow the battle side `side`'s turn now (its hero's castable
    /// spells' and its active stack's own cast's; one question a turn since E24 M8 T10, MCL-Q171
    /// (b): `GameQuery::BattleTargets`), which the host answers with [`GameSeat::answer`] and `seq`.
    Targets {
        /// The seat's number of it.
        seq: u32,
        /// The battle side whose turn it is ([`ToHost::Command`]'s).
        side: Side,
    },
    /// Auto Combat plays the battle side `side`'s turn (E24 M5 T6d): the host plays the
    /// computer's command for it as of a human's side (the original's parts, `h3_battle_ai::
    /// Decision::human`) as that side's player's with the number `seq`, which the game's answer
    /// echoes; or, the computer's retreat test saying yes while the battle may still ask, asks the
    /// human Auto Combat's question for `seq` instead ([`GameSeat::ask`]).
    Auto {
        /// The seat's number of it.
        seq: u32,
        /// The battle side whose turn it is (the seat's player's).
        side: Side,
        /// The hero's cast asked first (Combat Auto Spells set as the turn started under Auto
        /// Combat): a cast, else the stack's action.
        cast: bool,
    },
    /// The human's answer `ok` (its OK, else its Cancel) to the question or offer the host asked
    /// ([`GameSeat::ask`]): the host plays what it gives (the stack's action, the Retreat or the
    /// Surrender) as the side's player's with the number `seq`, or asks the offer after the
    /// question's OK.
    Answer {
        /// The seat's number of it.
        seq: u32,
        /// The battle side whose turn it is.
        side: Side,
        /// The OK (true) or the Cancel.
        ok: bool,
    },
    /// The battle's screen takes its first input ([`GameSeat::begin`]): a host whose clock of the
    /// battle waits for its player's screen (E24 M8, design-m8 §8.68) runs it from here.
    Begun,
}

/// The element's side of a host's whole game (the module's text).
#[derive(Debug, Clone)]
pub struct GameSeat {
    /// The battles the player's messages show it, read as they came (in a battle of two humans
    /// the other's turns, acceptances and refusals too: [`GameSeat::receive_other`]).
    battles: Battles,
    /// The battles the other human's messages show it, a seat over both sides of a battle of two
    /// humans (E24 M5 T6c, [`GameSeat::both`]); none: a seat of one player.
    other: Option<Battles>,
    /// The side of the last turn read: the other human's after its `GameTurn`, else the player's.
    other_acts: bool,
    /// The seat's last number given (its commands' and questions' one sequence).
    seq: u32,
    /// What waits for the host.
    outgoing: Vec<ToHost>,
    /// A command was sent for the turn and not answered yet: its number.
    asked: Option<u32>,
    /// The turn the targets were asked for (the battle record's length then), the question's number
    /// and the host's answer once it came.
    queried: Option<(usize, u32)>,
    targets: Option<TurnTargets>,
    /// The battle record's length at the last poll.
    polled: usize,
    /// The battle loaded ([`GameSeat::follow`]), by the order they opened from 0: the seat stays
    /// on it; none, the last opened. The other human's, by its own order.
    follows: Option<usize>,
    other_follows: Option<usize>,
    /// The message right after the battle loaded ended was read: nothing more is.
    closed: bool,
    /// Auto Combat's question or offer the host asked for the request sent last (E24 M5 T6d),
    /// waiting for the human's answer.
    question: Option<Question>,
    /// The other side's player left the game in the battle ([`GameSeat::leaves`]).
    left: bool,
    /// The combinations the host asks the assembly of ([`GameSeat::assemble`]), the next first, and
    /// those answered since the host last took them.
    assemblies: VecDeque<u16>,
    assembled: Vec<(u16, bool)>,
}

impl GameSeat {
    /// A seat in the game whose player's record `header` heads (its manifest: the battle's
    /// keys and packs), no message read yet.
    #[must_use]
    pub fn new(header: &GameRecordHeader) -> Self {
        Self {
            battles: Battles::new(header),
            other: None,
            other_acts: false,
            seq: 0,
            outgoing: Vec::new(),
            asked: None,
            queried: None,
            targets: None,
            polled: 0,
            follows: None,
            other_follows: None,
            closed: false,
            question: None,
            left: false,
            assemblies: VecDeque::new(),
            assembled: Vec::new(),
        }
    }

    /// A seat over both sides of a battle between two of the host's humans (E24 M5 T6c, the
    /// module's "Two humans"): `header`'s player's record shown (the attacker's, the original's
    /// viewing player in a hot seat), the turns of `other`'s player played here too; no message
    /// read yet.
    #[must_use]
    pub fn both(header: &GameRecordHeader, other: &GameRecordHeader) -> Self {
        Self {
            other: Some(Battles::new(other)),
            ..Self::new(header)
        }
    }

    /// The player's next message from the host.
    pub fn receive(&mut self, message: &ServerMessage) {
        if self.reads() {
            self.battles.read(message);
        }
        if self.follows.is_none() {
            self.battles.keep_last();
        }
        if battle_turn(message) {
            self.other_acts = false;
        }
        self.answered(message);
    }

    /// The other human's next message from the host, in its place among the player's (a seat
    /// over both sides, [`GameSeat::both`]; a seat of one player reads none): read into the
    /// other's battles (its own view of the turn), and its battle's turns, acceptances and
    /// refusals into the record shown, so that its turns are played here.
    pub fn receive_other(&mut self, message: &ServerMessage) {
        let Some(other) = self.other.as_mut() else {
            return;
        };
        other.read(message);
        if self.follows.is_none() {
            other.keep_last();
        }
        let turn = battle_turn(message);
        let answer = matches!(
            message,
            ServerMessage::GameAccepted { .. } | ServerMessage::GameRejected { .. }
        );
        if (turn || answer) && self.reads() {
            self.battles.read(message);
        }
        if turn {
            self.other_acts = true;
        }
        self.answered(message);
    }

    /// Whether the next message is read into the record shown: loaded, the seat reads its
    /// battle's messages up to the one right after its end (its last snapshot), no later battle
    /// (E17 M7 T4, R3-3, *provisional*); else it keeps the battle opened last alone.
    fn reads(&mut self) -> bool {
        match self.follows {
            Some(_) if self.over() => !core::mem::replace(&mut self.closed, true),
            _ => true,
        }
    }

    /// The command answered (a refusal by another code than the battle's too: the record holds
    /// none of it) or the battle over: the next turn may be played.
    fn answered(&mut self, message: &ServerMessage) {
        let answered = match message {
            ServerMessage::GameAccepted { seq, .. } | ServerMessage::GameRejected { seq, .. } => {
                self.asked == Some(*seq)
            }
            _ => false,
        };
        if answered || self.over() {
            self.asked = None;
            self.question = None;
        }
    }

    /// The host's answer to the request numbered `seq` (Auto Combat's, [`ToHost::Auto`] or
    /// [`ToHost::Answer`]; E24 M5 T6d): instead of a command, the `question` (or the offer) for
    /// the human, which waits for its answer ([`Remote::reply`]). One for another request than
    /// the one waiting is dropped.
    pub fn ask(&mut self, seq: u32, question: Question) {
        if self.asked == Some(seq) {
            self.question = Some(question);
        }
    }

    /// The player of `colour` left the game (E24 M8 T10), in its place among the messages: while
    /// the battle followed is open and the other side is that player's, its side retreats (the
    /// host's game ends the battle so), which the battle tells ([`Remote::left`]).
    pub fn leaves(&mut self, colour: u8) {
        let own = usize::from(self.seat() == Seat::Defender);
        let first = self.record().and_then(Record::first_snapshot);
        let other = first.and_then(|o| o.sides.get(1 - own)?.colour);
        self.left |= other == Some(colour) && !self.over();
    }

    /// The combinations `wholes` (by number, in order) the beaten hero's artifacts complete, whose
    /// assembly the battle asks before its result window (E24 design-m6 §6.48): given in the host's
    /// pass that hands the battle's end over; each answer comes back by [`GameSeat::take_assembled`].
    pub fn assemble(&mut self, wholes: impl IntoIterator<Item = u16>) {
        self.assemblies.extend(wholes);
    }

    /// The combinations asked of and answered since the last call, each with its yes (true) or its
    /// no: a yes the host's to play as its game's assembly.
    pub fn take_assembled(&mut self) -> Vec<(u16, bool)> {
        core::mem::take(&mut self.assembled)
    }

    /// The question or offer the host's game has open for the player's turn, which another seat of
    /// the battle asked for (E24 M8 T8a: a client that took the seat up inside its battle finds it
    /// open): waits for the human's answer ([`Remote::reply`]) as one this seat asked for; nothing
    /// where a request of its own waits.
    pub fn ask_again(&mut self, question: Question) {
        if self.asked.is_none() {
            self.asked = Some(self.next_seq());
            self.question = Some(question);
        }
    }

    /// Whether the battle followed opened: the host may load the battle then
    /// (`crate::battle::Ground::load_game`). A seat not loaded follows the battle opened last
    /// (E17 M7 T4, R3-3): fed on past that battle's end, it still has it until another opens.
    #[must_use]
    pub fn opened(&self) -> bool {
        self.followed().is_some()
    }

    /// Where the battle followed stands in the game (none before it opened).
    #[must_use]
    pub fn in_game(&self) -> Option<InGame> {
        self.followed().map(|b| b.at)
    }

    /// The battle the seat follows: the one loaded, else the one opened last.
    fn followed(&self) -> Option<&GameBattle> {
        match self.follows {
            Some(index) => self.battles.get(index),
            None => self.battles.last(),
        }
    }

    /// The battle followed now stays the seat's (E17 M7 T4, R3-3): `Ground::load_game` loads it.
    pub(crate) fn follow(&mut self) {
        self.follows = self.battles.opened().checked_sub(1);
        self.other_follows = (self.other.as_ref()).and_then(|o| o.opened().checked_sub(1));
    }

    /// The other human's own record of the battle followed (a seat over both sides): the one
    /// loaded, else the one opened last.
    fn other_battle(&self) -> Option<&GameBattle> {
        let other = self.other.as_ref()?;
        match self.other_follows {
            Some(index) => other.get(index),
            None => other.last(),
        }
    }

    /// The battle side the turn is for, as the protocol's sides go.
    fn acting_side(&self) -> Side {
        if self.acting() == Seat::Defender {
            Side::Defender
        } else {
            Side::Attacker
        }
    }

    /// The battle's screen takes its first input: told the host.
    pub fn begin(&mut self) {
        self.outgoing.push(ToHost::Begun);
    }

    /// What waits for the host, in the order the battle gave it.
    pub fn take_outgoing(&mut self) -> Vec<ToHost> {
        core::mem::take(&mut self.outgoing)
    }

    /// The host's answer to the question numbered `seq` ([`ToHost::Targets`]): the `targets` the
    /// game's rules allow. An answer to another than the turn's is dropped.
    pub fn answer(&mut self, seq: u32, targets: TurnTargets) {
        if self.queried.is_some_and(|(_, asked)| asked == seq) {
            self.targets = Some(targets);
        }
    }

    /// The seat's next number.
    fn next_seq(&mut self) -> u32 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }

    /// Asks the host for the targets of the turn's casts once per turn, in one question (E24 M8 T10).
    fn ask_targets(&mut self) {
        let Some(record) = self.record() else {
            return;
        };
        if h3_view::remote::turn(record).is_none() {
            return;
        }
        let len = record.messages.len();
        let start = (record.messages.iter())
            .rposition(|m| matches!(m, ServerMessage::YourTurn { .. }))
            .unwrap_or(len);
        if self.queried.is_some_and(|(q, _)| q > start) {
            return;
        }
        self.targets = None;
        let side = self.acting_side();
        let seq = self.next_seq();
        self.outgoing.push(ToHost::Targets { seq, side });
        self.queried = Some((len, seq));
    }
}

/// A battle turn's targets (`GameAnswer::BattleTargets`; E24 M8 T10).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnTargets {
    /// Those of each spell the side's hero may cast.
    pub spells: Vec<SpellTargets>,
    /// Those of the active stack's own cast.
    pub creature: Vec<Target>,
}

/// Whether `message` is a turn of a battle's (a `GameTurn` with a battle command).
fn battle_turn(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameTurn { legal, .. }
        if legal.iter().any(|c| matches!(c, GameCommand::Battle { .. })))
}

impl Remote for GameSeat {
    /// Whether the battle's record grew since the last poll; the turn's question goes out then.
    fn poll(&mut self, _now: u64) -> Result<bool, String> {
        let len = self.record().map_or(0, |r| r.messages.len());
        let grew = len > self.polled;
        self.polled = len;
        self.ask_targets();
        Ok(grew)
    }

    fn record(&self) -> Option<&Record> {
        self.followed().map(|b| &b.record)
    }

    /// The battle's turn the game asks the player to play, once every target the turn asked for
    /// came, while no command is sent for it.
    fn turn(&self) -> Option<(&[Command], &[u16])> {
        if self.asked.is_some() || self.targets.is_none() {
            return None;
        }
        h3_view::remote::turn(self.record()?)
    }

    fn targets(&self, spell: Option<u16>) -> Option<&[Target]> {
        let targets = self.targets.as_ref()?;
        match spell {
            Some(spell) => {
                let found = targets.spells.iter().find(|t| t.spell == spell)?;
                Some(&found.targets)
            }
            None => Some(&targets.creature),
        }
    }

    fn send(&mut self, command: Command) -> Result<(), String> {
        if self.battles.open().is_none() {
            return Err("a command while no battle is open".into());
        }
        let seq = self.next_seq();
        let side = self.acting_side();
        self.outgoing.push(ToHost::Command {
            seq,
            command: GameCommand::Battle { command },
            side,
        });
        self.asked = Some(seq);
        Ok(())
    }

    /// A seat of one human (E24 M5 T6d): both sides human, the original's switch is disabled.
    fn takes_auto(&self) -> bool {
        // stub: CLT-STUB-19 (the question at the automatic Ballista's turn, Auto Combat off)
        self.other.is_none()
    }

    /// Auto Combat's request for the turn ([`ToHost::Auto`]), which waits for the host's answer
    /// as a command does.
    fn auto(&mut self, cast: bool) -> Result<(), String> {
        if self.battles.open().is_none() || !self.takes_auto() {
            return Err("Auto Combat while no battle of one human is open".into());
        }
        let seq = self.next_seq();
        let side = self.acting_side();
        self.outgoing.push(ToHost::Auto { seq, side, cast });
        self.asked = Some(seq);
        Ok(())
    }

    fn question(&self) -> Option<Question> {
        self.question
    }

    fn left(&self) -> bool {
        self.left
    }

    fn assembly(&self) -> Option<u16> {
        self.assemblies.front().copied()
    }

    fn assembly_answered(&mut self, yes: bool) {
        let answered = self.assemblies.pop_front().map(|whole| (whole, yes));
        self.assembled.extend(answered);
    }

    /// The player's battle's, or the other human's own where its hero won (each owner is told its
    /// own hero's gains alone).
    fn captured(&self) -> &[u16] {
        let own = self.followed().map_or(&[][..], |b| &b.captured);
        let other = self.other_battle().map_or(&[][..], |b| &b.captured);
        if own.is_empty() { other } else { own }
    }

    /// The human's answer to the question or offer waiting ([`ToHost::Answer`]), which waits for
    /// the host's answer in turn.
    fn reply(&mut self, ok: bool) -> Result<(), String> {
        if self.question.take().is_none() {
            return Err("no question waits for an answer".into());
        }
        let seq = self.next_seq();
        let side = self.acting_side();
        self.outgoing.push(ToHost::Answer { seq, side, ok });
        self.asked = Some(seq);
        Ok(())
    }

    fn seat(&self) -> Seat {
        self.record().map_or(Seat::Spectator, |r| r.header.seat)
    }

    /// The seat's own side; both, a seat over a battle of two humans (E24 M5 T6c).
    fn humans(&self) -> [bool; 2] {
        if self.other.is_some() {
            return [true, true];
        }
        crate::battle::seat_humans(self.seat())
    }

    /// The side of the last turn read: the other human's after its turn (E24 M5 T6c).
    fn acting(&self) -> Seat {
        match (self.seat(), self.other_acts) {
            (Seat::Attacker, true) => Seat::Defender,
            (Seat::Defender, true) => Seat::Attacker,
            (seat, _) => seat,
        }
    }

    /// The other human's own opening on its turns (E24 M5 T6c): its hero's private part.
    fn turn_opening(&self) -> Option<&Observation> {
        self.other_battle()
            .filter(|_| self.other_acts)?
            .record
            .first_snapshot()
    }

    fn over(&self) -> bool {
        self.record().is_some_and(|r| {
            r.messages
                .iter()
                .any(|m| matches!(m, ServerMessage::GameEnded { .. }))
        })
    }
}

#[cfg(test)]
mod tests;
