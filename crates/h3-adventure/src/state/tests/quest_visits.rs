//! A Seer's Hut's visits (E12 T15a; ADV-QST-003 to -006; E12's increment 2 design note §20 to
//! §22, §25): the original's order at every visit (no quest or expired, the text, the check, the
//! question), a resources mission's amounts as the question's price whose text waits for the
//! game's treasury (E12 decision 52), the completion's take and reward, and `ADV-QUIRK-81`'s two
//! sides. The Quest Guard's visit (E12 T15b): `quest_guards.rs`.

use std::boxed::Box;
use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails, HeroReward, Position};

use super::draws::object;
use super::dwelling_visits::stack;
use super::quests::{artifact, quest, rewarded, rules, rules_lost};
use super::rewards::{AT, BOOK, CHARM, GOLD, GUST, HERO, RED, RING, Rules, WOOD, hero, map_of};
use super::rewards::{full, gives, store, type_of};
use super::sea_pickups::told;
use super::*;
use crate::command::{
    AdventureEvent, AdventureEventKind, Offer, OfferKind, QuestRefusal, QuestText,
};
use crate::observe::{Known, KnownObject, KnownPart};
use crate::setup::{Holds, Mission, Pos, QuestSetup, RewardRecord};
use crate::testing::{PEASANT, PIKEMAN, stream};

/// A started map with a Seer's Hut holding `holds` at [`AT`] (object 0), red's hero 1 at (1, 1).
fn hut(rules: &Rules, holds: Holds) -> AdventureState {
    map_of(rules, vec![object(rules, AT.x, "t:seer", holds)])
}

/// Red's hero 1 of `details` visits the hut at [`AT`] on the game's day `day`: by a step from
/// (1, 1), or by a revisit once it stands on it. The outcome and the events told (its step left
/// out).
fn visit(
    rules: &Rules,
    state: &mut AdventureState,
    details: &HeroDetails,
    day: u8,
) -> (AdventureOutcome, Vec<AdventureEvent>) {
    let command = if state.hero(HERO).unwrap().pos == AT {
        AdventureCommand::Revisit { hero: HERO }
    } else {
        AdventureCommand::MoveHero {
            hero: HERO,
            path: vec![AT],
        }
    };
    let mut events = Vec::new();
    let turn = (RED, Weekday::new(day).unwrap(), &mut stream());
    let heroes = store(details.clone());
    let outcome = (state.apply(&rules.0, &rules.1, &heroes, turn, &command, &mut events)).unwrap();
    (outcome, told(&events))
}

/// What the hut at [`AT`] told red.
fn shown(rules: &Rules, shown: QuestText) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: HERO,
            object_type: type_of(rules, "t:seer"),
            anchor: AT,
            shown,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

/// The hut's question to hero 1 with this reward and price.
fn question(rules: &Rules, reward: Option<&RewardRecord>, price: &[(ResourceId, u32)]) -> Offer {
    Offer {
        hero: HERO,
        object_type: type_of(rules, "t:seer"),
        anchor: AT,
        kind: OfferKind::Quest {
            reward: reward.cloned().map(Box::new),
            price: price.to_vec(),
        },
    }
}

