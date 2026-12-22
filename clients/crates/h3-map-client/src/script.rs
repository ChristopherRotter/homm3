//! A hot seat's game played by a script (E24 M5 T7a, design §5.38; the user's cut of T7 at its
//! start: the whole game headless by a script of commands here, in the window by hand T7b): each
//! line a human's command, played through the hosted session ([`crate::hot_seat::HotSeat`]) as play plays it, so
//! that a whole game runs from the shell's setup to a day limit without a window, every command
//! the engine's to judge.
//!
//! - **A line** ([`parse`]): a command as `h3 adventure run --script` reads it (`<player>
//!   <command>`, the player the setup's index, the command as an adventure replay writes it:
//!   `h3_files::adventure::parse_command`), or one of two lines of the player's own:
//!   `<player> to <hero> <x,y,z>`, a walk as a click on the tile gives it (the engine's path of
//!   today's reach, `GameQuery::Moves`, as play's click: `h3_map_view::reach`), and
//!   `<player> auto`, the player's battle fought to its end by Auto Combat (as the battle
//!   panel's switch: the host plays each turn, its question's Cancel). Since E24 M8 T9 (R5-7) also
//!   `<player> say <text>`, a line in the chat of a server's game in the player's turn (`connect`
//!   sends it). Blank lines are skipped and
//!   a `#` starts a comment to the line's end. The system actor's commands are the host's (the
//!   computers' End Turns, the unowned battle side's turns, the clock's): a line of them is
//!   refused.
//! - **The turn** ([`play`]): a line's player must be the human in turn ([`Seats::turn`]: since
//!   E24 M5 T8 first the one whose level-up holds the game, a battle's defender that won); each
//!   command by [`Seats::play`], its End Turn too (since T8, F6, R6-1); the engine's refusal is
//!   a line's outcome, not the script's error (the game goes on, as play's does).
//! - **A battle** (a walk's or an answer's, E24 M5 T6): held by the host from the command that
//!   begins it, played through the battle client's seat as the window plays it
//!   (`Seats::battle`, `Seats::serve`; `h3_battle_client::game_seat::GameSeat`): while it is
//!   held, only its humans' battle commands (`<player> battle <command>`, the player the side's
//!   that acts) and Auto Combat's line are played; it is handed back at its end
//!   ([`Seats::returned`]).
//!
//! - **Over the wire** (E24 M8 T4b, design-m8 §8.17): the same lines through a seat of a server's
//!   game (`crate::remote::Online`, the seats generic over their host), each client its own
//!   player's: a line of its player waits for its turn (the other seats' commands and the server's
//!   computer come of their own accord, [`Host::wait`]), a battle line for its battle to begin and
//!   for its side's turn; a battle's commands numbered by the connection
//!   ([`Host::seat_number`]). Auto Combat's line is the server's to play (`GameAuto`, E24 M8 T6c).
//!
//! *Provisional* (T7a, agent decisions): the two lines of the player's own, a comment's `#`,
//! Auto Combat's question answered Cancel (the battle fought on: a game's battle never asks it
//! yet, ADV-STUB-9), the lines' wording; T4b's waits, each up to [`crate::remote::SILENCE`].

use h3_battle_client::battle::Remote;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand as EngineCommand};
use h3_protocol::wire::game::{AdventureCommand, GameAnswer, GameCommand, GameQuery, Pos};
use h3_protocol::wire::{Command, Event, Outcome, Seat, ServerMessage, Side};
use h3_view::record::Record;

use crate::host::Host;
use crate::hot_seat::Seats;
use crate::remote::SILENCE;

/// The most host passes a battle waits for its human's turn, or Auto Combat plays, before the
/// script gives up (*provisional*: a battle's turn comes within a few passes).
const PASSES: usize = 4_000;

/// What a script's line asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// An engine command of the player's, as an adventure replay writes it.
    Command(PlayerId, EngineCommand),
    /// The player's hero `hero` walked to `tile` as a click on it walks it: the engine's path
    /// there within today's reach.
    To {
        /// The player.
        player: PlayerId,
        /// The hero.
        hero: u16,
        /// The tile, on the hero's level.
        tile: Pos,
    },
    /// The player's battle fought to its end by Auto Combat.
    Auto(PlayerId),
    /// A line said in the chat to everyone in the player's turn (E24 M8 T9, R5-7: a server's
    /// game's, `crate::connect`'s to send).
    Say(PlayerId, String),
}

