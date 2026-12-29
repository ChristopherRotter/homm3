//! A Quest Guard's visits (E12 T15b; ADV-QST-004, -006, -007; E12's increment 2 design note §21,
//! §25): visited from a neighbouring tile or from above as T15a's Seer's Hut but for its two
//! sides: without a quest it does nothing, expired it tells its expired text and sets no bit; its
//! completion takes it off the map for everyone, its passage. Until then the walking reach and
//! `MoveHero` end a route at its visit.

use std::boxed::Box;
use std::vec;
use std::vec::Vec;

use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails};

use super::draws::object;
use super::quests::{quest, rules};
use super::rewards::{AT, BLUE, HERO, RED, RING, Rules, hero, map_of};
use super::rewards::{gives, store, type_of};
use super::sea_pickups::told;
use super::*;
use crate::command::{AdventureEvent, AdventureEventKind, Offer, OfferKind, QuestText};
use crate::setup::{Holds, Mission, ObjectSetup, Pos, QuestSetup};
use crate::testing::{PEASANT, hero_at, started, stream, turned_alone, world};

/// Blue's hero.
const BLUE_HERO: HeroId = HeroId::new(2);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// A Quest Guard holding `holds` at `at`, one tile blocked and visitable.
fn guard(rules: &Rules, at: Pos, holds: Holds) -> ObjectSetup {
    ObjectSetup {
        anchor: at,
        ..object(rules, at.x, "t:quest_guard", holds)
    }
}

/// A started map of `rows` with a Quest Guard holding `holds` at `at` (object 0), red's hero 1 and
/// blue's hero 2 where given; every tile explored for both.
fn guarded(
    rules: &Rules,
    rows: &[&str],
    at: Pos,
    holds: Holds,
    heroes: (Pos, Pos),
) -> AdventureState {
    let mut setup = world(
        rows,
        1,
        vec![
            hero_at(1, 0, heroes.0, &[PEASANT]),
            hero_at(2, 1, heroes.1, &[PEASANT]),
        ],
    );
    setup.map.objects.push(guard(rules, at, holds));
    let mut state = started(rules, &setup).unwrap();
    state.explore_all();
    state
}

/// `player`'s hero `mover` walks `path` on the game's day `day`, the store `details` for every
/// hero: the outcome and the events but the steps; a rejected walk changes nothing.
fn walk(
    rules: &Rules,
    state: &mut AdventureState,
    (player, mover): (PlayerId, HeroId),
    path: &[Pos],
    (details, day): (&HeroDetails, u8),
) -> Result<(AdventureOutcome, Vec<AdventureEvent>), AdventureCommandError> {
    let before = state.clone();
    let command = AdventureCommand::MoveHero {
        hero: mover,
        path: path.to_vec(),
    };
    let mut events = Vec::new();
    let turn = (player, Weekday::new(day).unwrap(), &mut stream());
    let heroes = store(details.clone());
    let result = state.apply(&rules.0, &rules.1, &heroes, turn, &command, &mut events);
    if result.is_err() {
        assert_eq!(*state, before, "a rejected walk changed the state");
    }
    result.map(|outcome| (outcome, told(&events)))
}

/// What the guard at `at` told `player`'s hero `mover`.
fn shown(
    rules: &Rules,
    (player, mover): (PlayerId, HeroId),
    at: Pos,
    shown: QuestText,
) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: mover,
            object_type: type_of(rules, "t:quest_guard"),
            anchor: at,
            shown,
        },
        seen_by: Viewers::NONE.with(player),
    }
}

/// The guard's question at `at` to red's hero 1, without a reward or a price.
fn question(rules: &Rules, at: Pos) -> Offer {
    Offer {
        hero: HERO,
        object_type: type_of(rules, "t:quest_guard"),
        anchor: at,
        kind: OfferKind::Quest {
            reward: None,
            price: vec![],
        },
    }
}

/// Red accepts `offer` with hero 1 of `details`: the outcome and the events.
fn accept(
    rules: &Rules,
    state: &mut AdventureState,
    details: &HeroDetails,
    offer: &Offer,
) -> (AdventureOutcome, Vec<AdventureEvent>) {
    let mut events = Vec::new();
    let heroes = store(details.clone());
    let context = (&rules.0, &rules.1, &heroes[..]);
    let outcome = state.accept_offer(context, RED, offer, &mut events);
    (outcome, events)
}

