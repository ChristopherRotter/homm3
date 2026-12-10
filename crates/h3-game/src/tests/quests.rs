//! A quest's question as the game opens and settles it (E12 T15a; ADR-0017 points 6 and 10, E12
//! decision 52): a resources mission's amounts are its price, checked before it opens (unpaid, the
//! visit's text and no refusal) and paid at its acceptance, before the completion. Since E12 T15b
//! a Quest Guard's too, whose completion takes it off the map (ADV-QST-007).

use alloc::boxed::Box;

use h3_adventure::{
    AdventureEvent, AdventureEventKind, Holds, Mission, OfferKind, QuestSetup, QuestText,
    RewardRecord, Viewers,
};

use super::decisions::{ACCEPT, DECLINE, GOLD, RED, after_steps, move_hero, play, revisit};
use super::rewards::{AT, HERO, game, gold, reward_at};
use super::*;

/// A Seer's Hut at [`AT`] whose mission asks for `amount` gold, with this reward.
fn hut(rules: &GameRuleset, amount: u32, reward: Option<RewardRecord>) -> GameState {
    quest_at(rules, "t:seer", amount, reward)
}

/// A quest object of type `k` at [`AT`] whose mission asks for `amount` gold, with this reward.
fn quest_at(rules: &GameRuleset, k: &str, amount: u32, reward: Option<RewardRecord>) -> GameState {
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission: Mission::Resources(vec![(GOLD, amount)]),
        deadline: None,
        reward,
    }));
    game(rules, reward_at(rules, k, holds))
}

/// What the hut told red.
fn shown(rules: &GameRuleset, shown: QuestText) -> GameEvent {
    GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: HERO,
            object_type: rules.adventure().object_type_by_key("t:seer").unwrap(),
            anchor: AT,
            shown,
        },
        seen_by: Viewers::NONE.with(RED),
    })
}

/// The adventure's and the decision's events of `events`: the step's and the movement's left out.
fn told(events: Vec<GameEvent>) -> Vec<GameEvent> {
    after_steps(events)
}

// covers: ADV-QST-004, GAM-DEC-001
#[test]
fn a_quest_s_resources_are_its_question_s_price_paid_at_its_acceptance() {
    let rules = rules();
    let seer = rules.adventure().object_type_by_key("t:seer").unwrap();
    // 2 000 gold pay 1 500: the proposal, then the question with its price and its reward.
    let gold_reward = RewardRecord {
        resources: vec![(GOLD, 100)],
        ..RewardRecord::default()
    };
    let mut state = hut(&rules, 1500, Some(gold_reward.clone()));
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    let opened = GameEvent::OfferOpened {
        player: RED,
        hero: HERO,
        object_type: seer,
        anchor: AT,
    };
    assert_eq!(events, [shown(&rules, QuestText::Proposal), opened]);
    let offer = state.decision(RED).unwrap().clone();
    assert_eq!(
        offer.kind,
        OfferKind::Quest {
            reward: Some(Box::new(gold_reward)),
            price: vec![(GOLD, 1500)],
        }
    );
    // The open question is hashed with its price and its reward, or its want of one.
    let mut declined = state.clone();
    play(&mut declined, &rules, RED, DECLINE).unwrap();
    assert_ne!(state.state_hash(), declined.state_hash());
    let mut bare = hut(&rules, 1500, None);
    play(&mut bare, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_ne!(state.state_hash(), bare.state_hash());
    // Accepted: the price paid, then the completion and the reward; the quest held no more.
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    let paid = events
        .iter()
        .position(|e| {
            *e == GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: 1500,
            }
        })
        .unwrap();
    let done = events
        .iter()
        .position(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::QuestCompleted { .. },
                    ..
                })
            )
        })
        .unwrap();
    assert!(paid < done, "{events:?}");
    assert_eq!(gold(&state), 600);
    assert!(!state.adventure().quest(0).unwrap().held);
    // 2 000 gold do not pay 5 000: the proposal alone, no question and no refusal; at the
    // revisit the progress text.
    let mut state = hut(&rules, 5000, None);
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    assert_eq!(events, [shown(&rules, QuestText::Proposal)]);
    assert!(!state.has_decision(RED));
    let events = told(play(&mut state, &rules, RED, revisit(0)).unwrap());
    assert_eq!(events, [shown(&rules, QuestText::Progress)]);
    assert!(!state.has_decision(RED));
    assert_eq!(gold(&state), 2000);
}

// covers: ADV-QST-007, GAM-DEC-001
#[test]
fn a_quest_guard_s_price_is_paid_then_it_leaves_the_map_and_its_tile_is_open() {
    let rules = rules();
    let guard = rules
        .adventure()
        .object_type_by_key("t:quest_guard")
        .unwrap();
    // From beside it: the proposal, then the question with its price and no reward.
    let mut state = quest_at(&rules, "t:quest_guard", 1500, None);
    let before = state.adventure().hero(HERO).unwrap().pos;
    let events = told(play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap());
    let opened = GameEvent::OfferOpened {
        player: RED,
        hero: HERO,
        object_type: guard,
        anchor: AT,
    };
    let proposal = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::QuestShown {
            hero: HERO,
            object_type: guard,
            anchor: AT,
            shown: QuestText::Proposal,
        },
        seen_by: Viewers::NONE.with(RED),
    });
    assert_eq!(events, [proposal, opened]);
    let kind = &state.decision(RED).unwrap().kind;
    let price = OfferKind::Quest {
        reward: None,
        price: vec![(GOLD, 1500)],
    };
    assert_eq!(*kind, price);
    // Accepted: the price paid, the completion, then the guard off the map; the hero stays.
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    let at = |wanted: fn(&GameEvent) -> bool| events.iter().position(wanted).unwrap();
    let paid = at(|e| matches!(e, GameEvent::ResourcePaid { amount: 1500, .. }));
    let done = at(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::QuestCompleted { .. },
                ..
            })
        )
    });
    let gone = at(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::ObjectRemoved { .. },
                ..
            })
        )
    });
    assert!(paid < done && done < gone, "{events:?}");
    assert_eq!(gold(&state), 500);
    assert!(state.adventure().is_removed(0));
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, before);
    // Its tile is open: the hero steps onto it.
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, AT);
}
