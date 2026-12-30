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
//!   computers' turns and the battle sides no human plays, since E24 L2 by the engine's computer
//!   player, off the loop while a computer's turn runs, [`table`], [`away`]; a server takes its
//!   own before it answers), its clock ([`Host::elapse`], [`Host::deadline`]).
//! - **G**, a seat's read the wire lacks (E24 M8 T3's list), named here with its stub until T3
//!   gives it a wire (a decision's view since T3a from the seat's `GameDecision`s, SRV-STUB-5
//!   lifted, `HotSeat::decision`; a hero's facts since T3c from its `GameFacts`, `MCL-STUB-100`
//!   lifted, `HotSeat::facts`; a hero's army since T3d from its `GameArmies`, `SRV-STUB-9`
//!   lifted, `HotSeat::army`; a hero's details since T3e1 from its `GameDetails`, `SRV-STUB-7`,
//!   `-8` lifted, so that a seat's view after its battle's end is its frames' alone; the screens'
//!   reads while an artifact is held on the cursor since E24 M6 T9 a query, `GameQuery::Held`,
//!   `MCL-STUB-106` lifted, `HotSeat::artifact_held`): none is left.
//! - **Auto Combat** ([`Host::auto`], E24 M5 T6d; over the wire since E24 M8 T6c, design-m8
//!   §8.39: `GameAuto`, `GameAutoAnswer`, `GameAsked`): the in-process host decides itself, as it
//!   plays a hidden battle's human sides (Quick Combat, GAM-BAT-017: [`Host::settle`]), a question
//!   there told the seats ([`Told::Asked`]).
//! - **S**, the hot seat's own (one screen for several humans, no counterpart over a server):
//!   [`Local`]'s own methods, outside the trait: the starts as drawn and Restart's setup
//!   ([`Local::drawn`], [`Local::restarted`]), Save's game ([`Local::saved`]), the game's replay
//!   ([`Local::replay`]) and, in a game with no window, a human's decision answered by its default
//!   ([`Local::answer_default`]).
//!
//! *Provisional* (T1b, agent decisions): the hot seat holds a [`Local`] and its seats' side calls
//! it through [`Host`] alone, the S reads through `Local`'s own methods; the host keeps each
//! player's legal commands as its frames told them (its own steps read them, as the seats' did
//! before T1b). Since E24 M8 T4a the second host: a server's connection
//! (`crate::remote::Remote`), the seats' side generic over both (`crate::hot_seat::Seats`).

use std::cell::RefCell;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameSetup};
use h3_map::RawMap;
use h3_map_view::engine::HostTurn;
use h3_protocol::map::game::manifest;
use h3_protocol::session::game::{
    Clock, CommandBounds, GameEntry, GameOptions, GameSession, Spectators,
};
use h3_protocol::wire::game::{
    Answer, BegunScreen, GameAnswer, GameCommand, GameManifest, GameQuery, GameReject, MapIdentity,
};
use h3_protocol::wire::{ServerMessage, WireU64};
use h3_sim::adventure::replay::{MapRef, PlayerChoices, Replay, ReplayHeader};

use crate::play::Game;

mod away;
mod table;

