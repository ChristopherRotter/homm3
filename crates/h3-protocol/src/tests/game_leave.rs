//! A whole game's leaving seats (E16 M7 T3; SRV-Q39 (a), GAM-END-008): a seat's `Resign` hands
//! its colour to the computer at once (the system's journaled `HandOver`), answered and told to
//! every player, its connection then closed and its seat no one's; a seat away beyond the host's
//! grace while another seat is held is handed over by the host, one taken again before keeps it,
//! nothing counts while no seat is held, and a restore keeps the stretch; without the host's
//! computer the host ends a handed-over colour's turns at once, and its computer plays the colour's
//! battle sides (a battle started after the hand-over asks the leave question, BAT-Q65) and its
//! decisions (E31 T5d1: `game_players` has its turns), and the last human handed over ends the
//! game. Another player's level-up open meanwhile stays that player's to answer.

use std::boxed::Box;
use std::vec::Vec;

use h3_battle::{BattleSide, LegalCommands};
use h3_contracts::PlayerId;
use h3_game::computer::Variant;
use h3_game::{Actor, GameRuleset, GameSetup, SystemCommand};
use h3_sim::adventure::replay::Replay;

use super::game_clock::{Striker, pick};
use super::game_fold::one;
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::codec;
use crate::map::game::{command, manifest};
use crate::session::ConnId;
use crate::session::game::{GameEntry, GameOutbound, GameRestoreError, GameSession};
use crate::wire::game::{Answer, GameCommand, GameEvent, GameReject, SkillOffer};
use crate::wire::{ClientMessage, GoodbyeReason, Outcome, Phase, Refusal, ServerMessage, Side};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

/// Player `player`'s connection; [`AGAIN`] player 1's next one.
const fn conn(player: u8) -> ConnId {
    ConnId(400 + player as u64)
}

/// Player 1's connection after it left.
const AGAIN: ConnId = ConnId(411);

/// A connection without a seat.
const E: ConnId = ConnId(5);

/// `Resign` numbered `seq`.
const fn resign(seq: u32) -> ClientMessage {
    ClientMessage::Resign { seq }
}

/// The system's hand-over of player 1, as the engine's command.
const HAND_OVER: h3_game::GameCommand =
    h3_game::GameCommand::System(SystemCommand::HandOver { player: P1 });

/// `setup` with every player human, as the server seats them (its map offers, E16 M5 2a).
fn humans(mut setup: GameSetup) -> GameSetup {
    for player in &mut setup.players {
        player.human = true;
    }
    setup
}

/// The game of `setup` hosted for connections under `grace`, the clock read first at 0, every
/// seat held (player `p` by `conn(p)`), the computer a [`Striker`]; its entries drained.
fn hosted<'r>(
    rules: &'r GameRuleset,
    setup: &GameSetup,
    seed: u64,
    grace: Option<u64>,
) -> GameSession<'r> {
    let mut s = GameSession::new(rules, setup, seed, manifest(rules, MAP), OPTIONS, token).unwrap();
    s.hand_over_after(grace);
    s.elapse(0, &mut Vec::new());
    for player in (0..=u8::MAX).take(s.state().players()) {
        send(&mut s, conn(player), join(player, None));
    }
    assert_eq!(s.phase(), Phase::Running);
    s.computer(Box::new(Striker(7)), 0, Variant::Faithful, &mut Vec::new());
    s.drain_entries().for_each(drop);
    s
}

/// What `player` was sent in `frames`, decoded.
fn heard(frames: &[GameOutbound], player: PlayerId) -> Vec<ServerMessage> {
    let frames = frames.iter().filter(|f| f.to == player);
    frames
        .map(|f| codec::decode_server(f.frame.as_bytes(), usize::MAX).unwrap())
        .collect()
}

/// Whether `message` tells player 1's hand-over.
fn handed(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::GameEvents { events, .. }
        if events.contains(&GameEvent::PlayerHandedOver { player: 1 }))
}

/// `told` is `GameRejected` of `seq` with `code` alone, numbered.
fn rejected(told: &[ServerMessage], seq: u32, code: GameReject) {
    assert!(
        matches!(
            told,
            [ServerMessage::GameRejected { n, seq: s, code: c }] if *n > 0 && *s == seq && *c == code
        ),
        "{told:?}"
    );
}

