//! The game's host behind the seats (E24 M8 T1b, `docs/epics/E24-design-m8.md` §8.2,
//! *provisional*): what a seat's client asks of the game's host and what the host tells it
//! ([`Host`]), and the in-process host the hot seat plays on ([`Local`]). Over a server (E24 M8
//! T4) a client holds one seat and a connection to the server is its host: it answers the same
//! calls, the frames it tells being the server's.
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
//!   gives it a wire: a decision's view ([`Host::decision`], `SRV-STUB-5`), a hero's facts
//!   ([`Host::facts`], `MCL-STUB-100`), a seat's view after its battle's end ([`Told::Ended`],
//!   `SRV-STUB-9`), a hero's army after a hire's purchases ([`Host::army`], `SRV-STUB-9`), Auto
//!   Combat ([`Host::auto`], MCL-Q98).
//! - **S**, the hot seat's own (one screen for several humans, no counterpart over a server):
//!   [`Local`]'s own methods, outside the trait: another human's level-up answered by its default
//!   ([`Local::answer_default`]), the starts as drawn and Restart's setup ([`Local::drawn`],
//!   [`Local::restarted`]), Save's game ([`Local::saved`]) and the game's replay
//!   ([`Local::replay`]).
//!
//! *Provisional* (T1b, agent decisions): the hot seat holds a [`Local`] and its seats' side calls
//! it through [`Host`] alone, the S reads through `Local`'s own methods (no generic client before
//! T4 has a second host); the host keeps each player's legal commands as its frames told them
//! (its own steps read them, as the seats' did before T1b); a seat's view after its battle's end is
//! told for every human whose frames of one call hold a `BattleEnded`, the seat taking it when the
//! battle was the one it held.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use h3_battle_ai::{Decision as Choice, Leaving, Sight};
use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameSetup, Viewer};
use h3_kernel::{Rng, StreamId};
use h3_map::RawMap;
use h3_protocol::codec;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::record::MAX_LINE;
use h3_protocol::session::game::{
    Allowance, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameSession,
    MapPictures, Spectators,
};
use h3_protocol::wire::game::{
    ArmyStack, Decision, GameAnswer, GameCommand, GameEvent, GameManifest, GameObservation,
    GameQuery, GameReject, HeroFacts, MapIdentity, TemplatePicture, TilePicture,
};
use h3_protocol::wire::{Command, Query, ServerMessage, Target, WireU64};
use h3_sim::adventure::replay::{MapRef, PlayerChoices, Replay, ReplayHeader};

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

/// The pictures of the map `raw` as the in-process host gives them to its session (E24 M8 T2b3a;
/// ADR-0020 point 8 as amended: a hot seat's session tells its views the map's pictures as a
/// server does): `h3_map::pictures`' layer in the protocol's terms, an event's and the Grail's
/// objects left untold (`h3_map::pictures::TemplatePicture::shown`). The server's
/// `whole::map_pictures` copied: a refactoring target (the user, E24 M8 T2b3a; not in E24), one
/// conversion once a crate may read both `h3-map` and `h3-protocol` (the protocol is pure and
/// reads no map file).
///
/// # Errors
/// [`h3_map::PicturesError`]: the map has no picture layer.
pub fn map_pictures(raw: &RawMap) -> Result<MapPictures, h3_map::PicturesError> {
    let layer = h3_map::pictures(raw)?;
    let tiles = (layer.tiles.iter())
        .map(|t| {
            TilePicture([
                t.terrain,
                t.view,
                t.river,
                t.river_dir,
                t.road,
                t.road_dir,
                t.flags,
            ])
        })
        .collect();
    let shown = |template: u32| {
        usize::try_from(template)
            .ok()
            .and_then(|t| layer.templates.get(t))
            .is_some_and(h3_map::pictures::TemplatePicture::shown)
    };
    let objects = (layer.objects.iter())
        .map(|o| shown(o.template).then_some(o.template))
        .collect();
    let templates = (layer.templates.into_iter())
        .map(|t| TemplatePicture {
            def: t.def,
            passable: t.passable,
            visitable: t.visitable,
            class: t.class,
            subclass: t.subclass,
            priority: t.priority,
        })
        .collect();
    Ok(MapPictures {
        tiles,
        templates,
        objects,
    })
}

/// What the host tells the seats, in the order it told it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// A frame for a player, decoded (W).
    Frame(PlayerId, ServerMessage),
    /// A human's view as the engine projects it right after one call's frames that held a
    /// `BattleEnded` for it (G, the in-process host's: `BattleEnded` carries no hero's survivors,
    /// so the fold keeps the armies as they were; stub: SRV-STUB-9). The seat takes it when the
    /// battle was the one it held, so that the view left at the turn's end starts the next turn
    /// right.
    Ended(PlayerId, GameObservation),
}

