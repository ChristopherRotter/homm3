//! The games' journals (E16 M2 T2; ADR-0018 point 12; `E16-design.md` §7): one file per game,
//! `<data>/games/<game>.journal`, one JSON document per line. The first line starts the game
//! ([`Start`]): the journal's format, the game, its offer, its creator's address, the seats'
//! tokens and the game's replay before its first command (the CLI's replay file: the replay
//! header, the seed, the setup, the checkpoint interval). Every further line is one of the session
//! core's entries ([`Entry`]): a seat taken, the start, an accepted command (in the replay's text
//! form), a state hash, a pause and a resume (format 2, E16 M2 T3), whether the game takes
//! spectators as it started (format 3, E16 M2 T4c), the account a seat belongs to in its `Taken`
//! line (format 4, E16 M3 T3), a ranked game's mark, a seat's stretch without a connection and a
//! forfeit (format 5, E16 M4 T3a), a pause by agreement and its length (format 6, E16 M4 T6), the
//! hold of a pause resumed before its due time (format 7, E16 M4 T8). Format 8 (2026-10-13,
//! BAT-GEO-002) changes no line: a two-hex stack's position is now its rear hex, so the commands of
//! a journal written before (its moves' and attacks' hexes) would re-run as other commands; such a
//! journal is void at start rather than restored into a game its clients never saw.
//!
//! - **Write-ahead.** The game's thread appends the entries of each call and syncs them before it
//!   sends that call's frames ([`Writer::append`]); a new journal is synced with its directory
//!   before the game is listed.
//! - **Secrets.** The journal holds the battle's seed and the seats' tokens: it is the operator's
//!   copy of the tokens (a player who lost its `Joined` gets its seat's token from the first
//!   line). On Unix the server makes the directories it creates owner-only and the journals
//!   owner-read-write; the data directory must stay readable by the server's user only.
//! - **The end.** A finished game's journal goes once its replay is written (the replay is the
//!   finished journal) and a ranked game's result is in its ladder's log (E16 M4 T3b); a game that
//!   never started leaves none. A journal the server cannot restore, one another engine wrote
//!   among them (E22 M1 T2), moves to `<data>/void/`.
//!
//! Provisional (E16 M2 T2): the layout, the names, the void directory (the epic's review list).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use h3_battle::BattleSide;
use h3_protocol::session::Entry;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::engine;

pub(crate) mod whole;

/// The version of the journal's format: bumped when its lines change. Not when only a rule does
/// (as format 8 once was): the first line's replay names the engine that wrote it, as it has since
/// the first format, and a journal of another identity is void by that (`engine`, E22 M1 T2).
pub const JOURNAL_FORMAT_VERSION: u32 = 8;

/// The journal's first line: the game as it started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Start {
    /// [`JOURNAL_FORMAT_VERSION`] when it was written.
    pub format: u32,
    /// The game's id.
    pub game: u32,
    /// The offer it was created from.
    pub offer: String,
    /// Where its creation came from (the lobby's limit per address).
    pub origin: IpAddr,
    /// The attacker's and the defender's token; none for the bot's seat.
    pub tokens: [Option<String>; 2],
    /// The game's replay before its first command, as the CLI's replay file.
    pub replay: String,
}

/// A side in a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Side {
    Attacker,
    Defender,
}

/// One line after the first: an entry of the session core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Line {
    /// [`Entry::Taken`], or [`Entry::TakenBy`] with the account's login name (E16 M3 T3).
    Taken {
        side: Side,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<String>,
    },
    /// [`Entry::Started`].
    Started {},
    /// [`Entry::Command`] in the replay's text form (`h3_files::format_command`).
    Command { command: String },
    /// [`Entry::Checkpoint`] as 16 hex digits.
    Checkpoint { hash: String },
    /// [`Entry::Paused`] (E16 M2 T3).
    Paused {},
    /// [`Entry::Resumed`] (E16 M2 T3).
    Resumed {},
    /// [`Entry::Spectators`] (E16 M2 T4c).
    Spectators { open: bool },
    /// [`Entry::Ranked`] (E16 M4 T3a).
    Ranked {},
    /// [`Entry::Absent`]: the stretch in milliseconds (E16 M4 T3a).
    Absent { side: Side, ms: u64 },
    /// [`Entry::Forfeit`] (E16 M4 T3a).
    Forfeit { side: Side },
    /// [`Entry::PauseAgreed`]: the side that proposed and the length in milliseconds (E16 M4 T6).
    PauseAgreed { side: Side, ms: u64 },
    /// [`Entry::Held`]: the rest of the pause in milliseconds, 0 at its due time (E16 M4 T8).
    Held { ms: u64 },
}

