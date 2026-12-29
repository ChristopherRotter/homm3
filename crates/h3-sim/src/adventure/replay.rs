//! Adventure replays (ADR-0004 point 9, ADR-0015 "a replay names its map", E08 T9b): the rules'
//! identity, the map by content hash and path plus the import version (ADV-Q2), the seed and the
//! game's difficulty (format v2, E08 T14b), the players' choices over the map's import (format
//! v20, E27 M4 T3a: [`PlayerChoices`]), the game commands in the authoritative order with their
//! actors (answers to decisions included; battle commands since format v3, E08 T19b1), and state
//! hashes.
//!
//! A replay records **game commands**, not the env's actions (the user, 2026-10-11): what the game
//! accepts from any source (the env, a server game, a client with a path of its own), so the
//! same verifier serves them all and a replay survives action-encoding bumps. Verifying re-imports
//! the map (the caller's job: this crate does not read maps) and re-applies every command through
//! `h3-game`, the single validated mutation path. The on-disk format is the CLI's business.

use std::fmt;
use std::sync::Arc;

use h3_content::{HeroTypeId, OptionValue};
use h3_game::{
    Actor, BonusChoice, FactionChoice, GAME_STATE_HASH_VERSION, GameCommand, GameCommandError,
    GameRuleset, GameSetup, GameSetupError, GameState, Handicap, NoopSink, apply,
};
use h3_kernel::hash::{HASH_ALGORITHM, HASH_VERSION, StateHasher};
use h3_kernel::rng::{RNG_ALGORITHM, RNG_VERSION};
use h3_kernel::{Rng, StreamId};

use super::env::{AdventureEnv, StepError};
use super::rollout::choose;

