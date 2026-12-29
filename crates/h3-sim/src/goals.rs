//! The goals' environment (E13 T3; ADR-0034 point 5): [`GoalEnv`], one whole game on an adventure
//! map played from goal question to goal question.
//!
//! Every seat is the fair computer player's ([`Host`], [`Variant::Fair`]; the faithful one trains
//! no agent, E31 decision 3). The learner's seats are asked where their heroes go
//! ([`Host::next_or_ask`]): a step answers the open question with the number of one of its rows,
//! and the game goes on, every seat's commands and every battle the env's own, until the next
//! question or the episode's end. A policy that always answers with the first row plays the fair
//! computer player's game, command for command (`tests`).
//!
//! A learner's player is marked human and any other a computer. So a learner's battles are fought,
//! never decided at their start (GAM-BAT-018), by the fair battle seat on every side (E13 decision
//! 6), and the game gives each side its kind's resources and difficulty (E13 decision 12: level at
//! Hard but for the starting gold).
//!
//! What the asked player sees is [`GoalEnv::observe_into`]'s, rows of numbers ([`observation`], E13
//! T4). The reward and the batch of many games come on top (E13 T5).

pub mod observation;
#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::Arc;

use h3_contracts::PlayerId;
use h3_game::computer::{AnswerError, GoalQuestion, Memory, Variant};
use h3_game::{EndReason, GameResult, GameRuleset, GameSetup, GameState, NoopSink, apply};

use crate::adventure::{Fault, Journal, Players, SeatsError};
use crate::computer::{Host, Next};
use observation::GOAL_OBSERVATION_LEN;

/// Why a step was refused; the environment is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    /// No question is open: the episode is over.
    EpisodeOver,
    /// The open question has only this many rows.
    NoSuchRow(usize),
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EpisodeOver => f.write_str("the episode is over"),
            Self::NoSuchRow(rows) => write!(f, "the question has only {rows} rows"),
        }
    }
}

impl std::error::Error for StepError {}

impl From<AnswerError> for StepError {
    fn from(error: AnswerError) -> Self {
        match error {
            AnswerError::NotAsked => Self::EpisodeOver,
            AnswerError::NoSuchRow(rows) => Self::NoSuchRow(rows),
        }
    }
}

/// How an episode ended for a player ([`GoalEnv::outcome`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Its team won the game.
    Won,
    /// Another team won, or the game ended without a winner on its team's loss: it was defeated,
    /// or its team met the scenario's special loss (GAM-VIC-015).
    Lost,
    /// Neither: the episode was cut at its day limit, or the game ended without a winner and not
    /// on this team's loss (its days ran out, nobody was left).
    Drawn,
}

/// One game played from goal question to goal question (the module's documentation). A plain
/// value: a [`fork`](Self::fork), taken at a question too, plays on as the original would, the
/// same answers giving the same game.
#[derive(Debug, Clone)]
pub struct GoalEnv {
    rules: GameRuleset,
    learners: Players,
    state: GameState,
    host: Host,
    /// The player whose question is open; none once the episode is over.
    asked: Option<PlayerId>,
    /// The questions answered, by player.
    questions: Vec<u32>,
    commands: u32,
    max_days: u32,
    fault: Option<Fault>,
}

impl GoalEnv {
    /// The game of `setup` under `rules` with `seed`, its players in `learners` the learner's and
    /// every other the fair computer player's, whatever `setup` says of their kind; played to its
    /// first question (or its end). It is cut when day `max_days + 1` starts, after `max_days`
    /// whole days (0: never, the game ends by its rules alone).
    ///
    /// # Errors
    ///
    /// [`SeatsError`]: a learner the game has no player for, or the setup's error.
    pub fn new(
        rules: GameRuleset,
        setup: Arc<GameSetup>,
        learners: Players,
        seed: u64,
        max_days: u32,
    ) -> Result<Self, SeatsError> {
        Self::journaled(rules, setup, learners, seed, max_days, &mut |_, _, _| {})
    }

    /// [`Self::new`], each command up to the first question told to `journal` (a recorder's, as
    /// [`Self::step_journaled`]).
    ///
    /// # Errors
    ///
    /// [`Self::new`]'s.
    pub fn journaled(
        rules: GameRuleset,
        mut setup: Arc<GameSetup>,
        learners: Players,
        seed: u64,
        max_days: u32,
        journal: Journal<'_>,
    ) -> Result<Self, SeatsError> {
        let players = setup.players.len();
        if let Some(player) = learners.iter().find(|player| player.index() >= players) {
            return Err(SeatsError::Player(player));
        }
        for index in (0..=u8::MAX).take(players) {
            let human = learners.contains(PlayerId::new(index));
            if setup.players[usize::from(index)].human != human {
                Arc::make_mut(&mut setup).players[usize::from(index)].human = human;
            }
        }
        let state = GameState::new(&rules, &setup, seed).map_err(SeatsError::Setup)?;
        let mut env = Self {
            rules,
            learners,
            state,
            host: Host::every(seed, players, Variant::Fair),
            asked: None,
            questions: vec![0; players],
            commands: 0,
            max_days,
            fault: None,
        };
        // No answer, so no refusal.
        let _ = env.advance(None, journal);
        Ok(env)
    }

    /// Answers the open question with its row `row` (`h3_game::computer`'s `OWN`, `STAY`, `PLACES`
    /// on) and plays the game to the next question or the episode's end.
    ///
    /// # Errors
    ///
    /// [`StepError`]: no question open, or no such row. The environment is unchanged.
    pub fn step(&mut self, row: usize) -> Result<(), StepError> {
        self.step_journaled(row, &mut |_, _, _| {})
    }