#[test]
fn a_resigning_seat_hands_its_colour_to_the_computer_which_ends_its_turns() {
    let (rules, setup) = duel();
    let setup = humans(setup);
    // Before the start: rejected `NotStarted`, the seat kept; without a seat `NotSeated`.
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    s.elapse(0, &mut Vec::new());
    send(&mut s, conn(0), join(0, None));
    rejected(
        &to(&send(&mut s, conn(0), resign(1)), conn(0)),
        1,
        GameReject::NotStarted {},
    );
    assert!(s.holds(conn(0)));
    assert_eq!(
        to(&send(&mut s, E, resign(2)), E),
        [ServerMessage::GameRejected {
            n: 0,
            seq: 2,
            code: GameReject::NotSeated {}
        }]
    );
    send(&mut s, conn(1), join(1, None));
    assert_eq!(s.phase(), Phase::Running);
    s.drain_entries().for_each(drop);
    // Player 1 resigns: answered with the system's hand-over, told to both; its connection is
    // then closed and its seat released.
    let out = send(&mut s, conn(1), resign(3));
    let told = to(&out, conn(1));
    let echo = command(&HAND_OVER);
    assert!(
        matches!(&told[0], ServerMessage::GameAccepted { seq: 3, command, .. } if *command == echo),
        "{told:?}"
    );
    assert!(told.iter().any(handed) && to(&out, conn(0)).iter().any(handed));
    assert_eq!(
        told.last(),
        Some(&ServerMessage::Goodbye {
            reason: GoodbyeReason::HandedOver
        })
    );
    assert!(out.last().is_some_and(|o| o.to == conn(1) && o.close));
    assert!(!s.holds(conn(1)));
    assert_eq!(s.state().human(P1), Some(false));
    let mut entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(entries[0], GameEntry::Command(Actor::System, HAND_OVER));
    // Its seat is no one's: a join with its token is refused.
    assert_eq!(
        to(&send(&mut s, AGAIN, join(1, Some("token-1"))), AGAIN),
        [ServerMessage::Refused {
            reason: Refusal::HandedOver
        }]
    );
    // A stranger's claim is refused as at any seat: the hand-over is told only to the seat's own
    // claim (M7's review), never to a connection probing the seats.
    for (token, reason) in [
        (Some("guess"), Refusal::BadToken),
        (None, Refusal::SeatTaken),
    ] {
        assert_eq!(
            to(&send(&mut s, E, join(1, token)), E),
            [ServerMessage::Refused { reason }]
        );
    }
    // Player 0 plays on alone: the host ends player 1's turns at once (the system's journaled
    // steps), so the game never waits for it, until the days without a town end it (GAM-END-002).
    let mut seq = 10;
    while !s.over() {
        assert!(s.state().is_acting(P0) && !s.state().is_acting(P1));
        seq += 1;
        send(&mut s, conn(0), end_turn(seq));
        entries.extend(s.drain_entries());
        assert!(s.state().day() <= 8, "the game did not end");
    }
    let ended = GameEntry::Command(
        Actor::System,
        h3_game::GameCommand::System(SystemCommand::EndTurn { player: P1 }),
    );
    assert!(entries.contains(&ended), "{entries:?}");
    // Player 1's record goes on without a turn after its hand-over.
    let record = s.record(P1).unwrap();
    let (_, after) = record.split_once("PlayerHandedOver").unwrap();
    assert!(after.contains("GameEvents") && !after.contains("GameTurn"));
    // After the end: the engine's `GameOver`, the seat kept.
    rejected(
        &to(&send(&mut s, conn(0), resign(99)), conn(0)),
        99,
        GameReject::GameOver {},
    );
    assert!(s.holds(conn(0)));
}