impl Side {
    const fn of(side: BattleSide) -> Self {
        match side {
            BattleSide::Attacker => Self::Attacker,
            BattleSide::Defender => Self::Defender,
        }
    }

    const fn battle(self) -> BattleSide {
        match self {
            Self::Attacker => BattleSide::Attacker,
            Self::Defender => BattleSide::Defender,
        }
    }
}

impl Line {
    fn of(entry: Entry) -> Self {
        let side = Side::of;
        match entry {
            Entry::Taken(taken) => Self::Taken {
                side: side(taken),
                account: None,
            },
            Entry::TakenBy(taken, login) => Self::Taken {
                side: side(taken),
                account: Some(login),
            },
            Entry::Started => Self::Started {},
            Entry::Command(side, command) => Self::Command {
                command: h3_files::format_command(side, command),
            },
            Entry::Checkpoint(hash) => Self::Checkpoint {
                hash: format!("{hash:#018x}"),
            },
            Entry::Paused => Self::Paused {},
            Entry::Resumed => Self::Resumed {},
            Entry::Spectators(open) => Self::Spectators { open },
            Entry::Ranked => Self::Ranked {},
            Entry::Absent(away, ms) => Self::Absent {
                side: side(away),
                ms,
            },
            Entry::Forfeit(by) => Self::Forfeit { side: side(by) },
            Entry::PauseAgreed(by, ms) => Self::PauseAgreed { side: side(by), ms },
            Entry::Held(ms) => Self::Held { ms },
        }
    }

    fn entry(self) -> Result<Entry, String> {
        Ok(match self {
            Self::Taken { side, account } => {
                let side = side.battle();
                match account {
                    Some(login) => Entry::TakenBy(side, login),
                    None => Entry::Taken(side),
                }
            }
            Self::Started {} => Entry::Started,
            Self::Command { command } => {
                let (side, command) =
                    h3_files::parse_command(&command).map_err(|e| e.to_string())?;
                Entry::Command(side, command)
            }
            Self::Checkpoint { hash } => hash
                .strip_prefix("0x")
                .and_then(|hex| u64::from_str_radix(hex, 16).ok())
                .map(Entry::Checkpoint)
                .ok_or_else(|| String::from("bad checkpoint"))?,
            Self::Paused {} => Entry::Paused,
            Self::Resumed {} => Entry::Resumed,
            Self::Spectators { open } => Entry::Spectators(open),
            Self::Ranked {} => Entry::Ranked,
            Self::Absent { side, ms } => Entry::Absent(side.battle(), ms),
            Self::Forfeit { side } => Entry::Forfeit(side.battle()),
            Self::PauseAgreed { side, ms } => Entry::PauseAgreed(side.battle(), ms),
            Self::Held { ms } => Entry::Held(ms),
        })
    }
}

/// Creates `dir` and its missing parents, owner-only on Unix.
pub(crate) fn create_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// [`create_dir`], its entry in its parent synced when it is new (E16 M5 T13: the first whole
/// game's `whole/`; E24 M8 T9: the first host's map's `maps/`), so that what is written in it
/// survives a power loss with it.
pub(crate) fn create_dir_synced(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let new = !dir.exists();
    create_dir(dir)?;
    #[cfg(unix)]
    if new {
        File::open(crate::parent(dir))?.sync_all()?;
    }
    Ok(())
}

