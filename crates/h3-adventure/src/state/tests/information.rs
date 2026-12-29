//! The Eye of the Magi and the Hut of the Magi (E12 T24b; ADV-INF-001, ADV-INF-002; E12's
//! increment 3 design note §37, §38): the Eye is entered and read as the Sign (its message to its
//! visitor's owner alone, every visit, nothing else); the Hut reveals the tiles within its radius of
//! every Eye on the map, both levels, for the visitor's team at every visit, told once with the
//! number of tiles the team had not explored (the test pack's `t:eye` and `t:hut`, radius 2). The
//! Cover of Darkness (E12 T25; ADV-INF-003; §39): entered and read as the Sign, its disk named in
//! the outcome for the game, whose hide ([`AdventureState::hide_visited`]) takes the disk from
//! every team but the visitor's and lets every player's owned things re-reveal (`t:cover`, radius
//! [`COVER_RADIUS`]); a property over random hides (§52).

use proptest::prelude::*;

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

/// The Cover's radius in the test pack.
const COVER_RADIUS: u8 = 3;

/// The Hut's entrance, beside red's hero's start (1, 1, 0).
const HUT: Pos = Pos::new(2, 1, 0);

/// The three Eyes, in object order: one whose disk red's start explored in part, one underground,
/// one beside blue's hero.
const EYES: [Pos; 3] = [Pos::new(6, 1, 0), Pos::new(10, 4, 1), Pos::new(15, 5, 0)];

