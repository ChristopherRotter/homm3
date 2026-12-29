//! Tests of the goals' environment (E13 T3) on the committed generated maps under the original
//! packs: the first row's game is the fair computer player's, a fork at a question plays on
//! alike, any answers play to an end, the seats' kinds, the refusals and the outcomes.

use h3_game::computer::OWN;
use h3_game::{Actor, GameCommand, LossKind};
use proptest::prelude::*;

use super::*;
use crate::computer::tests::{FAITHFUL, MAPS, any_row, gift, random_towns, setup};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// The difficulty the agent is judged at (E13 decision 12).
const HARD: u8 = 2;

type Commands = Vec<(Actor, GameCommand)>;

/// The set of `players`.
fn set(players: &[PlayerId]) -> Players {
    (players.iter()).fold(Players::NONE, |set, &player| set.with(player))
}

/// The env of `setup` to its first question, and its commands to there.
fn begun(setup: &Arc<GameSetup>, learners: Players, seed: u64, days: u32) -> (GoalEnv, Commands) {
    let mut commands = Vec::new();
    let mut journal = |_: &GameState, actor, command| commands.push((actor, command));
    let env = GoalEnv::journaled(
        FAITHFUL.clone(),
        Arc::clone(setup),
        learners,
        seed,
        days,
        &mut journal,
    );
    (env.unwrap(), commands)
}

/// `env` played to its end with the rows `row` gives for their number, its commands added to
/// `commands`: it never faults, asks its learners alone, and counts its questions and commands.
fn finished(env: &mut GoalEnv, commands: &mut Commands, mut row: impl FnMut(usize) -> usize) {
    while let Some(player) = env.asked() {
        assert!(!env.is_done() && env.learners().contains(player));
        assert!(env.outcome(player).is_none());
        let rows = env.question().unwrap().rows();
        let asked = env.questions(player);
        let mut journal = |_: &GameState, actor, command| commands.push((actor, command));
        env.step_journaled(row(rows), &mut journal).unwrap();
        assert_eq!(env.questions(player), asked + 1);
    }
    assert!(env.is_done() && env.question().is_none());
    assert_eq!(env.fault(), None);
    assert_ne!(env.truncated(), env.result().is_some());
    assert_eq!(commands.len(), usize::try_from(env.commands()).unwrap());
    assert_eq!(env.step(OWN), Err(StepError::EpisodeOver));
}

/// The fair computer players' game of `setup`, `humans` marked human, to the end of day `days` or
/// its own: its commands and its state's hash.
fn hosted(setup: &GameSetup, humans: Players, seed: u64, days: u32) -> (Commands, u64) {
    let mut setup = setup.clone();
    for (index, player) in (0..=u8::MAX).zip(&mut setup.players) {
        player.human = humans.contains(PlayerId::new(index));
    }
    let mut state = GameState::new(&FAITHFUL, &setup, seed).unwrap();
    let mut host = Host::every(seed, state.players(), Variant::Fair);
    let mut commands = Vec::new();
    while !state.is_over() && state.day() <= days {
        let (actor, command) = host.next(&state, &FAITHFUL).unwrap();
        apply(&mut state, &FAITHFUL, actor, command.clone(), &mut NoopSink).unwrap();
        commands.push((actor, command));
    }
    (commands, state.state_hash())
}

/// The env's game of the first row against the host's.
fn first_row_is_the_host_s(setup: GameSetup, learners: Players, seed: u64, days: u32) -> GoalEnv {
    let setup = Arc::new(setup);
    let (mut env, mut commands) = begun(&setup, learners, seed, days);
    finished(&mut env, &mut commands, |_| OWN);
    let (fair, hash) = hosted(&setup, learners, seed, days);
    let first = commands.iter().zip(&fair).position(|(a, b)| a != b);
    assert_eq!(first.map(|at| (at, &commands[at], &fair[at])), None);
    assert_eq!((commands.len(), env.state_hash()), (fair.len(), hash));
    env
}

