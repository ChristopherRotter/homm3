//! A hosted whole game's end (E16 M7 T2; GAM-END-007), as a battle's (`game::finish`): once the
//! engine ended the game, its thread verifies it before it sends the ending command's frames. The
//! ruleset in memory must still hash to what it was compiled to, and the journal on disk, re-run
//! as `h3 adventure verify` re-runs a replay, must match each of its checkpoints and end in the
//! live game's day and state hash. The replay of a game that verifies is written to the archive as
//! the CLI's file (`h3_files::adventure`: the players' choices set, so that it verifies against
//! its map's import), whole or not at all ([`archive::write`]), listed if its creator let
//! spectators watch and no seat's account opted out; then its journal goes and the seats may
//! download it (`FetchReplay`). A replay that does not write keeps the journal, which the next
//! start re-runs and finishes at once. A game that does not verify is void: its journal moves to
//! `<data>/void/`, the replay as its journal holds it beside, the diagnosis in its first line,
//! and its replay is withheld. A host's custom map (E24 M8 T2c3a) is archived beside its replay
//! (`<id>.h3m`, before the replay's write; a shipped map's never), and its stored file goes with
//! the journal unless another journal names it (`host::Store`); a void game's journal keeps it.
//! Its seats then fetch the map with the replay (`FetchMap`, E24 M8 T2c3b): the file the game
//! verified against, as base64, unless it is a shipped map or past the server's bound.
//!
//! A game with saves (E24 M8, the second look; `crate::saves`) keeps its journal for them, and tells
//! no replay while one is left: [`finish`].
//!
//! Provisional (the M7 review list): the archive's file name (the offer, the game and a random
//! part, as a battle's), the replay's map named by its file's name, the void replay's name.

use std::fs;
use std::path::Path;

use h3_game::{Actor, EndReason};
use h3_kernel::hash::hash_of;
use h3_protocol::session::game::{GameEntry, GameSession};
use h3_protocol::upload;
use h3_sim::adventure::replay::{PlayerChoices, ReplayError};

use super::{MapOffer, host};
use crate::archive;
use crate::game::{Stores, os_u64};
use crate::journal::whole as journal;
use crate::journal::{Writer, create_dir};
use crate::registry::{Shared, lock};

/// Why a game does not verify: the diagnosis (which may name hashes: for the void directory, never
/// a log line), why without them (for the log), and the replay its journal holds, if it reads.
#[derive(Debug)]
struct Unverified {
    diagnosis: String,
    why: String,
    played: Option<String>,
}

impl Unverified {
    /// The same text for the diagnosis and the log, no replay.
    fn alike(why: String) -> Self {
        Self {
            diagnosis: why.clone(),
            why,
            played: None,
        }
    }
}

/// What became of an ended game, for its seats.
#[derive(Debug)]
pub(super) enum Finished {
    /// It verified: the replay's text, with, for a host's custom map, its file as base64 (E24 M8
    /// T2c3b: `FetchMap`; none for a shipped map or one past the server's bound).
    Published(String, Option<String>),
    /// It is void: its replay is withheld.
    Withheld,
    /// A save of it is kept, from which it may go on (E24 M8, the second look): its replay is held
    /// back, or none was made.
    Kept,
}