impl Step {
    /// The player whose line it is.
    #[must_use]
    pub const fn player(&self) -> PlayerId {
        match self {
            Self::Command(player, _)
            | Self::To { player, .. }
            | Self::Auto(player)
            | Self::Say(player, _) => *player,
        }
    }

    /// Whether it is a battle's line (a battle command, Auto Combat).
    #[must_use]
    pub const fn battle(&self) -> bool {
        matches!(
            self,
            Self::Auto(_) | Self::Command(_, EngineCommand::Battle(_))
        )
    }
}

/// A script's line: its number in the file (from 1) and its step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The line's number in the file, from 1.
    pub number: usize,
    /// What it asks.
    pub step: Step,
}

/// The script `text`'s lines, blank lines and comments skipped.
///
/// # Errors
/// A line that does not read (its number and text named); a line of the system actor's.
pub fn parse(text: &str) -> Result<Vec<Line>, String> {
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = raw.split_once('#').map_or(raw, |(line, _)| line).trim();
        if line.is_empty() {
            continue;
        }
        let bad = |why: &dyn std::fmt::Display| format!("line {number} `{line}`: {why}");
        let words: Vec<&str> = line.split_whitespace().collect();
        let player = |word: &str| {
            word.parse::<u8>()
                .map(PlayerId::new)
                .map_err(|_| bad(&"not a player's index"))
        };
        let step = match words.as_slice() {
            [p, "auto"] => Step::Auto(player(p)?),
            [p, "say", _, ..] => {
                let said = line.split_once("say").map_or("", |(_, said)| said.trim());
                Step::Say(player(p)?, said.to_owned())
            }
            [p, "to", hero, tile] => Step::To {
                player: player(p)?,
                hero: hero.parse().map_err(|_| bad(&"not a hero's id"))?,
                tile: pos(tile).ok_or_else(|| bad(&"not a tile `x,y,z`"))?,
            },
            _ => match h3_files::adventure::parse_command(line).map_err(|e| bad(&e))? {
                (Actor::Player(p), command) => Step::Command(p, command),
                (Actor::System, _) => {
                    return Err(bad(&"the system actor's command is the host's to play"));
                }
            },
        };
        lines.push(Line { number, step });
    }
    Ok(lines)
}

/// A tile written `x,y,z`.
fn pos(text: &str) -> Option<Pos> {
    let mut parts = text.split(',');
    let mut next = || parts.next().map(str::parse::<u16>);
    let (Some(Ok(x)), Some(Ok(y)), Some(Ok(level)), None) = (next(), next(), next(), next()) else {
        return None;
    };
    Some(Pos {
        x,
        y,
        level: u8::try_from(level).ok()?,
    })
}

/// What a script played: a line for its start, one for each of its lines and one for each
/// battle's end; and the counts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Played {
    /// The report's lines.
    pub lines: Vec<String>,
    /// The commands the engine accepted (a walk to a tile and an End Turn one each; a battle's
    /// Auto Combat its turns).
    pub accepted: usize,
    /// The commands it refused.
    pub refused: usize,
    /// The battles fought to their end.
    pub battles: usize,
}

/// The script's `lines` played in turn through `hot` (the module's rules); what they played.
///
/// # Errors
/// [`Run::step`]'s.
pub fn play<H: Host>(hot: &mut Seats<H>, lines: &[Line]) -> Result<Played, String> {
    let mut run = Run::start(hot);
    for line in lines {
        run.step(hot, line)?;
    }
    Ok(run.finish(hot, lines.len()))
}

/// A script played line by line (E24 M5 T7a): what it played so far and the battle's seat while
/// the host holds one, from one line to the next.
#[derive(Debug, Default)]
pub struct Run {
    played: Played,
    seat: Option<GameSeat>,
    /// How often the host's messages had begun anew when the seat was made ([`Seats::renewed`],
    /// E24 M8 T8a): one made before the last is of no battle held.
    renewed: u32,
}

