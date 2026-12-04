//! The hot seat's session in-process (E24 M5 T3a; the user's cut of T3 at its start: the session
//! headless here, the window's End Turn and the view's switch T3b's): the game the shell began
//! ([`Game`]) hosted by `h3-protocol`'s whole-game session (`GameSession::start`: the host holds
//! every seat at once), a [`Seat`] per player of the map, each human's by its colour's hot-seat
//! name.
//!
//! - **The frames folded:** every frame the session sends a player is read (`ServerMessage`) and
//!   folded into that seat's own view, as a client keeps its `GameObservation`: a
//!   `GameSnapshot` the view, a `GameEvents` folded event by event
//!   (`GameObservation::fold`), a `GameReveal` after them (`GameObservation::reveal`), a
//!   `GameTurn` the commands the seat may give now (none since the last `GameEvents` else: the
//!   session tells every player each accepted command's events, then each that may act its turn),
//!   a `GameClock` the seat's clock. Each seat's messages are numbered from 1 without a gap; a gap
//!   is an error. A battle's own `Snapshot` is numbered but not folded: the battle is its battle
//!   seat's (below), the view's `battle` stays none and its events change nothing but the
//!   battle's end (`GameObservation::fold`); at the end of a human's own battle its view is the
//!   engine's projection again (`BattleEnded` carries no survivors: SRV-STUB-9).
//! - **The turn:** the human who may act ([`HotSeat::turn`]: the one whose level-up holds the
//!   game, a battle's defender that won outside its turn, else the one whose turn runs; in its
//!   battle its legal commands are the battle's); its End Turn ([`HotSeat::end_turn`]) and its
//!   other commands ([`HotSeat::play`], refused for any other player) are played as its
//!   (`GameSession::play`, numbered by the host). **A computer colour's turn ends at once**
//!   (`MCL-STUB-5`, the user at M5 T0, lifted by E31's increment 2): whenever a computer may act
//!   after a command, the host ends its turn for it (an open decision of its answered first with
//!   the engine's default), until a human's turn runs.
//! - **A human's battle** (E24 M5 T6a, design §5.33: a walk's or an answer's battle against a
//!   monster, guards or a neutral): from the `GameEvents` whose `BattleStarted` opens a battle with
//!   a side of the human's, the host keeps that player's messages; [`HotSeat::battle`] gives a
//!   battle client's seat (`h3_battle_client::game_seat::GameSeat`) fed with them, and each host
//!   pass ([`HotSeat::serve`]) plays what the seat sent and hands it what came since. The unowned
//!   side's turns are the system actor's, chosen by the original's battle AI (all-seeing,
//!   `h3_battle_ai::choose`, as `h3_sim::computer`'s) from a stream of the host's own, after every
//!   command, so that whenever the host returns a human may act (or the game is over). **Two
//!   humans' battle** (E24 M5 T6c, design §5.34: another human's hero, town or garrison
//!   attacked): one seat over both sides (`GameSeat::both`), the attacker's record shown (the
//!   human whose turn runs, the original's viewing player), each player's messages handed to it
//!   in the order delivered, each command it sends played as its side's player's. **A human's
//!   attack on a computer colour** (E24 M5 T8, F1, R1-3: its hero, town or garrison): the
//!   computer's side played by the host as the unowned side's is, each choice that player's
//!   command, its hero's level-up after a battle it won answered with the engine's default. A
//!   computer's attack on a human is refused with an error (`MCL-STUB-13`, `MCL-STUB-5`: a
//!   computer's turns are ended at once, so none attacks).
//! - **Auto Combat** (E24 M5 T6d, design §5.36, `CLT-STUB-4` lifted): a seat of one human
//!   switches it on in its battle (the battle client's panel or A) and hands each turn Auto
//!   Combat plays to the host as the turn starts (`ToHost::Auto`); the host plays the original
//!   computer's command for the human's side as of a human's (`h3_battle_ai::Decision::human`:
//!   the hero's cast first when asked, the retreat test, the stack's action), seeing the whole
//!   battle as the unowned side's, from the same stream, as that player's command with the
//!   seat's number; the retreat test's yes asks the human Auto Combat's question instead, once a
//!   battle (`GameSeat::ask`), its answer (`ToHost::Answer`) giving the action, the Retreat or
//!   the offer and then the Surrender or the Retreat. A game's battle never retreats yet (its
//!   retreat facts the defaults, ADV-STUB-9), so no question comes in play until the adventure
//!   lane fills them.
//! - **The clock:** the turn's duration (`turndur.txt`'s record, [`clock`]) the session's turn
//!   timer; the host reads its clock into the session ([`HotSeat::elapse`], before the session's
//!   [`HotSeat::deadline`]), and a turn whose time ran out is ended by the session's system actor,
//!   its frames folded as a command's. The window's clock drives it from T3b on.
//! - **The records:** each seat's record so far ([`HotSeat::record`], `GameSession::record`: the
//!   whole game one record), which the record player reads and plays (`h3-map-view record`).
//!
//! *Provisional* (T3a, an agent decision): the names, the frames read back from their text, the
//! clock's level-up time and battle allowance (none, the session's default: the session times a
//! battle against a monster on the turn's timer; MCL-Q75 (b), the user at T6a: the original's
//! pause for every battle, built by play's host, `crate::play`, which holds the clock it reads in
//! from a battle's hand-over to its return), an error for a computer that may act but neither
//! answer nor end its turn. T6a's (agent decisions): the battle seat's own numbers played as the
//! player's (the in-process session only echoes a number: the host's own sequence stays apart, so
//! a record's `GameAccepted` numbers are two sequences), the battle AI's stream (the game's seed's
//! `StreamId::AGENT`, the kernel's stream for bots, `h3_sim::computer`'s system actor's), the
//! messages kept from the battle's start until its return (one battle at a time: a later one's
//! start replaces them), a duel's refusal after the engine opened it (play ends then, as before
//! T6a every battle did). T6c's (agent decisions): a battle of two humans' record shown the
//! attacker's, the other's start joining the kept battle by its owners, a refusal for a computer
//! colour's side only. T6d's (agent decisions): Auto Combat's computer seeing the whole battle and
//! drawing from the unowned side's stream; a refused choice replaced by Defend (the user's
//! review, E24 M5 T9b: never a Retreat or a Surrender), then by the player's first other legal
//! battle command the engine takes (`tried`). T8's (F1, agent decisions): a computer's battle
//! side chosen by the original's battle AI from the unowned side's stream, played as its player's
//! commands numbered by the host; a computer's open decision answered with the engine's default;
//! a refusal for a computer's attack on a human only; each seat's frames kept decoded for its
//! record since ([`HotSeat::since`]).

use std::ffi::OsStr;
use std::path::Path;

use h3_battle_ai::{Decision as Choice, Leaving, Sight};
use h3_battle_client::game_seat::{GameSeat, ToHost};
use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::Viewer;
use h3_game::{GameRuleset, GameSetup};
use h3_kernel::{Rng, StreamId};
use h3_map_view::engine::{GameRecord, Live};
use h3_protocol::codec;
use h3_protocol::map::game::manifest;
use h3_protocol::map::game::observe;
use h3_protocol::record::MAX_LINE;
use h3_protocol::session::game::{
    Allowance, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameSession, Spectators,
};
use h3_protocol::wire::game::{
    AdventureEvent, Decision, GameAnswer, GameClock, GameCommand, GameEvent, GameObservation,
    GameQuery, GameRecordHeader, GameReject, GameResult, HeroFacts, MapIdentity,
};
use h3_protocol::wire::{Command, ServerMessage, Side, WireU64};
use h3_sim::adventure::replay::{MapRef, PlayerChoices, Replay, ReplayHeader};

use crate::play::Game;

/// The original's turn durations by `turndur.txt`'s record, in minutes, 0 unlimited
/// (`turn_duration_minutes` 0x641AE8, read in E16 M5 T15: `docs/epics/E16-timer-survey.md`).
pub const TURN_MINUTES: [u8; 11] = [1, 2, 4, 6, 8, 10, 15, 20, 25, 30, 0];

/// What the game's seed is mixed with for the client's own picks in its views (E24 M5 T4b): a
/// stream apart from the engine's, the same for every view of the game.
const PICKS: u64 = 0x6D61_702D_7069_636B;

/// The turn duration's record that is unlimited (`turndur.txt`'s last).
pub const UNLIMITED: u8 = 10;

/// The game's number in its records (`GameOptions::game`: the in-process host hosts one).
const GAME: u32 = 0;

/// The most system commands a host's call plays for the unowned battle side before it gives up
/// (E24 M5 T6a, *provisional*): a battle's side ends its turn within far fewer.
const SIDE_STEPS: usize = 4_096;

/// The session's clock of the turn's duration `duration` (`turndur.txt`'s record, 0 to 10): its
/// minutes the turn timer's limit, none for [`UNLIMITED`]; no level-up time, the default battle
/// allowance (*provisional*: the server's model; MCL-Q75 (b), the user at E24 M5 T6a, wants no
/// battle clock, so play's host holds the clock for every battle, `crate::play`: a battle between
/// two humans' sides, the allowance's, runs on a clock that stands still, E24 M5 T6c).
///
/// # Errors
/// A record past [`UNLIMITED`].
pub fn clock(duration: u8) -> Result<Clock, String> {
    let minutes = TURN_MINUTES
        .get(usize::from(duration))
        .ok_or_else(|| format!("the turn's duration {duration}: none (0 to {UNLIMITED})"))?;
    Ok(Clock {
        turn_ms: (*minutes > 0).then(|| u64::from(*minutes) * 60_000),
        level_up_ms: None,
        battle: Allowance::DEFAULT,
    })
}

/// A player's seat: who plays it, and what it was told folded into its own view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The player.
    pub player: PlayerId,
    /// Its colour, 0 red to 7 pink.
    pub colour: u8,
    /// Whether a human plays it (else the host ends its turns: `MCL-STUB-5`).
    pub human: bool,
    /// A human's name in the hot seat (its colour's), if the shell gave one.
    pub name: Option<String>,
    /// Its view, every frame it was told folded in; none before its first snapshot. At the end
    /// of a battle of its the engine's projection again (E24 M5 T6a: SRV-STUB-9's survivors).
    pub view: Option<GameObservation>,
    /// The commands it may give now, as its last `GameTurn` listed them; none when it may not act.
    pub legal: Option<Vec<GameCommand>>,
    /// Its clock as last told, if it was.
    pub clock: Option<GameClock>,
    /// The number of its last message.
    n: u32,
    /// How many of its own turns' starts it was told (E24 M5 T8, F1, R1-1): a view knows its
    /// turn passed even when the same player's next one runs (a timed turn's end with one human).
    turns: u32,
}

impl Seat {
    /// `player`'s seat of `colour`, a human's (named so) or a computer's, told nothing yet.
    #[must_use]
    pub fn new(player: PlayerId, colour: u8, human: bool, name: Option<String>) -> Self {
        Self {
            player,
            colour,
            human,
            name,
            view: None,
            legal: None,
            clock: None,
            n: 0,
            turns: 0,
        }
    }

    /// The frame `message` folded in.
    ///
    /// # Errors
    /// Its number does not follow the last one's.
    fn fold(&mut self, message: ServerMessage) -> Result<(), String> {
        let n = number(&message);
        if let Some(n) = n
            && n != self.n + 1
        {
            return Err(format!(
                "colour {}: message {n} after {}",
                self.colour, self.n
            ));
        }
        self.n = n.unwrap_or(self.n);
        match message {
            ServerMessage::GameSnapshot { observation, .. } => self.view = Some(observation),
            ServerMessage::GameEvents { events, .. } => {
                // Each accepted command's events go to every player, then its turn to each that
                // may act: what it may give is its next `GameTurn`'s.
                self.legal = None;
                let unready = unready(self.colour);
                let view = self.view.as_mut().ok_or(unready)?;
                for event in &events {
                    view.fold(event);
                }
                let me = self.player.raw();
                let started = events
                    .iter()
                    .filter(|e| matches!(e, GameEvent::TurnStarted { player } if *player == me))
                    .count();
                self.turns = self
                    .turns
                    .saturating_add(u32::try_from(started).unwrap_or(u32::MAX));
            }
            ServerMessage::GameReveal { reveal, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.reveal(&reveal);
            }
            ServerMessage::GameTurn { legal, .. } => self.legal = Some(legal),
            ServerMessage::GameClock { clock, .. } => self.clock = Some(clock),
            // A command's answers change no view; a battle's `Snapshot` is its battle seat's
            // (E24 M5 T6a, `HotSeat::battle`): the adventure view's `battle` stays none.
            _ => {}
        }
        Ok(())
    }
}

impl Seat {
    /// The number of the last message it was told (0 before its snapshot).
    #[must_use]
    pub fn told(&self) -> u32 {
        self.n
    }

    /// How many of its own turns' starts it was told (E24 M5 T8, F1, R1-1): the turn a view shows
    /// is still the one running while this has not moved.
    #[must_use]
    pub fn turns(&self) -> u32 {
        self.turns
    }
}

/// Where a human's view was left as the turn passed from it (E24 M5 T3b): its seat's last
/// message's number then, its view then, and its heroes' facings as the window last drew them (by
/// hero id, the original's order of eight: the view names none, MCL-Q58). At the seat's next turn
/// its view is set up again from there ([`HotSeat::since`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    /// The seat's last message's number.
    pub n: u32,
    /// Its view.
    pub view: GameObservation,
    /// Its heroes' facings, by hero id.
    pub facings: Vec<(u16, u8)>,
}

/// A frame folded before the seat of `colour` got its first snapshot.
fn unready(colour: u8) -> String {
    format!("colour {colour}: told the game before its snapshot")
}

/// Each hero `messages` bring into sight (`AdventureEvent::HeroSighted`, protocol v104) that
/// `view` does not show, folded into it on the tile it first came into sight on (E24 M5 T11b,
/// design §5.50, *provisional*): a view set up again from where it was left shows it from its
/// start, its step into sight then taken unseen onto that tile
/// (`h3_map_view::turn::record_walks`), its later steps a known hero's.
fn sight<'m>(view: &mut GameObservation, messages: impl Iterator<Item = &'m ServerMessage>) {
    for message in messages {
        let ServerMessage::GameEvents { events, .. } = message else {
            continue;
        };
        for event in events {
            if let GameEvent::Adventure {
                event: AdventureEvent::HeroSighted { hero, .. },
            } = event
                && view.adventure.heroes.iter().all(|h| h.id != *hero)
            {
                view.fold(event);
            }
        }
    }
}

/// A message's number in the player's sequence, if it has one.
fn number(message: &ServerMessage) -> Option<u32> {
    match message {
        ServerMessage::GameSnapshot { n, .. }
        | ServerMessage::GameEvents { n, .. }
        | ServerMessage::GameReveal { n, .. }
        | ServerMessage::GameTurn { n, .. }
        | ServerMessage::GameAccepted { n, .. }
        | ServerMessage::GameRejected { n, .. }
        | ServerMessage::GameClock { n, .. }
        | ServerMessage::Snapshot { n, .. }
        | ServerMessage::GamePauseAsked { n, .. }
        | ServerMessage::GameSpectators { n, .. } => Some(*n),
        _ => None,
    }
}

