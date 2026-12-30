//! The lobby (E16 M2 T1): the server's offers and its hosted games, sans I/O. The host keeps one
//! per server: it answers `ListGames`, creates a game for `CreateGame` within the limits, and
//! hears from each game's session where the game is ([`crate::session::Session::phase`],
//! `open_seats` and `takes_spectators`) and, from the host, the display names of the accounts its
//! seats belong to (E16 M3 T3). The games themselves run in their own sessions. Since E16 M5 T9a
//! it lists the server's map offers and its whole games too, under the same limits and ids, since
//! E24 M8 T2c2b the server's rules for hosts' maps, and since E24 M8 T7b1 its games in setup
//! (design-m8 §8.42: counted as a whole game's creation, waiting until Begin). Since the third look
//! (§8.70) it knows of which games a lobby in its load mode, or the game that came of one, holds
//! saves ([`Lobby::loading`], [`Lobby::loads`]): its host leaves such a game out of the list while
//! nobody is in it.
//!
//! Provisional (E16 M2 T1): game ids counted from 1 and never reused; the limits count the games
//! that are not over, in total and per origin (the host's notion of where a request came from: a
//! client's address); a game stays listed until the host removes it; a restored game is listed
//! again without the limits' check (M2 T2).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use crate::wire::game::{HostRules, MapGameInfo, MapOffer, SeatKind, SeatedPlayer};
use crate::wire::setup::{BegunSetup, SetupInfo};
use crate::wire::{GameInfo, Offer, Phase, Refusal, Seat, Seated, ServerMessage};

/// How many games may be open (not over) at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// In total.
    pub games: usize,
    /// Per origin.
    pub games_per_origin: usize,
}

/// A listed game: a battle's or a whole game's (E16 M5 T9a), or a game in setup (E24 M8 T7b1).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Listed {
    Battle(GameInfo),
    Map(MapGameInfo),
    Setup(SetupInfo),
}

impl Listed {
    /// Where it is: a game in setup waits (for its Begin).
    const fn phase(&self) -> Phase {
        match self {
            Self::Battle(info) => info.phase,
            Self::Map(info) => info.phase,
            Self::Setup(_) => Phase::Waiting,
        }
    }
}

/// A listed game and where its creation came from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry<O> {
    origin: O,
    info: Listed,
    /// The games whose saves its load mode's list holds; once it began, the one it goes on from.
    loads: BTreeSet<u32>,
}

impl<O> Entry<O> {
    /// A game listed that loads nothing.
    const fn new(origin: O, info: Listed) -> Self {
        Self {
            origin,
            info,
            loads: BTreeSet::new(),
        }
    }
}

/// The server's offers and games; `O` names where a request came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lobby<O> {
    offers: Vec<Offer>,
    /// The map offers (E16 M5 T9a).
    maps: Vec<MapOffer>,
    /// The rules for hosts' maps (E24 M8 T2c2b).
    host_rules: Vec<HostRules>,
    limits: Limits,
    games: BTreeMap<u32, Entry<O>>,
    /// The last id handed out.
    last: u32,
    /// Whether the server drains (E16 M2 T5a): no new game.
    draining: bool,
}

impl<O: Ord> Lobby<O> {
    /// A lobby for the battles' `offers`, the whole games' `maps` (E16 M5 T9a) and the rules for
    /// hosts' maps `host_rules` (E24 M8 T2c2b), with no games.
    pub fn new(
        (offers, maps, host_rules): (Vec<Offer>, Vec<MapOffer>, Vec<HostRules>),
        limits: Limits,
    ) -> Self {
        Self {
            offers,
            maps,
            host_rules,
            limits,
            games: BTreeMap::new(),
            last: 0,
            draining: false,
        }
    }

    /// The server drains (E16 M2 T5a): every creation from now on is refused (`Draining`); the
    /// listed games go on.
    pub const fn drain(&mut self) {
        self.draining = true;
    }

    /// How many listed games wait or run (E16 M2 T5a): a draining server stops at none. A paused
    /// game and one that is over do not count.
    pub fn in_play(&self) -> usize {
        let playing = |e: &&Entry<O>| matches!(e.info.phase(), Phase::Waiting | Phase::Running);
        self.games.values().filter(playing).count()
    }

