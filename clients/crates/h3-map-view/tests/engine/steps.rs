//! A walk streamed step by step as a record tells it (E24's last task, L7,
//! `docs/epics/E24-design-last.md` §9.72): each host's step a `GameEvents` of its own, the walk one
//! [`Move`] with what was told of it; one whole reads as a `MoveHero`'s; its owner's stop, the
//! turn's end, an event on the way; one still open, read on from where the record was read last.

use h3_contracts::PlayerId;
use h3_map_view::art::told::ToldArt;
use h3_map_view::engine::{self, Art, Played};
use h3_map_view::timeline::{Halt, Move, Streamed};
use h3_protocol::session::game::{Clock, CommandBounds, GameOptions, GameSession, Spectators};
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Answer, Decision, GameCommand, GameEvent, Pos, SystemCommand,
};

use super::{
    Game, accepted, events, game, game_on, map_file, north_map, red_hero, rules, snapshot,
    templates, text,
};

const fn p(x: u16, y: u16) -> Pos {
    Pos { x, y, level: 0 }
}

/// Red's hero's step onto (10, `y`) from the south with `points` left.
fn step(hero: u16, y: u16, points: u32) -> GameEvent {
    GameEvent::Adventure {
        event: AdventureEvent::HeroStepped {
            hero,
            from: Some(p(10, y + 1)),
            to: Some(p(10, y)),
            points: Some(points),
            unseen: None,
        },
    }
}

/// The points a command leaves it.
fn left(hero: u16, movement: u32) -> GameEvent {
    GameEvent::Adventure {
        event: AdventureEvent::MovementChanged {
            hero,
            movement,
            max_movement: 2000,
            can_move: movement > 0,
        },
    }
}

/// `Walk` from (10, 10) three tiles north; the same as a `MoveHero`.
fn walk(hero: u16, streamed: bool) -> ServerMessage {
    let path = vec![p(10, 9), p(10, 8), p(10, 7)];
    accepted(GameCommand::Adventure {
        command: if streamed {
            AdventureCommand::Walk {
                hero,
                path,
                step_ms: None,
            }
        } else {
            AdventureCommand::MoveHero { hero, path }
        },
    })
}

fn stop() -> ServerMessage {
    accepted(GameCommand::Answer {
        answer: Answer::Stop {},
    })
}

fn turn() -> ServerMessage {
    ServerMessage::GameTurn {
        n: 60,
        legal: Vec::new(),
        castable: Vec::new(),
    }
}

const CLOSED: GameEvent = GameEvent::DecisionClosed { player: 0 };

/// The record of `messages` after the game's start, read.
fn read(g: &Game, messages: Vec<ServerMessage>) -> Played {
    let messages: Vec<_> = core::iter::once(snapshot(&g.observation))
        .chain(messages)
        .collect();
    let loaded = engine::load(&text(&g.header, &messages), &g.bytes, rules()).unwrap();
    engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap()
}

/// The streamed walk's first step.
fn begun(hero: u16) -> Vec<ServerMessage> {
    vec![
        walk(hero, true),
        events(vec![
            step(hero, 9, 1900),
            GameEvent::WalkOpened { player: 0, hero },
            left(hero, 1900),
        ]),
        turn(),
    ]
}

fn stream(walk: &Move) -> &Streamed {
    walk.stream.as_ref().unwrap()
}

#[test]
fn a_streamed_walk_reads_as_the_move_taken_whole() {
    let g = game();
    let red = red_hero(&g);
    let steps = || [step(red, 9, 1900), step(red, 8, 1800), step(red, 7, 1700)];
    let whole = read(
        &g,
        vec![
            walk(red, false),
            events(steps().into_iter().chain([left(red, 1700)]).collect()),
            turn(),
        ],
    );
    let mut messages = begun(red);
    messages.extend([
        events(vec![step(red, 8, 1800), left(red, 1800)]),
        turn(),
        events(vec![step(red, 7, 1700), CLOSED, left(red, 1700)]),
        turn(),
    ]);
    let streamed = read(&g, messages);
    let told = stream(&streamed.moves[0]);
    assert_eq!((told.told, told.open, told.halted), (3, false, false));
    let mut walk = streamed.moves[0].clone();
    walk.stream = None;
    assert_eq!([walk], whole.moves[..]);
    // Its visit holds what a move's does, the walk's own opening and close left out.
    assert_eq!(streamed.visits.len(), 1);
    let own = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::WalkOpened { .. } | GameEvent::DecisionClosed { .. }
        )
    };
    assert!(!streamed.visits[0].events.iter().any(own));
    assert_eq!(streamed.commands, whole.commands);
    assert!(streamed.walker.is_none());
    // One the engine did not hold (its first step the whole move) is a whole one.
    let short = read(
        &g,
        vec![
            walk_of_one(red),
            events(vec![step(red, 9, 1900), left(red, 1900)]),
            turn(),
        ],
    );
    assert_eq!(short.moves[0].stream, None);
}

