//! Tests of the walk in progress (F5; GAM-DEC-014, GAM-SYS-004, ADV-MOV-013; ADR-0017 point 13):
//! `Walk` takes the first step and holds the rest as its owner's decision, whose only answer is
//! `Stop`; the host's `Step`s take the rest and the last closes it, leaving what `MoveHero`
//! leaves; other players learn nothing of it but the steps they see.

use h3_adventure::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};

use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(0);

fn walk(path: &[Pos]) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::Walk {
        hero: HERO,
        path: path.to_vec(),
    })
}

fn move_hero(hero: HeroId, path: &[Pos]) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero,
        path: path.to_vec(),
    })
}

fn step(player: PlayerId) -> GameCommand {
    GameCommand::System(SystemCommand::Step { player })
}

/// `command` of `actor` applied: its events but the days without a town, or its error (the state
/// then unchanged and nothing told).
fn run(
    state: &mut GameState,
    rules: &GameRuleset,
    actor: Actor,
    command: GameCommand,
) -> Result<Vec<GameEvent>, GameCommandError> {
    let before = state.clone();
    let mut events = Vec::new();
    let result = apply(state, rules, actor, command, &mut events);
    if result.is_err() {
        assert!(events.is_empty());
        assert_eq!(*state, before);
    }
    result.map(|()| undated(events))
}

/// `events` without the walk's own (its opening, its close) and the movement told per command.
fn but_the_walks(events: Vec<GameEvent>) -> Vec<GameEvent> {
    moved(events)
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::WalkOpened { .. } | GameEvent::DecisionClosed { .. }
            )
        })
        .collect()
}

fn hero_at(state: &GameState) -> (Pos, u32) {
    let hero = state.adventure().hero(HERO).unwrap();
    (hero.pos, hero.movement)
}

// covers: GAM-DEC-014, GAM-SYS-004
#[test]
fn a_walk_is_its_owners_decision_until_its_last_step() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let path = [Pos::new(1, 0, 0), Pos::new(2, 0, 0), Pos::new(3, 0, 0)];
    let mut moved_state = state.clone();
    let red = Actor::Player(RED);
    let whole = run(&mut moved_state, &rules, red, move_hero(HERO, &path)).unwrap();
    let mut told = run(&mut state, &rules, red, walk(&path)).unwrap();
    // The first step, then the walk told to red alone; the rest held.
    assert!(told.contains(&GameEvent::WalkOpened {
        player: RED,
        hero: HERO,
    }));
    assert_eq!(hero_at(&state).0, path[0]);
    let walk_of = state.walk(RED).unwrap();
    assert_eq!(
        (walk_of.hero(), walk_of.path(), walk_of.len()),
        (HERO, &path[..], 3)
    );
    assert!(state.walk(BLUE).is_none() && state.has_decision(RED));
    // Its only answer is its stop, the default too; red's other commands wait for it, blue is
    // not held by it.
    assert_eq!(
        legal_commands(&state, &rules, red),
        [GameCommand::Answer(Answer::Stop)]
    );
    assert_eq!(default_answer(&state, &rules, RED), Some(Answer::Stop));
    for command in [GameCommand::EndTurn, move_hero(HERO, &[Pos::new(1, 1, 0)])] {
        let refused = run(&mut state, &rules, red, command);
        assert_eq!(refused, Err(GameCommandError::DecisionOpen));
    }
    let close = run(&mut state, &rules, red, GameCommand::Answer(Answer::Close));
    assert_eq!(close, Err(GameCommandError::WrongAnswer));
    let blue = run(
        &mut state,
        &rules,
        Actor::Player(BLUE),
        GameCommand::EndTurn,
    );
    assert_eq!(blue, Err(GameCommandError::NotYourTurn(BLUE)));
    assert_eq!(
        run(&mut state, &rules, red, step(RED)),
        Err(GameCommandError::SystemOnly)
    );
    // Red sees its walk, blue nothing of it.
    let seen = observe(&state, &rules, Viewer::Player(RED));
    assert_eq!(seen.decision, Some(DecisionView::Walk { hero: HERO }));
    assert_eq!(observe(&state, &rules, Viewer::Player(BLUE)).decision, None);
    let opened = GameEvent::WalkOpened {
        player: RED,
        hero: HERO,
    };
    assert_eq!(project(&opened, Viewer::Player(RED)), Some(opened));
    assert_eq!(project(&opened, Viewer::Player(BLUE)), None);
    // The host's steps: the second holds on, the last closes the walk.
    let second = run(&mut state, &rules, Actor::System, step(RED)).unwrap();
    assert_eq!(hero_at(&state).0, path[1]);
    assert!(state.walk(RED).is_some());
    let last = run(&mut state, &rules, Actor::System, step(RED)).unwrap();
    assert!(last.contains(&GameEvent::DecisionClosed { player: RED }));
    assert!(!state.has_decision(RED));
    // What the move leaves, but the walk's own events and the movement told per command.
    told.extend(second);
    told.extend(last);
    assert_eq!(but_the_walks(told), but_the_walks(whole));
    assert_eq!(state.state_hash(), moved_state.state_hash());
    assert!(state == moved_state);
    assert_eq!(
        run(&mut state, &rules, Actor::System, step(RED)),
        Err(GameCommandError::NoDecision)
    );
}