impl Run {
    /// A run on `hot`'s game as it stands: its start's line.
    #[must_use]
    pub fn start<H: Host>(hot: &Seats<H>) -> Self {
        let mut run = Self::default();
        run.played
            .lines
            .push(format!("start: {}", crate::play::in_turn(hot)));
        run
    }

    /// What the run played so far.
    #[must_use]
    pub const fn played(&self) -> &Played {
        &self.played
    }

    /// The `line` played through `hot` (the module's rules); its report's lines added.
    ///
    /// # Errors
    /// A line of a player who is not a human of the game, or whose turn does not run (over the
    /// wire: does not come); a walk to a tile its hero does not reach today; a battle's line while
    /// none is held (over the wire: none begins), or another line while one is; the host's errors
    /// ([`Seats::play`]', [`Seats::serve`]'); a battle that waits past [`PASSES`] host passes.
    pub fn step<H: Host>(&mut self, hot: &mut Seats<H>, line: &Line) -> Result<(), String> {
        let (k, player) = (line.number, line.step.player());
        let colour = hot
            .seat(player)
            .filter(|s| s.human)
            .map(|s| s.colour)
            .ok_or_else(|| format!("line {k}: player {} is no human", player.index()))?;
        let at = |what: String| format!("line {k} (colour {colour}): {what}");
        // Over the wire a battle line waits for its battle to begin (E24 M8 T4b): another seat's
        // command or the server's computer begins it, never in the player's own turn, nor once the
        // game is over (E24 M8 T8a: a line whose battle ended before it waited for ever, since a
        // waiting seat keeps its connection).
        if line.step.battle() && self.seat.is_none() && hot.fighting().is_none() {
            waited(hot, |hot| {
                let own = hot.turn() == Some(player) || hot.owes(player);
                hot.fighting().is_some() || own || hot.result().is_some()
            })
            .map_err(&at)?;
            self.held(hot)?;
        }
        let (played, renewed) = (&mut self.played, &mut self.renewed);
        let outcome = match (&line.step, self.seat.as_mut()) {
            (Step::Auto(_), Some(seat)) => auto(hot, (seat, renewed), player, played),
            (Step::Command(_, EngineCommand::Battle(command)), Some(seat)) => {
                let command = h3_protocol::map::command(*command);
                fought(hot, seat, player, command, played)
            }
            (_, Some(_)) => Err("a battle is held: only its battle lines play".into()),
            (Step::Auto(_) | Step::Command(_, EngineCommand::Battle(_)), None) => {
                Err("no battle is held".into())
            }
            (step, None) => adventure(hot, player, step, played),
        }
        .map_err(&at)?;
        self.played.lines.push(at(outcome));
        self.held(hot)
    }

    /// `player`'s battle held fought to its end by the plain player (E24 M8 T4b, *provisional*:
    /// `connect`'s, for a battle its script has no line for and after its script; M5 T7a's lines
    /// were written with such a policy's help): each turn of its side its first Shoot, else its
    /// first Attack, else the Move that ends nearest one of the other side's stacks, else its
    /// first legal command; a question answered Cancel. A line for each command and one for the battle's end,
    /// as the script's.
    ///
    /// # Errors
    /// The host's or the seat's errors; past [`PASSES`] commands.
    pub fn fight<H: Host>(&mut self, hot: &mut Seats<H>, player: PlayerId) -> Result<(), String> {
        let colour = hot.seat(player).map_or(player.raw(), |s| s.colour);
        for _ in 0..PASSES {
            self.held(hot)?;
            let Some(seat) = self.seat.as_mut() else {
                return Ok(());
            };
            if seat.question().is_some() {
                seat.reply(false)?;
                continue;
            }
            let field = seat
                .record()
                .map(|r| enemies(r, acting(seat)))
                .unwrap_or_default();
            let Some(command) = seat.turn().map(|(legal, _)| strike(legal, &field)) else {
                continue;
            };
            let outcome = fought(hot, seat, player, command, &mut self.played)?;
            (self.played.lines).push(format!("plain (colour {colour}): {outcome}"));
        }
        Err(format!("the battle still runs after {PASSES} commands"))
    }

