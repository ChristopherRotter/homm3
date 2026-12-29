//! A whole game that goes on from a save (E24 M8, the second look, v168;
//! `docs/epics/E24-design-m8.md` §8.63): the saved game's commands re-run, then made its new
//! players': whoever held a colour, every seat is free and the game waits for its humans; a colour
//! nobody took is the computer's and a computer's can be taken, never leaving the game without a
//! human between; who had lost stays out; a level-up open then is its player's to answer still;
//! every timer from its start; its journal an ordinary one.

use std::boxed::Box;
use std::vec;
use std::vec::Vec;

use h3_contracts::{HeroId, PlayerId};
use h3_game::computer::Variant;
use h3_game::{Actor, GameCommandError, GameRuleset, GameSetup, SystemCommand};
use proptest::prelude::*;

use super::game_clock::Striker;
use super::game_fold::one;
use super::game_presence::{conn, doomed, hosted, three};
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::map::game::{command, manifest};
use crate::session::ConnId;
use crate::session::game::{Allowance, Clock, GameEntry, GameOptions, GameSession};
use crate::wire::game::{
    Answer, Decision, GameCommand as WireCommand, GameReject, LevelUp, SkillOffer,
};
use crate::wire::{ClientMessage, Phase, Refusal, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);
const P2: PlayerId = PlayerId::new(2);

/// A minute a turn, waiting for its player's word, and 30 s a side in a battle between players.
const TIMED: GameOptions = GameOptions {
    checkpoint_every: 2,
    clock: Clock {
        turn_ms: Some(60_000),
        begin_ms: Some(5_000),
        screen_ms: None,
        level_up_ms: Some(20_000),
        battle: Some(Allowance {
            base_ms: 30_000,
            increment_ms: 5_000,
        }),
    },
    ..OPTIONS
};

/// What a loaded game takes of a journal's `entries`, as its host does: the commands, the hashes and
/// the memories.
fn carried(entries: &[GameEntry]) -> Vec<GameEntry> {
    let carries = |entry: &&GameEntry| {
        matches!(
            entry,
            GameEntry::Command(..)
                | GameEntry::Numbered(..)
                | GameEntry::Checkpoint(_)
                | GameEntry::Memory(..)
        )
    };
    entries.iter().filter(carries).cloned().collect()
}

/// The game `entries` hold up to there, hosted as another's save under `options`: its lines re-run,
/// no player's yet.
fn from_save<'r>(
    (rules, setup, seed): (&'r GameRuleset, &GameSetup, u64),
    options: GameOptions,
    entries: &[GameEntry],
) -> GameSession<'r> {
    let manifest = manifest(rules, MAP);
    let s = GameSession::new(rules, setup, seed, manifest, options, |p| {
        token(p).to_uppercase()
    });
    s.unwrap().reopened(&carried(entries)).unwrap()
}

/// The system's commands among `entries`, in order.
fn given(entries: &[GameEntry]) -> Vec<SystemCommand> {
    let given = |entry: &GameEntry| match entry {
        GameEntry::Command(Actor::System, h3_game::GameCommand::System(command)) => Some(*command),
        _ => None,
    };
    entries.iter().filter_map(given).collect()
}

/// Connection `who` takes `player`'s seat.
fn sits(s: &mut GameSession<'_>, who: ConnId, player: u8) -> Vec<ServerMessage> {
    to(&send(s, who, join(player, None)), who)
}

/// Whether `told` holds a turn.
fn turns(told: &[ServerMessage]) -> bool {
    told.iter()
        .any(|m| matches!(m, ServerMessage::GameTurn { .. }))
}

