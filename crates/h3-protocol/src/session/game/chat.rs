//! The chat (E24 M8 T5b2c4a, `docs/epics/E24-design-m8.md` §8.29; MCL-Q102 (a)): a seat's line
//! sent on to the connections that hold the other seats, as the original's network game sends a
//! typed line (`chat_send` 0x5547C0: message 1004 to every machine, or a whisper to one colour's
//! seat alone, none to a seat without one). A line is no game state: it takes no number, is not
//! journaled and enters no record (the original's lives only in each screen chat), and a seat not
//! held when it comes never gets it.
//!
//! *Provisional* (T5b2c4a, agent decisions): the line's rule ([`crate::wire::is_line`]), a line
//! at any phase (before the start too: the scenario screen's chat, T7's), the game's spectators
//! told none (the original has none), no bound of the chat's own beyond the connection's messages
//! a second.

use alloc::string::String;
use alloc::vec::Vec;

use h3_contracts::PlayerId;

use super::{GameSession, game_unseated, players, refused, reply};
use crate::session::{ConnId, Outbound};
use crate::wire::{Refusal, ServerMessage, is_line};

impl GameSession<'_> {
    /// Connection `conn`'s chat line `text`, to every other player or, with `to`, whispered to
    /// that player: sent on as `Said` with the seat's player to the connections that hold the
    /// addressed seats, never to `conn`. A connection without a seat is answered `NotSeated`
    /// numbered 0 (it is no viewer); a text that is no line, or a `to` that is not another player
    /// of the game, `Refused { BadLine }`; neither tells anyone anything.
    pub(super) fn say(
        &mut self,
        conn: ConnId,
        to: Option<u8>,
        text: String,
        out: &mut Vec<Outbound>,
    ) {
        let Some(from) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, 0));
        };
        let to = to.map(PlayerId::new);
        let seats = self.taken().len();
        let other = |player: PlayerId| player != from && usize::from(player.raw()) < seats;
        if !is_line(&text) || !to.is_none_or(other) {
            return out.push(refused(conn, Refusal::BadLine));
        }
        let said = ServerMessage::Said {
            from: from.raw(),
            whisper: to.is_some(),
            text,
        };
        let held = players().zip(self.taken()).filter_map(|(player, seat)| {
            let addressed = to.is_none_or(|to| to == player);
            seat.holder.filter(|_| player != from && addressed)
        });
        out.extend(held.map(|holder| reply(holder, &said)));
    }
}
