//! What the quest objects speak with (ADV-QST-014; E24 L9): the build's last draw, a variant of
//! three for each quest and a distinct seer's name for each hut, told with the quest log.

use std::vec;
use std::vec::Vec;

use h3_kernel::hash::hash_of;

use super::draws::object;
use super::quests::{quest, rules};
use super::rewards::{RED, Rules};
use super::*;
use crate::setup::{Holds, Mission, ObjectSetup};
use crate::state::{QUEST_VARIANTS, QuestWords, SEER_NAMES};
use crate::testing::{PEASANT, hero_at, started, world};

/// A started map of these quest objects, one a tile in rows of 16, red's hero below them.
fn map(rules: &Rules, objects: Vec<(&str, Holds)>) -> AdventureState {
    let hero = hero_at(1, 0, Pos::new(1, 4, 0), &[PEASANT]);
    let mut setup = world(&["gggggggggggggggg"; 5], 1, vec![hero]);
    setup.map.objects = (objects.into_iter().zip(0u16..))
        .map(|((key, holds), i)| ObjectSetup {
            anchor: Pos::new(i % 16, i / 16, 0),
            ..object(rules, 0, key, holds)
        })
        .collect();
    started(rules, &setup).unwrap()
}

/// What every quest object of `state` speaks with.
fn words(state: &AdventureState) -> Vec<QuestWords> {
    let count = state.map().quests().len();
    (0..count).map(|place| state.quest_words(place)).collect()
}

// covers: ADV-QST-014
#[test]
fn each_quest_draws_a_variant_and_each_hut_a_name_no_earlier_hut_has() {
    let rules = rules();
    // Fifty huts, every fifth without a quest, a guard with a quest after each ten huts and one
    // without at the end.
    let mut objects = Vec::new();
    for i in 0..50 {
        let holds = if i % 5 == 4 {
            Holds::Nothing
        } else {
            quest(Mission::Level(1))
        };
        objects.push(("t:seer", holds));
        if i % 10 == 9 {
            objects.push(("t:quest_guard", quest(Mission::Level(2))));
        }
    }
    objects.push(("t:quest_guard", Holds::Nothing));
    let mut state = map(&rules, objects.clone());
    assert_eq!(words(&state), vec![QuestWords::default(); 56]);
    let before = hash_of(&state);
    let mut draws = Rng::from_seed(9);
    state.draw_quest_words(&rules.1, |_| None, &mut draws);
    let drawn = words(&state);
    assert_ne!(hash_of(&state), before);

    let is_hut = |i: usize| objects[i].0 == "t:seer";
    let names: Vec<u8> = drawn.iter().filter_map(|w| w.seer).collect();
    assert_eq!(names.len(), 50);
    assert!((drawn.iter().enumerate()).all(|(i, w)| w.seer.is_some() == is_hut(i)));
    // The first 48 huts have every name once; then the names start again, apart (ADV-QUIRK-79).
    let mut first = names[..48].to_vec();
    assert_ne!(first, (0..SEER_NAMES).collect::<Vec<_>>());
    first.sort_unstable();
    assert_eq!(first, (0..SEER_NAMES).collect::<Vec<_>>());
    assert_ne!(names[48], names[49]);
    // Each variant comes; an object without a quest draws none.
    for variant in 0..QUEST_VARIANTS {
        assert!(drawn.iter().any(|w| w.variant == variant));
    }
    for (i, w) in drawn.iter().enumerate() {
        assert!(w.variant < QUEST_VARIANTS);
        assert!(objects[i].1 != Holds::Nothing || w.variant == 0);
    }
    // The same draws give the same words; others another state.
    let mut again = map(&rules, objects.clone());
    again.draw_quest_words(&rules.1, |_| None, &mut Rng::from_seed(9));
    assert_eq!(hash_of(&again), hash_of(&state));
    again.draw_quest_words(&rules.1, |_| None, &mut Rng::from_seed(10));
    assert_ne!(hash_of(&again), hash_of(&state));
}

// covers: ADV-QST-011, ADV-QST-014
#[test]
fn the_log_tells_a_quest_s_words_and_a_map_without_one_draws_nothing() {
    let rules = rules();
    let mut state = map(
        &rules,
        vec![
            ("t:quest_guard", quest(Mission::Level(1))),
            ("t:seer", quest(Mission::Level(2))),
        ],
    );
    state.draw_quest_words(&rules.1, |_| None, &mut Rng::from_seed(4));
    let drawn = words(&state);
    for quest in Arc::make_mut(state.quests.as_mut().unwrap()) {
        quest.visited = 1;
    }
    let log = state.quest_log(&rules.1, &[], RED);
    let told: Vec<_> = log.iter().map(|q| (q.variant, q.seer)).collect();
    // The hut first, then the guard, which has no seer.
    let of = |place: usize| (drawn[place].variant, drawn[place].seer);
    assert_eq!(told, [of(1), of(0)]);
    assert_eq!(told[1].1, None);

    // covers: ADV-INF-009. A right press on the hut tells its seer to the player who visited it, once
    // its quest is done too, and to no other; a guard and the land have none.
    let blue = PlayerId::new(1);
    let hut = Pos::new(1, 0, 0);
    reveal(&mut state.explored[usize::from(blue.raw())], hut, 2);
    let seer = |state: &AdventureState, player, x| {
        let glance = state.tile_glance(&rules.1, player, Pos::new(x, 0, 0));
        glance.map(|glance| glance.seer)
    };
    assert_eq!(seer(&state, RED, 1), Some(drawn[1].seer));
    assert_eq!(seer(&state, blue, 1), Some(None));
    assert_eq!(seer(&state, RED, 0), Some(None));
    assert_eq!(seer(&state, RED, 3), Some(None));
    Arc::make_mut(state.quests.as_mut().unwrap())[1].held = false;
    assert_eq!(state.quest_log(&rules.1, &[], RED).len(), 1);
    assert_eq!(seer(&state, RED, 1), Some(drawn[1].seer));

    let mut bare = map(&rules, vec![]);
    let (before, mut draws) = (hash_of(&bare), Rng::from_seed(4));
    bare.draw_quest_words(&rules.1, |_| None, &mut draws);
    assert_eq!(draws, Rng::from_seed(4));
    assert_eq!(hash_of(&bare), before);
}
