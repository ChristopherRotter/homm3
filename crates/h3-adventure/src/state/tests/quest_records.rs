//! The quests' defeat records (E12 T16; ADV-QST-008, E12's increment 2 design note §23): a hero's
//! type beaten sets the beating player's bit in every quest still held that asks for a hero of
//! that type; a wandering monster beaten in its battle, let go or joined gives the first player
//! to the quests that ask for that object. The block is copied, a fork's first, only when a
//! record changes. The game's battle ends: `h3_game`'s `tests::quest_records`.

use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::HeroTypeId;
use h3_heroes::HeroDetails;

use super::draws::object;
use super::quests::{quest, rules, with_targets};
use super::rewards::{RED, Rules};
use super::*;
use crate::command::{AdventureEvent, Offer, OfferKind};
use crate::setup::{Mission, Pos};
use crate::state::{QuestRecord, QuestState};
use crate::testing::{MONSTER, hero_details, started};

const BLUE: PlayerId = PlayerId::new(1);
/// The wandering monster's tile (object 0 of [`with_targets`]).
const MONSTER_AT: Pos = Pos::new(7, 1, 0);
/// The hero types of the store's heroes 0 to 3 ([`store`]): red's hero 1 and the prisoner 3 share
/// `KNIGHT`; blue's hero 2 is the `CLERIC`.
const KNIGHT: HeroTypeId = HeroTypeId::from_raw(7);
const CLERIC: HeroTypeId = HeroTypeId::from_raw(8);
const OTHER: HeroTypeId = HeroTypeId::from_raw(9);

/// The game's store of heroes' details: hero 0 of type [`OTHER`], 1 and 3 [`KNIGHT`]s, 2 the
/// [`CLERIC`].
fn store() -> Vec<Arc<HeroDetails>> {
    [OTHER, KNIGHT, CLERIC, KNIGHT]
        .map(|hero_type| {
            Arc::new(HeroDetails {
                hero_type,
                ..hero_details(&[])
            })
        })
        .into()
}

/// A started map with these missions, one per quest object from object 2 on (a Seer's Hut, then a
/// Quest Guard, by turns), after [`with_targets`]' monster and Prison; every quest's state.
fn quests_of(rules: &Rules, missions: Vec<Mission>) -> AdventureState {
    let quests = (missions.into_iter().zip(3u16..))
        .map(|(mission, x)| {
            let k = if x % 2 == 1 {
                "t:seer"
            } else {
                "t:quest_guard"
            };
            object(rules, x, k, quest(mission))
        })
        .collect();
    started(rules, &with_targets(rules, quests)).unwrap()
}

/// The records of the quests of objects 2 on.
fn records(state: &AdventureState) -> Vec<QuestRecord> {
    (2..state.map().objects().len())
        .filter_map(|index| state.quest(index).map(|quest| quest.record))
        .collect()
}

/// The quests' block, shared or not.
fn block(state: &AdventureState) -> &Arc<[QuestState]> {
    state.quests.as_ref().unwrap()
}

// covers: ADV-QST-008
#[test]
fn a_hero_s_type_beaten_sets_the_player_s_bit_in_each_held_quest_for_that_type() {
    let rules = rules();
    let heroes = store();
    let hero = |id| Mission::DefeatHero(Some(HeroId::new(id)));
    let mut state = quests_of(
        &rules,
        vec![
            hero(1),
            hero(2),
            hero(2),
            Mission::DefeatHero(None),
            Mission::Level(1),
            Mission::DefeatMonster(Some(0)),
        ],
    );
    let start = [
        QuestRecord::Heroes(0),
        QuestRecord::Heroes(0),
        QuestRecord::Heroes(0),
        QuestRecord::Heroes(0),
        QuestRecord::Nothing,
        QuestRecord::Monster(None),
    ];
    assert_eq!(records(&state), start);
    // The cleric beaten by red: red's bit in both quests for blue's hero 2, the cleric.
    state.hero_defeated(&heroes, CLERIC, RED);
    let red_beat_the_cleric = [
        QuestRecord::Heroes(0),
        QuestRecord::Heroes(0b01),
        QuestRecord::Heroes(0b01),
        QuestRecord::Heroes(0),
        QuestRecord::Nothing,
        QuestRecord::Monster(None),
    ];
    assert_eq!(records(&state), red_beat_the_cleric);
    // Again by red: nothing changes, nothing is copied; by blue too (any player that beats it).
    let fork = state.clone();
    let mut again = fork.clone();
    again.hero_defeated(&heroes, CLERIC, RED);
    assert!(Arc::ptr_eq(block(&again), block(&fork)));
    assert_eq!(again, fork);
    state.hero_defeated(&heroes, CLERIC, BLUE);
    assert_eq!(records(&state)[1..3], [QuestRecord::Heroes(0b11); 2]);
    // The fork's shared block was copied: the fork keeps red's bit alone.
    assert!(!Arc::ptr_eq(block(&state), block(&fork)));
    assert_eq!(records(&fork), red_beat_the_cleric);
    // A knight (red's hero 1, or the prisoner of its type) beaten by blue: by the type.
    state.hero_defeated(&heroes, KNIGHT, BLUE);
    assert_eq!(records(&state)[0], QuestRecord::Heroes(0b10));
    // A type no quest asks for changes nothing.
    let before = state.clone();
    state.hero_defeated(&heroes, OTHER, RED);
    assert_eq!(state, before);
    // A quest no longer held records nothing more: red's knight quest keeps blue's bit alone.
    Arc::make_mut(state.quests.as_mut().unwrap())[0].held = false;
    state.hero_defeated(&heroes, KNIGHT, RED);
    assert_eq!(records(&state)[0], QuestRecord::Heroes(0b10));
    assert_eq!(records(&state)[3..], start[3..]);
    // A map without quests: nothing.
    let mut bare = started(&rules, &with_targets(&rules, vec![])).unwrap();
    let before = bare.clone();
    bare.hero_defeated(&heroes, KNIGHT, RED);
    bare.monster_defeated_at(&rules.1, MONSTER_AT, RED);
    assert_eq!(bare, before);
}

