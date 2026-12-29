//! Auto Combat over the wire and the hidden battle (E24 M8 T6c; design-m8 §8.39): a seat's
//! `GameAuto` played as its numbered command (a restore re-running it without the computer), its
//! refusals, Auto Combat's question kept by the session (`QuestionOpen`, `NoQuestion`, another
//! seat's answer, a stale number, told again at a join), its Cancel asking no more and its OK the
//! leaving or the offer; a hidden battle played by the host to its end as the players' commands
//! (the journal, a restore), its question holding the battle until the seat answers, two humans
//! each asked; a question's run-out answered as its Cancel and a human side's run-out without the
//! question (MCL-Q110 (a), MCL-Q111 (a')); a seat's Quick Combat out of its turn and its bound.

use std::boxed::Box;
use std::sync::{Arc, Mutex};
use std::vec::Vec;

use h3_battle::{BattleSide, BattleState, Command, LegalCommands};
use h3_content_battle::BattleRuleset;
use h3_contracts::{PlayerId, RetreatFacts};
use h3_game::computer::Variant;
use h3_game::{Actor, GameRuleset, GameSetup, SystemCommand};
use h3_sim::adventure::replay::Replay;

use super::game_clock::pick;
use super::game_fold::one;
use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use crate::map::game::{command, manifest};
use crate::session::game::{
    Allowance, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameSession,
};
use crate::session::{Asking, Bot, ConnId};
use crate::wire::game::{GameCommand, GameEvent, GameQuestion, GameReject};
use crate::wire::{ClientMessage, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

/// A battle between the two players' heroes, not a siege: player 0's hero attacks player 1's at
/// command 0 and may surrender at command 1.
const HEROES: &str = "taverns-surrenders-s1";

/// What the tests' computer was asked for a human's side: the side, its facts and the asking.
type Log = Arc<Mutex<Vec<(BattleSide, RetreatFacts, Asking)>>>;

/// The tests' computer: a striker's commands (`game_clock::pick`) for every side and, for a
/// human's side where `asks`, the original's questions: Auto Combat's question at a turn that may
/// ask, after its OK the offer for `offer` (none: the Retreat), the offer's OK the Surrender and
/// its Cancel the Retreat; a turn without the hero's cast asked ends a tactics phase there is
/// none of (a choice the engine refuses). Each `human` call is kept in its log.
#[derive(Debug)]
struct Asker {
    asks: bool,
    offer: Option<u32>,
    stream: u64,
    log: Log,
}

impl Bot for Asker {
    fn command(
        &mut self,
        _: &BattleState,
        _: &BattleRuleset,
        _: BattleSide,
        legal: &LegalCommands,
    ) -> Command {
        pick(&mut self.stream, legal.iter().copied())
    }

    fn human(
        &mut self,
        _: &BattleState,
        _: &BattleRuleset,
        (side, facts): (BattleSide, RetreatFacts),
        legal: &LegalCommands,
        asking: Asking,
    ) -> Result<Command, GameQuestion> {
        self.log.lock().unwrap().push((side, facts, asking));
        match asking {
            Asking::Turn { may_ask: true, .. } if self.asks => Err(GameQuestion::Retreat {}),
            Asking::Turn { cast: false, .. } => Ok(Command::EndTactics),
            Asking::Answer {
                asked: GameQuestion::Retreat {},
                ok: true,
            } => self.offer.map_or(Ok(Command::Retreat), |price| {
                Err(GameQuestion::Offer { price })
            }),
            Asking::Answer {
                asked: GameQuestion::Offer { .. },
                ok,
            } => Ok(if ok {
                Command::Surrender
            } else {
                Command::Retreat
            }),
            _ => Ok(pick(&mut self.stream, legal.iter().copied())),
        }
    }
}

/// A computer that must not be asked.
#[derive(Debug)]
struct Never;

impl Bot for Never {
    fn command(
        &mut self,
        _: &BattleState,
        _: &BattleRuleset,
        _: BattleSide,
        _: &LegalCommands,
    ) -> Command {
        panic!("a restore asks no computer")
    }
}

/// Player `index`'s connection.
const fn conn(index: usize) -> ConnId {
    ConnId(400 + index as u64)
}

/// The replay's game hosted for connections under `options`, every seat taken, `asker` its
/// computer (none: a host without one), its clock read first at 0; nothing drained.
fn hosted<'r>(
    rules: &'r GameRuleset,
    setup: &GameSetup,
    replay: &Replay,
    options: GameOptions,
    asker: Option<Asker>,
) -> GameSession<'r> {
    let manifest = manifest(rules, MAP);
    let mut s = GameSession::new(rules, setup, replay.seed, manifest, options, token).unwrap();
    for (index, player) in (0..=u8::MAX).take(s.state().players()).enumerate() {
        send(&mut s, conn(index), join(player, None));
    }
    assert!(s.started());
    let mut out = Vec::new();
    if let Some(asker) = asker {
        s.computer(Box::new(asker), 0, Variant::Faithful, &mut out);
    }
    let mut frames = Vec::new();
    s.elapse(0, &mut frames);
    s
}

