//! The whole game's session (E16 M5 T5a; SRV-Q25; ADR-0018 points 6 and 7 for the whole game):
//! one hosted game, its players as seats and viewers, the authoritative loop over
//! `h3_game::apply`, sans I/O. In-process the host passes in each player's command with the
//! player it vouches for ([`GameSession::play`]) and the system actor's ([`GameSession::system`]),
//! and delivers the frames that come out ([`GameOutbound`]); over the network it passes in what
//! each connection sends ([`GameSession::handle`]) and sends the frames for connections
//! ([`Outbound`]). The session never sees a socket, a clock or a file.
//!
//! - **Seats** (E16 M5 T8a). Every player of the map is a seat. In-process the host holds them
//!   all at once and plays them (a replay's commands, a test's: [`GameSession::start`]). Hosted
//!   for connections ([`GameSession::new`]), a seat is taken as a battle's is (`GameJoin`): with
//!   the token the host drew, or as the account a logged-in connection is
//!   ([`GameSession::logged_in`]; the battle's rules, `super::refusal`); taken without a token
//!   only the first time, re-taken after a disconnect with its token or by its account, a re-take
//!   replacing a connection that still holds it. The game starts when every seat is held at
//!   once (a human's: a colour the setup builds as the computer's has no seat, E24 M8 T4b, and
//!   is played by the host's computer player as a handed-over one); until then a command is
//!   rejected `NotStarted`. A joining seat gets `GameJoined`, its
//!   `GameSnapshot` of the game as it stands and, once the game started, its `GameTurn` if it may
//!   act; a seat's record goes on while no connection holds it (its frames are recorded, not
//!   sent). A command is applied with the seat's player, never with anything the client wrote
//!   (ADR-0018 point 6): the wire's commands name no player; one from a connection without a seat
//!   is rejected `NotSeated`, numbered 0. Turn timers and the level-up hold's timer are part
//!   2b's (the epic), computer players on the map E13's; the unowned battle sides are the host's
//!   computer's (below).
//! - **Numbers** (E16 M5 T8b; ADR-0018 point 7). A seat's client numbers its commands
//!   (`GameCommand`'s `seq`), and its accepted commands take strictly increasing numbers, gaps
//!   allowed. A number at or below the seat's last taken one is a resend (after a reconnect, also
//!   after a restart): nothing is applied, and it is answered `GameAccepted` as the first time
//!   (numbered on, with the first echo) while the seat keeps that answer (its last
//!   [`KEPT_ANSWERS`]), else `GameRejected { Stale }`. A rejected command changes nothing and is
//!   not journaled, so its number is not taken: sent again above the last, it is judged afresh,
//!   before and after a restart alike. The numbers are journaled with the commands
//!   ([`GameEntry::Numbered`]), so a restore keeps them; a join tells the seat its last
//!   (`GameJoined`'s `last`). The in-process host's commands ([`GameSession::play`]) are not
//!   numbered: it vouches for them.
//! - **Nobody there** (E24 M8, v168; design-m8 §8.63). While no connection holds a seat no time
//!   counts ([`GameSession::elapse`]'s timers stand): what a player's timer or a seat's grace would do is
//!   done only for somebody who waits for it, so no colour is ever the computer's for want of a
//!   player in a game nobody is in. A host stops such a game after a while: a save of it goes on
//!   later ([`GameSession::loaded`]), or, where it keeps none, it is over
//!   ([`GameSession::forsaken`]). Until v168 it paused, as a battle does: a journal's `Paused` and
//!   `Resumed` still read ([`GameSession::paused`]); a seat's `Pause` is a battle's alone.
//! - **The system actor** (`h3_game::Actor::System`, E08 T20b2): its commands come from the host
//!   ([`GameSession::system`]; its legal ones [`GameSession::system_legal`]): an unowned battle
//!   side's, a wandering monster's. No player is told its acceptance or its rejection; its events
//!   are told as every command's. In a game of connections the host's computer plays them (E16
//!   M5 T10, [`GameSession::computer`]): whenever an unowned side is to act in the running game
//!   (after a seat's accepted command, at a join, when the computer is
//!   handed over), as a battle's bot plays its seat; each command is journaled as the system
//!   actor's, so a restore re-runs it and asks no computer (a policy's new version voids no
//!   game).
//! - **Viewers.** Each player is a viewer with its own message numbers `n`; everything it gets is
//!   projected for it by construction ([`crate::map::game`]). When the game starts it gets its
//!   `GameSnapshot`. After every accepted command: the player that sent it `GameAccepted`
//!   (echoed), then every viewer `GameEvents` with the command's events as it may see them (also
//!   an empty list, so that what a viewer receives does not depend on what it may not see), its
//!   battle's last `Snapshot`, as its side saw it when the command ended it (E16 M5 T5c: the
//!   session's sink keeps each owner's last view, `h3_game::Sink::battle_ended`; SRV-Q27 (1);
//!   none when the same events open another battle for it, whose opening `Snapshot` a reader
//!   could not tell from it), its `GameReveal` when the command explored tiles for it (E16 M5 T5c, SRV-Q26 (a): the session
//!   keeps each viewer's explored grid as it was last told it and asks `h3_game::reveal` when the
//!   grid changed, T7b) and a battle's own `Snapshot` when one opens for it (SRV-Q27 (1): its
//!   events are then the battle client's, inside `GameEvents`; E16 M5 T12: a battle the viewer
//!   does not hold yet, known by its heroes and tile, so that one queued behind its open battle
//!   resends nothing), a fresh `GameSnapshot` when its
//!   record needs one (below), then every player that may act its `GameTurn`. A rejected command changes nothing and is told to its player alone
//!   (`GameRejected`).
//! - **Spectators** (E16 M5 T22a; SRV-Q36, ADR-0018 point 7 as amended). A connection that
//!   watches a game of connections (`GameWatch`), up to the game's limit
//!   ([`Spectators::limit`]), is shown every player's view: at its watch's start each player's
//!   `GameSnapshot`, `GameClock` and `GameTurn` as a re-taken seat would get them, then every
//!   frame any player is sent, each as a `GameWatched` naming the player, numbered in the
//!   spectator's own sequence, the player's message inside it as the player's seat got it. What
//!   a player is sent does not depend on whether anyone watches; a spectator sends no command
//!   (`NotSeated`), takes no seat, has no record of its own (its `FetchRecord` is `NotSeated`,
//!   provisional) and is not journaled: after a disconnect or a restart it watches
//!   again, numbered afresh. Whether the game takes spectators is its creator's
//!   ([`Spectators::open`], closed by default); the host changes it with `SetSpectators` until
//!   the start, when it is journaled ([`GameEntry::Watchable`]); closing it ends every watch
//!   (`Goodbye { SpectatorsClosed }`). No whole game is ranked yet; a ranked one will take none.
//! - **The journal** (E16 M5 T5b). The accepted commands with their actors and a state hash every
//!   `checkpoint_every` commands: the adventure replay in progress ([`GameJournal`]; its header,
//!   map and difficulty are the host's; a game of connections' without its commands, which its
//!   host's file holds, E16 M5 T23b). What a restart must redo comes out as [`GameEntry`]s,
//!   which the host drains after every call ([`GameSession::drain_entries`]) and makes durable
//!   before it delivers that call's frames. [`GameSession::restore`] re-runs them: the same game,
//!   every player then told it afresh as at the start (its numbers and record begin again: they
//!   are not journaled; a rejection changes nothing and is not journaled either). A game of
//!   connections journals its seats too (E16 M5 T8b: which seat was taken, by which account, the
//!   start), and [`GameSession::reopen`] restores it with the seats taken, none
//!   held, as a battle's restore does.
//! - **Records** (E16 M5 T5b, record format v4). Each player's record is the log of every
//!   numbered message it was sent, within the host's bound ([`GameOptions::record_bytes`]): the
//!   oldest lines go first, but only up to a `GameSnapshot`, which the rest folds onto (T7a1).
//!   Once a player was sent more than half the bound since its last snapshot it gets a fresh one
//!   after a command's messages (before its turn) or after its own rejection (T7b), inside a
//!   battle too (T12: the snapshot holds the battle's view, as a join's mid-battle), so a record
//!   holds about one to two such stretches; only one command's messages may take it beyond its
//!   bound. [`GameSession::record`] gives it with
//!   its header line ([`GameRecordHeader`]: the game's manifest and the player), as a record file
//!   holds it; a seat downloads its player's with `FetchRecord` (E16 M5 T9b: answered `Record`,
//!   which takes no number, as a battle's).
//! - **Queries** (E16 M5 T11). A seat asks the server's rules for its player (`GameQuery`,
//!   [`GameSession::query`] in-process): its hero's moves, which `GameTurn` leaves out as
//!   `h3_game::legal_commands` does (`h3_game::legal_moves`, a path tree on the wire), its town's
//!   hall, its battle's targets (the battle's `Query`, as `GameQuery::Battle`). The answer
//!   (`GameAnswer`) carries the number of the player's last message and takes none: it is not
//!   recorded, as `Record`. A query before the start is rejected `NotStarted`, as a command.
//! - **The start's events** (E16 M5 T11, as a battle's start's, CLT-Q20; whole since E09 T92a,
//!   MCL-Q311 (a)). When the game starts (in-process at [`GameSession::start`], for connections at
//!   the join that holds the last seat), what the first group's day-1 turn start told inside the
//!   build (`h3_game::GameState::start_events`: its timed and town events with their changes,
//!   builds and views) goes to every viewer as it may see it, as a later turn start's, in one
//!   `GameStartEvents` (v143) after its `GameSnapshot`, which already shows what they made (told,
//!   not folded), before the turns, to a viewer that may see any; a restore and a re-taken seat
//!   never.
//! - **The clock** (E16 M5 T16; SRV-Q31, SRV-Q32; [`clock`]'s own text). The host passes in its
//!   clock ([`GameSession::elapse`], before every other call) and wakes the session at its next
//!   deadline ([`GameSession::deadline`]); the options say how it runs ([`GameOptions::clock`]):
//!   a turn's timer per player, the level-up's time while one holds the game, the chess clocks of
//!   a battle between two players' sides. When a timer runs out the system acts for its player,
//!   each step a journaled command of the system actor (`h3_game::SystemCommand`) told as every
//!   command's: a turn's end answers each open decision by its default, plays the player's battle
//!   side by the host's computer, then ends the turn; a level-up's answers it by its default; a
//!   chess clock's hands its side to the computer for the rest of the battle. Each player is told
//!   what it may see of the clock (`GameClock`) whenever that changes otherwise than by counting
//!   down, after a command's other messages and before the turns, and after a snapshot that
//!   leaves something to tell; the time counted is journaled ([`GameEntry::Elapsed`]). A turn's
//!   timer waits, where the host says so ([`Clock::begin_ms`]), for the seat's `TurnBegun`, an
//!   entry too ([`GameEntry::Begun`]; E24 M8 T10); every other timer for its `ScreenBegun`
//!   ([`Clock::screen_ms`]; v170).
//! - **The bounds** (E16 M5 T18; [`bounds`]' own text). The host bounds a player's commands
//!   ([`GameOptions::commands`]): its map commands in its running turn, past which they are
//!   rejected `TurnLimit` (ending the turn, answering a decision and fighting a battle never
//!   are), and its commands in one battle, past which the computer plays its side for the rest of
//!   the battle as a timed-out one's (the system's journaled steps) and its own are rejected
//!   `BattleLimit`. `GameTurn` leaves out what a bound refuses.
//! - **The end** (E16 M7 T2; GAM-END-007). Once the engine ends the game (`GameOver`, inside the
//!   events of the command that ended it) every command is refused (`GameOver`, the engine's),
//!   its timers stop and the system acts no more, and the lobby lists it
//!   `Phase::Over` ([`GameSession::over`]). Its host then verifies the game against its journal
//!   and publishes its replay ([`GameSession::publish_replay`]) or withholds it
//!   ([`GameSession::withhold_replay`]) before it sends that command's frames; a seat downloads
//!   it with `FetchReplay` (answered `Replay`, which takes no number, as `Record`; `NotOver`
//!   before the end, `Unverified` if withheld). The seats and spectators stay until they leave,
//!   as a battle's.
//! - **The leaving seat** (E16 M7 T3; SRV-Q39 (a)). A seat's `Resign` hands its own player to
//!   the computer (the system's `HandOver`, journaled and told as a command), then closes its
//!   connection (`Goodbye { HandedOver }`). With a grace ([`GameSession::hand_over_after`]) a
//!   seat away that long in one stretch while another seat is held is handed over by the host,
//!   its level-up's hold too; the stretch counts on the host's clock and is journaled (`Absent`,
//!   `Back` when the seat is taken again), so a restore keeps it. A handed-over player's seat is
//!   refused `HandedOver` to its own claim, gets no `GameTurn`, and the host's computer plays it
//!   (`computer_plays`): its battle sides (but the battle it defends as it is handed over, which
//!   ends as its retreat: E24 M8 T10, GAM-END-010, the original's; one it attacks in is fought on),
//!   and since E31 T5d1 its turns and decisions by the
//!   original's computer player in the variant the host names (since E31 T6f2, AI-Q90: the
//!   offer's `Computer`, the fair `h3_game::computer::choose_fair` for `Fair`, the faithful
//!   `choose` for `AllSeeing`), each command journaled as the colour's player's (a restore re-runs
//!   it and asks no computer); without the host's computer
//!   its turns end at once and its decisions take their defaults. The computer player's memory
//!   is journaled ([`GameEntry::Memory`]) when a call that asked it ends with nothing due and
//!   at the host's stop, and a restore plays on from the last (ADR-0030 point 5); its
//!   stream is the host's secret, drawn afresh at each hosting as the battle computer's.
//! - **The seats' presence and the host's role** (E24 M8 T8b; [`presence`]'s own text). The held
//!   seats are told which other seats lost their connections, with what is left of their graces,
//!   and which came back (`SeatAway`, `SeatBack`), and whom the host's role passed on to
//!   (`GameHost`), whenever the host asks for it ([`GameSession::tell_presence`]): unnumbered and
//!   unrecorded. An ended game knows whether a seat that was away at its end did not come since
//!   ([`GameSession::awaited`]).
//! - **An artifact on the cursor in a trade** (E24 M6 T9; [`held`]'s own text): what the acting
//!   player's seat says it holds is told to the trade's other player (`TradeHeld`), whenever the
//!   host asks for it ([`GameSession::tell_held`]): unnumbered and unrecorded, nothing of the
//!   game's.
//! - **A walk in progress** (E24's last task, L7, v171; [`walking`]'s own text): a seat's `Walk` is
//!   stepped on the session's clock at the pace it names, each step told to who sees it as it is
//!   taken, until its last or its owner's `Stop`; a viewer that sees nothing of a step is sent
//!   nothing.
//! - **Auto Combat and the hidden battle** (E24 M8 T6c; [`auto`]'s own text). A seat's `GameAuto`
//!   has the host's computer decide its battle side as of a human's side ([`Bot::human`]), played
//!   as the seat's numbered command or asking Auto Combat's question (`GameAsked`), which
//!   `GameAutoAnswer` answers; a hidden battle's human sides (Quick Combat, GAM-BAT-017) are the
//!   computer's to play as their players' commands, its question holding the battle until the
//!   seat's answer; a human side's run-out is played without the question (MCL-Q111 (a')), an
//!   open question answered as its Cancel (MCL-Q110 (a)).
//! - **Saves** (E24 M8, v168; [`saving`]'s own text). A seat's `SaveGame` is its host's to make
//!   (`h3-server`: a mark in the game's journal); the session says whether the seat may
//!   ([`GameSession::may_save`]) and tells every seat that a named one was made (`GameSavedBy`).
//! - **Not here:** a battle's `Pause`, `ProposePause` and `AnswerPause` (v168; no whole game is
//!   ranked), ignored; its `Query` too (a whole game's is `GameQuery::Battle`).
//!
//! Provisional (E16 M5 T5a, T5b, T8a, T8b; the epic's review list): the names, the start as the
//! constructor, the message order, a `GameTurn` after every accepted command to every player that
//! may act, a system command told to nobody, a player outside the game told nothing; the entries,
//! a restore telling every player its snapshot and turn afresh, the record's header with the
//! game's id; a reveal as a message of its own after the events, a battle's last `Snapshot`
//! before it (T5c, the client lane's reader, 2026-11-12); the seats' messages of their own
//! (`GameJoin`, `GameCommand`, `GameJoined`), the session's rejections inside `GameReject`, a
//! battle's messages ignored here but its join and command (answered as a battle answers a whole
//! game's), the host's tokens drawn through a closure (T8a); the numbering rule, the answers kept,
//! a resend's answer numbered and recorded, `GameJoined`'s `last`, `reopen` with the host's tokens, a restored started game's snapshots and turns into
//! its records (T8b); the record's download answered as a battle's (T9b);
//! the computer handed over after the construction, playing at once, a rejected choice replaced
//! by the first legal command (T10); one query message for the game's queries, its answer
//! unnumbered and unrecorded, a query outside a running game rejected as a command, the start's
//! events only to a player that has any (T11); `GameClock` after the other messages and after a
//! snapshot, the system's steps in the order the module says, the computer's or else Defend for
//! a timed-out side in-process (T16); the bounds' rejections the session's own, checked before
//! the engine's (T18); `GameWatched` wrapping each player's frame, spliced, numbered in the
//! spectator's own sequence, a watch's start numbered as each player's last message, no record of
//! a spectator's (T22a).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureEventKind, Pos};
use h3_battle::{BattleSide, LegalCommands};
use h3_contracts::{HeroId, PlayerId};
use h3_game::computer::{Memory, Variant};
use h3_game::{
    Actor, BitGrid, FactsInputs, GameCommandError, GameRuleset, GameSetup, GameSetupError,
    GameState, NoopSink, OpenBattle, Sink, SystemCommand, Viewer as EngineViewer,
};
use h3_kernel::{Rng, StreamId};

