//! A host's own map (E24 M8 T2c1; ADR-0018 points 11 and 12 as amended at E24 M8 T2, from the map
//! client lane's draft `docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`): the
//! bytes of a map file the game's host provides, accepted under one of the server's
//! `[[host_rules]]` and kept with the game.
//!
//! - **Untrusted, refused whole.** [`accept`] takes the bytes within the server's bounds
//!   (`[limits] host_map_file_bytes`, `host_map_bytes`, below `h3_map::Limits`), parses them,
//!   imports them under the rules the host named, starts their game and builds their pictures, as
//!   an offer's map ([`MapOffer::build`]). Any refusal ([`Refused`]) is the whole answer: it
//!   touches no file, no journal and no lobby.
//! - **Kept by content hash.** An accepted map is written to `<data>/maps/<hash>.h3m` ([`store`])
//!   by its game's thread, before the game's journal, so a refused creation stores nothing; the
//!   journal names it by that hash and its rules (`GameStart::map`, the whole journal's format 2)
//!   and a restart, a resume and the end's verification read it there ([`stored`]): a file that is
//!   missing or whose content hash differs voids the game. Games of one map share its file.
//! - **Never ranked**: a whole game has no ranked path (E28's); the rules are no ladder's.
//!
//! - **Kept while named** (E24 M8 T2c3a, [`Store`]): a stored map stays while a whole game's
//!   journal names it, a live one (`<data>/whole/`) or a void one (`<data>/void/`, the operator's);
//!   the last game's end, abandon or failed creation removes it, and so does the start for a file no
//!   journal names (a crash between its store and its journal, or between its game's end and its
//!   removal). A custom map's archived replay keeps a copy of its own beside it ([`Store::beside`]:
//!   `<id>.h3m` beside `<id>.toml`), dropped with the replay (`crate::archive`); a shipped map's
//!   never ([`crate::shipped`]): the replay names it, a client has it.
//!
//! *Provisional* (E24 M8 T2c1, T2c3a): the store's layout and names, the copy beside a replay (a
//! hard link where the file system allows). A client reaches [`accept`] by its upload over the
//! wire (E24 M8 T2c2a, `crate::upload`).

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use h3_game::{GameRuleset, GameSetup};
use h3_protocol::map::game::host_rules;
use h3_sim::adventure::replay::{MapRef, map_content_hash};

use super::begin::Choices;
use super::{Failed, MapOffer, pinned};
use crate::shipped::Shipped;
use crate::{Error, config, journal};

/// One `[[host_rules]]` compiled at start: its ruleset, so that a host's map is imported without
/// compiling the packs again, and what the lobby shows of it.
#[derive(Debug)]
pub(crate) struct HostRules {
    /// As configured.
    pub config: config::HostRules,
    /// Its ruleset, compiled through its setup (its profile, ranking and options).
    rules: GameRuleset,
    /// What the lobby lists of it (E24 M8 T2c2b): its id, its ruleset's identity, its games'
    /// difficulty, computer and clock.
    pub info: h3_protocol::wire::game::HostRules,
}

impl HostRules {
    /// Compiles `config`'s ruleset on the packs in `packs`: a `CompileError` refuses the start.
    pub(crate) fn load(config: &config::HostRules, packs: &Path) -> Result<Self, Error> {
        let offer = config.offer(PathBuf::new(), 0);
        let rules = h3_files::adventure::load_rules_setup(packs, &config.packs, &offer.setup())
            .map_err(|e| Error(format!("host_rules `{}`: {e}", config.id)))?;
        super::pinned_seeds("host_rules", &config.id, config.seeds);
        let info = host_rules(
            &config.id,
            (&rules, config.difficulty),
            (super::computer(config.computer), &offer.clock()),
        );
        Ok(Self {
            config: config.clone(),
            rules,
            info,
        })
    }

    /// The offer the map file `bytes` makes under these rules, read within `limits`, as stored in
    /// the data directory `data` under its content hash.
    fn offer(
        &self,
        bytes: &[u8],
        limits: &h3_map::Limits,
        data: &Path,
    ) -> Result<MapOffer, Failed> {
        let (config, map) = self.named(bytes, data);
        MapOffer::build(&config, self.rules.clone(), bytes, map, limits)
    }