/// Version of the adventure replay model (bump when fields change meaning). Owned by the
/// adventure lane (`docs/08-work-process.md`, the versions table). Version 2 (E08 T14b): the
/// game's difficulty and the answers to decisions; version 3 (E08 T19b1): each command's actor
/// (ADR-0017 point 8) and battle commands; version 4 (E08 T20b2): the system actor, which plays a
/// battle's unowned side; version 5 (E08 T30): a level-up's answers; version 6 (E08 T51a): the
/// management commands; version 7 (E08 T63a): the answers typed by the decision's kind
/// (`h3_game::Answer`: a meeting or an army dialog closed by `Close`, increment 7's choices and
/// University); version 8 (E08 T84b2): a Shipyard's boat without a visit (`BuildBoat`); version 9
/// (E09 T5a2): the town part's hash; version 10 (E08 T95b): a hire dialog's answers
/// (`Answer::Hire`: a purchase with its creature and amount, `Close`); version 11 (E09 T18b1):
/// the town context's commands (`GameCommand::Town`: a town's build by its town and building);
/// version 12 (E08 T105b2): the revisit of the entered object under a hero
/// (`AdventureCommand::Revisit`, ADV-TEL-008); version 13 (E08 T114a2): a map garrison's army in
/// the management commands (`h3_adventure::ArmyRef::MapGarrison`, its exchange's, GAM-DEC-009);
/// version 14 (E16 M5 T14): the system actor's own commands for a player
/// (`GameCommand::System`: its turn ended, its decision's default answer, its battle side's
/// command; GAM-SYS-001 to GAM-SYS-003); version 15 (E09 T27): a town's recruitment
/// (`h3_towns::TownCommand::Recruit` by its town and building, TWN-REC-001); version 16 (E09
/// T28a): a hero's move between a town's two bars (`h3_towns::TownCommand::Heroes` by its town
/// and move, TWN-ROW-002 to -004) and the management commands naming a town's upper bar
/// (TWN-ROW-001); version 17 (E09 T38a1): a tavern hero's hire at a town's Tavern
/// (`h3_towns::TownCommand::Hire` by its town and slot, TWN-TAV-003); version 18 (E09 T38b2): a
/// hero's dismissal (`Manage::Dismiss` by its hero, GAM-MAN-003); version 19 (E09 T39a): a map
/// Tavern's answers (`h3_game::TavernAnswer`: a hire by its slot, `Close`; GAM-DEC-010); version
/// 20 (E27 M4 T3a, the client lane's with the user's consent; CLT-Q156 (a)): the players' choices
/// over the map's import ([`PlayerChoices`]: who is human, the faction's choice, the hero's pick),
/// so a game a client's scenario screen set up replays; version 21 (E08 T133b): a market's answers
/// (`h3_game::MarketAnswer`: a trade, a transfer, a sale, a purchase, `Leave`; GAM-DEC-011);
/// version 22 (E08 T134a): an Altar of Sacrifice's answers (`h3_game::AltarAnswer`: a sacrifice of
/// artifacts by their places, of creatures by slot, `Leave`; GAM-DEC-012); version 23 (E08
/// T134b1): a Hill Fort's answers (`h3_game::HillFortAnswer`: a row's upgrade by its slot, `All`,
/// `Leave`; GAM-DEC-013); version 24 (E09 T49a2): a town screen's opening
/// (`h3_towns::TownCommand::Open` by its town, TWN-GLD-006); version 25 (E09 T49b): a spell book's
/// purchase (`h3_towns::TownCommand::BuySpellBook` by its town, TWN-GLD-007); version 26 (E08
/// T142a): a cast on the adventure map (`h3_game::GameCommand::Cast` by its hero, its spell and
/// its target, GAM-SPL-001); version 27 (E09 T58a1): a market window's opening at a town
/// (`h3_towns::TownCommand::Market` by its town, TWN-MKT-002); version 28 (E09 T58b): a town's
/// artifact sale (`h3_game::MarketAnswer::SellArtifact` by its place and resource, TWN-MKT-005);
/// version 29 (E09 T59a): a war machine's purchase (`h3_towns::TownCommand::BuyWarMachine` by its
/// town and building, TWN-SMT-001) and a boat built at a town's Shipyard
/// (`h3_towns::TownCommand::BuildBoat` by its town, TWN-SHY-001); version 30 (E09 T59b1): a town's
/// Magic University opened for its hero (`h3_towns::TownCommand::University` by its town and hero,
/// TWN-UNI-001); version 31 (E09 T59b2): a stack of a town's army transformed at its Skeleton
/// Transformer (`h3_towns::TownCommand::Transform` by its town, army and slot, TWN-TRF-001);
/// version 32 (E10 T4, decision 26): whether the game is endless, the fixtures' switch
/// ([`Replay::endless`]); version 33 (E10 T6a): the host's hand-over of a human player's colour to
/// the computer (`h3_game::SystemCommand::HandOver` by its player, GAM-END-008); version 34 (E09
/// T70): a stack of a town's army upgraded into the town's upgrade of its creature
/// (`h3_towns::TownCommand::Upgrade` by its town, army, slot and target, TWN-UPG-001); version 35
/// (E10 T15a, increment 3's design note §50): each player's starting bonus choice and handicap in
/// its [`PlayerChoices`] (written only when set; an older replay reads none, E10 decision 58);
/// version 36 (F5, ADR-0017 point 13): a walk streamed and stopped, journaled where it came: the
/// player's `Walk` (`h3_adventure::AdventureCommand::Walk` by its hero and path), the host's next
/// step (`h3_game::SystemCommand::Step` by its player, GAM-SYS-004) and the player's stop
/// (`h3_game::Answer::Stop`, GAM-DEC-014); version 37 (E09 T79a): a town's visitor sent
/// through its Castle Gate (`h3_towns::TownCommand::CastleGate` by its town and target,
/// TWN-CGT-001); version 38 (E12 T9b): the host's take-over of a computer's colour
/// (`h3_game::SystemCommand::TakeOver` by its player, GAM-END-009); version 39 (E09 T82): a hero's
/// dig (`h3_adventure::AdventureCommand::Dig` by its hero, TWN-DIG-001); version 40 (E09 T90b): a
/// town screen's switch (`h3_towns::TownCommand::Switch` by its town, TWN-GLD-005); version 41
/// (E24 M8 T6c): a player's Quick Combat setting (`h3_game::GameCommand::QuickCombat`,
/// GAM-BAT-017); version 42 (E12 T39): a flight with its stop
/// (`h3_adventure::AdventureCommand::FlyTo` by its hero, stop and path, ADV-MOV-016); version 43
/// (E12 T44): the management commands name a map garrison as the player's open exchange's, without
/// version 13's object index; version 44 (E12 T46): a specialist's upgrade away from a town
/// (`h3_game::Manage::Upgrade` by its hero, slot and target, GAM-MAN-004); version 45 (E24 M6 T9):
/// whether the game is a network game with allies ([`Replay::networked`]) and the pass of a trade's
/// action (`h3_game::Manage::Pass`, GAM-TEM-005); version 46 (E24 M6 T9): a held artifact's steps in
/// one command (`h3_game::Manage::Held`, HER-ART-009); version 47 (E24 L5b): a computer's request of
/// an ally in its market window (`h3_game::MarketAnswer::Ask` by its resource and player,
/// ADV-MKT-009). A replay of another version is refused ([`ReplayHeader::check`]).
pub const REPLAY_FORMAT_VERSION: u32 = 47;