/// A visit's outcome asking `offer`.
fn asking(offer: Offer) -> AdventureOutcome {
    AdventureOutcome {
        offer: Some(offer),
        ..AdventureOutcome::visited(HERO)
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
    let rules = (&rules.0, &rules.1, &heroes[..]);
    let outcome = state.accept_offer(rules, RED, offer, &mut events);
    (outcome, events)
}

/// The completion red is told of.
fn completed(rules: &Rules) -> AdventureEvent {
    AdventureEvent {
        kind: AdventureEventKind::QuestCompleted {
            hero: HERO,
            object_type: type_of(rules, "t:seer"),
            anchor: AT,
        },
        seen_by: Viewers::NONE.with(RED),
    }
}

/// A reward record of one hero part.
fn reward(hero: HeroReward) -> RewardRecord {
    RewardRecord {
        hero,
        ..RewardRecord::default()
    }
}

// covers: ADV-QST-004
#[test]
fn a_seer_s_hut_proposes_then_tells_its_progress_and_asks_once_the_mission_is_met() {
    let rules = rules();
    let gold = RewardRecord {
        resources: vec![(GOLD, 500)],
        ..RewardRecord::default()
    };
    let holds = rewarded(Mission::Level(5), None, gold.clone());
    let (low, high) = (
        HeroDetails { level: 4, ..hero() },
        HeroDetails { level: 5, ..hero() },
    );
    let mut state = hut(&rules, holds.clone());
    // A first visit that fails the check: the proposal, red's bit, no question.
    let (outcome, events) = visit(&rules, &mut state, &low, 1);
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
    assert_eq!(state.quest(0).unwrap().visited, 1);
    // Later visits that fail it: the progress text.
    let (outcome, events) = visit(&rules, &mut state, &low, 1);
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(events, [shown(&rules, QuestText::Progress { missing: 0 })]);
    // One that passes it: no text, the question with the reward and no price.
    let (outcome, events) = visit(&rules, &mut state, &high, 1);
    assert_eq!(outcome, asking(question(&rules, Some(&gold), &[])));
    assert!(events.is_empty(), "{events:?}");
    // A first visit that passes it: the proposal, then the question.
    let mut fresh = hut(&rules, holds);
    let (outcome, events) = visit(&rules, &mut fresh, &high, 1);
    let offer = question(&rules, Some(&gold), &[]);
    assert_eq!(outcome, asking(offer.clone()));
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
    // Declined, it leaves everything but the bit; it still stands.
    let before = fresh.clone();
    let heroes = store(high);
    let mut events = Vec::new();
    let context = (&rules.0, &rules.1, &heroes[..]);
    let declined = fresh.decline_offer(context, &offer, &mut events);
    assert_eq!((declined, events), (AdventureOutcome::default(), vec![]));
    assert_eq!(fresh, before);
    assert!(fresh.offer_stands(&offer));
}

// covers: ADV-QST-004, ADV-QST-006
#[test]
fn a_seer_s_hut_without_a_quest_or_past_its_deadline_tells_its_empty_message() {
    let rules = rules();
    // The game's day reaches the visit with its day of the week.
    let today = rules.1.params().calendar().weekday(10);
    assert_eq!((today.get(), today.day()), (3, 10));
    // A hut without a quest: the empty message at every visit, and red's bit.
    let mut state = hut(&rules, Holds::Nothing);
    for _ in 0..2 {
        let (outcome, events) = visit(&rules, &mut state, &hero(), 1);
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        assert_eq!(events, [shown(&rules, QuestText::Empty)]);
    }
    assert_eq!(state.quest(0).unwrap().visited, 1);
    // A deadline is the last day it may be completed: through day 3 the quest asks, from day 4 on
    // it is the empty message, the quest kept (held, and in the log).
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission: Mission::Player(RED),
        deadline: Some(3),
        reward: None,
    }));
    let mut on_time = hut(&rules, holds.clone());
    let (outcome, events) = visit(&rules, &mut on_time, &hero(), 3);
    assert_eq!(outcome, asking(question(&rules, None, &[])));
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
    let mut late = hut(&rules, holds);
    let (outcome, events) = visit(&rules, &mut late, &hero(), 4);
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(events, [shown(&rules, QuestText::Empty)]);
    let state = late.quest(0).unwrap();
    assert!(state.held);
    assert_eq!(state.visited, 1);
}