#[test]
fn a_loaded_game_waits_for_its_humans_and_goes_on_where_it_was_saved() {
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), TIMED, Some(9_000), &[0, 1]);
    s.elapse(7_000, &mut Vec::new());
    let first = s.state().turn_group()[0];
    let other = PlayerId::new(1 - first.raw());
    send(&mut s, conn(first.raw()), end_turn(4));
    // Time counted, a seat away: none of it is the save's.
    s.elapse(29_000, &mut Vec::new());
    s.disconnected(conn(first.raw()));
    s.elapse(33_000, &mut Vec::new());
    s.flush_time();
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let hash = s.state().state_hash();
    let saved = from_save((rules, &setup, 1), TIMED, &journal);
    assert_eq!(saved.state().state_hash(), hash);
    let mut n = saved.loaded(&[P0, P1]).unwrap();
    assert_eq!(
        n.state().state_hash(),
        hash,
        "the same humans: the same game"
    );
    // Every seat free, whoever held it: nothing runs until both are held.
    assert_eq!((n.phase(), n.open_seats()), (Phase::Waiting, vec![0, 1]));
    n.elapse(0, &mut Vec::new());
    n.elapse(90_000, &mut Vec::new());
    assert_eq!(n.deadline(), None);
    let made: Vec<GameEntry> = n.drain_entries().collect();
    assert_eq!(made, [GameEntry::Loaded]);
    // The old seat's token opens nothing here.
    let out = send(&mut n, conn(0), join(0, Some(&token(P0))));
    let reason = Refusal::BadToken;
    assert_eq!(to(&out, conn(0)), [ServerMessage::Refused { reason }]);
    // The first to sit hosts it; nobody acts before the last is there.
    let seated = sits(&mut n, conn(5), other.raw());
    assert!(
        matches!(&seated[0], ServerMessage::GameJoined { last: None, .. }),
        "{seated:?}"
    );
    assert!(!turns(&seated));
    let out = send(&mut n, conn(5), end_turn(1));
    let not_started = |m: &ServerMessage| {
        matches!(
            m,
            ServerMessage::GameRejected {
                code: GameReject::NotStarted {},
                ..
            }
        )
    };
    assert!(to(&out, conn(5)).iter().any(not_started));
    let out = send(&mut n, conn(6), join(first.raw(), None));
    assert_eq!(n.phase(), Phase::Running);
    // No first day's events again; the player in turn is the save's, its time whole.
    let told = to(&out, conn(5));
    assert!(turns(&told) && !turns(&to(&out, conn(6))));
    let day1 = |m: &ServerMessage| matches!(m, ServerMessage::GameStartEvents { .. });
    assert!(!told.iter().chain(&to(&out, conn(6))).any(day1));
    assert_eq!(n.deadline(), Some(90_000 + 5_000));
    let clock = |m: &ServerMessage| match m {
        ServerMessage::GameClock { clock, .. } => Some((clock.turn?.left_ms, clock.begins)),
        _ => None,
    };
    let clocks: Vec<_> = seated.iter().chain(&told).filter_map(clock).collect();
    assert_eq!(clocks, [(60_000, true)]);
    // Its numbers begin again.
    let out = send(&mut n, conn(5), end_turn(1));
    let accepted = |m: &ServerMessage| matches!(m, ServerMessage::GameAccepted { seq: 1, .. });
    assert!(to(&out, conn(5)).iter().any(accepted));
    // Its journal is an ordinary one: reopened, the same game with its own seats taken.
    let mut whole = carried(&journal);
    whole.extend(made);
    whole.extend(n.drain_entries());
    let taken = whole.iter().filter(|e| matches!(e, GameEntry::Taken(_)));
    assert_eq!(taken.count(), 2);
    let again = GameSession::new(rules, &setup, 1, manifest(rules, MAP), TIMED, token);
    let again = again.unwrap().reopened(&whole).unwrap();
    assert_eq!(again.state().state_hash(), n.state().state_hash());
    assert_eq!(
        (again.phase(), again.open_seats()),
        (Phase::Running, vec![])
    );
}

