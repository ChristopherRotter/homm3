//! The archive of finished games (E16 M2 T5d, SRV-Q15): the replays of the games that verified,
//! public. Any client lists them (`ListReplays`, newest first, a page at a time) and downloads one
//! by its id (`FetchArchived`) without joining a game. A game its host had closed to spectators is
//! archived apart and unlisted, for the operator (`<data>/replays/closed/`). Beyond
//! `[limits] replays_kept` replays in either, the oldest file goes. At start the archive is read
//! back from the files, oldest first by their last write.
//!
//! A whole game's replay of a host's custom map has the map beside it (E24 M8 T2c3a,
//! `whole::host::Store::beside`): `<id>.h3m` beside `<id>.toml`, written before it and dropped with
//! it; one without its replay (a crash between the two) goes at the load. The maps of either part
//! take at most `[limits] replay_maps_bytes` (E24 M8 T9): beyond, the oldest replays lose theirs
//! and stay, as a shipped map's.
//!
//! Provisional: the id (the file's stem: the offer, the game's id and a random suffix, so ids stay
//! unique across restarts), the page of [`PAGE`], the order.

use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use h3_protocol::wire::ReplayInfo;

use crate::journal;

/// The replays a `Replays` page lists at most.
pub(crate) const PAGE: usize = 50;

/// One archived replay.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Archived {
    info: ReplayInfo,
    path: PathBuf,
    /// The bytes of the map beside it; 0 for none.
    map: u64,
}

impl Archived {
    /// The replay `info` at `path`, with what lies beside it.
    fn at(info: ReplayInfo, path: PathBuf) -> Self {
        let map = fs::metadata(path.with_extension("h3m")).map_or(0, |m| m.len());
        Self { info, path, map }
    }

    /// Removes the map beside it, if there is one.
    fn drop_map(&mut self) {
        self.map = 0;
        let map = self.path.with_extension("h3m");
        match fs::remove_file(&map) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                eprintln!("h3-server: replay's map {}: {e}", map.display());
            }
            _ => {}
        }
    }
}

/// The archive: the listed replays and the unlisted ones, each oldest first.
#[derive(Debug, Default)]
pub(crate) struct Archive {
    listed: VecDeque<Archived>,
    closed: VecDeque<Archived>,
    /// The most replays of each part, and the most bytes of the maps beside them.
    kept: (usize, u64),
}

/// Where the replays of game `game` go: the listed ones in `<data>/replays/`, those of a game
/// closed to spectators in `<data>/replays/closed/`.
pub(crate) fn dir(data: &Path, listed: bool) -> PathBuf {
    let replays = data.join("replays");
    if listed {
        replays
    } else {
        replays.join("closed")
    }
}

/// Writes a replay to `path` so that a crash leaves the whole file or none (E16 M2 T5e: the
/// reviewer's finding; [`journal::replace`]). Only then may the game's journal go.
pub(crate) fn write(path: &Path, text: &str) -> io::Result<()> {
    journal::replace(path, text)
}

/// The replay's info from its file name, `<offer>-game<id>-<random>.toml`.
pub(crate) fn info(path: &Path) -> Option<ReplayInfo> {
    let stem = path
        .extension()
        .is_some_and(|e| e == "toml")
        .then(|| path.file_stem())??
        .to_str()?;
    let (rest, random) = stem.rsplit_once('-')?;
    let (offer, game) = rest.rsplit_once("-game")?;
    (!offer.is_empty() && !random.is_empty()).then_some(())?;
    Some(ReplayInfo {
        id: stem.to_owned(),
        offer: offer.to_owned(),
        game: game.parse().ok()?,
    })
}

/// The replays in `dir`, oldest first by their last write (then by name). A `.part` file is a
/// replay a crash cut short ([`write`]): it goes, and the game's journal, still there, writes the
/// replay again at this start; so does a map without its replay beside it (E24 M8 T2c3a).
fn read(dir: &Path) -> VecDeque<Archived> {
    let paths: Vec<_> = (fs::read_dir(dir).into_iter().flatten())
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    for path in &paths {
        let alone = |e: &std::ffi::OsStr| e == "h3m" && !path.with_extension("toml").exists();
        if path.extension().is_some_and(|e| e == "part" || alone(e)) {
            let _ = fs::remove_file(path);
        }
    }
    // A removed file has no metadata; a map is no replay (`info`).
    let mut found: Vec<_> = paths
        .into_iter()
        .filter_map(|path| {
            let written = fs::metadata(&path).and_then(|m| m.modified()).ok()?;
            let info = info(&path)?;
            Some((written, Archived::at(info, path)))
        })
        .collect();
    found.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.info.id.cmp(&y.info.id)));
    found.into_iter().map(|(_, archived)| archived).collect()
}

