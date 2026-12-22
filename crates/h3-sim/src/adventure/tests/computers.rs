//! The env's computer seats (E31 T5c, AI-Q62; `AdventureEnv::with_computers`) on the committed
//! town map `fixtures/maps/e09-towns-36.h3m` (Red and Blue, each with towns and heroes), made
//! endless as `h3_sim::computer::play`'s games: every seat hosted plays `play`'s game; a computer
//! seat plays between an outside seat's steps, its commands journaled; forks play on alike; a
//! computer seat never steps from outside; a reset plays a computer's start, journaled. The seats
//! play the variant the env names (E31 T6f2): the fair one's game is `play`'s fair game. A battle
//! with no outside seat's player in it is decided at its start in `faithful` (GAM-BAT-018).

use h3_game::{GameEvent, NoopSink};

use super::towns::town_setup;
use super::*;
use crate::computer::{Host, Variant, play};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The town map's env at difficulty 1 with `seats` its faithful computer seats, endless, to day
/// `days`.
fn hosted(seed: u64, days: u32, seats: &[Seat]) -> AdventureEnv {
    hosted_in(Variant::Faithful, seed, days, seats)
}

/// [`hosted`] with the seats in `variant`.
fn hosted_in(variant: Variant, seed: u64, days: u32, seats: &[Seat]) -> AdventureEnv {
    AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), seed, days)
        .unwrap()
        .endless()
        .with_computers(seats, variant, seed)
        .unwrap()
}

/// What a journal told: each command applied with its actor.
type Told = Vec<(Actor, GameCommand)>;

/// Steps every outside seat with the random agent (its stream of `seed`) until none is to move,
/// each step journaled into `told`; returns the seats that moved.
fn run(env: &mut AdventureEnv, seed: u64, told: &mut Told) -> Vec<Seat> {
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    let mut moved = Vec::new();
    loop {
        let Some(seat) = env.to_move().next() else {
            return moved;
        };
        let action = choose(env, seat, &mut rng);
        let mut journal = |_: &GameState, actor, command| told.push((actor, command));
        env.step_journaled(seat, action, &mut NoopSink, &mut journal)
            .unwrap();
        if !moved.contains(&seat) {
            moved.push(seat);
        }
    }
}

// covers: CPU-TRN-001, CPU-TRN-007
#[test]
fn every_seat_hosted_plays_the_game_play_plays() {
    for variant in [Variant::Faithful, Variant::Fair] {
        every_seat_hosted_plays(variant);
    }
}

/// [`every_seat_hosted_plays_the_game_play_plays`] in `variant`.
fn every_seat_hosted_plays(variant: Variant) {
    let seats = [Seat::Player(RED), Seat::Player(BLUE), Seat::Neutral];
    let env = hosted_in(variant, 5, 3, &seats);
    let host = env.host();
    assert!(
        seats
            .iter()
            .all(|&seat| { host.and_then(|host| host.variant_of(seat)) == Some(variant) })
    );
    // No outside seat: the env played the game to its day limit at its build.
    assert!(env.is_done());
    assert_eq!(env.to_move().next(), None);
    assert_eq!(env.fault(), None);
    assert_eq!(env.day(), 4);
    assert_eq!(
        env.host().map(|h| h.seats().collect()),
        Some(seats.to_vec())
    );
    assert!(
        [RED, BLUE]
            .iter()
            .all(|&p| env.state().human(p) == Some(false))
    );
    // `play`'s game of the same setup (every player a computer) and seed.
    let mut setup = GameSetup::clone(&town_setup(&FAITHFUL, 1));
    for player in &mut setup.players {
        player.human = false;
    }
    let state = GameState::new(&FAITHFUL, &setup, 5).unwrap().endless();
    let played = play(&FAITHFUL, state, 5, 3, true, variant).unwrap();
    assert_eq!(env.state_hash(), played.hash, "{variant:?}");
    assert_eq!(
        Host::every(5, 2, variant).seats().collect::<Vec<_>>(),
        seats
    );
}

