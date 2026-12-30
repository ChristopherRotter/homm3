//! The whole games' saves (E24 M8, the second look; `docs/epics/E24-design-m8.md` §8.63): the server
//! keeps the save, its player the key.
//!
//! - **A save is a mark**, `<data>/saves/<id>.toml` ([`Mark`]): a game's journal up to a byte, with
//!   the state's hash there. It is made between two steps of the game's own thread, once the time
//!   counted and every entry are in the journal, so it is exact, and it costs no copy of the game.
//!   Written whole (a `.part` file, renamed) before its seat hears of it.
//! - **The key** opens it: 128 random bits for a named save, the seat's own token for its automatic
//!   one. The mark holds its SHA-256 alone; an id without its key is answered as an id that is not
//!   there ([`Saves::find`]).
//! - **The automatic save**, one a seat (`<game>-<player>`): made as the game starts, moved to the
//!   end of each of the seat's turns, and, when a game stops because nobody is in it, to its last
//!   moment for every human still playing. A named one is `<game>-<player>-<n>`; the same name saved
//!   again by the same seat replaces it.
//! - **A journal with a mark is never removed** ([`Saves::keep`]): once its game ended, stopped or
//!   turned out void it lies in `<data>/saves/games/<game>.journal`, and its host's map in
//!   `<data>/maps/` with it (`whole::host::Store`). Both go with its last mark.
//! - **Bounds** (`[limits]`): `saves_per_seat` named saves of a seat in a game, `saves_per_address`
//!   and `saves` of the games created at an address and in all, `saves_bytes` of the games kept for
//!   them. A full server refuses a new save (`TooManySaves`) and deletes no named one. A running
//!   game's automatic saves count for nothing; a stopped game's count, and where they do not fit the
//!   oldest automatic ones of its own address make room, as the original's one `AUTOSAVE` is
//!   overwritten by each game. `saved_game_ms` after it was made or last loaded a save expires
//!   ([`Saves::expire`]: the mark file's last write).
//! - **No file is read or written under the lock** of the index: what a step decides is decided
//!   under it, what follows on the disk comes after.
//!
//! *Provisional*: the layout, the bounds, the ids.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

use h3_protocol::wire::Refusal;
use h3_protocol::wire::setup::MapSummary;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::card::wall_ms;
use crate::journal::whole as journal;
use crate::journal::{create_dir_synced, replace, void};
use crate::whole::host::Store;

/// The version of a mark's format.
const MARK_FORMAT_VERSION: u32 = 1;

/// How many saves the server keeps (`[limits]`; the module's "Bounds").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bounds {
    /// Named ones of a seat in one game.
    pub per_seat: usize,
    /// Of the games created at one address.
    pub per_address: usize,
    /// In all.
    pub all: usize,
    /// The bytes of the games kept for them: their journals and their hosts' maps.
    pub bytes: u64,
    /// How long one is kept since it was made or last loaded; none: for ever.
    pub kept: Option<Duration>,
}

/// A save's file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mark {
    /// [`MARK_FORMAT_VERSION`] when it was written.
    pub format: u32,
    /// The game it is of.
    pub game: u32,
    /// The seat whose save it is: its player.
    pub player: u8,
    /// Its name; none for the automatic save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// How many bytes of the game's journal it holds: whole lines.
    pub bytes: u64,
    /// The state's hash there: `0x` and 16 hex digits.
    pub hash: String,
    /// Its key's SHA-256: 64 hex digits.
    pub key: String,
    /// Where the game was created (the limit per address).
    pub origin: IpAddr,
    /// What a list shows of it, with its `save`.
    pub summary: MapSummary,
}

/// A save as the index holds it.
#[derive(Debug, Clone)]
struct Held {
    game: u32,
    player: u8,
    name: Option<String>,
    key: String,
    origin: IpAddr,
    /// When it was made, as its summary says: in milliseconds since 1970.
    made_ms: u64,
    /// When it was made or last loaded, in milliseconds since 1970.
    used_ms: u64,
}

