//! The game's host behind the seats (E24 M8 T1b, `docs/epics/E24-design-m8.md` §8.2,
//! *provisional*): what a seat's client asks of the game's host and what the host tells it
//! ([`Host`]), and the in-process host the hot seat plays on ([`Local`]). Over a server (E24 M8
//! T4a) a client holds one seat and a connection to the server is its host
//! (`crate::remote::Remote`): it answers the same calls, the frames it tells being the server's.
//!
//! The calls by kind (design §8.2's table):
//!
//! - **W**, a seat's call the wire has: a command, numbered by the seat or by the host
//!   ([`Host::play`]; `GameCommand`, `GameAccepted` / `GameRejected`), a query ([`Host::query`],
//!   [`Host::targets`]; `GameQuery`, `GameAnswer`), the game's manifest for a record's header
//!   ([`Host::manifest`]; `GameJoined`'s). The frames come decoded, by player, in the order the
//!   host sent them ([`Told::Frame`]): decoding is the transport's.
//! - **H**, the host's own duties: its steps after a seat's call ([`Host::settle`]: in-process the
//!   computers' turns ended, `MCL-STUB-5`, and the battle sides no human plays; a server takes its
//!   own before it answers), its clock ([`Host::elapse`], [`Host::deadline`]).
//! - **G**, a seat's read the wire lacks (E24 M8 T3's list), named here with its stub until T3
//!   gives it a wire (a decision's view since T3a from the seat's `GameDecision`s, SRV-STUB-5
//!   lifted, `HotSeat::decision`; a hero's facts since T3c from its `GameFacts`, `MCL-STUB-100`
//!   lifted, `HotSeat::facts`; a hero's army since T3d from its `GameArmies`, `SRV-STUB-9`
//!   lifted, `HotSeat::army`; a hero's details since T3e1 from its `GameDetails`, `SRV-STUB-7`,
//!   `-8` lifted, so that a seat's view after its battle's end is its frames' alone): the hero
//!   screen's reads while an artifact is held on its cursor
//!   ([`Host::artifact_held`], `MCL-STUB-106`; E24 M6 T3c2b2).
//! - **Auto Combat** ([`Host::auto`], E24 M5 T6d; over the wire since E24 M8 T6c, design-m8
//!   §8.39: `GameAuto`, `GameAutoAnswer`, `GameAsked`): the in-process host decides itself, as it
//!   plays a hidden battle's human sides (Quick Combat, GAM-BAT-017: [`Host::settle`]), a question
//!   there told the seats ([`Told::Asked`]).
//! - **S**, the hot seat's own (one screen for several humans, no counterpart over a server):
//!   [`Local`]'s own methods, outside the trait: another human's level-up answered by its default
//!   ([`Local::answer_default`]), the starts as drawn and Restart's setup ([`Local::drawn`],
//!   [`Local::restarted`]), Save's game ([`Local::saved`]) and the game's replay
//!   ([`Local::replay`]).
//!
//! *Provisional* (T1b, agent decisions): the hot seat holds a [`Local`] and its seats' side calls
//! it through [`Host`] alone, the S reads through `Local`'s own methods; the host keeps each
//! player's legal commands as its frames told them (its own steps read them, as the seats' did
//! before T1b). Since E24 M8 T4a the second host: a server's connection
//! (`crate::remote::Remote`), the seats' side generic over both (`crate::hot_seat::Seats`).

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use h3_battle_ai::{Decision as Choice, Leaving, Sight};
use h3_battle_client::live::Question;
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::{GameRuleset, GameSetup};
use h3_kernel::{Rng, StreamId};
use h3_map::RawMap;
use h3_map_view::hero::Held;
use h3_protocol::codec;
use h3_protocol::map::game::manifest;
use h3_protocol::record::MAX_LINE;
use h3_protocol::session::game::{
    Allowance, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameSession, Spectators,
};
use h3_protocol::wire::game::{
    GameAnswer, GameCommand, GameManifest, GameQuery, GameReject, MapIdentity,
};
use h3_protocol::wire::{Command, Query, ServerMessage, Target, WireU64};
use h3_sim::adventure::replay::{MapRef, PlayerChoices, Replay, ReplayHeader};

use crate::held::Read;
use crate::play::Game;

/// The original's turn durations by `turndur.txt`'s record, in minutes, 0 unlimited
/// (`turn_duration_minutes` 0x641AE8, read in E16 M5 T15: `docs/epics/E16-timer-survey.md`).
pub const TURN_MINUTES: [u8; 11] = [1, 2, 4, 6, 8, 10, 15, 20, 25, 30, 0];

/// The turn duration's record that is unlimited (`turndur.txt`'s last).
pub const UNLIMITED: u8 = 10;

/// The game's number in its records (`GameOptions::game`: the in-process host hosts one).
pub const GAME: u32 = 0;

/// The most system commands a host's call plays for the unowned battle side before it gives up
/// (E24 M5 T6a, *provisional*): a battle's side ends its turn within far fewer.
const SIDE_STEPS: usize = 4_096;

/// The session's clock of the turn's duration `duration` (`turndur.txt`'s record, 0 to 10): its
/// minutes the turn timer's limit, none for [`UNLIMITED`]; no level-up time, the default battle
/// allowance (*provisional*: the server's model; MCL-Q75 (b), the user at E24 M5 T6a, wants no
/// battle clock, so play's host holds the clock for every battle, `crate::play`: a battle between
/// two humans' sides, the allowance's, runs on a clock that stands still, E24 M5 T6c).
///
/// # Errors
/// A record past [`UNLIMITED`].
pub fn clock(duration: u8) -> Result<Clock, String> {
    let minutes = TURN_MINUTES
        .get(usize::from(duration))
        .ok_or_else(|| format!("the turn's duration {duration}: none (0 to {UNLIMITED})"))?;
    Ok(Clock {
        turn_ms: (*minutes > 0).then(|| u64::from(*minutes) * 60_000),
        level_up_ms: None,
        battle: Allowance::DEFAULT,
    })
}

