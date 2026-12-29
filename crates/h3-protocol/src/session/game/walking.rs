//! A walk in progress stepped on the session's clock (E24's last task, L7; MCL-Q87 (b), MCL-Q39
//! (a); GAM-DEC-014, GAM-SYS-004, ADR-0017 point 13), sans I/O.
//!
//! - **The pace.** A seat's `Walk` is one command that names how long its client shows a step
//!   (`wire::game::AdventureCommand::Walk`'s `step_ms`: the player's Walk Speed). The engine takes
//!   the walk's first step at once; the session takes each next one that long after the one before
//!   on the host's clock ([`super::GameSession::elapse`], [`super::GameSession::deadline`]), as the
//!   system actor's `Step`, so that the seat's stop, sent while a step shows, reaches the game
//!   before the next. A pace is bounded ([`STEP_MS_LEAST`], [`STEP_MS_MOST`]): no seat holds the game
//!   longer than it may idle anyway, nor takes a walk's steps in no time. One that names none, and a
//!   game restored (the pace is no entry), has [`STEP_MS`].
//! - **Whose.** A game of connections' alone: the in-process host asks each step itself
//!   ([`super::GameSession::system`]), when its player's screen has shown the one before.
//! - **What ends it.** Its last step; its owner's `Stop`, at once; its player handed over (the
//!   computer's answer, or the walk's default, that stop). **The end of its turn's time** walks it
//!   out: every step left at once, then the turn's end, as the original's, whose loop reads no clock
//!   (`hero_move_loop` 0x407B80), ends the turn once the hero stands; the seat gains no time by it.
//!   A seat's lost connection does not: the walk is its player's order and goes on at its pace, but
//!   not in a game nobody is in, where no time counts ([`super::GameSession::elapse`]).
//! - **Who is told what.** Every step is a command of its own, so each viewer is told what it may see
//!   of it as it happens: its `HeroStepped`, the tiles it explores, the owner its points. A viewer
//!   that sees nothing of a host's step is sent nothing at all, so neither a hidden walk's length nor
//!   its pace shows by the messages' count.
//! - **The journal.** `Walk`, each `Step` and the stop, where they came; the time a walk counted alone
//!   (no timer running with it) is no entry, for a restore steps the walk by its entries.

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::GameState;

use super::players;

/// A step's time where the walk names none, in milliseconds: the original's at Walk Speed 2, its
/// default (three frames of 50 ms).
pub const STEP_MS: u16 = 150;

/// The least and the most a walk's step may take (*provisional*): Walk Speed 4 draws a step at once,
/// Walk Speed 1 takes 200 ms.
pub const STEP_MS_LEAST: u16 = 10;
/// The most ([`STEP_MS_LEAST`]).
pub const STEP_MS_MOST: u16 = 1_000;

/// A player's walk as the session steps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Walking {
    /// How long a step of its takes.
    pace: u64,
    /// What is left until its next step; none without a walk in progress.
    left: Option<u64>,
}

/// The players' walks, by player index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Walks(Vec<Walking>);

impl Walks {
    /// None of `players` players walks.
    pub(super) fn new(players: usize) -> Self {
        let none = Walking {
            pace: u64::from(STEP_MS),
            left: None,
        };
        Self(vec![none; players])
    }

    /// The next walk's steps of `player`, a seat's, take `step_ms` each, within the bounds.
    pub(super) fn pace(&mut self, player: PlayerId, step_ms: Option<u16>) {
        let ms = step_ms.unwrap_or(STEP_MS);
        self.0[player.index()].pace = u64::from(ms.clamp(STEP_MS_LEAST, STEP_MS_MOST));
    }

    /// The walks as `state` stands after a command: one begun, or `stepped` by it, waits its pace for
    /// its next step; one over waits for none.
    pub(super) fn sync(&mut self, state: &GameState, stepped: Option<PlayerId>) {
        for (player, walk) in players().zip(&mut self.0) {
            let waits = walk.left.filter(|_| stepped != Some(player));
            let open = state.walk(player).is_some();
            walk.left = open.then(|| waits.unwrap_or(walk.pace));
        }
    }

    /// The time to the next step of any walk; none while nobody walks.
    pub(super) fn next_end(&self) -> Option<u64> {
        let left = self.0.iter().filter_map(|walk| walk.left);
        left.filter(|left| *left > 0).min()
    }

    /// Every walk waits `ms` less.
    pub(super) fn advance(&mut self, ms: u64) {
        for left in self.0.iter_mut().filter_map(|walk| walk.left.as_mut()) {
            *left = left.saturating_sub(ms);
        }
    }

    /// The first player whose walk's next step is due.
    pub(super) fn due(&self) -> Option<PlayerId> {
        let mut walks = players().zip(&self.0);
        walks.find_map(|(player, walk)| (walk.left == Some(0)).then_some(player))
    }
}
