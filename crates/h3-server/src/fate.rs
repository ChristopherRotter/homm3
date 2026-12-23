//! What a start makes of the open games' journals (E22 M1 T2): the journals in their order, the
//! offer each names, what its re-run came to ([`Fate`]). One decision for everyone who asks: the
//! start and a paused game's resume act on it ([`crate::registry`], [`crate::game`],
//! [`crate::whole`]), and `h3-server check` ([`crate::check`]) says it, changing nothing. A new way
//! for a journal to be void belongs here or in what this calls, or the operator's check promises a
//! game the start then ends.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use tokio::sync::{mpsc, oneshot};

use crate::game::{self, Offer, Stores, ToGame};
use crate::whole::host::{self, HostRules};
use crate::whole::{self, MapOffer};
use crate::{Error, config, journal};

/// What a start makes of a game whose journal it re-ran, a battle's or a whole game's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Fate {
    /// It goes on: hosted, its seats empty.
    Running,
    /// It stays paused: listed so, without a thread, until a seat's join (or its agreed pause's
    /// end) resumes it.
    Paused,
    /// It ended, a stop between its end and its replay: verified and archived at once.
    Over,
    /// It never started: its journal goes, as a waiting game's at a stop.
    Unstarted,
    /// Its journal moves to `<data>/void/`, for this reason.
    Void(String),
}

/// A restored game's place at a start: its inbox, for the registry once the game is listed again,
/// and what is dropped when its re-run is done.
pub(crate) type Listing = (mpsc::Sender<ToGame>, oneshot::Sender<()>);

/// What journals are restored with: the offers they may name, the server's settings and its
/// books, copied out of the registry (no file is read under its lock).
#[derive(Debug, Clone)]
pub(crate) struct Restorer {
    /// The offers, the ladders' pools' among them.
    pub offers: Vec<Arc<Offer>>,
    /// The map offers.
    pub maps: Vec<Arc<MapOffer>>,
    /// The rules hosts' maps play on.
    pub hosts: Vec<Arc<HostRules>>,
    pub server: config::Server,
    pub limits: config::Limits,
    pub stores: Stores,
}

impl Restorer {
    /// The battle the journal `read` from `path` holds, ready to re-run (`listing`: at a start), or
    /// why it is void: no offer of its name now, or `game::Prepared::restored`'s reasons.
    pub(crate) fn battle(
        &self,
        path: &Path,
        read: journal::Read,
        listing: Option<Listing>,
    ) -> Result<game::Prepared, String> {
        let offer = (self.offers.iter())
            .find(|o| o.id == read.start.offer)
            .cloned()
            .ok_or_else(|| format!("the server offers no `{}` now", read.start.offer))?;
        let host = (&self.server, &self.limits, self.stores.clone());
        game::Prepared::restored(offer, path, read, host, listing)
    }

    /// The whole game the journal `read` from `path` holds, as [`Restorer::battle`] a battle.
    pub(crate) fn map(
        &self,
        path: &Path,
        read: journal::whole::GameRead,
        listing: Option<Listing>,
    ) -> Result<whole::Prepared, String> {
        let offer = self.source(&read.start)?;
        let host = (&self.server, &self.limits, self.stores.clone());
        whole::Prepared::restored(offer, path, read, host, listing)
    }

    /// The offer the whole game's journal whose first line is `start` names (E24 M8 T2c1): a map
    /// offer, or a host's map stored in the data directory under its rules (`host::stored`, a
    /// file read).
    pub(crate) fn source(
        &self,
        start: &journal::whole::GameStart,
    ) -> Result<Arc<MapOffer>, String> {
        match &start.map {
            None => (self.maps.iter().find(|m| m.id == start.offer).cloned())
                .ok_or_else(|| format!("the server offers no map `{}` now", start.offer)),
            Some(key) => {
                host::stored(&self.hosts, (&start.offer, key), &self.server.data).map(Arc::new)
            }
        }
    }
}

/// Why a paused game nobody resumed for `paused` is void (E16 M2 T5a), if `limits` end it by then:
/// the sweep's rule, which the next start's first sweep applies to the time before it too.
pub(crate) fn abandoned(paused: Duration, limits: &config::Limits) -> Option<String> {
    let limit = game::deadline(limits.paused_game_ms)?;
    (paused >= limit).then(|| {
        format!(
            "abandoned: paused for {} ms ([limits] paused_game_ms)",
            limits.paused_game_ms
        )
    })
}

/// How long ago the journal at `path` was last written: how long a paused game has been paused
/// (E16 M2 T5a: its pause is its journal's last write).
pub(crate) fn untouched_for(path: &Path) -> Duration {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|written| written.elapsed().ok())
        .unwrap_or_default()
}

/// The journals in `dir`, by game id (not by name: "10" before "9"); a name that is no id last,
/// the path the tie-break. None when `dir` does not exist.
pub(crate) fn journals(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let listing = match fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Error(format!("{}: {e}", dir.display()))),
    };
    let mut paths: Vec<PathBuf> = listing
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "journal"))
        .collect();
    paths.sort_by_cached_key(|path| (id(path).is_none(), id(path), path.clone()));
    Ok(paths)
}

/// The game id a journal's name holds, if it is one.
pub(crate) fn id(path: &Path) -> Option<u32> {
    path.file_stem()?.to_str()?.parse().ok()
}

/// A journal's name without its extension, as the void's log names it.
pub(crate) fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}
