//! Backup and restore of a server's data directory (E22 M2; the epic's decision 6; `README.md`,
//! "Backup, restore, upgrade").
//!
//! - [`backup`] copies the data directory of a running or a stopped server into a new directory
//!   (`take`: the order that loses and doubles nothing while the server writes on), with the
//!   configuration and what it names outside the packs.
//! - [`restore`] fills an empty data directory from it (`restore`).
//!
//! A backup is a plain directory, no archive format: packing, encrypting and sending it away are
//! the operator's tools'. It holds
//!
//! ```text
//! manifest.toml          # written last: without it the directory is no backup
//! config/server.toml     # the configuration, and beside it the scenarios and maps it names
//! config/elsewhere/      # those from outside the configuration's directory
//! data/                  # the data directory, but for its `lock` and unfinished `.part` files
//! ```
//!
//! The manifest ([`Manifest`]) names the build that wrote it, the formats its journals and logs
//! are in, and each file's length, SHA-256 and last write (a paused game's deadline and the
//! archive's order go by it).
//!
//! - **As secret as the server**: the key, the open games' seeds and seat tokens. On Unix every
//!   file is owner-read-write and every directory it makes owner-only, whatever the source's were
//!   (an empty directory the operator made for it keeps its rights); on Windows they have the
//!   rights of the folder they are put in.
//! - **No link found is followed** in the data directory, in the backup or into it ([`read_own`],
//!   [`Made`]): one there is an error, never a file from elsewhere. The data directory itself and
//!   the files the configuration names are the operator's word, and may be links. It is no wall
//!   against someone who writes in the directory at that very moment: a file exchanged between the
//!   look at it and its opening is noticed (on Unix, by its identity), a *directory* on the way
//!   exchanged for a link is not, as `std` opens nothing relative to an open directory. Who can do
//!   that is the user a run belongs to, and the run reads no more than that user may (the README:
//!   never as root).
//! - **What a file or its name says is shown escaped** ([`failed`], `crate::shown`): a backup, and
//!   its manifest, may be anyone's.
//! - **All or nothing**: a run that fails takes away what it made; one that is killed leaves a
//!   backup without a manifest, or a data directory whose key no start accepts
//!   ([`key::UNFINISHED`]).
//!
//! **A new file in the data directory gets its place here**: its kind in [`known`], its step in
//! `take`; until then a backup says that it left it out.
//!
//! Provisional (E22 M2): the commands, the layout, the manifest, the messages.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::journal::JOURNAL_FORMAT_VERSION;
use crate::journal::whole::GAME_JOURNAL_FORMAT_VERSION;
use crate::ladders::LADDER_LOG_FORMAT_VERSION;
use crate::players::PLAYER_LOG_FORMAT_VERSION;
use crate::{Error, key, parent, shown};

mod restore;
mod take;

pub use restore::restore;
pub use take::backup;

/// The version of a backup's own layout and manifest: bumped when a build before it could not
/// restore the backup.
///
/// 2: the players' saves (`saves/`, E24 M8); one of 1 has none and restores as before.
pub const BACKUP_FORMAT_VERSION: u32 = 2;

/// The manifest's file name in the backup's directory.
const MANIFEST: &str = "manifest.toml";

/// The player log's and the game ids' file in the data directory (`players`, `ids`).
const PLAYERS: &str = "players.log";
const NEXT_GAME: &str = "next-game";

/// What the data directory holds besides that is no data: the running server's lock, and what a
/// file system keeps at its root.
const NO_DATA: [&str; 2] = ["lock", "lost+found"];

/// The data directory's directories, below it.
const DIRS: [&str; 10] = [
    "games",
    "ladders",
    "lists",
    "maps",
    "replays",
    "replays/closed",
    "saves",
    "saves/games",
    "void",
    "whole",
];