    /// How many listed games a draining server waits for (E16 M5 T9b): the battles in play and
    /// the whole games that wait, the games in setup (E24 M8 T7b1: a drain ends them). A running
    /// whole game may last days: it plays on until it ends (E16 M7 T2) or the server stops, which
    /// keeps its journal for the next start.
    pub fn to_end(&self) -> usize {
        let ends = |e: &&Entry<O>| match &e.info {
            Listed::Battle(info) => matches!(info.phase, Phase::Waiting | Phase::Running),
            Listed::Map(info) => info.phase == Phase::Waiting,
            Listed::Setup(_) => true,
        };
        self.games.values().filter(ends).count()
    }

    /// Whether the game `game`, over with no connection in it, may stay for a seat that was away at
    /// its end (E24 M8 T8b; design-m8 §8.50): while the lobby lists fewer games that are over and
    /// older (by id) than it takes games, in total and of its origin. A game over counts for no
    /// creation, so without this bound one origin's ended games would pile up for as long as they
    /// may stay.
    pub fn may_stay(&self, game: u32) -> bool {
        let Some(origin) = self.origin(game) else {
            return false;
        };
        let older = self.games.range(..game).map(|(_, entry)| entry);
        let over = older.filter(|e| e.info.phase() == Phase::Over);
        let (total, here) = over.fold((0, 0), |(total, here), e| {
            (total + 1, here + usize::from(e.origin == *origin))
        });
        total < self.limits.games && here < self.limits.games_per_origin
    }

    /// The answer to `ListGames`: the offers and the games, by id; the map offers and the whole
    /// games, by id (E16 M5 T9a); the rules for hosts' maps (E24 M8 T2c2b); the games in setup,
    /// by id (E24 M8 T7b1).
    pub fn list(&self, seq: u32) -> ServerMessage {
        let (mut games, mut map_games, mut setups) = (Vec::new(), Vec::new(), Vec::new());
        for entry in self.games.values() {
            match &entry.info {
                Listed::Battle(info) => games.push(info.clone()),
                Listed::Map(info) => map_games.push(info.clone()),
                Listed::Setup(info) => setups.push(info.clone()),
            }
        }
        ServerMessage::Games {
            seq,
            offers: self.offers.clone(),
            games,
            maps: self.maps.clone(),
            host_rules: self.host_rules.clone(),
            map_games,
            setups,
        }
    }

    /// The next game's id for `origin`, within the limits: the games that are not over, in total
    /// and, with `per_origin`, from `origin`.
    fn next(&self, origin: &O, per_origin: bool) -> Result<u32, Refusal> {
        let open = self
            .games
            .values()
            .filter(|e| e.info.phase() != Phase::Over);
        let (total, here) = open.fold((0, 0), |(total, here), e| {
            (total + 1, here + usize::from(e.origin == *origin))
        });
        let room =
            total < self.limits.games && (!per_origin || here < self.limits.games_per_origin);
        (self.last.checked_add(1))
            .filter(|_| room)
            .ok_or(Refusal::TooManyGames)
    }

    /// Creates a game of the offer `offer` for `origin`, whose creator takes `seat`, listed as
    /// taking spectators or not (`spectators`, E16 M2 T4c): the game's id and the offer's index,
    /// or why not. A spectator creates nothing; a draining server, an offer it does not have, a
    /// seat its bot plays, or a full server or origin, is refused.
    pub fn create(
        &mut self,
        origin: O,
        offer: &str,
        seat: Seat,
        spectators: bool,
    ) -> Result<(u32, usize), Refusal> {
        if seat == Seat::Spectator {
            return Err(Refusal::NoSpectators);
        }
        if self.draining {
            return Err(Refusal::Draining);
        }
        let (index, found) = self
            .offers
            .iter()
            .enumerate()
            .find(|(_, o)| o.id == offer)
            .ok_or(Refusal::NoSuchOffer)?;
        if found.bots.contains(&seat) {
            return Err(Refusal::SeatTaken);
        }
        let game = self.next(&origin, true)?;
        self.last = game;
        let info = GameInfo {
            game,
            offer: found.id.clone(),
            phase: Phase::Waiting,
            open: [Seat::Attacker, Seat::Defender]
                .into_iter()
                .filter(|s| !found.bots.contains(s))
                .collect(),
            spectators,
            seated: Vec::new(),
            ladder: None,
        };
        let info = Listed::Battle(info);
        self.games.insert(game, Entry::new(origin, info));
        Ok((game, index))
    }