/// When the save of `summary` was made.
fn made_ms(summary: &MapSummary) -> u64 {
    summary.save.as_ref().map_or(0, |save| save.made_ms.0)
}

/// What the server keeps, in memory.
#[derive(Debug, Default)]
struct Index {
    /// The saves by id.
    marks: BTreeMap<String, Held>,
    /// The games kept for their saves alone (`<data>/saves/games/`), each with its bytes.
    kept: BTreeMap<u32, u64>,
}

impl Index {
    /// The saves of game `game`, with their ids.
    fn of(&self, game: u32) -> impl Iterator<Item = (&String, &Held)> {
        self.marks.iter().filter(move |(_, held)| held.game == game)
    }

    /// Whether `held` counts in the bounds: a named save, or one of a game kept for its saves.
    fn counts(&self, held: &Held) -> bool {
        held.name.is_some() || self.kept.contains_key(&held.game)
    }

    /// How many saves count, in all and of the games created at `origin`.
    fn count(&self, origin: IpAddr) -> (usize, usize) {
        let counted = self.marks.values().filter(|held| self.counts(held));
        counted.fold((0, 0), |(all, here), held| {
            (all + 1, here + usize::from(held.origin == origin))
        })
    }

    /// The bytes of the games kept.
    fn bytes(&self) -> u64 {
        self.kept
            .values()
            .fold(0, |sum, bytes| sum.saturating_add(*bytes))
    }

    /// Whether the saves of the games created at `origin`, and all, are within `bounds`.
    fn within(&self, origin: IpAddr, bounds: &Bounds) -> bool {
        let (all, here) = self.count(origin);
        all <= bounds.all && here <= bounds.per_address && self.bytes() <= bounds.bytes
    }

    /// Forgets game `game` as a kept one if it has no save left: its journal is the caller's to
    /// remove then.
    fn emptied(&mut self, game: u32) -> bool {
        self.of(game).next().is_none() && self.kept.remove(&game).is_some()
    }
}

/// The game a save is made of, as its thread names it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Of {
    /// The game.
    pub game: u32,
    /// The seat's player.
    pub player: u8,
    /// Where the game was created.
    pub origin: IpAddr,
}

/// A moment of a game: how long its journal is, and the state's hash there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Moment {
    /// The journal's length in bytes.
    pub bytes: u64,
    /// The state's hash.
    pub hash: u64,
}

/// The server's saves.
#[derive(Debug)]
pub(crate) struct Saves {
    data: PathBuf,
    bounds: Bounds,
    /// The hosts' stored maps, which a kept game's journal names.
    maps: Arc<Store>,
    index: Mutex<Index>,
}

/// The saves' directory in the data directory `data`.
pub(crate) fn dir(data: &Path) -> PathBuf {
    data.join("saves")
}

/// A key's digest, as a mark holds it.
fn digest(key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The last write of the file at `path`, in milliseconds since 1970; now if it says none.
pub(crate) fn written_ms(path: &Path) -> u64 {
    let written = fs::metadata(path).and_then(|m| m.modified()).ok();
    let since = written.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    since.map_or_else(wall_ms, |d| {
        u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
    })
}

/// Notes that the file `file` was in use now ([`written_ms`]).
pub(crate) fn touch(file: &fs::File) -> io::Result<()> {
    file.set_modified(UNIX_EPOCH + Duration::from_millis(wall_ms()))
}

/// Removes the file at `path`; one already gone is no error.
fn remove(path: &Path) {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            say!("{}: {e}", path.display());
        }
        _ => {}
    }
}

/// The marks in the data directory `data`, each with its id and its last write, and the names of
/// the files there that are none of this version's.
fn marks(data: &Path) -> (Vec<(String, Mark, u64)>, Vec<PathBuf>) {
    let (mut marks, mut others) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(dir(data)).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let id = path.file_stem().and_then(|stem| stem.to_str());
        let mark = fs::read_to_string(&path)
            .ok()
            .and_then(|text| toml::from_str::<Mark>(&text).ok())
            .filter(|mark| mark.format == MARK_FORMAT_VERSION);
        match id.zip(mark) {
            Some((id, mark)) => marks.push((id.to_owned(), mark, written_ms(&path))),
            None => others.push(path),
        }
    }
    (marks, others)
}

