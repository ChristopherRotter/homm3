//! Tests of the adventure's commands through the game (E08 T7b): the game checks the turn, the
//! adventure the rest; its events become game events.

use h3_adventure::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, MAX_GAIN,
    ObjectSetup, TileMask, Viewers,
};
use h3_content::ResourceId;

use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

fn move_hero(hero: u16, path: &[Pos]) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.to_vec(),
    })
}

fn play(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    command: GameCommand,
) -> Result<Vec<GameEvent>, GameCommandError> {
    let mut events = Vec::new();
    let result = apply(state, rules, Actor::Player(player), command, &mut events);
    assert!(
        result.is_ok() || events.is_empty(),
        "a rejected command emitted events"
    );
    // E10 T4: but the days without a town (`undated`), told after the movement.
    result.map(|()| undated(events))
}

// covers: ADV-MOV-007
#[test]
fn a_move_goes_to_the_adventure_in_the_players_turn() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let (from, to) = (Pos::new(0, 0, 0), Pos::new(1, 0, 0));
    let events = play(&mut state, &rules, RED, move_hero(0, &[to])).unwrap();
    // The map is 4 × 4: both heroes' scouting explored all of it at the start.
    let both = Viewers::NONE.with(RED).with(BLUE);
    let hero = state.adventure().hero(HeroId::new(0)).unwrap();
    assert_eq!(
        events,
        vec![
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroStepped {
                    hero: HeroId::new(0),
                    from: Some(from),
                    to: Some(to),
                    seen_from: both,
                    seen_to: both,
                    // F5 (MCL-Q39 (a)): its points left after the step, to its owner alone.
                    points: Some(hero.movement),
                    owner: Viewers::NONE.with(RED),
                },
                seen_by: both,
            }),
            // Its points left, told last to its owner alone (SRV-Q26 (b)).
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::MovementChanged {
                    hero: HeroId::new(0),
                    movement: hero.movement,
                    max_movement: hero.max_movement,
                    can_move: hero.movement > 0,
                },
                seen_by: Viewers::NONE.with(RED),
            }),
        ]
    );
    assert_eq!(hero.pos, to);
}

/// The movement changes `events` tell: each hero, its points left and its day's maximum, and who
/// sees it.
fn movements(events: &[GameEvent]) -> Vec<(u16, u32, u32, Viewers)> {
    events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::MovementChanged {
                        hero,
                        movement,
                        max_movement,
                        ..
                    },
                seen_by,
            }) => Some((hero.raw(), movement, max_movement, seen_by)),
            _ => None,
        })
        .collect()
}

// covers: ADV-FOG-006
#[test]
fn a_command_tells_each_hero_s_changed_movement_to_its_owner_last() {
    // SRV-Q26 (b): a server's client folds a hero's movement points from the events.
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let start = |state: &GameState, id| {
        let hero = state.adventure().hero(HeroId::new(id)).unwrap();
        (hero.movement, hero.max_movement)
    };
    let (full, max) = start(&state, 0);
    let events = play(&mut state, &rules, RED, move_hero(0, &[Pos::new(1, 0, 0)])).unwrap();
    let (left, _) = start(&state, 0);
    assert!(left < full);
    let red = Viewers::NONE.with(RED);
    assert_eq!(movements(&events), [(0, left, max, red)]);
    let told = &events[events.len() - 1];
    assert_eq!(project(told, Viewer::Player(RED)).as_ref(), Some(told));
    assert_eq!(project(told, Viewer::Player(BLUE)), None);
    // A command that changes no hero's points tells none.
    let events = play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(movements(&events), []);
    // The new day restores red's hero's points (ADV-MOV-002): told after the day's events, the
    // heroes in id order; blue's hero, which did not move, is told nothing.
    let events = play(&mut state, &rules, BLUE, GameCommand::EndTurn).unwrap();
    assert_eq!(state.day(), 2);
    let (now, max) = start(&state, 0);
    assert_eq!(movements(&events), [(0, now, max, red)]);
    let last = events.len() - 1;
    assert!(matches!(
        events[last],
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::MovementChanged { .. },
            ..
        })
    ));
    // A sink that keeps nothing is told nothing, and the state is the same.
    let mut quiet = state.clone();
    let step = || move_hero(0, &[Pos::new(0, 0, 0)]);
    play(&mut state, &rules, RED, step()).unwrap();
    apply(
        &mut quiet,
        &rules,
        Actor::Player(RED),
        step(),
        &mut NoopSink,
    )
    .unwrap();
    assert_eq!(quiet, state);
}

#[test]
fn a_move_outside_the_turn_or_against_the_rules_changes_nothing() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    let before = state.clone();
    let step = [Pos::new(2, 1, 0)];
    assert_eq!(
        play(&mut state, &rules, BLUE, move_hero(1, &step)),
        Err(GameCommandError::NotYourTurn(BLUE))
    );
    assert_eq!(
        play(&mut state, &rules, PlayerId::new(4), move_hero(1, &step)),
        Err(GameCommandError::UnknownPlayer(PlayerId::new(4)))
    );
    // In red's turn, blue's hero is not red's to move.
    let error = play(&mut state, &rules, RED, move_hero(1, &step)).unwrap_err();
    assert_eq!(
        error,
        GameCommandError::Adventure(AdventureCommandError::NotYourHero(HeroId::new(1)))
    );
    assert_eq!(error.to_string(), "hero 1 is not the player's");
    assert_eq!(state, before);
}

