//! Tests of what a command's visits taught their players, told after it (E24 L5; ADV-VIS-006,
//! ADV-TCH-001 to -003): the visitor's owner's knowledge with its allies told at the visit
//! already, a find it knew emptied later, the once-per-hero marks, those of a hero that joins the
//! map among them, and what a refused gift tells.

use std::vec;
use std::vec::Vec;

use h3_heroes::HeroDetails;

use super::allies;
use super::draws::object;
use super::rewards::{
    AT, BLUE, CHARM, GUST, HERO, RED, Rules, draw, full, hero, rules, setup_of, store, type_of,
};
use super::*;
use crate::command::{NothingWhy, OwnHeroes};
use crate::observe::KnownPart;
use crate::setup::Holds;
use crate::state::Resolved;
use crate::testing::{LOGISTICS, PATHFINDING, started, stream};

/// A game of the object of type `k` at [`AT`] drawn as `resolved`, red and blue allies when
/// `team`.
fn game(rules: &Rules, k: &str, resolved: Resolved, team: bool) -> AdventureState {
    let holds = match k {
        "t:shrine" => Holds::Spell(None),
        "t:hut" => Holds::Skills(None),
        _ => Holds::Nothing,
    };
    let mut setup = setup_of(vec![object(rules, AT.x, k, holds)]);
    if team {
        setup = allies(setup);
    }
    let mut state = started(rules, &setup).unwrap();
    draw(&mut state, 0, resolved, &[]);
    state
}

/// What a command told after itself: `then` changes `state`, red acting, and the events of
/// [`OwnHeroes::tell_taught`] alone.
fn taught(
    rules: &Rules,
    state: &mut AdventureState,
    then: impl FnOnce(&mut AdventureState),
) -> Vec<(AdventureEventKind, Viewers)> {
    let own: OwnHeroes = state.own_heroes((&rules.0, &rules.1, &[]));
    then(state);
    let mut events: Vec<AdventureEvent> = Vec::new();
    own.tell_taught(state, &rules.1, Viewers::NONE.with(RED), &mut events);
    events.iter().map(|e| (e.kind, e.seen_by)).collect()
}

/// Red's hero, its details `details`, visits the object at [`AT`].
fn visit(rules: &Rules, state: &mut AdventureState, details: HeroDetails) -> Vec<AdventureEvent> {
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: vec![AT],
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let store = store(details);
    (state.apply(&rules.0, &rules.1, &store, turn, &command, &mut events)).unwrap();
    events
}

/// Red searches the find of type `k` at [`AT`] (its question accepted), its hero's details
/// `details`.
fn search(rules: &Rules, state: &mut AdventureState, k: &str, details: HeroDetails) {
    let offer = Offer {
        hero: HERO,
        object_type: type_of(rules, k),
        anchor: AT,
        kind: OfferKind::Search,
    };
    let heroes = store(details);
    state.accept_offer((&rules.0, &rules.1, &heroes), RED, &offer, &mut Vec::new());
}

// covers: ADV-VIS-006
#[test]
fn a_visit_teaches_its_visitor_s_owner_after_the_command_and_an_ally_at_it_alone() {
    let rules = rules(true);
    let red = Viewers::NONE.with(RED);
    let cases = [
        (
            "t:shrine",
            Resolved::Spell(GUST),
            vec![KnownPart::Spell(Some(GUST))],
        ),
        ("t:hut", Resolved::Nothing, vec![KnownPart::Skill(None)]),
        (
            "t:university",
            Resolved::Skills(vec![LOGISTICS, PATHFINDING]),
            vec![
                KnownPart::Offered(LOGISTICS),
                KnownPart::Offered(PATHFINDING),
            ],
        ),
        ("t:wagon", Resolved::Nothing, vec![KnownPart::Emptied(true)]),
    ];
    for (k, resolved, parts) in cases {
        let object_type = type_of(&rules, k);
        let known = |part| AdventureEventKind::ObjectKnown {
            object_type,
            anchor: AT,
            part,
        };
        for team in [false, true] {
            let mut s = game(&rules, k, resolved.clone(), team);
            let told = taught(&rules, &mut s, |s| {
                visit(&rules, s, hero());
            });
            // Red alone: blue, its ally, was told at the visit, or never learns it.
            let expected: Vec<_> = parts.iter().map(|&part| (known(part), red)).collect();
            assert_eq!(told, expected, "{k} {team}");
            // A second visit teaches nothing.
            let again = taught(&rules, &mut s, |s| {
                visit(&rules, s, hero());
            });
            assert_eq!(again, [], "{k} {team}");
        }
    }
}

