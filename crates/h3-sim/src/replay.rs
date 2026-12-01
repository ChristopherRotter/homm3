//! Replays (ADR-0004 §9): ruleset identity + scenario + seed + command log + state hashes.
//!
//! A replay verifies only against the exact ruleset it was recorded with (same content hash) and
//! the same algorithm versions (RNG, hashing, battle-state encoding): the header records them and
//! [`ReplayHeader::check`] refuses anything else. The on-disk format is the CLI's business.

use std::fmt;

use h3_battle::{
    BATTLE_STATE_HASH_VERSION, BattleState, Command, CommandError, LegalCommands, NoopSink,
    SetupError, apply,
};
use h3_content::OptionValue;
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleResult, BattleSetup, BattleSide};
use h3_kernel::hash::{HASH_ALGORITHM, HASH_VERSION};
use h3_kernel::rng::{RNG_ALGORITHM, RNG_VERSION};
use h3_kernel::{Rng, StreamId};

/// Version of the replay model (bump when fields change meaning). 22: the header records the
/// core ruleset's hash and the battle part's apart (`ruleset_hash`, `battle_ruleset_hash`; the
/// content split, R01). 23: a natural obstacle records its obstacle type (E17 M1, CLT-Q3). 24: a
/// two-hex stack's moves and attack positions name its rear hex, its position as in the original
/// (BAT-GEO-002). 25: the setup names the special battlefield and the anti-magic garrison (E04c
/// T2b). 26: the setup names the town the battle is fought at (E04c T5, ADR-0023). 27: a hero's
/// Catapult control in the setup, the wall shot among the commands (E04c T6, ADR-0023 point 6). 28:
/// the setup names the game's difficulty and the human players (E04c T7d, ADR-0023 point 7). 29:
/// a hero's Ballista control names its Artillery level (E04c T7e, ADR-0013 point 4). 30: the
/// setup names each side's retreat facts and the attacking hero's own ground (E23 T6, ADR-0027
/// point 14). 31: for viewers, the setup names the battlefield picture's variant and each side's
/// player colour, a hero its sex where its map gave it one (CLT-Q4, CLT-Q6). 32: a hero's morale
/// and luck effects name their sources, a town its morale and luck buildings (CLT-Q40). 33: the
/// setup names the sides asked at their automatic Ballista's turn, the commands its `Automatic`
/// (BAT-Q65 (b), BAT-WAR-009).
pub const REPLAY_FORMAT_VERSION: u32 = 33;

/// Identity of everything a replay depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayHeader {
    /// [`REPLAY_FORMAT_VERSION`] at recording time.
    pub format_version: u32,
    /// Engine version at recording time (informational).
    pub engine_version: String,
    /// Packs as `(id, version)`, in load order.
    pub packs: Vec<(String, String)>,
    /// Profile key.
    pub profile: String,
    /// The game options that differ from their defaults, in key order (E18 T4,
    /// `Ruleset::options_differing`); empty for a game at the defaults, as every replay before
    /// the options.
    pub options: Vec<(String, OptionValue)>,
    /// The content hash of the core ruleset (`Ruleset::content_hash`).
    pub ruleset_hash: u64,
    /// The content hash of the battle part compiled on it (`BattleRuleset::content_hash`).
    pub battle_ruleset_hash: u64,
    /// PRNG algorithm id.
    pub rng_algorithm: String,
    /// PRNG version.
    pub rng_version: u32,
    /// State-hash algorithm id.
    pub hash_algorithm: String,
    /// State-hash scheme version.
    pub hash_version: u32,
    /// Battle-state hash encoding version.
    pub battle_state_hash_version: u32,
}

