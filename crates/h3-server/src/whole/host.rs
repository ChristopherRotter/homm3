//! A host's own map (E24 M8 T2c1; ADR-0018 points 11 and 12 as amended at E24 M8 T2, from the map
//! client lane's draft `docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`): the
//! bytes of a map file the game's host provides, accepted under one of the server's
//! `[[host_rules]]` and kept with the game.
//!
//! - **Untrusted, refused whole.** [`accept`] takes the bytes within the server's bounds
//!   (`[limits] host_map_file_bytes`, `host_map_bytes`, below `h3_map::Limits`), parses them,
//!   imports them under the rules the host named, starts their game and builds their pictures, as
//!   an offer's map. Any refusal ([`Refused`]) is the whole answer: it touches no file, no journal
//!   and no lobby. A map of more heroes or towns than a game may have is refused before its import
//!   ([`crowded`]; E24 M8 T9): the import's cost grows with their product.
//! - **Judged as played** (E24 M8 T9): whether a map's game starts can hang on its seed, its
//!   computers' colours and its players' picks (a free hero for each random one), so the game's
//!   seeds are drawn here and the game that must start is the one its players then get.
//! - **Kept by its digest.** An accepted map is written to `<data>/maps/<sha256>.h3m` ([`store`])
//!   by its game's thread, before the game's journal, so a refused creation stores nothing; the
//!   journal names it by that digest and its rules (`GameStart::map`, the whole journal's format 3;
//!   [`Key`]) and a restart, a resume and the end's verification read it there ([`stored`]): a file
//!   that is missing or not the one its name says voids the game. Games of one map share its file.
//!   Before E24 M8 T9 (format 2) the content hash named it, which a client can collide: such a
//!   journal's file is still read under its old name, and no upload writes there any more.
//! - **Never ranked**: a whole game has no ranked path (E28's); the rules are no ladder's.
//!
//! - **Kept while named** (E24 M8 T2c3a, [`Store`]): a stored map stays while a whole game's
//!   journal names it, a live one (`<data>/whole/`), one kept for its saves
//!   (`<data>/saves/games/`) or a void one (`<data>/void/`, the operator's);
//!   the last game's end, abandon or failed creation removes it, and so does the start for a file no
//!   journal names (a crash between its store and its journal, or between its game's end and its
//!   removal). A journal or a directory that does not read keeps every file (E24 M8 T9): only what
//!   is known to be unnamed goes. A custom map's archived replay keeps a copy of its own beside it
//!   ([`Store::beside`]: `<id>.h3m` beside `<id>.toml`), dropped with the replay or past the
//!   archive's bytes (`crate::archive`); a shipped map's never ([`crate::shipped`]): the replay
//!   names it, a client has it.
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

pub(crate) use self::key::{Key, parse_hash};
use super::begin::Choices;
use super::{Failed, MapOffer};
use crate::shipped::Shipped;
use crate::{Error, config, journal};

mod key;

/// The most towns a host's map may place (E24 M8 T9, *provisional*): the original's games hold 48.
const TOWNS: usize = 256;

