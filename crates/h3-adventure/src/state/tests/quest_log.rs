//! The quest log (E12 T17; ADV-QST-011, E12's increment 2 design note §29): a player's visited
//! quests still held, the Seer's Huts first then the Quest Guards in the static map's order, each
//! with its facts (a hero mission's target by type, a monster's by its creature and anchor); an
//! expired quest stays, a completed one leaves. No view tells another player's visits or the
//! defeat records: the property below. The game's observation: `h3_game`'s
//! `tests::quest_log`.

use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::HeroTypeId;
use h3_heroes::HeroDetails;
use proptest::prelude::*;

use super::draws::object;
use super::quests::{quest, rewarded, rules, with_targets};
use super::rewards::{GOLD, RED, RING, Rules, type_of};
use super::*;
use crate::setup::{Holds, Mission, ObjectSetup, Pos, RewardRecord};
use crate::state::{MissionView, QuestLogEntry, QuestRecord, QuestState};
use crate::testing::{PIKEMAN, hero_details, started};

const BLUE: PlayerId = PlayerId::new(1);
/// The wandering monster's anchor (object 0 of [`with_targets`]).
const MONSTER_AT: Pos = Pos::new(7, 1, 0);
const CLERIC: HeroTypeId = HeroTypeId::from_raw(8);

/// The game's store of heroes' details: hero 2, blue's, the [`CLERIC`].
fn store() -> Vec<Arc<HeroDetails>> {
    [HeroTypeId::from_raw(9), HeroTypeId::from_raw(9), CLERIC]
        .map(|hero_type| {
            Arc::new(HeroDetails {
                hero_type,
                ..hero_details(&[])
            })
        })
        .into()
}

/// A quest object of `k` (`"t:seer"` or `"t:quest_guard"`) at (`x`, 0) holding `holds`.
fn at(rules: &Rules, x: u16, k: &str, holds: Holds) -> ObjectSetup {
    object(rules, x, k, holds)
}

/// A started map of [`with_targets`]' monster and Prison (objects 0, 1) and these quest objects.
fn map(rules: &Rules, quests: Vec<ObjectSetup>) -> AdventureState {
    started(rules, &with_targets(rules, quests)).unwrap()
}

/// Sets the quest state of the object at `index`.
fn set(state: &mut AdventureState, index: usize, quest: QuestState) {
    let place = state.map().quest_index(index).unwrap();
    Arc::make_mut(state.quests.as_mut().unwrap())[place] = quest;
}

/// A quest state still held or not, visited by these players, with this record.
fn held(held: bool, visited: u8, record: QuestRecord) -> QuestState {
    QuestState {
        held,
        visited,
        record,
    }
}

/// A log entry of a quest of `k` at (`x`, 0).
fn entry(
    rules: &Rules,
    (x, k): (u16, &str),
    mission: MissionView,
    deadline: Option<u32>,
    reward: Option<RewardRecord>,
) -> QuestLogEntry {
    QuestLogEntry {
        object_type: type_of(rules, k),
        anchor: Pos::new(x, 0, 0),
        mission,
        deadline,
        reward,
        // Before the game's draw (`quest_words.rs`).
        variant: 0,
        seer: None,
        hero: None,
    }
}