#[test]
fn a_game_hosted_again_tells_the_last_round_into_its_records() {
    // E24 L8 (the review's R-l8-1): a server's restarted game, and one going on from a save, keep
    // for each player what the others did since its last turn, as the original's save keeps its turn
    // records; the game the same as re-run without a word.
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), OPTIONS, None, &[0, 1]);
    let new = || {
        let s = GameSession::new(rules, &setup, 1, manifest(rules, MAP), OPTIONS, token);
        s.unwrap()
    };
    let lines = |s: &GameSession<'_>, player| {
        let record = s.record(player).unwrap();
        let ends = record.matches("TurnEnded").count();
        let first = record.lines().nth(1).map(|l| l.contains("GameSnapshot"));
        (first, ends)
    };
    // Never started, or its first turn running: the game as it stands.
    let mut journal: Vec<GameEntry> = s.drain_entries().collect();
    let waiting = new().reopened_told(&journal[..1]).unwrap();
    assert_eq!(
        (waiting.phase(), lines(&waiting, P0)),
        (Phase::Waiting, (None, 0))
    );
    let begun = new().reopened_told(&journal).unwrap();
    assert_eq!(
        (begun.phase(), lines(&begun, P1)),
        (Phase::Running, (Some(true), 0))
    );
    for (n, seq) in [(0, 1), (1, 1), (0, 2), (1, 2), (0, 3)] {
        send(&mut s, conn(n), end_turn(seq));
        journal.extend(s.drain_entries());
        for entries in [journal.clone(), carried(&journal)] {
            let silent = new().reopened(&entries).unwrap();
            let told = new().reopened_told(&entries).unwrap();
            let hash = s.state().state_hash();
            assert_eq!([&silent, &told].map(|s| s.state().state_hash()), [hash; 2]);
            assert_eq!(told.open_seats(), silent.open_seats());
            // Both players' last turns' ends, the first turn's one alone.
            let ends = if (n, seq) == (0, 1) { 1 } else { 2 };
            for player in [P0, P1] {
                assert_eq!(lines(&told, player), (Some(true), ends), "{n} {seq}");
                assert_eq!(lines(&silent, player).1, 0);
            }
        }
    }
    // The commands a host gave for its players are told alike.
    let given = |entry| match entry {
        GameEntry::Numbered(player, _, command) => {
            GameEntry::Command(Actor::Player(player), command)
        }
        other => other,
    };
    let mut hosts: Vec<GameEntry> = carried(&journal).into_iter().map(given).collect();
    let told = new().reopened_told(&hosts).unwrap();
    assert_eq!(told.state().state_hash(), s.state().state_hash());
    assert_eq!(lines(&told, P0), (Some(true), 2));
    // So is a turn the system ended, blue's; another command ends none.
    let system = h3_game::GameCommand::System(SystemCommand::EndTurn { player: P1 });
    let setting = h3_game::GameCommand::QuickCombat { on: true };
    hosts.push(GameEntry::Command(Actor::System, system));
    hosts.push(GameEntry::Command(Actor::Player(P0), setting));
    let told = new().reopened_told(&hosts).unwrap();
    let silent = new().reopened(&hosts).unwrap();
    assert_eq!(told.state().state_hash(), silent.state().state_hash());
    assert!(told.state().is_acting(P0));
    assert_eq!(lines(&told, P0), (Some(true), 2));
    // A command the game refuses, red's again in blue's turn: no game, as without a word.
    let refused = GameEntry::Numbered(P0, 4, h3_game::GameCommand::EndTurn);
    let entries: Vec<GameEntry> = journal.into_iter().chain([refused]).collect();
    assert!(new().reopened(&entries).is_err());
    assert!(new().reopened_told(&entries).is_err());
}

#[test]
fn a_colour_nobody_took_is_the_computers_and_a_computers_can_be_taken() {
    let (rules, setup) = duel();
    let mut s = hosted((rules, &setup), OPTIONS, None, &[0, 1]);
    send(&mut s, conn(1), ClientMessage::Resign { seq: 1 });
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let load = |humans: &[PlayerId]| {
        let mut n = from_save((rules, &setup, 1), OPTIONS, &journal)
            .loaded(humans)
            .unwrap();
        let given = given(&n.drain_entries().collect::<Vec<_>>());
        (n, given)
    };
    // As it was: red's alone.
    let (n, none) = load(&[P0]);
    assert_eq!((n.open_seats(), none), (vec![0], vec![]));
    // The computer's blue taken: over first, then red given, or the last human's hand-over would end
    // the game.
    let (mut n, both) = load(&[P1]);
    let (takes, gives) = (
        SystemCommand::TakeOver { player: P1 },
        SystemCommand::HandOver { player: P0 },
    );
    assert_eq!(both, [takes, gives]);
    assert!(!n.over());
    assert_eq!(n.open_seats(), [1]);
    assert!(sits(&mut n, conn(3), 0).iter().any(|m| {
        let reason = Refusal::HandedOver;
        *m == ServerMessage::Refused { reason } || matches!(m, ServerMessage::Refused { .. })
    }));
    assert!(matches!(
        sits(&mut n, conn(3), 1)[0],
        ServerMessage::GameJoined { player: 1, .. }
    ));
    assert_eq!(n.phase(), Phase::Running);
    // A colour the game does not have.
    let stranger = PlayerId::new(7);
    let refused = from_save((rules, &setup, 1), OPTIONS, &journal).loaded(&[P0, stranger]);
    let unknown = GameCommandError::UnknownPlayer(stranger);
    assert_eq!(refused.err(), Some(unknown));
}

