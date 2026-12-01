//! The env's terminal (E10 T6b; design note `E10-design.md` §16): the env's games end by the rules
//! (GAM-END-001 to -007), a step reports each defeat and the game's result, a defeated or ended
//! seat is never to move, a reset starts a fresh game; the fixtures' switch keeps a game endless
//! (E10 decision 26).

use h3_game::{DefeatReason, EndReason, GameEvent, GameResult, PlayerSetup, legal_commands};

use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const TAN: PlayerId = PlayerId::new(2);

/// The duel's env by the rules (its two players start with heroes and no town).
fn plain(setup: &Arc<GameSetup>, seed: u64, max_days: u32) -> AdventureEnv {
    AdventureEnv::new(FAITHFUL.clone(), Arc::clone(setup), seed, max_days).unwrap()
}

/// The first seat to move.
fn next(e: &AdventureEnv) -> Option<Seat> {
    e.to_move().next()
}

/// The duel with a third player, Tan, who holds nothing: the first checked command defeats it
/// (GAM-END-001), and the game goes on with the other two.
fn with_tan() -> Arc<GameSetup> {
    let mut setup = (**DUEL_SETUP).clone();
    let human = setup.players[0].human;
    setup.players.push(PlayerSetup {
        colour: 2,
        human,
        team: 2,
        start: Default::default(),
    });
    Arc::new(setup)
}

/// Every mask of `seat` and its step once the episode is over: empty, and refused changing
/// nothing.
fn check_over(e: &mut AdventureEnv) {
    assert!(e.is_done());
    assert_eq!(e.to_move().count(), 0);
    for seat in [Seat::Player(RED), Seat::Player(BLUE), Seat::Neutral] {
        let mut mask = [true; ENTRY_COUNT];
        e.legal_mask(seat, &mut mask);
        assert!(mask.iter().all(|&legal| !legal), "{seat:?}");
    }
    let hash = e.state_hash();
    let mut events: Vec<GameEvent> = Vec::new();
    assert_eq!(
        e.step_with(RED, Action::end_turn(), &mut events),
        Err(StepError::EpisodeOver)
    );
    assert_eq!(
        e.step_command(BLUE, GameCommand::EndTurn, &mut events),
        Err(StepError::EpisodeOver)
    );
    assert_eq!((e.state_hash(), events.len()), (hash, 0));
}

/// The duel played by `EndTurn` alone (GAM-END-002's timeline, survey `E10-teams.md` §2 (a)):
/// both players set 7 days at their first turn's check, Red's run out first, and the check at
/// Blue's day-7 start (Blue is human) defeats Red (`DaysOut`); Blue, the one team left with a
/// human, wins by conquest (GAM-END-004) in the same step: the episode's terminal, not a
/// truncation, with Red's defeat; then nobody moves and every step is refused.
#[test]
fn the_episode_ends_with_the_game_and_reports_the_defeat() {
    let mut e = plain(&DUEL_SETUP, 1, 0);
    assert!(!e.state().is_endless());
    assert!(e.state().human(BLUE).unwrap());
    let mut events = Vec::new();
    let mut steps = Vec::new();
    while let Some(seat) = next(&e) {
        steps.push(e.step_with(seat, Action::end_turn(), &mut events).unwrap());
    }
    let (last, before) = steps.split_last().unwrap();
    let running = StepResult {
        done: false,
        truncated: false,
        result: None,
        defeated: Players::NONE,
    };
    assert!(before.iter().all(|&r| r == running), "{before:?}");
    let result = GameResult {
        winner: e.state().team(BLUE),
        why: EndReason::Conquest,
    };
    assert_eq!(
        *last,
        StepResult {
            done: true,
            truncated: false,
            result: Some(result),
            defeated: Players::NONE.with(RED),
        }
    );
    // Red's seven own turns: its seventh End Turn is the last step, on day 7.
    assert_eq!((steps.len(), e.day(), e.steps()), (13, 7, 13));
    assert_eq!(e.result(), Some(result));
    assert_eq!(
        e.state().defeated(RED).map(|d| (d.day, d.why)),
        Some((7, DefeatReason::DaysOut))
    );
    assert_eq!(e.state().defeated(BLUE), None);
    let days: Vec<u8> = (events.iter())
        .filter_map(|event| match *event {
            GameEvent::DaysLeft { player, days } if player == RED => Some(days),
            _ => None,
        })
        .collect();
    assert_eq!(days, [6, 5, 4, 3, 2, 1]);
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    assert!(legal_commands(e.state(), e.rules(), Actor::Player(BLUE)).is_empty());
    check_over(&mut e);
    // A reset starts a fresh game: nobody defeated, Red to move, the next defeat told anew.
    e.reset(1).unwrap();
    assert!(!e.is_done() && e.result().is_none() && e.steps() == 0);
    assert_eq!(e.state().defeated(RED), None);
    assert_eq!(e.to_move().collect::<Vec<_>>(), [Seat::Player(RED)]);
    let mut last = None;
    while let Some(seat) = next(&e) {
        last = Some(e.step(seat, Action::end_turn()).unwrap());
    }
    assert_eq!(last.map(|r| r.defeated), Some(Players::NONE.with(RED)));
}