// covers: ADV-QST-003, ADV-QST-004, ADV-QST-005
#[test]
fn a_completed_quest_takes_its_artifacts_gives_its_reward_and_is_held_no_more() {
    let rules = rules();
    let helm = artifact(&rules, "t:helm");
    let charm = reward(HeroReward {
        artifacts: vec![CHARM],
        ..HeroReward::default()
    });
    let holds = rewarded(Mission::Artifacts(vec![RING, helm]), None, charm.clone());
    // The rings carried and worn: the first carried is taken (the rest shifted up), then the helm.
    let details = HeroDetails {
        worn: vec![Some(RING.into())],
        backpack: vec![CHARM.into(), RING.into(), helm.into(), RING.into()],
        ..hero()
    };
    let mut state = hut(&rules, holds);
    let (outcome, _) = visit(&rules, &mut state, &details, 1);
    let offer = outcome.offer.clone().unwrap();
    assert_eq!(offer, question(&rules, Some(&charm), &[]));
    let (outcome, events) = accept(&rules, &mut state, &details, &offer);
    assert_eq!(events, [completed(&rules)]);
    let take = |i| HeroChange::RemoveArtifact(ArtifactPlace::Backpack(i));
    let changes = vec![take(1), take(1), HeroChange::AddArtifact(CHARM.into())];
    assert_eq!(outcome, gives(&changes));
    // Completed for everyone: no longer standing, and the empty message from now on.
    assert!(!state.quest(0).unwrap().held);
    assert!(!state.offer_stands(&offer));
    let (_, events) = visit(&rules, &mut state, &details, 1);
    assert_eq!(events, [shown(&rules, QuestText::Empty)]);
    // A ring worn alone is taken from the body, and the reward fills the place it leaves.
    let worn = HeroDetails {
        worn: vec![Some(RING.into())],
        backpack: vec![helm.into()],
        ..hero()
    };
    let holds = rewarded(Mission::Artifacts(vec![RING, helm]), None, charm);
    let mut state = hut(&rules, holds);
    let (outcome, _) = visit(&rules, &mut state, &worn, 1);
    let (outcome, _) = accept(&rules, &mut state, &worn, &outcome.offer.unwrap());
    let changes = vec![
        HeroChange::RemoveArtifact(ArtifactPlace::Worn(Position(0))),
        take(0),
        HeroChange::AddArtifact(CHARM.into()),
    ];
    assert_eq!(outcome, gives(&changes));
}

// covers: ADV-QST-003
#[test]
fn a_creatures_mission_takes_its_stacks_in_slot_order_and_a_quest_without_reward_gives_none() {
    let rules = rules();
    let holds = quest(Mission::Creatures(vec![(PIKEMAN, 12)]));
    let mut state = hut(&rules, holds);
    let stack = |slot, creature, count| ArmyStack {
        slot,
        creature,
        count,
    };
    let army = vec![
        stack(0, PIKEMAN, 10),
        stack(1, PEASANT, 3),
        stack(4, PIKEMAN, 5),
    ];
    let on_map = state.heroes.iter_mut().find(|h| h.id == HERO).unwrap();
    on_map.army = army;
    let (outcome, _) = visit(&rules, &mut state, &hero(), 1);
    let (outcome, events) = accept(&rules, &mut state, &hero(), &outcome.offer.unwrap());
    assert_eq!(
        (outcome, events),
        (AdventureOutcome::default(), vec![completed(&rules)])
    );
    // Slot 0's ten taken whole, slot 4 lowered by the two left; the peasants untouched.
    let left = vec![stack(1, PEASANT, 3), stack(4, PIKEMAN, 3)];
    assert_eq!(state.hero(HERO).unwrap().army, left);
}

// covers: ADV-QST-004
#[test]
fn a_creatures_mission_that_would_take_the_last_creature_says_so() {
    // MCL-Q567 (b): the hero brings all it asks and nothing more (A-68); one short of it lacks that.
    let rules = rules();
    let mut state = hut(&rules, quest(Mission::Creatures(vec![(PIKEMAN, 12)])));
    let mut visit_with = |count| {
        let on_map = state.heroes.iter_mut().find(|h| h.id == HERO).unwrap();
        on_map.army = vec![ArmyStack {
            slot: 0,
            creature: PIKEMAN,
            count,
        }];
        let (outcome, events) = visit(&rules, &mut state, &hero(), 1);
        assert_eq!(outcome, AdventureOutcome::visited(HERO));
        events
    };
    let why = QuestText::Refused {
        why: QuestRefusal::LastCreature,
    };
    assert_eq!(
        visit_with(12),
        [shown(&rules, QuestText::Proposal), shown(&rules, why)]
    );
    assert_eq!(visit_with(12), [shown(&rules, why)]);
    let progress = QuestText::Progress { missing: 1 };
    assert_eq!(visit_with(11), [shown(&rules, progress)]);
}

