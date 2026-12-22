//! Tests of whether a hero can still move today (ADV-MOV-017; E24 M6 T9, `MCL-STUB-145`): asked of
//! its own tile alone, not of the reach, shown to its owner alone and told after a command that
//! changes it, whatever changed it.

use super::*;
use crate::command::{AdventureEvent, AdventureEventKind, OwnHeroes};
use crate::testing::{
    BARRENS, GNOLL, PATHFINDING, PEASANT, hero_at, hero_details, hero_rules, lying, movement_rules,
    started, world,
};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(1);
const OTHER: HeroId = HeroId::new(2);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// Red's [`HERO`] with peasants on `at` of `rows`, blue's [`OTHER`] on the last row's first tile,
/// Cursed Ground under `cursed`.
fn on(
    rules: &(Ruleset, AdventureRuleset),
    rows: &[&str],
    at: Pos,
    cursed: &[Pos],
) -> AdventureState {
    let last = u16::try_from(rows.len() - 1).unwrap();
    let heroes = vec![
        hero_at(1, 0, at, &[PEASANT]),
        hero_at(2, 1, p(0, last), &[PEASANT]),
    ];
    let mut setup = world(rows, 1, heroes);
    let grounds = cursed.iter().map(|&pos| lying(BARRENS, pos, 1));
    setup.map.objects.extend(grounds);
    started(rules, &setup).unwrap()
}

/// Whether [`HERO`]'s owner sees that it can still move.
fn shown(
    state: &AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
) -> bool {
    let red = state.observe(&rules.0, &rules.1, store, RED);
    red.hero(HERO).unwrap().own.as_ref().unwrap().can_move
}

/// What `before` tells of `state`.
fn told(
    before: &OwnHeroes,
    state: &AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
) -> Vec<AdventureEvent> {
    let mut events = Vec::new();
    before.tell(state, (&rules.0, &rules.1, store), &mut events);
    events
}

/// The movement event of [`HERO`]'s points left as they are and `can_move`, for its owner.
fn moved(state: &AdventureState, can_move: bool) -> AdventureEvent {
    let hero = state.hero(HERO).unwrap();
    AdventureEvent {
        kind: AdventureEventKind::MovementChanged {
            hero: HERO,
            movement: hero.movement,
            max_movement: hero.max_movement,
            can_move,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

// covers: ADV-MOV-017
#[test]
fn a_hero_with_the_points_and_no_free_tile_about_it_can_still_move() {
    // The original asks nothing of the tiles around it (0x4E5F30): in a closed pocket, which a
    // Dimension Door can lead into, the reach is empty and the hero still counts for the Move
    // Reminder and Next Hero while its points cover a step.
    for faithful in [false, true] {
        let rules = movement_rules(faithful);
        let mut state = on(&rules, &["BBBg", "BgBg", "BBBg", "gggg"], p(1, 1), &[]);
        let reach = state.reach(&rules.0, &rules.1, &[], HERO).unwrap();
        assert_eq!(reach.tiles().count(), 0);
        assert!(shown(&state, &rules, &[]));
        // Below the cheapest step from its tile it cannot, however many are left.
        state.set_movement(HERO, 100);
        assert!(shown(&state, &rules, &[]));
        state.set_movement(HERO, 99);
        assert!(!shown(&state, &rules, &[]));
        state.set_movement(HERO, 0);
        assert!(!shown(&state, &rules, &[]));
    }
}

// covers: ADV-MOV-017, ADV-FOG-006
#[test]
fn a_change_of_whether_a_hero_can_move_alone_is_told_its_owner() {
    // 150 points on Cursed Ground's swamp: a walk there costs 175, an Expert flight 100. Fly
    // cast, the points unchanged: the owner is told before the day spells, nobody else.
    let rules = hero_rules(true);
    let mut state = on(&rules, &["wgg", "ggg"], p(0, 0), &[p(0, 0)]);
    state.set_movement(HERO, 150);
    assert!(!shown(&state, &rules, &[]));
    let before = state.own_heroes((&rules.0, &rules.1, &[]));
    assert_eq!(told(&before, &state, &rules, &[]), []);
    let fly = DaySpells {
        fly: Some(3),
        ..DaySpells::NONE
    };
    state.set_day_spells(HERO, fly);
    assert!(shown(&state, &rules, &[]));
    let events = told(&before, &state, &rules, &[]);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0], moved(&state, true));
    assert!(matches!(
        events[1].kind,
        AdventureEventKind::DaySpellsChanged { hero: HERO, .. }
    ));
    assert_eq!(events[0].project(BLUE), None);
    // Its points spent without a step onto its price: told with them.
    let before = state.own_heroes((&rules.0, &rules.1, &[]));
    state.set_movement(HERO, 99);
    assert_eq!(told(&before, &state, &rules, &[]), [moved(&state, false)]);
    // A hero of another player shows none of it.
    let red = state.observe(&rules.0, &rules.1, &[], RED);
    assert!(red.hero(OTHER).is_none_or(|h| h.own.is_none()));
}

// covers: ADV-MOV-017, ADV-MOV-004
#[test]
fn the_heros_levels_from_the_store_price_the_step_on_cursed_ground() {
    // Expert Pathfinding takes the swamp's dearth away (100): the store's details tell it, as for
    // the reach and the moves; an army native to swamp gains nothing under Cursed Ground.
    let rules = hero_rules(true);
    let mut state = on(&rules, &["wgg", "ggg"], p(0, 0), &[p(0, 0)]);
    state.set_movement(HERO, 150);
    let store = |level| {
        vec![
            Arc::new(hero_details(&[])),
            Arc::new(hero_details(&[(PATHFINDING, level)])),
        ]
    };
    assert!(shown(&state, &rules, &store(3)));
    let plain: Vec<Arc<HeroDetails>> = Vec::new();
    let before = state.own_heroes((&rules.0, &rules.1, &plain));
    assert_eq!(
        told(&before, &state, &rules, &store(3)),
        [moved(&state, true)]
    );
    let index = state.heroes().iter().position(|h| h.id == HERO).unwrap();
    state.heroes[index].army = crate::testing::army(&[GNOLL]);
    assert!(!shown(&state, &rules, &plain));
}