/// The map's pictures as the host tells them (E24 M8 T2b3a): since T2b3b2 the view crate's
/// (`h3_map_view::art::told::map_pictures`, which reads both `h3-map` and the protocol).
pub use h3_map_view::art::told::map_pictures;

/// What the host tells the seats, in the order it told it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "nearly every one is a frame, which the seats fold at once: boxing each costs more"
)]
pub enum Told {
    /// A frame for a player, decoded (W). Since E24 M8 T3e1 the only thing a host tells: a
    /// human's view after its battle is its frames' alone (the battle's survivors from its
    /// `GameArmies`, its spoils and level-ups from its `GameDetails`), where the in-process host
    /// told the engine's projection after it (`Told::Ended`, E24 M5 T6a to M8 T3d).
    Frame(PlayerId, ServerMessage),
    /// The player's messages begin again from number 1 (E24 M8 T8a): a server that restarted told
    /// the restored game afresh, its record beginning there.
    Afresh(PlayerId),
    /// Auto Combat's question or offer to `player` in its hidden battle (E24 M8 T6c, design-m8
    /// §8.39: the in-process host plays a hidden battle's human sides, [`Local::settle`]): its
    /// side waits for the answer ([`Host::auto`]'s [`Auto::Answer`]). Over the wire the server's
    /// `GameAsked` with no number tells it, a frame.
    Asked {
        /// The player asked.
        player: PlayerId,
        /// The question.
        question: Question,
    },
}

/// Auto Combat's request for a human's battle side (E24 M5 T6d, design §5.36; over the wire
/// since E24 M8 T6c, design-m8 §8.39: `GameAuto`, `GameAutoAnswer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auto {
    /// Its turn: with `cast` its hero's cast first; `may_ask` whether Auto Combat's question may
    /// still be asked this battle (the original's +0x1402F, cleared by the question's Cancel).
    Turn {
        /// The hero's cast asked first.
        cast: bool,
        /// The question may be asked.
        may_ask: bool,
    },
    /// The human's answer `ok` (its OK, else its Cancel) to `asked`, the question or offer asked
    /// last.
    Answer {
        /// What was asked.
        asked: Question,
        /// Its OK.
        ok: bool,
    },
}

/// What Auto Combat's request gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoPlayed {
    /// Nothing: the player has no battle.
    Nothing,
    /// A question or offer to ask the human for the request, with its number.
    Asked(Question),
    /// A command played as the player's with the request's number: the engine's refusals of the
    /// commands tried before it, in order.
    Played(Vec<GameReject>),
    /// The request refused, told the player as its rejection (E24 M8 T6c: over the wire the
    /// server's `QuestionOpen`, `NoQuestion`, `NotHost`, `NotYourSide`, a command's): nothing
    /// played, the seat's turn its own again.
    Refused(GameReject),
}

/// The game's host as a seat's client sees it (E24 M8 T1b): a seat's command or query in, frames
/// out ([`Told`]). In-process [`Local`]; a server's connection in E24 M8 T4.
pub trait Host {
    /// `player`'s `command` (W), numbered `seq` (the seat's own: a battle seat's) or, without one,
    /// by the host (the in-process host's own sequence, apart from the seats'); its frames to
    /// `told`, a rejection's too (told to the player). The game's rejection, if it refused it.
    ///
    /// # Errors
    /// A frame does not read; it is for no player of the game.
    fn play(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        command: GameCommand,
        told: &mut Vec<Told>,
    ) -> Result<Result<(), GameReject>, String>;

    /// `player`'s `query` of the running game (W; `GameQuery` / `GameAnswer`, E24 M5 T4a: a hero's
    /// moves); none while the game does not answer (not started, paused).
    fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer>;

    /// `player`'s `query` sent without waiting for its answer (W; E24 M8 T5a, the user: the
    /// window's queries asynchronous): the answer at once where the host has it (the in-process
    /// host: [`Host::query`]'s), else none: it comes later, among [`Host::answers`].
    ///
    /// # Errors
    /// The connection dropped.
    fn send(
        &self,
        player: PlayerId,
        query: GameQuery,
    ) -> Result<Option<Option<GameAnswer>>, String> {
        Ok(Some(self.query(player, query)))
    }

    /// The answers that came since the last call to the queries [`Host::send`] sent and did not
    /// answer at once, each with its query, in the order sent (none where it answers at once). An
    /// answer comes with the frames a call reads ([`Host::settle`] reads what came).
    fn answers(&self) -> Vec<(GameQuery, Option<GameAnswer>)> {
        Vec::new()
    }

    /// The targets the rules allow `player`'s side for `query` in its battle (W; `GameQuery::Battle`
    /// over the wire): none without a battle of its, or a side of its there.
    fn targets(&self, player: PlayerId, query: Query) -> Option<Vec<Target>>;

    /// What the game is made of (W; `GameJoined`'s manifest): a record's header's.
    fn manifest(&self) -> &GameManifest;

    /// The game's id (W; `GameJoined`'s game, E24 M8 T4c): a record's header's; the in-process
    /// host's [`GAME`].
    fn game(&self) -> u32;