use super::{
    Bot, ConnId, Outbound, Published, Record, game_unseated, goodbye, handed, refusal, refused,
    reply, unseated,
};

mod auto;
mod bounds;
mod chat;
mod clock;
mod held;
mod pictures;
mod presence;
mod saving;
mod texts;
mod walking;

use crate::RECORD_FORMAT_VERSION;
use crate::codec;
use crate::map;
use crate::wire::game::{
    AdventureCommand, AdventureEvent, BegunScreen, Decision, FactsTold, GameAnswer, GameClock,
    GameCommand, GameEvent, GameManifest, GameObservation, GameQuery, GameRecordHeader, GameReject,
    HeroFacts, QuestLogEntry, facts_changed,
};
use crate::wire::{ClientMessage, GoodbyeReason, Observation, Phase, Refusal, ServerMessage};
pub use bounds::CommandBounds;
pub use clock::{Allowance, Began, Clock, ELAPSED_EVERY_MS};
use pictures::Painter;
pub use pictures::{MapPictures, PicturesError};
pub use texts::{MESSAGE_TEXT_BYTES, MapTexts, ObjectText, TEXT_BYTES, TextKind, cut_text};
pub use walking::{STEP_MS, STEP_MS_LEAST, STEP_MS_MOST};

/// A frame for a player: the host delivers it to the player's client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOutbound {
    /// The player.
    pub to: PlayerId,
    /// The frame's text: one message.
    pub frame: String,
    /// The accepted command it tells of, by its number among the game's
    /// ([`GameJournal::accepted`]): the same in every player's frames, whoever is told of it (a player
    /// who sees nothing of a walk's step is told none: a count of one player's messages names no
    /// command of another's). 0 for a frame that tells what no command did: the game's snapshot, its
    /// start's events, an acceptance, a turn. The host's alone: no player is told it.
    pub command: usize,
}

/// How the host hosts a game (E16 M5 T5b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameOptions {
    /// The game's id, as its records name it.
    pub game: u32,
    /// A state hash after every this many accepted commands (0: none), as an adventure replay's.
    pub checkpoint_every: u32,
    /// The most a player's record holds, in bytes of its lines (each with its line break): beyond
    /// it the oldest go up to a snapshot, the newest snapshot and what follows it stay; past half
    /// of it since its last snapshot a player gets a fresh one (E16 M5 T7a1). `usize::MAX`: the
    /// whole game, one snapshot.
    pub record_bytes: usize,
    /// How the game's clock runs (E16 M5 T16): [`Clock::UNLIMITED`] for none.
    pub clock: Clock,
    /// The bounds on a seat's commands (E16 M5 T18, [`bounds`]): [`CommandBounds::NONE`] for
    /// none.
    pub commands: CommandBounds,
    /// Whether and how many spectators may watch (E16 M5 T22a): [`Spectators::NONE`] for none.
    pub spectators: Spectators,
}

/// How a game takes spectators (E16 M5 T22a; SRV-Q36), who see every player's view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spectators {
    /// How many may watch at once (0: none).
    pub limit: usize,
    /// Whether the game takes them: its creator's choice, which the host (the creator's seat)
    /// may change until the game starts (`SetSpectators`). A restored game that started takes
    /// its journal's ([`GameEntry::Watchable`]).
    pub open: bool,
}

impl Spectators {
    /// None: the game takes no spectators.
    pub const NONE: Self = Self {
        limit: 0,
        open: false,
    };
}

/// The journal (E16 M5 T5b): the adventure replay in progress but for what the host names (the
/// header, the map, the difficulty: `h3_sim::adventure::replay::Replay`'s). Private to the host
/// until the game is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameJournal {
    /// The game's seed.
    pub seed: u64,
    /// The accepted commands in order, each with its actor: the in-process host's
    /// ([`GameSession::start`], [`GameSession::restore`]); none for a game of connections
    /// ([`GameSession::new`], [`GameSession::reopen`]; E16 M5 T23b, SRV-Q37), whose host's file
    /// of its entries holds them (56 B a command in memory, never read while the game runs).
    pub commands: Option<Vec<(Actor, h3_game::GameCommand)>>,
    /// How many commands were accepted (E16 M5 T23b): the checkpoints' cadence.
    pub accepted: usize,
    /// A state hash after every this many commands (0: none).
    pub checkpoint_every: u32,
    /// The state hashes after commands `k · checkpoint_every`, k = 1, 2, …
    pub checkpoints: Vec<u64>,
}

impl GameJournal {
    /// Appends an accepted command and, when one is due, the state's hash after it; both as
    /// entries to `entries` too, the command as `entry`.
    fn append(
        &mut self,
        (actor, command): (Actor, h3_game::GameCommand),
        entry: GameEntry,
        state: &GameState,
        entries: &mut Vec<GameEntry>,
    ) {
        entries.push(entry);
        if let Some(commands) = &mut self.commands {
            commands.push((actor, command));
        }
        self.accepted += 1;
        let every = usize::try_from(self.checkpoint_every).unwrap_or(usize::MAX);
        if self.accepted.checked_rem(every) == Some(0) {
            let hash = state.state_hash();
            self.checkpoints.push(hash);
            entries.push(GameEntry::Checkpoint(hash));
        }
    }
}

/// One entry of the journal the host keeps durable (E16 M5 T5b), in the order the session made
/// them: what a restart redoes ([`GameSession::restore`], [`GameSession::reopen`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEntry {
    /// The engine accepted the command from the actor, the host's: the in-process host's player's,
    /// the system actor's, or a handed-over colour's by the host's computer (E31 T5d1).
    Command(Actor, h3_game::GameCommand),
    /// The engine accepted the command a connection sent for the player's seat, numbered so by
    /// its client (E16 M5 T8b): a restore keeps the seat's last number and its kept answers.
    Numbered(PlayerId, u32, h3_game::GameCommand),
    /// The state's hash after the commands so far, every `checkpoint_every` commands.
    Checkpoint(u64),
    /// The player's seat was taken the first time and its token handed out (E16 M5 T8b): it is
    /// re-taken only with it. The first seat taken is the host's.
    Taken(PlayerId),
    /// The player's seat was taken the first time by a connection logged in as the account with
    /// this login name (E16 M5 T8b): it belongs to the account, which alone re-takes it.
    TakenBy(PlayerId, String),
    /// The game takes spectators (E16 M5 T22a): its setting as it started, journaled right
    /// before [`Self::Started`] when it is open (a game without it started closed).
    Watchable,
    /// Every seat was held at once: the game started (E16 M5 T8b).
    Started,
    /// The game paused (E16 M5 T8b): an older journal's, no host's since v168.
    Paused,
    /// A seat was taken in the paused game: it ran again (E16 M5 T8b): an older journal's.
    Resumed,
    /// The running timers counted this many milliseconds of the host's clock since the last
    /// such entry (E16 M5 T16): journaled before the next entry that may change what runs, at a
    /// timer's end and at the latest after [`ELAPSED_EVERY_MS`]; a restore counts it again.
    Elapsed(u64),
    /// The player's seat stayed away this many milliseconds more of its stretch without a
    /// connection (E16 M7 T3), journaled with [`Self::Elapsed`]: a restore keeps the stretch.
    Absent(PlayerId, u64),
    /// A connection took the player's seat again after a stretch away (E16 M7 T3): the stretch
    /// ends.
    Back(PlayerId),
    /// The player's seat said its screen has begun something (E24 M8 T10, v170): the player's turn,
    /// whose timer waits no longer ([`Clock::begin_ms`]), or what another timer waits for
    /// ([`Clock::screen_ms`]).
    Begun(PlayerId, Began),
    /// The memory of the player's computer as it stood, in its canonical encoding
    /// (`h3_game::computer::Memory::encode`; E31 T5d1, ADR-0030 point 5): kept after the system's
    /// steps of a host's call that asked the colour's computer player and left none due (its
    /// turn's end, its answers) and at the host's stop ([`GameSession::flush_time`]).
    /// A restore takes the last one as the colour's memory; one that does not decode (another
    /// encoding version: a policy's new version) as a fresh memory, so that it voids no game.
    Memory(PlayerId, Vec<u8>),
    /// The game goes on here from a save of another (E24 M8, v168; [`GameSession::loaded`]): every
    /// timer from its start, every seat no one's yet, and it starts again once its humans' seats are
    /// held ([`Self::Started`]).
    Loaded,
}

/// Whether `command` ends a turn, a player's word or the system's.
fn ends_turn(command: &h3_game::GameCommand) -> bool {
    use h3_game::GameCommand::{EndTurn, System};
    matches!(command, EndTurn | System(SystemCommand::EndTurn { .. }))
}

/// Where the last round of `entries` in a game of `players` begins (E24 L8): the last turn's end
/// of the player whose turn runs, or of the one that ended its last the longest ago; the game's
/// start before each had one.
fn last_round(entries: &[GameEntry], players: usize) -> usize {
    // A seat's own command is never the system's.
    let ends = |entry: &GameEntry| match entry {
        GameEntry::Command(_, command) => ends_turn(command),
        GameEntry::Numbered(_, _, command) => *command == h3_game::GameCommand::EndTurn,
        _ => false,
    };
    let places = entries.iter().enumerate().rev();
    let first =
        (places.filter(|(_, entry)| ends(entry)).map(|(at, _)| at)).nth(players.saturating_sub(1));
    let started = entries.iter().position(|e| *e == GameEntry::Started);
    first.unwrap_or_else(|| started.map_or(0, |at| at + 1))
}

/// Why a journal does not restore its game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameRestoreError {
    /// The setup starts no game.
    Setup(GameSetupError),
    /// The engine rejected the command of entry `at`.
    Rejected {
        /// The entry's index.
        at: usize,
        /// Why.
        error: GameCommandError,
    },
    /// From entry `at` on, the journal is not what its re-run makes: a checkpoint's hash differs,
    /// or a checkpoint is extra, out of place, or missing before the journal's end.
    Diverged {
        /// The entry's index.
        at: usize,
    },
    /// The host's pictures are not of the game's map (E24 M8 T2b2, [`GameSession::pictured`]).
    Pictures(PicturesError),
}

/// What a command told (E16 M5 T5c): its events and, for each battle it ended, each owner's last
/// view of it, as its side saw it as it ended.
struct Told<'r> {
    rules: &'r GameRuleset,
    events: Vec<h3_game::GameEvent>,
    ended: Vec<(PlayerId, BattleKey, Observation)>,
    /// The player whose walk's next step the host took (L7): one that sees nothing of it is told
    /// nothing.
    walker: Option<PlayerId>,
}

impl<'r> Told<'r> {
    /// Nothing told yet of `command`.
    const fn of(rules: &'r GameRuleset, command: &h3_game::GameCommand) -> Self {
        Self {
            rules,
            events: Vec::new(),
            ended: Vec::new(),
            walker: stepped(command),
        }
    }
}

/// The player whose walk's next step `command` is, the host's (GAM-SYS-004).
const fn stepped(command: &h3_game::GameCommand) -> Option<PlayerId> {
    match command {
        h3_game::GameCommand::System(SystemCommand::Step { player }) => Some(*player),
        _ => None,
    }
}

impl Sink for Told<'_> {
    fn emit(&mut self, event: h3_game::GameEvent) {
        self.events.push(event);
    }

    fn battle_ended(&mut self, battle: &OpenBattle) {
        let owned = BattleSide::BOTH.into_iter().zip(battle.owners());
        for (side, owner) in owned.filter_map(|(side, owner)| owner.map(|o| (side, o))) {
            let last = map::observe(battle.state(), self.rules.battle(), side);
            self.ended
                .push((owner, BattleKey::of((battle, side)), last));
        }
    }
}

/// One viewer of the game: a player.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Viewer {
    /// The number of the last message sent.
    n: u32,
    /// The battle its view holds: the one whose snapshot it was sent, its end not told since
    /// (E16 M5 T12: by its identity, not whether one is open).
    battle: Option<BattleKey>,
    /// The latest numbered messages sent (E16 M5 T5b).
    record: Record,
    /// Its explored tiles as it was last told them (E16 M5 T5c): the grid `h3_game::reveal`
    /// compares with; none before the game is opened.
    explored: Option<BitGrid>,
    /// The bytes of the lines its record got since its last snapshot (E16 M5 T7a1).
    since: usize,
    /// Its clock as it was last told it, with the host's clock then (E16 M5 T16; none before
    /// its first reading).
    clock: (GameClock, Option<u64>),
    /// What it was told of the map's pictures (E24 M8 T2b2).
    told: pictures::Told,
    /// Its open decision as it was last told it, by its snapshot or a `GameDecision` (E24 M8
    /// T3a): the view [`map::game::decision`] compares with after a command.
    decision: Option<Decision>,
    /// Its own heroes' facts as it was last told them, by hero, by its snapshot or a `GameFacts`
    /// (E24 M8 T3c), with what they were made of: after a command they are derived again
    /// ([`map::game::facts_from`]) only when these changed; its heroes' armies as it was last told
    /// them are these' (E24 M8 T3d: [`map::game::armies_changed`], `GameArmies`), and so are their
    /// details (E24 M8 T3e1: [`map::game::details_changed`], `GameDetails`).
    facts: (FactsInputs, Vec<(u16, HeroFacts)>),
    /// Its open meeting's ally's hero's facts as it was last told them, by its snapshot or a
    /// `GameFacts` (E24 M6 T4b3a, GAM-TEM-003: [`map::game::met_facts`]); none without such a
    /// meeting, whose close ends them in the viewer's fold too.
    met: Option<(u16, HeroFacts)>,
    /// Its quest log as it was last told it, by its snapshot or a `GameQuests` (E12 T17, v136;
    /// ADV-QST-011): the log [`map::game::quests`] compares with after a command.
    quests: Vec<QuestLogEntry>,
    /// Nobody watches it ([`GameSession::unwatched`], E24 L2): told and recorded nothing.
    unwatched: bool,
    /// What its connection was told of the other seats' (E24 M8 T8b).
    presence: presence::Presence,
    /// Its heroes' ways as it asked for them, by hero, at its last message's number then (E24 M8,
    /// v172; [`GameSession::ask`]).
    ways: (u32, BTreeMap<u16, GameAnswer>),
    /// Who saved the game under a name and it was not told yet (E24 M8, v172; [`saving`]).
    saved: BTreeSet<PlayerId>,
    /// What it holds on its cursor in its open trade, and what it was told the other holds (E24 M6
    /// T9).
    holds: held::Holds,
}

/// The step `event` tells (E24 L6): its hero, the tile stepped onto and the points left.
fn step_told(event: &h3_game::GameEvent) -> Option<(HeroId, Pos, u32)> {
    match event {
        h3_game::GameEvent::Adventure(h3_adventure::AdventureEvent {
            kind:
                AdventureEventKind::HeroStepped {
                    hero,
                    to: Some(to),
                    points: Some(points),
                    ..
                },
            ..
        }) => Some((*hero, *to, *points)),
        _ => None,
    }
}

impl Viewer {
    /// Sends the viewer `to` its next numbered message and records it.
    fn post(
        &mut self,
        to: PlayerId,
        message: impl FnOnce(u32) -> ServerMessage,
        out: &mut Vec<GameOutbound>,
    ) {
        if self.unwatched {
            return;
        }
        self.n = self.n.saturating_add(1);
        let message = message(self.n);
        let snapshot = matches!(message, ServerMessage::GameSnapshot { .. });
        let frame = codec::encode_text(&message);
        // A record begins with a snapshot, which the rest folds onto (E16 M5 T7a1).
        self.since = if snapshot {
            0
        } else {
            self.since.saturating_add(frame.len() + 1)
        };
        self.record.push(frame.clone(), snapshot);
        out.push(GameOutbound {
            to,
            frame,
            command: 0,
        });
    }

    /// Past half its record's bound since its last snapshot, the viewer `to` gets a fresh one of
    /// `state` (E16 M5 T7a1), where its record may be cut; inside a battle too (E16 M5 T12): the
    /// snapshot holds the battle's view (`GameObservation::battle`), as a join's mid-battle does,
    /// so that a player's own rejections there stay within its bound.
    /// Whether it sent one.
    fn refresh(
        &mut self,
        to: PlayerId,
        (state, rules, painter): (&GameState, &GameRuleset, Option<&Painter>),
        out: &mut Vec<GameOutbound>,
    ) -> bool {
        let due = self.since > self.record.limit() / 2;
        if due {
            let mut observation = map::game::observe(state, rules, EngineViewer::Player(to));
            if let Some(painter) = painter {
                painter.snapshot(&mut self.told, &mut observation.adventure);
                painter.texts.decision(&mut observation.decision);
            }
            self.decision.clone_from(&observation.decision);
            self.quests.clone_from(&observation.quests);
            self.met = map::game::met_facts(state, rules, EngineViewer::Player(to));
            self.facts = (
                FactsInputs::of(state, rules, to),
                own_facts(&observation, self.met.as_ref()),
            );
            self.post(to, |n| ServerMessage::GameSnapshot { n, observation }, out);
        }
        due
    }

    /// Tells the viewer `to` its clock `now` (the host's clock `at`) if it is not what it was
    /// last told (E16 M5 T16): after a snapshot (`fresh`), unless there is nothing to tell.
    fn tell_clock(
        &mut self,
        to: PlayerId,
        (clock, at): (GameClock, Option<u64>),
        fresh: bool,
        out: &mut Vec<GameOutbound>,
    ) {
        if fresh {
            self.clock = (GameClock::default(), at);
        }
        let (told, then) = self.clock;
        let (then, now) = (then.unwrap_or_default(), at.unwrap_or_default());
        if !clock::same(&told, then, &clock, now) {
            self.post(to, |n| ServerMessage::GameClock { n, clock }, out);
            self.clock = (clock, at);
        }
    }
}