#[test]
fn the_last_human_resigning_ends_the_game() {
    let (rules, setup) = duel();
    let mut s = hosted(rules, &humans(setup), 3, None);
    send(&mut s, conn(0), resign(1));
    assert!(!s.over() && s.phase() == Phase::Running);
    let out = send(&mut s, conn(1), resign(1));
    assert!(s.over() && s.phase() == Phase::Over);
    let told = to(&out, conn(1));
    let ended = told.iter().any(|m| {
        matches!(m, ServerMessage::GameEvents { events, .. }
            if events.iter().any(|e| matches!(e, GameEvent::GameOver { .. })))
    });
    assert!(ended, "{told:?}");
    assert_eq!(
        told.last(),
        Some(&ServerMessage::Goodbye {
            reason: GoodbyeReason::HandedOver
        })
    );
    assert!(!s.seated());
}

#[test]
fn a_seat_away_beyond_the_grace_is_handed_over_and_one_back_in_time_keeps_it() {
    let (rules, setup) = duel();
    let mut s = hosted(rules, &humans(setup), 3, Some(10_000));
    let mut out = Vec::new();
    // Every seat held: nothing counts.
    assert_eq!(s.deadline(), None);
    s.elapse(1_000, &mut out);
    // Player 1's connection is gone: its stretch counts on the host's clock.
    s.disconnected(conn(1));
    assert_eq!(s.deadline(), Some(11_000));
    s.elapse(5_000, &mut out);
    assert_eq!(s.deadline(), Some(11_000));
    // Taken again within the grace: the seat kept, its stretch over (what it counted dropped).
    send(&mut s, AGAIN, join(1, Some("token-1")));
    assert_eq!(s.drain_entries().collect::<Vec<_>>(), [GameEntry::Back(P1)]);
    assert_eq!(s.deadline(), None);
    // Away again, beyond the grace: the host hands it over, told to player 0.
    s.elapse(6_000, &mut out);
    s.disconnected(AGAIN);
    assert_eq!(s.deadline(), Some(16_000));
    out.clear();
    s.elapse(15_999, &mut out);
    assert!(out.is_empty() && s.state().human(P1) == Some(true));
    s.elapse(16_000, &mut out);
    assert_eq!(s.state().human(P1), Some(false));
    assert!(heard(&out, P0).iter().any(handed));
    // The time counted, the seat's stretch, then the system's hand-over.
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(
        entries[..3],
        [
            GameEntry::Elapsed(14_000),
            GameEntry::Absent(P1, 10_000),
            GameEntry::Command(Actor::System, HAND_OVER),
        ]
    );
    assert_eq!(s.deadline(), None);
    assert_eq!(
        to(&send(&mut s, AGAIN, join(1, Some("token-1"))), AGAIN),
        [ServerMessage::Refused {
            reason: Refusal::HandedOver
        }]
    );
}

