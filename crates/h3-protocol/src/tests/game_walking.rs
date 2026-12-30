//! A seat's walk stepped on the session's clock (E24's last task, L7; MCL-Q87 (b), MCL-Q39 (a),
//! GAM-DEC-014, GAM-SYS-004, `session::game::walking`): each step the host's journaled command at
//! the pace the walk names, told to its owner with its points and what it explores, and to another
//! player only where it sees something of it; what every step leaves is the whole move's. The owner's
//! stop, the turn's end, a hand-over; a lost connection, a game nobody is in and a restore in
//! mid-walk; a stop that comes late or from another seat.

use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameSetup, GameState, NoopSink, SystemCommand};

use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use super::game_session::duel;
use crate::codec::decode_server;
use crate::map::game::{command, manifest};
use crate::session::game::{
    Clock, GameEntry, GameOptions, GameOutbound, GameSession, STEP_MS, STEP_MS_LEAST, STEP_MS_MOST,
};
use crate::session::{ConnId, Outbound};
use crate::wire::game::{
    AdventureCommand, AdventureEvent, Answer, Decision, GameAnswer, GameCommand, GameEvent,
    GameQuery, GameReject, Pos,
};
use crate::wire::{ClientMessage, ServerMessage};

/// Player `player`'s connection.
const fn conn(player: PlayerId) -> ConnId {
    ConnId(700 + player.raw() as u64)
}

/// The duel's map with every player human.
fn humans() -> (&'static GameRuleset, GameSetup) {
    let (rules, mut setup) = duel();
    for player in &mut setup.players {
        player.human = true;
    }
    (rules, setup)
}

/// A game of connections on it with `clock`, read first at 0, every seat held; the player in turn
/// and the other; its entries drained.
fn hosted(clock: Clock) -> (GameSession<'static>, PlayerId, PlayerId) {
    let (rules, setup) = humans();
    let options = GameOptions { clock, ..OPTIONS };
    let mut s = GameSession::new(rules, &setup, 3, manifest(rules, MAP), options, token).unwrap();
    s.elapse(0, &mut Vec::new());
    for player in (0..=u8::MAX).take(s.state().players()) {
        send(&mut s, conn(PlayerId::new(player)), join(player, None));
    }
    let acting = s.state().turn_group()[0];
    let waiting = PlayerId::new(u8::from(acting.raw() == 0));
    s.drain_entries().for_each(drop);
    (s, acting, waiting)
}

/// Whether `state` takes `actor`'s `command`.
fn applies(state: &mut GameState, rules: &GameRuleset, actor: Actor, command: GameCommand) -> bool {
    let command = crate::map::game::command_to_engine(command).unwrap();
    h3_game::apply(state, rules, actor, command, &mut NoopSink).is_ok()
}

/// The hero of `player`'s and a path of its of `len` steps, a longer way's first, so that nothing is
/// visited at its end: it ends on its last tile in no decision and out of every other player's sight,
/// with what the whole move leaves.
fn path(s: &GameSession<'_>, player: PlayerId, len: usize) -> (u16, Vec<Pos>, GameState) {
    let (rules, _) = humans();
    let state = s.state();
    let heroes = state.adventure().heroes().iter();
    for hero in heroes.filter(|h| h.owner == player).map(|h| h.id.raw()) {
        let moves = match s.query(player, GameQuery::Moves { hero }) {
            Ok(GameAnswer::Moves { moves, .. }) => moves.unwrap(),
            other => panic!("{other:?}"),
        };
        for (tile, _) in moves.tiles() {
            let mut path = moves.path(tile).unwrap();
            if path.len() != len + 1 {
                continue;
            }
            path.truncate(len);
            let mut moved = state.clone();
            let command = AdventureCommand::MoveHero {
                hero,
                path: path.clone(),
            };
            let command = GameCommand::Adventure { command };
            // (Not one that ends where no hero may stand, over water or an object.)
            if !applies(&mut moved, rules, Actor::Player(player), command) {
                continue;
            }
            let at = |state: &GameState| {
                let hero = state.adventure().hero(h3_contracts::HeroId::new(hero));
                hero.map(|h| crate::map::game::pos(h.pos))
            };
            let seen = |to: &Pos| {
                let to = h3_adventure::Pos::new(to.x, to.y, to.level);
                let mut others = (0..2).map(PlayerId::new).filter(|p| *p != player);
                others.any(|p| state.adventure().is_explored(p, to))
            };
            if !moved.has_decision(player)
                && at(&moved) == path.last().copied()
                && !path.iter().any(seen)
            {
                return (hero, path, moved);
            }
        }
    }
    panic!("no path of {len} steps");
}