/// A spectator of a game hosted for connections (E16 M5 T22a; SRV-Q36): a connection shown every
/// player's view, numbered in its own sequence; nothing of it is journaled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Watcher {
    /// Its connection.
    conn: ConnId,
    /// The number of the last message sent.
    n: u32,
}

impl Watcher {
    /// The frame `frame`, a message for `player`'s view, as the watcher's next message
    /// (`GameWatched`).
    fn watched(&mut self, player: PlayerId, frame: &str) -> Outbound {
        self.n = self.n.saturating_add(1);
        Outbound {
            to: self.conn,
            frame: watched(self.n, player, frame),
            close: false,
        }
    }
}

/// `GameWatched { n, player, message }` as a frame, `frame` the message's: the codec's text
/// (ADR-0018 point 4: one JSON document per frame, serde's default form) spliced, so that a
/// player's frame is not decoded again for its spectators; the same text as encoding the message
/// (`tests::game_watch`).
fn watched(n: u32, player: PlayerId, frame: &str) -> String {
    let player = player.raw();
    alloc::format!(r#"{{"GameWatched":{{"n":{n},"player":{player},"message":{frame}}}}}"#)
}

/// A player's seat in a game hosted for connections (E16 M5 T8a): a battle's player seat's
/// claim (`super::refusal`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct SeatState {
    /// Its token (opaque; the host drew it, ADR-0018 point 6).
    token: String,
    /// Whether it was taken once: its token handed out, or it belongs to an account.
    issued: bool,
    /// The login name of the account it belongs to: the account of the connection that took it
    /// first, if that one was logged in.
    account: Option<String>,
    /// The connection that holds it.
    holder: Option<ConnId>,
    /// The number of its last accepted command, its client's (E16 M5 T8b): one at or below it
    /// is a resend.
    last: Option<u32>,
    /// Its last accepted commands' numbers, each with its command as echoed, the oldest first: at
    /// most [`KEPT_ANSWERS`] (E16 M5 T8b).
    answers: VecDeque<(u32, GameCommand)>,
    /// Its stretch without a connection so far, in milliseconds of the host's clock (E16 M7 T3):
    /// counted while the game runs, another seat is held and its player is a human still in the
    /// game; past the host's grace its player is handed over.
    away: u64,
    /// Of `away`, the milliseconds not journaled yet ([`GameEntry::Absent`]).
    pending: u64,
    /// Whether its player's end came while no connection held it, and none did since (E24 M8 T8b,
    /// [`GameSession::awaited`]).
    missed: bool,
}

/// How many answers a seat keeps for resends (E16 M5 T8b, provisional): its last this many
/// accepted commands'. A client resends what its connection left unanswered, which is one for a
/// client that waits for each answer.
pub const KEPT_ANSWERS: usize = 16;

impl SeatState {
    /// A seat nobody took yet, its token `token`.
    const fn new(token: String) -> Self {
        Self {
            token,
            issued: false,
            account: None,
            holder: None,
            last: None,
            answers: VecDeque::new(),
            away: 0,
            pending: 0,
            missed: false,
        }
    }

    /// The seat's command numbered `seq` was accepted, echoed as `echo`.
    fn number(&mut self, seq: u32, echo: GameCommand) {
        self.last = Some(seq);
        if self.answers.len() == KEPT_ANSWERS {
            self.answers.pop_front();
        }
        self.answers.push_back((seq, echo));
    }

    /// What a command numbered `seq` resends: `None` for a new number, above the last taken;
    /// else the first answer's echo, if the seat keeps it.
    fn resent(&self, seq: u32) -> Option<Option<&GameCommand>> {
        self.last.is_some_and(|last| seq <= last).then(|| {
            let kept = self.answers.iter().find(|(number, _)| *number == seq);
            kept.map(|(_, echo)| echo)
        })
    }
}

/// Whom a command came from, as its journal entry names it (E16 M5 T8b).
#[derive(Debug, Clone, Copy)]
enum Origin {
    /// The host's: the in-process host's player's, or the system actor's.
    Host(Actor),
    /// A connection's, for the player's seat, numbered so by its client.
    Seat(PlayerId, u32),
}

impl Origin {
    /// The actor the engine applies the command as.
    const fn actor(self) -> Actor {
        match self {
            Self::Host(actor) => actor,
            Self::Seat(player, _) => Actor::Player(player),
        }
    }
}

/// Who holds the players' seats (E16 M5 T8a).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seats {
    /// The host, every one at once: it plays them all in-process.
    Host,
    /// Connections take them, by player index.
    Taken(Vec<SeatState>),
}

/// What the host's computer holds of a player's colour (E31 T5d1; ADR-0030 points 2, 5, 8): the
/// memory of the original's computer player (`h3_game::computer::Memory`), fresh at the game's
/// build or as its journal last kept it, and the stream of the colour's seat under the host's
/// secret seed once the host gave it ([`GameSession::computer`]).
#[derive(Debug)]
struct Mind {
    memory: Memory,
    /// Whether the memory is as last journaled (or fresh): not asked since.
    kept: bool,
    /// [`StreamId::seat`] of the colour's index under the host's seed.
    stream: Option<Rng>,
}

/// One hosted whole game: its state, its manifest, its journal, its players as seats and as
/// viewers.
#[derive(Debug)]
pub struct GameSession<'r> {
    rules: &'r GameRuleset,
    state: GameState,
    manifest: GameManifest,
    /// The game's id.
    game: u32,
    /// The replay in progress.
    journal: GameJournal,
    /// The entries the host has not drained yet.
    entries: Vec<GameEntry>,
    /// By player index.
    viewers: Vec<Viewer>,
    /// Who holds the seats (E16 M5 T8a).
    seats: Seats,
    /// Whether every seat was held at once: the game runs (E16 M5 T8a).
    started: bool,
    /// The host, who sets whether it takes spectators (E16 M5 T8b, T22a): the player whose seat was taken first, or the
    /// one its role passed on to (E24 M8 T8b, [`presence`]).
    host: Option<PlayerId>,
    /// Whether the host's role passed on (E24 M8 T8b).
    passed: bool,
    /// Whether its journal, an older one, ended with its pause (E16 M5 T8b; [`Self::paused`]).
    paused: bool,
    /// The login names of the logged-in connections, as the host said (E16 M5 T8a).
    logins: BTreeMap<ConnId, String>,
    /// The host's computer, which plays the unowned battle sides (E16 M5 T10) and the timed-out
    /// players' (T16).
    computer: Option<Box<dyn Bot + Send>>,
    /// By player index, what the host's computer holds of each colour (E31 T5d1): a handed-over
    /// colour's turns and decisions are its.
    minds: Vec<Mind>,
    /// The computer player's variant, the host's ([`Self::computer`]; E31 T6f2): every colour's.
    variant: Variant,
    /// The game's timers (E16 M5 T16).
    clock: clock::Timers,
    /// The walks in progress of a game of connections, on its clock (E24's last task, L7).
    walks: walking::Walks,
    /// The players' commands counted against the host's bounds (E16 M5 T18), and the system's in
    /// a battle (T20).
    counts: bounds::Counts,
    /// Whether the last [`Self::drive`] stopped at its steps' bound with a step still due (E16 M5
    /// T20): the host's next reading is due at once ([`Self::deadline`]).
    more: bool,
    /// The bound: [`DRIVE_STEPS`] (a test's own, E31 T5d1: a computer player's turn cut).
    steps: u32,
    /// Whether the game takes spectators (E16 M5 T22a): [`Spectators::open`].
    watchable: bool,
    /// How many may watch at once: [`Spectators::limit`].
    watchers_limit: usize,
    /// The spectators watching, in the order they came.
    watchers: Vec<Watcher>,
    /// What became of the replay once the game is over (E16 M7 T2, as a battle's): the host's
    /// verdict.
    replay: Published,
    /// The map file as base64 text, published with the replay for a host's custom map (E24 M8
    /// T2c3b): none for a shipped map's or an offer's game.
    map: Option<String>,
    /// How long a seat may stay away before its player is handed over (E16 M7 T3): the host's
    /// ([`Self::hand_over_after`]); none: never.
    grace: Option<u64>,
    /// The map's pictures the viewers are told (E24 M8 T2b2, [`Self::pictured`]); none: the
    /// host gave none.
    painter: Option<Painter>,
    /// The defender the last command handed over in its open battle (E24 M8 T10, GAM-END-010): the
    /// system retreats its side next ([`Self::due`]); none once another command was taken (a journal
    /// written before has the computer's commands there).
    left: Option<PlayerId>,
    /// By player index, its human side's Auto Combat in its open battle, as the host's computer
    /// decides it (E24 M8 T6c, [`auto`]): the retreat facts, `may_ask`, the open question.
    autos: Vec<Option<auto::Kept>>,
    /// The players' names by index, as the host said ([`Self::named`]; E24 M8, v168): empty ones
    /// unknown.
    names: Vec<String>,
    /// Whether the host keeps saves of the game ([`Self::named`]).
    saves: bool,
    /// Whether the game goes on from a save ([`GameEntry::Loaded`]; E24 M8, v168): its start tells
    /// no first day's events.
    resumes: bool,
    /// The steps the last command of a player told, whoever sees them ([`Self::walked`]).
    walked: Vec<(HeroId, Pos, u32)>,
}

/// The most system steps one [`GameSession::drive`] takes (E16 M5 T20, *provisional*): the rest
/// are due at the host's next clock reading, at once, so that a game of connections' thread
/// handles its messages and writes its journal meanwhile (a battle the system plays for both
/// sides takes the computer's choices to its end or to the bound that voids the game). About
/// three rounds of a full battle.
const DRIVE_STEPS: u32 = 64;