#[test]
fn a_stretch_counts_only_while_another_seat_is_held_and_a_restore_keeps_it() {
    let (rules, setup) = duel();
    let setup = humans(setup);
    let mut journal: Vec<GameEntry> = {
        let mut s =
            GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
        s.elapse(0, &mut Vec::new());
        send(&mut s, conn(0), join(0, None));
        send(&mut s, conn(1), join(1, None));
        s.drain_entries().collect()
    };
    let mut s = GameSession::reopen(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &journal,
    )
    .unwrap();
    s.hand_over_after(Some(10_000));
    s.elapse(0, &mut Vec::new());
    send(&mut s, conn(0), join(0, Some("token-0")));
    send(&mut s, conn(1), join(1, Some("token-1")));
    journal.extend(s.drain_entries());
    // Player 1 away 3 s, back, then away 6 s; the host's stop journals what counted.
    let mut out = Vec::new();
    s.disconnected(conn(1));
    s.elapse(3_000, &mut out);
    s.flush_time();
    send(&mut s, AGAIN, join(1, Some("token-1")));
    s.disconnected(AGAIN);
    s.elapse(9_000, &mut out);
    // No seat held: nothing counts, however long.
    s.disconnected(conn(0));
    assert_eq!(s.deadline(), None);
    s.elapse(100_000, &mut out);
    assert_eq!(s.state().human(P1), Some(true));
    s.flush_time();
    let stop: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(
        stop,
        [
            GameEntry::Elapsed(3_000),
            GameEntry::Absent(P1, 3_000),
            GameEntry::Back(P1),
            GameEntry::Elapsed(6_000),
            GameEntry::Absent(P1, 6_000),
        ]
    );
    journal.extend(stop);
    // Restored: nothing counts until a seat is held; then player 1's stretch goes on from 6 s.
    let mut r = GameSession::reopen(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &journal,
    )
    .unwrap();
    r.hand_over_after(Some(10_000));
    r.elapse(0, &mut Vec::new());
    assert_eq!(r.drain_entries().count(), 0);
    assert_eq!(r.deadline(), None);
    send(&mut r, conn(0), join(0, Some("token-0")));
    assert_eq!(r.deadline(), Some(4_000));
    r.elapse(4_000, &mut out);
    assert_eq!(r.state().human(P1), Some(false));
    // A crash between the stretch's end and its hand-over (E24 M8, v168): nobody there, nothing is
    // done for it; the first seat back has it done, told right after its snapshot.
    journal.push(GameEntry::Absent(P1, 4_000));
    let made = manifest(rules, MAP);
    let r = GameSession::reopen(rules, &setup, 3, made, OPTIONS, token, &journal);
    let mut r = r.unwrap();
    r.hand_over_after(Some(10_000));
    r.elapse(0, &mut out);
    r.elapse(900_000, &mut out);
    assert_eq!(r.state().human(P1), Some(true));
    let told = to(&send(&mut r, conn(0), join(0, Some("token-0"))), conn(0));
    assert_eq!(r.state().human(P1), Some(false));
    let hands = GameEntry::Command(Actor::System, HAND_OVER);
    assert_eq!(r.drain_entries().next(), Some(hands));
    let events = |m: &ServerMessage| matches!(m, ServerMessage::GameEvents { .. });
    let snapshot = |m: &ServerMessage| matches!(m, ServerMessage::GameSnapshot { .. });
    let at = |what: &dyn Fn(&ServerMessage) -> bool| told.iter().position(what).unwrap();
    assert!(at(&snapshot) < at(&events), "{told:?}");
    // In-process the host holds every seat: a seat's stretch is a divergence, as its taking.
    for entry in [GameEntry::Absent(P1, 1), GameEntry::Back(P1)] {
        let restored = GameSession::restore(
            rules,
            &setup,
            3,
            manifest(rules, MAP),
            OPTIONS,
            &[entry],
            &mut Vec::new(),
        );
        assert_eq!(restored.err(), Some(GameRestoreError::Diverged { at: 0 }));
    }
}

#[test]
fn a_handed_over_colours_battle_side_is_the_computers_asked_the_leave_question() {
    // Player 0's hero attacks player 1's at the replay's command 0.
    let (rules, setup, replay) = one("towns-visitor-s1");
    let mut s = hosted(&rules, &humans(setup), replay.seed, None);
    send(&mut s, conn(1), resign(1));
    s.drain_entries().for_each(drop);
    let (Actor::Player(P0), engine) = &replay.commands[0] else {
        panic!("player 0's command");
    };
    let attack = ClientMessage::GameCommand {
        seq: 2,
        command: command(engine),
    };
    send(&mut s, conn(0), attack);
    let battle = s.state().battle(P0).unwrap();
    assert_eq!(battle.owners(), [Some(P0), Some(P1)]);
    // Started after the hand-over: the computer's side is asked the leave question (GAM-BAT-015).
    assert_eq!(battle.state().leave_question(), [false, true]);
    // Player 0 plays its side; the host's computer plays player 1's whenever it is to act.
    let (mut stream, mut seq, mut played) = (11, 2, 0);
    let mut count = |s: &mut GameSession<'_>| {
        let entries = s.drain_entries();
        played += entries
            .filter(|e| {
                matches!(e, GameEntry::Command(Actor::System, h3_game::GameCommand::System(
                    SystemCommand::Battle { player, .. })) if *player == P1)
            })
            .count();
    };
    count(&mut s);
    while let Some(battle) = s.state().battle(P0) {
        assert_eq!(battle.state().side_to_act(), Some(BattleSide::Attacker));
        let mut legal = LegalCommands::new();
        h3_battle::legal_commands(
            battle.state(),
            rules.battle(),
            BattleSide::Attacker,
            &mut legal,
        );
        let chosen = pick(&mut stream, legal.iter().copied());
        seq += 1;
        let message = ClientMessage::GameCommand {
            seq,
            command: command(&h3_game::GameCommand::Battle(chosen)),
        };
        send(&mut s, conn(0), message);
        count(&mut s);
        assert!(seq < 2_000, "the battle did not end");
    }
    assert!(played > 0);
}

