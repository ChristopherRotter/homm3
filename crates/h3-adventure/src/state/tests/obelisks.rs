//! The Obelisks (E09 T80a; TWN-OBL-001, `TWN-QUIRK-32`; the town epic's design note §146): the
//! static map numbers the first of the part's cap by their entrances, level, row, then column; a
//! first visit marks the obelisk for every player of the visitor's team, told to the team, a
//! repeat (the mark held, or an Obelisk past the cap) changes nothing and is told so. Here the
//! test pack's `t:obelisk`, entered and not from above as the base pack's, two blocked tiles, the
//! right one its entrance (as the Sanctuary's tests lay theirs out).

use super::revisits::{revisit, revisitable};
use super::*;
use crate::command::{AdventureEvent, AdventureEventKind, AdventureOutcome};
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{AdventureSetup, Holds, ObjectSetup, TileMask};
use crate::testing::{PEASANT, hero_at, key, movement_rules_with, seats, started, stream, world};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const TAN: PlayerId = PlayerId::new(2);

fn p(x: u16, y: u16, level: u8) -> Pos {
    Pos::new(x, y, level)
}

/// The movement rules with a `t:obelisk` as the base pack's (entered) and the cap `cap`.
fn obelisk_rules(cap: u8) -> Rules {
    movement_rules_with(
        true,
        16,
        |_| {},
        |part| {
            part.object_types.push(ObjectTypeDef {
                key: key("t:obelisk"),
                name: "Obelisk".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Obelisk,
            });
            let params = part.params.as_mut().unwrap();
            params.obelisks = core::num::NonZeroU8::new(cap);
            params.max_players = core::num::NonZeroU8::new(3).unwrap();
        },
    )
}

/// An Obelisk anchored on `anchor` whose entrance is its anchor, or with `off` the tile left of
/// it (off the map at column 0).
fn obelisk(rules: &Rules, anchor: Pos, off: bool) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor,
        blocked: TileMask::from_bits(if off { 0b01 } else { 0b11 }),
        visitable: TileMask::from_bits(if off { 0b10 } else { 0b01 }),
        object_type: rules.1.object_type_by_key("t:obelisk"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// A grass map of two levels of 10 × 4 with three players, red and blue one team, tan its own:
/// red's hero 1 on (9, 1), blue's hero 2 on (9, 0) and tan's hero 3 on (9, 3), and the Obelisks
/// at `anchors` in that order.
fn setup(rules: &Rules, anchors: &[(Pos, bool)]) -> AdventureSetup {
    let rows = ["gggggggggg"; 8];
    let heroes = vec![
        hero_at(1, 0, p(9, 1, 0), &[PEASANT]),
        hero_at(2, 1, p(9, 0, 0), &[PEASANT]),
        hero_at(3, 2, p(9, 3, 0), &[PEASANT]),
    ];
    let mut setup = world(&rows, 2, heroes);
    setup.players = 3;
    setup.seats = seats(3);
    setup.seats[1].team = 0;
    setup.seats[2].team = 1;
    for &(anchor, off) in anchors {
        setup.map.objects.push(obelisk(rules, anchor, off));
    }
    setup
}

/// `player`'s hero `hero` walks `path`: the outcome and the events.
fn walk(
    rules: &Rules,
    state: &mut AdventureState,
    (player, hero): (PlayerId, u16),
    path: &[Pos],
) -> (AdventureOutcome, Vec<AdventureEvent>) {
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.to_vec(),
    };
    let outcome = state
        .apply(
            &rules.0,
            &rules.1,
            &[],
            (player, Weekday::FIRST, &mut stream()),
            &command,
            &mut events,
        )
        .unwrap();
    (outcome, events)
}

/// The visit of the Obelisk on `anchor` by `hero`, `first` or not, as `seen_by` is told it.
fn visited(
    rules: &Rules,
    (hero, anchor): (u16, Pos),
    first: bool,
    seen_by: &[PlayerId],
) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::ObeliskVisited {
            hero: HeroId::new(hero),
            object_type: rules.1.object_type_by_key("t:obelisk").unwrap(),
            anchor,
            first,
        },
        seen_by: seen_by.iter().fold(Viewers::NONE, |v, &p| v.with(p)),
    }
}

/// The events but the steps.
fn told(events: &[AdventureEvent]) -> Vec<AdventureEvent> {
    (events.iter())
        .filter(|e| !matches!(e.kind, AdventureEventKind::HeroStepped { .. }))
        .copied()
        .collect()
}