/// Whether `name` is one plain name on every system: no path, no drive, no control character.
fn plain(name: &str) -> bool {
    !["", ".", ".."].contains(&name)
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

/// Whether `name` in the data directory's directory `dir` ("" for itself) is a file the server
/// keeps there.
fn known(dir: &str, name: &str) -> bool {
    let kinds: &[&str] = match dir {
        "" => return [key::KEY_FILE, PLAYERS, NEXT_GAME].contains(&name),
        "games" | "saves/games" | "whole" => &[".journal"],
        "ladders" => &[".log"],
        "lists" => &[".json"],
        "saves" => &[".toml"],
        "maps" => &[".h3m"],
        "replays" | "replays/closed" => &[".toml", ".h3m"],
        "void" => &[".journal", ".toml"],
        _ => &[],
    };
    let kind = |kind: &&str| name.len() > kind.len() && name.ends_with(*kind);
    plain(name) && kinds.iter().any(kind)
}

/// A backup's manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    /// [`BACKUP_FORMAT_VERSION`] when it was written.
    format: u32,
    /// The build that wrote it (`crate::server_name`).
    program: String,
    /// That build's engine identity (`crate::engine`): another one ends the games in progress, which
    /// their journals say themselves.
    engine: String,
    /// The protocol version it greets.
    protocol: u32,
    /// When it was begun, in UTC: what the server took on before then is in it.
    taken: String,
    /// The configuration's file in the backup.
    config: String,
    /// How many files it holds: a manifest cut short does not pass for a whole one.
    files: usize,
    /// The formats its data are in.
    formats: Formats,
    /// Each file, by path.
    #[serde(rename = "file")]
    entries: Vec<Entry>,
}

/// One file of a backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// Its path in the backup, with `/`: `data/…` or `config/…`.
    path: String,
    /// Its length.
    bytes: u64,
    /// Its SHA-256, 64 lowercase hex digits.
    sha256: String,
    /// Its last write, in milliseconds since the Unix epoch.
    modified_ms: u64,
    /// Where a file of `config/elsewhere/` was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<String>,
}

/// The formats a backup's data are in, as the files say themselves: the highest of each kind, 0 for
/// none (no such file; a log from before the format lines, `crate::logs`). A journal beyond what
/// the build that made the backup knows is left out of it (`take`: such a game is over for that
/// build).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Formats {
    /// The battles' journals ([`JOURNAL_FORMAT_VERSION`]).
    battle_journal: u32,
    /// The whole games' ([`GAME_JOURNAL_FORMAT_VERSION`]).
    whole_journal: u32,
    /// The player log ([`PLAYER_LOG_FORMAT_VERSION`]).
    player_log: u32,
    /// The ladders' logs ([`LADDER_LOG_FORMAT_VERSION`]).
    ladder_log: u32,
}

impl Formats {
    /// What this build knows.
    const KNOWN: Self = Self {
        battle_journal: JOURNAL_FORMAT_VERSION,
        whole_journal: GAME_JOURNAL_FORMAT_VERSION,
        player_log: PLAYER_LOG_FORMAT_VERSION,
        ladder_log: LADDER_LOG_FORMAT_VERSION,
    };

    /// Whether this build knows them all; which it does not, otherwise.
    fn check(&self) -> Result<(), String> {
        let known = Self::KNOWN;
        for (what, format, known) in [
            ("journal", self.battle_journal, known.battle_journal),
            (
                "whole-game journal",
                self.whole_journal,
                known.whole_journal,
            ),
            ("player log", self.player_log, known.player_log),
            ("ladder log", self.ladder_log, known.ladder_log),
        ] {
            if format > known {
                return Err(format!(
                    "a {what} in format {format}; this build ({}) knows formats up to {known}",
                    crate::version::build()
                ));
            }
        }
        Ok(())
    }
}

/// `at`, escaped, and why it failed: `why` quotes no file's text but by [`shown`].
fn failed(at: &Path, why: &dyn std::fmt::Display) -> Error {
    Error(format!("{}: {why}", path_shown(at)))
}

/// `path` as a line shows it.
fn path_shown(path: &Path) -> String {
    shown(&path.display().to_string(), usize::MAX)
}

