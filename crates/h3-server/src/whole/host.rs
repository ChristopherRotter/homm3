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
//! *Provisional* (E24 M8 T2c1): the store's layout and names. A client reaches [`accept`] by its
//! upload over the wire (E24 M8 T2c2a, `crate::upload`); a stored map stays until T2c3's retention
//! ties it to the archive's replays (stub: MCL-STUB-30).

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_game::GameRuleset;
use h3_protocol::map::game::host_rules;
use h3_sim::adventure::replay::{MapRef, map_content_hash};

use super::{Failed, MapOffer, pinned};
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
        let hash = map_content_hash(bytes);
        let config = self.config.offer(file(data, hash), hash);
        let map = MapRef {
            path: name(hash),
            content_hash: hash,
            import_version: h3_map::MAP_IMPORT_VERSION,
        };
        MapOffer::build(&config, self.rules.clone(), bytes, map, limits)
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
    /// Its game does not start, or its pictures do not build.
    CannotStart(String),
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
    let found = rules.iter().find(|r| r.config.id == named);
    let found = found.ok_or(Refused::NoSuchRules)?;
    let offer = found.offer(&bytes, &limits.host_map(), data)?;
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
pub(crate) fn store(data: &Path, hash: u64, bytes: &[u8]) -> io::Result<()> {
    let path = file(data, hash);
    if std::fs::read(&path).is_ok_and(|kept| kept == bytes) {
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
    let pinned_hash = (hash.strip_prefix("0x"))
        .filter(|hex| hex.len() == 16)
        .and_then(|hex| u64::from_str_radix(hex, 16).ok())
        .ok_or_else(|| String::from("the journal's map hash is not `0x` and 16 hex digits"))?;
    let config = found.config.offer(file(data, pinned_hash), pinned_hash);
    // Its reference names the file as the store does (`<hash>.h3m`).
    let (bytes, map) = pinned(&config).map_err(|e| format!("the stored map: {e}"))?;
    let limits = h3_map::Limits::default();
    MapOffer::build(&config, found.rules.clone(), &bytes, map, &limits)
        .map_err(|e| format!("the stored map: {e}"))
}