/// Opens the log at `path` for appending, or creates it, its directory with it (owner-only, the
/// directory synced for a new file), and reads it back: its complete lines, a last line a crash cut
/// short cut from the file. For the player log and the ladders' results logs (E16 M3 T2a, M4 T1).
/// The lines appended wait in memory until [`write_held`] (E22 M2: a start that fails has
/// written none).
///
/// Opened for writing, not in append mode: Windows refuses to cut a file through a handle opened
/// to append (no write-data access), and the log is cut here and in [`append_line`]. One writer
/// per log (the data directory's lock, the log's own lock) appends by writing at its end.
pub(crate) fn open_log(path: &Path) -> io::Result<(Log, String)> {
    let dir = crate::parent(path);
    create_dir(dir)?;
    #[cfg(unix)]
    let new = !path.exists();
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    #[cfg(unix)]
    if new {
        File::open(dir).and_then(|d| d.sync_all())?;
    }
    // Read through the handle that cuts and writes, not a second open of the file.
    let mut text = String::new();
    io::Read::read_to_string(&mut file, &mut text)?;
    let complete = text.rfind('\n').map_or(0, |end| end + 1);
    if complete < text.len() {
        file.set_len(u64::try_from(complete).unwrap_or(u64::MAX))?;
        file.sync_all()?;
        text.truncate(complete);
    }
    io::Seek::seek(&mut file, io::SeekFrom::End(0))?;
    let log = Log {
        file: Some(file),
        format: None,
        held: Some(String::new()),
    };
    Ok((log, text))
}

/// Reads the log at `path` as [`open_log`] would, changing nothing (E22 M1 T2, `h3-server check`):
/// a missing one is empty, a last line cut short (a crash's, or a running server's write under
/// way) left out. The lines appended count in memory only.
pub(crate) fn read_log(path: &Path) -> io::Result<(Log, String)> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    text.truncate(text.rfind('\n').map_or(0, |end| end + 1));
    let log = Log {
        file: None,
        format: None,
        held: None,
    };
    Ok((log, text))
}

/// What a log's lines are appended to.
#[derive(Debug)]
pub(crate) struct Log {
    /// The file [`open_log`] opened; none for a log only read ([`read_log`]).
    file: Option<File>,
    /// The format line the log needs before this build's first line in it (`crate::logs`).
    format: Option<String>,
    /// The lines appended since the log was opened, not written yet; none once they were.
    held: Option<String>,
}

impl Log {
    /// The log at `path`, no line of which can be written.
    #[cfg(test)]
    pub(crate) fn unwritable(path: &Path) -> Self {
        Self {
            file: Some(File::open(path).unwrap()),
            format: None,
            held: None,
        }
    }

    /// The log needs the format line `line`, if any, ahead of the next line appended: a log this
    /// build adds nothing to stays one an older build reads.
    pub(crate) fn needs_format(&mut self, line: Option<String>) {
        self.format = line;
    }

    /// Writes the lines `text` and syncs them, the format line first if the log needs it. After a
    /// failure all of them are cut off again where the file lets it.
    fn write(&mut self, text: &str) -> io::Result<()> {
        let Some(file) = &mut self.file else {
            return Ok(());
        };
        let format = (self.format.as_ref()).map_or_else(String::new, |line| format!("{line}\n"));
        // At the end, whatever the handle's position: its length before the lines.
        let before = io::Seek::seek(file, io::SeekFrom::End(0))?;
        let written = file
            .write_all(format!("{format}{text}").as_bytes())
            .and_then(|()| file.sync_data());
        if written.is_err() {
            let _ = file.set_len(before).and_then(|()| file.sync_data());
        } else {
            self.format = None;
        }
        written
    }
}

/// Appends `line` and its end to a log opened by [`open_log`] and syncs it, or keeps it with the
/// lines held ([`write_held`]). After a failure the line is cut off again where the file lets it (a
/// refused change must not come back at the next start, E16 M3's review), and `log` is gone:
/// nothing more is written.
pub(crate) fn append_line(log: &mut Option<Log>, line: &str) -> io::Result<()> {
    let line = format!("{line}\n");
    match log {
        Some(Log {
            held: Some(held), ..
        }) => {
            held.push_str(&line);
            Ok(())
        }
        _ => written(log, &line),
    }
}

/// Writes the lines held since [`open_log`], and from now on each as it is appended; a failure is
/// [`append_line`]'s.
pub(crate) fn write_held(log: &mut Option<Log>) -> io::Result<()> {
    match log.as_mut().and_then(|log| log.held.take()) {
        Some(held) if !held.is_empty() => written(log, &held),
        _ => Ok(()),
    }
}

