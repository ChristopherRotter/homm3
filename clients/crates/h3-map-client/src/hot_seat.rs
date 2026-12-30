//! The hot seat's session (E24 M5 T3a; the user's cut of T3 at its start: the session headless
//! here, the window's End Turn and the view's switch T3b's): the game the shell began ([`Game`])
//! hosted in-process ([`crate::host::Local`]: `h3-protocol`'s whole-game session, the host
//! holding every seat at once), a [`Seat`] per player of the map, each human's by its colour's
//! hot-seat name. Since E24 M8 T1b (design §8.2) the seats' side and the host's are apart: the
//! seats call the host through [`Host`] alone (a seat's command or query in, its frames out), as
//! a client of a server does; the hot seat's own reads (one screen for several humans) go to
//! `Local`'s own methods. Since E24 M8 T4a (design §8.16) the seats' side is generic over its
//! host ([`Seats`]): [`HotSeat`] the in-process host's, `crate::remote::Online` a server's
//! connection's, one seat of it a human's.
//!
//! - **The frames folded:** every frame the host tells a player ([`Told::Frame`]) is folded into
//!   that seat's own view, as a client keeps its `GameObservation`: a `GameSnapshot` the view, a
//!   `GameEvents` folded event by event (`GameObservation::fold`), a `GameReveal` after them
//!   (`GameObservation::reveal`), a `GameTurn` the commands the seat may give now (none since the
//!   last `GameEvents` else: the session tells every player each accepted command's events, then
//!   each that may act its turn), a `GameClock` the seat's clock. Each seat's messages are
//!   numbered from 1 without a gap; a gap is an error. A battle's own `Snapshot` is numbered but
//!   not folded: the battle is its battle seat's (below), the view's `battle` stays none and its
//!   events change nothing but the battle's end (`GameObservation::fold`); after a human's own
//!   battle its view is its frames' alone (its survivors from the `GameArmies` since E24 M8 T3d,
//!   its spoils and level-ups from the `GameDetails` since T3e1; before, the engine's projection
//!   replaced it there).
//! - **The turn:** the human who may act ([`HotSeat::turn`]: the one whose level-up holds the
//!   game, a battle's defender that won outside its turn, else the one whose turn runs; in its
//!   battle its legal commands are the battle's), read from the seats' own views since E24 M8 T1b
//!   (the level-up their `decision`, the turn their players' `acting`, the battle the one held);
//!   its End Turn ([`HotSeat::end_turn`]) and its other commands ([`HotSeat::play`], refused for
//!   any other player) are played as its (numbered by the host). **A computer colour's turn is
//!   the engine's computer player's** (E24 L2, `crate::computers`; `MCL-STUB-5` lifted): after a
//!   command the host plays every computer's command until a human is to move ([`Host::settle`]), in
//!   play's window on a thread of its own ([`HotSeat::start_on`]).
//! - **A human's battle** (E24 M5 T6a, design §5.33: a walk's or an answer's battle against a
//!   monster, guards or a neutral): from the `GameEvents` whose `BattleStarted` opens a battle with
//!   a side of the human's (since E24 M8 T1b known by the battle's own `Snapshot` for the seat's
//!   side that follows it), the human's messages are kept; [`HotSeat::battle`] gives a battle
//!   client's seat (`h3_battle_client::game_seat::GameSeat`) fed with them, and each host pass
//!   ([`HotSeat::serve`]) plays what the seat sent and hands it what came since. The unowned
//!   side's turns are the host's, chosen by the original's battle AI (all-seeing,
//!   `h3_battle_ai::choose`, as `h3_sim::computer`'s), so that whenever the host returns a human may
//!   act (or the game is over). **Two humans' battle** (E24 M5 T6c, design §5.34: another human's
//!   hero, town or garrison attacked): one seat over both sides (`GameSeat::both`), the attacker's
//!   record shown (the human whose turn runs, the original's viewing player), each player's
//!   messages handed to it in the order delivered, each command it sends played as its side's
//!   player's. **A human's attack on a computer colour** (E24 M5 T8, F1, R1-3: its hero, town or
//!   garrison): the computer's side played by the host as the unowned side's is. **A computer's
//!   attack on a human** (E24 L2, `MCL-STUB-13` lifted) is that human's battle on the computer's
//!   turn ([`Attack`]), shown in the view that waits through it, whoever's.
//! - **Auto Combat** (E24 M5 T6d, design §5.36, `CLT-STUB-4` lifted): a seat of one human
//!   switches it on in its battle (the battle client's panel or A) and hands each turn Auto
//!   Combat plays to the host as the turn starts (`ToHost::Auto`); the host plays the original
//!   computer's command for the human's side as of a human's ([`Host::auto`], MCL-Q98: no wire for
//!   it), as that player's command with the seat's number; the retreat test's yes asks the human
//!   Auto Combat's question instead, once a battle (`GameSeat::ask`), its answer
//!   (`ToHost::Answer`) giving the action, the Retreat or the offer and then the Surrender or the
//!   Retreat. A game's battle never retreats yet (its retreat facts the defaults, ADV-STUB-9), so
//!   no question comes in play until the adventure lane fills them.
//! - **The clock:** the turn's duration (`turndur.txt`'s record, [`clock`]) the session's turn
//!   timer; the host reads its clock into the session ([`HotSeat::elapse`], before the session's
//!   [`HotSeat::deadline`]), and a turn whose time ran out is ended by the session's system actor,
//!   its frames folded as a command's. The window's clock drives it from T3b on.
//! - **The records:** each seat's record so far ([`HotSeat::record`]: since E24 M8 T1b its header
//!   and its frames as delivered, as `GameSession::record` writes it), which the record player
//!   reads and plays (`h3-map-view record`).
//!
//! *Provisional* (T3a, an agent decision): the names, the clock's level-up time and battle
//! allowance (none, the session's default: the session times a battle against a monster on the
//! turn's timer; MCL-Q75 (b), the user at T6a: the original's pause for every battle, built by
//! play's host, `crate::play`, which holds the clock it reads in from a battle's hand-over to its
//! return), an error for a computer that may act but neither answer nor end its turn. T6a's (agent
//! decisions): the battle seat's own numbers played as the player's (the in-process session only
//! echoes a number: the host's own sequence stays apart, so a record's `GameAccepted` numbers are
//! two sequences), the battle AI's stream (the game's seed's `StreamId::AGENT`, the kernel's
//! stream for bots, `h3_sim::computer`'s system actor's), the messages kept from the battle's start
//! until its return (one battle at a time until E24 M8 T8a: since then each behind the one before), a duel's refusal
//! after the engine opened it (play ends then, as before T6a every battle did). T6c's (agent
//! decisions): a battle of two humans' record shown the attacker's, the other's start joining the
//! kept battle (since E24 M8 T1b by the battle's `BattleStarted`, its heroes and tile), a refusal
//! for a computer colour's side only. T6d's (agent decisions): Auto Combat's computer seeing the
//! whole battle and drawing from the unowned side's stream; a refused choice replaced by Defend
//! (the user's review, E24 M5 T9b: never a Retreat or a Surrender), then by the player's first
//! other legal battle command the engine takes (`crate::host::tried`). T8's (F1, agent decisions):
//! a computer's battle side chosen by the original's battle AI from the unowned side's stream,
//! played as its player's commands numbered by the host; a computer's open decision answered with
//! the engine's default; a refusal for a computer's attack on a human only; each seat's frames
//! kept decoded for its record since ([`HotSeat::since`]). E24 M8 T1b's (agent decisions): a battle
//! start's messages held until the battle's own `Snapshot` for the seat's side follows them (an
//! open battle the seat only sees gets none: its messages then go on as before at the next
//! `GameEvents` or the call's end); a seat's turn, level-up and battle read from its own view.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::{GameSeat, ToHost, TurnTargets};
use h3_battle_client::live::Question;
use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_game::GameSetup;
use h3_map_view::engine::{GameRecord, HostTurn, Live};
use h3_map_view::hero::Held;
use h3_map_view::turn::Attacked;
use h3_protocol::codec;
use h3_protocol::wire::game::{
    AdventureEvent, ArmyStack, BegunScreen, Decision, GameAnswer, GameClock, GameCommand,
    GameEvent, GameObservation, GameQuery, GameQuestion, GameRecordHeader, GameReject, GameResult,
    HeldStep, HeroFacts, Pos,
};
use h3_protocol::wire::{ServerMessage, Side};
use h3_sim::adventure::replay::Replay;

use crate::held::Read;
use crate::host::{Auto, AutoPlayed, Host, Local, Threads, Told};
pub use crate::host::{TURN_MINUTES, UNLIMITED, clock};
use crate::play::Game;
use crate::remote;

mod walks;

/// What the game's seed is mixed with for the client's own picks in its views (E24 M5 T4b): a
/// stream apart from the engine's, the same for every view of the game.
const PICKS: u64 = 0x6D61_702D_7069_636B;

/// A player's seat: who plays it, and what it was told folded into its own view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The player.
    pub player: PlayerId,
    /// Its colour, 0 red to 7 pink.
    pub colour: u8,
    /// Whether a human plays it (else the computers do).
    pub human: bool,
    /// A human's name in the hot seat (its colour's), if the shell gave one.
    pub name: Option<String>,
    /// Its view, every frame it was told folded in; none before its first snapshot (since E24 M8
    /// T3e1 after its battles too: their survivors, spoils and level-ups told).
    pub view: Option<GameObservation>,
    /// The commands it may give now, as its last `GameTurn` listed them; none when it may not act.
    pub legal: Option<Vec<GameCommand>>,
    /// Its clock as last told, if it was.
    pub clock: Option<GameClock>,
    /// The number of the message that last told its clock (E24 M8 T5c1: a server's timer told
    /// again with the same time left at each turn's start is told anew).
    clocked: u32,
    /// The number of its last message.
    n: u32,
    /// How many of its own turns' starts it was told (E24 M5 T8, F1, R1-1): a view knows its
    /// turn passed even when the same player's next one runs (a timed turn's end with one human).
    turns: u32,
    /// How many trades were opened with it (E24 M6 T9, design-m6 §6.61: `TradeOpened`, a snapshot's
    /// open one): a view knows a trade it left from the next one.
    trades: u32,
    /// The last of them another player's hero opened since its own last turn's start (E24 M8,
    /// design-m8 §8.64): that turn's number, and its view as it opened and as it closed (the first
    /// again while it is open).
    traded: Option<(u32, Box<[GameObservation; 2]>)>,
    /// The combinations its hero screens asked of after a drop or saw equipped (E24 M6 T3c2b2,
    /// design-m6 §6.14: the original's player record bits +0xE8, the client's per session, the
    /// user's choice at T3c2b's cut; lost when a game is reloaded), by the combination's number.
    pub combinations: BTreeSet<u32>,
}

impl Seat {
    /// `player`'s seat of `colour`, a human's (named so) or a computer's, told nothing yet.
    #[must_use]
    pub fn new(player: PlayerId, colour: u8, human: bool, name: Option<String>) -> Self {
        Self {
            player,
            colour,
            human,
            name,
            view: None,
            legal: None,
            clock: None,
            clocked: 0,
            n: 0,
            turns: 0,
            trades: 0,
            traded: None,
            combinations: BTreeSet::new(),
        }
    }

    /// The trade its view holds now kept as it opened, or as it closed: `open` one was and `trades`
    /// had opened before the frame just folded in.
    fn keep_trade(&mut self, (open, trades): (bool, u32)) {
        let Some(view) = &self.view else {
            return;
        };
        if self.trades > trades {
            // (One of its own hero's shows as its decision's window.)
            let mine = |id: u16| {
                let mut heroes = view.adventure.heroes.iter();
                heroes.any(|h| h.id == id && h.owner == self.player.raw())
            };
            let theirs = view.trade.is_none_or(|trade| !mine(trade.heroes[0]));
            let views = || Box::new([view.clone(), view.clone()]);
            self.traded = theirs.then(|| (self.turns, views()));
        } else if open
            && view.trade.is_none()
            && let Some((_, views)) = &mut self.traded
        {
            views[1] = view.clone();
        }
    }

    /// The frame `message` folded in.
    ///
    /// # Errors
    /// Its number does not follow the last one's.
    fn fold(&mut self, message: ServerMessage) -> Result<(), String> {
        let n = number(&message);
        // A snapshot may follow a gap (E24 M8 T4c): a seat re-taken after its record was cut while
        // it was away, or by a client that kept none of it, folds the rest onto it, as a record's
        // reader does.
        let snapshot = matches!(message, ServerMessage::GameSnapshot { .. });
        if let Some(n) = n
            && self.n.checked_add(1) != Some(n)
            && !(snapshot && n > self.n)
        {
            return Err(format!(
                "colour {}: message {n} after {}",
                self.colour, self.n
            ));
        }
        self.n = n.unwrap_or(self.n);
        let open = self.view.as_ref().is_some_and(|v| v.trade.is_some());
        let before = (open, self.trades);
        match message {
            ServerMessage::GameSnapshot { n, observation } => {
                // The server tells the clock after a snapshot only where it holds a timer or the
                // game waits (`GameClock`'s documentation): what it told before counts no more
                // (E24 M8 T8a, the review's R1-5: a wait told before stayed for ever).
                self.clock = None;
                self.clocked = n;
                // E24 M8 T4a: a seat of a server's learns its colour here (the hot seat's is its
                // setup's, the same).
                let own = observation.players.get(self.player.index());
                self.colour = own.map_or(self.colour, |p| p.colour);
                let traded = self.view.as_ref().is_some_and(|v| v.trade.is_some());
                let opened = observation.trade.is_some() && !traded;
                self.trades = self.trades.saturating_add(u32::from(opened));
                self.view = Some(observation);
            }
            ServerMessage::GameEvents { events, .. } => {
                // Each accepted command's events go to every player, then its turn to each that
                // may act: what it may give is its next `GameTurn`'s.
                self.legal = None;
                let unready = unready(self.colour);
                let view = self.view.as_mut().ok_or(unready)?;
                for event in &events {
                    view.fold(event);
                }
                let me = self.player.raw();
                let started = events
                    .iter()
                    .filter(|e| matches!(e, GameEvent::TurnStarted { player } if *player == me))
                    .count();
                self.turns = self
                    .turns
                    .saturating_add(u32::try_from(started).unwrap_or(u32::MAX));
                let opened = (events.iter())
                    .filter(|e| matches!(e, GameEvent::TradeOpened { player, .. } if *player == me))
                    .count();
                self.trades = self
                    .trades
                    .saturating_add(u32::try_from(opened).unwrap_or(u32::MAX));
            }
            ServerMessage::GameReveal { reveal, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.reveal(&reveal);
            }
            // E24 M8 T3a (v123): its decision's view, which no event carries whole.
            ServerMessage::GameDecision { decision, .. } => {
                let unready = unready(self.colour);
                let view = self.view.as_mut().ok_or(unready)?;
                view.decision_told(decision.as_ref());
            }
            // E24 M8 T3c (v127): its own heroes' facts that changed, which no event carries.
            ServerMessage::GameFacts { facts, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.facts_told(&facts);
            }
            // E24 M8 T3d (v129): its own heroes' armies that changed, which no event places whole.
            ServerMessage::GameArmies { armies, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.armies_told(&armies);
            }
            // E24 M8 T3e1 (v130): its own heroes' details that changed, which no event carries
            // whole (a new day's spell points, an added artifact's place, a level-up's offered
            // levels).
            ServerMessage::GameDetails { details, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.details_told(&details);
            }
            // E12 T17 (v136): its quest log whole, which another player's completion changes with
            // no event told to this one.
            ServerMessage::GameQuests { quests, .. } => {
                let unready = unready(self.colour);
                self.view.as_mut().ok_or(unready)?.quests_told(&quests);
            }
            ServerMessage::GameTurn { legal, .. } => self.legal = Some(legal),
            ServerMessage::GameClock { n, clock } => {
                self.clock = Some(clock);
                self.clocked = n;
            }
            // A command's answers change no view; a battle's `Snapshot` is its battle seat's
            // (E24 M5 T6a, `HotSeat::battle`): the adventure view's `battle` stays none.
            _ => {}
        }
        self.keep_trade(before);
        Ok(())
    }

    /// Whether its turn runs, as its view tells it (E24 M8 T1b: `GameState::is_acting` read from
    /// the seat's frames, its own player's `acting`).
    fn acting(&self) -> bool {
        let view = self.view.as_ref();
        view.and_then(|v| v.players.get(self.player.index()))
            .is_some_and(|p| p.acting)
    }

    /// Whether a level-up of its holds the game, as its view tells it (E24 M8 T1b:
    /// `GameState::waiting_for` read from the seat's frames, its open `decision` a level-up's;
    /// GAM-DEC-002).
    fn levelling(&self) -> bool {
        let view = self.view.as_ref();
        view.is_some_and(|v| matches!(v.decision, Some(Decision::LevelUp { .. })))
    }
}

impl Seat {
    /// The number of the last message it was told (0 before its snapshot).
    #[must_use]
    pub fn told(&self) -> u32 {
        self.n
    }

    /// How many of its own turns' starts it was told (E24 M5 T8, F1, R1-1): the turn a view shows
    /// is still the one running while this has not moved.
    #[must_use]
    pub fn turns(&self) -> u32 {
        self.turns
    }

    /// How many trades were opened with it (E24 M6 T9).
    #[must_use]
    pub fn trades(&self) -> u32 {
        self.trades
    }

    /// Its view as the last trade another player's hero opened with it since its own last turn's
    /// start opened, and as it closed (E24 M8, design-m8 §8.64: the first again while it is open);
    /// none without one.
    #[must_use]
    pub fn traded(&self) -> Option<&[GameObservation; 2]> {
        let (turns, views) = self.traded.as_ref()?;
        (*turns == self.turns).then_some(views)
    }

    /// The number of the message that last told its clock, 0 before any (E24 M8 T5c1).
    #[must_use]
    pub fn clocked(&self) -> u32 {
        self.clocked
    }
}

/// Where a human's view was left as the turn passed from it (E24 M5 T3b): its seat's last
/// message's number then and its view then. At the seat's next turn its view is set up again from
/// there ([`HotSeat::since`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    /// The seat's last message's number.
    pub n: u32,
    /// Its view.
    pub view: GameObservation,
}

/// The events `message` tells of a command.
fn events(message: &ServerMessage) -> &[GameEvent] {
    match message {
        ServerMessage::GameEvents { events, .. } => events,
        _ => &[],
    }
}

/// Whether `message` is the first a command tells a player: its answer to who gave it, else its
/// events.
fn tells_a_command(message: &ServerMessage) -> bool {
    matches!(
        message,
        ServerMessage::GameAccepted { .. } | ServerMessage::GameEvents { .. }
    )
}

/// A frame folded before the seat of `colour` got its first snapshot.
fn unready(colour: u8) -> String {
    format!("colour {colour}: told the game before its snapshot")
}

/// The command that a player's message numbered `n` tells of, by the `commands` it was told
/// ([`Seats::commands`]); 0 for none of them.
fn command_of(commands: &[(usize, u32)], n: u32) -> usize {
    let at = commands.binary_search_by_key(&n, |&(_, of)| of);
    at.map_or(0, |at| commands[at].0)
}

/// Each hero `messages` bring into sight (`AdventureEvent::HeroSighted`, protocol v104) that
/// `view` does not show, folded into it on the tile it first came into sight on (E24 M5 T11b,
/// design §5.50, *provisional*): a view set up again from where it was left shows it from its
/// start, its step into sight then taken unseen onto that tile
/// (`h3_map_view::turn::record_walks`), its later steps a known hero's.
fn sight<'m>(view: &mut GameObservation, messages: impl Iterator<Item = &'m ServerMessage>) {
    for message in messages {
        let ServerMessage::GameEvents { events, .. } = message else {
            continue;
        };
        for event in events {
            if let GameEvent::Adventure {
                event: AdventureEvent::HeroSighted { hero, .. },
            } = event
                && view.adventure.heroes.iter().all(|h| h.id != *hero)
            {
                view.fold(event);
            }
        }
    }
}

/// A message's number in the player's sequence, if it has one.
pub(crate) fn number(message: &ServerMessage) -> Option<u32> {
    match message {
        ServerMessage::GameSnapshot { n, .. }
        | ServerMessage::GameEvents { n, .. }
        | ServerMessage::GameStartEvents { n, .. }
        | ServerMessage::GameReveal { n, .. }
        | ServerMessage::GameDecision { n, .. }
        | ServerMessage::GameFacts { n, .. }
        | ServerMessage::GameArmies { n, .. }
        | ServerMessage::GameDetails { n, .. }
        | ServerMessage::GameQuests { n, .. }
        | ServerMessage::GameTurn { n, .. }
        | ServerMessage::GameAccepted { n, .. }
        | ServerMessage::GameRejected { n, .. }
        | ServerMessage::GameClock { n, .. }
        | ServerMessage::Snapshot { n, .. }
        | ServerMessage::GamePauseAsked { n, .. }
        | ServerMessage::GameSpectators { n, .. }
        // E24 M8 T6c (v148): Auto Combat's question, numbered.
        | ServerMessage::GameAsked { n, .. } => Some(*n),
        _ => None,
    }
}

/// The battle client's question of the wire's (E24 M8 T6c).
pub(crate) const fn question_of(question: GameQuestion) -> Question {
    match question {
        GameQuestion::Retreat {} => Question::Retreat,
        GameQuestion::Offer { price } => Question::Offer { price },
    }
}

/// A battle as its `BattleStarted` names it: its heroes by side, attacker first, and its tile
/// (the session's own `BattleKey`).
type Key = ([Option<u16>; 2], Pos);

/// What a player's message does to its battles (E24 M8 T8a), in the order of its events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turned {
    /// `BattleStarted` of the battle, and whether it is hidden.
    Started(Key, bool),
    /// `BattleEnded`: the battle open.
    Ended,
}

/// The battles `message`'s `GameEvents` start and end, in their order: one message may end a
/// battle and start the next (a server's computer that attacks again with its first battle's last
/// command, E24 M8 T8a), or start a battle and end it (over before its first command).
fn turned(message: &ServerMessage) -> Vec<Turned> {
    let ServerMessage::GameEvents { events, .. } = message else {
        return Vec::new();
    };
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::BattleStarted {
                heroes,
                tile,
                hidden,
            } => Some(Turned::Started((*heroes, *tile), *hidden)),
            GameEvent::BattleEnded { .. } => Some(Turned::Ended),
            _ => None,
        })
        .collect()
}

/// `message`'s `BattleEnded`, if it has one.
fn ended_by(message: &ServerMessage) -> Option<GameEvent> {
    let ServerMessage::GameEvents { events, .. } = message else {
        return None;
    };
    let ended = |e: &&GameEvent| matches!(e, GameEvent::BattleEnded { .. });
    events.iter().find(ended).cloned()
}

/// A battle's start told a human (E24 M8 T1b): the battle, and the messages from its
/// `GameEvents` on, held until the battle's own `Snapshot` for the seat's side says it is the
/// seat's.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Opening {
    key: Key,
    hidden: bool,
    messages: Vec<ServerMessage>,
    /// The message that started it ended it too (E24 M8 T8a: over before its first command): its
    /// `Snapshot`, the battle as it ended, comes right after it or not at all.
    over: bool,
}

/// A human's battle the hot seat holds (E24 M5 T6a): the battle (none: its start is not known, a
/// seat that took it up inside it, E24 M8 T8a), its humans by side, attacker
/// first (both, a battle of two humans: E24 M5 T6c), whether it is still open, their messages from
/// the `GameEvents` whose `BattleStarted` began it, each with its player in the order they were
/// delivered, and how many of them the last seat was handed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fight {
    key: Option<Key>,
    humans: [Option<PlayerId>; 2],
    open: bool,
    /// Quick Combat's: the host plays its human sides.
    hidden: bool,
    messages: Vec<(PlayerId, ServerMessage)>,
    handed: usize,
    /// Auto Combat's question may be asked (E24 M5 T6d: the original's +0x1402F, set as the
    /// battle starts, cleared by the question's Cancel), and the question or offer asked last,
    /// waiting for the human's answer.
    may_ask: bool,
    asked: Option<Question>,
    /// Whom a hidden battle's question was asked of (R-join-3: of two humans of this machine the one
    /// whose side is to act, whoever's turn runs): its answer is his.
    whom: Option<PlayerId>,
    /// The number of the request that question answers where a frame alone told it (E24 M8 T8a: told
    /// again after a re-join): put to the battle's seat at its next pass.
    retold: Option<u32>,
    /// The battle seat's question of its turn's targets not answered yet (E24 M8 T6a, design-m8
    /// §8.35: sent without waiting, as the window's other queries since E24 M8 T5a; one a turn
    /// since T10), by the seat's own number and its side's player.
    asks: Option<(u32, PlayerId)>,
}

impl Fight {
    /// A battle no message told yet, `open` or over already; its start `key` where one told it.
    const fn new(key: Option<Key>, (open, hidden): (bool, bool)) -> Self {
        Self {
            key,
            humans: [None, None],
            open,
            hidden,
            messages: Vec::new(),
            handed: 0,
            may_ask: true,
            asked: None,
            whom: None,
            retold: None,
            asks: None,
        }
    }

    /// The human whose battle it is: its attacker's, the human whose turn runs (in a battle of
    /// two humans the other is the defender), else its defender's.
    fn player(&self) -> Option<PlayerId> {
        self.humans.into_iter().flatten().next()
    }

    /// Whether `player` is one of its humans.
    fn holds(&self, player: PlayerId) -> bool {
        self.humans.contains(&Some(player))
    }