/// A computer that asks where `asks`, its offer `offer`, and its log.
fn asker(asks: bool, offer: Option<u32>) -> (Asker, Log) {
    let log = Log::default();
    let asker = Asker {
        asks,
        offer,
        stream: 5,
        log: Arc::clone(&log),
    };
    (asker, log)
}

/// The replay's command `seq`, a player's, sent by its seat numbered `seq`.
fn seat(s: &mut GameSession<'_>, replay: &Replay, seq: usize) -> Vec<ServerMessage> {
    let (Actor::Player(player), engine) = &replay.commands[seq] else {
        panic!("command {seq} is the system actor's");
    };
    let message = ClientMessage::GameCommand {
        seq: u32::try_from(seq).unwrap(),
        command: command(engine),
    };
    to(
        &send(s, conn(player.index()), message),
        conn(player.index()),
    )
}

/// What `player`'s seat is told for its `message`.
fn told(s: &mut GameSession<'_>, player: PlayerId, message: ClientMessage) -> Vec<ServerMessage> {
    let at = conn(player.index());
    to(&send(s, at, message), at)
}

/// `GameAuto` numbered `seq`, the hero's cast asked.
const fn auto(seq: u32) -> ClientMessage {
    ClientMessage::GameAuto { seq, cast: true }
}

/// `GameAutoAnswer` numbered `seq`.
const fn answer(seq: u32, ok: bool) -> ClientMessage {
    ClientMessage::GameAutoAnswer { seq, ok }
}

/// `GameRejected` numbered on in `messages`' only message, for `seq` with `code`.
fn rejected(messages: &[ServerMessage], seq: u32, code: GameReject) {
    assert!(
        matches!(messages, [ServerMessage::GameRejected { seq: s, code: c, .. }] if *s == seq && *c == code),
        "{messages:?}"
    );
}

/// The command `messages` accepted for `seq` first.
fn accepted(messages: &[ServerMessage], seq: u32) -> GameCommand {
    match messages.first() {
        Some(ServerMessage::GameAccepted {
            seq: s, command, ..
        }) if *s == seq => command.clone(),
        other => panic!("not accepted: {other:?}"),
    }
}

/// The question in `messages`, its number.
fn question(messages: &[ServerMessage]) -> Option<(Option<u32>, GameQuestion)> {
    messages.iter().find_map(|m| match m {
        ServerMessage::GameAsked { seq, question, .. } => Some((*seq, *question)),
        _ => None,
    })
}

/// Whether any of `messages` is a `GameTurn` listing a battle command.
fn battle_turn(messages: &[ServerMessage]) -> bool {
    messages.iter().any(|m| {
        matches!(m, ServerMessage::GameTurn { legal, .. }
            if legal.iter().any(|c| matches!(c, GameCommand::Battle { .. })))
    })
}

/// Whether `player`'s side is to act in its battle.
fn to_act(s: &GameSession<'_>, player: PlayerId) -> bool {
    s.state()
        .battle(player)
        .is_some_and(|battle| battle.state().side_to_act() == battle.side_of(player))
}

/// The asking of the log's last entry.
fn last(log: &Log) -> Asking {
    log.lock().unwrap().last().unwrap().2
}

