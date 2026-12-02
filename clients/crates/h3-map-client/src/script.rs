//! A hot seat's game played by a script (E24 M5 T7a, design §5.38; the user's cut of T7 at its
//! start: the whole game headless by a script of commands here, in the window by hand T7b): each
//! line a human's command, played through the hosted session ([`HotSeat`]) as play plays it, so
//! that a whole game runs from the shell's setup to a day limit without a window, every command
//! the engine's to judge.
//!
//! - **A line** ([`parse`]): a command as `h3 adventure run --script` reads it (`<player>
//!   <command>`, the player the setup's index, the command as an adventure replay writes it:
//!   `h3_files::adventure::parse_command`), or one of two lines of the player's own:
//!   `<player> to <hero> <x,y,z>`, a walk as a click on the tile gives it (the engine's path of
//!   today's reach, `GameQuery::Moves`, as play's click: `h3_map_view::reach`), and
//!   `<player> auto`, the player's battle fought to its end by Auto Combat (as the battle
//!   panel's switch: the host plays each turn, its question's Cancel). Blank lines are skipped and
//!   a `#` starts a comment to the line's end. The system actor's commands are the host's (the
//!   computers' End Turns, the unowned battle side's turns, the clock's): a line of them is
//!   refused.
//! - **The turn** ([`play`]): a line's player must be the human in turn ([`HotSeat::turn`]: since
//!   E24 M5 T8 first the one whose level-up holds the game, a battle's defender that won); each
//!   command by [`HotSeat::play`], its End Turn too (since T8, F6, R6-1); the engine's refusal is
//!   a line's outcome, not the script's error (the game goes on, as play's does).
//! - **A battle** (a walk's or an answer's, E24 M5 T6): held by the host from the command that
//!   begins it, played through the battle client's seat as the window plays it
//!   (`HotSeat::battle`, `HotSeat::serve`; `h3_battle_client::game_seat::GameSeat`): while it is
//!   held, only its humans' battle commands (`<player> battle <command>`, the player the side's
//!   that acts) and Auto Combat's line are played; it is handed back at its end
//!   ([`HotSeat::returned`]).
//!
//! *Provisional* (T7a, agent decisions): the two lines of the player's own, a comment's `#`,
//! Auto Combat's question answered Cancel (the battle fought on: a game's battle never asks it
//! yet, ADV-STUB-9), the lines' wording.

use h3_battle_client::battle::Remote;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand as EngineCommand};
use h3_protocol::wire::game::{AdventureCommand, GameAnswer, GameCommand, GameQuery, Pos};
use h3_protocol::wire::{Outcome, Seat, ServerMessage, Side};

use crate::hot_seat::HotSeat;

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
}

