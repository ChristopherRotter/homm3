//! Tests of a defeated player's objects made neutral (GAM-END-003, ADV-OWN-004; E10 T4, E10's
//! increment 1's design note §11; survey `E10-teams.md` §3 steps 3 to 6): the original's order by
//! kind, the event's viewers, the guards and armies kept, the towns and the others' objects
//! untouched, nothing written for a player that owns nothing.

use core::num::NonZeroU16;

use h3_content::{ContentPack, Formation};
use h3_kernel::hash::hash_of;

use super::economy::{GRASS_ROWS, Rules, object, setup};
use super::*;
use crate::ruleset::{AdventurePack, DwellingParams, ObjectKindDef, ObjectTypeDef, Visit};
use crate::testing::{PEASANT, key, movement_rules_with, started};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const WOOD: ResourceId = ResourceId::from_raw(0);

/// [`movement_rules_with`] (faithful) with one ownable type of each kind survey §3 frees (a
/// Shipyard, a mine of each resource, an abandoned mine guarded by Peasants, a Lighthouse, a Peasants' dwelling, a
/// garrison) and a town, every one entered; the Peasants' growth 2.
fn rules() -> Rules {
    movement_rules_with(
        true,
        16,
        |core: &mut ContentPack| {
            // A dwelling's creature grows.
            let peasant = core
                .creatures
                .iter_mut()
                .find(|c| c.key == key("t:peasant"));
            peasant.unwrap().info.growth = 2;
        },
        |part: &mut AdventurePack| {
            let ty = |k: &str, kind| ObjectTypeDef {
                key: key(k),
                name: "Object".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind,
            };
            part.object_types.extend([
                ty(
                    "t:shipyard",
                    ObjectKindDef::Shipyard {
                        price: vec![(key("t:gold"), 1000)],
                        boat_type: 1,
                        offsets: vec![(0, 1)],
                    },
                ),
                ty(
                    "t:sawmill",
                    ObjectKindDef::Mine {
                        resource: key("t:wood"),
                        daily: 2,
                        battle_terrain: None,
                    },
                ),
                ty(
                    "t:gold_mine",
                    ObjectKindDef::Mine {
                        resource: key("t:gold"),
                        daily: 1000,
                        battle_terrain: None,
                    },
                ),
                ty(
                    "t:abandoned",
                    ObjectKindDef::AbandonedMine {
                        guards: key("t:peasant"),
                        count: [100, 200],
                        battle_terrain: None,
                    },
                ),
                ty(
                    "t:lighthouse",
                    ObjectKindDef::Lighthouse { sea_points: 500 },
                ),
                ty(
                    "t:dwelling",
                    ObjectKindDef::Dwelling {
                        creatures: vec![key("t:peasant")],
                        blocked: vec![(0, 0)],
                        visitable: vec![(0, 0)],
                    },
                ),
                ty("t:garrison", ObjectKindDef::Garrison { anti_magic: false }),
                ty(
                    "t:town",
                    ObjectKindDef::Town {
                        boat_offsets: Vec::new(),
                    },
                ),
            ]);
            part.params.as_mut().unwrap().dwellings = Some(DwellingParams {
                guard_level: 5,
                guard_factor: NonZeroU16::new(3).unwrap(),
                free_level: 1,
            });
        },
    )
}

/// An object of type `k` on `(x, y)`, `owner`'s.
fn owned(rules: &Rules, (x, y): (u16, u16), k: &str, owner: Option<PlayerId>) -> ObjectSetup {
    ObjectSetup {
        owner,
        ..object(rules, x, y, k)
    }
}

/// The garrison's army.
fn garrison_army() -> Vec<ArmyStack> {
    vec![ArmyStack {
        slot: 2,
        creature: PEASANT,
        count: 7,
    }]
}

/// [`setup`]'s grass map (red's hero on (0, 7), blue's on (15, 7)) with, by object index: red's
/// garrison (0), dwelling (1), abandoned mine (2), Shipyard (3), Lighthouse (4) and town (5) on
/// row 2, blue's sawmill (6) and red's sawmill (7) beside blue's hero, a neutral sawmill (8).
fn map(rules: &Rules) -> AdventureSetup {
    let red = Some(RED);
    let objects = vec![
        ObjectSetup {
            holds: Holds::Garrison {
                army: garrison_army(),
                removable: true,
            },
            ..owned(rules, (1, 2), "t:garrison", red)
        },
        owned(rules, (3, 2), "t:dwelling", red),
        ObjectSetup {
            holds: Holds::Resources(vec![WOOD]),
            ..owned(rules, (5, 2), "t:abandoned", red)
        },
        owned(rules, (7, 2), "t:shipyard", red),
        owned(rules, (9, 2), "t:lighthouse", red),
        ObjectSetup {
            holds: Holds::Town {
                formation: Formation::Loose,
            },
            ..owned(rules, (11, 2), "t:town", red)
        },
        owned(rules, (13, 6), "t:sawmill", Some(BLUE)),
        owned(rules, (14, 5), "t:sawmill", red),
        owned(rules, (12, 0), "t:sawmill", None),
    ];
    let mut setup = setup(&GRASS_ROWS, objects);
    setup.town_factions = vec![rules.0.faction_by_key("t:castle").unwrap()];
    setup.garrisons = vec![Vec::new()];
    setup
}

/// The type of key `k`.
fn type_of(rules: &Rules, k: &str) -> ObjectTypeId {
    rules.1.object_type_by_key(k).unwrap()
}