impl ReplayHeader {
    /// The header for recording with `ruleset` in this build.
    pub fn current(ruleset: &BattleRuleset) -> Self {
        Self {
            format_version: REPLAY_FORMAT_VERSION,
            engine_version: env!("CARGO_PKG_VERSION").to_owned(),
            packs: ruleset.packs().to_vec(),
            profile: ruleset.profile().as_str().to_owned(),
            options: ruleset.options_differing(),
            ruleset_hash: ruleset.core_hash(),
            battle_ruleset_hash: ruleset.content_hash(),
            rng_algorithm: RNG_ALGORITHM.to_owned(),
            rng_version: RNG_VERSION,
            hash_algorithm: HASH_ALGORITHM.to_owned(),
            hash_version: HASH_VERSION,
            battle_state_hash_version: BATTLE_STATE_HASH_VERSION,
        }
    }

    /// Checks that this build and `ruleset` can verify a replay with this header.
    pub fn check(&self, ruleset: &BattleRuleset) -> Result<(), ReplayError> {
        let now = Self::current(ruleset);
        let fields: [(&'static str, bool); 10] = [
            ("format_version", self.format_version == now.format_version),
            ("packs", self.packs == now.packs),
            ("profile", self.profile == now.profile),
            ("options", self.options == now.options),
            ("ruleset_hash", self.ruleset_hash == now.ruleset_hash),
            (
                "battle_ruleset_hash",
                self.battle_ruleset_hash == now.battle_ruleset_hash,
            ),
            (
                "rng",
                self.rng_algorithm == now.rng_algorithm && self.rng_version == now.rng_version,
            ),
            (
                "hash",
                self.hash_algorithm == now.hash_algorithm && self.hash_version == now.hash_version,
            ),
            (
                "battle_state_hash_version",
                self.battle_state_hash_version == now.battle_state_hash_version,
            ),
            ("engine_version", true),
        ];
        match fields.iter().find(|(_, ok)| !ok) {
            Some((field, _)) => Err(ReplayError::Incompatible(field)),
            None => Ok(()),
        }
    }
}

/// A recorded battle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    /// What the replay depends on.
    pub header: ReplayHeader,
    /// Battle seed.
    pub seed: u64,
    /// The battle setup.
    pub setup: BattleSetup,
    /// Accepted commands in order, with the acting side.
    pub commands: Vec<(BattleSide, Command)>,
    /// A checkpoint hash is recorded after every `checkpoint_every` commands (0 = none).
    pub checkpoint_every: u32,
    /// State hashes after commands `k · checkpoint_every`, k = 1, 2, …
    pub checkpoints: Vec<u64>,
    /// State hash after the last command.
    pub final_hash: u64,
    /// How the battle ended, if it did (a victory or a draw).
    pub result: Option<BattleResult>,
}

/// Why a replay does not verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    /// The header does not match this build or ruleset (field name).
    Incompatible(&'static str),
    /// The setup does not start a battle.
    Setup(SetupError),
    /// A recorded command was rejected.
    Rejected {
        /// Index of the command.
        step: usize,
        /// Why.
        error: CommandError,
    },
    /// A state hash differs.
    HashMismatch {
        /// Commands applied when the hash was taken.
        step: usize,
        /// Recorded hash.
        expected: u64,
        /// Recomputed hash.
        actual: u64,
    },
    /// The number of checkpoints does not match the command count.
    CheckpointCount,
    /// The result (victory, draw or undecided) differs.
    ResultMismatch,
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incompatible(field) => write!(f, "replay header mismatch: {field}"),
            Self::Setup(e) => write!(f, "setup: {e}"),
            Self::Rejected { step, error } => write!(f, "command {step} rejected: {error}"),
            Self::HashMismatch {
                step,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "state hash after {step} commands: expected {expected:#018x}, got {actual:#018x}"
                )
            }
            Self::CheckpointCount => {
                f.write_str("checkpoint count does not match the command count")
            }
            Self::ResultMismatch => f.write_str("result differs"),
        }
    }
}

impl std::error::Error for ReplayError {}