    /// The colour of the side `player` fights (E24 M8 T10), as its first view of the battle tells
    /// it; none for a neutral one's.
    fn against(&self, player: PlayerId) -> Option<u8> {
        let own = self.messages.iter().filter(|(to, _)| *to == player);
        let mut views = own.filter_map(|(_, message)| match message {
            ServerMessage::Snapshot { observation, .. } => Some(observation),
            ServerMessage::GameSnapshot { observation, .. } => observation.battle.as_ref(),
            _ => None,
        });
        let view = views.next()?;
        view.sides[usize::from(view.viewer == Side::Attacker)].colour
    }

    /// The number of the message `player` was told its start by (E24 M8 T8a: the battle as a
    /// record's reader names it); none for a player who does not fight it.
    fn began(&self, player: PlayerId) -> Option<u32> {
        let first = self.messages.iter().find(|(to, _)| *to == player)?;
        number(&first.1)
    }
}

/// The kept `messages` handed to a battle's `seat`, in order: `player`'s (the record shown) as its
/// own, the other human's of a battle of two as the other's (E24 M5 T6c, `GameSeat::both`); each
/// answer's number as the battle seat's (`numbered`, the host's [`Host::seat_number`]); a player who
/// left the game told by its colour (`colours`, by player; E24 M8 T10).
fn hand(
    seat: &mut GameSeat,
    player: PlayerId,
    messages: &[(PlayerId, ServerMessage)],
    (numbered, colours): (&dyn Fn(u32) -> u32, &[u8]),
) {
    for (to, message) in messages {
        if let ServerMessage::GameEvents { events, .. } = message
            && *to == player
        {
            let left = events.iter().filter_map(|e| match e {
                GameEvent::PlayerHandedOver { player } => colours.get(usize::from(*player)),
                _ => None,
            });
            left.for_each(|colour| seat.leaves(*colour));
        }
        // An answer numbered as the battle seat numbered its command (E24 M8 T4b: a server's
        // connection numbers it otherwise).
        let own = match message {
            ServerMessage::GameAccepted { n, seq, command } => Some(ServerMessage::GameAccepted {
                n: *n,
                seq: numbered(*seq),
                command: command.clone(),
            }),
            ServerMessage::GameRejected { n, seq, code } => Some(ServerMessage::GameRejected {
                n: *n,
                seq: numbered(*seq),
                code: *code,
            }),
            _ => None,
        };
        let message = own.as_ref().unwrap_or(message);
        if *to == player {
            seat.receive(message);
        } else {
            seat.receive_other(message);
        }
    }
}

/// A computer's attack on a human here (E24 L2, `docs/epics/E24-design-last.md` §9.23): the
/// engine tells a battle to its sides alone, but one screen shows the humans of a hot seat, so its
/// place is kept for the view of another human that waits through that computer's turn
/// ([`Seats::since`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Attack {
    /// The human attacked.
    player: PlayerId,
    /// The number of its message that began the battle, and that message's command
    /// ([`Seats::commands`]) with its `BattleStarted`.
    n: u32,
    started: (usize, GameEvent),
    /// The command that ended it, with its `BattleEnded`.
    ended: Option<(usize, GameEvent)>,
    /// What is attacked, as the original's box names it.
    kind: Attacked,
}

/// What the host shows of a computer's command, `turn`, as the view of a player told `events` of it may
/// hold it (E24 L6: only what it sees): the levels after the steps whose tile they tell; and what
/// goes with its next message, the level after a last step they do not.
fn seen_of(mut turn: HostTurn, events: &[GameEvent]) -> (HostTurn, Option<HostTurn>) {
    let last = turn.steps.last().copied();
    turn.steps.retain(|&(at, _)| {
        let at = (u16::from(at.x), u16::from(at.y), at.z);
        events.iter().any(|event| {
            matches!(event, GameEvent::Adventure {
                event: AdventureEvent::HeroStepped { to: Some(to), .. },
            } if (to.x, to.y, to.level) == at)
        })
    });
    let rest = last
        .filter(|_| turn.steps.last().copied() != last)
        .map(|(_, level)| HostTurn {
            glass: Some(level),
            ..HostTurn::default()
        });
    (turn, rest)
}

/// What a computer attacks with the battle `key` of the human whose view is `view` (design §5.34:
/// `adventure_battle` 0x4AE1C5 to 0x4AE1ED): its town whoever defends it, but a visitor with a
/// hero in the garrison behind it, which is fought alone; a hero; else a garrison or a mine.
fn attacked(view: &GameObservation, (heroes, tile): &Key) -> Attacked {
    // A town's entrance lies two columns left of its anchor.
    let door = |anchor: &Pos| {
        (anchor.x, anchor.y, anchor.level) == (tile.x.saturating_add(2), tile.y, tile.level)
    };
    let own = Some(view.adventure.viewer);
    let town = (view.towns.iter()).find(|t| t.owner == own && door(&t.anchor));
    let behind = |town: u16| {
        let mut held = view.adventure.garrison_heroes.iter();
        held.any(|h| h.town == town && heroes[1].is_some_and(|hero| hero != h.id))
    };
    match (town, heroes[1]) {
        (Some(town), _) if !behind(town.town) => Attacked::Town,
        (_, Some(_)) => Attacked::Hero,
        _ => Attacked::Garrison,
    }
}

/// The game hosted in-process, a seat per player: the seats' side, its host [`Local`].
pub type HotSeat<'r> = Seats<Local<'r>>;

/// The seats' side of a game, by player, over its host `H` (E24 M8 T4a, design-m8 §8.16): the
/// in-process host's ([`HotSeat`], every seat the host's) or a server's connection's
/// (`crate::remote::Online`, one seat a human's, the others the server's). Its methods call the
/// host through [`Host`] alone; the hot seat's own reads (one screen for several humans: Restart,
/// Save, another human's level-up, the replay) are [`HotSeat`]'s, through [`Local`]'s own
/// methods (*provisional*: the impl blocks interleave in the methods' order of before T4a).
pub struct Seats<H> {
    host: H,
    /// The seed of the client's own picks in its views (E24 M5 T4b, `h3_map_view::picks`; a
    /// client of a server's from the game's number and its seat, E24 M8 T4a).
    picks: u64,
    seats: Vec<Seat>,
    /// Each player's frames as delivered, decoded, by player (E24 M5 T8, F1, R1-5: its record's
    /// messages, read for [`HotSeat::since`] and [`HotSeat::record`]).
    told: Vec<Vec<ServerMessage>>,
    /// How many of each player's frames were told before the last command a seat gave (E24 M7 T9),
    /// by player: [`Seats::since_command`].
    given: Vec<usize>,
    /// The battles of a human's held in a row, each from its start until its return (E24 M5 T6a;
    /// one behind the other since E24 M8 T8a, design-m8 §8.50): the front is the one shown, a later
    /// one may start before it returned (a server plays on once a battle is over, its result
    /// window still up here).
    fights: VecDeque<Fight>,
    /// Each human's battle start not yet known as its own (E24 M8 T1b), by player.
    opening: Vec<Option<Opening>>,
    /// How many times a player's messages began anew (E24 M8 T8a, [`Seats::renew`]).
    renewed: u32,
    /// The view last asked of before a message ([`Seats::view_before`]), by its player, the message's
    /// number and `renewed` then: a popup asks at every pass of the window.
    before: RefCell<Option<([u32; 3], GameObservation)>>,
    /// The queries sent and not answered yet (E24 M8 T5a, [`Seats::ask`]), in the order sent (the
    /// host's answers come in it), each by its player and whether it is still wanted (not when
    /// its player commanded since: its answer would tell the state before the command).
    asked: VecDeque<(PlayerId, GameQuery, bool)>,
    /// The answers come for wanted queries and not taken yet, by player.
    answered: Vec<(PlayerId, GameQuery, Option<GameAnswer>)>,
    /// The commands whose events each player was told, by player: each by its number among the game's
    /// (`GameOutbound::command`) with the player's message of them, in order. What names a command in
    /// two players' records (E24 L2, L11): not their messages' count, since a player who sees nothing
    /// of a walk's step is told none (L7; R-join-1). Empty over a server, whose client holds one record.
    commands: Vec<Vec<(usize, u32)>>,
    /// What this machine's host shows of the computers' turns (E24 L6, [`Told::Turn`]), by player:
    /// of the command whose events come next, and of those that came, by their messages' numbers.
    turns: Vec<(Option<HostTurn>, Vec<HostTurn>)>,
    /// The computers' attacks on the humans here ([`Attack`]), in order.
    attacks: Vec<Attack>,
}

impl<H: std::fmt::Debug> std::fmt::Debug for Seats<H> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Seats")
            .field("seats", &self.seats)
            .field("host", &self.host)
            .field("fights", &self.fights)
            .finish_non_exhaustive()
    }
}

impl<'r> HotSeat<'r> {
    /// `game` started under `rules` (`Local::start`: every seat the host's, the whole game one
    /// record, the turn's duration its clock; a loaded game restored), each human's seat its
    /// colour's name; the computers' turns played until a human's runs.
    ///
    /// # Errors
    /// No player is human; the map file does not read; the turn's duration is none; the engine
    /// starts no game of the setup, or rejects a command played already (or the re-run differs);
    /// a frame does not read or fold; a computer may not end its turn.
    pub fn start(game: &Game, rules: &'r GameRuleset) -> Result<Self, String> {
        Self::start_on(game, rules, (None, None))
    }

    /// [`HotSeat::start`], the computers' turns on threads `threads` starts (E24 L2,
    /// [`Local::threaded`]): the first human's turn may then not run yet ([`Seats::listen`]). The
    /// machine's Quick Combat setting `quick`, if it has one, is given for every human
    /// ([`Seats::quick_combat`]) before a computer moves: given later, it came between two commands of
    /// a computer that plays first, which two the clock decided, and the same seed gave different
    /// games (the review's R-l2-1).
    ///
    /// # Errors
    /// [`HotSeat::start`]'s.
    pub fn start_on(
        game: &Game,
        rules: &'r GameRuleset,
        (threads, quick): (Option<Threads<'r>>, Option<bool>),
    ) -> Result<Self, String> {
        let mut told = Vec::new();
        let mut host = Local::start(game, rules, &mut told)?;
        if let Some(threads) = threads {
            host.threaded(threads);
        }
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", game.map.display());
        let mut seats = Vec::with_capacity(game.setup.players.len());
        for (index, setup) in game.setup.players.iter().enumerate() {
            let player = PlayerId::new(u8::try_from(index).map_err(|e| failed(&e))?);
            let name = game
                .names
                .get(usize::from(setup.colour))
                .cloned()
                .flatten()
                .filter(|_| setup.human);
            seats.push(Seat::new(player, setup.colour, setup.human, name));
        }
        let mut hot = Self {
            host,
            picks: game.seed ^ PICKS,
            told: vec![Vec::new(); seats.len()],
            given: vec![0; seats.len()],
            opening: vec![None; seats.len()],
            renewed: 0,
            before: RefCell::default(),
            seats,
            fights: VecDeque::new(),
            asked: VecDeque::new(),
            answered: Vec::new(),
            commands: vec![Vec::new(); game.setup.players.len()],
            turns: vec![(None, Vec::new()); game.setup.players.len()],
            attacks: Vec::new(),
        };
        hot.deliver(told)?;
        if let Some(on) = quick {
            hot.quick_combat(on)?;
        }
        hot.settle()?;
        Ok(hot)
    }
}

impl<H: Host> Seats<H> {
    /// What the game is made of ([`Host::manifest`]).
    #[must_use]
    pub fn manifest(&self) -> &h3_protocol::wire::game::GameManifest {
        self.host.manifest()
    }

    /// The seats, by player.
    #[must_use]
    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    /// The game's result once it is over (E27 M5 T1a; GAM-END-007), as the engine told every
    /// player (`GameEvent::GameOver`, folded into each seat's view); none while it runs.
    #[must_use]
    pub fn result(&self) -> Option<GameResult> {
        self.seats
            .iter()
            .find_map(|s| s.view.as_ref().and_then(|v| v.result))
    }
}

impl HotSeat<'_> {
    /// What the engine shows `player` now (E24, the soak: [`crate::soak`]); none while the
    /// computers' thread has the game.
    pub(crate) fn observed(
        &self,
        player: PlayerId,
        rules: &GameRuleset,
    ) -> Option<GameObservation> {
        self.host.observed(player, rules)
    }
}

impl HotSeat<'_> {
    /// Each player's start as the game `game` (the game this host started) drew it (E27 M5 T1a,
    /// [`crate::play::drawn`]; the host's, [`Local::drawn`]): the restart's, and a save's table
    /// from play (E27 M5 T4).
    #[must_use]
    pub fn drawn(&self, game: &Game) -> Vec<crate::play::DrawnStart> {
        self.host.drawn(game)
    }

    /// The setup to begin `game` (the game this host started) again from (E27 M5 T1a; CLT-Q97
    /// (a), CLT-Q178 (a); the host's, [`Local::restarted`]): its setup with each player's Random
    /// town and drawn starting hero fixed as the engine drew them.
    #[must_use]
    pub fn restarted(&self, game: &Game) -> GameSetup {
        self.host.restarted(game)
    }

    /// The game so far, as a save from play keeps it (E27 M5 T1b, for M5 T4's Save; decision
    /// 82; the host's, [`Local::saved`]).
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn saved(&self, game: &Game) -> Result<Game, String> {
        self.host.saved(game)
    }

    /// The game as it stands, for Save (the host's, [`Local::standing`]; E24 L2).
    ///
    /// # Errors
    /// [`HotSeat::replay`]'s.
    pub fn standing(&self, game: &Game) -> Result<crate::dialogs::Standing, String> {
        self.host.standing(game)
    }

    /// The battles the computers began against the humans here fought out by Auto Combat, the
    /// level-ups after them by their defaults, the computers' turns going on (E24 L2: a game with
    /// no window, `h3-map-view play --turns`); how many.
    ///
    /// # Errors
    /// The engine takes none of a side's commands; a frame does not read or fold; a battle does
    /// not end.
    pub fn fought_out(&mut self) -> Result<u32, String> {
        let mut fought = 0;
        for _ in 0..FOUGHT_OUT {
            let Some(player) = self.fighting() else {
                match self.held().filter(|_| self.computer_acts()) {
                    Some(held) if self.answer_default(held)? => continue,
                    _ => return Ok(fought),
                }
            };
            if self.fight_over(player) {
                self.returned();
                fought += 1;
            } else {
                let auto = Auto::Turn {
                    cast: true,
                    may_ask: false,
                };
                let mut told = Vec::new();
                let played = self.host.auto(player, None, auto, &mut told);
                self.deliver(told)?;
                played?;
            }
            self.settle()?;
        }
        Err("the battles against the humans do not end".into())
    }

    /// The game had back from the computers' thread, where it is there (E24 L2, [`Local::here`]):
    /// before a read of it that no frame tells ([`HotSeat::saved`], [`HotSeat::replay`]); the
    /// computers go on at the next call.
    ///
    /// # Errors
    /// The computers' run's; a frame does not fold.
    pub fn here(&mut self) -> Result<(), String> {
        let mut told = Vec::new();
        let here = self.host.here(&mut told);
        self.deliver(told)?;
        here
    }
}

impl<H: Host> Seats<H> {
    /// `player`'s seat, if it is a player of the game.
    #[must_use]
    pub fn seat(&self, player: PlayerId) -> Option<&Seat> {
        self.seats.get(player.index())
    }

    /// The human who may act now: the one whose level-up holds the game (E24 M5 T8, F1, R1-2:
    /// [`HotSeat::held`], GAM-DEC-002; a battle's defender that won, outside its turn), else the
    /// one whose turn runs; none while no human may (E10's end). In its battle (E24 M5 T6a) the
    /// human too, its legal commands the battle's: the host plays the other side at once. In a
    /// battle of two humans (E24 M5 T11b, design §5.50) the one whose turn runs while the battle is
    /// open, even while the other's side is to act (the engine's legal commands then the other's
    /// alone: the battle's seat plays them, [`HotSeat::serve`]). Read from the seats' own views
    /// since E24 M8 T1b.
    #[must_use]
    pub fn turn(&self) -> Option<PlayerId> {
        let may = |s: &&Seat| s.human && s.legal.is_some();
        let held = self.held().and_then(|p| self.seat(p)).filter(may);
        let open = self.fights.iter().find(|f| f.open);
        let fighting = || {
            open.and_then(Fight::player)
                .filter(|&p| self.seat(p).is_some_and(Seat::acting))
        };
        held.map(|s| s.player).or_else(fighting).or_else(|| {
            self.seats
                .iter()
                .find(|s| may(s) && s.acting())
                .map(|s| s.player)
        })
    }

    /// The human here whose view shows the game: whose turn runs, though another human's level-up
    /// holds the game in it (asked in that view, [`Seats::held_over`]; E24 L11: one a town
    /// event's building gave an ally's hero at the turn's start, whose view had stayed), else who
    /// may act ([`HotSeat::turn`]).
    #[must_use]
    pub fn viewer(&self) -> Option<PlayerId> {
        let held = self.held().filter(|_| self.host.whole());
        let other = |held| {
            let mut humans = self.seats.iter().filter(|s| s.human && s.player != held);
            humans.find(|s| s.acting()).map(|s| s.player)
        };
        held.and_then(other).or_else(|| self.turn())
    }

    /// The player whose level-up holds the game (GAM-DEC-002), if one does (E24 M5 T8, F1,
    /// R1-2): since E24 M8 T1b the first whose view holds a level-up open (`GameState::waiting_for`
    /// read from the seats' frames).
    #[must_use]
    pub fn held(&self) -> Option<PlayerId> {
        // Of two open at once (a town's visit's, E24 M7 T9) the one the game waits for: its seat
        // alone is told what it may do.
        let levelling = || self.seats.iter().filter(|s| s.levelling());
        let first = levelling().find(|s| s.legal.is_some());
        first.or_else(|| levelling().next()).map(|s| s.player)
    }

    /// Whether a computer's turn runs, as the humans here are told it (E24 L2: their views' player
    /// acting whom no human plays).
    #[must_use]
    pub fn computer_acts(&self) -> bool {
        let humans = self.seats.iter().filter(|s| s.human);
        let mut views = humans.filter_map(|s| s.view.as_ref());
        views
            .next()
            .is_some_and(|v| v.result.is_none() && v.players.iter().any(|p| p.acting && !p.human))
    }

    /// The human whose view waits through a computer's turn that begins with no view open (E24 L2):
    /// the one whose battle is held, else the one that viewed `last`, else the first.
    #[must_use]
    pub fn waiting(&self, last: Option<PlayerId>) -> Option<PlayerId> {
        let first = || self.seats.iter().find(|s| s.human).map(|s| s.player);
        self.fighting().or(last).or_else(first)
    }

    /// Another player whose level-up holds the game while `player`'s turn runs (E24 M5 T9b,
    /// design §5.42, `MCL-STUB-19` lifted: a two humans' battle's defender that won, asked in
    /// `player`'s view; a computer's is answered at once, [`Host::settle`]), if one does.
    #[must_use]
    pub fn held_over(&self, player: PlayerId) -> Option<PlayerId> {
        let acting = self.seat(player).is_some_and(Seat::acting);
        self.held().filter(|&p| p != player && acting)
    }

    /// The human in turn ends its turn (`GameCommand::EndTurn`, its command); the computers'
    /// turns ended after it; the human whose turn runs then.
    ///
    /// # Errors
    /// No human's turn runs; the game rejects the End Turn (its open decision); a frame does not
    /// read or fold; a computer may not end its turn.
    pub fn end_turn(&mut self) -> Result<Option<PlayerId>, String> {
        let player = self.turn().ok_or("no human's turn runs")?;
        self.command(player, GameCommand::EndTurn {})?;
        self.settle()?;
        Ok(self.turn())
    }

    /// The human `player`'s `command` (E24 M5 T4a: a walk), numbered by the host, while it is the
    /// human in turn ([`HotSeat::turn`]; E24 M5 T8, F1, R2-6: a view's command is its seat's,
    /// never the next human's): the game's rejection if it refused it, its frames folded either
    /// way (a rejection is told to the player too). A battle it began (E24 M5 T6a) is held for
    /// [`HotSeat::battle`], the other side's turns played until the human's side is to act; the
    /// computers' turns ended after it.
    ///
    /// # Errors
    /// `player` is not the human in turn nor in a trade; a frame does not read or fold; a computer
    /// may not end its turn.
    pub fn play(
        &mut self,
        player: PlayerId,
        command: GameCommand,
    ) -> Result<Option<GameReject>, String> {
        // Its turn told since another's command, whose `GameTurn` comes a frame behind its events
        // (E24 M8 T8a, the review's R1-4), waited for: at once in-process.
        // The visited hero's player manages it in a trade, on the other's turn (E24 M6 T9,
        // GAM-TEM-005): the server takes what its rules allow.
        let trade = |seat: &Seat| seat.view.as_ref().is_some_and(|v| v.trade.is_some());
        let trades =
            matches!(command, GameCommand::Manage { .. }) && self.seat(player).is_some_and(trade);
        if !trades {
            self.await_turn(player)?;
        }
        if !trades && self.turn() != Some(player) {
            let colour = self.seat(player).map_or(player.raw(), |s| s.colour);
            return Err(format!("colour {colour}: not the human in turn"));
        }
        self.forget(player, |_| true);
        self.given = self.told.iter().map(Vec::len).collect();
        let mut told = Vec::new();
        let played = self.host.play(player, None, command, &mut told);
        self.deliver(told)?;
        let played = played?;
        if self.host.whole() {
            self.settle()?;
        }
        // Over the wire (E24 M8 T4b) the command's own frames alone, so that what the seat shows
        // after it does not depend on what came since; a battle it began, its `Snapshot` too,
        // the very next frame.
        while self.opening[player.index()].is_some() && self.host.wait(remote::SILENCE)? {
            self.settle()?;
        }
        // Its `GameTurn` after its events (E24 M8 T5b2a, found by its run by hand: `Remote::play`
        // returns after the events): a seat still acting by its view waits for it, a few frames at
        // most; else a view took its turn for passed meanwhile (the window's "the turn's time ran
        // out") and a command at once was refused as not the human's in turn.
        self.await_turn(player)?;
        Ok(played.err())
    }

    /// `player`'s `GameTurn` waited for while its seat still acts by its view and has none (E24
    /// M8 T5b2a: after its command's events; since E24 M8 T6a, design-m8 §8.35, after its battle's
    /// return: the battle's last command's events end the battle before it), a few frames at most.
    /// At once in-process.
    ///
    /// # Errors
    /// The connection dropped or went silent; a frame does not fold.
    pub fn await_turn(&mut self, player: PlayerId) -> Result<(), String> {
        for _ in 0..TURN_FRAMES {
            if !self.owes_turn(player) || !self.host.wait(remote::SILENCE)? {
                break;
            }
            self.settle()?;
        }
        Ok(())
    }

    /// `player`'s battle's start waited for until its `Snapshot` says whether the seat fights it
    /// (E24 M8 T6b1, design-m8 §8.36: another player's attack on a waiting seat, its `GameEvents`
    /// and its battle's `Snapshot` in two reads), a few frames at most. At once in-process.
    ///
    /// # Errors
    /// The connection dropped or went silent; a frame does not fold.
    pub fn await_opening(&mut self, player: PlayerId) -> Result<(), String> {
        for _ in 0..TURN_FRAMES {
            if self.opening[player.index()].is_none() || !self.host.wait(remote::SILENCE)? {
                break;
            }
            self.settle()?;
        }
        Ok(())
    }

    /// The battle shown waited for until its end's events came (E24 M8 T6b1, design-m8 §8.36: the
    /// battle seat sees its end in its last `Snapshot`, the map's `GameEvents` that end it, the
    /// defender's level-ups among them, after it), a few frames at most. At once in-process.
    ///
    /// # Errors
    /// The connection dropped or went silent; a frame does not fold.
    pub fn await_end(&mut self) -> Result<(), String> {
        for _ in 0..TURN_FRAMES {
            let open = self.fights.front().is_some_and(|f| f.open);
            if !open || self.host.whole() || !self.host.wait(remote::SILENCE)? {
                break;
            }
            self.settle()?;
        }
        Ok(())
    }

    /// Whether `player`'s seat acts by its view and waits for the `GameTurn` the server tells after
    /// the events it was told (E24 M8 T6b3, design-m8 §8.38: a server's command of its own in the
    /// player's turn, the system's default answer of its level-up, whose events and turn may come
    /// in two reads): its turn runs on.
    #[must_use]
    pub fn owes(&self, player: PlayerId) -> bool {
        self.owes_turn(player)
    }

    /// Whether `player`'s seat still acts by its view outside a battle and has no `GameTurn` yet
    /// (E24 M8 T5b2a): over the wire a command's events come before it. Since E24 M8 T6b1 a
    /// seat whose level-up holds the game in another player's turn acts by it too (a defender's
    /// after its battle's end, its next one after an answer). Since E24 M8 T6b3 (design-m8 §8.38)
    /// not a seat whose game waits for another player's level-up (its clock's `waits`): the server
    /// tells it no turn until that level-up is answered.
    fn owes_turn(&self, player: PlayerId) -> bool {
        let acting = |s: &Seat| {
            let me = s.view.as_ref().and_then(|v| v.players.get(player.index()));
            let waits = s.clock.is_some_and(|c| c.waits);
            s.legal.is_none() && !waits && (me.is_some_and(|p| p.acting) || s.levelling())
        };
        // A battle over counts as none (E24 M8 T6c: a hidden battle's end, the view's pass reading
        // on before its return).
        !self.host.whole()
            && self.fights.iter().all(|f| !f.open)
            && self.opening[player.index()].is_none()
            && self.seat(player).is_some_and(acting)
    }
}