// covers: ADV-QST-008
#[test]
fn a_monster_beaten_at_its_tile_is_recorded_for_the_first_player_alone_by_its_object() {
    let rules = rules();
    let mut state = quests_of(
        &rules,
        vec![
            Mission::DefeatMonster(Some(0)),
            Mission::DefeatMonster(Some(0)),
            Mission::DefeatMonster(None),
            Mission::DefeatHero(Some(HeroId::new(2))),
        ],
    );
    // No monster at the Prison's tile or a bare one: nothing.
    let before = state.clone();
    for tile in [Pos::new(10, 0, 0), Pos::new(2, 1, 0)] {
        state.monster_defeated_at(&rules.1, tile, RED);
        assert_eq!(state, before);
    }
    // Beaten by blue: both quests for it, the first player's.
    state.monster_defeated_at(&rules.1, MONSTER_AT, BLUE);
    let blue_first = [
        QuestRecord::Monster(Some(BLUE)),
        QuestRecord::Monster(Some(BLUE)),
        QuestRecord::Monster(None),
        QuestRecord::Heroes(0),
    ];
    assert_eq!(records(&state), blue_first);
    // Then by red (none shipped: it left the map): the first stays.
    state.monster_defeated_at(&rules.1, MONSTER_AT, RED);
    assert_eq!(records(&state), blue_first);
    // Gone before any record (here taken off the map), a creature month's newcomer on its tile
    // is another object: the quest stays impossible for all.
    let mut gone = before.clone();
    let newcomer = gone.map().objects()[0].clone();
    gone.remove_object(0);
    let index = gone.add_object(newcomer);
    assert!(index > 0);
    gone.monster_defeated_at(&rules.1, MONSTER_AT, RED);
    assert_eq!(records(&gone), records(&before));
}

// covers: ADV-QST-008
#[test]
fn a_monster_joined_or_let_go_is_recorded_for_the_hero_s_owner() {
    let rules = rules();
    let missions = vec![Mission::DefeatMonster(Some(0))];
    let offer = |kind| Offer {
        hero: HeroId::new(2),
        object_type: MONSTER,
        anchor: MONSTER_AT,
        kind,
    };
    let parts = (&rules.0, &rules.1, &[][..]);
    let mut events: Vec<AdventureEvent> = Vec::new();
    // Joined, free or for gold: the deciding player's.
    for kind in [
        OfferKind::Join,
        OfferKind::JoinForGold {
            price: vec![(GOLD, 100)],
        },
    ] {
        let mut state = quests_of(&rules, missions.clone());
        state.accept_offer(parts, BLUE, &offer(kind), &mut events);
        assert!(state.is_removed(0));
        assert_eq!(records(&state), [QuestRecord::Monster(Some(BLUE))]);
    }
    // Let go: the pursuing hero's owner's.
    let mut state = quests_of(&rules, missions);
    state.decline_offer(parts, &offer(OfferKind::Pursue), &mut events);
    assert!(state.is_removed(0));
    assert_eq!(records(&state), [QuestRecord::Monster(Some(BLUE))]);
    // A join of a monster no quest asks for records nothing.
    let mut other = quests_of(&rules, vec![Mission::DefeatMonster(None)]);
    other.accept_offer(parts, BLUE, &offer(OfferKind::Join), &mut events);
    assert_eq!(records(&other), [QuestRecord::Monster(None)]);
}
