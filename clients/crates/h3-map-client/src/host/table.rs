//! The game on the in-process host's table (E24 L2, `docs/epics/E24-design-last.md` §9.20): the
//! session, what the host keeps of its players and the computers that play the colours no human
//! holds ([`Table`]). [`Table::run`] plays every step that is not a human's, in the window's loop or
//! on a thread of its own (`super::away`): the table goes there whole, so both play the same.
//!
//! - **The computers** ([`h3_sim::computer::Host`], E31): one host for the game's life with every
//!   colour no human holds and the neutral seat (a battle's unowned side), all in the game's variant
//!   (`crate::computers::Computers`). Their streams are their own, never the game's
//!   ([`h3_sim::computer::Host::reseed`]): begun anew after every command of a human's, by the
//!   game's seed and the number of the commands it accepted ([`Table::reseed`]). So a save needs the
//!   variant and the memories alone, and a game loaded goes on as the one it was saved from.
//! - **Nobody** (`crate::computers::By::Nobody`, the harness's): each computer's turn ended at once,
//!   as every one was before (E24 M5 T3a), its battle sides and the unowned ones by the faithful
//!   battle AI on the host's own stream: the scripted games kept since then play the same.
//! - A colour's step the game refuses, or a turn with no step (none expected, ADR-0030 point 3): its
//!   open decision's default answer, else its End Turn.

use h3_battle_ai::{Decision as Choice, Leaving, Sight};
use h3_battle_client::live::Question;
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::computer::Hourglass;
use h3_game::{Actor, GameRuleset};
use h3_kernel::{Rng, StreamId};
use h3_map::model::Pos;
use h3_map_view::engine::HostTurn;
use h3_protocol::codec;
use h3_protocol::map::game::command as wire_of;
use h3_protocol::record::MAX_LINE;
use h3_protocol::session::game::{GameOutbound, GameSession};
use h3_protocol::wire::game::{GameCommand, GameReject, SystemCommand};
use h3_protocol::wire::{Command, ServerMessage};
use h3_sim::adventure::Seat;
use h3_sim::computer;

use super::{Auto, AutoPlayed, SIDE_STEPS, Told};
use crate::computers::{By, Computers, seeded};

/// The most steps [`Table::run`] plays before it gives up (*provisional*): the computers' turns
/// between two humans' take far fewer (a turn of a computer's ends within
/// `h3_sim::computer::turn_bound`'s commands).
const STEPS: usize = 1 << 22;

/// A player as the in-process host knows it: its colour, whether a human plays it (else the
/// computers do), and the commands it may give now as its last `GameTurn` listed them (none since a
/// `GameEvents` else), read from the frames the host told (a hosted computer is told none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Party {
    pub colour: u8,
    pub human: bool,
    pub legal: Option<Vec<GameCommand>>,
}

/// What the in-process host keeps of a human's side in the player's open battle (E24 M8 T6c,
/// design-m8 §8.39, *provisional*: the server's `session::game::auto`'s): the side's retreat facts
/// (`GameState::battle_retreat_facts` at the host's first decision there: nothing they read
/// changes during a battle; the default without a hero), whether a hidden battle may still ask
/// Auto Combat's question (the original's +0x1402F; a shown battle's is its seat's), the question
/// open. Dropped once the player has no battle ([`Table::run`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kept {
    facts: RetreatFacts,
    may_ask: bool,
    open: Option<Question>,
}

/// The hourglass of `player`'s turn on `day` (E24 L6, MCL-Q43 (a); `h3_game::computer::Hourglass`)
/// and the level told last.
struct Glass {
    player: PlayerId,
    day: u32,
    hourglass: Hourglass,
    told: Option<u8>,
}

impl Glass {
    /// The level now where it is not the one told last.
    fn risen(&mut self) -> Option<u8> {
        let level = self.hourglass.level();
        (self.told.replace(level) != Some(level)).then_some(level)
    }
}

