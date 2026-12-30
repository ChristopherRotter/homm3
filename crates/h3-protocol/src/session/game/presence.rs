//! What a running game's seats are told of each other's connections and of the host's role (E24 M8
//! T8b, `docs/epics/E24-design-m8.md` §8.50 "Step b7"; MCL-Q150 (a)), and which seats an ended
//! game still waits for.
//!
//! - **A seat away, a seat back.** The original tells a leaving at once (its chat's GENRLTXT 470)
//!   and gives the colour to the computer; here the seat keeps its grace
//!   ([`GameSession::hand_over_after`]), and the others learn that it runs: `SeatAway` with what is
//!   left of it, `SeatBack` once a connection holds the seat again. Each viewer keeps which seats it
//!   was told away ([`Presence`]); after each of its steps the host has the session compare
//!   ([`GameSession::tell_presence`]), so that whatever took or freed a seat meanwhile is told once,
//!   and a seat re-taken within one step not at all. Only a human's still in the game
//!   ([`GameSession::in_play`]): a hand-over and a defeat are told by their own events, and
//!   neither is a coming back. A joiner is told those away then.
//! - **The host's role** ([`GameSession::pass_host`]). The seat taken first hosts the game; once its player is handed over or defeated the next human in the game by index
//!   does, as another machine becomes the original's host (its message 1015, GENRLTXT 471). Derived
//!   with each command applied, so a restore has it with no entry of its own; told as `GameHost`.
//! - **None of it is the game's**: no number, no record, no entry (as the chat's lines), nothing
//!   that names a connection, an address or an account. The game's spectators are told none, as of
//!   the chat (they see every player's record, which holds none of it).
//! - **The end while a seat is away** ([`GameSession::awaited`]): a seat whose player was in the
//!   game when its own end came (the game's, or its defeat before it) with no connection holding
//!   it has not heard it; the host keeps an ended game for such a seat's join a while.
//! - **Nobody there** ([`GameSession::forsaken`]; v168): a game its host keeps no save of is over
//!   once it stood empty for a while.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{Actor, SystemCommand};

use super::{GameSession, players, reply};
use crate::session::{ConnId, Outbound};
use crate::wire::ServerMessage;

/// What a viewer's connection was told of the others' ([`GameSession::tell_presence`]): nothing yet
/// at each join of its seat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Presence {
    /// The seats it was told away, not told back since.
    away: BTreeSet<PlayerId>,
    /// The player it was told hosts the game; none: the seat taken first, as at its start.
    host: Option<PlayerId>,
}

impl GameSession<'_> {
    /// Tells each seat a connection holds what it was not told yet of the other seats of the
    /// running game: each away (`SeatAway`), each it was told away and is held again (`SeatBack`),
    /// and the host's role once it passed on (`GameHost`); then who saved the game
    /// ([`super::saving`]). A game of connections' host calls it
    /// after each of its steps, once the step's frames are in `out`; nothing is told before the
    /// start and after its end, nor in-process, where the host holds every
    /// seat.
    pub fn tell_presence(&mut self, out: &mut Vec<Outbound>) {
        if !self.timed() {
            return;
        }
        let mut away = Vec::new();
        let mut held: Vec<(PlayerId, ConnId)> = Vec::new();
        for (player, seat) in players().zip(self.taken()) {
            match seat.holder {
                Some(conn) => held.push((player, conn)),
                None if self.in_play(player) => {
                    let left = self.grace.map(|grace| grace.saturating_sub(seat.away));
                    let left = left.map(|ms| u32::try_from(ms).unwrap_or(u32::MAX));
                    away.push((player, left));
                }
                None => {}
            }
        }
        let host = self.host.filter(|_| self.passed);
        for &(to, conn) in &held {
            let told = &mut self.viewers[to.index()].presence;
            for &(player, grace_ms) in &away {
                if told.away.insert(player) {
                    let player = player.raw();
                    out.push(reply(conn, &ServerMessage::SeatAway { player, grace_ms }));
                }
            }
            // No longer away: held again, or no more a human in the game (told by its events).
            told.away.retain(|player| {
                if held.iter().any(|(holder, _)| holder == player) {
                    let player = player.raw();
                    out.push(reply(conn, &ServerMessage::SeatBack { player }));
                }
                away.iter().any(|(gone, _)| gone == player)
            });
            if let Some(player) = host.filter(|_| told.host != host) {
                let player = player.raw();
                out.push(reply(conn, &ServerMessage::GameHost { player }));
            }
            told.host = host;
            let saved = core::mem::take(&mut self.viewers[to.index()].saved);
            out.extend(saved.into_iter().map(|player| {
                let player = player.raw();
                reply(conn, &ServerMessage::GameSavedBy { player })
            }));
        }
    }

    /// The host's role passed on once its player is no more a human in the going game (handed over
    /// or defeated): to the next by index that is, the first after the last. Called with each
    /// command applied, a restore's too.
    pub(super) fn pass_host(&mut self) {
        let Some(host) = self
            .host
            .filter(|host| !self.over() && !self.in_play(*host))
        else {
            return;
        };
        let after = players().take(self.viewers.len());
        let (before, after): (Vec<_>, Vec<_>) = after.partition(|player| *player <= host);
        let next = after.into_iter().chain(before);
        if let Some(next) = next.into_iter().find(|player| self.in_play(*player)) {
            self.host = Some(next);
            self.passed = true;
        }
    }

    /// The players whose end the command that told `events` brought, the game's or their defeat,
    /// have not heard it if no connection holds their seats.
    pub(super) fn miss(&mut self, events: &[h3_game::GameEvent]) {
        let over = self.over();
        for player in players().take(self.taken().len()) {
            let beaten = (events.iter()).any(|event| {
                matches!(event, h3_game::GameEvent::PlayerDefeated { player: p, .. } if *p == player)
            });
            // A colour handed over is no one's to come back to.
            let human = self.state.human(player) == Some(true);
            let ended = human && (beaten || (over && self.state.defeated(player).is_none()));
            let seat = &mut self.taken_mut()[player.index()];
            seat.missed |= ended && seat.holder.is_none();
        }
    }

    /// Nobody is in the running game, and its host keeps no save to go on from (E24 M8, v168): each
    /// human still in it is handed over, and with the last one it is over (GAM-END-005), its end
    /// told as any. The system's commands, a level-up that holds the game answered by its default
    /// before (nobody is there to choose). Nothing in a game somebody is in, or that does not run.
    pub fn forsaken(&mut self, out: &mut Vec<Outbound>) {
        if self.seated() || !self.timed() {
            return;
        }
        let (mut frames, mut moved) = (Vec::new(), true);
        while moved
            && let Some(player) = players()
                .take(self.viewers.len())
                .find(|player| self.in_play(*player))
        {
            let command = match self.state.waiting_for() {
                Some(player) => SystemCommand::Answer { player },
                None => SystemCommand::HandOver { player },
            };
            let command = h3_game::GameCommand::System(command);
            moved = self.act((Actor::System, command), &mut frames);
        }
        self.route(frames, out);
    }

    /// Whether a seat that was away at its end did not come since (E24 M8 T8b): the host keeps the
    /// ended game for its join, which is answered as any (`GameJoined`, its snapshot; its record
    /// holds the end, the replay is the game's). A restore forgets a defeated player's (the
    /// journal does not say who was there), and an ended game is never restored.
    pub fn awaited(&self) -> bool {
        self.over() && self.taken().iter().any(|seat| seat.missed)
    }
}
