//! Every timer waits for its player's screen (E24 M8, v170; the user, 2026-12-29;
//! `docs/epics/E24-design-m8.md` §8.68): a side's chess clock in a battle between players until its
//! player's screen has begun it, a level-up's time until its dialog opened, the turn's timer again
//! after such a battle and while an ally it asked in a trade has no exchange screen. Each at the
//! seat's `ScreenBegun` (`TurnBegun` for the turn's), whose name must be the open one's, at its
//! first accepted command, or after 15 s; those of a turn's meetings together at most 15 s. Each is
//! journaled, so that a restore keeps it.

use std::boxed::Box;
use std::vec::Vec;

use h3_battle::BattleSide;
use h3_contracts::PlayerId;
use h3_game::computer::Variant;
use h3_game::{Actor, GameRuleset, GameSetup, legal_commands};
use h3_sim::adventure::replay::Replay;

use super::game_clock::{Striker, pick};
use super::game_fold::one;
use super::game_seats::{MAP, join, send, token};
use super::game_trade::{self, BLUE, PASS, RED};
use crate::codec;
use crate::map::game::{command, manifest};
use crate::session::ConnId;
use crate::session::game::{
    Allowance, Began, Clock, CommandBounds, GameEntry, GameOptions, GameOutbound, GameRestoreError,
    GameSession, Spectators,
};
use crate::wire::game::{Answer, BegunScreen, Duel, GameClock, GameCommand, GameReject, Timer};
use crate::wire::{ClientMessage, ServerMessage};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

/// A minute a turn, 20 s a level-up, 30 s and 5 s a command in a battle between players; each but
/// the turn's start waits 15 s for its screen.
const OPTIONS: GameOptions = GameOptions {
    game: 9,
    checkpoint_every: 0,
    record_bytes: usize::MAX,
    clock: Clock {
        turn_ms: Some(60_000),
        begin_ms: None,
        screen_ms: Some(Clock::BEGIN_MS),
        level_up_ms: Some(20_000),
        battle: Some(Allowance {
            base_ms: 30_000,
            increment_ms: 5_000,
        }),
    },
    commands: CommandBounds::NONE,
    spectators: Spectators::NONE,
};

const fn conn(player: PlayerId) -> ConnId {
    ConnId(300 + player.raw() as u64)
}

const fn timer(left_ms: u32, running: bool) -> Timer {
    Timer { left_ms, running }
}

/// The game of the replay `name` hosted for connections, both seats taken, its computer a
/// [`Striker`], the clock read first at 0.
fn hosted<'r>(rules: &'r GameRuleset, setup: &GameSetup, replay: &Replay) -> GameSession<'r> {
    let manifest = manifest(rules, MAP);
    let mut s = GameSession::new(rules, setup, replay.seed, manifest, OPTIONS, token).unwrap();
    for player in [P0, P1] {
        send(&mut s, conn(player), join(player.raw(), None));
    }
    assert!(s.started());
    let mut out = Vec::new();
    s.computer(Box::new(Striker(7)), 0, Variant::Faithful, &mut out);
    s.elapse(0, &mut Vec::new());
    s.drain_entries().for_each(drop);
    s
}

/// The session of `entries` reopened, `P0`'s seat taken again, its clock read first at 0.
fn reopened<'r>(
    (rules, setup, replay): (&'r GameRuleset, &GameSetup, &Replay),
    entries: &[GameEntry],
) -> Result<GameSession<'r>, GameRestoreError> {
    let manifest = manifest(rules, MAP);
    let mut s = GameSession::reopen(rules, setup, replay.seed, manifest, OPTIONS, token, entries)?;
    send(&mut s, conn(P0), join(0, Some(&token(P0))));
    s.elapse(0, &mut Vec::new());
    Ok(s)
}

/// The replay's command `seq` sent by its player's seat.
fn seat(s: &mut GameSession<'_>, replay: &Replay, seq: usize) {
    let (Actor::Player(player), engine) = &replay.commands[seq] else {
        panic!("command {seq} is the system actor's");
    };
    let message = ClientMessage::GameCommand {
        seq: u32::try_from(seq).unwrap(),
        command: command(engine),
    };
    send(s, conn(*player), message);
}