    /// Creates a whole game of the map offer `offer` for `origin`, whose creator takes `player`'s
    /// seat and names the players the server's computer plays (`computers`, E24 M8 T4b): the
    /// game's id and the offer's index, or why not. A draining server, an offer it does not have,
    /// a player the map does not have or no human may play (`NoSuchSeat`), computers that are not
    /// other players of the map the computer may play, each once (`BadComputers`), or a full server
    /// or origin, is refused. Every human's seat
    /// is open until taken. It is listed as taking spectators if `spectators` (E16 M5 T22a: its
    /// creator's setting on a server that takes them).
    pub fn create_map(
        &mut self,
        origin: O,
        (offer, player, computers): (&str, u8, &[u8]),
        spectators: bool,
    ) -> Result<(u32, usize), Refusal> {
        if self.draining {
            return Err(Refusal::Draining);
        }
        let (index, found) = (self.maps.iter().enumerate())
            .find(|(_, o)| o.id == offer)
            .ok_or(Refusal::NoSuchOffer)?;
        let open = seats(&found.kinds, player, computers)?;
        let game = self.next(&origin, true)?;
        self.last = game;
        let info = MapGameInfo {
            game,
            offer: found.id.clone(),
            clock: found.clock,
            phase: Phase::Waiting,
            open,
            seated: Vec::new(),
            spectators,
            setup: None,
        };
        let info = Listed::Map(info);
        self.games.insert(game, Entry::new(origin, info));
        Ok((game, index))
    }

    /// Creates a whole game of a host's map (E24 M8 T2c1; ADR-0018 point 11 as amended), whose
    /// creator at `origin` takes `player`'s seat and names the players the server's computer plays
    /// (`computers`, E24 M8 T4b): as [`Lobby::create_map`], its offer `map` (the host's rules' id
    /// and the host's map) not among the lobby's map offers. The game's id, or why not.
    /// *Provisional*: what the lobby's list says of such a game is E24 M8 T4's and T7's.
    pub fn create_hosted(
        &mut self,
        origin: O,
        (map, player, computers): (&MapOffer, u8, &[u8]),
        spectators: bool,
    ) -> Result<u32, Refusal> {
        if self.draining {
            return Err(Refusal::Draining);
        }
        let open = seats(&map.kinds, player, computers)?;
        let game = self.next(&origin, true)?;
        self.last = game;
        let info = MapGameInfo {
            game,
            offer: map.id.clone(),
            clock: map.clock,
            phase: Phase::Waiting,
            open,
            seated: Vec::new(),
            spectators,
            setup: None,
        };
        let info = Listed::Map(info);
        self.games.insert(game, Entry::new(origin, info));
        Ok(game)
    }

    /// Opens a game in setup for `origin` (E24 M8 T7b1; design-m8 §8.42) on the rules for hosts'
    /// maps `rules`, named `name`, its host's slot named `host`: the game's id and the rules'
    /// difficulty (the setup's first; [`Lobby::turn_ms`] its first duration), or why not. A draining server, rules it does not have
    /// (`NoSuchRules`), or a full server or origin (counted as a whole game's creation), is
    /// refused. It is listed with its host's slot taken (its opening is the game's first message).
    pub fn create_setup(
        &mut self,
        origin: O,
        (rules, name, host): (&str, &str, &str),
    ) -> Result<(u32, u8), Refusal> {
        if self.draining {
            return Err(Refusal::Draining);
        }
        let found = (self.host_rules.iter())
            .find(|r| r.id == rules)
            .ok_or(Refusal::NoSuchRules)?;
        let difficulty = found.difficulty;
        let game = self.next(&origin, true)?;
        self.last = game;
        let info = SetupInfo {
            game,
            name: String::from(name),
            rules: String::from(rules),
            host: String::from(host),
            slots: 1,
            full: false,
        };
        let info = Listed::Setup(info);
        self.games.insert(game, Entry::new(origin, info));
        Ok((game, difficulty))
    }

