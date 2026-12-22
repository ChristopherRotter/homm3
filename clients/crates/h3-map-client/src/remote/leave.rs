//! A seat that leaves its game (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50 step b1,
//! *provisional*): the seat resigned for good ([`Remote::resign`]: its colour the server's
//! computer's at once), the connection left with the seat its player's still ([`Remote::part`]),
//! the game paused by its host or a pause asked of it ([`Remote::pause`]). Each asked of the server
//! and its answer waited for, as a command's is; the frames that come meanwhile are kept for the
//! seat's next call.

use std::time::Duration;

use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, ServerMessage};

use super::{Gone, Remote};

/// How long a leaving waits for the server's goodbye (*provisional*): the message is on its way
/// then; the server ends the connection by itself.
const PARTING: Duration = Duration::from_secs(2);

/// What became of a pause asked ([`Remote::pause`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pausing {
    /// The game paused: the seat was its host's. Every seat is told goodbye, the server keeps the
    /// game ([`Gone::Paused`]).
    Paused,
    /// Told to every player, the host's to decide.
    Asked,
    /// Refused: asked already since the last command, the game over or not started.
    Refused(GameReject),
}

impl Remote {
    /// The address the seat was dialed at.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.redial.address
    }

    /// The seat's player resigned from the running game (`ClientMessage::Resign`, SRV-Q39 (a)):
    /// the colour the computer's at once, every player told, the connection closed with
    /// [`Gone::HandedOver`]; none then. Else the game's refusal, the seat kept (another player's
    /// level-up holds the game, the player is defeated, the game is over).
    ///
    /// # Errors
    /// The connection is lost (nothing resigned as far as the seat knows: the server's grace runs),
    /// or the seat gone already.
    pub fn resign(&self) -> Result<Option<GameReject>, String> {
        let seq = self.next();
        self.put(ClientMessage::Resign { seq })?;
        let mut held = Vec::new();
        let answer = loop {
            match self.read(self.silence.get()) {
                Ok(message) => {
                    let refused = match &message {
                        ServerMessage::GameRejected { seq: s, code, .. } if *s == seq => {
                            Some(*code)
                        }
                        _ => None,
                    };
                    held.push(message);
                    if refused.is_some() {
                        break Ok(refused);
                    }
                }
                Err(_) if self.gone() == Some(&Gone::HandedOver) => break Ok(None),
                Err(why) => break Err(why),
            }
        };
        self.pending.borrow_mut().extend(held);
        answer
    }

    /// The host's pause of the game, or another seat's ask for one (`ClientMessage::Pause`): the
    /// server keeps a paused game; a seat's join resumes it.
    ///
    /// # Errors
    /// The connection is lost, or the seat gone already.
    pub fn pause(&self) -> Result<Pausing, String> {
        let seq = self.seq.get().saturating_add(1);
        self.put(ClientMessage::Pause { seq })?;
        let mut held = Vec::new();
        let answer = loop {
            match self.read(self.silence.get()) {
                Ok(message) => {
                    let answer = match &message {
                        ServerMessage::GamePauseAsked { player, .. }
                            if *player == self.player.raw() =>
                        {
                            Some(Pausing::Asked)
                        }
                        // A refusal takes the number (the seat's next command goes past it).
                        ServerMessage::GameRejected { seq: s, code, .. } if *s == seq => {
                            self.seq.set(seq);
                            Some(Pausing::Refused(*code))
                        }
                        _ => None,
                    };
                    held.push(message);
                    if let Some(answer) = answer {
                        break Ok(answer);
                    }
                }
                Err(_) if self.gone() == Some(&Gone::Paused) => break Ok(Pausing::Paused),
                Err(why) => break Err(why),
            }
        };
        self.pending.borrow_mut().extend(held);
        answer
    }

    /// The connection left (`ClientMessage::Leave`), the seat its player's still: its token takes
    /// it again within the server's grace. The server's goodbye waited for ([`PARTING`]), so that
    /// the message is not lost with the connection; the seat is dialed no more
    /// ([`Gone::Closed`] with `Left`). Nothing on a seat gone or a connection lost.
    pub fn part(&self) {
        self.parted(true);
    }

    /// As [`Remote::part`], the goodbye not waited for (E24 M8, design-m8 §8.54): for a program that
    /// goes on, whose connection's own thread sends what is queued, the leaving last, before it
    /// closes. (A leaving the pace holds back behind a burst is waited for all the same.)
    pub fn part_at_once(&self) {
        self.parted(false);
    }

    fn parted(&self, waits: bool) {
        if self.unlinked() || self.put(ClientMessage::Leave {}).is_err() {
            return;
        }
        // The goodbye ends the seat here, no loss to tell of.
        self.over.set(true);
        if waits || self.pace.borrow().waiting() > 0 {
            let mut held = Vec::new();
            while let Ok(message) = self.read(PARTING) {
                held.push(message);
            }
            self.pending.borrow_mut().extend(held);
        }
        self.end(Gone::Closed(GoodbyeReason::Left), "left");
    }
}