/// Game `game` of `offer` is over: verified, archived in the data directory `data` and its
/// journal removed, or void.
///
/// With saves (E24 M8, the second look): a game its last human left is not decided, and goes on from
/// any of its saves, the automatic ones too, so it is not archived, its journal kept for them. A
/// decided one's automatic saves go (nobody takes its last turn back); while a named one is left its
/// replay is archived closed, told to nobody, and its journal kept.
pub(super) fn finish(
    (offer, game, data): (&MapOffer, u32, &Path),
    (registry, stores): (&Shared, &Stores),
    session: &GameSession<'_>,
    journal: Writer,
) -> Finished {
    let journal_path = journal.path().to_path_buf();
    drop(journal);
    let saves = &stores.saves;
    let result = session.state().result();
    if result.is_some_and(|result| result.why == EndReason::NoHumanLeft) {
        if saves.keep(game, &journal_path) {
            eprintln!("h3-server: game {game} over, its players gone: kept for its saves");
            return Finished::Kept;
        }
    } else {
        saves.decided(game);
    }
    let saved = saves.any(game);
    let read = journal::read(&journal_path)
        .map_err(|e| Unverified::alike(format!("the journal does not read: {e}")));
    let verified = read.and_then(|read| verify(offer, (read, data), session));
    let unverified = match verified {
        Ok((text, hosted)) => {
            // Listed if its creator let spectators watch and no seat's account opted out (as a
            // battle's, E16 M3 T3; an account the log does not know cannot let it).
            let accounts = session.accounts();
            let mut logins = accounts.iter().map(|(_, login)| *login);
            let listed = session.watchable()
                && !saved
                && logins.all(|login| stores.accounts.get(login).is_some_and(|a| a.listed));
            let written = name(&offer.id, game).and_then(|name| {
                let path = archive::dir(data, listed).join(name);
                // A host's custom map beside its replay, before it (E24 M8 T2c3a): the replay's
                // write keeps it.
                if let Some((key, _)) = hosted {
                    let beside = path.with_extension("h3m");
                    let named = (key, offer.map.content_hash);
                    (stores.maps.beside(named, &beside))
                        .map_err(|e| crate::Error(format!("its map: {e}")))?;
                }
                archive::write(&path, &text)
                    .map(|()| path)
                    .map_err(|e| crate::Error(e.to_string()))
            });
            match written {
                Ok(path) => {
                    eprintln!("h3-server: game {game} over, replay {}", path.display());
                    if !(saved && saves.keep(game, &journal_path)) {
                        remove(&journal_path);
                        if let Some((key, _)) = hosted {
                            stores.maps.release(key);
                        }
                    }
                    lock(registry).archived(path, listed);
                }
                Err(e) => eprintln!(
                    "h3-server: game {game} over, its replay does not write ({}): its journal stays",
                    e.0
                ),
            }
            if saved {
                return Finished::Kept;
            }
            // The seats' copy (E24 M8 T2c3b): a custom map the server serves.
            let hash = offer.map.content_hash;
            let served = |(_, bytes): &Hosted| stores.maps.serves(hash, bytes.len());
            let map = hosted
                .filter(served)
                .map(|(_, bytes)| upload::encode(&bytes));
            return Finished::Published(text, map);
        }
        Err(unverified) => unverified,
    };
    if let Some(played) = &unverified.played {
        let dir = data.join("void");
        let written = name(&offer.id, game).and_then(|name| {
            let beside = dir.join(name);
            let text = format!("# void: {}\n{played}", unverified.diagnosis);
            create_dir(&dir)
                .and_then(|()| fs::write(&beside, text))
                .map(|()| beside)
                .map_err(|e| crate::Error(e.to_string()))
        });
        match written {
            Ok(beside) => eprintln!(
                "h3-server: game {game}: the replay as played is {}",
                beside.display()
            ),
            Err(e) => eprintln!("h3-server: game {game}: the replay as played: {}", e.0),
        }
    }
    saves.void(&journal_path, &game.to_string(), &unverified.why);
    Finished::Withheld
}

/// Removes the finished journal at `path`.
fn remove(path: &Path) {
    if let Err(e) = fs::remove_file(path) {
        eprintln!("h3-server: journal {}: {e}", path.display());
    }
}

/// A replay file's name for game `game` of the offer `offer`: a random part keeps it apart from
/// another game's of the same id after a restart.
fn name(offer: &str, game: u32) -> Result<String, crate::Error> {
    let random = os_u64()?;
    Ok(format!("{offer}-game{game}-{random:016x}.toml"))
}

/// A host's map as its game verified against it: its stored file's key and the file.
type Hosted = (host::Key, Vec<u8>);