#[test]
fn a_request_is_played_as_the_seats_numbered_command_and_restored_without_the_computer() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(false, None);
    let mut s = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    seat(&mut s, &replay, 0);
    assert!(to_act(&s, P0));
    let side = s.state().battle(P0).unwrap().side_of(P0).unwrap();
    // The side's facts, its hero's, as the query gives them.
    let hero = s.state().battle_retreat_facts(&rules, P0).unwrap();
    // Each of player 0's turns by Auto Combat, player 1's own, to the battle's end.
    let (mut seq, mut stream, mut last_auto) = (100, 3, 0);
    while s.state().battle(P0).is_some() {
        if to_act(&s, P0) {
            last_auto = seq;
            let played = accepted(&told(&mut s, P0, auto(seq)), seq);
            assert!(matches!(played, GameCommand::Battle { .. }));
            assert_eq!(
                *log.lock().unwrap().last().unwrap(),
                (
                    side,
                    hero,
                    Asking::Turn {
                        cast: true,
                        may_ask: true
                    }
                )
            );
        } else {
            let legal = h3_game::legal_commands(s.state(), &rules, Actor::Player(P1));
            let battle = legal.iter().filter_map(|c| match c {
                h3_game::GameCommand::Battle(c) => Some(*c),
                _ => None,
            });
            let command = command(&h3_game::GameCommand::Battle(pick(&mut stream, battle)));
            accepted(
                &told(&mut s, P1, ClientMessage::GameCommand { seq, command }),
                seq,
            );
        }
        seq += 1;
        assert!(seq < 400, "the battle ends");
    }
    // A choice the engine refuses is replaced by Defend (the in-process host's `tried`).
    let (bot, _) = asker(false, None);
    let mut refused = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    seat(&mut refused, &replay, 0);
    let request = ClientMessage::GameAuto {
        seq: 1,
        cast: false,
    };
    let defend = command(&h3_game::GameCommand::Battle(Command::Defend));
    assert_eq!(accepted(&told(&mut refused, P0, request), 1), defend);
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let numbered = entries.iter().filter(|e| {
        matches!(e, GameEntry::Numbered(player, n, h3_game::GameCommand::Battle(_)) if *player == P0 && *n >= 100)
    });
    assert_eq!(numbered.count(), log.lock().unwrap().len());
    // A resend is answered as the first time.
    let resent = told(&mut s, P0, auto(last_auto));
    assert!(matches!(resent[..], [ServerMessage::GameAccepted { seq, .. }] if seq == last_auto));
    // A restore re-runs the seat's numbered commands and asks no computer.
    let manifest = manifest(&rules, MAP);
    let mut back = GameSession::reopen(
        &rules,
        &setup,
        replay.seed,
        manifest,
        OPTIONS,
        token,
        &entries,
    )
    .unwrap();
    let mut out = Vec::new();
    back.computer(Box::new(Never), 0, Variant::Faithful, &mut out);
    assert_eq!(back.state().state_hash(), s.state().state_hash());
}

#[test]
fn auto_combat_is_refused_as_a_command_and_where_it_has_nothing_to_decide() {
    let (rules, setup, replay) = one(HEROES);
    // Before the start: `NotStarted`; from a connection without a seat: `NotSeated`, numbered 0.
    let manifest = manifest(&rules, MAP);
    let mut waiting =
        GameSession::new(&rules, &setup, replay.seed, manifest, OPTIONS, token).unwrap();
    send(&mut waiting, conn(0), join(0, None));
    rejected(
        &told(&mut waiting, P0, auto(1)),
        1,
        GameReject::NotStarted {},
    );
    let stranger = to(&send(&mut waiting, ConnId(999), auto(2)), ConnId(999));
    assert!(matches!(
        stranger[..],
        [ServerMessage::GameRejected {
            n: 0,
            seq: 2,
            code: GameReject::NotSeated {}
        }]
    ));
    // A host without a computer: `NotHost` (the in-process host decides itself).
    let mut alone = hosted(&rules, &setup, &replay, OPTIONS, None);
    seat(&mut alone, &replay, 0);
    rejected(&told(&mut alone, P0, auto(1)), 1, GameReject::NotHost {});
    // No battle: `NoBattle`, and no question to answer.
    let (bot, log) = asker(false, None);
    let mut s = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    rejected(&told(&mut s, P0, auto(1)), 1, GameReject::NoBattle {});
    rejected(
        &told(&mut s, P0, answer(2, true)),
        2,
        GameReject::NoQuestion {},
    );
    // The side not to act: `NotYourSide`.
    seat(&mut s, &replay, 0);
    assert!(to_act(&s, P0) && !to_act(&s, P1));
    rejected(&told(&mut s, P1, auto(3)), 3, GameReject::NotYourSide {});
    assert!(log.lock().unwrap().is_empty() && s.drain_entries().count() > 0);
}

