//! Tests of what a command's visits taught their players, told after it (E24 L5; ADV-VIS-006,
//! ADV-TCH-001 to -003): the visitor's owner's knowledge with its allies told at the visit
//! already, a find it knew emptied later by its team or another, the once-per-hero marks, those of a hero that joins the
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
use crate::observe::{Known, KnownPart};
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

/// The hero `by` searches the find of type `k` at [`AT`] for its owner (its question accepted), hero
/// 1's details `details`; what its search tells at once.
fn search(
    rules: &Rules,
    state: &mut AdventureState,
    (k, by): (&str, HeroId),
    details: HeroDetails,
) -> Vec<(AdventureEventKind, Viewers)> {
    let offer = Offer {
        hero: by,
        object_type: type_of(rules, k),
        anchor: AT,
        kind: OfferKind::Search,
    };
    let owner = state.hero(by).unwrap().owner;
    let heroes = store(details);
    let mut events = Vec::new();
    state.accept_offer((&rules.0, &rules.1, &heroes), owner, &offer, &mut events);
    (events.iter())
        .filter(|e| matches!(e.kind, AdventureEventKind::ObjectKnown { .. }))
        .map(|e| (e.kind, e.seen_by))
        .collect()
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
fn a_find_emptied_later_is_told_to_the_team_that_emptied_it_and_to_no_other_that_knew_it() {
    let rules = rules(true);
    let tomb = "t:tomb";
    let known = |part| AdventureEventKind::ObjectKnown {
        object_type: type_of(&rules, tomb),
        anchor: AT,
        part,
    };
    let (red, blue) = (Viewers::NONE.with(RED), Viewers::NONE.with(BLUE));
    let left = known(KnownPart::Emptied(false));
    let emptied = known(KnownPart::Emptied(true));
    let seen = |s: &AdventureState, player| {
        let view = s.observe(&rules.0, &rules.1, &[], player);
        view.known.into_iter().map(|k| k.known).collect::<Vec<_>>()
    };
    for team in [true, false] {
        let mut s = game(&rules, tomb, Resolved::Artifact(CHARM), team);
        // A full backpack leaves the Tomb's artifact: known, not emptied, to red and its ally.
        let told = taught(&rules, &mut s, |s| {
            let told = search(&rules, s, (tomb, HERO), full(hero()));
            assert_eq!(told, if team { vec![(left, blue)] } else { vec![] });
        });
        assert_eq!(told, [(left, red)]);
        assert_eq!(s.knows(BLUE, 0), team);
        assert_eq!(seen(&s, RED), [Known::Emptied(false)]);
        // Blue's hero empties it: blue's team's own knowledge; red apart learns nothing of it, its
        // view as its own visit left it (R-l5-3: the original's hint reads the visit's bit alone).
        let mut later = s.clone();
        let told = search(&rules, &mut later, (tomb, HeroId::new(2)), hero());
        assert_eq!(told, if team { vec![(emptied, red)] } else { vec![] });
        assert_eq!(seen(&later, BLUE), [Known::Emptied(true)]);
        assert_eq!(seen(&later, RED), [Known::Emptied(team)]);
        assert_eq!(later.saw_emptied(RED, 0), team);
        // Its next visit shows it, told to red alone after the command.
        if !team {
            let before = later.state_hash();
            let told = taught(&rules, &mut later, |s| {
                search(&rules, s, (tomb, HERO), hero());
            });
            assert_eq!(told, [(emptied, red)]);
            assert_eq!(seen(&later, RED), [Known::Emptied(true)]);
            assert_ne!(later.state_hash(), before, "what red knows is the state's");
        }
        // Searched again by red with room: its team is told.
        let told = taught(&rules, &mut s, |s| {
            let told = search(&rules, s, (tomb, HERO), hero());
            assert_eq!(told, if team { vec![(emptied, blue)] } else { vec![] });
        });
        assert_eq!(told, [(emptied, red)]);
        // Nothing changes: nothing told.
        assert_eq!(taught(&rules, &mut s, |_| {}), []);
    }
    // An object off the map teaches nobody.
    let mut s = game(&rules, tomb, Resolved::Artifact(CHARM), false);
    let told = taught(&rules, &mut s, |s| {
        search(&rules, s, (tomb, HERO), hero());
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