// covers: TWN-OBL-001
#[test]
fn the_new_game_numbers_the_obelisks_by_their_entrances_up_to_the_cap() {
    let rules = obelisk_rules(3);
    // In map order: the underground's, then three on the surface out of the walk's order, then
    // one visited from off the map.
    let anchors = [
        (p(1, 0, 1), false),
        (p(5, 2, 0), false),
        (p(2, 2, 0), false),
        (p(7, 0, 0), false),
        (p(0, 2, 1), true),
    ];
    let state = started(&rules, &setup(&rules, &anchors)).unwrap();
    let map = state.map();
    // Level, row, column: (7, 0), (2, 2), (5, 2); the underground's the fourth, past the cap.
    assert_eq!(map.obelisks(), [3, 2, 1]);
    assert_eq!(map.obelisk_count(), 3);
    assert_eq!(
        (0..5).map(|i| map.obelisk_number(i)).collect::<Vec<_>>(),
        [None, Some(2), Some(1), Some(0), None]
    );
    // Under a larger cap the underground's is the fourth; the one visited from off the map is
    // never numbered.
    let rules = obelisk_rules(48);
    let state = started(&rules, &setup(&rules, &anchors)).unwrap();
    assert_eq!(state.map().obelisks(), [3, 2, 1, 0]);
    assert_eq!(state.map().obelisk_count(), 4);
    // Without an Obelisk none is numbered.
    let state = started(&rules, &setup(&rules, &[])).unwrap();
    assert_eq!(
        (state.map().obelisks(), state.map().obelisk_count()),
        (&[][..], 0)
    );
    assert_eq!(state.obelisks_visited(RED), 0);
}

// covers: TWN-OBL-001
#[test]
fn a_first_visit_marks_the_obelisk_for_the_visitor_s_team_and_a_repeat_changes_nothing() {
    let rules = obelisk_rules(48);
    let (first, second) = (p(4, 1, 0), p(4, 2, 0));
    let mut state = started(&rules, &setup(&rules, &[(first, false), (second, false)])).unwrap();
    let before = state.state_hash();
    // Red's first visit marks the obelisk for red and its ally blue, told to both; tan is told
    // nothing and holds no mark.
    let row =
        |y: u16, to: Pos| -> Vec<Pos> { (5..=8).rev().map(|x| p(x, y, 0)).chain([to]).collect() };
    let (outcome, events) = walk(&rules, &mut state, (RED, 1), &row(1, first));
    assert_eq!(outcome, AdventureOutcome::visited(HeroId::new(1)));
    assert_eq!(
        told(&events),
        [visited(&rules, (1, first), true, &[RED, BLUE])]
    );
    assert_eq!(
        [RED, BLUE, TAN].map(|player| state.obelisks_visited(player)),
        [1, 1, 0]
    );
    let number = state.map().obelisk_number(0).unwrap();
    assert!(state.has_obelisk(BLUE, number) && !state.has_obelisk(TAN, number));
    assert!(!state.has_obelisk(RED, state.map().obelisk_number(1).unwrap()));
    assert_ne!(state.state_hash(), before);
    // A revisit is a repeat: told to the team, nothing changes.
    assert_eq!(revisitable(&state, &rules, RED), [HeroId::new(1)]);
    let marked = state.clone();
    let (_, events) = revisit(&mut state, &rules, (RED, HeroId::new(1)), &mut stream()).unwrap();
    assert_eq!(events, [visited(&rules, (1, first), false, &[RED, BLUE])]);
    assert_eq!(state, marked);
    // Blue's own first step there is a repeat too: its ally's visit set its bit.
    walk(&rules, &mut state, (RED, 1), &[p(5, 2, 0)]);
    let (_, events) = walk(&rules, &mut state, (BLUE, 2), &row(1, first));
    assert_eq!(
        told(&events),
        [visited(&rules, (2, first), false, &[RED, BLUE])]
    );
    assert_eq!(state.obelisks_visited(BLUE), 1);
    // Tan's is its first: marked for tan alone.
    let (_, events) = walk(&rules, &mut state, (TAN, 3), &row(3, second));
    assert_eq!(told(&events), [visited(&rules, (3, second), true, &[TAN])]);
    assert_eq!(
        [RED, BLUE, TAN].map(|player| state.obelisks_visited(player)),
        [1, 1, 1]
    );
    assert!(state.has_obelisk(TAN, state.map().obelisk_number(1).unwrap()));
}

// covers: TWN-OBL-001
#[test]
fn twn_quirk_32_an_obelisk_past_the_cap_is_never_marked() {
    // TWN-QUIRK-32: under a cap of one the walk numbers the Obelisk on row 1 (object 1), so the
    // one on row 2 (object 0) is past the cap; its visit is a repeat's.
    let rules = obelisk_rules(1);
    let past = p(4, 2, 0);
    let mut state = started(
        &rules,
        &setup(&rules, &[(past, false), (p(4, 1, 0), false)]),
    )
    .unwrap();
    assert_eq!(state.map().obelisks(), [1]);
    assert_eq!(state.map().obelisk_number(0), None);
    let path: Vec<Pos> = (5..=8).rev().map(|x| p(x, 2, 0)).chain([past]).collect();
    let (_, events) = walk(&rules, &mut state, (RED, 1), &path);
    assert_eq!(
        told(&events),
        [visited(&rules, (1, past), false, &[RED, BLUE])]
    );
    assert_eq!(state.obelisks_visited(RED), 0);
}