fn clock(frame: &str) -> Option<GameClock> {
    match codec::decode_server(frame.as_bytes(), usize::MAX).unwrap() {
        ServerMessage::GameClock { clock, .. } => Some(clock),
        _ => None,
    }
}

/// The clocks told as `screen` is said by `conn`, with whom each was told.
fn says(s: &mut GameSession<'_>, conn: ConnId, screen: BegunScreen) -> Vec<(ConnId, GameClock)> {
    let out = send(s, conn, ClientMessage::ScreenBegun { screen });
    let told = out.iter();
    told.map(|o| (o.to, clock(&o.frame).expect("a clock alone")))
        .collect()
}

/// The last clock of `player`'s record.
fn view(s: &GameSession<'_>, player: PlayerId) -> GameClock {
    let record = s.record(player).unwrap();
    record.lines().skip(1).filter_map(clock).last().unwrap()
}

fn entries(s: &mut GameSession<'_>) -> Vec<GameEntry> {
    s.drain_entries().collect()
}

/// `P0`'s open battle as `BattleStarted` named it, the side to act and its player.
fn fought(s: &GameSession<'_>) -> (BegunScreen, BattleSide, PlayerId) {
    let battle = s.state().battle(P0).unwrap();
    let side = battle.state().side_to_act().unwrap();
    let tile = crate::map::game::pos(battle.tile());
    let heroes = battle.heroes().map(|hero| hero.map(|h| h.raw()));
    let player = battle.owners()[side.index()].unwrap();
    (BegunScreen::Battle { heroes, tile }, side, player)
}

/// The battle's clocks: `side`'s to act with `left`, waiting for its screen or running, the
/// other's stopped with `other`.
fn duel(side: BattleSide, (left, begins): (u32, bool), other: u32) -> Option<Duel> {
    let (own, other) = (timer(left, !begins), timer(other, false));
    let (attacker, defender) = match side {
        BattleSide::Attacker => (own, other),
        BattleSide::Defender => (other, own),
    };
    Some(Duel {
        attacker,
        defender,
        begins,
    })
}

/// One command of the side to act, by its seat, numbered `seq`.
fn strikes(s: &mut GameSession<'_>, rules: &GameRuleset, stream: &mut u64, seq: u32) {
    let (_, _, player) = fought(s);
    let legal = legal_commands(s.state(), rules, Actor::Player(player));
    let battle = legal.iter().filter_map(|c| match c {
        h3_game::GameCommand::Battle(c) => Some(*c),
        _ => None,
    });
    let command = command(&h3_game::GameCommand::Battle(pick(stream, battle)));
    send(s, conn(player), ClientMessage::GameCommand { seq, command });
}

// Player 0's hero attacks player 1's at command 0.
const HEROES: &str = "towns-visitor-s1";

#[test]
fn a_sides_clock_starts_at_its_players_word_for_that_battle() {
    let (rules, setup, replay) = one(HEROES);
    let mut s = hosted(&rules, &setup, &replay);
    seat(&mut s, &replay, 0);
    entries(&mut s);
    let (screen, side, player) = fought(&s);
    let other = if player == P0 { P1 } else { P0 };
    for player in [P0, P1] {
        assert_eq!(view(&s, player).battle, duel(side, (30_000, true), 30_000));
    }
    let mut out = Vec::new();
    s.elapse(9_000, &mut out);
    assert_eq!((out.len(), s.deadline()), (0, Some(15_000)));
    // Another battle's name, another kind's word, a turn's in the battle: nothing.
    let BegunScreen::Battle { heroes, tile } = screen else {
        panic!("{screen:?}")
    };
    let turned = BegunScreen::Battle {
        heroes: [heroes[1], heroes[0]],
        tile,
    };
    let elsewhere = crate::wire::game::Pos {
        x: tile.x + 1,
        ..tile
    };
    let moved = BegunScreen::Battle {
        heroes,
        tile: elsewhere,
    };
    let level = BegunScreen::LevelUp { hero: 0, level: 2 };
    let meeting = BegunScreen::Meeting { heroes: [0, 1] };
    for screen in [turned, moved, level, meeting] {
        assert_eq!(says(&mut s, conn(player), screen), []);
    }
    assert!(send(&mut s, conn(P0), ClientMessage::TurnBegun { day: 1 }).is_empty());
    assert_eq!(entries(&mut s), []);
    // The other side's: kept for its own clock, nothing to tell.
    assert_eq!(says(&mut s, conn(other), screen), []);
    // The side to act's: both told that its clock runs, its whole time from now.
    let runs = duel(side, (30_000, false), 30_000);
    let told = says(&mut s, conn(player), screen);
    assert_eq!(told.len(), 2);
    assert!(
        told.iter().all(|(_, clock)| clock.battle == runs),
        "{told:?}"
    );
    let begun = |player| GameEntry::Begun(player, Began::Battle);
    let journal = [GameEntry::Elapsed(9_000), begun(other), begun(player)];
    assert_eq!(entries(&mut s), journal);
    // Said again (a seat that came back), nothing.
    assert_eq!(says(&mut s, conn(player), screen), []);
    assert_eq!(s.deadline(), Some(24_000));
    // The next side to act began too: its clock runs at once.
    let (mut stream, mut seq) = (1, 100);
    while fought(&s).1 == side {
        strikes(&mut s, &rules, &mut stream, seq);
        seq += 1;
    }
    assert!(view(&s, P0).battle.is_some_and(|duel| !duel.begins));
}

