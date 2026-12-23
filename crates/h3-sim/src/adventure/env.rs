//! The adventure environment: one game on an adventure map (ADR-0017 point 8, E08 T9a), its
//! battles included (E08 T19b1: a player in a battle acts in the battle phase), a battle's unowned
//! side played from the neutral seat (E08 T20b3a: [`Seat::Neutral`], as the system actor).
//!
//! **The game's end** (E10 T6b, the env's terminal; design note `E10-design.md` §16): the env's
//! games end by the rules (GAM-END-001 to -007): a step reports the players it defeated
//! ([`StepResult::defeated`]) and the game's result once it ended ([`StepResult::result`]), the
//! episode's terminal; a defeated player is never to move, and nobody is once the game is over. A
//! reset starts a fresh game. [`AdventureEnv::endless`] is the fixtures' switch (E10 decision 26):
//! the env's games made endless, as the E08 fixture maps' long workloads and tests need (their
//! players start without a town, or with nothing).
//!
//! **The computer seats** (E31 T5c, AI-Q62; ADR-0030 point 2): the seats the env's setup names
//! ([`AdventureEnv::with_computers`]) are its own, played by a [`Host`] of the original's computer
//! in the variant the caller names (faithful or fair, E31 T6f2; for evaluation, never training: E31
//! decision 3): its players count as computers (`human` false) and are played by the variant's
//! entry (`h3_game::computer::Variant::choose`) with their memories and streams, their battle sides
//! and, when named, the neutral seat by the variant's battle seat. A step and a
//! reset play them until an outside seat is to move or the episode is over (their commands are the
//! step's: its events, its journal); they are never to move from outside.

use std::fmt;
use std::sync::Arc;

use h3_battle::{Command, LegalCommands};
use h3_contracts::PlayerId;
use h3_game::{
    Actor, GameCommand, GameCommandError, GameObservation, GameResult, GameRuleset, GameSetup,
    GameSetupError, GameState, NoopSink, PuzzleView, Sink, Viewer, apply, observe,
};

use super::action::{self, Action, BuildingMask, EntryMask, Phase, Seat};
use crate::computer::{Host, Variant};

/// What a journaled step tells of each command it applied ([`AdventureEnv::step_journaled`]):
/// the state after it, its actor and the command.
pub type Journal<'j> = &'j mut dyn FnMut(&GameState, Actor, GameCommand);

/// Result of one environment step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepResult {
    /// The episode is over: the game ended ([`Self::result`], a terminal) or the day limit passed
    /// ([`Self::truncated`]).
    pub done: bool,
    /// The episode was cut off by the day limit (an RL truncation, not a game rule); never at the
    /// game's end.
    pub truncated: bool,
    /// The game's result when this step ended the game (GAM-END-004, -005, -007; E10 T6b): the
    /// episode's terminal, its winner a team or none. `None` while the game goes on.
    pub result: Option<GameResult>,
    /// The players this step defeated (GAM-END-001 to -003; E10 T6b), each told once, at the step
    /// whose check defeated it: their defeats are the state's (`GameState::defeated`).
    pub defeated: Players,
}

/// A set of a game's players (at most eight, a colour each): [`StepResult::defeated`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Players(u8);

impl Players {
    /// No player.
    pub const NONE: Self = Self(0);