/// `Walk` numbered `seq` with `step_ms`.
fn walk(seq: u32, (hero, path): (u16, &[Pos]), step_ms: Option<u16>) -> ClientMessage {
    let command = AdventureCommand::Walk {
        hero,
        path: path.to_vec(),
        step_ms,
    };
    ClientMessage::GameCommand {
        seq,
        command: GameCommand::Adventure { command },
    }
}

/// `Stop` numbered `seq`.
const fn stop(seq: u32) -> ClientMessage {
    ClientMessage::GameCommand {
        seq,
        command: GameCommand::Answer {
            answer: Answer::Stop {},
        },
    }
}

/// What the clock's reading `now` sends the connections.
fn elapse(s: &mut GameSession<'_>, now: u64) -> Vec<Outbound> {
    let (mut frames, mut out) = (Vec::new(), Vec::new());
    s.elapse(now, &mut frames);
    s.route(frames, &mut out);
    out
}

/// The steps `told` tells: each its hero's tile and its points.
fn steps(told: &[ServerMessage]) -> Vec<(Option<Pos>, Option<u32>)> {
    let events = told.iter().filter_map(|m| match m {
        ServerMessage::GameEvents { events, .. } => Some(events),
        _ => None,
    });
    events
        .flatten()
        .filter_map(|e| match e {
            GameEvent::Adventure {
                event: AdventureEvent::HeroStepped { to, points, .. },
            } => Some((*to, *points)),
            _ => None,
        })
        .collect()
}

/// `told` is one rejection of `seq` with `code`.
fn rejected(told: &[ServerMessage], seq: u32, code: GameReject) {
    assert!(
        matches!(told, [ServerMessage::GameRejected { seq: s, code: c, .. }] if *s == seq && *c == code),
        "{told:?}"
    );
}

/// The host's step of `player`'s walk as its entry.
fn stepped(player: PlayerId) -> GameEntry {
    let step = h3_game::GameCommand::System(SystemCommand::Step { player });
    GameEntry::Command(Actor::System, step)
}

fn at(s: &GameSession<'_>, hero: u16) -> Pos {
    let hero = s.state().adventure().hero(h3_contracts::HeroId::new(hero));
    crate::map::game::pos(hero.unwrap().pos)
}