#[test]
fn the_question_waits_for_the_seats_answer_and_its_cancel_asks_no_more() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(true, None);
    let mut s = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    seat(&mut s, &replay, 0);
    s.drain_entries().for_each(drop);
    // Asked: the question alone, numbered; nothing applied, the number not taken.
    let asked = told(&mut s, P0, auto(100));
    assert!(matches!(
        asked[..],
        [ServerMessage::GameAsked {
            seq: Some(100),
            question: GameQuestion::Retreat {},
            ..
        }]
    ));
    assert_eq!(s.drain_entries().count(), 0);
    // While it is open: no other request, no battle command of the side, no other seat's answer.
    rejected(
        &told(&mut s, P0, auto(101)),
        101,
        GameReject::QuestionOpen {},
    );
    let defend = ClientMessage::GameCommand {
        seq: 102,
        command: GameCommand::Battle {
            command: crate::wire::Command::Defend {},
        },
    };
    rejected(&told(&mut s, P0, defend), 102, GameReject::QuestionOpen {});
    rejected(
        &told(&mut s, P1, answer(103, true)),
        103,
        GameReject::NoQuestion {},
    );
    // A join tells it again after the snapshot, and no battle turn.
    s.disconnected(conn(0));
    let token = token(P0);
    let rejoined = to(&send(&mut s, conn(0), join(0, Some(&token))), conn(0));
    assert!(matches!(rejoined[1], ServerMessage::GameSnapshot { .. }));
    assert_eq!(
        question(&rejoined),
        Some((Some(100), GameQuestion::Retreat {}))
    );
    assert!(!battle_turn(&rejoined));
    // The Cancel: the stack's action, the seat's command numbered 104; asked no more.
    let cancel = told(&mut s, P0, answer(104, false));
    accepted(&cancel, 104);
    assert_eq!(
        last(&log),
        Asking::Answer {
            asked: GameQuestion::Retreat {},
            ok: false
        }
    );
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert!(matches!(entries[0], GameEntry::Numbered(P0, 104, _)));
    rejected(
        &told(&mut s, P0, answer(105, false)),
        105,
        GameReject::NoQuestion {},
    );
    // A number at or below the last taken is a resend's: `Stale` when not kept.
    rejected(
        &told(&mut s, P0, answer(50, true)),
        50,
        GameReject::Stale {},
    );
    let mut seq = 200;
    while s.state().battle(P0).is_some() && !to_act(&s, P0) {
        let legal = h3_game::legal_commands(s.state(), &rules, Actor::Player(P1));
        let first = legal
            .iter()
            .find(|c| matches!(c, h3_game::GameCommand::Battle(_)));
        let command = command(first.unwrap());
        accepted(
            &told(&mut s, P1, ClientMessage::GameCommand { seq, command }),
            seq,
        );
        seq += 1;
    }
    if to_act(&s, P0) {
        accepted(&told(&mut s, P0, auto(106)), 106);
        assert_eq!(
            last(&log),
            Asking::Turn {
                cast: true,
                may_ask: false
            }
        );
    }
}

#[test]
fn the_oks_leaving_is_the_retreat_or_the_offer_whose_ok_is_the_surrender() {
    let (rules, setup, replay) = one(HEROES);
    // The question's OK: the computer's Retreat, played as the answer's command.
    let (bot, log) = asker(true, None);
    let mut s = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    seat(&mut s, &replay, 0);
    told(&mut s, P0, auto(100));
    let retreat = accepted(&told(&mut s, P0, answer(101, true)), 101);
    assert_eq!(
        command(&h3_game::GameCommand::Battle(Command::Retreat)),
        retreat
    );
    assert!(s.state().battle(P0).is_none());
    assert_eq!(log.lock().unwrap().len(), 2);
    // With the offer: asked in reply to the answer; its OK the Surrender.
    let (bot, log) = asker(true, Some(1_000));
    let mut s = hosted(&rules, &setup, &replay, OPTIONS, Some(bot));
    seat(&mut s, &replay, 0);
    told(&mut s, P0, auto(100));
    let offer = told(&mut s, P0, answer(101, true));
    assert_eq!(
        question(&offer),
        Some((Some(101), GameQuestion::Offer { price: 1_000 }))
    );
    rejected(
        &told(&mut s, P0, auto(102)),
        102,
        GameReject::QuestionOpen {},
    );
    let surrender = accepted(&told(&mut s, P0, answer(103, true)), 103);
    assert_eq!(
        last(&log),
        Asking::Answer {
            asked: GameQuestion::Offer { price: 1_000 },
            ok: true
        }
    );
    assert_eq!(
        command(&h3_game::GameCommand::Battle(Command::Surrender)),
        surrender
    );
    assert!(s.state().battle(P0).is_none());
}

