//! The dig (E09 T82; TWN-DIG-001, `TWN-QUIRK-33`; the town epic's design note §149): the
//! refusals in the original's order, each free; a Hole always on the hero's tile (an object added
//! in play, no landing onto it, never dug again); the Grail to the hero once where it lies buried;
//! the points 0 and the day's maximum kept; `Dug`'s `found` to the hero's team alone.

extern crate std;

use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::{ArtifactClass, ArtifactDef, ArtifactSlotDef, ContentPack, HeroParamsDef};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, HeroChange, HeroDetails};

use crate::command::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, AdventureOutcome,
    Viewers,
};
use crate::ruleset::{AdventureRuleset, ObjectKindDef, ObjectTypeDef, Visit, Weekday};
use crate::setup::{AdventureSetup, EventSetup, GrailSetup, Holds, Pos, RewardRecord, TileMask};
use crate::state::AdventureState;
use crate::testing::{
    PEASANT, coasted, hero_at, hero_details, hero_skills, key, lying, movement_rules_with, started,
    stream, world,
};

type Rules = (h3_content::Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(1);
const BLUES: HeroId = HeroId::new(2);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The movement rules with hero parameters (a backpack of two), a ring and the Grail (the core's
/// `grail` flag), each of a misc slot.
fn rules() -> Rules {
    movement_rules_with(
        true,
        32,
        |core: &mut ContentPack| {
            core.artifact_slots = vec![ArtifactSlotDef {
                key: key("t:misc"),
                name: "Misc".into(),
                count: 1,
                backpack: true,
            }];
            let artifact = |k: &str, grail| ArtifactDef {
                key: key(k),
                name: "Artifact".into(),
                class: ArtifactClass::Relic,
                cost: vec![],
                slot: Some(key("t:misc")),
                war_machine: None,
                needs_skill: None,
                effects: vec![],
                parts: vec![],
                grail,
            };
            core.artifacts = vec![artifact("t:ring", false), artifact("t:grail", true)];
            core.hero_params = Some(HeroParamsDef {
                primary_min: [0, 0, 1, 1],
                primary_max: 99,
                backpack: 2,
                learn_level: 2,
                experience: vec![0, 1000, 2000],
                max_level: 74,
                wisdom: key("t:logistics"),
                schools: vec![],
                mana_ceiling: 999,
                base_mana_regain: 1,
                regain_specialist_bonus: 1,
            });
            core.skills = hero_skills();
        },
        |part| {
            part.object_types.push(ObjectTypeDef {
                key: key("t:event"),
                name: "Event".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Event,
            });
        },
    )
}

/// The store of heroes 0 to 2, hero 1's backpack holding `held` rings.
fn store(rules: &Rules, held: usize) -> Vec<Arc<HeroDetails>> {
    let ring = ArtifactInstance::from(rules.0.artifact_by_key("t:ring").unwrap());
    let mut red = hero_details(&[]);
    red.backpack = vec![ring; held];
    vec![
        Arc::new(hero_details(&[])),
        Arc::new(red),
        Arc::new(hero_details(&[])),
    ]
}

/// Red's hero 1 on (1, 1) and blue's hero 2 on (18, 5) of `rows`, the Grail object `grail`.
fn setup(rows: &[&str], grail: Option<Pos>) -> AdventureSetup {
    let heroes = vec![
        hero_at(1, 0, p(1, 1), &[PEASANT]),
        hero_at(2, 1, p(18, 5), &[PEASANT]),
    ];
    let mut setup = world(rows, 1, heroes);
    setup.map.grail = grail.map(|anchor| GrailSetup { anchor, radius: 0 });
    setup
}

/// The state of `setup` with the Grail placed.
fn placed(rules: &Rules, setup: &AdventureSetup) -> AdventureState {
    let mut state = started(rules, setup).unwrap();
    state.place_grail(&rules.1, setup.map.grail, &mut stream());
    state
}

/// Grass, 20 × 7: blue's hero on (18, 5) sees nothing of red's (1, 1).
const OPEN: [&str; 7] = ["gggggggggggggggggggg"; 7];

/// `player`'s hero `hero` digs with the store `heroes`: the outcome and the events, or the error
/// (a refused dig changes neither the state nor the stream and emits nothing).
fn dig(
    state: &mut AdventureState,
    rules: &Rules,
    heroes: &[Arc<HeroDetails>],
    (player, hero): (PlayerId, HeroId),
) -> Result<(AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError> {
    let (before, mut draws) = (state.clone(), stream());
    let mut events = Vec::new();
    let result = state.apply(
        &rules.0,
        &rules.1,
        heroes,
        (player, Weekday::FIRST, &mut draws),
        &AdventureCommand::Dig { hero },
        &mut events,
    );
    assert_eq!(draws, stream());
    if result.is_err() {
        assert_eq!(&*state, &before);
        assert!(events.is_empty());
    }
    result.map(|outcome| (outcome, events))
}

/// Red's hero's points left and day's maximum.
fn points(state: &AdventureState) -> (u32, u32) {
    let hero = state.hero(HERO).unwrap();
    (hero.movement, hero.max_movement)
}

/// The next day's points of red's hero: its maximum again.
fn new_day(state: &mut AdventureState) {
    let hero = state.hero_mut(HERO).unwrap();
    hero.movement = hero.max_movement;
}

#[test]
fn the_refusals_come_in_the_originals_order_each_free() {
    // covers: TWN-DIG-001
    let rules = rules();
    let mut state = placed(&rules, &setup(&OPEN, None));
    let (full, room) = (store(&rules, 2), store(&rules, 1));
    // Another player's hero, or one not on the map.
    for hero in [BLUES, HeroId::new(9)] {
        let refused = dig(&mut state, &rules, &room, (RED, hero));
        assert_eq!(
            refused.unwrap_err(),
            AdventureCommandError::NotYourHero(hero)
        );
    }
    // A point spent: refused whatever the backpack, the boat and the tile.
    state.hero_mut(HERO).unwrap().movement -= 1;
    state.hero_mut(HERO).unwrap().boat = Some(0);
    let refused = dig(&mut state, &rules, &full, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotFullDay);
    // All its points: then the full backpack, whether or not the Grail lies there, and before the
    // boat.
    new_day(&mut state);
    let refused = dig(&mut state, &rules, &full, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::BackpackFull);
    // A hero without details: no room either.
    let refused = dig(&mut state, &rules, &[], (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::BackpackFull);
    // Room: then the boat.
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::Water);
    // On land: the tile, here an object's visitable tile, an event's and the map's Hole.
    let mut rows = OPEN;
    rows[1] = "gVgggggggggggggggggg";
    let mut state = placed(&rules, &setup(&rows, None));
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotDiggable);
    // An event under the hero that fires for nobody: refused all the same (TWN-QUIRK-35).
    let mut evented = setup(&OPEN, None);
    let event = rules.1.object_type_by_key("t:event").unwrap();
    evented.map.objects.push(crate::setup::ObjectSetup {
        holds: Holds::Event(std::boxed::Box::new(EventSetup {
            record: RewardRecord::default(),
            colours: 0,
            computer: false,
            remove: false,
        })),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        ..lying(event, p(1, 1), 1)
    });
    let mut state = placed(&rules, &evented);
    assert!(state.event_at(p(1, 1)).is_some());
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotDiggable);
    let mut holed = setup(&OPEN, None);
    let hole = rules.1.object_type_by_key("t:hole").unwrap();
    holed.map.objects.push(lying(hole, p(1, 1), 1));
    let mut state = placed(&rules, &holed);
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotDiggable);
    assert!(
        state
            .diggers((&rules.0, &rules.1, &room), RED)
            .next()
            .is_none()
    );
}

