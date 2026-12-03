//! The game's end (E10 increment 1; design note `E10-design.md` §8, §12; E10 T4): a player's
//! defeat and the game's result, as the state holds them and the observation and the events show
//! them. The check that sets them is the state's (`state/end.rs`, GAM-END-006). Since E10 T10b1
//! the scenario's special conditions end it too (GAM-VIC-015; increment 2's design note §31).

use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, StateHasher};

use crate::conditions::{GoalKind, LossKind};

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

/// Why the game ended (GAM-END-004, GAM-END-005; decision 14; since E10 T10b1 the scenario's
/// special conditions, GAM-VIC-015, increment 2's design note §31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndReason {
    /// One team is left and a human is among its players (GAM-END-004; GENRLTXT 660 to its
    /// humans): only when the victory is the standard one or a special goal allows it
    /// (GAM-VIC-015).
    Conquest,
    /// No human is left among the players not defeated (GAM-END-005; D-84): the original's end
    /// when its last human is out.
    NoHumanLeft,
    /// The special goal met by `player` (GAM-VIC-015): its team wins, a computer's too (the
    /// humans then lose).
    Goal {
        /// The goal's kind (the scenario's conditions give the rest).
        goal: GoalKind,
        /// The player whose test met it.
        player: PlayerId,
    },
    /// The special town or hero loss met by `player`, whose team holds a human (GAM-VIC-015):
    /// no winner.
    Lost {
        /// The loss's kind.
        loss: LossKind,
        /// The player who lost the town or the hero.
        player: PlayerId,
    },
    /// The scenario's days ran out (GAM-LOS-003, GAM-VIC-015): no winner.
    TimeOut,
}

impl EndReason {
    /// The reason's tag in the state's hash and on the wire: 0 a conquest, 1 no human left, 2 a
    /// goal met, 3 a loss met, 4 the time out.
    pub const fn tag(self) -> u8 {
        match self {
            Self::Conquest => 0,
            Self::NoHumanLeft => 1,
            Self::Goal { .. } => 2,
            Self::Lost { .. } => 3,
            Self::TimeOut => 4,
        }
    }
}

/// The game's result (GAM-END-004 to GAM-END-007; design note §8, §12): set once by the check
/// that ends the game, public.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameResult {
    /// The winning team ([`crate::GameState::team`]), if one: a conquest's, a goal's (its
    /// player's team, E10 T10b1), or the one team left when no human is; none for a loss or the
    /// time.
    pub winner: Option<u8>,
    /// Why the game ended.
    pub why: EndReason,
}

impl CanonicalHash for GameResult {
    /// The winner (0 for none, else 1 and the team), then the reason's tag ([`EndReason::tag`]);
    /// a goal's or a loss's then its code and the player (E10 T10b1: v44's encoding extended,
    /// no earlier result hashing otherwise).
    fn hash_into(&self, h: &mut StateHasher) {
        match self.winner {
            None => h.write_u8(0),
            Some(team) => {
                h.write_u8(1);
                h.write_u8(team);
            }
        }
        h.write_u8(self.why.tag());
        match self.why {
            EndReason::Goal { goal, player } => {
                h.write_u8(goal.code());
                h.write_u8(player.raw());
            }
            EndReason::Lost { loss, player } => {
                h.write_u8(loss.code());
                h.write_u8(player.raw());
            }
            EndReason::Conquest | EndReason::NoHumanLeft | EndReason::TimeOut => {}
        }
    }
}