/// Identity of the rules and algorithms a replay depends on.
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
    /// The core ruleset's content hash.
    pub ruleset_hash: u64,
    /// The adventure part's content hash (ADR-0015 point 2: every part's hash).
    pub adventure_ruleset_hash: u64,
    /// The town part's content hash (format v9, E09 T5a2).
    pub town_ruleset_hash: u64,
    /// PRNG algorithm id.
    pub rng_algorithm: String,
    /// PRNG version.
    pub rng_version: u32,
    /// State-hash algorithm id.
    pub hash_algorithm: String,
    /// State-hash scheme version.
    pub hash_version: u32,
    /// [`GAME_STATE_HASH_VERSION`].
    pub game_state_hash_version: u32,
    /// [`h3_adventure::ADVENTURE_STATE_HASH_VERSION`].
    pub adventure_state_hash_version: u32,
}

impl ReplayHeader {
    /// The header for recording with `rules` in this build.
    pub fn current(rules: &GameRuleset) -> Self {
        Self {
            format_version: REPLAY_FORMAT_VERSION,
            engine_version: env!("CARGO_PKG_VERSION").to_owned(),
            packs: rules.core().packs().to_vec(),
            profile: rules.core().profile().as_str().to_owned(),
            options: rules.core().options_differing(),
            ruleset_hash: rules.core().content_hash(),
            adventure_ruleset_hash: rules.adventure().content_hash(),
            town_ruleset_hash: rules.towns().content_hash(),
            rng_algorithm: RNG_ALGORITHM.to_owned(),
            rng_version: RNG_VERSION,
            hash_algorithm: HASH_ALGORITHM.to_owned(),
            hash_version: HASH_VERSION,
            game_state_hash_version: GAME_STATE_HASH_VERSION,
            adventure_state_hash_version: h3_adventure::ADVENTURE_STATE_HASH_VERSION,
        }
    }

    /// Checks that this build and `rules` can verify a replay with this header.
    ///
    /// # Errors
    ///
    /// [`ReplayError::Incompatible`] naming the first field that differs.
    pub fn check(&self, rules: &GameRuleset) -> Result<(), ReplayError> {
        let now = Self::current(rules);
        let fields: [(&'static str, bool); 10] = [
            ("format_version", self.format_version == now.format_version),
            ("packs", self.packs == now.packs),
            ("profile", self.profile == now.profile),
            ("options", self.options == now.options),
            ("ruleset_hash", self.ruleset_hash == now.ruleset_hash),
            (
                "adventure_ruleset_hash",
                self.adventure_ruleset_hash == now.adventure_ruleset_hash,
            ),
            (
                "town_ruleset_hash",
                self.town_ruleset_hash == now.town_ruleset_hash,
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
                "state_hash_versions",
                self.game_state_hash_version == now.game_state_hash_version
                    && self.adventure_state_hash_version == now.adventure_state_hash_version,
            ),
        ];
        match fields.iter().find(|(_, ok)| !ok) {
            Some((field, _)) => Err(ReplayError::Incompatible(field)),
            None => Ok(()),
        }
    }
}

/// How a replay names its map (ADV-Q2): the file's path (a committed fixture, or the server's
/// copy beside its journal), the file's content hash ([`map_content_hash`]) and `h3-map`'s
/// import version. The map itself is never embedded (ADR-0015, alternatives).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapRef {
    /// Where the file is, relative to the directory the tool resolves it against.
    pub path: String,
    /// [`map_content_hash`] of the file's bytes.
    pub content_hash: u64,
    /// `h3_map::MAP_IMPORT_VERSION` at recording time.
    pub import_version: u32,
}

/// The content hash of a map file's bytes (the kernel's state hash over the raw bytes, so the
/// header's `hash` fields name its algorithm too).
pub fn map_content_hash(bytes: &[u8]) -> u64 {
    let mut h = StateHasher::new();
    h.write_len(bytes.len());
    h.write_bytes(bytes);
    h.finish()
}