/// Whether `message` begins a battle (its `GameEvents` hold a `BattleStarted`).
fn begins(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.iter().any(|e| matches!(e, GameEvent::BattleStarted { .. })))
}

/// Whether `message` ends a battle (its `GameEvents` hold a `BattleEnded`).
fn ends(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.iter().any(|e| matches!(e, GameEvent::BattleEnded { .. })))
}

/// A human's battle the host holds (E24 M5 T6a): its humans by side, attacker first (both, a
/// battle of two humans: E24 M5 T6c), their messages from the `GameEvents` whose `BattleStarted`
/// began it, each with its player in the order they were delivered, and how many of them the last
/// seat was handed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fight {
    humans: [Option<PlayerId>; 2],
    messages: Vec<(PlayerId, ServerMessage)>,
    handed: usize,
    /// Auto Combat's question may be asked (E24 M5 T6d: the original's +0x1402F, set as the
    /// battle starts, cleared by the question's Cancel), and the question or offer asked last,
    /// waiting for the human's answer.
    may_ask: bool,
    asked: Option<Question>,
}

impl Fight {
    /// The human whose battle it is: its attacker's, the human whose turn runs (in a battle of
    /// two humans the other is the defender), else its defender's.
    fn player(&self) -> Option<PlayerId> {
        self.humans.into_iter().flatten().next()
    }

    /// Whether `player` is one of its humans.
    fn holds(&self, player: PlayerId) -> bool {
        self.humans.contains(&Some(player))
    }
}

/// The kept `messages` handed to a battle's `seat`, in order: `player`'s (the record shown) as its
/// own, the other human's of a battle of two as the other's (E24 M5 T6c, `GameSeat::both`).
fn hand(seat: &mut GameSeat, player: PlayerId, messages: &[(PlayerId, ServerMessage)]) {
    for (to, message) in messages {
        if *to == player {
            seat.receive(message);
        } else {
            seat.receive_other(message);
        }
    }
}

/// The game hosted in-process, a seat per player.
pub struct HotSeat<'r> {
    session: GameSession<'r>,
    rules: &'r GameRuleset,
    /// The seed of the client's own picks in its views (E24 M5 T4b, `h3_map_view::picks`).
    picks: u64,
    seats: Vec<Seat>,
    /// Each player's frames as delivered, decoded, by player (E24 M5 T8, F1, R1-5: its record's
    /// messages, `GameSession::record`'s, read for [`HotSeat::since`] without its text).
    told: Vec<Vec<ServerMessage>>,
    /// The host's last command's number (the in-process host's are only echoed; a battle seat's
    /// commands keep the seat's own, E24 M5 T6a).
    seq: u32,
    /// The battle of a human's the host holds, from its start until its return (E24 M5 T6a).
    fight: Option<Fight>,
    /// The original's battle AI's stream for the unowned battle side (E24 M5 T6a, *provisional*):
    /// the game's seed's `StreamId::AGENT`, apart from the engine's streams and the views' picks.
    sides: Rng,
    /// The map file as the game's replay names it (E24 M5 T7a, [`HotSeat::replay`]): its name, its
    /// bytes' hash, the import's version.
    map: MapRef,
    /// Where each human's view was last seen through, by player (E24 M5 T11b, design §5.50): as
    /// another human's turn ended, whose moves the shared screen showed live
    /// ([`HotSeat::start_of`]).
    seen: Vec<Option<Left>>,
}

impl std::fmt::Debug for HotSeat<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HotSeat")
            .field("seats", &self.seats)
            .field("seq", &self.seq)
            .field("fight", &self.fight)
            .finish_non_exhaustive()
    }
}