#[test]
fn a_dig_lays_a_hole_spends_the_day_and_never_digs_there_again() {
    // covers: TWN-DIG-001
    let rules = rules();
    let mut state = placed(&rules, &setup(&OPEN, Some(p(4, 4))));
    let room = store(&rules, 1);
    let (_, max) = points(&state);
    assert_eq!(
        state
            .diggers((&rules.0, &rules.1, &room), RED)
            .collect::<Vec<_>>(),
        [HERO]
    );
    assert!(state.diggable(&rules.1, p(1, 1)));
    assert!(!state.diggable(&rules.1, p(40, 1)), "off the map");
    let (outcome, events) = dig(&mut state, &rules, &room, (RED, HERO)).unwrap();
    // Nothing found: nothing given, the Grail still buried elsewhere.
    assert_eq!(outcome, AdventureOutcome::default());
    assert!(state.grail_buried());
    let hole = rules.1.object_type_by_key("t:hole");
    assert_eq!(
        events,
        [AdventureEvent {
            kind: AdventureEventKind::Dug {
                hero: HERO,
                hole,
                at: p(1, 1),
                found: Some(false),
                team: Viewers::NONE.with(RED),
            },
            seen_by: Viewers::NONE.with(RED),
        }]
    );
    // The points 0, the maximum kept; the Hole an object added in play on the tile.
    assert_eq!(points(&state), (0, max));
    let added = state.added_objects();
    assert_eq!(added.len(), 1);
    assert_eq!((added[0].object_type, added[0].anchor), (hole, p(1, 1)));
    assert!(state.check_added(&rules.1));
    assert!(!state.diggable(&rules.1, p(1, 1)));
    // One dig a day; the next day the Hole refuses it.
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotFullDay);
    new_day(&mut state);
    let refused = dig(&mut state, &rules, &room, (RED, HERO));
    assert_eq!(refused.unwrap_err(), AdventureCommandError::NotDiggable);
    assert!(
        state
            .diggers((&rules.0, &rules.1, &room), RED)
            .next()
            .is_none()
    );
    // The tile is walked as before: neither blocked nor visited from.
    let tile = state.live(p(1, 1), state.map().at(p(1, 1)));
    assert!(!tile.blocked && !tile.visitable && tile.hole);
}

