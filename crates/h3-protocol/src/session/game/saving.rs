//! A network game's saves (E24 M8, the second look, v167; `docs/epics/E24-design-m8.md` §8.63;
//! [`crate::wire::save`]): what the session knows of them. The save itself is its host's, a mark in
//! the game's journal: `h3-server` keeps it.
//!
//! - **Who may save** ([`GameSession::may_save`]): any seat of the running game, in its turn or not,
//!   a battle open or not. Nobody else hears of it, nothing of the game changes and no entry is made.
//! - **What a join tells** ([`GameSession::named`]): the players' names, which the game's setup had
//!   told everybody, and whether the game may be saved.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use h3_contracts::PlayerId;

use super::{GameSession, game_unseated, refused, reply};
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
