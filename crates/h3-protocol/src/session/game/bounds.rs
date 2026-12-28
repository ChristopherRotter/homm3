//! A seat's commands bounded (E16 M5 T18; SRV-Q30's major finding, the user's answers of
//! 2026-11-14), sans I/O: the host's bounds ([`CommandBounds`], `h3-server`'s `[limits]`) on how
//! far one player's free commands may grow the game's journal while the others wait.
//!
//! - **A turn's map commands**: a player's accepted commands on the map (an adventure's, a
//!   management one, a town's, since E08 T142a a cast on the map) in its running turn, counted afresh at each of its turns (by its
//!   day, as its turn's timer: a player acts once a day), and since E16 M7 T1 (protocol v102) its
//!   answers that keep their window open for another (a market's trades, an Altar's sacrifices, a
//!   Hill Fort's upgrades, a hire dialog's and a University's purchases). Past
//!   [`CommandBounds::per_turn`] they are rejected `TurnLimit`. Ending the turn, leaving a window,
//!   every other answer and a battle's commands are not counted here and never refused by it: the
//!   player can always finish its turn.
//! - **A battle's commands**: a player's accepted battle commands in its open battle (known by
//!   its identity, [`BattleKey`]), counted afresh in each battle. Past
//!   [`CommandBounds::per_battle`] its side is the computer's for the rest of the battle, as a
//!   side whose chess clock ran out (the system's journaled steps, `GameSession::drive`), and its
//!   own battle commands are rejected `BattleLimit`.
//! - **A day's settings** (E24 M8 T6c): a player's Quick Combat settings (`QuickCombat`, which
//!   it sends at any time, in another's turn too), counted afresh each day of the game. Past
//!   [`CommandBounds::per_turn`] they are rejected `TurnLimit`, so that a seat's settings cannot
//!   grow the journal more than its map commands while the others wait.
//! - **The system's commands in a battle** (E16 M5 T20, SRV-Q35; 2b's reviewer's finding 3): the
//!   system actor's accepted battle commands in one battle, an unowned side's and those it plays
//!   for players (a side past its clock or its bound), counted afresh in each battle. A battle both
//!   of whose sides the system plays has no end the host can force (the engine has no round
//!   limit; Defend against Defend never ends): once they reach
//!   [`CommandBounds::system_per_battle`] with the battle still open, the game is void
//!   ([`Counts::void`]): nothing more is applied or driven, and the host ends it as a battle past
//!   its limit of commands (`h3-server`: `Goodbye { CommandLimit }`, its journal to the void).
//!
//! A seat's counts never hold the system's commands for its player. Every count follows from the
//! journal's commands (each counted as the engine accepts it), so a restore re-runs and counts
//! them again (a game void at its last command is void again) and nothing of them is journaled;
//! the bounds are the hosting's (a restart's new `[limits]` apply to a restored game). A rejection
//! changes nothing and is not journaled.
//!
//! Provisional (the 2b and 2c review lists): the defaults, the commands each count holds, a
//! battle's count by its identity, `GameTurn` leaving out what a bound refuses.

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{
    Actor, AltarAnswer, Answer, GameCommand, GameState, HillFortAnswer, HireAnswer, MarketAnswer,
    SystemCommand, UniversityAnswer,
};

use super::{BattleKey, own_battle, players};
use crate::wire::game::GameReject;

/// The host's bounds on a seat's commands (E16 M5 T18), the module's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBounds {
    /// A player's map commands in its running turn, and its settings in a day (E24 M8 T6c);
    /// past it they are rejected `TurnLimit`.
    pub per_turn: u32,
    /// A player's commands in one of its battles; past it the computer plays its side.
    pub per_battle: u32,
    /// The system's commands in one battle (E16 M5 T20): an unowned side's and those it plays for
    /// players; reaching it with the battle still open voids the game.
    pub system_per_battle: u32,
}

impl CommandBounds {
    /// No bound: an in-process host's, a replay's (it vouches for its commands).
    pub const NONE: Self = Self {
        per_turn: u32::MAX,
        per_battle: u32::MAX,
        system_per_battle: u32::MAX,
    };

    /// The server's by default (provisional; measured 2026-11-14): the golden replays spend at
    /// most 26 map commands in a turn and 348 commands of a side in one battle
    /// (`tests/game_session.rs`), the XL fixtures' random play 16 and 361
    /// (`tests/game_bounds.rs`); both play through these bounds untouched. A turn's bound is far
    /// above, as a large map's late turns hold hundreds (eight heroes, dozens of towns' builds and
    /// hires), a battle's about ten times the most. The system's in one battle (E16 M5 T20,
    /// measured 2026-11-14): at most 505 on the golden replays, 295 on the XL fixtures; its bound
    /// is a hosted battle's limit of commands, about twenty times the most and above a seat's bound
    /// with the computer's answers to it (which count), so that two sides the system plays still
    /// have about two thousand commands to end their battle.
    pub const DEFAULT: Self = Self {
        per_turn: 1_000,
        per_battle: 4_000,
        system_per_battle: 10_000,
    };
}

