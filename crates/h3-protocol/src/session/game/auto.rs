//! Auto Combat over the wire and a hidden battle's human sides (E24 M8 T6c; design-m8 §8.39,
//! MCL-Q98 (b) refined, MCL-Q110 (a), MCL-Q111 (a'), MCL-Q112 (a)), sans I/O: a game of
//! connections' computer decides a human's side as the original's computer decides one
//! ([`Bot::human`]: all-seeing, from its own stream, with the side's retreat facts).
//!
//! - **Auto Combat** (`GameAuto { seq, cast }`, one action at a time): the seat's side, to act,
//!   is decided by the computer with `cast` (the client's Combat Auto Spells) and the battle's
//!   `may_ask`. A command is played as the seat's command numbered `seq` (`GameAccepted`, its
//!   frames, journaled as the seat's numbered command: a restore re-runs it and asks no
//!   computer); a choice the engine refuses is replaced as the in-process host's Auto Combat
//!   replaces it (Defend, then the side's other legal commands but a retreat and a surrender:
//!   never a leaving the human did not answer for). A question is told `GameAsked { seq }`; the
//!   request's number is not taken. Rejected as a command (`NotSeated`, a resend's answer,
//!   `NotStarted`), `NotHost` without a computer, `NoBattle`, `NotYourSide`, `QuestionOpen`.
//! - **The question** (the session's, never the payload's): `GameAutoAnswer { seq, ok }` answers
//!   it (`NoQuestion` without one). The question's Cancel clears the battle's `may_ask` (the
//!   original's +0x1402F, once per player and battle; *provisional*: not journaled, a restore may
//!   ask once more) and plays the stack's action; its OK the computer's leaving (the Retreat, or
//!   the offer, asked in turn); the offer's OK the Surrender, its Cancel the Retreat; each the
//!   seat's command numbered `seq`. While it is open the side waits: its `GameTurn` lists nothing
//!   and its battle commands are rejected `QuestionOpen`; a join tells it again after the
//!   snapshot; the battle's end and the player's hand-over drop it.
//! - **A hidden battle** (Quick Combat, GAM-BAT-017): its human sides are the host's to play
//!   (0x474BF0), each decided at once when it is to act and has no question open (the hero always
//!   cast for, 0x422E5E) and played as the player's command, journaled unnumbered
//!   (`GameEntry::Command` with the player's actor); a question goes to the seat as `GameAsked {
//!   seq: None }` and holds the battle until the seat answers. Its frames are every command's
//!   (MCL-Q112 (a)). An in-process host, which has no computer, plays them itself.
//! - **The clock:** the host's decisions take no time; the side's battle clock runs while the seat
//!   decides its request or its answer. A question still open when its side's time runs out is
//!   answered as its Cancel (MCL-Q110 (a)) by the run-out's step; a human side's run-out is the
//!   computer's as of a human's side without the question (MCL-Q111 (a'): `Turn { cast: true,
//!   may_ask: false }`).
//!
//! Provisional (E24 M8 T6c, the agent's): the names, `GameAsked` numbered and recorded, a seat's
//! battle commands refused while its question is open, a hidden side's `GameTurn` withheld, the
//! facts kept for the battle from the host's first decision there.

use alloc::boxed::Box;
use alloc::vec::Vec;

use h3_battle::{BattleSide, Command, LegalCommands};
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::{Actor, GameRuleset, GameState, OpenBattle};

use super::{BattleKey, GameOutbound, GameSession, Origin, own_battle, players};
use crate::session::{Asking, Bot, ConnId, Outbound, game_unseated};
use crate::wire::ServerMessage;
use crate::wire::game::{GameQuestion, GameReject};

/// What the session keeps of a human side's Auto Combat in the player's open battle (E24 M8
/// T6c): none once that battle is not its open one or the player is no human.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Kept {
    /// The battle.
    battle: BattleKey,
    /// The side's retreat facts, computed at the host's first decision for it in the battle
    /// (nothing they read changes during a battle).
    facts: RetreatFacts,
    /// Whether Auto Combat's question may still be asked (+0x1402F): its Cancel clears it.
    may_ask: bool,
    /// The open question, with the number of the seat's message it answers (none: a hidden
    /// battle's own).
    open: Option<(Option<u32>, GameQuestion)>,
}

/// A decision for a human's side: the commands to try in turn, or the question to ask.
type Decided = Result<Vec<Command>, GameQuestion>;