    /// What the run played, its last line the counts after `lines` lines and the day of the
    /// human whose turn runs.
    #[must_use]
    pub fn finish<H: Host>(mut self, hot: &Seats<H>, lines: usize) -> Played {
        // A seat of a server's game whose turn does not run: its own view's day (E24 M8 T4b).
        let seats = (0..=u8::MAX).take(8).map(PlayerId::new);
        let human = seats.filter_map(|p| hot.seat(p)).find(|s| s.human);
        let day = (hot.turn().and_then(|p| hot.seat(p)).or(human))
            .and_then(|s| s.view.as_ref())
            .map_or(0, |v| v.day);
        let played = &mut self.played;
        played.lines.push(format!(
            "{lines} lines: {} commands accepted, {} refused, {} battles; day {day}",
            played.accepted, played.refused, played.battles
        ));
        self.played
    }
}

/// A line outside a battle: the player's End Turn, its walk to a tile or its other command, the
/// human in turn's; its outcome.
fn adventure<H: Host>(
    hot: &mut Seats<H>,
    player: PlayerId,
    step: &Step,
    played: &mut Played,
) -> Result<String, String> {
    // Over the wire its turn comes when the others' turns ended (E24 M8 T4b).
    if hot.turn() != Some(player) && hot.fighting().is_none() {
        waited(hot, |hot| {
            hot.turn() == Some(player) || hot.fighting().is_some()
        })?;
    }
    let turn = hot.turn();
    if turn != Some(player) {
        let runs = turn
            .and_then(|p| hot.seat(p))
            .map_or_else(|| "no human's".into(), |s| format!("colour {}'s", s.colour));
        return Err(format!("not its turn ({runs} runs)"));
    }
    let command = match step {
        // E24 M5 T8 (F6, R6-1): played as any command, so that the engine's refusal (a decision
        // of the player's open) is the line's outcome, as play's End Turn is (F3, R3-1).
        Step::Command(_, EngineCommand::EndTurn) => {
            return Ok(match hot.play(player, GameCommand::EndTurn {})? {
                None => {
                    played.accepted += 1;
                    format!("End Turn; {}", crate::play::in_turn(hot))
                }
                Some(code) => {
                    played.refused += 1;
                    format!("End Turn: refused: {code:?}")
                }
            });
        }
        Step::Command(_, command) => h3_protocol::map::game::command(command),
        &Step::To { hero, tile, .. } => {
            let moves = match hot.query(player, GameQuery::Moves { hero }) {
                Some(GameAnswer::Moves { moves, .. }) => moves,
                _ => None,
            };
            let path = (moves.as_ref())
                .and_then(|m| m.path(tile))
                .filter(|path| !path.is_empty());
            let Some(path) = path else {
                // The nearest tile it reaches today (E24 M8 T4b: a script's walk written anew).
                let reached = moves.map(|m| m.tiles()).unwrap_or_default();
                let off = |p: Pos| p.x.abs_diff(tile.x).max(p.y.abs_diff(tile.y));
                let nearest = reached.iter().map(|&(p, _)| p).min_by_key(|&p| off(p));
                let nearest = nearest.map_or_else(String::new, |p| {
                    format!(" (its nearest today: {},{},{})", p.x, p.y, p.level)
                });
                return Err(format!(
                    "hero {hero} does not reach {},{},{} today{nearest}",
                    tile.x, tile.y, tile.level
                ));
            };
            GameCommand::Adventure {
                command: AdventureCommand::MoveHero { hero, path },
            }
        }
        Step::Auto(_) => return Err("no battle is held".into()),
        Step::Say(..) => return Err("no chat here: a server's game's alone".into()),
    };
    Ok(match hot.play(player, command)? {
        None => {
            played.accepted += 1;
            if hot.fighting().is_some() {
                "accepted; a battle begins".into()
            } else {
                "accepted".into()
            }
        }
        Some(code) => {
            played.refused += 1;
            format!("refused: {code:?}")
        }
    })
}

