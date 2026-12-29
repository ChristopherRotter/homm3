//! `h3-server backup` (E22 M2 T1): the data directory copied while its server writes on.
//!
//! # The order
//!
//! A game that ends moves from its journal to its replay, then (a ranked one) to its ladder's log,
//! and only then its journal goes (`game::finish`, `whole::end::finish`). A copy taken meanwhile
//! must hold each game once: as its journal alone (the restored server plays it on), or as its
//! replay and its line without its journal (it is over). So ([`Copy::data`]):
//!
//! 1. **The players' saves first** (`saves/`, E24 M8): each points into its game's journal, which only
//!    grows, so the journal copied after it holds what it needs. **Then the journals**, each whole game's stored map (`maps/`, which goes after its journal)
//!    right behind it: the games in progress, **open** in the copy as they are now, whatever becomes
//!    of them meanwhile. (A map that is gone already went with its journal: that game is over.)
//!    Then **those kept for saves** (`saves/games/`), where the journal of a game that has some goes
//!    when it ends or stops: one copied before it went there stays the open game's alone. A save
//!    without a journal in the copy goes at a start.
//! 2. The archive and the void journals are **listed**, then the journals' names once more: a game
//!    begun since step 1 may have ended up in that list with its journal still there. It is open
//!    too, though not in the copy.
//! 3. **The ladders' logs.** A line stays in a log, so an open game that a line names is over: its
//!    journal leaves the copy.
//! 4. **The replays listed, but for an open game's** (it is in its journal, or not in the copy at
//!    all), and those the logs name since. A replay whose journal was gone in step 2 has its line in
//!    step 3's logs. One the archive's bound dropped meanwhile is left out, as it would be a moment
//!    later. The void journals alike, with the stored maps they name.
//! 5. **The player log after everything that names an account**: a ladder's line about an account
//!    it lacks would stop a start.
//! 6. **`next-game` last**: it only grows, before each journal, so it is beyond every id copied.
//!
//! The logs and the journals only grow, a line at a time, so a copy that ends with a whole line is
//! what a crash at that moment would leave, and a start reads it so. A file that is replaced whole
//! (`next-game`, a replay, a map) is renamed into its place: read before or after, never between.
//! `lock` is the running server's: neither taken nor copied.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use super::{
    BACKUP_FORMAT_VERSION, DIRS, Entry, Error, Formats, MANIFEST, Made, Manifest, NEXT_GAME,
    NO_DATA, PLAYERS, all_or_nothing, failed, is_own_dir, known, modified_ms, path_shown, plain,
    read_own, sha256, sync_dir, utc,
};
use crate::card::wall_ms;
use crate::config::Config;
use crate::key::{KEY_FILE, ServerKey};
use crate::whole::host::Key;
use crate::{archive, engine, ladders, logs, parent, players};

/// Copies the data directory of the configuration `config`, that configuration and the scenarios
/// and maps it names outside the packs into the directory `target`, new or empty, while its server
/// runs or not (`h3-server backup`): what the operator is told. An error leaves nothing behind.
pub fn backup(config: &Path, target: &Path) -> Result<Vec<String>, Error> {
    let text = fs::read_to_string(config).map_err(|e| failed(config, &e))?;
    let read = Config::parse(&text, parent(config)).map_err(|e| failed(config, &e))?;
    // The data directory is the operator's word, a link or not; from here on none is followed.
    let data = fs::canonicalize(&read.server.data).map_err(|e| failed(&read.server.data, &e))?;
    // Without a last `/`, which would follow a link.
    let target: PathBuf = target.components().collect();
    let taken = utc(wall_ms());
    let mut made = Made::default();
    if is_own_dir(&target)? {
        let mut entries = fs::read_dir(&target).map_err(|e| failed(&target, &e))?;
        if entries.next().is_some() {
            return Err(failed(
                &target,
                &"not empty: a backup goes into a new or an empty directory",
            ));
        }
    } else {
        made.dir(&target)?;
    }
    let mut copy = Copy {
        data: &data,
        target: &target,
        made,
        entries: BTreeMap::new(),
        left: Vec::new(),
        formats: Formats::default(),
        newer: BTreeMap::new(),
    };
    let done = (|| {
        let real = fs::canonicalize(&target).map_err(|e| failed(&target, &e))?;
        if real.starts_with(&data) {
            return Err(failed(&target, &"inside the data directory it is to copy"));
        }
        let config = copy.configuration((config, &text), &read)?;
        let open = copy.data(&mut |_| {})?;
        copy.finish((taken.clone(), config)).map(|()| open)
    })();
    let newer = copy.newer();
    let Copy {
        made,
        entries,
        mut left,
        ..
    } = copy;
    let open = all_or_nothing(done, made)?;
    let bytes: u64 = entries.values().map(|entry| entry.bytes).sum();
    let mut told = vec![format!(
        "{} is backed up in {} as of {taken}: {} files, {bytes} bytes, {open} games in progress",
        data.display(),
        target.display(),
        entries.len(),
    )];
    left.sort();
    told.extend(
        left.into_iter()
            .map(|left| format!("not backed up: {left}")),
    );
    told.extend(newer);
    told.push(String::from(
        "it holds the server's key and the seats' tokens: keep it as safe as the server itself",
    ));
    Ok(told)
}

