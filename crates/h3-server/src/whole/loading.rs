//! A whole game that goes on from a save (E24 M8, the second look; `docs/epics/E24-design-m8.md`
//! §8.63), made of a game in setup's load mode: the saved game's journal up to its mark re-run,
//! then a journal of its own that begins with the same lines, under the setup's id with tokens of
//! its own. The saved game's is not touched, whether it runs or not.
//!
//! - **What the new journal holds** ([`carried`]): the old first line with the new number, tokens,
//!   creator's address, row and names; of the other lines those the state and the computers'
//!   memories are made of, no seat's, no pause and no time counted; then who plays now and
//!   `Loaded` (`GameSession::loaded`). From there on it is an ordinary game waiting for its seats: a
//!   crash before they are taken leaves one that never started, which a start removes.
//! - **Judged before anyone is seated**: the lines re-run to the hash the mark holds, on this
//!   server's rules and the stored map; else the save is unreadable (`SaveUnreadable`), and the
//!   setup goes on. The journal is written whole or not at all, beside its host's map if one names it
//!   ([`journal::create_whole`]).

use std::path::Path;
use std::sync::Arc;

use h3_contracts::PlayerId;
use h3_protocol::map::game::offer_clock;
use h3_protocol::session::game::GameEntry;
use h3_protocol::wire::Refusal;
use h3_protocol::wire::game::MapOffer;
use h3_protocol::wire::setup::{BegunSetup, SetupHeroes};

use super::{Begin, Prepared, Restored, host, replayed};
use crate::fate::Restorer;
use crate::game::token;
use crate::journal::whole::{self as journal, GAME_JOURNAL_FORMAT_VERSION, GameRead, GameStart};
use crate::saves::Mark;

/// Who a loaded game is made for, as its setup says.
#[derive(Debug)]
pub(crate) struct For<'a> {
    /// The game's id, the setup's.
    pub game: u32,
    /// Where the setup was opened.
    pub origin: std::net::IpAddr,
    /// Its row in the lobby.
    pub begun: BegunSetup,
    /// The name of the slot that holds each colour, red first; empty for none.
    pub names: &'a [String],
    /// The colours the slots hold.
    pub held: &'a [u8],
}

/// Whether a save of game `game`, whose journal lies at `path`, loads on the server `with` as far as
/// its first line tells, no line re-run (a selection's check, and `h3-server check`'s): its engine,
/// its rules, its map there. What the load mode's rows show of the map's heroes; why not, for the
/// log.
pub(crate) fn selectable(
    with: &Restorer,
    (game, path): (u32, &Path),
) -> Result<SetupHeroes, String> {
    let start = journal::started(path)?;
    if start.game != game {
        return Err(String::from("its journal is another game's"));
    }
    match &start.map {
        // The offer's own map.
        None => {
            let offer = with.source(&start)?;
            keeps(&offer.id, offer.info.saves)?;
            replayed(&start, &offer.rules)?;
            Ok(offer.listed.1.clone())
        }
        Some(key) => {
            let rules = with.hosts.iter().find(|r| r.config.id == start.offer);
            let rules = rules
                .ok_or_else(|| format!("the server has no host rules `{}` now", start.offer))?;
            keeps(&start.offer, rules.config.saves)?;
            replayed(&start, &rules.rules)?;
            let bytes = host::Key::parse(key).and_then(|key| host::kept(&with.server.data, key));
            let bytes =
                bytes.ok_or_else(|| String::from("its stored map is missing or another"))?;
            let raw = h3_map::read(&bytes, &h3_map::Limits::default());
            raw.map(|raw| super::begin::heroes(&raw))
                .map_err(|e| format!("its stored map: {e}"))
        }
    }
}

/// Whether the games of the offer or the rules `id` have saves (`saves`), as the operator has it now.
fn keeps(id: &str, saves: bool) -> Result<(), String> {
    if saves {
        Ok(())
    } else {
        Err(format!("`{id}` keeps no saves now"))
    }
}

/// The entries of a saved game a loaded one begins with: the commands and their hashes, the
/// computers' memories.
fn carried(entries: Vec<GameEntry>) -> Vec<GameEntry> {
    let carries = |entry: &GameEntry| match entry {
        GameEntry::Command(..)
        | GameEntry::Numbered(..)
        | GameEntry::Checkpoint(_)
        | GameEntry::Memory(..) => true,
        GameEntry::Taken(_)
        | GameEntry::TakenBy(..)
        | GameEntry::Watchable
        | GameEntry::Started
        | GameEntry::Paused
        | GameEntry::Resumed
        | GameEntry::Elapsed(_)
        | GameEntry::Absent(..)
        | GameEntry::Back(_)
        | GameEntry::Begun(_)
        | GameEntry::Loaded => false,
    };
    entries.into_iter().filter(carries).collect()
}