/// A `Walk` of one tile.
fn walk_of_one(hero: u16) -> ServerMessage {
    accepted(GameCommand::Adventure {
        command: AdventureCommand::Walk {
            hero,
            path: vec![p(10, 9)],
            step_ms: Some(150),
        },
    })
}

#[test]
fn a_streamed_walk_s_end_short_of_its_path() {
    let g = game();
    let red = red_hero(&g);
    let after = |more: Vec<ServerMessage>| {
        let mut messages = begun(red);
        messages.extend([events(vec![step(red, 8, 1800), left(red, 1800)]), turn()]);
        messages.extend(more);
        let mut played = read(&g, messages);
        let walk = played.moves.remove(0);
        (walk, played)
    };
    // In progress as the record ends: nothing visited, no place where it stops.
    let (walk, played) = after(Vec::new());
    assert_eq!((walk.open(), walk.stops, walk.can_move), (true, None, None));
    assert_eq!(walk.points, [Some(1900), Some(1800), None]);
    assert!(played.visits.is_empty() && walk.halted().is_none());
    // Its owner's stop, and the turn's time run out (the system's default, no command of its own):
    // nothing visited.
    for stops in [vec![stop()], Vec::new()] {
        let mut more = stops;
        more.extend([events(vec![CLOSED]), turn()]);
        let (walk, played) = after(more);
        assert_eq!((walk.halted(), walk.stops), (Some(2), Some(2)));
        assert_eq!(walk.points, [Some(1900), Some(1800), None]);
        assert!(played.visits.is_empty() && !walk.open());
        // The stop is no command of the map's.
        assert_eq!(played.commands.len(), 1);
    }
    // A stop over water: the steps up to where the hero may stand, told with it.
    let (walk, _) = after(vec![
        stop(),
        events(vec![step(red, 7, 1700), CLOSED, left(red, 1700)]),
        turn(),
    ]);
    // (The path's last: the walk's own end.)
    assert_eq!((walk.halted(), stream(&walk).told), (None, 3));
    // An event on the second tile: what the end tells says that the engine ended it there.
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 0,
            anchor: p(10, 8),
        },
    };
    let mut messages = begun(red);
    messages.extend([
        events(vec![step(red, 8, 1800), CLOSED, removed, left(red, 1800)]),
        turn(),
    ]);
    let played = read(&g, messages);
    let walk = &played.moves[0];
    assert_eq!((walk.halted(), walk.stops), (None, Some(2)));
    assert_eq!(played.visits.len(), 1);
    // A visit from beside that tells nothing: its step was paid, so nobody stopped the walk.
    let (walk, played) = after(vec![events(vec![CLOSED, left(red, 1700)]), turn()]);
    assert_eq!((walk.halted(), walk.stops), (None, Some(2)));
    assert_eq!(played.visits.len(), 1);
    // A `Stop` with no walk of the record's in progress is an answer as any.
    let played = read(&g, vec![stop(), events(Vec::new()), turn()]);
    assert_eq!(played.commands.len(), 1);
}

/// Red's record of a game on [`north_map`] so far, its pictures told (play's).
fn told_record(session: &GameSession<'_>) -> engine::Loaded {
    let text = session.record(PlayerId::new(0)).unwrap();
    let record = engine::parse(&text).unwrap();
    engine::live(record, rules(), engine::Live::default()).unwrap()
}

/// It read whole.
fn whole(loaded: &engine::Loaded) -> Played {
    let told = ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
    engine::played(loaded, Art::Told(&told), rules(), &templates()).unwrap()
}