/// A player's choices over its map's import (format v20, E27 M4 T3a; the user's CLT-Q156 (a)):
/// whether it counts as human, its faction's choice and its starting hero's pick, as whoever seats
/// the players sets them before the game is built (a client's scenario screen: the client lane's
/// `begin::setup`, E27 M3 T6; GAM-BAT-010, TWN-SET-001, TWN-SET-006); since v35 (E10 T15a) its
/// starting bonus's choice and its handicap (GAM-BON-001, GAM-HCP-001). The kind a map gives a
/// computer (`PlayerStart::kind`, GAM-SET-005) is no choice: the import's. A recording takes every
/// player's from its setup ([`Self::of`]); verifying sets them over the import
/// ([`Replay::setup`]), as it sets the difficulty, and the game checks them when it is built (an
/// unoffered pick is [`GameSetupError::Pick`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerChoices {
    /// The player's colour (`PlayerSetup::colour`): which of the setup's players it is.
    pub colour: u8,
    /// `PlayerSetup::human`.
    pub human: bool,
    /// `PlayerStart::choice`: `None` without a faction to start with.
    pub faction: Option<FactionChoice>,
    /// `PlayerStart::pick`: `None` for the draw's.
    pub hero: Option<HeroTypeId>,
    /// `PlayerSetup::bonus` (format v35, E10 T15a): `None` for none.
    pub bonus: Option<BonusChoice>,
    /// `PlayerSetup::handicap` (format v35, E10 T15a).
    pub handicap: Handicap,
}

impl PlayerChoices {
    /// Sets each of `choices` over the player of its colour in `setup` (E10 T15c: also a scripted
    /// recording's, `h3 adventure run --script` of a replay file), the players it names none of
    /// keeping theirs.
    ///
    /// # Errors
    ///
    /// [`ReplayError::Incompatible`] (`players`) for a colour `setup` has no player of, or one
    /// named twice; `setup` may then be partly set.
    pub fn set_over(choices: &[Self], setup: &mut GameSetup) -> Result<(), ReplayError> {
        for (i, choice) in choices.iter().enumerate() {
            let twice = choices[..i].iter().any(|c| c.colour == choice.colour);
            let player = setup.players.iter_mut().find(|p| p.colour == choice.colour);
            let Some(player) = player.filter(|_| !twice) else {
                return Err(ReplayError::Incompatible("players"));
            };
            player.human = choice.human;
            player.start.choice = choice.faction;
            player.start.pick = choice.hero;
            player.bonus = choice.bonus;
            player.handicap = choice.handicap;
        }
        Ok(())
    }

    /// Every player's choices in `setup`, in its order.
    pub fn of(setup: &GameSetup) -> Vec<Self> {
        setup
            .players
            .iter()
            .map(|player| Self {
                colour: player.colour,
                human: player.human,
                faction: player.start.choice,
                hero: player.start.pick,
                bonus: player.bonus,
                handicap: player.handicap,
            })
            .collect()
    }
}

/// A recorded adventure game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    /// What the replay depends on.
    pub header: ReplayHeader,
    /// The map.
    pub map: MapRef,
    /// The game's seed.
    pub seed: u64,
    /// The game's difficulty (`GameSetup::difficulty`, E08 T14b): verifying builds the game at
    /// it, whatever the map's import sets.
    pub difficulty: u8,
    /// The players' choices (format v20, E27 M4 T3a): verifying sets each over the import's player
    /// of its colour, the players it names none of keeping the import's (none: the import's
    /// setup, as a file before v20 reads).
    pub players: Vec<PlayerChoices>,
    /// Whether the game was made endless (format v32, E10 T4: the fixtures' switch,
    /// `h3_game::GameState::endless`, E10 decision 26): it defeats nobody and never ends. The E08
    /// fixture maps' golden replays, whose players start without a town, are, and so is a random
    /// game recorded with [`RecordOptions::endless`] (the env's switch, E10 T6b); verifying builds
    /// the game so ([`Self::new_game`]).
    pub endless: bool,
    /// Whether the game was a network game with allies (format v45, E24 M6 T9:
    /// `h3_game::GameState::networked`, GAM-TEM-005): a server's game of connections, whose allied
    /// humans' meetings are trades. No scripted or random game records one.
    pub networked: bool,
    /// Accepted commands in order, each with its actor (the trusted identity `apply` checks it
    /// against).
    pub commands: Vec<(Actor, GameCommand)>,
    /// A checkpoint hash is recorded after every `checkpoint_every` commands (0 = none).
    pub checkpoint_every: u32,
    /// State hashes after commands `k · checkpoint_every`, k = 1, 2, …
    pub checkpoints: Vec<u64>,
    /// The day after the last command.
    pub final_day: u32,
    /// State hash after the last command.
    pub final_hash: u64,
}