/// What an accepted command counts against: a player's turn's map commands or its battle's, or
/// the system's commands in a battle (each battle by its key before the command).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Counted {
    Map(PlayerId),
    Setting(PlayerId),
    Battle(PlayerId, BattleKey),
    System(BattleKey),
}

/// A player's map commands in a turn: the turn by its day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TurnCount {
    day: Option<u32>,
    spent: u32,
}

/// The players' counts (the module's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Counts {
    bounds: CommandBounds,
    /// By player index.
    turns: Vec<TurnCount>,
    /// By player index: its settings in a day (E24 M8 T6c), the day by its number.
    settings: Vec<TurnCount>,
    /// By player index: its open battle's key and its commands there.
    battles: Vec<Option<(BattleKey, u32)>>,
    /// The battle the system commanded last, while it is open, and its commands there.
    system: Option<(BattleKey, u32)>,
    /// Whether the system's commands reached their bound in a battle still open: the game is
    /// void.
    void: bool,
}

impl Counts {
    /// The counts of `players` players under `bounds`, none started.
    pub(super) fn new(bounds: CommandBounds, players: usize) -> Self {
        Self {
            bounds,
            turns: vec![
                TurnCount {
                    day: None,
                    spent: 0
                };
                players
            ],
            settings: vec![
                TurnCount {
                    day: None,
                    spent: 0
                };
                players
            ],
            battles: vec![None; players],
            system: None,
            void: false,
        }
    }

    /// What `actor`'s `command` counts against if the engine accepts it, in `state` before it: a
    /// player's map command its turn's, its battle command its battle's, its setting its day's
    /// (E24 M8 T6c), the system's battle command (an unowned side's, a player's side's) the
    /// system's in that battle; nothing else counts.
    pub(super) fn of(state: &GameState, actor: Actor, command: &GameCommand) -> Option<Counted> {
        let Actor::Player(player) = actor else {
            let battle = match command {
                GameCommand::Battle(_) => state.unowned_battle(),
                GameCommand::System(SystemCommand::Battle { player, .. }) => state.battle(*player),
                _ => None,
            };
            return battle.map(|battle| Counted::System(BattleKey::open(battle)));
        };
        Some(match command {
            GameCommand::Adventure(_)
            | GameCommand::Manage(_)
            | GameCommand::Town(_)
            | GameCommand::Cast { .. } => Counted::Map(player),
            GameCommand::Answer(answer) if keeps_open(answer) => Counted::Map(player),
            GameCommand::Battle(_) => {
                Counted::Battle(player, own_battle(state, player).map(BattleKey::of)?)
            }
            GameCommand::QuickCombat { .. } => Counted::Setting(player),
            GameCommand::EndTurn | GameCommand::Answer(_) | GameCommand::System(_) => return None,
        })
    }

    /// Follows the game after an accepted command (and its build): the command's count
    /// (`counted`, [`Counts::of`]'s before it) taken, then each player's turn counted afresh at
    /// each of its turns, and a battle's count dropped once that battle is no longer its open one;
    /// the game void when the system's count in a battle still open reached its bound, decided
    /// afresh at each command (E16 M5 T24, 2c's reviewer: a restore under a lowered bound voids
    /// a battle still open, never one long over).
    pub(super) fn sync(&mut self, state: &GameState, counted: Option<Counted>) {
        let add = |held: Option<(BattleKey, u32)>, key| {
            let spent = held.filter(|(k, _)| *k == key).map_or(0, |(_, n)| n);
            Some((key, spent.saturating_add(1)))
        };
        match counted {
            Some(Counted::Map(player)) => {
                let spent = &mut self.turns[player.index()].spent;
                *spent = spent.saturating_add(1);
            }
            Some(Counted::Setting(player)) => {
                let (count, day) = (&mut self.settings[player.index()], state.day());
                let spent = if count.day == Some(day) {
                    count.spent
                } else {
                    0
                };
                *count = TurnCount {
                    day: Some(day),
                    spent: spent.saturating_add(1),
                };
            }
            Some(Counted::Battle(player, key)) => {
                let battle = &mut self.battles[player.index()];
                *battle = add(*battle, key);
            }
            Some(Counted::System(key)) => self.system = add(self.system, key),
            None => {}
        }
        let day = state.day();
        let counts = (self.turns.iter_mut()).zip(&mut self.battles);
        for (player, (turn, battle)) in players().zip(counts) {
            if state.is_acting(player) && turn.day != Some(day) {
                *turn = TurnCount {
                    day: Some(day),
                    spent: 0,
                };
            }
            let open = own_battle(state, player).map(BattleKey::of);
            if battle.is_some_and(|(key, _)| Some(key) != open) {
                *battle = None;
            }
        }
        // Every battle has a player's side: one no player holds is over.
        let players = players().take(self.battles.len());
        let mut open = players.filter_map(|player| own_battle(state, player).map(BattleKey::of));
        if let Some((key, spent)) = self.system {
            if open.any(|held| held == key) {
                self.void = spent >= self.bounds.system_per_battle;
            } else {
                self.system = None;
                self.void = false;
            }
        }
    }