// covers: GAM-RES-001, ADV-PIK-001
#[test]
fn a_visits_gains_go_to_its_owner_s_treasury_and_are_told_to_it_alone() {
    let rules = rules();
    let mut setup = setup();
    // A gold pile at (2, 0), next to red's hero at (1, 0) after one step.
    setup.map.objects.push(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: Pos::new(2, 0, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:pile"),
        amount: Some(7),
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Default::default(),
        owner: None,
    });
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    let gold = ResourceId::from_raw(0);
    let path = [Pos::new(1, 0, 0), Pos::new(2, 0, 0)];
    let events = moved(play(&mut state, &rules, RED, move_hero(0, &path)).unwrap());
    let gained = GameEvent::ResourceGained {
        player: RED,
        resource: gold,
        amount: 700,
    };
    assert_eq!(events.last(), Some(&gained));
    assert_eq!(state.treasury(RED), Some(&[2000 + 700][..]));
    assert_eq!(state.treasury(BLUE), Some(&[2000][..]));
    assert_eq!(project(&gained, Viewer::Player(RED)), Some(gained));
    assert_eq!(project(&gained, Viewer::Player(BLUE)), None);
    assert_eq!(
        observe(&state, &rules, Viewer::Player(RED)).treasury,
        [2700]
    );
}

// covers: GAM-RES-001
#[test]
fn a_gain_saturates_at_the_cap() {
    let gold = ResourceId::from_raw(0);
    let mut treasuries = Treasuries::new(2, &[MAX_GAIN - 5]);
    assert_eq!(treasuries.gain(BLUE, gold, 3), 3);
    assert_eq!(treasuries.gain(BLUE, gold, u32::MAX), 2);
    assert_eq!(treasuries.of(BLUE), Some(&[MAX_GAIN][..]));
    assert_eq!(treasuries.of(RED), Some(&[MAX_GAIN - 5][..]));
    // A resource the ruleset does not have, or a player without a treasury, gains nothing.
    assert_eq!(treasuries.gain(RED, ResourceId::from_raw(1), 9), 0);
    assert_eq!(treasuries.gain(PlayerId::new(2), gold, 9), 0);
    assert_eq!(treasuries.of(PlayerId::new(2)), None);
    assert_eq!(treasuries.of(RED), Some(&[MAX_GAIN - 5][..]));
}

// covers: ADV-MOV-012
#[test]
fn a_route_is_asked_of_the_actor_s_own_hero_in_its_turn() {
    // F4 (MCL-Q88): red's hero on (0, 0) of the 4 × 4 map, blue's on (2, 2); red's turn.
    let rules = rules();
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    let (red, to) = (Actor::Player(RED), Pos::new(3, 0, 0));
    let route = legal_route(&state, &rules, red, (HeroId::new(0), to)).unwrap();
    assert_eq!(route.origin, Pos::new(0, 0, 0));
    let tiles: Vec<Pos> = route.steps.iter().map(|step| step.pos).collect();
    assert_eq!(tiles, [Pos::new(1, 0, 0), Pos::new(2, 0, 0), to]);
    assert!(
        route
            .steps
            .iter()
            .all(|step| step.day == 0 && step.direction == 2)
    );
    // All of them at once: each tile's the same (E24 M8's third look).
    let ways = |actor, hero| legal_ways(&state, &rules, actor, HeroId::new(hero));
    let all = ways(red, 0).unwrap();
    let single = |x, y| legal_route(&state, &rules, red, (HeroId::new(0), Pos::new(x, y, 0)));
    let reached = (0..4).flat_map(|x| (0..4).map(move |y| (x, y)));
    let reached = reached.filter(|&(x, y)| single(x, y).is_some()).count();
    assert_eq!((all.ends.len(), reached), (14, 14));
    for route in all.ends.iter().map(|&end| all.route(end)) {
        let to = route.steps.last().unwrap().pos;
        assert_eq!(single(to.x, to.y), Some(route), "{to:?}");
    }
    for (actor, hero) in [
        (red, 1),
        (red, 9),
        (Actor::Player(BLUE), 1),
        (Actor::System, 0),
    ] {
        assert_eq!(ways(actor, hero), None);
    }
    // Not another's hero, not outside the actor's turn, not the system's.
    assert_eq!(legal_route(&state, &rules, red, (HeroId::new(1), to)), None);
    let blue = Actor::Player(BLUE);
    assert_eq!(
        legal_route(&state, &rules, blue, (HeroId::new(1), to)),
        None
    );
    assert_eq!(
        legal_route(&state, &rules, Actor::System, (HeroId::new(0), to)),
        None
    );
}
