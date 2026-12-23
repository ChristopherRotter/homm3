//! The artifact on the cursor of a trade's acting player, told to the trade's other player (E24 M6
//! T9, `docs/epics/E24-design-m6.md` §6.61; GAM-TEM-005, protocol v166). The original takes a
//! picked-up artifact off its hero at once and sends the other machine the hero's record after the
//! press (`swap_network_sync` 0x5AFBF0), so that player sees it gone from its place. Here the game
//! keeps it where it is until it is dropped (HER-ART-005), so a pick-up is no command and reaches
//! nobody by itself: the seat says it (`ClientMessage::TradeHeld`), with what was done since where a
//! drop left another in hand (HER-ART-009, v167), and the other is told the hero without it (`ServerMessage::TradeHeld`, `h3_game::trade_held`).
//!
//! - **Nothing of the game's**: no number, no record, no entry, no hash, as the chat's lines
//!   ([`super::chat`]); a restore has none. The game's spectators are told none.
//! - **Checked against the state each time it is told** ([`GameSession::tell_held`]), not only as it
//!   is said: the seat's player acts in an open trade and the place of its own hero there holds an
//!   artifact, else nothing is held. So a trade's close, a hand-over and a passed action end it by
//!   themselves.
//! - **What ends it besides**: the next command of the seat (a drop, whose own messages the other is
//!   told first; the seat says again what it still holds) and the loss of its connection.
//! - **Each viewer keeps what it was told** and is told only what changed, as of the seats'
//!   presence ([`super::presence`]); a joiner anew.

use alloc::boxed::Box;
use alloc::vec::Vec;

use h3_heroes::{ArtifactPlace, HeldStep};

use super::{GameSession, game_unseated, players, reply};
use crate::map;
use crate::session::{ConnId, Outbound};
use crate::wire::ServerMessage;
use crate::wire::game::{self, TradeHeld};

/// What a seat holds on its cursor, and what it was told that its trade's other player holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Holds {
    /// The place it said and the steps since, since its last command.
    own: Option<(ArtifactPlace, Vec<HeldStep>)>,
    /// The other's hero without its artifact, as it was last told.
    told: Option<Box<TradeHeld>>,
}

impl GameSession<'_> {
    /// Connection `conn`'s word that its player holds the artifact at `place` of its trade's hero
    /// on the cursor, or what `steps` left there, or nothing: kept until its next command. A connection without a seat is
    /// answered `NotSeated` numbered 0 (it is no viewer); nobody else is told anything here
    /// ([`Self::tell_held`]).
    pub(super) fn hold(
        &mut self,
        conn: ConnId,
        place: Option<game::ArtifactPlace>,
        steps: Vec<game::HeldStep>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, 0));
        };
        let steps = steps.into_iter().map(map::game::held_step_to_engine);
        let own = place.map(|place| (map::game::place_to_engine(place), steps.collect::<Vec<_>>()));
        // Kept only of the player who acts: the action passed to it later is another holding.
        let held = |(place, steps): &(ArtifactPlace, Vec<HeldStep>)| {
            h3_game::trade_held(&self.state, self.rules, player, *place, steps).is_some()
        };
        self.viewers[player.index()].holds.own = own.filter(held);
    }

    /// Tells each seat a connection holds what its open trade's other player holds on the cursor
    /// now, if that changed since it was last told (`TradeHeld`). A game of connections' host calls
    /// it after each of its steps, once the step's frames are in `out`; nothing in-process, where
    /// the host holds every seat.
    pub fn tell_held(&mut self, out: &mut Vec<Outbound>) {
        let seats = players().zip(self.taken());
        let seats: Vec<_> = seats.map(|(player, seat)| (player, seat.holder)).collect();
        // A seat whose connection is lost holds nothing, and hears all afresh at its next: before
        // any other is told.
        for (player, _) in seats.iter().filter(|(_, conn)| conn.is_none()) {
            self.viewers[player.index()].holds = Holds::default();
        }
        let held = seats.into_iter().filter_map(|(to, conn)| Some((to, conn?)));
        for (to, conn) in held {
            let trade = self.state.trade(to);
            let other = trade.and_then(|trade| trade.players.into_iter().find(|p| *p != to));
            let held = other.and_then(|player| {
                let (place, steps) = self.viewers[player.index()].holds.own.as_ref()?;
                h3_game::trade_held(&self.state, self.rules, player, *place, steps)
            });
            let held = held.map(|view| Box::new(map::game::trade_held(&view)));
            let told = &mut self.viewers[to.index()].holds.told;
            if *told != held {
                told.clone_from(&held);
                out.push(reply(conn, &ServerMessage::TradeHeld { held }));
            }
        }
    }

    /// The seat of `player` sent a command: what it held is dropped, or said again.
    pub(super) fn let_go(&mut self, player: h3_contracts::PlayerId) {
        self.viewers[player.index()].holds.own = None;
    }
}