use away::Away;
pub use away::{Job, Threads};
#[cfg(test)]
pub(crate) use table::tried;
use table::{Party, Table};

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
/// minutes the turn timer's limit, none for [`UNLIMITED`]; no level-up time and no limit in a
/// battle (MCL-Q75 (b), the user at E24 M5 T6a: none; play's host holds the clock for every
/// battle, `crate::play`).
///
/// # Errors
/// A record past [`UNLIMITED`].
pub fn clock(duration: u8) -> Result<Clock, String> {
    let minutes = TURN_MINUTES
        .get(usize::from(duration))
        .ok_or_else(|| format!("the turn's duration {duration}: none (0 to {UNLIMITED})"))?;
    Ok(Clock {
        turn_ms: (*minutes > 0).then(|| u64::from(*minutes) * 60_000),
        begin_ms: None,
        screen_ms: None,
        level_up_ms: None,
        battle: None,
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
    /// told the engine's projection after it (`Told::Ended`, E24 M5 T6a to M8 T3d). With the number of
    /// the command it tells of (`GameOutbound::command`: the same command in every player's frames; 0
    /// for none, and over the wire, where a client holds one player's alone).
    Frame(PlayerId, ServerMessage, usize),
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
    /// What the in-process host shows of the computer's command whose frames follow (E24 L6,
    /// design-last §9.61): the hourglass's level and the heroes whose turn came before it, by the
    /// engine's ids; which of them a player sees is its seat's to say. No server tells it.
    Turn(HostTurn),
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

    /// The next step of `player`'s walk in progress (H; E24's last task, L7, GAM-SYS-004), its
    /// frames to `told`: the in-process host takes it when asked, as the player's screen has shown
    /// the one before; a server takes each on its own clock, so its connection gives what came
    /// since.
    ///
    /// # Errors
    /// The game takes no step (no walk of the player's is in progress); a frame does not read.
    fn step(&mut self, _player: PlayerId, told: &mut Vec<Told>) -> Result<(), String> {
        self.settle(told)
    }

    /// `player`'s stop of its walk in progress (W; L7, `Answer::Stop`) given, its frames to `told`:
    /// played at once in-process; to a server sent and not waited for, its answer among what comes
    /// (one that came after the walk's end refused, which changes nothing).
    ///
    /// # Errors
    /// A frame does not read.
    fn stop_walk(&mut self, player: PlayerId, told: &mut Vec<Told>) -> Result<(), String> {
        let stop = GameCommand::Answer {
            answer: Answer::Stop {},
        };
        self.play(player, None, stop, told).map(|_| ())
    }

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

    /// What the game is made of (W; `GameJoined`'s manifest): a record's header's.
    fn manifest(&self) -> &GameManifest;

    /// The game's id (W; `GameJoined`'s game, E24 M8 T4c): a record's header's; the in-process
    /// host's [`GAME`].
    fn game(&self) -> u32;

    /// The host's own steps after a seat's call (H), their frames to `told`: in-process a
    /// the battle sides no human plays and the computers' turns, until a human is to move, or what
    /// their thread told since (E24 L2, [`away`]). A server takes its own before it answers: a
    /// connection's gives what came since.
    ///
    /// # Errors
    /// A battle side's commands are all refused or it still acts after many; a computer may act but
    /// neither answer nor end its turn; a frame does not read.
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

    /// The seat's screen has begun what a timer of the host's waits for (H; E24 M8, design-m8
    /// §8.68): a server is told it (`ClientMessage::ScreenBegun`), again at a re-join; nothing for
    /// a host whose clock waits for no screen.
    fn begin(&mut self, _screen: BegunScreen) {}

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

/// The game hosted in-process (E24 M5 T3a; the host side since E24 M8 T1b): `h3-protocol`'s
/// whole-game session holding every human's seat at once, the numbers of its own commands, the
/// engine's computer player for the colours and the sides no human plays (E24 L2), the clock read in.
pub struct Local<'r> {
    /// The game and what the host keeps of it; none while the computers' thread has it.
    table: Option<Box<Table<'r>>>,
    /// The computers' thread at work.
    away: Option<Away<'r>>,
    /// What starts one (play's); none: the computers' turns are played in the call.
    threads: Option<Threads<'r>>,
    /// The queries asked while the table was away, answered once it is back ([`Host::answers`]).
    asked: RefCell<Vec<(PlayerId, GameQuery)>>,
    rules: &'r GameRuleset,
    /// What the game is made of.
    manifest: GameManifest,
    /// The map file as the game's replay names it (E24 M5 T7a, [`Local::replay`]): its name, its
    /// bytes' hash, the import's version.
    map: MapRef,
    /// The map file as read (E24 M8 T2b3b2: the host's; its pictures and since E24 M8 T3b its
    /// texts given to the session, `MCL-STUB-28` lifted; its edition the hero screen's).
    raw: RawMap,
}

/// Why a read of the game waits: its table is on the computers' thread.
const AWAY: &str = "the computers' turns run: the game is on their thread";

impl std::fmt::Debug for Local<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Local")
            .field("away", &self.away.is_some())
            .finish_non_exhaustive()
    }
}