/// The game hosted in-process and what the host keeps of it.
pub(super) struct Table<'r> {
    pub session: GameSession<'r>,
    pub rules: &'r GameRuleset,
    /// Each player, by player.
    pub players: Vec<Party>,
    /// The host's last command's number (the in-process host's are only echoed; a battle seat's
    /// commands keep the seat's own, E24 M5 T6a).
    seq: u32,
    /// The game's seed.
    seed: u64,
    /// The original's battle AI's stream for the human sides Auto Combat plays and, with nobody at
    /// the computers' colours, for every side no human plays (E24 M5 T6a, *provisional*): the game's
    /// seed's `StreamId::AGENT`, apart from the engine's streams and the views' picks.
    sides: Rng,
    /// The computers; none: nobody plays their colours.
    computers: Option<computer::Host>,
    /// What it keeps of each human's side in its open battle, by player (E24 M8 T6c, [`Kept`]).
    kept: Vec<Option<Kept>>,
    /// The computers' last run ended with nothing of theirs to do, and nobody played anything since
    /// (R-l2-8): they are asked again after the next command alone (a human may think for minutes in
    /// a battle or over a level-up in a computer's turn, and each asking builds a world).
    idle: bool,
    /// The hourglass of the computer's turn under way (E24 L6).
    glass: Option<Glass>,
    /// The tests' yes of the retreat test in a hidden battle while it may ask (E24 M8 T6c: a
    /// game's sides rarely retreat; the M5 T6d tests' yes put in by hand alike).
    /// By the player asked.
    #[cfg(test)]
    pub yes: fn(PlayerId) -> bool,
}

/// The seats of `players` the computers play: each colour no human holds, then a battle's unowned
/// side.
fn seats(players: &[Party]) -> Vec<Seat> {
    let colours = (0..=u8::MAX).zip(players).filter(|(_, p)| !p.human);
    colours
        .map(|(index, _)| Seat::Player(PlayerId::new(index)))
        .chain([Seat::Neutral])
        .collect()
}

/// The players the computers `by` play, whom the session tells nothing
/// ([`GameSession::unwatched`]); none where nobody plays them (their records are kept, as before).
pub(super) fn unwatched(by: By, players: &[Party]) -> Vec<PlayerId> {
    let hosted = matches!(by, By::Computer(_));
    let colours = (0..=u8::MAX).zip(players);
    colours
        .filter(|(_, p)| hosted && !p.human)
        .map(|(index, _)| PlayerId::new(index))
        .collect()
}