    /// The players of `state` a check has defeated (GAM-END-003).
    fn defeated(state: &GameState) -> Self {
        (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .filter(|&player| state.defeated(player).is_some())
            .fold(Self::NONE, |set, player| set.with(player))
    }

    /// The set with `player` added (a player beyond the eighth is none of a set's).
    #[must_use]
    pub fn with(self, player: PlayerId) -> Self {
        match 1u8.checked_shl(u32::from(player.raw())) {
            Some(bit) => Self(self.0 | bit),
            None => self,
        }
    }

    /// Whether `player` is in the set.
    pub fn contains(self, player: PlayerId) -> bool {
        match 1u8.checked_shl(u32::from(player.raw())) {
            Some(bit) => self.0 & bit != 0,
            None => false,
        }
    }

    /// Whether the set is empty.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The players of the set, in id order.
    pub fn iter(self) -> impl Iterator<Item = PlayerId> {
        (0..8u8)
            .map(PlayerId::new)
            .filter(move |&player| self.contains(player))
    }
}

/// Why a step was refused. The environment is unchanged, but after [`Self::Computer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    /// The action does not decode to a command of the seat ([`action::decode`]).
    InvalidAction,
    /// The game rejected the command.
    Rejected(GameCommandError),
    /// The episode is over; call `reset`.
    EpisodeOver,
    /// The seat is one of the env's computer seats (E31 T5c, [`AdventureEnv::with_computers`]):
    /// its commands are the env's own.
    Hosted,
    /// The env's own commands after the step's could not go on (E31 T5c; ADR-0030 point 3:
    /// never): the step's command and the env's before the fault were applied, and the episode
    /// is over; [`AdventureEnv::fault`] tells what happened.
    Computer,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAction => f.write_str("invalid action"),
            Self::Rejected(e) => write!(f, "rejected: {e}"),
            Self::EpisodeOver => f.write_str("the episode is over"),
            Self::Hosted => f.write_str("a computer seat of the env"),
            Self::Computer => f.write_str("the env's computer could not go on"),
        }
    }
}

impl std::error::Error for StepError {}

/// Why the env's own commands stopped (E31 T5c; ADR-0030 point 3: never), which ends the episode
/// ([`AdventureEnv::fault`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The game refused one of the env's own commands: a computer seat's, or its answer of an
    /// outside player's handed automatic turn (E31 T4c).
    Refused {
        /// Whose command it was.
        actor: Actor,
        /// The command.
        command: GameCommand,
        /// The game's refusal.
        error: GameCommandError,
    },
    /// No seat but the env's computer seats was to move and none of them had a command: the game
    /// cannot go on.
    Stalled,
}

/// Why the env's computer seats were refused ([`AdventureEnv::with_computers`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatsError {
    /// A player the game does not have.
    Player(PlayerId),
    /// The game's build with the seats' players as computers (`human` false) failed.
    Setup(GameSetupError),
}

impl fmt::Display for SeatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Player(player) => write!(f, "no player {} in the game", player.raw()),
            Self::Setup(e) => write!(f, "setup: {e:?}"),
        }
    }
}

impl std::error::Error for SeatsError {}

/// The env's game of `setup` with `seed`, made endless when `endless` (`GameState::endless`, E10
/// decision 26: it defeats nobody and never ends), else by the rules (E10 T6b).
fn build(
    rules: &GameRuleset,
    setup: &GameSetup,
    seed: u64,
    endless: bool,
) -> Result<GameState, GameSetupError> {
    let state = GameState::new(rules, setup, seed)?;
    Ok(if endless { state.endless() } else { state })
}

/// A game on an adventure map as an RL environment, driven through `h3-game` as a player drives
/// it: each step is one seat's command, validated against the state and the actor it is issued
/// as (a player, the trusted identity of the agent; the system actor for the neutral seat, which
/// plays a battle's unowned side). Cheap to [`fork`](Self::fork): the rules and the setup are
/// shared, and the game state shares its static map and unchanged grid leaves (decision 6). Its
/// computer seats (E31 T5c, [`Self::with_computers`]) are its own: a fork's play on as the
/// original's would, their memories and streams copied.
#[derive(Debug, Clone)]
pub struct AdventureEnv {
    /// The computer seats and their fault (E31 T5c), shared by forks until one of them plays (a
    /// fork's copy can neither allocate nor fail: the `fork-*` workloads; a boxed copy cost 5 %
    /// of a fork, the env built in a temporary and copied).
    computers: Option<Arc<Computers>>,
    /// The rules and the setup, one count for a fork to copy (E31 T5c, the `fork-*` workloads).
    shared: Arc<Shared>,
    state: GameState,
    steps: u32,
    max_days: u32,
}

/// What an env's forks share: the rules and the game's setup.
#[derive(Debug, Clone)]
struct Shared {
    rules: GameRuleset,
    setup: Arc<GameSetup>,
}