// covers: ADV-QST-004
#[test]
fn a_resources_mission_is_the_question_s_price_whose_text_waits_for_the_treasury() {
    let rules = rules();
    let mut state = hut(
        &rules,
        quest(Mission::Resources(vec![(WOOD, 5), (GOLD, 300)])),
    );
    // The visit tells nothing and sets no bit: the question, its price the mission's amounts.
    let (outcome, events) = visit(&rules, &mut state, &hero(), 1);
    let offer = question(&rules, None, &[(WOOD, 5), (GOLD, 300)]);
    assert_eq!(outcome, asking(offer.clone()));
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(state.quest(0).unwrap().visited, 0);
    // The game tells the treasury's answer: at a first visit the proposal either way, then the
    // progress text when it does not pay, nothing when it pays; the bit set each time. It opens
    // paid alone.
    let heroes = store(hero());
    let facts = (&rules.0, &heroes[..]);
    let mut priced = |missing| {
        let mut events = Vec::new();
        let opens = state.quest_priced(facts, RED, (&offer, missing), &mut events);
        assert_eq!(state.quest(0).unwrap().visited, 1);
        (opens, events)
    };
    let told = |text| vec![shown(&rules, text)];
    assert_eq!(priced(2), (false, told(QuestText::Proposal)));
    let progress = QuestText::Progress { missing: 2 };
    assert_eq!(priced(2), (false, told(progress)));
    assert_eq!(priced(0), (true, vec![]));
    // An offer naming no quest object tells nothing.
    let elsewhere = Offer {
        anchor: Pos::new(9, 0, 0),
        ..offer
    };
    let mut events = Vec::new();
    assert!(!state.quest_priced(facts, RED, (&elsewhere, 1), &mut events));
    assert!(events.is_empty());
    // An empty list costs nothing: the question as any other mission's.
    let mut free = hut(&rules, quest(Mission::Resources(vec![])));
    let (outcome, events) = visit(&rules, &mut free, &hero(), 1);
    assert_eq!(outcome, asking(question(&rules, None, &[])));
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
}

