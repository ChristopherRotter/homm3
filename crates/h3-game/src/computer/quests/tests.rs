//! The quests' price and the Quest Guard's case of the computer's search (E12 T18a).

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Holds, Mission, QuestSetup};
use h3_content::{ArtifactTypeId, CreatureTypeId, ResourceId};
use h3_contracts::PlayerId;
use h3_heroes::ArtifactInstance;

use super::*;
use crate::computer::objects::tests::{Case, RING, game, object, play, rules, walk};
use crate::{Answer, Consent, GameCommand, GameRuleset, GameState};

const RED: PlayerId = PlayerId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
const GEMS: ResourceId = ResourceId::from_raw(5);

/// The tile beside red's hero the guard stands on.
const AT: h3_adventure::Pos = h3_adventure::Pos::new(1, 0, 0);

/// A quest of `mission` with no deadline and no reward.
fn quest(mission: Mission) -> QuestSetup {
    QuestSetup {
        mission,
        deadline: None,
        reward: None,
    }
}

/// The game with a Quest Guard beside red's hero holding `quest`, or none.
fn guarded(rules: &GameRuleset, quest: Option<QuestSetup>) -> GameState {
    let mut guard = object(rules, "t:quest_guard", AT);
    if let Some(quest) = quest {
        guard.holds = Holds::Quest(Box::new(quest));
    }
    game(rules, vec![guard], |_| {})
}

/// The search's answer at the guard (the game's object 0) for red's hero as it stands.
fn passage(state: &GameState, rules: &GameRuleset) -> Option<i32> {
    Case::new(state, rules).ask(|asking| guard(asking.asked, 0))
}

/// The price of `mission` to red, its hero as it stands.
fn price_of(state: &GameState, rules: &GameRuleset, mission: Mission) -> i32 {
    Case::new(state, rules).ask(|asking| price(asking.asked, &quest(mission)))
}

// covers: CPU-OBJ-014
#[test]
fn a_quests_price_is_its_artifacts_creatures_or_resources_worth_to_the_player() {
    let rules = rules();
    let state = guarded(&rules, None);
    // Artifacts: the sum of each one's value to the player (CPU-ART-011), at least 10 each.
    let book = ArtifactTypeId::from_raw(0);
    let each: Vec<i32> = Case::new(&state, &rules).ask(|asking| {
        let asked = asking.asked;
        let weights = (asked.record, asked.hero.weights);
        let heroes = artifacts::players_heroes(&state, &rules, weights, (RED, &[]));
        [RING, book]
            .iter()
            .map(|&a| artifacts::value_to_player(&heroes, ArtifactInstance::from(a)))
            .collect()
    });
    assert!(each.iter().all(|&value| value >= 10), "{each:?}");
    let one = price_of(&state, &rules, Mission::Artifacts(vec![RING]));
    assert_eq!(one, each[0]);
    let both = price_of(&state, &rules, Mission::Artifacts(vec![RING, book]));
    assert_eq!(both, each[0] + each[1]);
    // Creatures: each AI value (the imp's 10, the gog's 40) times its count, in 32 bits.
    let creatures = Mission::Creatures(vec![(IMP, 5), (GOG, 3)]);
    assert_eq!(price_of(&state, &rules, creatures), 170);
    let many = Mission::Creatures(vec![(GOG, 100_000_000)]);
    assert_eq!(price_of(&state, &rules, many), 4_000_000_000_u32 as i32);
    // Resources: the weighted cost at the player's weights (gold 0.1, gems 1.4), truncated at
    // each step: 1 000 gold 100, then 2 gems 102.
    let resources = Mission::Resources(vec![(GOLD, 1000), (GEMS, 2)]);
    assert_eq!(price_of(&state, &rules, resources), 102);
    // The other missions: 0.
    for mission in [
        Mission::Level(1),
        Mission::Primary([0, 0, 0, 0]),
        Mission::DefeatHero(None),
        Mission::DefeatMonster(None),
        Mission::Hero(h3_content::HeroTypeId::from_raw(0)),
        Mission::Player(RED),
    ] {
        assert_eq!(price_of(&state, &rules, mission), 0);
    }
}

// covers: CPU-PTH-005, ADV-QST-006
#[test]
fn a_quest_guard_passes_unvisited_for_nothing_visited_by_its_check_and_price() {
    let rules = rules();
    // No quest, or a quest past its deadline (0: expired on day 1): the path stops.
    assert_eq!(passage(&guarded(&rules, None), &rules), None);
    let expired = QuestSetup {
        deadline: Some(0),
        ..quest(Mission::Level(1))
    };
    assert_eq!(passage(&guarded(&rules, Some(expired)), &rules), None);
    let today = QuestSetup {
        deadline: Some(1),
        ..quest(Mission::Level(1))
    };
    assert_eq!(passage(&guarded(&rules, Some(today)), &rules), Some(0));
    // Not yet visited by red: passed, no check, no cost, whatever the mission asks.
    let mut high = guarded(&rules, Some(quest(Mission::Level(50))));
    assert_eq!(passage(&high, &rules), Some(0));
    // Visited: the check. A level of 50 fails; a level of 1 passes at the price 0.
    play(&mut high, &rules, walk(&[AT]));
    let visited = high.adventure().quest(0).unwrap();
    assert!(visited.visited_by(RED));
    assert!(!visited.visited_by(PlayerId::new(1)));
    assert_eq!(passage(&high, &rules), None);
    let mut low = guarded(&rules, Some(quest(Mission::Level(1))));
    play(&mut low, &rules, walk(&[AT]));
    assert_eq!(passage(&low, &rules), Some(0));
    // Completed, the guard holds no quest (and is gone); an index past the map's objects none.
    play(
        &mut low,
        &rules,
        GameCommand::Answer(Answer::Offer(Consent::Accept)),
    );
    assert!(!low.adventure().quest(0).unwrap().held);
    assert_eq!(passage(&low, &rules), None);
    let past = Case::new(&low, &rules).ask(|asking| guard(asking.asked, 1));
    assert_eq!(past, None);
    // A resources mission: the player's gold checked, the weighted cost the price.
    let gold = guarded(&rules, None).treasury(RED).unwrap()[GOLD.index()];
    let resources = |amount: u32| {
        let mission = Mission::Resources(vec![(GOLD, amount)]);
        let mut state = guarded(&rules, Some(quest(mission)));
        play(&mut state, &rules, walk(&[AT]));
        passage(&state, &rules)
    };
    let weighted = i32::try_from(gold / 10).unwrap();
    assert_eq!(resources(gold), Some(weighted));
    assert_eq!(resources(gold + 1), None);
}