    /// The host's own steps after a seat's call (H), their frames to `told`: in-process a
    /// computer's attack on a human refused (`MCL-STUB-13`), the battle sides no human plays
    /// played, the computers' turns ended (`MCL-STUB-5`). A server takes its own before it
    /// answers: a connection's gives what came since.
    ///
    /// # Errors
    /// A computer attacks a human; a battle side's commands are all refused or it still acts after
    /// many; a computer may act but neither answer nor end its turn; a frame does not read.
    fn settle(&mut self, told: &mut Vec<Told>) -> Result<(), String>;

    /// The host's clock reads `now`, in milliseconds (H; `GameSession::elapse`): a turn whose time
    /// ran out ended, its frames to `told`. The server's clock runs on its own: a connection's
    /// gives what came since.
    ///
    /// # Errors
    /// A frame does not read.
    fn elapse(&mut self, now: u64, told: &mut Vec<Told>) -> Result<(), String>;

    /// When the host's clock should next read (H; `GameSession::deadline`); none while no timer
    /// runs. A seat of a server's reads its `GameClock`s.
    fn deadline(&self) -> Option<u64>;

    /// What `player`'s own hero `off`'s screen reads of the engine while the artifact `held` is
    /// on its cursor, dropped on hero `onto` (G: E24 M6 T3c2b2, design-m6 §6.14;
    /// [`crate::held::Read`]): the view as if it were off the hero, the worn positions of `onto`
    /// that take it, its backpack's refusal and where it goes when given to `onto` (the hero
    /// screen's: `onto` the hero itself, the place at the close; since E24 M6 T4b4, design-m6
    /// §6.20, the meeting's: either hero of it, the visitor's place at its close); none for an
    /// `off` not its own or holding nothing there, or an `onto` whose facts its view does not show.
    /// No query asks it over the wire (stub: `MCL-STUB-106`).
    fn artifact_held(&self, player: PlayerId, heroes: (u16, u16), held: &Held) -> Option<Read>;

    /// The battle seat's own number of a seat's answer numbered `seq` (H; E24 M8 T4b): the
    /// in-process host plays a battle seat's command with the seat's own number ([`Host::play`]),
    /// so its answers echo it; a server's connection numbers it in the seat's one sequence and gives
    /// the battle seat's back, so that the battle client's seat finds its answer.
    fn seat_number(&self, seq: u32) -> u32;

    /// Whether each call tells its frames whole (H; E24 M8 T4b): the in-process host tells every
    /// frame of a command in the call that played it; a server's connection tells what came so
    /// far, a battle's start perhaps without the `Snapshot` that follows it.
    fn whole(&self) -> bool;

    /// Waits up to `within` until the host told something of its own accord (H; E24 M8 T4b):
    /// another seat's command, the server's clock, a battle's other side. `false` at once for a
    /// host that tells nothing of its own accord (the in-process host: every frame answers a call
    /// here).
    ///
    /// # Errors
    /// Nothing came within `within`, a ping neither; the connection ended.
    fn wait(&self, within: std::time::Duration) -> Result<bool, String>;

    /// Whether the host is away (H; E24 M8 T8a, design-m8 §8.50): a server's connection lost and
    /// dialed again, a command refused or left until it is back; never in-process.
    fn down(&self) -> bool {
        false
    }

    /// The connection dropped and the seat re-taken at once where a drop inside a battle is planned
    /// and due with the seat's view at `day` (H; E24 M8 T8a, `connect --drop-battle`): whether it
    /// did, what happened to `lines`; never in-process.
    ///
    /// # Errors
    /// The re-join's.
    fn drop_in_battle(&mut self, _day: u32, _lines: &mut Vec<String>) -> Result<bool, String> {
        Ok(false)
    }

    /// Auto Combat's request `auto` for `player`'s side, numbered `seq` (a battle seat's own,
    /// E24 M5 T6d; none: by the host, a hidden battle's answer, E24 M8 T6c): its command played
    /// as the player's with that number, its frames to `told`, or a question to ask. Over the
    /// wire (E24 M8 T6c, design-m8 §8.39) `GameAuto` and `GameAutoAnswer`, numbered in the seat's
    /// one sequence.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read; over the
    /// wire the connection dropped.
    fn auto(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String>;
}

/// A player as the in-process host knows it: its colour, whether a human plays it (else the host
/// ends its turns: `MCL-STUB-5`), and the commands it may give now as its last `GameTurn` listed
/// them (none since a `GameEvents` else), read from the frames the host told.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Party {
    colour: u8,
    human: bool,
    legal: Option<Vec<GameCommand>>,
}

/// What the in-process host keeps of a human's side in the player's open battle (E24 M8 T6c,
/// design-m8 §8.39, *provisional*: the server's `session::game::auto`'s): the side's retreat facts
/// (`GameState::battle_retreat_facts` at the host's first decision there: nothing they read
/// changes during a battle; the default without a hero), whether a hidden battle may still ask
/// Auto Combat's question (the original's +0x1402F; a shown battle's is its seat's), the question
/// open. Dropped once the player has no battle ([`Local::settle`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kept {
    facts: RetreatFacts,
    may_ask: bool,
    open: Option<Question>,
}