impl Prepared {
    /// The game made for `made` that goes on from the save `mark`, whose game's journal lies at
    /// `path`: its own journal written, ready to be hosted with each held colour's player to seat
    /// (its index with its colour). Why not, told the log and the host as `SaveUnreadable`.
    pub(crate) fn loaded(
        with: &Restorer,
        (mark, path): (&Mark, &Path),
        made: For<'_>,
    ) -> Result<(Self, Vec<(u8, u8)>), String> {
        let read = journal::read_to(path, Some(mark.bytes))?;
        let offer = with.source(&read.start)?;
        keeps(&offer.id, offer.info.saves)?;
        let entries = carried(read.entries);
        let old = read.start.clone();
        let host = (&with.server, &with.limits, with.stores.clone());
        let read = GameRead { entries, ..read };
        let mut game = Self::restored(Arc::clone(&offer), path, read, host, None)?;
        let Begin::Restored(mut lines) = std::mem::replace(&mut game.begin, Begin::New) else {
            return Err(String::from("no journal"));
        };
        // Its players by index, each with its colour: the held ones are its humans.
        let colours = offer.setup.players.iter().map(|player| player.colour);
        let players: Vec<(u8, u8)> = (0..=u8::MAX).zip(colours).collect();
        let seats: Vec<(u8, u8)> = (players.iter().copied())
            .filter(|(_, colour)| made.held.contains(colour))
            .collect();
        let name = |&(_, colour): &(u8, u8)| made.names.get(usize::from(colour)).cloned();
        game.names = players
            .iter()
            .map(|p| name(p).unwrap_or_default())
            .collect();
        game.game = made.game;
        game.options.game = made.game;
        game.origin = made.origin;
        game.begun = Some(made.begun);
        game.tokens = (players.iter().map(|_| token()))
            .collect::<Result<_, _>>()
            .map_err(|e| e.0)?;
        // Re-run to the save's moment, then made theirs.
        let session = game.rerun(&offer, &lines)?;
        let hash = format!("{:#018x}", session.state().state_hash());
        if hash != mark.hash {
            return Err(String::from(
                "its journal does not re-run to what was saved",
            ));
        }
        let humans: Vec<PlayerId> = seats.iter().map(|(p, _)| PlayerId::new(*p)).collect();
        let mut session = session.loaded(&humans).map_err(|e| e.to_string())?;
        if session.over() {
            return Err(String::from("its game is over with these players"));
        }
        lines.entries.extend(session.drain_entries());
        drop(session);
        let start = GameStart {
            format: GAME_JOURNAL_FORMAT_VERSION,
            game: game.game,
            origin: game.origin,
            tokens: game.tokens.clone(),
            setup: game.begun.clone(),
            names: game.names.clone(),
            loaded: Some(journal::LoadedFrom {
                game: mark.game,
                bytes: mark.bytes,
            }),
            ..old
        };
        let ids = &game.stores.ids;
        (ids.reach(game.game)).map_err(|e| format!("game {}'s id: {e}", game.game))?;
        let data = &with.server.data;
        let write = || {
            journal::create_whole(data, &start, &lines.entries)
                .map_err(|e| format!("its journal: {e}"))
        };
        // Its host's map with it, as one step against its removal (`create`).
        let written = match &game.host {
            Some((key, _)) => {
                let bytes = host::kept(data, *key)
                    .ok_or_else(|| String::from("its stored map is missing or another"))?;
                game.stores.maps.keep((*key, &bytes[..]), write)
            }
            None => write(),
        };
        let (path, complete) = written?;
        game.begin = Begin::Restored(Restored {
            path,
            complete,
            loaded: true,
            ..lines
        });
        Ok((game, seats))
    }

    /// What the lobby lists of it once its setup's `seats` (each player with its colour) are its:
    /// its offer with its own clock, and the players that are the computer's.
    pub(crate) fn listed(&self, seats: &[(u8, u8)]) -> (MapOffer, Vec<u8>) {
        let info = &self.offer.info;
        let players = (0..=u8::MAX).take(info.players.len());
        let computers = players.filter(|player| seats.iter().all(|(seat, _)| seat != player));
        let offer = MapOffer {
            clock: offer_clock(&self.options.clock),
            ..info.clone()
        };
        (offer, computers.collect())
    }

    /// Its game does not come to be after all: the journal [`Prepared::loaded`] wrote goes.
    pub(crate) fn dropped(self) {
        if let Begin::Restored(Restored { path, .. }) = &self.begin {
            if let Err(e) = std::fs::remove_file(path) {
                eprintln!("h3-server: journal {}: {e}", path.display());
            }
            self.released();
        }
    }
}

/// `SaveUnreadable`, `why` told the log.
pub(crate) fn unreadable(game: u32) -> impl Fn(String) -> Refusal {
    move |why| {
        let why = crate::shown(&why, 512);
        eprintln!("h3-server: setup {game}: its save does not load: {why}");
        Refusal::SaveUnreadable
    }
}