impl Replay {
    /// Records a game played by the baseline random agent ([`crate::rollout::choose`], AGENT
    /// stream of `agent_seed`) for both sides, for at most `max_steps` commands (0 = no limit,
    /// as everywhere in the sim layer; a random game can take long).
    pub fn record_random(
        ruleset: &BattleRuleset,
        setup: BattleSetup,
        seed: u64,
        agent_seed: u64,
        max_steps: u32,
        checkpoint_every: u32,
    ) -> Result<Self, SetupError> {
        let mut state = BattleState::new(ruleset, &setup, seed)?;
        let mut agent = Rng::for_stream(agent_seed, StreamId::AGENT);
        let mut legal = LegalCommands::new();
        let mut commands = Vec::new();
        let mut checkpoints = Vec::new();
        while let Some(side) = state.side_to_act() {
            if max_steps != 0 && commands.len() >= max_steps as usize {
                break;
            }
            h3_battle::legal_commands(&state, ruleset, side, &mut legal);
            let command = crate::rollout::choose(&state, ruleset, side, &legal, &mut agent);
            // Legal commands are accepted by construction (property-tested in h3-battle).
            let _ = apply(&mut state, ruleset, side, command, &mut NoopSink);
            commands.push((side, command));
            if checkpoint_every != 0 && commands.len() % checkpoint_every as usize == 0 {
                checkpoints.push(state.state_hash());
            }
        }
        Ok(Self {
            header: ReplayHeader::current(ruleset),
            seed,
            setup,
            commands,
            checkpoint_every,
            checkpoints,
            final_hash: state.state_hash(),
            result: state.result(),
        })
    }