/// The game hosted in-process (E24 M5 T3a; the host side since E24 M8 T1b): `h3-protocol`'s
/// whole-game session holding every seat at once, the numbers of its own commands, the original's
/// battle AI for the sides no human plays, the computers' turns ended, the clock read in.
pub struct Local<'r> {
    session: GameSession<'r>,
    rules: &'r GameRuleset,
    /// Each player, by player.
    players: Vec<Party>,
    /// The host's last command's number (the in-process host's are only echoed; a battle seat's
    /// commands keep the seat's own, E24 M5 T6a).
    seq: u32,
    /// The original's battle AI's stream for the unowned battle side (E24 M5 T6a, *provisional*):
    /// the game's seed's `StreamId::AGENT`, apart from the engine's streams and the views' picks.
    sides: Rng,
    /// The map file as the game's replay names it (E24 M5 T7a, [`Local::replay`]): its name, its
    /// bytes' hash, the import's version.
    map: MapRef,
    /// The map file as read (E24 M8 T2b3b2: the host's; its pictures and since E24 M8 T3b its
    /// texts given to the session, `MCL-STUB-28` lifted; its edition the hero screen's).
    raw: RawMap,
    /// What it keeps of each human's side in its open battle, by player (E24 M8 T6c, [`Kept`]).
    kept: Vec<Option<Kept>>,
    /// The tests' yes of the retreat test in a hidden battle while it may ask (E24 M8 T6c: a
    /// game's sides rarely retreat; the M5 T6d tests' yes put in by hand alike).
    #[cfg(test)]
    pub(crate) yes: bool,
}

impl std::fmt::Debug for Local<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Local")
            .field("seq", &self.seq)
            .finish_non_exhaustive()
    }
}