    /// [`HostRules::offer`] as a game in setup begins it (E24 M8 T7b2a): at its difficulty and its
    /// turn's duration, its players as its records choose them, once the file is the map it
    /// showed.
    fn begun(
        &self,
        bytes: &[u8],
        choices: &Choices,
        limits: &h3_map::Limits,
        data: &Path,
    ) -> Result<MapOffer, Failed> {
        let (config, map) = self.named(bytes, data);
        let config = config::MapOffer {
            difficulty: choices.difficulty,
            turn_minutes: choices.turn_minutes(),
            ..config
        };
        let seat = |raw: &h3_map::RawMap, setup: &mut GameSetup| choices.seat(raw, setup);
        MapOffer::seated(&config, self.rules.clone(), (bytes, map), limits, seat)
    }

    /// The `[[map]]` and the reference of the map file `bytes` under these rules, stored in the
    /// data directory `data` under its content hash.
    fn named(&self, bytes: &[u8], data: &Path) -> (config::MapOffer, MapRef) {
        let hash = map_content_hash(bytes);
        let map = MapRef {
            path: name(hash),
            content_hash: hash,
            import_version: h3_map::MAP_IMPORT_VERSION,
        };
        (self.config.offer(file(data, hash), hash), map)
    }
}

/// Why a host's map is refused (E24 M8 T2c1; ADR-0018 point 11): the whole upload, with no file,
/// no journal and no game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The server has no `[[host_rules]]` of that id (none at all: it takes no host's map).
    NoSuchRules,
    /// The file is larger than `[limits] host_map_file_bytes`, or it inflates beyond
    /// `host_map_bytes`.
    TooLarge,
    /// The file does not read: not a map file the game writes, or past one of `h3_map::Limits`'
    /// counts.
    Unreadable(String),
    /// The map does not import under the rules (a feature the engine lacks, a content the rules
    /// do not have).
    Unimportable(String),
    /// Its game does not start (a begun one's with its setup's choices), or its pictures do not
    /// build.
    CannotStart(String),
    /// It is not the map its game in setup showed (E24 M8 T7b2a): another file than the host's
    /// summary of its selection says.
    OtherMap,
}

impl From<Failed> for Refused {
    fn from(failed: Failed) -> Self {
        match failed {
            Failed::Read(
                h3_map::ReadError::FileTooLarge { .. } | h3_map::ReadError::MapTooLarge { .. },
            ) => Self::TooLarge,
            Failed::Read(e) => Self::Unreadable(e.to_string()),
            Failed::Import(why) => Self::Unimportable(why),
            Failed::Start(why) | Failed::Pictures(why) => Self::CannotStart(why),
            Failed::OtherMap => Self::OtherMap,
        }
    }
}

/// A host's map accepted: the offer its game is created from and the bytes its game's thread
/// stores before its journal.
#[derive(Debug, Clone)]
pub(crate) struct HostMap {
    /// The offer: the rules' id, the map's own name, its reference (`<hash>.h3m`, its content
    /// hash and the import's version).
    pub offer: Arc<MapOffer>,
    /// The file's bytes.
    pub bytes: Arc<[u8]>,
}

/// Accepts the map file `bytes` a host provides under the `[[host_rules]]` it named (`named`,
/// among `rules`), within `limits`, for a game kept in the data directory `data`; or why not.
/// Nothing is written: the game's thread stores it ([`store`]).
pub(crate) fn accept(
    rules: &[Arc<HostRules>],
    named: &str,
    bytes: Vec<u8>,
    (limits, data): (&config::Limits, &Path),
) -> Result<HostMap, Refused> {
    let offer = found(rules, named)?.offer(&bytes, &limits.host_map(), data)?;
    Ok(HostMap {
        offer: Arc::new(offer),
        bytes: bytes.into(),
    })
}

/// The `[[host_rules]]` `named` among `rules`.
fn found<'r>(rules: &'r [Arc<HostRules>], named: &str) -> Result<&'r HostRules, Refused> {
    let found = rules.iter().find(|r| r.config.id == named);
    found.map(|r| &**r).ok_or(Refused::NoSuchRules)
}