/// The movement rules for three players with a `t:eye`, a `t:hut` of [`RADIUS`] and a `t:cover` of
/// [`COVER_RADIUS`] as the base pack's: entered, not from above.
fn magi_rules() -> Rules {
    movement_rules_with(
        true,
        20,
        |_| {},
        |part| {
            for (k, kind) in [
                ("t:eye", ObjectKindDef::EyeOfTheMagi),
                ("t:hut", ObjectKindDef::HutOfTheMagi { radius: RADIUS }),
                (
                    "t:cover",
                    ObjectKindDef::CoverOfDarkness {
                        radius: COVER_RADIUS,
                    },
                ),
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
        class: 0,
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
    let mut objects = vec![placed(rules, "t:hut", HUT)];
    objects.extend(eyes.iter().map(|&at| placed(rules, "t:eye", at)));
    let mut setup = three_players(STARTS, [0, 0, 1], objects);
    setup.seats[0].human = human;
    started(rules, &setup).unwrap()
}

/// The three heroes' starts of [`magi_world`]: red's, blue's, tan's.
const STARTS: [Pos; 3] = [Pos::new(1, 1, 0), Pos::new(18, 6, 0), Pos::new(18, 1, 1)];

/// A two-level 20 × 8 grass map of three players, red's hero 1, blue's hero 2 and tan's hero 3 on
/// `starts`, each player in its team of `teams`, with `objects`.
fn three_players(starts: [Pos; 3], teams: [u8; 3], objects: Vec<ObjectSetup>) -> AdventureSetup {
    let rows = ["gggggggggggggggggggg"; 16];
    let heroes = (starts.iter().zip(1..))
        .map(|(&at, id)| hero_at(id, u8::try_from(id - 1).unwrap(), at, &[PEASANT]))
        .collect();
    let mut setup = world(&rows, 2, heroes);
    setup.players = 3;
    setup.seats = seats(3);
    for (seat, team) in setup.seats.iter_mut().zip(teams) {
        seat.team = team;
    }
    setup.map.objects.extend(objects);
    setup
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

/// The Cover beside red's hero's start (1, 1, 0), entered from beside.
const COVER: Pos = Pos::new(0, 1, 0);

/// What red is told of a read of the Cover at [`COVER`]: its message, to red alone.
fn cover_read(rules: &Rules) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::MessageRead {
            hero: HERO,
            object_type: type_of(rules, "t:cover"),
            anchor: COVER,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

// covers: ADV-INF-003
#[test]
fn a_cover_is_entered_and_read_at_every_visit_and_names_its_disk_for_the_game() {
    let rules = magi_rules();
    let expected = AdventureOutcome {
        cover: Some((COVER, COVER_RADIUS)),
        ..AdventureOutcome::visited(HERO)
    };
    for human in [true, false] {
        let objects = vec![placed(&rules, "t:cover", COVER)];
        let mut setup = three_players(STARTS, [0, 0, 1], objects);
        setup.seats[0].human = human;
        let mut state = started(&rules, &setup).unwrap();
        // No path goes on past it: the step onto its entrance visits it and ends the move.
        assert!(step(&rules, &mut state, &[], &[COVER, Pos::new(0, 2, 0)]).is_err());
        let tan = explored(&state, TAN);
        let (outcome, events) = step(&rules, &mut state, &[], &[COVER]).unwrap();
        // A computer's visit as a human's: the message to red alone, the disk for the game.
        assert_eq!(outcome, expected, "human {human}");
        assert_eq!(told(&events), vec![cover_read(&rules)]);
        assert_eq!(state.hero(HERO).unwrap().pos, COVER);
        // The adventure hides nothing itself: the game's `hide_visited` does, with every town's
        // sight.
        assert_eq!(explored(&state, TAN), tan);
        assert!(!state.is_removed(0));
        // No mark, no owner: a revisit reads it and names the disk again; it stays.
        assert_eq!(revisitable(&state, &rules, RED), [HERO]);
        let (outcome, events) = revisit(&mut state, &rules, (RED, HERO), &mut stream()).unwrap();
        assert_eq!(outcome, expected);
        assert_eq!(events, [cover_read(&rules)]);
        assert_eq!(state.owner(0), None);
        assert!(!state.is_removed(0));
    }
}

/// `player`'s hide of the disk of [`COVER_RADIUS`] around `at` ([`AdventureState::hide_visited`],
/// no town): the events.
fn hide(
    rules: &Rules,
    state: &mut AdventureState,
    player: PlayerId,
    at: Pos,
) -> Vec<AdventureEvent> {
    let mut events = Vec::new();
    let rules = (&rules.0, &rules.1);
    state.hide_visited(rules, &[], (player, at, COVER_RADIUS), &[], &mut events);
    events
}

/// Whether `pos` is within the disk of `radius` around `center` on its level (ADV-FOG-002's).
fn in_disc(pos: Pos, center: Pos, radius: u8) -> bool {
    let r = u32::from(radius);
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    pos.level == center.level && dx * dx + dy * dy <= r * r + r
}

/// What `seen_by` is told of `count` tiles lost.
fn hidden(count: u32, seen_by: Viewers) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::TilesHidden { count },
        seen_by,
    }
}

// covers: ADV-INF-003, ADV-OWN-002
#[test]
fn a_visited_cover_hides_from_every_other_team_and_the_owned_things_reveal_again() {
    let rules = magi_rules();
    // Red and blue one team, tan the other; every tile explored for both teams after the start's
    // reveals around the three heroes (`fresh`: what comes back after a hide).
    let fresh = magi_world(&rules, &[], true);
    let mut state = fresh.clone();
    state.explore_all();
    let all = state.clone();
    // Red's visit at (4, 5, 0): tan loses the disk on that level but what its own hero
    // (18, 1, 1) reveals again, nothing underground; red's team loses nothing and is told nothing.
    let at = Pos::new(4, 5, 0);
    let events = hide(&rules, &mut state, RED, at);
    let mut lost = 0;
    for pos in tiles() {
        let kept = !in_disc(pos, at, COVER_RADIUS) || fresh.is_explored(TAN, pos);
        assert_eq!(state.is_explored(TAN, pos), kept, "{pos:?}");
        lost += u32::from(!kept);
    }
    assert!(lost > 0);
    assert_eq!(explored(&state, RED), explored(&all, RED));
    assert_eq!(events, [hidden(lost, Viewers::NONE.with(TAN))]);
    // A second visit hides again: the disk is gone already, nothing more lost, nothing told.
    let once = state.clone();
    assert!(hide(&rules, &mut state, BLUE, at).is_empty());
    assert_eq!(state, once);
    // Tan's visit with blue's hero (18, 6, 0) on the disk's edge: red's team loses the disk but
    // around both its heroes (blue's own tile among them), told once to both its players; tan
    // loses nothing.
    let at = Pos::new(15, 6, 0);
    let tan = explored(&state, TAN);
    for pos in tiles() {
        assert!(state.is_explored(RED, pos));
    }
    let events = hide(&rules, &mut state, TAN, at);
    let mut lost = 0;
    for pos in tiles() {
        let kept = !in_disc(pos, at, COVER_RADIUS) || fresh.is_explored(RED, pos);
        assert_eq!(state.is_explored(RED, pos), kept, "{pos:?}");
        lost += u32::from(!kept);
    }
    assert!(lost > 0);
    assert!(in_disc(STARTS[1], at, COVER_RADIUS) && state.is_explored(RED, STARTS[1]));
    assert_eq!(explored(&state, TAN), tan);
    assert_eq!(events, [hidden(lost, Viewers::NONE.with(RED).with(BLUE))]);
    // What red saw and no longer sees (the server's reveal): nothing but tiles on this empty map;
    // blue's hero stays seen, its own.
    let reveal = state.reveal(&rules.0, &rules.1, RED, all.explored(RED).unwrap());
    assert!(reveal.lost.is_empty());
}

/// The team layouts of the property: three teams, red with blue, blue with tan.
const LAYOUTS: [[u8; 3]; 3] = [[0, 1, 2], [0, 0, 1], [0, 1, 1]];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Random Cover visits (E12 T25; E12's increment 3 design note §52): whatever the heroes'
    /// places, the teams, the tiles each team explored and the disk, the visitor's team loses
    /// nothing, every other team's layer is its old one less the disk plus its own re-reveals
    /// (the start's reveals of the same heroes), and only a team that lost tiles is told, with
    /// their number, in team order.
    // covers: ADV-INF-003, ADV-OWN-002
    #[test]
    fn a_cover_s_visitor_loses_nothing_and_every_other_team_its_disk_but_its_re_reveals(
        places in proptest::sample::subsequence((0..320_u16).collect::<Vec<_>>(), 3),
        layout in 0..LAYOUTS.len(),
        visitor in 0..3_u8,
        (x, y, level) in (0..20_u16, 0..8_u16, 0..2_u8),
        radius in 1..=6_u8,
        known in prop::collection::vec(prop::collection::vec(any::<bool>(), 320), 3),
    ) {
        let rules = magi_rules();
        let tile = |index: u16| Pos::new(index % 20, index / 20 % 8, u8::from(index >= 160));
        let starts = [tile(places[0]), tile(places[1]), tile(places[2])];
        let teams = LAYOUTS[layout];
        let fresh = started(&rules, &three_players(starts, teams, vec![])).unwrap();
        let mut state = fresh.clone();
        for (player, known) in (0..3).zip(&known) {
            let (grid, _) = state.explored_mut(PlayerId::new(player));
            for (pos, &on) in tiles().zip(known) {
                if on {
                    grid.set(pos, true);
                }
            }
        }
        let before = state.clone();
        let (visitor, at) = (PlayerId::new(visitor), Pos::new(x, y, level));
        let mut events = Vec::new();
        let parts = (&rules.0, &rules.1);
        state.hide_visited(parts, &[], (visitor, at, radius), &[], &mut events);
        let visitors = teams[usize::from(visitor.raw())];
        let mut expected_events = Vec::new();
        for team in 0..3_u8 {
            let Some(player) = (0..3).find(|&p| teams[usize::from(p)] == team) else {
                continue;
            };
            let player = PlayerId::new(player);
            let mut lost = 0_u32;
            for pos in tiles() {
                let was = before.is_explored(player, pos);
                let kept = was && (team == visitors || !in_disc(pos, at, radius));
                let expected = kept || fresh.is_explored(player, pos);
                prop_assert_eq!(state.is_explored(player, pos), expected, "{:?} {:?}", player, pos);
                lost += u32::from(was && !expected);
            }
            if team == visitors {
                prop_assert_eq!(lost, 0);
            }
            if lost > 0 {
                let seen_by = (0..3)
                    .filter(|&p| teams[usize::from(p)] == team)
                    .fold(Viewers::NONE, |seen, p| seen.with(PlayerId::new(p)));
                expected_events.push(hidden(lost, seen_by));
            }
        }
        prop_assert_eq!(events, expected_events);
    }
}