/// [`Log::write`] on `log`, which is gone after a failure.
fn written(log: &mut Option<Log>, text: &str) -> io::Result<()> {
    let open = (log.as_mut()).ok_or_else(|| io::Error::other("a write failed before"))?;
    let written = open.write(text);
    if written.is_err() {
        *log = None;
    }
    written
}

/// Writes `text` to `path` so that a crash leaves the whole file or the one before (E16 M2 T5e: the
/// reviewer's finding): to a `.part` file beside it, synced, then renamed and its directory synced.
/// For the archive's replays and `next-game` (E16 M4 T3b). A failure removes the `.part` file (E24 M8
/// T9: a full disk's stays full otherwise); a crash's goes at the next start (`archive::read`,
/// `whole::host::Store::sweep`).
pub(crate) fn replace(path: &Path, text: &str) -> io::Result<()> {
    replace_bytes(path, text.as_bytes())
}

/// [`replace`] for bytes (E24 M8 T2c1: a host's stored map).
pub(crate) fn replace_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = crate::parent(path);
    fs::create_dir_all(dir)?;
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let written = File::create(&part)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&part, path));
    if written.is_err() {
        let _ = fs::remove_file(&part);
    }
    written?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}

/// The journals' directory in the data directory `data`.
pub(crate) fn dir(data: &Path) -> PathBuf {
    data.join("games")
}

/// An open journal, appended to by its game's thread.
#[derive(Debug)]
pub(crate) struct Writer {
    file: File,
    path: PathBuf,
    /// The length of its lines, in bytes.
    len: u64,
}

impl Writer {
    /// Creates the journal of the game `start` describes in `data`, its first line synced, and
    /// its directory entry too. An existing file is never overwritten.
    pub(crate) fn create(data: &Path, start: &Start) -> io::Result<Self> {
        Self::create_in(&dir(data), start.game, start)
    }

    /// Creates game `game`'s journal in `dir`, its first line `start` synced, and its directory
    /// entry too (a whole game's too, E16 M5 T9a); a directory it created, its own entry in its
    /// parent too (E16 M5 T13: the reviewer's finding, the first whole game's `whole/`). An
    /// existing file is never overwritten.
    fn create_in(dir: &Path, game: u32, start: &impl Serialize) -> io::Result<Self> {
        create_dir_synced(dir)?;
        let path = dir.join(format!("{game}.journal"));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path)?;
        let mut line = serde_json::to_string(start).map_err(io::Error::other)?;
        line.push('\n');
        file.write_all(line.as_bytes())?;
        file.sync_all()?;
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        let len = u64::try_from(line.len()).unwrap_or(u64::MAX);
        Ok(Self { file, path, len })
    }

    /// Opens a journal that [`read`] read, to append to it: a last line a crash cut short goes
    /// first (it was never synced, so nothing that depends on it was sent). A journal without one
    /// is left as it is: a truncation refreshes the file's last write even to its own length, and a
    /// paused game's deadline counts from it (E16 M2 T5e: the reviewer's finding).
    pub(crate) fn reopen(path: &Path, complete: u64) -> io::Result<Self> {
        let file = OpenOptions::new().write(true).open(path)?;
        if file.metadata()?.len() != complete {
            file.set_len(complete)?;
            file.sync_all()?;
        }
        let mut writer = Self {
            file,
            path: path.to_path_buf(),
            len: complete,
        };
        io::Seek::seek(&mut writer.file, io::SeekFrom::End(0))?;
        Ok(writer)
    }

    /// Appends `entries` as lines and syncs them: the write-ahead before a call's frames are sent.
    /// Nothing happens without entries.
    pub(crate) fn append(&mut self, entries: impl Iterator<Item = Entry>) -> io::Result<()> {
        self.append_lines(entries.map(Line::of))
    }

    /// Appends `lines`, each as one JSON document and its end, and syncs them; nothing happens
    /// without lines.
    fn append_lines(&mut self, lines: impl Iterator<Item = impl Serialize>) -> io::Result<()> {
        let mut text = String::new();
        for line in lines {
            text.push_str(&serde_json::to_string(&line).map_err(io::Error::other)?);
            text.push('\n');
        }
        if text.is_empty() {
            return Ok(());
        }
        self.file.write_all(text.as_bytes())?;
        self.file.sync_data()?;
        let len = u64::try_from(text.len()).unwrap_or(u64::MAX);
        self.len = self.len.saturating_add(len);
        Ok(())
    }

    /// The length of its lines, in bytes: a save of its game now holds them (E24 M8).
    pub(crate) const fn len(&self) -> u64 {
        self.len
    }

    /// The journal's file.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The game is over and its replay written, or it left without having started: its journal
    /// goes. A failure is logged.
    pub(crate) fn remove(self) {
        if let Err(e) = fs::remove_file(&self.path) {
            eprintln!("h3-server: journal {}: {e}", self.path.display());
        }
    }
}