/// Waits until `until` holds of `hot` (E24 M8 T4b): over the wire the host's frames folded in as
/// they come ([`Host::wait`], [`Seats::listen`]); at once an error for a host that tells nothing of
/// its own accord (the in-process host: the line's own error follows).
///
/// # Errors
/// The host does not wait; nothing came within [`SILENCE`]; a frame does not fold; past
/// [`PASSES`] frames.
fn waited<H: Host>(hot: &mut Seats<H>, until: impl Fn(&Seats<H>) -> bool) -> Result<(), String> {
    for _ in 0..PASSES {
        if until(hot) {
            return Ok(());
        }
        if !hot.host().wait(SILENCE)? {
            return Ok(());
        }
        hot.listen()?;
    }
    Err(format!("still waiting after {PASSES} frames"))
}

impl Run {
    /// The battle's seat after a line: made for a battle the host began holding, brought to its
    /// human's next turn (its question, or its end); at its end the battle handed back and a line
    /// for it. Since E24 M8 T8a made again where the host's messages began anew under it (a
    /// server's restart, a record cut while the seat was away), of the battle open then.
    ///
    /// # Errors
    /// [`Seats::serve`]'s; the battle waits past [`PASSES`] passes.
    fn held<H: Host>(&mut self, hot: &mut Seats<H>) -> Result<(), String> {
        loop {
            if self.renewed != hot.renewed() {
                (self.renewed, self.seat) = (hot.renewed(), None);
            }
            if self.seat.is_none() && hot.fighting().is_some() {
                self.seat = hot.battle();
            }
            let Some(battle) = self.seat.as_mut() else {
                return Ok(());
            };
            ready(hot, battle, &mut self.played)?;
            if self.renewed == hot.renewed() {
                break;
            }
        }
        let Some(battle) = self.seat.as_ref().filter(|b| b.over()) else {
            return Ok(());
        };
        let result = battle
            .record()
            .and_then(|r| {
                r.messages.iter().find_map(|m| match m {
                    ServerMessage::GameEnded { result, .. } => Some(*result),
                    _ => None,
                })
            })
            .map_or_else(|| "no result".into(), outcome);
        self.played.battles += 1;
        let next = hot.returned();
        // Over the wire whose turn runs next depends on what came by now (E24 M8 T4b): untold.
        let next = match next {
            _ if !hot.host().whole() => String::new(),
            None => "; no human's turn runs".into(),
            Some(_) => format!("; {}", crate::play::in_turn(hot)),
        };
        (self.played.lines).push(format!("the battle ends: {result}{next}"));
        self.seat = None;
        Ok(())
    }
}

/// A battle's result in words.
fn outcome(result: Outcome) -> String {
    let side = |side: Side| match side {
        Side::Attacker => "the attacker",
        Side::Defender => "the defender",
    };
    match result {
        Outcome::Victory { side: s } => format!("{} wins", side(s)),
        Outcome::Draw {} => "a draw".into(),
        Outcome::Retreat { side: s } => format!("{} retreats", side(s)),
        Outcome::Surrender { side: s } => format!("{} surrenders", side(s)),
        Outcome::Forfeit { side: s } => format!("{} forfeits", side(s)),
        Outcome::NoShow {} => "no show".into(),
        Outcome::Unverified {} => "unverified".into(),
    }
}

/// Host passes until the battle's `seat` has its human's turn, a question, or its end, or the
/// host's messages began anew under it (E24 M8 T8a); the engine's refusals among them counted. A
/// drop planned inside a battle is made here ([`Seats::battle_dropped`]).
///
/// # Errors
/// [`Seats::serve`]'s; past [`PASSES`] passes.
fn ready<H: Host>(
    hot: &mut Seats<H>,
    seat: &mut GameSeat,
    played: &mut Played,
) -> Result<(), String> {
    let renewed = hot.renewed();
    for _ in 0..PASSES {
        hot.battle_dropped(&mut played.lines)?;
        played.refused += hot.serve(seat)?.len();
        let grew = seat.poll(0)?;
        let shows = seat.over() || seat.question().is_some() || seat.turn().is_some();
        if shows || hot.renewed() != renewed {
            return Ok(());
        }
        // Over the wire the other side's turns come of their own accord (E24 M8 T4b); a pass that
        // brought something first serves what it asks (its turn's targets).
        if !grew {
            hot.host().wait(SILENCE)?;
        }
    }
    Err(format!("the battle waits past {PASSES} host passes"))
}