/// The env's computer seats (E31 T5c, [`AdventureEnv::with_computers`]) and why they stopped.
#[derive(Debug, Clone)]
struct Computers {
    /// The seats' host; none: every seat outside.
    host: Option<Host>,
    /// Why the env's own commands stopped: the episode is then over.
    fault: Option<Fault>,
}

impl AdventureEnv {
    /// A new environment; the game starts with `seed` at the setup's difficulty and ends by the
    /// rules (E10 T6b: a step reports each defeat and the game's result, the episode's terminal).
    /// Episodes are also truncated when day `max_days + 1` starts, after `max_days` whole days
    /// (0 = no limit). A game built with no human player plays to one team (`GameState::new`): a
    /// day limit bounds it.
    ///
    /// # Errors
    ///
    /// The setup's [`GameSetupError`].
    pub fn new(
        rules: GameRuleset,
        setup: Arc<GameSetup>,
        seed: u64,
        max_days: u32,
    ) -> Result<Self, GameSetupError> {
        let state = build(&rules, &setup, seed, false)?;
        Ok(Self {
            computers: None,
            shared: Arc::new(Shared { rules, setup }),
            state,
            steps: 0,
            max_days,
        })
    }

    /// The env's computer seats (E31 T5c, AI-Q62, T6f2; ADR-0030 points 2, 14): `seats` played by
    /// the env as the original's computer in `variant` (the faithful original or the fair variant,
    /// every seat alike: [`Host`]), named by the caller: the fair one is the game's own and may
    /// train, the faithful one is for evaluation only (E31 decision 3). Each named player counts
    /// as a computer (`PlayerSetup::human` false: GAM-BAT-010, its starting resources, the
    /// computer's difficulty) and is played by the variant's entry
    /// (`h3_game::computer::Variant::choose`) with its memory and the stream of its seat under the
    /// game's seed, its battle sides by the variant's battle seat (`h3_battle_ai::choose` or
    /// `choose_fair`, ADR-0030 point 7: `crate::computer::fight`); the neutral seat, when named,
    /// plays a battle's unowned side by the same as the system actor, their streams drawn from the
    /// game's seed. The game is built again with them and `seed` (a reset's: the env keeps
    /// no seed; endless when the env is: call [`Self::endless`] first), and so is every reset's: the seats play until an outside seat is to move or the episode is
    /// over, at the game's start and after each step. They are never to move from outside
    /// ([`Self::to_move`]; a step of theirs is [`StepError::Hosted`]). Under `faithful` a
    /// battle with no human side (hosted players, an outside one the setup does not mark human,
    /// monsters) is decided at its start (GAM-BAT-018, `AI-QUIRK-7`): no seat is asked in it. No
    /// seats: every seat outside, as before. A recorder journals a game's start with [`Self::reset_journaled`].
    ///
    /// # Errors
    ///
    /// A [`SeatsError`]: a player the game does not have, or the setup's error.
    pub fn with_computers(
        mut self,
        seats: &[Seat],
        variant: Variant,
        seed: u64,
    ) -> Result<Self, SeatsError> {
        let players = self.shared.setup.players.len();
        if let Some(player) = seats
            .iter()
            .filter_map(|seat| seat.player())
            .find(|player| player.index() >= players)
        {
            return Err(SeatsError::Player(player));
        }
        let mut setup = Arc::clone(&self.shared.setup);
        for player in seats.iter().filter_map(|seat| seat.player()) {
            if setup.players[player.index()].human {
                Arc::make_mut(&mut setup).players[player.index()].human = false;
            }
        }
        let endless = self.state.is_endless();
        self.state = build(&self.shared.rules, &setup, seed, endless).map_err(SeatsError::Setup)?;
        Arc::make_mut(&mut self.shared).setup = setup;
        self.computers = (!seats.is_empty()).then(|| {
            Arc::new(Computers {
                host: Some(Host::new(seed, players, seats, variant)),
                fault: None,
            })
        });
        self.start(&mut NoopSink, None);
        Ok(self)
    }

    /// The computer seats' host (E31 T5c): their memories (ADR-0030 point 5); none without them.
    pub fn host(&self) -> Option<&Host> {
        self.computers.as_ref()?.host.as_ref()
    }