impl<'r> HotSeat<'r> {
    /// `game` started under `rules` (`GameSession::start`: every seat the host's, the whole game
    /// one record, the turn's duration its clock), the map named by its bytes' hash, each human's
    /// seat its colour's name; the computers' turns ended until a human's runs. A loaded game
    /// (E27 M5 T1a, decision 82: [`Game::played`] not empty) is restored instead
    /// (`GameSession::restore`: the game built as `start` builds it, its commands re-run through
    /// the engine, each as its actor's, then every player told the restored game afresh, its
    /// record beginning there), its humans the setup's (the save's). *Provisional* (T1a, an agent
    /// decision): a timed game's turn starts its whole time again at the load (the journal's
    /// elapsed time is not saved).
    ///
    /// # Errors
    /// The map file does not read; the turn's duration is none; the engine starts no game of the
    /// setup, or rejects a command played already (or the re-run differs); no player is human; a
    /// frame does not read or fold; a computer may not end its turn.
    pub fn start(game: &Game, rules: &'r GameRuleset) -> Result<Self, String> {
        let file = &game.map;
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
        if !game.setup.players.iter().any(|p| p.human) {
            return Err(failed(&"no player is human"));
        }
        let name = file
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| failed(&"not a map file's name"))?;
        let root = file.parent().unwrap_or_else(|| Path::new("."));
        let (_, map) = h3_files::adventure::read_map(root, name).map_err(|e| failed(&e))?;
        let identity = MapIdentity {
            content_hash: WireU64(map.content_hash),
            import_version: map.import_version,
        };
        let options = GameOptions {
            game: GAME,
            checkpoint_every: 0,
            record_bytes: usize::MAX,
            clock: clock(game.duration).map_err(|e| failed(&e))?,
            commands: CommandBounds::NONE,
            spectators: Spectators::NONE,
        };
        let mut seats = Vec::with_capacity(game.setup.players.len());
        for (index, setup) in game.setup.players.iter().enumerate() {
            let player = PlayerId::new(u8::try_from(index).map_err(|e| failed(&e))?);
            let name = game
                .names
                .get(usize::from(setup.colour))
                .cloned()
                .flatten()
                .filter(|_| setup.human);
            seats.push(Seat::new(player, setup.colour, setup.human, name));
        }
        let mut out = Vec::new();
        let manifest = manifest(rules, identity);
        let session = if game.played.is_empty() {
            GameSession::start(rules, &game.setup, game.seed, manifest, options, &mut out)
                .map_err(|e| failed(&format_args!("the game does not start: {e}")))?
        } else {
            let entries: Vec<GameEntry> = (game.played.iter().cloned())
                .map(|(actor, command)| GameEntry::Command(actor, command))
                .collect();
            let (setup, seed) = (&game.setup, game.seed);
            GameSession::restore(rules, setup, seed, manifest, options, &entries, &mut out)
                .map_err(|e| failed(&format_args!("the loaded game does not restore: {e:?}")))?
        };
        let mut hot = Self {
            session,
            rules,
            picks: game.seed ^ PICKS,
            told: vec![Vec::new(); seats.len()],
            seen: vec![None; seats.len()],
            seats,
            seq: 0,
            fight: None,
            sides: Rng::for_stream(game.seed, StreamId::AGENT),
            map,
        };
        hot.deliver(out)?;
        hot.settle()?;
        Ok(hot)
    }

    /// The seats, by player.
    #[must_use]
    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    /// The game's result once it is over (E27 M5 T1a; GAM-END-007), as the engine told every
    /// player (`GameEvent::GameOver`, folded into each seat's view); none while it runs.
    #[must_use]
    pub fn result(&self) -> Option<GameResult> {
        self.seats
            .iter()
            .find_map(|s| s.view.as_ref().and_then(|v| v.result))
    }

    /// Each player's start as the game `game` (the game this host started) drew it (E27 M5 T1a,
    /// [`crate::play::drawn`]): the restart's, and a save's table from play (E27 M5 T4).
    #[must_use]
    pub fn drawn(&self, game: &Game) -> Vec<crate::play::DrawnStart> {
        crate::play::drawn(&game.setup, self.session.state())
    }

    /// The setup to begin `game` (the game this host started) again from (E27 M5 T1a; CLT-Q97
    /// (a), CLT-Q178 (a)): its setup with each player's Random town and drawn starting hero fixed
    /// as the engine drew them ([`crate::play::restarted`] over [`HotSeat::drawn`]).
    #[must_use]
    pub fn restarted(&self, game: &Game) -> GameSetup {
        crate::play::restarted(&game.setup, &self.drawn(game), self.rules)
    }

    /// The game so far, as a save from play keeps it (E27 M5 T1b, for M5 T4's Save; decision
    /// 82): `game` (the game this host started) with [`Game::played`] every command the session
    /// accepted with its actor (a loaded game's re-run ones first), so that a load of it plays on
    /// from here.
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn saved(&self, game: &Game) -> Result<Game, String> {
        let played =
            (self.session.journal().commands.clone()).ok_or("the session keeps no commands")?;
        Ok(Game {
            played,
            ..game.clone()
        })
    }

    /// `player`'s seat, if it is a player of the game.
    #[must_use]
    pub fn seat(&self, player: PlayerId) -> Option<&Seat> {
        self.seats.get(player.index())
    }

    /// The human who may act now: the one whose level-up holds the game (E24 M5 T8, F1, R1-2:
    /// `GameState::waiting_for`, GAM-DEC-002; a battle's defender that won, outside its turn),
    /// else the one whose turn runs; none while no human may (E10's end). In its battle (E24 M5
    /// T6a) the human too, its legal commands the battle's: the host plays the other side at once.
    /// In a battle of two humans (E24 M5 T11b, design §5.50) the one whose turn runs while the
    /// battle is open, even while the other's side is to act (the engine's legal commands then the
    /// other's alone: the battle's seat plays them, [`HotSeat::serve`]).
    #[must_use]
    pub fn turn(&self) -> Option<PlayerId> {
        let state = self.session.state();
        let may = |s: &&Seat| s.human && s.legal.is_some();
        let held = state.waiting_for().and_then(|p| self.seat(p)).filter(may);
        let fighting = || {
            self.fighting()
                .filter(|&p| state.is_acting(p) && state.battle(p).is_some())
        };
        held.map(|s| s.player).or_else(fighting).or_else(|| {
            self.seats
                .iter()
                .find(|s| may(s) && state.is_acting(s.player))
                .map(|s| s.player)
        })
    }

    /// The player whose level-up holds the game (`GameState::waiting_for`, GAM-DEC-002), if one
    /// does (E24 M5 T8, F1, R1-2).
    #[must_use]
    pub fn held(&self) -> Option<PlayerId> {
        self.session.state().waiting_for()
    }

    /// Another player whose level-up holds the game while `player`'s turn runs (E24 M5 T9b,
    /// design §5.42, `MCL-STUB-19` lifted: a two humans' battle's defender that won, asked in
    /// `player`'s view; a computer's is answered at once, [`HotSeat::computers`]), if one does.
    #[must_use]
    pub fn held_over(&self, player: PlayerId) -> Option<PlayerId> {
        let state = self.session.state();
        state
            .waiting_for()
            .filter(|&p| p != player && state.is_acting(player))
    }

    /// The human in turn ends its turn (`GameCommand::EndTurn`, its command); the computers'
    /// turns ended after it; the human whose turn runs then.
    ///
    /// # Errors
    /// No human's turn runs; the game rejects the End Turn (its open decision); a frame does not
    /// read or fold; a computer may not end its turn.
    pub fn end_turn(&mut self) -> Result<Option<PlayerId>, String> {
        let player = self.turn().ok_or("no human's turn runs")?;
        self.passing(player);
        self.command(player, GameCommand::EndTurn {})?;
        self.settle()?;
        Ok(self.turn())
    }

    /// The human `player`'s `command` (E24 M5 T4a: a walk), as the host vouches for it, while it is
    /// the human in turn ([`HotSeat::turn`]; E24 M5 T8, F1, R2-6: a view's command is its seat's,
    /// never the next human's): the game's rejection if it refused it, its frames folded either
    /// way (a rejection is told to the player too). A battle it began (E24 M5 T6a) is held for
    /// [`HotSeat::battle`], the other side's turns played until the human's side is to act; the
    /// computers' turns ended after it.
    ///
    /// # Errors
    /// `player` is not the human in turn; a frame does not read or fold; a computer attacked a
    /// human (`MCL-STUB-13`); a computer may not end its turn.
    pub fn play(
        &mut self,
        player: PlayerId,
        command: GameCommand,
    ) -> Result<Option<GameReject>, String> {
        if self.turn() != Some(player) {
            let colour = self.seat(player).map_or(player.raw(), |s| s.colour);
            return Err(format!("colour {colour}: not the human in turn"));
        }
        if matches!(command, GameCommand::EndTurn {}) {
            self.passing(player);
        }
        self.seq += 1;
        let mut out = Vec::new();
        let played = self.session.play(player, self.seq, command, &mut out);
        self.deliver(out)?;
        self.settle()?;
        Ok(played.err())
    }

    /// `player`'s first open decision answered with the engine's default
    /// (`h3_game::default_answer`: the hosting layer's answer for a player who gives none; for a
    /// level-up the offer the original's choice takes) as its command, the computers' turns ended
    /// after it; whether it had one (E24 M5 T8, F1, R1-2: play's for another human's level-up
    /// held in the viewer's turn, which no view asks yet).
    ///
    /// # Errors
    /// The game rejects it; a frame does not read or fold; a computer may not end its turn.
    pub fn answer_default(&mut self, player: PlayerId) -> Result<bool, String> {
        if !self.default_answer(player)? {
            return Ok(false);
        }
        self.settle()?;
        Ok(true)
    }

    /// [`HotSeat::answer_default`]'s answer played, nothing after it.
    fn default_answer(&mut self, player: PlayerId) -> Result<bool, String> {
        let state = self.session.state();
        let Some(answer) = h3_game::default_answer(state, self.rules, player) else {
            return Ok(false);
        };
        let answer = h3_game::GameCommand::Answer(answer);
        self.command(player, h3_protocol::map::game::command(&answer))?;
        Ok(true)
    }

    /// The humans of the battle the host holds by side, attacker first (E24 M5 T7a: a script's
    /// battle line is the side's that acts); none without one.
    #[must_use]
    pub fn fighters(&self) -> [Option<PlayerId>; 2] {
        self.fight.as_ref().map_or([None, None], |f| f.humans)
    }

    /// The game so far as an adventure replay (E24 M5 T7a, design §5.38): the session's journal,
    /// every command it accepted with its actor (the humans', the computers' End Turns, the
    /// unowned battle side's and the clock's system commands), over the map file, the seed, the
    /// difficulty and the players' choices `game` began with (the game this host started), its
    /// day and state hash now. `h3 adventure verify` checks it (`h3_files::adventure::replay_to_toml`
    /// writes it) and `h3-server record` gives each player's record from it.
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn replay(&self, game: &Game) -> Result<Replay, String> {
        let journal = self.session.journal();
        let commands = journal
            .commands
            .clone()
            .ok_or("the session keeps no commands")?;
        let state = self.session.state();
        Ok(Replay {
            header: ReplayHeader::current(self.rules),
            map: self.map.clone(),
            seed: game.seed,
            difficulty: game.setup.difficulty,
            players: PlayerChoices::of(&game.setup),
            endless: false,
            commands,
            checkpoint_every: journal.checkpoint_every,
            checkpoints: journal.checkpoints.clone(),
            final_day: state.day(),
            final_hash: state.state_hash(),
        })
    }

    /// The human whose battle the host holds (E24 M5 T6a), from the command that began it until
    /// its return ([`HotSeat::returned`]); none without one. In a battle of two humans (E24 M5
    /// T6c) the attacker, whose turn runs.
    #[must_use]
    pub fn fighting(&self) -> Option<PlayerId> {
        self.fight.as_ref().and_then(Fight::player)
    }

    /// The battle client's seat for the human's battle the host holds (E24 M5 T6a, design §5.33):
    /// made from the player's record's header and fed every message the host kept since the
    /// battle's start, so that it opened (`GameSeat::opened`: the window loads it,
    /// `h3_battle_client::battle::Ground::load_game`); none without a battle held. A host makes
    /// one for each battle it shows; a later call makes another from the start. A battle of two
    /// humans (E24 M5 T6c) gets one seat over both sides (`GameSeat::both`: the attacker's record
    /// shown, the defender's turns played too).
    #[must_use]
    pub fn battle(&mut self) -> Option<GameSeat> {
        let player = self.fighting()?;
        let header = self.header(player);
        let fight = self.fight.as_ref()?;
        let other = fight.humans.into_iter().flatten().find(|&p| p != player);
        let mut seat = match other {
            Some(other) => GameSeat::both(&header, &self.header(other)),
            None => GameSeat::new(&header),
        };
        let fight = self.fight.as_mut()?;
        hand(&mut seat, player, &fight.messages);
        fight.handed = fight.messages.len();
        seat.opened().then_some(seat)
    }

    /// A host pass for the battle's `seat` (E24 M5 T6a, as `h3_battle_client`'s test host's): each
    /// command it sent played as its player's, with the seat's own number (the in-process session
    /// only echoes it: the host's numbers stay apart); each query answered from the battle's
    /// state (`h3_protocol::map::query`: the targets the rules allow the player's side); the
    /// unowned side's turns played; the computers' turns ended once the battle's end passed the
    /// turn on; the player's messages since the last pass handed to the seat. The engine's
    /// rejections of the seat's commands (told to the seat too), in order.
    ///
    /// # Errors
    /// No battle held; a frame does not read or fold; the unowned side's turns do not end; a
    /// computer may not end its turn.
    pub fn serve(&mut self, seat: &mut GameSeat) -> Result<Vec<GameReject>, String> {
        let fight = self.fight.as_ref().ok_or("no human's battle is held")?;
        let (first, sides) = (fight.player(), fight.humans);
        let mut refused = Vec::new();
        for sent in seat.take_outgoing() {
            // The side's player (E24 M5 T6c: either human of a battle of two), else the first.
            let by = |side: Side| sides[usize::from(side == Side::Defender)].or(first);
            match sent {
                ToHost::Command { seq, command, side } => {
                    let Some(player) = by(side) else { continue };
                    let mut out = Vec::new();
                    let played = self.session.play(player, seq, command, &mut out);
                    self.deliver(out)?;
                    refused.extend(played.err());
                }
                ToHost::Query { seq, query, side } => {
                    let state = self.session.state();
                    let Some(player) = by(side) else { continue };
                    let Some(battle) = state.battle(player) else {
                        continue;
                    };
                    let Some(side) = battle.side_of(player) else {
                        continue;
                    };
                    let targets =
                        h3_protocol::map::query(battle.state(), self.rules.battle(), side, query);
                    seat.answer(seq, targets);
                }
                // Auto Combat's turn and its question's answer (E24 M5 T6d): the computer's
                // command played as the player's with the seat's number, or a question asked.
                ToHost::Auto { seq, side, cast } => {
                    let Some(player) = by(side) else { continue };
                    let choice = self.auto(player, cast);
                    refused.extend(self.auto_played(seat, (player, seq), choice)?);
                }
                ToHost::Answer { seq, side, ok } => {
                    let Some(player) = by(side) else { continue };
                    let choice = self.answered(player, ok);
                    refused.extend(self.auto_played(seat, (player, seq), choice)?);
                }
            }
        }
        self.settle()?;
        if let Some(fight) = self.fight.as_mut()
            && let Some(player) = fight.player()
        {
            hand(
                seat,
                player,
                fight.messages.get(fight.handed..).unwrap_or_default(),
            );
            fight.handed = fight.messages.len();
        }
        Ok(refused)
    }

    /// Auto Combat's choice for `player`'s side, a human's, at its turn (E24 M5 T6d, design §5.36;
    /// as `h3_battle_client::live::Live` decides for a battle fought there, E17 design §12.18,
    /// §12.19): the original's computer's decision as of a human's side
    /// (`h3_battle_ai::Decision::human`), seeing the whole battle as the unowned side's does
    /// (`Sight::AllSeeing`), from the host's stream: with `cast` its hero's cast first (none:
    /// the hero cast this round, cannot or decides not to); then the retreat test, whose yes asks
    /// the human Auto Combat's question while the battle may ([`Fight`]'s `may_ask`, once a
    /// battle); else the stack's action. None without the player's battle.
    fn auto(&mut self, player: PlayerId, cast: bool) -> Option<Result<Command, Question>> {
        let may_ask = self.fight.as_ref().is_some_and(|f| f.may_ask);
        let state = self.session.state();
        let battle = state.battle(player)?;
        let side = battle.side_of(player)?;
        let decision = Choice::new(
            battle.state(),
            self.rules.battle(),
            side,
            Sight::AllSeeing,
            &self.sides,
        )?
        .human();
        if cast && let Some(command) = decision.hero_cast(&mut self.sides) {
            return Some(Ok(h3_protocol::map::command(command)));
        }
        if decision.retreat_test(&mut self.sides) && may_ask {
            return Some(Err(Question::Retreat));
        }
        Some(Ok(h3_protocol::map::command(
            decision.action(&mut self.sides),
        )))
    }

    /// The human `player`'s answer `ok` to the question or offer asked last (E24 M5 T6d; as
    /// `Live::answer`, 0x477F56 to 0x47828E): the question's Cancel clears `may_ask` (no question
    /// again this battle) and gives the stack's action (the decision made again); its OK the
    /// computer's leaving (`Decision::leaving`): the Retreat, or the offer, asked in turn; the
    /// offer's OK the Surrender, its Cancel the Retreat. None when nothing was asked.
    fn answered(&mut self, player: PlayerId, ok: bool) -> Option<Result<Command, Question>> {
        let fight = self.fight.as_mut()?;
        let asked = fight.asked.take()?;
        match (asked, ok) {
            (Question::Offer { .. }, true) => return Some(Ok(Command::Surrender {})),
            (Question::Offer { .. }, false) => return Some(Ok(Command::Retreat {})),
            (Question::Retreat, false) => fight.may_ask = false,
            (Question::Retreat, true) => {}
        }
        let state = self.session.state();
        let battle = state.battle(player)?;
        let side = battle.side_of(player)?;
        let decision = Choice::new(
            battle.state(),
            self.rules.battle(),
            side,
            Sight::AllSeeing,
            &self.sides,
        )?
        .human();
        if !ok {
            return Some(Ok(h3_protocol::map::command(
                decision.action(&mut self.sides),
            )));
        }
        Some(match decision.leaving() {
            Leaving::Retreat => Ok(Command::Retreat {}),
            Leaving::Offer { price } => Err(Question::Offer { price }),
        })
    }

    /// Auto Combat's `choice` for the seat's request numbered `seq` (E24 M5 T6d): a command played
    /// as `player`'s with that number (one the engine refuses replaced as [`tried`] orders them:
    /// never a turn left waiting on a refusal, never a leaving the human did not answer for), or
    /// a question asked of the seat for it. The engine's refusals, in order.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read or fold.
    fn auto_played(
        &mut self,
        seat: &mut GameSeat,
        (player, seq): (PlayerId, u32),
        choice: Option<Result<Command, Question>>,
    ) -> Result<Vec<GameReject>, String> {
        let command = match choice {
            None => return Ok(Vec::new()),
            Some(Err(question)) => {
                if let Some(fight) = self.fight.as_mut() {
                    fight.asked = Some(question);
                }
                seat.ask(seq, question);
                return Ok(Vec::new());
            }
            Some(Ok(command)) => command,
        };
        let legal = self.seats[player.index()].legal.clone().unwrap_or_default();
        let mut refused = Vec::new();
        for command in tried(command, &legal) {
            let mut out = Vec::new();
            let command = GameCommand::Battle { command };
            let played = self.session.play(player, seq, command, &mut out);
            self.deliver(out)?;
            match played {
                Ok(()) => return Ok(refused),
                Err(code) => refused.push(code),
            }
        }
        Err("Auto Combat's commands are all refused".into())
    }

    /// The human's battle handed back (E24 M5 T6a): the host keeps its messages no longer; the
    /// human whose turn runs then (the battle's end may have passed the turn on: a player left
    /// without a hero or a town). *Provisional*: a battle still open stays the engine's (its
    /// human's legal commands the battle's), with no seat to play it.
    pub fn returned(&mut self) -> Option<PlayerId> {
        self.fight = None;
        self.turn()
    }

    /// `player`'s record's header (as `GameSession::record` writes it: the game's, the manifest,
    /// every message from 1).
    fn header(&self, player: PlayerId) -> GameRecordHeader {
        GameRecordHeader {
            format: h3_protocol::RECORD_FORMAT_VERSION,
            game: GAME,
            player: player.raw(),
            manifest: self.session.manifest().clone(),
            first: 1,
        }
    }

    /// `player`'s first open decision but a battle as the engine projects it now (E24 M5 T4b,
    /// design §5.27: a visit's question's facts, a chest's gold and experience, a price), none
    /// without one. *Provisional*: the in-process host reads the engine's projection (`observe`),
    /// since the fold of the seat's frames keeps no offer's or choice's view (`SRV-STUB-5`).
    #[must_use]
    pub fn decision(&self, player: PlayerId) -> Option<Decision> {
        observe(self.session.state(), self.rules, Viewer::Player(player)).decision
    }

    /// `player`'s own hero `hero`'s facts as the engine projects them now (E24 M6 T1b1,
    /// `docs/epics/E24-design-m6.md` §6.1: what the creature dialog on the map shows of its
    /// stacks, `h3_map_view::creature`; GAM-HER-004, GAM-HER-005), none for a hero not its own.
    /// *Provisional*: the in-process host reads the engine's projection (`observe`), as
    /// [`Self::decision`] does, since the fold of the seat's frames keeps them as they were
    /// (`MCL-STUB-100`).
    #[must_use]
    pub fn facts(&self, player: PlayerId, hero: u16) -> Option<HeroFacts> {
        observe(self.session.state(), self.rules, Viewer::Player(player))
            .heroes
            .into_iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.facts)
    }

    /// `player`'s `query` of the running game (`GameSession::query`, E24 M5 T4a: a hero's moves);
    /// none while the game does not answer (not started, paused).
    #[must_use]
    pub fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer> {
        self.session.query(player, query).ok()
    }

    /// The host's clock reads `now`, in milliseconds (`GameSession::elapse`): a turn whose time
    /// ran out ended by the session, its frames folded; the unowned battle side's turns played
    /// (E24 M5 T6a: a human's side the session played for it) and the computers' turns ended
    /// after it.
    ///
    /// # Errors
    /// A frame does not read or fold; the unowned side's turns do not end; a computer may not end
    /// its turn.
    pub fn elapse(&mut self, now: u64) -> Result<(), String> {
        if let Some(player) = self
            .turn()
            .filter(|_| self.deadline().is_some_and(|d| d <= now))
        {
            self.passing(player);
        }
        let mut out = Vec::new();
        self.session.elapse(now, &mut out);
        self.deliver(out)?;
        self.settle()
    }

    /// When the host's clock should next read (`GameSession::deadline`); none while no timer
    /// runs.
    #[must_use]
    pub fn deadline(&self) -> Option<u64> {
        self.session.deadline()
    }

    /// `player`'s record so far (`GameSession::record`), none for a player outside the game.
    #[must_use]
    pub fn record(&self, player: PlayerId) -> Option<String> {
        self.session.record(player)
    }

    /// Every other human's view seen through now, as `ending`'s turn is about to end (its End
    /// Turn, or its clock's): a hot seat's humans share the screen, so each saw that turn live
    /// (E24 M5 T11b, design §5.50; the original's hand-over replays none of it, §5.31).
    fn passing(&mut self, ending: PlayerId) {
        for i in 0..self.seats.len() {
            let seat = &self.seats[i];
            if seat.human && seat.player != ending {
                self.seen[i] = self.leave(seat.player, Vec::new());
            }
        }
    }

    /// Where `player`'s view starts again (E24 M5 T11b, design §5.50, *provisional*): the later of
    /// where it was `left` and where it was last seen through another human's turn's end (a hot
    /// seat's: that turn was seen live, its walks are not played again before the cover), its
    /// heroes' facings `left`'s; none: the whole record.
    #[must_use]
    pub fn start_of(&self, player: PlayerId, left: Option<Left>) -> Option<Left> {
        let seen = self.seen.get(player.index()).cloned().flatten();
        match (left, seen) {
            (Some(left), Some(seen)) if seen.n > left.n => Some(Left {
                facings: left.facings,
                ..seen
            }),
            (None, seen) => seen,
            (left, _) => left,
        }
    }

    /// `player`'s view left now with its heroes' `facings` (E24 M5 T3b, [`Left`]); none for a
    /// player outside the game or before its snapshot.
    #[must_use]
    pub fn leave(&self, player: PlayerId, facings: Vec<(u16, u8)>) -> Option<Left> {
        let seat = self.seat(player)?;
        Some(Left {
            n: seat.n,
            view: seat.view.clone()?,
            facings,
        })
    }

    /// `player`'s record since its view was left at `left` (E24 M5 T3b), as the map client's live
    /// start reads it (`h3_map_view::engine::live`): its first message a snapshot of the view
    /// then (numbered as the message it was left at, the record's `first`), then the record's
    /// later messages; its whole record without one. With the facings the host saw (none: every
    /// hero faces right, as at a new game). Read from the seat's frames as delivered (E24 M5 T8,
    /// F1, R1-5: no text written and read again; `GameSession::record` holds the same).
    ///
    /// # Errors
    /// `player` is not a player of the game.
    pub fn since(
        &self,
        player: PlayerId,
        left: Option<&Left>,
    ) -> Result<(GameRecord, Live), String> {
        let told = self
            .told
            .get(player.index())
            .ok_or_else(|| format!("no record of player {}", player.index()))?;
        let mut header = self.header(player);
        let picks = Some(self.picks);
        let Some(left) = left else {
            let record = GameRecord {
                header,
                messages: told.clone(),
            };
            let facings = Vec::new();
            return Ok((record, Live { facings, picks }));
        };
        let later = told
            .iter()
            .filter(|m| number(m).is_some_and(|n| n > left.n));
        // A hero another's turn brought into sight since (E24 M5 T11b, design §5.50,
        // *provisional*): its look as the record's `HeroSighted` tells it (protocol v104), folded
        // into the start so that the view lays it out, on the tile it first came into sight on.
        let mut view = left.view.clone();
        sight(&mut view, later.clone());
        let snapshot = ServerMessage::GameSnapshot {
            n: left.n,
            observation: view,
        };
        let messages = core::iter::once(snapshot).chain(later.cloned()).collect();
        header.first = left.n;
        let live = Live {
            facings: left.facings.clone(),
            picks,
        };
        Ok((GameRecord { header, messages }, live))
    }

    /// `player`'s `command`, as the host vouches for it, played and its frames folded.
    ///
    /// # Errors
    /// The game's rejection; a frame does not read or fold.
    fn command(&mut self, player: PlayerId, command: GameCommand) -> Result<(), String> {
        self.seq += 1;
        let mut out = Vec::new();
        let played = self.session.play(player, self.seq, command, &mut out);
        // A rejection is told to the player too: its frames folded first.
        self.deliver(out)?;
        played.map_err(|code| {
            let colour = self.seats[player.index()].colour;
            format!("colour {colour}: the game rejects its command: {code:?}")
        })
    }

    /// What follows any command (E24 M5 T6a): a computer's attack on a human refused, the other
    /// battle sides' turns played, the computers' turns ended.
    ///
    /// # Errors
    /// [`HotSeat::duels`]', [`HotSeat::sides`]', [`HotSeat::computers`]'.
    fn settle(&mut self) -> Result<(), String> {
        self.duels()?;
        self.sides()?;
        self.computers()
    }

    /// A battle open whose attacker is a computer colour's and whose defender is a human's (the
    /// defended battle: no view of the human's runs in the computer's turn) refused. Two humans'
    /// battle is played (E24 M5 T6c: one seat over both sides, [`HotSeat::battle`]), and since
    /// E24 M5 T8 (F1, R1-3) a human's attack on a computer's hero, town or garrison (the
    /// computer's side played by the host, [`HotSeat::sides`]).
    ///
    /// # Errors
    /// Such a battle is open.
    fn duels(&self) -> Result<(), String> {
        let state = self.session.state();
        for seat in &self.seats {
            let Some(battle) = state.battle(seat.player) else {
                continue;
            };
            let human = |p: PlayerId| self.seat(p).is_some_and(|s| s.human);
            if let [Some(attacker), Some(defender)] = battle.owners()
                && !human(attacker)
                && human(defender)
            {
                // stub: MCL-STUB-13 (a computer's attack on a human, MCL-STUB-5's)
                let colour = |p: PlayerId| self.seat(p).map_or(p.raw(), |s| s.colour);
                return Err(format!(
                    "colour {} attacks colour {}: a computer's attack on a human is not played \
                     yet (MCL-STUB-13, MCL-STUB-5)",
                    colour(attacker),
                    colour(defender)
                ));
            }
        }
        Ok(())
    }

    /// The battle sides no human plays, while one is to act: the unowned side's (E24 M5 T6a: a
    /// monster's, guards', a neutral's), each the system actor's command (`GameSession::system`),
    /// and a computer colour's (E24 M5 T8, F1, R1-3: a human's attack on it), each its player's
    /// command with the host's number; each chosen by the original's battle AI seeing
    /// everything (`h3_battle_ai::choose`, as `h3_sim::computer`'s system actor) from the host's
    /// stream, a choice the engine refuses replaced by the first of the side's legal commands it
    /// takes (as the session's own system steps; since E24 M5 T9b a computer colour's in
    /// [`tried`]'s order, Auto Combat's: never a retreat or a surrender it did not choose), its
    /// frames folded.
    ///
    /// # Errors
    /// The engine takes none of the side's commands; a side still acts after [`SIDE_STEPS`]; a
    /// frame does not read or fold.
    fn sides(&mut self) -> Result<(), String> {
        for _ in 0..SIDE_STEPS {
            let state = self.session.state();
            let unowned = state
                .unowned_battle()
                .and_then(|b| Some((b, b.state().side_to_act()?, None)));
            let computer = || {
                self.seats.iter().filter(|s| !s.human).find_map(|s| {
                    let battle = state.battle(s.player)?;
                    let side = battle.side_of(s.player)?;
                    let acts = battle.owner_to_act() == Some(s.player);
                    acts.then_some((battle, side, Some(s.player)))
                })
            };
            let Some((battle, side, owner)) = unowned.or_else(computer) else {
                return Ok(());
            };
            let choice =
                h3_battle_ai::choose(battle.state(), self.rules.battle(), side, &mut self.sides);
            let mut out = Vec::new();
            let played = match owner {
                None => {
                    let choice =
                        h3_protocol::map::game::command(&h3_game::GameCommand::Battle(choice));
                    let mut candidates =
                        core::iter::once(choice).chain(self.session.system_legal());
                    candidates.any(|command| self.session.system(command, &mut out).is_ok())
                }
                Some(player) => {
                    self.side_played(player, h3_protocol::map::command(choice), &mut out)
                }
            };
            self.deliver(out)?;
            if !played {
                return Err("a battle side's commands are all refused".into());
            }
        }
        Err(format!(
            "a battle side still acts after {SIDE_STEPS} commands"
        ))
    }

    /// A computer colour `player`'s battle `choice` played as its command with the host's next
    /// number, its frames into `out`; one the engine refuses replaced as [`tried`] orders them
    /// (E24 M5 T9b, design §5.42: Defend first, never a retreat or a surrender it did not
    /// choose); whether one was taken.
    fn side_played(
        &mut self,
        player: PlayerId,
        choice: Command,
        out: &mut Vec<GameOutbound>,
    ) -> bool {
        let legal = self.seats[player.index()].legal.clone().unwrap_or_default();
        self.seq += 1;
        let seq = self.seq;
        tried(choice, &legal).into_iter().any(|command| {
            let command = GameCommand::Battle { command };
            self.session.play(player, seq, command, out).is_ok()
        })
    }

    /// Each computer that may act has its turn ended (`MCL-STUB-5`), until none may: an open
    /// decision of its answered first with the engine's default (E24 M5 T8, F1, R1-3: its hero's
    /// level-up after a human's attack it won, in the human's turn); one in a battle skipped (its
    /// side the host's, [`HotSeat::sides`]).
    ///
    /// # Errors
    /// A computer may act but neither answer nor end its turn; the game rejects it; a frame does
    /// not read or fold.
    fn computers(&mut self) -> Result<(), String> {
        // Each End Turn passes the turn on, each answer closes a decision: within these a human's
        // turn runs again.
        for _ in 0..SIDE_STEPS {
            // stub: MCL-STUB-5 (a computer colour's turn ended at once: E31's increment 2)
            let state = self.session.state();
            let Some(seat) = self
                .seats
                .iter()
                .find(|s| !s.human && s.legal.is_some() && state.battle(s.player).is_none())
            else {
                return Ok(());
            };
            let (player, colour) = (seat.player, seat.colour);
            let end = GameCommand::EndTurn {};
            if seat.legal.as_ref().is_some_and(|l| l.contains(&end)) {
                self.command(player, end)?;
            } else if !self.default_answer(player)? {
                return Err(format!(
                    "colour {colour}: a computer that may act but neither answer nor end its turn \
                     (MCL-STUB-5)"
                ));
            }
        }
        Err("the computers' turns do not end".into())
    }

    /// The session's frames read and folded into their players' seats, in order; a human's
    /// battle's kept from its start (E24 M5 T6a, [`HotSeat::keep`]).
    ///
    /// # Errors
    /// A frame does not read; it is not a player of the game's; it does not fold.
    fn deliver(&mut self, out: Vec<GameOutbound>) -> Result<(), String> {
        let mut ended = Vec::new();
        for GameOutbound { to, frame } in out {
            let message = codec::decode_server(frame.as_bytes(), MAX_LINE)
                .map_err(|e| format!("player {}: a frame does not read: {e:?}", to.index()))?;
            let seat = self.seats.get(to.index());
            let seat = seat.ok_or_else(|| format!("a frame for player {}, no seat", to.index()))?;
            if seat.human {
                self.keep(to, &message);
                if ends(&message) && self.fight.as_ref().is_some_and(|f| f.holds(to)) {
                    ended.push(to);
                }
            }
            self.told[to.index()].push(message.clone());
            self.seats[to.index()].fold(message)?;
        }
        // The battle's end (E24 M5 T6a, *provisional*, the in-process host's): its humans' views
        // are the engine's projection again (both, a battle of two: E24 M5 T6c), since
        // `BattleEnded` carries no hero's survivors and the fold keeps the armies as they were
        // (SRV-STUB-9); the view left at the turn's end then starts the next turn right.
        for player in ended {
            let view = observe(self.session.state(), self.rules, Viewer::Player(player));
            self.seats[player.index()].view = Some(view);
        }
        Ok(())
    }

    /// The human `player`'s `message` kept for its battle's seat (E24 M5 T6a): from the
    /// `GameEvents` whose `BattleStarted` opens a battle with a side of its (a battle it sees
    /// another's fight is not), every later message of its until the battle's return; a later
    /// battle's start begins the kept messages again. The state is the one after the command whose
    /// frames these are: in this host no command both opens a battle and ends it. A battle of two
    /// humans (E24 M5 T6c) keeps both players' messages in the order delivered: the second's
    /// start, its first message there, joins the first's.
    fn keep(&mut self, player: PlayerId, message: &ServerMessage) {
        let state = self.session.state();
        let own = state.battle(player).filter(|b| b.side_of(player).is_some());
        if begins(message)
            && let Some(battle) = own
        {
            let humans = battle
                .owners()
                .map(|o| o.filter(|&p| self.seat(p).is_some_and(|s| s.human)));
            // The same battle's start told its other human: it joins (its first message there).
            let joins = self.fight.as_ref().is_some_and(|f| {
                f.humans == humans && !f.messages.iter().any(|(p, _)| *p == player)
            });
            if !joins {
                self.fight = Some(Fight {
                    humans,
                    messages: Vec::new(),
                    handed: 0,
                    may_ask: true,
                    asked: None,
                });
            }
        }
        if let Some(fight) = self.fight.as_mut().filter(|f| f.holds(player)) {
            fight.messages.push((player, message.clone()));
        }
    }
}

