//! The whole game's frames and records on the XL fixtures (E16 M5 T7a1): each of the eight
//! 144-tile fixture maps played 28 days at random through the session (given the map's pictures
//! since E24 M8 T2b2), every frame within its
//! bound and every record within its own. The bounds, provisional (part 2's network seats size the
//! server's queue and records by them): a reveal at most the snapshot it brings its viewer's view
//! to (its tiles packed as the snapshot's: E16 M5 T7a1 measured an unpacked whole map's reveal 60
//! times its snapshot; since E24 M8 T2b2 with the pictures the viewer's view folded to), a
//! snapshot within [`SNAPSHOT`], every other frame within [`FRAME`]; a
//! record begins with a snapshot and holds at most [`RECORD`] bytes; a hero's moves answer before
//! each of its moves within [`MOVES`] (E16 M5 T11).

use std::format;
use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_adventure::AdventureCommand::MoveHero;
use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand as EngineCommand, NoopSink, Viewer};
use h3_kernel::rng::{Rng, StreamId};
use h3_sim::adventure::AdventureEnv;
use h3_sim::adventure::rollout::choose;

use super::game::RULES;
use crate::codec;
use crate::map::game::{command, manifest, observe};
use crate::session::game::{GameOptions, GameOutbound, GameSession};
use crate::wire::game::{GameAnswer, GameObservation, GameQuery, MapIdentity};
use crate::wire::{ServerMessage, WireU64};

/// The most bytes of a snapshot on the fixtures: the largest measured is 431 KB, a fresh one of a
/// player who saw a whole map's 2 523 objects (`e08-xl-144`); a starting one 150 KB. With the
/// map's pictures (E24 M8 T2b2, protocol v113; was 512 KiB) 569 KB: 134 KB of pictures, the
/// shown tiles' 89 KB, 2 322 objects' 38 KB, 52 templates' 6 KB.
const SNAPSHOT: usize = 640 << 10;

/// The most bytes of any other frame on the fixtures: the largest measured is 22 KB, a command's
/// events (`e08-xl-144`).
const FRAME: usize = 64 << 10;

/// The most bytes of a hero's moves answer on the fixtures (E16 M5 T11): the largest measured is
/// 11 KB, over 1 263 moves of the random play.
const MOVES: usize = 32 << 10;

/// The players' records' bound: about four of the largest snapshots, so that one with its stretch
/// of half the bound and a command's messages fits.
const RECORD: usize = 2 << 20;

/// The fixtures, with their seeds.
const MAPS: [(&str, &[u8], u64); 8] = [
    (
        "boxes",
        include_bytes!("../../../../fixtures/maps/e08-boxes-144.h3m"),
        1,
    ),
    (
        "dwellings",
        include_bytes!("../../../../fixtures/maps/e08-dwellings-144.h3m"),
        2,
    ),
    (
        "economy",
        include_bytes!("../../../../fixtures/maps/e08-economy-144.h3m"),
        3,
    ),
    (
        "gates",
        include_bytes!("../../../../fixtures/maps/e08-gates-144.h3m"),
        4,
    ),
    (
        "sea",
        include_bytes!("../../../../fixtures/maps/e08-sea-144.h3m"),
        5,
    ),
    (
        "stones",
        include_bytes!("../../../../fixtures/maps/e08-stones-144.h3m"),
        6,
    ),
    (
        "teleporters",
        include_bytes!("../../../../fixtures/maps/e08-teleporters-144.h3m"),
        7,
    ),
    (
        "xl",
        include_bytes!("../../../../fixtures/maps/e08-xl-144.h3m"),
        // A whole map's reveal (seed 5 until E09 T37b's record of the map's customised type 3,
        // which changed its games: of seeds 1 to 24, 3, 4, 11, 13 and 23 revealed a whole map;
        // 13 until E08 T142b's flights over the hidden tiles, which changed them again: of seeds
        // 1 to 30, 3, 4, 11 and 23 reveal a whole map; 23 until E09 T82b's digs in the random
        // agent's draw, which changed them again: of seeds 1 to 40, 4, 7, 11, 14, 27, 33, 34 and 39
        // reveal a whole map, 39 with the largest snapshot as measured, 580 KB).
        39,
    ),
];