#[test]
fn a_side_that_never_says_it_wins_15_s_a_battle_while_it_is_to_act() {
    let (rules, setup, replay) = one(HEROES);
    let mut s = hosted(&rules, &setup, &replay);
    seat(&mut s, &replay, 0);
    let (_, side, _) = fought(&s);
    let mut out = Vec::new();
    s.elapse(5_000, &mut out);
    // Its first command says it: its increment on the whole time.
    let (mut stream, mut seq) = (1, 100);
    while fought(&s).1 == side {
        strikes(&mut s, &rules, &mut stream, seq);
        seq += 1;
    }
    let left = 30_000 + 5_000 * (seq - 100);
    let other = fought(&s).1;
    assert_eq!(view(&s, P0).battle, duel(other, (30_000, true), left));
    // The other's 15 s from now, whatever passed while it was not to act; then its clock.
    out.clear();
    s.elapse(19_999, &mut out);
    assert!(out.is_empty());
    s.elapse(20_000, &mut out);
    assert_eq!(view(&s, P0).battle, duel(other, (30_000, false), left));
    // Its whole time after it: run out, its side is the computer's.
    s.elapse(49_999, &mut out);
    assert_eq!(fought(&s).1, other);
    entries(&mut s);
    s.elapse(50_000, &mut out);
    let system = |entry: &GameEntry| matches!(entry, GameEntry::Command(Actor::System, _));
    assert!(entries(&mut s).iter().any(system));
}

#[test]
fn a_restore_keeps_a_battles_waits_and_words() {
    let (rules, setup, replay) = one(HEROES);
    let mut s = hosted(&rules, &setup, &replay);
    let mut journal: Vec<GameEntry> = [P0, P1].map(GameEntry::Taken).to_vec();
    journal.push(GameEntry::Started);
    seat(&mut s, &replay, 0);
    let (screen, side, player) = fought(&s);
    s.elapse(6_000, &mut Vec::new());
    s.flush_time();
    journal.extend(entries(&mut s));
    let game = (&rules, &setup, &replay);
    // 9 s of the wait are left.
    let mut r = reopened(game, &journal).unwrap();
    assert_eq!(r.deadline(), Some(9_000));
    assert_eq!(view(&r, P0).battle, duel(side, (30_000, true), 30_000));
    drop(says(&mut r, conn(P0), screen));
    says(&mut s, conn(player), screen);
    journal.extend(entries(&mut s));
    let r = reopened(game, &journal).unwrap();
    assert_eq!(view(&r, P0).battle, duel(side, (30_000, false), 30_000));
    // A word for what the game does not have open: another game's journal.
    for began in [Began::Meeting, Began::LevelUp] {
        let mut other = journal.clone();
        other.push(GameEntry::Begun(P0, began));
        let at = journal.len();
        let diverged = Some(GameRestoreError::Diverged { at });
        assert_eq!(reopened(game, &other).err(), diverged);
    }
    let mut none = journal[..3].to_vec();
    none.push(GameEntry::Begun(P0, Began::Battle));
    let diverged = Some(GameRestoreError::Diverged { at: 3 });
    assert_eq!(reopened(game, &none).err(), diverged);
}