/// The moments between a copy's steps (the module's "The order"): a test's server writes at each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The players' saves are copied (1).
    Saves,
    /// A journal is copied, the stored map it names not yet (1).
    Map,
    /// The open games' journals are copied, those kept for saves not yet (1).
    Open,
    /// A journal kept for saves is copied, the stored map it names not yet (1).
    KeptMap,
    /// The journals are copied (1).
    Journals,
    /// The archive and the void journals are listed (2).
    Listed,
    /// The open games are known once more (2).
    OpenAgain,
    /// The ladders' logs are copied (3).
    Ladders,
    /// The replays and the void journals are copied (4).
    Replays,
    /// The player log is copied (5).
    Players,
}

/// A backup as it is made.
struct Copy<'a> {
    /// The data directory, no link on its way.
    data: &'a Path,
    /// The backup's directory.
    target: &'a Path,
    /// What is made of it so far.
    made: Made,
    /// Its files, by their path in it.
    entries: BTreeMap<String, Entry>,
    /// What the data directory holds that is not copied.
    left: Vec<String>,
    /// The formats of what is copied.
    formats: Formats,
    /// The journals of a format this build does not know, by name: a newer server's.
    newer: BTreeMap<String, u32>,
}

/// A journal's first line, as far as a backup reads it: its format and the stored map it names.
#[derive(Deserialize)]
struct First {
    format: u32,
    #[serde(default)]
    map: Option<String>,
}

impl First {
    /// The first line of the journal `bytes`; `None` if it does not read (a start voids it).
    fn of(bytes: &[u8]) -> Option<Self> {
        let line = bytes.split(|&b| b == b'\n').next()?;
        serde_json::from_slice(line).ok()
    }
}

/// `bytes` without what follows their last whole line.
fn whole_lines(bytes: &mut Vec<u8>) {
    let complete = bytes
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |end| end + 1);
    bytes.truncate(complete);
}

/// The game a file of the archive or of `void/` is of, by its name.
fn game_of(name: &str) -> Option<u32> {
    let path = Path::new(name);
    if let Some(info) = archive::info(&path.with_extension("toml")) {
        return Some(info.game);
    }
    // `<game>-<random>.journal`, a void one.
    let stem = name.strip_suffix(".journal")?;
    stem.split_once('-')?.0.parse().ok()
}

