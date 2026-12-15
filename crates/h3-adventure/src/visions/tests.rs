//! Tests of Visions' reach (ADV-INF-005; E12 T29a, increment 3's design note §43): the level from
//! the day's cast and the Visions creatures, the radius from the bound core spell's effect, the
//! Power and the least radius, and the tiles held, strictly, on the hero's level.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroU16;

use h3_content::{CreatureTypeId, SpellCategory, SpellDef, SpellId, SpellSchoolDef};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{HeroDetails, PrimarySkill};

use super::*;
use crate::command::AdventureEvent;
use crate::ruleset::{AdventureSpellDef, SpellParams};
use crate::state::Cast;
use crate::testing::{
    PEASANT, WOLF, hero_at, hero_details, key, movement_rules_with, started, stream, world,
};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(1);

/// The movement rules with Visions bound to the core's one spell (its effect the original's 1, 1,
/// 2, 3), the wolf its Visions creature and `least` the least radius.
fn rules(least: u8) -> Rules {
    movement_rules_with(
        true,
        16,
        |core| {
            core.spell_schools = vec![SpellSchoolDef {
                key: key("t:air"),
                name: "Air".into(),
                protection_rank: 0,
            }];
            core.spells = vec![SpellDef {
                key: key("t:visions"),
                name: "Visions".into(),
                category: SpellCategory::Adventure,
                level: 2,
                schools: vec![key("t:air")],
                cost: [4, 4, 4, 4],
                power: 0,
                effect: [1, 1, 2, 3],
                granted_by_name_only: false,
            }];
        },
        |part| {
            part.spells = vec![AdventureSpellDef {
                spell: key("t:visions"),
                effect: AdventureSpell::Visions,
            }];
            part.visions = vec![key("t:wolf")];
            part.params.as_mut().unwrap().spells = Some(SpellParams {
                door_points: [300, 300, 300, 200],
                portal_points: [300, 300, 300, 200],
                target_range: [9, 8],
                boats_most: NonZeroU16::new(64).unwrap(),
                visions_min_radius: least,
            });
        },
    )
}

/// The store: hero 1 with `power`, heroes 0 and 2 with the test's 1.
fn store(power: u8) -> Vec<Arc<HeroDetails>> {
    let mut seer = hero_details(&[]);
    seer.primary[PrimarySkill::Power.index()] = power;
    vec![
        Arc::new(hero_details(&[])),
        Arc::new(seer),
        Arc::new(hero_details(&[])),
    ]
}

/// The started state of two 12 × 12 levels of grass, red's hero 1 with `army` on (5, 5, 0) and
/// blue's hero 2 with peasants on (0, 11, 0).
fn seer_world(rules: &Rules, army: &[CreatureTypeId]) -> AdventureState {
    let rows = vec!["gggggggggggg"; 24];
    let heroes = vec![
        hero_at(1, 0, Pos::new(5, 5, 0), army),
        hero_at(2, 1, Pos::new(0, 11, 0), &[PEASANT]),
    ];
    started(rules, &world(&rows, 2, heroes)).unwrap()
}

/// Red's hero 1 casts Visions at `mastery`, as the game does after its checks.
fn cast(state: &mut AdventureState, rules: &Rules, mastery: u8) {
    let cast = Cast {
        spell: SpellId::from_raw(0),
        effect: AdventureSpell::Visions,
        mastery,
        target: None,
    };
    let made = state.apply_cast(
        (&rules.0, &rules.1, &store(1)),
        (RED, HERO),
        cast,
        &mut stream(),
        &mut Vec::<AdventureEvent>::new(),
    );
    assert_eq!(made, Ok(()));
}

fn seer(state: &AdventureState) -> &HeroOnMap {
    state.heroes().iter().find(|h| h.id == HERO).unwrap()
}