    /// Whether the game is void (E16 M5 T20): the system's commands in a battle reached their
    /// bound while it stayed open.
    pub(super) const fn void(&self) -> bool {
        self.void
    }

    /// The most commands a player spent now in its running turn and in its open battle, and the
    /// system's in the battle it commands (the tests' measures of the defaults).
    #[cfg(test)]
    pub(super) fn most(&self) -> (u32, u32, u32) {
        let turn = self.turns.iter().map(|t| t.spent).max().unwrap_or(0);
        let battle = (self.battles.iter().flatten()).map(|(_, n)| *n).max();
        let system = self.system.map_or(0, |(_, n)| n);
        (turn, battle.unwrap_or(0), system)
    }

    /// Whether `player`'s side in its open battle spent its bound: the computer's for the rest
    /// of the battle.
    pub(super) fn battle_out(&self, player: PlayerId) -> bool {
        let battle = self.battles.get(player.index()).copied().flatten();
        battle.is_some_and(|(_, spent)| spent >= self.bounds.per_battle)
    }

    /// Why a bound refuses `player`'s `command` in `state`, if one does; none for a player
    /// outside the game (the engine's to reject).
    pub(super) fn refuses(
        &self,
        state: &GameState,
        player: PlayerId,
        command: &GameCommand,
    ) -> Option<GameReject> {
        // A turn's count starts afresh with it (`sync`).
        let turn_full = || {
            let full = self.turns.get(player.index())?.spent >= self.bounds.per_turn;
            // Outside its turn a player's commands are refused by the engine, but in a trade
            // (GAM-TEM-005; E24 M6 T9): those count with its last turn's.
            let plays = state.is_acting(player) || state.trade(player).is_some();
            (full && plays).then_some(GameReject::TurnLimit {})
        };
        match command {
            GameCommand::Adventure(_)
            | GameCommand::Manage(_)
            | GameCommand::Town(_)
            | GameCommand::Cast { .. } => turn_full(),
            GameCommand::Answer(answer) if keeps_open(answer) => turn_full(),
            GameCommand::Battle(_) => self
                .battle_out(player)
                .then_some(GameReject::BattleLimit {}),
            // A day's settings (E24 M8 T6c), counted afresh each day.
            GameCommand::QuickCombat { .. } => {
                let count = self.settings.get(player.index())?;
                let full = count.day == Some(state.day()) && count.spent >= self.bounds.per_turn;
                full.then_some(GameReject::TurnLimit {})
            }
            GameCommand::EndTurn | GameCommand::Answer(_) | GameCommand::System(_) => None,
        }
    }
}

/// Whether an accepted `answer` may keep its window open for another (E16 M7 T1, the review's
/// major finding): a market's trade, transfer, sale or purchase, an Altar's sacrifice, a Hill
/// Fort's upgrade, a hire dialog's or a University's purchase. Such answers repeat as freely as
/// map commands (a transfer of one gold at a time), so they count as the turn's and are refused
/// past its bound; leaving the window, and every other answer, never are (the player can always
/// close it and end its turn).
const fn keeps_open(answer: &Answer) -> bool {
    match answer {
        Answer::Market(MarketAnswer::Leave)
        | Answer::Altar(AltarAnswer::Leave)
        | Answer::HillFort(HillFortAnswer::Leave)
        | Answer::Hire(HireAnswer::Close)
        | Answer::University(UniversityAnswer::Leave)
        | Answer::Offer(_)
        | Answer::LevelUp(_)
        | Answer::Chest(_)
        | Answer::Arena(_)
        | Answer::School(_)
        | Answer::Tavern(_)
        | Answer::Close
        | Answer::Stop => false,
        Answer::Market(_)
        | Answer::Altar(_)
        | Answer::HillFort(_)
        | Answer::Hire(_)
        | Answer::University(_) => true,
    }
}