impl Copy<'_> {
    /// Puts `bytes`, last written at `modified_ms`, into the backup as `path`.
    fn put(&mut self, path: String, bytes: &[u8], modified_ms: u64) -> Result<(), Error> {
        self.made.file((self.target, &path), bytes, modified_ms)?;
        let entry = Entry {
            path: path.clone(),
            bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            sha256: sha256(bytes),
            modified_ms,
            from: None,
        };
        self.entries.insert(path, entry);
        Ok(())
    }

    /// Copies the data directory's file `name`: its bytes, `None` if it is not there (any more).
    /// Of a log or a journal (`lines`) only the whole lines, and none without one: its first line
    /// is being written, nothing depends on it yet.
    fn take(&mut self, name: &str, lines: bool) -> Result<Option<Vec<u8>>, Error> {
        let Some(mut found) = read_own(self.data, name)? else {
            return Ok(None);
        };
        if lines {
            whole_lines(&mut found.bytes);
            if found.bytes.is_empty() {
                return Ok(None);
            }
        }
        self.put(format!("data/{name}"), &found.bytes, found.modified_ms)?;
        Ok(Some(found.bytes))
    }

    /// Takes the data directory's file `name` out of the backup again.
    fn leave_out(&mut self, name: &str) -> Result<(), Error> {
        let path = format!("data/{name}");
        if self.entries.remove(&path).is_some() {
            self.made.remove(&self.target.join(path))?;
        }
        Ok(())
    }

    /// Whether the data directory's file `name` is in the backup.
    fn has(&self, name: &str) -> bool {
        self.entries.contains_key(&format!("data/{name}"))
    }

    /// The names of the server's files in the data directory's directory `dir` ("" for itself), in
    /// their order; whatever else it holds is noted as left out, once per directory.
    fn list(&mut self, dir: &str) -> Result<Vec<String>, Error> {
        let path = self.data.join(dir);
        if !is_own_dir(&path)? {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&path).map_err(|e| failed(&path, &e))? {
            let entry = entry.map_err(|e| failed(&path, &e))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let below = if dir.is_empty() {
                name.to_string()
            } else {
                format!("{dir}/{name}")
            };
            if known(dir, &name) {
                names.push(below);
            } else if !(DIRS.contains(&below.as_str())
                || dir.is_empty() && NO_DATA.contains(&&*name)
                || name.ends_with(".part"))
            {
                let left = format!("{} (no file of the server's)", path_shown(&entry.path()));
                if !self.left.contains(&left) {
                    self.left.push(left);
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Whether the data directory still has the file `name`.
    fn is_there(&self, name: &str) -> Result<bool, Error> {
        let path = self.data.join(name);
        match fs::symlink_metadata(&path) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(failed(&path, &e)),
        }
    }

    /// The data directory's files, in the module's order; `at` is called between its steps. How many
    /// games in progress the copy holds.
    fn data(&mut self, at: &mut dyn FnMut(Step)) -> Result<usize, Error> {
        // What is no data of the server's is noted; the directory's own files follow by name.
        self.list("")?;
        if self.take(KEY_FILE, false)?.is_none() {
            return Err(failed(
                &self.data.join(KEY_FILE),
                &"no such file: no server ever started on this data directory",
            ));
        }
        ServerKey::existing(&self.target.join("data"))?;
        // 1. The saves, before the journals they point into.
        for name in self.list("saves")? {
            self.take(&name, false)?;
        }
        at(Step::Saves);
        // The journals, by their file: each its game, if its name is one's.
        let mut journals: BTreeMap<String, Option<u32>> = BTreeMap::new();
        for dir in ["games", "whole"] {
            for name in self.list(dir)? {
                let Some(bytes) = self.take(&name, true)? else {
                    continue;
                };
                if let Some(first) = First::of(&bytes) {
                    if first.map.is_some() {
                        at(Step::Map);
                    }
                    if !self.map(&first)? && !self.is_there(&name)? {
                        self.leave_out(&name)?;
                        continue;
                    }
                    let known = Formats::KNOWN;
                    let (format, known) = if dir == "games" {
                        (&mut self.formats.battle_journal, known.battle_journal)
                    } else {
                        (&mut self.formats.whole_journal, known.whole_journal)
                    };
                    if first.format > known {
                        self.newer.insert(name.clone(), first.format);
                    } else {
                        *format = first.format.max(*format);
                    }
                }
                let game = journal_game(&name);
                journals.insert(name, game);
            }
        }
        at(Step::Open);
        for name in self.list("saves/games")? {
            let open = format!("whole/{}", name.trim_start_matches("saves/games/"));
            if !self.has(&open) {
                self.kept(&name, at)?;
            }
        }
        let mut open: BTreeSet<u32> = journals.values().copied().flatten().collect();
        at(Step::Journals);
        // 2. What the archive and `void/` hold; then the games in progress by now.
        let archived = [self.list("replays")?, self.list("replays/closed")?].concat();
        let void = self.list("void")?;
        at(Step::Listed);
        for dir in ["games", "whole"] {
            open.extend(self.list(dir)?.iter().filter_map(|name| journal_game(name)));
        }
        at(Step::OpenAgain);
        // 3. The ladders' logs, and the games they name: over.
        let mut rated = BTreeSet::new();
        for name in self.list("ladders")? {
            if let Some(bytes) = self.take(&name, true)? {
                let text = String::from_utf8_lossy(&bytes);
                let version = logs::highest(&text, ladders::LADDER_LOG_FORMAT_VERSION)
                    .map_err(|e| failed(&self.data.join(&name), &e))?;
                self.formats.ladder_log = version.max(self.formats.ladder_log);
                rated.extend(ladders::games_named(&text));
            }
        }
        at(Step::Ladders);
        open.retain(|game| !rated.contains(game));
        let over = |game: &Option<u32>| game.is_some_and(|game| rated.contains(&game));
        for (name, game) in journals.clone() {
            if over(&game) {
                self.leave_out(&name)?;
                journals.remove(&name);
            }
        }
        // 4. The replays, but for the open games', and those of the games the logs name since; each
        // with its map, first: a map without its replay goes at a start, not the reverse.
        let since = [self.list("replays")?, self.list("replays/closed")?].concat();
        let is_open = |name: &str| file_game(name).is_some_and(|game| open.contains(&game));
        let replays: BTreeSet<String> = (archived.into_iter().filter(|name| !is_open(name)))
            .chain(since.into_iter().filter(|name| over(&file_game(name))))
            .filter(|name| name.ends_with(".toml"))
            .collect();
        for name in replays {
            let map = format!("{}.h3m", name.trim_end_matches(".toml"));
            self.take(&map, false)?;
            if self.take(&name, false)?.is_none() {
                self.leave_out(&map)?;
            }
        }
        for name in void.into_iter().filter(|name| !is_open(name)) {
            // A void journal is as its server left it, whole lines or not.
            if let Some(first) = (self.take(&name, false)?).and_then(|bytes| First::of(&bytes)) {
                self.map(&first)?;
            }
        }
        at(Step::Replays);
        // 5. The accounts, which the journals and the ladders' logs name.
        if let Some(bytes) = self.take(PLAYERS, true)? {
            let text = String::from_utf8_lossy(&bytes);
            self.formats.player_log = logs::highest(&text, players::PLAYER_LOG_FORMAT_VERSION)
                .map_err(|e| failed(&self.data.join(PLAYERS), &e))?;
        }
        for name in self.list("lists")? {
            self.take(&name, false)?;
        }
        at(Step::Players);
        // 6. The game ids, beyond every one named above.
        self.take(NEXT_GAME, false)?;
        Ok(journals.len())
    }

    /// Copies the journal `name` kept for its game's saves, and the stored map it names; neither if it
    /// went meanwhile with its last save.
    fn kept(&mut self, name: &str, at: &mut dyn FnMut(Step)) -> Result<(), Error> {
        let Some(bytes) = self.take(name, true)? else {
            return Ok(());
        };
        let Some(first) = First::of(&bytes) else {
            return Ok(());
        };
        if first.map.is_some() {
            at(Step::KeptMap);
        }
        if !self.map(&first)? && !self.is_there(name)? {
            self.leave_out(name)?;
        } else if first.format <= Formats::KNOWN.whole_journal {
            // A newer server's is copied as it is: its saves wait for the build that plays them.
            self.formats.whole_journal = first.format.max(self.formats.whole_journal);
        }
        Ok(())
    }

    /// What the operator is told of the copied journals this build does not know. They are copied
    /// as they are, for the build that does: this one's start would only end their games, and one
    /// such game is no reason to keep no backup of the others.
    fn newer(&self) -> Vec<String> {
        let copied = self.newer.iter().filter(|(name, _)| self.has(name));
        copied
            .map(|(name, format)| {
                format!(
                    "{}: in journal format {format}, a newer server's: copied as it is, but this \
                     build ({}) does not go on with the game, its start ends it",
                    path_shown(&self.data.join(name)),
                    crate::version::build()
                )
            })
            .collect()
    }

    /// Copies the stored map the first line `first` of a journal names, by either of its names
    /// (`whole::host::Key`), if it names one: whether it is in the backup then (a journal that names
    /// none lacks nothing). One that names it as no server up to this one does may mean any: every
    /// stored map is copied, as a start then keeps every one.
    fn map(&mut self, first: &First) -> Result<bool, Error> {
        let Some(named) = &first.map else {
            return Ok(true);
        };
        if let Some(key) = Key::parse(named) {
            let map = format!("maps/{}", key.file());
            return Ok(self.has(&map) || self.take(&map, false)?.is_some());
        }
        for map in self.list("maps")? {
            if !self.has(&map) {
                self.take(&map, false)?;
            }
        }
        Ok(true)
    }

    /// The configuration `config` (its file and its text) as `config/<its name>`, and the files it
    /// names outside the packs: one below its directory in the same place below `config/`, so that
    /// `config/` is a working copy; another in `config/elsewhere/`, the manifest naming where it
    /// was. The configuration's path in the backup.
    fn configuration(
        &mut self,
        (path, text): (&Path, &str),
        config: &Config,
    ) -> Result<String, Error> {
        let name = (path.file_name().and_then(|name| name.to_str()))
            .filter(|name| plain(name))
            .ok_or_else(|| failed(path, &"not a plain name"))?;
        let own = format!("config/{name}");
        let modified = fs::metadata(path).and_then(|meta| modified_ms(&meta));
        self.put(
            own.clone(),
            text.as_bytes(),
            modified.map_err(|e| failed(path, &e))?,
        )?;
        let packs = &config.content.packs;
        let packs = fs::canonicalize(packs).map_err(|e| failed(packs, &e))?;
        let offers = config.offers.iter().map(|offer| &offer.scenario);
        let ladders = config.ladders.iter().flat_map(|ladder| &ladder.scenarios);
        let maps = config.maps.iter().map(|map| &map.file);
        let named: BTreeSet<&PathBuf> = offers.chain(ladders).chain(maps).collect();
        for (i, file) in named.into_iter().enumerate() {
            // The operator's word, a link or not, as the server reads it.
            let real = fs::canonicalize(file).map_err(|e| failed(file, &e))?;
            if real.starts_with(&packs) {
                continue;
            }
            let meta = fs::metadata(&real).map_err(|e| failed(file, &e))?;
            if !meta.is_file() {
                return Err(failed(file, &"not a file"));
            }
            let bytes = fs::read(&real).map_err(|e| failed(file, &e))?;
            let modified = modified_ms(&meta).map_err(|e| failed(file, &e))?;
            if let Some(below) = below(file, parent(path)) {
                self.put(format!("config/{below}"), &bytes, modified)?;
                continue;
            }
            let name = real.file_name().and_then(|name| name.to_str());
            let name = name.filter(|name| plain(name)).unwrap_or("file");
            let elsewhere = format!("config/elsewhere/{}-{name}", i + 1);
            self.put(elsewhere.clone(), &bytes, modified)?;
            if let Some(entry) = self.entries.get_mut(&elsewhere) {
                entry.from = Some(file.display().to_string());
            }
        }
        Ok(own)
    }

    /// Everything copied is on the disk, then the manifest, begun at `taken` with the configuration
    /// in `config`: with it the backup is one.
    fn finish(&mut self, (taken, config): (String, String)) -> Result<(), Error> {
        let manifest = Manifest {
            format: BACKUP_FORMAT_VERSION,
            program: crate::server_name(),
            // This build's version is one (`engine`'s tests).
            engine: engine::identity(env!("CARGO_PKG_VERSION")).unwrap_or_default(),
            protocol: h3_protocol::PROTOCOL_VERSION,
            taken,
            config,
            files: self.entries.len(),
            formats: self.formats,
            entries: self.entries.values().cloned().collect(),
        };
        let text = toml::to_string(&manifest).map_err(|e| Error(format!("the manifest: {e}")))?;
        self.made.sync(&[self.target, parent(self.target)])?;
        let part = format!("{MANIFEST}.part");
        self.made
            .file((self.target, &part), text.as_bytes(), wall_ms())?;
        let (part, whole) = (self.target.join(part), self.target.join(MANIFEST));
        (fs::File::options().write(true).open(&part))
            .and_then(|file| file.sync_all())
            .map_err(|e| failed(&part, &e))?;
        self.made.rename(&part, &whole)?;
        sync_dir(self.target)
    }
}

/// The game of the journal `name` (`games/3.journal`), if its name is one's.
fn journal_game(name: &str) -> Option<u32> {
    let path = Path::new(name);
    path.file_stem()?.to_str()?.parse().ok()
}

/// The game of the archive's or `void/`'s file `name` (`replays/duel-game3-ff.toml`), if its name
/// says one.
fn file_game(name: &str) -> Option<u32> {
    game_of(name.rsplit('/').next()?)
}

/// The path of `file` below the directory `base`, with `/`; `None` if it is not below it by its
/// plain names alone.
fn below(file: &Path, base: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = (file.strip_prefix(base).ok()?.components())
        .map(|part| match part {
            Component::Normal(name) => name.to_str().filter(|name| plain(name)),
            _ => None,
        })
        .collect();
    parts
        .filter(|parts| !parts.is_empty())
        .map(|parts| parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal;

    /// The moments a test's server writes at, in their order: before a copy, after each step of it
    /// (a step a journal, of the two that name a map; `KeptMap` only for one that was kept meanwhile).
    const STEPS: [Step; 11] = [
        Step::Saves,
        Step::Map,
        Step::Map,
        Step::Open,
        Step::KeptMap,
        Step::Journals,
        Step::Listed,
        Step::OpenAgain,
        Step::Ladders,
        Step::Replays,
        Step::Players,
    ];

    const RATED_1: &str = "{\"Rated\":{\"game\":1,\"replay\":\"arena.1-game1-01\",\"accounts\":[\"ann\",\"bob\"],\"outcome\":\"Attacker\",\"forfeit\":false,\"ratings\":[{\"rating\":1662.0,\"deviation\":290.0,\"volatility\":0.06},{\"rating\":1338.0,\"deviation\":290.0,\"volatility\":0.06}]}}\n";

    /// The map of game 5, by its SHA-256, and that of game 4, by its content hash, as a journal of
    /// format 2 names it.
    const MAP: &str = "maps/cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd.h3m";
    const OLD_MAP: &str = "maps/00000000000000ab.h3m";

    fn fresh() -> PathBuf {
        let random = crate::game::os_u64().unwrap();
        let dir = std::env::temp_dir().join(format!("h3-backup-{random:016x}"));
        fs::create_dir(&dir).unwrap();
        fs::canonicalize(dir).unwrap()
    }

    /// Writes `text` to the file `name` below `data`, whole at once, as the server replaces one.
    fn lay(data: &Path, name: &str, text: &str) {
        journal::replace(&data.join(name), text).unwrap();
    }

    fn add(data: &Path, name: &str, line: &str) {
        let mut file = fs::File::options()
            .append(true)
            .open(data.join(name))
            .unwrap();
        io::Write::write_all(&mut file, line.as_bytes()).unwrap();
    }

    fn gone(data: &Path, name: &str) {
        fs::remove_file(data.join(name)).unwrap();
    }

    /// A server's data directory: games 1 (rated) and 2 (of a host's map, closed) are over, 3 (a
    /// match), 4 and 5 (whole ones, each of a host's map) in progress; the next is 6. Game 2 is kept for
    /// a save, game 5 has one.
    fn data() -> PathBuf {
        let data = fresh();
        lay(&data, KEY_FILE, &format!("{}\n", "0f".repeat(32)));
        lay(&data, "lock", "");
        let accounts = "{\"Format\":{\"version\":1,\"by\":\"x\"}}\n{\"Bot\":{\"login\":\"ann\",\"display\":\"Ann\"}}\n{\"Bot\":{\"login\":\"bob\",\"display\":\"Bob\"}}\n";
        lay(&data, PLAYERS, accounts);
        let season = "{\"Season\":{\"season\":1,\"ruleset\":\"0x0000000000000001\"}}\n";
        lay(&data, "ladders/arena.log", &format!("{season}{RATED_1}"));
        lay(&data, "replays/arena.1-game1-01.toml", "one");
        lay(&data, "replays/closed/custom-game2-02.h3m", "map two");
        lay(&data, "replays/closed/custom-game2-02.toml", "two");
        lay(
            &data,
            "games/3.journal",
            "{\"format\":8}\n{\"Started\":{}}\n",
        );
        lay(&data, OLD_MAP, "map four");
        let whole = "{\"format\":2,\"map\":\"0x00000000000000ab\"}\n";
        lay(&data, "whole/4.journal", whole);
        lay(&data, MAP, "map five");
        let whole = format!("{{\"format\":3,\"map\":\"sha256:{}\"}}\n", "cd".repeat(32));
        lay(&data, "whole/5.journal", &whole);
        lay(&data, "saves/games/2.journal", "{\"format\":3}\n");
        lay(&data, "saves/2-0-1.toml", "of two");
        lay(&data, "saves/5-0.toml", "of five");
        lay(&data, NEXT_GAME, "6\n");
        data
    }

    /// Copies `data` while `deeds` happen at the moments `when` (0: before the copy; `n`: after its
    /// `n`th step, or the next there is; beyond: after the copy), not synced: the copy's files by
    /// name, below `data/`.
    fn copied(data: &Path, deeds: &[fn(&Path)], when: &[usize]) -> BTreeMap<String, String> {
        let target = fresh();
        let mut copy = Copy {
            data,
            target: &target,
            made: Made::default(),
            entries: BTreeMap::new(),
            left: Vec::new(),
            formats: Formats::default(),
            newer: BTreeMap::new(),
        };
        let mut to_do = deeds.iter().zip(when).peekable();
        let mut at = |now: usize| {
            while let Some((deed, _)) = to_do.next_if(|(_, at)| **at <= now) {
                deed(data);
            }
        };
        at(0);
        let mut now = 0;
        copy.data(&mut |step| {
            // A journal gone before its turn has no step.
            now += 1 + STEPS[now..].iter().position(|s| *s == step).unwrap();
            at(now);
        })
        .unwrap();
        assert!(copy.left.is_empty(), "{:?}", copy.left);
        assert!(copy.newer.is_empty(), "{:?}", copy.newer);
        // What the manifest will name is there, and nothing else.
        let mut files = BTreeMap::new();
        for (path, entry) in &copy.entries {
            let text = fs::read_to_string(target.join(path)).unwrap();
            assert_eq!(entry.sha256, sha256(text.as_bytes()));
            files.insert(path.strip_prefix("data/").unwrap().to_owned(), text);
        }
        let made = copy.made.made.iter();
        let made = made.filter(|(_, kind)| *kind == super::super::Kind::File);
        assert_eq!(made.count(), files.len());
        assert!(files.contains_key("whole/4.journal") && files.contains_key(OLD_MAP));
        assert!(files.contains_key("saves/2-0-1.toml"));
        assert!(files.contains_key("saves/games/2.journal"));
        assert_eq!(copy.made.undo(), Vec::<String>::new());
        fs::remove_dir(&target).unwrap();
        files
    }

    /// Every way `deeds` fall one after another between a copy's steps, each on a data directory of
    /// its own: `check` sees the copy and when each deed was done.
    fn at_every_moment(deeds: &[fn(&Path)], check: impl Fn(&BTreeMap<String, String>, &str)) {
        let mut when = vec![0; deeds.len()];
        let mut ways = 0;
        loop {
            let data = data();
            let files = copied(&data, deeds, &when);
            check(&files, &format!("{when:?}: {files:#?}"));
            fs::remove_dir_all(&data).unwrap();
            ways += 1;
            // The next way: the moments never go back.
            let Some(last) = when.iter().rposition(|at| *at <= STEPS.len()) else {
                break;
            };
            let next = when[last] + 1;
            when[last..].fill(next);
        }
        assert!(ways >= 45, "{ways}");
    }

    const REPLAY_3: &str = "replays/arena.1-game3-03.toml";
    const REPLAY_5: &str = "replays/closed/custom-game5-05.toml";
    const REPLAY_6: &str = "replays/arena.1-game6-06.toml";

    #[test]
    fn a_match_that_ends_meanwhile_is_copied_once() {
        let deeds: [fn(&Path); 3] = [
            |data| lay(data, REPLAY_3, "three"),
            |data| {
                add(
                    data,
                    "ladders/arena.log",
                    &RATED_1.replace("game\":1", "game\":3"),
                )
            },
            |data| gone(data, "games/3.journal"),
        ];
        at_every_moment(&deeds, |files, way| {
            let line = files["ladders/arena.log"].contains("\"game\":3");
            let journal = files.contains_key("games/3.journal");
            let replay = files.contains_key(REPLAY_3);
            assert!(journal != replay && replay == line, "{way}");
            assert!(files.contains_key("replays/arena.1-game1-01.toml"), "{way}");
        });
    }

    #[test]
    fn a_whole_game_that_ends_meanwhile_is_copied_once_with_its_map() {
        let deeds: [fn(&Path); 4] = [
            |data| lay(data, "replays/closed/custom-game5-05.h3m", "map five"),
            |data| lay(data, REPLAY_5, "five"),
            |data| gone(data, "whole/5.journal"),
            |data| gone(data, MAP),
        ];
        at_every_moment(&deeds, |files, way| {
            let journal = files.contains_key("whole/5.journal");
            let replay = files.contains_key(REPLAY_5);
            assert!(journal != replay, "{way}");
            assert_eq!(files.contains_key(MAP), journal, "{way}");
            let beside = files.contains_key("replays/closed/custom-game5-05.h3m");
            assert_eq!(beside, replay, "{way}");
        });
    }

    #[test]
    fn a_game_kept_for_its_saves_meanwhile_is_copied_once_with_its_map() {
        // Decided, its replay closed, its journal kept (E24 M8, the second look).
        let deeds: [fn(&Path); 2] = [
            |data| lay(data, REPLAY_5, "five"),
            |data| {
                let kept = data.join("saves/games/5.journal");
                fs::rename(data.join("whole/5.journal"), kept).unwrap();
            },
        ];
        at_every_moment(&deeds, |files, way| {
            let open = files.contains_key("whole/5.journal");
            let kept = files.contains_key("saves/games/5.journal");
            assert!(open != kept, "{way}");
            assert_eq!(files.contains_key(REPLAY_5), kept, "{way}");
            assert!(files.contains_key(MAP), "{way}");
            assert!(files.contains_key("saves/5-0.toml"), "{way}");
        });
    }

    #[test]
    fn a_stopped_game_that_goes_with_its_last_save_meanwhile_takes_its_map_along() {
        let deeds: [fn(&Path); 4] = [
            |data| {
                let kept = data.join("saves/games/5.journal");
                fs::rename(data.join("whole/5.journal"), kept).unwrap();
            },
            |data| gone(data, "saves/5-0.toml"),
            |data| gone(data, "saves/games/5.journal"),
            |data| gone(data, MAP),
        ];
        at_every_moment(&deeds, |files, way| {
            let open = files.contains_key("whole/5.journal");
            let kept = files.contains_key("saves/games/5.journal");
            assert!(!(open && kept), "{way}");
            assert_eq!(files.contains_key(MAP), open || kept, "{way}");
        });
    }

    #[test]
    fn a_match_that_begins_and_ends_meanwhile_is_copied_once_or_not_at_all() {
        let deeds: [fn(&Path); 4] = [
            |data| {
                lay(data, NEXT_GAME, "7\n");
                lay(data, "games/6.journal", "{\"format\":8}\n");
            },
            |data| lay(data, REPLAY_6, "six"),
            |data| {
                add(
                    data,
                    "ladders/arena.log",
                    &RATED_1.replace("game\":1", "game\":6"),
                )
            },
            |data| gone(data, "games/6.journal"),
        ];
        at_every_moment(&deeds, |files, way| {
            let line = files["ladders/arena.log"].contains("\"game\":6");
            let journal = files.contains_key("games/6.journal");
            let replay = files.contains_key(REPLAY_6);
            assert!(replay == line && !(journal && replay), "{way}");
            // No id is ever handed out again that the copy names.
            if journal || replay {
                assert_eq!(files[NEXT_GAME], "7\n", "{way}");
            }
        });
    }

    #[test]
    fn a_game_void_meanwhile_is_copied_once_with_its_map() {
        let deeds: [fn(&Path); 2] = [
            |data| lay(data, "void/custom-game5-07.toml", "# void: as played\n"),
            |data| {
                fs::rename(data.join("whole/5.journal"), data.join("void/5-08.journal")).unwrap();
            },
        ];
        at_every_moment(&deeds, |files, way| {
            let journal = files.contains_key("whole/5.journal");
            let void = files.contains_key("void/5-08.journal");
            let played = files.contains_key("void/custom-game5-07.toml");
            assert!(journal != void && void == played, "{way}");
            assert!(files.contains_key(MAP), "{way}");
        });
    }

    #[test]
    fn a_replay_the_archive_drops_meanwhile_goes_with_its_map() {
        let deeds: [fn(&Path); 2] = [
            |data| gone(data, "replays/closed/custom-game2-02.toml"),
            |data| gone(data, "replays/closed/custom-game2-02.h3m"),
        ];
        at_every_moment(&deeds, |files, way| {
            let replay = files.contains_key("replays/closed/custom-game2-02.toml");
            let map = files.contains_key("replays/closed/custom-game2-02.h3m");
            // A map alone goes at the next start's load; a replay keeps its map.
            assert_eq!(replay, map, "{way}");
        });
    }

    #[test]
    fn a_replay_whose_map_the_archive_drops_meanwhile_is_copied() {
        // Another game's map takes the archive past `replay_maps_bytes`: the oldest goes alone,
        // and its replay stays.
        let deeds: [fn(&Path); 3] = [
            |data| lay(data, "replays/closed/custom-game5-05.h3m", "map five"),
            |data| lay(data, REPLAY_5, "five"),
            |data| gone(data, "replays/closed/custom-game2-02.h3m"),
        ];
        at_every_moment(&deeds, |files, way| {
            let replay = "replays/closed/custom-game2-02.toml";
            assert!(files.contains_key(replay), "{way}");
        });
    }

    #[test]
    fn an_account_a_line_names_is_copied() {
        let deeds: [fn(&Path); 2] = [
            |data| {
                add(
                    data,
                    PLAYERS,
                    "{\"Bot\":{\"login\":\"carl\",\"display\":\"Carl\"}}\n",
                )
            },
            |data| {
                lay(data, NEXT_GAME, "7\n");
                add(
                    data,
                    "ladders/arena.log",
                    "{\"NoShow\":{\"game\":6,\"replay\":\"r\",\"accounts\":[\"ann\",\"carl\"]}}\n",
                )
            },
        ];
        at_every_moment(&deeds, |files, way| {
            let line = files["ladders/arena.log"].contains("carl");
            assert!(files[PLAYERS].contains("carl") || !line, "{way}");
        });
    }

    #[test]
    fn a_map_named_as_only_a_newer_server_names_one_is_copied_with_all_others() {
        let data = data();
        lay(&data, "maps/ee.h3m", "a newer server's");
        assert!(!copied(&data, &[], &[]).contains_key("maps/ee.h3m"));
        let void = "{\"format\":9,\"map\":\"blake3:ee\"}\n";
        lay(&data, "void/2-0b.journal", void);
        let files = copied(&data, &[], &[]);
        for map in [MAP, OLD_MAP, "maps/ee.h3m"] {
            assert!(files.contains_key(map), "{map}");
        }
        fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn a_line_being_written_is_left_to_the_next_backup() {
        let data = data();
        let journal = fs::read_to_string(data.join("games/3.journal")).unwrap();
        let accounts = fs::read_to_string(data.join(PLAYERS)).unwrap();
        add(&data, "games/3.journal", "{\"Comm");
        add(&data, PLAYERS, "{\"Registered\":{\"lo");
        add(&data, "ladders/arena.log", "{\"Rated\":{\"game\":3,");
        // A journal whose first line is not whole is no game yet.
        lay(&data, "games/6.journal", "{\"format\":8,");
        lay(&data, "next-game.part", "7");
        let files = copied(&data, &[], &[]);
        assert_eq!(files["games/3.journal"], journal);
        assert_eq!(files[PLAYERS], accounts);
        assert!(files["ladders/arena.log"].ends_with(RATED_1));
        assert!(!files.contains_key("games/6.journal"));
        fs::remove_dir_all(&data).unwrap();
    }
}