/// Both players' Quick Combat on, player 1's out of its turn, then player 0's attack: a hidden
/// battle; the frames of the attack for each seat.
fn hidden<'r>(
    rules: &'r GameRuleset,
    setup: &GameSetup,
    replay: &Replay,
    bot: Asker,
) -> (GameSession<'r>, [Vec<ServerMessage>; 2]) {
    let s = hosted(rules, setup, replay, OPTIONS, Some(bot));
    attacked(s, replay)
}

/// [`hidden`]'s settings and attack on the session `s`.
fn attacked<'r>(
    mut s: GameSession<'r>,
    replay: &Replay,
) -> (GameSession<'r>, [Vec<ServerMessage>; 2]) {
    assert!(!s.state().is_acting(P1));
    for (player, seq) in [(P1, 10), (P0, 11)] {
        let on = ClientMessage::GameCommand {
            seq,
            command: GameCommand::QuickCombat { on: true },
        };
        accepted(&told(&mut s, player, on), seq);
    }
    let message = ClientMessage::GameCommand {
        seq: 12,
        command: command(&replay.commands[0].1),
    };
    let out = send(&mut s, conn(0), message);
    let frames = [to(&out, conn(0)), to(&out, conn(1))];
    (s, frames)
}

/// The battle's commands in `entries`, by actor.
fn battle_commands(entries: &[GameEntry]) -> Vec<(Actor, bool)> {
    entries
        .iter()
        .filter_map(|e| match e {
            GameEntry::Command(actor, h3_game::GameCommand::Battle(_)) => Some((*actor, false)),
            GameEntry::Numbered(player, _, h3_game::GameCommand::Battle(_)) => {
                Some((Actor::Player(*player), true))
            }
            GameEntry::Command(_, h3_game::GameCommand::System(SystemCommand::Battle { .. })) => {
                Some((Actor::System, false))
            }
            _ => None,
        })
        .collect()
}

/// The session's `frames` as the host routes them to the connections.
fn route(s: &mut GameSession<'_>, frames: Vec<GameOutbound>) -> Vec<crate::session::Outbound> {
    let mut out = Vec::new();
    s.route(frames, &mut out);
    out
}

/// Reads the host's clock until no step is due at once (a drive cut at its bound).
fn settle(s: &mut GameSession<'_>, out: &mut Vec<GameOutbound>) {
    while let Some(at) = s.deadline().filter(|_| s.state().battle(P0).is_some()) {
        s.elapse(at, out);
    }
}

