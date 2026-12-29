//! What a running game's server tells a seat of the others' connections and of the host's role
//! (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50 step b7, protocol v157, *provisional*,
//! MCL-Q150 (a)): a seat away with what is left of its grace, one held again, the player who hosts
//! the game from now on; and who saved it under a name (v171, §8.70). Without a number and in no record, so neither told the seat's view nor
//! asked for again: kept until a call takes them, as the chat's lines. A re-join is told those away
//! anew, and the host again: the host's role is told once here.

use h3_contracts::PlayerId;
use h3_protocol::wire::ServerMessage;

use super::Remote;

/// What the server told of another player's seat, or of the host's role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Its connection is lost.
    Away {
        /// The seat's player.
        player: PlayerId,
        /// What is left of its grace, ms, past which the server's computer plays it on; none, its
        /// seat waits for it however long.
        grace_ms: Option<u32>,
    },
    /// It is held again.
    Back(PlayerId),
    /// The player hosts the game now (its pause pauses it).
    Host(PlayerId),
    /// The player, the seat's own too, saved the game under a name (E24 M8, v171, design-m8 §8.70).
    Saved(PlayerId),
}

impl Presence {
    /// `message`'s, none for another message.
    fn of(message: &ServerMessage) -> Option<Self> {
        match *message {
            ServerMessage::SeatAway { player, grace_ms } => Some(Self::Away {
                player: PlayerId::new(player),
                grace_ms,
            }),
            ServerMessage::SeatBack { player } => Some(Self::Back(PlayerId::new(player))),
            ServerMessage::GameHost { player } => Some(Self::Host(PlayerId::new(player))),
            ServerMessage::GameSavedBy { player } => Some(Self::Saved(PlayerId::new(player))),
            _ => None,
        }
    }

    /// Its line of a report.
    #[must_use]
    pub fn line(self) -> String {
        match self {
            Self::Away { player, grace_ms } => {
                let grace = grace_ms.map_or_else(
                    || "no grace set".to_owned(),
                    |ms| format!("{ms} ms of its grace left"),
                );
                format!("player {}'s seat is away: {grace}", player.raw())
            }
            Self::Back(player) => format!("player {}'s seat is back", player.raw()),
            Self::Host(player) => format!("player {} hosts the game", player.raw()),
            Self::Saved(player) => format!("player {} saved the game", player.raw()),
        }
    }
}

/// Whether `message` is told once and kept in no record: a chat line, the others' seats', or a
/// save of the seat's. One that came and was not told yet outlives its connection.
pub(super) fn once(message: &ServerMessage) -> bool {
    matches!(
        message,
        ServerMessage::Said { .. } | ServerMessage::GameSaved { .. }
    ) || Presence::of(message).is_some()
}

impl Remote {
    /// What the server told of the others' seats and of the host's role since the last call, the
    /// oldest first: read by the seat's calls before it, as [`Remote::heard`]'s lines.
    #[must_use]
    pub fn presence(&self) -> Vec<Presence> {
        self.presence.take()
    }

    /// `message` kept for [`Remote::presence`] if it is one of them; the host's role unless told
    /// already (a re-join is told it again).
    pub(super) fn attend(&self, message: &ServerMessage) {
        let Some(told) = Presence::of(message) else {
            return;
        };
        if let Presence::Host(player) = told
            && self.hosted_by.replace(Some(player)) == Some(player)
        {
            return;
        }
        self.presence.borrow_mut().push(told);
    }
}

#[cfg(test)]
mod tests {
    use super::{Presence, ServerMessage, once};

    #[test]
    fn each_message_has_its_line() {
        let away = |grace_ms| ServerMessage::SeatAway {
            player: 1,
            grace_ms,
        };
        for (message, line) in [
            (
                away(Some(300_000)),
                "player 1's seat is away: 300000 ms of its grace left",
            ),
            (away(None), "player 1's seat is away: no grace set"),
            (
                ServerMessage::SeatBack { player: 2 },
                "player 2's seat is back",
            ),
            (
                ServerMessage::GameHost { player: 0 },
                "player 0 hosts the game",
            ),
            (
                ServerMessage::GameSavedBy { player: 1 },
                "player 1 saved the game",
            ),
        ] {
            assert!(once(&message));
            assert_eq!(Presence::of(&message).unwrap().line(), line);
        }
        let pong = ServerMessage::Pong { nonce: 1 };
        assert!(Presence::of(&pong).is_none() && !once(&pong));
    }
}