// covers: CPU-TRN-001
#[test]
fn a_computer_seat_plays_between_the_outside_seats_steps_and_is_journaled() {
    let mut env = hosted(7, 4, &[Seat::Player(BLUE), Seat::Neutral]);
    let human = town_setup(&FAITHFUL, 1).players[0].human;
    assert_eq!(env.state().human(RED), Some(human));
    assert_eq!(env.state().human(BLUE), Some(false));
    // Red moves first: the build played nothing.
    assert_eq!(env.steps(), 0);
    let start = env.state().clone();
    let mut told = Vec::new();
    // Only Red is to move from outside, Blue's turns played inside Red's steps.
    assert_eq!(run(&mut env, 7, &mut told), [Seat::Player(RED)]);
    assert!(env.is_done());
    assert_eq!(env.fault(), None);
    assert_eq!(env.day(), 5);
    let ends = |player| {
        let turn = (Actor::Player(player), GameCommand::EndTurn);
        told.iter().filter(|&told| *told == turn).count()
    };
    assert_eq!((ends(RED), ends(BLUE)), (4, 4));
    // The journal holds every command: applied to the start, it is the game.
    let mut state = start;
    for (actor, command) in told {
        apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
    }
    assert_eq!(state.state_hash(), env.state_hash());
}

/// The town map played from `seed` to day 7, `seats` hosted and the others the random agent: the
/// battles told as (hidden, over in the command that started them) and the battle commands given.
fn fought(rules: &GameRuleset, seed: u64, seats: &[Seat]) -> (Vec<(bool, bool)>, usize) {
    let mut env = AdventureEnv::new(rules.clone(), town_setup(rules, 1), seed, 7)
        .unwrap()
        .endless()
        .with_computers(seats, Variant::Faithful, seed)
        .unwrap();
    let mut events: Vec<GameEvent> = Vec::new();
    let mut commands = 0;
    let mut journal = |_: &GameState, _, command| {
        commands += usize::from(matches!(command, GameCommand::Battle(_)))
    };
    env.reset_journaled(seed, &mut events, &mut journal)
        .unwrap();
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    loop {
        let Some(seat) = env.to_move().next() else {
            break;
        };
        let action = choose(&env, seat, &mut rng);
        env.step_journaled(seat, action, &mut events, &mut journal)
            .unwrap();
    }
    assert_eq!(env.fault(), None);
    let mut battles = Vec::new();
    for (i, event) in events.iter().enumerate() {
        if let GameEvent::BattleStarted { hidden, .. } = event {
            let next = events.get(i + 1);
            let over = matches!(next, Some(GameEvent::BattleEnded { .. }));
            battles.push((*hidden, over));
        }
    }
    (battles, commands)
}

/// GAM-BAT-018 (`AI-QUIRK-7`) in the env: with every seat hosted no battle is fought in
/// `faithful`, each decided where it started, and every one is fought in `strict-fixed`; a game
/// of outside seats alone, whose players the map marks human, fights all of its battles in both.
#[test]
fn hosted_seats_battles_are_decided_in_faithful_and_an_outside_seat_s_fought() {
    let every = [Seat::Player(RED), Seat::Player(BLUE), Seat::Neutral];
    let (decided, commands) = fought(&FAITHFUL, 5, &every);
    assert!(!decided.is_empty());
    assert!(decided.iter().all(|&battle| battle == (true, true)));
    assert_eq!(commands, 0);
    let (battles, commands) = fought(&STRICT, 5, &every);
    assert!(!battles.is_empty());
    assert!(battles.iter().all(|&(hidden, over)| hidden && !over));
    assert!(commands > 0);
    for rules in [&*FAITHFUL, &*STRICT] {
        let setup = town_setup(rules, 1);
        assert!(setup.players.iter().all(|player| player.human));
        let games: Vec<_> = (0..4).map(|seed| fought(rules, seed, &[])).collect();
        assert!(games.iter().any(|(battles, _)| !battles.is_empty()));
        for (battles, commands) in games {
            assert!(battles.iter().all(|&battle| battle == (false, false)));
            assert!(battles.is_empty() || commands > 0);
        }
    }
}

