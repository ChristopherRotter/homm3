//! A server's game saved, as its player keeps it (E24 M8, `docs/epics/E24-design-m8.md` §8.63,
//! *provisional*): the save is the server's (a mark in its journal); this is the small file that
//! stands for it beside the saves of this machine's games, named as the original's
//! (`<name>.GM<n>`: [`save_file`]). It holds where the save is, its key and what a list shows of it
//! (the map's summary, `h3_protocol::wire::save`): no secret of the game.
//!
//! - **The key** is the player's proof that the save is his own: the file is its owner's alone
//!   where the system has such modes (as the seats': [`crate::leaving::Seats`]), and no line of a
//!   report shows it.
//! - **The format:** a comment that tells it from this machine's saves ([`BEGINS`]), then a TOML
//!   table, the summary in it as the protocol's text. A summary another version of the protocol
//!   wrote does not read: that version's server alone would load the save.
//! - **Of a seat** ([`SaveTold`]): what the server told about a save of the seat's, its automatic
//!   one among them, until play takes it ([`crate::remote::Remote::saves`]).

use h3_protocol::codec;
use h3_protocol::wire::Refusal;
use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::setup::MapSummary;
use serde::Deserialize;

use crate::setup::save_file;

/// The automatic save's name.
pub use h3_protocol::wire::save::AUTOSAVE;

/// What the file of a server's game's save begins with, whatever the version.
pub const BEGINS: &str = "# A saved network game of the h3-client shell";

/// The comment the file begins with.
const HEADER: &str = "# A saved network game of the h3-client shell (E24 M8): the server keeps the game,\n\
                      # this file is its player's key to it. Whoever has it can load the save.\n";

/// The version of the file's table.
const VERSION: i64 = 1;

/// The most bytes a file is read with: a summary is a map's texts and eight colours.
pub const MOST_BYTES: u64 = 1 << 20;

/// A save of a server's game: where it is, its key and what a list shows of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Kept {
    /// The server's address as dialed.
    pub address: String,
    /// The save's id there.
    pub save: String,
    /// Its key (a secret).
    pub key: String,
    /// The map's summary, its `save` told.
    pub summary: MapSummary,
}

impl std::fmt::Debug for Kept {
    /// Without the key.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kept")
            .field("address", &self.address)
            .field("save", &self.save)
            .field("summary", &self.summary)
            .finish_non_exhaustive()
    }
}

/// The file's shape.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    network: Table,
}

/// The `[network]` table.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    version: i64,
    address: String,
    save: String,
    key: String,
    summary: String,
}

impl Kept {
    /// The name of its file (`<name>.GM<n>`), empty for a summary of no save.
    #[must_use]
    pub fn file(&self) -> String {
        let save = self.summary.save.as_deref();
        save.map(save_file).unwrap_or_default()
    }

    /// Its file's text.
    #[must_use]
    pub fn write(&self) -> String {
        let quoted = crate::leaving::quoted;
        format!(
            "{HEADER}\n[network]\nversion = {VERSION}\naddress = {}\nsave = {}\nkey = {}\nsummary = {}\n",
            quoted(&self.address),
            quoted(&self.save),
            quoted(&self.key),
            quoted(&codec::encode_text(&self.summary)),
        )
    }

    /// Whether `text` is a server's game's save, of whatever version.
    #[must_use]
    pub fn is(text: &str) -> bool {
        text.starts_with(BEGINS)
    }

    /// The save of a file's `text`.
    ///
    /// # Errors
    /// The text is not TOML, of another version, not as [`Kept::write`] writes it, or its summary is
    /// another protocol's or of no save.
    pub fn read(text: &str) -> Result<Self, String> {
        // (Its messages alone: the whole error quotes the line, the key perhaps.)
        let file: File = toml::from_str(text).map_err(|e| e.message().to_owned())?;
        let table = file.network;
        if table.version != VERSION {
            return Err(format!("version {}, not {VERSION}", table.version));
        }
        let max = usize::try_from(MOST_BYTES).unwrap_or(usize::MAX);
        let summary: MapSummary = codec::decode(table.summary.as_bytes(), max)
            .map_err(|e| format!("its summary: {e:?}"))?;
        if summary.save.is_none() {
            return Err("its summary: of no save".to_owned());
        }
        Ok(Self {
            address: table.address,
            save: table.save,
            key: table.key,
            summary,
        })
    }
}

