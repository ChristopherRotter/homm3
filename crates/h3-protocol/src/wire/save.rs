//! A network game's save on the wire (E24 M8, the second look, v167; `docs/epics/E24-design-m8.md`
//! §8.63): the save is the server's (a mark in the game's journal), its player's client keeps where
//! it is, its key and what a list shows of it.
//!
//! - **`SaveGame`** by a seat, in its turn or not: `GameSaved` to that seat alone, nobody else told,
//!   the game goes on. The server tells each seat its *automatic* save as `GameSaved` without a
//!   number: at the game's start, then at the end of each of its turns.
//! - **The key** proves that a save is one's own: a named one's is drawn for it, the automatic one's
//!   is the seat's token. Whoever has it may load the save or drop it (`DropSave`); the server
//!   keeps its digest alone.
//! - **What a list shows** ([`SavedGame`], beside the map's own facts: `MapSummary::save`), as the
//!   original's list of saves and its options: no state of the game, nothing the setup's lobby or
//!   the game's own messages did not tell every player already. A Random town or hero stays Random,
//!   as its player chose it (the original's file shows the one drawn: a saver would learn another's
//!   while they play).
//! - **Loading**: a game in setup in its load mode (`OpenSetup::load`), whose host's list holds saves
//!   in the maps' place; `SetupSelectSave` names one with its key, the server puts its own
//!   summary in the entry's place (`SetupEntry`), and `SetupLoad` begins the loaded game, a new
//!   one.
//!
//! *Provisional*: the names, the bounds.

use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::WireU64;
use super::setup::{SLOTS, SetupRecord};

/// The most characters of a save's name (the original's save screen's edit: a room of 61 with its
/// terminator, `scenario_dialog_create` 0x57AA41; E27's design §45.1), none of them a control
/// character.
pub const SAVE_NAME_CHARS: usize = 60;

/// The most characters of a save's id and of its key on the wire: past them neither names anything.
pub const SAVE_ID_CHARS: usize = 64;

/// The automatic save's name, the original's file's (`next_player_turn` 0x4C70B1).
pub const AUTOSAVE: &str = "AUTOSAVE";

/// Whether `text` is a save's name (`SaveGame`): 1 to [`SAVE_NAME_CHARS`] characters, none of them
/// a control character. What a file system makes of it is its client's.
pub fn is_save_name(text: &str) -> bool {
    (1..=SAVE_NAME_CHARS).contains(&text.chars().count()) && !text.chars().any(char::is_control)
}

/// What a list shows of a saved game beside its map (`MapSummary::save`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedGame {
    /// The save's name, its file's: at most [`SAVE_NAME_CHARS`] characters; [`AUTOSAVE`] for the
    /// automatic one.
    pub name: String,
    /// The game it is of (since a loaded game is a new one, each has its own): a client that kept
    /// the token of a seat there proves it by `SetupClaim`.
    pub game: u32,
    /// When it was made, in milliseconds since 1970 (UTC).
    pub made_ms: WireU64,
    /// How many humans the game began with: the *n* of the automatic save's `AUTOSAVE.GM<n>`; a
    /// named one's is the humans still playing ([`SavedGame::humans`]).
    pub began: u8,
    /// The game's difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// The turn's duration: a record of `turndur.txt`.
    pub duration: u8,
    /// The colours as they stood, red first; a colour nobody plays its default.
    pub seats: [SavedSeat; SLOTS],
}

impl SavedGame {
    /// How many humans still played: the *n* of a named save's `<name>.GM<n>`.
    pub fn humans(&self) -> usize {
        self.seats.iter().filter(|seat| seat.plays()).count()
    }
}

/// A colour of a saved game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedSeat {
    /// Whether it was a human's when it was saved.
    pub human: bool,
    /// Whether it had lost: nobody can take it.
    pub lost: bool,
    /// Its player's name: at most [`super::setup::PLAYER_CHARS`] characters, empty for a computer's
    /// and for a player whose name the server does not know.
    pub name: String,
    /// Its town, hero, bonus and handicap as the game began with them, a Random one Random.
    pub record: SetupRecord,
}

impl SavedSeat {
    /// Whether a human still played it: a player of the save, whom a load waits for.
    pub const fn plays(&self) -> bool {
        self.human && !self.lost
    }
}