/// The most commands [`HotSeat::fought_out`] plays before it gives up (*provisional*).
const FOUGHT_OUT: u32 = 1 << 16;

/// The most frames a command over the wire waits through for its seat's `GameTurn` (E24 M8
/// T5b2a, *provisional*: the server sends it right after the command's events).
const TURN_FRAMES: u32 = 16;

impl HotSeat<'_> {
    /// `player`'s first open decision answered with the engine's default (the host's,
    /// [`Local::answer_default`]) as its command, the computers' turns played after it; whether it
    /// had one: a game's with no window alone ([`HotSeat::fought_out`]; in play a human's decision
    /// is always asked, E24 M7's review, item 3).
    ///
    /// # Errors
    /// The game rejects it; a frame does not read or fold; a computer may not end its turn.
    fn answer_default(&mut self, player: PlayerId) -> Result<bool, String> {
        let mut told = Vec::new();
        let answered = self.host.answer_default(player, &mut told);
        self.deliver(told)?;
        if !answered? {
            return Ok(false);
        }
        self.settle()?;
        Ok(true)
    }
}

impl<H: Host> Seats<H> {
    /// The humans of the battle held by side, attacker first (E24 M5 T7a: a script's battle line
    /// is the side's that acts); none without one.
    #[must_use]
    pub fn fighters(&self) -> [Option<PlayerId>; 2] {
        self.fights.front().map_or([None, None], |f| f.humans)
    }
}

impl HotSeat<'_> {
    /// The game so far as an adventure replay (E24 M5 T7a, design §5.38; the host's,
    /// [`Local::replay`]).
    ///
    /// # Errors
    /// The session keeps no commands (a game of connections; never this host's).
    pub fn replay(&self, game: &Game) -> Result<Replay, String> {
        self.host.replay(game)
    }
}

impl<H: Host> Seats<H> {
    /// The human whose battle is held and shown (E24 M5 T6a), from the command that began it until its
    /// return ([`HotSeat::returned`]); none without one. In a battle of two humans (E24 M5 T6c) the
    /// attacker, whose turn runs.
    #[must_use]
    pub fn fighting(&self) -> Option<PlayerId> {
        self.fights.front().and_then(Fight::player)
    }

    /// The colour of the other side of the human `player`'s battle held and shown whose player
    /// left the game since it began (E24 M8 T10); none without one.
    #[must_use]
    pub fn leaver(&self, player: PlayerId) -> Option<u8> {
        let fight = self.fights.front().filter(|f| f.holds(player))?;
        let against = fight.against(player)?;
        let colours = self.colours(player);
        let left = |event: &GameEvent| {
            matches!(event, GameEvent::PlayerHandedOver { player }
                if colours.get(usize::from(*player)) == Some(&against))
        };
        let told = |(_, message): &(PlayerId, ServerMessage)| matches!(message, ServerMessage::GameEvents { events, .. } if events.iter().any(left));
        fight.messages.iter().any(told).then_some(against)
    }

    /// The battle client's seat for the human's battle held (E24 M5 T6a, design §5.33): made from
    /// the player's record's header and fed every message kept since the battle's start, so that
    /// it opened (`GameSeat::opened`: the window loads it,
    /// `h3_battle_client::battle::Ground::load_game`); none without a battle held. A host makes
    /// one for each battle it shows; a later call makes another from the start. A battle of two
    /// humans (E24 M5 T6c) gets one seat over both sides (`GameSeat::both`: the attacker's record
    /// shown, the defender's turns played too).
    #[must_use]
    pub fn battle(&mut self) -> Option<GameSeat> {
        self.seat_of(0)
    }

    /// The battle `player`'s message numbered `n` started as the map hands it over (E24 M8 T8a,
    /// design-m8 §8.50): the front once the battles before it that are over were dropped (none
    /// expected: each is handed over in its order and returned), its seat as [`Seats::battle`]'s;
    /// none when it is not held.
    pub fn battle_at(&mut self, player: PlayerId, n: u32) -> Option<GameSeat> {
        while let Some(front) = self.fights.front()
            && front.began(player) != Some(n)
            && !front.open
        {
            self.fights.pop_front();
        }
        let front = self.fights.front()?;
        (front.began(player) == Some(n))
            .then(|| self.battle())
            .flatten()
    }

    /// The hidden battle `player`'s message numbered `n` started put before the battles over that wait
    /// for another human's view, as the map hands it over (E24's soak): a computer attacks a human whose
    /// view is left already, and the row's first is then none of `player`'s, whose battle never ended.
    pub fn to_front(&mut self, player: PlayerId, n: u32) {
        let at = self.fights.iter().position(|f| f.began(player) == Some(n));
        if let Some(fight) = at.and_then(|at| self.fights.remove(at)) {
            self.fights.push_front(fight);
        }
    }

    /// The number of `player`'s message that started the battle shown (E24 M8 T8a: the battle as
    /// the map's hand-over names it); none without one of its.
    #[must_use]
    pub fn began(&self, player: PlayerId) -> Option<u32> {
        self.fights.front()?.began(player)
    }

    /// The battle shown has begun on its players' screen (E24 M8, design-m8 §8.68), told the host by
    /// its name; one taken up inside it has none told: its time runs by the host's own bound.
    pub(crate) fn begin_battle(&mut self) {
        if let Some((heroes, tile)) = self.fights.front().and_then(|fight| fight.key) {
            self.host.begin(BegunScreen::Battle { heroes, tile });
        }
    }

    /// The seat of the battle `player`'s message numbered `n` started, wherever it stands in the
    /// row (E24 M8 T8a: loaded ahead of its hand-over), none dropped.
    pub fn battle_ahead(&mut self, player: PlayerId, n: u32) -> Option<GameSeat> {
        let at = self
            .fights
            .iter()
            .position(|f| f.began(player) == Some(n))?;
        self.seat_of(at)
    }

    /// The players' colours by index, as `player`'s view tells them.
    fn colours(&self, player: PlayerId) -> Vec<u8> {
        let view = self.seat(player).and_then(|s| s.view.as_ref());
        view.map_or_else(Vec::new, |v| v.players.iter().map(|p| p.colour).collect())
    }

    /// The battle client's seat for the battle `at` in the row ([`Seats::battle`]).
    fn seat_of(&mut self, at: usize) -> Option<GameSeat> {
        let fight = self.fights.get(at)?;
        let player = fight.player()?;
        let header = self.header(player);
        let other = fight.humans.into_iter().flatten().find(|&p| p != player);
        let mut seat = match other {
            Some(other) => GameSeat::both(&header, &self.header(other)),
            None => GameSeat::new(&header),
        };
        let colours = self.colours(player);
        let fight = self.fights.get_mut(at)?;
        let numbered = |seq| self.host.seat_number(seq);
        hand(&mut seat, player, &fight.messages, (&numbered, &colours));
        fight.handed = fight.messages.len();
        // Auto Combat's question a client that kept nothing finds open (E24 M8 T8a): the new seat's
        // to answer.
        if let Some(question) = fight.asked.filter(|_| fight.retold.is_some()) {
            seat.ask_again(question);
        }
        seat.opened().then_some(seat)
    }

    /// A host pass for the battle's `seat` (E24 M5 T6a, as `h3_battle_client`'s test host's): each
    /// command it sent played as its player's, with the seat's own number (the in-process session
    /// only echoes it: the host's numbers stay apart); its turn's targets asked
    /// (`GameQuery::BattleTargets`: those the rules allow the player's side); each Auto Combat
    /// turn and answer the host's ([`Host::auto`]); the host's own steps after them
    /// ([`Host::settle`]: the unowned side's turns, the computers' once the battle's end passed the
    /// turn on); the player's messages since the last pass handed to the seat. The engine's
    /// rejections of the seat's commands (told to the seat too), in order.
    ///
    /// # Errors
    /// No battle held; a frame does not read or fold; the unowned side's turns do not end; a
    /// computer may not end its turn.
    pub fn serve(&mut self, seat: &mut GameSeat) -> Result<Vec<GameReject>, String> {
        // Over the wire what came first (E24 M8 T8a): a battle over meanwhile, the next one perhaps
        // begun, takes nothing more of its seat's.
        let renewed = self.renewed;
        if !self.host.whole() {
            self.settle()?;
        }
        // The battles told anew after a re-join (E24 M8 T8a): the seat is of none of them.
        if self.renewed != renewed {
            return Ok(Vec::new());
        }
        let fight = self.fights.front().ok_or("no human's battle is held")?;
        let (first, sides) = (fight.player(), fight.humans);
        let mut refused = Vec::new();
        for sent in seat.take_outgoing() {
            if self.renewed != renewed || !self.fights.front().is_some_and(|f| f.open) {
                continue;
            }
            // The side's player (E24 M5 T6c: either human of a battle of two), else the first.
            let by = |side: Side| sides[usize::from(side == Side::Defender)].or(first);
            match sent {
                ToHost::Command { seq, command, side } => {
                    let Some(player) = by(side) else { continue };
                    let mut told = Vec::new();
                    let played = self.host.play(player, Some(seq), command, &mut told);
                    self.deliver(told)?;
                    refused.extend(self.unless_away(played)?.and_then(Result::err));
                }
                // Asked below without waiting (E24 M8 T6a): an in-process host answers at once, a
                // server at a later pass.
                ToHost::Targets { seq, side } => {
                    let Some(player) = by(side) else { continue };
                    // An earlier turn's answer, not come yet, is none of this one's.
                    self.forget(player, |q| *q == GameQuery::BattleTargets);
                    if let Some(fight) = self.fights.front_mut() {
                        fight.asks = Some((seq, player));
                    }
                }
                // Auto Combat's turn and its question's answer (E24 M5 T6d): the computer's
                // command played as the player's with the seat's number, or a question asked.
                ToHost::Auto { seq, side, cast } => {
                    let Some(player) = by(side) else { continue };
                    let may_ask = self.fights.front().is_some_and(|f| f.may_ask);
                    let auto = Auto::Turn { cast, may_ask };
                    refused.extend(self.auto(seat, (player, seq), auto)?);
                }
                ToHost::Answer { seq, side, ok } => {
                    let Some(player) = by(side) else { continue };
                    // The question or offer asked last: its Cancel clears the question for the
                    // battle (as `Live::answer`, 0x477F56 to 0x47828E); nothing asked, nothing.
                    let Some(fight) = self.fights.front_mut() else {
                        continue;
                    };
                    let Some(asked) = fight.asked.take() else {
                        continue;
                    };
                    if matches!(asked, Question::Retreat) && !ok {
                        fight.may_ask = false;
                    }
                    let auto = Auto::Answer { asked, ok };
                    refused.extend(self.auto(seat, (player, seq), auto)?);
                }
                ToHost::Begun => self.begin_battle(),
            }
        }
        self.settle()?;
        self.targets(seat)?;
        if self.renewed != renewed {
            return Ok(refused);
        }
        let colours = first.map_or_else(Vec::new, |player| self.colours(player));
        if let Some(fight) = self.fights.front_mut()
            && let Some(player) = fight.player()
        {
            let host = &self.host;
            hand(
                seat,
                player,
                fight.messages.get(fight.handed..).unwrap_or_default(),
                (&|seq| host.seat_number(seq), &colours),
            );
            fight.handed = fight.messages.len();
            // A question told by its frame alone (E24 M8 T8a: the request's answer lost with the
            // connection, told again after the re-join); one the seat shows already stays.
            if let Some(n) = fight.retold.take()
                && let Some(question) = fight.asked
                && seat.question().is_none()
            {
                seat.ask(host.seat_number(n), question);
            }
        }
        Ok(refused)
    }

    /// What a battle seat's command came to, `played`; none when the host is away (E24 M8 T8a: the
    /// connection lost under it or before it): the host has it, answered or sent once the seat is
    /// back, its answer read then as any frame.
    ///
    /// # Errors
    /// `played`'s, the host there.
    fn unless_away<T>(&self, played: Result<T, String>) -> Result<Option<T>, String> {
        match played {
            Err(_) if self.host.down() => Ok(None),
            played => played.map(Some),
        }
    }

    /// The connection dropped inside the battle shown and the seat re-taken, once the drop planned
    /// for one is due (E24 M8 T8a, [`Host::drop_in_battle`]): a command of its player's was answered
    /// there. Whether it did, what happened to `lines`; what the seat missed is folded at the next
    /// call.
    ///
    /// # Errors
    /// The re-join's.
    pub fn battle_dropped(&mut self, lines: &mut Vec<String>) -> Result<bool, String> {
        let Some(fight) = self.fights.front().filter(|f| f.open) else {
            return Ok(false);
        };
        let command = |m: &ServerMessage| {
            let battle = |c: &GameCommand| matches!(c, GameCommand::Battle { .. });
            matches!(m, ServerMessage::GameAccepted { command, .. } if battle(command))
        };
        if self.host.whole() || !fight.messages.iter().any(|(_, m)| command(m)) {
            return Ok(false);
        }
        let seat = fight.player().and_then(|p| self.seat(p));
        let day = seat.and_then(|s| s.view.as_ref()).map_or(0, |v| v.day);
        self.host.drop_in_battle(day, lines)
    }

    /// Whether the human `player`'s battle shown is open (E24 M8 T8a: a view about to open has it
    /// fought first).
    #[must_use]
    pub fn fights_on(&self, player: PlayerId) -> bool {
        self.fights
            .front()
            .is_some_and(|f| f.holds(player) && f.open)
    }

    /// Whether the human `player`'s battle shown is hidden (E24 M8 T8a: Quick Combat's, as its start
    /// told it or, that one never told, its question).
    #[must_use]
    pub fn unseen(&self, player: PlayerId) -> bool {
        self.fights
            .front()
            .is_some_and(|f| f.holds(player) && f.hidden)
    }

    /// Whether the host is away ([`Host::down`], E24 M8 T8a).
    #[must_use]
    pub fn down(&self) -> bool {
        self.host.down()
    }

    /// The battle seat's turn's targets (E24 M8 T6a, design-m8 §8.35; one question a turn since T10,
    /// §8.56, MCL-Q171 (b); [`Fight::asks`]): asked of the host without waiting ([`Seats::ask`]:
    /// sent the first time, its answer once it came), handed to `seat` by its own number; a
    /// rejection's none answers nothing (the seat asks again at its next turn). Kept until
    /// answered.
    ///
    /// # Errors
    /// The connection dropped; a frame does not fold.
    fn targets(&mut self, seat: &mut GameSeat) -> Result<(), String> {
        let Some((seq, player)) = self.fights.front().and_then(|f| f.asks) else {
            return Ok(());
        };
        let Some(answer) = self.ask(player, GameQuery::BattleTargets)? else {
            return Ok(());
        };
        if let Some(GameAnswer::BattleTargets { spells, creature }) = answer {
            seat.answer(seq, TurnTargets { spells, creature });
        }
        if let Some(fight) = self.fights.front_mut() {
            fight.asks = None;
        }
        Ok(())
    }

    /// Auto Combat's request `auto` for the seat's request numbered `seq` (E24 M5 T6d): the
    /// host's answer to it ([`Host::auto`]) taken: a command played as `player`'s, or a question
    /// asked of the seat for it. The engine's refusals, in order.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read or fold.
    fn auto(
        &mut self,
        seat: &mut GameSeat,
        (player, seq): (PlayerId, u32),
        auto: Auto,
    ) -> Result<Vec<GameReject>, String> {
        let mut told = Vec::new();
        let played = self.host.auto(player, Some(seq), auto, &mut told);
        self.deliver(told)?;
        let Some(played) = self.unless_away(played)? else {
            return Ok(Vec::new());
        };
        self.auto_played(seat, seq, Ok(played))
    }

    /// What Auto Combat's request numbered `seq` gave (`played`), taken: a question or offer
    /// asked of the seat (kept as the battle's asked last), or the engine's refusals of the
    /// commands tried, in order.
    ///
    /// # Errors
    /// `played`'s.
    fn auto_played(
        &mut self,
        seat: &mut GameSeat,
        seq: u32,
        played: Result<AutoPlayed, String>,
    ) -> Result<Vec<GameReject>, String> {
        match played? {
            AutoPlayed::Nothing => Ok(Vec::new()),
            AutoPlayed::Asked(question) => {
                if let Some(fight) = self.fights.front_mut() {
                    (fight.asked, fight.retold) = (Some(question), None);
                }
                seat.ask(seq, question);
                Ok(Vec::new())
            }
            AutoPlayed::Played(refused) => Ok(refused),
            AutoPlayed::Refused(code) => Ok(vec![code]),
        }
    }

    /// `question` asked of the human `player` in its hidden battle (E24 M8 T6c, design-m8 §8.39:
    /// the host's [`Told::Asked`], a server's `GameAsked` with no number): kept as the battle's
    /// asked last, for [`Seats::answer_hidden`]; told again (a join's) it stays one.
    fn hidden_asked(&mut self, player: PlayerId, question: Question) {
        // The battle open: the front may be over and not returned yet (E24 M8 T8a).
        let open = |f: &&mut Fight| f.open && f.holds(player);
        if let Some(fight) = self.fights.iter_mut().find(open) {
            (fight.asked, fight.hidden) = (Some(question), true);
            fight.whom = Some(player);
        }
    }

    /// `question` told the human `player` in its battle by its frame, for the request numbered `n`
    /// (E24 M8 T8a: `GameAsked`, told again after a re-join; the one a request brought is its
    /// answer's, [`Seats::auto_played`]): kept for the battle's seat, unless it was asked already.
    fn asked_again(&mut self, player: PlayerId, n: u32, question: Question) {
        let open = |f: &&mut Fight| f.open && f.holds(player);
        if let Some(fight) = self.fights.iter_mut().find(open)
            && fight.asked.is_none()
        {
            (fight.asked, fight.retold) = (Some(question), Some(n));
        }
    }

    /// The question told `player` by its frame ([`Seats::asked_again`]) forgotten once its battle went
    /// on after it, as `message` tells: it was answered.
    fn went_on(&mut self, player: PlayerId, message: &ServerMessage) {
        let ServerMessage::GameEvents { events, .. } = message else {
            return;
        };
        if !events.iter().any(|e| matches!(e, GameEvent::Battle { .. })) {
            return;
        }
        let told = |f: &&mut Fight| f.open && f.retold.is_some() && f.holds(player);
        for fight in self.fights.iter_mut().filter(told) {
            (fight.asked, fight.retold) = (None, None);
        }
    }

    /// The question or offer the human `player`'s hidden battle waits on (E24 M8 T6c, design-m8
    /// §8.39: Quick Combat's battle, its human sides the host's, the retreat test's yes asked of
    /// the human): its box over the map; none while none is asked.
    #[must_use]
    pub fn hidden_question(&self, player: PlayerId) -> Option<Question> {
        let fight = self.fights.front().filter(|f| f.holds(player))?;
        fight.asked
    }

    /// The human the question of `player`'s hidden battle was asked of ([`Seats::hidden_question`]): the
    /// other of its two where that one's side is to act.
    #[must_use]
    pub fn hidden_asks(&self, player: PlayerId) -> Option<PlayerId> {
        let fight = self.fights.front().filter(|f| f.holds(player))?;
        fight.whom.filter(|_| fight.asked.is_some())
    }

    /// The human `player`'s answer `ok` (its OK, else its Cancel) to its hidden battle's question
    /// or offer (E24 M8 T6c, design-m8 §8.39): played by the host ([`Host::auto`]'s
    /// [`Auto::Answer`], numbered by the host: over the wire the seat's next number), its frames
    /// folded, an offer asked in turn kept as the next question, then the host's own steps (the
    /// in-process host plays the battle on to its end or its next question). Nothing without a
    /// question asked.
    ///
    /// # Errors
    /// The engine takes none of the player's battle commands; a frame does not read or fold; the
    /// connection dropped.
    pub fn answer_hidden(&mut self, player: PlayerId, ok: bool) -> Result<(), String> {
        let front = self.fights.front_mut().filter(|f| f.holds(player));
        let Some((asked, whom)) = front.and_then(|f| Some((f.asked.take()?, f.whom))) else {
            return Ok(());
        };
        let player = whom.unwrap_or(player);
        let mut told = Vec::new();
        let played = self
            .host
            .auto(player, None, Auto::Answer { asked, ok }, &mut told);
        self.deliver(told)?;
        if let Some(AutoPlayed::Asked(question)) = self.unless_away(played)? {
            self.hidden_asked(player, question);
        }
        self.settle()
    }

    /// Whether the human `player`'s battle held is over (E24 M8 T6c: a hidden battle's end, which
    /// no battle seat shows): its `BattleEnded` folded.
    #[must_use]
    pub fn fight_over(&self, player: PlayerId) -> bool {
        self.fights
            .front()
            .is_some_and(|f| f.holds(player) && !f.open)
    }

    /// The human's battle handed back (E24 M5 T6a): its messages kept no longer; the human whose
    /// turn runs then (the battle's end may have passed the turn on: a player left without a hero
    /// or a town). *Provisional*: a battle still open stays the engine's (its human's legal
    /// commands the battle's), with no seat to play it. The next battle of the row is then the one
    /// shown (E24 M8 T8a).
    pub fn returned(&mut self) -> Option<PlayerId> {
        self.fights.pop_front();
        self.turn()
    }

    /// `player`'s record's header (as `GameSession::record` writes it: the game's id and manifest,
    /// the host's since E24 M8 T4c; the number of the first message kept, one more than the last
    /// told while none is).
    fn header(&self, player: PlayerId) -> GameRecordHeader {
        let told = self.told.get(player.index());
        let last = self.seat(player).map_or(0, Seat::told);
        let first = told
            .and_then(|t| t.first())
            .and_then(number)
            .unwrap_or_else(|| last.saturating_add(1));
        GameRecordHeader {
            format: h3_protocol::RECORD_FORMAT_VERSION,
            game: self.host.game(),
            player: player.raw(),
            manifest: self.host.manifest().clone(),
            first,
        }
    }

    /// `player`'s first open decision but a battle as its seat's frames told it (E24 M5 T4b,
    /// design §5.27: a visit's question's facts, a chest's gold and experience, a price; since E24
    /// M8 T3a its `GameDecision`, SRV-STUB-5 lifted), none without one.
    #[must_use]
    pub fn decision(&self, player: PlayerId) -> Option<Decision> {
        let view = self.seat(player)?.view.as_ref()?;
        view.decision.clone()
    }

    /// `player`'s own hero `hero`'s army on the map as its seat's frames told it (E24 M6 T2b: after
    /// a hire dialog's purchases; since E24 M8 T3d the creatures joined and a battle's survivors
    /// from its `GameArmies`, `SRV-STUB-9` lifted), by slot; none for a hero not its own.
    #[must_use]
    pub fn army(&self, player: PlayerId, hero: u16) -> Option<Vec<ArmyStack>> {
        let view = self.seat(player)?.view.as_ref()?;
        let hero = view.adventure.heroes.iter().find(|h| h.id == hero)?;
        hero.own.as_ref().map(|own| own.army.clone())
    }

    /// What `player`'s own hero `.0`'s screen reads while the artifact `held` is on its cursor,
    /// dropped on hero `.1` (E24 M6 T3c2b2; the meeting's since T4b4; since T9 the host's answer to
    /// `GameQuery::Held` over the seat's view, waited for as a command's), after the meeting's
    /// `steps`: none for a hero not its own, and while the host does not answer.
    #[must_use]
    pub fn artifact_held(
        &self,
        player: PlayerId,
        heroes: (u16, u16),
        (held, steps): (&Held, &[HeldStep]),
    ) -> Option<Read> {
        let view = self.seat(player)?.view.clone()?;
        let asked = crate::held::question(heroes, held, steps);
        let answer = self.host.query(player, asked)?;
        Read::of(view, answer)
    }

    /// `player`'s hero screens' combinations now `combinations` ([`Seat::combinations`], E24 M6
    /// T3c2b2): kept for its next screen; nothing for a player not of the game.
    pub fn remember(&mut self, player: PlayerId, combinations: BTreeSet<u32>) {
        if let Some(seat) = self.seats.get_mut(player.index()) {
            seat.combinations = combinations;
        }
    }

    /// `player`'s own hero `hero`'s facts as its seat's frames told them (E24 M6 T1b1; since E24
    /// M8 T3c its snapshot's and `GameFacts`, `MCL-STUB-100` lifted), none for a hero not its own.
    #[must_use]
    pub fn facts(&self, player: PlayerId, hero: u16) -> Option<HeroFacts> {
        let view = self.seat(player)?.view.as_ref()?;
        view.heroes.iter().find(|h| h.id == hero)?.facts.clone()
    }

    /// `player`'s `query` of the running game ([`Host::query`], E24 M5 T4a: a hero's moves); none
    /// while the game does not answer (not started, paused).
    #[must_use]
    pub fn query(&self, player: PlayerId, query: GameQuery) -> Option<GameAnswer> {
        self.host.query(player, query)
    }