/// The largest of each kind of frame met.
#[derive(Debug, Default)]
struct Largest {
    snapshot: usize,
    reveal: usize,
    other: usize,
    record: usize,
    reveals: usize,
    moves: usize,
    queries: usize,
    /// The most map commands a player spent in a turn and commands in a battle (E16 M5 T18), and
    /// the system's commands in a battle (T20).
    spent: (u32, u32, u32),
}

/// Checks the frames a call sent: a reveal against the snapshot its viewer's view now is (with
/// the pictures its view folded to, E24 M8 T2b2: a fresh snapshot's), the others against their
/// bounds.
fn check(
    session: &GameSession<'_>,
    out: &[GameOutbound],
    views: &mut [Option<GameObservation>],
    at: &str,
    l: &mut Largest,
) {
    for GameOutbound { to, frame, .. } in out {
        let len = frame.len();
        let view = &mut views[to.index()];
        match codec::decode_server(frame.as_bytes(), usize::MAX).unwrap() {
            ServerMessage::GameSnapshot { observation, .. } => {
                assert!(len <= SNAPSHOT, "{at}: a snapshot of {len} bytes");
                l.snapshot = l.snapshot.max(len);
                *view = Some(observation);
            }
            ServerMessage::GameEvents { events, .. } => {
                let view = view.as_mut().unwrap();
                events.iter().for_each(|event| view.fold(event));
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            ServerMessage::GameReveal { n, reveal } => {
                let view = view.as_mut().unwrap();
                view.reveal(&reveal);
                let mut observation = observe(session.state(), &RULES, Viewer::Player(*to));
                observation.adventure.pictures = view.adventure.pictures.clone();
                let snapshot = codec::encode_text(&ServerMessage::GameSnapshot { n, observation });
                assert!(
                    len <= snapshot.len(),
                    "{at}: a reveal of {len} bytes, its snapshot {}",
                    snapshot.len()
                );
                l.reveal = l.reveal.max(len);
                l.reveals += 1;
            }
            ServerMessage::GameDecision { decision, .. } => {
                view.as_mut().unwrap().decision_told(decision.as_ref());
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            ServerMessage::GameFacts { facts, .. } => {
                view.as_mut().unwrap().facts_told(&facts);
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            ServerMessage::GameArmies { armies, .. } => {
                view.as_mut().unwrap().armies_told(&armies);
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            ServerMessage::GameDetails { details, .. } => {
                view.as_mut().unwrap().details_told(&details);
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            ServerMessage::GameQuests { quests, .. } => {
                view.as_mut().unwrap().quests_told(&quests);
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
            _ => {
                assert!(len <= FRAME, "{at}: a frame of {len} bytes: {frame:.200}");
                l.other = l.other.max(len);
            }
        }
    }
}

/// Checks the answer to `player`'s question about its `hero`'s moves before it moves (E16 M5
/// T11) against [`MOVES`].
fn moves(session: &GameSession<'_>, (player, hero): (PlayerId, u16), at: &str, l: &mut Largest) {
    let answer = session.query(player, GameQuery::Moves { hero }).unwrap();
    assert!(
        matches!(&answer, GameAnswer::Moves { moves: Some(_), .. }),
        "{at}"
    );
    let frame = codec::encode_text(&ServerMessage::GameAnswer {
        n: 1,
        seq: 1,
        answer,
    });
    assert!(
        frame.len() <= MOVES,
        "{at}: a moves answer of {} bytes",
        frame.len()
    );
    l.moves = l.moves.max(frame.len());
    l.queries += 1;
}

/// Checks every player's record: it begins with a snapshot and keeps within [`RECORD`].
fn records(session: &GameSession<'_>, at: &str, l: &mut Largest) {
    for p in (0..=u8::MAX).take(session.state().players()) {
        let record = session.record(PlayerId::new(p)).unwrap();
        let mut lines = record.lines().skip(1);
        let first = lines.next().unwrap();
        assert!(first.starts_with(r#"{"GameSnapshot":"#), "{at}");
        let bytes = first.len() + 1 + lines.map(|line| line.len() + 1).sum::<usize>();
        assert!(bytes <= RECORD, "{at}: player {p}'s record {bytes} bytes");
        l.record = l.record.max(bytes);
    }
}

#[test]
fn the_games_frames_and_records_keep_their_bounds_on_the_xl_fixtures() {
    let rules = &*RULES;
    let identity = MapIdentity {
        content_hash: WireU64(1),
        import_version: 1,
    };
    let options = GameOptions {
        game: 1,
        checkpoint_every: 0,
        record_bytes: RECORD,
        clock: crate::session::game::Clock::UNLIMITED,
        // The server's bounds (E16 M5 T18): the random play never meets them.
        commands: crate::session::game::CommandBounds::DEFAULT,
        spectators: crate::session::game::Spectators::NONE,
    };
    let mut l = Largest::default();
    for (name, map, seed) in MAPS {
        let m = h3_map::read(map, &h3_map::Limits::default()).unwrap();
        let setup = h3_map::import(&m, rules).unwrap();
        let mut out = Vec::new();
        let start = manifest(rules, identity);
        // The fixtures' switch (E10 decision 26): the env's game endless (its own since E10 T6b),
        // and so is the session's.
        // E24 M8 T2b2: the map's pictures told as the players discover the map.
        let pictures = super::game_pictures::map_pictures(&m);
        let mut session = GameSession::prepare(rules, &setup, seed, start, options, true)
            .unwrap()
            .pictured(pictures)
            .unwrap()
            .launch(&mut out);
        let mut views = vec![None; session.state().players()];
        check(&session, &out, &mut views, name, &mut l);
        let mut env = AdventureEnv::new(rules.clone(), Arc::new(setup), seed, 28)
            .unwrap()
            .endless();
        let mut rng = Rng::for_stream(seed, StreamId::AGENT);
        let mut seq = 0;
        loop {
            let Some(seat) = env.to_move().next() else {
                break;
            };
            let action = choose(&env, seat, &mut rng);
            let (_, played) = env.step_decoded(seat, action, &mut NoopSink).unwrap();
            if let (Actor::Player(player), EngineCommand::Adventure(MoveHero { hero, .. })) =
                (seat.actor(), &played)
            {
                moves(
                    &session,
                    (player, hero.raw()),
                    &format!("{name} command {seq}"),
                    &mut l,
                );
            }
            out.clear();
            match seat.actor() {
                Actor::Player(player) => session.play(player, seq, command(&played), &mut out),
                Actor::System => session.system(command(&played), &mut out),
            }
            .unwrap();
            let at = format!("{name} command {seq}");
            check(&session, &out, &mut views, &at, &mut l);
            let (turn, battle, system) = session.spent();
            l.spent = (
                l.spent.0.max(turn),
                l.spent.1.max(battle),
                l.spent.2.max(system),
            );
            if seq % 100 == 0 {
                records(&session, &at, &mut l);
            }
            seq += 1;
        }
        assert_eq!(session.state().state_hash(), env.state_hash(), "{name}");
        assert!(seq > 100, "{name}: {seq} commands");
        records(&session, name, &mut l);
    }
    // What the fixtures reach: a whole map's reveal, records cut at their snapshots.
    assert!(l.reveal > 256 << 10, "{l:?}");
    assert!(l.reveals > 500, "{l:?}");
    assert!(l.record > RECORD / 2, "{l:?}");
    assert!(l.queries > 1_000, "{l:?}");
    // The server's bounds counted, never met (E16 M5 T18: 16 and 361 when measured; T20: the
    // system's 295 in one battle).
    assert!(l.spent.0 > 10 && l.spent.1 > 100, "{l:?}");
    assert!(l.spent.2 > 100, "{l:?}");
}
