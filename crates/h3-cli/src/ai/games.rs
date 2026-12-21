//! The resumable run of many whole games (E31 T5e1's, shared with `h3 ai duel` since T7b2): one
//! game per worker thread at a time, each game's result a file of its own.
//!
//! A result is written whole once its game is done (a temporary file renamed); a run plays only
//! the games without one, so a stopped run (the VM's restart, the user's stop) goes on where it
//! was. A game's marker (`<result>.started`, its starts counted) is written before it plays and
//! removed with its result: a game started twice without a result is recorded `lost` (it took its
//! process down twice), a panic is its game's result, and a game still playing after the hang
//! limit is recorded `hung` and ends the run (its thread cannot be stopped; the next run goes on,
//! the other started games again).

use std::collections::BTreeMap;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::sweep::Outcome;

/// The games of a run, by index.
pub trait Games: Send + Sync + 'static {
    /// A game's result, its file's content.
    type Result: Serialize + Send + 'static;

    /// How many games there are.
    fn count(&self) -> usize;

    /// The file of game `index`'s result (its folder exists).
    fn path(&self, index: usize) -> &Path;

    /// Game `index` played.
    fn play(&self, index: usize) -> Self::Result;

    /// The result of game `index` when it did not play to one: its identity, `outcome` and why.
    fn unplayed(&self, index: usize, outcome: Outcome, note: String) -> Self::Result;

    /// A result's line on the standard error, without the run's count.
    fn line(&self, result: &Self::Result) -> String;
}

/// A worker's word to the run.
enum Word<R> {
    Started(usize),
    Done(usize, Box<R>),
}

/// Plays `games` on `threads` threads (at least one), each result written as its game ends; gives
/// how many were played.
///
/// # Errors
///
/// A result that cannot be written, or a game that played longer than `hang_s` seconds (recorded;
/// the run then ends with its other games unfinished).
pub fn run<G: Games>(games: G, threads: usize, hang_s: u64) -> Result<usize, String> {
    let games = Arc::new(games);
    let next = Arc::new(AtomicUsize::new(0));
    let (to_run, words) = mpsc::channel();
    for _ in 0..threads.max(1) {
        let (games, next, to_run) = (Arc::clone(&games), Arc::clone(&next), to_run.clone());
        thread::spawn(move || {
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                if index >= games.count() || to_run.send(Word::Started(index)).is_err() {
                    break;
                }
                let result = start_and_play(&*games, index);
                if to_run.send(Word::Done(index, Box::new(result))).is_err() {
                    break;
                }
            }
        });
    }
    drop(to_run);
    let mut played = 0;
    let mut running = BTreeMap::new();
    let hang = Duration::from_secs(hang_s);
    loop {
        match words.recv_timeout(Duration::from_secs(1)) {
            Ok(Word::Started(index)) => {
                running.insert(index, Instant::now());
            }
            Ok(Word::Done(index, result)) => {
                running.remove(&index);
                write_result(games.path(index), &*result)?;
                played += 1;
                eprintln!("{} ({played}/{})", games.line(&result), games.count());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if let Some((&index, _)) = running.iter().find(|(_, at)| at.elapsed() > hang) {
            let note = format!("still playing after {hang_s} s");
            let path = games.path(index);
            write_result(path, &games.unplayed(index, Outcome::Hung, note))?;
            return Err(format!(
                "{}: hung (recorded; run again to go on with the other games)",
                path.display()
            ));
        }
    }
    Ok(played)
}

/// Game `index` played after its marker, or recorded `lost` when it was started twice already; a
/// panic recorded as the game's result.
fn start_and_play<G: Games>(games: &G, index: usize) -> G::Result {
    let marker = marker(games.path(index));
    let starts: u32 = (fs::read_to_string(&marker).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0);
    if starts >= 2 {
        let note = format!("started {starts} times without a result");
        return games.unplayed(index, Outcome::Lost, note);
    }
    if let Err(e) = fs::write(&marker, format!("{}\n", starts + 1)) {
        let note = format!("{}: {e}", marker.display());
        return games.unplayed(index, Outcome::Unplayable, note);
    }
    let played = catch_unwind(AssertUnwindSafe(|| games.play(index)));
    played.unwrap_or_else(|panic| {
        let message = (panic.downcast_ref::<String>().cloned())
            .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default();
        games.unplayed(index, Outcome::Panicked, message)
    })
}

/// A game's marker, beside its result's file.
fn marker(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".started");
    PathBuf::from(name)
}

/// `result` written whole as `path` (a temporary file renamed), its marker removed.
fn write_result<R: Serialize>(path: &Path, result: &R) -> Result<(), String> {
    let text = toml::to_string(result).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, text).map_err(|e| format!("{}: {e}", path.display()))?;
    fs::rename(&temporary, path).map_err(|e| format!("{}: {e}", path.display()))?;
    // A marker left behind only makes the next run count one start more.
    let _ = fs::remove_file(marker(path));
    Ok(())
}

/// The results under `out`, its subfolders' too, in path order.
///
/// # Errors
///
/// A result file that cannot be read or does not parse.
pub fn results<R: DeserializeOwned>(out: &Path) -> Result<Vec<R>, String> {
    let mut files = Vec::new();
    let mut folders = vec![out.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "toml") {
                files.push(path);
            }
        }
    }
    files.sort();
    (files.iter())
        .map(|path| {
            let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect()
}