/// Whether the ended game `session` verifies (E22 M1 T2, `h3-server check`): [`finish`]'s decision,
/// with nothing written. Its journal at `path` in the data directory `data`, read once more, with
/// the entries `lacks` a crash kept from it, which a start appends first. Why it is void
/// otherwise.
pub(super) fn judged(
    offer: &MapOffer,
    (path, data): (&Path, &Path),
    lacks: Vec<GameEntry>,
    session: &GameSession<'_>,
) -> Result<(), String> {
    let mut read = journal::read(path).map_err(|e| format!("the journal does not read: {e}"))?;
    read.entries.extend(lacks);
    verify(offer, (read, data), session)
        .map(|_| ())
        .map_err(|unverified| unverified.why)
}

/// Verifies the ended game `session` against its journal `read` back from the disk (the module's
/// text; its engine is this build's identity, `journal::read` takes no other's), a
/// host's map against its stored file in the data directory `data` (E24 M8 T2c1: missing or
/// another, the game is void): the replay as the CLI's file, and a host's map's key and file.
fn verify(
    offer: &MapOffer,
    (read, data): (journal::GameRead, &Path),
    session: &GameSession<'_>,
) -> Result<(String, Option<Hosted>), Unverified> {
    let rules = &offer.rules;
    let intact = hash_of(rules.core()) == rules.core().content_hash()
        && hash_of(rules.battle()) == rules.battle().content_hash()
        && hash_of(rules.adventure()) == rules.adventure().content_hash()
        && hash_of(rules.towns()) == rules.towns().content_hash();
    if !intact {
        return Err(Unverified::alike(String::from(
            "the ruleset in memory changed since it was compiled",
        )));
    }
    let hosted = match &read.start.map {
        Some(name) => {
            let kept = host::Key::parse(name)
                .and_then(|key| host::kept(data, key).map(|bytes| (key, bytes)));
            let Some(kept) = kept else {
                return Err(Unverified::alike(String::from(
                    "its stored map is missing or differs",
                )));
            };
            Some(kept)
        }
        None => None,
    };
    // The first line's replay holds the seed: its parser's errors stay out of the log.
    let mut replay =
        h3_files::adventure::parse_replay(&read.start.replay).map_err(|e| Unverified {
            diagnosis: format!("the journal's replay does not read: {e}"),
            why: String::from("the journal's replay does not read"),
            played: None,
        })?;
    for entry in read.entries {
        match entry {
            GameEntry::Command(actor, command) => replay.commands.push((actor, command)),
            GameEntry::Numbered(player, _, command) => {
                replay.commands.push((Actor::Player(player), command));
            }
            GameEntry::Checkpoint(hash) => replay.checkpoints.push(hash),
            GameEntry::Taken(_)
            | GameEntry::TakenBy(..)
            | GameEntry::Watchable
            | GameEntry::Started
            | GameEntry::Paused
            | GameEntry::Resumed
            | GameEntry::Elapsed(_)
            | GameEntry::Absent(..)
            | GameEntry::Back(_)
            | GameEntry::Begun(..)
            | GameEntry::Memory(..)
            | GameEntry::Loaded => {}
        }
    }
    // The hosted game's players over the map's import, so that the CLI verifies the file against
    // the map alone: the journal's first line holds them (E24 M8 T7b2a); one from before without a
    // computer's colour holds none, its players the offer's (every seat human, E16 M5 2a).
    if replay.players.is_empty() {
        replay.players = PlayerChoices::of(&offer.setup);
    }
    replay.final_day = session.state().day();
    replay.final_hash = session.state().state_hash();
    let text = h3_files::adventure::replay_to_toml(&replay)
        .map_err(|e| Unverified::alike(format!("the replay does not render: {e}")))?;
    replay
        .verify(rules, &offer.map, &offer.setup)
        .map_err(|e| Unverified {
            diagnosis: e.to_string(),
            why: why(&e),
            played: Some(text.clone()),
        })?;
    Ok((text, hosted))
}

/// Why a replay does not verify, for the log: a hash mismatch names its step, not its hashes.
fn why(error: &ReplayError) -> String {
    match error {
        ReplayError::HashMismatch { step, .. } => {
            format!("its re-run's state differs after {step} commands")
        }
        other => format!("its re-run: {other}"),
    }
}