impl<'r> GameSession<'r> {
    /// Starts the game of `setup` with `seed` under `rules` (`h3_game::GameState::new`), made of
    /// what `manifest` names (the caller's: [`crate::map::game::manifest`]) and hosted as
    /// `options` say, in-process: the host holds every seat at once (E16 M5 T8a), so the game
    /// starts now; every player gets its `GameSnapshot`, then each that may act its `GameTurn`.
    ///
    /// # Errors
    ///
    /// The engine's when the setup starts no game; nothing was sent then.
    pub fn start(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameSetupError> {
        Self::build(rules, setup, seed, manifest, options).map(|session| session.launched(out))
    }

    /// [`GameSession::start`] of the game made endless (`GameState::endless`, E10 T4: the
    /// fixtures' switch, decision 26), which defeats nobody and never ends: an adventure replay
    /// recorded so (its `endless`) run through the session, as `h3-server record` and the golden
    /// replays' tests run the E08 fixture maps' (their players start without a town). A hosted
    /// game always ends: the server never starts one so.
    ///
    /// # Errors
    ///
    /// As [`GameSession::start`].
    pub fn start_endless(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameSetupError> {
        Self::build(rules, setup, seed, manifest, options)
            .map(|session| session.endless().launched(out))
    }

    /// The game just built started in-process: every player gets its `GameSnapshot`, then each
    /// that may act its `GameTurn`.
    fn launched(mut self, out: &mut Vec<GameOutbound>) -> Self {
        self.open_with(Self::opening, out);
        self
    }

    /// [`GameSession::start`] in two steps (E24 M8 T2b2): the game built in-process and nothing
    /// sent yet, so that the host gives it what goes with its views ([`Self::pictured`]) before
    /// [`Self::launch`] starts it; made endless when `endless` (as [`Self::start_endless`]).
    ///
    /// # Errors
    ///
    /// As [`GameSession::start`].
    pub fn prepare(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        endless: bool,
    ) -> Result<Self, GameSetupError> {
        Self::build(rules, setup, seed, manifest, options)
            .map(|session| if endless { session.endless() } else { session })
    }

    /// Starts the game [`Self::prepare`] built, as [`GameSession::start`] does.
    #[must_use]
    pub fn launch(self, out: &mut Vec<GameOutbound>) -> Self {
        self.launched(out)
    }

    /// The session with its map's pictures (E24 M8 T2b2; ADR-0020 point 8, ADR-0018 point 8):
    /// each viewer is told them as it discovers the map ([`MapPictures`], the module
    /// `pictures`). Given before the session tells anything: a game for connections before its
    /// first join ([`Self::new`], [`Self::reopen`]), an in-process one before its launch
    /// ([`Self::prepare`]). Shared with the host (E24 M8 T2b3a: a server's offer gives each of its
    /// games the same; the hot seat's host keeps none of its own).
    ///
    /// # Errors
    ///
    /// [`PicturesError`]: the session told its viewers already, or the pictures are not of its
    /// game's map; the session is dropped then.
    pub fn pictured(mut self, pictures: Arc<MapPictures>) -> Result<Self, PicturesError> {
        if self.viewers.iter().any(|viewer| viewer.n != 0) {
            return Err(PicturesError::Told);
        }
        self.painter = Some(Painter::new(pictures, &self.state)?);
        Ok(self)
    }

    /// The session with `players` told nothing (E24 L2: an in-process host's computer colours,
    /// which it plays on the state itself): no frame of theirs is made, nor their record kept, so
    /// that a command costs what its watched viewers are told. Given before the session tells
    /// anything, as [`Self::pictured`]; a player the game does not have is none.
    #[must_use]
    pub fn unwatched(mut self, players: &[PlayerId]) -> Self {
        for player in players {
            if let Some(viewer) = self.viewers.get_mut(player.index()) {
                viewer.unwatched = true;
            }
        }
        self
    }

    /// Every step of a hero in what the last command of a player told ([`Self::play`]), with its tile
    /// and the points it left (E24 L6), for a host that plays the players nobody watches
    /// ([`Self::unwatched`]; none kept in any other session): what it shows of their turns (the
    /// hourglass), never a viewer's.
    #[must_use]
    pub fn walked(&self) -> &[(HeroId, Pos, u32)] {
        &self.walked
    }

    /// Hosts the game of `setup` as [`GameSession::start`] builds it, for connections (E16 M5
    /// T8a): a seat per player of the map, its token `token(player)`'s (the host draws each from
    /// the OS, ADR-0018 point 6), taken by the connections' `GameJoin`s ([`GameSession::handle`]).
    /// Nothing is sent until a connection joins; the game starts when every seat is held. A
    /// player `setup` builds as the computer's (`PlayerSetup::human` false, E24 M8 T4b) has a seat
    /// no one takes (`HandedOver`), not waited for: the host's computer player plays it
    /// ([`GameSession::computer`]), from the start.
    ///
    /// # Errors
    ///
    /// The engine's when the setup starts no game.
    pub fn new(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        mut token: impl FnMut(PlayerId) -> String,
    ) -> Result<Self, GameSetupError> {
        let mut session = Self::build(rules, setup, seed, manifest, options)?;
        // Each human on a machine of its own (GAM-TEM-005; E24 M6 T9).
        session.state = session.state.networked();
        let seats = players()
            .take(session.viewers.len())
            .map(|player| SeatState::new(token(player)));
        session.seats = Seats::Taken(seats.collect());
        session.started = false;
        // The host's file is its journal (E16 M5 T23b, SRV-Q37): no copy of its commands.
        session.journal.commands = None;
        Ok(session)
    }

    /// Restores a game from its journal's `entries` after a restart (E16 M5 T5b): builds the game
    /// as [`GameSession::start`] does, re-runs the entries' commands through the engine, each as
    /// its actor's, then tells every player the restored game afresh as `start` does (its
    /// numbers and record begin again), in-process as `start`: its seats the host's, so a seat's
    /// entry is a divergence ([`GameSession::reopen`] restores a game of connections). The re-run
    /// makes its own entries, which the journal must begin: a checkpoint whose hash differs, or
    /// one out of place, is a divergence. The first drained entries then are what the journal
    /// lacks: the checkpoint after its last command if a crash cut the journal between the two.
    ///
    /// # Errors
    ///
    /// Why the journal does not restore its game; nothing was sent then.
    pub fn restore(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        entries: &[GameEntry],
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameRestoreError> {
        Self::build(rules, setup, seed, manifest, options)
            .map_err(GameRestoreError::Setup)?
            .restored(entries, out)
    }

    /// The game just built with the journal's `entries` re-run, told afresh ([`Self::restore`]):
    /// public for an in-process host that gives a game [`Self::prepare`]d its pictures first
    /// (E24 M8 T2b2).
    ///
    /// # Errors
    ///
    /// As [`GameSession::restore`].
    pub fn restored(
        mut self,
        entries: &[GameEntry],
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameRestoreError> {
        self.rerun(entries, None)?;
        self.open(out);
        Ok(self)
    }

    /// [`Self::restored`], every player told the game as it stood when the last round began and
    /// from there on what each command told it as it was played (E24 L8): so that its record holds
    /// what the others did since its own last turn, as the original's save does
    /// (`turn_records_write` 0x49DC60 writes the turn records with every save, `turn_records_read`
    /// 0x49DAC0 reads them back). No `GameAccepted`: the commands are nobody's of now.
    ///
    /// # Errors
    ///
    /// As [`GameSession::restore`].
    pub fn restored_told(
        self,
        entries: &[GameEntry],
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameRestoreError> {
        let since = last_round(entries, self.viewers.len());
        self.restored_since(entries, since, out)
    }

    /// [`Self::restored_told`] from the entry `since` on; past the entries, the game as it stands
    /// alone.
    pub(crate) fn restored_since(
        mut self,
        entries: &[GameEntry],
        since: usize,
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameRestoreError> {
        if since >= entries.len() {
            return self.restored(entries, out);
        }
        self.rerun(entries, Some((since, out)))?;
        Ok(self)
    }

    /// [`GameSession::restore`] of the game made endless, as [`GameSession::start_endless`]
    /// builds it (the golden replays' tests restore their games halfway).
    #[cfg(test)]
    pub(crate) fn restore_endless(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        entries: &[GameEntry],
        out: &mut Vec<GameOutbound>,
    ) -> Result<Self, GameRestoreError> {
        Self::build(rules, setup, seed, manifest, options)
            .map_err(GameRestoreError::Setup)
            .and_then(|session| session.endless().restored(entries, out))
    }

    /// Hosts a game of connections again from its journal's `entries` after a restart (E16 M5
    /// T8b), as [`GameSession::new`] hosts it, `token` giving the seats' tokens it drew then (the
    /// host keeps them with the journal): re-runs the entries as [`GameSession::restore`] does,
    /// the seats' too (which seat was taken, by which account, the host's), the start and
    /// the commands with their seats' numbers. No seat is held after it: a taken one is
    /// re-taken with its token or by its account, one never taken as at first. A started game's players get
    /// their `GameSnapshot` and each that may act its `GameTurn` into their records (numbered
    /// from 1 again), sent to no connection.
    ///
    /// # Errors
    ///
    /// Why the journal does not restore its game.
    pub fn reopen(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        token: impl FnMut(PlayerId) -> String,
        entries: &[GameEntry],
    ) -> Result<Self, GameRestoreError> {
        Self::new(rules, setup, seed, manifest, options, token)
            .map_err(GameRestoreError::Setup)?
            .reopened(entries)
    }

    /// The game of connections just hosted with the journal's `entries` re-run
    /// ([`Self::reopen`]): public for a host that gives a game of [`Self::new`] its pictures
    /// first (E24 M8 T2b2), since the re-run tells its players into their records.
    ///
    /// # Errors
    ///
    /// As [`GameSession::reopen`].
    pub fn reopened(mut self, entries: &[GameEntry]) -> Result<Self, GameRestoreError> {
        self.rerun(entries, None)?;
        if self.started {
            self.open(&mut Vec::new());
        }
        Ok(self)
    }

    /// [`Self::reopened`], its players' records from the last round on as [`Self::restored_told`]'s
    /// (E24 L8): a seat taken again, or one of a game going on from a save, reads there what the
    /// others did since its last turn. A seat that heard its player's end before the restart is not
    /// told it again.
    ///
    /// # Errors
    ///
    /// As [`GameSession::reopen`].
    pub fn reopened_told(mut self, entries: &[GameEntry]) -> Result<Self, GameRestoreError> {
        let since = last_round(entries, self.viewers.len());
        let plays = |e: &GameEntry| matches!(e, GameEntry::Command(..) | GameEntry::Numbered(..));
        // Nothing was played yet.
        if !entries.iter().any(plays) {
            return self.reopened(entries);
        }
        self.rerun(entries, Some((since, &mut Vec::new())))?;
        for seat in self.taken_mut() {
            seat.missed = false;
        }
        Ok(self)
    }

    /// [`GameSession::reopen`] of the game made endless, as [`GameSession::start_endless`] builds
    /// it: the long journals' measurement (`h3-server-journals`), whose games the env plays,
    /// endless until E10 T6 gives the env its terminal. A hosted game always ends: the server
    /// never reopens one so.
    ///
    /// # Errors
    ///
    /// As [`GameSession::reopen`].
    pub fn reopen_endless(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
        token: impl FnMut(PlayerId) -> String,
        entries: &[GameEntry],
    ) -> Result<Self, GameRestoreError> {
        Self::new(rules, setup, seed, manifest, options, token)
            .map_err(GameRestoreError::Setup)
            .and_then(|session| session.endless().reopened(entries))
    }

    /// The session's game, just built (nothing told, no command run), made endless
    /// (`GameState::endless`, E10 decision 26).
    fn endless(mut self) -> Self {
        self.state = self.state.endless();
        self
    }

    /// Re-runs a journal's `entries` (E16 M5 T5b, T8b): the seats taken, the start
    /// and the commands through the engine, each as its actor's or its seat's. The re-run makes
    /// its own entries, which the journal must begin; those left undrained are what it lacks. With
    /// `told` an entry's place and where to tell (E24 L8, [`Self::restored_since`]): the game told
    /// as it stands before that entry, and each command from there on as it is run.
    fn rerun(
        &mut self,
        entries: &[GameEntry],
        mut told: Option<(usize, &mut Vec<GameOutbound>)>,
    ) -> Result<(), GameRestoreError> {
        for (at, entry) in entries.iter().enumerate() {
            let mut out = (told.as_mut()).filter(|(since, _)| *since <= at);
            for (_, out) in out.iter_mut().filter(|(since, _)| *since == at) {
                self.open(out);
            }
            let (origin, command) = match entry {
                GameEntry::Command(actor, command) => (Origin::Host(*actor), command),
                GameEntry::Numbered(player, seq, command) => (Origin::Seat(*player, *seq), command),
                GameEntry::Taken(player) => {
                    self.issue(*player, None);
                    continue;
                }
                GameEntry::TakenBy(player, login) => {
                    self.issue(*player, Some(login.clone()));
                    continue;
                }
                GameEntry::Watchable
                | GameEntry::Started
                | GameEntry::Paused
                | GameEntry::Resumed => {
                    // The setting it started with (E16 M5 T22a): its entry right before the start.
                    if *entry == GameEntry::Started {
                        self.watchable = self.entries.last() == Some(&GameEntry::Watchable);
                    }
                    self.started |= *entry == GameEntry::Started;
                    self.paused = *entry == GameEntry::Paused;
                    self.entries.push(entry.clone());
                    continue;
                }
                // Counted while the game ran, as the re-run's state stands.
                GameEntry::Elapsed(ms) => {
                    self.clock.advance(*ms, &self.state);
                    self.entries.push(entry.clone());
                    continue;
                }
                // A seat's stretch away (E16 M7 T3); a seat the game does not have: the re-run
                // diverges, as for `Taken`.
                GameEntry::Absent(player, ms) => {
                    if let Some(seat) = self.taken_mut().get_mut(player.index()) {
                        seat.away = seat.away.saturating_add(*ms);
                        self.entries.push(entry.clone());
                    }
                    continue;
                }
                GameEntry::Back(player) => {
                    if let Some(seat) = self.taken_mut().get_mut(player.index()) {
                        seat.away = 0;
                        self.entries.push(entry.clone());
                    }
                    continue;
                }
                // A timer began at its word (E24 M8 T10); a player the game does not have, or one
                // without such a battle, trade or level-up, diverges, as for `Absent`.
                GameEntry::Begun(player, began) => {
                    if self.clock.begin(&self.state, *player, *began) {
                        self.entries.push(entry.clone());
                    }
                    continue;
                }
                // The colour's computer's memory as it stood (E31 T5d1): one of another encoding
                // a fresh memory; a player the game does not have diverges, as for `Absent`.
                GameEntry::Memory(player, bytes) => {
                    if let Some(mind) = self.minds.get_mut(player.index()) {
                        mind.memory = Memory::decode(bytes).unwrap_or_default();
                        mind.kept = true;
                        self.entries.push(entry.clone());
                    }
                    continue;
                }
                // Goes on from a save (E24 M8): made after the commands that say who plays.
                GameEntry::Loaded => {
                    self.free();
                    continue;
                }
                // The re-run's own follows its command; the two are compared below.
                GameEntry::Checkpoint(_) => continue,
            };
            match out {
                Some((_, out)) => self.run(origin, command.clone(), out),
                None => self.execute(origin, command.clone(), &mut NoopSink),
            }
            .map_err(|error| GameRestoreError::Rejected { at, error })?;
        }
        if !self.entries.starts_with(entries) {
            let same = entries.iter().zip(&self.entries);
            let at = same
                .take_while(|(recorded, rerun)| recorded == rerun)
                .count();
            return Err(GameRestoreError::Diverged { at });
        }
        // The re-run's own entries released (E16 M5 T23b, SRV-Q37): those it left are few, and the
        // vector would keep the whole journal's room for the game's life.
        self.entries.drain(..entries.len());
        self.entries.shrink_to_fit();
        Ok(())
    }

    /// The game of `setup`, nothing told yet, its seats the host's.
    fn build(
        rules: &'r GameRuleset,
        setup: &GameSetup,
        seed: u64,
        manifest: GameManifest,
        options: GameOptions,
    ) -> Result<Self, GameSetupError> {
        let state = GameState::new(rules, setup, seed)?;
        let viewer = Viewer {
            n: 0,
            battle: None,
            record: Record::new(options.record_bytes),
            explored: None,
            since: 0,
            clock: (GameClock::default(), None),
            told: pictures::Told::default(),
            decision: None,
            facts: (FactsInputs::default(), Vec::new()),
            met: None,
            quests: Vec::new(),
            unwatched: false,
            presence: presence::Presence::default(),
            ways: (0, BTreeMap::new()),
            saved: BTreeSet::new(),
            holds: held::Holds::default(),
        };
        let mut clock = clock::Timers::new(options.clock, state.players());
        clock.sync(&state, None, (None, false));
        let mut counts = bounds::Counts::new(options.commands, state.players());
        counts.sync(&state, None);
        let mind = || Mind {
            memory: Memory::new(),
            kept: true,
            stream: None,
        };
        Ok(Self {
            rules,
            viewers: vec![viewer; state.players()],
            minds: (0..state.players()).map(|_| mind()).collect(),
            autos: vec![None; state.players()],
            walks: walking::Walks::new(state.players()),
            left: None,
            variant: Variant::Faithful,
            state,
            manifest,
            game: options.game,
            journal: GameJournal {
                seed,
                commands: Some(Vec::new()),
                accepted: 0,
                checkpoint_every: options.checkpoint_every,
                checkpoints: Vec::new(),
            },
            entries: Vec::new(),
            seats: Seats::Host,
            started: true,
            host: None,
            passed: false,
            paused: false,
            logins: BTreeMap::new(),
            computer: None,
            clock,
            counts,
            more: false,
            steps: DRIVE_STEPS,
            watchable: options.spectators.open,
            watchers_limit: options.spectators.limit,
            watchers: Vec::new(),
            replay: Published::Not,
            map: None,
            grace: None,
            painter: None,
            names: Vec::new(),
            saves: false,
            resumes: false,
            walked: Vec::new(),
        })
    }

    /// Every player gets its `GameSnapshot` of the game as it stands, then each that may act its
    /// `GameTurn`.
    fn open(&mut self, out: &mut Vec<GameOutbound>) {
        self.open_with(|_, _| {}, out);
    }

    /// [`Self::open`] with `between` the snapshots and the turns.
    fn open_with(
        &mut self,
        between: impl FnOnce(&mut Self, &mut Vec<GameOutbound>),
        out: &mut Vec<GameOutbound>,
    ) {
        for player in players().take(self.viewers.len()) {
            self.snapshot(player, out);
        }
        between(self, out);
        self.turns(out);
    }

    /// The game's start's events (E16 M5 T11, as a battle's start's, CLT-Q20; whole since E09
    /// T92a, MCL-Q311 (a)): what the first group's turn start told inside the build, whose turn
    /// starts there with no sink (`h3_game::GameState::start_events`: day 1's timed and town
    /// events with the treasury's changes, the builds, their views and visits, the creatures added
    /// and their views, since v158 last its heroes' movement and marks they changed, but its
    /// `TurnStarted`, which the turn under way tells), goes to every viewer as a
    /// later turn start's does ([`told_events`]), in the order it fired, in one `GameStartEvents`
    /// (v143; until v142 each town event's `TownEventFired` alone in a `GameEvents`), after its
    /// `GameSnapshot`, which shows what they made (told, not folded), and before any turn; a
    /// viewer that may see none of it gets none. Only the game's start tells them, once: a restore and a re-taken seat
    /// never do. Whether a viewer gets one depends on what it may see alone
    /// (`docs/06-security.md`).
    fn opening(&mut self, out: &mut Vec<GameOutbound>) {
        let start = self.state.start_events();
        for (player, viewer) in players().zip(&mut self.viewers) {
            let events = told_events(
                (&self.state, self.rules, self.painter.as_ref()),
                start,
                player,
            );
            if !events.is_empty() {
                viewer.post(
                    player,
                    |n| ServerMessage::GameStartEvents { n, events },
                    out,
                );
            }
        }
    }

    /// `player`'s `GameSnapshot` of the game as it stands: its view starts afresh from it.
    fn snapshot(&mut self, player: PlayerId, out: &mut Vec<GameOutbound>) {
        let mut observation =
            map::game::observe(&self.state, self.rules, EngineViewer::Player(player));
        let viewer = &mut self.viewers[player.index()];
        if let Some(painter) = &self.painter {
            painter.snapshot(&mut viewer.told, &mut observation.adventure);
            painter.texts.decision(&mut observation.decision);
        }
        viewer.battle = own_battle(&self.state, player).map(BattleKey::of);
        viewer.explored = explored(&self.state, player);
        viewer.decision.clone_from(&observation.decision);
        viewer.quests.clone_from(&observation.quests);
        viewer.met = map::game::met_facts(&self.state, self.rules, EngineViewer::Player(player));
        viewer.facts = (
            FactsInputs::of(&self.state, self.rules, player),
            own_facts(&observation, viewer.met.as_ref()),
        );
        viewer.post(
            player,
            |n| ServerMessage::GameSnapshot { n, observation },
            out,
        );
        let clock = self.clock.view(&self.state, player, self.started);
        viewer.tell_clock(player, (clock, self.clock.at), true, out);
    }

    /// Handles what connection `conn` sent after its hello (E16 M5 T8a); the frames to send go to
    /// `out`. `GameJoin` takes or re-takes a seat, `GameCommand` is applied as the seat's
    /// player's unless it is a resend (E16 M5 T8b: the module's numbers), `Leave` frees the seat and closes. A battle's `Join` is
    /// refused `NoSuchGame` and its `Command` rejected `NotSeated`; the hello, the ping and the
    /// account's requests are the connection's ([`crate::connection`]), the lobby's the host's;
    /// `FetchRecord` gives the seat's record (E16 M5 T9b), `GameQuery` the server's answer for
    /// the seat's player (T11), `Say` a chat line sent on to the other seats (E24 M8 T5b2c4a,
    /// [`chat`]), `TradeHeld` the artifact on the seat's cursor (E24 M6 T9, [`held`]); a battle's other messages are none of a whole game's yet: they are ignored here
    /// (its `Query` is the whole game's `GameQuery::Battle`).
    pub fn handle(&mut self, conn: ConnId, message: ClientMessage, out: &mut Vec<Outbound>) {
        match message {
            ClientMessage::GameJoin {
                game,
                player,
                token,
            } => self.join(conn, (game, player), token.as_deref(), out),
            ClientMessage::GameCommand { seq, command } => self.command(conn, seq, command, out),
            ClientMessage::GameQuery { seq, query } => self.ask(conn, seq, query, out),
            ClientMessage::FetchRecord { seq } => self.fetch_record(conn, seq, out),
            ClientMessage::FetchReplay { seq } => self.fetch_replay(conn, seq, out),
            ClientMessage::FetchMap { seq } => self.fetch_map(conn, seq, out),
            ClientMessage::GameWatch { game } => self.watch(conn, game, out),
            ClientMessage::Resign { seq } => self.resign(conn, seq, out),
            ClientMessage::SetSpectators { seq, open } => self.set_spectators(conn, seq, open, out),
            ClientMessage::Say { to, text } => self.say(conn, to, text, out),
            ClientMessage::TradeHeld { place } => self.hold(conn, place, out),
            ClientMessage::GameAuto { seq, cast } => self.auto(conn, seq, cast, out),
            ClientMessage::GameAutoAnswer { seq, ok } => self.auto_answer(conn, seq, ok, out),
            ClientMessage::TurnBegun { day } => self.begun(conn, Word::Turn(day), out),
            ClientMessage::ScreenBegun { screen } => self.begun(conn, Word::Screen(screen), out),
            // The save is the host's to make (E24 M8, v168), which takes the request before.
            ClientMessage::SaveGame { seq, name } => {
                if self.may_save(conn, (seq, &name), out).is_some() {
                    out.push(refused(conn, Refusal::SaveFailed));
                }
            }
            ClientMessage::Leave {} => {
                self.disconnected(conn);
                out.push(goodbye(conn, GoodbyeReason::Left));
            }
            // A battle's: a whole game is none, nor a seat of one; nor a game in setup's (E24 M8
            // T7b1), a join too: one that waited behind the file its setup began with (T9, R7-1).
            ClientMessage::Join { .. }
            | ClientMessage::JoinSetup { .. }
            | ClientMessage::SetupMaps { .. }
            | ClientMessage::SetupSelect { .. }
            | ClientMessage::SetupHeroes { .. }
            | ClientMessage::SetupColours { .. }
            | ClientMessage::SetupLook { .. }
            | ClientMessage::SetupSet { .. }
            | ClientMessage::SetupOptions { .. }
            | ClientMessage::SetupPanel { .. }
            | ClientMessage::SetupBegin { .. }
            | ClientMessage::SetupSelectSave { .. }
            | ClientMessage::SetupLoad { .. } => out.push(refused(conn, Refusal::NoSuchGame)),
            ClientMessage::Command { seq, .. } => out.push(unseated(conn, seq)),
            ClientMessage::Hello { .. }
            | ClientMessage::Ping { .. }
            | ClientMessage::Login { .. }
            | ClientMessage::Rekey { .. }
            | ClientMessage::Rename { .. }
            | ClientMessage::SetListed { .. }
            | ClientMessage::ListGames { .. }
            | ClientMessage::CreateGame { .. }
            | ClientMessage::CreateMapGame { .. }
            | ClientMessage::UploadMap { .. }
            | ClientMessage::MapPiece { .. }
            | ClientMessage::ListReplays { .. }
            | ClientMessage::FetchArchived { .. }
            | ClientMessage::FetchArchivedMap { .. }
            | ClientMessage::ListLadders { .. }
            | ClientMessage::Queue { .. }
            | ClientMessage::Dequeue { .. }
            | ClientMessage::AcceptMatch { .. }
            | ClientMessage::DeclineMatch { .. }
            | ClientMessage::Leaderboard { .. }
            | ClientMessage::Standing { .. }
            | ClientMessage::Describe { .. }
            | ClientMessage::ListPeers { .. }
            | ClientMessage::Lists { .. }
            | ClientMessage::Query { .. }
            | ClientMessage::Pause { .. }
            | ClientMessage::ProposePause { .. }
            | ClientMessage::AnswerPause { .. }
            | ClientMessage::OpenSetup { .. }
            | ClientMessage::DropSave { .. } => {}
        }
    }

    /// `TurnBegun` (E24 M8 T10, v163; MCL-Q168 (b)) and `ScreenBegun` (v170): the seat's screen
    /// begins its player's turn, battle, trade or level-up as `word` names it, whose timer then runs
    /// ([`clock`]), an entry ([`GameEntry::Begun`]) before the `GameClock`s it changes. Nothing
    /// where nothing waits for it: another one than the open one, a timer that runs, a game that
    /// does not. A connection without a seat is told `NotSeated`, numbered 0, as a chat line's.
    fn begun(&mut self, conn: ConnId, word: Word, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, 0));
        };
        let waits = |began: &Began| self.clock.waits(&self.state, player, *began);
        let began = self.word(player, word).filter(waits);
        let Some(began) = began.filter(|_| self.timed()) else {
            return;
        };
        // The time counted so far, the wait's, precedes it.
        self.flush();
        self.clock.begin(&self.state, player, began);
        self.entries.push(GameEntry::Begun(player, began));
        let mut frames = Vec::new();
        self.tell_clocks(&mut frames);
        self.route(frames, out);
    }

    /// What `player`'s screen has begun by its `word`, if that is its running turn, its open battle,
    /// trade or level-up: a late word begins no other.
    fn word(&self, player: PlayerId, word: Word) -> Option<Began> {
        let state = &self.state;
        let (open, began) = match word {
            Word::Turn(day) => (state.day() == day, Began::Turn),
            Word::Screen(BegunScreen::Battle { heroes, tile }) => {
                let own = own_battle(state, player).map(|own| BattleKey::of(own).wire());
                (own == Some((heroes, tile)), Began::Battle)
            }
            Word::Screen(BegunScreen::Meeting { heroes }) => {
                let trade = state.trade(player).map(|t| t.heroes.map(HeroId::raw));
                (trade == Some(heroes), Began::Meeting)
            }
            Word::Screen(BegunScreen::LevelUp { hero, level }) => {
                let own = state.level_up(player).map(|up| (up.hero.raw(), up.level));
                (own == Some((hero, level)), Began::LevelUp)
            }
        };
        open.then_some(began)
    }

    /// The host's word that connection `conn` is logged in as the account `login` (E16 M5 T8a,
    /// as a battle's `Session::logged_in`): a seat it takes belongs to the account, and it
    /// re-takes the account's seats. Call it before the connection's join; it changes nothing
    /// else.
    pub fn logged_in(&mut self, conn: ConnId, login: String) {
        self.logins.insert(conn, login);
    }

    /// The connection `conn` is gone (E16 M5 T8a): its seat waits for a re-take with its token,
    /// or by its account; its record goes on meanwhile.
    pub fn disconnected(&mut self, conn: ConnId) {
        for seat in self.taken_mut() {
            if seat.holder == Some(conn) {
                seat.holder = None;
            }
        }
        // A spectator's watch ends (E16 M5 T22a).
        self.watchers.retain(|watcher| watcher.conn != conn);
        self.logins.remove(&conn);
    }

    /// Whether the game runs (E16 M5 T8a): every seat was held at once, or the host holds them
    /// (in-process).
    pub const fn started(&self) -> bool {
        self.started
    }

    /// Whether the re-run journal, one from before v168, ended with the game's pause (E16 M5 T8b): its
    /// host stops the game, whose players were gone. Nothing else of the game says so.
    pub const fn paused(&self) -> bool {
        self.paused
    }

    /// Whether the connection `conn` holds a seat (E16 M5 T9a): one that does not, after its
    /// message, has left the game (a refused join, `Leave`, a seat re-taken by another).
    pub fn holds(&self, conn: ConnId) -> bool {
        self.taken().iter().any(|seat| seat.holder == Some(conn))
    }

    /// Whether a connection holds a seat (E16 M5 T9a); the in-process host holds none.
    pub fn seated(&self) -> bool {
        self.taken().iter().any(|seat| seat.holder.is_some())
    }

    /// Where the game is, as the lobby lists it (E16 M5 T9a): waiting until every seat was held
    /// at once, then running, and over once the engine ended it (E16 M7 T2, GAM-END-007).
    pub const fn phase(&self) -> Phase {
        if !self.started {
            Phase::Waiting
        } else if self.over() {
            Phase::Over
        } else {
            Phase::Running
        }
    }

    /// The players whose seats were never taken (E16 M5 T9a): a newcomer takes one without a
    /// token, as the lobby lists them. A computer's colour has none (E24 M8 T4b: built as the
    /// computer's, or handed over since).
    pub fn open_seats(&self) -> Vec<u8> {
        let open = self.taken().iter().zip(0..=u8::MAX);
        let human = |player| self.state.human(PlayerId::new(player)) != Some(false);
        open.filter_map(|(seat, player)| (!seat.issued && human(player)).then_some(player))
            .collect()
    }

    /// The seats that belong to accounts, each player with its account's login name (E16 M5
    /// T9a), as the lobby names them.
    pub fn accounts(&self) -> Vec<(u8, &str)> {
        let seats = self.taken().iter().zip(0..=u8::MAX);
        seats
            .filter_map(|(seat, player)| Some((player, seat.account.as_deref()?)))
            .collect()
    }

    /// `GameJoin` of `player`'s seat in `game` with `token` (E16 M5 T8a): takes or re-takes it;
    /// taken the first time, an entry (T8b).
    fn join(
        &mut self,
        conn: ConnId,
        (game, player): (u32, u8),
        token: Option<&str>,
        out: &mut Vec<Outbound>,
    ) {
        if game != self.game {
            return out.push(refused(conn, Refusal::NoSuchGame));
        }
        // In-process, the host holds every seat.
        let Seats::Taken(seats) = &mut self.seats else {
            return out.push(refused(conn, Refusal::SeatTaken));
        };
        // A spectator takes no seat (E16 M5 T22a): it leaves its watch first.
        let watches = self.watchers.iter().any(|watcher| watcher.conn == conn);
        if watches || seats.iter().any(|seat| seat.holder == Some(conn)) {
            return out.push(refused(conn, Refusal::AlreadyJoined));
        }
        let Some(seat) = seats.get_mut(usize::from(player)) else {
            return out.push(refused(conn, Refusal::NoSuchSeat));
        };
        let login = self.logins.get(&conn);
        let claim = (seat.token.as_str(), seat.issued, seat.account.as_deref());
        if let Some(reason) = refusal(claim, token, login.map(String::as_str)) {
            return out.push(refused(conn, reason));
        }
        // Its player was handed over (E16 M7 T3): no one's any more. Told only to the seat's own
        // claim (M7's review): a stranger learns no hand-over by probing the seats.
        if self.state.human(PlayerId::new(player)) == Some(false) {
            return out.push(refused(conn, Refusal::HandedOver));
        }
        let token = handed(claim, login.map(String::as_str));
        let (first, last, login) = (!seat.issued, seat.last, login.cloned());
        if let Some(old) = seat.holder.replace(conn) {
            out.push(goodbye(old, GoodbyeReason::Replaced));
        }
        // Its stretch away ends (E16 M7 T3): what it counted and did not journal yet goes with it.
        seat.pending = 0;
        let back = core::mem::take(&mut seat.away) > 0;
        // It hears its end, if it missed it, and of the other seats afresh (E24 M8 T8b).
        seat.missed = false;
        self.viewers[usize::from(player)].presence = presence::Presence::default();
        // Nor of what its trade's other player holds, nor holds itself (E24 M6 T9).
        self.viewers[usize::from(player)].holds = held::Holds::default();
        // Every human's seat (E24 M8 T4b: a colour built as the computer's has no holder; nor has
        // one that lost before the save a loaded game goes on from, v168).
        let state = &self.state;
        let plays = |player| state.human(player) == Some(true) && state.defeated(player).is_none();
        let mut players = seats.iter().zip(players());
        let held = players.all(|(seat, player)| seat.holder.is_some() || !plays(player));
        let manifest = self.manifest.clone();
        let spectators = self.takes_spectators();
        let (names, saves) = (self.names.clone(), self.saves);
        out.push(reply(
            conn,
            &ServerMessage::GameJoined {
                game,
                player,
                token,
                manifest,
                last,
                spectators,
                names,
                saves,
            },
        ));
        let (player, mut frames) = (PlayerId::new(player), Vec::new());
        if first {
            self.issue(player, login);
        }
        if back {
            self.entries.push(GameEntry::Back(player));
        }
        self.snapshot(player, &mut frames);
        if self.started {
            // Its open question, which its side waits for (E24 M8 T6c).
            self.retell(player, &mut frames);
            // A restored game may be the computer's to play (E16 M5 T10), or the system's (T16);
            // their commands' turns are every player's, the joiner's too.
            if !self.drive(&mut frames) {
                self.turn(player, &mut frames);
            }
        } else if held {
            self.started = true;
            if self.watchable {
                self.entries.push(GameEntry::Watchable);
            }
            self.entries.push(GameEntry::Started);
            if !self.resumes {
                self.opening(&mut frames);
            }
            // The snapshots told the clocks of a game not yet started: the first turn's timer
            // runs now (E16 M5 T19, the 2b reviewer's).
            self.tell_clocks(&mut frames);
            self.turns(&mut frames);
            // A colour built as the computer's may act first (E24 M8 T4b).
            self.drive(&mut frames);
        }
        self.route(frames, out);
    }

    /// `player`'s seat was taken the first time, by a connection logged in as `login` if any (E16
    /// M5 T8b), an entry: its token handed out, or it belongs to the account; the first seat
    /// taken is the host's. Nothing happens for a seat the game does not have (in-process, the
    /// host holds them): a restore's re-run then diverges.
    fn issue(&mut self, player: PlayerId, login: Option<String>) {
        let Some(seat) = self.taken_mut().get_mut(player.index()) else {
            return;
        };
        seat.issued = true;
        seat.account.clone_from(&login);
        self.host.get_or_insert(player);
        self.entries.push(match login {
            Some(login) => GameEntry::TakenBy(player, login),
            None => GameEntry::Taken(player),
        });
    }

    /// `GameCommand` (E16 M5 T8a): the seat's command, applied as its player's, numbered (T8b):
    /// a resend applies nothing.
    fn command(&mut self, conn: ConnId, seq: u32, command: GameCommand, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        self.let_go(player);
        let mut frames = Vec::new();
        if !self.resend(player, seq, &mut frames) {
            // A battle side whose question is open waits for its answer (E24 M8 T6c).
            let applied = if matches!(command, GameCommand::Battle { .. }) && self.waits(player) {
                Err(GameReject::QuestionOpen {})
            } else {
                self.apply(Origin::Seat(player, seq), command)
            };
            // A rejection is told to the player in the frames; it changed nothing.
            let _rejected = self.answer(player, seq, applied, &mut frames);
        }
        self.route(frames, out);
    }

    /// A resend of `player`'s command numbered `seq` (E16 M5 T8b), at or below the last its seat's
    /// accepted commands took: nothing is applied, and it is answered `GameAccepted` with the
    /// first echo (numbered on) while the seat keeps that answer, else `GameRejected { Stale }`;
    /// `false`, and nothing sent, for a new number.
    fn resend(&mut self, player: PlayerId, seq: u32, out: &mut Vec<GameOutbound>) -> bool {
        let resent = self.taken()[player.index()].resent(seq);
        let Some(kept) = resent.map(Option::<&GameCommand>::cloned) else {
            return false;
        };
        match kept {
            Some(command) => {
                let viewer = &mut self.viewers[player.index()];
                viewer.post(
                    player,
                    |n| ServerMessage::GameAccepted { n, seq, command },
                    out,
                );
                self.refresh(player, out);
            }
            None => self.reject(player, seq, GameReject::Stale {}, out),
        }
        true
    }

    /// `FetchRecord` (E16 M5 T9b): the seat's player's record ([`GameSession::record`]), answered
    /// `Record` with the number of its last message (the answer takes none, as a battle's).
    fn fetch_record(&self, conn: ConnId, seq: u32, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        // Every seat's player is a viewer of the game.
        let (n, record) = (self.viewers[player.index()].n, self.record(player));
        let record = record.unwrap_or_default();
        out.push(reply(conn, &ServerMessage::Record { n, seq, record }));
    }

    /// `FetchReplay` (E16 M7 T2, as a battle's): the game's replay, for a seat once the game is
    /// over and its host published it ([`GameSession::publish_replay`]), answered `Replay` with
    /// the number of the seat's last message (the answer takes none, as `Record`); before the end
    /// `NotOver`, a withheld one `Unverified`, one held back for a save `SaveKept`, each a rejection
    /// of its seat's.
    fn fetch_replay(&mut self, conn: ConnId, seq: u32, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        let code = match (self.over(), &self.replay) {
            (true, Published::Replay(replay)) => {
                let (n, replay) = (self.viewers[player.index()].n, replay.clone());
                return out.push(reply(conn, &ServerMessage::Replay { n, seq, replay }));
            }
            (true, Published::Withheld) => GameReject::Unverified {},
            (true, Published::Held) => GameReject::SaveKept {},
            _ => GameReject::NotOver {},
        };
        let mut frames = Vec::new();
        self.reject(player, seq, code, &mut frames);
        self.route(frames, out);
    }

    /// `FetchMap` (E24 M8 T2c3b, as `FetchReplay`): the game's map file, for a seat once the game
    /// is over and its host published the replay with the map ([`GameSession::publish_replay`]),
    /// answered `MapFile` with the number of the seat's last message (the answer takes none);
    /// before the end `NotOver`, with the replay withheld `Unverified`, a published replay without
    /// a map `NoMapFile` (a shipped map's or an offer's game), each a rejection of its seat's.
    fn fetch_map(&mut self, conn: ConnId, seq: u32, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        let code = match (self.over(), &self.replay, &self.map) {
            (true, Published::Replay(_), Some(data)) => {
                let (n, data) = (self.viewers[player.index()].n, data.clone());
                return out.push(reply(conn, &ServerMessage::MapFile { n, seq, data }));
            }
            (true, Published::Replay(_), None) => GameReject::NoMapFile {},
            (true, Published::Withheld, _) => GameReject::Unverified {},
            (true, Published::Held, _) => GameReject::SaveKept {},
            _ => GameReject::NotOver {},
        };
        let mut frames = Vec::new();
        self.reject(player, seq, code, &mut frames);
        self.route(frames, out);
    }

    /// `Resign` (E16 M7 T3; SRV-Q39 (a)): the seat's player handed to the computer at once, as the
    /// system's command (`SystemCommand::HandOver`, journaled as the system actor's), answered
    /// `GameAccepted` with it and told as every command; then the seat is released, its connection
    /// closed (`Goodbye { HandedOver }`). Rejected as a command (`NotStarted` in a game that does
    /// not run, the engine's: `GameOver`, `Defeated`), the seat kept.
    fn resign(&mut self, conn: ConnId, seq: u32, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        let command = crate::wire::game::SystemCommand::HandOver {
            player: player.raw(),
        };
        let applied = self.apply(Origin::Host(Actor::System), GameCommand::System { command });
        let mut frames = Vec::new();
        let resigned = self.answer(player, seq, applied, &mut frames).is_ok();
        self.route(frames, out);
        if resigned {
            self.disconnected(conn);
            out.push(goodbye(conn, GoodbyeReason::HandedOver));
        }
    }

    /// Hands a seat's player to the computer once its seat stayed away `grace_ms` in one stretch
    /// (E16 M7 T3; SRV-Q39 (a)): the host's grace, none for never (the default). A seat's stretch
    /// counts on the host's clock ([`Self::elapse`]) while the game runs and another seat is held
    /// (somebody waits for it), its player a human still in the game; a connection that takes the
    /// seat again ends it. The time counted is journaled ([`GameEntry::Absent`]), so a restore
    /// keeps the stretch; the hand-over is the system's command (`SystemCommand::HandOver`).
    pub const fn hand_over_after(&mut self, grace_ms: Option<u64>) {
        self.grace = grace_ms;
    }

    /// `GameWatch` of `game` (E16 M5 T22a; SRV-Q36): in a game of connections that takes
    /// spectators, within its limit, `GameWatching`, then every player's view as a re-taken seat
    /// would get it (its `GameSnapshot`, its `GameClock` when there is one to tell, its
    /// `GameTurn` if it may act in the running game), each numbered as the player's last message;
    /// from then on every player's messages ([`Self::route`]). Nothing is journaled, and nothing
    /// is sent to a player.
    fn watch(&mut self, conn: ConnId, game: u32, out: &mut Vec<Outbound>) {
        if game != self.game {
            return out.push(refused(conn, Refusal::NoSuchGame));
        }
        if self.holds(conn) || self.watches(conn) {
            return out.push(refused(conn, Refusal::AlreadyJoined));
        }
        // In-process nobody watches: the host delivers the players' frames itself.
        let hosted = matches!(self.seats, Seats::Taken(_));
        if !hosted || !self.watchable || self.watchers.len() >= self.watchers_limit {
            return out.push(refused(conn, Refusal::NoSpectators));
        }
        let manifest = self.manifest.clone();
        out.push(reply(conn, &ServerMessage::GameWatching { game, manifest }));
        let mut watcher = Watcher { conn, n: 0 };
        let (running, at) = (self.started, self.clock.at);
        for (player, viewer) in players().zip(&self.viewers) {
            let n = viewer.n;
            let mut observation =
                map::game::observe(&self.state, self.rules, EngineViewer::Player(player));
            // The player's pictures as it was told them: its stream goes on from them.
            if let Some(painter) = &self.painter {
                painter.show(&viewer.told, &mut observation.adventure);
                painter.texts.decision(&mut observation.decision);
            }
            let mut messages = vec![ServerMessage::GameSnapshot { n, observation }];
            let clock = self.clock.view(&self.state, player, running);
            let now = at.unwrap_or_default();
            if !clock::same(&GameClock::default(), now, &clock, now) {
                messages.push(ServerMessage::GameClock { n, clock });
            }
            if let Some((legal, castable)) = self.legal(player).filter(|_| running) {
                messages.push(ServerMessage::GameTurn { n, legal, castable });
            }
            for message in messages {
                out.push(watcher.watched(player, &codec::encode_text(&message)));
            }
        }
        self.watchers.push(watcher);
    }

    /// `SetSpectators` (E16 M5 T22a, as a battle's): the host opens the game to spectators or
    /// closes it, until the game starts, when its setting is fixed (journaled with the start);
    /// closing it ends every spectator's watch. The host gets `SpectatorsSet`; another seat's is
    /// rejected `NotHost`, the host's once the game started `AlreadyStarted`.
    fn set_spectators(&mut self, conn: ConnId, seq: u32, open: bool, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        let mut frames = Vec::new();
        if self.host != Some(player) {
            self.reject(player, seq, GameReject::NotHost {}, &mut frames);
        } else if self.started {
            self.reject(player, seq, GameReject::AlreadyStarted {}, &mut frames);
        } else {
            self.watchable = open;
            if !open {
                for watcher in self.watchers.drain(..) {
                    out.push(goodbye(watcher.conn, GoodbyeReason::SpectatorsClosed));
                }
            }
            let message = |n| ServerMessage::SpectatorsSet { n, seq, open };
            self.viewers[player.index()].post(player, message, &mut frames);
            // Every other player is told (SRV-Q38 (b)), so that a seat which does not agree
            // leaves before the start; one not seated yet learns it by its `GameJoined`.
            for (other, viewer) in players().zip(&mut self.viewers) {
                if other != player {
                    let message = |n| ServerMessage::GameSpectators { n, open };
                    viewer.post(other, message, &mut frames);
                }
            }
        }
        self.route(frames, out);
    }

    /// Whether the game takes spectators now (E16 M5 T22a): its creator's setting, the host's
    /// until the start, then the one it started with.
    pub const fn watchable(&self) -> bool {
        self.watchable
    }

    /// Whether a spectator may watch now, as the lobby lists the game (E16 M5 T22b, as a
    /// battle's `Session::takes_spectators`): it takes them ([`Self::watchable`]) and the host
    /// takes any (T24, SRV-Q38: a seat's `GameJoined` names it). A full game still lists as taking
    /// them.
    pub const fn takes_spectators(&self) -> bool {
        self.watchable && self.watchers_limit > 0
    }

    /// How many spectators watch (E16 M5 T22a).
    pub const fn spectators(&self) -> usize {
        self.watchers.len()
    }

    /// Whether the connection `conn` watches the game (E16 M5 T22a).
    pub fn watches(&self, conn: ConnId) -> bool {
        self.watchers.iter().any(|watcher| watcher.conn == conn)
    }

    /// `GameQuery` (E16 M5 T11): the server's answer for the seat's player ([`Self::query`]),
    /// `GameAnswer` with the number of its last message (the answer takes none and is not
    /// recorded, as `Record`), or its rejection, told as a command's. A hero's ways, the one answer
    /// that searches the whole map, are kept until the seat's next message (every command makes one),
    /// so that a seat that asks again and again costs one search a hero and command.
    fn ask(&mut self, conn: ConnId, seq: u32, query: GameQuery, out: &mut Vec<Outbound>) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        // Every seat's player is a viewer of the game.
        let n = self.viewers[player.index()].n;
        let of = match query {
            GameQuery::Ways { hero } => Some(hero),
            _ => None,
        };
        let (at, ways) = &mut self.viewers[player.index()].ways;
        if *at != n {
            ways.clear();
            *at = n;
        }
        let kept = of.and_then(|hero| ways.get(&hero)).cloned();
        match kept.map_or_else(|| self.query(player, query), Ok) {
            Ok(answer) => {
                if let (Some(hero), GameAnswer::Ways { ways: Some(_), .. }) = (of, &answer) {
                    let (_, ways) = &mut self.viewers[player.index()].ways;
                    ways.insert(hero, answer.clone());
                }
                out.push(reply(conn, &ServerMessage::GameAnswer { n, seq, answer }));
            }
            Err(code) => {
                let mut frames = Vec::new();
                self.reject(player, seq, code, &mut frames);
                self.route(frames, out);
            }
        }
    }

    /// The answer to `player`'s `query` in the running game (E16 M5 T11; in-process too): what the
    /// engine's own queries give the player now ([`map::game::answer`]: its hero's moves, its
    /// town's hall, its battle's targets), nothing of another player's (none for a player outside
    /// the game); it changes nothing. A puzzle with a map takes the map's pictures of its tiles in
    /// sight from the session's pictures, read at the view's place on the map, which only the
    /// server knows (E09 T81b2, decision 306: `h3_game::puzzle_origin`, `Puzzle::pictures`); a
    /// rumour of the map's own takes its text from the map's texts (E24 M6 T9), the scenario
    /// information the map's header the host gave (E24 L8b).
    ///
    /// # Errors
    ///
    /// `NotStarted` before the game started, as a command.
    pub fn query(&self, player: PlayerId, query: GameQuery) -> Result<GameAnswer, GameReject> {
        if !self.started {
            return Err(GameReject::NotStarted {});
        }
        let mut answer = map::game::answer(&self.state, self.rules, player, query);
        // rule: TWN-PUZ-002
        if let (
            GameAnswer::Puzzle {
                puzzle: Some(puzzle),
            },
            Some(painter),
        ) = (&mut answer, &self.painter)
            && let Some(origin) = h3_game::puzzle_origin(&self.state, self.rules)
        {
            let opened = h3_game::puzzle_opened(
                self.rules,
                h3_content::FactionId::from_raw(puzzle.faction),
                puzzle.pieces.0,
            );
            puzzle.pictures = painter.puzzle(puzzle, origin, &opened);
        }
        // rule: GAM-SCN-001
        if let (
            GameAnswer::Scenario {
                scenario: Some(scenario),
            },
            Some(painter),
        ) = (&mut answer, &self.painter)
        {
            scenario.map = painter.summary();
        }
        // rule: GAM-RUM-002
        if let (
            GameAnswer::Rumour {
                rumour: Some(rumour),
            },
            Some(painter),
        ) = (&mut answer, &self.painter)
        {
            painter.texts.rumour(rumour);
        }
        Ok(answer)
    }

    /// The frames for players in `frames` (a call's: [`GameSession::system`]'s in a game of
    /// connections), each to the connection that holds its player's seat; none for a seat no
    /// connection holds, whose record has it (E16 M5 T8a). Then each to every spectator, as its
    /// `GameWatched` (E16 M5 T22a; SRV-Q36: every player's view). In-process, none: the host
    /// holds every seat and delivers the frames itself, and nobody watches.
    pub fn route(&mut self, frames: Vec<GameOutbound>, out: &mut Vec<Outbound>) {
        for GameOutbound { to, frame, .. } in frames {
            let holder = self.taken().get(to.index()).and_then(|seat| seat.holder);
            for watcher in &mut self.watchers {
                out.push(watcher.watched(to, &frame));
            }
            if let Some(conn) = holder {
                out.push(Outbound {
                    to: conn,
                    frame,
                    close: false,
                });
            }
        }
    }

    /// The player whose seat `conn` holds.
    fn seat_of(&self, conn: ConnId) -> Option<PlayerId> {
        let mut seats = players().zip(self.taken());
        seats
            .find(|(_, seat)| seat.holder == Some(conn))
            .map(|(player, _)| player)
    }

    /// The seats connections take: none in-process, where the host holds them.
    fn taken(&self) -> &[SeatState] {
        match &self.seats {
            Seats::Host => &[],
            Seats::Taken(seats) => seats,
        }
    }

    /// The seats connections take, to change.
    fn taken_mut(&mut self) -> &mut [SeatState] {
        match &mut self.seats {
            Seats::Host => &mut [],
            Seats::Taken(seats) => seats,
        }
    }

    /// `player`'s command `command`, which the host vouches came from it, numbered `seq` by its
    /// client: applied as the player's (`Actor::Player`), then told (the module's order). A player
    /// outside the game is told nothing. The in-process host's: its number is only echoed, no
    /// resend is told from a new command (a seat's commands come through
    /// [`GameSession::handle`], E16 M5 T8b). Before the game started it
    /// is rejected `NotStarted`.
    ///
    /// # Errors
    ///
    /// Why the game rejected it (also told to the player); nothing changed.
    pub fn play(
        &mut self,
        player: PlayerId,
        seq: u32,
        command: GameCommand,
        out: &mut Vec<GameOutbound>,
    ) -> Result<(), GameReject> {
        self.walked.clear();
        let applied = self.apply(Origin::Host(Actor::Player(player)), command);
        self.answer(player, seq, applied, out)
    }

    /// The answer to `player`'s command numbered `seq`, as `applied` says: `GameAccepted` and
    /// what the command told, or its rejection.
    fn answer(
        &mut self,
        player: PlayerId,
        seq: u32,
        applied: Result<(GameCommand, Told<'r>), GameReject>,
        out: &mut Vec<GameOutbound>,
    ) -> Result<(), GameReject> {
        match applied {
            Err(code) => {
                self.reject(player, seq, code, out);
                Err(code)
            }
            Ok((command, told)) => {
                // The engine accepts only a player of the game's command.
                self.viewers[player.index()].post(
                    player,
                    |n| ServerMessage::GameAccepted { n, seq, command },
                    out,
                );
                self.tell(told, out);
                self.drive(out);
                Ok(())
            }
        }
    }

    /// `player`'s request numbered `seq` rejected with `code`, told to it alone (none to a player
    /// outside the game); nothing changed.
    fn reject(
        &mut self,
        player: PlayerId,
        seq: u32,
        code: GameReject,
        out: &mut Vec<GameOutbound>,
    ) {
        if let Some(viewer) = self.viewers.get_mut(player.index()) {
            viewer.post(
                player,
                |n| ServerMessage::GameRejected { n, seq, code },
                out,
            );
            // Its own rejections fill its record too (E16 M5 T7b's review).
            self.refresh(player, out);
        }
    }

    /// `player`'s fresh snapshot when its record needs one ([`Viewer::refresh`]), then its clock
    /// if there is one to tell (E16 M5 T16).
    fn refresh(&mut self, player: PlayerId, out: &mut Vec<GameOutbound>) {
        let viewer = &mut self.viewers[player.index()];
        let painter = self.painter.as_ref();
        if viewer.refresh(player, (&self.state, self.rules, painter), out) {
            let clock = self.clock.view(&self.state, player, self.started);
            viewer.tell_clock(player, (clock, self.clock.at), true, out);
        }
    }

    /// The system actor's command (`Actor::System`), from the host: applied, then its events and
    /// the turns told as a player's command's are, then the system's steps that are due (E16 M5
    /// T16: [`Self::drive`]).
    ///
    /// # Errors
    ///
    /// Why the game rejected it (told to nobody); nothing changed.
    pub fn system(
        &mut self,
        command: GameCommand,
        out: &mut Vec<GameOutbound>,
    ) -> Result<(), GameReject> {
        let (_, told) = self.apply(Origin::Host(Actor::System), command)?;
        self.tell(told, out);
        self.drive(out);
        Ok(())
    }

    /// The system actor's legal commands now (`h3_game::legal_commands`): an unowned battle
    /// side's while it is to act, else none.
    pub fn system_legal(&self) -> Vec<GameCommand> {
        h3_game::legal_commands(&self.state, self.rules, Actor::System)
            .iter()
            .map(map::game::command)
            .collect()
    }

    /// Hands the host's `computer` the unowned battle sides from now on (E16 M5 T10; a game of
    /// connections'): it is asked for the side's command whenever one is to act in the running
    /// game, each command applied and journaled as the system actor's and told as
    /// [`GameSession::system`]'s. With it the host's computer plays the handed-over colours' turns
    /// and decisions (E31 T5d1; ADR-0030 points 2, 8): the original's computer player in `variant`
    /// (E31 T6f2, AI-Q90; ADR-0030 point 14: `h3_game::computer::Variant::choose`, the host's for
    /// every colour, as `computer` is the same variant's battle seat), each colour from the stream
    /// of its seat under `seed` ([`StreamId::seat`] of its index; the host's secret, as the battle
    /// computer's), each command journaled as the colour's player's; their battle sides stay
    /// `computer`'s. A memory carries no variant: the host names one variant for a game's life (a
    /// restore's memories are its last hosting's). It plays
    /// at once if one is to act now: a restored game whose journal a crash cut between a seat's
    /// command and the computer's answers ([`GameSession::reopen`] re-runs the journal and asks no
    /// computer), its frames to `out` as [`GameSession::handle`]'s, its entries to drain.
    pub fn computer(
        &mut self,
        computer: Box<dyn Bot + Send>,
        seed: u64,
        variant: Variant,
        out: &mut Vec<Outbound>,
    ) {
        self.computer = Some(computer);
        self.variant = variant;
        for (index, mind) in (0..=u8::MAX).zip(&mut self.minds) {
            mind.stream = Some(Rng::for_stream(seed, StreamId::seat(index)));
        }
        let mut frames = Vec::new();
        self.drive(&mut frames);
        self.route(frames, out);
    }

    /// The system's commands while one is due in the running game, each told (E16 M5 T10, T16):
    /// whether it played any. In order, while the game runs, until none is due:
    ///
    /// 1. While a level-up holds the game, its default answer when the owner's time or turn ran
    ///    out, else the hand-over of a seat away its grace, the owner's or another's: the level-up
    ///    is never answered for want of another player (the user, 2026-12-29). Nothing else moves
    ///    then.
    ///    Else the retreat of a defender handed over in its battle (E24 M8 T10, GAM-END-010;
    ///    MCL-Q152), then the hand-over of a seat away its grace.
    /// 2. An unowned battle side to act, by the host's computer (none without one: the
    ///    in-process host plays the system actor itself).
    /// 3. A battle side to act that is the computer's, a player's whose turn or chess clock ran
    ///    out or whose commands in the battle reached the host's bound (E16 M5 T18): by the
    ///    computer, or Defend (else the first legal command) without one; a human's side as of a
    ///    human's (E24 M8 T6c, `auto::run_out`: its open question answered as its Cancel, else
    ///    without the question; never a leaving the human did not answer for).
    /// 4. A hidden battle's human side to act without an open question, in a game with a
    ///    computer (E24 M8 T6c, GAM-BAT-017; [`Self::hidden`]): the computer's command as the
    ///    player's, or its question told (no command; the battle waits for the answer).
    /// 5. A player whose turn ran out and who fights no battle: its walk in progress walked out
    ///    (its next step at once, no pace waited for: the original ends the turn once the hero
    ///    stands, L7's review, R-l7-4), else its first open decision's default answer, or its
    ///    turn's end when it has none. A handed-over colour's walk is stopped.
    /// 6. A walk in progress whose pace ran: its next step (E24's last task, L7, [`walking`]).
    ///
    /// In steps 1 and 5 a handed-over colour (`computer_plays`) is the host's computer player's
    /// first (E31 T5d1), whatever its timers: its command as the colour's player's, then the
    /// system's step should the engine refuse it or the computer have none (ADR-0030 point 3:
    /// never on the shipped maps), so that the game never waits for it; a step 5 for it while its
    /// turn runs.
    ///
    /// A battle choice the engine rejects is replaced by the side's first legal command it
    /// accepts, as a battle's bot's (`super::Session`): it accepts every legal command. At most
    /// [`DRIVE_STEPS`] steps (E16 M5 T20): the rest are due at the next reading
    /// ([`Self::deadline`]); the system's commands in one battle are bounded too (the module
    /// `bounds`: past them the game is void, and stops).
    fn drive(&mut self, out: &mut Vec<GameOutbound>) -> bool {
        let (mut played, mut moved, mut steps) = (false, true, 0);
        self.more = false;
        while moved && self.timed() {
            if steps == self.steps {
                self.more = true;
                break;
            }
            let Some(candidates) = self.due(out) else {
                break;
            };
            // None: a hidden battle's question was asked (E24 M8 T6c), no command; the rest goes
            // on.
            let asked = candidates.is_empty();
            moved = asked || (candidates.into_iter()).any(|command| self.act(command, out));
            played |= moved && !asked;
            steps += 1;
        }
        // A call cut at its bound goes on at once (`deadline`): its memories kept at the end.
        if !self.more {
            self.keep();
        }
        played
    }

    /// The system's next due step (the order [`Self::drive`] gives): its commands, the first the
    /// engine accepts to be applied (a battle's: the computer's choice, then the side's legal
    /// commands).
    fn due(&mut self, out: &mut Vec<GameOutbound>) -> Option<Vec<(Actor, h3_game::GameCommand)>> {
        let system = |command| (Actor::System, h3_game::GameCommand::System(command));
        if let Some(owner) = self.state.waiting_for() {
            let computer = self.computer_plays(owner);
            let state = &self.state;
            if self.clock.hold_out() || self.clock.turn_out(state, owner) || computer {
                let chosen = computer.then(|| self.choose(owner)).flatten();
                let answer = system(SystemCommand::Answer { player: owner });
                return Some(chosen.into_iter().chain([answer]).collect());
            }
            // A seat away its grace is handed over while a level-up holds the game: its owner (M7's
            // review), whose computer answers it then, or another, the owner still asked.
            let overdue = self.overdue();
            return overdue.map(|player| vec![system(SystemCommand::HandOver { player })]);
        }
        // A defender who left the game in its battle retreats (E24 M8 T10, GAM-END-010).
        let left = self.left.take();
        if let Some(player) = left.filter(|player| self.computer_plays(*player)) {
            let command = h3_battle::Command::Retreat;
            return Some(vec![system(SystemCommand::Battle { player, command })]);
        }
        if let Some(player) = self.overdue() {
            return Some(vec![system(SystemCommand::HandOver { player })]);
        }
        let state = &self.state;
        if let Some(computer) = self.computer.as_mut()
            && let Some(battle) = state.unowned_battle()
            && let Some(side) = battle.state().side_to_act()
        {
            let choices = choices(Some(computer), battle, self.rules, side);
            let command = |c| (Actor::System, h3_game::GameCommand::Battle(c));
            return Some(choices.into_iter().map(command).collect());
        }
        let players = players().take(self.viewers.len());
        for player in players.clone() {
            if let Some((battle, side)) = own_battle(state, player)
                && battle.state().side_to_act() == Some(side)
                && (self.clock.turn_out(state, player)
                    || self.clock.side_out(battle, side)
                    || self.counts.battle_out(player)
                    || self.computer_plays(player))
            {
                // A human's side as of a human's (E24 M8 T6c; MCL-Q110 (a), MCL-Q111 (a')).
                let human = state.human(player) == Some(true);
                let choices = match self.computer.as_mut() {
                    Some(computer) if human => {
                        let kept = &mut self.autos[player.index()];
                        auto::run_out(computer, kept, (battle, side), (state, self.rules), player)
                    }
                    computer => choices(computer, battle, self.rules, side),
                };
                let command = |command| SystemCommand::Battle { player, command };
                let commands = (choices.into_iter()).map(|c| system(command(c)));
                return Some(commands.collect());
            }
        }
        // A hidden battle's human side (E24 M8 T6c, GAM-BAT-017).
        if let Some(hidden) = self.hidden(out) {
            return Some(hidden);
        }
        let state = &self.state;
        let mut out = players.filter(|player| {
            self.clock.turn_out(state, *player)
                || (self.computer_plays(*player) && state.is_acting(*player))
        });
        let Some(player) = out.find(|player| state.battle(*player).is_none()) else {
            let player = self.walks.due()?;
            return Some(vec![system(SystemCommand::Step { player })]);
        };
        let step = system(
            if state.walk(player).is_some() && !self.computer_plays(player) {
                SystemCommand::Step { player }
            } else if state.has_decision(player) {
                SystemCommand::Answer { player }
            } else {
                SystemCommand::EndTurn { player }
            },
        );
        // A handed-over colour's turn is its computer's first (E31 T5d1).
        let chosen = self.computer_plays(player).then(|| self.choose(player));
        let chosen = chosen.flatten();
        Some(chosen.into_iter().chain([step]).collect())
    }

    /// The next command of the host's computer player for the handed-over colour `player` (E31
    /// T5d1, T6f2; ADR-0030 point 2): the host's variant's (`h3_game::computer::Variant::choose`)
    /// on its memory and its seat's stream, as the colour's player's; none before the host gave
    /// its seed ([`Self::computer`]) or when the computer has none. Its memory may change: it is
    /// kept at the end of the call ([`Self::keep`]).
    fn choose(&mut self, player: PlayerId) -> Option<(Actor, h3_game::GameCommand)> {
        let (state, rules, variant) = (&self.state, self.rules, self.variant);
        let mind = self.minds.get_mut(player.index());
        let chosen = mind.and_then(|mind| {
            let stream = mind.stream.as_mut()?;
            mind.kept = false;
            variant.choose(state, rules, player, &mut mind.memory, stream)
        });
        chosen.map(|command| (Actor::Player(player), command))
    }

    /// The system's or a computer player's `command` applied and told; whether the engine
    /// accepted it.
    fn act(
        &mut self,
        (actor, command): (Actor, h3_game::GameCommand),
        out: &mut Vec<GameOutbound>,
    ) -> bool {
        self.run(Origin::Host(actor), command, out).is_ok()
    }

    /// `origin`'s `command` applied and told; the engine's refusal of it.
    fn run(
        &mut self,
        origin: Origin,
        command: h3_game::GameCommand,
        out: &mut Vec<GameOutbound>,
    ) -> Result<(), GameCommandError> {
        let mut told = Told::of(self.rules, &command);
        self.execute(origin, command, &mut told)?;
        self.tell(told, out);
        Ok(())
    }

    /// Journals each colour's computer's memory the computer player was asked with since it was
    /// last kept (E31 T5d1, [`GameEntry::Memory`]), in player order: at the end of a
    /// [`Self::drive`] (the only place it is asked) that left no step due (a computer player's
    /// turn's end, an answer in another's turn; one cut at its bound goes on at once, mid-turn,
    /// where the memory is largest: up to 35 KB against about 300 B at a turn's end on Myth and
    /// Legend) and at the host's stop ([`Self::flush_time`]). A crash inside a cut
    /// turn restores the last kept (ADR-0030 point 5: one turn's destinations at most).
    fn keep(&mut self) {
        for (player, mind) in players().zip(&mut self.minds) {
            if !core::mem::replace(&mut mind.kept, true) {
                let memory = mind.memory.encode();
                self.entries.push(GameEntry::Memory(player, memory));
            }
        }
    }

    /// Whether the game runs: started and not void (its timers count, the system acts).
    const fn live(&self) -> bool {
        self.started && !self.counts.void()
    }

    /// Whether the game's timers count and the system acts (E16 M7 T2): it runs and is not over
    /// (an ended game's turns would run on: its players stay acting).
    const fn timed(&self) -> bool {
        self.live() && !self.over()
    }

    /// Whether its timers and its seats' stretches away count now (E24 M8, v168): it runs and
    /// somebody is there, a seat's connection or the in-process host. In a game nobody is in they
    /// stand, so that no colour goes to the computer for want of a player nobody waits for.
    fn counting(&self) -> bool {
        self.timed() && (matches!(self.seats, Seats::Host) || self.seated())
    }

    /// Whether the game is over (E16 M7 T2; GAM-END-007, the engine's `GameOver`): every command
    /// is refused, its timers stop, and its host verifies and archives it, then publishes or
    /// withholds its replay.
    pub const fn over(&self) -> bool {
        self.state.is_over()
    }

    /// The replay file's text, for the seats once the game is over (E16 M7 T2, ADR-0018 point 8,
    /// as a battle's `Session::publish_replay`): the host verified the game against its journal.
    /// With it a host's custom map's file as base64 text (E24 M8 T2c3b, [`crate::upload::encode`]),
    /// for the seats' `FetchMap`; none for a shipped map's or an offer's game.
    pub fn publish_replay(&mut self, replay: String, map: Option<String>) {
        self.replay = Published::Replay(replay);
        self.map = map;
    }

    /// The game did not verify against its journal (E16 M7 T2, as a battle's): its replay is
    /// withheld, and a `FetchReplay` after the end is rejected `Unverified`.
    pub fn withhold_replay(&mut self) {
        self.replay = Published::Withheld;
    }

    /// The game verified, but its host keeps a save of it, from which it may go on (E24 M8, v168):
    /// its replay, which holds every secret of the game, is held back, and a `FetchReplay` after the
    /// end is rejected `SaveKept`.
    pub fn hold_replay(&mut self) {
        self.replay = Published::Held;
    }

    /// Whether the game is void (E16 M5 T20, SRV-Q35): the system's commands in one battle reached
    /// the host's bound ([`CommandBounds::system_per_battle`]) with the battle still open, a
    /// battle both of whose sides it plays that its computer did not end. It applies, drives and
    /// times nothing more; a game of connections' host ends it, as a battle past its limit of
    /// commands. A restore whose journal ends at that command is void again.
    pub const fn void(&self) -> bool {
        self.counts.void()
    }

    /// The host's clock reads `now`, in milliseconds (E16 M5 T16; one that goes back is ignored):
    /// call it before every other call, at the session's construction (its first reading counts
    /// nothing: a restore's downtime never counts) and at its [`GameSession::deadline`]. While
    /// the game runs and somebody is in it (v168) its running timers count the time since the last reading; each that runs out
    /// has the system act for its player (the module's clock), its frames to `out` (a game of
    /// connections' host routes them, [`GameSession::route`]); whatever changed in a player's
    /// clock otherwise is told to it. A step due when the game was restored (a crash between a
    /// timer's end and its steps) is taken now.
    pub fn elapse(&mut self, now: u64, out: &mut Vec<GameOutbound>) {
        let target = self.clock.at.map_or(now, |at| at.max(now));
        let mut at = *self.clock.at.get_or_insert(target);
        for viewer in &mut self.viewers {
            viewer.clock.1.get_or_insert(at);
        }
        self.drive(out);
        while at < target && self.counting() {
            let Some(end) = self.next_end() else {
                break;
            };
            let step = end.min(target - at);
            // A walk's time alone is no entry ([`walking`]).
            let timed = self.timers_end().is_some();
            self.advance(step);
            if timed {
                self.clock.pending = self.clock.pending.saturating_add(step);
            }
            at += step;
            self.clock.at = Some(at);
            if step == end {
                self.flush();
                self.drive(out);
            } else if self.clock.pending >= ELAPSED_EVERY_MS {
                self.flush();
            }
        }
        self.clock.at = Some(target);
        self.tell_clocks(out);
    }

    /// When the host's clock should next read (E16 M5 T16): the next end of a running timer, or
    /// the time counted reaching [`ELAPSED_EVERY_MS`] first; none while no timer runs (the game
    /// waits for a command, is not running, or nobody is in it) and before the clock's first reading. The last
    /// reading while the system's steps are still due (E16 M5 T20: a call took [`DRIVE_STEPS`]).
    pub fn deadline(&self) -> Option<u64> {
        let at = self.clock.at.filter(|_| self.timed())?;
        if self.more {
            return Some(at);
        }
        let end = self.next_end().filter(|_| self.counting())?;
        let journaled = ELAPSED_EVERY_MS.saturating_sub(self.clock.pending).max(1);
        Some(at.saturating_add(end.min(journaled)))
    }

    /// Journals the time the running timers counted since the last `Elapsed` entry (E16 M5 T17):
    /// a host that stops calls it after its last [`GameSession::elapse`], so that the restore
    /// counts the time up to the stop, not only up to the last journaling. Then each computer
    /// player's memory not kept yet (E31 T5d1: a turn its call's bound cut, [`Self::keep`]).
    pub fn flush_time(&mut self) {
        self.flush();
        self.keep();
    }

    /// The time counted since the last `Elapsed` entry, as one (none for none), then each seat's
    /// time away counted since its last `Absent` entry, as one (E16 M7 T3).
    fn flush(&mut self) {
        let pending = core::mem::take(&mut self.clock.pending);
        if pending > 0 {
            self.entries.push(GameEntry::Elapsed(pending));
        }
        if let Seats::Taken(seats) = &mut self.seats {
            for (player, seat) in players().zip(seats) {
                let ms = core::mem::take(&mut seat.pending);
                if ms > 0 {
                    self.entries.push(GameEntry::Absent(player, ms));
                }
            }
        }
    }

    /// The time to the next end of a running timer or of a seat's grace, or to a walk's next step
    /// (E24's last task, L7), while the game runs; none if nothing runs.
    fn next_end(&self) -> Option<u64> {
        let ends = self.timers_end().into_iter();
        ends.chain(self.walks.next_end()).min()
    }

    /// The time to the next end of a running timer or of a seat's grace (E16 M7 T3), while the
    /// game runs; none if nothing runs.
    fn timers_end(&self) -> Option<u64> {
        let grace = self.grace.unwrap_or_default();
        let seats = self.away().map(|player| self.taken()[player.index()].away);
        let graces = seats.filter_map(|away| grace.checked_sub(away).filter(|left| *left > 0));
        self.clock
            .next_end(&self.state)
            .into_iter()
            .chain(graces)
            .min()
    }

    /// The running timers and the stretches of the seats away count `ms` (the game runs).
    fn advance(&mut self, ms: u64) {
        let away: Vec<PlayerId> = self.away().collect();
        self.clock.advance(ms, &self.state);
        self.walks.advance(ms);
        for player in away {
            let seat = &mut self.taken_mut()[player.index()];
            seat.away = seat.away.saturating_add(ms);
            seat.pending = seat.pending.saturating_add(ms);
        }
    }

    /// The players whose seats' stretches away count now (E16 M7 T3, [`Self::hand_over_after`]):
    /// under a grace, while another seat is held, each seat no connection holds whose player is a
    /// human still in the game (the game runs: the callers' check).
    fn away(&self) -> impl Iterator<Item = PlayerId> + '_ {
        let counts = self.grace.is_some() && self.seated();
        let seats = players().zip(self.taken()).filter(move |_| counts);
        seats
            .filter(|(player, seat)| seat.holder.is_none() && self.in_play(*player))
            .map(|(player, _)| player)
    }

    /// Whether `player` is a human still in the game: one the host may hand over.
    fn in_play(&self, player: PlayerId) -> bool {
        self.state.human(player) == Some(true) && self.state.defeated(player).is_none()
    }

    /// The first player whose seat stayed away its grace (E16 M7 T3), a human still in the game,
    /// with somebody there to go on without it: the host hands it over.
    fn overdue(&self) -> Option<PlayerId> {
        let grace = self.grace.filter(|_| self.seated())?;
        let mut seats = players().zip(self.taken());
        let overdue = seats.find(|(player, seat)| seat.away >= grace && self.in_play(*player));
        overdue.map(|(player, _)| player)
    }

    /// Whether the host's computer plays `player`'s colour (E16 M7 T3): a game of connections'
    /// player handed over, whose turns and decisions the host's computer player plays (E31 T5d1;
    /// the system's steps without its seed: its turns ended at once, its decisions answered by
    /// their defaults) and whose battle sides the battle computer plays. The in-process host plays
    /// its players' commands itself.
    fn computer_plays(&self, player: PlayerId) -> bool {
        matches!(self.seats, Seats::Taken(_)) && self.state.human(player) == Some(false)
    }

    /// Each player told its clock if it changed otherwise than by counting down; one told no
    /// snapshot yet none (E24 M8 T5c1: a seat not joined before the start, whose record begins with
    /// its snapshot, which tells its clock).
    fn tell_clocks(&mut self, out: &mut Vec<GameOutbound>) {
        let live = self.counting();
        for (player, viewer) in players().zip(&mut self.viewers) {
            if viewer.n == 0 {
                continue;
            }
            let clock = self.clock.view(&self.state, player, live);
            viewer.tell_clock(player, (clock, self.clock.at), false, out);
        }
    }

    /// The most commands a player spent now of the host's bounds (E16 M5 T18): in its running
    /// turn, in its open battle, and the system's in the battle it commands (T20); the tests'
    /// measures of the defaults.
    #[cfg(test)]
    pub(crate) fn spent(&self) -> (u32, u32, u32) {
        self.counts.most()
    }

    /// A test's bound of one [`Self::drive`]'s steps in place of [`DRIVE_STEPS`] (E31 T5d1).
    #[cfg(test)]
    pub(crate) const fn drive_steps(&mut self, steps: u32) {
        self.steps = steps;
    }

    /// The memory of `player`'s computer (E31 T5d1): the tests' look at what a restore took.
    #[cfg(test)]
    pub(crate) fn memory(&self, player: PlayerId) -> Option<&Memory> {
        self.minds.get(player.index()).map(|mind| &mind.memory)
    }

    /// The game's state (the host's: the hashes, the end).
    pub const fn state(&self) -> &GameState {
        &self.state
    }

    /// What the game is made of.
    pub const fn manifest(&self) -> &GameManifest {
        &self.manifest
    }

    /// The replay in progress (E16 M5 T5b): the host renders it as the adventure replay.
    pub const fn journal(&self) -> &GameJournal {
        &self.journal
    }

    /// The entries made since the last drain, in order (E16 M5 T5b): the host makes them durable
    /// before it delivers the frames of the call that made them.
    pub fn drain_entries(&mut self) -> vec::Drain<'_, GameEntry> {
        self.entries.drain(..)
    }

    /// `player`'s record (E16 M5 T5b, record format v4): its header line ([`GameRecordHeader`]),
    /// then one line per numbered message it holds, the oldest first; `None` for a player outside
    /// the game.
    pub fn record(&self, player: PlayerId) -> Option<String> {
        let viewer = self.viewers.get(player.index())?;
        let header = GameRecordHeader {
            format: RECORD_FORMAT_VERSION,
            game: self.game,
            player: player.raw(),
            manifest: self.manifest.clone(),
            first: viewer.record.first(viewer.n),
        };
        Some(viewer.record.text(codec::encode_text(&header)))
    }

    /// `command` from `origin` mapped to the engine's, applied and journaled, in a game that runs:
    /// the command as applied, on the wire, and what it told.
    fn apply(
        &mut self,
        origin: Origin,
        command: GameCommand,
    ) -> Result<(GameCommand, Told<'r>), GameReject> {
        // A void game (E16 M5 T20) applies nothing more.
        if !self.live() {
            return Err(GameReject::NotStarted {});
        }
        // How long the seat's client shows a step of its walk (E24's last task, L7).
        if let (
            Origin::Seat(player, _),
            GameCommand::Adventure {
                command: AdventureCommand::Walk { step_ms, .. },
            },
        ) = (origin, &command)
            && self.state.walk(player).is_none()
        {
            self.walks.pace(player, *step_ms);
        }
        let command = map::game::command_to_engine(command)?;
        self.apply_engine(origin, command)
    }

    /// The engine's `command` from `origin` applied and journaled as [`Self::apply`]'s, the
    /// host's bounds checked first.
    fn apply_engine(
        &mut self,
        origin: Origin,
        command: h3_game::GameCommand,
    ) -> Result<(GameCommand, Told<'r>), GameReject> {
        // The host's bounds on a seat's commands (E16 M5 T18).
        if let Actor::Player(player) = origin.actor()
            && let Some(code) = self.counts.refuses(&self.state, player, &command)
        {
            return Err(code);
        }
        let echo = map::game::command(&command);
        let mut told = Told::of(self.rules, &command);
        self.execute(origin, command, &mut told)
            .map_err(map::game::reject)?;
        Ok((echo, told))
    }

    /// The engine's `command` from `origin` applied, its events and battles' ends to `sink`, and
    /// journaled (E16 M5 T8b: a seat's with its number, which the seat keeps with its echo).
    fn execute(
        &mut self,
        origin: Origin,
        command: h3_game::GameCommand,
        sink: &mut impl Sink,
    ) -> Result<(), GameCommandError> {
        let actor = origin.actor();
        // A command the host plays for a connection's seat (a hidden battle's; E24 M8 T6c).
        let played = matches!((origin, &self.seats), (Origin::Host(_), Seats::Taken(_)));
        // The side a battle command commands, for its chess clock's increment (E16 M5 T16): one
        // played for it took no time of its own (T9, R6-8).
        let commander = match (&command, actor) {
            (h3_game::GameCommand::Battle(_), Actor::Player(player)) => (!played).then_some(player),
            (h3_game::GameCommand::System(SystemCommand::Battle { player, .. }), _) => {
                Some(*player)
            }
            _ => None,
        };
        let commanded = commander
            .and_then(|player| own_battle(&self.state, player))
            .map(|own| (BattleKey::of(own), own.1));
        let counted = bounds::Counts::of(&self.state, actor, &command);
        // What passes a level-up's hold and answers nothing: its time goes on.
        let setting = matches!(
            command,
            h3_game::GameCommand::QuickCombat { .. }
                | h3_game::GameCommand::System(
                    SystemCommand::HandOver { .. } | SystemCommand::TakeOver { .. }
                )
        );
        h3_game::apply(&mut self.state, self.rules, actor, command.clone(), sink)?;
        // The time counted so far precedes the command, which may change what runs; it counted
        // in the state before it.
        self.flush();
        let by = match actor {
            Actor::Player(player) => Some(player),
            Actor::System => None,
        };
        self.clock.sync(&self.state, by, (commanded, setting));
        self.counts.sync(&self.state, counted);
        // The in-process host takes its walks' steps itself (L7).
        if matches!(self.seats, Seats::Taken(_)) {
            self.walks.sync(&self.state, stepped(&command));
        }
        self.sync_autos();
        self.left = match &command {
            h3_game::GameCommand::System(SystemCommand::HandOver { player }) => {
                own_battle(&self.state, *player)
                    .filter(|(_, side)| *side == BattleSide::Defender)
                    .map(|_| *player)
            }
            _ => None,
        };
        // The host's player handed over or defeated: another hosts (E24 M8 T8b).
        self.pass_host();
        let entry = match origin {
            Origin::Host(actor) => GameEntry::Command(actor, command.clone()),
            Origin::Seat(player, seq) => {
                let echo = map::game::command(&command);
                if let Some(seat) = self.taken_mut().get_mut(player.index()) {
                    seat.number(seq, echo);
                }
                GameEntry::Numbered(player, seq, command.clone())
            }
        };
        let accepted = (actor, command);
        self.journal
            .append(accepted, entry, &self.state, &mut self.entries);
        Ok(())
    }

    /// Every viewer gets the command's events as it may see them, its battle's last view when the
    /// command ended it, what it newly sees when its explored tiles grew, its open decision when it
    /// is not what it was last told (E24 M8 T3a), its own heroes' facts, armies and details that
    /// changed (E24 M8 T3c to T3e1), its quest log when it is not what it was last told (E12 T17)
    /// and a battle's snapshot when one opens for it; then each player that may act its turn.
    fn tell(&mut self, told: Told<'_>, out: &mut Vec<GameOutbound>) {
        let Told {
            events,
            ended,
            walker,
            ..
        } = told;
        let from = out.len();
        // Where a host plays players nobody watches (E24 L6).
        if self.viewers.iter().any(|viewer| viewer.unwatched) {
            self.walked.extend(events.iter().filter_map(step_told));
        }
        // A seat away at its player's end has not heard it (E24 M8 T8b).
        self.miss(&events);
        for (player, viewer) in players()
            .zip(&mut self.viewers)
            .filter(|(_, viewer)| !viewer.unwatched)
        {
            let engine_viewer = EngineViewer::Player(player);
            let events = told_events(
                (&self.state, self.rules, self.painter.as_ref()),
                &events,
                player,
            );
            // The battle its events start last: the snapshot after them is that battle's.
            let started = events.iter().rev().find_map(|e| match e {
                GameEvent::BattleStarted { heroes, tile, .. } => Some((*heroes, *tile)),
                _ => None,
            });
            // The fold ends a view's battle at its end (`GameObservation::fold`); the battle's
            // last view follows the events.
            let held = viewer.battle.filter(|held| {
                !(ended.iter()).any(|(owner, key, _)| *owner == player && key == held)
            });
            // Nothing seen of a walk's step the host took: nothing told, not even that there was one
            // (E24's last task, L7).
            let unseen = events.is_empty() && walker.is_some_and(|walker| walker != player);
            if !unseen {
                viewer.post(player, |n| ServerMessage::GameEvents { n, events }, out);
            }
            // Not where the same events started another since, whose own snapshot opens it; the
            // battle they started and ended (over before its first command: a siege's towers on a
            // lone weak stack) has no other (E24 M8 T8a).
            let last = ended.iter().filter(|(owner, key, _)| {
                *owner == player && started.is_none_or(|battle| key.wire() == battle)
            });
            for (_, _, observation) in last {
                let observation = observation.clone();
                viewer.post(player, |n| ServerMessage::Snapshot { n, observation }, out);
            }
            let now = explored(&self.state, player);
            // The grid, not its count (T7b's review): a count stays when as many tiles are
            // hidden as explored (once Cover of Darkness hides them, E09).
            if let (Some(since), Some(now)) = (&viewer.explored, &now)
                && since != now
            {
                let mut reveal = map::game::reveal(&self.state, self.rules, engine_viewer, since);
                if let Some(painter) = &self.painter {
                    painter.reveal(&mut viewer.told, &mut reveal.adventure);
                }
                viewer.post(player, |n| ServerMessage::GameReveal { n, reveal }, out);
            }
            viewer.explored = now;
            // Its decision's view, which no event carries whole (E24 M8 T3a, SRV-STUB-5 lifted):
            // when it is not what it was last told.
            let mut decision = map::game::decision(&self.state, self.rules, engine_viewer);
            if let Some(painter) = &self.painter {
                painter.texts.decision(&mut decision);
            }
            if decision != viewer.decision {
                viewer.decision.clone_from(&decision);
                viewer.post(player, |n| ServerMessage::GameDecision { n, decision }, out);
            }
            // Its own heroes' facts, which no event carries (E24 M8 T3c, `MCL-STUB-100` lifted):
            // those that are not what it was last told, derived again only when what they are
            // made of changed.
            let (mut facts, mut armies, mut details) = (Vec::new(), Vec::new(), Vec::new());
            if !viewer.facts.0.is_of(&self.state, self.rules, player) {
                let inputs = FactsInputs::of(&self.state, self.rules, player);
                let now = map::game::facts_from(self.rules, &inputs);
                facts = facts_changed(&viewer.facts.1, &now);
                // Its own heroes' armies that changed with them (E24 M8 T3d, `SRV-STUB-9`
                // lifted): a battle's survivors and the creatures joined at a slot no event names,
                // each hero's whole.
                armies = map::game::armies_changed(&viewer.facts.0, &inputs);
                // And their details (E24 M8 T3e1, `SRV-STUB-7`, `-8` lifted, `-6` for an own
                // hero): the spell points a new day restores, where an added artifact lands, the
                // levels a level-up's answer last offered, each hero's whole.
                details = map::game::details_changed(&viewer.facts.0, &inputs);
                viewer.facts = (inputs, now);
            }
            // Its open meeting's ally's hero's facts (E24 M6 T4b3a, GAM-TEM-003), after its own
            // heroes': when they are not what it was last told; the meeting's close ends them
            // in the fold, told nothing.
            let met = map::game::met_facts(&self.state, self.rules, engine_viewer);
            if met != viewer.met {
                facts.extend(met.iter().map(|(hero, now)| FactsTold {
                    hero: *hero,
                    facts: Some(now.clone()),
                }));
                viewer.met = met;
            }
            if !facts.is_empty() {
                viewer.post(player, |n| ServerMessage::GameFacts { n, facts }, out);
            }
            if !armies.is_empty() {
                viewer.post(player, |n| ServerMessage::GameArmies { n, armies }, out);
            }
            if !details.is_empty() {
                viewer.post(player, |n| ServerMessage::GameDetails { n, details }, out);
            }
            // Its quest log (E12 T17, v136; ADV-QST-011), after its own heroes' details: when it
            // is not what it was last told, by anyone's command (another player's completion
            // removes a quest from it with no event told to it).
            let quests = map::game::quests(&self.state, self.rules, engine_viewer);
            if quests != viewer.quests {
                viewer.quests.clone_from(&quests);
                viewer.post(player, |n| ServerMessage::GameQuests { n, quests }, out);
            }
            let open = own_battle(&self.state, player);
            let key = open.map(BattleKey::of);
            // By its identity (E16 M5 T12): a battle started for the player while its first is
            // open is queued behind it, and the first's view is held already.
            if let Some((battle, side)) = open
                && key != held
            {
                let observation = map::observe(battle.state(), self.rules.battle(), side);
                viewer.post(player, |n| ServerMessage::Snapshot { n, observation }, out);
            }
            viewer.battle = key;
            let painter = self.painter.as_ref();
            let fresh = viewer.refresh(player, (&self.state, self.rules, painter), out);
            let clock = self.clock.view(&self.state, player, self.started);
            viewer.tell_clock(player, (clock, self.clock.at), fresh, out);
        }
        for told in &mut out[from..] {
            told.command = self.journal.accepted;
        }
        self.turns(out);
    }

    /// Each player that may act gets its turn.
    fn turns(&mut self, out: &mut Vec<GameOutbound>) {
        for player in players().take(self.viewers.len()) {
            if !self.viewers[player.index()].unwatched {
                self.turn(player, out);
            }
        }
    }

    /// If `player` may act, its legal commands but those the host's bounds refuse (E16 M5 T18)
    /// and, while its battle side is to act, the spells its hero may cast; nothing once its turn
    /// ran out (T19 in a battle; E24 M8 T9, R6-6, after it too): the system plays what is left of
    /// it, a battle's side the computer's, its level-ups' default answers, its end; nor in a
    /// battle once its side's chess clock did.
    fn turn(&mut self, player: PlayerId, out: &mut Vec<GameOutbound>) {
        if let Some((legal, castable)) = self.legal(player) {
            self.viewers[player.index()].post(
                player,
                |n| ServerMessage::GameTurn { n, legal, castable },
                out,
            );
        }
    }

    /// What `player`'s `GameTurn` holds now ([`Self::turn`]), if it may act: its legal commands
    /// and the spells its hero may cast.
    fn legal(&self, player: PlayerId) -> Option<(Vec<GameCommand>, Vec<u16>)> {
        let (state, counts) = (&self.state, &self.counts);
        // A colour handed over is the computer's (E16 M7 T3).
        // A side the host plays, or one waiting for its question's answer (E24 M8 T6c).
        if self.computer_plays(player)
            || self.hosted(player)
            || self.clock.turn_out(state, player)
            || own_battle(state, player)
                .is_some_and(|(battle, side)| self.clock.side_out(battle, side))
        {
            return None;
        }
        let legal: Vec<GameCommand> =
            h3_game::legal_commands(state, self.rules, Actor::Player(player))
                .iter()
                .filter(|command| counts.refuses(state, player, command).is_none())
                .map(map::game::command)
                .collect();
        if legal.is_empty() {
            return None;
        }
        let castable = own_battle(&self.state, player)
            .filter(|(battle, side)| battle.state().side_to_act() == Some(*side))
            .map(|(battle, side)| map::castable(battle.state(), self.rules.battle(), side))
            .unwrap_or_default();
        Some((legal, castable))
    }
}

/// A seat's word that its screen has begun something, as its message names it.
#[derive(Debug, Clone, Copy)]
enum Word {
    /// Its player's turn of the day.
    Turn(u32),
    Screen(BegunScreen),
}

/// A battle on the map as a viewer holds it (E16 M5 T12, *provisional*): its heroes by side and
/// its tile, as `BattleStarted` names it; a hero is in one battle at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BattleKey {
    heroes: [Option<HeroId>; 2],
    tile: Pos,
}