// covers: GAM-DEC-014, GAM-SYS-004
#[test]
fn a_seat_s_walk_is_stepped_at_its_pace_and_leaves_what_the_whole_move_leaves() {
    let (mut s, acting, waiting) = hosted(Clock::UNLIMITED);
    assert_eq!(s.deadline(), None);
    let (hero, path, moved) = path(&s, acting, 5);
    let out = send(&mut s, conn(acting), walk(1, (hero, &path), Some(200)));
    // The first step at once, its points the owner's; the echo names no pace.
    let told = to(&out, conn(acting));
    assert!(
        matches!(&told[0], ServerMessage::GameAccepted { command, .. }
        if matches!(command, GameCommand::Adventure { command: AdventureCommand::Walk { step_ms: None, .. } }))
    );
    let first = steps(&told);
    assert!(matches!(first[..], [(Some(to), Some(_))] if to == path[0]));
    let open = Some(Decision::Walk { hero });
    assert!(
        told.iter().any(
            |m| matches!(m, ServerMessage::GameDecision { decision, .. } if *decision == open)
        )
    );
    // Its only command meanwhile is its stop.
    let legal = [GameCommand::Answer {
        answer: Answer::Stop {},
    }];
    assert!(
        matches!(told.last(), Some(ServerMessage::GameTurn { legal: l, .. }) if l[..] == legal)
    );
    // The other player is told of a seat's command as of any.
    assert!(!to(&out, conn(waiting)).is_empty());
    // The next step at the pace, not before.
    assert_eq!(s.deadline(), Some(200));
    assert!(elapse(&mut s, 199).is_empty());
    let out = elapse(&mut s, 200);
    let next = steps(&to(&out, conn(acting)));
    assert!(matches!(next[..], [(Some(to), Some(_))] if to == path[1]));
    // Nothing seen of it: nothing sent, not even that something happened.
    assert!(to(&out, conn(waiting)).is_empty());
    assert_eq!((at(&s, hero), s.deadline()), (path[1], Some(400)));
    // A host that comes late takes each step due, each a command of its own.
    let out = elapse(&mut s, 650);
    assert_eq!(steps(&to(&out, conn(acting))).len(), 2);
    let theirs = to(&out, conn(waiting));
    assert!(theirs.is_empty(), "{theirs:?}");
    // The last: what is looked at as a move ends is told as after any (that map's player without a
    // town, for the first time here).
    let out = elapse(&mut s, 850);
    assert_eq!(steps(&to(&out, conn(acting))).len(), 1);
    assert!(steps(&to(&out, conn(waiting))).is_empty());
    assert_eq!(
        (s.deadline(), s.state().state_hash()),
        (None, moved.state_hash())
    );
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert!(matches!(entries[0], GameEntry::Numbered(player, 1, _) if player == acting));
    // The walk's time is no entry where no timer runs.
    assert_eq!(entries[1..], std::vec![stepped(acting); 4]);
}

// covers: GAM-DEC-014, ADV-MOV-013
#[test]
fn a_stop_ends_the_walk_at_once_and_a_late_one_or_another_seat_s_changes_nothing() {
    let (mut s, acting, waiting) = hosted(Clock::UNLIMITED);
    let (hero, path, _) = path(&s, acting, 5);
    // Before any walk there is nothing to stop.
    let told = to(&send(&mut s, conn(acting), stop(1)), conn(acting));
    rejected(&told, 1, GameReject::NoDecision {});
    // One that names no pace has the default; a refused one meanwhile changes nothing of it.
    send(&mut s, conn(acting), walk(2, (hero, &path), None));
    let told = to(
        &send(&mut s, conn(acting), walk(3, (hero, &path), Some(20))),
        conn(acting),
    );
    rejected(&told, 3, GameReject::DecisionOpen {});
    let step = u64::from(STEP_MS);
    elapse(&mut s, step);
    assert_eq!(s.deadline(), Some(2 * step));
    // Another seat's stop is that seat's own answer: it has no decision.
    let told = to(&send(&mut s, conn(waiting), stop(1)), conn(waiting));
    rejected(&told, 1, GameReject::NoDecision {});
    assert_eq!(s.deadline(), Some(2 * step));
    // The owner's, in the second step: the hero stays on its tile.
    elapse(&mut s, step + 40);
    let out = send(&mut s, conn(acting), stop(4));
    let told = to(&out, conn(acting));
    assert!(matches!(
        told[0],
        ServerMessage::GameAccepted { seq: 4, .. }
    ));
    assert!(steps(&told).is_empty());
    assert_eq!((at(&s, hero), s.deadline()), (path[1], None));
    assert!(elapse(&mut s, 10_000).is_empty() && !s.state().has_decision(acting));
    // A second one, come late: refused, nothing changed.
    let hash = s.state().state_hash();
    let told = to(&send(&mut s, conn(acting), stop(5)), conn(acting));
    rejected(&told, 5, GameReject::NoDecision {});
    assert_eq!(s.state().state_hash(), hash);
    // It walks on from there.
    let rest = &path[2..];
    send(&mut s, conn(acting), walk(6, (hero, rest), Some(200)));
    elapse(&mut s, 20_000);
    assert_eq!(at(&s, hero), path[4]);
}