impl GameSession<'_> {
    /// `GameAuto` from connection `conn`: its seat's side decided by the host's computer as of a
    /// human's side (the module's Auto Combat).
    pub(super) fn auto(&mut self, conn: ConnId, seq: u32, cast: bool, out: &mut Vec<Outbound>) {
        let asking = |kept: &mut Kept| match kept.open {
            Some(_) => Err(GameReject::QuestionOpen {}),
            None => Ok(Asking::Turn {
                cast,
                may_ask: kept.may_ask,
            }),
        };
        self.seat_auto(conn, (seq, GameReject::NoBattle {}), asking, out);
    }

    /// `GameAutoAnswer` from connection `conn`: its seat's open question answered `ok` (the
    /// module's question).
    pub(super) fn auto_answer(
        &mut self,
        conn: ConnId,
        seq: u32,
        ok: bool,
        out: &mut Vec<Outbound>,
    ) {
        let asking = |kept: &mut Kept| {
            let (_, asked) = kept.open.take().ok_or(GameReject::NoQuestion {})?;
            // The question's Cancel: no question again in the battle.
            kept.may_ask &= ok || asked != GameQuestion::Retreat {};
            Ok(Asking::Answer { asked, ok })
        };
        self.seat_auto(conn, (seq, GameReject::NoQuestion {}), asking, out);
    }

    /// A seat's Auto Combat message numbered `seq` from `conn`, `asking` what it asks of the
    /// computer (`none` its rejection without a battle): a resend's answer, its rejection, the
    /// question told, or the decided command played as the seat's command numbered `seq`.
    fn seat_auto(
        &mut self,
        conn: ConnId,
        (seq, none): (u32, GameReject),
        asking: impl FnOnce(&mut Kept) -> Result<Asking, GameReject>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.seat_of(conn) else {
            return out.push(game_unseated(conn, seq));
        };
        let mut frames = Vec::new();
        if !self.resend(player, seq, &mut frames) {
            match self.decide_seat(player, none, asking) {
                Err(code) => self.reject(player, seq, code, &mut frames),
                Ok(Err(question)) => self.asked(player, Some(seq), question, &mut frames),
                Ok(Ok(tried)) => {
                    // Every choice is checked: the first is accepted unless a bound refuses the
                    // side's commands, whose last refusal is told then.
                    let mut applied = Err(none);
                    for command in tried {
                        let battle = h3_game::GameCommand::Battle(command);
                        applied = self.apply_engine(Origin::Seat(player, seq), battle);
                        if applied.is_ok() {
                            break;
                        }
                    }
                    // A rejection is told to the player in the frames; it changed nothing.
                    let _rejected = self.answer(player, seq, applied, &mut frames);
                }
            }
        }
        self.route(frames, out);
    }

    /// The computer's decision for `player`'s side as `asking` asks it of the side's kept Auto
    /// Combat, in the game's order of rejections.
    fn decide_seat(
        &mut self,
        player: PlayerId,
        none: GameReject,
        asking: impl FnOnce(&mut Kept) -> Result<Asking, GameReject>,
    ) -> Result<Decided, GameReject> {
        if !self.live() {
            return Err(GameReject::NotStarted {});
        }
        let Some(computer) = self.computer.as_mut() else {
            return Err(GameReject::NotHost {});
        };
        let Some((battle, side)) = own_battle(&self.state, player) else {
            return Err(none);
        };
        let (state, rules) = (&self.state, self.rules);
        let kept = kept(
            &mut self.autos[player.index()],
            (battle, state, rules),
            player,
        );
        // An open question's side is to act: the answer's gate comes first.
        let asking = asking(kept)?;
        if battle.state().side_to_act() != Some(side) {
            return Err(GameReject::NotYourSide {});
        }
        let (choice, legal) = decide(computer, (battle, rules), (side, kept.facts), asking);
        Ok(choice.map(|choice| tried(choice, &legal)))
    }

    /// `question` asked of `player`'s side, in reply to its seat's message `seq` (none: a hidden
    /// battle's own), kept open and told to the player.
    fn asked(
        &mut self,
        player: PlayerId,
        seq: Option<u32>,
        question: GameQuestion,
        out: &mut Vec<GameOutbound>,
    ) {
        // Kept: the decision that asked it made it.
        let kept = self.autos[player.index()].iter_mut();
        kept.for_each(|kept| kept.open = Some((seq, question)));
        let message = |n| ServerMessage::GameAsked { n, seq, question };
        self.viewers[player.index()].post(player, message, out);
    }

    /// A hidden battle's human side to act without an open question, in a game with a computer
    /// (the module's hidden battle; [`GameSession::drive`]'s step after the run-outs'): the
    /// computer's commands for it as the player's, or none and its question told (the battle
    /// waits for its answer). None when no such side is to act.
    pub(super) fn hidden(
        &mut self,
        out: &mut Vec<GameOutbound>,
    ) -> Option<Vec<(Actor, h3_game::GameCommand)>> {
        let computer = self.computer.as_mut()?;
        let (state, rules, autos) = (&self.state, self.rules, &self.autos);
        let to_act = players().take(self.viewers.len()).find_map(|player| {
            let (battle, side) = own_battle(state, player)?;
            let hosted = battle.state().is_hidden()
                && battle.state().side_to_act() == Some(side)
                && state.human(player) == Some(true)
                && !autos[player.index()].is_some_and(|kept| kept.open.is_some());
            hosted.then_some((player, battle, side))
        });
        let (player, battle, side) = to_act?;
        let kept = kept(
            &mut self.autos[player.index()],
            (battle, state, rules),
            player,
        );
        let asking = Asking::Turn {
            cast: true,
            may_ask: kept.may_ask,
        };
        let (choice, legal) = decide(computer, (battle, rules), (side, kept.facts), asking);
        let command = |command| (Actor::Player(player), h3_game::GameCommand::Battle(command));
        match choice {
            Ok(choice) => Some(tried(choice, &legal).into_iter().map(command).collect()),
            Err(question) => {
                self.asked(player, None, question, out);
                Some(Vec::new())
            }
        }
    }

    /// `player`'s open question told again (after a join's snapshot): its side waits for it.
    pub(super) fn retell(&mut self, player: PlayerId, out: &mut Vec<GameOutbound>) {
        let open = self.autos[player.index()].and_then(|kept| kept.open);
        if let Some((seq, question)) = open {
            let message = |n| ServerMessage::GameAsked { n, seq, question };
            self.viewers[player.index()].post(player, message, out);
        }
    }

    /// Whether `player`'s side waits for its answer, or is the host's to play now: a hidden
    /// battle's human side in a game with a computer. Its `GameTurn` lists nothing then.
    pub(super) fn hosted(&self, player: PlayerId) -> bool {
        let hidden = own_battle(&self.state, player)
            .is_some_and(|(battle, _)| battle.state().is_hidden() && self.computer.is_some());
        self.waits(player) || hidden
    }

    /// Whether `player`'s question is open: its battle commands wait for the answer.
    pub(super) fn waits(&self, player: PlayerId) -> bool {
        self.autos[player.index()].is_some_and(|kept| kept.open.is_some())
    }

    /// Each player's kept Auto Combat dropped once its battle is not the player's open one or the
    /// player is no human (a hand-over): after every accepted command.
    pub(super) fn sync_autos(&mut self) {
        let state = &self.state;
        for (player, kept) in players().zip(&mut self.autos) {
            let open = own_battle(state, player).map(BattleKey::of);
            if kept.is_some_and(|k| Some(k.battle) != open || state.human(player) != Some(true)) {
                *kept = None;
            }
        }
    }
}