// covers: GAM-DEC-014, ADV-MOV-013
#[test]
fn a_stop_ends_the_walk_where_the_hero_stands() {
    let rules = rules();
    let path = [Pos::new(1, 0, 0), Pos::new(2, 0, 0), Pos::new(3, 0, 0)];
    let red = Actor::Player(RED);
    for system in [false, true] {
        let mut state = GameState::new(&rules, &setup(), 7).unwrap();
        run(&mut state, &rules, red, walk(&path)).unwrap();
        let held = state.state_hash();
        let left = hero_at(&state);
        // The player's stop, or the system's default answer when its time ran out.
        let (actor, stop) = if system {
            (
                Actor::System,
                GameCommand::System(SystemCommand::Answer { player: RED }),
            )
        } else {
            (red, GameCommand::Answer(Answer::Stop))
        };
        let events = run(&mut state, &rules, actor, stop).unwrap();
        assert_eq!(moved(events), [GameEvent::DecisionClosed { player: RED }]);
        assert_eq!(hero_at(&state), left);
        assert!(!state.has_decision(RED) && state.state_hash() != held);
        assert!(legal_commands(&state, &rules, red).contains(&GameCommand::EndTurn));
        assert_eq!(
            run(&mut state, &rules, red, GameCommand::Answer(Answer::Stop)),
            Err(GameCommandError::NoDecision)
        );
    }
}

// covers: GAM-DEC-014, GAM-SYS-004, ADV-MOV-013
#[test]
fn a_visit_from_beside_is_a_step_of_its_own_and_a_stop_leaves_it_unmade() {
    // Red's second hero stands on (3, 0): the walk's last step is the one onto (2, 0), the
    // meeting from there the next.
    let rules = rules();
    let mut setup = setup();
    setup.heroes.push(bystander(RED, Pos::new(3, 0, 0)));
    let path = [Pos::new(1, 0, 0), Pos::new(2, 0, 0), Pos::new(3, 0, 0)];
    let red = Actor::Player(RED);
    let start = GameState::new(&rules, &setup, 7).unwrap();
    let mut moved_state = start.clone();
    run(&mut moved_state, &rules, red, move_hero(HERO, &path)).unwrap();
    assert!(moved_state.meeting(RED).is_some());
    let mut state = start.clone();
    run(&mut state, &rules, red, walk(&path)).unwrap();
    run(&mut state, &rules, Actor::System, step(RED)).unwrap();
    assert_eq!(hero_at(&state).0, path[1]);
    assert!(state.walk(RED).is_some() && state.meeting(RED).is_none());
    // Stopped there: nobody met.
    let mut stopped = state.clone();
    let events = run(&mut stopped, &rules, red, GameCommand::Answer(Answer::Stop)).unwrap();
    assert_eq!(moved(events), [GameEvent::DecisionClosed { player: RED }]);
    assert_eq!(hero_at(&stopped), hero_at(&state));
    assert!(!stopped.has_decision(RED));
    // The host's next step makes the visit, the whole move's.
    run(&mut state, &rules, Actor::System, step(RED)).unwrap();
    assert!(state == moved_state);
    // One step and the visit: held too.
    let mut state = start;
    let near = [Pos::new(1, 1, 0), Pos::new(2, 0, 0), Pos::new(3, 0, 0)];
    run(&mut state, &rules, red, move_hero(HERO, &near[..1])).unwrap();
    run(&mut state, &rules, red, walk(&near[1..])).unwrap();
    assert_eq!(state.walk(RED).map(h3_adventure::WalkPlan::len), Some(1));
    run(&mut state, &rules, Actor::System, step(RED)).unwrap();
    assert!(state.meeting(RED).is_some());
}