/// The commands Auto Combat tries in turn for its `choice` (E24 M5 T9b, design §5.42): the
/// choice; refused, Defend (the user's review, 2026-12-02: the original's Auto Combat has no
/// refused choice, and its place is never taken by a Retreat or a Surrender the human did not
/// answer for); then, *provisional* (none expected: the choices are checked), the player's other
/// legal battle commands but those two, in the engine's order, so that no turn waits on a
/// refusal. A computer colour's side in a human's battle the same ([`HotSeat::sides`]: its
/// battle AI's choice, which may itself be a retreat or a surrender).
fn tried(choice: Command, legal: &[GameCommand]) -> Vec<Command> {
    let defend = Command::Defend {};
    let mut tried = vec![choice];
    for command in core::iter::once(defend).chain(legal.iter().filter_map(|c| match c {
        GameCommand::Battle { command } => Some(*command),
        _ => None,
    })) {
        let leaving = matches!(command, Command::Retreat {} | Command::Surrender {});
        if !leaving && !tried.contains(&command) {
            tried.push(command);
        }
    }
    tried
}

#[cfg(test)]
pub(crate) mod tests {
    use h3_battle_client::battle::Remote;
    use h3_map_view::engine;
    use h3_protocol::wire::Command;
    use h3_protocol::wire::game::{AdventureCommand, Pos as WirePos};

    use h3_protocol::wire::game::EndReason;

    use super::*;
    use crate::play::begin;
    use crate::play::tests::{AMBUSH, MapFile, PEASANTS, TWO, peasants};

    /// A test's human side in its battle: a shot, else an attack, else its first legal command.
    pub(crate) fn strike(legal: &[Command]) -> Command {
        let first = |f: fn(&Command) -> bool| legal.iter().find(|c| f(c)).copied();
        first(|c| matches!(c, Command::Shoot { .. }))
            .or_else(|| first(|c| matches!(c, Command::Attack { .. })))
            .or_else(|| legal.first().copied())
            .unwrap()
    }

    /// A test's human side that defends (else its first legal command): the other side wins.
    fn defend(legal: &[Command]) -> Command {
        let defend = Command::Defend {};
        if legal.contains(&defend) {
            defend
        } else {
            legal[0]
        }
    }