/// The golden game of a battle between players at a town, player 0's hero attacking player 1's,
/// both seats held, under `grace`; its entries drained.
fn attacked<'r>(rules: &'r GameRuleset, setup: &GameSetup, grace: Option<u64>) -> GameSession<'r> {
    let (_, _, replay) = one("towns-visitor-s1");
    let mut s = hosted(rules, &humans(setup.clone()), replay.seed, grace);
    let attack = ClientMessage::GameCommand {
        seq: 1,
        command: command(&replay.commands[0].1),
    };
    send(&mut s, conn(0), attack);
    let battle = s.state().battle(P0).unwrap();
    assert_eq!(battle.owners(), [Some(P0), Some(P1)]);
    s.drain_entries().for_each(drop);
    s
}

/// The system's retreat of player 1's side, as the engine's command.
const RETREAT: h3_game::GameCommand = h3_game::GameCommand::System(SystemCommand::Battle {
    player: P1,
    command: h3_battle::Command::Retreat,
});

/// Whether `message` tells its reader the battle over as the defender's retreat.
fn retreated(message: &ServerMessage) -> bool {
    let left = |event: &GameEvent| {
        matches!(
            event,
            GameEvent::BattleEnded {
                result: Outcome::Retreat {
                    side: Side::Defender
                },
                ..
            }
        )
    };
    matches!(message, ServerMessage::GameEvents { events, .. } if events.iter().any(left))
}

// E24 M8 T10 (MCL-Q152), the original's `network_player_left` 0x47A500.
// covers: GAM-END-010
#[test]
fn a_defender_who_resigns_in_its_battle_retreats_from_it() {
    let (rules, setup, _) = one("towns-visitor-s1");
    let mut s = attacked(&rules, &setup, None);
    let out = send(&mut s, conn(1), resign(1));
    let system =
        |command: &h3_game::GameCommand| GameEntry::Command(Actor::System, command.clone());
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(entries[..2], [system(&HAND_OVER), system(&RETREAT)]);
    // The town's attacker won; its turn goes on, the colour the computer's.
    assert!(s.state().battle(P0).is_none() && s.state().battle(P1).is_none());
    assert!(s.state().is_acting(P0));
    assert_eq!(s.state().human(P1), Some(false));
    // The attacker hears the hand-over, then the battle's end as the retreat.
    let told = to(&out, conn(0));
    let handed_at = told.iter().position(handed).unwrap();
    let ended_at = told.iter().position(retreated).unwrap();
    assert!(handed_at < ended_at);
    // The leaver heard both, its connection then closed.
    let told = to(&out, conn(1));
    assert!(told.iter().any(retreated));
    assert_eq!(
        told.last(),
        Some(&ServerMessage::Goodbye {
            reason: GoodbyeReason::HandedOver
        })
    );
}

// covers: GAM-END-010
#[test]
fn a_defender_away_its_grace_retreats_and_an_attacker_is_fought_on_for() {
    let (rules, setup, _) = one("towns-visitor-s1");
    let mut s = attacked(&rules, &setup, Some(10_000));
    s.disconnected(conn(1));
    s.elapse(10_000, &mut Vec::new());
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let system =
        |command: &h3_game::GameCommand| GameEntry::Command(Actor::System, command.clone());
    assert_eq!(entries[2..4], [system(&HAND_OVER), system(&RETREAT)]);
    assert!(s.state().battle(P0).is_none());
    // The attacker: its battle goes on, the computer its side's.
    let mut s = attacked(&rules, &setup, Some(10_000));
    s.disconnected(conn(0));
    s.elapse(10_000, &mut Vec::new());
    assert_eq!(s.state().human(P0), Some(false));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert!(!entries.contains(&system(&RETREAT)));
    let battle = s.state().battle(P1).expect("the battle goes on");
    assert_eq!(battle.state().side_to_act(), Some(BattleSide::Defender));
}