/// A journal as read back at start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Read {
    /// Its first line.
    pub start: Start,
    /// The entries after it.
    pub entries: Vec<Entry>,
    /// The length of its complete lines, in bytes (a last line without its newline is a write a
    /// crash cut short).
    pub complete: u64,
}

/// Reads the journal at `path`; why it cannot be read, otherwise.
pub(crate) fn read(path: &Path) -> Result<Read, String> {
    let (start, entries, complete) = read_as::<Start, _, _>(
        (path, None),
        JOURNAL_FORMAT_VERSION..=JOURNAL_FORMAT_VERSION,
        Line::entry,
    )?;
    Ok(Read {
        start,
        entries,
        complete,
    })
}

/// Reads a journal at `path` of the format `version`, whose first line is `S` and whose further
/// lines are `L`, each an entry `E` (a battle's, or a whole game's, E16 M5 T9a): its first line,
/// its entries and the length of its complete lines; why it cannot be read otherwise. A journal
/// written by an engine of another identity cannot ([`engine::check`], E22 M1 T2): every reader of
/// a journal re-runs it. A last line without its end is a write a crash cut short, and left out.
/// Of the first `most` bytes alone, if it names some (E24 M8: a save's).
fn read_as<S: DeserializeOwned, L: DeserializeOwned, E>(
    (path, most): (&Path, Option<u64>),
    versions: std::ops::RangeInclusive<u32>,
    entry: impl Fn(L) -> Result<E, String>,
) -> Result<(S, Vec<E>, u64), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut text = String::new();
    io::Read::read_to_string(
        &mut io::Read::take(file, most.unwrap_or(u64::MAX)),
        &mut text,
    )
    .map_err(|e| e.to_string())?;
    let complete = text.rfind('\n').map_or(0, |end| end + 1);
    let mut lines = text[..complete].lines();
    let first = lines.next().ok_or_else(|| String::from("no first line"))?;
    let unread = |e: serde_json::Error| format!("first line: {}", json(&e));
    // Another build's journal says so, whatever else of it this one does not read.
    let head: Head = serde_json::from_str(first).map_err(unread)?;
    engine::check(&head.replay)?;
    if !versions.contains(&head.format) {
        return Err(format!(
            "journal format {} (this server reads up to {})",
            head.format,
            versions.end()
        ));
    }
    let start: S = serde_json::from_str(first).map_err(unread)?;
    let entries = lines
        .enumerate()
        .map(|(i, line)| {
            serde_json::from_str::<L>(line)
                .map_err(|e| json(&e))
                .and_then(&entry)
                .map_err(|e| format!("line {}: {e}", i + 2))
        })
        .collect::<Result<_, _>>()?;
    Ok((start, entries, u64::try_from(complete).unwrap_or(u64::MAX)))
}

/// What every journal's first line names, of whatever format: the format and the replay whose
/// header holds the engine that wrote it.
#[derive(Deserialize)]
struct Head {
    format: u32,
    replay: String,
}

/// Why a line does not read, without its text: a line may hold the seats' tokens, which never
/// reach a log line (ADR-0018 point 8).
pub(crate) fn json(e: &serde_json::Error) -> String {
    format!("{:?} error at column {}", e.classify(), e.column())
}