impl BattleKey {
    /// The key of an open battle, with the side the viewer owns there.
    fn of((battle, _): (&OpenBattle, BattleSide)) -> Self {
        Self::open(battle)
    }

    /// The battle as `BattleStarted` names it on the wire.
    fn wire(&self) -> ([Option<u16>; 2], crate::wire::game::Pos) {
        let heroes = self.heroes.map(|hero| hero.map(HeroId::raw));
        (heroes, map::game::pos(self.tile))
    }

    /// The key of an open battle.
    const fn open(battle: &OpenBattle) -> Self {
        Self {
            heroes: battle.heroes(),
            tile: battle.tile(),
        }
    }
}

/// The commands the computer plays for `side` of `battle`, to act: its choice (Defend without a
/// computer: the in-process host's), then the side's legal commands, for a choice the engine
/// rejects.
fn choices(
    computer: Option<&mut Box<dyn Bot + Send>>,
    battle: &OpenBattle,
    rules: &GameRuleset,
    side: BattleSide,
) -> Vec<h3_battle::Command> {
    let (ruleset, mut legal) = (rules.battle(), LegalCommands::new());
    h3_battle::legal_commands(battle.state(), ruleset, side, &mut legal);
    let choice = computer.map_or(h3_battle::Command::Defend, |computer| {
        computer.command(battle.state(), ruleset, side, &legal)
    });
    core::iter::once(choice)
        .chain(legal.iter().copied())
        .collect()
}

