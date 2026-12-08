//! The env's dig (E09 T82b, action encoding v30; TWN-DIG-001, the town epic's design note §154):
//! on the duel at its start red's heroes have all their day's points on land, so each may dig: the
//! entry `DIG_BASE + s` of its slot is legal with tile 0 alone, decodes to its `Dig` and back, and
//! steps to the Hole on the hero's tile with its points spent, after which that hero's entry is
//! legal no more; a tile, an empty slot and the neutral seat decode to nothing. The random agent
//! draws the listed digs (T82a left them out of its draw).

use h3_adventure::{AdventureEvent, AdventureEventKind};
use h3_game::GameEvent;

use super::decisions::legal_entries;
use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The slots of `player`'s heroes.
fn slots(env: &AdventureEnv, player: PlayerId) -> Vec<usize> {
    (0..HERO_SLOTS)
        .filter(|&slot| hero_in_slot(env.state(), player, slot).is_some())
        .collect()
}

// covers: TWN-DIG-001
#[test]
fn a_dig_is_its_hero_slots_entry_with_tile_0_alone() {
    let mut env = env(1, 0);
    let heroes = slots(&env, RED);
    assert!(heroes.len() >= 2 && heroes.len() < HERO_SLOTS, "{heroes:?}");
    let digs: Vec<usize> = legal_entries(&env, RED)
        .into_iter()
        .filter(|&e| e >= DIG_BASE)
        .collect();
    let expected: Vec<usize> = heroes.iter().map(|&slot| DIG_BASE + slot).collect();
    assert_eq!(digs, expected);
    let mut tiles = Vec::new();
    env.tile_mask(RED, DIG_BASE, &mut tiles);
    let masked: Vec<usize> = (0..tiles.len()).filter(|&t| tiles[t]).collect();
    assert_eq!(masked, [0]);
    env.tile_mask(RED, DIG_BASE + HERO_SLOTS - 1, &mut tiles);
    assert!(!tiles.contains(&true));
    let hero = hero_in_slot(env.state(), RED, 0).unwrap();
    let dig = GameCommand::Adventure(AdventureCommand::Dig { hero });
    let (state, game) = (env.state(), env.rules());
    assert_eq!(
        action::decode(state, game, RED, Action::dig(0)),
        Some(dig.clone())
    );
    assert_eq!(action::encode(state, game, RED, &dig), Some(Action::dig(0)));
    // Another tile, an empty slot and the neutral seat name no command; no other seat names red's
    // hero's dig.
    for (seat, action) in [
        (Seat::Player(RED), Action::map(DIG_BASE, 1)),
        (Seat::Player(RED), Action::dig(HERO_SLOTS - 1)),
        (Seat::Neutral, Action::dig(0)),
    ] {
        assert_eq!(action::decode(state, game, seat, action), None, "{seat:?}");
    }
    for seat in [Seat::Player(BLUE), Seat::Neutral] {
        assert_eq!(action::encode(state, game, seat, &dig), None, "{seat:?}");
    }
    // Blue's own dig is refused out of its turn; red's lays the Hole on its hero's tile (no Grail
    // on the duel) and spends its points, so its entry is legal no more, the other hero's still.
    assert_eq!(
        env.step(BLUE, Action::dig(0)),
        Err(StepError::Rejected(GameCommandError::NotYourTurn(BLUE)))
    );
    let pos = env.state().adventure().hero(hero).unwrap().pos;
    let mut events = Vec::new();
    env.step_with(RED, Action::dig(0), &mut events).unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::Dug {
                hero: digger,
                at,
                found: Some(false),
                ..
            },
            ..
        }) if *digger == hero && *at == pos
    )));
    assert_eq!(env.state().adventure().hero(hero).unwrap().movement, 0);
    let legal = legal_entries(&env, RED);
    assert!(!legal.contains(&DIG_BASE), "{legal:?}");
    assert!(legal.contains(&(DIG_BASE + heroes[1])), "{legal:?}");
}

/// The random agent draws each listed dig by its hero's slot (E09 T82b: T82a left them out).
#[test]
fn the_random_agent_draws_the_listed_digs() {
    let env = env(1, 0);
    let drawn: Vec<Action> = (0..64)
        .map(|seed| choose(&env, RED, &mut Rng::for_stream(seed, StreamId::AGENT)))
        .collect();
    for slot in slots(&env, RED) {
        assert!(drawn.contains(&Action::dig(slot)), "{slot}: {drawn:?}");
    }
}
