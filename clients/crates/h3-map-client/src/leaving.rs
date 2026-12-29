//! Leaving a seat, a player's elimination and the game's end, in the adapters (E24 M8 T8b,
//! `docs/epics/E24-design-m8.md` §8.50 steps b1 to b5, *provisional*; what the player is told is
//! `h3_map_view::ending`'s).
//!
//! - **The seats kept** ([`Seats`]): each seat taken on a server with its token, in a TOML file
//!   beside the pins, so that a client started again takes its seat again (a crash, a window
//!   closed); forgotten once the seat is no one's ([`closing`]).
//!   The token is a secret: the file is its owner's alone where the system has such modes, and no
//!   line of a report names it.
//! - **A session's close** ([`closing`]): the seat left in good order, its token kept or forgotten
//!   by how play ended.
//! - **A view's end** ([`Ending`], [`pass`]): what a window's pass shows of the boxes the host
//!   tells (`h3_map_view::replay::Replay::say_box`), then the end's own box, then the view left.

use std::path::{Path, PathBuf};

use h3_battle_client::connect::write_private;
use h3_protocol::wire::Refusal;
use serde::Deserialize;

use crate::play::End;
use crate::remote::{Gone, Online};

pub(crate) mod gone;
#[cfg(test)]
mod tests;
mod view;

pub use gone::words as gone_words;
pub(crate) use view::{Ending, Leaving, Pass, View, over, pass, warned, words_of};

/// A seat taken on a server: where, the game and the player by the server's numbers, the token
/// that takes it again, and the name it was taken under.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seat {
    /// The server's address as dialed.
    pub address: String,
    /// The game's id on the server.
    pub game: u32,
    /// The seat's player: its index among the map's players.
    pub player: u8,
    /// The seat's token (a secret).
    pub token: String,
    /// The display name in the hello.
    pub name: String,
}

impl std::fmt::Debug for Seat {
    /// Without the token.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Seat")
            .field("address", &self.address)
            .field("game", &self.game)
            .field("player", &self.player)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Seat {
    /// Whether it is the seat of `player` in the game `game` at `address`.
    #[must_use]
    pub fn is(&self, address: &str, game: u32, player: u8) -> bool {
        self.address == address && self.game == game && self.player == player
    }
}

/// The file's shape: a table a seat.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default, rename = "seat")]
    seats: Vec<Seat>,
}

/// The seats kept in a file (none yet when it does not exist), each change written at once: the
/// file read again before it, so that two windows of one machine keep both seats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seats {
    path: PathBuf,
}

impl Seats {
    /// The seats of the file `path`.
    #[must_use]
    pub const fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// The file beside the pins file `pins`.
    #[must_use]
    pub fn beside(pins: &Path) -> Self {
        Self::at(pins.with_file_name("seats.toml"))
    }

    /// The seats kept, oldest first.
    ///
    /// # Errors
    /// The file does not read, or is no seats' file.
    pub fn read(&self) -> Result<Vec<Seat>, String> {
        let named = |e: &dyn std::fmt::Display| format!("{}: {e}", self.path.display());
        match std::fs::read_to_string(&self.path) {
            Ok(text) => toml::from_str::<File>(&text)
                .map(|file| file.seats)
                // Its message alone: the whole error quotes the line, a token perhaps.
                .map_err(|e| named(&e.message())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(named(&e)),
        }
    }

    /// The token kept for the seat of `player` in the game `game` at `address`, if any.
    ///
    /// # Errors
    /// The file does not read.
    pub fn token(&self, address: &str, game: u32, player: u8) -> Result<Option<String>, String> {
        let seats = self.read()?;
        let kept = seats.into_iter().find(|s| s.is(address, game, player));
        Ok(kept.map(|s| s.token))
    }

    /// `seat` kept, in the place of the same seat's earlier one.
    ///
    /// # Errors
    /// The file does not read or write.
    pub fn keep(&self, seat: Seat) -> Result<(), String> {
        let mut seats = self.read()?;
        seats.retain(|s| !s.is(&seat.address, seat.game, seat.player));
        seats.push(seat);
        self.write(seats)
    }

    /// The seat of `player` in the game `game` at `address` kept no more.
    ///
    /// # Errors
    /// The file does not read or write.
    pub fn forget(&self, address: &str, game: u32, player: u8) -> Result<(), String> {
        let mut seats = self.read()?;
        let before = seats.len();
        seats.retain(|s| !s.is(address, game, player));
        if seats.len() == before {
            return Ok(());
        }
        self.write(seats)
    }

    fn write(&self, seats: Vec<Seat>) -> Result<(), String> {
        let mut text = String::new();
        for seat in seats {
            text.push_str(&format!(
                "[[seat]]\naddress = {}\ngame = {}\nplayer = {}\ntoken = {}\nname = {}\n\n",
                quoted(&seat.address),
                seat.game,
                seat.player,
                quoted(&seat.token),
                quoted(&seat.name)
            ));
        }
        write_private(&self.path, &text)
    }
}

/// `text` as a TOML basic string.
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The seat of `online` kept in `seats` after its join (none for a seat without a token, an
/// account's: E28), a failure a line in `lines`: play goes on without it.
pub fn keep(online: &Online, seats: &Seats, name: &str, lines: &mut Vec<String>) {
    let remote = online.host();
    let Some(token) = remote.token() else {
        return;
    };
    let kept = seats.keep(Seat {
        address: remote.address().to_owned(),
        game: remote.game(),
        player: remote.player().raw(),
        token: token.to_owned(),
        name: name.to_owned(),
    });
    if let Err(why) = kept {
        lines.push(format!("the seat not kept: {why}"));
    }
}

/// Whether the seat is no one's any more after play ended as `end` (none: a session without a
/// window) with the seat `gone` or not, `over` its game: its token takes nothing again.
#[must_use]
pub const fn lost(end: Option<&End>, gone: Option<&Gone>, over: bool) -> bool {
    over || matches!(end, Some(End::Over(_) | End::Eliminated { .. }))
        || matches!(
            gone,
            Some(
                Gone::HandedOver
                    | Gone::Void
                    | Gone::Refused(
                        Refusal::NoSuchGame | Refusal::HandedOver | Refusal::GameStopped
                    )
            )
        )
}

/// The session of the seat `online` closed after play ended as `end` (none: without a window):
/// the server left where the seat still holds its connection ([`crate::remote::Remote::part`]; its
/// goodbye waited for where the program ends with the session, `ends`, else not:
/// [`crate::remote::Remote::part_at_once`]), and its token in `seats` forgotten once it takes nothing again ([`lost`]); a seat that can be
/// taken again stays kept (the window closed, the connection lost). What happened
/// goes to `lines`.
///
/// The last call on a server's seat: `connect`'s, and the shell's after its play.
pub fn closing(
    online: &Online,
    (end, ends): (Option<&End>, bool),
    seats: &Seats,
    lines: &mut Vec<String>,
) {
    let remote = online.host();
    let lost = lost(end, remote.gone(), online.result().is_some());
    match (remote.gone(), ends) {
        (None, true) => remote.part(),
        (None, false) => remote.part_at_once(),
        _ => {}
    }
    if lost {
        let forgotten = seats.forget(remote.address(), remote.game(), remote.player().raw());
        if let Err(why) = forgotten {
            lines.push(format!("the seat not forgotten: {why}"));
        }
    }
}