/// The commands the computer plays for `player`'s side of `battle`, a human's, in its run-out's
/// step (a turn's or a chess clock's end, the bound of its commands; [`GameSession::drive`]'s
/// step 3), `slot` its kept Auto Combat: its open question answered as its Cancel (MCL-Q110
/// (a)), else its turn as of a human's side without the question (MCL-Q111 (a'): never a leaving
/// the human did not answer for), in Auto Combat's order; Defend first should the computer ask
/// still.
pub(super) fn run_out(
    computer: &mut Box<dyn Bot + Send>,
    slot: &mut Option<Kept>,
    (battle, side): (&OpenBattle, BattleSide),
    (state, rules): (&GameState, &GameRuleset),
    player: PlayerId,
) -> Vec<Command> {
    let kept = kept(slot, (battle, state, rules), player);
    let asking = match kept.open.take() {
        Some((_, asked)) => {
            kept.may_ask = false;
            Asking::Answer { asked, ok: false }
        }
        None => Asking::Turn {
            cast: true,
            may_ask: false,
        },
    };
    let (choice, legal) = decide(computer, (battle, rules), (side, kept.facts), asking);
    tried(choice.unwrap_or(Command::Defend), &legal)
}

/// `slot`, the player's kept Auto Combat, for its open `battle` (the session drops one kept for
/// another battle): a fresh one when none is kept, the side's retreat facts computed then
/// (`h3_game::GameState::battle_retreat_facts`; the default without a hero).
fn kept<'k>(
    slot: &'k mut Option<Kept>,
    (battle, state, rules): (&OpenBattle, &GameState, &GameRuleset),
    player: PlayerId,
) -> &'k mut Kept {
    slot.get_or_insert_with(|| Kept {
        battle: BattleKey::open(battle),
        facts: state
            .battle_retreat_facts(rules, player)
            .unwrap_or_default(),
        may_ask: true,
        open: None,
    })
}

/// The computer's choice for `side` of `battle`, a human's, with its retreat facts, as `asking`
/// asks it ([`Bot::human`]), and the side's legal commands.
fn decide(
    computer: &mut Box<dyn Bot + Send>,
    (battle, rules): (&OpenBattle, &GameRuleset),
    (side, facts): (BattleSide, RetreatFacts),
    asking: Asking,
) -> (Result<Command, GameQuestion>, LegalCommands) {
    let (ruleset, mut legal) = (rules.battle(), LegalCommands::new());
    h3_battle::legal_commands(battle.state(), ruleset, side, &mut legal);
    let choice = computer.human(battle.state(), ruleset, (side, facts), &legal, asking);
    (choice, legal)
}

/// The commands Auto Combat tries in turn for its `choice` (the in-process host's `tried`, design
/// §5.42): the choice; refused, Defend; then the side's other `legal` commands but a retreat and
/// a surrender, so that no turn waits on a refusal and no leaving the human did not answer for
/// takes the choice's place.
fn tried(choice: Command, legal: &LegalCommands) -> Vec<Command> {
    let staying =
        (legal.iter().copied()).filter(|c| !matches!(c, Command::Retreat | Command::Surrender));
    [choice, Command::Defend]
        .into_iter()
        .chain(staying)
        .collect()
}