impl Saves {
    /// The saves of the data directory `data`, within `bounds`; `maps` its hosts' stored maps.
    /// Reads only: what a crash left goes at [`Saves::sweep`].
    pub(crate) fn open(data: &Path, bounds: Bounds, maps: Arc<Store>) -> Self {
        let mut index = Index::default();
        let (marks, others) = marks(data);
        for path in others {
            say!("{}: no save this server reads; it stays", path.display());
        }
        for (id, mark, used_ms) in marks {
            let held = Held {
                made_ms: made_ms(&mark.summary),
                game: mark.game,
                player: mark.player,
                name: mark.name,
                key: mark.key,
                origin: mark.origin,
                used_ms,
            };
            index.marks.insert(id, held);
        }
        let saves = Self {
            data: data.to_path_buf(),
            bounds,
            maps,
            index: Mutex::new(index),
        };
        for path in crate::fate::journals(&journal::kept_dir(data)).unwrap_or_default() {
            if let Some(game) = crate::fate::id(&path) {
                saves.held().kept.insert(game, saves.size(&path));
            }
        }
        saves
    }

    /// The index (a thread that panicked under the lock leaves it usable).
    fn held(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The file of the save `id`, one of the index's: never a client's text.
    fn file(&self, id: &str) -> PathBuf {
        dir(&self.data).join(format!("{id}.toml"))
    }

    /// Where the journal of game `game` lies once it is kept for its saves alone.
    fn kept_file(&self, game: u32) -> PathBuf {
        journal::kept_dir(&self.data).join(format!("{game}.journal"))
    }

    /// The bytes the journal at `path` keeps on the disk: its own and its host's map's.
    fn size(&self, path: &Path) -> u64 {
        let len = |path: &Path| fs::metadata(path).map_or(0, |m| m.len());
        let map = journal::named_map(path).ok().flatten();
        let map = map.map_or(0, |key| len(&crate::whole::host::file(&self.data, key)));
        len(path).saturating_add(map)
    }

    /// Makes a save of `of`'s seat at `moment`, opened by `key`: named `name`, or the seat's
    /// automatic one, which moves there. Its id, once its file is on the disk; or why not
    /// (`TooManySaves`, `SaveFailed`), what was saved before untouched.
    pub(crate) fn make(
        &self,
        of: Of,
        (name, key): (Option<&str>, &str),
        moment: Moment,
        summary: &MapSummary,
    ) -> Result<String, Refusal> {
        let held = Held {
            game: of.game,
            player: of.player,
            name: name.map(str::to_owned),
            key: digest(key),
            origin: of.origin,
            made_ms: made_ms(summary),
            used_ms: wall_ms(),
        };
        let mark = Mark {
            format: MARK_FORMAT_VERSION,
            game: of.game,
            player: of.player,
            name: held.name.clone(),
            bytes: moment.bytes,
            hash: format!("{:#018x}", moment.hash),
            key: held.key.clone(),
            origin: of.origin,
            summary: summary.clone(),
        };
        let own = format!("{}-{}", of.game, of.player);
        // A new one's place is taken before its file is written, so that the bounds hold.
        let (id, before) = {
            let mut index = self.held();
            match name {
                None => {
                    let before = index.marks.insert(own.clone(), held);
                    (own, before)
                }
                Some(name) => {
                    let id = self.place(&index, of, name)?;
                    index.marks.insert(id.clone(), held);
                    (id, None)
                }
            }
        };
        let written = toml::to_string(&mark)
            .map_err(io::Error::other)
            .and_then(|text| {
                create_dir_synced(&dir(&self.data))?;
                replace(&self.file(&id), &text)
            });
        if let Err(e) = written {
            say!("game {}: its save: {e}", of.game);
            let mut index = self.held();
            match before {
                Some(before) => index.marks.insert(id, before),
                None => index.marks.remove(&id),
            };
            return Err(Refusal::SaveFailed);
        }
        // Dropped while it was written: an automatic one, whose key its seat had.
        if !self.held().marks.contains_key(&id) {
            remove(&self.file(&id));
        }
        if let Some(name) = name {
            self.replaced(of, name, &id);
        }
        Ok(id)
    }

    /// The id of `of`'s seat's new save named `name`, if the bounds have room for it; the save of
    /// that name it replaces counts no more.
    fn place(&self, index: &Index, of: Of, name: &str) -> Result<String, Refusal> {
        let own = |held: &Held| held.player == of.player && held.name.is_some();
        let seats: Vec<_> = index.of(of.game).filter(|(_, held)| own(held)).collect();
        let replaces = seats.iter().any(|(_, h)| h.name.as_deref() == Some(name));
        let (all, here) = index.count(of.origin);
        let room = |count: usize, most: usize| count - usize::from(replaces) < most;
        if !(room(seats.len(), self.bounds.per_seat)
            && room(here, self.bounds.per_address)
            && room(all, self.bounds.all)
            && index.bytes() < self.bounds.bytes)
        {
            return Err(Refusal::TooManySaves);
        }
        let last = seats.iter().filter_map(|(id, _)| {
            let n = id.rsplit('-').next()?;
            n.parse::<u64>().ok()
        });
        let next = last.max().unwrap_or(0).saturating_add(1);
        Ok(format!("{}-{}-{next}", of.game, of.player))
    }

    /// The saves of `of`'s seat named `name` before `id` go, their game's journal in place: `id` is
    /// of it.
    fn replaced(&self, of: Of, name: &str, id: &str) {
        let before: Vec<String> = {
            let index = self.held();
            let same = index.of(of.game).filter(|(other, held)| {
                *other != id && held.player == of.player && held.name.as_deref() == Some(name)
            });
            same.map(|(id, _)| id.clone()).collect()
        };
        for id in before {
            self.held().marks.remove(&id);
            remove(&self.file(&id));
        }
    }

    /// The games of those of `listed` this server keeps, each a save's game and when it was made: a
    /// host's word of its list, true only of a save it was told of (E24 M8, the third look).
    pub(crate) fn listed(&self, listed: &BTreeSet<(u32, u64)>) -> BTreeSet<u32> {
        let index = self.held();
        let kept = index.marks.values().map(|held| (held.game, held.made_ms));
        kept.filter(|save| listed.contains(save))
            .map(|(game, _)| game)
            .collect()
    }

    /// Whether the save `id` opens with `key`: alike for one that is not there.
    fn opens(index: &Index, id: &str, key: &str) -> bool {
        let digest = digest(key);
        index.marks.get(id).is_some_and(|held| held.key == digest)
    }

    /// The save `id`, if it is there and `key` opens it: its mark, read from the disk, and where its
    /// game's journal lies. `NoSuchSave` for neither, alike; `SaveUnreadable` for a mark or a journal
    /// that is gone.
    pub(crate) fn find(&self, id: &str, key: &str) -> Result<(Mark, PathBuf), Refusal> {
        if !Self::opens(&self.held(), id, key) {
            return Err(Refusal::NoSuchSave);
        }
        let mark = fs::read_to_string(self.file(id)).ok();
        let mark = mark
            .and_then(|text| toml::from_str::<Mark>(&text).ok())
            .ok_or(Refusal::SaveUnreadable)?;
        let path = self.journal(mark.game);
        Ok((mark, path))
    }

    /// Where the journal of the saves' game `game` lies: a running game's, else a kept one's; one
    /// moved between the two looks is there at the second.
    fn journal(&self, game: u32) -> PathBuf {
        let open = journal::dir(&self.data).join(format!("{game}.journal"));
        let path = Some(open).filter(|path| path.exists());
        path.unwrap_or_else(|| self.kept_file(game))
    }

    /// The save `id` was loaded: it is kept from now on again.
    pub(crate) fn loaded(&self, id: &str) {
        if let Some(held) = self.held().marks.get_mut(id) {
            held.used_ms = wall_ms();
        }
        let file = fs::File::options().write(true).open(self.file(id));
        if let Err(e) = file.and_then(|file| touch(&file)) {
            say!("save {id}: {e}");
        }
    }

    /// Its player drops the save `id` with its `key` (`DropSave`); nothing for one that is not
    /// there or that the key does not open.
    pub(crate) fn drop_save(&self, id: &str, key: &str) {
        let there = {
            let mut index = self.held();
            Self::opens(&index, id, key).then(|| index.marks.remove(id))
        };
        if let Some(Some(held)) = there {
            remove(&self.file(id));
            self.release([held.game]);
        }
    }

    /// The journals of those of `games` kept for saves that are all gone go, with the hosts' maps
    /// nothing else names.
    fn release(&self, games: impl IntoIterator<Item = u32>) {
        for game in games {
            if self.held().emptied(game) {
                self.dispose(game);
            }
        }
    }

    /// The kept journal of game `game`, which the index holds no more, goes, with its host's map
    /// unless another journal names it.
    fn dispose(&self, game: u32) {
        let path = self.kept_file(game);
        let map = journal::named_map(&path).ok().flatten();
        remove(&path);
        if let Some(key) = map {
            self.maps.release(key);
        }
    }

    /// Whether game `game` has a save.
    pub(crate) fn any(&self, game: u32) -> bool {
        self.held().of(game).next().is_some()
    }

    /// The automatic saves of game `game` go: it was decided, and its last turn is not to be taken
    /// back.
    pub(crate) fn decided(&self, game: u32) {
        let automatic: Vec<String> = {
            let index = self.held();
            let automatic = index.of(game).filter(|(_, held)| held.name.is_none());
            automatic.map(|(id, _)| id.clone()).collect()
        };
        for id in automatic {
            self.held().marks.remove(&id);
            remove(&self.file(&id));
        }
    }

    /// The journal at `path` of game `game`, which goes on no more: kept for the game's saves in
    /// `<data>/saves/games/` if it has one, `false` otherwise, or where its automatic ones, all it
    /// has, do not fit the bounds though the oldest automatic ones of its address went for them: the
    /// caller then disposes of it, its saves gone.
    pub(crate) fn keep(&self, game: u32, path: &Path) -> bool {
        let size = self.size(path);
        let (kept, gone, games) = {
            let mut index = self.held();
            let Some(origin) = index.of(game).next().map(|(_, held)| held.origin) else {
                return false;
            };
            index.kept.insert(game, size);
            let named = index.of(game).any(|(_, held)| held.name.is_some());
            let (mut gone, mut games) = (Vec::new(), Vec::new());
            while !index.within(origin, &self.bounds) {
                let older = index.marks.iter().filter(|(_, held)| {
                    let kept = index.kept.contains_key(&held.game);
                    held.name.is_none() && held.origin == origin && kept && held.game != game
                });
                let oldest = older.min_by_key(|(id, held)| (held.used_ms, *id));
                let Some(id) = oldest.map(|(id, _)| id.clone()) else {
                    break;
                };
                if let Some(held) = index.marks.remove(&id) {
                    if index.emptied(held.game) {
                        games.push(held.game);
                    }
                    gone.push(id);
                }
            }
            let kept = named || index.within(origin, &self.bounds);
            if !kept {
                let own: Vec<String> = index.of(game).map(|(id, _)| id.clone()).collect();
                for id in own {
                    index.marks.remove(&id);
                    gone.push(id);
                }
                index.kept.remove(&game);
            }
            (kept, gone, games)
        };
        for id in &gone {
            say!("automatic save {id} gone: the server keeps as many as it may");
            remove(&self.file(id));
        }
        for game in games {
            self.dispose(game);
        }
        if !kept {
            return false;
        }
        let to = self.kept_file(game);
        let moved = create_dir_synced(&dir(&self.data))
            .and_then(|()| create_dir_synced(&journal::kept_dir(&self.data)))
            .and_then(|()| fs::rename(path, &to));
        if let Err(e) = moved {
            // Where it is it is found too, and the next start tries again.
            say!("game {game}: its journal is not kept apart: {e}");
        }
        // Its last save may have been dropped meanwhile.
        if !self.any(game) {
            self.held().kept.remove(&game);
            self.dispose(game);
        }
        true
    }

    /// The journal at `path` of the whole game named `game` is void for `why` (`journal::void`): kept
    /// for the game's saves, which may be from before what is wrong with it, or for the version that
    /// plays it; else moved to `<data>/void/`.
    pub(crate) fn void(&self, path: &Path, game: &str, why: &str) {
        let id = crate::fate::id(path).filter(|id| self.any(*id));
        if id.is_some_and(|id| self.keep(id, path)) {
            let (game, why) = (crate::shown(game, 64), crate::shown(why, 512));
            say!("game {game} void: {why}; its journal is kept for its saves");
            return;
        }
        void(&self.data, path, game, why);
    }

    /// Whether `token` is the token of `player`'s seat in game `game`, which stopped: the key of its
    /// automatic save.
    pub(crate) fn stopped(&self, game: u32, player: u8, token: Option<&str>) -> bool {
        let index = self.held();
        let opens = |token| Self::opens(&index, &format!("{game}-{player}"), token);
        index.kept.contains_key(&game) && token.is_some_and(opens)
    }

    /// The saves made or last loaded longer than the bound before `now_ms` go, but a running game's
    /// automatic ones.
    pub(crate) fn expire(&self, now_ms: u64) {
        let Some(kept) = self.bounds.kept else {
            return;
        };
        let kept = u64::try_from(kept.as_millis()).unwrap_or(u64::MAX);
        let expired: Vec<(String, u32)> = {
            let mut index = self.held();
            let old = |held: &Held| now_ms.saturating_sub(held.used_ms) >= kept;
            let expired = index.marks.iter();
            let expired = expired.filter(|(_, held)| old(held) && index.counts(held));
            let expired: Vec<_> = expired.map(|(id, held)| (id.clone(), held.game)).collect();
            for (id, _) in &expired {
                index.marks.remove(id);
            }
            expired
        };
        for (id, game) in expired {
            say!("save {id} expired ([limits] saved_game_ms)");
            remove(&self.file(&id));
            self.release([game]);
        }
    }

    /// At start, once the journals were restored: what a crash left goes. The marks whose game has no
    /// journal, the kept journals without a mark, the files a failed or cut short write left. None of
    /// it where a mark does not read: what it is of is not known.
    pub(crate) fn sweep(&self) {
        let dir = dir(&self.data);
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "part") {
                remove(&path);
            }
        }
        let open = crate::fate::journals(&journal::dir(&self.data)).unwrap_or_default();
        let open: Vec<u32> = open
            .iter()
            .filter_map(|path| crate::fate::id(path))
            .collect();
        let alone: Vec<String> = {
            let index = self.held();
            let gone =
                |held: &Held| !open.contains(&held.game) && !index.kept.contains_key(&held.game);
            let alone = index.marks.iter().filter(|(_, held)| gone(held));
            alone.map(|(id, _)| id.clone()).collect()
        };
        for id in alone {
            say!("save {id} gone: its game's journal is not there");
            self.held().marks.remove(&id);
            remove(&self.file(&id));
        }
        if marks(&self.data).1.is_empty() {
            let kept: Vec<u32> = self.held().kept.keys().copied().collect();
            self.release(kept);
        }
    }

    /// The games that have saves, how many each and where its journal lies (`h3-server check`).
    pub(crate) fn games(&self) -> Vec<(u32, usize, PathBuf)> {
        let mut games = BTreeMap::<u32, usize>::new();
        for held in self.held().marks.values() {
            *games.entry(held.game).or_default() += 1;
        }
        let there = |(game, saves)| (game, saves, self.journal(game));
        games.into_iter().map(there).collect()
    }
}

#[cfg(test)]
mod tests;