#[test]
fn a_walk_s_pace_is_bounded() {
    for (named, pace) in [(0, STEP_MS_LEAST), (u16::MAX, STEP_MS_MOST), (20, 20)] {
        let (mut s, acting, _) = hosted(Clock::UNLIMITED);
        let (hero, path, _) = path(&s, acting, 3);
        send(&mut s, conn(acting), walk(1, (hero, &path), Some(named)));
        assert_eq!(s.deadline(), Some(u64::from(pace)), "{named}");
    }
}

// covers: GAM-DEC-014
#[test]
fn the_turn_s_end_walks_the_walk_out_and_its_time_is_counted_through_it() {
    let clock = Clock {
        turn_ms: Some(1_000),
        ..Clock::UNLIMITED
    };
    let (mut s, acting, waiting) = hosted(clock);
    let (hero, path, moved) = path(&s, acting, 5);
    elapse(&mut s, 700);
    send(&mut s, conn(acting), walk(1, (hero, &path), Some(200)));
    // Two steps by the clock, the rest at once as the time runs out: he arrives, as by `MoveHero`,
    // and the turn ends in the same millisecond (L7's review, R-l7-4: the original's).
    elapse(&mut s, 1_100);
    assert_eq!((at(&s, hero), path.len()), (path[4], 5));
    let points = |s: &GameState| {
        let hero = s.adventure().hero(h3_contracts::HeroId::new(hero));
        hero.unwrap().movement
    };
    assert_eq!(points(s.state()), points(&moved));
    assert!(s.state().is_acting(waiting) && !s.state().has_decision(acting));
    let system = |command| GameEntry::Command(Actor::System, h3_game::GameCommand::System(command));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    assert!(matches!(entries[1], GameEntry::Numbered(..)));
    assert_eq!(entries[0], GameEntry::Elapsed(700));
    assert_eq!(
        entries[2..],
        [
            GameEntry::Elapsed(200),
            stepped(acting),
            GameEntry::Elapsed(100),
            stepped(acting),
            stepped(acting),
            stepped(acting),
            system(SystemCommand::EndTurn { player: acting }),
        ]
    );
}

#[test]
fn a_dropped_seat_s_walk_goes_on_while_somebody_is_there_and_a_restore_steps_it_on() {
    let (rules, setup) = humans();
    let (mut s, acting, waiting) = hosted(Clock::UNLIMITED);
    let (hero, path, moved) = path(&s, acting, 5);
    send(&mut s, conn(acting), walk(1, (hero, &path), Some(200)));
    let mut entries: Vec<GameEntry> = std::vec![
        GameEntry::Taken(PlayerId::new(0)),
        GameEntry::Taken(PlayerId::new(1)),
        GameEntry::Started,
    ];
    // Its connection lost: the walk is its order, and the other waits for it.
    s.disconnected(conn(acting));
    elapse(&mut s, 200);
    assert_eq!(at(&s, hero), path[1]);
    // Nobody in the game: no time counts.
    s.disconnected(conn(waiting));
    assert_eq!(s.deadline(), None);
    elapse(&mut s, 60_000);
    assert_eq!(at(&s, hero), path[1]);
    // Back: its snapshot tells the walk, which goes on.
    let back = join(acting.raw(), Some(&token(acting)));
    let told = to(&send(&mut s, conn(acting), back), conn(acting));
    let open = Some(Decision::Walk { hero });
    assert!(told.iter().any(
        |m| matches!(m, ServerMessage::GameSnapshot { observation, .. }
        if observation.decision == open)
    ));
    assert_eq!(s.deadline(), Some(60_200));
    entries.extend(s.drain_entries());
    // The host restarted there: the walk in progress goes on at the default pace.
    let mut again = GameSession::reopen(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &entries,
    )
    .unwrap();
    assert_eq!(again.state().state_hash(), s.state().state_hash());
    again.elapse(0, &mut Vec::new());
    let back = join(acting.raw(), Some(&token(acting)));
    send(&mut again, conn(acting), back);
    assert_eq!(again.deadline(), Some(u64::from(STEP_MS)));
    for s in [&mut s, &mut again] {
        elapse(s, 100_000);
        assert_eq!(s.state().state_hash(), moved.state_hash());
    }
}