/// The own heroes' facts `observation` holds (E24 M8 T3c), by hero: what its viewer was told of them
/// by it; all it holds but those of its open meeting's ally's hero `met` (E24 M6 T4b3a), told
/// apart.
fn own_facts(
    observation: &GameObservation,
    met: Option<&(u16, HeroFacts)>,
) -> Vec<(u16, HeroFacts)> {
    let met = met.map(|&(hero, _)| hero);
    (observation.heroes.iter())
        .filter(|info| Some(info.id) != met)
        .filter_map(|info| info.facts.clone().map(|facts| (info.id, facts)))
        .collect()
}

/// The engine's `events` as `player`'s `GameEvents` tells them: as it may see them
/// (`map::game::events`), its score and the town that ended the game with the game's end (E10
/// T10c, v100; E24 M8 T10, v163), the map's texts they
/// show (E24 M8 T3b, MCL-Q62 (a)) and since E12 T34b each world view it is shown ([`viewed`]); a
/// command's and the game's start's alike (E09 T92a).
fn told_events(
    (state, rules, painter): (&GameState, &GameRuleset, Option<&Painter>),
    events: &[h3_game::GameEvent],
    player: PlayerId,
) -> Vec<GameEvent> {
    let projected = map::game::events(events, EngineViewer::Player(player));
    let mut events = map::game::ended(
        projected,
        (state.score(player), state.end_town(rules, player)),
    );
    if let Some(painter) = painter {
        painter.texts.events(&mut events);
    }
    viewed((state, rules, painter), &mut events, player);
    events
}