// covers: ADV-INF-005
#[test]
fn a_hero_has_a_level_by_its_cast_raised_to_expert_by_a_visions_creature() {
    // `hero_visions_level` 0x4E5DE0: the day's level (+0x129, −1 when off), 3 when below 3 with
    // a Rogue in the army; none without either, and then no reach.
    let rules = rules(3);
    let mut state = seer_world(&rules, &[PEASANT]);
    assert_eq!(VisionsReach::level_of(&state, &rules.1, seer(&state)), None);
    let reach = |state: &AdventureState| {
        VisionsReach::of((&rules.0, &rules.1), state, &store(1), seer(state))
    };
    assert_eq!(reach(&state), None);
    // A cast at None is a level, 0.
    cast(&mut state, &rules, 0);
    assert_eq!(
        VisionsReach::level_of(&state, &rules.1, seer(&state)),
        Some(0)
    );
    assert_eq!(reach(&state).map(|r| r.level), Some(0));
    cast(&mut state, &rules, 2);
    assert_eq!(
        VisionsReach::level_of(&state, &rules.1, seer(&state)),
        Some(2)
    );
    // The wolf stands for the Rogue: Expert with or without a cast.
    let mut state = seer_world(&rules, &[PEASANT, WOLF]);
    assert_eq!(
        VisionsReach::level_of(&state, &rules.1, seer(&state)),
        Some(3)
    );
    cast(&mut state, &rules, 1);
    assert_eq!(
        VisionsReach::level_of(&state, &rules.1, seer(&state)),
        Some(3)
    );
    assert_eq!(reach(&state).map(|r| r.level), Some(3));
}

// covers: ADV-INF-005
#[test]
fn the_radius_is_the_effect_at_the_level_times_the_power_at_least_the_least_radius() {
    // `hero_visions_reach` 0x4E5E10: the spell table's effect at the level (1, 1, 2, 3) times the
    // Power, at least the least radius; the square kept.
    let at = |least: u8, mastery: u8, heroes: &[Arc<HeroDetails>]| {
        let rules = rules(least);
        let mut state = seer_world(&rules, &[PEASANT]);
        cast(&mut state, &rules, mastery);
        let reach = VisionsReach::of((&rules.0, &rules.1), &state, heroes, seer(&state)).unwrap();
        assert_eq!((reach.pos, reach.level), (Pos::new(5, 5, 0), mastery));
        reach.square
    };
    // Power 2: 1 × 2 at None and Basic below the least 3; 2 × 2 at Advanced, 3 × 2 at Expert.
    assert_eq!(at(3, 0, &store(2)), 9);
    assert_eq!(at(3, 1, &store(2)), 9);
    assert_eq!(at(3, 2, &store(2)), 16);
    assert_eq!(at(3, 3, &store(2)), 36);
    // Power 5 at Basic: 5 above the least.
    assert_eq!(at(3, 1, &store(5)), 25);
    // A larger least radius wins; a hero without details has Power 0, the least radius alone.
    assert_eq!(at(7, 3, &store(2)), 49);
    assert_eq!(at(3, 3, &[]), 9);
}

// covers: ADV-INF-005
#[test]
fn the_reach_holds_the_tiles_strictly_inside_on_the_heros_level() {
    // `hero_visions_reach` 0x4E5E10: dx² + dy² strictly below r², on the hero's level alone.
    let reach = VisionsReach {
        pos: Pos::new(5, 5, 0),
        level: 3,
        square: 9,
    };
    let holds = |x, y, level| reach.holds(Pos::new(x, y, level));
    assert!(holds(5, 5, 0));
    assert!(holds(7, 7, 0));
    assert!(holds(3, 6, 0));
    assert!(holds(4, 3, 0));
    // On the radius: not held, either side.
    assert!(!holds(8, 5, 0));
    assert!(!holds(2, 5, 0));
    assert!(!holds(5, 8, 0));
    // The other level: not held.
    assert!(!holds(5, 5, 1));
    // Nothing held with a square of 0.
    let none = VisionsReach { square: 0, ..reach };
    assert!(!none.holds(Pos::new(5, 5, 0)));
}