impl<'r> Local<'r> {
    /// `game` started under `rules` (`GameSession::start`: every seat the host's, the whole game
    /// one record, the turn's duration its clock), the map named by its bytes' hash and its
    /// pictures told to the views as they discover it (E24 M8 T2b3a, [`map_pictures`]); its frames
    /// to `told`. A loaded game (E27 M5 T1a, decision 82: [`Game::played`] not empty) is restored
    /// instead (`GameSession::restore`: the game built as `start` builds it, its commands re-run
    /// through the engine, each as its actor's, then every player told the restored game afresh,
    /// its record beginning there). *Provisional* (E24 M5 T1a, an agent decision): a timed game's
    /// turn starts its whole time again at the load (the journal's elapsed time is not saved).
    ///
    /// # Errors
    /// No player is human; the map file does not read or has no pictures; the turn's duration is
    /// none; the engine
    /// starts no game of the setup, or rejects a command played already (or the re-run differs);
    /// a frame does not read.
    pub fn start(
        game: &Game,
        rules: &'r GameRuleset,
        told: &mut Vec<Told>,
    ) -> Result<Self, String> {
        let file = &game.map;
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
        if !game.setup.players.iter().any(|p| p.human) {
            return Err(failed(&"no player is human"));
        }
        let name = file
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| failed(&"not a map file's name"))?;
        let root = file.parent().unwrap_or_else(|| Path::new("."));
        let (bytes, map) = h3_files::adventure::read_map(root, name).map_err(|e| failed(&e))?;
        // E24 M8 T2b3a: the session tells each view the map's pictures as it discovers the map,
        // as a server's does (ADR-0020 point 8 as amended).
        let raw = h3_map::read(&bytes, &h3_map::Limits::default()).map_err(|e| failed(&e))?;
        let pictures = Arc::new(map_pictures(&raw).map_err(|e| failed(&e))?);
        let identity = MapIdentity {
            content_hash: WireU64(map.content_hash),
            import_version: map.import_version,
        };
        let options = GameOptions {
            game: GAME,
            checkpoint_every: 0,
            record_bytes: usize::MAX,
            clock: clock(game.duration).map_err(|e| failed(&e))?,
            commands: CommandBounds::NONE,
            spectators: Spectators::NONE,
        };
        let players: Vec<Party> = (game.setup.players.iter())
            .map(|setup| Party {
                colour: setup.colour,
                human: setup.human,
                legal: None,
            })
            .collect();
        let mut out = Vec::new();
        let manifest = manifest(rules, identity);
        let (setup, seed) = (&game.setup, game.seed);
        let prepared = GameSession::prepare(rules, setup, seed, manifest, options, false)
            .map_err(|e| failed(&format_args!("the game does not start: {e}")))?
            .pictured(pictures)
            .map_err(|e| failed(&format_args!("the map's pictures: {e}")))?;
        let session = if game.played.is_empty() {
            prepared.launch(&mut out)
        } else {
            let entries: Vec<GameEntry> = (game.played.iter().cloned())
                .map(|(actor, command)| GameEntry::Command(actor, command))
                .collect();
            (prepared.restored(&entries, &mut out))
                .map_err(|e| failed(&format_args!("the loaded game does not restore: {e:?}")))?
        };
        let mut local = Self {
            session,
            rules,
            kept: vec![None; players.len()],
            #[cfg(test)]
            yes: false,
            players,
            seq: 0,
            sides: Rng::for_stream(game.seed, StreamId::AGENT),
            map,
            raw,
        };
        local.tell(out, told)?;
        Ok(local)
    }

    /// The map file the host began the game on, as read (E24 M8 T2b3b2: the host's own; since E24
    /// M8 T3b its views take its texts from their frames, `MCL-STUB-28` lifted).
    #[must_use]
    pub fn raw(&self) -> &RawMap {
        &self.raw
    }

    /// Each player's start as the game `game` (the game this host started) drew it (S, H: E27 M5
    /// T1a, [`crate::play::drawn`]): the restart's, and a save's table from play (E27 M5 T4).
    #[must_use]
    pub fn drawn(&self, game: &Game) -> Vec<crate::play::DrawnStart> {
        crate::play::drawn(&game.setup, self.session.state())
    }

    /// The setup to begin `game` (the game this host started) again from (S, H: E27 M5 T1a;
    /// CLT-Q97 (a), CLT-Q178 (a)): its setup with each player's Random town and drawn starting
    /// hero fixed as the engine drew them ([`crate::play::restarted`] over [`Local::drawn`]).
    #[must_use]
    pub fn restarted(&self, game: &Game) -> GameSetup {
        crate::play::restarted(&game.setup, &self.drawn(game), self.rules)
    }

    /// The game so far, as a save from play keeps it (S, H: E27 M5 T1b, for M5 T4's Save;
    /// decision 82): `game` (the game this host started) with [`Game::played`] every command the
    /// session accepted with its actor (a loaded game's re-run ones first), so that a load of it
    /// plays on from here.
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn saved(&self, game: &Game) -> Result<Game, String> {
        let played =
            (self.session.journal().commands.clone()).ok_or("the session keeps no commands")?;
        Ok(Game {
            played,
            ..game.clone()
        })
    }

    /// The game so far as an adventure replay (H: E24 M5 T7a, design §5.38): the session's
    /// journal, every command it accepted with its actor (the humans', the computers' End Turns,
    /// the unowned battle side's and the clock's system commands), over the map file, the seed,
    /// the difficulty and the players' choices `game` began with (the game this host started),
    /// its day and state hash now. `h3 adventure verify` checks it
    /// (`h3_files::adventure::replay_to_toml` writes it) and `h3-server record` gives each
    /// player's record from it.
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn replay(&self, game: &Game) -> Result<Replay, String> {
        let journal = self.session.journal();
        let commands = journal
            .commands
            .clone()
            .ok_or("the session keeps no commands")?;
        let state = self.session.state();
        Ok(Replay {
            header: ReplayHeader::current(self.rules),
            map: self.map.clone(),
            seed: game.seed,
            difficulty: game.setup.difficulty,
            players: PlayerChoices::of(&game.setup),
            endless: false,
            networked: false,
            commands,
            checkpoint_every: journal.checkpoint_every,
            checkpoints: journal.checkpoints.clone(),
            final_day: state.day(),
            final_hash: state.state_hash(),
        })
    }

    /// `player`'s first open decision answered with the engine's default (S for a human: E24 M5
    /// T8, F1, R1-2, another human's level-up held in the viewer's turn; H for a computer:
    /// `h3_game::default_answer`, the hosting layer's answer for a player who gives none; for a
    /// level-up the offer the original's choice takes) as its command numbered by the host, its
    /// frames to `told`; whether it had one. Nothing after it ([`Host::settle`]'s).
    ///
    /// # Errors
    /// The game rejects it; a frame does not read.
    pub fn answer_default(
        &mut self,
        player: PlayerId,
        told: &mut Vec<Told>,
    ) -> Result<bool, String> {
        let state = self.session.state();
        let Some(answer) = h3_game::default_answer(state, self.rules, player) else {
            return Ok(false);
        };
        let answer = h3_game::GameCommand::Answer(answer);
        self.command(player, h3_protocol::map::game::command(&answer), told)?;
        Ok(true)
    }

    /// `player`'s `command`, numbered by the host, played; its frames to `told`.
    ///
    /// # Errors
    /// The game's rejection; a frame does not read.
    fn command(
        &mut self,
        player: PlayerId,
        command: GameCommand,
        told: &mut Vec<Told>,
    ) -> Result<(), String> {
        let played = self.play(player, None, command, told)?;
        played.map_err(|code| {
            let colour = self.players[player.index()].colour;
            format!("colour {colour}: the game rejects its command: {code:?}")
        })
    }

    /// A battle open whose attacker is a computer colour's and whose defender is a human's (the
    /// defended battle: no view of the human's runs in the computer's turn) refused. Two humans'
    /// battle is played (E24 M5 T6c: one seat over both sides, `HotSeat::battle`), and since
    /// E24 M5 T8 (F1, R1-3) a human's attack on a computer's hero, town or garrison (the
    /// computer's side played by the host, [`Local::sides`]).
    ///
    /// # Errors
    /// Such a battle is open.
    fn duels(&self) -> Result<(), String> {
        let state = self.session.state();
        for (index, party) in self.players.iter().enumerate() {
            let player = PlayerId::new(u8::try_from(index).unwrap_or(u8::MAX));
            if party.human {
                continue;
            }
            let Some(battle) = state.battle(player) else {
                continue;
            };
            let party = |p: PlayerId| self.players.get(p.index());
            let human = |p: PlayerId| party(p).is_some_and(|s| s.human);
            if let [Some(attacker), Some(defender)] = battle.owners()
                && !human(attacker)
                && human(defender)
            {
                // stub: MCL-STUB-13 (a computer's attack on a human, MCL-STUB-5's)
                let colour = |p: PlayerId| party(p).map_or(p.raw(), |s| s.colour);
                return Err(format!(
                    "colour {} attacks colour {}: a computer's attack on a human is not played \
                     yet (MCL-STUB-13, MCL-STUB-5)",
                    colour(attacker),
                    colour(defender)
                ));
            }
        }
        Ok(())
    }

    /// The battle sides no human plays, while one is to act: the unowned side's (E24 M5 T6a: a
    /// monster's, guards', a neutral's), each the system actor's command (`GameSession::system`),
    /// and a computer colour's (E24 M5 T8, F1, R1-3: a human's attack on it), each its player's
    /// command with the host's number; each chosen by the original's battle AI seeing
    /// everything (`h3_battle_ai::choose`, as `h3_sim::computer`'s system actor) from the host's
    /// stream, a choice the engine refuses replaced by the first of the side's legal commands it
    /// takes (as the session's own system steps; since E24 M5 T9b a computer colour's in
    /// [`tried`]'s order, Auto Combat's: never a retreat or a surrender it did not choose), its
    /// frames to `told`.
    ///
    /// # Errors
    /// The engine takes none of the side's commands; a side still acts after [`SIDE_STEPS`]; a
    /// frame does not read.
    fn sides(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        for _ in 0..SIDE_STEPS {
            let state = self.session.state();
            let unowned = state
                .unowned_battle()
                .and_then(|b| Some((b, b.state().side_to_act()?, None)));
            let computer = || {
                let mut computers = self.players.iter().zip(0_u8..).filter(|(p, _)| !p.human);
                computers.find_map(|(_, index)| {
                    let player = PlayerId::new(index);
                    let battle = state.battle(player)?;
                    let side = battle.side_of(player)?;
                    let acts = battle.owner_to_act() == Some(player);
                    acts.then_some((battle, side, Some(player)))
                })
            };
            let Some((battle, side, owner)) = unowned.or_else(computer) else {
                return Ok(());
            };
            let choice =
                h3_battle_ai::choose(battle.state(), self.rules.battle(), side, &mut self.sides);
            let played = match owner {
                None => {
                    let choice =
                        h3_protocol::map::game::command(&h3_game::GameCommand::Battle(choice));
                    let mut candidates =
                        core::iter::once(choice).chain(self.session.system_legal());
                    let mut out = Vec::new();
                    let played =
                        candidates.any(|command| self.session.system(command, &mut out).is_ok());
                    self.tell(out, told)?;
                    played
                }
                Some(player) => {
                    self.side_played(player, h3_protocol::map::command(choice), told)?
                }
            };
            if !played {
                return Err("a battle side's commands are all refused".into());
            }
        }
        Err(format!(
            "a battle side still acts after {SIDE_STEPS} commands"
        ))
    }

    /// A computer colour `player`'s battle `choice` played as its command with the host's next
    /// number, its frames to `told`; one the engine refuses replaced as [`tried`] orders them
    /// (E24 M5 T9b, design §5.42: Defend first, never a retreat or a surrender it did not
    /// choose); whether one was taken.
    ///
    /// # Errors
    /// A frame does not read.
    pub(crate) fn side_played(
        &mut self,
        player: PlayerId,
        choice: Command,
        told: &mut Vec<Told>,
    ) -> Result<bool, String> {
        let legal = self.players[player.index()]
            .legal
            .clone()
            .unwrap_or_default();
        self.seq += 1;
        let seq = self.seq;
        let mut out = Vec::new();
        let played = tried(choice, &legal).into_iter().any(|command| {
            let command = GameCommand::Battle { command };
            self.session.play(player, seq, command, &mut out).is_ok()
        });
        self.tell(out, told)?;
        Ok(played)
    }

    /// Each computer that may act has its turn ended (`MCL-STUB-5`), until none may: an open
    /// decision of its answered first with the engine's default (E24 M5 T8, F1, R1-3: its hero's
    /// level-up after a human's attack it won, in the human's turn); one in a battle skipped (its
    /// side the host's, [`Local::sides`]).
    ///
    /// # Errors
    /// A computer may act but neither answer nor end its turn; the game rejects it; a frame does
    /// not read.
    fn computers(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        // Each End Turn passes the turn on, each answer closes a decision: within these a human's
        // turn runs again.
        for _ in 0..SIDE_STEPS {
            // stub: MCL-STUB-5 (a computer colour's turn ended at once: E31's increment 2)
            let state = self.session.state();
            let Some((party, player)) = (self.players.iter().zip(0_u8..))
                .map(|(party, index)| (party, PlayerId::new(index)))
                .find(|(p, player)| {
                    !p.human && p.legal.is_some() && state.battle(*player).is_none()
                })
            else {
                return Ok(());
            };
            let colour = party.colour;
            let end = GameCommand::EndTurn {};
            if party.legal.as_ref().is_some_and(|l| l.contains(&end)) {
                self.command(player, end, told)?;
            } else if !self.answer_default(player, told)? {
                return Err(format!(
                    "colour {colour}: a computer that may act but neither answer nor end its turn \
                     (MCL-STUB-5)"
                ));
            }
        }
        Err("the computers' turns do not end".into())
    }

    /// Auto Combat's choice for `player`'s side, a human's, at its turn (E24 M5 T6d, design §5.36;
    /// as `h3_battle_client::live::Live` decides for a battle fought there, E17 design §12.18,
    /// §12.19): the original's computer's decision as of a human's side
    /// (`h3_battle_ai::Decision::human`), with the side's retreat facts (E24 M8 T6c, design-m8
    /// §8.39: [`Kept`]), seeing the whole battle as the unowned side's does (`Sight::AllSeeing`),
    /// from the host's stream: with `cast` its hero's cast first (none: the hero cast this round,
    /// cannot or decides not to); then the retreat test, whose yes asks the human Auto Combat's
    /// question while the battle `may_ask` (once a battle); else the stack's action. None without
    /// the player's battle.
    fn auto_choice(
        &mut self,
        player: PlayerId,
        cast: bool,
        may_ask: bool,
    ) -> Option<Result<Command, Question>> {
        let facts = self.kept(player)?.facts;
        let state = self.session.state();
        let battle = state.battle(player)?;
        let side = battle.side_of(player)?;
        let decision = Choice::new(
            battle.state(),
            self.rules.battle(),
            side,
            Sight::AllSeeing,
            &self.sides,
        )?
        .human()
        .facts(facts);
        if cast && let Some(command) = decision.hero_cast(&mut self.sides) {
            return Some(Ok(h3_protocol::map::command(command)));
        }
        if decision.retreat_test(&mut self.sides) && may_ask {
            return Some(Err(Question::Retreat));
        }
        Some(Ok(h3_protocol::map::command(
            decision.action(&mut self.sides),
        )))
    }

    /// The human `player`'s answer `ok` to `asked`, the question or offer asked last (E24 M5 T6d;
    /// as `Live::answer`, 0x477F56 to 0x47828E): the question's Cancel gives the stack's action
    /// (the decision made again, with the side's retreat facts; the seat clears its `may_ask`); its
    /// OK the computer's leaving (`Decision::leaving`): the Retreat, or the offer, asked in turn;
    /// the offer's OK the Surrender, its Cancel the Retreat. None without the player's battle.
    fn answered(
        &mut self,
        player: PlayerId,
        asked: Question,
        ok: bool,
    ) -> Option<Result<Command, Question>> {
        match (asked, ok) {
            (Question::Offer { .. }, true) => return Some(Ok(Command::Surrender {})),
            (Question::Offer { .. }, false) => return Some(Ok(Command::Retreat {})),
            (Question::Retreat, _) => {}
        }
        let facts = self.kept(player)?.facts;
        let state = self.session.state();
        let battle = state.battle(player)?;
        let side = battle.side_of(player)?;
        let decision = Choice::new(
            battle.state(),
            self.rules.battle(),
            side,
            Sight::AllSeeing,
            &self.sides,
        )?
        .human()
        .facts(facts);
        if !ok {
            return Some(Ok(h3_protocol::map::command(
                decision.action(&mut self.sides),
            )));
        }
        Some(match decision.leaving() {
            Leaving::Retreat => Ok(Command::Retreat {}),
            Leaving::Offer { price } => Err(Question::Offer { price }),
        })
    }

    /// What the host keeps of `player`'s side in its open battle ([`Kept`]), made at the first
    /// call there: its retreat facts then (`GameState::battle_retreat_facts`, the default without
    /// a hero on the side). None without the player's battle.
    fn kept(&mut self, player: PlayerId) -> Option<&mut Kept> {
        let state = self.session.state();
        state.battle(player)?;
        let slot = self.kept.get_mut(player.index())?;
        Some(slot.get_or_insert_with(|| Kept {
            facts: (state.battle_retreat_facts(self.rules, player)).unwrap_or_default(),
            may_ask: true,
            open: None,
        }))
    }

    /// A hidden battle's human sides played by the host (E24 M8 T6c, design-m8 §8.39; Quick
    /// Combat, GAM-BAT-017: the original's computer plays every stack of a hidden battle,
    /// `stack_automatic` 0x474BF0), after the other sides' ([`Local::sides`]): each human's side to
    /// act with no question open decided as Auto Combat's turn with the hero's cast asked
    /// (0x422E5E) and the battle's `may_ask` ([`Local::auto_choice`]), played as the player's
    /// command with the host's next number ([`Local::auto_played`]); a question opens and is told
    /// ([`Told::Asked`]), the battle waiting for its answer. Whether a side was played (none: no
    /// such side is to act, or one asked).
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read.
    fn hidden(&mut self, told: &mut Vec<Told>) -> Result<bool, String> {
        let state = self.session.state();
        let found = (self.players.iter().zip(0_u8..)).find_map(|(party, index)| {
            let player = PlayerId::new(index);
            let battle = state.battle(player)?;
            let acts = party.human
                && battle.state().is_hidden()
                && battle.owner_to_act() == Some(player)
                && !(self.kept.get(player.index()))
                    .is_some_and(|k| k.is_some_and(|k| k.open.is_some()));
            acts.then_some(player)
        });
        let Some(player) = found else {
            return Ok(false);
        };
        let may_ask = self.kept(player).is_none_or(|k| k.may_ask);
        let choice = self.auto_choice(player, true, may_ask);
        #[cfg(test)]
        let choice = match choice {
            Some(Ok(_)) if self.yes && may_ask => Some(Err(Question::Retreat)),
            choice => choice,
        };
        match choice {
            Some(Ok(command)) => {
                self.seq += 1;
                let seq = self.seq;
                self.auto_played(player, seq, command, told)?;
                Ok(true)
            }
            Some(Err(question)) => {
                if let Some(kept) = self.kept(player) {
                    kept.open = Some(question);
                }
                told.push(Told::Asked { player, question });
                Ok(false)
            }
            None => Ok(false),
        }
    }

    /// Auto Combat's `command` played as `player`'s with the number `seq` (E24 M5 T6d), its frames
    /// to `told`; one the engine refuses replaced as [`tried`] orders them (never a turn left
    /// waiting on a refusal, never a leaving the human did not answer for). The engine's refusals,
    /// in order.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read.
    pub(crate) fn auto_played(
        &mut self,
        player: PlayerId,
        seq: u32,
        command: Command,
        told: &mut Vec<Told>,
    ) -> Result<Vec<GameReject>, String> {
        let legal = self.players[player.index()]
            .legal
            .clone()
            .unwrap_or_default();
        let mut refused = Vec::new();
        for command in tried(command, &legal) {
            let command = GameCommand::Battle { command };
            match self.play(player, Some(seq), command, told)? {
                Ok(()) => return Ok(refused),
                Err(code) => refused.push(code),
            }
        }
        Err("Auto Combat's commands are all refused".into())
    }

    /// The session's frames `out` read, in order, to `told`, each player's legal commands kept.
    ///
    /// # Errors
    /// A frame does not read; it is not a player of the game's.
    fn tell(&mut self, out: Vec<GameOutbound>, told: &mut Vec<Told>) -> Result<(), String> {
        for GameOutbound { to, frame } in out {
            let message = codec::decode_server(frame.as_bytes(), MAX_LINE)
                .map_err(|e| format!("player {}: a frame does not read: {e:?}", to.index()))?;
            let party = self.players.get_mut(to.index());
            let party =
                party.ok_or_else(|| format!("a frame for player {}, no seat", to.index()))?;
            match &message {
                ServerMessage::GameEvents { .. } => party.legal = None,
                ServerMessage::GameTurn { legal, .. } => party.legal = Some(legal.clone()),
                _ => {}
            }
            told.push(Told::Frame(to, message));
        }
        Ok(())
    }

    /// The game's state (the tests' measure of the seats' views).
    #[cfg(test)]
    pub(crate) fn state(&self) -> &h3_game::GameState {
        self.session.state()
    }

    /// `player`'s record as the session keeps it (`GameSession::record`: the tests' measure of
    /// the seat's record from its frames).
    #[cfg(test)]
    pub(crate) fn session_record(&self, player: PlayerId) -> Option<String> {
        self.session.record(player)
    }
}

