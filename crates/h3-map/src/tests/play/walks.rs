//! The walk in the plans (F5; GAM-DEC-014, GAM-SYS-004, ADV-MOV-013; ADR-0017 point 13): every
//! move the plans' random games make is walked too, from the same state: `Walk` followed by every
//! host's `Step` leaves the state (and its hash) and the events `MoveHero` left, but the walk's
//! own (its opening and close) and the movement told after each command; and the same walk
//! stopped after its first steps ends only where the hero may stand: short of the walk's end, the
//! path up to there is one `MoveHero` accepts, ending on the same tile; at its end, the whole
//! move's state; and since E12 T39 (ADV-MOV-016) one `FlyTo` leaves what the walk and its stop
//! leave, for a hero that flies, refused for any other; since E24's last task (L7) a visit from
//! beside is a host's step of its own, before which the walk may be stopped (a flight's stop there
//! visits). The first run (64 cases): 1 617 moves walked, 882 held, 3 113 host's steps; of
//! the stops 734 short of the end and 148 at it, 315 going on over water or objects first; it
//! found the game's end check after a held walk's commands (now skipped while a walk is in
//! progress, as after a move's).

use h3_game::SystemCommand;

use super::*;

/// What the walks of a set of games did.
#[derive(Debug, Default)]
struct Walked {
    /// The moves walked.
    moves: usize,
    /// The walks held after their first step.
    held: usize,
    /// The host's steps taken.
    steps: usize,
    /// The stops short of the walk's end.
    stopped: usize,
    /// The stops that took steps over water or objects to a stop node.
    run_on: usize,
    /// The stops whose next stop node was the walk's last step.
    ended: usize,
    /// The stops flown to in one command (E12 T39).
    flown: usize,
}

/// `events` without the walk's own (its opening and close) and what each command's end tells
/// (`MovementChanged`, told after each of a walk's commands, once after a move's; the game's
/// end check's days without a town, GAM-END-002, after the first command of a game).
fn but_the_walks(events: &[GameEvent]) -> Vec<GameEvent> {
    events
        .iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::WalkOpened { .. }
                    | GameEvent::DecisionClosed { .. }
                    | GameEvent::LastTownLost { .. }
                    | GameEvent::DaysLeft { .. }
                    | GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::MovementChanged { .. },
                        ..
                    })
            )
        })
        .cloned()
        .collect()
}

/// `command` of `actor` on `state`, its events appended to `events`.
fn applied(
    state: &mut GameState,
    rules: &GameRuleset,
    (actor, command): (Actor, GameCommand),
    events: &mut Vec<GameEvent>,
) -> Result<(), TestCaseError> {
    let result = apply(state, rules, actor, command.clone(), events);
    unglance(events);
    prop_assert!(result.is_ok(), "{:?}: {:?}", command, result);
    Ok(())
}

