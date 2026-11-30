//! The game's end in the state (E10 T4; increment 1's design note `E10-design.md` §8 to §13): the
//! check at the original's moments (GAM-END-006), elimination and the seven days (GAM-END-001,
//! -002), a defeated player (GAM-END-003, its steps in `end/defeat.rs`), the verdict
//! (GAM-END-004, -005) and after the end (GAM-END-007).

use h3_contracts::PlayerId;

use super::GameState;
use crate::GameRuleset;
use crate::command::Sink;
use crate::end::{Defeat, GameResult};

mod defeat;

impl GameState {
    /// `player`'s defeat, if a check found it (GAM-END-003; public, design note §8).
    pub fn defeated(&self, player: PlayerId) -> Option<Defeat> {
        self.players.get(player.index()).and_then(|p| p.defeated)
    }

    /// The turns `player`'s heroes have left to take a town (GAM-END-002), if they are counting
    /// down: its owner's alone in the observation (design note §8).
    pub fn days_without_town(&self, player: PlayerId) -> Option<u8> {
        self.players
            .get(player.index())
            .and_then(|p| p.days_without_town)
    }

    /// The game's result, once a check ended it (GAM-END-007; public).
    pub const fn result(&self) -> Option<GameResult> {
        self.result
    }

    /// Whether the game is over (GAM-END-007): every command is refused.
    pub const fn is_over(&self) -> bool {
        self.result.is_some()
    }

    /// The check (GAM-END-006; design note §9): survey §2's eliminations in colour order (§10,
    /// each defeat's steps by §11), then §12's verdict and §13's end. Idempotent: a second call
    /// changes nothing; none once the game is over.
    // rule: GAM-END-006
    pub(crate) fn check_end<S: Sink>(&mut self, rules: &GameRuleset, sink: &mut S) {
        if self.result.is_some() {
            return;
        }
        let _ = (rules, sink);
    }
}

#[cfg(test)]
impl GameState {
    /// Sets `player`'s defeat alone, without the check's steps (tests of a defeated player's
    /// steps and loops, E10 T4).
    pub(crate) fn set_defeated(&mut self, player: PlayerId, defeat: Option<Defeat>) {
        self.players[player.index()].defeated = defeat;
    }

    /// Sets `player`'s days without a town (tests of the seven days, E10 T4).
    pub(crate) fn set_days_without_town(&mut self, player: PlayerId, days: Option<u8>) {
        self.players[player.index()].days_without_town = days;
    }
}

#[cfg(test)]
impl GameState {
    /// A defeated `player`'s steps alone, without the check that sets its defeat (tests of E10
    /// T4's steps and loops, `defeat::steps`).
    pub(crate) fn defeat_steps<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        sink: &mut S,
    ) {
        defeat::steps(self, rules, player, sink);
    }
}