/// Red's objects freed: the indices returned and the events.
fn free(rules: &Rules, state: &mut AdventureState) -> (Vec<usize>, Vec<AdventureEvent>) {
    let mut events = Vec::new();
    let freed = state.free_owned((&rules.0, &rules.1), RED, &mut events);
    (freed, events)
}

// covers: GAM-END-003, ADV-OWN-004
#[test]
fn a_defeated_player_s_objects_are_freed_shipyards_first_then_mines_dwellings_garrisons() {
    // Survey §3 steps 3 to 6: the Shipyards, the mines and Lighthouses, the dwellings, the
    // garrisons, each in object order; the town, blue's mine and the neutral one untouched.
    let rules = rules();
    let mut state = started(&rules, &map(&rules)).unwrap();
    assert_eq!(state.lighthouse_points(&rules.1, RED), 500);
    let (freed, events) = free(&rules, &mut state);
    assert_eq!(freed, [3, 2, 4, 7, 1, 0]);
    let told: Vec<_> = events.iter().map(|e| e.kind).collect();
    let at = |x, y| Pos::new(x, y, 0);
    let freed_kind = |k: &str, anchor| AdventureEventKind::ObjectFreed {
        object_type: type_of(&rules, k),
        anchor,
    };
    assert_eq!(
        told,
        [
            freed_kind("t:shipyard", at(7, 2)),
            freed_kind("t:abandoned", at(5, 2)),
            freed_kind("t:lighthouse", at(9, 2)),
            freed_kind("t:sawmill", at(14, 5)),
            freed_kind("t:dwelling", at(3, 2)),
            freed_kind("t:garrison", at(1, 2)),
        ]
    );
    for index in [0, 1, 2, 3, 4, 7, 8] {
        assert_eq!(state.owner(index), None, "{index}");
    }
    assert_eq!(state.owner(5), Some(RED));
    assert_eq!(state.owner(6), Some(BLUE));
    // A Lighthouse freed no longer counts for its old owner.
    assert_eq!(state.lighthouse_points(&rules.1, RED), 0);
}

// covers: GAM-END-003
#[test]
fn a_freed_object_is_told_to_the_players_that_see_it_and_its_old_owner() {
    // As a flag is (`ObjectFlagged`): blue has explored around its own mine beside red's sawmill
    // (7), not row 2.
    let rules = rules();
    let mut state = started(&rules, &map(&rules)).unwrap();
    assert!(state.is_explored(BLUE, Pos::new(14, 5, 0)));
    assert!(!state.is_explored(BLUE, Pos::new(9, 2, 0)));
    let (freed, events) = free(&rules, &mut state);
    for (index, event) in freed.iter().zip(&events) {
        let seen_by = if *index == 7 {
            Viewers::NONE.with(RED).with(BLUE)
        } else {
            Viewers::NONE.with(RED)
        };
        assert_eq!(event.seen_by, seen_by, "{index}");
    }
    // An ally shares the team's layer (GAM-TEM-002), so it sees each one.
    let mut allied = started(&rules, &allies(map(&rules))).unwrap();
    let (_, events) = free(&rules, &mut allied);
    assert_eq!(events.len(), 6);
    assert!(
        events
            .iter()
            .all(|e| e.seen_by == Viewers::NONE.with(RED).with(BLUE))
    );
    // An ally's objects stay its own.
    assert_eq!(allied.owner(6), Some(BLUE));
}

// covers: GAM-END-003, ADV-OWN-004
#[test]
fn a_freed_object_keeps_its_guards_counts_and_army() {
    let rules = rules();
    let mut state = started(&rules, &map(&rules)).unwrap();
    let guards = state.mine_guards(&rules.1, 2);
    assert!(!guards.is_empty());
    let counts = state.dwelling_counts(1).map(<[u32]>::to_vec);
    let dwelling_guards = state.dwelling_guards(1);
    assert!(counts.is_some());
    free(&rules, &mut state);
    assert_eq!(state.mine_guards(&rules.1, 2), guards);
    assert_eq!(state.dwelling_counts(1).map(<[u32]>::to_vec), counts);
    assert_eq!(state.dwelling_guards(1), dwelling_guards);
    assert_eq!(state.garrison_army(0), garrison_army());
    assert_eq!(state.garrison_removable(0), Some(true));
}

// covers: GAM-END-003
#[test]
fn a_player_that_owns_nothing_frees_nothing() {
    let rules = rules();
    let mut state = started(&rules, &map(&rules)).unwrap();
    free(&rules, &mut state);
    // A second call: nothing owned is left, nothing told, nothing written.
    let hash = hash_of(&state);
    let (freed, events) = free(&rules, &mut state);
    assert!(freed.is_empty() && events.is_empty());
    assert_eq!(hash_of(&state), hash);
    // Blue's own: its mine alone, told to it and to red, which explored around its sawmill
    // beside it.
    let mut events = Vec::new();
    assert_eq!(
        state.free_owned((&rules.0, &rules.1), BLUE, &mut events),
        [6]
    );
    assert_eq!(events[0].seen_by, Viewers::NONE.with(BLUE).with(RED));
    // A map without ownable objects has no owners' block.
    let mut bare = started(&rules, &setup(&GRASS_ROWS, Vec::new())).unwrap();
    let (freed, events) = free(&rules, &mut bare);
    assert!(freed.is_empty() && events.is_empty());
}