/// Why a replay does not verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    /// The header, the map or the players' choices do not match this build, the rules or the map
    /// file: the header's field name, `map.hash` or `map.import_version` (the map file's), or
    /// `players` (a choice of a colour the map has no player of, or a colour chosen twice).
    Incompatible(&'static str),
    /// The setup does not start a game.
    Setup(GameSetupError),
    /// A recorded command was rejected.
    Rejected {
        /// Index of the command.
        step: usize,
        /// Why.
        error: GameCommandError,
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
    /// The final day differs.
    DayMismatch {
        /// Recorded day.
        expected: u32,
        /// Replayed day.
        actual: u32,
    },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // E12 T3 (E27 M4 T6's point 2): the map and the players' choices are no header
            // fields, so each has a wording of its own.
            Self::Incompatible("players") => f.write_str(
                "replay choices mismatch: players (a colour the map has no player of, or one \
                 chosen twice)",
            ),
            Self::Incompatible(field @ ("map.hash" | "map.import_version")) => {
                write!(f, "replay map mismatch: {field}")
            }
            Self::Incompatible(field) => write!(f, "replay header mismatch: {field}"),
            Self::Setup(e) => write!(f, "setup: {e}"),
            Self::Rejected { step, error } => write!(f, "command {step} rejected: {error}"),
            Self::HashMismatch {
                step,
                expected,
                actual,
            } => write!(
                f,
                "state hash after {step} commands: expected {expected:#018x}, got {actual:#018x}"
            ),
            Self::CheckpointCount => {
                f.write_str("checkpoint count does not match the command count")
            }
            Self::DayMismatch { expected, actual } => {
                write!(f, "final day: expected {expected}, got {actual}")
            }
        }
    }
}

impl std::error::Error for ReplayError {}

/// Why [`Replay::record_random`] recorded nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordError {
    /// The setup does not start a game.
    Setup(GameSetupError),
    /// Neither a day limit nor a step limit: increment 1's games never end on their own.
    NoLimit,
    /// The game refused the agent's legal action (a bug: never a truncated record).
    Refused {
        /// Commands recorded before it.
        step: usize,
        /// Why.
        error: StepError,
    },
    /// The game rejected a scripted command ([`Replay::record_commands`], E08 T52).
    Rejected {
        /// Commands recorded before it.
        step: usize,
        /// Why.
        error: GameCommandError,
    },
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setup(e) => write!(f, "setup: {e}"),
            Self::NoLimit => f.write_str("a game ends only by a limit: give a day or step limit"),
            Self::Refused { step, error } => {
                write!(f, "the random agent's action {step} was refused: {error}")
            }
            Self::Rejected { step, error } => {
                write!(f, "the scripted command {step} was rejected: {error}")
            }
        }
    }
}

impl std::error::Error for RecordError {}

/// What [`Replay::record_random`] plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordOptions {
    /// The game's seed.
    pub seed: u64,
    /// The random agent's seed (its AGENT stream, never the game's streams).
    pub agent_seed: u64,
    /// The env's day limit: the game stops when day `max_days + 1` starts (0 = none).
    pub max_days: u32,
    /// The most commands to play (0 = none).
    pub max_steps: u32,
    /// Checkpoint interval (0 = none).
    pub checkpoint_every: u32,
    /// The fixtures' switch (E10 decision 26; `AdventureEnv::endless`): the game made endless,
    /// defeating nobody and never ending, as the E08 fixture maps' long games need; else the game
    /// ends by the rules (E10 T6b), the record with it.
    pub endless: bool,
}