/// Moves the journal at `path` to `<data>/void/`, with a random part in its name, and logs why.
pub(crate) fn void(data: &Path, path: &Path, game: &str, why: &str) {
    let dir = data.join("void");
    let name = path.file_stem().map_or_else(
        || String::from("journal"),
        |s| s.to_string_lossy().into_owned(),
    );
    let random = crate::game::os_u64().unwrap_or_default();
    let to = dir.join(format!("{name}-{random:016x}.journal"));
    let moved = create_dir(&dir).and_then(|()| fs::rename(path, &to));
    // Both may name what the file or its name does.
    let (game, why) = (crate::shown(game, 64), crate::shown(why, 512));
    let shown = |path: &Path| crate::shown(&path.display().to_string(), usize::MAX);
    match moved {
        Ok(()) => eprintln!(
            "h3-server: game {game} void: {why}; its journal is {}",
            shown(&to)
        ),
        Err(e) => eprintln!("h3-server: game {game} void: {why}; {}: {e}", shown(path)),
    }
}

#[cfg(test)]
mod tests {
    use h3_battle::{Command, Hex};

    use super::*;

    const ENGINE: &str = env!("CARGO_PKG_VERSION");

    fn start(game: u32) -> Start {
        Start {
            format: JOURNAL_FORMAT_VERSION,
            game,
            offer: String::from("duel"),
            origin: IpAddr::from([127, 0, 0, 1]),
            tokens: [Some(String::from("0123")), None],
            replay: format!("[replay]\nformat = 1\nengine = \"{ENGINE}\"\n"),
        }
    }