impl Step {
    /// The player whose line it is.
    #[must_use]
    pub const fn player(&self) -> PlayerId {
        match self {
            Self::Command(player, _) | Self::To { player, .. } | Self::Auto(player) => *player,
        }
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
pub fn play(hot: &mut HotSeat<'_>, lines: &[Line]) -> Result<Played, String> {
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
}

impl Run {
    /// A run on `hot`'s game as it stands: its start's line.
    #[must_use]
    pub fn start(hot: &HotSeat<'_>) -> Self {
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
    /// A line of a player who is not a human of the game, or whose turn does not run; a walk to
    /// a tile its hero does not reach today; a battle's line while none is held, or another line
    /// while one is; the host's errors ([`HotSeat::play`]', [`HotSeat::serve`]'); a battle that
    /// waits past [`PASSES`] host passes.
    pub fn step(&mut self, hot: &mut HotSeat<'_>, line: &Line) -> Result<(), String> {
        let (k, player) = (line.number, line.step.player());
        let colour = hot
            .seat(player)
            .filter(|s| s.human)
            .map(|s| s.colour)
            .ok_or_else(|| format!("line {k}: player {} is no human", player.index()))?;
        let at = |what: String| format!("line {k} (colour {colour}): {what}");
        let played = &mut self.played;
        let outcome = match (&line.step, self.seat.as_mut()) {
            (Step::Auto(_), Some(seat)) => auto(hot, seat, player, played),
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
        held(hot, &mut self.seat, &mut self.played)
    }

    /// What the run played, its last line the counts after `lines` lines and the day of the
    /// human whose turn runs.
    #[must_use]
    pub fn finish(mut self, hot: &HotSeat<'_>, lines: usize) -> Played {
        let day = hot
            .turn()
            .and_then(|p| hot.seat(p))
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
fn adventure(
    hot: &mut HotSeat<'_>,
    player: PlayerId,
    step: &Step,
    played: &mut Played,
) -> Result<String, String> {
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
            let path = moves
                .and_then(|m| m.path(tile))
                .filter(|path| !path.is_empty())
                .ok_or_else(|| {
                    format!(
                        "hero {hero} does not reach {},{},{} today",
                        tile.x, tile.y, tile.level
                    )
                })?;
            GameCommand::Adventure {
                command: AdventureCommand::MoveHero { hero, path },
            }
        }
        Step::Auto(_) => return Err("no battle is held".into()),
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

/// The battle's seat after a line: made for a battle the host began holding, brought to its
/// human's next turn (its question, or its end); at its end the battle handed back and a line for
/// it.
///
/// # Errors
/// [`HotSeat::serve`]'s; the battle waits past [`PASSES`] passes.
fn held(
    hot: &mut HotSeat<'_>,
    seat: &mut Option<GameSeat>,
    played: &mut Played,
) -> Result<(), String> {
    if seat.is_none() && hot.fighting().is_some() {
        *seat = hot.battle();
    }
    let Some(battle) = seat.as_mut() else {
        return Ok(());
    };
    ready(hot, battle, played)?;
    if battle.over() {
        let result = battle
            .record()
            .and_then(|r| {
                r.messages.iter().find_map(|m| match m {
                    ServerMessage::GameEnded { result, .. } => Some(*result),
                    _ => None,
                })
            })
            .map_or_else(|| "no result".into(), outcome);
        played.battles += 1;
        let next = hot.returned();
        played.lines.push(format!(
            "the battle ends: {result}; {}",
            next.map_or_else(
                || "no human's turn runs".into(),
                |_| crate::play::in_turn(hot)
            )
        ));
        *seat = None;
    }
    Ok(())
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

/// Host passes until the battle's `seat` has its human's turn, a question, or its end; the
/// engine's refusals among them counted.
///
/// # Errors
/// [`HotSeat::serve`]'s; past [`PASSES`] passes.
fn ready(hot: &mut HotSeat<'_>, seat: &mut GameSeat, played: &mut Played) -> Result<(), String> {
    for _ in 0..PASSES {
        played.refused += hot.serve(seat)?.len();
        seat.poll(0)?;
        if seat.over() || seat.question().is_some() || seat.turn().is_some() {
            return Ok(());
        }
    }
    Err(format!("the battle waits past {PASSES} host passes"))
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
fn fought(
    hot: &mut HotSeat<'_>,
    seat: &mut GameSeat,
    player: PlayerId,
    command: h3_protocol::wire::Command,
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
fn auto(
    hot: &mut HotSeat<'_>,
    seat: &mut GameSeat,
    player: PlayerId,
    played: &mut Played,
) -> Result<String, String> {
    if !seat.takes_auto() || hot.fighting() != Some(player) {
        return Err("Auto Combat is not the player's in this battle".into());
    }
    let mut turns = 0_usize;
    for _ in 0..PASSES {
        played.refused += hot.serve(seat)?.len();
        seat.poll(0)?;
        if seat.over() {
            played.accepted += turns;
            return Ok(format!("Auto Combat: {turns} turns"));
        }
        if seat.question().is_some() {
            seat.reply(false)?;
        } else if seat.turn().is_some() {
            seat.auto(true)?;
            turns += 1;
        }
    }
    Err(format!(
        "Auto Combat still fights after {PASSES} host passes"
    ))
}

#[cfg(test)]
mod tests;