/// One `[[host_rules]]` compiled at start: its ruleset, so that a host's map is imported without
/// compiling the packs again, and what the lobby shows of it.
#[derive(Debug)]
pub(crate) struct HostRules {
    /// As configured.
    pub config: config::HostRules,
    /// Its ruleset, compiled through its setup (its profile, ranking and options).
    pub(super) rules: GameRuleset,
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
        let info = host_rules(
            &config.id,
            (&rules, config.difficulty),
            (
                super::computer(config.computer),
                &offer.clock(),
                config.saves,
            ),
        );
        Ok(Self {
            config: config.clone(),
            rules,
            info,
        })
    }

    /// The offer the map file `bytes` makes under these rules, read within `limits`, as stored in
    /// the data directory `data`: the players `computers` the server's computer's, every other a
    /// seat, its game's seeds drawn and that game started ([`judged`]).
    fn offer(
        &self,
        (bytes, computers): (&[u8], &[u8]),
        limits: &h3_map::Limits,
        data: &Path,
    ) -> Result<MapOffer, Failed> {
        let (config, map) = self.named(bytes, data);
        let seat = |raw: &h3_map::RawMap, setup: &mut GameSetup| {
            super::every_seat(raw, setup)?;
            super::give_computer(setup, computers);
            Ok(())
        };
        let raw = self.read(bytes, limits)?;
        judged(MapOffer::seated(
            &config,
            self.rules.clone(),
            (&raw, map),
            seat,
        )?)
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
        let raw = self.read(bytes, limits)?;
        judged(MapOffer::seated(
            &config,
            self.rules.clone(),
            (&raw, map),
            seat,
        )?)
    }

    /// The offer of the stored map file `bytes` for a journal's game: every player a seat, no game
    /// started (E24 M8 T9), as the journal's own setup over it is the game's
    /// (`whole::Prepared::restored`) and its re-run starts it. Read within `h3_map::Limits`, not
    /// the server's bounds for an upload: a lower bound set since does not void a game it accepted.
    fn stored(&self, bytes: &[u8], data: &Path) -> Result<MapOffer, Failed> {
        let (config, map) = self.named(bytes, data);
        let raw = h3_map::read(bytes, &h3_map::Limits::default()).map_err(Failed::Read)?;
        let rules = self.rules.clone();
        MapOffer::seated(&config, rules, (&raw, map), super::every_seat)
    }

    /// The raw map of an uploaded file `bytes` within `limits`, not [`crowded`].
    fn read(&self, bytes: &[u8], limits: &h3_map::Limits) -> Result<h3_map::RawMap, Failed> {
        let raw = h3_map::read(bytes, limits).map_err(Failed::Read)?;
        match crowded(&raw, self.rules.core().hero_types().len()) {
            Some(why) => Err(Failed::Start(why)),
            None => Ok(raw),
        }
    }

    /// The `[[map]]` and the reference of the map file `bytes` under these rules, as stored in the
    /// data directory `data`; a replay names it by its content hash, as every map.
    fn named(&self, bytes: &[u8], data: &Path) -> (config::MapOffer, MapRef) {
        let hash = map_content_hash(bytes);
        let map = MapRef {
            path: format!("{hash:016x}.h3m"),
            content_hash: hash,
            import_version: h3_map::MAP_IMPORT_VERSION,
        };
        (self.config.offer(file(data, Key::of(bytes)), hash), map)
    }
}

/// `offer` with its one game's seeds (the operator's, else drawn from the OS), whose game starts
/// at them (E24 M8 T9): the game its creation then hosts (`whole::Prepared::new` takes them).
fn judged(offer: MapOffer) -> Result<MapOffer, Failed> {
    let drawn = || Ok::<_, Error>((crate::game::os_u64()?, crate::game::os_u64()?));
    let seeds = (offer.seeds.map_or_else(drawn, Ok)).map_err(|e| Failed::Start(e.0))?;
    let offer = MapOffer {
        seeds: Some(seeds),
        ..offer
    };
    offer.starts(seeds.0)
}

/// Why `raw` places more than a game may have (E24 M8 T9, before its import, whose cost grows with
/// its heroes times its towns), if it does: heroes and prisoners past the ruleset's `heroes` hero
/// types, each of which a game has once at most, or towns past [`TOWNS`].
fn crowded(raw: &h3_map::RawMap, heroes: usize) -> Option<String> {
    use h3_map::writer::{PRISON_OBJECT, RANDOM_HERO_OBJECT, RANDOM_TOWN_OBJECT, TOWN_OBJECT};
    /// The class of a placed hero of a given type.
    const HERO_OBJECT: u32 = 34;
    let placed = |classes: &[u32]| {
        let class = |object: &h3_map::model::Object| {
            let template = usize::try_from(object.template).ok();
            template.and_then(|t| raw.templates.get(t)).map(|t| t.class)
        };
        let classes = |object: &&h3_map::model::Object| {
            class(object).is_some_and(|class| classes.contains(&class))
        };
        raw.objects.iter().filter(classes).count()
    };
    let found = placed(&[HERO_OBJECT, RANDOM_HERO_OBJECT, PRISON_OBJECT]);
    let towns = placed(&[TOWN_OBJECT, RANDOM_TOWN_OBJECT]);
    if found > heroes {
        return Some(format!(
            "its {found} heroes are more than the {heroes} hero types"
        ));
    }
    (towns > TOWNS).then(|| format!("its {towns} towns are more than {TOWNS}"))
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
    /// hash and the import's version), its one game's seeds.
    pub offer: Arc<MapOffer>,
    /// What the store names its file by.
    pub key: Key,
    /// The file's bytes.
    pub bytes: Arc<[u8]>,
}

