use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{AdventureEvent, GameEvent, HeroChange};

use super::{KEYS, Visited, VisitedTown, boxes};

/// The viewer's own town, its Vortex's flag not told cleared.
const OWN: VisitedTown = VisitedTown {
    town: 0,
    here: true,
    full: true,
};

/// The engine's Stables object type in these tests (its id in the rules: `super::stables`).
const STABLES: u16 = 40;

fn changed(hero: u16, change: HeroChange) -> GameEvent {
    GameEvent::HeroChanged {
        player: 0,
        hero,
        change,
    }
}

fn marked(hero: u16, object_type: u16, held: bool) -> GameEvent {
    GameEvent::Adventure {
        event: AdventureEvent::TimedMarkChanged {
            hero,
            object_type,
            held,
        },
    }
}

#[test]
fn each_box_has_its_key_and_picture() {
    let all = [
        (Visited::Vortex, KEYS[0], None),
        (Visited::Stables, KEYS[1], None),
        (Visited::Primary(0), KEYS[2], Some((31, 1))),
        (Visited::Primary(1), KEYS[3], Some((32, 1))),
        (Visited::Primary(2), KEYS[4], Some((33, 1))),
        (Visited::Primary(3), KEYS[5], Some((34, 1))),
        (Visited::Scholars(1050), KEYS[6], Some((17, 1050))),
    ];
    for (visited, key, picture) in all {
        assert_eq!((visited.key(), visited.picture()), (key, picture));
    }
    // A skill past Knowledge is Knowledge's; points past i32's are its most.
    assert_eq!(Visited::Primary(9).key(), KEYS[5]);
    assert_eq!(Visited::Scholars(u32::MAX).picture(), Some((17, i32::MAX)));
}

#[test]
fn the_garrison_heroes_boxes_come_before_the_visitors_each_in_branch_order() {
    let events = [
        // The visitor's building, then the Stables' marks told at the command's end.
        changed(7, HeroChange::GainExperience { amount: 1000 }),
        changed(3, HeroChange::SetSpellPoints { points: 40 }),
        changed(
            3,
            HeroChange::GainPrimary {
                primary: [0, 0, 0, 1],
            },
        ),
        marked(7, STABLES, true),
        marked(3, STABLES, true),
    ];
    assert_eq!(
        boxes(&events, [Some(3), Some(7)], OWN, Some(STABLES)),
        [
            vec![Visited::Vortex, Visited::Stables, Visited::Primary(3)],
            vec![Visited::Stables, Visited::Scholars(1000)],
        ]
    );
    // The town's owner not here (R8 (a)): no Vortex's box, the hero's owner's all the same.
    let away = VisitedTown { here: false, ..OWN };
    assert_eq!(
        boxes(&events, [Some(3), None], away, Some(STABLES)),
        [vec![Visited::Stables, Visited::Primary(3)], vec![]]
    );
    // Rules without the Stables: their marks tell none.
    assert_eq!(
        boxes(&events, [Some(3), None], OWN, None),
        [vec![Visited::Vortex, Visited::Primary(3)], vec![]]
    );
    // The visitor alone, with no garrison hero.
    assert_eq!(
        boxes(&events, [None, Some(7)], OWN, Some(STABLES)),
        [vec![], vec![Visited::Stables, Visited::Scholars(1000)]]
    );
}

#[test]
fn other_events_and_other_heroes_tell_no_box() {
    let events = [
        // Another hero's, another object's mark, a mark lost, a learning, no skill raised.
        changed(4, HeroChange::SetSpellPoints { points: 10 }),
        marked(3, STABLES + 1, true),
        marked(3, STABLES, false),
        changed(3, HeroChange::LearnSpell { spell: 1 }),
        changed(3, HeroChange::GainPrimary { primary: [0; 4] }),
        GameEvent::Adventure {
            event: AdventureEvent::TimedMarkChanged {
                hero: 4,
                object_type: STABLES,
                held: true,
            },
        },
    ];
    let none = [vec![], vec![]];
    assert_eq!(boxes(&events, [Some(3), None], OWN, Some(STABLES)), none);
    assert_eq!(boxes(&events, [None, None], OWN, Some(STABLES)), none);
}

#[test]
fn a_building_just_built_gives_its_roles_boxes_in_the_visit_s_order() {
    // E24 M7 T6c3b (design-m7 §7.48): `town_visit_buildings`' branches for the building alone.
    use h3_heroes::PrimarySkill;
    use h3_towns::{BuildingRoles, VisitPrimary};
    use h3_ui::text::Catalogue;
    use h3_ui::text::pack::Pack;

    use super::{of_building, told};

    assert!(of_building(&BuildingRoles::default()).is_empty());
    let all = BuildingRoles {
        mana_vortex: true,
        stables: true,
        visit_primary: Some(VisitPrimary {
            skill: PrimarySkill::Power,
            amount: 1,
        }),
        visit_experience: Some(1000),
        ..BuildingRoles::default()
    };
    assert_eq!(
        of_building(&all),
        vec![
            Visited::Vortex,
            Visited::Stables,
            Visited::Primary(2),
            Visited::Scholars(1000)
        ]
    );
    let texts = Catalogue {
        packs: vec![Pack::from_json("en", r#"{ "map.town.visit.power": "Power." }"#).unwrap()],
    };
    let power = told(Visited::Primary(2), &texts);
    assert_eq!(
        (power.text.as_str(), power.pictures),
        ("Power.", vec![(33, 1)])
    );
    assert!(told(Visited::Stables, &texts).pictures.is_empty());
}