impl<'r> Table<'r> {
    /// The table of `session`, a game of `seed` of `players` whose colours no human holds
    /// `computers` play, their memories as a save kept them (one of another version of the
    /// computer player's, which does not read, begins afresh: ADR-0030 point 5).
    pub fn new(
        (session, seed): (GameSession<'r>, u64),
        rules: &'r GameRuleset,
        players: Vec<Party>,
        computers: &Computers,
    ) -> Self {
        let hosted = match computers.by {
            By::Nobody => None,
            By::Computer(variant) => {
                let mut host = computer::Host::new(seed, players.len(), &seats(&players), variant);
                for (colour, kept) in &computers.memories {
                    let player = players.iter().position(|p| p.colour == *colour);
                    if let Some(player) = player.and_then(|i| u8::try_from(i).ok())
                        && let Ok(memory) = h3_game::computer::Memory::decode(kept)
                    {
                        host.remember(PlayerId::new(player), memory);
                    }
                }
                // The heroes whose turn comes are shown (E24 L6, MCL-Q45 (a)).
                host.show(true);
                Some(host)
            }
        };
        let mut table = Self {
            session,
            rules,
            kept: vec![None; players.len()],
            players,
            seq: 0,
            seed,
            sides: Rng::for_stream(seed, StreamId::AGENT),
            computers: hosted,
            idle: false,
            glass: None,
            #[cfg(test)]
            yes: |_| false,
        };
        table.reseed();
        table
    }

    /// Who plays the colours no human holds, with each computer's memory as it stands, for a save.
    pub fn computers(&self) -> Computers {
        let Some(host) = &self.computers else {
            return Computers::nobody();
        };
        let variant = host.variant_of(Seat::Neutral).unwrap_or_default();
        let memories = (0..=u8::MAX).zip(&self.players).filter_map(|(i, p)| {
            let memory = host.memory(PlayerId::new(i))?;
            Some((p.colour, memory.encode()))
        });
        Computers {
            by: By::Computer(variant),
            memories: memories.collect(),
        }
    }

    /// The host's streams begun anew by the number of the commands the game accepted
    /// ([`seeded`]), as every command of a human's leaves them; with nobody at the computers'
    /// colours they run on (as before).
    fn reseed(&mut self) {
        let Some(computers) = &mut self.computers else {
            return;
        };
        let accepted = self.session.journal().commands.as_ref().map_or(0, Vec::len);
        let seed = seeded(self.seed, accepted);
        computers.reseed(seed);
        // Apart from the neutral seat's, which is that seed's `StreamId::AGENT`.
        self.sides = Rng::for_stream(!seed, StreamId::AGENT);
    }

    /// Whether a computer's turn runs with no battle of a human's open on its screen and something of
    /// its to do ([`Self::idle`]): what a thread takes ([`super::away`]).
    pub fn thinks(&self) -> bool {
        let state = self.session.state();
        let players = || {
            (0..=u8::MAX)
                .map(PlayerId::new)
                .zip(self.players.iter().map(|p| p.human))
        };
        self.computers.is_some()
            && !self.idle
            && !state.is_over()
            && players().any(|(p, human)| !human && state.is_acting(p))
            && !players()
                .any(|(p, human)| human && state.battle(p).is_some_and(|b| !b.state().is_hidden()))
    }

    /// Every step that is not a human's, until one is to move, the game cannot go on or `stop` says
    /// so before the next: what each told to `told`.
    ///
    /// # Errors
    /// A frame does not read; a battle side's commands are all refused; the steps do not end.
    pub fn run(
        &mut self,
        stop: &dyn Fn(&Self) -> bool,
        told: &mut dyn FnMut(Vec<Told>),
    ) -> Result<(), String> {
        if self.computers.is_none() {
            let mut out = Vec::new();
            let ran = self.ended_at_once(&mut out);
            told(out);
            return ran;
        }
        if self.idle {
            return Ok(());
        }
        for _ in 0..STEPS {
            if stop(self) {
                return Ok(());
            }
            let mut out = Vec::new();
            let went = self.step(&mut out);
            if !out.is_empty() {
                told(out);
            }
            if !went? {
                self.forget();
                self.idle = true;
                return Ok(());
            }
        }
        Err("the computers' turns do not end".into())
    }

    /// One step that is not a human's: a computer's command, else a hidden battle's human side
    /// ([`Self::hidden`]), else a computer's turn with no command of its; none when a human is to
    /// move or the game is over.
    ///
    /// # Errors
    /// [`Self::run`]'s.
    fn step(&mut self, told: &mut Vec<Told>) -> Result<bool, String> {
        let state = self.session.state();
        let next = (self.computers.as_mut()).and_then(|host| host.next(state, self.rules));
        let Some((actor, command)) = next else {
            return Ok(self.hidden(told)? || self.overdue(told)?);
        };
        let played = match (actor, command) {
            (Actor::Player(player), h3_game::GameCommand::Battle(choice)) => {
                self.side_played(player, h3_protocol::map::command(choice), told)?
            }
            (Actor::Player(player), command) => {
                let (before, mut turn) = (told.len(), self.shown(player));
                if let Some(turn) = &mut turn {
                    turn.garrison = matches!(
                        command,
                        h3_game::GameCommand::Town(h3_game::TownCommand::Heroes { .. })
                    );
                }
                let refused = self.play(player, None, wire_of(&command), told)?.err();
                if let Some(turn) = turn.map(|turn| self.stepped(turn))
                    && turn != HostTurn::default()
                {
                    told.insert(before, Told::Turn(turn));
                }
                if let Some(code) = refused {
                    let colour = self.players[player.index()].colour;
                    eprintln!(
                        "h3-map-client: the computer's {command:?} for colour {colour} is \
                         refused: {code:?}"
                    );
                    return self.overdue(told);
                }
                true
            }
            (Actor::System, command) => self.system_played(&command, told)?,
        };
        if played {
            Ok(true)
        } else {
            Err("a battle side's commands are all refused".into())
        }
    }

    /// What it shows of the computer `player`'s turn before its next command (E24 L6): the
    /// hourglass's level where it changed, the heroes it chose since its last one; none out of its
    /// turn (an answer in another's).
    fn shown(&mut self, player: PlayerId) -> Option<HostTurn> {
        let host = self.computers.as_mut()?;
        let chosen = host.take_selected(player);
        let state = self.session.state();
        if !state.is_acting(player) {
            return None;
        }
        let (day, now) = (state.day(), &mut self.glass);
        match now {
            Some(glass) if (glass.player, glass.day) == (player, day) => {
                glass.hourglass.read(state, player, host.memory(player));
            }
            _ => {
                *now = Some(Glass {
                    player,
                    day,
                    hourglass: Hourglass::new(state, self.rules, player),
                    told: None,
                });
            }
        }
        Some(HostTurn {
            glass: now.as_mut().and_then(Glass::risen),
            chosen: chosen.iter().map(|hero| Some(hero.raw())).collect(),
            ..HostTurn::default()
        })
    }

    /// `turn` with the hourglass's levels after the steps of the command just played.
    fn stepped(&mut self, mut turn: HostTurn) -> HostTurn {
        for &(hero, to, left) in self.session.walked() {
            let risen = self.glass.as_mut().and_then(|glass| {
                glass.hourglass.stepped(hero, left);
                glass.risen()
            });
            let (x, y) = (u8::try_from(to.x), u8::try_from(to.y));
            if let (Ok(x), Ok(y), Some(level)) = (x, y, risen) {
                turn.steps.push((Pos { x, y, z: to.level }, level));
            }
        }
        turn
    }

    /// A computer that may act and gave no command: its turn ended, or its open decision answered
    /// with the engine's default; whether there was one.
    ///
    /// # Errors
    /// The game rejects that too; a frame does not read.
    fn overdue(&mut self, told: &mut Vec<Told>) -> Result<bool, String> {
        for (player, party) in (0..=u8::MAX).map(PlayerId::new).zip(&self.players) {
            let state = self.session.state();
            if party.human || state.battle(player).is_some() {
                continue;
            }
            let legal = h3_game::legal_commands(state, self.rules, Actor::Player(player));
            if legal.is_empty() {
                continue;
            }
            if legal.contains(&h3_game::GameCommand::EndTurn) {
                self.command(player, GameCommand::EndTurn {}, told)?;
                return Ok(true);
            }
            return self.answer_default(player, told);
        }
        Ok(false)
    }

    /// The system actor's battle `command` played, one the engine refuses replaced by the first of
    /// the side's legal commands it takes (as the session's own system steps); whether one was.
    ///
    /// # Errors
    /// A frame does not read.
    fn system_played(
        &mut self,
        command: &h3_game::GameCommand,
        told: &mut Vec<Told>,
    ) -> Result<bool, String> {
        let mut out = Vec::new();
        let mut played = self.session.system(wire_of(command), &mut out).is_ok();
        if !played {
            let legal = self.session.system_legal();
            played = (legal.into_iter()).any(|c| self.session.system(c, &mut out).is_ok());
        }
        self.tell(out, told)?;
        Ok(played)
    }

    /// The steps with nobody at the computers' colours (the harness's; E24 M5 T3a to M8): every
    /// battle side no human plays, a hidden battle's human sides after the others' (E24 M8 T6c: each
    /// of its commands may give the other side its turn again), then each computer's turn ended.
    ///
    /// # Errors
    /// [`Self::run`]'s.
    fn ended_at_once(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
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
        self.forget();
        self.turns_ended(told)
    }

    /// What it kept of the humans' sides of battles over (E24 M8 T6c, [`Kept`]) dropped.
    fn forget(&mut self) {
        let state = self.session.state();
        for (index, kept) in (0_u8..).zip(&mut self.kept) {
            if state.battle(PlayerId::new(index)).is_none() {
                *kept = None;
            }
        }
    }

    /// `player`'s `command`, numbered `seq` or by the host: played, its frames to `told`, a
    /// rejection's too; the streams begun anew after a human's ([`Self::reseed`]).
    ///
    /// # Errors
    /// A frame does not read.
    pub fn play(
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
        self.idle = false;
        let mut out = Vec::new();
        let played = self.session.play(player, seq, command, &mut out);
        if played.is_ok() && self.players.get(player.index()).is_some_and(|p| p.human) {
            self.reseed();
        }
        // A rejection is told to the player too.
        self.tell(out, told)?;
        Ok(played)
    }

    /// The next step of `player`'s walk in progress (E24's last task, L7, GAM-SYS-004), its frames to
    /// `told`; the streams begun anew as after a command of the player's.
    ///
    /// # Errors
    /// The game takes none; a frame does not read.
    pub fn step_walk(&mut self, player: PlayerId, told: &mut Vec<Told>) -> Result<(), String> {
        let step = GameCommand::System {
            command: SystemCommand::Step {
                player: player.raw(),
            },
        };
        let mut out = Vec::new();
        let stepped = self.session.system(step, &mut out);
        stepped.map_err(|why| format!("the walk takes no step: {why:?}"))?;
        // A battle it began has sides to play that are no human's hand's (the soak: under Quick Combat
        // the map waited for ever for a hidden one).
        self.idle = false;
        self.reseed();
        self.tell(out, told)
    }

    /// Whether a walk is in progress (L7): the original's walk reads no clock, so a turn whose time
    /// runs out in it ends after it.
    fn walks(&self) -> bool {
        let state = self.session.state();
        let mut players = (0..=u8::MAX).map(PlayerId::new).zip(&self.players);
        players.any(|(player, _)| state.walk(player).is_some())
    }

    /// The host's clock reads `now` (`GameSession::elapse`), the streams begun anew where it ended
    /// a turn; not in a walk, whose time the next reading counts.
    ///
    /// # Errors
    /// A frame does not read.
    pub fn elapse(&mut self, now: u64, told: &mut Vec<Told>) -> Result<(), String> {
        if self.walks() {
            return Ok(());
        }
        let mut out = Vec::new();
        let accepted = |s: &GameSession<'_>| s.journal().commands.as_ref().map(Vec::len);
        let before = accepted(&self.session);
        self.session.elapse(now, &mut out);
        if accepted(&self.session) != before {
            self.idle = false;
            self.reseed();
        }
        self.tell(out, told)
    }

    /// Auto Combat's request `auto` for `player`'s side, numbered `seq` or by the host
    /// ([`super::Host::auto`]).
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read.
    pub fn auto(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        auto: Auto,
        told: &mut Vec<Told>,
    ) -> Result<AutoPlayed, String> {
        // (An answer that plays nothing may still close a question the side waits on.)
        self.idle = false;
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

    /// `player`'s first open decision answered with the engine's default (H for a computer:
    /// `h3_game::default_answer`, the hosting layer's answer for a player who gives none; for a
    /// level-up the offer the original's choice takes; S for a human of a game with no window,
    /// `HotSeat::fought_out`, never in play: E24 M7's review, item 3) as its command numbered by the
    /// host, its frames to `told`; whether it had one. Nothing after it ([`Self::run`]'s).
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
        self.command(player, wire_of(&answer), told)?;
        Ok(true)
    }

    /// `player`'s `command`, numbered by the host, played; its frames to `told`.
    ///
    /// # Errors
    /// The game's rejection; a frame does not read.
    pub fn command(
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

    /// The battle sides no human plays, while one is to act: the unowned side's (E24 M5 T6a: a
    /// monster's, guards', a neutral's), each the system actor's command (`GameSession::system`),
    /// and a computer colour's (E24 M5 T8, F1, R1-3: a human's attack on it), each its player's
    /// command with the host's number (with nobody at the computers' colours); each chosen by the original's battle AI seeing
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
                None => self.system_played(&h3_game::GameCommand::Battle(choice), told)?,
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
        self.seq += 1;
        let seq = self.seq;
        let mut out = Vec::new();
        let command = |command| GameCommand::Battle { command };
        let mut played = (self.session)
            .play(player, seq, command(choice), &mut out)
            .is_ok();
        if !played {
            // By the engine: a hosted computer is told no turn.
            let state = self.session.state();
            let legal = h3_game::legal_commands(state, self.rules, Actor::Player(player));
            let legal: Vec<GameCommand> = legal.iter().map(wire_of).collect();
            played = (tried(choice, &legal).into_iter().skip(1))
                .any(|c| (self.session.play(player, seq, command(c), &mut out)).is_ok());
        }
        self.tell(out, told)?;
        Ok(played)
    }

    /// Each computer that may act has its turn ended (nobody plays its colour), until none may: an open
    /// decision of its answered first with the engine's default (E24 M5 T8, F1, R1-3: its hero's
    /// level-up after a human's attack it won, in the human's turn); one in a battle skipped (its
    /// side the host's, [`Table::sides`]).
    ///
    /// # Errors
    /// A computer may act but neither answer nor end its turn; the game rejects it; a frame does
    /// not read.
    fn turns_ended(&mut self, told: &mut Vec<Told>) -> Result<(), String> {
        // Each End Turn passes the turn on, each answer closes a decision: within these a human's
        // turn runs again.
        for _ in 0..SIDE_STEPS {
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
                    "colour {colour}: a computer that may act but neither answer nor end its turn"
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
    /// `stack_automatic` 0x474BF0), after the other sides' ([`Table::sides`]): each human's side to
    /// act with no question open decided as Auto Combat's turn with the hero's cast asked
    /// (0x422E5E) and the battle's `may_ask` ([`Table::auto_choice`]), played as the player's
    /// command with the host's next number ([`Table::auto_played`]); a question opens and is told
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
            Some(Ok(_)) if (self.yes)(player) && may_ask => Some(Err(Question::Retreat)),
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
    pub fn tell(&mut self, out: Vec<GameOutbound>, told: &mut Vec<Told>) -> Result<(), String> {
        for GameOutbound { to, frame, command } in out {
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
            told.push(Told::Frame(to, message, command));
        }
        Ok(())
    }

    /// The game's state (the measure of the seats' views: the tests', the soak's).
    pub fn state(&self) -> &h3_game::GameState {
        self.session.state()
    }
}

/// The commands Auto Combat tries in turn for its `choice` (E24 M5 T9b, design §5.42): the
/// choice; refused, Defend (the user's review, 2026-12-02: the original's Auto Combat has no
/// refused choice, and its place is never taken by a Retreat or a Surrender the human did not
/// answer for); then, *provisional* (none expected: the choices are checked), the player's other
/// legal battle commands but those two, in the engine's order, so that no turn waits on a
/// refusal. A computer colour's side in a human's battle the same ([`Table::sides`]: its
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