    /// A turn's time under the rules for hosts' maps `rules` (E24 M8 T9): none unlimited, or for
    /// rules it does not have.
    pub fn turn_ms(&self, rules: &str) -> Option<u32> {
        let found = self.host_rules.iter().find(|r| r.id == rules)?;
        found.clock.turn_ms
    }

    /// The game in setup `game` begins (E24 M8 T7b2b; design-m8 §8.44): listed from now on under its
    /// id as a whole game of the host's map `map`, the players `computers` the server's computer's,
    /// as [`Lobby::create_hosted`] lists one, every human's seat open until its slot is seated; it
    /// counts for the origin that opened it. Its row as a setup stays with it (v152: its name, its
    /// host's and the slots seated), returned for its journal. `NoSuchGame` for a game not in
    /// setup, `Draining` on a draining server; nothing changed then.
    pub fn begin_setup(
        &mut self,
        game: u32,
        (map, computers): (&MapOffer, &[u8]),
    ) -> Result<BegunSetup, Refusal> {
        if self.draining {
            return Err(Refusal::Draining);
        }
        let entry = self.games.get_mut(&game).ok_or(Refusal::NoSuchGame)?;
        let Listed::Setup(setup) = &entry.info else {
            return Err(Refusal::NoSuchGame);
        };
        let open: Vec<u8> = (0..=u8::MAX)
            .take(map.players.len())
            .filter(|p| !computers.contains(p))
            .collect();
        let begun = BegunSetup {
            name: setup.name.clone(),
            host: setup.host.clone(),
            slots: u8::try_from(open.len()).unwrap_or(u8::MAX),
        };
        entry.info = Listed::Map(MapGameInfo {
            game,
            offer: map.id.clone(),
            clock: map.clock,
            phase: Phase::Waiting,
            open,
            seated: Vec::new(),
            spectators: false,
            setup: Some(begun.clone()),
        });
        Ok(begun)
    }

    /// The origin game `game` counts for, if it is listed (E24 M8 T7b2b).
    pub fn origin(&self, game: u32) -> Option<&O> {
        self.games.get(&game).map(|entry| &entry.origin)
    }

    /// Creates a game of `ladder`'s match (E16 M4 T2) from its pool's `offer`, as `origin` (the
    /// server's own): its id, or why not. A draining server or a full one is refused; the limit
    /// per origin does not apply (a match is no client's creation). Its seats belong to the two
    /// accounts from the start, so none is open.
    pub fn create_ranked(
        &mut self,
        origin: O,
        (offer, ladder): (&str, &str),
        spectators: bool,
    ) -> Result<u32, Refusal> {
        if self.draining {
            return Err(Refusal::Draining);
        }
        let game = self.next(&origin, false)?;
        self.last = game;
        let info = GameInfo {
            game,
            offer: String::from(offer),
            phase: Phase::Waiting,
            open: Vec::new(),
            spectators,
            seated: Vec::new(),
            ladder: Some(String::from(ladder)),
        };
        let info = Listed::Battle(info);
        self.games.insert(game, Entry::new(origin, info));
        Ok(game)
    }

    /// Where game `game` is now, as its session reports it: its phase, its open seats and whether
    /// it takes spectators. A whole game is not changed.
    pub fn update(&mut self, game: u32, (phase, open, spectators): (Phase, Vec<Seat>, bool)) {
        if let Some(Listed::Battle(info)) = self.games.get_mut(&game).map(|e| &mut e.info) {
            info.phase = phase;
            info.open = open;
            info.spectators = spectators;
        }
    }

    /// Where the whole game `game` is now, as its session reports it (E16 M5 T9a): its phase, its
    /// open seats and whether it takes spectators (E16 M5 T22b: its host's `SetSpectators` until
    /// the start). A battle is not changed.
    pub fn update_map(&mut self, game: u32, (phase, open, spectators): (Phase, Vec<u8>, bool)) {
        if let Some(Listed::Map(info)) = self.games.get_mut(&game).map(|e| &mut e.info) {
            info.phase = phase;
            info.open = open;
            info.spectators = spectators;
        }
    }

    /// What the lobby lists of the game in setup `game` now (E24 M8 T7b1), as its thread reports
    /// it. Another game is not changed.
    pub fn update_setup(&mut self, game: u32, info: SetupInfo) {
        if let Some(Listed::Setup(listed)) = self.games.get_mut(&game).map(|e| &mut e.info) {
            *listed = info;
        }
    }