#[test]
fn a_turns_time_after_a_battle_waits_for_the_map() {
    let (rules, setup, replay) = one(HEROES);
    let mut s = hosted(&rules, &setup, &replay);
    let mut out = Vec::new();
    s.elapse(10_000, &mut out);
    seat(&mut s, &replay, 0);
    let (mut stream, mut seq) = (1, 100);
    while s.state().battle(P0).is_some() {
        assert!(!view(&s, P0).begins);
        strikes(&mut s, &rules, &mut stream, seq);
        seq += 1;
    }
    assert!(s.state().is_acting(P0) && s.state().waiting_for().is_none());
    let turn = |left_ms, begins: bool| GameClock {
        turn: Some(timer(left_ms, !begins)),
        begins,
        ..GameClock::default()
    };
    assert_eq!(view(&s, P0), turn(50_000, true));
    s.elapse(14_000, &mut out);
    let day = s.state().day();
    send(&mut s, conn(P0), ClientMessage::TurnBegun { day });
    assert_eq!(view(&s, P0), turn(50_000, false));
    assert_eq!(s.deadline(), Some(29_000));
    s.elapse(63_999, &mut out);
    assert!(s.state().is_acting(P0));
    s.elapse(64_000, &mut out);
    assert!(!s.state().is_acting(P0));
}

#[test]
fn a_level_ups_time_starts_as_its_dialog_opens() {
    // Player 0's hero levels up after its battle at command 1, in its own turn.
    let (rules, setup, replay) = one("rewards-stone-guard-s1");
    let levels = |s: &mut GameSession<'_>| {
        for seq in 0..=1 {
            seat(s, &replay, seq);
        }
        let (mut stream, mut seq) = (1, 100);
        while s.state().battle(P0).is_some() {
            strikes(s, &rules, &mut stream, seq);
            seq += 1;
        }
        assert_eq!(s.state().waiting_for(), Some(P0));
        entries(s);
        let up = s.state().level_up(P0).unwrap();
        (up.hero.raw(), up.level)
    };
    let mut s = hosted(&rules, &setup, &replay);
    let (hero, level) = levels(&mut s);
    let own = |s: &GameSession<'_>| view(s, P0).level_up;
    assert_eq!(own(&s), Some(timer(20_000, false)));
    assert!(view(&s, P1).waits);
    let mut out = Vec::new();
    s.elapse(4_000, &mut out);
    // Another level's, another hero's, another player's: nothing. A setting neither.
    let up = |hero, level| BegunScreen::LevelUp { hero, level };
    assert_eq!(says(&mut s, conn(P0), up(hero, level + 1)), []);
    assert_eq!(says(&mut s, conn(P0), up(hero + 1, level)), []);
    assert_eq!(says(&mut s, conn(P1), up(hero, level)), []);
    let set = GameCommand::QuickCombat { on: true };
    s.play(P0, 200, set, &mut out).unwrap();
    assert_eq!(own(&s), Some(timer(20_000, false)));
    assert_eq!(s.deadline(), Some(15_000));
    entries(&mut s);
    let told = says(&mut s, conn(P0), up(hero, level));
    assert_eq!(told.len(), 1, "its owner alone");
    assert_eq!(told[0].1.level_up, Some(timer(20_000, true)));
    let word = GameEntry::Begun(P0, Began::LevelUp);
    assert_eq!(entries(&mut s), [word]);
    s.elapse(23_999, &mut out);
    assert_eq!(s.state().waiting_for(), Some(P0));
    s.elapse(24_000, &mut out);
    assert_eq!(s.state().waiting_for(), None);
    // Without the word after 15 s.
    let mut s = hosted(&rules, &setup, &replay);
    levels(&mut s);
    s.elapse(15_000, &mut out);
    assert_eq!(own(&s), Some(timer(20_000, true)));
    s.elapse(34_999, &mut out);
    assert_eq!(s.state().waiting_for(), Some(P0));
    s.elapse(35_000, &mut out);
    assert_eq!(s.state().waiting_for(), None);
}

/// `s` closes red's meeting and steps onto blue's hero again, the commands numbered from `seq`.
fn meets_again(s: &mut GameSession<'_>, setup: &GameSetup, seq: u32) {
    let close = GameCommand::Answer {
        answer: Answer::Close {},
    };
    send(s, RED, game_trade::command(seq, close));
    send(
        s,
        RED,
        game_trade::command(seq + 1, game_trade::step(setup)),
    );
    assert!(s.state().trade(P0).is_some());
}

