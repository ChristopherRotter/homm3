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

use crate::card::wall_ms;
use crate::game::{self, Offer, Stores, ToGame};
use crate::saves::{touch, written_ms};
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
    /// A whole game nobody was in for longer than one may stand empty (E24 M8, the second look), or an
    /// older server's paused one: it stops at once, a save of each of its players', or is over where
    /// its offer keeps none.
    Stopped,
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
    /// At a start: whether the server did not run for longer than a whole game may stand empty
    /// ([`away`]).
    pub away: bool,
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
        let game = whole::Prepared::restored(offer, path, read, host, listing)?;
        Ok(if self.away { game.stopping() } else { game })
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

/// Notes that the server runs now (E24 M8, the second look), in the time of its `lock`: at its start,
/// at each sweep and at its end. A failure is told and changes nothing.
pub(crate) fn ran(lock: &fs::File) {
    if let Err(e) = touch(lock) {
        eprintln!("h3-server: the data directory's `lock` takes no time: {e}");
    }
}

/// Whether the server of the data directory `data` last ran ([`ran`]) longer ago than `limits` let a
/// whole game stand empty: nobody was in its games for that long, whatever their journals say (a
/// player may think for minutes without a line). Not for one that never ran or whose `lock` is gone
/// (a restored backup), whose games then have the bound from its start. The start's, before it notes
/// anything, and `h3-server check`'s.
pub(crate) fn away(data: &Path, limits: &config::Limits) -> bool {
    let (lock, most) = (data.join("lock"), limits.whole_empty_ms);
    most > 0 && lock.exists() && wall_ms().saturating_sub(written_ms(&lock)) >= most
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