    /// The game `game`, in setup in its load mode or begun from it, loads saves of the games `loads`
    /// (E24 M8, the third look): replaces what was said before.
    pub fn loading(&mut self, game: u32, loads: BTreeSet<u32>) {
        if let Some(entry) = self.games.get_mut(&game) {
            entry.loads = loads;
        }
    }

    /// Whether a listed game loads a save of game `game` ([`Lobby::loading`]).
    pub fn loads(&self, game: u32) -> bool {
        self.games.values().any(|e| e.loads.contains(&game))
    }

    /// The seats of game `game` that belong to accounts, with the accounts' display names (E16 M3
    /// T3), as the host knows them. A whole game is not changed.
    pub fn seat(&mut self, game: u32, seated: Vec<Seated>) {
        if let Some(Listed::Battle(info)) = self.games.get_mut(&game).map(|e| &mut e.info) {
            info.seated = seated;
        }
    }

    /// The seats of the whole game `game` that belong to accounts, with the accounts' display
    /// names (E16 M5 T9a). A battle is not changed.
    pub fn seat_map(&mut self, game: u32, seated: Vec<SeatedPlayer>) {
        if let Some(Listed::Map(info)) = self.games.get_mut(&game).map(|e| &mut e.info) {
            info.seated = seated;
        }
    }

    /// Lists again a game a restart restored from its journal (E16 M2 T2), as `origin` created it;
    /// the ids handed out after it are higher. It is not checked against the limits (it was within
    /// them when it was created) and counts for every creation after.
    pub fn reopen(&mut self, origin: O, info: GameInfo) {
        let game = info.game;
        self.last = self.last.max(game);
        let info = Listed::Battle(info);
        self.games.insert(game, Entry::new(origin, info));
    }

    /// Lists again a whole game a restart restored from its journal (E16 M5 T9b), as `origin`
    /// created it, as [`Lobby::reopen`] lists a battle.
    pub fn reopen_map(&mut self, origin: O, info: MapGameInfo) {
        let game = info.game;
        self.last = self.last.max(game);
        let info = Listed::Map(info);
        self.games.insert(game, Entry::new(origin, info));
    }

    /// The ids up to `last` were handed out before (E16 M4 T3b: in the server's earlier lives):
    /// the ids handed out after are higher.
    pub fn skip(&mut self, last: u32) {
        self.last = self.last.max(last);
    }

    /// Game `game` is gone.
    pub fn remove(&mut self, game: u32) {
        self.games.remove(&game);
    }

    /// Whether game `game` is listed.
    pub fn contains(&self, game: u32) -> bool {
        self.games.contains_key(&game)
    }

    /// Whether game `game` is listed in setup (E24 M8 T7b1): what `JoinSetup` may join.
    pub fn in_setup(&self, game: u32) -> bool {
        matches!(
            self.games.get(&game).map(|e| &e.info),
            Some(Listed::Setup(_))
        )
    }
}

/// A new whole game's open seats among its players of these `kinds`, the creator's `player`'s
/// among them, once `computers` are the server's (E24 M8 T4b): every player but those and, since
/// E24 M8 T10 (MCL-Q100, the original's), those no human may play, the computer's whether named or
/// not. `NoSuchSeat` for a creator's player the map does not have or no human may play,
/// `BadComputers` for a computer that is not another player of the map, one only a human may play,
/// or one named twice.
fn seats(kinds: &[SeatKind], player: u8, computers: &[u8]) -> Result<Vec<u8>, Refusal> {
    let kind = |player: u8| kinds.get(usize::from(player)).copied();
    if kind(player).is_none_or(|kind| kind == SeatKind::Computer) {
        return Err(Refusal::NoSuchSeat);
    }
    for (i, &computer) in computers.iter().enumerate() {
        let twice = computers[..i].contains(&computer);
        let takes = kind(computer).is_some_and(|kind| kind != SeatKind::Human);
        if twice || computer == player || !takes {
            return Err(Refusal::BadComputers);
        }
    }
    let seats = (0..=u8::MAX).zip(kinds);
    Ok(seats
        .filter(|(p, kind)| **kind != SeatKind::Computer && !computers.contains(p))
        .map(|(p, _)| p)
        .collect())
}