// covers: GAM-BAT-017
#[test]
fn a_hidden_battle_is_played_by_the_host_as_the_players_commands() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(false, None);
    let (mut s, frames) = hidden(&rules, &setup, &replay, bot);
    let mut out = Vec::new();
    settle(&mut s, &mut out);
    assert!(s.state().battle(P0).is_none(), "played to its end");
    for told in &frames {
        let started = told.iter().find_map(|m| match m {
            ServerMessage::GameEvents { events, .. } => events.iter().find_map(|e| match e {
                GameEvent::BattleStarted { hidden, .. } => Some(*hidden),
                _ => None,
            }),
            _ => None,
        });
        assert_eq!(started, Some(true));
        // Its frames as every command's (MCL-Q112 (a)): the battle's snapshot; never a turn.
        assert!(
            told.iter()
                .any(|m| matches!(m, ServerMessage::Snapshot { .. }))
        );
        assert!(!battle_turn(told));
    }
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let quick = entries.iter().filter(|e| {
        matches!(
            e,
            GameEntry::Numbered(_, _, h3_game::GameCommand::QuickCombat { on: true })
        )
    });
    assert_eq!(quick.count(), 2, "a setting out of its turn too");
    let commands = battle_commands(&entries);
    assert!(commands.iter().any(|(a, _)| *a == Actor::Player(P0)));
    assert!(commands.iter().any(|(a, _)| *a == Actor::Player(P1)));
    assert!(
        commands
            .iter()
            .all(|(a, numbered)| *a != Actor::System && !numbered)
    );
    assert_eq!(commands.len(), log.lock().unwrap().len());
    assert!(log.lock().unwrap().iter().all(|(_, _, asking)| {
        *asking
            == Asking::Turn {
                cast: true,
                may_ask: true,
            }
    }));
    // A restore re-runs them and asks no computer.
    let manifest = manifest(&rules, MAP);
    let mut back = GameSession::reopen(
        &rules,
        &setup,
        replay.seed,
        manifest,
        OPTIONS,
        token,
        &entries,
    )
    .unwrap();
    let mut routed = Vec::new();
    back.computer(Box::new(Never), 0, Variant::Faithful, &mut routed);
    assert_eq!(back.state().state_hash(), s.state().state_hash());
}

// covers: GAM-BAT-017
#[test]
fn a_hidden_battles_question_holds_it_until_its_seat_answers_each_human_asked() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(true, None);
    let (mut s, frames) = hidden(&rules, &setup, &replay, bot);
    // The first side to act is asked, of the session's own; the battle waits.
    let first = if to_act(&s, P0) { P0 } else { P1 };
    let other = if first == P0 { P1 } else { P0 };
    assert_eq!(
        question(&frames[first.index()]),
        Some((None, GameQuestion::Retreat {}))
    );
    assert_eq!(question(&frames[other.index()]), None);
    let mut out = Vec::new();
    s.elapse(1_000, &mut out);
    assert!(to_act(&s, first) && question(&to(&route(&mut s, out), conn(first.index()))).is_none());
    rejected(
        &told(&mut s, other, answer(20, false)),
        20,
        GameReject::NoQuestion {},
    );
    // Its Cancel, then the other's side asked in its turn, of its own.
    let cancelled = send(&mut s, conn(first.index()), answer(21, false));
    accepted(&to(&cancelled, conn(first.index())), 21);
    let mut asked = to(&cancelled, conn(other.index()));
    let mut steps = 0;
    while question(&asked).is_none() {
        // A drive cut at its bound goes on at the next reading.
        let mut frames = Vec::new();
        s.elapse(s.deadline().unwrap(), &mut frames);
        asked.extend(to(&route(&mut s, frames), conn(other.index())));
        steps += 1;
        assert!(
            steps < 100 && s.state().battle(P0).is_some(),
            "the other side asked"
        );
    }
    assert_eq!(question(&asked), Some((None, GameQuestion::Retreat {})));
    let mut out = Vec::new();
    accepted(&told(&mut s, other, answer(22, false)), 22);
    settle(&mut s, &mut out);
    assert!(s.state().battle(P0).is_none());
    let asked = log
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, _, a)| matches!(a, Asking::Answer { .. }))
        .count();
    assert_eq!(asked, 2, "each human asked once");
}

/// 30 s and 5 s a command in a battle between players' sides (under a limited turn: an hour).
const CHESS: Clock = Clock {
    turn_ms: Some(3_600_000),
    begin_ms: None,
    screen_ms: None,
    level_up_ms: None,
    battle: Some(Allowance {
        base_ms: 30_000,
        increment_ms: 5_000,
    }),
};

// E24 M8 T9 (R6-8): what the host plays for a side took none of its time, and gives it none.
#[test]
fn a_hidden_battles_commands_leave_the_chess_clocks_as_they_were() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(false, None);
    let options = GameOptions {
        clock: CHESS,
        ..OPTIONS
    };
    let mut s = hosted(&rules, &setup, &replay, options, Some(bot));
    // A command a reading, so that the clocks are told between them.
    s.drive_steps(1);
    let (mut s, _) = attacked(s, &replay);
    let mut sides = Vec::new();
    while s.state().battle(P0).is_some() {
        let mut out = Vec::new();
        s.elapse(0, &mut out);
        for message in to(&route(&mut s, out), conn(0)) {
            if let ServerMessage::GameClock { clock, .. } = message
                && let Some(duel) = clock.battle
            {
                sides.extend([duel.attacker.left_ms, duel.defender.left_ms]);
            }
        }
    }
    let played = log.lock().unwrap().len();
    // Measured 9 commands, the clocks told 7 times (2026-12-22).
    assert!(sides.len() > 8 && played > 5, "{sides:?} {played}");
    assert!(sides.iter().all(|&left| left == 30_000), "{sides:?}");
}