// covers: ADV-QST-011
#[test]
fn the_log_holds_the_player_s_visited_quests_still_held_huts_first_in_the_map_s_order() {
    let rules = rules();
    let heroes = store();
    let gold = RewardRecord {
        resources: vec![(GOLD, 100)],
        ..RewardRecord::default()
    };
    let mut state = map(
        &rules,
        vec![
            at(&rules, 3, "t:quest_guard", quest(Mission::Level(1))),
            at(&rules, 4, "t:seer", quest(Mission::Level(2))),
            at(&rules, 5, "t:seer", quest(Mission::Level(3))),
            at(&rules, 6, "t:quest_guard", quest(Mission::Level(4))),
            at(
                &rules,
                8,
                "t:seer",
                rewarded(Mission::Level(5), Some(1), gold.clone()),
            ),
            at(&rules, 9, "t:seer", Holds::Nothing),
            at(&rules, 11, "t:seer", quest(Mission::Level(6))),
        ],
    );
    // Nobody visited anything yet: every log is empty.
    assert_eq!(state.quest_log(&rules.1, &heroes, RED), []);
    // Red visited the guard (2), the huts 3 and 6 (6 past its deadline on day 2: it stays) and the
    // hut without a quest (7: its empty message sets the bit); blue the hut 4 alone; the guard 5,
    // visited by both, was completed (no longer held); the hut 8 visited by nobody.
    let nothing = QuestRecord::Nothing;
    set(&mut state, 2, held(true, 0b01, nothing));
    set(&mut state, 3, held(true, 0b01, nothing));
    set(&mut state, 4, held(true, 0b10, nothing));
    set(&mut state, 5, held(false, 0b11, nothing));
    set(&mut state, 6, held(true, 0b01, nothing));
    set(&mut state, 7, held(false, 0b01, nothing));
    let level = MissionView::Level;
    assert_eq!(
        state.quest_log(&rules.1, &heroes, RED),
        [
            entry(&rules, (4, "t:seer"), level(2), None, None),
            entry(&rules, (8, "t:seer"), level(5), Some(1), Some(gold)),
            entry(&rules, (3, "t:quest_guard"), level(1), None, None),
        ]
    );
    assert_eq!(
        state.quest_log(&rules.1, &heroes, BLUE),
        [entry(&rules, (5, "t:seer"), level(3), None, None)]
    );
    // A player that is not the game's, and one past the bits' range, visited nothing.
    assert_eq!(state.quest_log(&rules.1, &heroes, PlayerId::new(2)), []);
    assert_eq!(state.quest_log(&rules.1, &heroes, PlayerId::new(8)), []);
    // A map without quests logs nothing.
    let bare = map(&rules, vec![]);
    assert_eq!(bare.quest_log(&rules.1, &heroes, RED), []);
}

// covers: ADV-QST-011
#[test]
fn the_log_tells_each_mission_a_defeat_s_target_by_its_type_or_its_creature_and_anchor() {
    let rules = rules();
    let (ring, pikeman) = (RING, PIKEMAN);
    let sir = rules.0.hero_type_by_key("t:sir").unwrap();
    let missions = [
        (Mission::Level(3), MissionView::Level(3)),
        (
            Mission::Primary([1, 2, 3, 4]),
            MissionView::Primary([1, 2, 3, 4]),
        ),
        (
            Mission::DefeatHero(Some(HeroId::new(2))),
            MissionView::DefeatHero(Some(CLERIC)),
        ),
        (Mission::DefeatHero(None), MissionView::DefeatHero(None)),
        (
            Mission::DefeatMonster(Some(0)),
            MissionView::DefeatMonster(Some((PIKEMAN, MONSTER_AT))),
        ),
        (
            Mission::DefeatMonster(None),
            MissionView::DefeatMonster(None),
        ),
        (
            Mission::Artifacts(vec![ring]),
            MissionView::Artifacts(vec![ring]),
        ),
        (
            Mission::Creatures(vec![(pikeman, 4)]),
            MissionView::Creatures(vec![(pikeman, 4)]),
        ),
        (
            Mission::Resources(vec![(GOLD, 500)]),
            MissionView::Resources(vec![(GOLD, 500)]),
        ),
        (Mission::Hero(sir), MissionView::Hero(sir)),
        (Mission::Player(BLUE), MissionView::Player(BLUE)),
    ];
    let xs = [3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14];
    let objects = (missions.iter().zip(xs))
        .map(|((mission, _), x)| at(&rules, x, "t:seer", quest(mission.clone())))
        .collect();
    let mut state = map(&rules, objects);
    for index in 2..2 + missions.len() {
        let record = state.quest(index).unwrap().record;
        set(&mut state, index, held(true, 0b01, record));
    }
    let expected: Vec<_> = (missions.into_iter().zip(xs))
        .map(|((_, view), x)| entry(&rules, (x, "t:seer"), view, None, None))
        .collect();
    assert_eq!(state.quest_log(&rules.1, &store(), RED), expected);
    // A hero mission's target whose details the store lacks is told as none.
    let log = state.quest_log(&rules.1, &[], RED);
    assert_eq!(log[2].mission, MissionView::DefeatHero(None));
}