/// What the server told of a save of the seat's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveTold {
    /// The save asked for under this number was made; none: the seat's automatic one, unasked.
    Made(Option<u32>, Box<Kept>),
    /// The save asked for was refused.
    Refused(NotSaved),
}

/// Why no save was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotSaved {
    /// The server refused it.
    Refused(Refusal),
    /// The game did.
    Rejected(GameReject),
    /// The connection was lost before the answer: the save may stand on the server, its key is not
    /// here.
    Lost,
}

impl NotSaved {
    /// The text that tells the player, by its key in the catalogue.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Refused(Refusal::SavesOff) => "map.save.off",
            Self::Refused(Refusal::BadName) => "map.save.name",
            Self::Refused(Refusal::TooManySaves) => "map.save.full",
            Self::Rejected(GameReject::GameOver {}) => "map.gone.over",
            Self::Lost => "map.save.lost",
            Self::Refused(_) | Self::Rejected(_) => "map.save.failed",
        }
    }
}

#[cfg(test)]
mod tests {
    use h3_protocol::wire::WireU64;
    use h3_protocol::wire::save::{AUTOSAVE, SavedGame, SavedSeat};
    use h3_protocol::wire::setup::MapSummary;

    use super::{GameReject, Kept, NotSaved, Refusal};

    fn kept(name: &str) -> Kept {
        let seat = |human, lost| SavedSeat {
            human,
            lost,
            ..SavedSeat::default()
        };
        let mut seats: [SavedSeat; 8] = Default::default();
        (seats[0], seats[1], seats[2]) = (seat(true, false), seat(true, true), seat(true, false));
        Kept {
            address: "ws://127.0.0.1:7878".to_owned(),
            save: "7-1-2".to_owned(),
            key: "a \"secret\"".to_owned(),
            summary: MapSummary {
                name: "Two \\ Neighbours".to_owned(),
                description: "line\nline".to_owned(),
                size: 36,
                levels: 1,
                format: None,
                difficulty: 1,
                victory: None,
                standard: true,
                loss: None,
                seats: Default::default(),
                teams: [0, 1, 2, 3, 4, 5, 6, 7],
                save: Some(Box::new(SavedGame {
                    name: name.to_owned(),
                    game: 4,
                    made_ms: WireU64(1_798_000_000_123),
                    began: 3,
                    difficulty: 1,
                    duration: 4,
                    seats,
                })),
            },
        }
    }

    #[test]
    fn a_save_is_kept_in_its_file_as_told() {
        let friday = kept("Friday");
        // The humans the game began with, one of them lost since.
        assert_eq!(friday.file(), "Friday.GM3");
        assert_eq!(kept(AUTOSAVE).file(), "AUTOSAVE.GM3");
        let text = friday.write();
        assert!(Kept::is(&text) && !Kept::is("# A saved game of the h3-view shell"));
        assert_eq!(Kept::read(&text), Ok(friday.clone()));
        assert!(!format!("{friday:?}").contains("secret"));
        // Another version's, a table with more, another summary, one of no save: refused, the key
        // never told.
        let mut none = friday;
        none.summary.save = None;
        assert_eq!(none.file(), "");
        for (text, why) in [
            (text.replace("version = 1", "version = 2"), "version 2"),
            (format!("{text}more = 1\n"), "more"),
            (
                text.replace("\\\"levels\\\"", "\\\"leve\\\""),
                "its summary",
            ),
            (none.write(), "of no save"),
            (text.replace("key = ", "key = 1 "), ""),
        ] {
            let error = Kept::read(&text).unwrap_err();
            assert!(error.contains(why), "{error}");
            assert!(!error.contains("secret"), "{error}");
        }
    }

    #[test]
    fn each_refusal_has_its_words() {
        for (why, key) in [
            (NotSaved::Refused(Refusal::SavesOff), "map.save.off"),
            (NotSaved::Refused(Refusal::BadName), "map.save.name"),
            (NotSaved::Refused(Refusal::TooManySaves), "map.save.full"),
            (NotSaved::Refused(Refusal::SaveFailed), "map.save.failed"),
            (NotSaved::Rejected(GameReject::GameOver {}), "map.gone.over"),
            (
                NotSaved::Rejected(GameReject::NotStarted {}),
                "map.save.failed",
            ),
            (NotSaved::Lost, "map.save.lost"),
        ] {
            assert_eq!(why.key(), key);
        }
    }
}