// covers: ADV-QST-005
#[test]
fn a_reward_the_hero_cannot_be_given_is_lost_after_the_take_or_not_asked_by_the_flag() {
    // A spell the hero cannot learn without a spell book.
    let gust = reward(HeroReward {
        spells: vec![GUST],
        ..HeroReward::default()
    });
    let holds = rewarded(Mission::Player(RED), None, gust.clone());
    // Fixed (`strict-fixed`'s side): no question; the visit tells why, after a first one's
    // proposal and in the progress text's place later (MCL-Q567 (b)).
    let why = QuestText::Refused {
        why: QuestRefusal::Reward,
    };
    let fixed = rules_lost(false);
    let mut state = hut(&fixed, holds.clone());
    let (outcome, events) = visit(&fixed, &mut state, &hero(), 1);
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(
        events,
        [shown(&fixed, QuestText::Proposal), shown(&fixed, why)]
    );
    let (outcome, events) = visit(&fixed, &mut state, &hero(), 1);
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(events, [shown(&fixed, why)]);
    // A priced one's once the treasury pays: until then the hero lacks its price.
    let mut state = hut(
        &fixed,
        rewarded(Mission::Resources(vec![(GOLD, 300)]), None, gust.clone()),
    );
    let (outcome, _) = visit(&fixed, &mut state, &hero(), 1);
    let offer = question(&fixed, Some(&gust), &[(GOLD, 300)]);
    assert_eq!(outcome, asking(offer.clone()));
    let heroes = store(hero());
    let mut priced = |missing| {
        let mut events = Vec::new();
        let facts = (&fixed.0, &heroes[..]);
        let opens = state.quest_priced(facts, RED, (&offer, missing), &mut events);
        assert!(!opens);
        events
    };
    assert_eq!(priced(1), [shown(&fixed, QuestText::Proposal)]);
    assert_eq!(
        priced(1),
        [shown(&fixed, QuestText::Progress { missing: 1 })]
    );
    assert_eq!(priced(0), [shown(&fixed, why)]);
    // The original's side (`faithful`): asked, and the completion gives nothing.
    let lost = rules_lost(true);
    let mut state = hut(&lost, holds);
    let (outcome, _) = visit(&lost, &mut state, &hero(), 1);
    let offer = question(&lost, Some(&gust), &[]);
    assert_eq!(outcome, asking(offer.clone()));
    let (outcome, events) = accept(&lost, &mut state, &hero(), &offer);
    assert_eq!(
        (outcome, events),
        (AdventureOutcome::default(), vec![completed(&lost)])
    );
    assert!(!state.quest(0).unwrap().held);
    // The reward is tested once the take is done: the ring taken from the hero's one finger makes
    // room for the charm a full backpack would refuse.
    let charm = reward(HeroReward {
        artifacts: vec![CHARM],
        ..HeroReward::default()
    });
    let full = HeroDetails {
        worn: vec![Some(RING.into())],
        backpack: vec![BOOK.into(); 64],
        ..hero()
    };
    let holds = rewarded(Mission::Artifacts(vec![RING]), None, charm.clone());
    let mut state = hut(&fixed, holds);
    let (outcome, _) = visit(&fixed, &mut state, &full, 1);
    assert_eq!(outcome, asking(question(&fixed, Some(&charm), &[])));
    // A reward of another part is never lost (resources).
    let gold = RewardRecord {
        resources: vec![(GOLD, 1)],
        ..RewardRecord::default()
    };
    let mut state = hut(&fixed, rewarded(Mission::Player(RED), None, gold.clone()));
    let (outcome, _) = visit(&fixed, &mut state, &hero(), 1);
    assert_eq!(outcome, asking(question(&fixed, Some(&gold), &[])));
}

// covers: ADV-QST-004
#[test]
fn a_hero_without_details_fails_the_check_and_a_completion_without_a_quest_gives_nothing() {
    let rules = rules();
    // The store holds no details of hero 1: the check fails (the proposal only).
    let mut state = hut(&rules, quest(Mission::Player(RED)));
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: vec![AT],
    };
    let turn = (RED, Weekday::FIRST, &mut stream());
    let none: [Arc<HeroDetails>; 0] = [];
    let outcome = (state.apply(&rules.0, &rules.1, &none, turn, &command, &mut events)).unwrap();
    assert_eq!(outcome, AdventureOutcome::visited(HERO));
    assert_eq!(told(&events), [shown(&rules, QuestText::Proposal)]);
    // A question accepted at a hut without a quest, or by a hero without the listed artifact,
    // completes with nothing taken.
    let offer = question(&rules, None, &[]);
    let mut empty = hut(&rules, Holds::Nothing);
    let (outcome, events) = accept(&rules, &mut empty, &hero(), &offer);
    assert_eq!((outcome, events), (AdventureOutcome::default(), vec![]));
    let mut ring = hut(&rules, quest(Mission::Artifacts(vec![RING])));
    let (outcome, events) = accept(&rules, &mut ring, &hero(), &offer);
    assert_eq!(
        (outcome, events),
        (AdventureOutcome::default(), vec![completed(&rules)])
    );
    // Without a reward, the take alone is the outcome's hero changes.
    let carried = HeroDetails {
        backpack: vec![RING.into()],
        ..hero()
    };
    let mut ring = hut(&rules, quest(Mission::Artifacts(vec![RING])));
    let (outcome, _) = accept(&rules, &mut ring, &carried, &offer);
    let taken = HeroChange::RemoveArtifact(ArtifactPlace::Backpack(0));
    assert_eq!(outcome, gives(&[taken]));
    let mut none = hut(&rules, quest(Mission::Artifacts(vec![RING])));
    let mut events = Vec::new();
    let context = (&rules.0, &rules.1, &[][..]);
    let outcome = none.accept_offer(context, RED, &offer, &mut events);
    assert_eq!(
        (outcome, events),
        (AdventureOutcome::default(), vec![completed(&rules)])
    );
}