/// The move `(hero, path)` of `player` from `before`, which left `moved` and told `told`, walked
/// and stopped (case `n`).
fn check_walk(
    before: &GameState,
    rules: &GameRuleset,
    (player, hero, path): (PlayerId, HeroId, &[TilePos]),
    (moved, told): (&GameState, &[GameEvent]),
    n: usize,
    walked: &mut Walked,
) -> Result<(), TestCaseError> {
    let actor = Actor::Player(player);
    let walk = GameCommand::Adventure(AdventureCommand::Walk {
        hero,
        path: path.to_vec(),
    });
    let mut state = before.clone();
    let mut events = Vec::new();
    applied(&mut state, rules, (actor, walk.clone()), &mut events)?;
    walked.moves += 1;
    let Some(plan) = state.walk(player).cloned() else {
        // At most one step: the whole move at once.
        prop_assert_eq!(&state, moved);
        prop_assert_eq!(&events[..], told);
        return Ok(());
    };
    walked.held += 1;
    let beside = plan.visits_from_beside();
    prop_assert!(plan.len() + usize::from(beside) > 1 && plan.path() == path);
    let stopping = state.clone();
    // Every step the host's.
    let step = (
        Actor::System,
        GameCommand::System(SystemCommand::Step { player }),
    );
    while state.walk(player).is_some() {
        applied(&mut state, rules, step.clone(), &mut events)?;
        walked.steps += 1;
    }
    prop_assert_eq!(state.state_hash(), moved.state_hash());
    prop_assert_eq!(&state, moved);
    prop_assert_eq!(but_the_walks(&events), but_the_walks(told));
    // Stopped: at a pass node when the walk has one, else after a step of the case's.
    // (since E24's last task, L7, after its last step too where a visit from beside follows).
    let stops = plan.len() - usize::from(!beside);
    let stop = (1..plan.len())
        .find(|&taken| !plan.stands_after(taken))
        .unwrap_or(1 + n % stops);
    let mut state = stopping;
    for _ in 1..stop {
        applied(&mut state, rules, step.clone(), &mut Vec::new())?;
    }
    let mut events = Vec::new();
    let answer = (actor, GameCommand::Answer(Answer::Stop));
    applied(&mut state, rules, answer, &mut events)?;
    prop_assert!(state.walk(player).is_none());
    let taken = stop
        + events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::HeroStepped { .. },
                        ..
                    })
                )
            })
            .count();
    if taken > stop {
        walked.run_on += 1;
    }
    // E12 T39 (ADV-MOV-016): the walk and its stop in one command, a flyer's.
    let flies = before.hero(hero).zip(before.adventure().hero(hero));
    let flies = flies.is_some_and(|(details, on_map)| {
        let worn = h3_heroes::movement(details, rules.core()).flying;
        let cast = before.adventure().day_spells(hero).fly;
        on_map.boat.is_none() && (worn.is_some() || cast.is_some())
    });
    let mut flown = before.clone();
    let flight = GameCommand::Adventure(AdventureCommand::FlyTo {
        hero,
        path: path.to_vec(),
        stop: u32::try_from(stop - 1).unwrap(),
    });
    let result = apply(&mut flown, rules, actor, flight, &mut NoopSink);
    if flies {
        // A stop before the visit from beside leaves it unmade; the flight makes it.
        let left = if taken == plan.len() { moved } else { &state };
        walked.flown += 1;
        prop_assert_eq!(result, Ok(()));
        prop_assert_eq!(flown.state_hash(), left.state_hash());
        prop_assert_eq!(&flown, left);
    } else {
        let refused = GameCommandError::Adventure(AdventureCommandError::NotFlying);
        prop_assert_eq!(result, Err(refused));
        prop_assert_eq!(&flown, before);
    }
    if taken == plan.len() && !beside {
        // The next stop node was the walk's last step: its end as the whole move's.
        walked.ended += 1;
        prop_assert_eq!(&state, moved);
        return Ok(());
    }
    walked.stopped += 1;
    prop_assert!(plan.stands_after(taken));
    let at = state.adventure().hero(hero).map(|h| h.pos);
    prop_assert_eq!(at, Some(path[taken - 1]));
    // The path up to there is a move: it ends on a stop node.
    let mut probe = before.clone();
    let short = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero,
        path: path[..taken].to_vec(),
    });
    applied(&mut probe, rules, (actor, short), &mut Vec::new())?;
    prop_assert_eq!(probe.adventure().hero(hero).map(|h| h.pos), at);
    Ok(())
}

// covers: GAM-DEC-014, GAM-SYS-004, ADV-MOV-013, ADV-MOV-016
#[test]
fn the_plans_moves_walk_and_stop_as_they_move() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = (plan(), any::<bool>(), any::<u64>(), steps());
    let mut walked = Walked::default();
    for _ in 0..64 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        for (n, step) in steps.iter().enumerate() {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let (Ok(()), Actor::Player(player), Some((hero, path))) =
                (result, actor, as_move(&command))
            else {
                continue;
            };
            let walk = (player, hero, path);
            check_walk(&before, rules, walk, (&state, &events), n, &mut walked).unwrap();
        }
    }
    let w = &walked;
    eprintln!("{w:?}");
    assert!(w.held > 0 && w.steps > 0 && w.stopped > 0, "{w:?}");
    assert!(w.run_on > 0 && w.ended > 0 && w.flown > 0, "{w:?}");
}
