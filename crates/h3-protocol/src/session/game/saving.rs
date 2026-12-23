//! A network game's saves (E24 M8, the second look, v167; `docs/epics/E24-design-m8.md` §8.63;
//! [`crate::wire::save`]): what the session knows of them. The save itself is its host's, a mark in
//! the game's journal: `h3-server` keeps it.
//!
//! - **Who may save** ([`GameSession::may_save`]): any seat of the running game, in its turn or not,
//!   a battle open or not. Nobody else hears of it, nothing of the game changes and no entry is made.
//! - **What a join tells** ([`GameSession::named`]): the players' names, which the game's setup had
//!   told everybody, and whether the game may be saved.
//! - **A loaded game** ([`GameSession::loaded`]) is a new one that begins with the lines of another
//!   up to a save: re-run, then made the humans' that hold a colour now (the engine's take-over and
//!   hand-over, GAM-END-009 and -008, as the original's Load sets the human flags from its records
//!   alone, `scenario_dialog_begin` 0x588330), then its seats freed, taken and the game started as a
//!   new one's. Its journal is an ordinary one: a restore needs nothing of its own for it.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use h3_contracts::PlayerId;

use h3_game::{Actor, GameCommandError, NoopSink, SystemCommand};

use super::{GameEntry, GameSession, Origin, SeatState, game_unseated, players, refused, reply};
use crate::session::{ConnId, Outbound};
use crate::wire::game::GameReject;
use crate::wire::save::is_save_name;
use crate::wire::setup::MapSummary;
use crate::wire::{Refusal, ServerMessage};

impl GameSession<'_> {
    /// The session with its players' `names` by index (missing ones empty) and whether its host
    /// keeps saves of it (`saves`), as each join tells them (`GameJoined`).
    #[must_use]
    pub fn named(mut self, mut names: Vec<String>, saves: bool) -> Self {
        names.resize(self.viewers.len(), String::new());
        self.names = names;
        self.saves = saves;
        self
    }

    /// Whether connection `conn` may save the game as `name` now, its `SaveGame` numbered `seq`: the
    /// player whose save it is, which the host then makes and answers (`GameSaved`); else why not to
    /// `out`, nothing changed. The host asks it in place of [`Self::handle`].
    pub fn may_save(
        &mut self,
        conn: ConnId,
        (seq, name): (u32, &str),
        out: &mut Vec<Outbound>,
    ) -> Option<PlayerId> {
        let Some(player) = self.seat_of(conn) else {
            out.push(game_unseated(conn, seq));
            return None;
        };
        let rejected = if !self.live() {
            Some(GameReject::NotStarted {})
        } else {
            self.over().then_some(GameReject::GameOver {})
        };
        if let Some(code) = rejected {
            let mut frames = Vec::new();
            self.reject(player, seq, code, &mut frames);
            self.route(frames, out);
            return None;
        }
        let refusal = if !self.saves {
            Refusal::SavesOff
        } else if !is_save_name(name) {
            Refusal::BadName
        } else {
            return Some(player);
        };
        out.push(refused(conn, refusal));
        None
    }

    /// The game re-run up to a save ([`Self::reopened`] with its commands, state hashes and memories;
    /// not its seats' entries nor its start) goes on as a game of its own, played by the humans
    /// `humans` (each index a player's), every other colour the computer's: a computer's colour
    /// among them taken over, then a human's not among them handed over, so that the game is never
    /// without a human between; then every seat free and every timer from its start
    /// ([`GameEntry::Loaded`]). It starts once those seats are held. Who had lost stays out, no seat
    /// of anyone's.
    ///
    /// A level-up that holds the game for its owner's answer lets no other colour change hands: its
    /// default is answered first where one does.
    ///
    /// # Errors
    ///
    /// A game that is over, and the engine's refusal of a take-over (a colour that lost, or none of
    /// the game's).
    pub fn loaded(mut self, humans: &[PlayerId]) -> Result<Self, GameCommandError> {
        if self.over() {
            return Err(GameCommandError::GameOver);
        }
        for &player in humans {
            if self.state.human(player) != Some(true) {
                self.hands(SystemCommand::TakeOver { player })?;
            } else if self.state.defeated(player).is_some() {
                return Err(GameCommandError::Defeated(player));
            }
        }
        let given: Vec<PlayerId> = players()
            .take(self.viewers.len())
            .filter(|player| self.in_play(*player) && !humans.contains(player))
            .collect();
        for player in given {
            self.hands(SystemCommand::HandOver { player })?;
        }
        self.free();
        Ok(self)
    }

    /// The system's `command` that gives a colour to another, the level-ups that hold the game
    /// answered by their defaults before.
    fn hands(&mut self, command: SystemCommand) -> Result<(), GameCommandError> {
        let system = |command| h3_game::GameCommand::System(command);
        let origin = Origin::Host(Actor::System);
        loop {
            match self.execute(origin, system(command), &mut NoopSink) {
                Err(GameCommandError::WaitingForLevelUp(player)) => {
                    self.execute(
                        origin,
                        system(SystemCommand::Answer { player }),
                        &mut NoopSink,
                    )?;
                }
                done => return done,
            }
        }
    }

    /// [`GameEntry::Loaded`]: the game waits for its humans' seats, each no one's yet, whatever the
    /// saved game's were; a seat nobody plays is nobody's to take.
    pub(super) fn free(&mut self) {
        self.entries.push(GameEntry::Loaded);
        self.clock.afresh(&self.state);
        self.left = None;
        (self.host, self.passed) = (None, false);
        (self.started, self.paused, self.resumes) = (false, false, true);
        let plays: Vec<bool> = players()
            .take(self.viewers.len())
            .map(|player| self.in_play(player))
            .collect();
        for (seat, plays) in self.taken_mut().iter_mut().zip(plays) {
            *seat = SeatState {
                issued: !plays,
                ..SeatState::new(core::mem::take(&mut seat.token))
            };
        }
    }

    /// The host saved the game as `save` for `player` (its request's number `seq`; none for its
    /// automatic save): told to the connection that holds its seat, if one does, and to nobody else
    /// (`GameSaved`: the save's id and key, and what a list shows of it, `summary`).
    pub fn tell_saved(
        &self,
        player: PlayerId,
        seq: Option<u32>,
        ((save, key), summary): ((String, String), MapSummary),
        out: &mut Vec<Outbound>,
    ) {
        let holder = self
            .taken()
            .get(player.index())
            .and_then(|seat| seat.holder);
        out.extend(holder.map(|conn| {
            let summary = Box::new(summary);
            reply(
                conn,
                &ServerMessage::GameSaved {
                    seq,
                    save,
                    key,
                    summary,
                },
            )
        }));
    }
}