/// Where `path` is, or would be made: its nearest directory that is there, no link on its way, and
/// the rest of it.
fn real(path: &Path) -> Result<PathBuf, Error> {
    for there in path.ancestors() {
        let named = if there.as_os_str().is_empty() {
            Path::new(".")
        } else {
            there
        };
        let mut real = match fs::canonicalize(named) {
            Ok(real) => real,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(failed(path, &e)),
        };
        // What is not there is no link: `..` goes back by the name.
        let rest = path.strip_prefix(there).unwrap_or(Path::new(""));
        for part in rest.components() {
            match part {
                Component::Normal(name) => real.push(name),
                Component::ParentDir => {
                    real.pop();
                }
                _ => {}
            }
        }
        return Ok(real);
    }
    Err(failed(path, &"no such place"))
}

/// The SHA-256 of `bytes` as `sha256sum` prints it, so that an operator can check a file by hand. It
/// finds a damaged copy; it is no proof against someone who can change the manifest too.
fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// A file's bytes and its last write, in milliseconds since the Unix epoch.
struct Found {
    bytes: Vec<u8>,
    modified_ms: u64,
}

/// How often a file is read again that was replaced while it was opened (`next-game` is, at every
/// game's creation).
const ATTEMPTS: usize = 100;

/// The file `relative` (with `/`) below the directory `root`, whole; `None` if there is none. Never
/// what a link names, neither the file's nor one of the directories' on the way to it: such a link
/// is an error.
fn read_own(root: &Path, relative: &str) -> Result<Option<Found>, Error> {
    let mut path = root.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        if parts.peek().is_some() && !is_own_dir(&path)? {
            return Ok(None);
        }
    }
    for _ in 0..ATTEMPTS {
        let own = match fs::symlink_metadata(&path) {
            Ok(own) if own.is_file() => own,
            Ok(_) => return Err(failed(&path, &NOT_OWN)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(failed(&path, &e)),
        };
        let mut file = match open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(failed(&path, &e)),
        };
        let meta = file.metadata().map_err(|e| failed(&path, &e))?;
        if !same(&own, &meta) {
            continue;
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)
            .map_err(|e| failed(&path, &e))?;
        let modified_ms = modified_ms(&meta).map_err(|e| failed(&path, &e))?;
        return Ok(Some(Found { bytes, modified_ms }));
    }
    Err(failed(&path, &"replaced again and again while it was read"))
}

/// Opens the file `path`, just seen to be one, for reading. A pipe put in its place meanwhile opens
/// too, for [`same`] to refuse, and does not hold the run up until someone writes into it: by
/// `O_NONBLOCK`, which `std` does not name, so on the releases' Linux targets alone.
fn open(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, 0o4000);
    options.open(path)
}

/// Why a path is not copied.
const NOT_OWN: &str = "not a file of its own (a link is not followed)";

/// Whether the directory `path` is there; one that is a link, or no directory, is an error.
fn is_own_dir(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => Err(failed(
            path,
            &"not a directory of its own (a link is not followed)",
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(failed(path, &e)),
    }
}

/// Whether the opened file `opened` is the one seen before it was opened, `seen`: not a link put
/// in its place, nor another file. Windows' answer needs no name std has: there the check before
/// the opening is the only one.
fn same(seen: &fs::Metadata, opened: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        (seen.dev(), seen.ino()) == (opened.dev(), opened.ino())
    }
    #[cfg(not(unix))]
    {
        let _ = seen;
        opened.is_file()
    }
}

/// A file's last write in milliseconds since the Unix epoch (0 before it).
fn modified_ms(meta: &fs::Metadata) -> io::Result<u64> {
    let since = meta.modified()?.duration_since(std::time::UNIX_EPOCH);
    Ok(since.map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)))
}

/// What a run made, in its order: taken away again if it fails, synced before it says it is done.
/// Each file and directory is new: nothing is overwritten, and no link in its place followed.
#[derive(Debug, Default)]
struct Made {
    made: Vec<(PathBuf, Kind)>,
    dirs: BTreeSet<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Dir,
}