#[test]
fn a_walk_in_progress_is_read_on_as_its_record_read_whole_tells_it() {
    // A second random monster, in sight from the walk's later steps alone.
    let far = "[[objects]]\ndef = \"AVWmrnd0.def\"\nat = [11, 2]\n";
    let g = game_on(map_file(&format!("{}\n{far}", north_map())));
    let raw = h3_map::read(&g.bytes, &h3_map::Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let options = GameOptions {
        game: 3,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let manifest = g.header.manifest.clone();
    let mut out = Vec::new();
    let pictures = h3_map_view::art::told::map_pictures(&raw).unwrap();
    let mut session = GameSession::prepare(rules(), &setup, 7, manifest, options, true)
        .unwrap()
        .pictured(std::sync::Arc::new(pictures))
        .unwrap()
        .launch(&mut out);
    let red = PlayerId::new(0);
    let hero = red_hero(&g);
    let command = AdventureCommand::Walk {
        hero,
        path: [9, 8, 7, 6].map(|y| p(10, y)).to_vec(),
        step_ms: None,
    };
    let command = GameCommand::Adventure { command };
    session.play(red, 1, command, &mut out).unwrap();
    let loaded = told_record(&session);
    let mut first = whole(&loaded);
    let mut walker = first.walker.take().unwrap();
    let mut walk = first.moves.remove(0);
    assert!(walk.open() && first.told.as_ref() == Some(walker.told()));
    let mut known = loaded.record.messages.len();
    let mut objects = walker.told().art.objects.len();
    let mut more = 0;
    let next = GameCommand::System {
        command: SystemCommand::Step { player: 0 },
    };
    for taken in 2..=3 {
        session.system(next.clone(), &mut out).unwrap();
        let loaded = told_record(&session);
        let creatures = &loaded.creatures;
        let messages = &loaded.record.messages[known..];
        known = loaded.record.messages.len();
        let read = walker.read(messages, (rules(), creatures), (&templates(), None));
        for step in read.unwrap().unwrap() {
            assert!(!step.revealed.is_empty());
            walk.step(step.points, step.revealed, step.later);
        }
        let again = whole(&loaded);
        assert_eq!((stream(&walk).told, &walk), (taken, &again.moves[0]));
        assert_eq!(again.told.as_ref(), Some(walker.told()));
        more += walker.told().art.objects.len() - objects;
        objects = walker.told().art.objects.len();
    }
    // The way north told more of the map's objects.
    assert!(more > 0);
    // Its last step ends it: the record is read whole.
    session.system(next, &mut out).unwrap();
    let loaded = told_record(&session);
    let mut read = |messages: &[ServerMessage]| {
        let numbers = (rules(), &loaded.creatures);
        walker.read(messages, numbers, (&templates(), None))
    };
    assert_eq!(read(&loaded.record.messages[known..]), Ok(None));
    let over = whole(&loaded);
    assert!(over.walker.is_none() && !over.moves[0].open());
    // So is one that tells anything else: another command, a snapshot (a seat taken again), a
    // reveal of no step's.
    let start = snapshot(loaded.first().unwrap());
    let reveal = (loaded.record.messages.iter())
        .find(|m| matches!(m, ServerMessage::GameReveal { .. }))
        .unwrap();
    for other in [stop(), start, reveal.clone()] {
        assert_eq!(read(&[other]), Ok(None));
    }
    // What a step's command tells besides changes nothing of the map.
    let quiet = [
        ServerMessage::GameDecision {
            n: 70,
            decision: Some(Decision::Walk { hero }),
        },
        ServerMessage::GameFacts {
            n: 71,
            facts: Vec::new(),
        },
        ServerMessage::GameArmies {
            n: 72,
            armies: Vec::new(),
        },
        ServerMessage::GameDetails {
            n: 73,
            details: Vec::new(),
        },
        ServerMessage::GameQuests {
            n: 74,
            quests: Vec::new(),
        },
        turn(),
    ];
    assert_eq!(read(&quiet), Ok(Some(Vec::new())));
    // Pictures that do not read are refused.
    let ServerMessage::GameReveal { n, reveal } = reveal else {
        panic!("a reveal");
    };
    let mut broken = reveal.clone();
    for picture in &mut broken.adventure.pictures.objects {
        picture.4 = u32::MAX;
    }
    let told = [
        events(vec![step(hero, 5, 900)]),
        ServerMessage::GameReveal {
            n: *n,
            reveal: broken,
        },
    ];
    assert!(matches!(read(&told), Err(engine::Refused::Told(_))));
}

#[test]
fn a_streamed_walk_s_last_step_not_paid_ends_it_and_a_stop_before_it_does_not_read_as_one() {
    // MCL-Q189 (a): the third step by the host's own, the points left gone with it; none left before
    // it, nothing is told of it; its owner's stop there leaves them.
    let g = game();
    let red = red_hero(&g);
    let to_the_try = |last: u32| {
        let mut messages = begun(red);
        messages.extend([events(vec![step(red, 8, last), left(red, last)]), turn()]);
        messages
    };
    let ended = |last: u32, told: Vec<ServerMessage>| {
        let mut messages = to_the_try(last);
        messages.extend(told);
        messages.push(turn());
        read(&g, messages).moves[0].clone()
    };
    let over = |points: &[u32]| {
        let told = points.iter().map(|&n| left(red, n));
        events(core::iter::once(CLOSED).chain(told).collect())
    };
    for (last, end) in [(80, over(&[0])), (0, over(&[]))] {
        let walk = ended(last, vec![end]);
        let told = stream(&walk);
        assert_eq!((told.told, told.open, told.halted), (2, false, false));
        assert_eq!((walk.stops, walk.halt), (Some(2), Some(Halt::Unpaid)));
        assert!(!walk.beside());
        let last = i32::try_from(last).unwrap();
        assert_eq!(walk.points, [Some(1900), Some(last), Some(0)]);
    }
    for last in [80, 0] {
        let walk = ended(last, vec![stop(), over(&[])]);
        assert_eq!((walk.halted(), walk.halt), (Some(2), None), "{last}");
        assert!(!walk.beside());
        assert_eq!(walk.points[2], None);
    }
    // Still to come.
    let open = read(&g, to_the_try(80)).moves[0].clone();
    assert_eq!(
        (stream(&open).open, open.stops, open.halt),
        (true, None, None)
    );
}