#[test]
fn a_turns_time_stands_while_an_asked_ally_has_no_exchange_screen_15_s_a_turn() {
    let (mut s, setup) = game_trade::seated(OPTIONS);
    let mut out: Vec<GameOutbound> = Vec::new();
    s.elapse(0, &mut out);
    let turn = |s: &GameSession<'_>| view(s, P0).turn.unwrap();
    let meeting = BegunScreen::Meeting { heroes: [0, 1] };
    let pass = |s: &mut GameSession<'_>, conn, seq| {
        send(s, conn, game_trade::command(seq, PASS));
    };
    send(
        &mut s,
        RED,
        game_trade::command(1, game_trade::step(&setup)),
    );
    // Red acts: his time is his own.
    s.elapse(2_000, &mut out);
    assert_eq!(s.deadline(), Some(15_000));
    // He asks blue, who still watches what he missed: it stands.
    pass(&mut s, RED, 2);
    assert_eq!(turn(&s), timer(58_000, false));
    assert!(!view(&s, P0).begins);
    entries(&mut s);
    s.elapse(7_000, &mut out);
    // Red's own word, or one for other heroes, is none.
    assert_eq!(says(&mut s, RED, meeting), []);
    let turned = BegunScreen::Meeting { heroes: [1, 0] };
    assert_eq!(says(&mut s, BLUE, turned), []);
    let told = says(&mut s, BLUE, meeting);
    assert_eq!(told.len(), 1, "red alone");
    assert_eq!(
        (told[0].0, told[0].1.turn),
        (RED, Some(timer(58_000, true)))
    );
    let word = GameEntry::Begun(P1, Began::Meeting);
    assert_eq!(entries(&mut s), [GameEntry::Elapsed(5_000), word]);
    // Back and forth in this meeting: no other wait.
    pass(&mut s, BLUE, 1);
    pass(&mut s, RED, 3);
    assert_eq!(turn(&s), timer(58_000, true));
    // The next meeting: blue's first command says it.
    meets_again(&mut s, &setup, 4);
    pass(&mut s, RED, 6);
    assert_eq!(turn(&s), timer(58_000, false));
    s.elapse(9_000, &mut out);
    send(&mut s, BLUE, game_trade::command(2, game_trade::moved()));
    assert_eq!(turn(&s), timer(58_000, true));
    // What the turn's meetings waited together is bounded: 7 of 15 s are gone, so 8 are left.
    meets_again(&mut s, &setup, 7);
    pass(&mut s, RED, 9);
    s.elapse(16_999, &mut out);
    assert_eq!(turn(&s), timer(58_000, false));
    s.elapse(17_000, &mut out);
    assert_eq!(turn(&s), timer(58_000, true));
    meets_again(&mut s, &setup, 10);
    pass(&mut s, RED, 12);
    assert_eq!(turn(&s), timer(58_000, true));
    assert_eq!(says(&mut s, BLUE, meeting), []);
    s.elapse(75_000, &mut out);
    assert!(!s.state().is_acting(P0));
}

#[test]
fn an_allys_screen_begun_before_it_is_asked_costs_no_wait() {
    let (mut s, setup) = game_trade::seated(OPTIONS);
    s.elapse(0, &mut Vec::new());
    send(
        &mut s,
        RED,
        game_trade::command(1, game_trade::step(&setup)),
    );
    let meeting = BegunScreen::Meeting { heroes: [0, 1] };
    assert_eq!(says(&mut s, BLUE, meeting), []);
    send(&mut s, RED, game_trade::command(2, PASS));
    assert_eq!(view(&s, P0).turn, Some(timer(60_000, true)));
}

#[test]
fn a_word_of_no_seat_is_told_so() {
    let (mut s, _) = game_trade::seated(OPTIONS);
    let screen = BegunScreen::Meeting { heroes: [0, 1] };
    let out = send(&mut s, ConnId(7), ClientMessage::ScreenBegun { screen });
    let told = codec::decode_server(out[0].frame.as_bytes(), usize::MAX).unwrap();
    let code = GameReject::NotSeated {};
    assert_eq!(told, ServerMessage::GameRejected { n: 0, seq: 0, code });
}
