//! A whole game's journal (E16 M5 T9a): one file per game, `<data>/whole/<game>.journal`, one JSON
//! document per line, written ahead as a battle's journal is ([`Writer`]). The first line starts
//! the game ([`GameStart`]): the format, the game, its map offer, its creator's address, the
//! seats' tokens by player, the game's adventure replay before its first command (the replay
//! file of `h3_files::adventure`: the header, the map, the seed, the difficulty, the checkpoint
//! interval) and its clock (E16 M5 T17: format 1 still, a journal without one is untimed). Every further line is one of the whole game's session's entries ([`GameEntry`]): a
//! seat taken (by an account, with its login name), the start, a command (the host's with its
//! actor, a seat's with its number; in the replay's text form), a state hash, a pause and a
//! resume, the time the clock counted (E16 M5 T16: format 1 still, the line is new and every
//! journal written so far reads the same), a seat's stretch away and its end (E16 M7 T3: format 1
//! still, as T16's), a colour's computer's memory (E31 T5d1: format 2 still, additive as T16's),
//! a turn's timer begun at its player's word (E24 M8 T10: format 3 still, additive as T16's; the
//! clock's wait for it, in the first line, none in a journal written before).
//! A whole game's journal has its own format ([`GAME_JOURNAL_FORMAT_VERSION`]), beside the
//! battle's.
//!
//! Format 2 (E24 M8 T2c1): the first line names a host's map by its content hash
//! ([`GameStart::map`]), stored in `<data>/maps/` (`whole::host`); a journal of format 1 reads as
//! an offer's game. Format 3 (E24 M8 T9): the first line names it by its file's SHA-256
//! (`whole::host::Key`); a journal of format 2 still reads, its map under its old name.
//!
//! Provisional (the 2a review list): the directory, the lines, the replay's map named by its
//! file's name (its hash is what counts).

use std::fs;
use std::io::{self, BufRead};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use h3_contracts::PlayerId;
use h3_game::Actor;
use h3_protocol::session::game::{Allowance, Began, Clock, GameEntry};
use h3_protocol::wire::setup::BegunSetup;
use serde::{Deserialize, Serialize};

use super::{Writer, read_as};
use crate::whole::host::Key;

/// The version of a whole game's journal's format: bumped when its lines change (1 since E16 M5
/// T9a; 2 since E24 M8 T2c1: the first line may name a host's stored map, [`GameStart::map`]; 3
/// since E24 M8 T9: by its file's SHA-256). A journal of format 1 still reads (its game is an
/// offer's), and one of format 2 (its stored map named by its content hash alone). The engine that
/// wrote it is told by the first line's replay, not by this number
/// ([`super::JOURNAL_FORMAT_VERSION`]).
pub const GAME_JOURNAL_FORMAT_VERSION: u32 = 3;

/// A whole game's journal's first line: the game as it started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GameStart {
    /// [`GAME_JOURNAL_FORMAT_VERSION`] when it was written.
    pub format: u32,
    /// The game's id.
    pub game: u32,
    /// The map offer it was created from; a host's map's (E24 M8 T2c1): the `[[host_rules]]` it
    /// plays under.
    pub offer: String,
    /// A host's map (E24 M8 T2c1; ADR-0018 point 12 as amended): its stored file's name as
    /// `whole::host::Key` writes it, `sha256:` and 64 hex digits (`<data>/maps/<digits>.h3m`;
    /// format 3, E24 M8 T9) or, in format 2, its content hash as `0x` and 16; none: the offer's map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    /// Where its creation came from (the lobby's limit per address).
    pub origin: IpAddr,
    /// The seats' tokens, by player.
    pub tokens: Vec<String>,
    /// The game's adventure replay before its first command, as its file.
    pub replay: String,
    /// How the game is timed (E16 M5 T17): its offer's clock when it was created, kept for its
    /// life. A journal written before has none and reads as untimed, as its game was (format 1
    /// still).
    #[serde(default = "untimed")]
    pub clock: StartClock,
    /// The game in setup it was (E24 M8 T9; additive, no new format), whose row the lobby lists:
    /// none for a game created otherwise, and in a journal written before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup: Option<BegunSetup>,
    /// The players' names, by player (E24 M8, the second look; additive): the slots' of the game in
    /// setup it was, empty for a computer's; none for a game created otherwise, and in a journal
    /// written before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// The saved game it goes on from (E24 M8; additive): its lines up to that one's save are
    /// copied behind this line. For the operator: nothing reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loaded: Option<LoadedFrom>,
}