impl Made {
    /// Creates the directory `path`, owner-only on Unix; its parent must be there.
    fn dir(&mut self, path: &Path) -> Result<(), Error> {
        #[cfg(unix)]
        let made = {
            let mut builder = fs::DirBuilder::new();
            std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700).create(path)
        };
        #[cfg(not(unix))]
        let made = fs::create_dir(path);
        made.map_err(|e| match e.kind() {
            // Not the directory it makes: the one it would make it in.
            io::ErrorKind::NotFound => failed(parent(path), &"no such directory: make it first"),
            _ => failed(path, &e),
        })?;
        self.made.push((path.to_path_buf(), Kind::Dir));
        self.dirs.insert(path.to_path_buf());
        Ok(())
    }

    /// Creates the file `relative` (with `/`) below the directory `root`, its directories first,
    /// owner-read-write on Unix, holding `bytes`, last written at `modified_ms`.
    fn file(
        &mut self,
        (root, relative): (&Path, &str),
        bytes: &[u8],
        modified_ms: u64,
    ) -> Result<(), Error> {
        let mut path = root.to_path_buf();
        let mut parts = relative.split('/').peekable();
        while let Some(part) = parts.next() {
            path.push(part);
            if parts.peek().is_some() && !self.dirs.contains(&path) {
                self.dir(&path)?;
            }
        }
        // A manifest may say any number; Windows' clock ends within them.
        let written = std::time::UNIX_EPOCH.checked_add(Duration::from_millis(modified_ms));
        let written = written.ok_or_else(|| failed(&path, &"no moment for its last write"))?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path).map_err(|e| failed(&path, &e))?;
        self.made.push((path.clone(), Kind::File));
        (file
            .write_all(bytes)
            .and_then(|()| file.set_modified(written)))
        .map_err(|e| failed(&path, &e))
    }

    /// The file `from` it made is `to` now.
    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), Error> {
        // Both are known to it first: whichever is there goes if the run fails.
        self.made.push((to.to_path_buf(), Kind::File));
        fs::rename(from, to).map_err(|e| failed(to, &e))
    }

    /// Takes the file `path` away again.
    fn remove(&mut self, path: &Path) -> Result<(), Error> {
        fs::remove_file(path).map_err(|e| failed(path, &e))?;
        self.made.retain(|(made, _)| made != path);
        Ok(())
    }

    /// Everything made is on the disk when this returns: each file, then the directories it made
    /// and `also`, which name them.
    fn sync(&self, also: &[&Path]) -> Result<(), Error> {
        for (path, kind) in &self.made {
            if *kind == Kind::File {
                let file = OpenOptions::new().write(true).open(path);
                (file.and_then(|file| file.sync_all())).map_err(|e| failed(path, &e))?;
            }
        }
        let dirs = self.dirs.iter().map(PathBuf::as_path);
        dirs.chain(also.iter().copied()).try_for_each(sync_dir)
    }

    /// Takes everything made away, the last first; what cannot be is left and named.
    fn undo(self) -> Vec<String> {
        let mut left = Vec::new();
        for (path, kind) in self.made.into_iter().rev() {
            let gone = match kind {
                Kind::File => fs::remove_file(&path),
                Kind::Dir => fs::remove_dir(&path),
            };
            if gone.is_err_and(|e| e.kind() != io::ErrorKind::NotFound) {
                left.push(path_shown(&path));
            }
        }
        left
    }
}

/// The directory `path`'s names are on the disk when this returns (Unix; Windows keeps them with
/// the files).
fn sync_dir(path: &Path) -> Result<(), Error> {
    #[cfg(unix)]
    File::open(path)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| failed(path, &e))?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// `done`, or its error once what it made was taken away.
fn all_or_nothing<T>(done: Result<T, Error>, made: Made) -> Result<T, Error> {
    done.map_err(|Error(why)| {
        let left = made.undo();
        if left.is_empty() {
            Error(format!("{why}; what it had written is gone again"))
        } else {
            Error(format!(
                "{why}; remove what it could not: {}",
                left.join(", ")
            ))
        }
    })
}