#[test]
fn a_seat_resigned_in_mid_walk_leaves_no_walk_open() {
    let (mut s, acting, _) = hosted(Clock::UNLIMITED);
    let (hero, path, _) = path(&s, acting, 5);
    send(&mut s, conn(acting), walk(1, (hero, &path), Some(200)));
    send(&mut s, conn(acting), ClientMessage::Resign { seq: 2 });
    assert!(s.state().walk(acting).is_none() && !s.state().is_acting(acting));
    assert_eq!(s.deadline(), None);
}

// covers: GAM-SYS-004
#[test]
fn the_in_process_host_steps_its_walks_itself() {
    let (rules, setup) = humans();
    let mut out = Vec::new();
    let mut s =
        GameSession::start(rules, &setup, 3, manifest(rules, MAP), OPTIONS, &mut out).unwrap();
    s.elapse(0, &mut out);
    // What no command did names none.
    assert!(!out.is_empty() && out.iter().all(|f| f.command == 0));
    out.clear();
    let acting = s.state().turn_group()[0];
    // Whom each frame of a command's events is told, with the command it names (R-join-1).
    let events = |out: &[GameOutbound]| -> Vec<(PlayerId, usize)> {
        let read = |f: &GameOutbound| decode_server(f.frame.as_bytes(), usize::MAX).unwrap();
        let told = |f: &&GameOutbound| matches!(read(f), ServerMessage::GameEvents { .. });
        out.iter().filter(told).map(|f| (f.to, f.command)).collect()
    };
    let (hero, path, moved) = path(&s, acting, 4);
    let ClientMessage::GameCommand { seq, command: told } = walk(1, (hero, &path), Some(200))
    else {
        panic!("a command");
    };
    s.play(acting, seq, told, &mut out).unwrap();
    // The first command, one number for both players.
    let both = events(&out);
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|&(_, command)| command == 1), "{both:?}");
    assert_eq!(s.deadline(), None);
    s.elapse(10_000, &mut out);
    assert_eq!(at(&s, hero), path[0]);
    let step = command(&h3_game::GameCommand::System(SystemCommand::Step {
        player: acting,
    }));
    for (tile, number) in path[1..].iter().zip(2..) {
        out.clear();
        s.system(step.clone(), &mut out).unwrap();
        assert_eq!(at(&s, hero), *tile);
        // Each step a command of its own, by its number among the game's, which the other's next
        // events will name past those he was never told.
        assert!(events(&out).contains(&(acting, number)));
        assert!(events(&out).iter().all(|&(_, command)| command == number));
        // Its frames are its owner's alone where nobody else sees the hero.
        assert!(!out.is_empty());
        let others: Vec<_> = out.iter().filter(|f| f.to != acting).collect();
        assert!(Some(tile) == path.last() || others.is_empty(), "{others:?}");
    }
    assert_eq!(s.state().state_hash(), moved.state_hash());
    out.clear();
    assert_eq!(s.system(step, &mut out), Err(GameReject::NoDecision {}));
    s.play(acting, seq + 1, GameCommand::EndTurn {}, &mut out)
        .unwrap();
    let both = events(&out);
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|&(_, command)| command == 5), "{both:?}");
}