/// Which saved game a loaded one goes on from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LoadedFrom {
    /// The game.
    pub game: u32,
    /// How many bytes of its journal.
    pub bytes: u64,
}

/// A whole game's clock as its journal's first line holds it (E16 M5 T17): the session's
/// [`Clock`], in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartClock {
    /// A turn's duration; none: unlimited.
    pub turn_ms: Option<u64>,
    /// How long a turn's timer waits at most for its player's word (E24 M8 T10, format 3 still);
    /// none, also in a journal written before: it starts with the turn, as its game's did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub begin_ms: Option<u64>,
    /// How long every other timer waits at most for its player's screen (E24 M8, protocol v170,
    /// format 3 still); none, also in a journal written before: each starts at the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen_ms: Option<u64>,
    /// A level-up's time; none: the game waits for it.
    pub level_up_ms: Option<u64>,
    /// Each side's time at a battle's start between two players' sides; none (E24 M8, format 3
    /// still: a journal written before names a time): such a battle has no limit.
    pub battle_ms: Option<u64>,
    /// What a side gains after each of its battle commands there; 0 without a limit.
    pub increment_ms: u64,
}

impl From<Clock> for StartClock {
    fn from(clock: Clock) -> Self {
        Self {
            turn_ms: clock.turn_ms,
            begin_ms: clock.begin_ms,
            screen_ms: clock.screen_ms,
            level_up_ms: clock.level_up_ms,
            battle_ms: clock.battle.map(|battle| battle.base_ms),
            increment_ms: clock.battle.map_or(0, |battle| battle.increment_ms),
        }
    }
}

impl From<StartClock> for Clock {
    fn from(clock: StartClock) -> Self {
        Self {
            turn_ms: clock.turn_ms,
            begin_ms: clock.begin_ms,
            screen_ms: clock.screen_ms,
            level_up_ms: clock.level_up_ms,
            battle: clock.battle_ms.map(|base_ms| Allowance {
                base_ms,
                increment_ms: clock.increment_ms,
            }),
        }
    }
}

/// The clock of a journal written before E16 M5 T17: none at all.
fn untimed() -> StartClock {
    Clock::UNLIMITED.into()
}

/// One line after the first: an entry of the whole game's session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum GameLine {
    /// [`GameEntry::Command`] in the replay's text form (`h3_files::adventure::format_command`),
    /// with its actor.
    Command { command: String },
    /// [`GameEntry::Numbered`]: the seat's number and the command in the replay's text form, as
    /// the seat's player's.
    Numbered { seq: u32, command: String },
    /// [`GameEntry::Checkpoint`] as 16 hex digits.
    Checkpoint { hash: String },
    /// [`GameEntry::Taken`], or [`GameEntry::TakenBy`] with the account's login name.
    Taken {
        player: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<String>,
    },
    /// [`GameEntry::Watchable`] (E16 M5 T22a; additive: a journal without it started closed).
    Watchable {},
    /// [`GameEntry::Started`].
    Started {},
    /// [`GameEntry::Paused`].
    Paused {},
    /// [`GameEntry::Resumed`].
    Resumed {},
    /// [`GameEntry::Elapsed`]: the milliseconds the running timers counted (E16 M5 T16).
    Elapsed { ms: u64 },
    /// [`GameEntry::Absent`]: the milliseconds a seat's stretch away grew by (E16 M7 T3;
    /// additive).
    Absent { player: u8, ms: u64 },
    /// [`GameEntry::Back`]: a seat's stretch away ended (E16 M7 T3; additive).
    Back { player: u8 },
    /// [`GameEntry::Begun`]: a turn's timer began at its player's word (E24 M8 T10; additive), or
    /// another one's, by what its screen had begun (protocol v170; additive).
    Begun {
        player: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        screen: Option<ScreenLine>,
    },
    /// [`GameEntry::Memory`]: a colour's computer's memory in its canonical encoding, as hex
    /// digits (E31 T5d1; additive).
    Memory { player: u8, memory: String },
    /// [`GameEntry::Loaded`]: the game goes on here from another's save (E24 M8; additive).
    Loaded {},
}