impl<'r> Local<'r> {
    /// `game` started under `rules` (`GameSession::start`: every seat the host's, the whole game
    /// one record, the turn's duration its clock), the map named by its bytes' hash and its
    /// pictures told to the views as they discover it (E24 M8 T2b3a, [`map_pictures`]); its frames
    /// to `told`. A loaded game (E27 M5 T1a, decision 82: [`Game::played`] not empty) is restored
    /// instead (`GameSession::restore`: the game built as `start` builds it, its commands re-run
    /// through the engine, each as its actor's, every player told the game afresh as it stood at
    /// each player's last turn's end and what the commands since told it, its record beginning
    /// there: E24 L8, `GameSession::restored_told`; its computers' memories its save's, E24 L2).
    /// *Provisional* (E24 M5 T1a, an agent decision): a timed game's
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
        let mut pictures = map_pictures(&raw).map_err(|e| failed(&e))?;
        // The map's header for the scenario information, as a server's (E24 L8b).
        let entry = h3_battle_client::maps::entry(name.to_owned(), &raw, rules);
        pictures.summary = Some(crate::setup::summary(&entry));
        let pictures = Arc::new(pictures);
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
            .map_err(|e| failed(&format_args!("the map's pictures: {e}")))?
            .unwatched(&table::unwatched(game.computers.by, &players));
        let session = if game.played.is_empty() {
            prepared.launch(&mut out)
        } else {
            let entries: Vec<GameEntry> = (game.played.iter().cloned())
                .map(|(actor, command)| GameEntry::Command(actor, command))
                .collect();
            (prepared.restored_told(&entries, &mut out))
                .map_err(|e| failed(&format_args!("the loaded game does not restore: {e:?}")))?
        };
        let mut table = Table::new((session, seed), rules, players, &game.computers);
        table.tell(out, told)?;
        Ok(Self {
            manifest: table.session.manifest().clone(),
            table: Some(Box::new(table)),
            away: None,
            threads: None,
            asked: RefCell::new(Vec::new()),
            rules,
            map,
            raw,
        })
    }

    /// The computers' turns on threads `threads` starts from now on (play's; without, each is
    /// played in the call that begins it: a script's, a headless run's).
    pub fn threaded(&mut self, threads: Threads<'r>) {
        self.threads = Some(threads);
    }

    /// Whether the computers' thread has the game.
    #[must_use]
    pub const fn away(&self) -> bool {
        self.away.is_some()
    }

    /// The table, had back from the computers' thread first if it is there ([`Away::back`]: they go on
    /// at the next [`Host::settle`]); what they told to `told`.
    ///
    /// # Errors
    /// The computers' run's.
    pub fn here(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        let Some(away) = self.away.take() else {
            return Ok(());
        };
        let (table, ran) = away.back(told)?;
        self.table = Some(table);
        ran
    }

    /// The table, here ([`Local::here`]).
    ///
    /// # Errors
    /// [`Local::here`]'s; it was lost with its thread.
    fn table(&mut self, told: &mut Vec<Told>) -> Result<&mut Table<'r>, String> {
        self.here(told)?;
        self.table.as_deref_mut().ok_or_else(|| AWAY.to_owned())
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
        (self.table.as_ref()).map_or_else(Vec::new, |table| {
            crate::play::drawn(&game.setup, table.session.state())
        })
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
    /// plays on from here, its computers with their memories as they stand (E24 L2).
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's); the computers'
    /// thread has it ([`Local::here`] first).
    pub fn saved(&self, game: &Game) -> Result<Game, String> {
        let table = self.table.as_ref().ok_or(AWAY)?;
        let played =
            (table.session.journal().commands.clone()).ok_or("the session keeps no commands")?;
        Ok(Game {
            played,
            computers: table.computers(),
            ..game.clone()
        })
    }

    /// The game so far as an adventure replay (H: E24 M5 T7a, design §5.38): the session's
    /// journal, every command it accepted with its actor (the humans', the computers',
    /// the unowned battle side's and the clock's system commands), over the map file, the seed,
    /// the difficulty and the players' choices `game` began with (the game this host started),
    /// its day and state hash now. `h3 adventure verify` checks it
    /// (`h3_files::adventure::replay_to_toml` writes it) and `h3-server record` gives each
    /// player's record from it.
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's); the computers'
    /// thread has it ([`Local::here`] first).
    pub fn replay(&self, game: &Game) -> Result<Replay, String> {
        let session = &self.table.as_ref().ok_or(AWAY)?.session;
        let journal = session.journal();
        let commands = journal
            .commands
            .clone()
            .ok_or("the session keeps no commands")?;
        let state = session.state();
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
    /// The game as it stands, for Save ([`crate::dialogs::Standing`]).
    ///
    /// # Errors
    /// [`Local::replay`]'s.
    pub fn standing(&self, game: &Game) -> Result<crate::dialogs::Standing, String> {
        let state = self.table.as_ref().ok_or(AWAY)?.session.state().clone();
        Ok(crate::dialogs::Standing {
            replay: self.replay(game)?,
            state,
        })
    }

    /// `player`'s first open decision answered with the engine's default ([`Table::answer_default`]).
    ///
    /// # Errors
    /// The game rejects it; a frame does not read.
    pub fn answer_default(
        &mut self,
        player: PlayerId,
        told: &mut Vec<Told>,
    ) -> Result<bool, String> {
        self.table(told)?.answer_default(player, told)
    }

    /// The table (the tests' measure of the seats' views and their hand in it).
    #[cfg(test)]
    pub(crate) fn state(&self) -> &h3_game::GameState {
        self.table.as_ref().unwrap().state()
    }

    /// What the engine shows `player` now (E24, the soak); none while the computers' thread has
    /// the table.
    pub(crate) fn observed(
        &self,
        player: PlayerId,
        rules: &GameRuleset,
    ) -> Option<h3_protocol::wire::game::GameObservation> {
        let state = self.table.as_ref()?.state();
        let viewer = h3_game::Viewer::Player(player);
        Some(h3_protocol::map::game::observe(state, rules, viewer))
    }

    /// The tests' yes of a hidden battle's retreat test ([`Table::yes`]).
    #[cfg(test)]
    pub(crate) fn says_yes(&mut self, asked: fn(PlayerId) -> bool) {
        self.table.as_mut().unwrap().yes = asked;
    }

    /// [`Table::side_played`], for the tests.
    #[cfg(test)]
    pub(crate) fn side_played(
        &mut self,
        player: PlayerId,
        choice: h3_protocol::wire::Command,
        told: &mut Vec<Told>,
    ) -> Result<bool, String> {
        self.table(told)?.side_played(player, choice, told)
    }

    /// [`Table::auto_played`], for the tests.
    #[cfg(test)]
    pub(crate) fn auto_played(
        &mut self,
        player: PlayerId,
        seq: u32,
        command: h3_protocol::wire::Command,
        told: &mut Vec<Told>,
    ) -> Result<Vec<GameReject>, String> {
        self.table(told)?.auto_played(player, seq, command, told)
    }

    /// `player`'s record as the session keeps it (`GameSession::record`: the tests' measure of
    /// the seat's record from its frames).
    #[cfg(test)]
    pub(crate) fn session_record(&self, player: PlayerId) -> Option<String> {
        self.table.as_ref()?.session.record(player)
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
        self.table(told)?.play(player, seq, command, told)
    }

    fn step(&mut self, player: PlayerId, told: &mut Vec<Told>) -> Result<(), String> {
        self.table(told)?.step_walk(player, told)
    }

    fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer> {
        self.table.as_ref()?.session.query(player, query).ok()
    }

    // Asked while the computers think (E24 L2): answered once the game is back.
    fn send(
        &self,
        player: PlayerId,
        query: GameQuery,
    ) -> Result<Option<Option<GameAnswer>>, String> {
        if self.away.is_some() {
            self.asked.borrow_mut().push((player, query));
            return Ok(None);
        }
        Ok(Some(self.query(player, query)))
    }

    fn answers(&self) -> Vec<(GameQuery, Option<GameAnswer>)> {
        if self.away.is_some() {
            return Vec::new();
        }
        let asked = self.asked.take();
        (asked.into_iter())
            .map(|(player, query)| (query.clone(), self.query(player, query)))
            .collect()
    }

    fn manifest(&self) -> &GameManifest {
        &self.manifest
    }

    fn game(&self) -> u32 {
        GAME
    }

    fn settle(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        if let Some(away) = &self.away {
            let Some((table, ran)) = away.take(told)? else {
                return Ok(());
            };
            (self.table, self.away) = (Some(table), None);
            ran?;
        }
        let threaded = self.threads.is_some();
        let table = self.table.as_mut().ok_or(AWAY)?;
        table.run(&|table| threaded && table.thinks(), &mut |more| {
            told.extend(more);
        })?;
        if let Some(threads) = &self.threads
            && let Some(table) = self.table.take_if(|table| table.thinks())
        {
            self.away = Some(Away::send(table, threads));
        }
        Ok(())
    }

    fn elapse(&mut self, now: u64, told: &mut Vec<Told>) -> Result<(), String> {
        // No clock runs in a computer's turn (play holds it: `crate::play`).
        match &mut self.table {
            Some(table) => table.elapse(now, told),
            None => Ok(()),
        }
    }

    fn deadline(&self) -> Option<u64> {
        self.table.as_ref()?.session.deadline()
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

    fn auto(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        self.table(told)?.auto(player, seq, auto, told)
    }
}