// covers: ADV-QST-014, ADV-VIS-006
#[test]
fn a_hut_s_first_visit_tells_its_seer_to_the_visitor_alone_whatever_became_of_its_quest() {
    let rules = rules();
    // A hut without a quest: its seer told with its first empty message, never again.
    for holds in [Holds::Nothing, quest(Mission::Level(9))] {
        let empty = holds == Holds::Nothing;
        let mut state = hut(&rules, holds);
        state.draw_quest_words(&rules.1, |_| None, &mut Rng::from_seed(3));
        let seer = state.quest_words(0).seer.unwrap();
        let known =
            |state: &AdventureState, player| state.observe(&rules.0, &rules.1, &[], player).known;
        assert_eq!(known(&state, RED), []);
        let texts = if empty {
            [QuestText::Empty; 2]
        } else {
            [QuestText::Proposal, QuestText::Progress { missing: 0 }]
        };
        let (_, events) = visit(&rules, &mut state, &hero(), 1);
        let taught = AdventureEvent {
            kind: AdventureEventKind::ObjectKnown {
                object_type: type_of(&rules, "t:seer"),
                anchor: AT,
                part: KnownPart::Seer(seer),
            },
            seen_by: Viewers::NONE.with(RED),
        };
        assert_eq!(events, [shown(&rules, texts[0]), taught]);
        let (_, events) = visit(&rules, &mut state, &hero(), 1);
        assert_eq!(events, [shown(&rules, texts[1])]);
        let hut = KnownObject {
            object_type: type_of(&rules, "t:seer"),
            anchor: AT,
            known: Known::Seer(seer),
        };
        assert_eq!(known(&state, RED), [hut]);
        assert_eq!(known(&state, PlayerId::new(1)), []);
    }
}

// covers: ADV-QST-004
#[test]
fn the_progress_text_tells_what_of_the_list_the_hero_does_not_bring() {
    let rules = rules();
    let army = [
        stack(0, PEASANT, 10),
        stack(1, PIKEMAN, 1),
        stack(3, PEASANT, 5),
    ];
    let setup = |mission| QuestSetup {
        mission,
        deadline: None,
        reward: None,
    };
    let missing = |mission: Mission| setup(mission).missing(&rules.0, &hero(), &army);
    // Each listed creature whose exact type's stacks are too few together.
    let creatures = vec![(PEASANT, 15), (PIKEMAN, 2), (PEASANT, 16)];
    assert_eq!(missing(Mission::Creatures(creatures)), 0b110);
    // Each artifact neither worn nor carried.
    let artifacts = vec![CHARM, RING, CHARM];
    assert_eq!(missing(Mission::Artifacts(artifacts.clone())), 0b111);
    let asked = setup(Mission::Artifacts(artifacts));
    assert_eq!(asked.missing(&rules.0, &full(hero()), &[]), 0b010);
    let wearing = HeroDetails {
        worn: vec![Some(RING.into())],
        ..hero()
    };
    assert_eq!(asked.missing(&rules.0, &wearing, &[]), 0b101);
    // Each primary skill below what is asked.
    assert_eq!(missing(Mission::Primary([99, 0, 0, 99])), 0b1001);
    // More entries than bits: the first 32; no list: nothing.
    let many = vec![(PIKEMAN, 2); 40];
    assert_eq!(missing(Mission::Creatures(many)), u32::MAX);
    for mission in [Mission::Level(9), Mission::Resources(vec![(GOLD, 1)])] {
        assert_eq!(missing(mission), 0);
    }
}