// covers: GAM-END-010
#[test]
fn a_journal_cut_before_the_retreat_takes_it_and_an_older_one_fights_on() {
    let (rules, setup, replay) = one("towns-visitor-s1");
    let setup = humans(setup);
    let attack = GameEntry::Numbered(P0, 1, replay.commands[0].1.clone());
    let hand_over = GameEntry::Command(Actor::System, HAND_OVER);
    let begun = [
        GameEntry::Taken(P0),
        GameEntry::Taken(P1),
        GameEntry::Started,
    ];
    let mut journal: Vec<GameEntry> = begun.into_iter().chain([attack, hand_over]).collect();
    let reopen = |journal: &[GameEntry]| {
        let manifest = manifest(&rules, MAP);
        let mut s = GameSession::reopen(
            &rules,
            &setup,
            replay.seed,
            manifest,
            OPTIONS,
            token,
            journal,
        )
        .unwrap();
        s.computer(Box::new(Striker(7)), 0, Variant::Faithful, &mut Vec::new());
        s.drain_entries().collect::<Vec<_>>()
    };
    // A crash between the two: the retreat first.
    let system =
        |command: &h3_game::GameCommand| GameEntry::Command(Actor::System, command.clone());
    assert_eq!(reopen(&journal)[..1], [system(&RETREAT)]);
    // A game of before E24 M8 T10: the computer took the side up, and goes on with it.
    let defend = h3_game::GameCommand::System(SystemCommand::Battle {
        player: P1,
        command: h3_battle::Command::Defend,
    });
    journal.push(GameEntry::Command(Actor::System, defend));
    let entries = reopen(&journal);
    assert!(!entries.contains(&system(&RETREAT)), "{entries:?}");
}

#[test]
fn an_owner_away_its_grace_while_its_level_up_holds_the_game_is_handed_over() {
    // Player 0's hero levels up after its battle at command 1; no level-up limit (M7's review):
    // only the grace ends the hold of an owner gone, its hand-over, then the default answer.
    let (rules, setup, replay) = one("rewards-stone-guard-s1");
    let mut s = hosted(&rules, &humans(setup), replay.seed, Some(10_000));
    for (seq, (actor, engine)) in replay.commands[..=1].iter().enumerate() {
        let Actor::Player(player) = *actor else {
            panic!("command {seq} is the system actor's");
        };
        let message = ClientMessage::GameCommand {
            seq: u32::try_from(seq).unwrap(),
            command: command(engine),
        };
        send(&mut s, conn(player.raw()), message);
    }
    assert_eq!(s.state().waiting_for(), Some(P0));
    s.drain_entries().for_each(drop);
    s.disconnected(conn(0));
    assert_eq!(s.deadline(), Some(10_000));
    let mut out = Vec::new();
    s.elapse(9_999, &mut out);
    assert_eq!(s.state().waiting_for(), Some(P0));
    s.elapse(10_000, &mut out);
    assert_eq!(s.state().human(P0), Some(false));
    assert_eq!(s.state().waiting_for(), None);
    let system = |command| GameEntry::Command(Actor::System, h3_game::GameCommand::System(command));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert_eq!(
        entries[..3],
        [
            GameEntry::Elapsed(10_000),
            GameEntry::Absent(P0, 10_000),
            system(SystemCommand::HandOver { player: P0 }),
        ]
    );
    // The colour's computer player answers it (E31 T5d1), as the colour's player.
    assert!(
        matches!(
            &entries[3],
            GameEntry::Command(Actor::Player(P0), h3_game::GameCommand::Answer(_))
        ),
        "{entries:?}"
    );
}

/// Player 0's level-up as a defender that won in player 1's turn, which it holds: a golden game
/// up to there, its seats held again.
fn held_in_its_turn<'r>(
    (rules, setup, replay): (&'r GameRuleset, &GameSetup, &Replay),
    grace: Option<u64>,
) -> GameSession<'r> {
    let begun = [
        GameEntry::Taken(P0),
        GameEntry::Taken(P1),
        GameEntry::Started,
    ];
    let commands = replay.commands[..=397].iter();
    let commands = commands.map(|(actor, command)| GameEntry::Command(*actor, command.clone()));
    let journal: Vec<GameEntry> = begun.into_iter().chain(commands).collect();
    let of = (setup, replay.seed, manifest(rules, MAP));
    let s = GameSession::reopen(rules, of.0, of.1, of.2, OPTIONS, token, &journal);
    let mut s = s.unwrap();
    s.hand_over_after(grace);
    s.elapse(0, &mut Vec::new());
    for player in [P0, P1] {
        let back = join(player.raw(), Some(&token(player)));
        send(&mut s, conn(player.raw()), back);
    }
    s.computer(Box::new(Striker(7)), 0, Variant::Faithful, &mut Vec::new());
    s.drain_entries().for_each(drop);
    let state = s.state();
    assert_eq!((state.waiting_for(), state.is_acting(P1)), (Some(P0), true));
    s
}