/// [`accept`] for a game in setup's Begin (E24 M8 T7b2a; design-m8 §8.43): the file `bytes` of its
/// host's selection, accepted if it is the map the guests saw ([`Refused::OtherMap`]) and its game
/// starts with the setup's `choices`. The offer is that game's alone: its setup, difficulty and
/// clock the choices'.
pub(crate) fn begin(
    rules: &[Arc<HostRules>],
    named: &str,
    (bytes, choices): (Vec<u8>, &Choices),
    (limits, data): (&config::Limits, &Path),
) -> Result<HostMap, Refused> {
    let offer = found(rules, named)?.begun(&bytes, choices, &limits.host_map(), data)?;
    Ok(HostMap {
        offer: Arc::new(offer),
        bytes: bytes.into(),
    })
}

/// The stored maps' directory in the data directory `data`.
pub(crate) fn dir(data: &Path) -> PathBuf {
    data.join("maps")
}

/// The stored map's file name for the content hash `hash`: 16 hex digits.
fn name(hash: u64) -> String {
    format!("{hash:016x}.h3m")
}

/// The stored map's file for the content hash `hash` in the data directory `data`.
pub(crate) fn file(data: &Path, hash: u64) -> PathBuf {
    dir(data).join(name(hash))
}

/// Stores an accepted map's file `bytes`, whose content hash is `hash`, in the data directory
/// `data` (its directory owner-only), whole or not at all ([`journal::replace_bytes`]); a file of
/// the same content already there (another game's of the same map) is kept.
fn store(data: &Path, hash: u64, bytes: &[u8]) -> io::Result<()> {
    let path = file(data, hash);
    if fs::read(&path).is_ok_and(|kept| kept == bytes) {
        return Ok(());
    }
    journal::create_dir(&dir(data))?;
    journal::replace_bytes(&path, bytes)
}

/// The offer of the stored map whose content hash `hash` a journal names, under its
/// `[[host_rules]]` `named` (among `rules`), from the data directory `data` (E24 M8 T2c1): why the
/// journal is void otherwise (no such rules now, the file missing, its content hash another, or
/// it no longer makes a game). Read within `h3_map::Limits`, not the server's bounds for an
/// upload: a lower bound set since does not void a game it accepted.
pub(crate) fn stored(
    rules: &[Arc<HostRules>],
    (named, hash): (&str, &str),
    data: &Path,
) -> Result<MapOffer, String> {
    let found = (rules.iter().find(|r| r.config.id == named))
        .ok_or_else(|| format!("the server has no host rules `{named}` now"))?;
    let pinned_hash = parse_hash(hash)
        .ok_or_else(|| String::from("the journal's map hash is not `0x` and 16 hex digits"))?;
    let config = found.config.offer(file(data, pinned_hash), pinned_hash);
    // Its reference names the file as the store does (`<hash>.h3m`).
    let (bytes, map) = pinned(&config).map_err(|e| format!("the stored map: {e}"))?;
    let limits = h3_map::Limits::default();
    MapOffer::build(&config, found.rules.clone(), &bytes, map, &limits)
        .map_err(|e| format!("the stored map: {e}"))
}