/// The completion at `at` red is told of, then the guard leaving the map, seen by both players.
fn completed_and_removed(rules: &Rules, at: Pos) -> [AdventureEvent; 2] {
    let object_type = type_of(rules, "t:quest_guard");
    [
        AdventureEvent {
            kind: AdventureEventKind::QuestCompleted {
                hero: HERO,
                object_type,
                anchor: at,
            },
            seen_by: Viewers::NONE.with(RED),
        },
        AdventureEvent {
            kind: AdventureEventKind::ObjectRemoved {
                object_type,
                anchor: at,
            },
            seen_by: Viewers::NONE.with(RED).with(BLUE),
        },
    ]
}

// covers: ADV-QST-004, ADV-QST-007
#[test]
fn a_quest_guard_blocks_its_corridor_until_its_completion_opens_it_for_everyone() {
    let rules = rules();
    // A corridor between rock, the guard in it: red's hero west of it, blue's east. Red is the
    // player the quest asks for; blue is not.
    let rows = ["########", "gggggggg", "########"];
    let at = p(3, 1);
    let holds = quest(Mission::Player(RED));
    let mut state = guarded(&rules, &rows, at, holds, (p(0, 1), p(7, 1)));
    let details = hero();
    // The walking reach ends a route at the guard's visit, from the tile before; nothing beyond.
    let reach = |state: &AdventureState| {
        let heroes = store(details.clone());
        state.reach(&rules.0, &rules.1, &heroes, HERO).unwrap()
    };
    let before = reach(&state);
    assert_eq!(before.path(at), Some(vec![p(1, 1), p(2, 1), at]));
    assert_eq!(before.points_left(p(4, 1)), None);
    // `MoveHero` too: a path past it is refused, one onto it visits it and stops beside it.
    let past = [p(1, 1), p(2, 1), at, p(4, 1)];
    let error = walk(&rules, &mut state, (RED, HERO), &past, (&details, 1));
    assert_eq!(
        error.err(),
        Some(AdventureCommandError::PastVisit { step: 3 })
    );
    // Blue first, from the east: the proposal, its bit, no question; it stays beside the guard.
    let east = [p(6, 1), p(5, 1), p(4, 1), at];
    let (outcome, events) =
        walk(&rules, &mut state, (BLUE, BLUE_HERO), &east, (&details, 1)).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(BLUE_HERO));
    assert_eq!(
        events,
        [shown(&rules, (BLUE, BLUE_HERO), at, QuestText::Proposal)]
    );
    assert_eq!(state.hero(BLUE_HERO).unwrap().pos, p(4, 1));
    // Red, from the west: the proposal, then the question; it stays beside the guard.
    let west = [p(1, 1), p(2, 1), at];
    let (outcome, events) = walk(&rules, &mut state, (RED, HERO), &west, (&details, 1)).unwrap();
    let offer = question(&rules, at);
    let asking = AdventureOutcome {
        offer: Some(offer.clone()),
        ..AdventureOutcome::visited(HERO)
    };
    assert_eq!(outcome, asking);
    assert_eq!(
        events,
        [shown(&rules, (RED, HERO), at, QuestText::Proposal)]
    );
    assert_eq!(state.hero(HERO).unwrap().pos, p(2, 1));
    assert_eq!(state.quest(0).unwrap().visited, 0b11);
    // Accepted: the completion, then the guard off the map for everyone, its quest held no more;
    // red's hero stays where it stood.
    let (outcome, events) = accept(&rules, &mut state, &details, &offer);
    assert_eq!(outcome, AdventureOutcome::default());
    assert_eq!(events, completed_and_removed(&rules, at));
    assert!(state.is_removed(0) && !state.quest(0).unwrap().held);
    assert!(!state.offer_stands(&offer));
    assert_eq!(state.hero(HERO).unwrap().pos, p(2, 1));
    // Its tile is open: red's reach steps onto it, and blue, who never met the mission, walks
    // onto it too.
    assert_eq!(reach(&state).path(at), Some(vec![at]));
    walk(&rules, &mut state, (BLUE, BLUE_HERO), &[at], (&details, 1)).unwrap();
    assert_eq!(state.hero(BLUE_HERO).unwrap().pos, at);
}