/// What a seat's screen had begun, but its player's turn ([`Began`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum ScreenLine {
    Battle,
    Meeting,
    LevelUp,
}

impl GameLine {
    fn of(entry: GameEntry) -> Self {
        let text = h3_files::adventure::format_command;
        match entry {
            GameEntry::Command(actor, command) => Self::Command {
                command: text(actor, &command),
            },
            GameEntry::Numbered(player, seq, command) => Self::Numbered {
                seq,
                command: text(Actor::Player(player), &command),
            },
            GameEntry::Checkpoint(hash) => Self::Checkpoint {
                hash: format!("{hash:#018x}"),
            },
            GameEntry::Taken(player) => Self::Taken {
                player: player.raw(),
                account: None,
            },
            GameEntry::TakenBy(player, login) => Self::Taken {
                player: player.raw(),
                account: Some(login),
            },
            GameEntry::Watchable => Self::Watchable {},
            GameEntry::Started => Self::Started {},
            GameEntry::Paused => Self::Paused {},
            GameEntry::Resumed => Self::Resumed {},
            GameEntry::Elapsed(ms) => Self::Elapsed { ms },
            GameEntry::Absent(player, ms) => Self::Absent {
                player: player.raw(),
                ms,
            },
            GameEntry::Back(player) => Self::Back {
                player: player.raw(),
            },
            GameEntry::Begun(player, began) => Self::Begun {
                player: player.raw(),
                screen: match began {
                    Began::Turn => None,
                    Began::Battle => Some(ScreenLine::Battle),
                    Began::Meeting => Some(ScreenLine::Meeting),
                    Began::LevelUp => Some(ScreenLine::LevelUp),
                },
            },
            GameEntry::Memory(player, memory) => Self::Memory {
                player: player.raw(),
                memory: memory.iter().map(|byte| format!("{byte:02x}")).collect(),
            },
            GameEntry::Loaded => Self::Loaded {},
        }
    }

    fn entry(self) -> Result<GameEntry, String> {
        let parse =
            |text: &str| h3_files::adventure::parse_command(text).map_err(|e| e.to_string());
        Ok(match self {
            Self::Command { command } => {
                let (actor, command) = parse(&command)?;
                GameEntry::Command(actor, command)
            }
            Self::Numbered { seq, command } => match parse(&command)? {
                (Actor::Player(player), command) => GameEntry::Numbered(player, seq, command),
                (Actor::System, _) => return Err(String::from("a seat's command is no player's")),
            },
            Self::Checkpoint { hash } => hash
                .strip_prefix("0x")
                .and_then(|hex| u64::from_str_radix(hex, 16).ok())
                .map(GameEntry::Checkpoint)
                .ok_or_else(|| String::from("bad checkpoint"))?,
            Self::Taken { player, account } => {
                let player = PlayerId::new(player);
                match account {
                    Some(login) => GameEntry::TakenBy(player, login),
                    None => GameEntry::Taken(player),
                }
            }
            Self::Watchable {} => GameEntry::Watchable,
            Self::Started {} => GameEntry::Started,
            Self::Paused {} => GameEntry::Paused,
            Self::Resumed {} => GameEntry::Resumed,
            Self::Elapsed { ms } => GameEntry::Elapsed(ms),
            Self::Absent { player, ms } => GameEntry::Absent(PlayerId::new(player), ms),
            Self::Back { player } => GameEntry::Back(PlayerId::new(player)),
            Self::Begun { player, screen } => {
                let began = match screen {
                    None => Began::Turn,
                    Some(ScreenLine::Battle) => Began::Battle,
                    Some(ScreenLine::Meeting) => Began::Meeting,
                    Some(ScreenLine::LevelUp) => Began::LevelUp,
                };
                GameEntry::Begun(PlayerId::new(player), began)
            }
            Self::Memory { player, memory } => {
                GameEntry::Memory(PlayerId::new(player), hex(&memory).ok_or("bad memory")?)
            }
            Self::Loaded {} => GameEntry::Loaded,
        })
    }
}