    /// [`Self::step`], each command it applied told to `journal` with its actor and the state
    /// after it.
    ///
    /// # Errors
    ///
    /// [`Self::step`]'s.
    pub fn step_journaled(&mut self, row: usize, journal: Journal<'_>) -> Result<(), StepError> {
        let player = self.asked.ok_or(StepError::EpisodeOver)?;
        self.advance(Some((player, row)), journal)
    }

    /// Plays from `answer`, or from a fresh game, to the next question or the episode's end. A
    /// command the game refuses, or a game no seat goes on with, is the env's [`Fault`] (ADR-0030
    /// point 3: never), which ends the episode.
    fn advance(
        &mut self,
        mut answer: Option<(PlayerId, usize)>,
        journal: Journal<'_>,
    ) -> Result<(), StepError> {
        while !self.is_done() {
            let next = (self.host).next_or_ask(&self.state, &self.rules, self.learners, answer)?;
            if let Some((player, _)) = answer.take() {
                self.asked = None;
                self.questions[player.index()] += 1;
            }
            let (actor, command) = match next {
                Some(Next::Command(actor, command)) => (actor, command),
                Some(Next::Question(player)) => {
                    self.asked = Some(player);
                    return Ok(());
                }
                None => {
                    self.fault = Some(Fault::Stalled);
                    break;
                }
            };
            let applied = apply(
                &mut self.state,
                &self.rules,
                actor,
                command.clone(),
                &mut NoopSink,
            );
            if let Err(error) = applied {
                self.fault = Some(Fault::Refused {
                    actor,
                    command,
                    error,
                });
                break;
            }
            self.commands += 1;
            journal(&self.state, actor, command);
        }
        Ok(())
    }

    /// The learner's player whose hero the open question is about; none once the episode is over.
    pub const fn asked(&self) -> Option<PlayerId> {
        self.asked
    }

    /// The open question, whose rows are the answers [`Self::step`] takes; none once the episode is
    /// over.
    pub fn question(&self) -> Option<&GoalQuestion> {
        self.host.memory(self.asked?).and_then(Memory::question)
    }

    /// Writes what the asked player sees at the open question over `out` ([`observation`]), zeros
    /// once the episode is over; whether a question is open.
    pub fn observe_into(&self, out: &mut [f32; GOAL_OBSERVATION_LEN]) -> bool {
        match (self.asked, self.question()) {
            (Some(player), Some(question)) => {
                observation::encode(&self.state, &self.rules, player, question, out);
                true
            }
            _ => {
                out.fill(0.0);
                false
            }
        }
    }

    /// Whether the episode is over: the game ended (GAM-END-007), its day limit passed, or it could
    /// not go on ([`Self::fault`]).
    pub fn is_done(&self) -> bool {
        self.fault.is_some() || self.state.is_over() || self.truncated()
    }

    /// Whether the day limit cut the episode (no rule of the game); never at the game's end.
    pub fn truncated(&self) -> bool {
        self.max_days != 0 && self.state.day() > self.max_days && !self.state.is_over()
    }

    /// The game's result, once it ended (GAM-END-007).
    pub fn result(&self) -> Option<GameResult> {
        self.state.result()
    }

    /// How the episode ended for `player`; none while it goes on, after a [`Self::fault`] and for
    /// a player the game does not have.
    pub fn outcome(&self, player: PlayerId) -> Option<Outcome> {
        self.state.team(player)?;
        if self.truncated() {
            return Some(Outcome::Drawn);
        }
        (self.result()).map(|result| outcome_of(&self.state, result, player))
    }

    /// Why the game could not go on (ADR-0030 point 3: never); none otherwise.
    pub const fn fault(&self) -> Option<&Fault> {
        self.fault.as_ref()
    }

    /// The learner's players.
    pub const fn learners(&self) -> Players {
        self.learners
    }

    /// The game's day.
    pub fn day(&self) -> u32 {
        self.state.day()
    }

    /// The questions `player` has answered.
    pub fn questions(&self, player: PlayerId) -> u32 {
        self.questions.get(player.index()).copied().unwrap_or(0)
    }

    /// The commands the game has applied, every seat's.
    pub const fn commands(&self) -> u32 {
        self.commands
    }

    /// An independent copy (for search and evaluation).
    // Inlined into its callers' crates: a second copy of the state's clone compiled in this one
    // takes the first out of `AdventureEnv::fork`'s body (+100 instructions a fork, `fork-*`).
    #[must_use]
    #[inline]
    pub fn fork(&self) -> Self {
        self.clone()
    }

    /// The canonical hash of the game's state.
    pub fn state_hash(&self) -> u64 {
        self.state.state_hash()
    }
}

/// How a game of `state` that ended with `result` did for its `player` ([`Outcome`]).
fn outcome_of(state: &GameState, result: GameResult, player: PlayerId) -> Outcome {
    let team = state.team(player);
    let out = |player| state.defeated(player).is_some();
    let lost = match (result.winner, result.why) {
        (Some(winner), _) if Some(winner) == team => return Outcome::Won,
        (Some(_), _) => true,
        (None, EndReason::Lost { player: loser, .. }) => state.team(loser) == team,
        (None, _) => {
            let mut players = (0..=u8::MAX).take(state.players()).map(PlayerId::new);
            out(player) && !players.all(out)
        }
    };
    if lost { Outcome::Lost } else { Outcome::Drawn }
}