#[test]
fn who_had_lost_stays_out_of_a_loaded_game() {
    let (rules, setup, _) = doomed();
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1, 2]);
    send(&mut s, conn(0), end_turn(1));
    assert!(s.state().defeated(P2).is_some());
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let of = (&rules, &setup, 1);
    let mut n = from_save(of, OPTIONS, &journal).loaded(&[P0, P1]).unwrap();
    // Its seat is nobody's to take, and not waited for.
    assert_eq!(n.open_seats(), [0, 1]);
    let told = sits(&mut n, conn(4), 2);
    assert!(
        matches!(told[..], [ServerMessage::Refused { .. }]),
        "{told:?}"
    );
    sits(&mut n, conn(0), 0);
    sits(&mut n, conn(1), 1);
    assert_eq!(n.phase(), Phase::Running);
    let told = sits(&mut n, conn(4), 2);
    assert!(
        matches!(told[..], [ServerMessage::Refused { .. }]),
        "{told:?}"
    );
    let lost = from_save(of, OPTIONS, &journal).loaded(&[P0, P2]);
    assert_eq!(lost.err(), Some(GameCommandError::Defeated(P2)));
}

/// Player 0's level-up after its battle, open in its own turn, as a save's lines.
fn saved_in_a_level_up() -> (GameRuleset, GameSetup, u64, Vec<GameEntry>) {
    let (rules, setup, replay) = one("rewards-stone-guard-s1");
    let commands = replay.commands[..=1].iter();
    let journal = commands.map(|(actor, command)| GameEntry::Command(*actor, command.clone()));
    (rules, setup, replay.seed, journal.collect())
}

/// The level-up `told` shows its reader as its open decision.
fn asked(told: &[ServerMessage]) -> Option<LevelUp> {
    told.iter().find_map(|message| match message {
        ServerMessage::GameSnapshot { observation, .. } => match observation.decision {
            Some(Decision::LevelUp { level_up }) => Some(level_up),
            _ => None,
        },
        _ => None,
    })
}

/// The level of `hero`'s skill `skill` in `s`, by its handle.
fn skilled(s: &GameSession<'_>, hero: u16, skill: u16) -> u8 {
    let hero = s.state().hero(HeroId::new(hero)).unwrap();
    let known = hero.skills.iter().find(|(id, _)| id.raw() == skill);
    known.map_or(0, |(_, level)| *level)
}