/// The day limit is a truncation, not the game's end: no result, nobody defeated.
#[test]
fn the_day_limit_truncates_before_the_end() {
    let mut e = plain(&DUEL_SETUP, 1, 3);
    let mut last = None;
    while let Some(seat) = next(&e) {
        last = Some(e.step(seat, Action::end_turn()).unwrap());
    }
    assert_eq!(
        last,
        Some(StepResult {
            done: true,
            truncated: true,
            result: None,
            defeated: Players::NONE,
        })
    );
    assert_eq!((e.day(), e.result()), (4, None));
    check_over(&mut e);
}

/// A player defeated while the game goes on (Tan, holding nothing, at the first checked command)
/// is told once, at that step, and is never to move again; its defeat survives a fork.
#[test]
fn a_defeated_seat_is_never_to_move() {
    let setup = with_tan();
    let mut e = plain(&setup, 1, 0);
    assert_eq!(e.to_move().collect::<Vec<_>>(), [Seat::Player(RED)]);
    let first = e.step(RED, Action::end_turn()).unwrap();
    assert_eq!(first.defeated, Players::NONE.with(TAN));
    assert!(!first.done && first.result.is_none());
    assert_eq!(
        e.state().defeated(TAN).map(|d| d.why),
        Some(DefeatReason::NoHeroNoTown)
    );
    let fork = e.fork();
    let mut agent = Rng::for_stream(7, StreamId::AGENT);
    let mut told = Players::NONE;
    while let Some(seat) = next(&e) {
        assert!(e.to_move().all(|s| s != Seat::Player(TAN)));
        let r = e.step(seat, choose(&e, seat, &mut agent)).unwrap();
        assert!(!r.defeated.contains(TAN), "told twice");
        told = r.defeated.iter().fold(told, Players::with);
    }
    assert!(e.result().is_some());
    // The game ends at a later defeat (one team left, or nobody), told at its step.
    assert!(!told.is_empty());
    for player in told.iter() {
        assert!(e.state().defeated(player).is_some());
    }
    assert_eq!(fork.state().defeated(TAN), e.state().defeated(TAN));
    let mut fork = fork;
    let next = fork.step(BLUE, Action::end_turn());
    assert_eq!(next.map(|r| r.defeated), Ok(Players::NONE));
}

/// Random play by the rules (E10 §17's properties, the env's side): at every step no seat to move
/// is defeated, each step's defeats are the state's new ones, and the episode ends with the game,
/// after which nothing is accepted.
#[test]
fn random_games_end_by_the_rules() {
    for seed in 1..=6 {
        let mut e = plain(&DUEL_SETUP, seed, 0);
        let mut agent = Rng::for_stream(seed, StreamId::AGENT);
        let mut before = Players::NONE;
        let mut last = None;
        while let Some(seat) = next(&e) {
            assert!(
                (e.to_move().filter_map(Seat::player)).all(|p| e.state().defeated(p).is_none())
            );
            let r = e.step(seat, choose(&e, seat, &mut agent)).unwrap();
            let now = (0..2)
                .map(PlayerId::new)
                .filter(|&p| e.state().defeated(p).is_some())
                .fold(Players::NONE, Players::with);
            let new =
                (now.iter().filter(|&p| !before.contains(p))).fold(Players::NONE, Players::with);
            assert_eq!(r.defeated, new, "seed {seed}");
            before = now;
            last = Some(r);
        }
        let last = last.unwrap();
        assert!(
            last.done && !last.truncated && last.result.is_some(),
            "{last:?}"
        );
        assert_eq!(last.result, e.result());
        check_over(&mut e);
    }
}

/// The fixtures' switch (E10 decision 26): an endless env's game defeats nobody and never ends,
/// and so do its resets' and forks' games.
#[test]
fn an_endless_env_plays_on() {
    let mut e = plain(&DUEL_SETUP, 1, 10).endless();
    assert!(e.state().is_endless());
    for _ in 0..2 {
        let mut last = None;
        while let Some(seat) = next(&e) {
            last = Some(e.step(seat, Action::end_turn()).unwrap());
        }
        assert_eq!(last.map(|r| (r.truncated, r.result)), Some((true, None)));
        assert_eq!((e.day(), e.state().defeated(RED)), (11, None));
        e.reset(2).unwrap();
        assert!(e.state().is_endless() && e.fork().state().is_endless());
    }
}

/// [`Players`]: a set of up to eight players.
#[test]
fn a_players_set_holds_up_to_eight() {
    let set = Players::NONE.with(PlayerId::new(1)).with(PlayerId::new(7));
    assert!(Players::NONE.is_empty() && !set.is_empty());
    assert!(set.contains(PlayerId::new(7)) && !set.contains(RED));
    assert_eq!(
        set.iter().collect::<Vec<_>>(),
        [PlayerId::new(1), PlayerId::new(7)]
    );
    assert_eq!(set.with(PlayerId::new(8)), set);
    assert!(!set.contains(PlayerId::new(8)));
    assert_eq!(Players::default(), Players::NONE);
}