impl Replay {
    /// Records a game on `map` played by the uniformly random legal agent
    /// ([`super::rollout::choose`]) for every seat (the neutral seat's commands recorded as the
    /// system actor's, E08 T20b3a), as [`super::random_rollout`] plays it, at
    /// the setup's difficulty and with its players' choices, until the game's end (E10 T6b: the
    /// env's terminal) or a limit; made endless with [`RecordOptions::endless`], and so is the
    /// replay ([`Self::endless`]). A game may not end (an endless one, or one built with no human
    /// player that never comes down to one team): give `max_days` or `max_steps`.
    ///
    /// # Errors
    ///
    /// A [`RecordError`]: the setup's, no limit, or a refused action.
    pub fn record_random(
        rules: &GameRuleset,
        setup: Arc<GameSetup>,
        map: MapRef,
        options: RecordOptions,
    ) -> Result<Self, RecordError> {
        if options.max_days == 0 && options.max_steps == 0 {
            return Err(RecordError::NoLimit);
        }
        let players = PlayerChoices::of(&setup);
        let env = AdventureEnv::new(rules.clone(), setup, options.seed, options.max_days)
            .map_err(RecordError::Setup)?;
        let mut env = if options.endless { env.endless() } else { env };
        let mut rng = Rng::for_stream(options.agent_seed, StreamId::AGENT);
        let (mut commands, mut checkpoints) = (Vec::new(), Vec::new());
        loop {
            let Some(seat) = env.to_move().next() else {
                break;
            };
            if options.max_steps != 0 && commands.len() >= options.max_steps as usize {
                break;
            }
            let action = choose(&env, seat, &mut rng);
            let every = options.checkpoint_every as usize;
            let step = commands.len();
            // Each command the step applied, the env's own answers too (E31 T4c).
            let mut journal = |state: &GameState, actor, command| {
                commands.push((actor, command));
                if every != 0 && commands.len() % every == 0 {
                    checkpoints.push(state.state_hash());
                }
            };
            // A legal action is always accepted (`tests.rs`): a refusal is a bug, reported.
            env.step_journaled(seat, action, &mut NoopSink, &mut journal)
                .map_err(|error| RecordError::Refused { step, error })?;
        }
        Ok(Self {
            header: ReplayHeader::current(rules),
            map,
            seed: options.seed,
            difficulty: env.difficulty(),
            players,
            endless: env.state().is_endless(),
            networked: env.state().is_networked(),
            commands,
            checkpoint_every: options.checkpoint_every,
            checkpoints,
            final_day: env.day(),
            final_hash: env.state_hash(),
        })
    }

    /// Records a game on `map` of scripted commands, each with its actor, applied in order through
    /// `h3-game` at the setup's difficulty and with its players' choices (E08 T52: the golden
    /// replays of a meeting and an army dialog, which the random agent does not play): the replay
    /// of [`Self::verify`], a checkpoint after every `checkpoint_every` commands (0: none). The
    /// game ends by the rules ([`Self::record_endless_commands`] for the fixtures' switch).
    ///
    /// # Errors
    ///
    /// [`RecordError::Setup`], or [`RecordError::Rejected`] for the first command the game
    /// rejects (nothing is recorded).
    pub fn record_commands(
        rules: &GameRuleset,
        (setup, map): (&GameSetup, MapRef),
        seed: u64,
        commands: Vec<(Actor, GameCommand)>,
        checkpoint_every: u32,
    ) -> Result<Self, RecordError> {
        Self::record_script(
            rules,
            (setup, map),
            seed,
            commands,
            (checkpoint_every, false),
        )
    }

    /// [`Self::record_commands`] of the game made endless (E10 decision 26, the fixtures' switch:
    /// `h3 adventure run --script … --endless`, the golden replays of the E08 fixture maps whose
    /// players start without a town): it defeats nobody and never ends.
    ///
    /// # Errors
    ///
    /// As [`Self::record_commands`].
    pub fn record_endless_commands(
        rules: &GameRuleset,
        (setup, map): (&GameSetup, MapRef),
        seed: u64,
        commands: Vec<(Actor, GameCommand)>,
        checkpoint_every: u32,
    ) -> Result<Self, RecordError> {
        Self::record_script(
            rules,
            (setup, map),
            seed,
            commands,
            (checkpoint_every, true),
        )
    }