    /// Re-runs the replay and compares every recorded hash and the result.
    pub fn verify(&self, ruleset: &BattleRuleset) -> Result<(), ReplayError> {
        self.header.check(ruleset)?;
        let every = self.checkpoint_every as usize;
        let expected_checkpoints = self.commands.len().checked_div(every).unwrap_or(0);
        if self.checkpoints.len() != expected_checkpoints {
            return Err(ReplayError::CheckpointCount);
        }
        let mut state =
            BattleState::new(ruleset, &self.setup, self.seed).map_err(ReplayError::Setup)?;
        let mut next_checkpoint = self.checkpoints.iter();
        for (i, (side, command)) in self.commands.iter().enumerate() {
            apply(&mut state, ruleset, *side, *command, &mut NoopSink)
                .map_err(|error| ReplayError::Rejected { step: i, error })?;
            let step = i + 1;
            if every != 0 && step % every == 0 {
                let expected = next_checkpoint.next().copied().unwrap_or_default();
                let actual = state.state_hash();
                if expected != actual {
                    return Err(ReplayError::HashMismatch {
                        step,
                        expected,
                        actual,
                    });
                }
            }
        }
        let actual = state.state_hash();
        if actual != self.final_hash {
            return Err(ReplayError::HashMismatch {
                step: self.commands.len(),
                expected: self.final_hash,
                actual,
            });
        }
        if state.result() != self.result {
            return Err(ReplayError::ResultMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recorded() -> (BattleRuleset, Replay) {
        let (r, setup) = h3_pack_battle::synthetic(h3_pack_battle::SYNTHETIC_SKIRMISH).unwrap();
        let replay = Replay::record_random(&r, setup, 11, 12, 400, 25).unwrap();
        (r, replay)
    }

    #[test]
    fn recorded_replays_verify() {
        let (r, replay) = recorded();
        assert_eq!(replay.checkpoints.len(), replay.commands.len() / 25);
        assert_eq!(replay.verify(&r), Ok(()));
        let (r2, again) = recorded();
        assert_eq!(replay, again);
        assert_eq!(again.verify(&r2), Ok(()));
    }

    #[test]
    fn tampering_is_detected() {
        let (r, replay) = recorded();
        let mut bad = replay.clone();
        bad.final_hash ^= 1;
        assert!(matches!(
            bad.verify(&r),
            Err(ReplayError::HashMismatch { .. })
        ));
        let mut bad = replay.clone();
        bad.checkpoints[0] ^= 1;
        assert_eq!(
            bad.verify(&r),
            Err(ReplayError::HashMismatch {
                step: 25,
                expected: replay.checkpoints[0] ^ 1,
                actual: replay.checkpoints[0]
            })
        );
        let mut bad = replay.clone();
        bad.checkpoints.pop();
        assert_eq!(bad.verify(&r), Err(ReplayError::CheckpointCount));
        let mut bad = replay.clone();
        bad.seed += 1;
        assert!(bad.verify(&r).is_err());
        let mut bad = replay.clone();
        for other in [
            None,
            Some(BattleResult::Draw),
            Some(BattleResult::Victory(BattleSide::Attacker)),
            Some(BattleResult::Victory(BattleSide::Defender)),
        ] {
            if other != replay.result {
                bad.result = other;
                assert_eq!(bad.verify(&r), Err(ReplayError::ResultMismatch));
            }
        }
        let mut bad = replay.clone();
        bad.commands
            .insert(0, (BattleSide::Defender, Command::Wait));
        assert!(matches!(
            bad.verify(&r),
            Err(ReplayError::Rejected { step: 0, .. })
        ));
        let mut bad = replay.clone();
        bad.setup.attacker.stacks.clear();
        bad.checkpoints.clear();
        bad.checkpoint_every = 0;
        assert_eq!(
            bad.verify(&r),
            Err(ReplayError::Setup(SetupError::EmptyArmy(
                BattleSide::Attacker
            )))
        );
    }

    #[test]
    fn headers_must_match() {
        let (r, replay) = recorded();
        let other =
            h3_pack_battle::compile(&[h3_pack_battle::SYNTHETIC_PACK], "synthetic:strict-fixed")
                .unwrap();
        assert_eq!(
            replay.verify(&other),
            Err(ReplayError::Incompatible("profile"))
        );
        for (field, edit) in [
            (
                "format_version",
                (|h: &mut ReplayHeader| h.format_version += 1) as fn(&mut ReplayHeader),
            ),
            ("packs", |h| h.packs.clear()),
            ("options", |h| {
                h.options
                    .push(("option.synthetic.x".into(), OptionValue::Bool(true)))
            }),
            ("ruleset_hash", |h| h.ruleset_hash ^= 1),
            ("battle_ruleset_hash", |h| h.battle_ruleset_hash ^= 1),
            ("rng", |h| h.rng_version += 1),
            ("hash", |h| h.hash_algorithm.push('x')),
            ("battle_state_hash_version", |h| {
                h.battle_state_hash_version += 1
            }),
        ] {
            let mut bad = replay.clone();
            edit(&mut bad.header);
            assert_eq!(bad.verify(&r), Err(ReplayError::Incompatible(field)));
        }
        let mut newer = replay.clone();
        newer.header.engine_version = "9.9.9".into();
        assert_eq!(newer.verify(&r), Ok(()), "engine version is informational");
    }

    #[test]
    fn error_messages() {
        assert_eq!(
            ReplayError::Incompatible("x").to_string(),
            "replay header mismatch: x"
        );
        assert_eq!(
            ReplayError::CheckpointCount.to_string(),
            "checkpoint count does not match the command count"
        );
        assert_eq!(ReplayError::ResultMismatch.to_string(), "result differs");
        assert!(
            ReplayError::Setup(SetupError::EmptyArmy(BattleSide::Defender))
                .to_string()
                .starts_with("setup: ")
        );
        let r = ReplayError::Rejected {
            step: 3,
            error: CommandError::NotYourTurn,
        };
        assert_eq!(r.to_string(), "command 3 rejected: it is not your turn");
        let h = ReplayError::HashMismatch {
            step: 1,
            expected: 1,
            actual: 2,
        };
        assert_eq!(
            h.to_string(),
            "state hash after 1 commands: expected 0x0000000000000001, got 0x0000000000000002"
        );
    }
}
