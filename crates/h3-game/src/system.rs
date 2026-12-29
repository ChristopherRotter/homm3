//! The system actor's own commands (ADR-0017 point 2 as amended by E16 M5 T14; SRV-Q31): what
//! the trusted host does for a player whose time ran out, each a command of its own so that a
//! journal replays it: the player's turn ended, its first open decision answered by
//! [`crate::default_answer`] (a level-up past the game's hold too), a command to its battle side.
//! Each is the player's own command checked and applied as the player's, refused unless it
//! applies; no player issues one (`GameCommandError::SystemOnly`). Since E10 T6a the host also
//! hands a human player's colour to the computer ([`SystemCommand::HandOver`], GAM-END-008),
//! since F5 takes a walk's next step ([`SystemCommand::Step`], GAM-SYS-004), and since E12 T9b
//! makes a computer's colour human ([`SystemCommand::TakeOver`], GAM-END-009). The
//! host's policy (when a turn's time runs out, which battle command its computer plays, when a
//! seat that leaves is handed over) stays outside the state.

use h3_contracts::PlayerId;

use crate::command::{GameCommandError, Sink};
use crate::{GameRuleset, GameState};

/// A command of the system actor for a player (ADR-0017 point 2; E16 M5 T14), issued only as
/// `GameCommand::System` by `Actor::System`; removing a player is [`Self::HandOver`] (E10 T6a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemCommand {
    /// Ends `player`'s turn, as its own `EndTurn` (GAM-SYS-001): refused unless its turn is
    /// running and it has no open decision (the host answers them first).
    EndTurn {
        /// The player whose turn ends.
        player: PlayerId,
    },
    /// Answers `player`'s first open decision with its default ([`crate::default_answer`],
    /// GAM-SYS-002), in its turn or not; a level-up's too while the game waits for it: the hold
    /// admits its owner's answer from the system. Refused for a battle (its commands are
    /// [`Self::Battle`]) and without an open decision.
    Answer {
        /// The player whose decision is answered.
        player: PlayerId,
    },
    /// A command to the battle of `player`'s first open decision, for the side it owns while
    /// that side is to act, as its own `Battle` (GAM-SYS-003): a timed-out player's side played
    /// by the host's computer. Since E24 M8 T10 its Retreat is taken for the defending side of a
    /// colour handed over ([`Self::HandOver`]) whichever side acts and whatever forbids one
    /// (GAM-END-010): its human left the game in that battle.
    Battle {
        /// The player whose side acts.
        player: PlayerId,
        /// The battle command.
        command: h3_battle::Command,
    },
    /// Takes the next step of `player`'s walk in progress, its first open decision (GAM-SYS-004;
    /// F5, ADR-0017 points 2 and 13): the host's clock paces a streamed walk (the hero's walking
    /// speed), each step a journaled command; the last step applies the walk's end and closes
    /// the decision, which may open the next one (a battle, an offer, a meeting). Refused
    /// without a walk as the first open decision. Not among any actor's legal commands.
    Step {
        /// The walking hero's owner.
        player: PlayerId,
    },
    /// Hands a human `player`'s colour to the computer (GAM-END-008; E10 T6a, increment 1's
    /// design note §14, decision 15): its `human` flag cleared, `PlayerHandedOver` told to every
    /// player, then the game's end checked, so that the last human handed over ends the game
    /// (GAM-END-005). Its turn, its decisions and its pieces stay as they are; the host plays the
    /// colour from then on with its other system commands. Taken while another player's level-up
    /// holds the game, which stays that player's to answer (E24 M8). Refused for a defeated player
    /// (`Defeated`) and for one that is not human (`NotHuman`).
    HandOver {
        /// The player handed over.
        player: PlayerId,
    },
    /// Makes a computer's colour `player` human (GAM-END-009; E12 T9b, increment 1's design note
    /// `E12-design.md` §12, decision 37), the reverse of [`Self::HandOver`]: a loaded game's seat
    /// taken by a person, journaled so that the save replays it. Its `human` flag set,
    /// `PlayerTakenOver` told to every player; its turn, its decisions and its pieces stay as
    /// they are, and the next day's reads of the flag follow it. Taken while another player's
    /// level-up holds the game, as the hand-over. Refused for a defeated player (`Defeated`) and
    /// for one that is human (`Human`).
    TakeOver {
        /// The player taken over.
        player: PlayerId,
    },
}

impl SystemCommand {
    /// The player the command acts for: the game's hold judges it as that player's (but a
    /// hand-over and a take-over, which pass it).
    pub const fn player(self) -> PlayerId {
        match self {
            Self::EndTurn { player }
            | Self::Answer { player }
            | Self::Battle { player, .. }
            | Self::Step { player }
            | Self::HandOver { player }
            | Self::TakeOver { player } => player,
        }
    }
}

/// Applies the system's `command` (GAM-SYS-001 to GAM-SYS-003): the player's own command (a
/// battle's since E24 M8 T10 with the leaving defender's retreat, GAM-END-010), with
/// the default answer for [`SystemCommand::Answer`]; the hand-over and since E12 T9b the take-over
/// the game's own (GAM-END-008, GAM-END-009); since F5 a walk's next step (GAM-SYS-004).
///
/// # Errors
///
/// First, since E10 T4, `Defeated` for a defeated player (GAM-END-003; design note §11: it acts
/// no more); then the player's command's errors; for an answer without a default
/// `UnknownPlayer`, then `BattleOpen` when the first decision is a battle, else `NoDecision`; for
/// a hand-over `UnknownPlayer`, then `NotHuman`; for a take-over `UnknownPlayer`, then `Human`;
/// for a step `UnknownPlayer`, then `NoDecision`, then `BattleOpen` when the first decision is a
/// battle, else `WrongAnswer` when it is not a walk. The state is then unchanged.
// rule: GAM-SYS-001, GAM-SYS-002, GAM-SYS-003, GAM-SYS-004, GAM-END-003, GAM-END-008
// rule: GAM-END-009
pub(crate) fn run<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    command: SystemCommand,
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let player = command.player();
    if state.defeated(player).is_some() {
        return Err(GameCommandError::Defeated(player));
    }
    match command {
        SystemCommand::EndTurn { player } => state.end_turn(rules, player, sink),
        SystemCommand::Answer { player } => match crate::default_answer(state, rules, player) {
            Some(answer) => state.answer(rules, player, answer, sink),
            None => {
                state.check_player(player)?;
                Err(if state.battle(player).is_some() {
                    GameCommandError::BattleOpen
                } else {
                    GameCommandError::NoDecision
                })
            }
        },
        SystemCommand::Battle { player, command } => {
            state.side_command(rules, player, command, sink)
        }
        SystemCommand::Step { player } => state.step_walk(rules, player, sink),
        SystemCommand::HandOver { player } => state.hand_over(player, sink),
        SystemCommand::TakeOver { player } => state.take_over(player, sink),
    }
}