    /// `player`'s `query` asked without waiting (E24 M8 T5a, the user: the window's queries
    /// asynchronous; [`Host::send`]): its answer once it came (none inside: the game does not
    /// answer), else none, the query sent the first time it is asked and the host's frames that
    /// came meanwhile folded at each later ask ([`Seats::listen`]). The in-process host answers
    /// at once.
    ///
    /// # Errors
    /// The connection dropped; a frame does not fold.
    pub fn ask(
        &mut self,
        player: PlayerId,
        query: GameQuery,
    ) -> Result<Option<Option<GameAnswer>>, String> {
        let wanted = |asked: &VecDeque<(PlayerId, GameQuery, bool)>| {
            (asked.iter()).any(|(p, q, wanted)| *wanted && *p == player && *q == query)
        };
        if wanted(&self.asked) {
            self.settle()?;
        }
        for (_, answer) in self.host.answers() {
            if let Some((p, q, true)) = self.asked.pop_front() {
                self.answered.push((p, q, answer));
            }
        }
        if let Some(at) = self
            .answered
            .iter()
            .position(|(p, q, _)| *p == player && *q == query)
        {
            return Ok(Some(self.answered.remove(at).2));
        }
        if wanted(&self.asked) {
            return Ok(None);
        }
        let answer = self.host.send(player, query.clone())?;
        if answer.is_none() {
            self.asked.push_back((player, query, true));
        }
        Ok(answer)
    }

    /// `player`'s queries `which` asked and not answered, or answered and not taken, no longer
    /// wanted (E24 M8 T5a): its command, or a battle's next turn, changes what they ask about.
    fn forget(&mut self, player: PlayerId, which: impl Fn(&GameQuery) -> bool) {
        for asked in &mut self.asked {
            asked.2 &= asked.0 != player || !which(&asked.1);
        }
        (self.answered).retain(|(p, query, _)| *p != player || !which(query));
    }

    /// `player`'s looks at the map's tiles and monsters no longer wanted ([`Self::forget`]): the popup
    /// they were asked for is gone, and what one asked at a later press tells is the map's as it stands
    /// then.
    pub fn forget_looks(&mut self, player: PlayerId) {
        self.forget(player, |query| {
            matches!(query, GameQuery::Tile { .. } | GameQuery::Monster { .. })
        });
    }

    /// The host's clock reads `now`, in milliseconds ([`Host::elapse`]): a turn whose time ran out
    /// ended by the session, its frames folded; the host's own steps after it ([`Host::settle`]:
    /// the unowned battle side's turns, E24 M5 T6a: a human's side the session played for it, and
    /// the computers' turns).
    ///
    /// On this machine not while a battle of a human's is held, from its start to its return, shown or
    /// hidden: it pauses the turn's timer (MCL-Q75 (b), the user's; `turn_timer_pause` 0x4AD4AC to
    /// `turn_timer_resume` 0x4AE942). A walk's time (which reads no clock either) is counted by the
    /// reading after it: read before the hand-over it ended the turn in the battle, whose human's side
    /// the session then played (R-join-2). Nor while a level-up holds the game (play's clock stands
    /// meanwhile): the session runs no turn's timer then and drops what a reading brings (R-last-2).
    ///
    /// # Errors
    /// A frame does not read or fold; the unowned side's turns do not end; a computer may not end
    /// its turn.
    pub fn elapse(&mut self, now: u64) -> Result<(), String> {
        if self.host.whole() && (!self.fights.is_empty() || self.held().is_some()) {
            return self.settle();
        }
        let mut told = Vec::new();
        let elapsed = self.host.elapse(now, &mut told);
        self.deliver(told)?;
        elapsed?;
        self.settle()?;
        Ok(())
    }

    /// When the host's clock should next read ([`Host::deadline`]); none while no timer runs.
    #[must_use]
    pub fn deadline(&self) -> Option<u64> {
        self.host.deadline()
    }