impl HostMap {
    /// The map file `bytes` accepted as `offer`.
    fn of(offer: MapOffer, bytes: Vec<u8>) -> Self {
        Self {
            offer: Arc::new(offer),
            key: Key::of(&bytes),
            bytes: bytes.into(),
        }
    }
}

/// Accepts the map file `bytes` a host provides under the `[[host_rules]]` it named (`named`,
/// among `rules`), within `limits`, for a game kept in the data directory `data` whose players
/// `computers` are the server's computer's; or why not. Nothing is written: the game's thread
/// stores it ([`store`]).
pub(crate) fn accept(
    rules: &[Arc<HostRules>],
    named: &str,
    (bytes, computers): (Vec<u8>, &[u8]),
    (limits, data): (&config::Limits, &Path),
) -> Result<HostMap, Refused> {
    let offer = found(rules, named)?.offer((&bytes, computers), &limits.host_map(), data)?;
    Ok(HostMap::of(offer, bytes))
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
    Ok(HostMap::of(offer, bytes))
}

/// The stored maps' directory in the data directory `data`.
pub(crate) fn dir(data: &Path) -> PathBuf {
    data.join("maps")
}

/// The stored map's file of the key `key` in the data directory `data`.
pub(crate) fn file(data: &Path, key: Key) -> PathBuf {
    dir(data).join(key.file())
}

/// The stored map's file of `key` in the data directory `data`, if it is the one the key names;
/// none if it is missing or another.
pub(crate) fn kept(data: &Path, key: Key) -> Option<Vec<u8>> {
    let bytes = fs::read(file(data, key)).ok();
    bytes.filter(|bytes| key.names(bytes))
}

/// Stores an accepted map's file `bytes`, whose key is `key`, in the data directory `data` (its
/// directory owner-only, its own entry synced when it is new), whole or not at all
/// ([`journal::replace_bytes`]); the same file already there (another game's of the same map) is
/// kept, a damaged one replaced.
fn store(data: &Path, key: Key, bytes: &[u8]) -> io::Result<()> {
    let path = file(data, key);
    if fs::read(&path).is_ok_and(|kept| kept == bytes) {
        return Ok(());
    }
    journal::create_dir_synced(&dir(data))?;
    journal::replace_bytes(&path, bytes)
}