/// The bytes `text`'s pairs of hex digits give; none for an odd length or another character.
fn hex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u8>> = text
        .chars()
        .map(|c| c.to_digit(16)?.try_into().ok())
        .collect();
    let digits = digits.filter(|digits| digits.len() % 2 == 0)?;
    Some(
        digits
            .chunks(2)
            .map(|pair| (pair[0] << 4) | pair[1])
            .collect(),
    )
}

/// The whole games' journals' directory in the data directory `data`.
pub(crate) fn dir(data: &Path) -> PathBuf {
    data.join("whole")
}

/// The directory of the journals kept for their games' saves alone (E24 M8; `crate::saves`) in the
/// data directory `data`.
pub(crate) fn kept_dir(data: &Path) -> PathBuf {
    data.join("saves").join("games")
}

/// Creates the journal of the whole game `start` describes in `data`, its first line synced, and
/// its directory entry too. An existing file is never overwritten.
pub(crate) fn create(data: &Path, start: &GameStart) -> io::Result<Writer> {
    Writer::create_in(&dir(data), start.game, start)
}

/// Creates the journal of the whole game `start` describes in `data` with `entries` behind its first
/// line, whole or not at all (E24 M8: a loaded game's, whose first lines are another's): its path
/// and its length. An existing file is never overwritten.
pub(crate) fn create_whole(
    data: &Path,
    start: &GameStart,
    entries: &[GameEntry],
) -> io::Result<(PathBuf, u64)> {
    let dir = dir(data);
    super::create_dir_synced(&dir)?;
    let path = dir.join(format!("{}.journal", start.game));
    if path.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let mut text = serde_json::to_string(start).map_err(io::Error::other)?;
    text.push('\n');
    for entry in entries {
        let line = GameLine::of(entry.clone());
        text.push_str(&serde_json::to_string(&line).map_err(io::Error::other)?);
        text.push('\n');
    }
    super::replace(&path, &text)?;
    Ok((path, u64::try_from(text.len()).unwrap_or(u64::MAX)))
}

impl Writer {
    /// Appends a whole game's `entries` as lines and syncs them: the write-ahead before a call's
    /// frames are sent. Nothing happens without entries.
    pub(crate) fn append_game(
        &mut self,
        entries: impl Iterator<Item = GameEntry>,
    ) -> io::Result<()> {
        self.append_lines(entries.map(GameLine::of))
    }
}

/// A whole game's journal as read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GameRead {
    /// Its first line.
    pub start: GameStart,
    /// The entries after it.
    pub entries: Vec<GameEntry>,
    /// The length of its complete lines, in bytes.
    pub complete: u64,
}

/// The host's stored map the journal at `path` names in its first line (E24 M8 T2c3a: what keeps a
/// stored map, `whole::host::Store`), its other lines unread; none for an offer's game, a battle's
/// journal (in `<data>/void/` beside the whole games'), a first line that is no journal's or a
/// file no longer there.
///
/// # Errors
/// The journal does not read, or names a map by no name of this version's (E24 M8 T9): what it
/// names is not known, so nothing goes.
pub(crate) fn named_map(path: &Path) -> io::Result<Option<Key>> {
    /// The first line's one field read here; the others (its tokens among them) skipped.
    #[derive(Deserialize)]
    struct Named {
        #[serde(default)]
        map: Option<String>,
    }
    let mut first = Vec::new();
    let read = fs::File::open(path)
        .and_then(|file| io::BufReader::new(file).read_until(b'\n', &mut first));
    match read {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        read => read?,
    };
    let named = serde_json::from_slice::<Named>(&first).ok();
    let Some(map) = named.and_then(|named| named.map) else {
        return Ok(None);
    };
    let key = Key::parse(&map).ok_or_else(|| io::Error::other("its map's name does not read"))?;
    Ok(Some(key))
}