// covers: ADV-QST-011
#[test]
fn a_quest_object_s_view_shows_its_type_and_nothing_of_its_quest() {
    let rules = rules();
    let mut state = map(
        &rules,
        vec![
            at(&rules, 3, "t:seer", quest(Mission::DefeatMonster(Some(0)))),
            at(&rules, 4, "t:quest_guard", quest(Mission::Level(2))),
        ],
    );
    let views = |state: &AdventureState| {
        let observed = state.observe(&rules.0, &rules.1, &[], RED);
        (observed.objects.into_iter())
            .filter(|view| view.anchor.y == 0 && (3..=4).contains(&view.anchor.x))
            .collect::<Vec<_>>()
    };
    let before = views(&state);
    assert_eq!(before.len(), 2);
    assert_eq!(before[0].object_type, type_of(&rules, "t:seer"));
    assert_eq!(before[1].object_type, type_of(&rules, "t:quest_guard"));
    for view in &before {
        assert!(!view.visited);
        assert!(view.monster.is_none() && view.owner.is_none() && view.guards.is_none());
    }
    // Visited by red, recorded for red: the views do not change.
    set(
        &mut state,
        2,
        held(true, 0b01, QuestRecord::Monster(Some(RED))),
    );
    set(&mut state, 3, held(true, 0b01, QuestRecord::Nothing));
    assert_eq!(views(&state), before);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// No view tells another player's visits or the defeat records (E12 T17, `docs/06-security.md`,
    /// the adventure map): red's observation and quest log stay as they are whatever blue's visited
    /// bits and every record are; red's own bits and the held flags decide its log.
    // covers: ADV-QST-011
    #[test]
    fn no_view_tells_another_player_s_visits_or_the_records(
        quests in prop::collection::vec(
            (any::<bool>(), any::<bool>(), any::<u8>(), any::<u8>(), proptest::option::of(0u8..2)),
            4,
        ),
    ) {
        let rules = rules();
        let heroes = store();
        let objects = vec![
            at(&rules, 3, "t:seer", quest(Mission::DefeatHero(Some(HeroId::new(2))))),
            at(&rules, 4, "t:quest_guard", quest(Mission::DefeatMonster(Some(0)))),
            at(&rules, 5, "t:seer", quest(Mission::Level(2))),
            at(&rules, 6, "t:quest_guard", quest(Mission::DefeatHero(Some(HeroId::new(2))))),
        ];
        let base = map(&rules, objects);
        let mut seen = base.clone();
        let mut other = base;
        for (index, (held_now, red, others, heroes_bits, first)) in (2..).zip(&quests) {
            let red = u8::from(*red);
            let record = |state: &AdventureState, bits: u8, first: Option<u8>| {
                match state.quest(index).unwrap().record {
                    QuestRecord::Heroes(_) => QuestRecord::Heroes(bits),
                    QuestRecord::Monster(_) => QuestRecord::Monster(first.map(PlayerId::new)),
                    QuestRecord::Nothing => QuestRecord::Nothing,
                }
            };
            let mine = record(&seen, 0, None);
            set(&mut seen, index, held(*held_now, red, mine));
            // The other players' bits (blue's and any other's), red's own kept.
            let theirs = record(&other, *heroes_bits, *first);
            set(&mut other, index, held(*held_now, red | (*others & !0b01), theirs));
        }
        prop_assert_eq!(
            seen.observe(&rules.0, &rules.1, &[], RED),
            other.observe(&rules.0, &rules.1, &[], RED)
        );
        prop_assert_eq!(
            seen.quest_log(&rules.1, &heroes, RED),
            other.quest_log(&rules.1, &heroes, RED)
        );
    }
}
