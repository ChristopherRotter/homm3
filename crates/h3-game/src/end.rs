//! The game's end (E10 increment 1; design note `E10-design.md` §8, §12; E10 T4): a player's
//! defeat and the game's result, as the state holds them and the observation and the events show
//! them. The check that sets them is the state's (`state/end.rs`, GAM-END-006). Since E10 T10b1
//! the scenario's special conditions end it too (GAM-VIC-015; increment 2's design note §31).

use alloc::string::String;
use core::num::NonZeroU16;

use h3_content::FactionId;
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

/// The name of the town whose capture or loss ended the game, as the end's box names it to a player
/// ([`crate::GameState::end_town`]; GAM-END-007, E24 M8 T10): its text and, for a listed name, its
/// place in the list ([`crate::TownView`]'s two). Not state: it follows from the ended game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndTown {
    /// Its name's text ([`crate::TownView::name`]).
    pub name: String,
    /// The listed name's place, none for a map's name ([`crate::TownView::listed`]).
    pub listed: Option<(FactionId, u8)>,
}

/// A won game's score for one human player of the winning team (GAM-SCO-001, -002; E10 T10c,
/// increment 2's design note §32): [`crate::GameState::score`], the observation's viewer's own.
/// Not state: it follows from the ended game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Score {
    /// The base (GAM-SCO-001): 200 − (day + 10) / (the player's towns + 5), + 25 for the Grail's
    /// finder, + 25 for a conquest; negative after a long enough game.
    pub base: i32,
    /// The final score (GAM-SCO-002): the base times the difficulty's factor, truncated toward
    /// zero.
    pub total: i32,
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

/// The game's result as the state keeps it (E10 T10b1a): two bytes, where an `Option<GameResult>`
/// took five once a goal's and a loss's reasons carried their kind and player (three before), and
/// the state three more (a fork copies it; the XL fork workloads stood at +1.7 % of their 2 %
/// gate, the adventure lane's `TRAPS.md`). The bits: 15 set, 11 to 14 the winner's team plus one
/// (0 none), 8 to 10 the reason's tag ([`EndReason::tag`]), 4 to 7 a goal's or a loss's code, 0
/// to 3 its player; teams and players are below 8 (a colour each at most).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ended(NonZeroU16);

impl Ended {
    /// `result` packed.
    pub(crate) fn new(result: GameResult) -> Self {
        let nibble = |value: u8| u16::from(value) & 0xF;
        let winner = result.winner.map_or(0, |team| nibble(team.wrapping_add(1)));
        let (code, player) = match result.why {
            EndReason::Goal { goal, player } => (goal.code(), player.raw()),
            EndReason::Lost { loss, player } => (loss.code(), player.raw()),
            EndReason::Conquest | EndReason::NoHumanLeft | EndReason::TimeOut => (0, 0),
        };
        let tag = u16::from(result.why.tag()) & 0x7;
        let bits = 0x8000 | winner << 11 | tag << 8 | nibble(code) << 4 | nibble(player);
        Self(NonZeroU16::new(bits).unwrap_or(NonZeroU16::MAX))
    }

    /// The result unpacked.
    pub(crate) fn result(self) -> GameResult {
        let bits = self.0.get();
        let byte = |shift: u16, mask: u16| (bits >> shift & mask).to_le_bytes()[0];
        let player = PlayerId::new(byte(0, 0xF));
        let code = byte(4, 0xF);
        let why = match byte(8, 0x7) {
            0 => EndReason::Conquest,
            1 => EndReason::NoHumanLeft,
            2 => EndReason::Goal {
                goal: GoalKind::from_code(code),
                player,
            },
            3 => EndReason::Lost {
                loss: LossKind::from_code(code),
                player,
            },
            _ => EndReason::TimeOut,
        };
        let winner = byte(11, 0xF).checked_sub(1);
        GameResult { winner, why }
    }
}