// covers: CPU-TRN-007
#[test]
fn a_learner_that_takes_the_first_row_plays_the_fair_computer_player_s_game() {
    // Each side the learner's, both (a game of self-play), and none: the fair players' own game.
    let seats: [&[PlayerId]; 5] = [&[RED, BLUE], &[RED], &[BLUE], &[RED, BLUE], &[]];
    for (map, learners) in seats.into_iter().enumerate() {
        let env = first_row_is_the_host_s(setup(map, HARD), set(learners), 5, 7);
        for player in [RED, BLUE] {
            let asked = env.questions(player) > 0;
            assert_eq!(asked, learners.contains(&player), "{player:?} on map {map}");
        }
    }
}

#[test]
fn a_fork_at_a_question_plays_on_as_the_env_and_leaves_it_alone() {
    let setup = Arc::new(setup(1, HARD));
    let (mut env, mut commands) = begun(&setup, set(&[RED, BLUE]), 9, 10);
    let mut row = any_row(9);
    for _ in 0..25 {
        let rows = env.question().unwrap().rows();
        let mut journal = |_: &GameState, actor, command| commands.push((actor, command));
        env.step_journaled(row(rows), &mut journal).unwrap();
    }
    let (question, hash) = (env.question().unwrap().clone(), env.state_hash());
    let mut fork = env.fork();
    let mut forked = commands.clone();
    finished(&mut fork, &mut forked, any_row(1));
    assert_eq!((env.question(), env.state_hash()), (Some(&question), hash));
    finished(&mut env, &mut commands, any_row(1));
    assert_eq!(commands, forked);
    assert_eq!(env.state_hash(), fork.state_hash());
    assert_ne!(env.state_hash(), hash);
}

#[test]
fn a_refused_row_changes_nothing_and_an_unknown_learner_is_refused() {
    let setup = Arc::new(setup(1, HARD));
    let (mut env, _) = begun(&setup, set(&[RED]), 2, 3);
    let (host, hash) = (env.host.clone(), env.state_hash());
    let rows = env.question().unwrap().rows();
    assert_eq!(env.step(rows), Err(StepError::NoSuchRow(rows)));
    assert_eq!((&env.host, env.state_hash()), (&host, hash));
    assert_eq!((env.asked(), env.questions(RED)), (Some(RED), 0));
    // The host refuses an answer no seat was asked for: an agent's, another's, none's.
    let mut answer = |agents, player| {
        let answer = Some((player, OWN));
        let refused = (env.host).next_or_ask(&env.state, &FAITHFUL, agents, answer);
        refused.unwrap_err()
    };
    assert_eq!(answer(set(&[RED, BLUE]), BLUE), AnswerError::NotAsked);
    assert_eq!(answer(set(&[BLUE]), RED), AnswerError::NotAsked);
    assert_eq!(answer(set(&[RED]), PlayerId::new(7)), AnswerError::NotAsked);
    assert_eq!(env.host, host);
    // A faithful seat is asked nothing.
    let mut faithful = Host::every(2, 2, Variant::Faithful);
    let next = faithful.next_or_ask(&env.state, &FAITHFUL, set(&[RED]), None);
    assert!(matches!(next, Ok(Some(Next::Command(..)))), "{next:?}");
    let third = PlayerId::new(2);
    let refused = GoalEnv::new(FAITHFUL.clone(), setup, set(&[RED, third]), 2, 3);
    assert_eq!(refused.unwrap_err(), SeatsError::Player(third));
}

#[test]
fn a_learner_s_player_is_human_and_any_other_a_computer_whatever_the_setup_says() {
    let mut setup = setup(1, HARD);
    setup.players[0].human = false;
    setup.players[1].human = true;
    let setup = Arc::new(setup);
    let (env, _) = begun(&setup, set(&[RED]), 2, 1);
    let humans = [RED, BLUE].map(|player| env.state.human(player));
    assert_eq!(humans, [Some(true), Some(false)]);
    // The caller's setup stays as it was.
    assert!(setup.players[1].human && !setup.players[0].human);
}