// The user's rule (2026-12-23, 2026-12-29): a player always gets the choice that is its own.
// covers: GAM-DEC-002, GAM-END-008, GAM-END-009
#[test]
fn a_level_up_open_in_a_save_is_its_players_whoever_changes_hands() {
    let (rules, setup, seed, journal) = saved_in_a_level_up();
    let of = (&rules, &setup, seed);
    let gives = |player| SystemCommand::HandOver { player };
    let takes = |player| SystemCommand::TakeOver { player };
    // (The lines above hold no checkpoint.)
    let options = GameOptions {
        checkpoint_every: 0,
        ..TIMED
    };
    let given_up = GameEntry::Command(Actor::System, h3_game::GameCommand::System(gives(P1)));
    let computers: Vec<GameEntry> = [given_up].into_iter().chain(journal.clone()).collect();
    // Nobody changes hands; the other player's colour is the computer's now; a computer's is a
    // player's: the level-up stays open.
    let cases: [(&[GameEntry], &[PlayerId], &[SystemCommand]); 3] = [
        (&journal, &[P0, P1], &[]),
        (&journal, &[P0], &[gives(P1)]),
        (&computers, &[P0, P1], &[takes(P1)]),
    ];
    for (entries, humans, handed) in cases {
        let saved = from_save(of, options, entries);
        let open = saved.state().level_up(P0);
        assert!(open.is_some());
        let mut n = saved.loaded(humans).unwrap();
        let computer = Box::new(Striker(7));
        n.computer(computer, 0, Variant::Faithful, &mut Vec::new());
        n.elapse(0, &mut Vec::new());
        let mut made: Vec<GameEntry> = n.drain_entries().collect();
        assert_eq!(given(&made), handed);
        assert_eq!(n.state().level_up(P0), open);
        // Back in its seat its player is asked, for its whole time.
        let told = sits(&mut n, conn(0), 0);
        let level_up = asked(&told).expect("not asked");
        for player in &humans[1..] {
            assert_eq!(asked(&sits(&mut n, conn(player.raw()), player.raw())), None);
        }
        assert_eq!(n.phase(), Phase::Running);
        n.elapse(19_999, &mut Vec::new());
        assert_eq!(n.state().waiting_for(), Some(P0));
        // A restart asks it still.
        made.extend(n.drain_entries());
        let mut whole = carried(entries);
        whole.extend(made);
        let again = GameSession::new(&rules, &setup, seed, manifest(&rules, MAP), options, token);
        let again = again.unwrap().reopened(&whole).unwrap();
        assert_eq!(again.state().state_hash(), n.state().state_hash());
        assert_eq!(again.state().level_up(P0), open);
        // It chooses the second skill, which the computer would not have, and has it.
        let second = SkillOffer::Second;
        assert_ne!(
            h3_game::default_answer(n.state(), &rules, P0),
            Some(h3_game::Answer::LevelUp(h3_game::SkillOffer::Second))
        );
        let [_, skill] = level_up.offers;
        assert_eq!(skilled(&n, level_up.hero, skill), level_up.levels[1] - 1);
        let answer = ClientMessage::GameCommand {
            seq: 1,
            command: WireCommand::Answer {
                answer: Answer::LevelUp { offer: second },
            },
        };
        let told = to(&send(&mut n, conn(0), answer), conn(0));
        let accepted = |m: &ServerMessage| matches!(m, ServerMessage::GameAccepted { seq: 1, .. });
        assert!(told.iter().any(accepted), "{told:?}");
        assert_eq!(skilled(&n, level_up.hero, skill), level_up.levels[1]);
        assert_eq!(n.state().waiting_for(), None);
    }
}

#[test]
fn a_level_up_whose_own_player_is_missing_is_the_computers() {
    let (rules, setup, seed, journal) = saved_in_a_level_up();
    let mut n = from_save((&rules, &setup, seed), OPTIONS, &journal)
        .loaded(&[P1])
        .unwrap();
    let computer = Box::new(Striker(7));
    n.computer(computer, 0, Variant::Faithful, &mut Vec::new());
    assert_eq!(n.state().waiting_for(), Some(P0));
    let gives = SystemCommand::HandOver { player: P0 };
    assert_eq!(given(&n.drain_entries().collect::<Vec<_>>()), [gives]);
    // Answered as the game starts, and the other player is told no choice of it.
    let told = sits(&mut n, conn(1), 1);
    assert_eq!((asked(&told), n.state().waiting_for()), (None, None));
    let answered = |entry: &GameEntry| {
        matches!(
            entry,
            GameEntry::Command(Actor::Player(P0), h3_game::GameCommand::Answer(_))
        )
    };
    assert!(n.drain_entries().any(|entry| answered(&entry)));
}

/// A game loaded before 2026-12-29 answered the level-up by its default before the other colour
/// changed hands: its journal re-runs to what it played.
#[test]
fn a_loaded_games_journal_of_before_keeps_the_default_it_took() {
    let (rules, setup, seed, mut journal) = saved_in_a_level_up();
    let saved = from_save((&rules, &setup, seed), OPTIONS, &journal);
    let level_up = saved.state().level_up(P0).unwrap();
    let default = h3_game::default_answer(saved.state(), &rules, P0);
    let first = h3_game::Answer::LevelUp(h3_game::SkillOffer::First);
    assert_eq!(default, Some(first));
    for command in [
        SystemCommand::Answer { player: P0 },
        SystemCommand::HandOver { player: P1 },
    ] {
        let command = h3_game::GameCommand::System(command);
        journal.push(GameEntry::Command(Actor::System, command));
    }
    journal.push(GameEntry::Loaded);
    let n = GameSession::new(&rules, &setup, seed, manifest(&rules, MAP), OPTIONS, token);
    let n = n.unwrap().reopened(&journal).unwrap();
    assert_eq!((n.state().waiting_for(), n.open_seats()), (None, vec![0]));
    let [first, _] = level_up.offers.map(|skill| skill.raw());
    let hero = level_up.hero.raw();
    assert_eq!(skilled(&n, hero, first), level_up.levels[0]);
}