// covers: GAM-DEC-014
#[test]
fn a_walk_that_ends_at_its_first_step_holds_nothing() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let mut moved_state = state.clone();
    let red = Actor::Player(RED);
    let path = [Pos::new(1, 0, 0)];
    let events = run(&mut state, &rules, red, walk(&path)).unwrap();
    let whole = run(&mut moved_state, &rules, red, move_hero(HERO, &path)).unwrap();
    assert_eq!(events, whole);
    assert!(state == moved_state && !state.has_decision(RED));
    let stepped = events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroStepped {
                    points: Some(_),
                    ..
                },
                ..
            })
        )
    });
    assert!(stepped);
}

// covers: ADV-MOV-006, GAM-SYS-004
#[test]
fn a_last_step_not_paid_is_told_to_nobody_but_its_points_to_their_owner() {
    // MCL-Q189 (a): the day's steps to and fro, then one more, which no points are left for.
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let mut moved_state = state.clone();
    let red = Actor::Player(RED);
    let steps = usize::try_from(hero_at(&state).1 / 100).unwrap();
    let tiles = [Pos::new(1, 0, 0), Pos::new(0, 0, 0)];
    let path: Vec<Pos> = (0..=steps).map(|i| tiles[i % 2]).collect();
    let listed = legal_commands(&state, &rules, red);
    assert!(!listed.contains(&move_hero(HERO, &path)));
    let whole = run(&mut moved_state, &rules, red, move_hero(HERO, &path)).unwrap();
    assert_eq!(hero_at(&moved_state), (path[steps - 1], 0));
    let mut told = run(&mut state, &rules, red, walk(&path)).unwrap();
    // The step not paid is one of the host's as well, the walk stopped before it another.
    for _ in 1..=steps {
        assert!(state.walk(RED).is_some());
        told.extend(run(&mut state, &rules, Actor::System, step(RED)).unwrap());
    }
    assert!(!state.has_decision(RED) && state == moved_state);
    assert_eq!(but_the_walks(told), but_the_walks(whole.clone()));
    // Blue sees the steps, not their points; the movement left is red's alone.
    let blue: Vec<GameEvent> = (whole.iter())
        .filter_map(|e| project(e, Viewer::Player(BLUE)))
        .collect();
    let steps_alone = blue.iter().all(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroStepped { points: None, .. },
                ..
            })
        )
    });
    assert!(blue.len() <= steps && steps_alone, "{blue:?}");
    let own = whole.iter().filter(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::MovementChanged { movement: 0, .. },
                ..
            })
        )
    });
    assert_eq!(own.count(), 1);
    // No points left: nothing more is tried.
    let refused = run(&mut state, &rules, red, move_hero(HERO, &path[steps..]));
    assert!(matches!(
        refused,
        Err(GameCommandError::Adventure(
            AdventureCommandError::TooFewPoints { step: 0, .. }
        ))
    ));
}

// covers: GAM-SYS-004
#[test]
fn the_hosts_step_needs_a_walk() {
    let rules = rules();
    let system = Actor::System;
    let red = Actor::Player(RED);
    // A player outside the game; no decision.
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let stranger = PlayerId::new(9);
    assert_eq!(
        run(&mut state, &rules, system, step(stranger)),
        Err(GameCommandError::UnknownPlayer(stranger))
    );
    assert_eq!(
        run(&mut state, &rules, system, step(RED)),
        Err(GameCommandError::NoDecision)
    );
    // A meeting of red's two heroes: not a walk.
    let mut meeting = setup();
    meeting.heroes.push(bystander(RED, Pos::new(1, 0, 0)));
    let mut state = GameState::new(&rules, &meeting, 7).unwrap();
    run(
        &mut state,
        &rules,
        red,
        move_hero(HERO, &[Pos::new(1, 0, 0)]),
    )
    .unwrap();
    assert!(state.meeting(RED).is_some());
    assert_eq!(
        run(&mut state, &rules, system, step(RED)),
        Err(GameCommandError::WrongAnswer)
    );
    // A battle with blue's hero on (2, 2).
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    run(
        &mut state,
        &rules,
        red,
        move_hero(HERO, &[Pos::new(1, 1, 0)]),
    )
    .unwrap();
    run(
        &mut state,
        &rules,
        red,
        move_hero(HERO, &[Pos::new(2, 2, 0)]),
    )
    .unwrap();
    assert!(state.battle(RED).is_some());
    assert_eq!(
        run(&mut state, &rules, system, step(RED)),
        Err(GameCommandError::BattleOpen)
    );
    // A stop answers a walk alone.
    let mut state = GameState::new(&rules, &meeting, 7).unwrap();
    run(
        &mut state,
        &rules,
        red,
        move_hero(HERO, &[Pos::new(1, 0, 0)]),
    )
    .unwrap();
    assert_eq!(
        run(&mut state, &rules, red, GameCommand::Answer(Answer::Stop)),
        Err(GameCommandError::WrongAnswer)
    );
}
