//! The score of a won game (GAM-SCO-001, -002; E10 T10c, increment 2's design note §32; survey
//! `E10-conditions.md` §3): the original's `scenario_base_score` 0x4F3E30 and
//! `scenario_win_screen` 0x4F3F60's final score, for each human player of the winning team. Not
//! state: it follows from the ended game, so it is neither hashed nor kept.
//!
//! *Agent's calls* (E10 T10c, change freely):
//! - **A defeated player has no score**, even on the winning team: it left the game (GAM-END-003),
//!   and the original shows the win screen to a human still playing (its screen player).
//! - **A difficulty past the original's five** (a ruleset with more rows of starting resources)
//!   scores with Normal's factor, 1.

use h3_contracts::PlayerId;

use super::{GameState, NO_GRAIL_FINDER};
use crate::end::{EndReason, Score};

/// The final score's factor by difficulty, Easy to Impossible (GAM-SCO-002), as a numerator over
/// a power of two: the original's `f32` 0.8, 1.0, 1.3, 1.6 and 2.0 (`difficulty_score_factors`
/// 0x67F558, read from the executable: `0x3F4CCCCD`, `0x3F800000`, `0x3FA66666`, `0x3FCCCCCD`,
/// `0x40000000`) exactly, 13 421 773 / 2²⁴ (above 0.8), 1, 10 905 190 / 2²³ (below 1.3: A-63,
/// `ADV-QUIRK-67`), 13 421 773 / 2²³ (above 1.6) and 2. Constants with the executable's address,
/// as `DAYS_WITHOUT_TOWN`: no rule of play reads them (design note §32), so not ruleset data.
// rule: GAM-SCO-002
pub(crate) const DIFFICULTY_SCORE_FACTORS: [(i64, u32); 5] = [
    (13_421_773, 24),
    (1, 0),
    (10_905_190, 23),
    (13_421_773, 23),
    (2, 0),
];

/// The base's bonus for the Grail's finder and for a conquest (GAM-SCO-001).
const BONUS: i64 = 25;

impl GameState {
    /// `player`'s score (GAM-SCO-001, -002; design note §32) once the game is over, for a human
    /// player of the winning team not defeated (the module's agent's call): the base from the
    /// day, its own towns at the end, the Grail's finder and a conquest, the total by the game's
    /// difficulty. None while the game goes on, for a game without a winner (a loss, the time, no
    /// human left without a team), for a computer (the hand-over's too, GAM-END-008), a player
    /// of another team or a player not in the game.
    // rule: GAM-SCO-001, GAM-SCO-002
    pub fn score(&self, player: PlayerId) -> Option<Score> {
        let result = self.result()?;
        let state = self.players.get(player.index())?;
        let winner = result.winner == Some(state.team);
        if !(winner && state.human && state.defeated.is_none()) {
            return None;
        }
        let adventure = &self.adventure;
        let towns = (adventure.map().towns().iter())
            .filter(|&&index| adventure.owner(index) == Some(player))
            .count();
        let finder = self.grail_finder() == Some(player);
        let base = base(self.day, towns, finder, result.why == EndReason::Conquest);
        Some(Score {
            base,
            total: total(base, adventure.difficulty()),
        })
    }

    /// The player whose human dug the Grail up last (GAM-SCO-001; the original's `grail_finder`
    /// 0x69950C): none until E09's increment 8's dig sets it (`ADV-STUB-23`).
    pub fn grail_finder(&self) -> Option<PlayerId> {
        // stub: ADV-STUB-23
        (self.grail_finder != NO_GRAIL_FINDER).then_some(PlayerId::new(self.grail_finder))
    }
}

#[cfg(test)]
impl GameState {
    /// Sets the Grail's finder (tests of the score's + 25 and the hash, E10 T10c, until E09's
    /// increment 8's dig sets it in play).
    pub(crate) fn set_grail_finder(&mut self, finder: Option<PlayerId>) {
        self.grail_finder = finder.map_or(NO_GRAIL_FINDER, PlayerId::raw);
    }
}

/// The base (GAM-SCO-001; `scenario_base_score` 0x4F3E30): 200 − (day + 10) / (towns + 5), the
/// division toward zero as the original's `i32`, + 25 for the Grail's finder and + 25 for a
/// conquest. The day counts from 1; a game long enough gives a negative base (2 000 days with one
/// town: −135).
// rule: GAM-SCO-001
pub(crate) fn base(day: u32, towns: usize, finder: bool, conquest: bool) -> i32 {
    let towns = i64::try_from(towns).unwrap_or(i64::MAX).saturating_add(5);
    let base = 200 - (i64::from(day) + 10) / towns
        + BONUS * i64::from(finder)
        + BONUS * i64::from(conquest);
    i32::try_from(base).unwrap_or(i32::MIN)
}

/// The final score (GAM-SCO-002; `scenario_win_screen` 0x4F3F60): the base times the difficulty's
/// `f32` factor in the x87, truncated toward zero by `crt_ftol`. A 16-bit base times a 24-bit
/// factor is exact in any x87 precision, so the `i64` product over the factor's power of two,
/// divided toward zero, is the original's number: on Hard a multiple of 10 scores one nearer zero
/// than 13 × base / 10 (200 → 259, −130 → −168; A-63, `ADV-QUIRK-67`).
// rule: GAM-SCO-002
pub(crate) fn total(base: i32, difficulty: u8) -> i32 {
    let (factor, shift) = (DIFFICULTY_SCORE_FACTORS.get(usize::from(difficulty)))
        .copied()
        .unwrap_or((1, 0));
    let total = i64::from(base) * factor / (1_i64 << shift);
    i32::try_from(total).unwrap_or(i32::MIN)
}