/// Player 0 answers its two levels in `s`, each with the skill the computer would not take, then
/// player 1's turn goes on, the computer's.
fn chooses(s: &mut GameSession<'_>, rules: &GameRuleset) {
    let first = h3_game::Answer::LevelUp(h3_game::SkillOffer::First);
    for seq in 900..902 {
        let view = s.state().level_up(P0).unwrap();
        let (offer, skill) = if h3_game::default_answer(s.state(), rules, P0) == Some(first) {
            (SkillOffer::Second, view.offers[1])
        } else {
            (SkillOffer::First, view.offers[0])
        };
        let answer = Answer::LevelUp { offer };
        let command = GameCommand::Answer { answer };
        let told = to(
            &send(s, conn(0), ClientMessage::GameCommand { seq, command }),
            conn(0),
        );
        let gained = |event: &GameEvent| matches!(event, GameEvent::LevelGained { skill: s, .. } if *s == Some(skill.raw()));
        let learned = told.iter().any(|message| {
            matches!(message, ServerMessage::GameEvents { events, .. } if events.iter().any(gained))
        });
        assert!(learned, "{told:?}");
    }
    assert_eq!(s.state().waiting_for(), None);
    let played = |entry: &GameEntry| matches!(entry, GameEntry::Command(Actor::Player(P1), _));
    assert!(s.drain_entries().any(|entry| played(&entry)));
}

// The user's rule (2026-12-23, 2026-12-29): a player always gets the choice that is its own.
// covers: GAM-END-008, GAM-DEC-002
#[test]
fn a_seat_that_leaves_under_anothers_level_up_leaves_it_its_choice() {
    let (rules, setup, replay) = one("towns-s1702-d21");
    let of = (&rules, &humans(setup), &replay);
    let hand_over = GameEntry::Command(Actor::System, HAND_OVER);
    let told_level = |told: &[ServerMessage]| {
        told.iter().any(|message| {
            matches!(message, ServerMessage::GameEvents { events, .. }
                if events.iter().any(|e| matches!(e, GameEvent::LevelGained { .. })))
        })
    };
    // Player 1 leaves for good in its own turn, which player 0's level-up holds: at once.
    let mut s = held_in_its_turn(of, None);
    let out = send(&mut s, conn(1), resign(7));
    let told = to(&out, conn(1));
    let accepted = |m: &ServerMessage| matches!(m, ServerMessage::GameAccepted { seq: 7, .. });
    assert!(told.iter().any(accepted) && !told_level(&told), "{told:?}");
    assert!(to(&out, conn(0)).iter().any(handed) && !s.holds(conn(1)));
    assert_eq!(s.drain_entries().collect::<Vec<_>>(), [hand_over.clone()]);
    assert_eq!(s.state().waiting_for(), Some(P0));
    chooses(&mut s, &rules);
    // Its grace runs out: the same, at its end.
    let mut s = held_in_its_turn(of, Some(10_000));
    s.disconnected(conn(1));
    let mut out = Vec::new();
    s.elapse(9_999, &mut out);
    assert_eq!(s.state().human(P1), Some(true));
    s.elapse(10_000, &mut out);
    assert!(heard(&out, P0).iter().any(handed) && !told_level(&heard(&out, P1)));
    assert_eq!(s.state().waiting_for(), Some(P0));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let commands = |entry: &&GameEntry| matches!(entry, GameEntry::Command(..));
    assert_eq!(
        entries.iter().filter(commands).collect::<Vec<_>>(),
        [&hand_over]
    );
    chooses(&mut s, &rules);
}