/// The offer of the stored map a journal names by `key` (its text), under its `[[host_rules]]`
/// `named` (among `rules`), from the data directory `data` (E24 M8 T2c1): why the journal is void
/// otherwise (no such rules now, the file missing or another, or it no longer imports).
pub(crate) fn stored(
    rules: &[Arc<HostRules>],
    (named, key): (&str, &str),
    data: &Path,
) -> Result<MapOffer, String> {
    let found = (rules.iter().find(|r| r.config.id == named))
        .ok_or_else(|| format!("the server has no host rules `{named}` now"))?;
    let key = Key::parse(key).ok_or_else(|| String::from("the journal's map is no stored map"))?;
    let bytes = kept(data, key)
        .ok_or_else(|| String::from("the stored map: its file is missing or another"))?;
    (found.stored(&bytes, data)).map_err(|e| format!("the stored map: {e}"))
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

    /// Stores an accepted map's file `bytes`, whose key is `key` ([`store`]), then makes
    /// the journal that names it (`journal`), as one step. Why not, the map's error or the
    /// journal's; a journal not made leaves the file only to the journals that name it already.
    pub(crate) fn keep<T>(
        &self,
        (key, bytes): (Key, &[u8]),
        journal: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let _held = self.held();
        store(&self.data, key, bytes).map_err(|e| format!("its map: {e}"))?;
        let made = journal();
        if made.is_err() {
            self.unless_named(key);
        }
        made
    }

    /// A copy of the stored map `key`, whose content hash is `hash`, at `path`, beside its game's
    /// archived replay, unless it is a shipped map (then nothing, `false`): a hard link where the file system allows, a copy
    /// otherwise. Before the replay's write, which keeps it: one a crash left without its replay
    /// goes at the archive's next load.
    pub(crate) fn beside(&self, (key, hash): (Key, u64), path: &Path) -> io::Result<bool> {
        if self.shipped.contains(hash) {
            return Ok(false);
        }
        let from = file(&self.data, key);
        journal::create_dir(crate::parent(path))?;
        if fs::hard_link(&from, path).is_err() {
            fs::copy(&from, path)?;
        }
        Ok(true)
    }

    /// The journal of a game of the stored map `key` left `<data>/whole/` without a void journal
    /// (its game archived, abandoned before it started, or never created): the file goes unless
    /// another journal names it.
    pub(crate) fn release(&self, key: Key) {
        let _held = self.held();
        self.unless_named(key);
    }

    /// At start, once the journals were restored: every stored map no journal names goes, and every
    /// file a failed or cut short store left (`<name>.h3m.part`, E24 M8 T9).
    pub(crate) fn sweep(&self) {
        let _held = self.held();
        let dir = dir(&self.data);
        let Ok(listing) = fs::read_dir(&dir) else {
            return;
        };
        let names = listing.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
        let (parts, names): (Vec<_>, Vec<_>) = names.partition(|name| name.ends_with(".h3m.part"));
        for part in parts {
            removed(&dir.join(part));
        }
        let named = match named(&self.data) {
            Ok(named) => named,
            Err(e) => return eprintln!("h3-server: stored maps all kept: {e}"),
        };
        for name in names {
            if Key::of_file(&name).is_some_and(|key| !named.contains(&key)) {
                removed(&dir.join(name));
            }
        }
    }

    /// Removes the stored map `key` if no journal names it (the lock held); kept when a journal
    /// does not read, for the next start's sweep.
    fn unless_named(&self, key: Key) {
        match named(&self.data) {
            Ok(named) if named.contains(&key) => {}
            Ok(_) => removed(&file(&self.data, key)),
            Err(e) => eprintln!("h3-server: stored map {} kept: {e}", key.file()),
        }
    }
}

/// The keys of the stored maps the journals of the data directory `data` name: the whole games'
/// (`<data>/whole/`), then those kept for saves (`<data>/saves/games/`, E24 M8), then the void ones'
/// (`<data>/void/`, a battle's naming none), in that order, so that a journal moved from the one to
/// the other meanwhile is seen. Why not, naming the path,
/// if a directory or a journal does not read (E24 M8 T9): then no stored map is known to be
/// unnamed. A directory that is not there names none.
fn named(data: &Path) -> Result<BTreeSet<Key>, String> {
    let mut keys = BTreeSet::new();
    let (open, saved) = (journal::whole::dir(data), journal::whole::kept_dir(data));
    for dir in [open, saved, data.join("void")] {
        let failed = |e: io::Error| format!("{}: {e}", dir.display());
        let listing = match fs::read_dir(&dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            listing => listing.map_err(failed)?,
        };
        for entry in listing {
            let path = entry.map_err(failed)?.path();
            if path.extension().is_some_and(|e| e == "journal") {
                let key = journal::whole::named_map(&path);
                keys.extend(key.map_err(|e| format!("{}: {e}", path.display()))?);
            }
        }
    }
    Ok(keys)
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