    /// The scripted game's record: [`Self::record_commands`], made endless when `endless`.
    fn record_script(
        rules: &GameRuleset,
        (setup, map): (&GameSetup, MapRef),
        seed: u64,
        commands: Vec<(Actor, GameCommand)>,
        (checkpoint_every, endless): (u32, bool),
    ) -> Result<Self, RecordError> {
        let mut state = GameState::new(rules, setup, seed).map_err(RecordError::Setup)?;
        if endless {
            state = state.endless();
        }
        let mut checkpoints = Vec::new();
        for (i, (actor, command)) in commands.iter().enumerate() {
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink)
                .map_err(|error| RecordError::Rejected { step: i, error })?;
            let every = checkpoint_every as usize;
            if every != 0 && (i + 1) % every == 0 {
                checkpoints.push(state.state_hash());
            }
        }
        Ok(Self {
            header: ReplayHeader::current(rules),
            map,
            seed,
            difficulty: setup.difficulty,
            players: PlayerChoices::of(setup),
            endless,
            networked: state.is_networked(),
            commands,
            checkpoint_every,
            checkpoints,
            final_day: state.day(),
            final_hash: state.state_hash(),
        })
    }

    /// The setup the replay's game is built from: `import` (its map's) at the replay's difficulty,
    /// each of its [`PlayerChoices`] set over the import's player of its colour (E27 M4 T3a: a
    /// client's load rebuilds its game so).
    ///
    /// # Errors
    ///
    /// [`ReplayError::Incompatible`]`("players")`: a choice of a colour no player of `import` has,
    /// or a colour chosen twice.
    pub fn setup(&self, import: &GameSetup) -> Result<GameSetup, ReplayError> {
        let mut setup = GameSetup {
            difficulty: self.difficulty,
            ..import.clone()
        };
        PlayerChoices::set_over(&self.players, &mut setup)?;
        Ok(setup)
    }

    /// The replay's game before its first command: built from `setup` (its [`Self::setup`]) with
    /// the replay's seed, made endless when the replay's was ([`Self::endless`], E10 decision 26)
    /// and a network game when it was one ([`Self::networked`]).
    ///
    /// # Errors
    ///
    /// The setup's [`GameSetupError`].
    pub fn new_game(
        &self,
        rules: &GameRuleset,
        setup: &GameSetup,
    ) -> Result<GameState, GameSetupError> {
        let state = GameState::new(rules, setup, self.seed)?;
        let state = if self.endless { state.endless() } else { state };
        Ok(if self.networked {
            state.networked()
        } else {
            state
        })
    }

    /// Re-runs the replay through `h3-game` and compares every recorded hash and the final day.
    /// `map` names the file the caller loaded (its content hash and this build's import version)
    /// and `setup` is that file's import; the game is built from [`Self::setup`]: at the replay's
    /// difficulty, with its players' choices, endless when the replay's was ([`Self::new_game`]),
    /// and played by [`Self::play`].
    ///
    /// # Errors
    ///
    /// The first [`ReplayError`]: the header, the map, the checkpoints' count, the players'
    /// choices, then [`Self::play`]'s.
    pub fn verify(
        &self,
        rules: &GameRuleset,
        map: &MapRef,
        setup: &GameSetup,
    ) -> Result<(), ReplayError> {
        self.header.check(rules)?;
        if self.map.content_hash != map.content_hash {
            return Err(ReplayError::Incompatible("map.hash"));
        }
        if self.map.import_version != map.import_version {
            return Err(ReplayError::Incompatible("map.import_version"));
        }
        self.check_checkpoint_count()?;
        let setup = self.setup(setup)?;
        self.play(rules, &setup).map(drop)
    }

    /// The replay's game after its last command (E12 T3, for the client's load, E27 M4 T6's
    /// point 1): built from `setup` (its [`Self::setup`]) by [`Self::new_game`], each command
    /// applied through `h3-game` as its actor's, with [`Self::verify`]'s checks in its order: the
    /// checkpoints' count, each checkpoint's hash, the final hash, the final day. The caller checks
    /// the header and the map first ([`ReplayHeader::check`], [`MapRef`]), as `verify` does.
    ///
    /// # Errors
    ///
    /// The first [`ReplayError`]: [`ReplayError::CheckpointCount`], [`ReplayError::Setup`],
    /// [`ReplayError::Rejected`], [`ReplayError::HashMismatch`], [`ReplayError::DayMismatch`].
    pub fn play(&self, rules: &GameRuleset, setup: &GameSetup) -> Result<GameState, ReplayError> {
        self.check_checkpoint_count()?;
        let every = self.checkpoint_every as usize;
        let mut state = self.new_game(rules, setup).map_err(ReplayError::Setup)?;
        let mut next_checkpoint = self.checkpoints.iter();
        for (i, (actor, command)) in self.commands.iter().enumerate() {
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink)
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
        if state.day() != self.final_day {
            return Err(ReplayError::DayMismatch {
                expected: self.final_day,
                actual: state.day(),
            });
        }
        Ok(state)
    }

    /// [`ReplayError::CheckpointCount`] unless the replay holds one checkpoint per
    /// `checkpoint_every` commands.
    fn check_checkpoint_count(&self) -> Result<(), ReplayError> {
        let every = self.checkpoint_every as usize;
        let expected_checkpoints = self.commands.len().checked_div(every).unwrap_or(0);
        if self.checkpoints.len() == expected_checkpoints {
            Ok(())
        } else {
            Err(ReplayError::CheckpointCount)
        }
    }
}