/// The town map's setup, `loser` with no town and no hero left.
fn beaten(loser: PlayerId) -> GameSetup {
    let mut setup = setup(1, HARD);
    setup.heroes.retain(|hero| hero.owner != loser);
    // Its main town would generate one.
    setup.players[loser.index()].start.main_town = None;
    for object in &mut setup.map.objects {
        if object.owner == Some(loser) {
            object.owner = None;
        }
    }
    setup
}

#[test]
fn an_outcome_is_each_player_s_win_loss_or_draw() {
    use Outcome::{Drawn, Lost, Won};
    let both = |env: &GoalEnv| [RED, BLUE].map(|player| env.outcome(player).unwrap());
    // Beaten at the first check: the learner's opponent, then the learner.
    let (mut env, mut commands) = begun(&Arc::new(beaten(BLUE)), set(&[RED]), 4, 3);
    finished(&mut env, &mut commands, |_| OWN);
    assert_eq!((both(&env), env.truncated()), ([Won, Lost], false));
    let (mut env, mut commands) = begun(&Arc::new(beaten(RED)), set(&[RED]), 4, 3);
    finished(&mut env, &mut commands, |_| OWN);
    assert_eq!((both(&env), env.truncated()), ([Lost, Won], false));
    assert_eq!(env.outcome(PlayerId::new(2)), None);
    // Ends without a winner: the one beaten lost, the other drew; a special loss is its team's;
    // the days run out on nobody's loss.
    let judged = |env: &GoalEnv, why| {
        let result = GameResult { winner: None, why };
        [RED, BLUE].map(|player| outcome_of(&env.state, result, player))
    };
    assert_eq!(judged(&env, EndReason::NoHumanLeft), [Lost, Drawn]);
    let special = EndReason::Lost {
        loss: LossKind::Town,
        player: BLUE,
    };
    let (mut env, mut commands) = begun(&Arc::new(setup(1, HARD)), set(&[RED]), 4, 1);
    assert_eq!(judged(&env, special), [Drawn, Lost]);
    assert_eq!(judged(&env, EndReason::TimeOut), [Drawn, Drawn]);
    // Cut at the day limit.
    finished(&mut env, &mut commands, |_| OWN);
    assert_eq!(
        (both(&env), env.truncated(), env.day()),
        ([Drawn, Drawn], true, 2)
    );
    // Without a limit a game ends by its rules: the duel's players, who start without a town.
    let (mut env, mut commands) = begun(&Arc::new(setup(0, HARD)), set(&[RED]), 4, 0);
    finished(&mut env, &mut commands, |_| OWN);
    assert!(env.result().is_some());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    // covers: CPU-TRN-007
    #[test]
    fn any_answers_play_random_towns_to_an_end_and_the_first_row_the_fair_computer_player_s_game(
        map in 1..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
        learners in 1_u8..4,
        own in any::<bool>(),
        built in proptest::collection::vec(any::<u64>(), 1..6),
        garrisons in proptest::collection::vec(
            proptest::collection::vec((1_u8..=7, any::<bool>(), 1_u32..40), 0..5),
            1..6,
        ),
        gifts in proptest::collection::vec(gift(), 8),
    ) {
        let setup = random_towns(map, difficulty, &built, &garrisons, &gifts);
        prop_assume!(GameState::new(&FAITHFUL, &setup, seed).is_ok());
        let learners = [RED, BLUE].into_iter().filter(|p| learners >> p.raw() & 1 != 0);
        let learners = set(&learners.collect::<Vec<_>>());
        if own {
            first_row_is_the_host_s(setup, learners, seed, days);
        } else {
            let (mut env, mut commands) = begun(&Arc::new(setup), learners, seed, days);
            finished(&mut env, &mut commands, any_row(seed));
        }
    }
}