#[test]
fn a_fork_of_a_hosted_env_plays_on_alike() {
    // The neutral seat outside: the random agent plays a monster's side.
    let mut env = hosted(9, 3, &[Seat::Player(BLUE)]);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    while env.day() < 2 {
        let seat = env.to_move().next().unwrap();
        assert_ne!(seat, Seat::Player(BLUE));
        let action = choose(&env, seat, &mut rng);
        env.step(seat, action).unwrap();
    }
    let mut fork = env.fork();
    assert_eq!(fork.host(), env.host());
    let (mut a, mut b) = (Vec::new(), Vec::new());
    run(&mut env, 10, &mut a);
    run(&mut fork, 10, &mut b);
    assert_eq!(a, b);
    assert_eq!(fork.state_hash(), env.state_hash());
    assert_eq!(fork.host(), env.host());
    assert!(fork.host().unwrap().memory(BLUE).is_some());
    assert_eq!(fork.host().unwrap().memory(RED), None);
}

#[test]
fn a_computer_seat_never_steps_from_outside() {
    let mut env = hosted(1, 2, &[Seat::Player(BLUE)]);
    let (hash, steps) = (env.state_hash(), env.steps());
    let refused = env.step_command(BLUE, GameCommand::EndTurn, &mut NoopSink);
    assert_eq!(refused, Err(StepError::Hosted));
    assert_eq!(env.step(BLUE, Action::end_turn()), Err(StepError::Hosted));
    assert_eq!((env.state_hash(), env.steps()), (hash, steps));
    assert!(env.to_move().all(|seat| seat == Seat::Player(RED)));
    // A player the game does not have.
    let env = AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 1, 2).unwrap();
    let error = env
        .with_computers(&[Seat::Player(PlayerId::new(2))], Variant::Faithful, 1)
        .unwrap_err();
    assert_eq!(error, SeatsError::Player(PlayerId::new(2)));
    assert_eq!(error.to_string(), "no player 2 in the game");
    let difficulty = SeatsError::Setup(h3_game::GameSetupError::Difficulty(9));
    assert_eq!(difficulty.to_string(), "setup: Difficulty(9)");
    // No seats: every seat outside, as before.
    let plain = AdventureEnv::new(FAITHFUL.clone(), town_setup(&FAITHFUL, 1), 1, 2).unwrap();
    let hash = plain.state_hash();
    let plain = plain.with_computers(&[], Variant::Faithful, 1).unwrap();
    assert_eq!((plain.host(), plain.state_hash()), (None, hash));
    assert_eq!(plain.to_move().next(), Some(Seat::Player(RED)));
}

#[test]
fn a_reset_plays_a_computers_start_journaled() {
    let seats = [Seat::Player(RED), Seat::Neutral];
    let mut env = hosted(3, 2, &seats);
    // Red's day-1 turn was played at the build: Blue is to move.
    assert_eq!(env.to_move().collect::<Vec<_>>(), [Seat::Player(BLUE)]);
    assert_eq!(env.steps(), 0);
    let mut told = Vec::new();
    let mut journal = |_: &GameState, actor, command| told.push((actor, command));
    env.reset_journaled(4, &mut NoopSink, &mut journal).unwrap();
    assert_eq!(env.to_move().collect::<Vec<_>>(), [Seat::Player(BLUE)]);
    assert_eq!(
        told.last(),
        Some(&(Actor::Player(RED), GameCommand::EndTurn))
    );
    assert!(told.iter().all(|(actor, _)| *actor != Actor::Player(BLUE)));
    // The same seed's reset plays the same start, its memory fresh at each.
    let journaled = env.fork();
    env.reset(4).unwrap();
    assert_eq!(env.state_hash(), journaled.state_hash());
    assert_eq!(env.host(), journaled.host());
    let fresh = hosted(4, 2, &seats);
    assert_eq!(fresh.state_hash(), env.state_hash());
    assert_eq!(fresh.host(), env.host());
}