impl Archive {
    /// The archive the data directory holds, at most `kept` replays in each part, with maps of at
    /// most its bytes beside them (the oldest beyond go).
    pub(crate) fn load(data: &Path, kept: (usize, u64)) -> Self {
        let mut archive = Self {
            listed: read(&dir(data, true)),
            closed: read(&dir(data, false)),
            kept,
        };
        archive.trim();
        archive
    }

    /// The replay just written to `path`, listed or not (`listed`).
    pub(crate) fn add(&mut self, path: PathBuf, listed: bool) {
        if let Some(info) = info(&path) {
            let part = if listed {
                &mut self.listed
            } else {
                &mut self.closed
            };
            part.push_back(Archived::at(info, path));
            self.trim();
        }
    }

    /// The oldest go, files and all (a host's map beside one too, E24 M8 T2c3a), while a part
    /// holds more than `kept`; then the oldest maps beside its replays, while they are more than
    /// its bytes (E24 M8 T9).
    fn trim(&mut self) {
        let (replays, bytes) = self.kept;
        for part in [&mut self.listed, &mut self.closed] {
            while part.len() > replays
                && let Some(mut oldest) = part.pop_front()
            {
                if let Err(e) = fs::remove_file(&oldest.path) {
                    eprintln!("h3-server: replay {}: {e}", oldest.path.display());
                }
                oldest.drop_map();
            }
            let mut held: u64 = part.iter().map(|a| a.map).sum();
            for archived in part.iter_mut().filter(|a| a.map > 0) {
                if held <= bytes {
                    break;
                }
                held -= archived.map;
                archived.drop_map();
            }
        }
    }

    /// How many listed replays there are, and the page of them from the `from`-th newest.
    pub(crate) fn page(&self, from: u32) -> (u32, Vec<ReplayInfo>) {
        let total = u32::try_from(self.listed.len()).unwrap_or(u32::MAX);
        let from = usize::try_from(from).unwrap_or(usize::MAX);
        let page = self.listed.iter().rev().skip(from).take(PAGE);
        (total, page.map(|a| a.info.clone()).collect())
    }

    /// The file of the listed replay `id`.
    pub(crate) fn path(&self, id: &str) -> Option<PathBuf> {
        let found = self.listed.iter().find(|a| a.info.id == id);
        found.map(|a| a.path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_replays_lose_their_maps_past_the_bytes_kept_and_stay() {
        let random = crate::game::os_u64().unwrap();
        let data = std::env::temp_dir().join(format!("h3-archive-{random:016x}"));
        let mut archive = Archive::load(&data, (4, 25));
        // Five closed games' replays; the second's map a shipped one, none beside.
        let path = |game: u32| dir(&data, false).join(format!("custom-game{game}-ff.toml"));
        for game in 1..=5 {
            write(&path(game), "replay").unwrap();
            if game != 2 {
                fs::write(path(game).with_extension("h3m"), [0; 10]).unwrap();
            }
            archive.add(path(game), false);
        }
        // The first went with its map past the fourth replay; the third's map past 25 bytes.
        let there = |game: u32| {
            (
                path(game).exists(),
                path(game).with_extension("h3m").exists(),
            )
        };
        assert_eq!(
            [1, 2, 3, 4, 5].map(there),
            [
                (false, false),
                (true, false),
                (true, false),
                (true, true),
                (true, true)
            ]
        );
        // A load under a lower bound takes the oldest map left.
        drop(Archive::load(&data, (4, 10)));
        assert_eq!([4, 5].map(there), [(true, false), (true, true)]);
        fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn a_replays_name_gives_its_info() {
        let named = |name: &str| info(Path::new(name));
        assert_eq!(
            named("/d/duel-bot-game12-00000000000000ff.toml"),
            Some(ReplayInfo {
                id: String::from("duel-bot-game12-00000000000000ff"),
                offer: String::from("duel-bot"),
                game: 12,
            })
        );
        for other in [
            "duel-game12-ff.txt",
            "duel-gameX-ff.toml",
            "-game1-ff.toml",
            "duel-game1-.toml",
            "notes.toml",
        ] {
            assert_eq!(named(other), None, "{other}");
        }
    }
}