/// Auto Combat's request for a human's battle side (E24 M5 T6d, design §5.36; G: no wire for it,
/// MCL-Q98).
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

    /// The targets the rules allow `player`'s side for `query` in its battle (W; `GameQuery::Battle`
    /// over the wire): none without a battle of its, or a side of its there.
    fn targets(&self, player: PlayerId, query: Query) -> Option<Vec<Target>>;

    /// What the game is made of (W; `GameJoined`'s manifest): a record's header's.
    fn manifest(&self) -> &GameManifest;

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

    /// `player`'s first open decision but a battle as the engine projects it now (G: E24 M5 T4b,
    /// design §5.27: a visit's question's facts, a chest's gold and experience, a price); none
    /// without one. The fold of the seat's frames keeps no offer's or choice's view (stub:
    /// SRV-STUB-5).
    fn decision(&self, player: PlayerId) -> Option<Decision>;

    /// `player`'s own hero `hero`'s facts as the engine projects them now (G: E24 M6 T1b1,
    /// design §6.1; GAM-HER-004, GAM-HER-005), none for a hero not its own. The fold of the seat's
    /// frames keeps them as they were (stub: `MCL-STUB-100`).
    fn facts(&self, player: PlayerId, hero: u16) -> Option<HeroFacts>;

    /// `player`'s own hero `hero`'s army as the engine projects it now (G: E24 M6 T2b, design-m6
    /// §6.4: after a hire dialog's purchases), by slot; none for a hero not its own. The fold of
    /// the seat's frames places no creatures joined (stub: `SRV-STUB-9`).
    fn army(&self, player: PlayerId, hero: u16) -> Option<Vec<ArmyStack>>;

    /// Auto Combat's request `auto` for `player`'s side, numbered `seq` (G: E24 M5 T6d; no wire
    /// for it, MCL-Q98): its command played as the player's with that number, its frames to
    /// `told`, or a question to ask.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read.
    fn auto(
        &mut self,
        player: PlayerId,
        seq: u32,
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
    /// The map file as read (E24 M8 T2b3b2: the host's; its views read its objects' own texts
    /// from it until the wire tells them, `MCL-STUB-28`).
    raw: RawMap,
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
        let players = (game.setup.players.iter())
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
            players,
            seq: 0,
            sides: Rng::for_stream(game.seed, StreamId::AGENT),
            map,
            raw,
        };
        local.tell(out, told)?;
        Ok(local)
    }

    /// The map file the host began the game on, as read (E24 M8 T2b3b2: the host's own; its views
    /// read their objects' own texts from it until the wire tells them, `MCL-STUB-28`).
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
    /// (`h3_battle_ai::Decision::human`), seeing the whole battle as the unowned side's does
    /// (`Sight::AllSeeing`), from the host's stream: with `cast` its hero's cast first (none:
    /// the hero cast this round, cannot or decides not to); then the retreat test, whose yes asks
    /// the human Auto Combat's question while the battle `may_ask` (once a battle); else the
    /// stack's action. None without the player's battle.
    fn auto_choice(
        &mut self,
        player: PlayerId,
        cast: bool,
        may_ask: bool,
    ) -> Option<Result<Command, Question>> {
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
        .human();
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
    /// (the decision made again; the seat clears its `may_ask`); its OK the computer's leaving
    /// (`Decision::leaving`): the Retreat, or the offer, asked in turn; the offer's OK the
    /// Surrender, its Cancel the Retreat. None without the player's battle.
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
        .human();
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

    /// The session's frames `out` read, in order, to `told`, each player's legal commands kept;
    /// after them each human's view as the engine projects it now, for each whose frames held a
    /// `BattleEnded` ([`Told::Ended`]).
    ///
    /// # Errors
    /// A frame does not read; it is not a player of the game's.
    fn tell(&mut self, out: Vec<GameOutbound>, told: &mut Vec<Told>) -> Result<(), String> {
        let mut ended = Vec::new();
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
            if party.human && ends(&message) && !ended.contains(&to) {
                ended.push(to);
            }
            told.push(Told::Frame(to, message));
        }
        for player in ended {
            let view = observe(self.session.state(), self.rules, Viewer::Player(player));
            told.push(Told::Ended(player, view));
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

    fn settle(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        self.duels()?;
        self.sides(told)?;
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

    fn decision(&self, player: PlayerId) -> Option<Decision> {
        observe(self.session.state(), self.rules, Viewer::Player(player)).decision
    }

    fn facts(&self, player: PlayerId, hero: u16) -> Option<HeroFacts> {
        observe(self.session.state(), self.rules, Viewer::Player(player))
            .heroes
            .into_iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.facts)
    }

    fn army(&self, player: PlayerId, hero: u16) -> Option<Vec<ArmyStack>> {
        observe(self.session.state(), self.rules, Viewer::Player(player))
            .adventure
            .heroes
            .into_iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.own)
            .map(|own| own.army)
    }

    fn auto(
        &mut self,
        player: PlayerId,
        seq: u32,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        let choice = match auto {
            Auto::Turn { cast, may_ask } => self.auto_choice(player, cast, may_ask),
            Auto::Answer { asked, ok } => self.answered(player, asked, ok),
        };
        match choice {
            None => Ok(AutoPlayed::Nothing),
            Some(Err(question)) => Ok(AutoPlayed::Asked(question)),
            Some(Ok(command)) => self
                .auto_played(player, seq, command, told)
                .map(AutoPlayed::Played),
        }
    }
}

/// Whether `message` ends a battle (its `GameEvents` hold a `BattleEnded`).
pub(crate) fn ends(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.iter().any(|e| matches!(e, GameEvent::BattleEnded { .. })))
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