    #[test]
    fn a_replacement_that_fails_leaves_no_part_and_what_was_there() {
        // E24 M8 T9: a directory in the file's place takes no rename.
        let dir = data();
        let path = dir.join("map.h3m");
        fs::create_dir_all(&path).unwrap();
        assert!(replace_bytes(&path, b"map").is_err());
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    fn data() -> PathBuf {
        let random = crate::game::os_u64().unwrap();
        std::env::temp_dir().join(format!("h3-journal-{random:016x}"))
    }

    #[test]
    fn a_journal_reads_back_what_was_written() {
        let data = data();
        let mut writer = Writer::create(&data, &start(4)).unwrap();
        assert!(
            Writer::create(&data, &start(4)).is_err(),
            "never overwritten"
        );
        let entries = [
            Entry::Taken(BattleSide::Attacker),
            Entry::TakenBy(BattleSide::Defender, String::from("alice")),
            Entry::Started,
            Entry::Command(BattleSide::Attacker, Command::Move { to: Hex(40) }),
            Entry::Command(BattleSide::Defender, Command::Wait),
            Entry::Checkpoint(0x0123_4567_89ab_cdef),
            Entry::Paused,
            Entry::Resumed,
            Entry::Spectators(false),
            Entry::Ranked,
            Entry::Absent(BattleSide::Defender, 1_500),
            Entry::Forfeit(BattleSide::Attacker),
            Entry::PauseAgreed(BattleSide::Defender, 600_000),
            Entry::Held(540_000),
            Entry::Held(0),
        ];
        writer.append(entries.clone().into_iter()).unwrap();
        writer.append(std::iter::empty()).unwrap();
        let path = writer.path().to_path_buf();
        assert_eq!(path, data.join("games/4.journal"));
        let read = read(&path).unwrap();
        assert_eq!((read.start, &read.entries[..]), (start(4), &entries[..]));
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(read.complete, text.len() as u64);
        assert!(
            text.contains(r#"{"Command":{"command":"A move 40"}}"#),
            "{text}"
        );
        assert!(text.contains(r#"{"Checkpoint":{"hash":"0x0123456789abcdef"}}"#));
        assert!(text.contains(
            "{\"Taken\":{\"side\":\"Attacker\"}}\n{\"Taken\":{\"side\":\"Defender\",\"account\":\"alice\"}}\n"
        ));
        assert!(
            text.contains("{\"Paused\":{}}\n{\"Resumed\":{}}\n{\"Spectators\":{\"open\":false}}\n"),
            "{text}"
        );
        // E16 M4 T3a.
        assert!(
            text.ends_with(
                "{\"Ranked\":{}}\n{\"Absent\":{\"side\":\"Defender\",\"ms\":1500}}\n{\"Forfeit\":{\"side\":\"Attacker\"}}\n{\"PauseAgreed\":{\"side\":\"Defender\",\"ms\":600000}}\n{\"Held\":{\"ms\":540000}}\n{\"Held\":{\"ms\":0}}\n"
            ),
            "{text}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!((mode(&path), mode(&dir(&data))), (0o600, 0o700));
        }
        writer.remove();
        assert!(!path.exists());
        fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn a_line_a_crash_cut_short_is_dropped_and_overwritten() {
        let data = data();
        let mut writer = Writer::create(&data, &start(2)).unwrap();
        writer.append([Entry::Started].into_iter()).unwrap();
        let path = writer.path().to_path_buf();
        drop(writer);
        let mut file = OpenOptions::new().append(true).open(&path).unwrap();
        file.write_all(br#"{"Command":{"comm"#).unwrap();
        let read = read(&path).unwrap();
        assert_eq!(read.entries, [Entry::Started]);
        let mut writer = Writer::reopen(&path, read.complete).unwrap();
        writer
            .append([Entry::Taken(BattleSide::Defender)].into_iter())
            .unwrap();
        assert_eq!(
            super::read(&path).unwrap().entries,
            [Entry::Started, Entry::Taken(BattleSide::Defender)]
        );
        fs::remove_dir_all(&data).unwrap();
    }

    /// E16 M2 T5e (the reviewer's finding): a whole journal reopened keeps its last write, from
    /// which a paused game's deadline counts after a restart.
    #[test]
    fn a_whole_journal_reopened_keeps_its_last_write() {
        let data = data();
        let mut writer = Writer::create(&data, &start(3)).unwrap();
        writer.append([Entry::Paused].into_iter()).unwrap();
        let path = writer.path().to_path_buf();
        drop(writer);
        let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(long_ago)
            .unwrap();
        let read = read(&path).unwrap();
        let mut writer = Writer::reopen(&path, read.complete).unwrap();
        writer.append(std::iter::empty()).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), long_ago);
        fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn journals_that_do_not_read_say_why() {
        let data = data();
        create_dir(&data).unwrap();
        let path = data.join("1.journal");
        let first = serde_json::to_string(&start(1)).unwrap();
        let cases = [
            (String::new(), "no first line"),
            (String::from("{}\n"), "first line"),
            (
                first.replace(
                    &format!("\"format\":{JOURNAL_FORMAT_VERSION}"),
                    "\"format\":9",
                ) + "\n",
                "journal format 9",
            ),
            // Another identity's, whatever else of it does not read here (E22 M1 T2).
            (
                first
                    .replace(
                        &format!("engine = \\\"{ENGINE}\\\""),
                        "engine = \\\"0.0.7\\\"",
                    )
                    .replace("\"offer\":", "\"offered\":")
                    + "\n{\"Unheard\":{}}\n",
                "it was played on engine 0.0.7 and this is engine",
            ),
            (
                first.replace("engine", "motor") + "\n",
                "names no version of the engine",
            ),
            (
                format!("{first}\n{{\"Started\":{{}}}}\n{{\"Moved\":{{}}}}\n"),
                "line 3",
            ),
            (
                format!("{first}\n{{\"Command\":{{\"command\":\"A fly\"}}}}\n"),
                "bad command `A fly`",
            ),
            (
                format!("{first}\n{{\"Checkpoint\":{{\"hash\":\"12\"}}}}\n"),
                "line 2: bad checkpoint",
            ),
        ];
        for (text, why) in cases {
            fs::write(&path, &text).unwrap();
            let error = read(&path).unwrap_err();
            assert!(error.contains(why), "{error} for {text}");
        }
        assert!(read(&data.join("none.journal")).is_err());
        // A journal that cannot be restored moves aside.
        void(&data, &path, "1", "a test");
        assert!(!path.exists());
        let moved: Vec<_> = fs::read_dir(data.join("void")).unwrap().collect();
        assert_eq!(moved.len(), 1);
        fs::remove_dir_all(&data).unwrap();
    }
}