// covers: ADV-QST-003, ADV-QST-007
#[test]
fn a_quest_guard_is_visited_from_above_and_its_take_comes_before_its_removal() {
    let rules = rules();
    // Red's hero above the guard, blue's below: the step down visits it.
    let rows = ["gggg", "gggg", "gggg"];
    let at = p(2, 1);
    let holds = quest(Mission::Artifacts(vec![RING]));
    let mut state = guarded(&rules, &rows, at, holds, (p(2, 0), p(2, 2)));
    let carried = HeroDetails {
        backpack: vec![RING.into()],
        ..hero()
    };
    let (outcome, events) = walk(&rules, &mut state, (RED, HERO), &[at], (&carried, 1)).unwrap();
    let offer = question(&rules, at);
    assert_eq!(outcome.offer.as_ref(), Some(&offer));
    // Turned down to it (ADV-MOV-017), then its text.
    assert!(turned_alone(&events[..1]));
    assert_eq!(
        events[1..],
        [shown(&rules, (RED, HERO), at, QuestText::Proposal)]
    );
    assert_eq!(state.hero(HERO).unwrap().pos, p(2, 0));
    // Accepted: the ring taken (the outcome's hero changes, no reward after it), the guard gone.
    let (outcome, events) = accept(&rules, &mut state, &carried, &offer);
    let taken = HeroChange::RemoveArtifact(ArtifactPlace::Backpack(0));
    assert_eq!(outcome, gives(&[taken]));
    assert_eq!(events, completed_and_removed(&rules, at));
    assert_eq!(state.hero(HERO).unwrap().pos, p(2, 0));
    // The step down now crosses its tile.
    walk(
        &rules,
        &mut state,
        (RED, HERO),
        &[at, p(1, 2)],
        (&hero(), 1),
    )
    .unwrap();
    assert_eq!(state.hero(HERO).unwrap().pos, p(1, 2));
}

// covers: ADV-QST-004, ADV-QST-006, ADV-QST-007
#[test]
fn a_quest_guard_without_a_quest_does_nothing_and_an_expired_one_tells_its_text_and_stays() {
    let rules = rules();
    let guarded = |holds| map_of(&rules, vec![guard(&rules, AT, holds)]);
    let red = (RED, HERO);
    // Without a quest: nothing told, no bit, the hero beside it, the guard still blocking.
    let mut state = guarded(Holds::Nothing);
    for turns in [1, 0] {
        // It turns to the guard at the first (ADV-MOV-017).
        let (outcome, events) = walk(&rules, &mut state, red, &[AT], (&hero(), 1)).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(events.len(), turns, "{events:?}");
    }
    assert_eq!(state.quest(0).unwrap().visited, 0);
    assert_eq!(state.hero(HERO).unwrap().pos, p(1, 1));
    let past = walk(&rules, &mut state, red, &[AT, p(3, 0)], (&hero(), 1));
    assert_eq!(
        past.err(),
        Some(AdventureCommandError::PastVisit { step: 1 })
    );
    // A deadline is the last day it may be completed: on day 3 the proposal and the question.
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission: Mission::Player(RED),
        deadline: Some(3),
        reward: None,
    }));
    let mut on_time = guarded(holds.clone());
    let (outcome, events) = walk(&rules, &mut on_time, red, &[AT], (&hero(), 3)).unwrap();
    assert_eq!(outcome.offer, Some(question(&rules, AT)));
    assert!(turned_alone(&events[..1]));
    assert_eq!(events[1..], [shown(&rules, red, AT, QuestText::Proposal)]);
    // From day 4 on: its expired text at every visit, no bit, no question, no removal; the quest
    // kept, held for ever.
    let mut late = guarded(holds);
    for (turns, day) in [(1, 4), (0, 5)] {
        let (outcome, events) = walk(&rules, &mut late, red, &[AT], (&hero(), day)).unwrap();
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(
            events[turns..],
            [shown(&rules, red, AT, QuestText::Expired { variant: 0 })]
        );
    }
    let quest = late.quest(0).unwrap();
    assert!(quest.held && !late.is_removed(0));
    assert_eq!(quest.visited, 0);
    // Its text's variant with it, once the game drew it (ADV-QST-014): no log lists the guard.
    let mut drawn = (1..).map(|seed| {
        late.draw_quest_words(&rules.1, |_| None, &mut Rng::from_seed(seed));
        late.quest_words(0).variant
    });
    let variant = drawn.find(|&variant| variant != 0).unwrap();
    let (_, events) = walk(&rules, &mut late, red, &[AT], (&hero(), 6)).unwrap();
    assert_eq!(
        events,
        [shown(&rules, red, AT, QuestText::Expired { variant })]
    );
}
