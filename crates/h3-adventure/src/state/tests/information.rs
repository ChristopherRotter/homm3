//! The Eye of the Magi and the Hut of the Magi (E12 T24b; ADV-INF-001, ADV-INF-002; E12's
//! increment 3 design note §37, §38): the Eye is entered and read as the Sign (its message to its
//! visitor's owner alone, every visit, nothing else); the Hut reveals the tiles within its radius of
//! every Eye on the map, both levels, for the visitor's team at every visit, told once with the
//! number of tiles the team had not explored (the test pack's `t:eye` and `t:hut`, radius 2).

use super::revisits::{revisit, revisitable};
use super::rewards::{BLUE, HERO, RED, Rules};
use super::sea_pickups::{step, told};
use super::*;
use crate::command::{AdventureEvent, AdventureEventKind, AdventureOutcome};
use crate::persistent::BitGrid;
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, ObjectTypeId, Visit};
use crate::setup::{Holds, ObjectSetup, TileMask};
use crate::testing::{PEASANT, hero_at, key, movement_rules_with, seats, started, stream, world};

/// The third player, tan: blue's enemy and red's.
const TAN: PlayerId = PlayerId::new(2);

/// The Hut's radius in the test pack.
const RADIUS: u8 = 2;

/// The Hut's entrance, beside red's hero's start (1, 1, 0).
const HUT: Pos = Pos::new(2, 1, 0);

/// The three Eyes, in object order: one whose disk red's start explored in part, one underground,
/// one beside blue's hero.
const EYES: [Pos; 3] = [Pos::new(6, 1, 0), Pos::new(10, 4, 1), Pos::new(15, 5, 0)];

/// The movement rules for three players with a `t:eye` and a `t:hut` of [`RADIUS`] as the base
/// pack's: entered, not from above.
fn magi_rules() -> Rules {
    movement_rules_with(
        true,
        20,
        |_| {},
        |part| {
            for (k, kind) in [
                ("t:eye", ObjectKindDef::EyeOfTheMagi),
                ("t:hut", ObjectKindDef::HutOfTheMagi { radius: RADIUS }),
            ] {
                part.object_types.push(ObjectTypeDef {
                    key: key(k),
                    name: k.into(),
                    visit: Visit::Enter,
                    from_above: false,
                    kind_mark: false,
                    kind,
                });
            }
            part.params.as_mut().unwrap().max_players = core::num::NonZeroU8::new(3).unwrap();
        },
    )
}

/// The object type of key `k`.
fn type_of(rules: &Rules, k: &str) -> ObjectTypeId {
    rules.1.object_type_by_key(k).unwrap()
}

/// A one-tile object of type `k` entered at `at`.
fn placed(rules: &Rules, k: &str, at: Pos) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        anchor: at,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: Some(type_of(rules, k)),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// A started two-level 20 × 8 grass map: red's hero 1 at (1, 1, 0) (human when `human`), blue's
/// hero 2 at (18, 6, 0), red's ally, and tan's hero 3 at (18, 1, 1), their enemy; the Hut on
/// [`HUT`], then the Eyes on `eyes`, in that order.
fn magi_world(rules: &Rules, eyes: &[Pos], human: bool) -> AdventureState {
    let rows = ["gggggggggggggggggggg"; 16];
    let mut setup = world(
        &rows,
        2,
        vec![
            hero_at(1, 0, Pos::new(1, 1, 0), &[PEASANT]),
            hero_at(2, 1, Pos::new(18, 6, 0), &[PEASANT]),
            hero_at(3, 2, Pos::new(18, 1, 1), &[PEASANT]),
        ],
    );
    setup.players = 3;
    setup.seats = seats(3);
    setup.seats[1].team = 0;
    setup.seats[2].team = 1;
    setup.seats[0].human = human;
    setup.map.objects.push(placed(rules, "t:hut", HUT));
    (setup.map.objects).extend(eyes.iter().map(|&at| placed(rules, "t:eye", at)));
    started(rules, &setup).unwrap()
}