/// A map's content hash as the journals and the shipped maps' table write it: `0x` and 16 hex
/// digits.
pub(crate) fn parse_hash(text: &str) -> Option<u64> {
    (text.strip_prefix("0x"))
        .filter(|hex| hex.len() == 16 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
}

/// The stored maps of a data directory and what keeps them (E24 M8 T2c3a; the module's "Kept while
/// named"). Its lock makes a map's store and the creation of the journal that names it one step
/// against a removal's look at the journals: a game of the same map created meanwhile never loses
/// its file.
#[derive(Debug)]
pub(crate) struct Store {
    /// The data directory.
    data: PathBuf,
    /// The shipped maps: never copied beside a replay, never served (E24 M8 T2c3b).
    shipped: Shipped,
    /// The server's bound on a host's map file (`[limits] host_map_file_bytes`): a map past it is
    /// not served (E24 M8 T2c3b; one stored under a larger bound before a restart).
    file_bytes: usize,
    /// Held across a store and its journal's creation, and across a removal.
    lock: Mutex<()>,
}

impl Store {
    /// The store of the data directory `data`, `shipped` the maps never kept beside a replay nor
    /// served, `file_bytes` the bound on a host's map file a served one keeps within.
    pub(crate) fn new(data: &Path, shipped: Shipped, file_bytes: usize) -> Self {
        Self {
            data: data.to_path_buf(),
            shipped,
            file_bytes,
            lock: Mutex::new(()),
        }
    }

    /// Whether a seat or the archive is sent the map file `hash` of `len` bytes (E24 M8 T2c3b): a
    /// custom map within the server's bound on a host's map (whose `MapFile` frame the
    /// configuration keeps within a slow client's queue); never a shipped map, which a client
    /// resolves from its installation by the replay's `[map]` hash.
    pub(crate) fn serves(&self, hash: u64, len: usize) -> bool {
        !self.shipped.contains(hash) && len <= self.file_bytes
    }

    /// Whether a map file of `len` bytes is within the bound a served one keeps (E24 M8 T2c3b):
    /// asked before a file is read.
    pub(crate) fn within(&self, len: u64) -> bool {
        u64::try_from(self.file_bytes).is_ok_and(|bound| len <= bound)
    }

    /// The lock, poisoned or not (a removal's state is the files').
    fn held(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stores an accepted map's file `bytes`, whose content hash is `hash` ([`store`]), then makes
    /// the journal that names it (`journal`), as one step. Why not, the map's error or the
    /// journal's; a journal not made leaves the file only to the journals that name it already.
    pub(crate) fn keep<T>(
        &self,
        (hash, bytes): (u64, &[u8]),
        journal: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let _held = self.held();
        store(&self.data, hash, bytes).map_err(|e| format!("its map: {e}"))?;
        let made = journal();
        if made.is_err() {
            self.unless_named(hash);
        }
        made
    }

    /// A copy of the stored map `hash` at `path`, beside its game's archived replay, unless it is
    /// a shipped map (then nothing, `false`): a hard link where the file system allows, a copy
    /// otherwise. Before the replay's write, which keeps it: one a crash left without its replay
    /// goes at the archive's next load.
    pub(crate) fn beside(&self, hash: u64, path: &Path) -> io::Result<bool> {
        if self.shipped.contains(hash) {
            return Ok(false);
        }
        let from = file(&self.data, hash);
        journal::create_dir(path.parent().unwrap_or_else(|| Path::new(".")))?;
        if fs::hard_link(&from, path).is_err() {
            fs::copy(&from, path)?;
        }
        Ok(true)
    }

    /// The journal of a game of the stored map `hash` left `<data>/whole/` without a void journal
    /// (its game archived, abandoned before it started, or never created): the file goes unless
    /// another journal names it.
    pub(crate) fn release(&self, hash: u64) {
        let _held = self.held();
        self.unless_named(hash);
    }

    /// At start, once the journals were restored: every stored map no journal names goes.
    pub(crate) fn sweep(&self) {
        let _held = self.held();
        let Ok(listing) = fs::read_dir(dir(&self.data)) else {
            return;
        };
        let named = named(&self.data);
        for path in listing.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
            let hash = (path.extension().is_some_and(|e| e == "h3m"))
                .then(|| path.file_stem()?.to_str())
                .flatten()
                .and_then(|stem| parse_hash(&format!("0x{stem}")));
            if hash.is_some_and(|hash| !named.contains(&hash)) {
                removed(&path);
            }
        }
    }

    /// Removes the stored map `hash` if no journal names it (the lock held).
    fn unless_named(&self, hash: u64) {
        if !named(&self.data).contains(&hash) {
            removed(&file(&self.data, hash));
        }
    }
}

/// The content hashes of the stored maps the journals of the data directory `data` name: the
/// whole games' (`<data>/whole/`) and the void ones (`<data>/void/`, a battle's naming none).
fn named(data: &Path) -> BTreeSet<u64> {
    let dirs = [journal::whole::dir(data), data.join("void")];
    let journals = (dirs.iter().filter_map(|dir| fs::read_dir(dir).ok()))
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "journal"));
    journals
        .filter_map(|path| journal::whole::named_map(&path))
        .collect()
}

/// Removes the file at `path`; one already gone is no error.
fn removed(path: &Path) {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            eprintln!("h3-server: stored map {}: {e}", path.display());
        }
        _ => {}
    }
}