/// A moment (milliseconds since the Unix epoch) in UTC, as `2026-12-21T14:03:05Z`.
fn utc(ms: u64) -> String {
    let secs = ms / 1000;
    let (days, time) = (secs / 86_400, secs % 86_400);
    // Days since 0000-03-01, in 400-year eras of 146 097 days: a year ends with February.
    let days = days + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 {
        (month + 3, 0)
    } else {
        (month - 9, 1)
    };
    let year = 400 * era + year + next;
    let (hour, minute, second) = (time / 3_600, time / 60 % 60, time % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_written_in_utc() {
        for (secs, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_761_599, "2026-12-31T23:59:59Z"),
            (1_798_761_600, "2027-01-01T00:00:00Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(utc(secs * 1000 + 999), text);
        }
    }

    /// A pipe put in a file's place after the look at it: its opening waits for no writer.
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    #[test]
    fn a_pipe_in_a_files_place_does_not_hold_a_run_up() {
        let random = crate::game::os_u64().unwrap();
        let pipe = std::env::temp_dir().join(format!("h3-backup-pipe-{random:016x}"));
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        let (to, opened) = std::sync::mpsc::channel();
        let path = pipe.clone();
        std::thread::Builder::new()
            .spawn(move || to.send(open(&path).map(|file| file.metadata().unwrap().is_file())))
            .unwrap();
        let opened = opened.recv_timeout(Duration::from_secs(20));
        assert!(!opened.expect("it waits for a writer").unwrap());
        let (dir, name) = (parent(&pipe), pipe.file_name().unwrap());
        let why = read_own(dir, name.to_str().unwrap()).err().unwrap();
        assert!(why.0.contains(NOT_OWN), "{why}");
        fs::remove_file(&pipe).unwrap();
    }

    #[test]
    fn a_last_write_past_every_clock_is_an_error() {
        // Windows' clock ends within a manifest's numbers; Unix' does not.
        let random = crate::game::os_u64().unwrap();
        let dir = std::env::temp_dir().join(format!("h3-backup-clock-{random:016x}"));
        let mut made = Made::default();
        made.dir(&dir).unwrap();
        let _ = made.file((&dir, "file"), b"", u64::MAX);
        assert_eq!(made.undo(), Vec::<String>::new());
    }

    /// FIPS 180-4's examples, the empty message, and each length around the padding's edges
    /// (`python3 -c 'import hashlib; …'` over `b"a" * n`), as `sha256sum` prints them.
    #[test]
    fn the_digests_are_sha256s() {
        let long = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        for (message, digest) in [
            (
                String::new(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                String::from("abc"),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                String::from(long),
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
            (
                "a".repeat(55),
                "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            ),
            (
                "a".repeat(56),
                "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
            ),
            (
                "a".repeat(63),
                "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
            ),
            (
                "a".repeat(64),
                "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
            ),
            (
                "a".repeat(65),
                "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
            ),
            (
                "a".repeat(119),
                "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
            ),
            (
                "a".repeat(120),
                "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
            ),
            (
                "a".repeat(1000),
                "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3",
            ),
        ] {
            assert_eq!(
                sha256(message.as_bytes()),
                digest,
                "{} bytes",
                message.len()
            );
        }
    }

    #[test]
    fn only_the_servers_own_files_are_known() {
        for (dir, name) in [
            ("", "server.key"),
            ("games", "3.journal"),
            ("ladders", "arena.log"),
            // By a map's content hash, and by its SHA-256.
            ("maps", "0123456789abcdef.h3m"),
            ("maps", &format!("{}.h3m", "0123456789abcdef".repeat(4))),
            ("replays", "duel-game3-ff.toml"),
            ("replays/closed", "duel-game3-ff.h3m"),
            ("void", "3-ff.journal"),
            ("lists", "a.json"),
        ] {
            assert!(known(dir, name), "{dir}/{name}");
        }
        for (dir, name) in [
            ("", "lock"),
            ("", "server.key.part"),
            ("games", ".journal"),
            ("games", "3.journal.part"),
            ("games", "a/3.journal"),
            ("games", "..\\3.journal"),
            ("games", "c:3.journal"),
            ("games", "3\n.journal"),
            ("other", "3.journal"),
        ] {
            assert!(!known(dir, name), "{dir}/{name}");
        }
    }

    #[test]
    fn a_format_this_build_does_not_know_is_named() {
        assert_eq!(Formats::default().check(), Ok(()));
        assert_eq!(Formats::KNOWN.check(), Ok(()));
        let newer = Formats {
            ladder_log: LADDER_LOG_FORMAT_VERSION + 1,
            ..Formats::KNOWN
        };
        let why = newer.check().unwrap_err();
        assert!(why.starts_with("a ladder log in format "), "{why}");
    }
}