#[test]
fn a_game_nobody_is_in_ends_its_open_level_up_answered_before() {
    let (rules, setup, seed, journal) = saved_in_a_level_up();
    let saved = from_save((&rules, &setup, seed), OPTIONS, &journal);
    let mut n = saved.loaded(&[P0, P1]).unwrap();
    for player in 0..2 {
        sits(&mut n, conn(player), player);
    }
    for player in 0..2 {
        n.disconnected(conn(player));
    }
    n.drain_entries().for_each(drop);
    // No save to go on from: over (v168).
    n.forsaken(&mut Vec::new());
    assert!(n.over());
    let entries: Vec<GameEntry> = n.drain_entries().collect();
    let gives = |player| SystemCommand::HandOver { player };
    let answer = SystemCommand::Answer { player: P0 };
    assert_eq!(given(&entries), [answer, gives(P0), gives(P1)]);
    // An ended game is loaded by nobody.
    let over = n.loaded(&[P0]);
    assert_eq!(over.err(), Some(GameCommandError::GameOver));
}

#[test]
fn a_game_saved_in_a_battle_goes_on_in_it() {
    let (rules, setup, replay) = three();
    let mut s = hosted((&rules, &setup), TIMED, None, &[0, 1, 2]);
    let attack = ClientMessage::GameCommand {
        seq: 1,
        command: command(&replay.commands[0].1),
    };
    send(&mut s, conn(0), attack);
    s.elapse(11_000, &mut Vec::new());
    s.flush_time();
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    let of = (&rules, &setup, 1);
    // All three again: the battle open, each side's clock whole.
    let mut n = from_save(of, TIMED, &journal)
        .loaded(&[P0, P1, P2])
        .unwrap();
    for player in 0..3 {
        sits(&mut n, conn(player), player);
    }
    n.elapse(0, &mut Vec::new());
    assert!(n.state().battle(P0).is_some());
    assert_eq!(n.deadline(), Some(15_000), "journaled every 15 s");
    // The defender's player missing: its side is the computer's, which fights on; it does not
    // retreat, as one who leaves in the battle does.
    let mut n = from_save(of, TIMED, &journal).loaded(&[P0, P2]).unwrap();
    for player in [0, 2] {
        sits(&mut n, conn(player), player);
    }
    n.elapse(0, &mut Vec::new());
    let entries: Vec<GameEntry> = n.drain_entries().collect();
    let retreat = SystemCommand::Battle {
        player: P1,
        command: h3_battle::Command::Retreat,
    };
    assert!(!given(&entries).contains(&retreat), "{entries:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Wherever a golden game was saved and whoever comes back to it: the game loads for them or is
    /// refused, never over, its humans exactly they who had not lost, and its journal reopens to the
    /// same state.
    #[test]
    fn a_golden_game_loads_wherever_it_was_saved(at in 0usize..480, who in 1u8..4) {
        let (rules, setup, replay) = one("towns-s1702-d21");
        let commands = replay.commands[..at.min(replay.commands.len())].iter();
        let journal: Vec<GameEntry> = commands
            .map(|(actor, command)| GameEntry::Command(*actor, command.clone()))
            .collect();
        let humans: Vec<PlayerId> = [P0, P1]
            .into_iter()
            .filter(|p| who & (1 << p.raw()) != 0)
            .collect();
        let manifest = || manifest(&rules, MAP);
        let options = GameOptions { checkpoint_every: 0, ..OPTIONS };
        let new = || GameSession::new(&rules, &setup, replay.seed, manifest(), options, token);
        let s = new().unwrap().reopened(&journal).unwrap();
        let lost = |p: &PlayerId| s.state().defeated(*p).is_some();
        if s.over() || humans.iter().any(lost) {
            prop_assert!(s.loaded(&humans).is_err());
            return Ok(());
        }
        let mut n = s.loaded(&humans).unwrap();
        prop_assert!(!n.over());
        for player in [P0, P1] {
            prop_assert_eq!(n.state().human(player), Some(humans.contains(&player)));
        }
        let open: Vec<u8> = humans.iter().map(|p| p.raw()).collect();
        prop_assert_eq!(n.open_seats(), open);
        let mut whole = journal;
        whole.extend(n.drain_entries());
        let again = new().unwrap().reopened(&whole).unwrap();
        prop_assert_eq!(again.state().state_hash(), n.state().state_hash());
        prop_assert_eq!(again.phase(), Phase::Waiting);
    }
}