/// `player`'s explored tiles.
fn explored(state: &AdventureState, player: PlayerId) -> BitGrid {
    state.explored(player).unwrap().clone()
}

/// The oracle: whether `pos` lies within [`RADIUS`] of one of `eyes` on its level (dx² + dy² ≤
/// r² + r, ADV-FOG-002).
fn in_a_disk(eyes: &[Pos], pos: Pos) -> bool {
    let bound = u32::from(RADIUS) * u32::from(RADIUS) + u32::from(RADIUS);
    eyes.iter().any(|eye| {
        let (dx, dy) = (
            u32::from(eye.x.abs_diff(pos.x)),
            u32::from(eye.y.abs_diff(pos.y)),
        );
        eye.level == pos.level && dx * dx + dy * dy <= bound
    })
}

/// Every tile of the test map.
fn tiles() -> impl Iterator<Item = Pos> {
    (0..2u8).flat_map(|level| {
        (0..8u16).flat_map(move |y| (0..20u16).map(move |x| Pos::new(x, y, level)))
    })
}

/// What red is told of a Hut's visit: `count` tiles, to red alone.
fn revealed(rules: &Rules, count: u32) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::TilesRevealed {
            object_type: type_of(rules, "t:hut"),
            count,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

/// Red's explored tiles after its hero's step onto the Hut of a map without an Eye: the step's
/// own scouting, which comes before the visit, so the Hut's reveal adds to it.
fn scouted(rules: &Rules) -> BitGrid {
    let mut state = magi_world(rules, &[], true);
    step(rules, &mut state, &[], &[HUT]).unwrap();
    explored(&state, RED)
}

/// The number of tiles within the disks of `eyes` that `grid` does not hold.
fn new_tiles(eyes: &[Pos], grid: &BitGrid) -> u32 {
    let count = tiles()
        .filter(|&pos| in_a_disk(eyes, pos) && !grid.get(pos))
        .count();
    u32::try_from(count).unwrap()
}

// covers: ADV-INF-002
#[test]
fn a_hut_reveals_the_disk_of_every_eye_on_both_levels_for_the_visitor_s_team() {
    let rules = magi_rules();
    let mut state = magi_world(&rules, &EYES, true);
    let tan = explored(&state, TAN);
    assert_eq!(
        explored(&state, RED),
        explored(&state, BLUE),
        "one layer for the team"
    );
    // After the step's scouting the first Eye's disk is explored in part, the others not at all.
    let scouted = scouted(&rules);
    let disk = |eye: Pos| tiles().filter(move |&pos| in_a_disk(&[eye], pos));
    assert!(disk(EYES[0]).any(|pos| scouted.get(pos)));
    assert!(!disk(EYES[0]).all(|pos| scouted.get(pos)));
    assert!(!disk(EYES[1]).any(|pos| scouted.get(pos)));
    let (outcome, events) = step(&rules, &mut state, &[], &[HUT]).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(state.hero(HERO).unwrap().pos, HUT);
    // The team's layer gains exactly the disks; the count is the tiles it had not explored.
    let after = explored(&state, RED);
    for pos in tiles() {
        assert_eq!(
            after.get(pos),
            scouted.get(pos) || in_a_disk(&EYES, pos),
            "{pos:?}"
        );
    }
    let new = new_tiles(&EYES, &scouted);
    assert!(new > 0);
    assert_eq!(told(&events), vec![revealed(&rules, new)]);
    // The ally reads the same layer; the enemy's is unchanged and sees no event of the visit.
    assert_eq!(explored(&state, BLUE), after);
    assert_eq!(explored(&state, TAN), tan);
    assert!(
        events
            .iter()
            .filter_map(|e| e.project(TAN))
            .all(|e| !matches!(e.kind, AdventureEventKind::TilesRevealed { .. })),
    );
    // Nothing marks the Hut: a revisit reveals again, nothing new, and tells 0.
    assert_eq!(revisitable(&state, &rules, RED), [HERO]);
    let (outcome, events) = revisit(&mut state, &rules, (RED, HERO), &mut stream()).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(events, [revealed(&rules, 0)]);
    assert_eq!(explored(&state, RED), after);
}

// covers: ADV-INF-002
#[test]
fn a_hut_without_an_eye_tells_0_and_a_computer_s_visit_reveals_alike() {
    let rules = magi_rules();
    // `Titans Winter`'s two Huts: no Eye on the map, nothing revealed, the event still told.
    let mut state = magi_world(&rules, &[], true);
    let (_, events) = step(&rules, &mut state, &[], &[HUT]).unwrap();
    assert_eq!(told(&events), vec![revealed(&rules, 0)]);
    assert_eq!(explored(&state, RED), scouted(&rules));
    // A computer player's hero reveals as a human's (case 29 for either player kind).
    let mut human = magi_world(&rules, &EYES, true);
    let mut computer = magi_world(&rules, &EYES, false);
    let (_, by_human) = step(&rules, &mut human, &[], &[HUT]).unwrap();
    let (_, by_computer) = step(&rules, &mut computer, &[], &[HUT]).unwrap();
    assert_eq!(told(&by_computer), told(&by_human));
    assert_eq!(explored(&computer, RED), explored(&human, RED));
}

// covers: ADV-INF-002
#[test]
fn the_magi_eyes_are_the_eyes_on_the_map_by_their_entrances_in_object_order() {
    let rules = magi_rules();
    let mut state = magi_world(&rules, &EYES, true);
    let eyes: Vec<Pos> = state.magi_eyes(&rules.1).collect();
    assert_eq!(eyes, EYES);
    // One taken off the map (no rule does: the scan's own test) is no longer a target.
    state.remove_object(2);
    let eyes: Vec<Pos> = state.magi_eyes(&rules.1).collect();
    assert_eq!(eyes, [EYES[0], EYES[2]]);
    let (_, events) = step(&rules, &mut state, &[], &[HUT]).unwrap();
    let new = new_tiles(&[EYES[0], EYES[2]], &scouted(&rules));
    assert_eq!(told(&events), vec![revealed(&rules, new)]);
    assert!(!explored(&state, RED).get(EYES[1]));
}

/// What red is told of a read of the Eye at `anchor`: its message, to red alone.
fn read(rules: &Rules, anchor: Pos) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::MessageRead {
            hero: HERO,
            object_type: type_of(rules, "t:eye"),
            anchor,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

// covers: ADV-INF-001
#[test]
fn an_eye_is_entered_and_read_at_every_visit_by_its_visitor_s_owner_alone() {
    let rules = magi_rules();
    // The Eye beside red's hero's start (1, 1, 0), entered from beside.
    let eye = Pos::new(0, 1, 0);
    for human in [true, false] {
        let mut state = magi_world(&rules, &[eye], human);
        // No path goes on past it: the step onto its entrance visits it and ends the move.
        assert!(step(&rules, &mut state, &[], &[eye, Pos::new(0, 2, 0)]).is_err());
        let explored_before = explored(&state, RED);
        let (outcome, events) = step(&rules, &mut state, &[], &[eye]).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        // A computer's visit is told as a human's (an event only, no state).
        assert_eq!(told(&events), vec![read(&rules, eye)], "human {human}");
        assert_eq!(state.hero(HERO).unwrap().pos, eye);
        assert!(!state.is_removed(1));
        assert_eq!(explored(&state, RED), explored_before);
        // Blue and tan see the step and nothing of the message.
        for viewer in [BLUE, TAN] {
            assert!(
                events
                    .iter()
                    .filter_map(|e| e.project(viewer))
                    .all(|e| !matches!(e.kind, AdventureEventKind::MessageRead { .. })),
                "{viewer:?}"
            );
        }
        // A revisit reads it again, at no points; it stays.
        let points = state.hero(HERO).unwrap().movement;
        let (outcome, events) = revisit(&mut state, &rules, (RED, HERO), &mut stream()).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(events, [read(&rules, eye)]);
        assert_eq!(state.hero(HERO).unwrap().movement, points);
        assert!(!state.is_removed(1));
    }
}