    /// Why the computer seats stopped (E31 T5c; ADR-0030 point 3: never), which ended the
    /// episode; none while they go on.
    pub fn fault(&self) -> Option<&Fault> {
        self.computers.as_ref()?.fault.as_ref()
    }

    /// Whether `seat` is one of the env's computer seats.
    fn hosted(&self, seat: Seat) -> bool {
        self.host().is_some_and(|host| host.hosts(seat))
    }

    /// The fixtures' switch (E10 decision 26): the env's game made endless (`GameState::endless`:
    /// every check runs and keeps the days, but nobody is defeated and the game never ends), and
    /// so every reset's game. For the long workloads and tests on the E08 fixture maps, whose
    /// players start without a town or with nothing; called on an env just made, before its first
    /// step. Never an agent's game of a real map (a shipped map's or a hosted one's).
    #[must_use]
    pub fn endless(mut self) -> Self {
        self.state = self.state.endless();
        self
    }

    /// Restarts the game with a new seed at the last game's difficulty: a fresh game, endless when
    /// the env is ([`Self::endless`]), its computer seats (E31 T5c) fresh and played until an
    /// outside seat is to move (their fault, never, ends the episode: [`Self::fault`]).
    ///
    /// # Errors
    ///
    /// The setup's [`GameSetupError`] (none, since the last game was built from it).
    pub fn reset(&mut self, seed: u64) -> Result<(), GameSetupError> {
        self.reset_with_difficulty(seed, self.difficulty())
    }

    /// Restarts the game with a new seed at `difficulty`, which later resets keep (E08 T14b; a
    /// map's import sets [`h3_game::DEFAULT_DIFFICULTY`]). The difficulty is setup input, checked
    /// by the game's build as the rest of the setup.
    ///
    /// # Errors
    ///
    /// The setup's [`GameSetupError`]: [`GameSetupError::Difficulty`] for a difficulty the rules
    /// have no starting resources for. The environment is then unchanged.
    pub fn reset_with_difficulty(
        &mut self,
        seed: u64,
        difficulty: u8,
    ) -> Result<(), GameSetupError> {
        self.restart(seed, difficulty, &mut NoopSink, None)
    }

    /// Like [`reset`](Self::reset), the computer seats' commands at the game's start (E31 T5c)
    /// going to `sink` and told to `journal` in order, with their actors and the state after each
    /// (a recorder's, as [`Self::step_journaled`]).
    ///
    /// # Errors
    ///
    /// The setup's [`GameSetupError`] (none, since the last game was built from it).
    pub fn reset_journaled<S: Sink>(
        &mut self,
        seed: u64,
        sink: &mut S,
        journal: Journal<'_>,
    ) -> Result<(), GameSetupError> {
        self.restart(seed, self.difficulty(), sink, Some(journal))
    }

    /// The reset of [`Self::reset_with_difficulty`], the computer seats' start going to `sink` and
    /// `journal`.
    fn restart<S: Sink>(
        &mut self,
        seed: u64,
        difficulty: u8,
        sink: &mut S,
        journal: Option<Journal<'_>>,
    ) -> Result<(), GameSetupError> {
        let mut setup = Arc::clone(&self.shared.setup);
        if setup.difficulty != difficulty {
            Arc::make_mut(&mut setup).difficulty = difficulty;
        }
        // The fixtures' switch is the state's own (`GameState::is_endless`), kept by a reset.
        self.state = build(&self.shared.rules, &setup, seed, self.state.is_endless())?;
        Arc::make_mut(&mut self.shared).setup = setup;
        let host = self.host().map(|host| host.restarted(seed));
        self.computers = host.map(|host| {
            Arc::new(Computers {
                host: Some(host),
                fault: None,
            })
        });
        self.start(sink, journal);
        Ok(())
    }

    /// A fresh game's start (E31 T5c), its computer seats fresh: no step yet, the seats played
    /// until an outside seat is to move (their fault kept: [`Self::fault`]).
    fn start<S: Sink>(&mut self, sink: &mut S, mut journal: Option<Journal<'_>>) {
        self.steps = 0;
        // A fault is kept in the env, which ends the episode; nothing else to tell here.
        let _ = self.settle(sink, &mut journal);
    }