/// The first line of the whole game's journal at `path`, if this build reads its game (E24 M8: a
/// save's, before it is loaded); why not, otherwise.
pub(crate) fn started(path: &Path) -> Result<GameStart, String> {
    let mut first = Vec::new();
    fs::File::open(path)
        .and_then(|file| io::BufReader::new(file).read_until(b'\n', &mut first))
        .map_err(|e| e.to_string())?;
    let first = u64::try_from(first.len()).unwrap_or(u64::MAX);
    read_to(path, Some(first)).map(|read| read.start)
}

/// Reads the whole game's journal at `path`; why it cannot be read, otherwise.
pub(crate) fn read(path: &Path) -> Result<GameRead, String> {
    read_to(path, None)
}

/// [`read`] of the first `bytes` of it (E24 M8: a save's), which must be whole lines; all of it with
/// none.
pub(crate) fn read_to(path: &Path, bytes: Option<u64>) -> Result<GameRead, String> {
    let formats = 1..=GAME_JOURNAL_FORMAT_VERSION;
    let (start, entries, complete) =
        read_as::<GameStart, _, _>((path, bytes), formats, GameLine::entry)?;
    if bytes.is_some_and(|bytes| bytes != complete) {
        return Err(String::from("it is shorter than the save"));
    }
    Ok(GameRead {
        start,
        entries,
        complete,
    })
}

#[cfg(test)]
mod tests {
    use h3_protocol::session::game::{Allowance, Clock};

    use super::{GameEntry, GameLine, PlayerId, StartClock};

    #[test]
    fn a_game_s_clock_keeps_its_battles_limit_or_none() {
        // E24 M8: a game without a limit in its battles; one written before names its time.
        let unlimited = Clock {
            turn_ms: Some(60_000),
            begin_ms: None,
            screen_ms: None,
            level_up_ms: Some(60_000),
            battle: None,
        };
        let write = |clock: Clock| serde_json::to_string(&StartClock::from(clock)).unwrap();
        let read = |line: &str| Clock::from(serde_json::from_str::<StartClock>(line).unwrap());
        assert_eq!(read(&write(unlimited)), unlimited);
        // E24 M8 T10: a turn's timer's wait for its player's word; none before.
        let waits = Clock {
            begin_ms: Some(15_000),
            ..unlimited
        };
        assert_eq!(read(&write(waits)), waits);
        // v170: every other timer's wait; none before.
        let screens = Clock {
            screen_ms: Some(15_000),
            ..waits
        };
        assert_eq!(read(&write(screens)), screens);
        let before =
            r#"{"turn_ms":60000,"level_up_ms":60000,"battle_ms":180000,"increment_ms":10000}"#;
        let limited = Allowance {
            base_ms: 180_000,
            increment_ms: 10_000,
        };
        let battle = Some(limited);
        assert_eq!(
            read(before),
            Clock {
                battle,
                ..unlimited
            }
        );
    }

    #[test]
    fn a_memory_line_reads_back_and_one_not_in_hex_digits_does_not() {
        // E31 T5d1: a colour's computer's memory as hex digits, two a byte.
        let entry = GameEntry::Memory(PlayerId::new(1), vec![0, 0x1f, 0xa0, 0xff]);
        let line = GameLine::of(entry.clone());
        let memory = String::from("001fa0ff");
        assert_eq!(line, GameLine::Memory { player: 1, memory });
        assert_eq!(line.entry(), Ok(entry));
        for memory in ["0", "0g", "zz"] {
            let memory = String::from(memory);
            let line = GameLine::Memory { player: 1, memory };
            assert_eq!(line.entry(), Err(String::from("bad memory")));
        }
    }
}