    /// The battle `seat` follows played to its end as a window plays it (E24 M5 T6a): a host
    /// pass (`serve`, the engine refusing none of the seat's commands), the seat polled, its turn
    /// played by `choose`; the passes it took.
    pub(crate) fn fight(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        choose: fn(&[Command]) -> Command,
    ) -> usize {
        for pass in 1..2_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return pass;
            }
            if let Some((legal, _)) = seat.turn() {
                let command = choose(legal);
                seat.send(command).unwrap();
            }
        }
        panic!("the battle did not end");
    }

    /// The battle `seat` follows played to its end under Auto Combat (E24 M5 T6d): a host pass, the
    /// seat polled, each turn of its handed to the host (`Remote::auto`, the hero's cast asked
    /// first), each question or offer answered by `answer`; the questions asked, in order.
    pub(crate) fn fight_auto(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        answer: fn(Question) -> bool,
    ) -> Vec<Question> {
        let mut asked = Vec::new();
        for _ in 1..2_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return asked;
            }
            if let Some(question) = seat.question() {
                asked.push(question);
                seat.reply(answer(question)).unwrap();
            } else if seat.turn().is_some() {
                seat.auto(true).unwrap();
            }
        }
        panic!("the battle did not end");
    }

    /// `player`'s first hero in its seat's view: its id and tile.
    pub(crate) fn hero(hot: &HotSeat<'_>, player: PlayerId) -> (u16, WirePos) {
        let view = hot.seat(player).unwrap().view.as_ref().unwrap();
        let id = view.hero_list[0];
        let h = view.adventure.heroes.iter().find(|h| h.id == id).unwrap();
        (h.id, h.pos)
    }

    /// The human in turn's hero `hero` walked along `path` (`MoveHero`).
    pub(crate) fn walk(hero: u16, path: Vec<WirePos>) -> GameCommand {
        GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero, path },
        }
    }

    /// The monsters in `player`'s view: their tiles.
    fn monsters(hot: &HotSeat<'_>, player: PlayerId) -> Vec<WirePos> {
        let view = hot.seat(player).unwrap().view.as_ref().unwrap();
        view.adventure
            .objects
            .iter()
            .filter(|o| o.monster.is_some())
            .map(|o| o.anchor)
            .collect()
    }

    impl HotSeat<'_> {
        /// The game's state (the tests' measure of the seats' views).
        fn state(&self) -> &h3_game::GameState {
            self.session.state()
        }
    }

    /// Each seat's folded view against the engine's `observe` for its player, and its record
    /// since the start, read from its kept frames, the session's (E24 M5 T8, F1, R1-5).
    fn views_are_the_engine_s(hot: &HotSeat<'_>, rules: &GameRuleset) {
        for seat in hot.seats() {
            let record = engine::parse(&hot.record(seat.player).unwrap()).unwrap();
            assert_eq!(hot.since(seat.player, None).unwrap().0, record);
            let observed = observe(hot.state(), rules, Viewer::Player(seat.player));
            // An own hero's facts are `observe`'s alone (protocol v107, `MCL-STUB-100`): the
            // fold keeps them as they were.
            let unfacted = |view: &GameObservation| {
                let mut view = view.clone();
                view.heroes.iter_mut().for_each(|hero| hero.facts = None);
                view
            };
            assert_eq!(
                seat.view.as_ref().map(unfacted),
                Some(unfacted(&observed)),
                "colour {}",
                seat.colour
            );
        }
    }

    #[test]
    fn the_turn_s_duration_is_the_original_s_minutes() {
        let minutes = |d| clock(d).unwrap().turn_ms.map(|ms| ms / 60_000);
        assert_eq!(minutes(0), Some(1));
        assert_eq!(minutes(6), Some(15));
        assert_eq!(minutes(9), Some(30));
        assert_eq!(clock(UNLIMITED).unwrap(), Clock::UNLIMITED);
        let e = clock(11).unwrap_err();
        assert_eq!(e, "the turn's duration 11: none (0 to 10)");
        let limited = clock(2).unwrap();
        assert_eq!(
            (limited.level_up_ms, limited.battle),
            (None, Allowance::DEFAULT)
        );
    }

    #[test]
    fn two_humans_pass_the_turn_each_seat_its_own_view() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("seats", TWO);
        let mut game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        game.names = [Some("Ann".into()), Some("Bo".into()), Some("Cy".into())]
            .into_iter()
            .chain(core::iter::repeat(None))
            .take(8)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let names: Vec<_> = hot.seats().iter().map(|s| s.name.as_deref()).collect();
        assert_eq!(names, [Some("Ann"), Some("Bo")]);
        // E27 M5 T1a: no result while the game runs.
        assert_eq!(hot.result(), None);
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.turn(), Some(red));
        assert!(hot.seat(red).unwrap().legal.is_some());
        assert_eq!(hot.seat(blue).unwrap().legal, None);
        views_are_the_engine_s(&hot, &rules);
        // Each seat counts its own turns' starts (E24 M5 T8, F1, R1-1), not another's.
        let turns = |hot: &HotSeat<'_>| [red, blue].map(|p| hot.seat(p).unwrap().turns());
        let first = turns(&hot);
        // Red's End Turn: Blue's turn the same day, each view the engine's still.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert_eq!(hot.seat(red).unwrap().legal, None);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(turns(&hot), [first[0], first[1] + 1]);
        // Blue's: Red's on the next day.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        for seat in hot.seats() {
            let view = seat.view.as_ref().unwrap();
            assert_eq!((view.day, view.viewer), (2, seat.player.raw()));
        }
        assert_eq!(turns(&hot), [first[0] + 1, first[1] + 1]);
        assert_eq!(hot.seat(PlayerId::new(2)), None);
        // No clock runs: none is told, none to read.
        assert_eq!((hot.deadline(), hot.seat(red).unwrap().clock), (None, None));
    }

    #[test]
    fn a_hero_s_facts_are_the_engine_s_not_the_fold_s() {
        // E24 M6 T1b1 (MCL-STUB-100): the fold keeps an own hero's facts as they were; the host
        // reads them from the engine's projection, as `observe` gives them.
        use h3_protocol::wire::game::{ArmyCommand, ArmyRef, ArmySlot, Manage};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("facts", TWO);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, _) = hero(&hot, red);
        let folded = |hot: &HotSeat<'_>| {
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            let info = view.heroes.iter().find(|h| h.id == ours).unwrap();
            info.facts.clone().unwrap()
        };
        let observed = |hot: &HotSeat<'_>| {
            let view = observe(hot.state(), &rules, Viewer::Player(red));
            let info = view.heroes.into_iter().find(|h| h.id == ours).unwrap();
            info.facts.unwrap()
        };
        let before = folded(&hot);
        assert_eq!(hot.facts(red, ours), Some(before.clone()));
        // The first stack moved to the last slot: the fold keeps its old slot.
        let from = before.stacks[0].slot;
        let at = |slot| ArmySlot {
            army: ArmyRef::Hero { hero: ours },
            slot,
        };
        let moved = GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Move {
                    from: at(from),
                    to: at(6),
                },
            },
        };
        assert_eq!(hot.play(red, moved).unwrap(), None);
        let now = hot.facts(red, ours).unwrap();
        assert_eq!(now, observed(&hot));
        assert_ne!(now, folded(&hot));
        assert_eq!(folded(&hot), before);
        assert!(now.stacks.iter().any(|s| s.slot == 6));
        // Another player's hero, or none: no facts.
        assert_eq!(hot.facts(blue, ours), None);
        assert_eq!(hot.facts(red, u16::MAX), None);
    }

    #[test]
    fn a_loaded_game_is_restored_from_its_commands_and_played_on() {
        // E27 M5 T1a (decision 82): a game whose commands were played already (a save's) is
        // restored by re-running them: the same state, the same human in turn, each view the
        // engine's, every seat's record beginning at the load; then played on, its replay the
        // whole game's. A command the engine rejects is the restore's refusal.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("loaded", TWO);
        let mut game = begin(&file.0, None, (6, UNLIMITED), &rules).unwrap();
        game.names[1] = Some("Bo".into());
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        assert_eq!(
            hot.play(red, walk(ours, vec![WirePos { x: at.x + 1, ..at }]))
                .unwrap(),
            None
        );
        for _ in 0..3 {
            hot.end_turn().unwrap();
        }
        assert_eq!(hot.turn(), Some(blue));
        let saved = hot.replay(&game).unwrap();
        assert_eq!(saved.commands.len(), 4);
        let loaded = Game {
            played: saved.commands.clone(),
            ..game.clone()
        };
        // E27 M5 T1b: the game so far as a save from play keeps it is that game.
        assert_eq!(hot.saved(&game).unwrap(), loaded);
        let mut again = HotSeat::start(&loaded, &rules).unwrap();
        assert_eq!(again.state().state_hash(), hot.state().state_hash());
        assert_eq!(again.turn(), Some(blue));
        assert_eq!(again.seat(blue).unwrap().name.as_deref(), Some("Bo"));
        views_are_the_engine_s(&again, &rules);
        for seat in again.seats() {
            // Each record begins at the load: its snapshot the restored game's, numbered from 1.
            assert!(seat.told() < hot.seat(seat.player).unwrap().told());
            let record = again.record(seat.player).unwrap();
            assert!(record.contains("GameSnapshot"), "{record}");
        }
        // Played on: Blue's End Turn, then Red's turn on day 3 in both games.
        assert_eq!(again.end_turn().unwrap(), Some(red));
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        assert_eq!(again.state().state_hash(), hot.state().state_hash());
        let whole = again.replay(&loaded).unwrap();
        assert_eq!(whole.commands, hot.replay(&game).unwrap().commands);
        assert_eq!(whole.commands[..4], saved.commands[..]);
        // A save of the loaded game: the re-run commands first, then those played on.
        assert_eq!(again.saved(&loaded).unwrap().played, whole.commands);
        // A command the engine rejects: Blue's End Turn in Red's first turn.
        let refused = Game {
            played: vec![(h3_game::Actor::Player(blue), h3_game::GameCommand::EndTurn)],
            ..game
        };
        let e = HotSeat::start(&refused, &rules).unwrap_err();
        assert!(
            e.contains("the loaded game does not restore: Rejected { at: 0"),
            "{e}"
        );
    }

    #[test]
    fn a_human_walks_through_the_session_and_asks_its_moves() {
        use h3_protocol::wire::game::{AdventureCommand, Pos as WirePos};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("walks", TWO);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let hero = |player| {
            let view = hot.seat(player).unwrap().view.clone().unwrap();
            let h = view
                .adventure
                .heroes
                .iter()
                .find(|h| h.owner == player.raw());
            h.map(|h| (h.id, h.pos)).unwrap()
        };
        let ((ours, at), (theirs, _)) = (hero(red), hero(blue));
        let moves =
            |hot: &HotSeat<'_>, player, hero| match hot.query(player, GameQuery::Moves { hero }) {
                Some(GameAnswer::Moves { moves, .. }) => moves,
                _ => None,
            };
        // Red's hero's moves; none of Blue's hero for Red.
        let reach = moves(&hot, red, ours).unwrap();
        assert_eq!(reach.origin, at);
        assert!(moves(&hot, red, theirs).is_none());
        // A step east taken: its frames folded into Red's view.
        let east = WirePos { x: at.x + 1, ..at };
        let walk = |path| GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero: ours, path },
        };
        assert_eq!(hot.play(red, walk(vec![east])).unwrap(), None);
        let view = hot.seat(red).unwrap().view.clone().unwrap();
        assert!(
            view.adventure
                .heroes
                .iter()
                .any(|h| (h.id, h.pos) == (ours, east))
        );
        // A path of no neighbours refused, nothing changed but the told rejection.
        let far = WirePos { x: at.x + 9, ..at };
        assert!(hot.play(red, walk(vec![far])).unwrap().is_some());
        assert_eq!(hot.seat(red).unwrap().view.as_ref(), Some(&view));
        views_are_the_engine_s(&hot, &rules);
        // Blue's turn: Red's hero has no moves now.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert!(moves(&hot, red, ours).is_none());
        // E24 M5 T8 (F1, R2-6): a command is its seat's: Red's, out of its turn, is refused by the
        // host before the game sees it (nothing told), never played as Blue's.
        let told = |hot: &HotSeat<'_>| [red, blue].map(|p| hot.seat(p).unwrap().told());
        let before = told(&hot);
        let e = hot.play(red, walk(vec![at])).unwrap_err();
        assert_eq!(e, "colour 0: not the human in turn");
        assert_eq!(told(&hot), before);
    }

    #[test]
    fn a_computer_s_turn_ends_at_once() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("computer", TWO);
        // Red the computer's: its turn ended at the start, Blue's the human's.
        let game = begin(&file.0, Some(&[1]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.turn(), Some(blue));
        let seat = hot.seat(red).unwrap();
        assert!(!seat.human && seat.legal.is_none() && seat.name.is_none());
        // Blue's End Turn: the day passes, Red's turn ended at once, Blue's again.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert_eq!(hot.seat(blue).unwrap().view.as_ref().unwrap().day, 2);
        // Red's record holds its turns ended (its own End Turns accepted).
        let record = hot.record(red).unwrap();
        assert_eq!(record.matches("GameAccepted").count(), 2, "{record}");
    }

    #[test]
    fn a_turn_whose_time_runs_out_ends() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("clock", TWO);
        // A minute's turn.
        let game = begin(&file.0, None, (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        hot.elapse(1_000).unwrap();
        let timer = hot.seat(red).unwrap().clock.and_then(|c| c.turn);
        assert!(timer.is_some(), "{:?}", hot.seat(red).unwrap().clock);
        let deadline = hot.deadline().unwrap();
        assert!(deadline > 1_000 && deadline <= 61_000, "{deadline}");
        hot.elapse(30_000).unwrap();
        assert_eq!(hot.turn(), Some(red));
        // A minute after the first reading: the session ends Red's turn, Blue's runs.
        hot.elapse(61_000).unwrap();
        assert_eq!(hot.turn(), Some(blue));
        views_are_the_engine_s(&hot, &rules);
    }

    #[test]
    fn no_human_starts_no_game() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("nobody", TWO);
        let mut game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        for player in &mut game.setup.players {
            player.human = false;
        }
        let e = HotSeat::start(&game, &rules).err().unwrap();
        assert!(e.ends_with("no player is human"), "{e}");
        game.setup.players[0].human = true;
        game.duration = 11;
        let e = HotSeat::start(&game, &rules).err().unwrap();
        assert!(e.ends_with("the turn's duration 11: none (0 to 10)"), "{e}");
    }

    #[test]
    fn a_seat_s_messages_follow_each_other() {
        let mut seat = Seat {
            player: PlayerId::new(0),
            colour: 3,
            human: true,
            name: None,
            view: None,
            legal: Some(Vec::new()),
            clock: None,
            n: 0,
            turns: 0,
        };
        let events = |n| ServerMessage::GameEvents {
            n,
            events: vec![GameEvent::TurnEnded { player: 0 }],
        };
        let e = seat.fold(events(2)).unwrap_err();
        assert_eq!(e, "colour 3: message 2 after 0");
        let e = seat.fold(events(1)).unwrap_err();
        assert_eq!(e, "colour 3: told the game before its snapshot");
        // A message without a number in the player's sequence passes, its number kept (E24 M5
        // T8, F1, R1-7: folded).
        let goodbye = ServerMessage::Goodbye {
            reason: h3_protocol::wire::GoodbyeReason::Paused,
        };
        assert_eq!(number(&goodbye), None);
        let told = seat.told();
        assert_eq!(seat.fold(goodbye), Ok(()));
        assert_eq!(seat.told(), told);
    }

    /// Red's hero in the west, Blue's beyond its sight on the same row.
    const SIGHTED: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [22, 3], owner = 1 }]\nview = [0, 0, 0]\n";

    #[test]
    fn a_hero_come_into_sight_in_another_s_turn_starts_the_view_set_up_again() {
        // E24 M5 T11b (the third hand test's 7, design §5.50): Blue's hero walks west into Red's
        // sight in Blue's turn. Red's folded view holds it (`HeroSighted`, protocol v104; before,
        // the fold could not add it and Red's view never showed it); Red's view set up again from
        // where it was left starts with it on the tile it came into sight on, its walk there a
        // known hero's, its step into sight first.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("sighted", SIGHTED);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let left = hot.leave(red, Vec::new()).unwrap();
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        let (theirs, at) = hero(&hot, blue);
        let place = |view: &GameObservation| {
            let hero = view.adventure.heroes.iter().find(|h| h.id == theirs);
            hero.map(|h| (h.pos, h.owner))
        };
        let held = |hot: &HotSeat<'_>| place(hot.seat(red).unwrap().view.as_ref().unwrap());
        assert_eq!(held(&hot), None);
        // In legs of four: a path ends at the tiles its walker explored.
        for leg in [1..=4, 5..=8, 9..=12, 13..=14] {
            let path = leg.map(|k| WirePos { x: at.x - k, ..at }).collect();
            assert_eq!(hot.play(blue, walk(theirs, path)).unwrap(), None);
        }
        views_are_the_engine_s(&hot, &rules);
        // The tile it came into sight on, as Red's record tells it.
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        let sighted: Vec<WirePos> = since.messages[1..]
            .iter()
            .flat_map(|m| match m {
                ServerMessage::GameEvents { events, .. } => events.clone(),
                _ => Vec::new(),
            })
            .filter_map(|e| match e {
                GameEvent::Adventure {
                    event:
                        AdventureEvent::HeroSighted {
                            hero, pos, owner, ..
                        },
                } if hero == theirs => Some((pos, owner)),
                _ => None,
            })
            .map(|(pos, owner)| {
                assert_eq!(owner, 1);
                pos
            })
            .collect();
        let [first] = sighted[..] else {
            panic!("sighted {sighted:?}");
        };
        assert!(first.x < at.x && held(&hot).is_some_and(|(pos, _)| pos.x < first.x));
        let ServerMessage::GameSnapshot { observation, .. } = &since.messages[0] else {
            panic!("no snapshot first");
        };
        let standing = observation.adventure.heroes.iter().find(|h| h.id == theirs);
        assert_eq!(standing.map(|h| (h.pos, h.owner)), Some((first, 1)));
        assert!(observation.heroes.iter().any(|h| h.id == theirs));
        assert_eq!(observation.adventure.heroes.len(), 2);
        // Laid out: Blue's hero shown at the start, its walk on from there a known hero's.
        let loaded = engine::live(since, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.raw).unwrap();
        let played = engine::played(&loaded, &art, &rules, &[]).unwrap();
        assert!(played.shown.iter().any(|&(id, _)| id == theirs));
        let walked: Vec<_> = played.others.iter().flat_map(|o| &o.walks).collect();
        let [walk] = walked[..] else {
            panic!("{} walks", walked.len());
        };
        assert_eq!(walk.hero, theirs);
        assert_eq!(walk.steps[0].from, None);
        assert!(walk.steps.len() > 1);
        // The whole record's start: the game's, Blue's hero not in it.
        let (whole, _) = hot.since(red, None).unwrap();
        let ServerMessage::GameSnapshot { observation, .. } = &whole.messages[0] else {
            panic!("no snapshot first");
        };
        assert_eq!(observation.adventure.heroes.len(), 1);
        // Blue's End Turn: Red saw Blue's turn live (a hot seat's shared screen), so Red's view
        // starts again where it ended, Blue's hero where it stands, no walk played again before
        // the cover; the heroes' facings the view left's.
        assert_eq!(hot.start_of(red, Some(left.clone())), Some(left.clone()));
        let left = Left {
            facings: vec![(hero(&hot, red).0, 3)],
            ..left
        };
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        let from = hot.start_of(red, Some(left.clone())).unwrap();
        assert!(from.n > left.n);
        assert_eq!(from.facings, left.facings);
        assert_eq!(place(&from.view), held(&hot));
        // Blue's next view (its first too) starts where Red's day-1 turn ended.
        assert!(hot.start_of(blue, None).is_some_and(|b| b.n < from.n));
        let (since, live) = hot.since(red, Some(&from)).unwrap();
        let loaded = engine::live(since, &bytes, &rules, live).unwrap();
        let played = engine::played(&loaded, &art, &rules, &[]).unwrap();
        assert!(played.others.iter().all(|o| o.walks.is_empty()));
        assert!(played.shown.iter().any(|&(id, _)| id == theirs));
    }

    #[test]
    fn a_view_left_is_set_up_again_from_where_it_was_left() {
        // E24 M5 T3b: Red's view left after its End Turn (its facings kept); at its next turn its
        // record since then begins at a snapshot of that view, numbered as the message it was
        // left at, and its next turn's start is the live start's first turn.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("left", TWO);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        let hero = hot.seat(red).unwrap().view.as_ref().unwrap().hero_list[0];
        let left = hot.leave(red, vec![(hero, 6)]).unwrap();
        assert_eq!(left.n, hot.seat(red).unwrap().told());
        assert_eq!(hot.leave(PlayerId::new(5), Vec::new()), None);
        // Nothing told since: the record since is the snapshot alone.
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        assert_eq!(since.header.first, left.n);
        assert_eq!(since.messages.len(), 1);
        assert_eq!(live.facings, [(hero, 6)]);
        // Blue's End Turn: Red's day 2 after the snapshot, as its whole record has it.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        let ServerMessage::GameSnapshot { n, observation } = &since.messages[0] else {
            panic!("no snapshot first");
        };
        assert_eq!((*n, observation), (left.n, &left.view));
        let (whole, _) = hot.since(red, None).unwrap();
        assert_eq!(
            whole.messages[whole.messages.len() - since.messages.len() + 1..],
            since.messages[1..]
        );
        let loaded = engine::live(since, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.raw).unwrap();
        let played = engine::played(&loaded, &art, &rules, &[]).unwrap();
        assert!(played.waits);
        assert_eq!(played.turns.len(), 1);
        let whole = engine::check(whole, &bytes, &rules).unwrap();
        let all = engine::played(&whole, &art, &rules, &[]).unwrap();
        assert_eq!(all.turns.last(), played.turns.first());
    }

    #[test]
    fn a_human_s_battle_with_a_monster_is_played_through_its_seat() {
        // E24 M5 T6a (design §5.33): Red's walk onto savage Peasants opens a battle the host
        // holds; its seat, fed from the battle's start, opened as the attacker; Red's turn runs
        // on, its legal commands the battle's; played to its end through the seat (the other side
        // the battle AI's), the seat's record is the battle the player's record shows; the
        // monster gone from the view, which is the engine's; Blue's computer turn ended after
        // Red's End Turn as before.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("monster", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(monsters(&hot, red), [north]);
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        assert_eq!(hot.fighting(), Some(red));
        let mut seat = hot.battle().unwrap();
        assert!(seat.opened());
        assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
        // The seat's header is the record's.
        let record = engine::parse(&hot.record(red).unwrap()).unwrap();
        assert_eq!(record.header, hot.header(red));
        assert_eq!(hot.turn(), Some(red));
        let legal = hot.seat(red).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Battle { .. }))
        );
        // No End Turn in a battle.
        assert!(hot.end_turn().is_err());
        let passes = fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert!(passes > 1);
        let text = hot.record(red).unwrap();
        let battles = h3_view::game_record::parse(&text).unwrap().battles();
        assert_eq!(battles.len(), 1);
        assert_eq!(seat.record(), Some(&battles[0].record));
        assert!(battles[0].at.ended.is_some(), "{:?}", battles[0].at);
        assert!(text.contains("BattleEnded"));
        // The battle won: the monster gone, the hero where it stood; nothing left open.
        assert_eq!(monsters(&hot, red), []);
        assert_eq!(hero(&hot, red), (ours, at));
        assert_eq!(hot.decision(red), None);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.returned(), Some(red));
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        assert!(hot.serve(&mut seat).is_err());
        // Red's End Turn: Blue's computer turn ended at once, Red's day 2.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        assert_eq!(hot.seat(red).unwrap().view.as_ref().unwrap().day, 2);
        let blue = hot.record(PlayerId::new(1)).unwrap();
        assert_eq!(blue.matches("GameAccepted").count(), 1);
    }

    #[test]
    fn a_human_s_battle_under_auto_combat_is_played_by_the_host() {
        // E24 M5 T6d (CLT-STUB-4, design §5.36): Red's battle with savage Peasants, every turn of
        // Red's handed to the host under Auto Combat: the original's computer plays Red's side
        // (as of a human's), its commands Red's, numbered by the seat; won, the seat's record is
        // the battle the player's record shows, the view the engine's; no question asked.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        assert!(seat.takes_auto());
        let asked = fight_auto(&mut seat, |s| hot.serve(s).unwrap(), |_| false);
        assert_eq!(asked, []);
        let text = hot.record(red).unwrap();
        let battles = h3_view::game_record::parse(&text).unwrap().battles();
        assert_eq!(seat.record(), Some(&battles[0].record));
        assert!(text.contains("BattleEnded") && !text.contains("GameRejected"));
        assert_eq!(monsters(&hot, red), []);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.returned(), Some(red));
    }

    #[test]
    fn auto_combat_s_question_is_the_host_s_and_its_answer_the_human_s() {
        // E24 M5 T6d (design §5.36; E17 design §12.19): a lone Pikeman against fifty Peasants
        // under Auto Combat. A game's battle never retreats yet (its retreat facts the defaults:
        // ADV-STUB-9), so the computer's test asks nothing and the hero is lost. Asked (the host's
        // yes put in by hand at the first turn): Cancel clears the question for the battle and
        // plays the stack's action, the battle on under Auto Combat to the hero's loss; OK plays
        // the computer's leaving, a monster's battle's Retreat. Either way the hero leaves the
        // map and the Peasants stay.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto-leave", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        for ok in [None, Some(false), Some(true)] {
            let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
            let mut seat = hot.battle().unwrap();
            if let Some(ok) = ok {
                while seat.turn().is_none() {
                    hot.serve(&mut seat).unwrap();
                    seat.poll(0).unwrap();
                }
                seat.auto(false).unwrap();
                let Some(ToHost::Auto { seq, .. }) = seat.take_outgoing().pop() else {
                    panic!("no request sent");
                };
                let asked = Some(Err(Question::Retreat));
                assert_eq!(
                    hot.auto_played(&mut seat, (red, seq), asked),
                    Ok(Vec::new())
                );
                assert_eq!(seat.question(), Some(Question::Retreat));
                seat.reply(ok).unwrap();
                hot.serve(&mut seat).unwrap();
                let fight = hot.fight.as_ref().unwrap();
                assert_eq!((fight.may_ask, fight.asked), (ok, None));
            }
            let asked = fight_auto(&mut seat, |s| hot.serve(s).unwrap(), |_| true);
            assert_eq!(asked, [], "answered {ok:?}");
            let text = hot.record(red).unwrap();
            let battles = h3_view::game_record::parse(&text).unwrap().battles();
            let retreated = h3_protocol::wire::Outcome::Retreat {
                side: Side::Attacker,
            };
            let result = battles[0].at.ended.map(|(_, result)| result);
            assert_eq!(result == Some(retreated), ok == Some(true), "{result:?}");
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            assert!(!view.hero_list.contains(&ours), "{:?}", view.hero_list);
            assert_eq!(monsters(&hot, red), [north]);
            views_are_the_engine_s(&hot, &rules);
            assert_eq!(hot.returned(), Some(red));
        }
    }

    #[test]
    fn auto_combat_s_refused_choice_is_replaced_by_defend() {
        // E24 M5 T9b (the user's review of 2026-12-02, design §5.42): a choice the engine refuses
        // is replaced by Defend, never by a Retreat or a Surrender the legal commands list
        // before it; Defend refused too, the next legal command but those two.
        let battle = |command| GameCommand::Battle { command };
        let (retreat, surrender) = (Command::Retreat {}, Command::Surrender {});
        let (wait, defend) = (Command::Wait {}, Command::Defend {});
        let legal = [retreat, surrender, wait, defend].map(battle);
        let shot = Command::Shoot { target: 1, at: 0 };
        assert_eq!(tried(shot, &legal), [shot, defend, wait]);
        assert_eq!(tried(retreat, &legal[..1]), [retreat, defend]);
        assert_eq!(tried(defend, &legal), [defend, wait]);
        // A game's battle: a lone Pikeman's shot refused at Red's first turn, Defend played as
        // Red's, not the first legal command (Wait, T6d's fallback); the battle goes on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto-refused", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        while seat.turn().is_none() {
            hot.serve(&mut seat).unwrap();
            seat.poll(0).unwrap();
        }
        let legal = hot.seats[red.index()].legal.clone().unwrap();
        assert_eq!(legal.first(), Some(&battle(wait)));
        assert!(legal.contains(&battle(retreat)));
        let accepted = |hot: &HotSeat<'_>| hot.record(red).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        seat.auto(false).unwrap();
        let Some(ToHost::Auto { seq, .. }) = seat.take_outgoing().pop() else {
            panic!("no request sent");
        };
        let refused = hot.auto_played(&mut seat, (red, seq), Some(Ok(shot)));
        assert_eq!(refused.map(|r| r.len()), Ok(1));
        assert_eq!(accepted(&hot), before + 1);
        assert!(hot.state().battle(red).unwrap().state().outcome().is_none());
        let text = hot.record(red).unwrap();
        let echo = text.lines().rfind(|l| l.contains("GameAccepted"));
        assert!(echo.is_some_and(|l| l.contains("Defend")), "{echo:?}");
    }

    #[test]
    fn a_computer_s_refused_battle_choice_is_replaced_by_defend() {
        // E24 M5 T9b (design §5.42; the user's review of 2026-12-02, as Auto Combat's): Red's
        // hero attacking Blue's, a computer's, whose twenty Archangels act first. A choice of the
        // computer's side the engine refuses is replaced by Defend, never by a Retreat or a
        // Surrender its legal commands list; the battle goes on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-refused", AMBUSH);
        let game = begin(&file.0, Some(&[0][..]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        // Red's walk played without the host's settling: Blue's side is to act.
        hot.seq += 1;
        let mut out = Vec::new();
        let seq = hot.seq;
        hot.session
            .play(red, seq, walk(ours, vec![east]), &mut out)
            .unwrap();
        hot.deliver(out).unwrap();
        let battle = hot.state().battle(blue).unwrap();
        assert_eq!(battle.owner_to_act(), Some(blue));
        let legal = hot.seats[blue.index()].legal.clone().unwrap();
        let battle = |command| GameCommand::Battle { command };
        assert!(legal.contains(&battle(Command::Retreat {})), "{legal:?}");
        let accepted =
            |hot: &HotSeat<'_>| hot.record(blue).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        let shot = Command::Shoot { target: 1, at: 0 };
        let mut out = Vec::new();
        assert!(hot.side_played(blue, shot, &mut out));
        hot.deliver(out).unwrap();
        assert_eq!(accepted(&hot), before + 1);
        let text = hot.record(blue).unwrap();
        let echo = text.lines().rfind(|l| l.contains("GameAccepted"));
        assert!(echo.is_some_and(|l| l.contains("Defend")), "{echo:?}");
        assert!(
            hot.state()
                .battle(blue)
                .unwrap()
                .state()
                .outcome()
                .is_none()
        );
        // The host's own pass plays the computer's side on to the human's turn.
        hot.settle().unwrap();
        assert_ne!(hot.state().battle(blue).unwrap().owner_to_act(), Some(blue));
    }

    #[test]
    fn a_human_s_hero_lost_in_its_battle_leaves_the_map() {
        // E24 M5 T6a: a lone Pikeman defending against fifty Peasants: the hero lost leaves the
        // view, Red's turn runs on with its other hero, the Peasants stay.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("lost", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), defend);
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        assert!(!view.hero_list.contains(&ours), "{:?}", view.hero_list);
        assert!(view.adventure.heroes.iter().all(|h| h.id != ours));
        assert_eq!(monsters(&hot, red), [north]);
        assert_eq!(hot.returned(), Some(red));
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.end_turn().unwrap(), Some(PlayerId::new(1)));
    }

    #[test]
    fn a_battle_s_losses_show_in_the_view_after_it() {
        // E24 M5 T6a: twenty Pikemen beat ninety Peasants and lose some; `BattleEnded` carries no
        // survivors (SRV-STUB-9), and the host's view of Red is the engine's after the battle.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("losses", &peasants("[[0, 20]]", 90), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!(monsters(&hot, red), []);
        views_are_the_engine_s(&hot, &rules);
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        let army = view.adventure.heroes.iter().find(|h| h.id == ours);
        let own = army.and_then(|h| h.own.as_ref()).unwrap();
        // The seed's battle: some Pikemen fell.
        assert!(own.army.iter().all(|s| s.count < 20), "{:?}", own.army);
    }

    #[test]
    fn a_battle_won_may_leave_a_level_up_open() {
        // E24 M5 T6a: a thousand Peasants beaten by twenty Archangels: the hero's experience
        // reaches a level, whose offer is the open decision after the battle (Red's turn holds,
        // its legal commands the level-up's answers).
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("level", &peasants("[[13, 20]]", 1_000), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!(monsters(&hot, red), []);
        assert_eq!(hot.turn(), Some(red));
        assert_eq!(hot.session.state().waiting_for(), Some(red));
        let legal = hot.seat(red).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Answer { .. })),
            "{legal:?}"
        );
        assert_eq!(hot.returned(), Some(red));
    }

    #[test]
    fn a_human_s_attack_on_a_computer_is_played_and_its_level_up_answered() {
        // E24 M5 T8 (F1, R1-3; MCL-STUB-13 narrowed to a computer's attack): Red's hero attacking
        // Blue's, a computer's: the engine opens the battle, the host plays Blue's side with the
        // original's battle AI as Blue's commands; Blue's hero wins and levels up, its offer
        // answered with the engine's default; Red's turn runs on with its other hero.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-computer", AMBUSH);
        let game = begin(&file.0, Some(&[0][..]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let (theirs, there) = hero(&hot, blue);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(there, east);
        let accepted =
            |hot: &HotSeat<'_>| hot.record(blue).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(
            (hot.fighting(), hot.fighters()),
            (Some(red), [Some(red), None])
        );
        let mut seat = hot.battle().unwrap();
        assert_eq!(seat.humans(), [true, false]);
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        // Blue's side played as Blue's commands, and its level-up's answer.
        assert!(accepted(&hot) > before + 1, "{}", accepted(&hot));
        let blues = hot.seat(blue).unwrap().view.as_ref().unwrap();
        let details = blues.heroes.iter().find(|h| h.id == theirs);
        let level = details.and_then(|h| h.details.as_ref()).map(|d| d.level);
        assert_eq!(level, Some(2));
        assert_eq!(
            (hot.held(), hot.seat(blue).unwrap().legal.clone()),
            (None, None)
        );
        views_are_the_engine_s(&hot, &rules);
        // Red's hero lost, its other's turn runs on.
        assert_eq!(hot.returned(), Some(red));
        let reds = hot.seat(red).unwrap().view.as_ref().unwrap();
        assert!(!reds.adventure.heroes.iter().any(|h| h.id == ours));
        assert_eq!(hot.end_turn().unwrap(), Some(red));
    }

    #[test]
    fn a_defender_s_level_up_after_two_humans_battle_is_its_turn_to_answer() {
        // E24 M5 T8 (F1, R1-2; GAM-BAT-008, GAM-DEC-002): Red's hero attacking Blue's in Red's
        // turn, both humans': Blue's hero wins and levels up, its offer holding the game in Red's
        // turn: Blue is the human who may act (`waiting_for`), Red's commands refused until Blue
        // answered; then Red's turn runs on with its other hero.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-humans", AMBUSH);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighters(), [Some(red), Some(blue)]);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!((hot.held(), hot.turn()), (Some(blue), Some(blue)));
        assert_eq!(hot.seat(red).unwrap().legal, None);
        let legal = hot.seat(blue).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Answer { .. })),
            "{legal:?}"
        );
        assert_eq!(hot.returned(), Some(blue));
        let e = hot.play(red, walk(ours, vec![at])).unwrap_err();
        assert_eq!(e, "colour 0: not the human in turn");
        while hot.held() == Some(blue) {
            let answer = h3_protocol::wire::game::Answer::LevelUp {
                offer: h3_protocol::wire::game::SkillOffer::First,
            };
            assert_eq!(
                hot.play(blue, GameCommand::Answer { answer }).unwrap(),
                None
            );
        }
        assert_eq!(hot.turn(), Some(red));
        views_are_the_engine_s(&hot, &rules);
        // The engine's default answers the same way for a host that asks no one (play's, F1).
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        assert!(!hot.answer_default(blue).unwrap());
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        hot.returned();
        while hot.held() == Some(blue) {
            assert!(hot.answer_default(blue).unwrap());
        }
        assert_eq!(hot.turn(), Some(red));
    }

    /// Red's hero beside Blue's, each its colour's.
    const DUEL: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [4, 3], owner = 1 }]\nview = [0, 0, 0]\n";

    #[test]
    fn two_humans_battle_is_played_by_both_through_one_seat() {
        // E24 M5 T6c (design §5.34, CLT-STUB-5): Red's hero attacking Blue's in Red's turn of a
        // hot seat: the host holds the battle for both humans, Red's (the attacker's, whose turn
        // runs) record shown; one seat over both sides, each command played as its side's
        // player's, each query answered for it; the seat's record is Red's battle with Blue's
        // turns read in; both views the engine's after it, the loser's hero gone from both; the
        // game over (the loser left with nothing), no turn runs on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("duel", DUEL);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let (theirs, _) = hero(&hot, blue);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighting(), Some(red));
        let fight = hot.fight.as_ref().unwrap();
        assert_eq!(fight.humans, [Some(red), Some(blue)]);
        assert!(fight.messages.iter().any(|(p, _)| *p == blue));
        let mut seat = hot.battle().unwrap();
        assert!(seat.opened());
        assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
        assert_eq!(seat.humans(), [true, true]);
        let mut sides = [0, 0];
        let passes = fight_counting(&mut seat, |s| hot.serve(s).unwrap(), &mut sides);
        assert!(passes > 1);
        // Both sides played here: each human's commands accepted as its own.
        assert!(sides[0] > 0 && sides[1] > 0, "{sides:?}");
        let accepted = |p| {
            let text = hot.record(p).unwrap();
            text.matches("GameAccepted").count()
        };
        assert!(accepted(blue) >= sides[1], "{}", accepted(blue));
        let battles = |p| {
            let text = hot.record(p).unwrap();
            h3_view::game_record::parse(&text).unwrap().battles()
        };
        let (reds, blues) = (battles(red), battles(blue));
        assert_eq!((reds.len(), blues.len()), (1, 1));
        let record = seat.record().unwrap();
        assert_eq!(record.header, reds[0].record.header);
        assert!(record.events().eq(reds[0].record.events()));
        let turns = |r: &h3_view::record::Record| {
            (r.messages.iter())
                .filter(|m| matches!(m, ServerMessage::YourTurn { .. }))
                .count()
        };
        assert_eq!(
            turns(record),
            turns(&reds[0].record) + turns(&blues[0].record)
        );
        assert!(seat.over());
        // The views after it are the engine's; one hero lost, gone from both views.
        views_are_the_engine_s(&hot, &rules);
        let shown = |p: PlayerId| {
            let view = hot.seat(p).unwrap().view.as_ref().unwrap();
            let ids: Vec<u16> = view.adventure.heroes.iter().map(|h| h.id).collect();
            [ids.contains(&ours), ids.contains(&theirs)]
        };
        assert_eq!(shown(red), shown(blue));
        assert_eq!(shown(red).iter().filter(|&&s| s).count(), 1);
        let red_won = shown(red)[0];
        // E10 T4 (GAM-END-001, -004): the loser, left without a hero or a town on the duel map,
        // is out at the battle's check and the winner's team has won: no turn runs on.
        assert_eq!(hot.returned(), None);
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        // E27 M5 T1a (decision 80): the game over, its result as every view was told it; play
        // ends with it.
        let result = hot.result().unwrap();
        assert_eq!(result.why, EndReason::Conquest);
        // The winner's team the side whose hero is left (each colour its own team).
        assert_eq!(result.winner, Some(if red_won { 0 } else { 1 }));
        for seat in hot.seats() {
            assert_eq!(seat.view.as_ref().unwrap().result, Some(result));
        }
        let (line, end) = crate::play::without_turn(&hot, Some(red));
        // E27 M5 T6b (decision 112): the day and the winning human's score, the engine's.
        let winner = if red_won { red } else { blue };
        let view = |p: PlayerId| hot.seat(p).unwrap().view.as_ref().unwrap();
        let score = view(winner)
            .score
            .map(|s| (hot.seat(winner).unwrap().colour, s));
        assert!(score.is_some());
        assert_eq!(view(if red_won { blue } else { red }).score, None);
        let over = crate::play::Over {
            result,
            day: view(red).day,
            score,
        };
        assert_eq!(end, crate::play::End::Over(over));
        // Whichever human the window viewed last, the winner's score.
        let (_, end) = crate::play::without_turn(&hot, Some(blue));
        assert_eq!(end, crate::play::End::Over(over));
        let (_, end) = crate::play::without_turn(&hot, None);
        assert_eq!(end, crate::play::End::Over(over));
        assert!(
            line.starts_with("the game is over (") && line.ends_with("): play ends"),
            "{line}"
        );
        // Headless turns stop there (E24 M5 T8, F1, R1-9).
        let lines = crate::play::headless(&mut hot, 2).unwrap();
        assert_eq!(
            lines,
            [
                "start: no human's turn runs",
                "End Turn 1: no human's turn runs: the turns stop"
            ]
        );
    }

    /// Red's hero beside Blue's, Blue's an Archangel, faster than Red's army.
    pub(crate) const DUEL_SWIFT: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [4, 3], owner = 1, map_army = [[13, 1]] }]\n\
         view = [0, 0, 0]\n";

    #[test]
    fn a_two_humans_battle_whose_defender_acts_first_keeps_the_attacker_in_turn() {
        // E24 M5 T11b (the third hand test's 8, design §5.50): Red's hero attacking Blue's in
        // Red's turn, Blue's Archangel to act first: the engine lists the battle's legal commands
        // for Blue alone, yet Red stays the human in turn while the battle is open (its turn runs,
        // its battle held: before, no human was, and play ended); after the battle as before.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("duel-swift", DUEL_SWIFT);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighters(), [Some(red), Some(blue)]);
        assert_eq!(hot.seat(red).unwrap().legal, None);
        assert!(hot.seat(blue).unwrap().legal.is_some());
        assert_eq!((hot.turn(), hot.fighting()), (Some(red), Some(red)));
        // Through the battle: Red in turn at every pass while it is open, whichever side acts.
        let mut seat = hot.battle().unwrap();
        let mut acted = [false, false];
        for _ in 1..2_000 {
            assert!(hot.serve(&mut seat).unwrap().is_empty());
            seat.poll(0).unwrap();
            if seat.over() {
                break;
            }
            assert_eq!(hot.turn(), Some(red));
            for (side, player) in [(0, red), (1, blue)] {
                acted[side] |= hot.seat(player).unwrap().legal.is_some();
            }
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                seat.send(command).unwrap();
            }
        }
        assert!(seat.over());
        assert_eq!(acted, [true, true]);
        // Handed back: the battle's end decides as before (here the game over or Red's turn on).
        let after = hot.returned();
        assert_eq!(after, hot.turn());
        assert!(after.is_none() || after == Some(red), "{after:?}");
        views_are_the_engine_s(&hot, &rules);
    }

    /// E24 M5 T6e1's maps (design §5.37): Red's hero on (5, 5) with 150 Marksmen, a second hero of
    /// Red's far off, Blue's far off, and `object` (a situation's object table) whose entrance is a
    /// step north of the hero.
    fn guarded(object: &str) -> String {
        format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2, map_army = [[3, 50], [3, 50], [3, 50]] }}, \
             {{ at = [30, 5], class = 5 }}, {{ at = [32, 32], owner = 1 }}]\n\
             view = [0, 0, 0]\nobjects = [{object}]\n"
        )
    }

    #[test]
    fn a_school_of_war_is_asked_and_left_through_the_seat() {
        // E24 M5 T8 (F3, R3-1): the School of War's choice held open after Red's step (the
        // pack's gift of Attack or Defense, leave = true), asked by the view as a School's (of
        // War), whatever the class the view gives its object; its Cancel leaves it (the engine's
        // default), and Red's End Turn, refused while it is open, ends the turn.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits;
        use h3_map_view::reach::Pick;
        use h3_protocol::wire::game::{Answer, ChoiceKind, SchoolChoice};
        let rules = h3_battle_client::maps::rules().unwrap();
        // Objects.txt's line (the identifiers and numbers alone).
        let war = "AVSwar20.def 100111110000111110011111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 011111111 107 0 0 0";
        let object = "{ def = \"AVSwar20.def\", at = [6, 4] }";
        let file = MapFile::with("school-of-war", &guarded(object), &[war]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let decision = hot.decision(red).unwrap();
        assert!(
            matches!(&decision, Decision::Choice { choice }
                if matches!(choice.kind, ChoiceKind::Primary { leave: true, .. })),
            "{decision:?}"
        );
        for class in [107, 0] {
            let ask = visits::opened(&decision, [class, 0], None, "");
            assert!(
                matches!(ask, Some(Ask::School { war: true, .. })),
                "{ask:?}"
            );
        }
        assert!(hot.play(red, GameCommand::EndTurn {}).unwrap().is_some());
        let leave = crate::window::wire_answer(&decision, Pick::No, false).unwrap();
        assert_eq!(
            leave,
            Answer::School {
                choice: SchoolChoice::Leave
            }
        );
        let answer = GameCommand::Answer { answer: leave };
        assert_eq!(hot.play(red, answer).unwrap(), None);
        assert_eq!(hot.decision(red), None);
        assert_eq!(hot.end_turn().unwrap(), Some(red));
    }

    #[test]
    fn a_guards_question_is_asked_and_its_ok_fights_through_the_seat() {
        // E24 M5 T6e1 (design §5.37; `MCL-STUB-7` narrowed): a mine's, a dwelling's, a creature
        // bank's and a guarded pile's question, each the engine's offer held open after Red's
        // step, asked by the view as the original's box (no notice), its OK accepting the fight
        // (`wire_answer`); the battle opened for the host's seat and played to its end; Red's
        // record then lays the visit out as its question answered by the OK, the battle the OK's.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits::{self, Answered, Placed, Told};
        use h3_map_view::reach::Pick;
        use h3_protocol::wire::game::{Answer, Consent, OfferKind};
        let rules = h3_battle_client::maps::rules().unwrap();
        let text = include_str!("../../../map/assets/base.toml");
        let tables =
            h3_map_view::tables::load(&[h3_map_view::tables::parse(text).unwrap()], "base")
                .unwrap();
        // Objects.txt's lines (the identifiers and numbers alone).
        let mine = "AvMAbMG.def 000111111111111111111111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 000000100 53 7 0 0";
        let monastery = "AVGmonk0.def 001111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 011111111 17 35 0 0";
        let imps = "AVXbnk40.def 001111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 011111111 16 3 0 0";
        let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
        let pile = "{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
            guards = { army = [[0, 10]], text = \"Guards. Fight?\" } }";
        // Each kind: its name, its object, its template, its class and its question.
        type Kind<'a> = (&'a str, String, &'a str, [u32; 2], fn(&Ask) -> bool);
        let kinds: [Kind<'_>; 4] = [
            (
                "mine",
                "{ def = \"AvMAbMG.def\", at = [6, 4] }".into(),
                mine,
                [53, 7],
                |a| matches!(a, Ask::Mine),
            ),
            (
                "dwelling",
                "{ def = \"AVGmonk0.def\", at = [5, 4] }".into(),
                monastery,
                [17, 35],
                |a| {
                    matches!(a, Ask::Guarded { dwelling: 35, guards, several: false }
                        if guards.creature == 8 && guards.count > 0)
                },
            ),
            (
                "bank",
                "{ def = \"AVXbnk40.def\", at = [5, 4] }".into(),
                imps,
                [16, 3],
                |a| {
                    matches!(
                        a,
                        Ask::Bank {
                            kind: 3,
                            looted: false
                        }
                    )
                },
            ),
            (
                "pile",
                pile.into(),
                gold,
                [79, 6],
                |a| matches!(a, Ask::Text(t) if t.is_empty()),
            ),
        ];
        for (name, object, line, class, asked) in kinds {
            let file = MapFile::with(name, &guarded(&object), &[line]);
            let bytes = std::fs::read(&file.0).unwrap();
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(
                hot.play(red, walk(ours, vec![north])).unwrap(),
                None,
                "{name}"
            );
            // The engine's question held open: the view's own box, no notice.
            let decision = hot.decision(red).unwrap();
            assert_eq!(h3_map_view::notice::Notice::of(&decision), None, "{name}");
            let numbered = engine::Creatures::new(&rules).decision(&decision);
            let ask = visits::opened(&numbered, class, None, "").unwrap();
            assert!(asked(&ask) && ask.asks(), "{name}: {ask:?}");
            assert!(matches!(
                &decision,
                Decision::Offer { offer } if matches!(
                    offer.kind,
                    OfferKind::Fight {} | OfferKind::Guarded { .. }
                )
            ));
            // Its OK fights: the battle the host's seat follows, to its end.
            let answer = crate::window::wire_answer(&decision, Pick::Yes, false).unwrap();
            let accept = Answer::Offer {
                consent: Consent::Accept,
            };
            assert_eq!(answer, accept, "{name}");
            assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
            assert_eq!(hot.fighting(), Some(red), "{name}");
            let mut seat = hot.battle().unwrap();
            assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
            fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
            let text = hot.record(red).unwrap();
            let battles = h3_view::game_record::parse(&text).unwrap().battles();
            assert_eq!(battles.len(), 1, "{name}");
            assert_eq!(seat.record(), Some(&battles[0].record));
            assert!(battles[0].at.ended.is_some(), "{name}");
            views_are_the_engine_s(&hot, &rules);
            assert_eq!(hot.returned(), Some(red), "{name}");
            // Red's record laid out as the window lays it: the question answered by its OK, the
            // battle the OK began ended (won: 150 Marksmen).
            let (record, live) = hot.since(red, None).unwrap();
            let loaded = engine::live(record, &bytes, &rules, live).unwrap();
            let art = h3_map_view::art::MapArt::from_raw(&loaded.raw).unwrap();
            let played = engine::played(&loaded, &art, &rules, &[]).unwrap();
            let open = [(0, numbered)];
            let laid = visits::lay(
                &played.visits,
                Some(&open),
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            let Some(Told::Ask {
                ask: told,
                answered: Answered::Yes,
                ..
            }) = laid.first().map(|l| &l.told)
            else {
                panic!("{name}: {laid:?}");
            };
            assert!(asked(told), "{name}: {told:?}");
            let visit = played.visits.iter().find(|v| v.walk == 0).unwrap();
            let Some(Told::Fight { winner: 0, .. }) = visits::answer_fight(visit, 0) else {
                panic!("{name}: {:?}", visits::answer_fight(visit, 0));
            };
            // The record player's (E24 M5 T6e3, design §5.37): the record alone tells play's
            // question answered by its OK (a dwelling's guards by the battle's first snapshot), a
            // mine's its own (`Told::Guarded`), the battle the OK's.
            let record = visits::lay(
                &played.visits,
                None,
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            match (name, record.first().map(|l| &l.told)) {
                ("mine", Some(Told::Guarded { winner: 0, .. })) => {}
                (
                    _,
                    Some(Told::Ask {
                        ask,
                        answered: Answered::Yes,
                        ..
                    }),
                ) => assert_eq!(ask, told, "{name}"),
                (_, other) => panic!("{name}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_guards_battle_s_rest_is_the_record_s() {
        // E24 M5 T6e2 (design §5.37; `MCL-STUB-10`, `-9` lifted): each guarded object's OK fought
        // through the host's seat and won, the winner's level-ups answered; Red's record then lays
        // the battle's rest out as the engine gave it: a mine's flag, a dwelling's flag and its
        // hire next (a notice), a bank's reward, a pile's and an artifact's take, Pandora's
        // rewards; the answer's fight a guards' (its rest after a win). Lost, no rest and the hero
        // gone. An event's guards fought at once, told as a find's fight.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits::{self, Answered, Placed, Spoils, Told};
        use h3_map_view::finds::Find;
        use h3_map_view::notice::Notice;
        use h3_map_view::timeline::AfterBattle;
        use h3_protocol::wire::game::{Answer, Consent, SkillOffer};
        let rules = h3_battle_client::maps::rules().unwrap();
        let text = include_str!("../../../map/assets/base.toml");
        let tables =
            h3_map_view::tables::load(&[h3_map_view::tables::parse(text).unwrap()], "base")
                .unwrap();
        // Objects.txt's lines (the identifiers and numbers alone).
        let line = |def: &str, class: u32, subclass: u32, enter: &str| {
            format!(
                "{def} 0{} 1{} 111111111 {enter} {class} {subclass} 0 0",
                "1".repeat(47),
                "0".repeat(47)
            )
        };
        let mine = "AvMAbMG.def 000111111111111111111111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 000000100 53 7 0 0"
            .to_owned();
        let monastery = line("AVGmonk0.def", 17, 35, "011111111");
        let imps = line("AVXbnk40.def", 16, 3, "011111111");
        let gold = line("AVTgold0.def", 79, 6, "000000001");
        let axe = line("AVA0007.def", 5, 7, "000000001");
        let pandora = line("AVA0128.def", 6, 0, "000000001");
        let event = line("AVZevnt0.def", 26, 0, "111111111");
        let guards = "guards = { army = [[0, 10]], text = \"Fight?\" }";
        let bare = "guards = { army = [[0, 10]] }";
        let gold_reward = "rewards = { resources = [0, 0, 0, 0, 0, 0, 1500] }";
        // Each kind: its name, its object, its template, its class and its rest.
        type Kind = (&'static str, String, String, [u32; 2], fn(&Spoils) -> bool);
        let kinds: [Kind; 6] = [
            (
                "mine",
                "{ def = \"AvMAbMG.def\", at = [6, 4] }".into(),
                mine.clone(),
                [53, 7],
                |s| *s == Spoils::Mine { resource: 7 },
            ),
            (
                "dwelling",
                "{ def = \"AVGmonk0.def\", at = [5, 4] }".into(),
                monastery,
                [17, 35],
                |s| *s == Spoils::Flagged,
            ),
            (
                "bank",
                "{ def = \"AVXbnk40.def\", at = [5, 4] }".into(),
                imps,
                [16, 3],
                |s| matches!(s, Spoils::Bank(r) if r.resources != [0; 7] || !r.creatures.is_empty()),
            ),
            (
                "pile",
                format!("{{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, {guards} }}"),
                gold.clone(),
                [79, 6],
                |s| {
                    matches!(
                        s,
                        Spoils::Find(
                            Find::Pile {
                                resource: 6,
                                amount: 500
                            },
                            _
                        )
                    )
                },
            ),
            (
                "artifact",
                format!("{{ def = \"AVA0007.def\", at = [5, 4], {guards} }}"),
                axe,
                [5, 7],
                |s| matches!(s, Spoils::Find(Find::Artifact { artifact: 7 }, _)),
            ),
            (
                "pandora",
                format!("{{ def = \"AVA0128.def\", at = [5, 4], {gold_reward}, {guards} }}"),
                pandora,
                [6, 0],
                |s| *s == Spoils::Rewards,
            ),
        ];
        let accept = Answer::Offer {
            consent: Consent::Accept,
        };
        // The winner's level-ups answered, each its first offer.
        let level_ups = |hot: &mut HotSeat<'_>, red| {
            while let Some(Decision::LevelUp { .. }) = hot.decision(red) {
                let answer = Answer::LevelUp {
                    offer: SkillOffer::First,
                };
                assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
            }
        };
        let laid_out = |hot: &HotSeat<'_>, red, bytes: &[u8]| {
            let (record, live) = hot.since(red, None).unwrap();
            let loaded = engine::live(record, bytes, &rules, live).unwrap();
            let art = h3_map_view::art::MapArt::from_raw(&loaded.raw).unwrap();
            let played = engine::played(&loaded, &art, &rules, &[]).unwrap();
            played.visits.into_iter().find(|v| v.walk == 0).unwrap()
        };
        for (name, object, template, class, rest) in kinds {
            // A file of its own (the question's test writes the same names alongside).
            let file = MapFile::with(&format!("rest-{name}"), &guarded(&object), &[&template]);
            let bytes = std::fs::read(&file.0).unwrap();
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(
                hot.play(red, walk(ours, vec![north])).unwrap(),
                None,
                "{name}"
            );
            let answer = GameCommand::Answer { answer: accept };
            assert_eq!(hot.play(red, answer).unwrap(), None, "{name}");
            let mut seat = hot.battle().unwrap();
            fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
            assert_eq!(hot.returned(), Some(red), "{name}");
            level_ups(&mut hot, red);
            let visit = laid_out(&hot, red, &bytes);
            let spoils = visits::spoils(&visit, class);
            assert!(spoils.as_ref().is_some_and(rest), "{name}: {spoils:?}");
            let won = crate::paint::answer_fight(&visit, 0, (0, class[0])).unwrap();
            assert_eq!((won.winner, won.after), (0, AfterBattle::Boxes), "{name}");
            // The record player's the same (E24 M5 T6e3, design §5.37): its question answered by
            // its OK (a mine's its own), the rest the same spoils.
            let record = visits::lay(
                std::slice::from_ref(&visit),
                None,
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            let told = record.first().map(|l| &l.told);
            match (name, told) {
                ("mine", Some(Told::Guarded { winner: 0, .. })) => {}
                (
                    "pandora",
                    Some(Told::Ask {
                        ask: Ask::OpenBox { rewards, .. },
                        answered: Answered::Yes,
                        ..
                    }),
                ) => assert_eq!((rewards.resources[6], rewards.experience), (1500, 0)),
                (
                    "pile" | "artifact",
                    Some(Told::Ask {
                        ask: Ask::Text(text),
                        answered: Answered::Yes,
                        ..
                    }),
                ) => assert!(text.is_empty(), "{name}: the map's, the client's"),
                (
                    "dwelling" | "bank",
                    Some(Told::Ask {
                        ask: Ask::Guarded { .. } | Ask::Bank { .. },
                        answered: Answered::Yes,
                        ..
                    }),
                ) => {}
                _ => panic!("{name}: {told:?}"),
            }
            match name {
                // The flag raised after the battle, in Red's colour.
                "mine" | "dwelling" => assert_eq!(visit.flag, Some(0), "{name}"),
                _ => {}
            }
            if name == "dwelling" {
                // Its hire next, the engine's open decision: a notice in play (MCL-STUB-7).
                let hire = hot.decision(red).unwrap();
                assert!(Notice::of(&hire).is_some(), "{hire:?}");
            }
            if name == "pandora" {
                let open = [(
                    0,
                    Decision::Offer {
                        offer: h3_protocol::wire::game::Offer {
                            hero: ours,
                            object_type: 0,
                            anchor: north,
                            kind: h3_protocol::wire::game::OfferKind::OpenBox {},
                        },
                    },
                )];
                let laid = visits::lay(
                    std::slice::from_ref(&visit),
                    Some(&open),
                    |v| {
                        Some(Placed {
                            at: v.at,
                            object: 0,
                            class,
                            word: None,
                            beside: false,
                        })
                    },
                    &tables.map.finds,
                    |_| String::new(),
                );
                let Some(Told::Ask {
                    ask: Ask::OpenBox { rewards, .. },
                    answered: Answered::Yes,
                    ..
                }) = laid.first().map(|l| &l.told)
                else {
                    panic!("Pandora's: {laid:?}");
                };
                assert_eq!(rewards.resources[6], 1500);
                assert_eq!(
                    rewards.experience, 0,
                    "the battle's experience none of them"
                );
            }
        }
        // Lost: one Pikeman against a pile's 30 Archangels; no rest, the hero gone.
        let weak = "size = 36\nterrain = \"grass\"\n\
             heroes = [{ at = [5, 5], class = 2, map_army = [[0, 1]] }, \
             { at = [30, 5], class = 5 }, { at = [32, 32], owner = 1 }]\n\
             view = [0, 0, 0]\nobjects = [{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
             guards = { army = [[13, 30]], text = \"Fight?\" } }]\n";
        let file = MapFile::with("rest-lost", weak, &[&gold]);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let answer = GameCommand::Answer { answer: accept };
        assert_eq!(hot.play(red, answer).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        let visit = laid_out(&hot, red, &bytes);
        assert_eq!(visits::spoils(&visit, [79, 6]), None);
        let lost = crate::paint::answer_fight(&visit, 0, (0, 79)).unwrap();
        assert_eq!((lost.winner, lost.after), (1, AfterBattle::Lost));
        // An event's guards: fought at once on its tile, no question; told as a find's fight.
        let object = format!("{{ def = \"AVZevnt0.def\", at = [5, 4], {gold_reward}, {bare} }}");
        let file = MapFile::with("rest-event", &guarded(&object), &[&event]);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        assert_eq!(
            hot.fighting(),
            Some(red),
            "the event's guards fight at once"
        );
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        level_ups(&mut hot, red);
        let visit = laid_out(&hot, red, &bytes);
        let laid = visits::lay(
            std::slice::from_ref(&visit),
            Some(&[]),
            |v| {
                Some(Placed {
                    at: v.at,
                    object: 0,
                    class: [26, 0],
                    word: None,
                    beside: false,
                })
            },
            &tables.map.finds,
            |_| String::new(),
        );
        assert!(
            matches!(
                laid.first().map(|l| &l.told),
                Some(Told::Fight { winner: 0, .. })
            ),
            "{laid:?}"
        );
        // The record player's the same, on its tile (E24 M5 T6e3, design §5.37: by the switch).
        let laid = visits::lay(
            std::slice::from_ref(&visit),
            None,
            |v| {
                Some(Placed {
                    at: v.at,
                    object: 0,
                    class: [26, 0],
                    word: None,
                    beside: false,
                })
            },
            &tables.map.finds,
            |_| String::new(),
        );
        assert!(
            matches!(
                laid.first(),
                Some(visits::Laid {
                    told: Told::Fight { winner: 0, .. },
                    blocks: false,
                    ..
                })
            ),
            "{laid:?}"
        );
    }

    /// [`fight`] for a seat over both sides: each turn struck, the turns counted by side.
    fn fight_counting(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        sides: &mut [usize; 2],
    ) -> usize {
        for pass in 1..4_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return pass;
            }
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                sides[usize::from(seat.acting() == h3_protocol::wire::Seat::Defender)] += 1;
                seat.send(command).unwrap();
            }
        }
        panic!("the battle did not end");
    }
}
