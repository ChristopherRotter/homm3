//! The game's end (E10 increment 1; design note `E10-design.md` §8, §12; E10 T4): a player's
//! defeat and the game's result, as the state holds them and the observation and the events show
//! them. The check that sets them is the state's (`state/end.rs`, GAM-END-006).

use h3_kernel::{CanonicalHash, StateHasher};

/// Why a player was defeated (GAM-END-001, GAM-END-002; survey `E10-teams.md` §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DefeatReason {
    /// It had no hero and no town at a check (GAM-END-001; the original's GENRLTXT 96 or 6).
    NoHeroNoTown,
    /// Its heroes held no town for seven of its own turns (GAM-END-002; GENRLTXT 8 or 9).
    DaysOut,
}

impl DefeatReason {
    /// The reason's tag in the state's hash and on the wire: 0 no hero and no town, 1 the days
    /// out.
    pub const fn tag(self) -> u8 {
        match self {
            Self::NoHeroNoTown => 0,
            Self::DaysOut => 1,
        }
    }
}

/// A player's defeat (GAM-END-003): the day of the check that found it and why. Public, as the
/// original's kingdom panel and its scenario dialogs show a vanquished colour (design note §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Defeat {
    /// The day, from 1.
    pub day: u32,
    /// Why.
    pub why: DefeatReason,
}

impl CanonicalHash for Defeat {
    /// The day, then the reason's tag ([`DefeatReason::tag`]).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(self.day);
        h.write_u8(self.why.tag());
    }
}

/// Why the game ended (GAM-END-004, GAM-END-005; decision 14). Increment 2 adds the scenario's
/// special conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndReason {
    /// One team is left and a human is among its players (GAM-END-004; GENRLTXT 660 to its
    /// humans).
    Conquest,
    /// No human is left among the players not defeated (GAM-END-005; D-84): the original's end
    /// when its last human is out.
    NoHumanLeft,
}

impl EndReason {
    /// The reason's tag in the state's hash and on the wire: 0 a conquest, 1 no human left.
    pub const fn tag(self) -> u8 {
        match self {
            Self::Conquest => 0,
            Self::NoHumanLeft => 1,
        }
    }
}

/// The game's result (GAM-END-004 to GAM-END-007; design note §8, §12): set once by the check
/// that ends the game, public.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameResult {
    /// The winning team ([`crate::GameState::team`]), if one: a conquest's, or the one team left
    /// when no human is.
    pub winner: Option<u8>,
    /// Why the game ended.
    pub why: EndReason,
}

impl CanonicalHash for GameResult {
    /// The winner (0 for none, else 1 and the team), then the reason's tag ([`EndReason::tag`]).
    fn hash_into(&self, h: &mut StateHasher) {
        match self.winner {
            None => h.write_u8(0),
            Some(team) => {
                h.write_u8(1);
                h.write_u8(team);
            }
        }
        h.write_u8(self.why.tag());
    }
}