#[test]
fn a_questions_run_out_answers_its_cancel_and_a_human_sides_run_out_never_asks() {
    let (rules, setup, replay) = one(HEROES);
    let (bot, log) = asker(true, None);
    let options = GameOptions {
        clock: CHESS,
        ..OPTIONS
    };
    let mut s = hosted(&rules, &setup, &replay, options, Some(bot));
    seat(&mut s, &replay, 0);
    assert_eq!(
        question(&told(&mut s, P0, auto(100))),
        Some((Some(100), GameQuestion::Retreat {}))
    );
    s.drain_entries().for_each(drop);
    // Player 0's clock runs out with its question open: answered as its Cancel by the run-out's
    // step, then its side the computer's without the question; player 1's as well at its end.
    let mut out = Vec::new();
    s.elapse(30_000, &mut out);
    let asked: Vec<Asking> = log.lock().unwrap().iter().map(|(_, _, a)| *a).collect();
    assert_eq!(
        asked[1],
        Asking::Answer {
            asked: GameQuestion::Retreat {},
            ok: false
        }
    );
    rejected(
        &told(&mut s, P0, answer(101, true)),
        101,
        GameReject::NoQuestion {},
    );
    let mut at = 30_000;
    while s.state().battle(P0).is_some() {
        at += 31_000;
        s.elapse(at, &mut out);
        assert!(at < 3_000_000, "the battle ends");
    }
    let asked: Vec<Asking> = log.lock().unwrap().iter().map(|(_, _, a)| *a).collect();
    let run_out = Asking::Turn {
        cast: true,
        may_ask: false,
    };
    assert!(asked[2..].iter().all(|a| *a == run_out), "{asked:?}");
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let commands = battle_commands(&entries);
    assert!(commands.iter().all(|(actor, _)| *actor == Actor::System));
    assert_eq!(commands.len(), asked.len() - 1);
    let leaving = entries.iter().any(|e| {
        matches!(
            e,
            GameEntry::Command(
                _,
                h3_game::GameCommand::System(SystemCommand::Battle {
                    command: Command::Retreat | Command::Surrender,
                    ..
                })
            )
        )
    });
    assert!(!leaving, "never a leaving the human did not answer for");
}

#[test]
fn a_seats_quick_combat_is_bounded_per_day() {
    let (rules, setup, replay) = one(HEROES);
    let options = GameOptions {
        commands: CommandBounds {
            per_turn: 2,
            ..CommandBounds::NONE
        },
        ..OPTIONS
    };
    let mut out = Vec::new();
    let manifest = manifest(&rules, MAP);
    let mut s =
        GameSession::start(&rules, &setup, replay.seed, manifest, options, &mut out).unwrap();
    let set = |on| GameCommand::QuickCombat { on };
    // Out of its turn, its own; a third the same day refused.
    assert!(!s.state().is_acting(P1));
    assert_eq!(s.play(P1, 1, set(true), &mut out), Ok(()));
    assert_eq!(s.play(P1, 2, set(false), &mut out), Ok(()));
    assert_eq!(
        s.play(P1, 3, set(true), &mut out),
        Err(GameReject::TurnLimit {})
    );
    // A player the game does not have: the engine's.
    let stranger = PlayerId::new(9);
    assert_eq!(
        s.play(stranger, 4, set(true), &mut out),
        Err(GameReject::UnknownPlayer { player: 9 })
    );
    // Counted afresh the next day.
    let day = s.state().day();
    for player in [P0, P1] {
        s.play(player, 5, GameCommand::EndTurn {}, &mut out)
            .unwrap();
    }
    assert_eq!(s.state().day(), day + 1);
    assert_eq!(s.play(P1, 6, set(true), &mut out), Ok(()));
}