impl Host for Local<'_> {
    fn play(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        command: GameCommand,
        told: &mut Vec<Told>,
    ) -> Result<Result<(), GameReject>, String> {
        let seq = seq.unwrap_or_else(|| {
            self.seq += 1;
            self.seq
        });
        let mut out = Vec::new();
        let played = self.session.play(player, seq, command, &mut out);
        // A rejection is told to the player too.
        self.tell(out, told)?;
        Ok(played)
    }

    fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer> {
        self.session.query(player, query).ok()
    }

    fn targets(&self, player: PlayerId, query: Query) -> Option<Vec<Target>> {
        let battle = self.session.state().battle(player)?;
        let side = battle.side_of(player)?;
        Some(h3_protocol::map::query(
            battle.state(),
            self.rules.battle(),
            side,
            query,
        ))
    }

    fn manifest(&self) -> &GameManifest {
        self.session.manifest()
    }

    fn game(&self) -> u32 {
        GAME
    }

    fn settle(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        self.duels()?;
        // A hidden battle's human sides after the others' (E24 M8 T6c): each of its commands may
        // give the other side its turn again.
        self.sides(told)?;
        let mut played = 0;
        while self.hidden(told)? {
            self.sides(told)?;
            played += 1;
            if played > SIDE_STEPS {
                return Err(format!(
                    "a hidden battle's human side still acts after {SIDE_STEPS} commands"
                ));
            }
        }
        // What it kept of a battle over (E24 M8 T6c, [`Kept`]).
        let state = self.session.state();
        for (index, kept) in (0_u8..).zip(&mut self.kept) {
            if state.battle(PlayerId::new(index)).is_none() {
                *kept = None;
            }
        }
        self.computers(told)
    }

    fn elapse(&mut self, now: u64, told: &mut Vec<Told>) -> Result<(), String> {
        let mut out = Vec::new();
        self.session.elapse(now, &mut out);
        self.tell(out, told)
    }

    fn deadline(&self) -> Option<u64> {
        self.session.deadline()
    }

    fn seat_number(&self, seq: u32) -> u32 {
        seq
    }

    fn whole(&self) -> bool {
        true
    }

    fn wait(&self, _within: std::time::Duration) -> Result<bool, String> {
        Ok(false)
    }

    fn artifact_held(&self, player: PlayerId, heroes: (u16, u16), held: &Held) -> Option<Read> {
        // stub: MCL-STUB-106 (the engine's own reads, in-process: no query asks them over the
        // wire)
        crate::held::read(self.session.state(), self.rules, player, heroes, held)
    }

    fn auto(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        let choice = match auto {
            Auto::Turn { cast, may_ask } => self.auto_choice(player, cast, may_ask),
            Auto::Answer { asked, ok } => {
                // The question answered: none open; its Cancel asks no more in a hidden battle
                // (a shown battle's seat keeps its own, E24 M5 T6d).
                if let Some(kept) = self.kept(player) {
                    kept.open = None;
                    kept.may_ask &= ok || asked != Question::Retreat;
                }
                self.answered(player, asked, ok)
            }
        };
        match choice {
            None => Ok(AutoPlayed::Nothing),
            Some(Err(question)) => {
                if let Some(kept) = self.kept(player) {
                    kept.open = Some(question);
                }
                Ok(AutoPlayed::Asked(question))
            }
            Some(Ok(command)) => {
                let seq = seq.unwrap_or_else(|| {
                    self.seq += 1;
                    self.seq
                });
                self.auto_played(player, seq, command, told)
                    .map(AutoPlayed::Played)
            }
        }
    }
}

/// The commands Auto Combat tries in turn for its `choice` (E24 M5 T9b, design §5.42): the
/// choice; refused, Defend (the user's review, 2026-12-02: the original's Auto Combat has no
/// refused choice, and its place is never taken by a Retreat or a Surrender the human did not
/// answer for); then, *provisional* (none expected: the choices are checked), the player's other
/// legal battle commands but those two, in the engine's order, so that no turn waits on a
/// refusal. A computer colour's side in a human's battle the same ([`Local::sides`]: its
/// battle AI's choice, which may itself be a retreat or a surrender).
pub(crate) fn tried(choice: Command, legal: &[GameCommand]) -> Vec<Command> {
    let defend = Command::Defend {};
    let mut tried = vec![choice];
    for command in core::iter::once(defend).chain(legal.iter().filter_map(|c| match c {
        GameCommand::Battle { command } => Some(*command),
        _ => None,
    })) {
        let leaving = matches!(command, Command::Retreat {} | Command::Surrender {});
        if !leaving && !tried.contains(&command) {
            tried.push(command);
        }
    }
    tried
}