/// Each world view `events` show `player` built (E12 T34b, v147; ADV-INF-010, ADV-INF-011, E12
/// decision 76): the engine's `WorldViewed` holds no view, so the session builds it from the game
/// after the command (`h3_adventure::AdventureState::world_view` of the player, the spell and the
/// mastery; the cast changed nothing it reads), with the map's pictures of the ground it shows
/// when the host gave them ([`Painter::world`]). Kept by nobody.
// rule: ADV-INF-010, ADV-INF-011
fn viewed(
    (state, rules, painter): (&GameState, &GameRuleset, Option<&Painter>),
    events: &mut [GameEvent],
    player: PlayerId,
) {
    for event in events {
        let GameEvent::Adventure {
            event:
                AdventureEvent::WorldViewed {
                    spell,
                    mastery,
                    view,
                    ..
                },
        } = event
        else {
            continue;
        };
        let effect = map::game::world_effect(*spell);
        let adventure = state.adventure();
        let parts = (rules.core(), rules.adventure());
        let built = adventure.world_view(parts, player, (effect, *mastery));
        *view = map::game::world_view(&built, adventure.map());
        if let Some(painter) = painter {
            view.pictures = painter.world(&built);
        }
    }
}

/// `player`'s battle, its first open decision's, with the side it owns there (it owns one: the
/// decision is its own).
fn own_battle(state: &GameState, player: PlayerId) -> Option<(&OpenBattle, BattleSide)> {
    state
        .battle(player)
        .and_then(|battle| battle.side_of(player).map(|side| (battle, side)))
}

/// `player`'s explored grid now; none for a player outside the game.
fn explored(state: &GameState, player: PlayerId) -> Option<BitGrid> {
    state.adventure().explored(player).cloned()
}

/// The players by index, as many as the game has (at most 256: `PlayerId`'s range).
fn players() -> impl Iterator<Item = PlayerId> + Clone {
    (0..=u8::MAX).map(PlayerId::new)
}