#[test]
fn a_dig_on_the_grail_gives_it_once() {
    // covers: TWN-DIG-001
    let rules = rules();
    let mut state = placed(&rules, &setup(&OPEN, Some(p(1, 1))));
    assert_eq!(state.map().grail(), Some(p(1, 1)));
    let room = store(&rules, 1);
    let (outcome, events) = dig(&mut state, &rules, &room, (RED, HERO)).unwrap();
    let grail = rules.0.grail_artifact().unwrap();
    let gains = outcome.hero.unwrap();
    assert_eq!(gains.hero, HERO);
    assert_eq!(
        gains.changes,
        [HeroChange::AddArtifact(ArtifactInstance::from(grail))]
    );
    assert!(!state.grail_buried());
    assert_eq!(state.map().grail(), Some(p(1, 1)));
    let AdventureEventKind::Dug { found, .. } = events[0].kind else {
        panic!("{events:?}");
    };
    assert_eq!(found, Some(true));
    // Blue's view of the dig: the Hole, never what it found.
    assert_eq!(events[0].project(BLUE), None);
    let seen = AdventureEvent {
        seen_by: events[0].seen_by.with(BLUE),
        ..events[0]
    };
    let AdventureEventKind::Dug { found, team, .. } = seen.project(BLUE).unwrap().kind else {
        panic!();
    };
    assert_eq!((found, team), (None, Viewers::NONE));
    let AdventureEventKind::Dug { found, team, .. } = seen.project(RED).unwrap().kind else {
        panic!();
    };
    assert_eq!((found, team), (Some(true), Viewers::NONE.with(RED)));
}

#[test]
fn a_dug_hole_refuses_a_landing() {
    // covers: TWN-DIG-001, ADV-SEA-003
    let rules = rules();
    let rows = ["gggg~~~~gggggggggggg"; 7];
    let heroes = vec![
        hero_at(1, 0, p(3, 1), &[PEASANT]),
        hero_at(2, 1, p(18, 5), &[PEASANT]),
    ];
    let setup = coasted(&rows, heroes);
    let coast = |state: &AdventureState| {
        let tile = state.live(p(3, 1), state.map().at(p(3, 1)));
        state.free_coast(p(3, 1), &tile)
    };
    // The coast under the hero, once it stepped off: free before the dig, not after it.
    let mut undug = placed(&rules, &setup);
    undug.hero_mut(HERO).unwrap().pos = p(2, 1);
    assert!(coast(&undug));
    let mut state = placed(&rules, &setup);
    dig(&mut state, &rules, &store(&rules, 0), (RED, HERO)).unwrap();
    state.hero_mut(HERO).unwrap().pos = p(2, 1);
    assert!(!coast(&state));
}