// The replay model's own tests (E12 T3): `replay.rs` is the adventure lane's, the env's tests
// beside it (`tests.rs`) the ai lane's, so these few build their game themselves.
#[cfg(test)]
mod tests {
    use std::sync::{Arc, LazyLock};

    use h3_game::{GameRuleset, GameSetup};

    use super::{MapRef, RecordOptions, Replay, ReplayError, map_content_hash};

    const DUEL: &[u8] = include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m");

    static RULES: LazyLock<GameRuleset> = LazyLock::new(|| {
        let profile = "base:faithful";
        let (core, part) =
            h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile).unwrap();
        let battle = h3_pack_battle::compile(
            &[
                h3_pack_battle::BASE_PACK,
                h3_pack_battle::AB_PACK,
                h3_pack_battle::SOD_PACK,
            ],
            profile,
        )
        .unwrap();
        let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
        GameRuleset::new(
            Arc::new(core),
            Arc::new(part),
            Arc::new(battle),
            Arc::new(towns),
        )
        .unwrap()
    });

    static IMPORT: LazyLock<Arc<GameSetup>> = LazyLock::new(|| {
        let m = h3_map::read(DUEL, &h3_map::Limits::default()).unwrap();
        Arc::new(h3_map::import(&m, &RULES).unwrap())
    });

    fn duel() -> MapRef {
        MapRef {
            path: "fixtures/maps/e08-duel-36.h3m".to_owned(),
            content_hash: map_content_hash(DUEL),
            import_version: h3_map::MAP_IMPORT_VERSION,
        }
    }

    fn record() -> Replay {
        let options = RecordOptions {
            seed: 3,
            agent_seed: 5,
            max_days: 3,
            max_steps: 0,
            checkpoint_every: 10,
            endless: true,
        };
        Replay::record_random(&RULES, Arc::clone(&IMPORT), duel(), options).unwrap()
    }

    /// `play` returns the game after the replay's last command (the client's load, E27 M4 T6's
    /// point 1), refusing it with `verify`'s reasons.
    #[test]
    fn play_returns_the_replayed_game() {
        let good = record();
        assert!(good.checkpoints.len() > 1, "{}", good.checkpoints.len());
        let setup = good.setup(&IMPORT).unwrap();
        let state = good.play(&RULES, &setup).unwrap();
        assert_eq!(
            (state.state_hash(), state.day()),
            (good.final_hash, good.final_day)
        );
        assert_eq!(good.verify(&RULES, &duel(), &IMPORT), Ok(()));
        let mut short = good.clone();
        short.checkpoints.pop();
        assert_eq!(
            short.play(&RULES, &setup).map(drop),
            Err(ReplayError::CheckpointCount)
        );
        let mut wrong = good.clone();
        wrong.checkpoints[1] ^= 1;
        assert_eq!(
            wrong.play(&RULES, &setup).map(drop),
            Err(ReplayError::HashMismatch {
                step: 20,
                expected: good.checkpoints[1] ^ 1,
                actual: good.checkpoints[1],
            })
        );
        let mut late = good.clone();
        late.final_day += 1;
        assert_eq!(
            late.play(&RULES, &setup).map(drop),
            Err(ReplayError::DayMismatch {
                expected: good.final_day + 1,
                actual: good.final_day,
            })
        );
    }

    /// The map and the players' choices are no header fields: each says what it is (E27 M4 T6's
    /// point 2).
    #[test]
    fn the_map_and_the_players_are_not_called_the_header() {
        let text = |field| ReplayError::Incompatible(field).to_string();
        assert_eq!(text("profile"), "replay header mismatch: profile");
        assert_eq!(text("map.hash"), "replay map mismatch: map.hash");
        assert_eq!(
            text("map.import_version"),
            "replay map mismatch: map.import_version"
        );
        assert_eq!(
            text("players"),
            "replay choices mismatch: players (a colour the map has no player of, or one chosen \
             twice)"
        );
    }
}