    /// The events `player` was told since its last command's acceptance (`GameAccepted`), in
    /// order (E24 M7 T3a2: the town screen's visit's boxes, read from the frames as delivered);
    /// none for a player outside the game.
    #[must_use]
    pub fn last_events(&self, player: PlayerId) -> Vec<GameEvent> {
        let told = self.told.get(player.index()).map_or(&[][..], Vec::as_slice);
        let accepted = told
            .iter()
            .rposition(|m| matches!(m, ServerMessage::GameAccepted { .. }));
        let since = accepted.map_or(0, |at| at + 1);
        told[since..]
            .iter()
            .filter_map(|m| match m {
                ServerMessage::GameEvents { events, .. } => Some(events.iter().cloned()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The events `player` was told since the last command any seat gave ([`Self::play`]), in
    /// order (E24 M7 T9, MCL-Q325 (b): what a visit in another player's turn gave its hero, lent to
    /// the screen both share); none for a player outside the game.
    #[must_use]
    pub fn since_command(&self, player: PlayerId) -> Vec<GameEvent> {
        let index = player.index();
        let since = self.given.get(index).copied().unwrap_or(0);
        let told = self.told.get(index).and_then(|told| told.get(since..));
        (told.unwrap_or_default().iter())
            .filter_map(|m| match m {
                ServerMessage::GameEvents { events, .. } => Some(events.iter().cloned()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The events `player` was told in its messages numbered past `after`, up to `upto`, in order
    /// (E24 M8 T8b: what its view tells of the eliminations since it last looked).
    #[must_use]
    pub fn events_since(&self, player: PlayerId, after: u32, upto: u32) -> Vec<GameEvent> {
        let told = self.told.get(player.index()).map_or(&[][..], Vec::as_slice);
        let new = |m: &&ServerMessage| number(m).is_some_and(|n| n > after && n <= upto);
        told.iter()
            .filter(new)
            .filter_map(|m| match m {
                ServerMessage::GameEvents { events, .. } => Some(events.iter().cloned()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// `player`'s view as the messages it was told before the one numbered `n` left it (E24 L3, R-l3-5):
    /// the game as a map behind what it was told shows it; none where its record begins later. The
    /// last one asked is kept: its messages are folded once, not at each pass (R-l12-7: about 2 300 of
    /// them on a small map's day 29).
    #[must_use]
    pub fn view_before(&self, player: PlayerId, n: u32) -> Option<GameObservation> {
        let of = [player.raw().into(), n, self.renewed];
        if let Some((_, view)) = self.before.borrow().as_ref().filter(|(k, _)| *k == of) {
            return Some(view.clone());
        }
        let view = self.folded_before(player, n)?;
        *self.before.borrow_mut() = Some((of, view.clone()));
        Some(view)
    }

    /// [`Seats::view_before`], folded.
    fn folded_before(&self, player: PlayerId, n: u32) -> Option<GameObservation> {
        let told = self.told.get(player.index())?;
        let later = |m: &ServerMessage| number(m).is_some_and(|k| k >= n);
        let told = told.split(later).next().unwrap_or_default();
        let whole = |m: &ServerMessage| matches!(m, ServerMessage::GameSnapshot { .. });
        let from = told.iter().rposition(whole)?;
        let mut seat = Seat::new(player, player.raw(), true, None);
        for message in &told[from..] {
            seat.fold(message.clone()).ok()?;
        }
        seat.view
    }

    /// `player`'s record so far (E24 M8 T1b: its header and its frames as delivered, as
    /// `GameSession::record` writes it: the header line, then one line per message), none for a
    /// player outside the game.
    #[must_use]
    pub fn record(&self, player: PlayerId) -> Option<String> {
        let told = self.told.get(player.index())?;
        let mut text = codec::encode_text(&self.header(player));
        for message in told {
            text.push('\n');
            text.push_str(&codec::encode_text(message));
        }
        Some(text)
    }

    /// The number of the first message of `player`'s record (E24 M8 T5c2: one past 1 once a
    /// snapshot after a gap began it anew), none for a player outside the game or before its
    /// first message.
    #[must_use]
    pub fn first(&self, player: PlayerId) -> Option<u32> {
        self.told.get(player.index())?.first().and_then(number)
    }

    /// `player`'s record of its messages numbered `first` to `last` (E24 M8 T4c: the part a
    /// server's record of the seat holds, to compare with it), its header's `first` the first of
    /// them (one more than `last` when none is); none for a player outside the game.
    #[must_use]
    pub fn record_span(&self, player: PlayerId, first: u32, last: u32) -> Option<String> {
        let told = self.told.get(player.index())?;
        let mut header = self.header(player);
        let span = |m: &&ServerMessage| number(m).is_some_and(|n| (first..=last).contains(&n));
        let messages: Vec<&ServerMessage> = told.iter().filter(span).collect();
        header.first = messages
            .first()
            .and_then(|m| number(m))
            .unwrap_or_else(|| last.saturating_add(1));
        let mut text = codec::encode_text(&header);
        for message in messages {
            text.push('\n');
            text.push_str(&codec::encode_text(message));
        }
        Some(text)
    }

    /// `player`'s view left now (E24 M5 T3b, [`Left`]); none for a player outside the game or
    /// before its snapshot.
    #[must_use]
    pub fn leave(&self, player: PlayerId) -> Option<Left> {
        let seat = self.seat(player)?;
        Some(Left {
            n: seat.n,
            view: seat.view.clone()?,
        })
    }

    /// What `player`'s seat was told of the game as it began: its record's first message where that
    /// is the game's first snapshot, none of a seat that joined later.
    #[must_use]
    pub fn first_told(&self, player: PlayerId) -> Option<&GameObservation> {
        match self.told.get(player.index())?.first()? {
            ServerMessage::GameSnapshot { n: 1, observation } => Some(observation),
            _ => None,
        }
    }

    /// Whether `player`'s seat still stands in its game's opening (E24 M8 T7e, *provisional*): its
    /// record from the game's start, the first day, no command of its own in it, its own first turn
    /// not over. Its first view then begins at the record's start (the day's events, another's turn
    /// played from its beginning: E24 M8 T5b2a); any other seat's where it stands
    /// ([`Self::leave`]): one taken again by a client that kept only its token has its past in the
    /// record, which no view plays again.
    #[must_use]
    pub fn opening(&self, player: PlayerId) -> bool {
        let told = self.told.get(player.index());
        let (Some(told), Some(seat)) = (told, self.seat(player)) else {
            return false;
        };
        let Some(observation) = self.first_told(player) else {
            return false;
        };
        let began = (observation.players.get(player.index())).is_some_and(|p| p.acting);
        // Something told while its own turn ran, whatever answered it: a restarted server tells its
        // last round again without a `GameAccepted` (E24 L8b, `GameSession::reopened_told`).
        let me = player.raw();
        let starts =
            |e: &GameEvent| matches!(e, GameEvent::TurnStarted { player } if *player == me);
        let mut runs = began;
        let acted = told.iter().skip(1).any(|m| {
            let within = runs && matches!(m, ServerMessage::GameEvents { .. });
            runs |= events(m).iter().any(starts);
            within
        });
        seat.view.as_ref().map(|v| v.day) == Some(observation.day)
            && !acted
            && !(told.iter()).any(|m| matches!(m, ServerMessage::GameAccepted { .. }))
            && (seat.acting() || !(began || seat.turns > 0))
    }

    /// `player`'s record since its view was left at `left` (E24 M5 T3b), as the map client's live
    /// start reads it (`h3_map_view::engine::live`): its first message a snapshot of the view
    /// then (numbered as the message it was left at, the record's `first`), then the record's
    /// later messages; its whole record without one. Read from the seat's frames as delivered (E24
    /// M5 T8, F1, R1-5: no text written and read again).
    ///
    /// # Errors
    /// `player` is not a player of the game.
    pub fn since(
        &self,
        player: PlayerId,
        left: Option<&Left>,
    ) -> Result<(GameRecord, Live), String> {
        let told = self
            .told
            .get(player.index())
            .ok_or_else(|| format!("no record of player {}", player.index()))?;
        let Some(left) = left else {
            let mut messages = told.clone();
            self.others_attacked(player, &mut messages);
            let record = GameRecord {
                header: self.header(player),
                messages,
            };
            let turns = self.turns[player.index()].1.clone();
            return Ok((record, self.live(player, turns)));
        };
        let later = (told.iter()).position(|m| number(m).is_some_and(|n| n > left.n));
        self.span(player, left, &told[later.unwrap_or(told.len())..])
    }

    /// `player`'s record of the messages `later` told it after its view was left at `left`.
    ///
    /// # Errors
    /// `player` is not a player of the game.
    fn span(
        &self,
        player: PlayerId,
        left: &Left,
        later: &[ServerMessage],
    ) -> Result<(GameRecord, Live), String> {
        let mut header = self.header(player);
        let later = later.iter().filter(|m| number(m).is_some());
        // A hero another's turn brought into sight since (E24 M5 T11b, design §5.50,
        // *provisional*): its look as the record's `HeroSighted` tells it (protocol v104), folded
        // into the start so that the view lays it out, on the tile it first came into sight on.
        let mut view = left.view.clone();
        sight(&mut view, later.clone());
        let snapshot = ServerMessage::GameSnapshot {
            n: left.n,
            observation: view,
        };
        let mut messages: Vec<_> = core::iter::once(snapshot).chain(later.cloned()).collect();
        self.others_attacked(player, &mut messages);
        header.first = left.n;
        let turns = self.turns[player.index()].1.iter();
        let turns = turns.filter(|turn| turn.n > left.n).cloned().collect();
        Ok((GameRecord { header, messages }, self.live(player, turns)))
    }

    /// What a view of `player`'s start reads beside its record, the shown computers' turns `turns`.
    fn live(&self, player: PlayerId, turns: Vec<HostTurn>) -> Live {
        Live {
            picks: Some(self.picks),
            turns,
            lent: self.lent(player),
        }
    }

    /// The place in `player`'s record of the message that told its last turn's end; none where the
    /// record holds none.
    fn ended(&self, player: PlayerId) -> Option<usize> {
        let me = player.raw();
        let mine = |e: &GameEvent| matches!(e, GameEvent::TurnEnded { player } if *player == me);
        let told = self.told.get(player.index())?;
        told.iter().rposition(|m| events(m).iter().any(mine))
    }

    /// `player`'s view once all that the message at `place` of its record began was told, with the
    /// place of the message after it ([`Left`]). None before its first snapshot.
    fn stood(&self, player: PlayerId, place: usize) -> Option<(usize, Left)> {
        let (told, seat) = (self.told.get(player.index())?, self.seat(player)?);
        let next = place + 1;
        let rest = told.get(next..)?.iter().position(tells_a_command);
        let next = rest.map_or(told.len(), |k| next + k);
        let mut then = Seat::new(player, seat.colour, seat.human, None);
        for message in &told[..next] {
            then.fold(message.clone()).ok()?;
        }
        Some((
            next,
            Left {
                n: then.n,
                view: then.view?,
            },
        ))
    }

    /// The others' last turns before `player`'s own that runs, as its record tells them (E24 L8,
    /// `crate::others_play`): from its last turn's end, or its record's start, to what its own
    /// turn's start told, for its view that began at `began`. None while its own does not run, where
    /// its record begins inside it or tells none before it; and where the view has them all: one of
    /// the whole record (none), or one that began before anything was told after that end.
    #[must_use]
    pub fn others(&self, player: PlayerId, began: Option<&Left>) -> Option<(GameRecord, Live)> {
        let began = began?.n;
        let (from, left) = self.stood(player, self.ended(player).unwrap_or(0))?;
        let told = &self.told[player.index()][from..];
        let before = |m: &ServerMessage| number(m).is_some_and(|n| n <= began);
        if !told.iter().any(|m| before(m) && !events(m).is_empty()) {
            return None;
        }
        let me = player.raw();
        let mine = |e: &GameEvent| matches!(e, GameEvent::TurnStarted { player } if *player == me);
        let start = told.iter().position(|m| events(m).iter().any(mine))?;
        let rest = told[start + 1..].iter().position(tells_a_command);
        let last = rest.map_or(told.len(), |k| start + 1 + k);
        self.span(player, &left, &told[..last]).ok()
    }

    /// Where the views of the humans of a loaded game begin (E24 L8): the one's whose turn runs as
    /// its turn now stands, its last `GameTurn` after it; any other's where its last turn left it,
    /// so that its next begins with all it missed, as in a game played on: at its end, or with the
    /// computers' turns after it, which its view waited through (E24 L2), as the next human's began.
    /// By the player.
    #[must_use]
    pub fn loaded(&self) -> BTreeMap<usize, Left> {
        let humans = self.seats.iter().filter(|s| s.human);
        let left = |seat: &Seat| {
            if !seat.acting() {
                let me = seat.player;
                let human = |p: u8| {
                    let mut others = self.seats.iter().filter(|s| s.human && s.player != me);
                    others.any(|s| s.player.raw() == p)
                };
                let begins = |e: &GameEvent| matches!(e, GameEvent::TurnStarted { player } if human(*player));
                let place = self.ended(me).map_or(0, |end| {
                    let since = self.told[me.index()][end..].iter();
                    let next = { since }.position(|m| events(m).iter().any(begins));
                    end + next.unwrap_or(0)
                });
                return Some(self.stood(me, place)?.1);
            }
            let told = self.told.get(seat.player.index())?;
            let turn = (told.iter()).rposition(|m| matches!(m, ServerMessage::GameTurn { .. }))?;
            Some(Left {
                n: number(&told[turn])?.saturating_sub(1),
                view: seat.view.clone()?,
            })
        };
        humans
            .filter_map(|seat| Some((seat.player.index(), left(seat)?)))
            .collect()
    }

    /// The machine's Quick Combat setting `on` (play's `Settings::quick_combat`, E24 M8 T6c,
    /// design-m8 §8.39: the original's mark, `system_options_run` 0x5B30B0 and `game_main`
    /// 0x4EFE03) sent for each human seat here whose view holds another (`GameCommand::
    /// QuickCombat`, numbered by the host, legal at any time): a hot seat's every human, so that
    /// its battles are hidden by the machine's setting; a server's seat its own player. How many
    /// the game took, and its refusal if it refused one (E24 M8 T8a, the review's R6-7: over, or
    /// paused; it harms nothing, the view still holds the other and the next call sends it again).
    ///
    /// # Errors
    /// A frame does not read or fold; the connection dropped.
    pub fn quick_combat(&mut self, on: bool) -> Result<(usize, Option<GameReject>), String> {
        let differ: Vec<PlayerId> = (self.seats.iter())
            .filter(|s| s.human && s.view.as_ref().is_some_and(|v| v.quick_combat != on))
            .map(|s| s.player)
            .collect();
        let mut taken = 0;
        for &player in &differ {
            if let Some(code) = self.given(player, GameCommand::QuickCombat { on })? {
                return Ok((taken, Some(code)));
            }
            taken += 1;
            // Over the wire its turn told after the command's events, as after any command.
            self.await_turn(player)?;
        }
        Ok((taken, None))
    }

    /// `player`'s `command`, numbered by the host, played and its frames folded.
    ///
    /// # Errors
    /// The game's rejection; a frame does not read or fold.
    fn command(&mut self, player: PlayerId, command: GameCommand) -> Result<(), String> {
        let Some(code) = self.given(player, command)? else {
            return Ok(());
        };
        let colour = self.seats[player.index()].colour;
        Err(format!(
            "colour {colour}: the game rejects its command: {code:?}"
        ))
    }

    /// `player`'s `command`, numbered by the host, played and its frames folded, a rejection's too
    /// (told to the player): the game's rejection if it refused it.
    ///
    /// # Errors
    /// A frame does not read or fold; the connection dropped.
    fn given(
        &mut self,
        player: PlayerId,
        command: GameCommand,
    ) -> Result<Option<GameReject>, String> {
        self.forget(player, |_| true);
        let mut told = Vec::new();
        let played = self.host.play(player, None, command, &mut told);
        self.deliver(told)?;
        Ok(played?.err())
    }

    /// The host's own steps after a call ([`Host::settle`]: the battle sides no human plays and the
    /// computers' turns played, or what their thread told since), their frames folded.
    ///
    /// # Errors
    /// [`Host::settle`]'s; a frame does not fold.
    fn settle(&mut self) -> Result<(), String> {
        let mut told = Vec::new();
        let settled = self.host.settle(&mut told);
        self.deliver(told)?;
        settled
    }

    /// What the host told folded into the players' seats, in order; a human's battle's kept from
    /// its start (E24 M5 T6a, [`HotSeat::keep`]), closed at its end. A human's view after its
    /// battle is its frames' alone since E24 M8 T3e1 (its survivors from the `GameArmies`, its
    /// spoils and level-ups from the `GameDetails`), as a client of a server's: from E24 M5 T6a to
    /// M8 T3d the engine's projection replaced it there (`Told::Ended`).
    ///
    /// # Errors
    /// A frame is not a player of the game's; it does not fold.
    fn deliver(&mut self, told: Vec<Told>) -> Result<(), String> {
        // The players whose record began in these.
        let mut begun = Vec::new();
        for told in told {
            let (to, message, command) = match told {
                Told::Frame(to, message, command) => (to, message, command),
                // The in-process host's question in a hidden battle (E24 M8 T6c): the battle's
                // asked last, for the human's answer.
                // stub: MCL-STUB-40 (a hot seat's hidden question is no frame: its record holds none)
                Told::Asked { player, question } => {
                    self.hidden_asked(player, question);
                    continue;
                }
                // What this machine shows of a computer's command (E24 L6), whose frames follow.
                Told::Turn(turn) => {
                    self.turn_shown(&turn);
                    continue;
                }
                // A restarted server's (E24 M8 T8a): what it told before is another record.
                Told::Afresh(player) => {
                    if let Some(seat) = self.seats.get_mut(player.index()) {
                        seat.n = 0;
                        self.told[player.index()].clear();
                        self.renew(player);
                    }
                    continue;
                }
            };
            // A server's own question in a hidden battle (E24 M8 T6c, `GameAsked` with no
            // number; told again after a join): the same. One with a number is a battle seat's.
            if let ServerMessage::GameAsked { seq, question, .. } = &message {
                let question = question_of(*question);
                match seq {
                    None => self.hidden_asked(to, question),
                    Some(n) => self.asked_again(to, *n, question),
                }
            }
            let seat = self.seats.get(to.index());
            let seat = seat.ok_or_else(|| format!("a frame for player {}, no seat", to.index()))?;
            let (human, last) = (seat.human, seat.n);
            let snapshot = matches!(message, ServerMessage::GameSnapshot { .. });
            if snapshot && last == 0 {
                begun.push(to);
            }
            // A snapshot after a gap begins the record anew (E24 M8 T4c), as the server's was cut
            // there: its battles too, one open in the snapshot (E24 M8 T8a).
            if snapshot && number(&message) > Some(last.saturating_add(1)) {
                self.told[to.index()].clear();
                self.renew(to);
                begun.push(to);
            }
            if let ServerMessage::GameEvents { n, events } = &message {
                if command > 0 {
                    self.commands[to.index()].push((command, *n));
                }
                let (due, kept) = &mut self.turns[to.index()];
                if let Some(turn) = due.take() {
                    let (seen, rest) = seen_of(HostTurn { n: *n, ..turn }, events);
                    kept.push(seen);
                    *due = rest;
                }
            }
            if human {
                self.went_on(to, &message);
                self.keep(to, &message);
            }
            self.told[to.index()].push(message.clone());
            self.seats[to.index()].fold(message)?;
        }
        // The battles of a record told whole that are over in it (E24 M8 T8a: a seat re-taken by a
        // client that kept nothing, or told afresh): nobody's to show.
        for player in begun {
            self.past(player);
        }
        // A battle's start no snapshot of the seat's followed: one it only sees. A host that tells
        // its frames piecemeal (E24 M8 T4b, a server's connection) keeps it until the seat's next
        // message says which.
        if self.host.whole() {
            for index in 0..self.opening.len() {
                self.flush(index);
            }
        }
        Ok(())
    }

    /// What the host shows of a computer's next command (E24 L6, `turn`) kept for each human's next
    /// `GameEvents`, that command's: a hero chosen by its id where the player's view holds it now
    /// (what it sees), else as one it does not see. One whose command the game refused is told with
    /// the next's.
    fn turn_shown(&mut self, turn: &HostTurn) {
        for (seat, (due, _)) in self.seats.iter().zip(&mut self.turns) {
            let Some(view) = seat.view.as_ref().filter(|_| seat.human) else {
                continue;
            };
            let seen = |hero: &u16| view.adventure.heroes.iter().any(|h| h.id == *hero);
            let due = due.get_or_insert_default();
            due.glass = turn.glass.or(due.glass);
            due.chosen
                .extend(turn.chosen.iter().map(|hero| hero.filter(seen)));
            due.steps.clone_from(&turn.steps);
            due.garrison = turn.garrison;
        }
    }

    /// The human `player`'s messages begin anew (E24 M8 T8a: a record cut or told afresh while its
    /// seat was away): the battles held for it dropped, those of its new messages kept as they come.
    fn renew(&mut self, player: PlayerId) {
        self.opening[player.index()] = None;
        self.commands[player.index()].clear();
        self.seats[player.index()].legal = None;
        self.fights.retain(|f| !f.holds(player));
        self.renewed = self.renewed.wrapping_add(1);
    }

    /// How many times a player's messages began anew (E24 M8 T8a): a battle's seat made before the
    /// last is of no battle held now.
    #[must_use]
    pub const fn renewed(&self) -> u32 {
        self.renewed
    }

    /// The human `player`'s battles held that are over dropped (E24 M8 T8a): a view begins after
    /// them.
    pub fn past(&mut self, player: PlayerId) {
        self.fights.retain(|f| f.open || !f.holds(player));
    }

    /// The human `player`'s `message` kept for its battle's seat (E24 M5 T6a): from the
    /// `GameEvents` whose `BattleStarted` opens a battle with a side of its, every later message of
    /// its until the battle's return, a battle begun since taking those after its start (E24 M8
    /// T8a: the battles in a row). Since E24 M8 T1b read from the seat's frames: a battle's start is
    /// held ([`Opening`]) until the battle's own `Snapshot` for the seat's side follows it (a battle
    /// it sees another's fight is not: none follows). A battle of two humans (E24 M5 T6c) keeps both
    /// players' messages in the order delivered: the second's start, its first message there, joins
    /// the first's by the battle's heroes and tile.
    fn keep(&mut self, player: PlayerId, message: &ServerMessage) {
        let index = player.index();
        let turned = turned(message);
        if !turned.is_empty() {
            self.turn_fights(player, message, &turned);
            return;
        }
        if let Some(opening) = self.opening[index].as_mut() {
            match message {
                ServerMessage::Snapshot { observation, .. } if !observation.spectator => {
                    let side = observation.viewer;
                    opening.messages.push(message.clone());
                    if let Some(opening) = self.opening[index].take() {
                        self.open(player, side, opening);
                    }
                    return;
                }
                // What the session tells between a command's events and the `Snapshot` of the
                // battle they start (`GameSession::tell`'s order); one they end too has its own
                // right after them.
                ServerMessage::GameReveal { .. }
                | ServerMessage::GameDecision { .. }
                | ServerMessage::GameFacts { .. }
                | ServerMessage::GameArmies { .. }
                | ServerMessage::GameDetails { .. }
                | ServerMessage::GameQuests { .. }
                    if !opening.over =>
                {
                    opening.messages.push(message.clone());
                    return;
                }
                // Anything else: no `Snapshot` follows, a battle the seat only sees.
                _ => self.flush(index),
            }
        }
        // The game's snapshot holds its battle (E24 M8 T8a): a later one of the battle held open,
        // else a battle whose start its client never had.
        if let ServerMessage::GameSnapshot { observation, .. } = message
            && let Some(battle) = observation.battle.as_ref().filter(|b| !b.spectator)
            && !self.fights.iter().any(|f| f.open && f.holds(player))
        {
            let mut fight = Fight::new(None, (true, false));
            fight.humans[usize::from(battle.viewer == Side::Defender)] = Some(player);
            fight.messages.push((player, message.clone()));
            self.fights.push_back(fight);
            return;
        }
        self.add(player, message);
    }

    /// The human `player`'s `message`, whose events start and end battles (`turned`, in their order;
    /// E24 M8 T8a): an end closes the battle the same message started, else the first open one of
    /// the player's (the engine queues a player's second battle behind its first), which keeps the
    /// message; a start is held as an [`Opening`].
    fn turn_fights(&mut self, player: PlayerId, message: &ServerMessage, turned: &[Turned]) {
        let index = player.index();
        // A start no snapshot followed: a battle it only sees.
        self.flush(index);
        let mut kept = false;
        for what in turned {
            match (*what, self.opening[index].as_mut()) {
                (Turned::Started(key, hidden), _) => {
                    self.opening[index] = Some(Opening {
                        key,
                        hidden,
                        messages: vec![message.clone()],
                        over: false,
                    });
                }
                (Turned::Ended, Some(opening)) => opening.over = true,
                (Turned::Ended, None) => {
                    let open = |f: &&mut Fight| f.open && f.holds(player);
                    if let Some(fight) = self.fights.iter_mut().find(open) {
                        fight.open = false;
                        fight.messages.push((player, message.clone()));
                        kept = true;
                    }
                    let mut attacks = self.attacks.iter_mut();
                    if let Some(attack) = attacks.find(|a| a.player == player && a.ended.is_none())
                    {
                        let n = number(message).unwrap_or(0);
                        let command = command_of(&self.commands[index], n);
                        attack.ended = ended_by(message).map(|e| (command, e));
                    }
                }
            }
        }
        if !kept && self.opening[index].is_none() {
            self.add(player, message);
        }
    }

    /// The human `player`'s `message` added to the last battle of the row it fights, if one is
    /// held.
    fn add(&mut self, player: PlayerId, message: &ServerMessage) {
        if let Some(fight) = self.fights.iter_mut().rfind(|f| f.holds(player)) {
            fight.messages.push((player, message.clone()));
        }
    }

    /// The battle of `opening` opened for the human `player` on `side`, its first messages kept: a
    /// battle of two humans' other side joins the battle held (E24 M5 T6c); else it is held behind
    /// those held (E24 M8 T8a), over already when its start's message ended it.
    fn open(&mut self, player: PlayerId, side: Side, opening: Opening) {
        let at = usize::from(side == Side::Defender);
        self.attack(player, side, &opening);
        let Opening {
            key,
            hidden,
            messages,
            over,
        } = opening;
        let joins = |f: &Fight| f.key == Some(key) && f.humans[at].is_none() && !f.holds(player);
        if !self.fights.iter().any(joins) {
            self.fights
                .push_back(Fight::new(Some(key), (!over, hidden)));
        }
        if let Some(fight) = self.fights.iter_mut().rfind(|f| joins(f)) {
            fight.humans[at] = Some(player);
            fight
                .messages
                .extend(messages.into_iter().map(|m| (player, m)));
        }
    }

    /// The battle of `opening` kept as a computer's attack on the human `player` (E24 L2,
    /// [`Attack`]), where it defends it in a computer's turn of a game on this machine.
    fn attack(&mut self, player: PlayerId, side: Side, opening: &Opening) {
        let began = opening.messages.first().and_then(|first| {
            let ServerMessage::GameEvents { n, events } = first else {
                return None;
            };
            let started = |e: &&GameEvent| matches!(e, GameEvent::BattleStarted { heroes, tile, .. } if (*heroes, *tile) == opening.key);
            Some((*n, events.iter().find(started)?.clone(), ended_by(first)))
        });
        let view = self.seat(player).and_then(|s| s.view.as_ref());
        let (Side::Defender, true, true, Some((n, started, ended)), Some(view)) =
            (side, self.host.whole(), self.computer_acts(), began, view)
        else {
            return;
        };
        let kind = attacked(view, &opening.key);
        let command = command_of(&self.commands[player.index()], n);
        self.attacks.push(Attack {
            player,
            n,
            started: (command, started),
            ended: ended.filter(|_| opening.over).map(|e| (command, e)),
            kind,
        });
    }

    /// The number of `player`'s message of the command `command` ([`Seats::commands`]), and whether it
    /// was told of it at all: else its last one before it, so that nothing put there is lost. None
    /// before its first.
    fn numbered(&self, player: PlayerId, command: usize) -> Option<(u32, bool)> {
        let told = self.commands.get(player.index())?;
        let after = told.partition_point(|&(of, _)| of <= command);
        let &(of, n) = told.get(after.checked_sub(1)?)?;
        Some((n, of == command))
    }

    /// The computer's attack that `viewer`'s record numbers `battle` ([`Seats::since`]): the human
    /// attacked and its own message's number; none for no attack.
    fn attack_of(&self, viewer: PlayerId, battle: u32) -> Option<&Attack> {
        self.attacks.iter().find(|a| {
            let n = if a.player == viewer {
                Some(a.n)
            } else {
                self.numbered(viewer, a.started.0).map(|(n, _)| n)
            };
            n == Some(battle)
        })
    }

    /// The human whose battle `viewer`'s record numbers `battle`, with its own message's number:
    /// another's here where a computer attacked it (E24 L2), else its own.
    #[must_use]
    pub fn fought_as(&self, viewer: PlayerId, battle: u32) -> (PlayerId, u32) {
        (self.attack_of(viewer, battle)).map_or((viewer, battle), |a| (a.player, a.n))
    }

    /// What the computer's attack that `viewer`'s record numbers `battle` is on, and whose
    /// ([`Attack`]); none for no attack.
    #[must_use]
    pub fn attacked(&self, viewer: PlayerId, battle: u32) -> Option<(PlayerId, Attacked)> {
        self.attack_of(viewer, battle).map(|a| (a.player, a.kind))
    }

    /// What the other humans here were told of their heroes by the commands that built a town
    /// event's buildings in `player`'s towns ([`Live::lent`]; E24 L11, `MCL-STUB-219` lifted), by
    /// the number of `player`'s message of the command; none over a server, whose client holds its
    /// own seat's frames alone (`docs/06-security.md`).
    fn lent(&self, player: PlayerId) -> Vec<(u32, Vec<GameEvent>)> {
        let builds = |e: &GameEvent| matches!(e, GameEvent::TownBuilt { event: Some(_), .. });
        let gives = |e: &&GameEvent| {
            matches!(
                e,
                GameEvent::HeroChanged { .. }
                    | GameEvent::Adventure {
                        event: AdventureEvent::TimedMarkChanged { .. },
                    }
            )
        };
        if !self.host.whole() {
            return Vec::new();
        }
        let own = self.told.get(player.index()).into_iter().flatten();
        let others = || {
            let others = self.seats.iter().filter(|s| s.human && s.player != player);
            others.map(|s| s.player)
        };
        own.filter_map(|message| {
            let (command, n, events) = match message {
                ServerMessage::GameStartEvents { n, events } => (0, *n, events),
                ServerMessage::GameEvents { n, events } => {
                    let commands = self.commands.get(player.index())?;
                    (command_of(commands, *n), *n, events)
                }
                _ => return None,
            };
            events.iter().any(builds).then(|| {
                let told = others().flat_map(|other| self.told_by(other, command));
                (n, told.filter(gives).cloned().collect())
            })
        })
        .collect()
    }

    /// The events `player` was told by the command `command`, by the game's start with 0; none where it
    /// was told nothing of it.
    fn told_by(&self, player: PlayerId, command: usize) -> &[GameEvent] {
        let n = self
            .numbered(player, command)
            .filter(|&(_, told)| told)
            .map(|(n, _)| n);
        let mut told = self.told.get(player.index()).into_iter().flatten();
        let events = told.find_map(|message| match message {
            ServerMessage::GameStartEvents { events, .. } if command == 0 => Some(events),
            ServerMessage::GameEvents { n: of, events } if n == Some(*of) => Some(events),
            _ => None,
        });
        events.map_or(&[], Vec::as_slice)
    }

    /// The computers' attacks on the other humans here put into `player`'s record `messages`
    /// (E24 L2): each one's `BattleStarted` last among its command's events, its `BattleEnded` first
    /// among its own, so that the view shows the battle where it came, whoever fights it.
    fn others_attacked(&self, player: PlayerId, messages: &mut [ServerMessage]) {
        for attack in self.attacks.iter().filter(|a| a.player != player) {
            let begins = self.numbered(player, attack.started.0).map(|(n, _)| n);
            let ended = attack.ended.iter();
            let ended = ended.map(|(command, event)| (*command, event, true));
            let started = &attack.started;
            for (command, event, ends) in
                core::iter::once((started.0, &started.1, false)).chain(ended)
            {
                let Some((n, told)) = self.numbered(player, command) else {
                    continue;
                };
                let of = messages.iter_mut().find_map(|m| match m {
                    ServerMessage::GameEvents { n: at, events } if *at == n => Some(events),
                    _ => None,
                });
                if let Some(events) = of {
                    // Over in the command that began it, or in one it was not told of: after its start.
                    let at = if ends && told && Some(n) != begins {
                        0
                    } else {
                        events.len()
                    };
                    events.insert(at, event.clone());
                }
            }
        }
    }

    /// The player at `index`'s battle start held, if no snapshot of its followed (a battle it only
    /// sees): its messages kept as any other's.
    fn flush(&mut self, index: usize) {
        let Some(Opening { messages, .. }) = self.opening[index].take() else {
            return;
        };
        let player = self.seats[index].player;
        for message in &messages {
            self.add(player, message);
        }
    }

    /// The seats `seats` over `host`, their picks seeded by `picks`, told nothing yet (E24 M8
    /// T4a: a client of a server's, `crate::remote`; the frames come with its first call).
    pub(crate) fn hosting(host: H, seats: Vec<Seat>, picks: u64) -> Self {
        Self {
            host,
            picks,
            told: vec![Vec::new(); seats.len()],
            given: vec![0; seats.len()],
            opening: vec![None; seats.len()],
            renewed: 0,
            before: RefCell::default(),
            commands: vec![Vec::new(); seats.len()],
            turns: vec![(None, Vec::new()); seats.len()],
            attacks: Vec::new(),
            seats,
            fights: VecDeque::new(),
            asked: VecDeque::new(),
            answered: Vec::new(),
        }
    }

    /// The host (E24 M8 T4a: a client of a server's waits on its connection).
    #[must_use]
    pub fn host(&self) -> &H {
        &self.host
    }

    /// The host, to change (E24 M8 T4c: a client of a server's re-dials it).
    pub(crate) fn host_mut(&mut self) -> &mut H {
        &mut self.host
    }

    /// What the host told since the last call folded in ([`Host::settle`]; E24 M8 T4a: a server's
    /// frames that came meanwhile, the other players' moves and its clock).
    ///
    /// # Errors
    /// [`Host::settle`]'s; a frame does not fold.
    pub fn listen(&mut self) -> Result<(), String> {
        self.settle()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    mod after;
    mod computers;
    mod fights;

    use h3_battle_client::battle::Remote;
    use h3_map_view::engine;
    use h3_protocol::wire::Command;
    use h3_protocol::wire::game::{AdventureCommand, Pos as WirePos, Tile};

    use h3_protocol::wire::game::EndReason;

    use h3_game::Viewer;
    use h3_protocol::map::game::observe;
    use h3_protocol::session::game::Clock;

    use super::*;
    use crate::host::tried;
    use crate::play::begin;
    use crate::play::tests::{AMBUSH, MapFile, PEASANTS, TWO, peasants};

    /// Red's hero with one Peasant a step south of Blue's town with a Castle, garrisoned (E24 M8
    /// T8a; a town's entrance is two columns left of its anchor), a town of Red's far off.
    pub(crate) const SIEGE: &str = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [10, 11], map_army = [[139, 1]] }, { at = [30, 30], owner = 1 }]\n\
        towns = [{ at = [25, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [12, 10], faction = 0, owner = 1, buildings = \"castle\", garrison = [[0, 50]] }]\n\
        view = [0, 0, 0]\n";

    /// A test's human side in its battle: a shot, else an attack, else its first legal command.
    pub(crate) fn strike(legal: &[Command]) -> Command {
        let first = |f: fn(&Command) -> bool| legal.iter().find(|c| f(c)).copied();
        first(|c| matches!(c, Command::Shoot { .. }))
            .or_else(|| first(|c| matches!(c, Command::Attack { .. })))
            .or_else(|| legal.first().copied())
            .unwrap()
    }

    /// A test's human side that defends (else its first legal command): the other side wins.
    fn defend(legal: &[Command]) -> Command {
        let defend = Command::Defend {};
        if legal.contains(&defend) {
            defend
        } else {
            legal[0]
        }
    }

    /// The battle `seat` follows played to its end as a window plays it (E24 M5 T6a): a host
    /// pass (`serve`, the engine refusing none of the seat's commands), the seat polled, its turn
    /// played by `choose`; the passes it took.
    pub(crate) fn fight(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        choose: fn(&[Command]) -> Command,
    ) -> usize {
        for pass in 1..2_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return pass;
            }
            if let Some((legal, _)) = seat.turn() {
                let command = choose(legal);
                seat.send(command).unwrap();
            }
        }
        panic!("the battle did not end");
    }

    /// The battle `seat` follows played to its end under Auto Combat (E24 M5 T6d): a host pass, the
    /// seat polled, each turn of its handed to the host (`Remote::auto`, the hero's cast asked
    /// first), each question or offer answered by `answer`; the questions asked, in order.
    pub(crate) fn fight_auto(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        answer: fn(Question) -> bool,
    ) -> Vec<Question> {
        let mut asked = Vec::new();
        for _ in 1..2_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return asked;
            }
            if let Some(question) = seat.question() {
                asked.push(question);
                seat.reply(answer(question)).unwrap();
            } else if seat.turn().is_some() {
                seat.auto(true).unwrap();
            }
        }
        panic!("the battle did not end");
    }

    /// `player`'s first hero in its seat's view: its id and tile (E24 M8 T6a: a server's seat's
    /// too).
    pub(crate) fn hero<H: Host>(hot: &Seats<H>, player: PlayerId) -> (u16, WirePos) {
        let view = hot.seat(player).unwrap().view.as_ref().unwrap();
        let id = view.hero_list[0];
        let h = view.adventure.heroes.iter().find(|h| h.id == id).unwrap();
        (h.id, h.pos)
    }

    /// The human in turn's hero `hero` walked along `path` (`MoveHero`).
    pub(crate) fn walk(hero: u16, path: Vec<WirePos>) -> GameCommand {
        GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero, path },
        }
    }

    /// The monsters in `player`'s view: their tiles.
    fn monsters(hot: &HotSeat<'_>, player: PlayerId) -> Vec<WirePos> {
        let view = hot.seat(player).unwrap().view.as_ref().unwrap();
        view.adventure
            .objects
            .iter()
            .filter(|o| o.monster.is_some())
            .map(|o| o.anchor)
            .collect()
    }

    impl HotSeat<'_> {
        /// The game's state (the tests' measure of the seats' views).
        fn state(&self) -> &h3_game::GameState {
            self.host.state()
        }
    }

    /// Each seat's view's art as its frames told it (E24 M8 T2b3a, `h3_map_view::art::told`)
    /// against the map file `map`'s: the tiles it shows told and the file's, the hidden ones
    /// untold; every told object one of the file's at its anchor with that template, never an
    /// event's or the Grail's, in the file's order among them (E24 M8 T2b3b1, MCL-Q99 (a): the
    /// view folded from its snapshot and reveals); every told template used.
    pub(crate) fn told_as_the_file(hot: &HotSeat<'_>, map: &std::path::Path) {
        use h3_map_view::art::MapArt;
        use h3_map_view::art::told::ToldArt;
        let (_, raw) = crate::paint::read_map(map).unwrap();
        let file = MapArt::from_raw(&raw).unwrap();
        for seat in hot.seats() {
            let view = &seat.view.as_ref().unwrap().adventure;
            let at = format!("colour {}", seat.colour);
            let told = ToldArt::of(view).unwrap();
            assert_eq!((told.art.size, told.art.levels), (file.size, file.levels));
            for (i, (tile, &is)) in told.art.tiles.iter().zip(&told.told).enumerate() {
                assert_eq!(
                    is,
                    !matches!(view.tile(i), Some(Tile::Hidden {})),
                    "{at}: {i}"
                );
                if is {
                    assert_eq!(tile, &file.tiles[i], "{at}: tile {i}");
                }
            }
            assert!(told.told.contains(&true), "{at}: no tile told");
            let mut used = vec![false; told.art.templates.len()];
            // The first of the file's objects after the one before it (two alike on one anchor
            // either way).
            let mut next = 0;
            for object in &told.art.objects {
                let template = &told.art.templates[object.template];
                used[object.template] = true;
                assert!(!matches!(template.class, 26 | 36), "{at}: {template:?}");
                let found = (file.objects.iter().enumerate().skip(next))
                    .find(|(_, f)| {
                        f.anchor == object.anchor && file.templates[f.template] == *template
                    })
                    .map(|(index, _)| index);
                let Some(index) = found else {
                    panic!(
                        "{at}: {template:?} at {:?} out of the file's order",
                        object.anchor
                    );
                };
                next = index + 1;
            }
            assert!(used.iter().all(|&u| u), "{at}: a template no object uses");
        }
    }

    /// Each seat's folded view against the engine's `observe` for its player, and its record
    /// since the start, read from its kept frames, the session's (E24 M5 T8, F1, R1-5).
    pub(crate) fn views_are_the_engine_s(hot: &HotSeat<'_>, rules: &GameRuleset) {
        for seat in hot.seats() {
            // The seat's record from its frames is the session's, to the byte (E24 M8 T1b).
            let text = hot.record(seat.player).unwrap();
            assert_eq!(Some(&text), hot.host.session_record(seat.player).as_ref());
            let record = engine::parse(&text).unwrap();
            assert_eq!(hot.since(seat.player, None).unwrap().0, record);
            let observed = observe(hot.state(), rules, Viewer::Player(seat.player));
            // What is not the fold's left out ([`told_as_the_file`] checks the pictures).
            use crate::soak::truth::comparable;
            assert_eq!(
                seat.view.as_ref().map(comparable),
                Some(comparable(&observed)),
                "colour {}",
                seat.colour
            );
        }
    }

    #[test]
    fn the_turn_s_duration_is_the_original_s_minutes() {
        let minutes = |d| clock(d).unwrap().turn_ms.map(|ms| ms / 60_000);
        assert_eq!(minutes(0), Some(1));
        assert_eq!(minutes(6), Some(15));
        assert_eq!(minutes(9), Some(30));
        assert_eq!(clock(UNLIMITED).unwrap(), Clock::UNLIMITED);
        let e = clock(11).unwrap_err();
        assert_eq!(e, "the turn's duration 11: none (0 to 10)");
        let limited = clock(2).unwrap();
        assert_eq!((limited.level_up_ms, limited.battle), (None, None));
    }

    #[test]
    fn two_humans_pass_the_turn_each_seat_its_own_view() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("seats", TWO);
        let mut game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        game.names = [Some("Ann".into()), Some("Bo".into()), Some("Cy".into())]
            .into_iter()
            .chain(core::iter::repeat(None))
            .take(8)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let names: Vec<_> = hot.seats().iter().map(|s| s.name.as_deref()).collect();
        assert_eq!(names, [Some("Ann"), Some("Bo")]);
        // E27 M5 T1a: no result while the game runs.
        assert_eq!(hot.result(), None);
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.turn(), Some(red));
        assert!(hot.seat(red).unwrap().legal.is_some());
        assert_eq!(hot.seat(blue).unwrap().legal, None);
        views_are_the_engine_s(&hot, &rules);
        // Each seat counts its own turns' starts (E24 M5 T8, F1, R1-1), not another's.
        let turns = |hot: &HotSeat<'_>| [red, blue].map(|p| hot.seat(p).unwrap().turns());
        let first = turns(&hot);
        // Red's End Turn: Blue's turn the same day, each view the engine's still.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert_eq!(hot.seat(red).unwrap().legal, None);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(turns(&hot), [first[0], first[1] + 1]);
        // Blue's: Red's on the next day.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        for seat in hot.seats() {
            let view = seat.view.as_ref().unwrap();
            assert_eq!((view.day, view.viewer), (2, seat.player.raw()));
        }
        assert_eq!(turns(&hot), [first[0] + 1, first[1] + 1]);
        assert_eq!(hot.seat(PlayerId::new(2)), None);
        // No clock runs: none is told, none to read.
        assert_eq!((hot.deadline(), hot.seat(red).unwrap().clock), (None, None));
        // E24 M8 T2b3a: each view's pictures as told, the file's.
        told_as_the_file(&hot, &file.0);
    }

    #[test]
    fn a_hero_s_facts_are_told_as_the_engine_projects_them() {
        // E24 M6 T1b1; since E24 M8 T3c (MCL-STUB-100 lifted) the seat's fold takes an own hero's
        // facts from the session's `GameFacts` after the command that changed them, as `observe`
        // gives them.
        use h3_protocol::wire::game::{ArmyCommand, ArmyRef, ArmySlot, Manage};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("facts", TWO);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, _) = hero(&hot, red);
        let folded = |hot: &HotSeat<'_>| {
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            let info = view.heroes.iter().find(|h| h.id == ours).unwrap();
            info.facts.clone().unwrap()
        };
        let observed = |hot: &HotSeat<'_>| {
            let view = observe(hot.state(), &rules, Viewer::Player(red));
            let info = view.heroes.into_iter().find(|h| h.id == ours).unwrap();
            info.facts.unwrap()
        };
        let before = folded(&hot);
        assert_eq!(hot.facts(red, ours), Some(before.clone()));
        // The first stack moved to the last slot: the fold keeps its old slot.
        let from = before.stacks[0].slot;
        let at = |slot| ArmySlot {
            army: ArmyRef::Hero { hero: ours },
            slot,
        };
        let moved = GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Move {
                    from: at(from),
                    to: at(6),
                },
            },
        };
        assert_eq!(hot.play(red, moved).unwrap(), None);
        let now = hot.facts(red, ours).unwrap();
        assert_eq!(now, observed(&hot));
        assert_eq!(now, folded(&hot));
        assert_ne!(now, before);
        assert!(now.stacks.iter().any(|s| s.slot == 6));
        // Another player's hero, or none: no facts.
        assert_eq!(hot.facts(blue, ours), None);
        assert_eq!(hot.facts(red, u16::MAX), None);
    }

    #[test]
    fn a_held_artifact_s_reads_are_the_engine_s_for_its_owner_alone() {
        // E24 M6 T3c2b2: the host reads its player's hero screen without the
        // artifact held on the cursor, the positions that take it and where it goes back; the
        // seat keeps the player's combinations.
        use h3_protocol::wire::game::ArtifactPlace;
        let rules = h3_battle_client::maps::rules().unwrap();
        // Red's Knight wearing the Sea Captain's Hat (123), the Necklace of Ocean Guidance (71)
        // carried.
        let map = "size = 36\nterrain = \"grass\"\nheroes = [{ at = [3, 3], class = 0, \
            worn = [[0, 123]], backpack = [71] }, { at = [30, 30], owner = 1 }]\nview = [0, 0, 0]\n";
        let file = MapFile::new("held", map);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, _) = hero(&hot, red);
        let held = Held {
            artifact: 71,
            spell: None,
            place: ArtifactPlace::Backpack { index: 0 },
            at: None,
        };
        let read = hot.artifact_held(red, (ours, ours), (&held, &[])).unwrap();
        let details = |view: &GameObservation| {
            let info = view.heroes.iter().find(|h| h.id == ours).unwrap();
            info.details.clone().unwrap()
        };
        let necklace = details(&observe(hot.state(), &rules, Viewer::Player(red))).backpack[0];
        // The hero without it; the backpack takes it back; a worn position takes it.
        assert!(details(&read.view).backpack.is_empty());
        assert_eq!(read.refusal, None);
        let ArtifactPlace::Worn { position } = read.back else {
            panic!("given back to the backpack: {:?}", read.back);
        };
        assert!(read.takes.contains(&position));
        // The close's move plays: the necklace worn there.
        let back = crate::held::give_back(ours, &held, read.back).unwrap();
        assert_eq!(hot.play(red, back).unwrap(), None);
        let view = observe(hot.state(), &rules, Viewer::Player(red));
        assert_eq!(details(&view).worn[usize::from(position)], Some(necklace));
        // Another player's hero, a place with nothing: no reads.
        assert_eq!(hot.artifact_held(blue, (ours, ours), (&held, &[])), None);
        assert_eq!(hot.artifact_held(red, (ours, ours), (&held, &[])), None);
        // The seat keeps its player's combinations alone.
        hot.remember(red, BTreeSet::from([136]));
        assert_eq!(hot.seat(red).unwrap().combinations, BTreeSet::from([136]));
        assert!(hot.seat(blue).unwrap().combinations.is_empty());
    }

    #[test]
    fn a_held_artifact_s_reads_dropped_on_another_hero_are_the_meeting_s() {
        // E24 M6 T4b4 (design-m6 §6.20): an artifact held off the player's hero and
        // dropped on another: that hero's positions, backpack and the place it goes when given;
        // an ally's hero only while the player's meeting with it is open (its facts in the view,
        // E24 M6 T4b3a), and never off another player's hero.
        use h3_protocol::wire::game::{Answer, ArtifactPlace};
        let rules = h3_battle_client::maps::rules().unwrap();
        // Red's Knight carrying the Necklace of Ocean Guidance (71) and the Skull Helmet (20),
        // Red's Cleric beside it, Blue's Ranger below the Knight on Red's team, Tan's hero of
        // another team far off (TRAPS: a team alone wins at once).
        let map = "size = 36\nterrain = \"grass\"\nheroes = [{ at = [10, 10], class = 0, \
            backpack = [71, 20] }, { at = [11, 10], class = 1 }, { at = [10, 11], owner = 1, \
            class = 2 }, { at = [32, 32], owner = 2, class = 9 }]\nteams = [0, 0, 1, 2, 3, 4, \
            5, 6]\nteams_in_map = true\nview = [0, 0, 0]\n";
        let file = MapFile::new("meeting-held", map);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let at = |hot: &HotSeat<'_>, x: u16, y: u16| {
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            let h = view.adventure.heroes.iter();
            h.clone()
                .find(|h| (h.pos.x, h.pos.y) == (x, y))
                .map(|h| (h.id, h.pos))
                .unwrap()
        };
        let ((knight, _), (cleric, _), (ranger, below)) =
            (at(&hot, 10, 10), at(&hot, 11, 10), at(&hot, 10, 11));
        let carried = |artifact: u32, index: u16| Held {
            artifact,
            spell: None,
            place: ArtifactPlace::Backpack { index },
            at: None,
        };
        let held = carried(71, 0);
        let neck = |read: &Read| {
            let ArtifactPlace::Worn { position } = read.back else {
                panic!("given to the backpack: {:?}", read.back);
            };
            assert!(read.takes.contains(&position));
            assert_eq!(read.refusal, None);
            position
        };
        // Dropped on the Cleric: its neck takes it, the view the Knight's without it.
        let read = hot
            .artifact_held(red, (knight, cleric), (&held, &[]))
            .unwrap();
        let worn = neck(&read);
        let info = read.view.heroes.iter().find(|h| h.id == knight).unwrap();
        assert_eq!(info.details.as_ref().unwrap().backpack.len(), 1);
        // The ally's hero before the meeting: its facts are not Red's.
        assert_eq!(hot.artifact_held(red, (knight, ranger), (&held, &[])), None);
        // The Knight steps onto it: the meeting, and the reads of the ally's hero dropped on.
        let step = GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: knight,
                path: vec![below],
            },
        };
        assert_eq!(hot.play(red, step).unwrap(), None);
        let decision = hot
            .seat(red)
            .unwrap()
            .view
            .as_ref()
            .unwrap()
            .decision
            .clone();
        assert_eq!(
            decision,
            Some(Decision::Meeting {
                heroes: [knight, ranger]
            })
        );
        let read = hot
            .artifact_held(red, (knight, ranger), (&held, &[]))
            .unwrap();
        assert_eq!(neck(&read), worn);
        // Never off the ally's hero, its facts shown or not.
        let its = Held {
            place: ArtifactPlace::Worn { position: 16 },
            ..held
        };
        assert_eq!(hot.artifact_held(red, (ranger, knight), (&its, &[])), None);
        // The gift plays: the necklace on the ally's neck.
        let gift = crate::held::give_back_to((knight, ranger), (&held, &[]), read.back).unwrap();
        assert_eq!(hot.play(red, gift).unwrap(), None);
        let view = observe(hot.state(), &rules, Viewer::Player(red));
        let details = |id: u16| {
            let info = view.heroes.iter().find(|h| h.id == id).unwrap();
            info.details.clone().unwrap()
        };
        assert_eq!(details(knight).backpack.len(), 1);
        assert_eq!(
            details(ranger).worn[usize::from(worn)].map(|a| a.artifact),
            Some(71)
        );
        // Closed: the ally's hero is not dropped on any more, the Knight's own still are.
        let close = GameCommand::Answer {
            answer: Answer::Close {},
        };
        assert_eq!(hot.play(red, close).unwrap(), None);
        let helmet = carried(20, 0);
        assert_eq!(
            hot.artifact_held(red, (knight, ranger), (&helmet, &[])),
            None
        );
        let read = hot
            .artifact_held(red, (knight, cleric), (&helmet, &[]))
            .unwrap();
        assert!(matches!(read.back, ArtifactPlace::Worn { .. }));
    }

    #[test]
    fn a_loaded_game_is_restored_from_its_commands_and_played_on() {
        // E27 M5 T1a (decision 82): a game whose commands were played already (a save's) is
        // restored by re-running them: the same state, the same human in turn, each view the
        // engine's, every seat's record beginning at the load; then played on, its replay the
        // whole game's. A command the engine rejects is the restore's refusal.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("loaded", TWO);
        let mut game = begin(&file.0, None, (6, UNLIMITED), &rules).unwrap();
        game.names[1] = Some("Bo".into());
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        assert_eq!(
            hot.play(red, walk(ours, vec![WirePos { x: at.x + 1, ..at }]))
                .unwrap(),
            None
        );
        for _ in 0..3 {
            hot.end_turn().unwrap();
        }
        assert_eq!(hot.turn(), Some(blue));
        let saved = hot.replay(&game).unwrap();
        assert_eq!(saved.commands.len(), 4);
        let loaded = Game {
            played: saved.commands.clone(),
            ..game.clone()
        };
        // E27 M5 T1b: the game so far as a save from play keeps it is that game.
        assert_eq!(hot.saved(&game).unwrap(), loaded);
        let mut again = HotSeat::start(&loaded, &rules).unwrap();
        assert_eq!(again.state().state_hash(), hot.state().state_hash());
        // E24 M8 T2b3a: a loaded game's views are told the pictures afresh.
        told_as_the_file(&again, &file.0);
        assert_eq!(again.turn(), Some(blue));
        assert_eq!(again.seat(blue).unwrap().name.as_deref(), Some("Bo"));
        views_are_the_engine_s(&again, &rules);
        for seat in again.seats() {
            // Each record begins at the load: its snapshot the restored game's, numbered from 1.
            assert!(seat.told() < hot.seat(seat.player).unwrap().told());
            let record = again.record(seat.player).unwrap();
            assert!(record.contains("GameSnapshot"), "{record}");
        }
        // Played on: Blue's End Turn, then Red's turn on day 3 in both games.
        assert_eq!(again.end_turn().unwrap(), Some(red));
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        assert_eq!(again.state().state_hash(), hot.state().state_hash());
        let whole = again.replay(&loaded).unwrap();
        assert_eq!(whole.commands, hot.replay(&game).unwrap().commands);
        assert_eq!(whole.commands[..4], saved.commands[..]);
        // A save of the loaded game: the re-run commands first, then those played on.
        assert_eq!(again.saved(&loaded).unwrap().played, whole.commands);
        // A command the engine rejects: Blue's End Turn in Red's first turn.
        let refused = Game {
            played: vec![(h3_game::Actor::Player(blue), h3_game::GameCommand::EndTurn)],
            ..game
        };
        let e = HotSeat::start(&refused, &rules).unwrap_err();
        assert!(
            e.contains("the loaded game does not restore: Rejected { at: 0"),
            "{e}"
        );
    }

    #[test]
    fn a_loaded_game_tells_what_the_others_did_since_a_seat_s_last_turn() {
        // E24 L8 (the review's R-l8-1): the original's save keeps the others' turn records. A loaded
        // game's seats are told again from the last round on what each command told them: the
        // others' last turns before the running one the same as in the game played on, each view
        // beginning where its last turn left it.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("loaded-others", TWO);
        let game = begin(&file.0, None, (6, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        // On the first day nobody played before Red; before Blue Red did, from the game's start: of
        // a view that begins inside the running turn.
        let inside = |hot: &HotSeat<'_>, player| hot.others(player, hot.leave(player).as_ref());
        assert!(inside(&hot, red).is_none());
        let started = hot.leave(blue);
        hot.end_turn().unwrap();
        assert!(inside(&hot, blue).is_some());
        assert!(inside(&hot, red).is_none(), "Red's turn does not run");
        // A view of the whole record, or one begun before Red's turn told anything, has it itself.
        assert!(hot.others(blue, None).is_none() && hot.others(blue, started.as_ref()).is_none());
        hot.end_turn().unwrap();
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        hot.end_turn().unwrap();
        let loaded = hot.saved(&game).unwrap();
        let again = HotSeat::start(&loaded, &rules).unwrap();
        assert_eq!(again.turn(), Some(blue));
        views_are_the_engine_s(&again, &rules);
        let told = |hot: &HotSeat<'_>| {
            let (record, _) = inside(hot, blue).unwrap();
            let Some(ServerMessage::GameSnapshot { observation, .. }) = record.messages.first()
            else {
                panic!("{:?}", record.messages.first());
            };
            let heroes = observation.adventure.heroes.clone();
            let events = record.messages.iter().flat_map(events).cloned();
            (heroes, events.collect::<Vec<_>>())
        };
        assert_eq!(told(&again), told(&hot));
        let ends = |e: &GameEvent| matches!(e, GameEvent::TurnEnded { player: 0 });
        assert!(told(&again).1.iter().any(ends));
        // The views: Blue's as its turn stands, its `GameTurn` alone after it; Red's, whose turn is
        // the next, from its last turn's end.
        let left = again.loaded();
        assert_eq!(left.len(), 2);
        let since = |player: PlayerId| {
            let (record, _) = again.since(player, left.get(&player.index())).unwrap();
            record.messages
        };
        assert!(matches!(
            since(blue)[..],
            [
                ServerMessage::GameSnapshot { .. },
                ServerMessage::GameTurn { .. }
            ]
        ));
        assert_eq!(
            left[&1].view,
            *again.seat(blue).unwrap().view.as_ref().unwrap()
        );
        assert_eq!(since(red).len(), 1);
        assert_eq!(
            left[&0].view,
            *again.seat(red).unwrap().view.as_ref().unwrap()
        );
        // A lone human against a computer: the computer's turn before its own.
        let game = begin(&file.0, Some(&[0]), (6, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        hot.end_turn().unwrap();
        let again = HotSeat::start(&hot.saved(&game).unwrap(), &rules).unwrap();
        let (record, _) = inside(&again, red).unwrap();
        let ends = |e: &GameEvent| matches!(e, GameEvent::TurnEnded { player: 1 });
        assert!(record.messages.iter().flat_map(events).any(ends));
    }

    #[test]
    fn a_human_left_after_a_computer_s_turn_is_told_that_turn_again() {
        // The review's R-l8b-5: Red and Tan at one machine, Blue between them the computer's. Red's
        // view waits through Blue's turn and is left as Tan's begins (E24 L2), so Red's next one
        // begins with Tan's turn alone; the original drops at a turn's start the records of its
        // player only (0x49D6C0) and shows Red Blue's turn and Tan's. The same in a loaded game.
        let rules = h3_battle_client::maps::rules().unwrap();
        let three = "size = 36\nterrain = \"grass\"\nview = [0, 0, 0]\n\
            heroes = [{ at = [3, 3] }, { at = [30, 30], owner = 1 }, { at = [30, 5], owner = 2 }]\n";
        let file = MapFile::new("loaded-between", three);
        let game = begin(&file.0, Some(&[0, 2]), (6, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, tan) = (PlayerId::new(0), PlayerId::new(2));
        hot.end_turn().unwrap();
        assert_eq!(hot.turn(), Some(tan));
        let left = hot.leave(red).unwrap();
        let mut again = HotSeat::start(&hot.saved(&game).unwrap(), &rules).unwrap();
        assert_eq!(again.turn(), Some(tan));
        let ours = again.loaded().remove(&red.index()).unwrap();
        assert_eq!(ours.view, left.view);
        let ended = |hot: &HotSeat<'_>, left: &Left| {
            let (record, _) = hot.others(red, Some(left)).unwrap();
            let ends = |e: &GameEvent| match e {
                GameEvent::TurnEnded { player } => Some(*player),
                _ => None,
            };
            let told = record.messages.iter().flat_map(events);
            told.filter_map(ends).collect::<Vec<_>>()
        };
        for (hot, left) in [(&mut hot, &left), (&mut again, &ours)] {
            hot.end_turn().unwrap();
            assert_eq!(hot.turn(), Some(red));
            assert_eq!(ended(hot, left), [1, 2]);
            // The view itself was told Tan's turn alone.
            let (record, _) = hot.since(red, Some(left)).unwrap();
            let blue = |e: &GameEvent| matches!(e, GameEvent::TurnEnded { player: 1 });
            assert!(!record.messages.iter().flat_map(events).any(blue));
        }
    }

    #[test]
    fn a_human_walks_through_the_session_and_asks_its_moves() {
        use h3_protocol::wire::game::{AdventureCommand, Pos as WirePos};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("walks", TWO);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let hero = |player| {
            let view = hot.seat(player).unwrap().view.clone().unwrap();
            let h = view
                .adventure
                .heroes
                .iter()
                .find(|h| h.owner == player.raw());
            h.map(|h| (h.id, h.pos)).unwrap()
        };
        let ((ours, at), (theirs, _)) = (hero(red), hero(blue));
        let moves =
            |hot: &HotSeat<'_>, player, hero| match hot.query(player, GameQuery::Moves { hero }) {
                Some(GameAnswer::Moves { moves, .. }) => moves,
                _ => None,
            };
        // Red's hero's moves; none of Blue's hero for Red.
        let reach = moves(&hot, red, ours).unwrap();
        assert_eq!(reach.origin, at);
        assert!(moves(&hot, red, theirs).is_none());
        // A step east taken: its frames folded into Red's view.
        let east = WirePos { x: at.x + 1, ..at };
        let walk = |path| GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero: ours, path },
        };
        assert_eq!(hot.play(red, walk(vec![east])).unwrap(), None);
        let view = hot.seat(red).unwrap().view.clone().unwrap();
        assert!(
            view.adventure
                .heroes
                .iter()
                .any(|h| (h.id, h.pos) == (ours, east))
        );
        // A path of no neighbours refused, nothing changed but the told rejection.
        let far = WirePos { x: at.x + 9, ..at };
        assert!(hot.play(red, walk(vec![far])).unwrap().is_some());
        assert_eq!(hot.seat(red).unwrap().view.as_ref(), Some(&view));
        views_are_the_engine_s(&hot, &rules);
        told_as_the_file(&hot, &file.0);
        // Blue's turn: Red's hero has no moves now.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert!(moves(&hot, red, ours).is_none());
        // E24 M5 T8 (F1, R2-6): a command is its seat's: Red's, out of its turn, is refused by the
        // host before the game sees it (nothing told), never played as Blue's.
        let told = |hot: &HotSeat<'_>| [red, blue].map(|p| hot.seat(p).unwrap().told());
        let before = told(&hot);
        let e = hot.play(red, walk(vec![at])).unwrap_err();
        assert_eq!(e, "colour 0: not the human in turn");
        assert_eq!(told(&hot), before);
    }

    #[test]
    fn a_computer_s_turn_ends_at_once() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("computer", TWO);
        // Red the computer's: its turn ended at the start, Blue's the human's.
        let game = begin(&file.0, Some(&[1]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.turn(), Some(blue));
        let seat = hot.seat(red).unwrap();
        assert!(!seat.human && seat.legal.is_none() && seat.name.is_none());
        // Blue's End Turn: the day passes, Red's turn ended at once, Blue's again.
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        assert_eq!(hot.seat(blue).unwrap().view.as_ref().unwrap().day, 2);
        // Red's record holds its turns ended (its own End Turns accepted).
        let record = hot.record(red).unwrap();
        assert_eq!(record.matches("GameAccepted").count(), 2, "{record}");
    }

    #[test]
    fn a_turn_whose_time_runs_out_ends() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("clock", TWO);
        // A minute's turn.
        let game = begin(&file.0, None, (4, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        hot.elapse(1_000).unwrap();
        let timer = hot.seat(red).unwrap().clock.and_then(|c| c.turn);
        assert!(timer.is_some(), "{:?}", hot.seat(red).unwrap().clock);
        let deadline = hot.deadline().unwrap();
        assert!(deadline > 1_000 && deadline <= 61_000, "{deadline}");
        hot.elapse(30_000).unwrap();
        assert_eq!(hot.turn(), Some(red));
        // A minute after the first reading: the session ends Red's turn, Blue's runs.
        hot.elapse(61_000).unwrap();
        assert_eq!(hot.turn(), Some(blue));
        views_are_the_engine_s(&hot, &rules);
    }

    #[test]
    fn no_human_starts_no_game() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("nobody", TWO);
        let mut game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        for player in &mut game.setup.players {
            player.human = false;
        }
        let e = HotSeat::start(&game, &rules).err().unwrap();
        assert!(e.ends_with("no player is human"), "{e}");
        game.setup.players[0].human = true;
        game.duration = 11;
        let e = HotSeat::start(&game, &rules).err().unwrap();
        assert!(e.ends_with("the turn's duration 11: none (0 to 10)"), "{e}");
    }

    #[test]
    fn a_seat_s_messages_follow_each_other() {
        let mut seat = Seat {
            player: PlayerId::new(0),
            colour: 3,
            human: true,
            name: None,
            view: None,
            legal: Some(Vec::new()),
            clock: None,
            clocked: 0,
            n: 0,
            turns: 0,
            trades: 0,
            traded: None,
            combinations: BTreeSet::new(),
        };
        let events = |n| ServerMessage::GameEvents {
            n,
            events: vec![GameEvent::TurnEnded { player: 0 }],
        };
        let e = seat.fold(events(2)).unwrap_err();
        assert_eq!(e, "colour 3: message 2 after 0");
        let e = seat.fold(events(1)).unwrap_err();
        assert_eq!(e, "colour 3: told the game before its snapshot");
        // A message without a number in the player's sequence passes, its number kept (E24 M5
        // T8, F1, R1-7: folded).
        let goodbye = ServerMessage::Goodbye {
            reason: h3_protocol::wire::GoodbyeReason::Paused,
        };
        assert_eq!(number(&goodbye), None);
        let told = seat.told();
        assert_eq!(seat.fold(goodbye), Ok(()));
        assert_eq!(seat.told(), told);
    }

    #[test]
    fn a_seat_takes_its_quest_log_whole() {
        // The adventure lane's E12 T17 (protocol v136, ADV-QST-011): a seat's `GameQuests` is one
        // of its numbered frames (before, `number` gave it none: the connection's reader dropped
        // it and the next frame's number broke the sequence) and replaces its view's log whole.
        use h3_protocol::wire::game::{QuestLogEntry, QuestMission};
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("quests", SIGHTED);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let red = hot.seat(PlayerId::new(0)).unwrap();
        let mut seat = Seat {
            player: red.player,
            colour: red.colour,
            human: true,
            name: None,
            view: red.view.clone(),
            legal: None,
            clock: None,
            clocked: 0,
            n: red.n,
            turns: red.turns,
            trades: 0,
            traded: None,
            combinations: BTreeSet::new(),
        };
        assert!(seat.view.as_ref().unwrap().quests.is_empty());
        let entry = QuestLogEntry {
            object_type: 83,
            anchor: WirePos {
                x: 5,
                y: 2,
                level: 0,
            },
            mission: QuestMission::Level { level: 4 },
            deadline: Some(9),
            reward: None,
            variant: 1,
            seer: Some(3),
            hero: None,
        };
        let quests = |n, quests| ServerMessage::GameQuests { n, quests };
        let next = seat.told() + 1;
        assert_eq!(number(&quests(next, Vec::new())), Some(next));
        seat.fold(quests(next, vec![entry.clone(), entry.clone()]))
            .unwrap();
        seat.fold(quests(next + 1, vec![entry.clone()])).unwrap();
        assert_eq!(
            seat.view.as_ref().unwrap().quests,
            core::slice::from_ref(&entry)
        );
        assert_eq!(seat.told(), next + 1);
        // The record player's reader takes it too, among a record's frames.
        let (mut since, live) = hot.since(PlayerId::new(0), None).unwrap();
        let last = since.messages.iter().filter_map(number).max().unwrap();
        since.messages.push(quests(last + 1, vec![entry]));
        let bytes = std::fs::read(&file.0).unwrap();
        let loaded = engine::live_on_file(since, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
        engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
    }

    /// Red's hero in the west, Blue's beyond its sight on the same row.
    const SIGHTED: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [22, 3], owner = 1 }]\nview = [0, 0, 0]\n";

    #[test]
    fn a_hero_come_into_sight_in_another_s_turn_starts_the_view_set_up_again() {
        // E24 M5 T11b (the third hand test's 7, design §5.50): Blue's hero walks west into Red's
        // sight in Blue's turn. Red's folded view holds it (`HeroSighted`, protocol v104; before,
        // the fold could not add it and Red's view never showed it); Red's view set up again from
        // where it was left starts with it on the tile it came into sight on, its walk there a
        // known hero's, its step into sight first.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("sighted", SIGHTED);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let left = hot.leave(red).unwrap();
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        let (theirs, at) = hero(&hot, blue);
        let place = |view: &GameObservation| {
            let hero = view.adventure.heroes.iter().find(|h| h.id == theirs);
            hero.map(|h| (h.pos, h.owner))
        };
        let held = |hot: &HotSeat<'_>| place(hot.seat(red).unwrap().view.as_ref().unwrap());
        assert_eq!(held(&hot), None);
        // In legs of four: a path ends at the tiles its walker explored.
        for leg in [1..=4, 5..=8, 9..=12, 13..=14] {
            let path = leg.map(|k| WirePos { x: at.x - k, ..at }).collect();
            assert_eq!(hot.play(blue, walk(theirs, path)).unwrap(), None);
        }
        views_are_the_engine_s(&hot, &rules);
        // The tile it came into sight on, as Red's record tells it.
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        let sighted: Vec<WirePos> = since.messages[1..]
            .iter()
            .flat_map(|m| match m {
                ServerMessage::GameEvents { events, .. } => events.clone(),
                _ => Vec::new(),
            })
            .filter_map(|e| match e {
                GameEvent::Adventure {
                    event:
                        AdventureEvent::HeroSighted {
                            hero, pos, owner, ..
                        },
                } if hero == theirs => Some((pos, owner)),
                _ => None,
            })
            .map(|(pos, owner)| {
                assert_eq!(owner, 1);
                pos
            })
            .collect();
        let [first] = sighted[..] else {
            panic!("sighted {sighted:?}");
        };
        assert!(first.x < at.x && held(&hot).is_some_and(|(pos, _)| pos.x < first.x));
        let ServerMessage::GameSnapshot { observation, .. } = &since.messages[0] else {
            panic!("no snapshot first");
        };
        let standing = observation.adventure.heroes.iter().find(|h| h.id == theirs);
        assert_eq!(standing.map(|h| (h.pos, h.owner)), Some((first, 1)));
        assert!(observation.heroes.iter().any(|h| h.id == theirs));
        assert_eq!(observation.adventure.heroes.len(), 2);
        // Laid out: Blue's hero shown at the start, its walk on from there a known hero's.
        let loaded = engine::live_on_file(since, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
        let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
        assert!(played.shown.iter().any(|&(id, _)| id == theirs));
        let walked: Vec<_> = played.others.iter().flat_map(|o| &o.walks).collect();
        let [walk] = walked[..] else {
            panic!("{} walks", walked.len());
        };
        assert_eq!(walk.hero, theirs);
        // Its step into sight whole, its start in the fog (protocol v173, MCL-Q44 (a)).
        let into = walk.steps[0];
        assert_eq!(into.unseen, Some(h3_protocol::wire::game::StepEnd::From));
        let [from, to] = [into.from, into.to].map(|p| p.map(|p| (u16::from(p.x), p.y)));
        let y = u8::try_from(first.y).unwrap();
        assert_eq!((from, to), (Some((first.x + 1, y)), Some((first.x, y))));
        assert!(walk.steps.len() > 1);
        // The whole record's start: the game's, Blue's hero not in it.
        let (whole, _) = hot.since(red, None).unwrap();
        let ServerMessage::GameSnapshot { observation, .. } = &whole.messages[0] else {
            panic!("no snapshot first");
        };
        assert_eq!(observation.adventure.heroes.len(), 1);
        // Blue's End Turn: Red's view starts again where it was left, Blue's walk in its sight
        // played again after Red's cover (MCL-Q97 (b), the user 2026-12-05; design §5.50).
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        let loaded = engine::live_on_file(since, &bytes, &rules, live).unwrap();
        let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
        let walks = played.others.iter().flat_map(|o| &o.walks);
        assert!(walks.filter(|w| w.hero == theirs).count() == 1);
        assert!(played.shown.iter().any(|&(id, _)| id == theirs));
    }

    #[test]
    fn a_view_left_is_set_up_again_from_where_it_was_left() {
        // E24 M5 T3b: Red's view left after its End Turn; at its next turn its
        // record since then begins at a snapshot of that view, numbered as the message it was
        // left at, and its next turn's start is the live start's first turn.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("left", TWO);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        assert_eq!(hot.end_turn().unwrap(), Some(blue));
        let left = hot.leave(red).unwrap();
        assert_eq!(left.n, hot.seat(red).unwrap().told());
        assert_eq!(hot.leave(PlayerId::new(5)), None);
        // Nothing told since: the record since is the snapshot alone.
        let (since, _) = hot.since(red, Some(&left)).unwrap();
        assert_eq!(since.header.first, left.n);
        assert_eq!(since.messages.len(), 1);
        // Blue's End Turn: Red's day 2 after the snapshot, as its whole record has it.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        let (since, live) = hot.since(red, Some(&left)).unwrap();
        let ServerMessage::GameSnapshot { n, observation } = &since.messages[0] else {
            panic!("no snapshot first");
        };
        assert_eq!((*n, observation), (left.n, &left.view));
        let (whole, _) = hot.since(red, None).unwrap();
        assert_eq!(
            whole.messages[whole.messages.len() - since.messages.len() + 1..],
            since.messages[1..]
        );
        let loaded = engine::live_on_file(since, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
        let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
        assert!(played.waits);
        assert_eq!(played.turns.len(), 1);
        let whole = engine::check(whole, &bytes, &rules).unwrap();
        let all = engine::played(&whole, engine::Art::File(&art), &rules, &[]).unwrap();
        assert_eq!(all.turns.last(), played.turns.first());
    }

    #[test]
    fn a_human_s_battle_with_a_monster_is_played_through_its_seat() {
        // E24 M5 T6a (design §5.33): Red's walk onto savage Peasants opens a battle the host
        // holds; its seat, fed from the battle's start, opened as the attacker; Red's turn runs
        // on, its legal commands the battle's; played to its end through the seat (the other side
        // the battle AI's), the seat's record is the battle the player's record shows; the
        // monster gone from the view, which is the engine's; Blue's computer turn ended after
        // Red's End Turn as before.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("monster", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(monsters(&hot, red), [north]);
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        assert_eq!(hot.fighting(), Some(red));
        let mut seat = hot.battle().unwrap();
        assert!(seat.opened());
        assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
        // The seat's header is the record's.
        let record = engine::parse(&hot.record(red).unwrap()).unwrap();
        assert_eq!(record.header, hot.header(red));
        assert_eq!(hot.turn(), Some(red));
        let legal = hot.seat(red).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Battle { .. }))
        );
        // No End Turn in a battle.
        assert!(hot.end_turn().is_err());
        let passes = fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert!(passes > 1);
        let text = hot.record(red).unwrap();
        let battles = h3_view::game_record::parse(&text).unwrap().battles();
        assert_eq!(battles.len(), 1);
        assert_eq!(seat.record(), Some(&battles[0].record));
        assert!(battles[0].at.ended.is_some(), "{:?}", battles[0].at);
        assert!(text.contains("BattleEnded"));
        // The battle won: the monster gone, the hero where it stood; nothing left open.
        assert_eq!(monsters(&hot, red), []);
        assert_eq!(hero(&hot, red), (ours, at));
        assert_eq!(hot.decision(red), None);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.returned(), Some(red));
        // E24 M8 T2b3a: the view after the battle keeps the pictures it was told (since E24 M8
        // T3e1 its frames' alone).
        told_as_the_file(&hot, &file.0);
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        assert!(hot.serve(&mut seat).is_err());
        // Red's End Turn: Blue's computer turn ended at once, Red's day 2.
        assert_eq!(hot.end_turn().unwrap(), Some(red));
        assert_eq!(hot.seat(red).unwrap().view.as_ref().unwrap().day, 2);
        let blue = hot.record(PlayerId::new(1)).unwrap();
        assert_eq!(blue.matches("GameAccepted").count(), 1);
    }

    #[test]
    fn a_human_s_battle_under_auto_combat_is_played_by_the_host() {
        // E24 M5 T6d (CLT-STUB-4, design §5.36): Red's battle with savage Peasants, every turn of
        // Red's handed to the host under Auto Combat: the original's computer plays Red's side
        // (as of a human's), its commands Red's, numbered by the seat; won, the seat's record is
        // the battle the player's record shows, the view the engine's; no question asked.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        assert!(seat.takes_auto());
        let asked = fight_auto(&mut seat, |s| hot.serve(s).unwrap(), |_| false);
        assert_eq!(asked, []);
        let text = hot.record(red).unwrap();
        let battles = h3_view::game_record::parse(&text).unwrap().battles();
        assert_eq!(seat.record(), Some(&battles[0].record));
        assert!(text.contains("BattleEnded") && !text.contains("GameRejected"));
        assert_eq!(monsters(&hot, red), []);
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.returned(), Some(red));
    }

    #[test]
    fn auto_combat_s_question_is_the_host_s_and_its_answer_the_human_s() {
        // E24 M5 T6d (design §5.36; E17 design §12.19): a lone Pikeman against fifty Peasants
        // under Auto Combat. A game's battle never retreats yet (its retreat facts the defaults:
        // ADV-STUB-9), so the computer's test asks nothing and the hero is lost. Asked (the host's
        // yes put in by hand at the first turn): Cancel clears the question for the battle and
        // plays the stack's action, the battle on under Auto Combat to the hero's loss; OK plays
        // the computer's leaving, a monster's battle's Retreat. Either way the hero leaves the
        // map and the Peasants stay.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto-leave", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        for ok in [None, Some(false), Some(true)] {
            let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
            let mut seat = hot.battle().unwrap();
            if let Some(ok) = ok {
                while seat.turn().is_none() {
                    hot.serve(&mut seat).unwrap();
                    seat.poll(0).unwrap();
                }
                seat.auto(false).unwrap();
                let Some(ToHost::Auto { seq, .. }) = seat.take_outgoing().pop() else {
                    panic!("no request sent");
                };
                let asked = Ok(AutoPlayed::Asked(Question::Retreat));
                assert_eq!(hot.auto_played(&mut seat, seq, asked), Ok(Vec::new()));
                assert_eq!(seat.question(), Some(Question::Retreat));
                seat.reply(ok).unwrap();
                hot.serve(&mut seat).unwrap();
                let fight = hot.fights.front().unwrap();
                assert_eq!((fight.may_ask, fight.asked), (ok, None));
            }
            let asked = fight_auto(&mut seat, |s| hot.serve(s).unwrap(), |_| true);
            assert_eq!(asked, [], "answered {ok:?}");
            let text = hot.record(red).unwrap();
            let battles = h3_view::game_record::parse(&text).unwrap().battles();
            let retreated = h3_protocol::wire::Outcome::Retreat {
                side: Side::Attacker,
            };
            let result = battles[0].at.ended.map(|(_, result)| result);
            assert_eq!(result == Some(retreated), ok == Some(true), "{result:?}");
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            assert!(!view.hero_list.contains(&ours), "{:?}", view.hero_list);
            assert_eq!(monsters(&hot, red), [north]);
            views_are_the_engine_s(&hot, &rules);
            assert_eq!(hot.returned(), Some(red));
        }
    }

    #[test]
    fn auto_combat_s_refused_choice_is_replaced_by_defend() {
        // E24 M5 T9b (the user's review of 2026-12-02, design §5.42): a choice the engine refuses
        // is replaced by Defend, never by a Retreat or a Surrender the legal commands list
        // before it; Defend refused too, the next legal command but those two.
        let battle = |command| GameCommand::Battle { command };
        let (retreat, surrender) = (Command::Retreat {}, Command::Surrender {});
        let (wait, defend) = (Command::Wait {}, Command::Defend {});
        let legal = [retreat, surrender, wait, defend].map(battle);
        let shot = Command::Shoot { target: 1, at: 0 };
        assert_eq!(tried(shot, &legal), [shot, defend, wait]);
        assert_eq!(tried(retreat, &legal[..1]), [retreat, defend]);
        assert_eq!(tried(defend, &legal), [defend, wait]);
        // A game's battle: a lone Pikeman's shot refused at Red's first turn, Defend played as
        // Red's, not the first legal command (Wait, T6d's fallback); the battle goes on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("auto-refused", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        while seat.turn().is_none() {
            hot.serve(&mut seat).unwrap();
            seat.poll(0).unwrap();
        }
        let legal = hot.seats[red.index()].legal.clone().unwrap();
        assert_eq!(legal.first(), Some(&battle(wait)));
        assert!(legal.contains(&battle(retreat)));
        let accepted = |hot: &HotSeat<'_>| hot.record(red).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        seat.auto(false).unwrap();
        let Some(ToHost::Auto { seq, .. }) = seat.take_outgoing().pop() else {
            panic!("no request sent");
        };
        let mut told = Vec::new();
        let refused = hot.host.auto_played(red, seq, shot, &mut told);
        hot.deliver(told).unwrap();
        assert_eq!(refused.map(|r| r.len()), Ok(1));
        assert_eq!(accepted(&hot), before + 1);
        assert!(hot.state().battle(red).unwrap().state().outcome().is_none());
        let text = hot.record(red).unwrap();
        let echo = text.lines().rfind(|l| l.contains("GameAccepted"));
        assert!(echo.is_some_and(|l| l.contains("Defend")), "{echo:?}");
    }

    #[test]
    fn a_computer_s_refused_battle_choice_is_replaced_by_defend() {
        // E24 M5 T9b (design §5.42; the user's review of 2026-12-02, as Auto Combat's): Red's
        // hero attacking Blue's, a computer's, whose twenty Archangels act first. A choice of the
        // computer's side the engine refuses is replaced by Defend, never by a Retreat or a
        // Surrender its legal commands list; the battle goes on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-refused", AMBUSH);
        let game = begin(&file.0, Some(&[0][..]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        // Red's walk played without the host's settling: Blue's side is to act.
        let mut told = Vec::new();
        let played = hot.host.play(red, None, walk(ours, vec![east]), &mut told);
        assert_eq!(played, Ok(Ok(())));
        hot.deliver(told).unwrap();
        let battle = hot.state().battle(blue).unwrap();
        assert_eq!(battle.owner_to_act(), Some(blue));
        let legal = hot.seats[blue.index()].legal.clone().unwrap();
        let battle = |command| GameCommand::Battle { command };
        assert!(legal.contains(&battle(Command::Retreat {})), "{legal:?}");
        let accepted =
            |hot: &HotSeat<'_>| hot.record(blue).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        let shot = Command::Shoot { target: 1, at: 0 };
        let mut told = Vec::new();
        assert_eq!(hot.host.side_played(blue, shot, &mut told), Ok(true));
        hot.deliver(told).unwrap();
        assert_eq!(accepted(&hot), before + 1);
        let text = hot.record(blue).unwrap();
        let echo = text.lines().rfind(|l| l.contains("GameAccepted"));
        assert!(echo.is_some_and(|l| l.contains("Defend")), "{echo:?}");
        assert!(
            hot.state()
                .battle(blue)
                .unwrap()
                .state()
                .outcome()
                .is_none()
        );
        // The host's own pass plays the computer's side on to the human's turn.
        hot.settle().unwrap();
        assert_ne!(hot.state().battle(blue).unwrap().owner_to_act(), Some(blue));
    }

    #[test]
    fn a_human_s_hero_lost_in_its_battle_leaves_the_map() {
        // E24 M5 T6a: a lone Pikeman defending against fifty Peasants: the hero lost leaves the
        // view, Red's turn runs on with its other hero, the Peasants stay.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("lost", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), defend);
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        assert!(!view.hero_list.contains(&ours), "{:?}", view.hero_list);
        assert!(view.adventure.heroes.iter().all(|h| h.id != ours));
        assert_eq!(monsters(&hot, red), [north]);
        assert_eq!(hot.returned(), Some(red));
        views_are_the_engine_s(&hot, &rules);
        assert_eq!(hot.end_turn().unwrap(), Some(PlayerId::new(1)));
    }

    #[test]
    fn a_battle_s_losses_show_in_the_view_after_it() {
        // E24 M5 T6a: twenty Pikemen beat ninety Peasants and lose some; since E24 M8 T3d the
        // survivors come with the session's `GameArmies`, and Red's view is the engine's after it.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("losses", &peasants("[[0, 20]]", 90), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!(monsters(&hot, red), []);
        views_are_the_engine_s(&hot, &rules);
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        let army = view.adventure.heroes.iter().find(|h| h.id == ours);
        let own = army.and_then(|h| h.own.as_ref()).unwrap();
        // The seed's battle: some Pikemen fell.
        assert!(own.army.iter().all(|s| s.count < 20), "{:?}", own.army);
        // Told by the session after the battle's end (E24 M8 T3d, `GameArmies`), as the view has
        // them.
        let told = hot.told[red.index()].iter().rev().find_map(|m| match m {
            ServerMessage::GameArmies { armies, .. } => armies.iter().find(|a| a.hero == ours),
            _ => None,
        });
        assert_eq!(told.map(|a| &a.army), Some(&own.army));
        // The record player's (E24 M8 T3d): the visit's battle keeps the army its record told
        // after it, by slot.
        let bytes = std::fs::read(&file.0).unwrap();
        let (record, live) = hot.since(red, None).unwrap();
        let loaded = engine::live_on_file(record, &bytes, &rules, live).unwrap();
        let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
        let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
        let visit = played.visits.iter().find(|v| v.walk == 0).unwrap();
        let army = visit.battle.as_ref().and_then(|b| b.army).unwrap();
        let counts: Vec<(usize, i32)> = (army.iter().enumerate())
            .filter_map(|(slot, s)| s.map(|s| (slot, s.count)))
            .collect();
        let survivors: Vec<(usize, i32)> = (own.army.iter())
            .map(|s| (usize::from(s.slot), i32::try_from(s.count).unwrap()))
            .collect();
        assert_eq!(counts, survivors);
    }

    #[test]
    fn a_battle_won_may_leave_a_level_up_open() {
        // E24 M5 T6a: a thousand Peasants beaten by twenty Archangels: the hero's experience
        // reaches a level, whose offer is the open decision after the battle (Red's turn holds,
        // its legal commands the level-up's answers).
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("level", &peasants("[[13, 20]]", 1_000), &[PEASANTS]);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!(monsters(&hot, red), []);
        assert_eq!(hot.turn(), Some(red));
        assert_eq!(hot.state().waiting_for(), Some(red));
        assert_eq!(hot.held(), Some(red));
        let legal = hot.seat(red).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Answer { .. })),
            "{legal:?}"
        );
        assert_eq!(hot.returned(), Some(red));
    }

    #[test]
    fn a_human_s_attack_on_a_computer_is_played_and_its_level_up_answered() {
        // E24 M5 T8 (F1, R1-3; MCL-STUB-13 narrowed to a computer's attack): Red's hero attacking
        // Blue's, a computer's: the engine opens the battle, the host plays Blue's side with the
        // original's battle AI as Blue's commands; Blue's hero wins and levels up, its offer
        // answered with the engine's default; Red's turn runs on with its other hero.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-computer", AMBUSH);
        let game = begin(&file.0, Some(&[0][..]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let (theirs, there) = hero(&hot, blue);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(there, east);
        let accepted =
            |hot: &HotSeat<'_>| hot.record(blue).unwrap().matches("GameAccepted").count();
        let before = accepted(&hot);
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(
            (hot.fighting(), hot.fighters()),
            (Some(red), [Some(red), None])
        );
        let mut seat = hot.battle().unwrap();
        assert_eq!(seat.humans(), [true, false]);
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        // Blue's side played as Blue's commands, and its level-up's answer.
        assert!(accepted(&hot) > before + 1, "{}", accepted(&hot));
        let blues = hot.seat(blue).unwrap().view.as_ref().unwrap();
        let details = blues.heroes.iter().find(|h| h.id == theirs);
        let level = details.and_then(|h| h.details.as_ref()).map(|d| d.level);
        assert_eq!(level, Some(2));
        assert_eq!(
            (hot.held(), hot.seat(blue).unwrap().legal.clone()),
            (None, None)
        );
        views_are_the_engine_s(&hot, &rules);
        // Red's hero lost, its other's turn runs on.
        assert_eq!(hot.returned(), Some(red));
        let reds = hot.seat(red).unwrap().view.as_ref().unwrap();
        assert!(!reds.adventure.heroes.iter().any(|h| h.id == ours));
        assert_eq!(hot.end_turn().unwrap(), Some(red));
    }

    #[test]
    fn a_defender_s_level_up_after_two_humans_battle_is_its_turn_to_answer() {
        // E24 M5 T8 (F1, R1-2; GAM-BAT-008, GAM-DEC-002): Red's hero attacking Blue's in Red's
        // turn, both humans': Blue's hero wins and levels up, its offer holding the game in Red's
        // turn: Blue is the human who may act (`waiting_for`), Red's commands refused until Blue
        // answered; then Red's turn runs on with its other hero.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("ambush-humans", AMBUSH);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighters(), [Some(red), Some(blue)]);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        assert_eq!((hot.held(), hot.turn()), (Some(blue), Some(blue)));
        assert_eq!(hot.seat(red).unwrap().legal, None);
        let legal = hot.seat(blue).unwrap().legal.clone().unwrap();
        assert!(
            legal
                .iter()
                .all(|c| matches!(c, GameCommand::Answer { .. })),
            "{legal:?}"
        );
        assert_eq!(hot.returned(), Some(blue));
        let e = hot.play(red, walk(ours, vec![at])).unwrap_err();
        assert_eq!(e, "colour 0: not the human in turn");
        while hot.held() == Some(blue) {
            let answer = h3_protocol::wire::game::Answer::LevelUp {
                offer: h3_protocol::wire::game::SkillOffer::First,
            };
            assert_eq!(
                hot.play(blue, GameCommand::Answer { answer }).unwrap(),
                None
            );
        }
        assert_eq!(hot.turn(), Some(red));
        views_are_the_engine_s(&hot, &rules);
    }

    /// Red's hero beside Blue's, each its colour's.
    const DUEL: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [4, 3], owner = 1 }]\nview = [0, 0, 0]\n";

    #[test]
    fn two_humans_battle_is_played_by_both_through_one_seat() {
        // E24 M5 T6c (design §5.34, CLT-STUB-5): Red's hero attacking Blue's in Red's turn of a
        // hot seat: the host holds the battle for both humans, Red's (the attacker's, whose turn
        // runs) record shown; one seat over both sides, each command played as its side's
        // player's, each query answered for it; the seat's record is Red's battle with Blue's
        // turns read in; both views the engine's after it, the loser's hero gone from both; the
        // game over (the loser left with nothing), no turn runs on.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("duel", DUEL);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let (theirs, _) = hero(&hot, blue);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighting(), Some(red));
        let fight = hot.fights.front().unwrap();
        assert_eq!(fight.humans, [Some(red), Some(blue)]);
        assert!(fight.messages.iter().any(|(p, _)| *p == blue));
        let mut seat = hot.battle().unwrap();
        assert!(seat.opened());
        assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
        assert_eq!(seat.humans(), [true, true]);
        let mut sides = [0, 0];
        let passes = fight_counting(&mut seat, |s| hot.serve(s).unwrap(), &mut sides);
        assert!(passes > 1);
        // Both sides played here: each human's commands accepted as its own.
        assert!(sides[0] > 0 && sides[1] > 0, "{sides:?}");
        let accepted = |p| {
            let text = hot.record(p).unwrap();
            text.matches("GameAccepted").count()
        };
        assert!(accepted(blue) >= sides[1], "{}", accepted(blue));
        let battles = |p| {
            let text = hot.record(p).unwrap();
            h3_view::game_record::parse(&text).unwrap().battles()
        };
        let (reds, blues) = (battles(red), battles(blue));
        assert_eq!((reds.len(), blues.len()), (1, 1));
        let record = seat.record().unwrap();
        assert_eq!(record.header, reds[0].record.header);
        assert!(record.events().eq(reds[0].record.events()));
        let turns = |r: &h3_view::record::Record| {
            (r.messages.iter())
                .filter(|m| matches!(m, ServerMessage::YourTurn { .. }))
                .count()
        };
        assert_eq!(
            turns(record),
            turns(&reds[0].record) + turns(&blues[0].record)
        );
        assert!(seat.over());
        // The views after it are the engine's; one hero lost, gone from both views.
        views_are_the_engine_s(&hot, &rules);
        told_as_the_file(&hot, &file.0);
        let shown = |p: PlayerId| {
            let view = hot.seat(p).unwrap().view.as_ref().unwrap();
            let ids: Vec<u16> = view.adventure.heroes.iter().map(|h| h.id).collect();
            [ids.contains(&ours), ids.contains(&theirs)]
        };
        assert_eq!(shown(red), shown(blue));
        assert_eq!(shown(red).iter().filter(|&&s| s).count(), 1);
        let red_won = shown(red)[0];
        // E10 T4 (GAM-END-001, -004): the loser, left without a hero or a town on the duel map,
        // is out at the battle's check and the winner's team has won: no turn runs on.
        assert_eq!(hot.returned(), None);
        assert_eq!((hot.fighting(), hot.battle().is_some()), (None, false));
        // E27 M5 T1a (decision 80): the game over, its result as every view was told it; play
        // ends with it.
        let result = hot.result().unwrap();
        assert_eq!(result.why, EndReason::Conquest);
        // The winner's team the side whose hero is left (each colour its own team).
        assert_eq!(result.winner, Some(if red_won { 0 } else { 1 }));
        for seat in hot.seats() {
            assert_eq!(seat.view.as_ref().unwrap().result, Some(result));
        }
        let (line, end) = crate::play::without_turn(&hot, Some(red));
        // E27 M5 T6b (decision 112): the day and the winning human's score, the engine's.
        let winner = if red_won { red } else { blue };
        let view = |p: PlayerId| hot.seat(p).unwrap().view.as_ref().unwrap();
        let score = view(winner)
            .score
            .map(|s| (hot.seat(winner).unwrap().colour, s));
        assert!(score.is_some());
        assert_eq!(view(if red_won { blue } else { red }).score, None);
        let over = crate::play::Over {
            result,
            won: true,
            day: view(red).day,
            score,
        };
        assert_eq!(end, crate::play::End::Over(over));
        // Whichever human the window viewed last, the winner's score.
        let (_, end) = crate::play::without_turn(&hot, Some(blue));
        assert_eq!(end, crate::play::End::Over(over));
        let (_, end) = crate::play::without_turn(&hot, None);
        assert_eq!(end, crate::play::End::Over(over));
        assert!(
            line.starts_with("the game is over (") && line.ends_with("): play ends"),
            "{line}"
        );
        // Headless turns stop there (E24 M5 T8, F1, R1-9).
        let lines = crate::play::headless(&mut hot, 2).unwrap();
        assert_eq!(
            lines,
            [
                "start: no human's turn runs",
                "End Turn 1: no human's turn runs: the turns stop"
            ]
        );
    }

    /// Red's hero beside Blue's, Blue's an Archangel, faster than Red's army.
    pub(crate) const DUEL_SWIFT: &str = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [3, 3] }, { at = [4, 3], owner = 1, map_army = [[13, 1]] }]\n\
         view = [0, 0, 0]\n";

    #[test]
    fn a_two_humans_battle_whose_defender_acts_first_keeps_the_attacker_in_turn() {
        // E24 M5 T11b (the third hand test's 8, design §5.50): Red's hero attacking Blue's in
        // Red's turn, Blue's Archangel to act first: the engine lists the battle's legal commands
        // for Blue alone, yet Red stays the human in turn while the battle is open (its turn runs,
        // its battle held: before, no human was, and play ended); after the battle as before.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("duel-swift-seat", DUEL_SWIFT);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let (ours, at) = hero(&hot, red);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![east])).unwrap(), None);
        assert_eq!(hot.fighters(), [Some(red), Some(blue)]);
        assert_eq!(hot.seat(red).unwrap().legal, None);
        assert!(hot.seat(blue).unwrap().legal.is_some());
        assert_eq!((hot.turn(), hot.fighting()), (Some(red), Some(red)));
        // Through the battle: Red in turn at every pass while it is open, whichever side acts.
        let mut seat = hot.battle().unwrap();
        let mut acted = [false, false];
        for _ in 1..2_000 {
            assert!(hot.serve(&mut seat).unwrap().is_empty());
            seat.poll(0).unwrap();
            if seat.over() {
                break;
            }
            assert_eq!(hot.turn(), Some(red));
            for (side, player) in [(0, red), (1, blue)] {
                acted[side] |= hot.seat(player).unwrap().legal.is_some();
            }
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                seat.send(command).unwrap();
            }
        }
        assert!(seat.over());
        assert_eq!(acted, [true, true]);
        // Handed back: the battle's end decides as before (here the game over or Red's turn on).
        let after = hot.returned();
        assert_eq!(after, hot.turn());
        assert!(after.is_none() || after == Some(red), "{after:?}");
        views_are_the_engine_s(&hot, &rules);
    }

    /// E24 M5 T6e1's maps (design §5.37): Red's hero on (5, 5) with 150 Marksmen, a second hero of
    /// Red's far off, Blue's far off, and `object` (a situation's object table) whose entrance is a
    /// step north of the hero.
    fn guarded(object: &str) -> String {
        format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2, map_army = [[3, 50], [3, 50], [3, 50]] }}, \
             {{ at = [30, 5], class = 5 }}, {{ at = [32, 32], owner = 1 }}]\n\
             view = [0, 0, 0]\nobjects = [{object}]\n"
        )
    }

    #[test]
    fn a_school_of_war_is_asked_and_left_through_the_seat() {
        // E24 M5 T8 (F3, R3-1): the School of War's choice held open after Red's step (the
        // pack's gift of Attack or Defense, leave = true), asked by the view as a School's (of
        // War), whatever the class the view gives its object; its Cancel leaves it (the engine's
        // default), and Red's End Turn, refused while it is open, ends the turn.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits;
        use h3_map_view::reach::Pick;
        use h3_protocol::wire::game::{Answer, ChoiceKind, SchoolChoice};
        let rules = h3_battle_client::maps::rules().unwrap();
        // Objects.txt's line (the identifiers and numbers alone).
        let war = "AVSwar20.def 100111110000111110011111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 011111111 107 0 0 0";
        let object = "{ def = \"AVSwar20.def\", at = [6, 4] }";
        let file = MapFile::with("school-of-war", &guarded(object), &[war]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let decision = hot.decision(red).unwrap();
        assert!(
            matches!(&decision, Decision::Choice { choice }
                if matches!(choice.kind, ChoiceKind::Primary { leave: true, .. })),
            "{decision:?}"
        );
        for class in [107, 0] {
            let ask = visits::opened(&decision, [class, 0], None, "");
            assert!(
                matches!(ask, Some(Ask::School { war: true, .. })),
                "{ask:?}"
            );
        }
        assert!(hot.play(red, GameCommand::EndTurn {}).unwrap().is_some());
        let leave = crate::window::wire_answer(&decision, Pick::No, false).unwrap();
        assert_eq!(
            leave,
            Answer::School {
                choice: SchoolChoice::Leave
            }
        );
        let answer = GameCommand::Answer { answer: leave };
        assert_eq!(hot.play(red, answer).unwrap(), None);
        assert_eq!(hot.decision(red), None);
        assert_eq!(hot.end_turn().unwrap(), Some(red));
    }

    #[test]
    fn a_guards_question_is_asked_and_its_ok_fights_through_the_seat() {
        // E24 M5 T6e1 (design §5.37; `MCL-STUB-7` narrowed): a mine's, a dwelling's, a creature
        // bank's and a guarded pile's question, each the engine's offer held open after Red's
        // step, asked by the view as the original's box (no notice), its OK accepting the fight
        // (`wire_answer`); the battle opened for the host's seat and played to its end; Red's
        // record then lays the visit out as its question answered by the OK, the battle the OK's.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits::{self, Answered, Placed, Told};
        use h3_map_view::reach::Pick;
        use h3_protocol::wire::game::{Answer, Consent, OfferKind};
        let rules = h3_battle_client::maps::rules().unwrap();
        let text = include_str!("../../../map/assets/base.toml");
        let tables =
            h3_map_view::tables::load(&[h3_map_view::tables::parse(text).unwrap()], "base")
                .unwrap();
        // Objects.txt's lines (the identifiers and numbers alone).
        let mine = "AvMAbMG.def 000111111111111111111111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 000000100 53 7 0 0";
        let monastery = "AVGmonk0.def 001111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 011111111 17 35 0 0";
        let imps = "AVXbnk40.def 001111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 011111111 16 3 0 0";
        let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
            100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
        let pile = "{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
            guards = { army = [[0, 10]], text = \"Guards. Fight?\" } }";
        // Each kind: its name, its object, its template, its class and its question.
        type Kind<'a> = (&'a str, String, &'a str, [u32; 2], fn(&Ask) -> bool);
        let kinds: [Kind<'_>; 4] = [
            (
                "mine",
                "{ def = \"AvMAbMG.def\", at = [6, 4] }".into(),
                mine,
                [53, 7],
                |a| matches!(a, Ask::Mine),
            ),
            (
                "dwelling",
                "{ def = \"AVGmonk0.def\", at = [5, 4] }".into(),
                monastery,
                [17, 35],
                |a| {
                    matches!(a, Ask::Guarded { dwelling: 35, guards, several: false }
                        if guards.creature == 8 && guards.count > 0)
                },
            ),
            (
                "bank",
                "{ def = \"AVXbnk40.def\", at = [5, 4] }".into(),
                imps,
                [16, 3],
                |a| {
                    matches!(
                        a,
                        Ask::Bank {
                            kind: 3,
                            looted: false
                        }
                    )
                },
            ),
            (
                "pile",
                pile.into(),
                gold,
                [79, 6],
                // Its own text as the seat's session told it (E24 M8 T3b, MCL-Q62 (a)).
                |a| matches!(a, Ask::Text(t) if t == "Guards. Fight?"),
            ),
        ];
        for (name, object, line, class, asked) in kinds {
            let file = MapFile::with(name, &guarded(&object), &[line]);
            let bytes = std::fs::read(&file.0).unwrap();
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(
                hot.play(red, walk(ours, vec![north])).unwrap(),
                None,
                "{name}"
            );
            // The engine's question held open: the view's own box, no notice.
            let decision = hot.decision(red).unwrap();
            assert_eq!(h3_map_view::notice::Notice::of(&decision), None, "{name}");
            let numbered = engine::Creatures::new(&rules).decision(&decision);
            let ask = visits::opened(&numbered, class, None, "").unwrap();
            assert!(asked(&ask) && ask.asks(), "{name}: {ask:?}");
            assert!(matches!(
                &decision,
                Decision::Offer { offer } if matches!(
                    offer.kind,
                    OfferKind::Fight { .. } | OfferKind::Guarded { .. }
                )
            ));
            // Its OK fights: the battle the host's seat follows, to its end.
            let answer = crate::window::wire_answer(&decision, Pick::Yes, false).unwrap();
            let accept = Answer::Offer {
                consent: Consent::Accept,
            };
            assert_eq!(answer, accept, "{name}");
            assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
            assert_eq!(hot.fighting(), Some(red), "{name}");
            let mut seat = hot.battle().unwrap();
            assert_eq!(seat.seat(), h3_protocol::wire::Seat::Attacker);
            fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
            let text = hot.record(red).unwrap();
            let battles = h3_view::game_record::parse(&text).unwrap().battles();
            assert_eq!(battles.len(), 1, "{name}");
            assert_eq!(seat.record(), Some(&battles[0].record));
            assert!(battles[0].at.ended.is_some(), "{name}");
            views_are_the_engine_s(&hot, &rules);
            assert_eq!(hot.returned(), Some(red), "{name}");
            // Red's record laid out as the window lays it: the question answered by its OK, the
            // battle the OK began ended (won: 150 Marksmen).
            let (record, live) = hot.since(red, None).unwrap();
            let loaded = engine::live_on_file(record, &bytes, &rules, live).unwrap();
            let art =
                h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
            let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
            let open = [(0, numbered)];
            let laid = visits::lay(
                &played.visits,
                Some(&open),
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            let Some(Told::Ask {
                ask: told,
                answered: Answered::Yes,
                ..
            }) = laid.first().map(|l| &l.told)
            else {
                panic!("{name}: {laid:?}");
            };
            assert!(asked(told), "{name}: {told:?}");
            let visit = played.visits.iter().find(|v| v.walk == 0).unwrap();
            let Some(Told::Fight { winner: 0, .. }) = visits::answer_fight(visit, 0) else {
                panic!("{name}: {:?}", visits::answer_fight(visit, 0));
            };
            // The record player's (E24 M5 T6e3, design §5.37): the record alone tells play's
            // question answered by its OK (a dwelling's guards by the battle's first snapshot), a
            // mine's its own (`Told::Guarded`), the battle the OK's.
            let record = visits::lay(
                &played.visits,
                None,
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            match (name, record.first().map(|l| &l.told)) {
                ("mine", Some(Told::Guarded { winner: 0, .. })) => {}
                (
                    _,
                    Some(Told::Ask {
                        ask,
                        answered: Answered::Yes,
                        ..
                    }),
                ) => {
                    // A record holds no offer: a guarded pile's text its file's, read when its
                    // view is painted (E24 M8 T3b; play's the session's).
                    let told = match told {
                        Ask::Text(_) => &Ask::Text(String::new()),
                        told => told,
                    };
                    assert_eq!(ask, told, "{name}");
                }
                (_, other) => panic!("{name}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_guards_battle_s_rest_is_the_record_s() {
        // E24 M5 T6e2 (design §5.37; `MCL-STUB-10`, `-9` lifted): each guarded object's OK fought
        // through the host's seat and won, the winner's level-ups answered; Red's record then lays
        // the battle's rest out as the engine gave it: a mine's flag, a dwelling's flag and its
        // hire next (a notice), a bank's reward, a pile's and an artifact's take, Pandora's
        // rewards; the answer's fight a guards' (its rest after a win). Lost, no rest and the hero
        // gone. An event's guards fought at once, told as a find's fight.
        use h3_map_view::asks::Ask;
        use h3_map_view::engine::visits::{self, Answered, Placed, Spoils, Told};
        use h3_map_view::finds::Find;
        use h3_map_view::notice::Notice;
        use h3_map_view::timeline::AfterBattle;
        use h3_protocol::wire::game::{Answer, Consent, Decision, OfferKind, SkillOffer};
        let rules = h3_battle_client::maps::rules().unwrap();
        let text = include_str!("../../../map/assets/base.toml");
        let tables =
            h3_map_view::tables::load(&[h3_map_view::tables::parse(text).unwrap()], "base")
                .unwrap();
        // Objects.txt's lines (the identifiers and numbers alone).
        let line = |def: &str, class: u32, subclass: u32, enter: &str| {
            format!(
                "{def} 0{} 1{} 111111111 {enter} {class} {subclass} 0 0",
                "1".repeat(47),
                "0".repeat(47)
            )
        };
        let mine = "AvMAbMG.def 000111111111111111111111111111111111111111111111 \
            010000000000000000000000000000000000000000000000 111111111 000000100 53 7 0 0"
            .to_owned();
        let monastery = line("AVGmonk0.def", 17, 35, "011111111");
        let imps = line("AVXbnk40.def", 16, 3, "011111111");
        let gold = line("AVTgold0.def", 79, 6, "000000001");
        let axe = line("AVA0007.def", 5, 7, "000000001");
        let pandora = line("AVA0128.def", 6, 0, "000000001");
        let event = line("AVZevnt0.def", 26, 0, "111111111");
        let guards = "guards = { army = [[0, 10]], text = \"Fight?\" }";
        let bare = "guards = { army = [[0, 10]] }";
        let gold_reward = "rewards = { resources = [0, 0, 0, 0, 0, 0, 1500] }";
        // Each kind: its name, its object, its template, its class and its rest.
        type Kind = (&'static str, String, String, [u32; 2], fn(&Spoils) -> bool);
        let kinds: [Kind; 6] = [
            (
                "mine",
                "{ def = \"AvMAbMG.def\", at = [6, 4] }".into(),
                mine.clone(),
                [53, 7],
                // The resource the game drew for it (E24 L5, MCL-Q48 (a)).
                |s| *s == Spoils::Mine { resource: 2 },
            ),
            (
                "dwelling",
                "{ def = \"AVGmonk0.def\", at = [5, 4] }".into(),
                monastery,
                [17, 35],
                |s| *s == Spoils::Flagged,
            ),
            (
                "bank",
                "{ def = \"AVXbnk40.def\", at = [5, 4] }".into(),
                imps,
                [16, 3],
                |s| matches!(s, Spoils::Bank(r) if r.resources != [0; 7] || !r.creatures.is_empty()),
            ),
            (
                "pile",
                format!("{{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, {guards} }}"),
                gold.clone(),
                [79, 6],
                |s| {
                    matches!(
                        s,
                        Spoils::Find(
                            Find::Pile {
                                resource: 6,
                                amount: 500
                            },
                            _
                        )
                    )
                },
            ),
            (
                "artifact",
                format!("{{ def = \"AVA0007.def\", at = [5, 4], {guards} }}"),
                axe,
                [5, 7],
                |s| matches!(s, Spoils::Prize((7, None), _)),
            ),
            (
                "pandora",
                format!("{{ def = \"AVA0128.def\", at = [5, 4], {gold_reward}, {guards} }}"),
                pandora,
                [6, 0],
                |s| *s == Spoils::Rewards,
            ),
        ];
        let accept = Answer::Offer {
            consent: Consent::Accept,
        };
        // The winner's level-ups answered, each its first offer.
        let level_ups = |hot: &mut HotSeat<'_>, red| {
            while let Some(Decision::LevelUp { .. }) = hot.decision(red) {
                let answer = Answer::LevelUp {
                    offer: SkillOffer::First,
                };
                assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
            }
        };
        let laid_out = |hot: &HotSeat<'_>, red, bytes: &[u8]| {
            let (record, live) = hot.since(red, None).unwrap();
            let loaded = engine::live_on_file(record, bytes, &rules, live).unwrap();
            let art =
                h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
            let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
            played.visits.into_iter().find(|v| v.walk == 0).unwrap()
        };
        for (name, object, template, class, rest) in kinds {
            // A file of its own (the question's test writes the same names alongside).
            let file = MapFile::with(&format!("rest-{name}"), &guarded(&object), &[&template]);
            let bytes = std::fs::read(&file.0).unwrap();
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let red = PlayerId::new(0);
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(
                hot.play(red, walk(ours, vec![north])).unwrap(),
                None,
                "{name}"
            );
            let answer = GameCommand::Answer { answer: accept };
            assert_eq!(hot.play(red, answer).unwrap(), None, "{name}");
            let mut seat = hot.battle().unwrap();
            fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
            assert_eq!(hot.returned(), Some(red), "{name}");
            level_ups(&mut hot, red);
            // E24 M8 T3e1: the view after the battle, its rest and its level-ups is the seat's
            // frames' alone, the engine's but for the fold's open stubs; the artifact taken told
            // with its hero's details (`GameDetails`, `SRV-STUB-7` lifted).
            views_are_the_engine_s(&hot, &rules);
            if name == "artifact" {
                let told = hot.told[red.index()].iter().rev().find_map(|m| match m {
                    ServerMessage::GameDetails { details, .. } => {
                        details.iter().find(|d| d.hero == ours)
                    }
                    _ => None,
                });
                let has = |d: &h3_protocol::wire::game::HeroDetails| {
                    (d.worn.iter().flatten().chain(&d.backpack)).any(|a| a.artifact == 7)
                };
                assert!(told.is_some_and(|t| has(&t.details)), "{told:?}");
            }
            let visit = laid_out(&hot, red, &bytes);
            let spoils = visits::spoils(&visit, class);
            assert!(spoils.as_ref().is_some_and(rest), "{name}: {spoils:?}");
            let won = crate::paint::answer_fight(&visit, 0, (0, class[0])).unwrap();
            assert_eq!((won.winner, won.after), (0, AfterBattle::Boxes), "{name}");
            // The record player's the same (E24 M5 T6e3, design §5.37): its question answered by
            // its OK (a mine's its own), the rest the same spoils.
            let record = visits::lay(
                std::slice::from_ref(&visit),
                None,
                |v| {
                    Some(Placed {
                        at: v.at,
                        object: 0,
                        class,
                        word: None,
                        beside: false,
                    })
                },
                &tables.map.finds,
                |_| String::new(),
            );
            let told = record.first().map(|l| &l.told);
            match (name, told) {
                ("mine", Some(Told::Guarded { winner: 0, .. })) => {}
                (
                    "pandora",
                    Some(Told::Ask {
                        ask: Ask::OpenBox { rewards, .. },
                        answered: Answered::Yes,
                        ..
                    }),
                ) => assert_eq!((rewards.resources[6], rewards.experience), (1500, 0)),
                (
                    "pile" | "artifact",
                    Some(Told::Ask {
                        ask: Ask::Text(text),
                        answered: Answered::Yes,
                        ..
                    }),
                ) => assert!(text.is_empty(), "{name}: the map's, the client's"),
                (
                    "dwelling" | "bank",
                    Some(Told::Ask {
                        ask: Ask::Guarded { .. } | Ask::Bank { .. },
                        answered: Answered::Yes,
                        ..
                    }),
                ) => {}
                _ => panic!("{name}: {told:?}"),
            }
            match name {
                // The flag raised after the battle, in Red's colour.
                "mine" | "dwelling" => assert_eq!(visit.flag, Some(0), "{name}"),
                _ => {}
            }
            if name == "dwelling" {
                // Its hire's question next, the engine's open decision: asked in play since E24
                // M6 T2b (no notice), its yes the hire dialog play hosts.
                let hire = hot.decision(red).unwrap();
                assert!(
                    matches!(&hire, Decision::Offer { offer } if matches!(offer.kind, OfferKind::Hire { .. })),
                    "{hire:?}"
                );
                assert!(Notice::of(&hire).is_none(), "{hire:?}");
            }
            if name == "pandora" {
                let open = [(
                    0,
                    Decision::Offer {
                        offer: h3_protocol::wire::game::Offer {
                            hero: ours,
                            object_type: 0,
                            anchor: north,
                            kind: OfferKind::OpenBox { text: None },
                        },
                    },
                )];
                let laid = visits::lay(
                    std::slice::from_ref(&visit),
                    Some(&open),
                    |v| {
                        Some(Placed {
                            at: v.at,
                            object: 0,
                            class,
                            word: None,
                            beside: false,
                        })
                    },
                    &tables.map.finds,
                    |_| String::new(),
                );
                let Some(Told::Ask {
                    ask: Ask::OpenBox { rewards, .. },
                    answered: Answered::Yes,
                    ..
                }) = laid.first().map(|l| &l.told)
                else {
                    panic!("Pandora's: {laid:?}");
                };
                assert_eq!(rewards.resources[6], 1500);
                assert_eq!(
                    rewards.experience, 0,
                    "the battle's experience none of them"
                );
            }
        }
        // Lost: one Pikeman against a pile's 30 Archangels; no rest, the hero gone.
        let weak = "size = 36\nterrain = \"grass\"\n\
             heroes = [{ at = [5, 5], class = 2, map_army = [[0, 1]] }, \
             { at = [30, 5], class = 5 }, { at = [32, 32], owner = 1 }]\n\
             view = [0, 0, 0]\nobjects = [{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, \
             guards = { army = [[13, 30]], text = \"Fight?\" } }]\n";
        let file = MapFile::with("rest-lost", weak, &[&gold]);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        let answer = GameCommand::Answer { answer: accept };
        assert_eq!(hot.play(red, answer).unwrap(), None);
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        let visit = laid_out(&hot, red, &bytes);
        assert_eq!(visits::spoils(&visit, [79, 6]), None);
        let lost = crate::paint::answer_fight(&visit, 0, (0, 79)).unwrap();
        assert_eq!((lost.winner, lost.after), (1, AfterBattle::Lost));
        // An event's guards: fought at once on its tile, no question; told as a find's fight.
        let object = format!("{{ def = \"AVZevnt0.def\", at = [5, 4], {gold_reward}, {bare} }}");
        let file = MapFile::with("rest-event", &guarded(&object), &[&event]);
        let bytes = std::fs::read(&file.0).unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        assert_eq!(
            hot.fighting(),
            Some(red),
            "the event's guards fight at once"
        );
        let mut seat = hot.battle().unwrap();
        fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
        level_ups(&mut hot, red);
        let visit = laid_out(&hot, red, &bytes);
        let laid = visits::lay(
            std::slice::from_ref(&visit),
            Some(&[]),
            |v| {
                Some(Placed {
                    at: v.at,
                    object: 0,
                    class: [26, 0],
                    word: None,
                    beside: false,
                })
            },
            &tables.map.finds,
            |_| String::new(),
        );
        assert!(
            matches!(
                laid.first().map(|l| &l.told),
                Some(Told::Fight { winner: 0, .. })
            ),
            "{laid:?}"
        );
        // The record player's the same, on its tile (E24 M5 T6e3, design §5.37: by the switch).
        let laid = visits::lay(
            std::slice::from_ref(&visit),
            None,
            |v| {
                Some(Placed {
                    at: v.at,
                    object: 0,
                    class: [26, 0],
                    word: None,
                    beside: false,
                })
            },
            &tables.map.finds,
            |_| String::new(),
        );
        assert!(
            matches!(
                laid.first(),
                Some(visits::Laid {
                    told: Told::Fight { winner: 0, .. },
                    blocks: false,
                    ..
                })
            ),
            "{laid:?}"
        );
    }

    /// [`fight`] for a seat over both sides: each turn struck, the turns counted by side.
    fn fight_counting(
        seat: &mut GameSeat,
        mut serve: impl FnMut(&mut GameSeat) -> Vec<GameReject>,
        sides: &mut [usize; 2],
    ) -> usize {
        for pass in 1..4_000 {
            let refused = serve(seat);
            assert!(refused.is_empty(), "{refused:?}");
            seat.poll(0).unwrap();
            if seat.over() {
                return pass;
            }
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                sides[usize::from(seat.acting() == h3_protocol::wire::Seat::Defender)] += 1;
                seat.send(command).unwrap();
            }
        }
        panic!("the battle did not end");
    }

    #[test]
    fn a_hidden_battle_is_played_by_the_host_to_its_result() {
        // E24 M8 T6c (design-m8 §8.39; GAM-BAT-017): the machine's Quick Combat sent for Red (once:
        // the view holds it after), Red's walk onto the Peasants begins a hidden battle, which the
        // host plays to its end in the walk's settle as Auto Combat's turns (the hero's cast asked,
        // the facts of Red's side): no battle seat needed, no question; the battle won, its record
        // Red's commands', the Peasants gone, the views the engine's; the setting off again sent.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("hidden", &peasants("[[2, 5]]", 15), &[PEASANTS]);
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        assert_eq!(hot.quick_combat(false), Ok((0, None)));
        assert_eq!(hot.quick_combat(true), Ok((1, None)));
        assert_eq!(hot.quick_combat(true), Ok((0, None)));
        let (ours, at) = hero(&hot, red);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
        assert!(hot.fight_over(red));
        assert_eq!(hot.hidden_question(red), None);
        let text = hot.record(red).unwrap();
        let record = h3_view::game_record::parse(&text).unwrap();
        let hidden = record.messages.iter().any(|m| {
            matches!(m, ServerMessage::GameEvents { events, .. }
                if events.iter().any(|e| matches!(e, GameEvent::BattleStarted { hidden: true, .. })))
        });
        assert!(hidden, "{text}");
        let battles = record.battles();
        let won = h3_protocol::wire::Outcome::Victory {
            side: Side::Attacker,
        };
        assert_eq!(battles[0].at.ended.map(|(_, r)| r), Some(won));
        assert!(!text.contains("GameRejected"));
        assert_eq!(monsters(&hot, red), []);
        views_are_the_engine_s(&hot, &rules);
        // Another human's before it, over and not seen yet (E24's soak): Red's comes first as the map
        // hands it over, the other's stays for its own view.
        let blue = PlayerId::new(1);
        let mut seen_by_blue = Fight::new(None, (false, true));
        seen_by_blue.humans[1] = Some(blue);
        hot.fights.push_front(seen_by_blue);
        assert!(!hot.fight_over(red));
        let n = hot.fights[1].began(red).unwrap();
        hot.to_front(red, n);
        assert!(hot.fight_over(red));
        assert_eq!(hot.returned(), Some(red));
        assert!(hot.fight_over(blue));
        assert_eq!(hot.returned(), Some(red));
        assert_eq!(hot.quick_combat(false), Ok((1, None)));
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        assert!(!view.quick_combat);
    }

    #[test]
    fn a_hidden_battle_s_question_waits_for_the_human_s_answer() {
        // E24 M8 T6c (design-m8 §8.39): a lone Pikeman against fifty Peasants in a hidden battle,
        // the retreat test's yes put in by hand while the battle may ask: the settle stops at the
        // question, told the seats (`Told::Asked`), the battle waiting. Its Cancel asks no more and
        // the host plays the battle on to the hero's loss; its OK the computer's leaving, a
        // monster's battle's Retreat. Either way the hero leaves the map, the Peasants stay.
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::with("hidden-leave", &peasants("[[0, 1]]", 50), &[PEASANTS]);
        for ok in [false, true] {
            let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            hot.host_mut().says_yes(|_| true);
            let red = PlayerId::new(0);
            // Both humans' (a hot seat's machine setting).
            assert_eq!(hot.quick_combat(true), Ok((2, None)));
            let (ours, at) = hero(&hot, red);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
            assert_eq!(hot.hidden_question(red), Some(Question::Retreat));
            assert!(!hot.fight_over(red));
            // Asked again: nothing more played (the side waits for its answer).
            hot.listen().unwrap();
            assert_eq!(hot.hidden_question(red), Some(Question::Retreat));
            hot.answer_hidden(red, ok).unwrap();
            assert_eq!(hot.hidden_question(red), None, "answered {ok}");
            assert!(hot.fight_over(red));
            // Nothing asked: nothing to answer.
            hot.answer_hidden(red, ok).unwrap();
            let text = hot.record(red).unwrap();
            let battles = h3_view::game_record::parse(&text).unwrap().battles();
            let retreated = h3_protocol::wire::Outcome::Retreat {
                side: Side::Attacker,
            };
            let result = battles[0].at.ended.map(|(_, result)| result);
            assert_eq!(result == Some(retreated), ok, "{result:?}");
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            assert!(!view.hero_list.contains(&ours), "{:?}", view.hero_list);
            assert_eq!(monsters(&hot, red), [north]);
            views_are_the_engine_s(&hot, &rules);
            assert_eq!(hot.returned(), Some(red));
        }
    }
}