/// The battlefield's columns: a hex is its row's times this plus its column.
const COLUMNS: u8 = 17;

/// The battlefield's hexes.
const HEXES: usize = 187;

/// The plain player's battle command among `legal` (E24 M8 T4b, [`Run::fight`]): its first
/// Shoot, else its first Attack, else the Move that ends the fewest steps around `field`'s
/// obstacles from one of its enemies (the first of those nearest), else its first command.
fn strike(legal: &[Command], field: &Field) -> Command {
    let first = |f: fn(&Command) -> bool| legal.iter().find(|c| f(c)).copied();
    let steps = steps(field);
    let near = |command: &Command| match *command {
        Command::Move { to } => steps.get(usize::from(to)).copied(),
        _ => None,
    };
    let closer = || {
        let mut moves = legal.iter().filter_map(|c| Some((near(c)?, *c)));
        let least = moves.clone().map(|(d, _)| d).min()?;
        moves.find(|&(d, _)| d == least).map(|(_, c)| c)
    };
    first(|c| matches!(c, Command::Shoot { .. }))
        .or_else(|| first(|c| matches!(c, Command::Attack { .. })))
        .or_else(closer)
        .or_else(|| legal.first().copied())
        .unwrap_or(Command::Defend {})
}

/// What the plain player aims by (E24 M8 T4b): the hexes of its enemies' living stacks and the
/// obstacles' hexes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Field {
    foes: Vec<u8>,
    obstacles: Vec<u8>,
}

/// The field as the battle `record` shows it to `side`: its last `Snapshot`'s obstacles and the
/// other side's living stacks, moved by the `Moved` and `Teleported` events after it, gone once
/// struck for as many kills as they had.
fn enemies(record: &Record, side: Side) -> Field {
    let messages = &record.messages;
    let last = messages
        .iter()
        .rposition(|m| matches!(m, ServerMessage::Snapshot { .. }));
    let Some(ServerMessage::Snapshot { observation, .. }) = last.map(|i| &messages[i]) else {
        return Field::default();
    };
    let mut foes: Vec<(u8, u8, u32)> = (observation.stacks.iter())
        .filter(|s| s.alive && s.side != side)
        .map(|s| (s.id, s.hex, s.count))
        .collect();
    let after = messages[last.unwrap_or(0)..].iter();
    let events = after.filter_map(|m| match m {
        ServerMessage::Events { events, .. } => Some(events),
        _ => None,
    });
    for event in events.flatten() {
        match *event {
            Event::Moved { stack, to, .. } | Event::Teleported { stack, to, .. } => {
                for foe in foes.iter_mut().filter(|f| f.0 == stack) {
                    foe.1 = to;
                }
            }
            Event::Struck { target, kills, .. } => {
                for foe in foes.iter_mut().filter(|f| f.0 == target) {
                    foe.2 = foe.2.saturating_sub(kills);
                }
            }
            _ => {}
        }
    }
    Field {
        foes: foes.into_iter().filter(|f| f.2 > 0).map(|f| f.1).collect(),
        obstacles: observation.obstacles.clone(),
    }
}