    /// The game's difficulty (`GameSetup::difficulty`).
    pub fn difficulty(&self) -> u8 {
        self.shared.setup.difficulty
    }

    /// Whether the episode is over: the game ended (GAM-END-007, E10 T6b), the day limit passed
    /// or the computer seats could not go on ([`Self::fault`], E31 T5c: never).
    pub fn is_done(&self) -> bool {
        self.fault().is_some() || self.state.is_over() || self.past_limit()
    }

    /// Whether the day limit passed.
    fn past_limit(&self) -> bool {
        self.max_days != 0 && self.state.day() > self.max_days
    }

    /// The game's result, once it ended (GAM-END-007; `GameState::result`).
    pub fn result(&self) -> Option<GameResult> {
        self.state.result()
    }

    /// The seats that may act now (ADR-0017 point 8): the players in id order, those of the turn
    /// group whose turn is running (one in sequential play) and who are in no battle, and for each
    /// open battle the owner of its side to act (E08 T19b1: an attacked player acts in its battle
    /// outside its turn); then the neutral seat while a battle's side to act is owned by no player
    /// (a wandering monster's, E08 T20b3a: the caller plays it with a policy of its choice, the
    /// random agent until the battle lane ports the original's battle AI, decision 27); none once
    /// the episode is over (the game's end, E10 T6b, or the day limit). A defeated player is never
    /// to move (GAM-END-003: its turn ended at its defeat, its decisions dropped, and no turn of
    /// its starts again). While a level-up is open the game waits for it (ADR-0017 point 6,
    /// E08 T30): its owner alone, in its turn or not (a defender that won a battle answers before
    /// the player whose turn runs goes on). The env's computer seats (E31 T5c) are never to move:
    /// the env plays them.
    pub fn to_move(&self) -> impl Iterator<Item = Seat> + '_ {
        let done = self.is_done();
        let waiting = self.state.waiting_for();
        let neutral = !done && waiting.is_none() && self.state.unowned_battle().is_some();
        (0..=u8::MAX)
            .take(self.state.players())
            .map(PlayerId::new)
            .filter(move |&player| {
                !done && waiting.map_or_else(|| self.may_act(player), |owner| owner == player)
            })
            .map(Seat::Player)
            .chain(neutral.then_some(Seat::Neutral))
            .filter(move |&seat| !self.hosted(seat))
    }

    /// Whether `player` may act now: the owner of its battle's side to act, or with no battle a
    /// player whose turn is running.
    fn may_act(&self, player: PlayerId) -> bool {
        self.state.battle(player).map_or_else(
            || self.state.is_acting(player),
            |battle| battle.owner_to_act() == Some(player),
        )
    }

    /// The phase `seat` acts in ([`action::phase`]): the battle phase while its player is in a
    /// battle, and always for the neutral seat.
    pub fn phase(&self, seat: impl Into<Seat>) -> Phase {
        action::phase(&self.state, seat)
    }

    /// The size of an action's tile head: the map's tiles.
    pub fn tile_count(&self) -> usize {
        action::tile_count(&self.state)
    }

    /// Fills `mask` with the legal map entries of `seat` ([`action::legal_mask`]); none in the
    /// battle phase (none for the neutral seat) or once the episode is over.
    pub fn legal_mask(&self, seat: impl Into<Seat>, mask: &mut EntryMask) {
        action::legal_mask(&self.state, &self.shared.rules, seat, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal tiles of `seat` after choosing `entry`
    /// ([`action::tile_mask`]); none in the battle phase or once the episode is over.
    pub fn tile_mask(&self, seat: impl Into<Seat>, entry: usize, mask: &mut Vec<bool>) {
        action::tile_mask(&self.state, &self.shared.rules, seat, entry, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal buildings of `seat` after choosing `entry` and `tile`
    /// ([`action::building_mask`], E09 T19c1); none in the battle phase or once the episode is
    /// over.
    pub fn building_mask(
        &self,
        seat: impl Into<Seat>,
        entry: usize,
        tile: u32,
        mask: &mut BuildingMask,
    ) {
        action::building_mask(&self.state, &self.shared.rules, seat, entry, tile, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal battle entries of `seat` ([`action::battle_mask`]): a player's
    /// for the side it owns, the neutral seat's for the unowned side to act; none in the map
    /// phase, while the other side is to act, or once the episode is over. `legal` is scratch
    /// space.
    pub fn battle_mask(
        &self,
        seat: impl Into<Seat>,
        legal: &mut LegalCommands,
        mask: &mut crate::action::ActionMask,
    ) {
        action::battle_mask(&self.state, &self.shared.rules, seat, legal, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal spells of `seat` after the battle entry `entry`
    /// ([`action::spell_mask`]); none outside a battle or once the episode is over.
    pub fn spell_mask(
        &self,
        seat: impl Into<Seat>,
        entry: usize,
        legal: &mut LegalCommands,
        mask: &mut crate::action::SpellMask,
    ) {
        action::spell_mask(&self.state, &self.shared.rules, seat, entry, legal, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal targets of `seat` after the battle entry and spell
    /// ([`action::target_mask`]); none outside a battle or once the episode is over.
    pub fn target_mask(
        &self,
        seat: impl Into<Seat>,
        prefix: (usize, u16),
        legal: &mut LegalCommands,
        mask: &mut crate::action::TargetMask,
    ) {
        action::target_mask(&self.state, &self.shared.rules, seat, prefix, legal, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Fills `mask` with the legal second targets of `seat` after the battle entry, spell and
    /// target ([`action::second_mask`]); none outside a battle or once the episode is over.
    pub fn second_mask(
        &self,
        seat: impl Into<Seat>,
        prefix: (usize, u16, u16),
        legal: &mut LegalCommands,
        mask: &mut crate::action::TargetMask,
    ) {
        action::second_mask(&self.state, &self.shared.rules, seat, prefix, legal, mask);
        if self.is_done() {
            mask.fill(false);
        }
    }

    /// Plays `action` for `seat` (a player: the trusted identity of the agent issuing it; the
    /// neutral seat: the system actor): a map action or, in its battle, a battle action
    /// ([`action::decode`]).
    ///
    /// # Errors
    ///
    /// A [`StepError`]; the environment is then unchanged.
    pub fn step(&mut self, seat: impl Into<Seat>, action: Action) -> Result<StepResult, StepError> {
        self.step_with(seat, action, &mut NoopSink)
    }

    /// Like [`step`](Self::step), with the game's events (unprojected: every player's view of
    /// them is [`h3_game::project`]'s) going to `sink`.
    ///
    /// # Errors
    ///
    /// A [`StepError`]; the environment is then unchanged and no event was emitted.
    pub fn step_with<S: Sink>(
        &mut self,
        seat: impl Into<Seat>,
        action: Action,
        sink: &mut S,
    ) -> Result<StepResult, StepError> {
        let seat = seat.into();
        let command = self.decode(seat, action)?;
        self.step_command(seat, command, sink)
    }

    /// Like [`step_with`](Self::step_with), also returning the game command the action decoded to
    /// (E08 T9b): one reachable-tiles query, as a step; the command is cloned for the caller,
    /// which a plain step does not pay. A recorder takes [`step_journaled`](Self::step_journaled),
    /// which also gives the env's own answers after it (E31 T4c).
    ///
    /// # Errors
    ///
    /// A [`StepError`]; the environment is then unchanged and no event was emitted.
    pub fn step_decoded<S: Sink>(
        &mut self,
        seat: impl Into<Seat>,
        action: Action,
        sink: &mut S,
    ) -> Result<(StepResult, GameCommand), StepError> {
        let seat = seat.into();
        let command = self.decode(seat, action)?;
        let result = self.step_command(seat, command.clone(), sink)?;
        Ok((result, command))
    }

    /// Like [`step_with`](Self::step_with), telling `journal` each game command the step applied
    /// in order, with its actor and the state after it (what a replay records, E08 T9b; its
    /// checkpoints' hashes): the action's command, then the env's own answers of the agents'
    /// handed automatic turns (E31 T4c, [`Self::step_command`]).
    ///
    /// # Errors
    ///
    /// A [`StepError`]; the environment is then unchanged, no event was emitted and nothing told.
    pub fn step_journaled<S: Sink>(
        &mut self,
        seat: impl Into<Seat>,
        action: Action,
        sink: &mut S,
        journal: Journal<'_>,
    ) -> Result<StepResult, StepError> {
        let seat = seat.into();
        let command = self.decode(seat, action)?;
        self.play(seat, command, sink, Some(journal))
    }

    /// The command `action` decodes to for `seat`, unless the episode is over or the seat is a
    /// computer seat of the env's.
    fn decode(&self, seat: Seat, action: Action) -> Result<GameCommand, StepError> {
        self.outside(seat)?;
        action::decode(&self.state, &self.shared.rules, seat, action)
            .ok_or(StepError::InvalidAction)
    }

    /// Plays a game command for `seat` as a step, issued as the seat's actor ([`Seat::actor`]):
    /// a path of the player's own choice, which an action cannot name (a client computes its own
    /// paths, T8b2a). Since E31 T4c (AI-Q53) the env then answers each automatic Ballista's turn
    /// handed to a player's battle side (BAT-WAR-009: a computer player's hero's side is asked
    /// its leave question, GAM-BAT-015) as that player's `Automatic { ask_no_more: true }`: its
    /// agent is never asked, and the machine acts at once as on an unmarked side, so the action
    /// encodings, which have no entry for it, and the agents' decisions stay as they were; the
    /// answers are the step's own commands too (a recorder's, [`Self::step_journaled`]). Since E31
    /// T5c the env's computer seats then play until an outside seat is to move
    /// ([`Self::with_computers`]): their commands are the step's too.
    ///
    /// # Errors
    ///
    /// [`StepError::EpisodeOver`], [`StepError::Hosted`] or [`StepError::Rejected`]; the
    /// environment is then unchanged and no event was emitted. [`StepError::Computer`]: the
    /// command was applied, the env's own then stopped ([`Self::fault`]; never).
    pub fn step_command<S: Sink>(
        &mut self,
        seat: impl Into<Seat>,
        command: GameCommand,
        sink: &mut S,
    ) -> Result<StepResult, StepError> {
        self.play(seat.into(), command, sink, None)
    }

    /// Whether `seat` may step: the episode goes on and the seat is not a computer seat of the
    /// env's.
    fn outside(&self, seat: Seat) -> Result<(), StepError> {
        if self.is_done() {
            Err(StepError::EpisodeOver)
        } else if self.hosted(seat) {
            Err(StepError::Hosted)
        } else {
            Ok(())
        }
    }

    /// The step of `command` for `seat` ([`Self::step_command`]), each command applied told to
    /// `journal` when given.
    fn play<S: Sink>(
        &mut self,
        seat: Seat,
        command: GameCommand,
        sink: &mut S,
        mut journal: Option<Journal<'_>>,
    ) -> Result<StepResult, StepError> {
        self.outside(seat)?;
        // E10 T6b: the players defeated before the step, to tell its new defeats (the env keeps
        // no field of its own: a fork's copy stays as it was, measured on `fork-*`).
        let before = Players::defeated(&self.state);
        let actor = seat.actor();
        let told = journal.is_some().then(|| command.clone());
        apply(&mut self.state, &self.shared.rules, actor, command, sink)
            .map_err(StepError::Rejected)?;
        if let (Some(journal), Some(command)) = (journal.as_deref_mut(), told) {
            journal(&self.state, actor, command);
        }
        self.settle(sink, &mut journal)?;
        self.steps = self.steps.saturating_add(1);
        let result = self.state.result();
        let new = Players(Players::defeated(&self.state).0 & !before.0);
        let truncated = result.is_none() && self.past_limit();
        Ok(StepResult {
            done: result.is_some() || truncated,
            truncated,
            result,
            defeated: new,
        })
    }

    /// The env's own commands after a step's or at a game's start, each applied going to `sink`
    /// and told to `journal`: the answer of each automatic Ballista's turn handed to an outside
    /// player's battle side (E31 T4c: each side once a battle, its mark cleared), and the computer
    /// seats' commands (E31 T5c, their [`Host`]), until neither has one: an outside seat is to
    /// move or the episode is over. A refusal, or a game that goes on with no outside seat to move
    /// (a computer seat with no command), is the env's [`Fault`] (ADR-0030 point 3: never): kept,
    /// the episode over.
    fn settle<S: Sink>(
        &mut self,
        sink: &mut S,
        journal: &mut Option<Journal<'_>>,
    ) -> Result<(), StepError> {
        while !self.is_done() {
            let automatic = GameCommand::Battle(Command::Automatic { ask_no_more: true });
            let next = match self.handed() {
                Some(player) => Some((Actor::Player(player), automatic)),
                None => (self.computers.as_mut())
                    .and_then(|computers| Arc::make_mut(computers).host.as_mut())
                    .and_then(|host| host.next(&self.state, &self.shared.rules)),
            };
            let Some((actor, command)) = next else {
                break;
            };
            let kept = command.clone();
            if let Err(error) = apply(&mut self.state, &self.shared.rules, actor, command, sink) {
                return Err(self.fail(Fault::Refused {
                    actor,
                    command: kept,
                    error,
                }));
            }
            if let Some(journal) = journal.as_deref_mut() {
                journal(&self.state, actor, kept);
            }
        }
        if self.host().is_some() && !self.is_done() && self.to_move().next().is_none() {
            return Err(self.fail(Fault::Stalled));
        }
        Ok(())
    }

    /// Keeps `fault`, which ends the episode, and returns the step's error.
    fn fail(&mut self, fault: Fault) -> StepError {
        match &mut self.computers {
            Some(computers) => Arc::make_mut(computers).fault = Some(fault),
            None => {
                self.computers = Some(Arc::new(Computers {
                    host: None,
                    fault: Some(fault),
                }));
            }
        }
        StepError::Computer
    }

    /// The outside player whose battle side's turn is an automatic Ballista's handed to it
    /// (BAT-WAR-009, `h3_battle::BattleState::automatic_turn`), if any: the env's own answer is
    /// due (E31 T4c). A computer seat's is its battle AI's (E31 T5c).
    fn handed(&self) -> Option<PlayerId> {
        (0..=u8::MAX)
            .take(self.state.players())
            .map(PlayerId::new)
            .filter(|&player| !self.hosted(Seat::Player(player)))
            .find(|&player| {
                self.state.battle(player).is_some_and(|battle| {
                    battle.owner_to_act() == Some(player) && battle.state().automatic_turn()
                })
            })
    }

    /// An independent copy (for search and rollouts).
    pub fn fork(&self) -> Self {
        self.clone()
    }

    /// Canonical hash of the game state.
    pub fn state_hash(&self) -> u64 {
        self.state.state_hash()
    }

    /// What `viewer` may know of the game ([`h3_game::observe`]).
    pub fn observation(&self, viewer: PlayerId) -> GameObservation {
        observe(&self.state, &self.shared.rules, Viewer::Player(viewer))
    }

    /// `viewer`'s puzzle map (TWN-PUZ-001, -002; E09 T81b1, decision 305: [`h3_game::puzzle`]):
    /// built on request and never kept (about 24 400 instructions on the original's 48 pieces), so
    /// a step costs nothing for it. It changes only with the count every observation holds
    /// ([`GameObservation::obelisks`]): an agent asks again when that moves. None for a player the
    /// game does not have.
    pub fn puzzle(&self, viewer: PlayerId) -> Option<PuzzleView> {
        h3_game::puzzle(&self.state, &self.shared.rules, viewer)
    }

    /// What the neutral seat may know while it is to act: the battle it plays as its unowned
    /// side sees it ([`action::battle_of`], `h3_battle::observe`); none while no battle waits for
    /// it. The neutral seat sees nothing of the map.
    pub fn neutral_observation(&self) -> Option<h3_battle::Observation> {
        action::battle_of(&self.state, Seat::Neutral)
            .map(|(battle, side)| h3_battle::observe(battle, self.shared.rules.battle(), side))
    }

    /// Accepted steps in this episode.
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// The day, from 1.
    pub fn day(&self) -> u32 {
        self.state.day()
    }

    /// The game state (for tools and tests; agents should use observations).
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// The rules.
    pub fn rules(&self) -> &GameRuleset {
        &self.shared.rules
    }
}