// covers: ADV-VIS-006
#[test]
fn a_find_emptied_later_is_told_to_every_player_that_knew_it() {
    let rules = rules(true);
    let tomb = "t:tomb";
    let emptied = AdventureEventKind::ObjectKnown {
        object_type: type_of(&rules, tomb),
        anchor: AT,
        part: KnownPart::Emptied(true),
    };
    let mut s = game(&rules, tomb, Resolved::Artifact(CHARM), true);
    // A full backpack leaves the Tomb's artifact: known, not emptied, to red and its ally blue.
    let told = taught(&rules, &mut s, |s| search(&rules, s, tomb, full(hero())));
    assert_eq!(told.len(), 1);
    assert_ne!(told[0].0, emptied);
    assert!(s.knows(BLUE, 0));
    // Searched again with room, it is emptied: both are told, who knew it before.
    let told = taught(&rules, &mut s, |s| search(&rules, s, tomb, hero()));
    let both = Viewers::NONE.with(RED).with(BLUE);
    assert_eq!(told, [(emptied, both)]);
    // Nothing changes: nothing told. An object off the map teaches nobody.
    assert_eq!(taught(&rules, &mut s, |_| {}), []);
    let mut s = game(&rules, tomb, Resolved::Artifact(CHARM), false);
    let told = taught(&rules, &mut s, |s| {
        search(&rules, s, tomb, hero());
        s.remove_object(0);
    });
    assert_eq!(told, []);
}

// covers: ADV-TCH-001, ADV-VIS-006
#[test]
fn a_gift_s_mark_is_told_to_its_hero_s_owner_and_all_of_a_hero_s_as_it_joins_the_map() {
    let rules = rules(true);
    let red = Viewers::NONE.with(RED);
    let marked = AdventureEventKind::HeroMarked {
        hero: HERO,
        object_type: type_of(&rules, "t:marletto"),
        anchor: AT,
    };
    let mut s = game(&rules, "t:marletto", Resolved::Nothing, true);
    let told = taught(&rules, &mut s, |s| {
        visit(&rules, s, hero());
    });
    assert_eq!(told, [(marked, red)]);
    let told = taught(&rules, &mut s, |s| {
        visit(&rules, s, hero());
    });
    assert_eq!(told, []);
    // The hero off the map and back in one command's stead: its marks stayed, told anew.
    let mut away = s.clone();
    let index = away.heroes.iter().position(|h| h.id == HERO).unwrap();
    let back = away.heroes.remove(index);
    let told = taught(&rules, &mut away, |s| s.heroes.insert(index, back));
    assert_eq!(told, [(marked, red)]);
    assert_eq!(away, s);
}

// covers: ADV-TCH-001, ADV-TCH-002, ADV-TCH-003
#[test]
fn a_gift_refused_tells_why_to_the_hero_s_owner_and_marks_nothing() {
    // MCL-Q42 (a): a marked hero is told its visit (ADVEVENT 81, 144, ...), the Library's level
    // test after it (`visit_library_of_enlightenment` 0x4A3280: the mark first).
    let rules = rules(true);
    let refusals = |events: &[AdventureEvent]| -> Vec<(AdventureEventKind, Viewers)> {
        (events.iter())
            .filter(|e| matches!(e.kind, AdventureEventKind::NothingGained { .. }))
            .map(|e| (e.kind, e.seen_by))
            .collect()
    };
    let nothing = |k: &str, why| {
        let kind = AdventureEventKind::NothingGained {
            hero: HERO,
            object_type: type_of(&rules, k),
            anchor: AT,
            why,
        };
        [(kind, Viewers::NONE.with(RED))]
    };
    for k in ["t:marletto", "t:learning"] {
        let mut s = game(&rules, k, Resolved::Nothing, true);
        assert_eq!(refusals(&visit(&rules, &mut s, hero())), [], "{k}");
        let again = refusals(&visit(&rules, &mut s, hero()));
        assert_eq!(again, nothing(k, NothingWhy::Visited), "{k}");
    }
    let library = "t:library";
    let mut s = game(&rules, library, Resolved::Nothing, true);
    let refused = refusals(&visit(&rules, &mut s, hero()));
    assert_eq!(refused, nothing(library, NothingWhy::Refused));
    assert!(!s.is_marked(HERO, 0));
    let tenth = HeroDetails {
        level: 10,
        ..hero()
    };
    assert_eq!(refusals(&visit(&rules, &mut s, tenth)), []);
    // Marked: visited, whatever its level.
    let again = refusals(&visit(&rules, &mut s, hero()));
    assert_eq!(again, nothing(library, NothingWhy::Visited));
}