/// Each hex's steps from the nearest of `field`'s foes around its obstacles (`u32::MAX` for none),
/// by BAT-GEO-001's neighbours (`h3_battle::geometry`'s: a row's odd hexes shifted back by one).
fn steps(field: &Field) -> Vec<u32> {
    let mut steps = vec![u32::MAX; HEXES];
    let mut queue = std::collections::VecDeque::new();
    for &foe in &field.foes {
        if let Some(at) = steps.get_mut(usize::from(foe)) {
            *at = 0;
            queue.push_back(foe);
        }
    }
    while let Some(hex) = queue.pop_front() {
        let here = steps[usize::from(hex)];
        let (x, y) = (i32::from(hex % COLUMNS), i32::from(hex / COLUMNS));
        let shift = -(y % 2);
        let around = [
            (x + 1, y),
            (x + shift + 1, y + 1),
            (x + shift, y + 1),
            (x - 1, y),
            (x + shift, y - 1),
            (x + shift + 1, y - 1),
        ];
        for (nx, ny) in around {
            let Ok(next) = u8::try_from(ny * i32::from(COLUMNS) + nx) else {
                continue;
            };
            let inside = (0..i32::from(COLUMNS)).contains(&nx) && usize::from(next) < HEXES;
            if inside && !field.obstacles.contains(&next) && steps[usize::from(next)] == u32::MAX {
                steps[usize::from(next)] = here + 1;
                queue.push_back(next);
            }
        }
    }
    steps
}

/// The battle side that acts in `seat`, as the protocol's sides go.
fn acting(seat: &GameSeat) -> Side {
    if seat.acting() == Seat::Defender {
        Side::Defender
    } else {
        Side::Attacker
    }
}

/// The player's battle `command` sent by the seat for its side that acts (the player's) and played
/// by the host; its outcome.
///
/// # Errors
/// The battle is over; its side that acts is not the player's; the seat's or the host's errors.
fn fought<H: Host>(
    hot: &mut Seats<H>,
    seat: &mut GameSeat,
    player: PlayerId,
    command: Command,
    played: &mut Played,
) -> Result<String, String> {
    if seat.over() || seat.turn().is_none() {
        return Err("the battle waits for no command".into());
    }
    let side = acting(seat);
    if hot.fighters()[usize::from(side == Side::Defender)] != Some(player) {
        return Err(format!("its side does not act ({side:?} acts)"));
    }
    seat.send(command)?;
    let refused = hot.serve(seat)?;
    seat.poll(0)?;
    Ok(if let Some(code) = refused.first() {
        played.refused += refused.len();
        format!("battle: refused: {code:?}")
    } else {
        played.accepted += 1;
        "battle: accepted".into()
    })
}

/// The player's battle fought to its end by Auto Combat (as the panel's switch: each turn of the
/// side handed to the host with the hero's cast asked first, as Combat Auto Spells' first run
/// sets it; a question's Cancel); its outcome.
///
/// # Errors
/// A battle of two humans (Auto Combat is no seat's there) or not the player's; the seat's or the
/// host's errors; the battle still runs after [`PASSES`] passes.
fn auto<H: Host>(
    hot: &mut Seats<H>,
    (seat, renewed): (&mut GameSeat, &mut u32),
    player: PlayerId,
    played: &mut Played,
) -> Result<String, String> {
    if !seat.takes_auto() || hot.fighting() != Some(player) {
        return Err("Auto Combat is not the player's in this battle".into());
    }
    let mut turns = 0_usize;
    for _ in 0..PASSES {
        hot.battle_dropped(&mut played.lines)?;
        played.refused += hot.serve(seat)?.len();
        // Told anew (E24 M8 T8a, [`Run::held`]): the seat of the battle open now, none once it is
        // over.
        if *renewed != hot.renewed() {
            let open = (hot.fighting() == Some(player)).then(|| hot.battle());
            let Some(next) = open.flatten() else {
                played.accepted += turns;
                return Ok(format!("Auto Combat: {turns} turns, the battle over since"));
            };
            (*renewed, *seat) = (hot.renewed(), next);
        }
        let grew = seat.poll(0)?;
        if seat.over() {
            played.accepted += turns;
            return Ok(format!("Auto Combat: {turns} turns"));
        }
        if seat.question().is_some() {
            seat.reply(false)?;
        } else if seat.turn().is_some() {
            seat.auto(true)?;
            turns += 1;
        } else if !grew {
            // Over the wire the turn's targets and the other side's turns come of their own accord
            // (E24 M8 T8a, the review's R1-7), as [`ready`] waits for them.
            hot.host().wait(SILENCE)?;
        }
    }
    Err(format!(
        "Auto Combat still fights after {PASSES} host passes"
    ))
}

#[cfg(test)]
pub(crate) mod tests;
